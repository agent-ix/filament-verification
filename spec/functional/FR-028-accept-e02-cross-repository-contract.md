---
id: FR-028
title: "Accept the E02 cross-repository contract"
type: FR
relationships:
  - target: "ix://agent-ix/filament-verification/FR-001"
    type: "depends_on"
  - target: "ix://agent-ix/filament-verification/FR-007"
    type: "depends_on"
  - target: "ix://agent-ix/filament-verification/FR-016"
    type: "depends_on"
---
# FR-028: Accept the E02 cross-repository contract

## Description

The verification compatibility slice SHALL accept
`filament-verification/e02-draft-2` through the public Verification Contracts
package while preserving each required result dimension and strict-reader
refusal.

## Inputs

- One structured E02 draft-2 contract value.
- Current shared-reference values selected by the strict reader.

## Outputs

- An unchanged validated contract value, or a typed refusal before planning,
  matching, or assessment.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-028-AC-1 | Public Verification Contracts supplies the E02 selector and the Specification-owned shared schema. Private verification evidence remains within its owning boundary. | Inspection |
| FR-028-AC-2 | A boundary value with an unknown contract version, unsupported reference version, wrong role, or identity/content mismatch is refused without compatibility inference, fallback, or a replacement result. | Test (TC-002, TC-029, TC-031) |
| FR-028-AC-3 | A result projection that omits any required execution, logical, activation, participation, assumptions, adequacy, provenance, artifact, or oracle-contribution dimension is refused before assessment. | Test (TC-046) |
## Dependencies

- Uses the exact contract validation in [FR-001](./FR-001-validate-public-contracts.md).
- Preserves independent findings through [FR-007](./FR-007-preserve-result-findings.md).
- Uses the strict shared-reference boundary in [FR-016](./FR-016-read-shared-references-strictly.md).
- Depends on the accepted Engineering Assurance producer boundary and its
  consumer-compatible normal dependency requirements.
