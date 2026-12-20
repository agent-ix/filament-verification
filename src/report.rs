// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Sealing and external-disposition binding for the VP04 domain report.
//!
//! Governing requirement: FR-021.

use engineering_assurance::producer_execution::ContentDigest;
use ix_trace_rs::implements;
use serde_json::{Value, json};
use std::collections::BTreeSet;

use crate::contracts::{
    VerificationError, VerificationErrorCode, jcs_equal, jcs_sha256, validate_schema_definition,
};
use crate::evidence::assess_evidence;
use crate::measurement::validate_measurement_series;
use crate::parser_portfolio::{MeasuredParserPortfolio, ParserPortfolioSelection};
use crate::shared_reference::{
    ValidatedSharedReference, parse_strict_bounded_json, reference_key, reference_matches,
    reference_sequence_matches, validate_proof_consistency,
};

/// One exact externally validated human disposition artifact.
#[derive(Clone, Copy, Debug)]
pub struct DispositionInput<'a> {
    /// Exact shared artifact-reference envelope retained in the report.
    pub reference: &'a Value,
    /// Opaque proof that the strict shared-reference reader accepted the envelope and bytes.
    pub validated_reference: &'a ValidatedSharedReference,
    /// Presented disposition payload bytes, compared with the proof's acquired bytes.
    pub bytes: &'a [u8],
}

