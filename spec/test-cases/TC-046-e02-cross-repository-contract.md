---
id: TC-046
title: "Accept the E02 cross-repository contract without result loss"
type: TC
relationships:
  - target: "ix://agent-ix/filament-verification/FR-028"
    type: verifies
---
# TC-046: Accept the E02 Cross-Repository Contract Without Result Loss

## Description

Verify the public E02 draft-2 boundary preserves its complete result shape
within the Verification evidence owner boundary.

## Test Procedure

Inspect the selected Contracts package and its Specification provider. Check
the `filament-verification/e02-draft-2` selector and run the public validator
with a valid `TechniqueResult` carrying current references, then remove each required
execution, logical, activation, participation, assumptions, adequacy,
provenance, native-artifact, and oracle-contribution field independently.

## Expected Results

The complete current result is accepted. Every lossy projection is rejected as a
schema violation before assessment; no fallback result or reduced finding set is
emitted.
