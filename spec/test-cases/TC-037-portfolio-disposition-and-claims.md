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
and producer version. Mutate the candidate proof, selected revision, producer
version, closure, subject sequence, measurement candidate and measurement
environment one at a time. Substitute only the presented disposition bytes
under the same validated disposition reference. Compare the saved report
before and after qualification.

## Expected Results

The undisposed report remains incomplete. The internal schema does not add a
sixth public contract. The core digest excludes disposition fields. Exactly one
bound `accept`, `revise`, or `reject` value is representable; duplicate or foreign
dispositions refuse. Quoin remains evidence and sufficiency owner, sufficiency
remains not-made, supplied reviewer provenance is not called authenticated, and
the report makes no model, evaluator, production, ROI, delivery, throughput,
scale, certification, or general-effectiveness claim.

Each changed execution binding refuses as `schema_violation`, and payload
substitution under the same reference refuses as `invalid_report_digest`.
The saved report bytes agree with their pre-run values.
