# R&D-134 — original CFMD Γ / semantic contract vs current working tree

Audit date: 2026-10-20 UTC. This is a **source-based preservation inventory**, **not** a full semantic-equivalence theorem nor certification of 200+ historical CONT passes. No production code is changed in R&D-134.

## Reference boundary — explicitly grounded in original Atm4x/cfmd-db

Read using connected GitHub repository, branch `main`:

- [`SPEC.md`, original](https://github.com/Atm4x/cfmd-db/blob/main/SPEC.md); blob SHA `65c1ea3280e8f971340bc1944c94cfc49ae45b2c`; sections 1–10.
- [`docs/spec/CFMD_CORE_SPEC.md`, original](https://github.com/Atm4x/cfmd-db/blob/main/docs/spec/CFMD_CORE_SPEC.md); sections 1–6.
- [`PROJECT_RULES.md`, original](https://github.com/Atm4x/cfmd-db/blob/main/PROJECT_RULES.md); sections 3–7, especially source-schema formation seal and no second semantic world.
- [`docs/architecture/ARCHITECTURE.md`, original](https://github.com/Atm4x/cfmd-db/blob/main/docs/architecture/ARCHITECTURE.md); stable facade, runtime, durable owner; read-through boundary.

**Core invariants, not negotiable optimization knobs:**

- `Revision = (Schema S, SemanticEnvironment Γ, finite Model M)`; Γ is versioned and pinned meaning, not optional metadata.
- Structural values `Scalar/Product/Sum/Option/Set/Bag/Seq/Map/μ`; Bag multiplicity ≠ Set extensional uniqueness ≠ Seq ordering; entity identity nominal.
- Equality/ordering are Γ-certified, not ambient Rust `Eq`/`Ord`. No invisible locale/timezone/module changes.
- Query is exact, deterministic and typed; optimizer specializes but cannot silently change the result or substitute approximation.
- Typed `Change<T>` exists; physical page mutation is an implementation of change, not the change calculus itself.
- Plan/Candidate/commit, exact revision-tagged watch, historical worlds, ownership, security, causal observations and schema-migration seals use one semantic owner.
- Durability barriers, recovery and physical roots must refer to one coherent published logical revision, without second semantic authority.

## Comparison matrix

| Original law | Current evidence | Status | Missing proof / regression risk |
|---|---|---|---|
| Revision triple `(S,Γ,M)` | `kernel-revision/src/lib.rs:474` holds `Revision`; `kernel-plan/src/runtime_impl/owner_types.rs:417` contains it | **PRESENT in production** | Physical and historical owners co-retained; one-authority cutover incomplete |
| Γ equality/canonicalization, versioned modules | `kernel-semantics/src/certified_relation_coordinate.rs`; `exact_custom_gamma_fifo_and_generation_under_same_source`; digest test | **PRESENT, locally tested** | No proof all query operators and persistence roots use pinned Γ on every route |
| Set/Bag/FIFO and source-bound identity | `kernel-query/src/relation_state.rs`; `kernel-semantics/.../certified_relation_coordinate.rs`, FIFO/generation tests | **PRESENT, locally tested** | R&D-130 X01 tests one I64 Bag COUNT; Set, duplicates and custom Γ not end-to-end certified on its persisted root |
| Structural, nominal, μ and typed change laws | `kernel-schema`, `kernel-model`, `kernel-identity`, `kernel-change`, `kernel-lifecycle` crate code | **PRESENT by implementation** | No exhaustive diff against original spec for all structural variants in this pass |
| Exact typed query over revision | `kernel-query/src/rel_eval.rs`, `prepared_rel.rs`; `cfmd-runtime/src/runtime.rs:7559` | **PRESENT by implementation** | No full differential run across optimizer families in this pass |
| Plan → Candidate → COMMIT share kernel meaning | `cfmd-runtime/src/plan.rs`, `candidate.rs`, `runtime.rs`, `kernel-plan/src/runtime_impl/bundle/revision_prepare.rs` | **PRESENT by implementation** | Must verify effect identity and preview/commit equality under multi-epoch hostile cases |
| Exact watch result deltas | `cfmd-runtime/src/runtime.rs:7448`; `kernel-query/src/maintained_plan.rs` | **PRESENT by implementation** | R&D-130 rooted physical path does not emit full exact watch delta contract |
| Migration formation-world seals / later causal proof | `kernel-plan/src/runtime_impl/durable/schema_walker.rs`; `kernel-transport` | **PRESENT by implementation** | No independent 200-CONT differential test here; cannot assert every historical path remains correct |
| History, reversible revisions, ownership | `RuntimeRevisionBundle.historical`, `kernel-lifecycle`, `cell_durable.rs` | **PRESENT by implementation** | History rebuilt eagerly at reopen; new Bag receipt has no equivalent payload/proof |
| WAL ordering/one coherent published world | `kernel-durability/src/store/transition.rs:395`, `RuntimeRevisionBundle` | **PRESENT in old production** | Two WAL durability barriers; R&D-129 single-file physical protocol is not replacement for production semantics |
| Full persisted single-owner `CommittedRoot` with Γ closure | Only R&D-130 test-only `rooted_bag130_e2e` | **NOT IMPLEMENTED** | **BLOCK production cut-over**: COUNT-only cannot certify arbitrary Γ/history/Set/FIFO/causal |

## Substantive finding

**No evidence of semantic deletion attributable to R&D-126–133:** the new physical/rooted Bag fixture is inside a test module; production still depends on the old revision/query/Γ machinery. The continued existence of these modules and the R&D-133 release test result (498 PASS, 0 FAIL, 71 ignored) is a *non-regression indicator*, not a complete equivalence proof.

**The proposed replacement is substantially semantically narrower than original CFMD.** Claiming Γ has been completely preserved *in the replacement architecture* would be false. It preserves only the I64 Bag/global COUNT sample. If made PUBLIC today it would erase meaning: custom Γ class equivalence, Bag duplicate FIFO, Set distinction, multi-epoch schema/causal observation, exact watch and history.

**Architectural cleanliness:** existing production is semantically rich but physically duplicated (`Revision + physical root + historical`). Test-root adds experimental code without replacing the old owner. This is not a completed clean architecture. Honest status: production semantic laws still represented; single-authority cut-over OPEN; all-pass historical equivalence UNKNOWN.

## Test strategy required before cut-over (not claimed completed)

1. Differential `OldRevision oracle == NewCommittedRoot` at every intermediate commit for custom Γ modules (e.g. ASCII casefold), Set, Bag duplicate FIFO, update/delete generation, joins/anti-joins/aggregates, watch changes and object links.
2. Candidate preview equals committed future-world result; stale-epoch formation seals, hidden relational causal-state counterexamples, later B-native observers.
3. Hostile CRC/hash/truncation/reordered source-root/swap semantics, WAL PREPARE/COMMIT crash points, acknowledged sequence antirollback and reopen.
4. Mixed ownership + orphan and authorization, historical rewind, schema migration A→B→C and data-level lineage.
5. Never introduce an explicit `new=true` production routing fallback with missing Γ capabilities; fail closed in experiments and only switch the complete replacement atomically.

## Architecture decision

The replacement should consume **one canonical immutable Carrier effect** and **one pinned verified semantic source** and produce a **single bound and authenticated successor root** with physical page roots, exact Γ Bag/Set/FIFO class proof, materialization/history/causal/ownership proof and WAL COMMIT identity. No separate authoritative world; no post-COMMIT metadata reread required merely to certify an already certified in-memory transition. Delay cut-over until full test matrix passes. Mapping of every stage and actual module ownership: `docs/architecture/CFMD_DATAFLOW_MAP.md`.
