# CFMD — end-to-end semantic/dataflow inventory (R&D-134)

**Living source map.** Changes to an interface, authority owner or root serialization must update this file and `CFMD_PIPELINE_INVENTORY.json` in the same pass. Snapshot baseline: R&D-133 production code + test-only R&D-130 rooted Bag. The map describes _real code paths_, not a claim that the target root cut-over exists.

## Source-of-truth and status vocabulary

- Normative comparison: [original `SPEC.md`](https://github.com/Atm4x/cfmd-db/blob/main/SPEC.md), [original `docs/spec/CFMD_CORE_SPEC.md`](https://github.com/Atm4x/cfmd-db/blob/main/docs/spec/CFMD_CORE_SPEC.md), and [original `PROJECT_RULES.md`](https://github.com/Atm4x/cfmd-db/blob/main/PROJECT_RULES.md). Retrieved 2026-10-20; `SPEC.md` Git blob `65c1ea3280e8f971340bc1944c94cfc49ae45b2c`, core spec initial normative paragraphs inspected through GitHub connector.
- `PUBLIC`: used by external/runtime API; `KERNEL`: internal owner; `TEST ONLY`: test harness, not production.
- `ACTIVE`: code exists, **not** an equivalence proof; `PARTIAL`: architectural bridge/coverage incomplete; `DUPLICATE-RISK`: multiple owner/materialization worlds retained; `NOT REPLACEMENT`: an isolated prototype.

## Executable path

```text
WRITE (current):
  Context / Plan / IntentJournal → authorization → pinned Revision(S,Γ,M)
  → Candidate/validation/rebase → CarrierCommitEffect + Γ/Bag/Set proof
  → DirectRelationSetRoot physical apply + materialized deltas + history/causal
  → PreparedRuntimeRevisionTransition → durable PREPARE → WAL barrier
  → durable COMMIT → WAL barrier → RuntimeRevisionBundle Arc publication

REOPEN (current):
  single-file checkpoint (full Revision) → WAL scan/decode
  → recover_source_bound_projections → coherent physical bundle
  → historical derived index rebuild → pinned snapshot

READ:
  Database snapshot / at(rev) → pinned Γ + PreparedQuery
  → exact logical/physical evaluation → RelationResult → object/binding
  → exact maintained watch delta / client

EXPERIMENT, DISCONNECTED:
  X01 I64 rooted Bag/COUNT-only → COW append/receipt/reopen; #[cfg(test)]
```

## Module contracts and inventory

| ID | Brick and exact source module(s) | Input → output | Classification | Invariant / caution |
|---|---|---|---|---|
| P00 | **Product ingress / typed context**<br>`crates/cfmd-runtime/src/plan.rs`<br>`crates/cfmd-runtime/src/runtime.rs`<br>`crates/cfmd-runtime/src/schema_model.rs` | Plan, IntentJournal, Query, Context<A> → revision-pinned intent / requested read | PUBLIC; **DUPLICATE-RISK** | Context must not reinterpret a stale A intent as current B |
| P01 | **Session and authorization ingress**<br>`crates/cfmd-runtime/src/security.rs`<br>`crates/kernel-auth/src/lib.rs` | principal, capabilities, intent → authorized source-relative request | PUBLIC; **ACTIVE** | Permission checked before publication; old grants not minted by transport |
| P02 | **Source pin / revision identity**<br>`crates/kernel-plan/src/runtime_impl/owner_types.rs` | request, source revision id → RuntimeRevisionSnapshot / pinned Source | PUBLIC; **ACTIVE** | One source revision for all readers and writes |
| P03 | **Schema / Γ compilation**<br>`crates/kernel-semantics/src/certified_relation_coordinate.rs`<br>`crates/kernel-schema/src/lib.rs`<br>`crates/kernel-semantics/src/lib.rs` | Schema, SemanticEnvironment, registry → pinned equivalence/order/certified modules | KERNEL; **ACTIVE** | Rust Eq/Hash/Ord cannot replace Γ |
| P04 | **Plan → Candidate preview**<br>`crates/cfmd-runtime/src/candidate.rs`<br>`crates/cfmd-runtime/src/runtime.rs`<br>`crates/kernel-plan/src/runtime_impl/bundle/revision_prepare.rs` | typed Plan and source snapshot → queryable Candidate future world / explanations | PUBLIC; **ACTIVE** | Preview and COMMIT must use the same semantic authority |
| P05 | **Admission / semantic validation**<br>`crates/kernel-validation/src/lib.rs`<br>`crates/kernel-change/src/rewrite/mod.rs`<br>`crates/kernel-plan/src/runtime_impl/bundle/revision_prepare.rs` | Candidate and source rules → valid mutation intent or explicit failure | KERNEL; **ACTIVE** | Fail before public commit |
| P06 | **Rebase / multi-epoch transport**<br>`crates/kernel-transport/src/lib.rs`<br>`crates/kernel-plan/src/runtime_impl/durable/schema_walker.rs` | source A, migration A→B, observation seals → effect Δ_B, current-world causal certificate | KERNEL; **ACTIVE** | A-only formation guard, seal at first migration boundary |
| P07 | **Canonical Carrier ingress**<br>`crates/kernel-semantics/src/carrier_effect.rs`<br>`crates/kernel-model/src/lib.rs` | accepted typed write + source handles → CarrierCommitEffect / immutable payload | KERNEL; **PARTIAL** | No value recoding and no replacement of source-bound handles |
| P08 | **Γ class / Bag / Set transition**<br>`crates/kernel-semantics/src/certified_relation_coordinate.rs`<br>`crates/kernel-query/src/relation_state.rs` | Carrier effect, pinned Γ, occurrence class → exact class/FIFO/Set witness + successor | KERNEL; **PARTIAL** | Γ class equality, duplicate multiplicity, FIFO and source generation |
| P09 | **Physical change planner**<br>`crates/kernel-plan/src/direct_relation_root.rs`<br>`crates/kernel-plan/src/native_storage/chunk_authority_cont62_rnd.rs` | Carrier/source relation and layout → physical COW root candidate + stable→physical map | KERNEL; **PARTIAL** | Physical atoms are projection not meaning; B1 successor is certified by pinned authority (not full Γ world equality); source generational locators and physical layout remain separately checked; no shadow second row store; CONT302: one source-bound physical producer retains ephemeral changed-relation proofs, P09→Carrier consumes its exact locator frontier without independently replaying a second map; CONT304: untouched relations use exact Γ identity-lift with a new source-bound revision authority, sharing physical pages/occurrence roots and skipping empty physical Apply |
| P10 | **Query / materialization delta**<br>`crates/kernel-query/src/maintained_plan.rs`<br>`crates/kernel-query/src/differential_program.rs`<br>`crates/kernel-plan/src/runtime_impl/bundle/revision_prepare.rs` | relation change and prepared RelExpr → exact maintained state/delta or unsupported | KERNEL; **PARTIAL** | Exact derivatives; no silent approx/fallback |
| P11 | **History/causal/ownership proof**<br>`crates/kernel-plan/src/runtime_impl/bundle/cell_durable.rs`<br>`crates/kernel-plan/src/runtime_impl/durable/schema_walker.rs`<br>`crates/kernel-lifecycle/src/lib.rs` | source effects, observation capsules, lifecycle → durable history receipt/causal coverage/proof | KERNEL; **ACTIVE** | Causal observers survive migration and rebasing |
| P12 | **Prepared runtime successor**<br>`crates/kernel-plan/src/runtime_impl/owner_types.rs`<br>`crates/kernel-plan/src/runtime_impl/bundle/revision_prepare.rs` | validated changes + physical/delta/materialization → PreparedRuntimeRevisionTransition | KERNEL; **DUPLICATE-RISK** | Current bundle still owns Revision + physical + historical |
| P13 | **Durability PREPARE**<br>`crates/kernel-durability/src/store/transition.rs`<br>`crates/kernel-durability/src/wal/file.rs` | prepared descriptor/effect/expected source → source-bound PREPARE token + LSN | KERNEL; **ACTIVE** | Reject invalid intent before authoritative publish |
| P14 | **Durability COMMIT + barrier**<br>`crates/kernel-durability/src/store/transition.rs`<br>`crates/kernel-durability/src/wal/file.rs` | prepared tokens and append frames → COMMIT receipt/LSN after durability barrier | KERNEL; **ACTIVE** | Two WAL barriers in current production group path |
| P15 | **Runtime publication**<br>`crates/kernel-plan/src/runtime_impl/bundle/cell_durable.rs`<br>`crates/kernel-plan/src/runtime_impl/owner_types.rs` | ack receipt + prepared coherent bundle → single visible revision-pinned Arc snapshot | KERNEL; **DUPLICATE-RISK** | No mixed semantic/physical revisions; old and new authorities coexist |
| P16 | **Checkpoint / snapshot persistence**<br>`crates/kernel-durability/src/store/single_file_backend.rs`<br>`crates/kernel-durability/src/single_file.rs` | published state + durability backend → single-file generation or directory checkpoint | KERNEL; **ACTIVE** | CONT334 P16 checkpoint rejects foreign physical epoch/context/layout before root-issued image serialization; full Γ and durable root-seal certification still OPEN; eager full Revision currently persisted and decoded |
| P17 | **Reopen / WAL recovery**<br>`crates/kernel-plan/src/runtime_impl/durable/runtime_open.rs`<br>`crates/kernel-plan/src/recovery.rs`<br>`crates/kernel-durability/src/store/single_file_backend.rs` | checkpoint + WAL frames + semantic registry → recovered coherent RuntimeRevisionBundle | KERNEL; **DUPLICATE-RISK** | CONT303 direct recovery borrows the source Γ witnesses from the same physical root advanced by the Carrier receipts; logical-only replay retains its own witnesses. CONT304: for relation-only direct WAL replay with pinned Γ context, derive B1 receipts for touched relations only; unchanged roots advance via identity-lift during direct physical publication. Eager Revision and historical reconstruction remain and must be cut over before G07/X1 |
| P18 | **Pinned current/historical read**<br>`crates/cfmd-runtime/src/runtime.rs`<br>`crates/cfmd-runtime/src/query.rs`<br>`crates/kernel-plan/src/runtime_impl/owner_types.rs`<br>`crates/kernel-plan/src/runtime_impl/bundle/snapshot.rs`<br>`crates/kernel-plan/src/direct_relation_root.rs` | Arc snapshot, requested revision, auth → ReadContext / historical world / prepared query | PUBLIC; **ACTIVE** | CONT333: pinned RelationReadSource consumes root-issued `read_relation_epoch320` for inherited sparse leaves; raw leaf-local revision remains fail-closed. Historical does not become alternate current schema authority. No durable-root claim |
| P19 | **Typed query compilation**<br>`crates/kernel-query/src/prepared_rel.rs`<br>`crates/kernel-query/src/rel_eval.rs`<br>`crates/cfmd-runtime/src/query.rs` | pinned Γ, RelExpr, source schema → PreparedQuery or certified lowering | KERNEL; **ACTIVE** | Exact typed query and checked lowering |
| P20 | **Execute / materialize result**<br>`crates/cfmd-runtime/src/runtime.rs`<br>`crates/kernel-query/src/rel_eval.rs`<br>`crates/cfmd-runtime/src/object.rs` | prepared plan + pinned revision + physical/Γ → RelationResult + typed objects | PUBLIC; **ACTIVE** | Query output extensional equivalence to (S,Γ,M) |
| P21 | **Exact watch publication**<br>`crates/cfmd-runtime/src/runtime.rs`<br>`crates/kernel-query/src/maintained_plan.rs` | query-result delta + committed revision → revision-tagged batch/catch-up | PUBLIC; **ACTIVE** | Watch is exact result delta not table-changed notification |
| X01 | **Experimental R&D-130 rooted Bag**<br>`crates/kernel-plan/src/native_storage.rs` | I64 Bag page root + synthetic Γ COUNT → test-only authenticated receipt | TEST ONLY; **NOT REPLACEMENT** | Cannot substitute for full Γ/Set/history/causal |

## End-to-end join conditions (must hold, not yet proved across all branches)

1. `S, Γ, M` represent one logical world, without creating a second current authority from physical pages or a test COUNT.
2. Every edge must bind exact source `RevisionId`, schema/Γ dependency closure and appropriate authorization; stale names/IDs are not silently rebound.
3. Bag duplicate cardinality and FIFO removal are exact under Γ equivalence; Set is extensional; Seq is ordered; nominal identity is distinct from value equivalence.
4. From P13 through P15, successful durable COMMIT and published root agree. Fail/poison/unknown outcomes cannot publish a mixed state. Note current production P13/P14 has **two** WAL durability barriers; the one-fsync R&D physical file is *not* this path.
5. Reopen P17 reconstructs same semantics, historical worlds/causal proofs and authorized read outcomes as before close; reject unsupported Γ or missing proof, never downgrade to X01.
6. Exact watch P21 reports `Δ(q)` for every committed revision, not just physical page touches. `Plan → Candidate` P04 and commit P15 must share semantics.

## Ownership and performance audit frontier

- Primary duplication: `RuntimeRevisionBundle` fields `revision: kernel_revision::Revision`, `physical: Arc<DirectRelationSetRoot>`, and `historical: RuntimeHistoricalDerivedIndex` in `owner_types.rs`. Reopen rebuilds all three via `runtime_open.rs`.
- R&D-130 COUNT receipt X01 is a separate **test-only** minimal experiment, not a proven replacement for P03/P08/P10/P11/P17.
- Commit cost R&D-133: the physical fixture showed 1707 `read`/3892 `lseek`; Bag fixture 3408/4733 at 32768 rows, 20 commits, same 21 `fsync`. The extra reads are candidate work, but no isolated latency attribution by syscall yet.
- Design direction: one verified source + one Carrier → exact Γ Bag/Set/FIFO/history/causal successor → one WAL-recognized publication, deleting old eager owners **only** after equivalent behavior certified.

## Maintenance rule

Future PASS/R&D: mark one ID as the target, record before/after input-output schemas, owner count, Γ proof obligation, result correctness, memory/latency, and status. No new shadow brick without superseding or explicitly deprecating its predecessor.
