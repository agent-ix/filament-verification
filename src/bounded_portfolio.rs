// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Bounded local portfolio execution and self-reporting (FR-009).

use std::time::Instant;

use ix_trace_rs::implements;
use serde_json::{Map, Value, json};

use crate::catalog::{adapt_quoin_catalog, by_technique_id};
use crate::contracts::{
    VerificationError, VerificationErrorCode, contract_version, jcs_equal, jcs_sha256,
    validate_schema_definition,
};
use crate::evidence::assess_evidence;
use crate::planner::{build_verification_plan, verification_task_id};
use crate::shared_reference::{
    ARTIFACT_VERSION, ArtifactExpectation, ArtifactRef, ENVELOPE_VERSION, ReferenceExpectation,
    ReferenceSupport, SharedReferenceReader, ValidatedSharedReference,
};
use crate::value::{arrays_field, field, string_field};

const PROFILE: &str = "filament-verification/local-catalog-portfolio-v1";
const PLAN_ID: &str = "PLAN-LOCAL-CATALOG-PORTFOLIO";
const PRODUCER: &str = "filament-verification-local-portfolio";
const ADAPTER: &str = "native-rust";
const MANUAL_PROCEDURE: &str =
    "A human owner decides whether the provisional boundary is accepted.";
const FAULT_PROPERTY: &str = "LOCAL-CATALOG-FAULT";
const FAULT_SITE: &str = "catalog adapter output";
const CLOCK_PROFILE: &str = "event-indexed";
const TRACE_COMPLETION: &str = "every executed portfolio check is recorded in order";
/// The oracle that decides parity and that the fault property binds.
const PARITY_ORACLE: &str = "oracle:catalog-parity-check";
const FAULT_PREREQUISITES: [(&str, &str); 3] = [
    ("environment-authorization", "non-production-fault-scope"),
    ("injection-binding", "confirmed-injection-site"),
    ("observation-binding", "independent-effect-observation"),
];
const PRODUCED_ROLES: [&str; 5] = [
    "review-procedure",
    "oracle",
    "observation",
    "fault-model",
    "trace",
];
const ORACLE_SOURCE: &str = include_str!("bounded_portfolio.rs");
const SELECTIONS: [(&str, &str, &str); 5] = [
    ("LOCAL-CATALOG-PARITY", "unit-testing", "required"),
    (
        "LOCAL-CATALOG-PERMUTATION",
        "metamorphic-testing",
        "recommended",
    ),
    ("LOCAL-HUMAN-REVIEW", "inspection", "required"),
    ("LOCAL-CATALOG-FAULT", "fault-injection", "required"),
    ("LOCAL-CHECK-TRACE", "runtime-monitoring", "recommended"),
];

/// Envelopes paired with the exact payload text the strict reader accepts.
type RetainedArtifacts = Vec<(Value, String)>;

/// Runs the local bounded portfolio at an explicit source revision and timestamp.
///
/// # Errors
/// Returns an input, schema, planning, or result-validation error. Technique
/// execution failures are retained in the returned report.
pub fn run_bounded_portfolio(
    source_revision: &str,
    produced_at: &str,
    catalog: &Value,
) -> Result<Value, VerificationError> {
    run_bounded_portfolio_with_adapter(source_revision, produced_at, catalog, adapt_quoin_catalog)
}

/// Runs the portfolio with an injected adapter for adverse-path verification.
///
/// # Errors
/// Returns an input, schema, planning, or result-validation error. Adapter
/// failures during a technique are retained as failed result records.
pub fn run_bounded_portfolio_with_adapter<F>(
    source_revision: &str,
    produced_at: &str,
    catalog: &Value,
    adapter: F,
) -> Result<Value, VerificationError>
where
    F: Fn(&Value) -> Result<Value, VerificationError>,
{
    run_portfolio(
        source_revision,
        produced_at,
        catalog,
        &selection_policy(source_revision),
        adapter,
    )
    .map(|(report, _)| report)
}

