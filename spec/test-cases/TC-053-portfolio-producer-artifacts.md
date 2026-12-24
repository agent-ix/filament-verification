---
id: TC-053
title: "Read portfolio producer artifacts with the strict reader"
type: TC
relationships:
  - target: "ix://agent-ix/filament-verification/FR-009"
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
through the strict reader. Mutate role, identity, wire and payload. Run it with
an adapter that loses the fault target and with a failing adapter. Assemble a
parser-portfolio report that names the emitted review-procedure, oracle and
observation references, supplying the disposition as the external caller.
Round trip explicit-null and empty-array references through the generated
standalone and E02 types.

## Expected Results

Each role is read with its designated kind and identity. Substitutions and
substituted bytes refuse. A fault that cannot be injected and a failed check are
not-evaluated. The report accepts the exact disposition and refuses substituted
bytes. Both generated paths refuse omission of a required nullable field.
