// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Consumes portfolio producer output for the standard's IT-003 scenarios.
//!
//! Five roles come from a real portfolio run. `review-disposition` is external
//! human evidence (FR-021), so these tests supply it as the caller.

use std::collections::{BTreeMap, BTreeSet};

use filament_verification::bounded_portfolio::{
    run_bounded_portfolio, run_bounded_portfolio_with_adapter,
};
use filament_verification::catalog::adapt_quoin_catalog;
use filament_verification::contracts::{
    VerificationError, VerificationErrorCode, shared_reference::validate_shared_reference_v2,
    validate_contract, validate_plan_value, wire,
};
use filament_verification::evidence::assess_evidence;
use filament_verification::shared_reference::{
    ArtifactExpectation, ArtifactRef, ReferenceExpectation, ReferenceSupport,
    SharedReferenceReader, ValidatedSharedReference, wire_v2,
};
use ix_trace_rs::trace;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

#[path = "support/current_reference.rs"]
mod current_reference;
#[cfg(target_os = "linux")]
#[path = "support/parser_portfolio.rs"]
mod native_fixture;
#[cfg(target_os = "linux")]
#[path = "support/reference_proofs.rs"]
mod reference_proofs;
use current_reference::current_specimen;

const WIRE: &str = "filament-verification/local-catalog-portfolio-v1";
#[cfg(target_os = "linux")]
const RUN_WIRE: &str = "filament-verification/parser-portfolio-run-v1";
const PRODUCED: [&str; 5] = [
    "review-procedure",
    "oracle",
    "observation",
    "fault-model",
    "trace",
];
const PRODUCED_AT: &str = "2026-12-24T12:00:00Z";

fn catalog() -> Value {
    current_specimen(
        serde_json::from_str(include_str!("../fixtures/quoin-catalog-export.json"))
            .expect("catalog fixture"),
    )
}

fn portfolio() -> Value {
    run_bounded_portfolio("it-003", PRODUCED_AT, &catalog()).expect("portfolio")
}

fn artifacts(report: &Value) -> Vec<(Value, String)> {
    report["artifacts"]
        .as_array()
        .expect("artifacts")
        .iter()
        .map(|artifact| {
            (
                artifact["reference"].clone(),
                artifact["payload"].as_str().expect("payload").to_owned(),
            )
        })
        .collect()
}

fn artifact_of(report: &Value, role: &str) -> (Value, String) {
    artifacts(report)
        .into_iter()
        .find(|(reference, _)| reference["value"]["kind"] == role)
        .unwrap_or_else(|| panic!("portfolio emitted no {role}"))
}

fn reader() -> SharedReferenceReader {
    SharedReferenceReader::new(ReferenceSupport {
        wire_versions: BTreeMap::from([(
            WIRE.to_owned(),
            BTreeSet::from(["1".to_owned(), "2".to_owned()]),
        )]),
        features: BTreeSet::from(["a".to_owned(), "b".to_owned()]),
        language_editions: BTreeMap::from([("language".into(), BTreeSet::from(["1".into()]))]),
        semantic_profile_versions: BTreeMap::from([(
            "profile".into(),
            BTreeSet::from(["1".into()]),
        )]),
    })
}

fn expectation(selected: &Value, payload: &str) -> ReferenceExpectation {
    let reference: ArtifactRef =
        serde_json::from_value(selected["value"].clone()).expect("selected reference");
    ReferenceExpectation::Artifact(ArtifactExpectation {
        reference,
        bytes: Some(payload.as_bytes().to_vec()),
    })
}

fn read(
    presented: &Value,
    selected: &Value,
    payload: &str,
) -> Result<ValidatedSharedReference, VerificationError> {
    reader().read(
        &serde_json::to_vec(presented).expect("wire input"),
        &expectation(selected, payload),
    )
}

fn refusal(presented: &Value, selected: &Value, payload: &str) -> VerificationErrorCode {
    read(presented, selected, payload)
        .expect_err("substitution must refuse")
        .code()
}

