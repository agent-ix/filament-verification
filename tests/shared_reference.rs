// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Strict reference intake and proof-binding controls.

use std::collections::{BTreeMap, BTreeSet};

use filament_verification::contracts::{MAX_ARRAY_ITEMS, MAX_JSON_DEPTH, VerificationErrorCode};
use filament_verification::evidence::assess_evidence;
use filament_verification::shared_reference::{
    ARTIFACT_VERSION, ArtifactExpectation, ENVELOPE_VERSION, ReferenceExpectation,
    ReferenceSupport, SharedReferenceReader, parse_strict_bounded_json,
};
use ix_trace_rs::trace;
use serde_json::{Value, json};

fn reader() -> SharedReferenceReader {
    SharedReferenceReader::new(ReferenceSupport {
        wire_versions: BTreeMap::from([(
            "text/plain".into(),
            BTreeSet::from(["1".into(), "2".into()]),
        )]),
        semantic_profile_versions: BTreeMap::from([(
            "profile".into(),
            BTreeSet::from(["1".into()]),
        )]),
        language_editions: BTreeMap::from([("language".into(), BTreeSet::from(["1".into()]))]),
        features: BTreeSet::from(["a".into(), "b".into()]),
    })
}

fn artifact(role: &str) -> Value {
    json!({
        "refVersion": ARTIFACT_VERSION, "kind": role, "authority": "ix.test",
        "identity": "artifact", "wire": {"identity": "text/plain", "version": "1"},
        "language": null, "semanticProfile": null, "requiredFeatures": []
    })
}

fn envelope(kind: &str, value: &Value) -> Value {
    json!({"wireVersion": ENVELOPE_VERSION, "kind": kind, "value": value})
}

fn expected(value: &Value) -> ArtifactExpectation {
    ArtifactExpectation {
        reference: serde_json::from_value(value.clone()).expect("selected artifact"),
        bytes: Some(b"exact acquired bytes".to_vec()),
    }
}

fn encode(value: &Value) -> Vec<u8> {
    serde_json::to_vec(value).expect("test document")
}

#[test]
#[trace("TC-029", "FR-016-AC-1", "FR-016-AC-5")]
fn requires_expected_role_full_reference_and_local_bytes() {
    for role in [
        "trace",
        "fault-model",
        "review-procedure",
        "oracle",
        "observation",
        "review-disposition",
    ] {
        let value = artifact(role);
        let bytes = encode(&envelope("artifact", &value));
        let selected = expected(&value);
        reader()
            .read(&bytes, &ReferenceExpectation::Artifact(selected.clone()))
            .expect("exact role");
        let mut wrong = selected.clone();
        wrong.reference.kind = "generated-artifact".into();
        let refusal = reader()
            .read(&bytes, &ReferenceExpectation::Artifact(wrong))
            .expect_err("wrong role");
        assert_eq!(refusal.code(), VerificationErrorCode::WrongArtifactRole,);
        assert_eq!(refusal.code().as_str(), "wrong_artifact_role");
        let mut foreign = selected.clone();
        foreign.reference.authority = "foreign".into();
        assert_eq!(
            reader()
                .read(&bytes, &ReferenceExpectation::Artifact(foreign))
                .expect_err("foreign authority")
                .code(),
            VerificationErrorCode::IdentityMismatch,
        );
        let mut unavailable = selected;
        unavailable.bytes = None;
        assert_eq!(
            reader()
                .read(&bytes, &ReferenceExpectation::Artifact(unavailable))
                .expect_err("missing local bytes")
                .code(),
            VerificationErrorCode::Stale,
        );
    }
}

