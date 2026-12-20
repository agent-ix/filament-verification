---
id: FR-021
title: "Bind the portfolio report and human disposition"
type: FR
relationships:
  - target: "ix://agent-ix/filament-verification/US-002"
    type: "implements"
  - target: "ix://agent-ix/filament-verification/US-003"
    type: "implements"
  - target: "ix://agent-ix/filament-verification/FR-008"
    type: "depends_on"
  - target: "ix://agent-ix/filament-verification/FR-016"
    type: "depends_on"
  - target: "ix://agent-ix/filament-verification/FR-019"
    type: "depends_on"
  - target: "ix://agent-ix/filament-verification/FR-020"
    type: "depends_on"
---
# FR-021: Bind the portfolio report and human disposition

## Description

When VP04 constructs its domain report payload, the VP04 report-core builder SHALL seal the automated core before attaching exactly one external human disposition that refers to that core without creating a circular digest.

## Inputs

- The exact plan, results, assessment, effort observations, interpretation, and claim limits produced under [FR-019](./FR-019-execute-bounded-parser-portfolio.md) and [FR-020](./FR-020-record-portfolio-effort.md).
- The independently retained execution selection, including its candidate
  descriptor and exact candidate, subject, mutation, closure and environment
  proofs.
- An externally authored `review-disposition` artifact carrying exact bytes,
  provenance, reviewer identity, procedure reference, observation time, one
  allowed value, and the sealed core digest. The caller supplies the artifact
  reference, its strict-reader proof and the presented payload bytes.

## Outputs

- A closed, versioned internal VP04 report payload containing the immutable
  automated core and either no disposition or one exact verified disposition
  reference, ready for a separately owned Engineering Assurance or Quoin host.
- Stable refusal codes `schema_violation`, `duplicate_disposition`,
  `foreign_disposition`, `unsupported_disposition` and `invalid_report_digest`.

## Behavior

- The VP04 report-core builder SHALL validate the complete automated core before digesting it.
- The report-core builder SHALL bind the candidate, ordered subject and
  mutation, dependency closure and environment to the retained execution
  selection and exact strict-reader proofs. The closure proof supplies the
  exact selected manifest bytes. Its selected artifact identity supplies
  the `dependencyClosure` field in plan and results.
- The builder SHALL compare the execution-scope revision in both the plan and
  the result to the selected descriptor's source revision. It SHALL compare
  the bound producer name and producer version to their descriptor fields.
  Mismatched proof, provenance, closure, ordered subjects or measurement
  selection refuses as `schema_violation`.
- The builder SHALL bind both measurement identities to the retained
  execution's candidate and environment with the acquisition and admission
  proofs used in collection.
- The VP04 report-core builder SHALL compute the Verification-owned
  `sha256-jcs:<hex>` seal over the automated core alone, using [FR-008](./FR-008-use-jcs.md).
- When a disposition is supplied, the report-core builder SHALL first require
  the supplied artifact reference and its strict-reader proof to match by
  full typed reference equality under FR-016 and carry the exact
  `review-disposition` role. A mismatched reference or role receives
  `unsupported_disposition`.
- When the reference and role match, the report-core builder SHALL require
  the presented bytes to equal the exact locally acquired bytes in that proof
  before parsing the payload. Substituted bytes under the same reference
  receive `invalid_report_digest`.
- The builder SHALL require the parsed disposition's core seal, exact
  procedure reference, reviewer, observation time and value to match the
  selected report and procedure.
- When no disposition is supplied, the VP04 report-core builder SHALL retain the manual
  task as not-run and the report as incomplete.
- If multiple, foreign, unsupported, digest-invalid, or procedure-invalid
  dispositions are supplied, then the VP04 report-core builder SHALL refuse finalization
  with the corresponding stable code.

## Constraints

| ID | Constraint | Type | Validation |
|----|------------|------|------------|
| FR-021-CON-1 | The internal VP04 report definition SHALL remain outside the five-contract public root. | Contract ownership | Test |
| FR-021-CON-2 | The schema generator SHALL derive the internal VP04 report definition from the same authoritative E02 schema document. | Contract ownership | Test |
| FR-021-CON-3 | The assembler SHALL treat the disposition as external human evidence. | Claim boundary | Inspection |
| FR-021-CON-4 | The assembler SHALL NOT generate, infer, or authenticate the reviewer beyond the exact supplied provenance and selected procedure. | Claim boundary | Inspection |
| FR-021-CON-5 | The report SHALL identify Quoin as evidence owner. | Ownership | Test |
| FR-021-CON-6 | The report SHALL record sufficiency as `not-made`. | Ownership | Test |
| FR-021-CON-7 | The assembler SHALL require the exact `review-disposition` artifact role selected under FR-016. | Compatibility | Test |
| FR-021-CON-8 | The builder SHALL NOT persist evidence, implement a generic evaluation report, orchestrate Quoin, or duplicate Engineering Assurance validation, projection, fixture-generation, registry, or assurance-chain behavior. | Responsibility | Test |

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-021-AC-1 | One closed internal schema definition validates the VP04 report payload without admitting it as a sixth public contract or duplicating its Rust shape by hand. | Test (TC-037) |
| FR-021-AC-2 | The sealed core has a nonempty report ID and contains the exact candidate, subject, mutation, commands, dependency closure, environment, plan, tasks, runs, producers, adapters, assessment time, uniquely identified raw effort observations, interpretation, and claim limits needed to reproduce the automated evidence. | Test (TC-037) |
| FR-021-AC-3 | The core digest excludes the disposition, and one verified disposition artifact refers to that digest with a unique nonempty disposition ID, exact reviewer and procedure identity, observation time, and value `accept`, `revise`, or `reject`. | Test (TC-037) |
| FR-021-AC-4 | An absent disposition leaves the report incomplete; duplicate, foreign, unsupported, digest-invalid, or procedure-invalid dispositions refuse with the corresponding stable code. | Test (TC-037) |
| FR-021-AC-5 | Finalization preserves every automated result and measurement unchanged, identifies Quoin as evidence owner, records sufficiency as `not-made`, makes no claim that supplied reviewer provenance is cryptographically authenticated, and returns a payload without performing persistence or generic assurance orchestration. | Test (TC-037) |
| FR-021-AC-6 | Each independently changed candidate proof, source revision, producer version, closure selection, subject sequence or measurement identity refuses the core as `schema_violation`. | Test |
| FR-021-AC-7 | A real current bounded execution seals with its selected evidence and external disposition. Swapping the presented disposition reference for another valid reference with the same role while retaining the proof and bytes refuses as `unsupported_disposition`. Substituting the presented bytes with the reference and proof unchanged refuses as `invalid_report_digest`. | Test (TC-037) |

## Dependencies

- Implements [US-002](../usecase/US-002-assess-evidence-exactly.md) and [US-003](../usecase/US-003-detect-compatibility-regressions.md).
- Computes the report seal using [FR-008](./FR-008-use-jcs.md).
- Requires strict shared references from [FR-016](./FR-016-read-shared-references-strictly.md), bounded execution from [FR-019](./FR-019-execute-bounded-parser-portfolio.md), and effort evidence from [FR-020](./FR-020-record-portfolio-effort.md).
