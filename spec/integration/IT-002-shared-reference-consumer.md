---
id: IT-002
title: "Independent shared-reference consumer qualification"
type: IT
relationships:
  - target: "ix://agent-ix/filament-verification/FR-016"
    type: verifies
  - target: ix://agent-ix/filament-verification/FR-021
    type: verifies
  - target: ix://agent-ix/filament-verification/FR-024
    type: verifies
---
# IT-002: Independent Shared-Reference Consumer Qualification

## Objective

Qualify the current strict E02 reader and exact proof matching through
planning, evidence, report and oracle execution.

## Target Integration

Verification uses Contracts' generated wire types and offline validator,
Specification's public inputs, existing IR value objects and the
Engineering Assurance execution route.

## Preconditions

- The consumer and its resolved dependencies use the same reviewed
  Specification and Contracts releases and an aligned Contract Model.
- Current producer output and the exact local payloads are available.

## Inputs

- Current artifact and semantic producer inputs for all six verification
  roles and the exact local proof context.
- Historical selector and shape controls, raw duplicate-key and semantic
  projection controls, real parser execution and disposition evidence, and
  a frozen corpus and oracle binding with an exact invocation and result.

## Test Procedure

1. Exercise raw duplicate, selector, shape, role and projection controls.
   - IT-002-SC-01: The strict reader returns the specified outcomes before
     proof generation, including duplicate-selector precedence.
2. Carry independently validated references into planning, evidence, corpus
   and oracle execution.
   - IT-002-SC-02: Reordered features preserve proof matches, changed
     members fail matching and same-key wire or byte conflicts refuse.
3. Execute the real bounded parser portfolio and assemble its report.
   - IT-002-SC-03: Exact evidence seals the report. Changed execution
     bindings, a swapped disposition reference with the original proof and
     bytes, and substituted disposition bytes each refuse the affected action.
4. Exercise exact qualification executable, invocation and result bindings.
   - IT-002-SC-04: The selected invocation and result contribute. Substituted
     executable, request, result or source revision refuses before contribution.

## Expected Results

Record admissions and refusals by route. Historical records remain unchanged.
Complete qualification requires all four success criteria.

## Metadata

- Priority: P0
- Automation: Rust integration tests and locally executed producer routes.

## Dependencies

- Verifies [FR-016](../functional/FR-016-read-shared-references-strictly.md),
  [FR-021](../functional/FR-021-bind-portfolio-report.md) and
  [FR-024](../functional/FR-024-bind-independent-oracles.md).

## Traceability

[TC-031](../test-cases/TC-031-independent-shared-reference-consumer.md) executes this integration boundary.
