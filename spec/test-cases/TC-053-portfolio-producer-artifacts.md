---
id: TC-053
title: "Read portfolio producer artifacts with the strict reader"
type: TC
relationships:
  - target: "ix://agent-ix/filament-verification/FR-009"
    type: "verifies"
  - target: "ix://agent-ix/filament-verification/FR-016"
    type: "verifies"
  - target: "ix://agent-ix/filament-verification/FR-019"
    type: "verifies"
  - target: "ix://agent-ix/filament-verification/FR-017"
    type: "verifies"
---
# TC-053: Read portfolio producer artifacts with the strict reader

## Description

Consume the references and payloads the portfolio emits, for the composed
scenarios of the standard's IT-003.

## Test Procedure

Run the bounded portfolio and read each emitted reference with its payload
through the strict reader. Mutate role, identity, supported and unsupported wire
and payload. Read a semantic projection of an emitted reference, with changed,
duplicate and unknown features and an inner and outer mismatch. Run the
portfolio with an adapter that loses the fault target, with a failing adapter and
at production times years apart. In a unit test, run it with a policy whose
`validUntil` is past. Run the parser portfolio with run observations selected
and assemble a report that names the emitted review procedure and that run's
oracles and observations, supplying the disposition as the external caller.
Round trip explicit-null and empty-array references through the generated
standalone and E02 types.

## Expected Results

Each role is read with its designated kind and identity. Substitutions and
substituted bytes refuse. A fault that cannot be injected and a failed check are
not-evaluated, and a fault the plan does not permit is not-run. Each parser
observation records the outcome of its own result. The report accepts the exact
disposition and refuses substituted bytes. Both generated paths refuse omission
of a required nullable field.