/// The report together with the proofs its published plan was built from.
fn run_portfolio<F>(
    source_revision: &str,
    produced_at: &str,
    catalog: &Value,
    policy: &Value,
    adapter: F,
) -> Result<(Value, Vec<ValidatedSharedReference>), VerificationError>
where
    F: Fn(&Value) -> Result<Value, VerificationError>,
{
    let source_digest = validate_portfolio_inputs(source_revision, produced_at, catalog)?;
    let target = fault_target(catalog)?;
    let target_present = target
        .as_deref()
        .is_some_and(|target| adapter_output_holds(catalog, &adapter, target));
    let fault_model = fault_model_payload(target.as_deref())?;
    let (properties, run_ref) = build_properties(source_revision, &source_digest)?;
    let plan_over = |planned: &[Value], trace: Option<&str>| {
        build_portfolio_plan(
            policy,
            produced_at,
            planned,
            catalog,
            &fault_model,
            target_present,
            trace,
        )
    };
    // The gate is read before any check runs, so no trace exists for it yet.
    let fault_gate = properties
        .iter()
        .filter(|property| property["propertyId"] == FAULT_PROPERTY)
        .cloned()
        .collect::<Vec<_>>();
    let fault_permitted = fault_task_permitted(&plan_over(&fault_gate, None)?.0)?;

    let mut log = CheckLog::default();
    let parity = log.run("catalog-parity", || check_catalog_parity(catalog, &adapter));
    let permutation = log.run("catalog-permutation", || {
        check_permutation_invariance(catalog, &adapter)
    });
    let fault = match target.as_deref().filter(|_| target_present) {
        Some(_) if !fault_permitted => log.skip(
            "injected-fault-detection",
            "the plan does not permit the fault task",
        ),
        Some(target) => log.run("injected-fault-detection", || {
            check_fault_detection(catalog, &adapter, target)
        }),
        None => log.run("injected-fault-detection", || Err(fault_not_injected())),
    };
    let trace = observe(|| check_trace_complete(&log));
    let (plan, plan_references, mut retained) =
        plan_over(&properties, Some(&trace_payload(&log)?))?;
    let mut results = build_results(
        &properties,
        produced_at,
        source_revision,
        &run_ref,
        [&parity, &permutation, &fault, &trace],
    )?;
    declare_dependence(&mut results, source_revision)?;
    for result in &results {
        validate_schema_definition("TechniqueResult", result)?;
    }
    let (evidence_references, result_artifacts) = validate_portfolio_result_references(&results)?;
    retained.extend(result_artifacts);
    let assessment = assess_evidence(
        &json!({"inventory": properties, "results": results, "asOf": produced_at}),
        &evidence_references,
    )?;
    let report = json!({
        "schemaVersion": "filament-verification/local-portfolio-report/v1",
        "claimLimit": "Actual local adapter checks and one injected in-process adapter fault only; no external method, parser, external fault tool, or human review is claimed.",
        "sourceRevision": source_revision, "producedAt": produced_at,
        "setupEffort": {"kind": "one-time", "measuredSeparatelyIn": "docs/evaluation-report.md"},
        "runEffort": {"unitMilliseconds": parity.elapsed_milliseconds, "metamorphicMilliseconds": permutation.elapsed_milliseconds, "faultMilliseconds": fault.elapsed_milliseconds, "manual": "pending verification-owner"},
        "plan": plan, "results": results, "assessment": assessment,
        "artifacts": produced_artifacts(retained),
    });
    Ok((report, plan_references))
}

/// Checks in the order they finished.
#[derive(Default)]
struct CheckLog {
    entries: Vec<(&'static str, &'static str, bool)>,
}

