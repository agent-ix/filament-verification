---
id: FR-016
title: "Read shared references strictly"
type: FR
relationships:
  - target: "ix://agent-ix/filament-verification/US-001"
    type: implements
  - target: "ix://agent-ix/filament-verification/FR-001"
    type: depends_on
  - target: ix://agent-ix/filament-verification-contracts/FR-002
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-004
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-014
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-486
    type: depends_on
---
# FR-016: Read Shared References Strictly

## Description

When an E02 draft-2 contract carries a shared byte or semantic reference, the
Rust reader SHALL validate the exact selected shared-reference version and role
before using the reference in planning or result identity comparison.

## Inputs

- Bounded UTF-8 JSON containing an `ix.shared-reference/2-draft` artifact or
  semantic envelope with the eight-member `ix.artifact-ref/3-draft`.
- The caller's selected full reference, expected role, optional locally
  acquired bytes for that selection, and supported wire versions, language
  editions, semantic profiles and features.

## Outputs

- An opaque role-specific proof of the selected reference and its exact
  locally acquired bytes, or a typed refusal before downstream matching.

## Behavior

- The reader SHALL refuse malformed raw JSON or any duplicate decoded key as
  `invalid_wire` before selecting a schema or reporting an unsupported
  version. This applies to escape-equivalent keys anywhere in the document,
  including duplicate selectors whose values disagree.
- When raw intake succeeds, the reader SHALL refuse an unsupported envelope or
  artifact-reference version as `unsupported_reference_version`. The
  current selector admits exactly artifact and semantic. A supported
  selector with malformed shape or a different envelope kind refuses as
  `invalid_wire`.
- When a structural value selects an unsupported wire version, language
  edition or semantic profile, the reader SHALL refuse as
  `unsupported_reference_version`. Unsupported required features receive
  `unknown_required_feature`. A role other than the expected role receives
  `wrong_artifact_role`.
- When reading a semantic envelope, the reader SHALL verify the exact outer
  language, profile and decoded feature set against the projection of the
  nested ArtifactRef. An invalid projection refuses as `invalid_wire`.
  Comparing the metadata requires no artifact loading.
- When binding a reference, the reader SHALL compare its full value to the
  caller's selected reference and retain the locally acquired bytes with the
  proof. A mismatched selected context receives `identity_mismatch`.
  Unavailable selected bytes receive `stale`.
- The reader and consumers combining proofs SHALL refuse changed wire or
  changed bytes under the same immutable key of kind, authority and identity
  as `identity_content_conflict`. Exact matching separately compares the
  full current typed reference, including the selected wire and semantic
  metadata, with features compared by decoded set membership.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-016-AC-1 | The accepted proof retains the full selected ArtifactRef and exact acquired bytes. A changed selected reference receives `identity_mismatch`. Missing selected bytes receive `stale`. | Test |
| FR-016-AC-2 | Explicit nulls and a valid projection admit a SemanticRef. Independently omitted metadata, an invalid null-profile combination, or a difference between inner and outer language, profile or feature membership refuses as `invalid_wire`. | Test |
| FR-016-AC-3 | Escape-equivalent duplicate keys, including a duplicate selector carrying an unsupported version, refuse as `invalid_wire` before version dispatch. An independently unsupported version without a duplicate receives `unsupported_reference_version`. | Test |
| FR-016-AC-4 | Reordered features match the same proof. Duplicate decoded features refuse as `invalid_wire`. One changed member fails the exact match. Other collections follow the owning contract's order and identity rules. | Test |
| FR-016-AC-5 | Each of the six selected verification roles matches itself. A nearby nonempty role receives `wrong_artifact_role`. An unsupported required feature receives `unknown_required_feature`. | Test |
| FR-016-AC-6 | All four draft-1 envelope kinds refuse as `unsupported_reference_version`. Historical shapes using both current selectors and source-map or migration kinds using the current envelope selector refuse as `invalid_wire`. The current public API exposes only the artifact and semantic reader routes. | Test |
| FR-016-AC-7 | The independent consumer executes the current producer and Verification-authored positive and adverse cases. The raw duplicate fixture runs through the raw reader. | Test |
| FR-016-AC-8 | Changed wire under the same immutable kind, authority and identity fails even when bytes agree. Changed bytes under that key fail even when wire and metadata agree. Both receive `identity_content_conflict` within a reader or when proofs from different readers are combined. | Test |

## Dependencies

- Contracts supplies structural validation. The Contract Model supplies the
  typed ArtifactRef, SemanticRef projection and feature-set equality.
- [TC-029](../test-cases/TC-029-shared-reference-reader.md) and
  [TC-031](../test-cases/TC-031-independent-shared-reference-consumer.md)
  distinguish strict reader evidence from structural evidence.