/// Seals a validated automated core and binds zero or one exact human disposition.
///
/// The supplied core must agree with the evidence retained by the collector.
/// The digest covers the core alone. An absent disposition yields an incomplete
/// report; the function does not create, authenticate, persist, or orchestrate
/// human evidence.
///
/// # Errors
/// Returns the stable FR-021 refusal codes for duplicate, foreign, unsupported,
/// or digest-invalid dispositions, and schema errors for an invalid core.
#[implements("FR-021-AC-6", "FR-021-AC-7")]
pub fn assemble_portfolio_report(
    core: &Value,
    collected: &MeasuredParserPortfolio,
    validated_references: &[ValidatedSharedReference],
    selected_procedure: &Value,
    validated_procedure: &ValidatedSharedReference,
    expected_reviewer: &str,
    dispositions: &[DispositionInput<'_>],
) -> Result<Value, VerificationError> {
    validate_schema_definition("Vp04AutomatedReportCore", core)?;
    let execution_selection = collected.selection();
    let supplied_proofs = || {
        validated_references
            .iter()
            .chain(std::iter::once(validated_procedure))
    };
    validate_proof_consistency(supplied_proofs())?;
    let admitted_proofs = || {
        collected
            .validated_references()
            .iter()
            .chain(execution_selection.proofs().map(|(_, _, proof)| proof))
    };
    validate_proof_consistency(supplied_proofs().chain(admitted_proofs())).map_err(|error| {
        invalid_core("report proofs disagree with the admitted collection")
            .with_context("cause", error.code().as_str())
    })?;
    validate_core_references(core, execution_selection)?;
    validate_measurement_bindings(core)?;
    validate_reproduction_bindings(core, execution_selection)?;
    validate_selected_reference(selected_procedure, validated_procedure, "review-procedure")?;
    validate_core_bindings(core, selected_procedure)?;
    validate_core_assessment(core, collected.validated_references())?;
    validate_collected_evidence(core, collected)?;
    if expected_reviewer.is_empty() {
        return Err(foreign("selected reviewer identity is empty"));
    }
    if dispositions.len() > 1 {
        return Err(VerificationError::new(
            VerificationErrorCode::DuplicateDisposition,
            "more than one disposition was supplied",
        ));
    }

    let core_digest = jcs_sha256(core).map_err(|error| {
        VerificationError::new(
            VerificationErrorCode::InvalidReportDigest,
            "automated report core cannot be digested",
        )
        .with_context("cause", error.code().as_str())
    })?;
    let (disposition_ref, disposition, status) = if let Some(input) = dispositions.first() {
        validate_proof_consistency(
            supplied_proofs()
                .chain(admitted_proofs())
                .chain(std::iter::once(input.validated_reference)),
        )?;
        let disposition =
            validate_disposition(input, &core_digest, selected_procedure, expected_reviewer)?;
        (input.reference.clone(), disposition, "final")
    } else {
        (Value::Null, Value::Null, "incomplete")
    };
    let report = json!({
        "schemaVersion": "filament-verification.vp04-report/v1",
        "core": core,
        "coreDigest": core_digest,
        "dispositionRef": disposition_ref,
        "disposition": disposition,
        "status": status,
    });
    validate_schema_definition("Vp04PortfolioReport", &report)?;
    Ok(report)
}

#[implements("FR-021-AC-2", "FR-021-AC-6")]
fn validate_collected_evidence(
    core: &Value,
    collected: &MeasuredParserPortfolio,
) -> Result<(), VerificationError> {
    for field in ["commands", "plan", "nativeRuns", "results", "assessment"] {
        if !jcs_equal(&core[field], &collected.execution()[field])? {
            return Err(
                invalid_core("report evidence differs from the admitted collection")
                    .with_context("field", field),
            );
        }
    }
    if core["assessedAt"] != collected.assessed_at()
        || !jcs_equal(&core["measurements"], collected.measurements())?
    {
        return Err(invalid_core(
            "report measurements or assessment time differ from the admitted collection",
        ));
    }
    Ok(())
}

fn validate_reproduction_bindings(
    core: &Value,
    selection: &ParserPortfolioSelection,
) -> Result<(), VerificationError> {
    let candidate = &selection.producer;
    let closure_identity = core
        .pointer("/dependencyClosureRef/value/identity")
        .and_then(Value::as_str)
        .ok_or_else(|| invalid_core("dependency-closure identity is absent"))?;
    let selected_subjects = json!([core["subjectRef"], core["mutationRef"]]);
    let inventory = core["plan"]["inventory"]
        .as_array()
        .ok_or_else(|| invalid_core("report plan inventory is absent"))?;
    let results = core["results"]
        .as_array()
        .ok_or_else(|| invalid_core("report results are absent"))?;
    if inventory.is_empty() || results.is_empty() {
        return Err(invalid_core(
            "report reproduction inventory or results are empty",
        ));
    }
    for property in inventory {
        if property["dependencyClosure"] != closure_identity
            || property["executionScope"]["revision"] != candidate.source_revision
            || property["resultBinding"]["producer"] != candidate.name
            || property["resultBinding"]["producerVersion"] != candidate.version
            || !reference_sequence_matches(&property["subjectRefs"], &selected_subjects)?
        {
            return Err(invalid_core(
                "plan inventory differs from the selected candidate, sources, or closure",
            ));
        }
    }
    for result in results {
        if result["dependencyClosure"] != closure_identity
            || result["executionScope"]["revision"] != candidate.source_revision
            || result["provenance"]["producer"] != candidate.name
            || result["provenance"]["producerVersion"] != candidate.version
            || !reference_sequence_matches(&result["subjectRefs"], &selected_subjects)?
        {
            return Err(invalid_core(
                "result differs from the selected candidate, sources, or closure",
            ));
        }
    }
    Ok(())
}

fn validate_measurement_bindings(core: &Value) -> Result<(), VerificationError> {
    let candidate = core["candidateRef"]["value"]["identity"]
        .as_str()
        .ok_or_else(|| invalid_core("report candidate identity is absent"))?;
    let environment = core["environmentRef"]["value"]["identity"]
        .as_str()
        .ok_or_else(|| invalid_core("report environment identity is absent"))?;
    validate_measurement_series(&core["measurements"], candidate, environment).map_err(|error| {
        invalid_core("report measurements differ from the retained selection")
            .with_context("cause", error.code().as_str())
    })
}

fn validate_core_references(
    core: &Value,
    selection: &ParserPortfolioSelection,
) -> Result<(), VerificationError> {
    for (field, expected_role, proof) in selection.proofs() {
        let reference = core
            .get(field)
            .ok_or_else(|| invalid_core("report core reference is absent"))?;
        let canonical = reference_key(reference)?;
        let accepted = proof
            .reference_key()
            .is_some_and(|(key, role)| key == canonical && role == expected_role);
        if !accepted {
            return Err(invalid_core(
                "report core reference has no exact strict-reader proof",
            ));
        }
    }
    let (_, bytes) = selection
        .candidate
        .artifact()
        .ok_or_else(|| invalid_core("candidate has no exact artifact proof"))?;
    if ContentDigest::of_bytes(bytes) != selection.producer.executable_digest {
        return Err(invalid_core(
            "selected producer differs from the candidate proof",
        ));
    }
    Ok(())
}

fn validate_core_assessment(
    core: &Value,
    validated_references: &[ValidatedSharedReference],
) -> Result<(), VerificationError> {
    let packet = json!({
        "asOf": core["assessedAt"],
        "inventory": core["plan"]["inventory"],
        "results": core["results"],
    });
    let expected = assess_evidence(&packet, validated_references)?;
    if !jcs_equal(&core["assessment"], &expected)? {
        return Err(invalid_core(
            "report core assessment does not recompute from its plan and results",
        ));
    }
    Ok(())
}

fn validate_core_bindings(
    core: &Value,
    selected_procedure: &Value,
) -> Result<(), VerificationError> {
    let tasks = core
        .pointer("/plan/tasks")
        .and_then(Value::as_array)
        .ok_or_else(|| invalid_core("report core has no plan tasks"))?;
    let task_ids = tasks
        .iter()
        .filter_map(|task| task.get("taskId").and_then(Value::as_str))
        .collect::<Vec<_>>();
    let reported_ids = core["taskIds"]
        .as_array()
        .ok_or_else(|| invalid_core("report core task IDs are absent"))?;
    if reported_ids.len() != task_ids.len()
        || reported_ids
            .iter()
            .zip(&task_ids)
            .any(|(reported, planned)| reported.as_str() != Some(planned))
    {
        return Err(invalid_core("report core task IDs differ from its plan"));
    }
    validate_result_bindings(core, tasks)?;

    let manual_tasks = tasks
        .iter()
        .filter(|task| task.pointer("/input/kind").and_then(Value::as_str) == Some("manual"))
        .collect::<Vec<_>>();
    if manual_tasks.len() != 1 {
        return Err(invalid_core(
            "report core must retain exactly one manual disposition task",
        ));
    }
    let manual = manual_tasks[0];
    if manual["invocationAllowed"] != false
        || !reference_matches(&manual["input"]["reviewProcedureRef"], selected_procedure)?
    {
        return Err(foreign(
            "report core manual task differs from the selected review procedure",
        ));
    }
    let manual_id = manual["taskId"]
        .as_str()
        .ok_or_else(|| invalid_core("manual task has no ID"))?;
    for result in core["results"]
        .as_array()
        .ok_or_else(|| invalid_core("report core results are absent"))?
    {
        if result["taskId"] == manual_id
            && (result.pointer("/execution/status").and_then(Value::as_str) != Some("not-run")
                || result.pointer("/logical/outcome").and_then(Value::as_str)
                    != Some("not-evaluated"))
        {
            return Err(invalid_core(
                "manual disposition task has a fabricated execution result",
            ));
        }
    }
    validate_run_bindings(core)
}

fn validate_result_bindings(core: &Value, tasks: &[Value]) -> Result<(), VerificationError> {
    let plan_id = core["plan"]["planId"]
        .as_str()
        .ok_or_else(|| invalid_core("report plan ID is absent"))?;
    let results = core["results"]
        .as_array()
        .ok_or_else(|| invalid_core("report core results are absent"))?;
    let mut result_ids = BTreeSet::new();
    let mut represented_tasks = BTreeSet::new();
    for result in results {
        let result_id = result["resultId"]
            .as_str()
            .ok_or_else(|| invalid_core("result ID is absent"))?;
        let task_id = result["taskId"]
            .as_str()
            .ok_or_else(|| invalid_core("result task ID is absent"))?;
        let technique_id = result["techniqueId"]
            .as_str()
            .ok_or_else(|| invalid_core("result technique ID is absent"))?;
        let task = tasks
            .iter()
            .find(|task| task["taskId"] == task_id)
            .ok_or_else(|| invalid_core("result names no retained plan task"))?;
        let manual = task.pointer("/input/kind").and_then(Value::as_str) == Some("manual");
        let valid_execution_binding = if manual {
            task["invocationAllowed"] == false
                && result.pointer("/execution/status").and_then(Value::as_str) == Some("not-run")
                && result.pointer("/logical/outcome").and_then(Value::as_str)
                    == Some("not-evaluated")
        } else {
            task["readiness"] == "ready" && task["invocationAllowed"] == true
        };
        if !result_ids.insert(result_id)
            || result["planId"] != plan_id
            || task["kind"] != "verification"
            || task["techniqueId"] != technique_id
            || !valid_execution_binding
        {
            return Err(invalid_core(
                "result identity or execution binding differs from its ready plan task",
            ));
        }
        if !manual {
            represented_tasks.insert(task_id);
        }
    }
    for task in tasks.iter().filter(|task| {
        task["kind"] == "verification"
            && task["readiness"] == "ready"
            && task["invocationAllowed"] == true
    }) {
        let task_id = task["taskId"]
            .as_str()
            .ok_or_else(|| invalid_core("ready task ID is absent"))?;
        if !represented_tasks.contains(task_id) {
            return Err(invalid_core("ready plan task has no retained result"));
        }
    }
    let manual_task_ids = tasks
        .iter()
        .filter(|task| task.pointer("/input/kind").and_then(Value::as_str) == Some("manual"))
        .filter_map(|task| task["taskId"].as_str())
        .collect::<BTreeSet<_>>();
    let manual_result_count = results
        .iter()
        .filter(|result| {
            result["taskId"]
                .as_str()
                .is_some_and(|task_id| manual_task_ids.contains(task_id))
        })
        .count();
    if manual_result_count != manual_task_ids.len() {
        return Err(invalid_core(
            "each manual plan task must have one retained not-run result",
        ));
    }
    Ok(())
}

fn validate_run_bindings(core: &Value) -> Result<(), VerificationError> {
    let commands = core["commands"]
        .as_array()
        .ok_or_else(|| invalid_core("report core commands are absent"))?;
    let command_ids = commands
        .iter()
        .filter_map(|command| command.get("commandId").and_then(Value::as_str))
        .collect::<BTreeSet<_>>();
    if command_ids.len() != commands.len() {
        return Err(invalid_core("report core repeats a command ID"));
    }
    let runs = core["nativeRuns"]
        .as_array()
        .ok_or_else(|| invalid_core("report core native runs are absent"))?;
    let mut run_ids = BTreeSet::new();
    let mut run_command_ids = BTreeSet::new();
    for run in runs {
        let run_id = run["runId"]
            .as_str()
            .ok_or_else(|| invalid_core("native run has no ID"))?;
        let command_id = run["commandId"]
            .as_str()
            .ok_or_else(|| invalid_core("native run has no command ID"))?;
        if !run_ids.insert(run_id)
            || !run_command_ids.insert(command_id)
            || !command_ids.contains(command_id)
        {
            return Err(invalid_core(
                "native run or command binding is duplicated or foreign",
            ));
        }
        if run["status"] == "completed" {
            let command = commands
                .iter()
                .find(|command| command["commandId"] == command_id)
                .ok_or_else(|| invalid_core("completed run command is absent"))?;
            if run["observedExitCode"] != command["expectedExitCode"] {
                return Err(invalid_core(
                    "completed native run observed a different exit status",
                ));
            }
        }
    }
    if run_command_ids != command_ids {
        return Err(invalid_core(
            "report core commands and native runs are not one-to-one",
        ));
    }
    Ok(())
}

fn validate_disposition(
    input: &DispositionInput<'_>,
    core_digest: &str,
    selected_procedure: &Value,
    expected_reviewer: &str,
) -> Result<Value, VerificationError> {
    let selected_bytes = validate_selected_reference(
        input.reference,
        input.validated_reference,
        "review-disposition",
    )?;
    if input.bytes != selected_bytes {
        return Err(VerificationError::new(
            VerificationErrorCode::InvalidReportDigest,
            "disposition bytes differ from the exact acquired payload",
        ));
    }
    let disposition = parse_strict_bounded_json(input.bytes)
        .map_err(|_| unsupported("disposition bytes are not strict bounded JSON"))?;
    if let Err(error) = validate_schema_definition("Vp04ReviewDisposition", &disposition) {
        let invalid_digest = disposition
            .get("coreDigest")
            .and_then(Value::as_str)
            .is_none_or(|digest| !valid_jcs_digest(digest));
        let code = if invalid_digest {
            VerificationErrorCode::InvalidReportDigest
        } else {
            VerificationErrorCode::UnsupportedDisposition
        };
        return Err(
            VerificationError::new(code, "disposition payload is unsupported")
                .with_context("cause", error.code().as_str()),
        );
    }
    if disposition["coreDigest"] != core_digest {
        return Err(foreign("disposition names another automated report core"));
    }
    if disposition["reviewer"] != expected_reviewer {
        return Err(foreign("disposition names another reviewer"));
    }
    if !reference_matches(&disposition["procedureRef"], selected_procedure)? {
        return Err(foreign("disposition names another review procedure"));
    }
    Ok(disposition)
}

fn validate_selected_reference<'a>(
    reference: &Value,
    validated: &'a ValidatedSharedReference,
    expected_role: &str,
) -> Result<&'a [u8], VerificationError> {
    let Some((canonical, role, bytes)) = validated.artifact_proof() else {
        return Err(unsupported("shared reference is not an artifact reference"));
    };
    if role != expected_role {
        return Err(unsupported("shared reference has the wrong role"));
    }
    if reference_key(reference)? != canonical {
        return Err(unsupported(
            "supplied reference differs from its strict-reader proof",
        ));
    }
    Ok(bytes)
}

fn valid_jcs_digest(value: &str) -> bool {
    value.len() == 75
        && value.strip_prefix("sha256-jcs:").is_some_and(|hex| {
            hex.bytes()
                .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
        })
}

fn foreign(message: impl Into<String>) -> VerificationError {
    VerificationError::new(VerificationErrorCode::ForeignDisposition, message.into())
}

fn unsupported(message: impl Into<String>) -> VerificationError {
    VerificationError::new(
        VerificationErrorCode::UnsupportedDisposition,
        message.into(),
    )
}

fn invalid_core(message: impl Into<String>) -> VerificationError {
    VerificationError::new(VerificationErrorCode::SchemaViolation, message.into())
}
