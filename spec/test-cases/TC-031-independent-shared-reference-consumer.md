---
id: TC-031
title: "Execute the independent shared-reference consumer"
type: TC
relationships:
  - target: "ix://agent-ix/filament-verification/FR-016"
    type: verifies
  - target: "ix://agent-ix/filament-verification/IT-002"
    type: verifies
---
# TC-031: Execute the Independent Shared-Reference Consumer

## Description

Verify the Rust E02 reader consumes the current structural schema and
qualifies its own strict reader and evidence binding.

## Test Procedure

Run the strict reader using Contracts' current structural validator and the
Contract Model value objects. Load raw refusal data from the defining
Specification package and positive inputs from current producer output.
Exercise [TC-029](TC-029-shared-reference-reader.md) controls. Carry a proof
from the reader through role-specific planning, evidence assessment, report
assembly and executable lookup with the same feature set in another order.
Repeat with one member changed. Run the current report and its disposition
reference and byte substitution controls from
[TC-037](TC-037-portfolio-disposition-and-claims.md).

## Expected Results

All current positive cases pass. Each adverse case receives its named
refusal before the affected action. Reordered features preserve downstream
matches. One changed member fails the targeted match. A swapped disposition
reference refuses as `unsupported_disposition` and substituted disposition
bytes under the same reference refuse as `invalid_report_digest`. Record the
historical versions as refusal inputs.
