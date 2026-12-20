---
type: master-requirements
name: filament-verification
org: agent-ix
component_type: rust-library
implementation_language: rust
tags:
  - verification
  - evidence
  - compatibility
depends_on:
  - quoin-method-catalog
standards_alignment:
  - iso-iec-ieee-29148
  - rfc-8785
---
# Master Requirements Specification
## Filament Verification Compatibility, Native Planning, and Evidence Assessment

## 1. Purpose

This specification defines the observable behavior of the E02
compatibility boundary, the VP01 registry/policy qualification slice, the VP02
native planning contract, the VP03 evidence-assessment contract, the VP04
bounded native parser portfolio, the proposed bounded production-qualification
campaign, and the complete-V1 verification-method development lane. It
gives maintainers the reviewed requirements baseline for the code, fixtures,
retained reports, and continuous-integration checks in this repository.

## 2. Scope

### 2.1 In Scope

- Five portable public contracts: `TechniqueDefinition`, `ToolCapability`,
  `SelectionPolicy`, `VerificationPlan`, and `TechniqueResult`.
- Runtime validation derived from one JSON Schema packet.
- Adaptation of Quoin method-catalog and advice exports.
- Qualification of registry and policy snapshots against the Quoin catalog.
- Prerequisite-aware verification planning across five input shapes.
- Explicit authored-or-unknown classification and explainable authored priority.
- Actionable prerequisite DAGs that keep required and exhausted work visible.
- Bounded native runner requests with explicit capabilities, permissions, budgets, and native artifact interfaces.
- Closed role-specific state, relational, trace, fault, and manual input variants.
- Strict consumption of Specification's current shared-reference contract.
- A heterogeneous parser portfolio plan with property, differential, and manual work.
- Exact evidence identity, scope, freshness, and result-state assessment.
- Conservative combination of result and obligation freshness bounds.
- Explicit oracle and observation dependence without aggregate scoring.
- RFC 8785 JSON Canonicalization Scheme for digests and structured equality.
- A bounded local catalog portfolio that retains its own failures as results.
- A bounded native parser portfolio with direct and metamorphic techniques, a seeded syntax defect, and a report-bound manual disposition.
- Reproducible separation of one-time setup effort from incremental technique and run effort.
- Direct native-process execution with closed arguments, environment, working directory, time, and output bounds.
- An immutable automated report core whose non-circular digest binds an external human disposition.
- A frozen production qualification profile with exact commands, caller,
  population, semantic guarantees, environments, budgets, evidence obligations,
  and exclusions.
- An identified representative and adverse corpus with provenance, rights,
  selection rationale, and reproducible generation or mutation lineage.
- Independent-oracle, property, fuzz, metamorphic, mutation, differential,
  real-chain, performance, and reproduction evidence for the frozen profile.
- A final qualification report whose external disposition cannot expand the
  immutable profile or hide an unresolved evidence gap.
- Checked-domain model generation with complete boundary partitions, deterministic shrinking, and native replay.
- Relational and finite-trace hyperproperty analysis with explicit populations, ordered quantifiers, and total alignment.
- Linked complete-V1 method plans with isolated provider failures and one disposition per node.
- Typed evidence graphs, immutable counterexample lineage, and a 176-row qualification ledger.
- Development integration of hybrid-reachability and bounded-synthesis results from `filament-analyze`.
- Fixture validation, retained reports, and Rust repository CI checks for this slice.

### 2.2 Out of Scope

- Historical source-map correspondence and explicit migration belong to
  their owning producer contracts.
- Acceptance of VP01 or VP02 before their recorded prerequisite and disposition gates close.
- Publication of Verification-owned private evidence or research.
- Execution of a model checker, fuzzer, fault injector, generated backend, evaluator, or production system.
- A parser portfolio outside the reviewed bounded syntax profile or a general parser-effectiveness claim.
- Qualification of every `fsl` command, semantic stage, corpus, caller,
  environment, platform, or later candidate revision from one production profile.
- Changes to Specification's shared-reference contract or parser/compiler producers, Agent C-owned
  Engineering Assurance, Quoin orchestration or evidence storage, Agent D work,
  contract-agent-c work, or a production caller owned by another repository.
- A VP04 native process profile for an operating system other than the exact reviewed Linux environment.
- An automated evidence-sufficiency decision.
- Making development implementation or local verification depend on production evidence, production profiles, release ceremony, or a final human disposition.
- ROI, delivery, production-throughput, scale, or certification conclusions from bounded timing observations.
- A duplicate evidence store or migration of Quoin-owned evidence.
- Backward compatibility for the rejected JavaScript module API, npm package, scripts, or runtime behavior outside the versioned JSON contracts and fixtures.