impl CheckLog {
    fn run<F>(&mut self, check: &'static str, run: F) -> Observation
    where
        F: FnOnce() -> Result<(bool, String), VerificationError>,
    {
        self.record(check, observe(run))
    }

    fn skip(&mut self, check: &'static str, reason: &str) -> Observation {
        self.record(
            check,
            Observation {
                execution_status: "not-run",
                passed: false,
                detail: reason.to_owned(),
                elapsed_milliseconds: 0.0,
            },
        )
    }

    fn record(&mut self, check: &'static str, observation: Observation) -> Observation {
        self.entries
            .push((check, observation.execution_status, observation.passed));
        observation
    }
}

fn adapter_output_holds<F>(catalog: &Value, adapter: &F, target: &str) -> bool
where
    F: Fn(&Value) -> Result<Value, VerificationError>,
{
    adapter(catalog).is_ok_and(|output| {
        output["techniques"].as_array().is_some_and(|techniques| {
            techniques
                .iter()
                .any(|technique| technique["techniqueId"] == target)
        })
    })
}

fn fault_task_permitted(plan: &Value) -> Result<bool, VerificationError> {
    let task_id = verification_task_id(FAULT_PROPERTY, "fault-injection");
    Ok(arrays_field(plan, "tasks", "portfolio plan")?
        .iter()
        .any(|task| task["taskId"] == task_id.as_str() && task["invocationAllowed"] == true))
}

/// Replaces the per-result default where results share an oracle or derive from
/// each other.
#[implements("FR-009-AC-10")]
fn declare_dependence(results: &mut [Value], revision: &str) -> Result<(), VerificationError> {
    for result in results.iter_mut() {
        let checks_parity =
            result["resultId"] == "RESULT-LOCAL-UNIT" || result["resultId"] == "RESULT-LOCAL-FAULT";
        if checks_parity
            && let Some(primary) = result
                .pointer_mut("/oracleContributions/0")
                .and_then(Value::as_object_mut)
        {
            primary.insert(
                "oracleRef".to_owned(),
                artifact_ref("oracle", PARITY_ORACLE, revision),
            );
            primary.insert("relation".to_owned(), json!("shared"));
            primary.insert(
                "dependenceGroupId".to_owned(),
                json!("catalog-parity-check"),
            );
        }
        if result["resultId"] == "RESULT-LOCAL-TRACE"
            && let Some(primary) = result.pointer("/oracleContributions/0").cloned()
        {
            let derived = [
                ("from-parity", "RESULT-LOCAL-UNIT"),
                ("from-permutation", "RESULT-LOCAL-METAMORPHIC"),
                ("from-fault", "RESULT-LOCAL-FAULT"),
            ]
            .map(|(contribution_id, source)| {
                json!({
                    "contributionId": contribution_id,
                    "oracleRef": primary["oracleRef"],
                    "observationRef": primary["observationRef"],
                    "relation": "derived",
                    "derivedFrom": {"resultId": source, "contributionId": "primary"},
                })
            });
            object_mut(result)?.insert("oracleContributions".to_owned(), json!(derived));
        }
    }
    Ok(())
}

/// One entry per distinct reference of a role this portfolio produces.
#[implements("FR-009-AC-9")]
fn produced_artifacts(retained: RetainedArtifacts) -> Vec<Value> {
    let mut artifacts: Vec<(Value, String)> = Vec::new();
    for (reference, payload) in retained {
        let produced = reference["value"]["kind"]
            .as_str()
            .is_some_and(|role| PRODUCED_ROLES.contains(&role));
        if produced && !artifacts.iter().any(|(known, _)| *known == reference) {
            artifacts.push((reference, payload));
        }
    }
    artifacts
        .into_iter()
        .map(|(reference, payload)| json!({"reference": reference, "payload": payload}))
        .collect()
}

fn validate_portfolio_inputs(
    source_revision: &str,
    produced_at: &str,
    catalog: &Value,
) -> Result<String, VerificationError> {
    if source_revision.is_empty() {
        return Err(VerificationError::new(
            VerificationErrorCode::InvalidInput,
            "source revision must not be empty",
        ));
    }
    chrono::DateTime::parse_from_rfc3339(produced_at).map_err(|error| {
        VerificationError::new(VerificationErrorCode::InvalidTimestamp, error.to_string())
            .with_context("field", "producedAt")
    })?;
    validate_schema_definition("QuoinCatalogFixture", catalog)?;
    let source = field(catalog, "source", "catalog snapshot")?;
    jcs_sha256(&json!({
        "sourceRevision": source_revision,
        "catalogRevision": string_field(source, "quoinRevision", "catalog source")?,
        "moduleRevision": string_field(source, "moduleRevision", "catalog source")?,
        "catalog": field(catalog, "catalog", "catalog snapshot")?,
    }))
}

fn artifact_ref(kind: &str, identity: &str, revision: &str) -> Value {
    json!({
        "wireVersion": ENVELOPE_VERSION,
        "kind": "artifact",
        "value": {
            "refVersion": ARTIFACT_VERSION,
            "kind": kind,
            "authority": "github.com/agent-ix/filament-verification",
            "identity": format!("{identity}@{revision}"),
            "wire": {"identity": PROFILE, "version": "1"},
            "language": null,
            "semanticProfile": null,
            "requiredFeatures": [],
        },
    })
}

fn build_properties(
    source_revision: &str,
    source_digest: &str,
) -> Result<(Vec<Value>, Value), VerificationError> {
    let subject_ref = artifact_ref(
        "source",
        "repository:filament-verification",
        source_revision,
    );
    let run_ref = artifact_ref(
        "run-artifact",
        "run:local-catalog-portfolio",
        source_revision,
    );
    let common = |property_id: &str, property_ref: &str, binding_refs: Vec<Value>, input: Value| {
        json!({
            "propertyId": property_id, "propertyRef": artifact_ref("property", property_ref, source_revision),
            "subjectRefs": [subject_ref], "profile": PROFILE, "bindingRefs": binding_refs,
            "dependencyClosure": source_digest,
            "executionScope": {"repository": "agent-ix/filament-verification", "revision": source_revision, "paths": ["src/catalog.rs", "fixtures/quoin-catalog-export.json"]},
            "freshness": {"maxAgeSeconds": 2_592_000}, "input": input,
        })
    };
    let mut properties = vec![
        common(
            "LOCAL-CATALOG-PARITY",
            "property:quoin-catalog-field-parity",
            vec![artifact_ref(
                "binding",
                "binding:pinned-quoin-catalog-export",
                source_revision,
            )],
            json!({
                "kind": "state", "snapshotRef": artifact_ref("snapshot", "snapshot:pinned-quoin-catalog", source_revision), "property": "all pinned method IDs and fields survive adaptation",
            }),
        ),
        common(
            "LOCAL-CATALOG-PERMUTATION",
            "property:catalog-permutation-invariance",
            vec![artifact_ref(
                "binding",
                "binding:catalog-adapter",
                source_revision,
            )],
            json!({
                "kind": "relational", "leftSubject": "catalog:original-order", "rightSubject": "catalog:permuted-order", "relation": "adapted technique registry is bytewise equal",
            }),
        ),
        common(
            "LOCAL-HUMAN-REVIEW",
            "property:e02-boundary-human-review",
            Vec::new(),
            json!({
                "kind": "manual",
                "reviewProcedureRef": artifact_ref("review-procedure", "procedure:e02-boundary-review", source_revision),
                "requiredDisposition": ["accept", "revise", "reject"],
            }),
        ),
        common(
            "LOCAL-CATALOG-FAULT",
            "property:injected-adapter-fault-detection",
            vec![artifact_ref(
                "binding",
                "binding:catalog-adapter",
                source_revision,
            )],
            json!({
                "kind": "fault",
                "faultModelRef": artifact_ref("fault-model", "fault-model:omit-adapted-technique", source_revision),
                "mitigationOracleRef": artifact_ref("oracle", PARITY_ORACLE, source_revision),
                "requestedInjectionSite": FAULT_SITE,
            }),
        ),
        common(
            "LOCAL-CHECK-TRACE",
            "property:portfolio-check-trace",
            vec![artifact_ref(
                "binding",
                "binding:catalog-adapter",
                source_revision,
            )],
            json!({
                "kind": "trace",
                "traceRef": artifact_ref("trace", "trace:local-catalog-portfolio", source_revision),
                "clockProfile": CLOCK_PROFILE,
                "completion": TRACE_COMPLETION,
            }),
        ),
    ];
    for (property, (_, technique, _)) in properties.iter_mut().zip(SELECTIONS) {
        object_mut(property)?.insert(
            "techniqueId".to_owned(),
            Value::String(technique.to_owned()),
        );
        let property_id = string_field(property, "propertyId", "property")?.to_owned();
        object_mut(property)?.insert(
            "resultBinding".to_owned(),
            result_binding(&property_id, technique, &run_ref),
        );
    }
    Ok((properties, run_ref))
}

/// The selection policy, fixed by the source revision (FR-009).
fn selection_policy(source_revision: &str) -> Value {
    json!({
        "contractVersion": contract_version(), "kind": "SelectionPolicy", "policyId": "POLICY-LOCAL-CATALOG-PORTFOLIO", "version": "2",
        "sourceRef": artifact_ref("source", "policy:local-catalog-portfolio", source_revision),
        "provenance": {"kind": "project-authored", "standardDerived": false, "rights": "AGPL-3.0-or-later"},
        "rules": [
            {"ruleId": "fixed-parity", "priority": "required", "explanation": "Compare every field with the pinned existing behavior."},
            {"ruleId": "permutation-invariance", "priority": "recommended", "explanation": "Compare related executions under input-order changes."},
            {"ruleId": "human-boundary-review", "priority": "required", "explanation": MANUAL_PROCEDURE},
            {"ruleId": "injected-fault-detection", "priority": "required", "explanation": "Require the parity check to detect one injected adapter fault."},
            {"ruleId": "check-trace", "priority": "recommended", "explanation": "Retain the ordered checks this run executed."},
        ],
    })
}

fn build_portfolio_plan(
    policy: &Value,
    produced_at: &str,
    properties: &[Value],
    catalog: &Value,
    fault_model: &str,
    target_present: bool,
    trace: Option<&str>,
) -> Result<(Value, Vec<ValidatedSharedReference>, RetainedArtifacts), VerificationError> {
    let capabilities = vec![
        capability("CAP-LOCAL-UNIT", "unit-testing", "state", false),
        capability(
            "CAP-LOCAL-METAMORPHIC",
            "metamorphic-testing",
            "relational",
            false,
        ),
        capability("CAP-HUMAN-REVIEW", "inspection", "manual", true),
        capability("CAP-LOCAL-FAULT", "fault-injection", "fault", false),
        capability("CAP-LOCAL-TRACE", "runtime-monitoring", "trace", false),
    ];
    let available = FAULT_PREREQUISITES
        .iter()
        .filter(|(kind, _)| target_present || *kind != "injection-binding")
        .map(|(kind, id)| json!({"kind": kind, "id": id}))
        .collect::<Vec<_>>();
    let selections = SELECTIONS.into_iter().filter(|(id, _, _)| properties.iter().any(|property| property["propertyId"] == *id)).map(|(property, technique, priority)| json!({
        "propertyId": property, "techniqueId": technique, "applicability": "applicable", "priority": priority,
        "reasons": [{"rule": "project-authored", "value": property}],
    })).collect::<Vec<_>>();
    let request = json!({
        "planId": PLAN_ID, "asOf": produced_at, "policy": policy, "properties": properties,
        "capabilities": capabilities, "selections": selections, "availablePrerequisites": available,
        "budget": {"wallClockSeconds": 10, "parallelism": 1},
    });
    let (references, retained) =
        validate_portfolio_planning_references(&request, catalog, fault_model, trace)?;
    let plan = build_verification_plan(&request, &references)?;
    Ok((plan, references, retained))
}

fn validate_portfolio_planning_references(
    request: &Value,
    catalog: &Value,
    fault_model: &str,
    trace: Option<&str>,
) -> Result<(Vec<ValidatedSharedReference>, RetainedArtifacts), VerificationError> {
    let mut retained = RetainedArtifacts::new();
    for property in arrays_field(request, "properties", "portfolio request")? {
        let input = field(property, "input", "portfolio property")?;
        let mut retain = |name: &str, payload: String| {
            field(input, name, "portfolio property input")
                .map(|envelope| retained.push((envelope.clone(), payload)))
        };
        match string_field(input, "kind", "portfolio property input")? {
            "state" => retain("snapshotRef", encode_local_artifact(catalog)?)?,
            "relational" => {}
            "manual" => retain("reviewProcedureRef", MANUAL_PROCEDURE.to_owned())?,
            "fault" => {
                retain("faultModelRef", fault_model.to_owned())?;
                retain("mitigationOracleRef", ORACLE_SOURCE.to_owned())?;
            }
            "trace" => {
                let recorded = trace.ok_or_else(|| {
                    VerificationError::new(
                        VerificationErrorCode::InvalidInput,
                        "a trace property is planned only over a recorded trace",
                    )
                })?;
                retain("traceRef", recorded.to_owned())?;
            }
            _ => {
                return Err(VerificationError::new(
                    VerificationErrorCode::InvalidInput,
                    "local portfolio contains an unsupported input kind",
                ));
            }
        }
    }
    Ok((validate_portfolio_artifact_envelopes(&retained)?, retained))
}

fn validate_portfolio_result_references(
    results: &[Value],
) -> Result<(Vec<ValidatedSharedReference>, RetainedArtifacts), VerificationError> {
    let mut retained = RetainedArtifacts::new();
    for result in results {
        for contribution in arrays_field(result, "oracleContributions", "portfolio result")? {
            retained.push((
                field(contribution, "oracleRef", "oracle contribution")?.clone(),
                ORACLE_SOURCE.to_owned(),
            ));
            retained.push((
                field(contribution, "observationRef", "oracle contribution")?.clone(),
                encode_local_artifact(&json!({
                    "execution": result["execution"], "logical": result["logical"],
                    "adequacy": result["adequacy"]
                }))?,
            ));
        }
    }
    Ok((validate_portfolio_artifact_envelopes(&retained)?, retained))
}

fn encode_local_artifact(value: &Value) -> Result<String, VerificationError> {
    serde_json::to_string(value).map_err(|error| {
        VerificationError::new(VerificationErrorCode::InvalidJson, error.to_string())
    })
}

fn validate_portfolio_artifact_envelopes(
    retained: &RetainedArtifacts,
) -> Result<Vec<ValidatedSharedReference>, VerificationError> {
    let mut support = ReferenceSupport::default();
    support
        .wire_versions
        .entry(PROFILE.to_owned())
        .or_default()
        .insert("1".to_owned());
    let mut reader = SharedReferenceReader::new(support);
    let mut validated = Vec::new();
    for (envelope, payload) in retained {
        let value = field(envelope, "value", "portfolio artifact envelope")?;
        let reference: ArtifactRef = serde_json::from_value(value.clone()).map_err(|error| {
            VerificationError::new(VerificationErrorCode::InvalidWire, error.to_string())
        })?;
        let expectation = ArtifactExpectation {
            bytes: Some(payload.as_bytes().to_vec()),
            reference,
        };
        let bytes = encode_local_artifact(envelope)?;
        validated.push(reader.read(
            bytes.as_bytes(),
            &ReferenceExpectation::Artifact(expectation),
        )?);
    }
    Ok(validated)
}

fn build_results(
    properties: &[Value],
    produced_at: &str,
    source_revision: &str,
    run_ref: &Value,
    observations: [&Observation; 4],
) -> Result<Vec<Value>, VerificationError> {
    let [parity, permutation, fault, trace] = observations;
    let mut property = properties.iter();
    let parity_property = next_property(&mut property)?;
    let permutation_property = next_property(&mut property)?;
    let manual_property = next_property(&mut property)?;
    let fault_property = next_property(&mut property)?;
    let trace_property = next_property(&mut property)?;
    Ok(vec![
        observed_result(
            parity_property,
            "unit-testing",
            "RESULT-LOCAL-UNIT",
            produced_at,
            source_revision,
            run_ref,
            parity,
        )?,
        observed_result(
            permutation_property,
            "metamorphic-testing",
            "RESULT-LOCAL-METAMORPHIC",
            produced_at,
            source_revision,
            run_ref,
            permutation,
        )?,
        manual_result(manual_property, produced_at, source_revision, run_ref)?,
        observed_result(
            fault_property,
            "fault-injection",
            "RESULT-LOCAL-FAULT",
            produced_at,
            source_revision,
            run_ref,
            fault,
        )?,
        observed_result(
            trace_property,
            "runtime-monitoring",
            "RESULT-LOCAL-TRACE",
            produced_at,
            source_revision,
            run_ref,
            trace,
        )?,
    ])
}

fn next_property<'a>(
    properties: &mut impl Iterator<Item = &'a Value>,
) -> Result<&'a Value, VerificationError> {
    properties.next().ok_or_else(|| {
        VerificationError::new(
            VerificationErrorCode::InvalidInput,
            "portfolio property set is incomplete",
        )
    })
}

