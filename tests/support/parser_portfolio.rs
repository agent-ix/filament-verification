// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Native protocol fixture inputs shared by the parser and report tests.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use engineering_assurance::producer_execution::{ContentDigest, ProducerDescriptor};
use filament_verification::fixtures::validate_fixture_result_references;
use filament_verification::measurement::measurement_observation;
use filament_verification::native_process::NativeProcessExecutor;
use filament_verification::parser_portfolio::{
    MeasuredParserPortfolio, ParserDiagnostic, ParserPortfolioRequest, ParserPortfolioSelection,
    ParserSource, collect_parser_portfolio_measurements,
};
use filament_verification::shared_reference::ValidatedSharedReference;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use tempfile::TempDir;

use super::current_reference::current_specimen;
use super::reference_proofs::{artifact_envelope, artifact_proof};

pub struct Candidate {
    root: TempDir,
    executable: PathBuf,
    pub valid: PathBuf,
    mutation: PathBuf,
}

impl Candidate {
    pub fn new() -> Self {
        let built = Path::new(env!("CARGO_BIN_EXE_native-process-fixture"));
        let parent = built.parent().expect("fixture build directory");
        let root = tempfile::Builder::new()
            .prefix("filament-verification-parser-")
            .tempdir_in(parent)
            .expect("candidate root");
        let executable = root.path().join("fsl");
        fs::hard_link(built, &executable).expect("immutable fixture link");
        let valid = root.path().join("valid.native");
        let mutation = root.path().join("mutation.native");
        fs::write(&valid, b"clause\ninvariant\n").expect("valid source");
        fs::write(&mutation, b"clause\ninvarianx\n").expect("mutation source");
        Self {
            root,
            executable,
            valid,
            mutation,
        }
    }

    pub fn executor(&self) -> NativeProcessExecutor {
        NativeProcessExecutor::admit(self.root.path(), &self.executable).expect("admit fixture")
    }
}

pub fn retained() -> Value {
    current_specimen(
        serde_json::from_str(include_str!("../../evidence/local-catalog-portfolio.json"))
            .expect("retained portfolio template"),
    )
}

fn context(result: &Value, result_id: &str) -> Value {
    let mut context = result.clone();
    let fields = context.as_object_mut().expect("result object");
    for field in [
        "contractVersion",
        "kind",
        "producedAt",
        "execution",
        "logical",
        "activation",
        "participation",
        "nativeArtifacts",
    ] {
        fields.remove(field);
    }
    fields.insert("resultId".into(), json!(result_id));
    context
}

pub fn request(
    candidate: &Candidate,
    formatted_revision: &str,
) -> (ParserPortfolioRequest, Vec<ValidatedSharedReference>) {
    let mut retained = retained();
    let subjects = json!([
        artifact_envelope("source", "vp04:valid", "text/plain"),
        artifact_envelope("source", "vp04:mutation", "text/plain"),
    ]);
    for property in retained["plan"]["inventory"]
        .as_array_mut()
        .expect("inventory")
    {
        property["subjectRefs"] = subjects.clone();
        property["dependencyClosure"] = json!("closure:vp04");
        property["executionScope"]["revision"] = json!("candidate-r1");
    }
    for result in retained["results"].as_array_mut().expect("results") {
        result["subjectRefs"] = subjects.clone();
        result["dependencyClosure"] = json!("closure:vp04");
        result["executionScope"]["revision"] = json!("candidate-r1");
    }
    let results = retained["results"].as_array().expect("retained results");
    let direct = context(&results[0], "VP04-DIRECT");
    let roundtrip = context(&results[1], "VP04-ROUNDTRIP");
    let adverse = context(&results[0], "VP04-ADVERSE");
    let manual = context(&results[2], "VP04-MANUAL");
    let packet = json!({"results": [results[0].clone(), results[1].clone(), results[0].clone(), results[2].clone()]});
    let references = validate_fixture_result_references(&packet).expect("strict contribution refs");
    let valid_bytes = fs::read(&candidate.valid).expect("valid bytes");
    let executable_bytes = fs::read(&candidate.executable).expect("candidate bytes");
    let mutation_bytes = fs::read(&candidate.mutation).expect("mutation bytes");
    let selection = ParserPortfolioSelection {
        producer: ProducerDescriptor {
            name: "filament-verification-local-portfolio".into(),
            version: "1".into(),
            source_revision: "candidate-r1".into(),
            executable: candidate.executable.to_str().unwrap().into(),
            executable_digest: ContentDigest::of_bytes(&executable_bytes),
        },
        candidate: artifact_proof(
            &artifact_envelope(
                "executable-projection",
                "candidate:vp04",
                "application/octet-stream",
            ),
            &executable_bytes,
        ),
        subject: artifact_proof(
            &artifact_envelope("source", "vp04:valid", "text/plain"),
            &valid_bytes,
        ),
        mutation: artifact_proof(
            &artifact_envelope("source", "vp04:mutation", "text/plain"),
            &mutation_bytes,
        ),
        closure: artifact_proof(
            &artifact_envelope("dependency-closure", "closure:vp04", "text/plain"),
            b"declared dependency closure",
        ),
        environment: artifact_proof(
            &artifact_envelope("environment", "environment:vp04", "application/json"),
            b"{}",
        ),
    };
    (
        ParserPortfolioRequest {
            execution_id: "VP04-EXECUTION".into(),
            selection,
            produced_at: retained["producedAt"].as_str().expect("producedAt").into(),
            valid_source: ParserSource {
                path: candidate.valid.clone(),
                identity: "vp04:valid".into(),
                revision: "fixture:valid".into(),
                digest: format!("sha256:{:x}", Sha256::digest(valid_bytes)),
                clauses: 4,
                imports: 1,
            },
            mutation: mutation_expectation(&candidate.mutation, &mutation_bytes),
            formatted_revision: formatted_revision.into(),
            environment: BTreeMap::new(),
            deadline_seconds: 2.0,
            plan: retained["plan"].clone(),
            direct_context: direct,
            roundtrip_context: roundtrip,
            adverse_context: adverse,
            manual_context: manual,
            observe_run: false,
        },
        references,
    )
}