## 3. System Overview

The component adapts existing Quoin catalog data into portable technique records,
constructs explicit verification plans, validates externally supplied technique
results, and assesses those results against exact obligations. It also provides a
small local portfolio for checking its catalog adapter without representing that
external verification techniques have run.

VP02 adds a native-runner and strict-reference consumer contract without
absorbing native tools or Quoin evidence storage.

VP04 composes the accepted VP02 and VP03 behaviors with one exact native parser
candidate. It runs direct parse acceptance and parse-format-reparse stability,
retains a separate human disposition, and records setup and incremental effort
without extending the observed syntax-fixture claim.

The production-qualification campaign begins only after an owner freezes one
exact claim profile. It consumes accepted producer revisions, qualifies a corpus
and oracle set, executes discriminating Rust evidence and the real production
chain, measures owner-supplied phase budgets, reproduces the retained evidence,
and then binds an external disposition to the sealed core. Missing producer
interfaces remain prerequisites rather than local replacements.

The complete-V1 development lane adds independent model, relational, hybrid, and
synthesis providers behind linked plan/result contracts. It composes their typed
results into evidence graphs and an inventory-derived ledger. Missing future
production evidence remains explicit ledger state and does not block development.

The intended users are verification integrators, evidence assessors, and
maintainers of the Quoin compatibility boundary.

## 4. Requirements Architecture

User intent lives under `usecase/`. Binding behavior lives under `functional/`.
Quality constraints live under `non-functional/`. The real Quoin boundary test
lives under `integration/`. Criterion-level verification coverage is indexed in
`tests.md`, with detailed procedures under `test-cases/`.

## 5. Requirements Index

Historical passes record the earlier contract and bounded parser run. Current
qualification for the changed shared-reference and VP04 routes is pending.

| ID | Title | Status |
|----|-------|--------|
| US-001 | Plan portable verification work | Groundwork implemented |
| US-002 | Assess evidence without false attribution | Groundwork implemented |
| US-003 | Detect compatibility regressions locally | Groundwork implemented |
| US-004 | Qualify one fsl production profile | Proposed |
| US-005 | Execute complete-V1 verification methods | Specified; implementation pending |
| FR-001 | Validate the five public contracts | Current structural validation pending |
| FR-002 | Derive runtime contract behavior from the schema | Current generation and validator qualification pending |
| FR-003 | Validate every fixture through an explicit handler | Current fixture dispositions pending verification |
| FR-004 | Adapt Quoin catalog and advice without changing meaning | Implemented; verified |
| FR-005 | Build prerequisite-aware verification plans | Implemented; verified |
| FR-006 | Match evidence by exact identity and execution scope | Current typed proof matching pending verification |
| FR-007 | Preserve independent result findings | Implemented; verified |
| FR-008 | Canonicalize digest and identity inputs with JCS | Implemented; verified |
| FR-009 | Retain bounded portfolio failures as results | Implemented; verified |
| FR-010 | Keep applicability and readiness independent | Implemented; verified |
| FR-011 | Emit authored or unknown classification | Implemented; verified |
| FR-012 | Preserve authored prioritization | Implemented; verified |
| FR-013 | Emit an actionable prerequisite DAG | Implemented; verified |
| FR-014 | Construct exact native runner requests | Implemented; verified |
| FR-015 | Preserve role-specific verification inputs | Current role-specific proof matching pending verification |
| FR-016 | Read shared references strictly | Current shape and proof binding specified; qualification pending |
| FR-017 | Retain oracle dependence without aggregation | Current oracle and observation proof matching pending verification |
| FR-018 | Enforce every evidence freshness bound | Implemented; verified |
| FR-019 | Execute a bounded native parser portfolio | Current execution and proof binding pending qualification |
| FR-020 | Record reproducible portfolio effort | Current measurement binding pending qualification |
| FR-021 | Bind the portfolio report and human disposition | Current report and disposition binding pending qualification |
| FR-022 | Freeze an exact qualification claim | Proposed |
| FR-023 | Retain an identified qualification corpus | Proposed |
| FR-024 | Bind independent qualification oracles | Proposed |
| FR-025 | Produce discriminating qualification results | Proposed |
| FR-026 | Execute the declared production chain | Proposed |
| FR-027 | Bind the production qualification disposition | Proposed |
| FR-028 | Accept the E02 cross-repository contract | Current cross-repository qualification pending |
| FR-029 | Generate and shrink complete-V1 model tests | Specified; implementation pending |
| FR-030 | Analyze relational and finite-trace hyperproperties | Specified; implementation pending |
| FR-031 | Execute linked complete-V1 method plans | Specified; implementation pending |
| FR-032 | Link exact semantic subjects to evidence | Specified; implementation pending |
| FR-033 | Preserve immutable counterexample lineage | Specified; implementation pending |
| FR-034 | Account the complete-V1 qualification ledger | Specified; implementation pending |
| NFR-001 | Deterministic structured comparison | Implemented; verified |
| NFR-002 | Contract source maintainability | Implemented; verified |
| NFR-003 | Conservative assurance claims | Implemented; verified |
| NFR-004 | Rust implementation for the qualified path | Implemented; verified |
| NFR-005 | Bounded JSON ingestion | Implemented; verified |
| NFR-006 | Bound native process execution | Implemented; verified |
| NFR-007 | Measure the declared production performance budget | Proposed |
| NFR-008 | Reproduce every qualification identity and result | Proposed |
| NFR-009 | Deterministic bounded method and ledger accounting | Specified; implementation pending |
| IT-002 | Independent shared-reference consumer qualification | Current consumer qualification pending |
| IT-004 | FSL production qualification campaign | Proposed |
| IT-005 | Complete-V1 method and evidence development chain | Specified; implementation pending |

