---
id: TC-046
title: "Accept the E02 cross-repository contract without result loss"
type: TC
relationships:
  - target: "ix://agent-ix/filament-verification/FR-001"
    type: verifies
  - target: "ix://agent-ix/filament-verification/FR-002"
    type: verifies
  - target: "ix://agent-ix/filament-verification/FR-028"
    type: verifies
---
# TC-046: Accept the E02 Cross-Repository Contract Without Result Loss

## Description

Verify the public E02 draft-2 boundary preserves its complete result shape
within the Verification evidence owner boundary.

## Test Procedure

Check that generation and offline validation use the same Contracts package
identity and exact current Specification schema bytes. Check the
`filament-verification/e02-draft-2` selector. Run the public validator with a
valid `TechniqueResult` carrying current references with explicit null
language and profile and an empty feature set. Omit each required metadata
member independently, then substitute former five-member, revision-bearing
and digest-bearing shapes while preserving the current selectors. Separately
remove each required execution, logical, activation, participation,
assumptions, adequacy, provenance, native-artifact, and oracle-contribution
field independently.

## Expected Results

The complete current result is accepted. Every omitted member, former shape
and lossy result projection receives a schema violation before assessment.