fn mutation_expectation(path: &Path, bytes: &[u8]) -> ParserDiagnostic {
    let digest = format!("sha256:{:x}", Sha256::digest(bytes));
    ParserDiagnostic {
        identity: "vp04:mutation".into(),
        revision: "fixture:mutation".into(),
        path: path.to_path_buf(),
        expected: json!({
            "status": "refused", "phase": "parse", "code": "invalid_syntax",
            "source": {"identity": "vp04:mutation", "digest": digest},
            "path": path.to_string_lossy(),
            "span": {
                "start": {"byte": 249, "line": 6, "column": 1},
                "end": {"byte": 258, "line": 6, "column": 10}
            },
            "message": "expected a clause keyword"
        }),
        digest,
    }
}

pub fn collect(
    executor: &NativeProcessExecutor,
    request: &ParserPortfolioRequest,
    references: &[ValidatedSharedReference],
) -> MeasuredParserPortfolio {
    let context = json!({
        "population": "exact parser candidate and fixture pair",
        "exclusions": ["other parsers"],
        "clock": "monotonic-process-local",
        "commandOrder": ["setup", "direct-parse", "parse-format-reparse", "complete-run"],
        "cacheTreatment": "fresh individual execution directories",
        "environmentalDifferences": ["none observed"],
        "uncertainty": "bounded sample",
        "alternativeExplanations": ["host scheduling"],
    });
    collect_parser_portfolio_measurements(
        executor,
        request,
        references,
        measurement_observation("setup", "setup", 0, "1", None).expect("setup observation"),
        &context,
    )
    .expect("measured portfolio")
}

pub fn measured_report_core(measured: &MeasuredParserPortfolio) -> Value {
    let plan = &measured.execution()["plan"];
    json!({
        "schemaVersion": "filament-verification.vp04-report-core/v1",
        "reportId": "native-current-report",
        "candidateRef": artifact_envelope("executable-projection", "candidate:vp04", "application/octet-stream"),
        "subjectRef": artifact_envelope("source", "vp04:valid", "text/plain"),
        "mutationRef": artifact_envelope("source", "vp04:mutation", "text/plain"),
        "dependencyClosureRef": artifact_envelope("dependency-closure", "closure:vp04", "text/plain"),
        "environmentRef": artifact_envelope("environment", "environment:vp04", "application/json"),
        "commands": measured.execution()["commands"], "plan": plan,
        "taskIds": plan["tasks"].as_array().unwrap().iter().map(|task| &task["taskId"]).collect::<Vec<_>>(),
        "nativeRuns": measured.execution()["nativeRuns"], "results": measured.execution()["results"],
        "assessment": measured.execution()["assessment"], "assessedAt": measured.assessed_at(),
        "measurements": measured.measurements(),
        "interpretation": "These observations describe only the selected filament-specification revision and exact fixture pair.",
        "claimLimits": [
            "The run establishes only the declared parser syntax responses and format stability for these fixtures.",
            "Quoin retains ownership of evidence interpretation and sufficiency."
        ],
        "producers": [measured.selection().producer.name], "adapters": ["native-rust"],
        "evidenceOwner": "Quoin", "sufficiencyDecision": "not-made",
    })
}
