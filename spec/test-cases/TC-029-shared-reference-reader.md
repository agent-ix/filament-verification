---
id: TC-029
title: "Refuse malformed or unsupported shared references"
type: TC
relationships:
  - target: "ix://agent-ix/filament-verification/FR-016"
    type: verifies
---
# TC-029: Refuse Malformed or Unsupported Shared References

## Description

Verify an independent Rust reader accepts only exact supported shared byte and
semantic references before they enter a verification plan or result join.

## Test Procedure

Read current producer output through the strict raw-JSON entry point. Exercise
all six roles and semantic projection with exact selected local bytes.
Change envelope, reference, wire and profile versions independently. Exercise
wrong roles, unavailable bytes, absent nullable metadata, invalid null-profile
combinations, and individual projection mismatches. Reorder a feature set,
then change or duplicate a member.

Present a raw escape-equivalent duplicate `wireVersion` key with one
unsupported value. Present the unsupported selector independently without
duplicates. Exercise the saved raw duplicate-key case and nested
escape-equivalent names. Submit a second reference with the same kind,
authority and identity but independently supported changed wire and unchanged
bytes. Repeat with changed bytes and unchanged wire. Exercise both through
one reader and proof aggregation across separate readers.

Submit historical five-member, revision-bearing and digest-bearing shapes
with the current selectors. Submit the four draft-1 kinds and the current
envelope with a source-map or migration kind.

## Expected Results

Exact supported vectors pass. Duplicate selectors or keys receive
`invalid_wire` before dispatch. Independently unsupported versions receive
`unsupported_reference_version`. Wrong roles receive `wrong_artifact_role`.
Unknown features receive `unknown_required_feature` and missing selected
bytes receive `stale`. Changed wire or bytes under the same immutable key
receive `identity_content_conflict`. Reordered features preserve projection
and proof match. Invalid projection, duplicate features and unsupported
shapes under the current selectors receive `invalid_wire`. Draft-1
envelopes receive `unsupported_reference_version`. No refusal produces a
proof or enters downstream matching.