fn proofs(report: &Value) -> Vec<ValidatedSharedReference> {
    let mut reader = reader();
    artifacts(report)
        .iter()
        .map(|(reference, payload)| {
            reader
                .read(
                    &serde_json::to_vec(reference).expect("wire input"),
                    &expectation(reference, payload),
                )
                .expect("emitted reference and payload")
        })
        .collect()
}

fn produced_references(value: &Value, found: &mut Vec<Value>) {
    match value {
        Value::Object(fields) => {
            let produced = value["wireVersion"].is_string()
                && value["value"]["kind"]
                    .as_str()
                    .is_some_and(|role| PRODUCED.contains(&role));
            if produced {
                if !found.contains(value) {
                    found.push(value.clone());
                }
                return;
            }
            for child in fields.values() {
                produced_references(child, found);
            }
        }
        Value::Array(items) => {
            for child in items {
                produced_references(child, found);
            }
        }
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
    }
}

#[trace("TC-053", "FR-009-AC-9", "IT-003")]
#[test]
fn it_003_every_named_producer_reference_has_one_readable_artifact() {
    let report = portfolio();
    let mut named = Vec::new();
    for part in ["plan", "results", "assessment"] {
        produced_references(&report[part], &mut named);
    }
    let emitted = artifacts(&report);
    assert_eq!(emitted.len(), named.len());
    for reference in &named {
        assert_eq!(
            emitted
                .iter()
                .filter(|(candidate, _)| candidate == reference)
                .count(),
            1,
            "one artifact for {reference}"
        );
    }
    for (reference, payload) in &emitted {
        read(reference, reference, payload).expect("strict consumption");
    }
    for role in PRODUCED {
        artifact_of(&report, role);
    }
}

#[trace("TC-053", "FR-016-AC-5", "IT-003")]
#[test]
fn it_003_sc_01_substitutions_of_each_produced_role_refuse() {
    let report = portfolio();
    let disposition = (
        json!({
            "wireVersion": "ix.shared-reference/2-draft",
            "kind": "artifact",
            "value": {
                "refVersion": "ix.artifact-ref/3-draft", "kind": "review-disposition",
                "authority": "ix.verification.test", "identity": "disposition:it-003",
                "wire": {"identity": WIRE, "version": "1"},
                "language": null, "semanticProfile": null, "requiredFeatures": [],
            }
        }),
        "caller-supplied disposition".to_owned(),
    );
    let mut cases = PRODUCED
        .iter()
        .map(|role| artifact_of(&report, role))
        .collect::<Vec<_>>();
    cases.push(disposition);
    for (reference, payload) in cases {
        let role = reference["value"]["kind"].as_str().expect("role");
        validate_shared_reference_v2(&reference).expect("published shape");
        read(&reference, &reference, &payload).expect("designated role");

        let others = PRODUCED
            .iter()
            .copied()
            .chain([
                "review-disposition",
                "generated-artifact",
                "unselected-role",
            ])
            .filter(|other| *other != role);
        for other in others {
            let mut substituted = reference.clone();
            substituted["value"]["kind"] = json!(other);
            validate_shared_reference_v2(&substituted).expect("structurally valid role");
            assert_eq!(
                refusal(&substituted, &reference, &payload),
                VerificationErrorCode::WrongArtifactRole
            );
        }

        let mut empty = reference.clone();
        empty["value"]["kind"] = json!("");
        let mut extra = reference.clone();
        extra["value"]["digest"] = json!("sha256:0");
        let mut omitted = reference.clone();
        omitted["value"]
            .as_object_mut()
            .expect("artifact")
            .remove("language");
        for invalid in [empty, extra, omitted] {
            validate_shared_reference_v2(&invalid).expect_err("invalid shape");
            read(&invalid, &reference, &payload).expect_err("invalid shape");
        }

        for pointer in ["/wireVersion", "/value/refVersion"] {
            let mut versioned = reference.clone();
            *versioned.pointer_mut(pointer).expect("version") = json!("ix.unsupported/1");
            assert_eq!(
                refusal(&versioned, &reference, &payload),
                VerificationErrorCode::UnsupportedReferenceVersion
            );
        }
        for (pointer, expected) in [
            ("/value/authority", VerificationErrorCode::IdentityMismatch),
            ("/value/identity", VerificationErrorCode::IdentityMismatch),
            (
                "/value/wire/identity",
                VerificationErrorCode::UnsupportedReferenceVersion,
            ),
            (
                "/value/wire/version",
                VerificationErrorCode::UnsupportedReferenceVersion,
            ),
        ] {
            let mut mutated = reference.clone();
            *mutated.pointer_mut(pointer).expect("member") = json!("substituted");
            assert_eq!(refusal(&mutated, &reference, &payload), expected);
        }

        let text = serde_json::to_string(&reference).expect("wire text");
        let duplicate = format!("{{\"\\u0077ireVersion\":\"x\",{}", &text[1..]);
        assert_eq!(
            reader()
                .read(duplicate.as_bytes(), &expectation(&reference, &payload))
                .expect_err("duplicate member")
                .code(),
            VerificationErrorCode::InvalidWire
        );
    }
}