#[derive(Debug)]
struct Observation {
    execution_status: &'static str,
    passed: bool,
    detail: String,
    elapsed_milliseconds: f64,
}

fn observe<F>(check: F) -> Observation
where
    F: FnOnce() -> Result<(bool, String), VerificationError>,
{
    let started = Instant::now();
    match check() {
        Ok((passed, detail)) => Observation {
            execution_status: "completed",
            passed,
            detail,
            elapsed_milliseconds: started.elapsed().as_secs_f64() * 1000.0,
        },
        Err(error) => Observation {
            execution_status: "failed",
            passed: false,
            detail: error.to_string(),
            elapsed_milliseconds: started.elapsed().as_secs_f64() * 1000.0,
        },
    }
}

fn check_catalog_parity<F>(
    catalog: &Value,
    adapter: &F,
) -> Result<(bool, String), VerificationError>
where
    F: Fn(&Value) -> Result<Value, VerificationError>,
{
    let adapted_catalog = adapter(catalog)?;
    let methods = arrays_field(
        field(catalog, "catalog", "catalog snapshot")?,
        "methods",
        "catalog",
    )?;
    let techniques = arrays_field(&adapted_catalog, "techniques", "adapted catalog")?;
    let source_by_id = by_technique_id(methods, "id", "source method")?;
    let adapted_by_id = by_technique_id(techniques, "techniqueId", "adapted technique")?;
    let mut failures = Vec::new();
    if adapted_catalog.get("qualified").and_then(Value::as_bool) != Some(true) {
        failures.push("adapted catalog is unqualified".to_owned());
    }
    for (id, method) in &source_by_id {
        let Some(technique) = adapted_by_id.get(id) else {
            failures.push(format!("missing adapted technique {}", id.as_str()));
            continue;
        };
        let expected = json!({
            "techniqueId": method.get("id").cloned().unwrap_or(Value::Null), "name": method.get("name").cloned().unwrap_or(Value::Null),
            "class": method.get("class").cloned().unwrap_or(Value::Null), "purpose": method.get("definition").cloned().unwrap_or(Value::Null),
            "evidenceKind": method.get("evidenceKind").cloned().unwrap_or(Value::Null), "applicability": method.get("applicability").cloned().unwrap_or_else(|| json!({})),
            "legacyToolingHints": method.get("tooling").cloned().unwrap_or_else(|| json!([])), "sourceModule": method.get("moduleName").cloned().unwrap_or(Value::Null),
        });
        let actual = expected
            .as_object()
            .map(|fields| {
                fields
                    .keys()
                    .map(|name| {
                        (
                            name.clone(),
                            technique.get(name).cloned().unwrap_or(Value::Null),
                        )
                    })
                    .collect::<Map<_, _>>()
            })
            .map_or(Value::Null, Value::Object);
        if !jcs_equal(&actual, &expected)? {
            failures.push(format!("field mismatch for {}", id.as_str()));
        }
    }
    for id in adapted_by_id.keys() {
        if !source_by_id.contains_key(id) {
            failures.push(format!("unexpected adapted technique {}", id.as_str()));
        }
    }
    if failures.is_empty() {
        Ok((
            true,
            format!(
                "checked {} method definitions by techniqueId",
                source_by_id.len()
            ),
        ))
    } else {
        Ok((false, failures.join("; ")))
    }
}

