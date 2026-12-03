# CONT1043 — operational Native Serving closure

**Operational status: 3/3 CLOSED under reconstructed functional contract.** Original CONT741 2/3 itemization remains archivally missing; this is not a recovered original denominator. Historical CONT761 S00–S10 are below, superseded only in scope/status. Source: repository `SPEC.md` blob `65c1ea3280e8f971340bc1944c94cfc49ae45b2c` (state/query/transaction/watch, P294/P296, product boundary), original semantics comparison RND134, CONT739/761 public API. S00 archival; S06 independent distributed authority belongs to P, S09 performance to B; do not make those double blockers. S08 refers to current declared physical profiles and retained authoritative recovery, not old file formats or hardware outside scope. Do not drop required exact Γ, history or supported Watch semantics. Full historical `at` may build an immutable read-only logical/physical world explicitly; not a second publisher or a watch fallback. Public migration history policy remains `Forget` (also only public variant in CONT739/761); retained Forever stays a kernel-supported path. Exact historical access only with surviving reversible causal coverage; no guarantee to read forgotten history.

| Fixed S3 segment | Acceptance | Evidence | Status |
|---|---|---|---|
| S3.1 | Native genesis/open and a single authority; exact Physical/B1/Γ across checkpoint and cold open on current directory/plain/AES profiles | cont379/380/383/401/558/560/561; native_default_cutover; historical native profiles; F7/I11 preceding crash results | PASS (bounded) |
| S3.2 | Exact native queries, Set/Bag and typed object/reference traversal; Plan/Candidate use the native authority | public native query, speculative query, entity query, cont532; F7 public | PASS (bounded) |
| S3.3 | Maintained Plan/Forest and exact Watch for admitted derivatives; no implicit full recompute; explicit refusal for unsupported | cont703/706/707/710/711/732; protocol nested join refusal; public watch suites | PASS (bounded) |
| S3.4 | Retained history with original Γ, stable occurrences and anchored history, read-only object traversal; schema transport with explicit Forget boundary | cont717/868; native_history_inverse531; cont532; schema/Forget/GC/two cold opens | PASS (bounded) |
| S3.5 | No default legacy fallback, shadow writer or second history authority; detached historic read-only roots allowed | native_default_cutover; production source paths; explicit refusal of historical write and revocation tests | PASS (bounded) |
| S3.6 | Integrated public/kernel cross-gate regression, supported-profile negatives and source reproducibility | final workspace, protocol, public, runtime, host, targeted kernel and replay; exact wider suite status in report | PASS (bounded) |

[Executed evidence and limits](evidence/cont1043/CONT1043_NATIVE_SERVING_REPORT_2026-11-26.md). S3.1–S3.6 6/6. S 3/3 reconstructed; P/R/D/B not promoted.

---

# S — Native Serving 3/3

**Official status: 2/3 (CONT741)**; official third item provenance to be recovered in G00. A rowless runtime and native cold reopen **do exist**; the remaining work is not creating another native engine.

## Existing owner inventory

- `cfmd-runtime/src/runtime.rs`: `DatabaseBuilder<RowlessRevisionCandidate>` source-native create/open, `SourceNativeDatabase466`, `snapshot_source_native466`, `query_source_native466`, `objects<E>`, `commit_source_*`.
- `kernel-plan/src/runtime_impl/durable/rowless_runtime371.rs`, `runtime_open.rs`, `rowless_durable370.rs`; source-born B1/Γ and native WAL checkpoint/reopen.
- `kernel-plan/src/direct_relation_root.rs`, `kernel-plan/src/preparation/ordered_view.rs`, `kernel-query/src/maintained_plan` and `factor_program.rs`: native source projections, exact query and incrementally maintained results.
- Existing tests: `cont379_native_checkpoint_semantic_head_matches_full_oracle_without_full_recovery`, `cont380_native_replay_exact_carrier_wal_preserves_bag_fifo_and_views`, `cont383_native_writable_reopen_repeated_commits_zero_net_and_fifo_history`, `cont401_native_genesis_has_no_servable_full_owner_and_reopens_carrier_wal`, `cont558_single_file_native_serving_reopens_committed_bag_wal_without_full_revision`, `cont560/561` actual process kill, `cont611/612` public native reopen+backup, `cont703/706/707/710/711/714/732` broader Plan/Γ histories.

## Closure checklist

- **S00 — OPEN:** trace official accepted third obligation and original evidence for 2/3.
- **S01 — EXISTING-CODE:** native genesis via directory/single-file including declared encryption support; immutable pinned snapshot and writes to the same runtime.
- **S02 — EXISTING-TEST:** source-native WAL/checkpoint/cold open preserves revision/handles/retry/Γ identity, no eager full owner.
- **S03 — OPEN verification:** public default query/objects/ref traversal, semantic Set/Bag/sequence and exact projections, named Γ/ordering after migration and compaction.
- **S04 — OPEN verification:** maintained `RelExpr`, Plan/Forest multi-root and exact watch across mutation, rollback, checkpoint and two cold opens; no hidden full recompute as exact delta.
- **S05 — OPEN verification:** native schema migration and historical `at(rev)` with lifecycle/ownership/alias/Γ and inverse constraints (interop with R and I).
- **S06 — OPEN verification:** transport/repl independently authenticated, source effect and resumed native serving preserve same causal identity (interop with P).
- **S07 — OPEN:** production call-chain prove no `Revision` shadow/routing, silent full fallback or double physical authority for every *admitted default* operation; unsupported APIs fail explicitly.
- **S08 — OPEN:** directory/single-file/encryption, wrong key, torn WAL, stale pins, SIGKILL suite reused (not rebuilt).
- **S09 — OPEN:** measurable read/write/query cost and memory/latency frontiers on the default path, link to B.
- **S10 — OPEN:** close missing official serving item with full public→kernel→cold witness and cross-gate regression.

**Important nuance:** `docs/architecture/CFMD_DATAFLOW_MAP.md` describes an older R&D-134 path and flags full-owner duplication. Verify actual CONT741 code before treating that snapshot as the current default. S does not imply D is closed.