#[trace("TC-053", "FR-016-AC-4", "FR-016-AC-8", "IT-003")]
#[test]
fn it_003_sc_03_features_match_in_any_order_and_substituted_bytes_refuse() {
    let report = portfolio();
    for role in PRODUCED {
        let (reference, payload) = artifact_of(&report, role);
        let mut selected = reference.clone();
        selected["value"]["requiredFeatures"] = json!(["a", "b"]);
        let mut reordered = reference.clone();
        reordered["value"]["requiredFeatures"] = json!(["b", "a"]);
        read(&reordered, &selected, &payload).expect("reordered features");

        let mut reader = reader();
        let wire = serde_json::to_vec(&reference).expect("wire input");
        reader
            .read(&wire, &expectation(&reference, &payload))
            .expect("first observation");
        let substituted = format!("{payload} substituted");
        assert_eq!(
            reader
                .read(&wire, &expectation(&reference, &substituted))
                .expect_err("substituted bytes")
                .code(),
            VerificationErrorCode::IdentityContentConflict
        );
    }
}

#[trace("TC-053", "FR-016-AC-2", "FR-016-AC-4", "IT-003")]
#[test]
fn it_003_sc_03_semantic_projection_of_an_emitted_reference() {
    let report = portfolio();
    let (mut artifact, payload) = artifact_of(&report, "trace");
    let semantic_of = |artifact: &Value| {
        json!({
            "wireVersion": artifact["wireVersion"],
            "kind": "semantic",
            "value": {
                "artifact": artifact["value"],
                "language": artifact["value"]["language"],
                "semanticProfile": artifact["value"]["semanticProfile"],
                "requiredFeatures": artifact["value"]["requiredFeatures"],
            }
        })
    };
    let read_semantic = |presented: &Value, selected: &Value| {
        let reference: ArtifactRef =
            serde_json::from_value(selected["value"].clone()).expect("selected reference");
        reader().read(
            &serde_json::to_vec(presented).expect("wire input"),
            &ReferenceExpectation::Semantic(ArtifactExpectation {
                reference,
                bytes: Some(payload.as_bytes().to_vec()),
            }),
        )
    };
    let semantic_refusal = |presented: &Value, selected: &Value| {
        read_semantic(presented, selected)
            .expect_err("projection must refuse")
            .code()
    };

    // A second wire version the reader supports is still another reference.
    let mut other_wire = artifact.clone();
    other_wire["value"]["wire"]["version"] = json!("2");
    assert_eq!(
        refusal(&other_wire, &artifact, &payload),
        VerificationErrorCode::IdentityMismatch
    );

    // Required features are only meaningful under a language and a profile.
    artifact["value"]["language"] = json!({"identity": "language", "edition": "1"});
    artifact["value"]["semanticProfile"] = json!({"identity": "profile", "version": "1"});
    artifact["value"]["requiredFeatures"] = json!(["a", "b"]);
    let projection = semantic_of(&artifact);
    read_semantic(&projection, &artifact).expect("projection of an emitted reference");
    assert_eq!(
        semantic_refusal(&artifact, &artifact),
        VerificationErrorCode::IdentityMismatch
    );
    assert_eq!(
        refusal(&projection, &artifact, &payload),
        VerificationErrorCode::IdentityMismatch
    );

    let mut changed = artifact.clone();
    changed["value"]["requiredFeatures"] = json!(["a"]);
    assert_eq!(
        refusal(&changed, &artifact, &payload),
        VerificationErrorCode::IdentityMismatch
    );
    let mut duplicate = artifact.clone();
    duplicate["value"]["requiredFeatures"] = json!(["a", "a"]);
    assert_eq!(
        refusal(&duplicate, &artifact, &payload),
        VerificationErrorCode::InvalidWire
    );
    let mut unknown = artifact.clone();
    unknown["value"]["requiredFeatures"] = json!(["unknown"]);
    assert_eq!(
        refusal(&unknown, &unknown, &payload),
        VerificationErrorCode::UnknownRequiredFeature
    );
    assert_eq!(
        semantic_refusal(&semantic_of(&unknown), &unknown),
        VerificationErrorCode::UnknownRequiredFeature
    );

    for (member, replacement) in [
        ("requiredFeatures", json!(["a"])),
        ("requiredFeatures", json!(["a", "a"])),
        ("language", Value::Null),
        (
            "semanticProfile",
            json!({"identity": "profile", "version": "2"}),
        ),
    ] {
        let mut mismatched = projection.clone();
        mismatched["value"][member] = replacement;
        assert_eq!(
            semantic_refusal(&mismatched, &artifact),
            VerificationErrorCode::InvalidWire,
            "{member}"
        );
    }
}