fn check_permutation_invariance<F>(
    catalog: &Value,
    adapter: &F,
) -> Result<(bool, String), VerificationError>
where
    F: Fn(&Value) -> Result<Value, VerificationError>,
{
    let baseline = field(&adapter(catalog)?, "techniques", "adapted catalog")?.clone();
    let mut reversed = catalog.clone();
    methods_mut(&mut reversed)?.reverse();
    let mut rotated = catalog.clone();
    if !methods_mut(&mut rotated)?.is_empty() {
        methods_mut(&mut rotated)?.rotate_left(1);
    }
    let reversed_output = field(&adapter(&reversed)?, "techniques", "adapted catalog")?.clone();
    let rotated_output = field(&adapter(&rotated)?, "techniques", "adapted catalog")?.clone();
    let passed = jcs_equal(&baseline, &reversed_output)? && jcs_equal(&baseline, &rotated_output)?;
    Ok((
        passed,
        if passed {
            "checked reversed and rotated catalog orders"
        } else {
            "catalog adaptation changed under input permutation"
        }
        .to_owned(),
    ))
}

/// The method the injected fault removes: the first identifier in sort order, so
/// that the fault does not depend on catalog order.
fn fault_target(catalog: &Value) -> Result<Option<String>, VerificationError> {
    let methods = arrays_field(
        field(catalog, "catalog", "catalog snapshot")?,
        "methods",
        "catalog",
    )?;
    Ok(methods
        .iter()
        .filter_map(|method| method.get("id").and_then(Value::as_str))
        .min()
        .map(str::to_owned))
}

