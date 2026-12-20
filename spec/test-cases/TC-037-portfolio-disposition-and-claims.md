---
id: TC-037
title: "Bind portfolio disposition and claim limits"
type: TC
relationships:
  - target: "ix://agent-ix/filament-verification/FR-019"
    type: "verifies"
  - target: "ix://agent-ix/filament-verification/FR-020"
    type: "verifies"
  - target: "ix://agent-ix/filament-verification/FR-021"
    type: "verifies"
  - target: "ix://agent-ix/filament-verification/NFR-003"
    type: "verifies"
---
# TC-037: Bind portfolio disposition and claim limits

## Description

Verify that VP04 cannot qualify without one human disposition bound to the sealed
automated report core and that neither execution nor measurement wording exceeds
the observed parser-fixture boundary.

## Test Procedure

Validate the closed internal report shape, seal the automated core, and inspect
the report before disposition, with each admitted disposition value, with two
dispositions, and with a disposition copied from another report. Inspect the
measurement context, exclusions, uncertainty, alternative explanations,
evidence owner, sufficiency field, and claim-limit text.

Use a real current bounded parser run with separately selected source revision
and producer version. At admission remove the executable proof, detach it
from the selected executable, or substitute the executable bytes, one at a
time. During collection change the selected environment map or substitute
its proof independently. At report assembly mutate the candidate proof, selected revision, producer
version, closure, subject sequence, measurement candidate and measurement
environment one at a time. Replace only the presented disposition reference
with another valid `review-disposition` reference and retain the original
proof and bytes. In a separate case restore the reference and substitute only
the presented disposition bytes. Compare the saved report before and after
qualification.

## Expected Results

The undisposed report remains incomplete. The internal schema does not add a
sixth public contract. The core digest excludes disposition fields. Exactly one
bound `accept`, `revise`, or `reject` value is representable; duplicate or foreign
dispositions refuse. Quoin remains evidence and sufficiency owner, sufficiency
remains not-made, supplied reviewer provenance is not called authenticated, and
the report makes no model, evaluator, production, ROI, delivery, throughput,
scale, certification, or general-effectiveness claim.

Admission refuses as `identity_mismatch` when the executable proof is missing
or detached or the executable is substituted. Collection refuses as
`invalid_measurement_series` when the environment map or proof changes.
Each changed report execution binding refuses as `schema_violation`. The swapped
reference refuses as `unsupported_disposition` before byte comparison or
payload parsing. Payload substitution under the same reference and proof
refuses as `invalid_report_digest`. The saved report bytes agree with their
pre-run values.
