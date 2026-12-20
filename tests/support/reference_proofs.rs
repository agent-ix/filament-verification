// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::collections::{BTreeMap, BTreeSet};

use filament_verification::shared_reference::{
    ARTIFACT_VERSION, ArtifactExpectation, ArtifactRef, ENVELOPE_VERSION, ReferenceExpectation,
    ReferenceSupport, SharedReferenceReader, ValidatedSharedReference,
};
use serde_json::{Value, json};

pub fn artifact_envelope(role: &str, identity: &str, wire: &str) -> Value {
    json!({
        "wireVersion": ENVELOPE_VERSION,
        "kind": "artifact",
        "value": {
            "refVersion": ARTIFACT_VERSION, "kind": role, "authority": "ix.verification.test",
            "identity": identity, "wire": {"identity": wire, "version": "1"},
            "language": null, "semanticProfile": null, "requiredFeatures": [],
        }
    })
}

pub fn artifact_proof(envelope: &Value, bytes: &[u8]) -> ValidatedSharedReference {
    let reference: ArtifactRef =
        serde_json::from_value(envelope["value"].clone()).expect("selected reference");
    let support = ReferenceSupport {
        wire_versions: BTreeMap::from([(
            reference.wire.identity.clone(),
            BTreeSet::from([reference.wire.version.clone()]),
        )]),
        features: reference.required_features.clone(),
        ..ReferenceSupport::default()
    };
    let expectation = ReferenceExpectation::Artifact(ArtifactExpectation {
        reference,
        bytes: Some(bytes.to_vec()),
    });
    SharedReferenceReader::new(support)
        .read(
            &serde_json::to_vec(envelope).expect("wire input"),
            &expectation,
        )
        .expect("strict reference proof")
}
