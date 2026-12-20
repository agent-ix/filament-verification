// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Test-only input specimens for exercising current routes using historical
//! fixtures' non-reference contents. These are not regenerated producer records.

use serde_json::{Value, json};

pub fn current_specimen(mut template: Value) -> Value {
    fill_current_fields(&mut template);
    template
}

fn fill_current_fields(value: &mut Value) {
    if value["wireVersion"] == "ix.shared-reference/2-draft"
        && value["kind"] == "artifact"
        && let Some(artifact) = value["value"].as_object_mut()
    {
        artifact.remove("revision");
        artifact.remove("digest");
        artifact.insert("language".into(), Value::Null);
        artifact.insert("semanticProfile".into(), Value::Null);
        artifact.insert("requiredFeatures".into(), json!([]));
        return;
    }
    if value["kind"] == "TechniqueResult" {
        if let Some(provenance) = value["provenance"].as_object_mut() {
            provenance.remove("sourceRevision");
            provenance.remove("executionMode");
        }
        if let Some(artifacts) = value["nativeArtifacts"].as_array_mut() {
            for artifact in artifacts.iter_mut().filter_map(Value::as_object_mut) {
                artifact.remove("digest");
            }
        }
    }
    match value {
        Value::Array(items) => items.iter_mut().for_each(fill_current_fields),
        Value::Object(fields) => fields.values_mut().for_each(fill_current_fields),
        _ => {}
    }
}