#[test]
#[trace("TC-029", "FR-016-AC-2", "FR-016-AC-4", "FR-016-AC-5")]
fn semantic_projection_requires_exact_metadata_and_decoded_feature_membership() {
    let value = artifact("source");
    let mut semantic = json!({
        "artifact": value, "language": null, "semanticProfile": null, "requiredFeatures": []
    });
    let null = ReferenceExpectation::Semantic(expected(&value));
    reader()
        .read(&encode(&envelope("semantic", &semantic)), &null)
        .expect("explicit nulls");
    let mut omitted = semantic.clone();
    omitted.as_object_mut().unwrap().remove("language");
    assert_eq!(
        reader()
            .read(&encode(&envelope("semantic", &omitted)), &null)
            .expect_err("omitted language")
            .code(),
        VerificationErrorCode::InvalidWire,
    );
    let mut invalid = semantic.clone();
    invalid["requiredFeatures"] = json!(["a"]);
    assert_eq!(
        reader()
            .read(&encode(&envelope("semantic", &invalid)), &null)
            .expect_err("null profile with features")
            .code(),
        VerificationErrorCode::InvalidWire,
    );

    semantic["artifact"]["language"] = json!({"identity": "language", "edition": "1"});
    semantic["artifact"]["semanticProfile"] = json!({"identity": "profile", "version": "1"});
    semantic["artifact"]["requiredFeatures"] = json!(["a", "b"]);
    semantic["language"] = semantic["artifact"]["language"].clone();
    semantic["semanticProfile"] = semantic["artifact"]["semanticProfile"].clone();
    semantic["requiredFeatures"] = json!(["b", "a"]);
    let selected = ReferenceExpectation::Semantic(expected(&semantic["artifact"]));
    reader()
        .read(&encode(&envelope("semantic", &semantic)), &selected)
        .expect("same set");

    for (member, replacement) in [
        ("language", Value::Null),
        (
            "semanticProfile",
            json!({"identity": "profile", "version": "2"}),
        ),
        ("requiredFeatures", json!(["a"])),
        (
            "requiredFeatures",
            parse_strict_bounded_json(br#"["a","\u0061"]"#).unwrap(),
        ),
    ] {
        let mut changed = semantic.clone();
        changed[member] = replacement;
        assert_eq!(
            reader()
                .read(&encode(&envelope("semantic", &changed)), &selected)
                .expect_err("changed or invalid projection")
                .code(),
            VerificationErrorCode::InvalidWire,
        );
    }
    semantic["artifact"]["requiredFeatures"] = json!(["unknown"]);
    semantic["requiredFeatures"] = json!(["unknown"]);
    let selected = ReferenceExpectation::Semantic(expected(&semantic["artifact"]));
    assert_eq!(
        reader()
            .read(&encode(&envelope("semantic", &semantic)), &selected)
            .expect_err("unknown required feature")
            .code(),
        VerificationErrorCode::UnknownRequiredFeature,
    );
}

#[test]
#[trace("TC-029", "FR-016-AC-3", "FR-016-AC-6")]
fn raw_duplicate_keys_refuse_before_version_dispatch_and_legacy_shapes_refuse() {
    let reference = artifact("source");
    let selected = ReferenceExpectation::Artifact(expected(&reference));
    let duplicate = br#"{"wireVersion":"ix.shared-reference/2-draft","wire\u0056ersion":"unsupported","kind":"artifact","value":{}}"#;
    assert_eq!(
        reader()
            .read(duplicate, &selected)
            .expect_err("duplicate decoded selector")
            .code(),
        VerificationErrorCode::InvalidWire,
    );
    for kind in ["artifact", "semantic", "source-map", "migration"] {
        let mut draft = envelope(kind, &reference);
        draft["wireVersion"] = json!("ix.shared-reference/1-draft");
        assert_eq!(
            reader()
                .read(&encode(&draft), &selected)
                .expect_err("old selector")
                .code(),
            VerificationErrorCode::UnsupportedReferenceVersion,
        );
    }
    for kind in ["source-map", "migration"] {
        assert_eq!(
            reader()
                .read(&encode(&envelope(kind, &reference)), &selected)
                .expect_err("current envelope with an old kind")
                .code(),
            VerificationErrorCode::InvalidWire,
        );
    }
    let mut unsupported = reference.clone();
    unsupported["refVersion"] = json!("ix.artifact-ref/2-draft");
    assert_eq!(
        reader()
            .read(&encode(&envelope("artifact", &unsupported)), &selected)
            .expect_err("independent unsupported refVersion")
            .code(),
        VerificationErrorCode::UnsupportedReferenceVersion,
    );

    let mut old = reference.clone();
    for field in ["language", "semanticProfile", "requiredFeatures"] {
        old.as_object_mut().unwrap().remove(field);
    }
    for obsolete in [
        None,
        Some(("revision", json!({"namespace": "test", "value": "1"}))),
        Some(("digest", json!("historical digest"))),
    ] {
        let mut shape = if obsolete.is_none() {
            old.clone()
        } else {
            reference.clone()
        };
        if let Some((member, value)) = obsolete {
            shape[member] = value;
        }
        assert_eq!(
            reader()
                .read(&encode(&envelope("artifact", &shape)), &selected)
                .expect_err("historical shape under current selector")
                .code(),
            VerificationErrorCode::InvalidWire,
        );
    }
}

#[test]
#[trace("FR-016-AC-3", "NFR-005-AC-2", "NFR-005-AC-3")]
fn raw_refusal_codes_follow_the_decoder_failure() {
    for name in [
        "shared-reference nesting limit exceeded",
        "shared-reference array limit exceeded",
    ] {
        let bytes = format!(r#"{{"{name}":0,"{name}":1}}"#);
        assert_eq!(
            parse_strict_bounded_json(bytes.as_bytes())
                .expect_err("duplicate key")
                .code(),
            VerificationErrorCode::InvalidWire,
        );
    }
    let depth = MAX_JSON_DEPTH + 1;
    let nested = format!("{}0{}", "[".repeat(depth), "]".repeat(depth));
    assert_eq!(
        parse_strict_bounded_json(nested.as_bytes())
            .expect_err("depth limit")
            .code(),
        VerificationErrorCode::JsonNestingTooDeep
    );
    let array = serde_json::to_vec(&vec![0; MAX_ARRAY_ITEMS + 1]).expect("oversized array");
    assert_eq!(
        parse_strict_bounded_json(&array)
            .expect_err("array limit")
            .code(),
        VerificationErrorCode::JsonArrayTooLarge
    );
}

#[test]
#[trace("FR-016-AC-8")]
fn immutable_observation_conflicts_compare_the_wire_and_exact_bytes() {
    let original = artifact("source");
    let selection = expected(&original);
    let mut reader = reader();
    reader
        .read(
            &encode(&envelope("artifact", &original)),
            &ReferenceExpectation::Artifact(selection.clone()),
        )
        .expect("first observation");
    let mut changed_wire = original.clone();
    changed_wire["wire"]["version"] = json!("2");
    assert_eq!(
        reader
            .read(
                &encode(&envelope("artifact", &changed_wire)),
                &ReferenceExpectation::Artifact(expected(&changed_wire))
            )
            .expect_err("same immutable key, different supported wire")
            .code(),
        VerificationErrorCode::IdentityContentConflict,
    );
    let mut changed_bytes = selection.clone();
    changed_bytes.bytes = Some(b"other exact bytes".to_vec());
    assert_eq!(
        reader
            .read(
                &encode(&envelope("artifact", &original)),
                &ReferenceExpectation::Artifact(changed_bytes)
            )
            .expect_err("same immutable key, different bytes")
            .code(),
        VerificationErrorCode::IdentityContentConflict,
    );
    reader
        .read(
            &encode(&envelope("artifact", &original)),
            &ReferenceExpectation::Artifact(selection),
        )
        .expect("failed read leaves the original observation intact");
}

#[test]
#[trace("FR-016-AC-8")]
fn independent_proofs_cannot_merge_conflicting_observations() {
    let original = artifact("source");
    let mut changed_wire = original.clone();
    changed_wire["wire"]["version"] = json!("2");
    let original_input = encode(&envelope("artifact", &original));
    let first = reader()
        .read(
            &original_input,
            &ReferenceExpectation::Artifact(expected(&original)),
        )
        .expect("first reader proof");
    let other_wire = reader()
        .read(
            &encode(&envelope("artifact", &changed_wire)),
            &ReferenceExpectation::Artifact(expected(&changed_wire)),
        )
        .expect("other supported wire admitted independently");
    let mut differently_acquired = expected(&original);
    differently_acquired.bytes = Some(b"other exact bytes".to_vec());
    let other_bytes = reader()
        .read(
            &original_input,
            &ReferenceExpectation::Artifact(differently_acquired),
        )
        .expect("other bytes admitted independently");

    let packet = json!({"asOf": "2026-09-08T00:00:00Z", "inventory": [], "results": []});
    assert!(assess_evidence(&packet, &[first.clone(), first.clone()]).is_ok());
    for other in [other_wire, other_bytes] {
        assert_eq!(
            assess_evidence(&packet, &[first.clone(), other])
                .expect_err("conflicting independent observations")
                .code(),
            VerificationErrorCode::IdentityContentConflict,
        );
    }
}

#[test]
#[trace("FR-016-AC-7")]
fn rejects_the_providers_raw_duplicate_fixture() {
    let fixture = filament_specification::published_file(
        "proposals/shared-reference-2-draft/fixtures/raw-duplicate.json",
    )
    .expect("published raw duplicate control");
    let selected = ReferenceExpectation::Artifact(expected(&artifact("source")));
    assert_eq!(
        reader()
            .read(fixture, &selected)
            .expect_err("raw duplicate-key control")
            .code(),
        VerificationErrorCode::InvalidWire,
    );
}
