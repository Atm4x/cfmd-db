# CONT1050 current bounded product acceptance

**D 1/1 (D1–D6 6/6).** This is the default integration gate, not a universal release claim. Historical D00–D12 below describe the older dual-owner state and broad audit requirements; do not treat them as new gates.

| Fixed task | Evidence | Historical scope |
|---|---|---|
| D1 | Single default reexport of Carrier Native; no active alternate full owner | D02, D11 owner cutover |
| D2 | Exact module digests, structural Γ, field/column identities; direct object and Plan denial | D03, D05, D08 |
| D3 | Object graph, Plan/Candidate, query, Ref/OwnedMany, orphan, three profiles | D01, D04, D05, D10 |
| D4 | Exact watch poll/cancel/restart, inverse/redo and retry, checkpoint/GC and two cold opens | D06, D07, D10 |
| D5 | Exact full retained SchemaBridge, unchanged typed projection, current permissions; no value-transform or detached old-world fallback | D03, D08, D11 |
| D6 | Active public and host/protocol/runtime suites, cross-gate regression, runnable public SQLite correctness probe | D00, D09, D12 |

## User workflow
1. Define `CfmdEntity` and `CfmdSchema` (or explicit dynamic schema); create `cfmd::Database::builder(path).storage(profile).create_authoritative::<M>()`.
2. Obtain `db.context::<M>()`, assign a transaction ID, stage object/relationship operations. A speculative Context reads the Candidate, not committed HEAD. Use `db.plan()` and `plan.candidate()` for explicit preview; `db.commit_plan` publishes the same validated effect. Do not mix contexts from different DBs or silently reinterpret Γ.
3. Query via `EntitySet`, symbolic relationship predicates and snapshots; exact async subscription uses the admitted derivative, commits advance a revision-tagged result; unsupported operators fail explicitly.
4. Read `db.at(revision)` when retained; call `commit_inverse` with the exact effect ID and new tx; undo/redo is compensating history. Repeat identical commit acknowledges prior revision.
5. Prepare and execute a `MigrationModel` under current authority. Public policy remains explicit `Forget` for migration inverse complement; it does not erase unrelated retained history. Old typed contracts require an exact source and unchanged projection through every retained hop. Transformed old-language objects or detaching a transported dynamic snapshot are explicitly unsupported; a current contract can be selected. Revoked current permissions deny publication.
6. Checkpoint, compact and close/reopen the same profile. Exact retained state and receipts survive; unsupported retention and backup authority still fail closed.

The full public workflow is an executable test `crates/cfmd/tests/cont1050_default_workflow.rs`, not a second facade. Optional future language bindings, arbitrary old-schema retargeting and incompatible pre-release retry identities are not default acceptance obligations. Existing dynamic `ReadContext` bridge handles its admitted exact queries, not a fallback writer. No SQL layer, new dependency or obsolete test activation.

B entrypoint: [probe contract](../../../tools/cont100_sqlite_gate/PUBLIC_PROBE.md). The debug probe is only correctness and harness readiness. B00–B12 remain open. See [exact report](evidence/cont1050/CONT1050_DEFAULT_DATABASE_REPORT_2026-11-26.md).

---

Historical CONT741 checklist follows.

# D — Default Database 1/1

**Official status: 0/1 (CONT741).** This is an *integration acceptance gate*, not a claim that the database API or native runtime does not exist.

## Current code and architectural tension

- `crates/cfmd/src/lib.rs` exports an object-first Rust facade, `Database`, `Context`, typed schema/macros, relationships, Plan/Candidate, history/undo, watch and a deliberate `dynamic` escape hatch. It also exposes explicit `native` and `full` namespaces.
- `crates/cfmd-runtime/src/runtime.rs` has `DatabaseBuilder<R>` and distinct builder-owner impls (`RowlessRevisionCandidate` and `Revision`), `SourceNativeDatabase466`, `FullRevisionDatabase` and two sets of snapshot/commit APIs. This existence **does not prove** one default runtime.
- `crates/cfmd-runtime/src/object.rs`, `intent_journal.rs`, `plan.rs`, `candidate.rs`, `typed.rs`, `migration.rs`, `schema_model.rs`; `kernel-plan` and `kernel-query` provide already built exact Plan/Γ/watch/historical mechanisms.
- Normative source (remote repository `SPEC.md`, `PROJECT_RULES.md`): one revision `(S,Γ,M)`, one typed product surface, object-first, no hidden routing/fallback, source-epoch formation seals, no second logical store. A source-only archive must not silently be equated to the remote main revision.

## Closure checklist

- **D00 — OPEN:** freeze *user-visible* minimal default product contract and exact accepted operations, mapping `SPEC.md` to implementation. Produce 1-page user workflow (schema, create/open, plan, preview, commit, snapshot, query, migrate, inverse, watch, close/reopen).
- **D01 — EXISTING-CODE:** object-first `cfmd` public crate, `Id`, `Ref`, `Many`, `OwnedMany`, nominal/structural types, explicit dynamic relation-level interface.
- **D02 — OPEN:** one selected `Database` default and `Context<M>` owner, single coherent revision/Γ/physical root across all API operations; eliminate double-owner/routing risk, no legacy fallback. A deliberately unsupported operation must fail clearly.
- **D03 — OPEN:** creation/open path (including schema authority and SchemaBridge) works on standard declared directory/single-file/encrypted profiles; stable types, errors, revision IDs and lifecycle.
- **D04 — EXISTING-CODE / OPEN integration:** Plan → Candidate queryable preview → validate → commit; same typed semantics, exact relational/model changes, retries, migration and A formation seal.
- **D05 — EXISTING-CODE / OPEN integration:** default object reads/writes, deep symbolic Ref/Many traversal, ownership/orphans, value-object mutation, constraints, query semantics Γ/Bag/Set/Map/Seq and deterministic ordering.
- **D06 — EXISTING-CODE / OPEN integration:** stable public history, `at(revision)`, exact inverse/undo/redo, latest/wrapped API without accessing kernel internals; retention-compatible.
- **D07 — EXISTING-CODE / OPEN integration:** exact query-result watch async semantics, maintained Plan/Forest across source revisions, no hidden full recompute and cancel/restart behavior.
- **D08 — OPEN:** public `SchemaBridge`/typed context migration and permission/deployment proof; no full-source redo or invalidated semantics under Γ change.
- **D09 — OPEN:** local binding/tooling boundary stable enough for Rust-first application, no requirement to ship optional future Python/.NET/Studio to call D complete unless normative scope explicitly says so.
- **D10 — OPEN:** full E2E examples as **tests** of the default API (not `kernel-*`), with exact source schema and two cold opens, directory/single-file/encrypted supported profiles and crash/retry/undo/watch.
- **D11 — OPEN:** audit all public methods to identify `full`-only paths, implicit mode switching, duplicated owner, unbounded hot path, wrong error classification; explicit migrated/superseded API map.
- **D12 — OPEN:** one default release-candidate integration certificate with F/R/S/I/P relevant accepted operations and exact benchmark B entrypoint; only then 0/1→1/1.

**Avoid:** broad generic SQL dialect, second runtime facade or compatibility layers. **Do:** simplify/remodel aggressively if a single clean typed architecture cannot be recovered. D is the anchor for the SQLite gate.
