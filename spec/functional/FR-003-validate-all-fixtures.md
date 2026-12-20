---
id: FR-003
title: "Validate every fixture through an explicit handler"
type: FR
relationships:
  - target: "ix://agent-ix/filament-verification/US-003"
    type: "implements"
  - target: "ix://agent-ix/filament-verification/FR-001"
    type: "depends_on"
  - target: "ix://agent-ix/filament-verification/FR-002"
    type: "depends_on"
---
# FR-003: Validate every fixture through an explicit handler

## Description

When fixture validation runs, the fixture validator SHALL execute an explicit schema-validation handler for every JSON file discovered directly under `fixtures/`.

## Inputs

- All direct-child JSON files under `fixtures/`.

## Outputs

- A per-file contract count, historical refusal with its regeneration source,
  or a failing diagnostic.

## Behavior

The fixture validator SHALL preserve the saved bytes of `portfolio.json`,
`results.json` and `quoin-catalog-export.json`. These records are inputs for
expected historical-shape refusal. A historical fixture handler SHALL verify
the expected refusal of the old shared-reference shape and identify the
source that owns regeneration. An unrelated error still fails the handler.
Current positive coverage comes from fresh bounded portfolio and real producer
output. The validator SHALL validate the advice export and fresh outputs
through current public contract paths.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-003-AC-1 | The saved portfolio, results and Quoin catalog export receive the expected historical structural refusal and are identified for regeneration. The advice export and fresh current output pass their respective handlers. | Test |
| FR-003-AC-2 | A newly discovered JSON fixture without a registered handler fails validation and names the file. | Test (TC-006) |
| FR-003-AC-3 | Fixture validation executes as a distinct CI step before the unit-test suite. | Inspection (TC-006) |
| FR-003-AC-4 | An unrelated validation error under a known historical filename fails. Validation leaves the saved files unchanged. | Test |

## Dependencies

- Implements [US-003](../usecase/US-003-detect-compatibility-regressions.md).
- Uses [FR-001](./FR-001-validate-public-contracts.md).