fn fault_model_payload(target: Option<&str>) -> Result<String, VerificationError> {
    encode_local_artifact(&json!({
        "fault": "omit-adapted-technique", "techniqueId": target,
        "injectionSite": FAULT_SITE,
        "expectedEffect": "catalog parity reports the technique missing",
    }))
}

fn fault_not_injected() -> VerificationError {
    VerificationError::new(
        VerificationErrorCode::InvalidInput,
        "fault target is absent from adapter output",
    )
}

#[implements("FR-009-AC-7")]
fn check_fault_detection<F>(
    catalog: &Value,
    adapter: &F,
    target: &str,
) -> Result<(bool, String), VerificationError>
where
    F: Fn(&Value) -> Result<Value, VerificationError>,
{
    let faulted = |value: &Value| {
        let mut output = adapter(value)?;
        let techniques = output
            .get_mut("techniques")
            .and_then(Value::as_array_mut)
            .ok_or_else(fault_not_injected)?;
        let before = techniques.len();
        techniques.retain(|technique| technique["techniqueId"] != target);
        if techniques.len() == before {
            return Err(fault_not_injected());
        }
        Ok(output)
    };
    let (_, findings) = check_catalog_parity(catalog, &faulted)?;
    let missing = format!("missing adapted technique {target}");
    let detected = findings.split("; ").any(|finding| finding == missing);
    Ok((
        detected,
        if detected {
            format!("parity check detected the removal of {target}")
        } else {
            format!("parity check did not detect the removal of {target}")
        },
    ))
}

