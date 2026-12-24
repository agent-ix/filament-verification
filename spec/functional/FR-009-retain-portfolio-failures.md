---
id: FR-009
title: "Retain bounded portfolio failures as results"
type: FR
relationships:
  - target: "ix://agent-ix/filament-verification/US-003"
    type: "implements"
  - target: "ix://agent-ix/filament-verification/FR-004"
    type: "depends_on"
  - target: "ix://agent-ix/filament-verification/FR-001"
    type: "depends_on"
  - target: "ix://agent-ix/filament-verification/FR-002"
    type: "depends_on"
  - target: "ix://agent-ix/filament-verification/FR-005"
    type: "depends_on"
  - target: "ix://agent-ix/filament-verification/FR-006"
    type: "depends_on"
  - target: "ix://agent-ix/filament-verification/FR-007"
    type: "depends_on"
  - target: "ix://agent-ix/filament-verification/FR-008"
    type: "depends_on"
---
# FR-009: Retain bounded portfolio failures as results

## Description

When the bounded local portfolio executes a catalog check, the portfolio runner SHALL return a schema-valid `TechniqueResult` for a satisfied property, a violated property, or a failed execution.

## Behavior

- The portfolio runner SHALL inject one fault into the catalog adapter by
  removing one named method from its output, and SHALL run the parity check
  against the faulted output.
- The portfolio runner SHALL bind the fault description to a property of input
  kind `fault`, carrying `faultModelRef`, the mitigation oracle reference and
  the requested injection site
  ([FR-015](./FR-015-preserve-role-specific-inputs.md)). The injection alters
  only an in-process copy of adapter output, so the runner supplies the
  environment and observation prerequisites itself, and supplies the injection
  binding only when the adapter output holds the target.
- Before any check runs, the portfolio runner SHALL build a gate plan over the
  fault property alone. When the adapter output holds the target and the gate
  plan's fault task has `invocationAllowed` false, the runner SHALL NOT inject,
  and SHALL retain a `not-run` result. The published plan is a second plan,
  built after the checks over the whole inventory and the recorded trace.
- The selection policy of the portfolio SHALL carry a `validUntil` 30 days after
  the date it was authored or renewed. A renewal is a reviewed source change
  that raises the policy version. A run after `validUntil` plans against a stale
  policy ([FR-005](./FR-005-build-verification-plans.md)-AC-4).
- The parity and fault results SHALL name the bound mitigation oracle with
  relation `shared`, and each trace contribution SHALL be `derived` from one
  result that the trace records.
- The portfolio runner SHALL record each check as it finishes, in execution
  order, with its execution status and whether each passed, and SHALL bind that
  record to a property of input kind `trace`, carrying `traceRef`, the clock
  profile and the completion statement.
- The report SHALL carry an `artifacts` array of `{reference, payload}` entries,
  one for each distinct reference of role `review-procedure`, `oracle`,
  `observation`, `fault-model` or `trace` that the report names. `payload` is
  the exact text whose bytes the strict reader accepted for that reference.
- The portfolio runner SHALL NOT emit a `review-disposition`; the external
  caller supplies it ([FR-021](./FR-021-bind-portfolio-report.md)).

## Inputs

- Source revision, production time, pinned catalog snapshot, and catalog adapter.

## Outputs

- A bounded portfolio report containing a plan, five results, the producer
  artifacts, effort observations, an assessment, and claim limits.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-009-AC-1 | Catalog parity compares complete method records keyed by `techniqueId`, independent of source array order. | Test (TC-018) |
| FR-009-AC-2 | Reversing or rotating unique catalog methods leaves adapted technique output unchanged. | Test (TC-018) |
| FR-009-AC-3 | A parity mismatch returns a completed result with logical outcome violated and an assessed violated obligation. | Test (TC-019) |
| FR-009-AC-4 | An adapter exception returns failed results with logical outcome not-evaluated and assessed failed obligations. | Test (TC-019) |
| FR-009-AC-5 | The manual inspection result remains not-run until a verification owner supplies a disposition. | Test (TC-020) |
| FR-009-AC-6 | The report's claim limit states that the only fault exercised is one injected in-process adapter fault, and that no external method, parser, external fault tool, or human review is claimed. | Inspection (TC-020) |
| FR-009-AC-7 | The fault result is satisfied only when the parity check reports the removed method as missing; a fault that cannot be injected returns a failed execution with logical outcome not-evaluated, and a fault the plan does not permit is not-run and not-evaluated. | Test (TC-053) |
| FR-009-AC-8 | The trace payload lists the executed checks in order with their outcomes, and the trace result is not-evaluated when any recorded check failed to execute. | Test (TC-053) |
| FR-009-AC-9 | Every `review-procedure`, `oracle`, `observation`, `fault-model` and `trace` reference in the report has exactly one artifact entry, and the strict reader accepts that reference with the entry's payload bytes. | Test (TC-053) |
| FR-009-AC-10 | The assessment reports the parity, fault and trace results as one correlated-oracle component. | Test (TC-053) |
| FR-009-AC-11 | A run at the selection policy's `validUntil` plans the policy as current and permits the fault task; a run one second later plans it as stale, and the fault result is not-run and not-evaluated. | Test (TC-053) |

## Dependencies

- Implements [US-003](../usecase/US-003-detect-compatibility-regressions.md).
- Uses the portable adapter behavior in [FR-004](./FR-004-adapt-quoin-catalog.md).
