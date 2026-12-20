---
id: FR-002
title: "Derive runtime contract behavior from the schema"
type: FR
relationships:
  - target: "ix://agent-ix/filament-verification/US-001"
    type: "implements"
  - target: "ix://agent-ix/filament-verification/FR-001"
    type: "depends_on"
---
# FR-002: Derive runtime contract behavior from the schema

## Description

When the contract module loads, Verification SHALL use the public validators
and exported contract constants derived by Verification Contracts from the
authoritative E02 schema.

## Inputs

- The E02 draft-2 contract module from Verification Contracts.
- The exact current shared-reference schema that Contracts obtains from
  Specification.

## Outputs

- Compiled validators and frozen exported constants.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-002-AC-1 | The exported contract version equals the schema contract-version constant. | Test (TC-003) |
| FR-002-AC-2 | The exported input, applicability, readiness, execution-status, and logical-outcome vocabularies equal their schema definitions. | Test (TC-003) |
| FR-002-AC-3 | Duplicate plan task IDs, unknown dependency IDs, and dependency cycles are rejected by explicit cross-record validation. | Test (TC-004) |
| FR-002-AC-4 | Generated E02 input types and offline validation resolve the shared ArtifactRef from the same current Specification bytes. Verification obtains the E02 types and validation through the same Contracts package identity. | Test |

## Dependencies

- Implements [US-001](../usecase/US-001-plan-portable-verification.md).
- Conforms to [FR-001](./FR-001-validate-public-contracts.md).
