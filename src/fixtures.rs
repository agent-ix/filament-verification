// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Fixture validation and rendering helpers (FR-003).

use std::fs;
use std::path::Path;

use ix_trace_rs::implements;
use serde::Serialize;
use serde_json::{Value, json};

use crate::catalog::{adapt_quoin_advice, adapt_quoin_catalog};
use crate::contracts::{
    VerificationError, VerificationErrorCode, parse_bounded_json,
    shared_reference::validate_shared_reference_v2, validate_contract, validate_schema_definition,
};
use crate::evidence::assess_evidence;
use crate::planner::build_verification_plan;
use crate::shared_reference::{
    ARTIFACT_VERSION, ArtifactExpectation, ArtifactRef, ENVELOPE_VERSION, ReferenceExpectation,
    ReferenceSupport, SharedReferenceReader, ValidatedSharedReference,
};
use crate::value::{arrays_field, field, string_field};

/// Validation count for one discovered JSON fixture.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct FixtureSummary {
    /// Direct-child fixture filename.
    pub name: String,
    /// Public contract instances validated while handling the fixture.
    pub contracts: usize,
    /// Authoritative source to regenerate a refused historical record.
    pub regenerate_from: Option<&'static str>,
}

/// Reads a JSON file through the bounded public ingestion path.
///
/// # Errors
/// Returns an I/O, JSON, or resource-limit error.
pub fn read_bounded_json(path: &Path) -> Result<Value, VerificationError> {
    let bytes = fs::read(path).map_err(|error| io_error(path, &error))?;
    parse_bounded_json(&bytes)
}

/// Discovers and validates every direct-child JSON fixture.
///
/// # Errors
/// Returns an I/O, unhandled-fixture, schema, or semantic validation error.
pub fn validate_all_fixtures(directory: &Path) -> Result<Vec<FixtureSummary>, VerificationError> {
    let mut names = fs::read_dir(directory)
        .map_err(|error| io_error(directory, &error))?
        .map(|entry| {
            entry.map_err(|error| {
                VerificationError::new(VerificationErrorCode::IoFailure, error.to_string())
            })
        })
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .filter_map(|entry| {
            let path = entry.path();
            (path.extension().and_then(|value| value.to_str()) == Some("json"))
                .then(|| entry.file_name().to_string_lossy().into_owned())
        })
        .collect::<Vec<_>>();
    names.sort();
    let mut summaries = Vec::with_capacity(names.len());
    for name in names {
        let value = read_bounded_json(&directory.join(&name))?;
        let (contracts, regenerate_from) = match name.as_str() {
            "portfolio.json" => validate_fixture_record(
                &value,
                "PortfolioFixture",
                validate_portfolio,
                "Verification's current planner with the original policy and portfolio inputs",
            )?,
            "quoin-advice-export.json" => (validate_advice(&value)?, None),
            "quoin-catalog-export.json" => validate_fixture_record(
                &value,
                "QuoinCatalogFixture",
                validate_catalog,
                "the Quoin catalog owner using the original catalog and provenance",
            )?,
            "results.json" => validate_fixture_record(
                &value,
                "ResultsFixture",
                validate_results,
                "Verification's current producer with the original run inputs",
            )?,
            _ => {
                return Err(VerificationError::new(
                    VerificationErrorCode::UnhandledFixture,
                    "fixture JSON has no schema handler",
                )
                .with_context("fixture", name));
            }
        };
        summaries.push(FixtureSummary {
            name,
            contracts,
            regenerate_from,
        });
    }
    Ok(summaries)
}

#[implements("FR-003-AC-1", "FR-003-AC-4")]
fn validate_fixture_record(
    value: &Value,
    definition: &str,
    validate_current: fn(&Value) -> Result<usize, VerificationError>,
    regenerate_from: &'static str,
) -> Result<(usize, Option<&'static str>), VerificationError> {
    match validate_schema_definition(definition, value) {
        Ok(()) => Ok((validate_current(value)?, None)),
        Err(error) if error.code() == VerificationErrorCode::SchemaViolation => {
            let mut diagnostic = value.clone();
            if !mask_historical_shape(&mut diagnostic)? {
                return Err(error);
            }
            validate_schema_definition(definition, &diagnostic)?;
            Ok((0, Some(regenerate_from)))
        }
        Err(error) => Err(error),
    }
}