#[implements("FR-009-AC-8")]
fn trace_payload(log: &CheckLog) -> Result<String, VerificationError> {
    let events = log
        .entries
        .iter()
        .enumerate()
        .map(|(index, (check, execution, passed))| {
            json!({"index": index, "check": check, "execution": execution, "passed": passed})
        })
        .collect::<Vec<_>>();
    encode_local_artifact(&json!({
        "clockProfile": CLOCK_PROFILE, "completion": TRACE_COMPLETION, "events": events,
    }))
}

#[implements("FR-009-AC-8")]
fn check_trace_complete(log: &CheckLog) -> Result<(bool, String), VerificationError> {
    if let Some((check, _, _)) = log
        .entries
        .iter()
        .find(|(_, execution, _)| *execution != "completed")
    {
        return Err(VerificationError::new(
            VerificationErrorCode::InvalidInput,
            format!("recorded check {check} did not execute"),
        ));
    }
    Ok((
        true,
        format!("recorded {} executed checks", log.entries.len()),
    ))
}

fn capability(capability_id: &str, technique_id: &str, input_kind: &str, manual: bool) -> Value {
    let mut capability = json!({
        "contractVersion": contract_version(), "kind": "ToolCapability", "capabilityId": capability_id, "techniqueId": technique_id,
        "qualification": "qualified", "inputKinds": [input_kind], "profiles": [PROFILE],
        "prerequisites": if manual { json!([{"kind": "reviewer", "id": "verification-owner", "required": true}]) } else { json!([]) },
        "runner": {"kind": if manual { "manual" } else { "native-producer" }, "adapterId": if manual { "human-review-record" } else { "filament-verification-local-portfolio" }, "adapterVersion": "1"},
        "environmentPermissions": if manual { json!([]) } else { json!(["read-repository-fixtures"]) },
        "nativeArtifactInterface": {"mode": "stdout-json", "mediaTypes": ["application/json"]}, "limits": {"subject": "catalog adapter at one source revision"},
    });
    if !manual && let Some(fields) = capability.as_object_mut() {
        fields.insert(
            "resourceLimits".to_owned(),
            json!({"maxWallClockSeconds": 10, "maxParallelism": 1}),
        );
    }
    capability
}

fn observed_result(
    property: &Value,
    technique: &str,
    result_id: &str,
    produced_at: &str,
    revision: &str,
    run_ref: &Value,
    observation: &Observation,
) -> Result<Value, VerificationError> {
    let completed = observation.execution_status == "completed";
    result_base(
        property,
        technique,
        result_id,
        produced_at,
        revision,
        run_ref,
        json!({
            "execution": {"status": observation.execution_status, "detail": observation.detail, "elapsedMilliseconds": observation.elapsed_milliseconds},
            "logical": {"outcome": if completed { if observation.passed { "satisfied" } else { "violated" } } else { "not-evaluated" }},
            "activation": {"status": "not-required"},
            "participation": if observation.execution_status == "not-run" { json!({"status": "not-started", "participants": []}) } else { json!({"status": "complete", "participants": ["catalog-adapter"]}) },
            "assumptions": [{"assumptionId": "pinned-source-fixture", "status": "met"}],
            "adequacy": if completed { json!({"status": "adequate", "observations": [observation.detail]}) } else { json!({"status": "not-assessed", "observations": []}) },
        }),
    )
}

fn manual_result(
    property: &Value,
    produced_at: &str,
    revision: &str,
    run_ref: &Value,
) -> Result<Value, VerificationError> {
    result_base(
        property,
        "inspection",
        "RESULT-LOCAL-HUMAN-REVIEW-PENDING",
        produced_at,
        revision,
        run_ref,
        json!({
            "execution": {"status": "not-run", "detail": "verification-owner review pending"}, "logical": {"outcome": "not-evaluated"},
            "activation": {"status": "not-required"}, "participation": {"status": "not-started", "participants": []},
            "assumptions": [], "adequacy": {"status": "not-assessed", "observations": []},
        }),
    )
}