#[trace("TC-053", "FR-017-AC-1", "FR-017-AC-2", "IT-003")]
#[test]
fn it_003_assessment_accepts_producer_contributions_only_with_their_proofs() {
    let report = portfolio();
    for result in report["results"].as_array().expect("results") {
        let decided = matches!(
            result["logical"]["outcome"].as_str(),
            Some("satisfied" | "violated")
        );
        let contributions = result["oracleContributions"]
            .as_array()
            .expect("contributions");
        assert_eq!(contributions.is_empty(), !decided);
    }
    let mut inventory = report["plan"]["inventory"].clone();
    for property in inventory.as_array_mut().expect("inventory") {
        property
            .as_object_mut()
            .expect("property")
            .remove("classification");
    }
    let packet = json!({
        "inventory": inventory, "results": report["results"], "asOf": PRODUCED_AT,
    });
    let assessed = assess_evidence(&packet, &proofs(&report)).expect("assessment");
    assert_eq!(assessed, report["assessment"]);
    assess_evidence(&packet, &[]).expect_err("contributions without proofs");
}

#[trace("TC-053", "FR-009-AC-10")]
#[test]
fn it_003_shared_and_derived_portfolio_results_are_correlated() {
    let report = portfolio();
    let fault_oracle = &report["results"][3]["oracleContributions"][0]["oracleRef"];
    let bound = report["plan"]["tasks"]
        .as_array()
        .expect("tasks")
        .iter()
        .find_map(|task| task["input"].get("mitigationOracleRef"))
        .expect("bound mitigation oracle");
    assert_eq!(fault_oracle, bound);
    let findings = report["assessment"]["oracleDependenceFindings"]
        .as_array()
        .expect("findings");
    assert!(
        findings.iter().any(|finding| {
            let members = finding["members"].as_array().expect("members");
            [
                "RESULT-LOCAL-UNIT",
                "RESULT-LOCAL-FAULT",
                "RESULT-LOCAL-TRACE",
            ]
            .iter()
            .all(|result| members.iter().any(|member| member["resultId"] == *result))
        }),
        "{findings:?}"
    );
}