// Probe for unrelated schema errors after the current validator has already
// refused the archived record. The diagnostic value is never accepted or returned.
fn mask_historical_shape(value: &mut Value) -> Result<bool, VerificationError> {
    if value["wireVersion"] == ENVELOPE_VERSION
        && value["kind"] == "artifact"
        && let Some(artifact) = value.get("value").and_then(Value::as_object)
        && artifact.len() == 7
        && artifact.get("refVersion").and_then(Value::as_str) == Some(ARTIFACT_VERSION)
        && artifact.get("revision").is_some_and(Value::is_object)
        && artifact.get("digest").is_some_and(Value::is_string)
    {
        let failure = validate_shared_reference_v2(value).err().ok_or_else(|| {
            VerificationError::new(
                VerificationErrorCode::SchemaViolation,
                "expected historical shared-reference refusal",
            )
        })?;
        if failure.code() != VerificationErrorCode::InvalidWire {
            return Err(failure);
        }
        let artifact = value["value"]
            .as_object_mut()
            .expect("checked artifact object");
        artifact.remove("revision");
        artifact.remove("digest");
        artifact.insert("language".into(), Value::Null);
        artifact.insert("semanticProfile".into(), Value::Null);
        artifact.insert("requiredFeatures".into(), json!([]));
        return Ok(true);
    }
    let mut masked = false;
    match value {
        Value::Array(items) => {
            for item in items {
                masked |= mask_historical_shape(item)?;
            }
        }
        Value::Object(fields) => {
            for item in fields.values_mut() {
                masked |= mask_historical_shape(item)?;
            }
        }
        _ => {}
    }
    if masked && value["kind"] == "TechniqueResult" {
        mask_historical_result_metadata(value);
    }
    Ok(masked)
}

fn mask_historical_result_metadata(result: &mut Value) {
    if let Some(provenance) = result["provenance"].as_object_mut()
        && provenance.get("executionMode").and_then(Value::as_str) == Some("fixture-replay")
        && provenance
            .get("sourceRevision")
            .and_then(Value::as_str)
            .is_some_and(|revision| !revision.is_empty())
    {
        provenance.remove("sourceRevision");
        provenance.remove("executionMode");
    }
    if let Some(artifacts) = result["nativeArtifacts"].as_array_mut() {
        for artifact in artifacts.iter_mut().filter_map(Value::as_object_mut) {
            if artifact
                .get("digest")
                .and_then(Value::as_str)
                .is_some_and(|digest| !digest.is_empty())
            {
                artifact.remove("digest");
            }
        }
    }
}

/// Renders the retained evidence packet from its source fixtures.
///
/// # Errors
/// Returns a planning or evidence-assessment error.
pub fn render_fixture_packet(
    portfolio: &Value,
    results: &Value,
) -> Result<Value, VerificationError> {
    let plan_request = field(portfolio, "planRequest", "portfolio fixture")?;
    let references = validate_fixture_planning_references(plan_request)?;
    let evidence_references = validate_fixture_result_references(results)?;
    Ok(json!({
        "schemaVersion": "filament-verification/e02-evidence-packet/v1",
        "claimLimit": "Fixture planning and intake only; no represented external verification or fault tool executed.",
        "plan": build_verification_plan(plan_request, &references)?,
        "assessment": assess_evidence(results, &evidence_references)?,
    }))
}

/// Validates every oracle and observation envelope embedded in a results fixture.
///
/// Fixture artifact bytes are their declared identity bytes, matching the other
/// synthetic fixture references in this module.
///
/// # Errors
/// Returns a strict shared-reference refusal for any unsupported or mismatched envelope.
pub fn validate_fixture_result_references(
    results: &Value,
) -> Result<Vec<ValidatedSharedReference>, VerificationError> {
    let mut envelopes = Vec::new();
    for result in arrays_field(results, "results", "results fixture")? {
        for contribution in arrays_field(result, "oracleContributions", "result")? {
            envelopes.push(field(contribution, "oracleRef", "oracle contribution")?);
            envelopes.push(field(
                contribution,
                "observationRef",
                "oracle contribution",
            )?);
        }
    }
    validate_fixture_envelopes(&envelopes)
}