fn result_base(
    property: &Value,
    technique: &str,
    result_id: &str,
    produced_at: &str,
    revision: &str,
    run_ref: &Value,
    dimensions: Value,
) -> Result<Value, VerificationError> {
    let property_id = string_field(property, "propertyId", "portfolio property")?;
    let mut result = json!({
        "contractVersion": contract_version(), "kind": "TechniqueResult", "resultId": result_id, "planId": PLAN_ID,
        "taskId": verification_task_id(property_id, technique), "techniqueId": technique,
        "producedAt": produced_at, "runRef": run_ref,
        "propertyRef": field(property, "propertyRef", "portfolio property")?,
        "subjectRefs": field(property, "subjectRefs", "portfolio property")?, "profile": PROFILE,
        "bindingRefs": field(property, "bindingRefs", "portfolio property")?,
        "dependencyClosure": field(property, "dependencyClosure", "portfolio property")?,
        "executionScope": field(property, "executionScope", "portfolio property")?,
        "provenance": {"producer": PRODUCER, "producerVersion": "1", "adapter": ADAPTER, "adapterVersion": "1"}, "nativeArtifacts": [],
    });
    let target = object_mut(&mut result)?;
    let Value::Object(extra) = dimensions else {
        return Err(VerificationError::new(
            VerificationErrorCode::InvalidInput,
            "result dimensions must be an object",
        ));
    };
    target.extend(extra);
    let outcome = target
        .get("logical")
        .and_then(|logical| logical.get("outcome"))
        .and_then(Value::as_str);
    let oracle_contributions = if matches!(outcome, Some("satisfied" | "violated")) {
        let oracle_identity = format!("oracle:{result_id}");
        let observation_identity = format!("observation:{result_id}");
        json!([{
            "contributionId": "primary",
            "oracleRef": artifact_ref("oracle", &oracle_identity, revision),
            "observationRef": artifact_ref("observation", &observation_identity, revision),
            "relation": "independent",
        }])
    } else {
        json!([])
    };
    target.insert("oracleContributions".to_owned(), oracle_contributions);
    Ok(result)
}

fn result_binding(property_id: &str, technique: &str, run_ref: &Value) -> Value {
    json!({"planId": PLAN_ID, "taskId": verification_task_id(property_id, technique), "runRef": run_ref, "producer": PRODUCER, "producerVersion": "1", "adapter": ADAPTER, "adapterVersion": "1"})
}

fn object_mut(value: &mut Value) -> Result<&mut Map<String, Value>, VerificationError> {
    value.as_object_mut().ok_or_else(|| {
        VerificationError::new(VerificationErrorCode::InvalidInput, "expected object")
    })
}

fn methods_mut(value: &mut Value) -> Result<&mut Vec<Value>, VerificationError> {
    value
        .pointer_mut("/catalog/methods")
        .and_then(Value::as_array_mut)
        .ok_or_else(|| {
            VerificationError::new(
                VerificationErrorCode::InvalidInput,
                "catalog methods must be an array",
            )
        })
}

#[cfg(test)]
#[path = "../tests/support/current_reference.rs"]
mod current_reference;

#[cfg(test)]
mod tests {
    use ix_trace_rs::trace;

    use super::current_reference::current_specimen;
    use super::*;
    use crate::shared_reference::validate_proof_consistency;

    fn catalog() -> Value {
        current_specimen(
            serde_json::from_str(include_str!("../fixtures/quoin-catalog-export.json"))
                .expect("catalog fixture"),
        )
    }

    #[trace("TC-053", "FR-009-AC-7")]
    #[test]
    fn a_fault_the_plan_does_not_permit_is_not_run() {
        let mut policy = selection_policy("it-003");
        policy["validUntil"] = json!("2026-09-01T00:00:00Z");
        let (report, _) = run_portfolio(
            "it-003",
            "2026-09-07T12:00:00Z",
            &catalog(),
            &policy,
            adapt_quoin_catalog,
        )
        .expect("stale policy portfolio");
        assert_eq!(report["plan"]["policyRef"]["freshness"], "stale");
        assert!(!fault_task_permitted(&report["plan"]).expect("plan tasks"));
        assert_eq!(report["results"][3]["execution"]["status"], "not-run");
        assert_eq!(report["results"][3]["logical"]["outcome"], "not-evaluated");
        assert_eq!(report["results"][4]["logical"]["outcome"], "not-evaluated");
        let trace = arrays_field(&report, "artifacts", "report")
            .expect("artifacts")
            .iter()
            .find(|artifact| artifact["reference"]["value"]["kind"] == "trace")
            .and_then(|artifact| artifact["payload"].as_str())
            .expect("trace payload");
        let trace: Value = serde_json::from_str(trace).expect("trace JSON");
        assert_eq!(trace["events"][2]["execution"], "not-run");
    }

    #[trace("TC-053", "FR-016-AC-8")]
    #[test]
    fn published_plan_proofs_agree_with_emitted_bytes() {
        let catalog = catalog();
        let (report, mut proofs) = run_portfolio(
            "it-003",
            "2026-09-07T12:00:00Z",
            &catalog,
            &selection_policy("it-003"),
            adapt_quoin_catalog,
        )
        .expect("portfolio");
        let emitted = arrays_field(&report, "artifacts", "report")
            .expect("artifacts")
            .iter()
            .map(|artifact| {
                let payload = string_field(artifact, "payload", "artifact").expect("payload");
                (artifact["reference"].clone(), payload.to_owned())
            })
            .collect();
        proofs.extend(validate_portfolio_artifact_envelopes(&emitted).expect("emitted artifacts"));
        validate_proof_consistency(&proofs).expect("one content per reference");
    }
}
