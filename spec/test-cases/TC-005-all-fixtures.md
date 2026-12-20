---
id: TC-005
title: "Execute the schema against every retained fixture"
type: TC
relationships:
  - target: "ix://agent-ix/filament-verification/FR-003"
    type: "verifies"
  - target: "ix://agent-ix/filament-verification/NFR-002"
    type: "verifies"
---
# TC-005: Execute the schema against every retained fixture

## Description

Verify fixture discovery covers historical refusals and current admissions
through explicit handlers.

## Test Procedure

Run `cargo run --locked --bin validate-fixtures` and the traced Rust fixture
validation test. Check the outcome for each archived input and for current
advice and fresh bounded-portfolio outputs. Present an unrelated malformed
input under a registered historical filename. Compare archived inputs with
their exact pre-run bytes.

## Expected Results

The validator reports the historical structural refusal and regeneration
source for portfolio, results and the Quoin catalog export. Current advice
and fresh current inputs validate. An unrelated malformed fixture fails.
The archived bytes agree with the pre-run bytes.