#[trace("TC-053", "FR-009-AC-7", "FR-009-AC-8", "FR-009-AC-11")]
#[test]
fn it_003_fault_and_trace_results_follow_the_executed_checks() {
    let events = |report: &Value| {
        let payload = artifact_of(report, "trace").1;
        serde_json::from_str::<Value>(&payload).expect("trace payload")["events"]
            .as_array()
            .expect("events")
            .clone()
    };
    let report = portfolio();
    for index in [3, 4] {
        assert_eq!(report["results"][index]["logical"]["outcome"], "satisfied");
    }
    let checks = events(&report);
    assert_eq!(
        checks
            .iter()
            .map(|event| event["check"].as_str().expect("check"))
            .collect::<Vec<_>>(),
        [
            "catalog-parity",
            "catalog-permutation",
            "injected-fault-detection"
        ]
    );
    assert!(checks.iter().all(|event| event["passed"] == true));

    let fault: Value =
        serde_json::from_str(&artifact_of(&report, "fault-model").1).expect("fault model");
    let target = fault["techniqueId"].as_str().expect("target").to_owned();
    let lost = run_bounded_portfolio_with_adapter("it-003", PRODUCED_AT, &catalog(), |value| {
        let mut adapted = adapt_quoin_catalog(value)?;
        adapted["techniques"]
            .as_array_mut()
            .expect("techniques")
            .retain(|technique| technique["techniqueId"] != target.as_str());
        Ok(adapted)
    })
    .expect("portfolio without the fault target");
    assert_eq!(lost["results"][3]["execution"]["status"], "failed");
    assert_eq!(lost["results"][3]["logical"]["outcome"], "not-evaluated");
    assert_eq!(lost["results"][4]["logical"]["outcome"], "not-evaluated");
    assert!(!fault_task_allowed(&lost));
    assert!(fault_task_allowed(&report));

    // The policy is current through `validUntil` itself.
    let at_limit = run_bounded_portfolio("it-003", "2027-01-23T00:00:00Z", &catalog())
        .expect("portfolio at the policy limit");
    assert_eq!(at_limit["plan"]["policyRef"]["freshness"], "current");
    assert!(fault_task_allowed(&at_limit));

    // One second later it has expired, so the plan blocks the fault task.
    let stale = run_bounded_portfolio("it-003", "2027-01-23T00:00:01Z", &catalog())
        .expect("stale policy portfolio");
    assert_eq!(stale["plan"]["policyRef"]["freshness"], "stale");
    assert!(!fault_task_allowed(&stale));
    assert_eq!(stale["results"][3]["execution"]["status"], "not-run");
    assert_eq!(stale["results"][3]["logical"]["outcome"], "not-evaluated");
    assert_eq!(stale["results"][4]["logical"]["outcome"], "not-evaluated");
    assert_eq!(events(&stale)[2]["execution"], "not-run");

    let failed = run_bounded_portfolio_with_adapter("it-003", PRODUCED_AT, &catalog(), |_| {
        Err(VerificationError::new(
            VerificationErrorCode::InvalidInput,
            "injected adapter failure",
        ))
    })
    .expect("failed portfolio");
    assert_eq!(failed["results"][4]["logical"]["outcome"], "not-evaluated");
    assert!(events(&failed).iter().all(|event| event["passed"] == false));
}

fn fault_task_allowed(report: &Value) -> bool {
    report["plan"]["tasks"]
        .as_array()
        .expect("tasks")
        .iter()
        .find(|task| task["kind"] == "verification" && task["input"]["kind"] == "fault")
        .expect("fault task")["invocationAllowed"]
        == true
}

fn round_trip<T: DeserializeOwned + Serialize>(value: &Value) {
    let typed: T = serde_json::from_value(value.clone()).expect("generated type");
    assert_eq!(serde_json::to_value(typed).expect("serialize"), *value);
}

fn refuses<T: DeserializeOwned>(value: &Value) {
    assert!(
        serde_json::from_value::<T>(value.clone()).is_err(),
        "{value}"
    );
}