## 6. Identification and Traceability

Artifact identifiers use the `US-NNN`, `FR-NNN`, `NFR-NNN`, `IT-NNN`, and
`TC-NNN` forms. Frontmatter relationships connect each normative requirement to
its driving story and each test artifact to the requirement it verifies.

## 7. Verification Strategy

Automated Rust tests verify examples, error paths, exact-binding dimensions,
native planning, strict shared references, and metamorphic order invariance.
Fixture validation exercises current producer output and adjudicates the
expected refusal of saved historical shapes with named regeneration sources.
The shared-reference integration test runs current output and refusal data
through the independent Rust consumer. The process
boundary is direct and finite; the final report binds a separately supplied
human disposition to a sealed automated core.

IT-004 extends that groundwork only for one frozen production profile. It requires
representative population coverage, explicitly classified oracle independence,
generative and mutation evidence, the actual production caller and assurance
handoff, owner-supplied performance thresholds, independent reproduction, exact
Rust review, semantic gap analysis, and one external disposition.

IT-005 is independent of that production campaign. It verifies complete-V1
development interfaces and implementations using fixtures and explicit
non-conclusive states; absent production evidence or disposition is tested as
data rather than treated as a development gate.

## 8. Lifecycle and Change Control

This specification describes a private compatibility slice implemented and
verified in Rust, the VP01 registry/policy qualification increment, the
implemented VP02 planning increment, and the implemented VP03
evidence-assessment increment.
VP01 acceptance remains gated on a recorded owner/reviewer disposition. VP02
acceptance remains gated on VP01. VP03 retains its own external acceptance
dependencies. FR-028 governs public E02 consumption. The current
shared-reference normalization retains the selected E02, envelope and
artifact-reference identifiers and declares the breaking package changes.
Saved evidence remains byte-identical. A producer can reissue current
records from its authoritative inputs. The current consumer qualifies
historical shape refusals separately from current positive routes.

The owner accepted VP04's bounded automated groundwork for landing and deferred
broader `fsl` production qualification to issue #13. FR-022 through FR-027, NFR-007,
NFR-008, IT-004, AP-002, AD-002, and MP-002 define the next qualification profile.
Their implementation must remain within `filament-verification`, consume other
agents' accepted versioned outputs, and leave unavailable producer work blocked.

## 9. References

- RFC 8785, JSON Canonicalization Scheme.
- ISO/IEC/IEEE 29148, Requirements Engineering.
- Verification Contracts, the public E02 schema and Rust package.
- `agent-ix/filament-specification`, the current shared-reference schema and publication source.
- `agent-ix/filament-verification#13`, the production-qualification expansion epic.
- `agent-ix/filament-specification`, accepted complete-V1 method, interface, evidence, and qualification semantics.
- `agent-ix/filament-verification#34` through `#38` and `agent-ix/filament-analyze#33`, the complete-V1 lane-D development tickets.
