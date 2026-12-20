---
id: FR-001
title: "Validate the five public contracts"
type: FR
relationships:
  - target: "ix://agent-ix/filament-verification/US-001"
    type: "implements"
---
# FR-001: Validate the five public contracts

## Description

When a public contract value enters the compatibility slice, the contract
validator SHALL accept it only when it satisfies exactly one of the five
E02 definitions supplied by Verification Contracts.

## Inputs

- A JSON value presented as a public contract.

## Outputs

- The unchanged validated value, or a validation error with schema-path detail.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-001-AC-1 | Given one valid instance of each public contract kind, each instance is accepted unchanged. | Test (TC-001) |
| FR-001-AC-2 | Given an internal inventory object that is not one of the five public contracts, root contract validation rejects it. | Test (TC-001) |
| FR-001-AC-3 | Given a result whose execution did not complete but whose logical outcome claims satisfied or violated, validation rejects it. | Test (TC-002) |
| FR-001-AC-4 | Given a plan task with a missing required field, an unknown field, or a wrongly typed field, validation rejects it. | Test (TC-002) |
| FR-001-AC-5 | Given a structured boundary value whose `contractVersion` is not `filament-verification/e02-draft-2`, including the former draft-1 value, validation rejects it without compatibility inference or fallback. | Test (TC-002) |
| FR-001-AC-6 | Public E02 contract validation accepts supported current shared artifact references with explicit null metadata and an empty feature set. Omitted required metadata and former reference shapes under the same E02 selector fail structural validation. | Test |

## Dependencies

- Driven by [US-001](../usecase/US-001-plan-portable-verification.md).
- [Verification Contracts](ix://agent-ix/filament-verification-contracts/FR-002)
  resolves the current shared reference. [FR-016](./FR-016-read-shared-references-strictly.md)
  owns the additional strict reader checks.