fn without(value: &Value, pointer: &str, member: &str) -> Value {
    let mut changed = value.clone();
    changed
        .pointer_mut(pointer)
        .and_then(Value::as_object_mut)
        .expect("object")
        .remove(member)
        .expect("member");
    changed
}

fn former_shape(value: &Value, pointer: &str) -> Value {
    let mut changed = value.clone();
    let artifact = changed
        .pointer_mut(pointer)
        .and_then(Value::as_object_mut)
        .expect("artifact");
    artifact.insert("revision".into(), json!({"namespace": "n", "value": "r1"}));
    artifact.insert("digest".into(), json!("sha256:0"));
    changed
}

#[trace("TC-053", "IT-003")]
#[test]
fn it_003_sc_04_explicit_nulls_and_empty_features_survive_generated_types() {
    type Standalone = wire_v2::SharedArtifactAndSemanticReferenceAmendmentStructuralValidationOnly;
    let report = portfolio();
    let (artifact, _) = artifact_of(&report, "trace");
    let semantic = json!({
        "wireVersion": "ix.shared-reference/2-draft",
        "kind": "semantic",
        "value": {
            "artifact": artifact["value"],
            "language": null, "semanticProfile": null, "requiredFeatures": [],
        }
    });
    round_trip::<Standalone>(&artifact);
    round_trip::<Standalone>(&semantic);
    round_trip::<wire::SharedArtifactEnvelope>(&artifact);
    round_trip::<wire::ArtifactRef>(&artifact["value"]);
    round_trip::<wire::SemanticRef>(&semantic["value"]);
    for member in ["language", "semanticProfile"] {
        refuses::<Standalone>(&without(&artifact, "/value", member));
        refuses::<Standalone>(&without(&semantic, "/value", member));
        refuses::<Standalone>(&without(&semantic, "/value/artifact", member));
        refuses::<wire::SharedArtifactEnvelope>(&without(&artifact, "/value", member));
        refuses::<wire::ArtifactRef>(&without(&artifact["value"], "", member));
        refuses::<wire::SemanticRef>(&without(&semantic["value"], "", member));
    }

    let input = &report["plan"];
    let result = &report["results"][0];
    validate_plan_value(input).expect("input root with explicit nulls");
    validate_contract(result.clone()).expect("result root with explicit nulls");
    for member in ["language", "semanticProfile"] {
        validate_plan_value(&without(input, "/inventory/0/propertyRef/value", member))
            .expect_err("input root omitting a nullable member");
        validate_contract(without(result, "/propertyRef/value", member))
            .expect_err("result root omitting a nullable member");
    }
    validate_plan_value(&former_shape(input, "/inventory/0/propertyRef/value"))
        .expect_err("former input shape");
    validate_contract(former_shape(result, "/propertyRef/value")).expect_err("former result shape");
}

#[cfg(target_os = "linux")]
fn replace_review_procedure(value: &mut Value, procedure: &Value) {
    if value["value"]["kind"] == "review-procedure" {
        *value = procedure.clone();
        return;
    }
    match value {
        Value::Object(fields) => {
            for child in fields.values_mut() {
                replace_review_procedure(child, procedure);
            }
        }
        Value::Array(items) => {
            for child in items {
                replace_review_procedure(child, procedure);
            }
        }
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
    }
}

/// Every decided result of a parser run cites an observation of its own outcome.
#[cfg(target_os = "linux")]
fn assert_run_observations(core: &Value, observed: &[Value]) {
    let mut run_reader = SharedReferenceReader::new(ReferenceSupport {
        wire_versions: BTreeMap::from([(RUN_WIRE.to_owned(), BTreeSet::from(["1".to_owned()]))]),
        ..ReferenceSupport::default()
    });
    for artifact in observed {
        let reference = &artifact["reference"];
        let payload = artifact["payload"].as_str().expect("payload");
        run_reader
            .read(
                &serde_json::to_vec(reference).expect("wire input"),
                &expectation(reference, payload),
            )
            .expect("run reference and payload");
    }
    let results = core["results"].as_array().expect("results");
    for (result, outcome) in results.iter().zip(["satisfied", "satisfied", "violated"]) {
        assert_eq!(result["logical"]["outcome"], outcome);
        let observation = &result["oracleContributions"][0]["observationRef"];
        let artifact = observed
            .iter()
            .find(|artifact| artifact["reference"] == *observation)
            .expect("observation produced by this run");
        let payload: Value = serde_json::from_str(artifact["payload"].as_str().expect("payload"))
            .expect("observation payload");
        for member in [
            "resultId",
            "execution",
            "logical",
            "participation",
            "nativeArtifacts",
        ] {
            assert_eq!(payload[member], result[member], "{member}");
        }
    }
}