fn validate_portfolio(value: &Value) -> Result<usize, VerificationError> {
    validate_schema_definition("PortfolioFixture", value)?;
    let request = field(value, "planRequest", "portfolio fixture")?;
    validate_contract(field(request, "policy", "plan request")?.clone())?;
    let capabilities = arrays_field(request, "capabilities", "plan request")?;
    for capability in capabilities {
        validate_contract(capability.clone())?;
    }
    for property in arrays_field(request, "properties", "plan request")? {
        validate_schema_definition("PropertyInventoryItem", property)?;
    }
    let references = validate_fixture_planning_references(request)?;
    validate_contract(build_verification_plan(request, &references)?)?;
    Ok(2 + capabilities.len())
}

fn validate_fixture_planning_references(
    request: &Value,
) -> Result<Vec<ValidatedSharedReference>, VerificationError> {
    let mut envelopes = Vec::new();
    for property in arrays_field(request, "properties", "plan request")? {
        let input = field(property, "input", "property")?;
        match string_field(input, "kind", "property input")? {
            "state" => envelopes.push(field(input, "snapshotRef", "state input")?),
            "trace" => envelopes.push(field(input, "traceRef", "trace input")?),
            "fault" => {
                envelopes.push(field(input, "faultModelRef", "fault input")?);
                envelopes.push(field(input, "mitigationOracleRef", "fault input")?);
            }
            "manual" => {
                envelopes.push(field(input, "reviewProcedureRef", "manual input")?);
            }
            "relational" => {}
            kind => {
                return Err(VerificationError::new(
                    VerificationErrorCode::SchemaViolation,
                    "unknown property input kind",
                )
                .with_context("input_kind", kind));
            }
        }
    }
    validate_fixture_envelopes(&envelopes)
}

fn validate_fixture_envelopes(
    envelopes: &[&Value],
) -> Result<Vec<ValidatedSharedReference>, VerificationError> {
    let mut support = ReferenceSupport::default();
    let mut expectations = Vec::with_capacity(envelopes.len());
    for envelope in envelopes {
        let value = field(envelope, "value", "shared artifact envelope")?;
        let reference: ArtifactRef = serde_json::from_value(value.clone()).map_err(|error| {
            VerificationError::new(VerificationErrorCode::InvalidWire, error.to_string())
        })?;
        support
            .wire_versions
            .entry(reference.wire.identity.clone())
            .or_default()
            .insert(reference.wire.version.clone());
        expectations.push(ArtifactExpectation {
            bytes: Some(reference.identity.as_bytes().to_vec()),
            reference,
        });
    }
    let mut reader = SharedReferenceReader::new(support);
    envelopes
        .iter()
        .zip(expectations)
        .map(|(envelope, expectation)| {
            let bytes = serde_json::to_vec(envelope).map_err(|error| {
                VerificationError::new(VerificationErrorCode::InvalidJson, error.to_string())
            })?;
            reader.read(&bytes, &ReferenceExpectation::Artifact(expectation))
        })
        .collect()
}

fn validate_results(value: &Value) -> Result<usize, VerificationError> {
    validate_schema_definition("ResultsFixture", value)?;
    for property in arrays_field(value, "inventory", "results fixture")? {
        validate_schema_definition("EvidenceObligation", property)?;
    }
    let results = arrays_field(value, "results", "results fixture")?;
    for result in results {
        validate_contract(result.clone())?;
    }
    Ok(results.len())
}

fn validate_catalog(value: &Value) -> Result<usize, VerificationError> {
    validate_schema_definition("QuoinCatalogFixture", value)?;
    let snapshot = adapt_quoin_catalog(value)?;
    let techniques = arrays_field(&snapshot, "techniques", "adapted catalog")?;
    for technique in techniques {
        validate_contract(technique.clone())?;
    }
    Ok(techniques.len())
}

fn validate_advice(value: &Value) -> Result<usize, VerificationError> {
    validate_schema_definition("QuoinAdviceFixture", value)?;
    let cases = arrays_field(value, "cases", "advice fixture")?;
    let advice = arrays_field(value, "advice", "advice fixture")?;
    if cases.len() != advice.len() {
        return Err(VerificationError::new(
            VerificationErrorCode::InvalidInput,
            "Quoin advice fixture cases and advice must have equal lengths",
        ));
    }
    for item in advice {
        adapt_quoin_advice(item)?;
    }
    Ok(0)
}

fn io_error(path: &Path, error: &std::io::Error) -> VerificationError {
    VerificationError::new(VerificationErrorCode::IoFailure, error.to_string())
        .with_context("path", path.display().to_string())
}