/// The real report assembler over a native parser run. The report names the
/// portfolio's review procedure and the oracles and observations of that run.
#[cfg(target_os = "linux")]
#[trace("TC-053", "FR-019-AC-8", "FR-017-AC-1", "FR-017-AC-2", "IT-003")]
#[test]
fn it_003_sc_03_report_binds_producer_references_and_the_external_disposition() {
    use filament_verification::report::{DispositionInput, assemble_portfolio_report};
    use native_fixture::{Candidate, collect, measured_report_core, request};

    const REVIEWER: &str = "agent-ix-verification-owner";
    let report = portfolio();
    let (procedure, procedure_payload) = artifact_of(&report, "review-procedure");
    let validated_procedure =
        read(&procedure, &procedure, &procedure_payload).expect("emitted procedure");
    let references = proofs(&report);

    let candidate = Candidate::new();
    let (mut request, _) = request(&candidate, "fixture:formatted");
    replace_review_procedure(&mut request.plan, &procedure);
    request.observe_run = true;
    let measured = collect(&candidate.executor(), &request, &references);
    let core = measured_report_core(&measured);
    let mut named = Vec::new();
    produced_references(&core, &mut named);
    let observed = measured.run_artifacts();
    assert_run_observations(&core, observed);
    let emitted = artifacts(&report);
    assert_ne!(named.len(), 0);
    for reference in &named {
        assert!(
            emitted.iter().any(|(candidate, _)| candidate == reference)
                || observed
                    .iter()
                    .any(|artifact| artifact["reference"] == *reference),
            "report names a reference no producer emitted: {reference}"
        );
    }

    let assemble = |dispositions: &[DispositionInput<'_>]| {
        assemble_portfolio_report(
            &core,
            &measured,
            &references,
            &procedure,
            &validated_procedure,
            REVIEWER,
            dispositions,
        )
    };
    let incomplete = assemble(&[]).expect("incomplete report");
    assert_eq!(incomplete["status"], "incomplete");

    // The caller authors the disposition (FR-021); no producer emits it.
    let payload = serde_json::to_string(&json!({
        "schemaVersion": "filament-verification.vp04-disposition/v1",
        "dispositionId": "IT-003-accept",
        "coreDigest": incomplete["coreDigest"],
        "reviewer": REVIEWER,
        "procedureRef": procedure,
        "observedAt": "2026-09-09T20:00:00Z",
        "value": "accept",
    }))
    .expect("disposition payload");
    let mut reference = procedure.clone();
    reference["value"]["kind"] = json!("review-disposition");
    reference["value"]["identity"] = json!("disposition:it-003");
    let validated = read(&reference, &reference, &payload).expect("external disposition");
    let finalized = assemble(&[DispositionInput {
        reference: &reference,
        validated_reference: &validated,
        bytes: payload.as_bytes(),
    }])
    .expect("exact disposition");
    assert_eq!(finalized["status"], "final");
    assert_eq!(finalized["dispositionRef"], reference);

    let substituted = payload.replace("\"accept\"", "\"reject\"");
    assert_eq!(
        assemble(&[DispositionInput {
            reference: &reference,
            validated_reference: &validated,
            bytes: substituted.as_bytes(),
        }])
        .expect_err("substituted bytes under the same reference")
        .code(),
        VerificationErrorCode::InvalidReportDigest
    );
}
