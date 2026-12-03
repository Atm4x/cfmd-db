# CONT1118 — lifecycle-aware arbitrary Query rewrite and native physical placement

Input CONT1117: verified stable native reverse postings tied to shared B1-content, exact inserted handle delta, no second physical owner; independent finite oracle. E matrix 36/36 (six operator forms × scalar/Seq live refs × three profiles), post-cutover lifecycle 3/3; selective SIGKILL 30/30 printed PASS, exit 0. Alltargets E exit 0, four crates 489 PASS / 25 ignored. Production unchanged by F crash-test plumbing. Do not assume complete crash closure; actual COMMANDS.json controls. Source format unchanged. Read PASS653_START_HERE, roadmap, contract, WORK_ITEMS, actual CONT1117 report. Rust 1.100.0 offline locked, no Legacy/Obsolete, no SQL planner/executor, no compatibility fallback, preserve one native authority.

1. **Arbitrary Query closure is the priority**: current migration progress classification still requires frozen nonrelation state, relation-only schemas with no fields/objects, RelationData under the lease. Ordinary post-cutover flat mixed creation/deletion verified; it is not admission proof. Inspect `DurableAdmissionGuard1090::prepare_with_credit1098`, `NonlinearAdmission1107::preview`, exact ingress source pin, `commit_source_issued_finite_model673`, `derive_flat_mixed_successor1052`, migration semantic retry at `prepare_source_native_migration_target_at1086`. Cut over to a single source-bound exact mixed delta (nonrelation change, membership, handle edits, inverse and rule witnesses), computed outside FIFO with exact revision/plan/phase/effect recheck, committed debt on COMMIT only. No brute full rebuild under fence or extra WAL owner. Current flat mixed derivative computes `ModelRuleWitnessState::build_from_source`; replace with incremental rule support from exact footprints where possible. Certify target lifecycle/extent mapping and surviving reverse postings using stable handles, including create/delete/cascade, mixed/object/inverse/group, aliases and unresolved rejection. Lifecycle changes may alter target validity even for unchanged row values; charge exact affected consumers. Retain guard until actual durable tests pass. Do not use equal-value matching or rank as identity.
2. General materializations: retain existing compiled Γ I64 pair with independent passthrough dependencies. General `CarrierSelected`/`DeferredPhysicalObservation` must share one source-bound incremental producer and exact support/query transport with target schema, not compile full output under fence. Huge intermediate factorization beyond global/keyed Count Join remains open. Reuse algebraic cardinality and first-witness support, remove intermediate enumeration where legal; do not just increase credits or add fallback. For nested guarded live-ref type classes, add recursive live and structural equality verification; existing Seq coverage not universal proof.
3. Physical debt: `OrderedPhysicalPlacement1114` existing graph uses actual private graph placement; pointwise `PointwiseAdmission1116` currently caches compile and counts exact canonical payload/envelope, but has no unique page placement certificate. Derive actual target Physical/B1 location/links/free-list and native dirty-page bounds from pinned target leaf; source handle.slot is not physical slot. Reuse unique page debt/rolling refund model; include headers/Merkle/prerequisites, before/after page bounds, exact staged prefix, no duplicated raw row owner. Prefer preparing the exact native target derivative outside fence and reusing it at publish (not recomputing). Bound residual work with conditional IO assumption; actual fsync wall bound impossible without IO assumption. Complete whole-chain/uncertain source COMMIT and live mixed crash cross-product, not just count subtests. Do not reopen a closed lease.
4. External profiler mandatory, Library `rust-huge-profiler.zip` SHA256 `74ce93964ce3830164f2fad0c3eb8e6d7b0703df753684922361ade209de4e4f`. Reuse exact hot-group 1080 source commit workload and binary hashes, separate global heap and instrumented phases. E hot allocations 3,171,230 vs fresh baseline 3,183,752, peak heap same; pointwise exact preview 87→27, repeated compilation 60→0; no timing claim. Native delta scratch and RelationBaseWitness family remaining, prioritize functional closure over microoptimization. Source-only ZIP <20 MB (raw traces separate), full manifest and reversible patch.

## Diagnostic scenarios (unchanged 13/17, PASS653 6/7)
[x] Old immutable snapshot reads
[x] Concurrent source writes during target preparation
[x] Exact RowLocal causal catch-up
[x] Atomic Physical/B1 publication
[x] Positive-credit admission (scalar/nested live-reference Query, frozen lifecycle)
[x] Exhausted credit parks FIFO writer without losing ticket
[x] 1/4/16 writers
[x] Concurrent migrations (prior verified scope)
[x] Idempotent txid
[x] Stable-handle lineage / ABA
[x] Cold reopen three storage profiles
[x] Relation-only incremental model rules
[x] Incremental Γ I64 AntiJoin/Count, independent Query coexistence
[ ] Arbitrary Query rewrite (stable ordering verified; lifecycle/general materializations/huge intermediate classes remain)
[ ] Mixed/object/inverse/group under rolling lease
[ ] Complete crash recertification
[ ] Proven bounded writer pause

N4096 NOT RUN both CONT1116 and CONT1117; last complete CONT1102 16/31 median, 12/31 all pairs. No promotion. Stable order:

| Операция, 4096 строк | CONT1116 | CONT1117 |
|---|---|---|
| [ ] Γ/Bag historical admission | NOT RUN | NOT RUN |
| [ ] Γ/Bag historical right | NOT RUN | NOT RUN |
| [ ] Γ/Bag historical left | NOT RUN | NOT RUN |
| [ ] Γ/Bag receipts | NOT RUN | NOT RUN |
| [ ] Delta | NOT RUN | NOT RUN |
| [ ] Γ/Bag final antijoin | NOT RUN | NOT RUN |
| [ ] Γ/Bag seed | NOT RUN | NOT RUN |
| [ ] Γ/Bag historical join | NOT RUN | NOT RUN |
| [ ] Γ/Bag left scan | NOT RUN | NOT RUN |
| [ ] Γ/Bag final join | NOT RUN | NOT RUN |
| [ ] History | NOT RUN | NOT RUN |
| [ ] Γ/Bag right scan | NOT RUN | NOT RUN |
| [ ] Γ/Bag historical antijoin | NOT RUN | NOT RUN |
| [ ] Γ/Bag join | NOT RUN | NOT RUN |
| [ ] Retry | NOT RUN | NOT RUN |
| [ ] Γ/Bag antijoin | NOT RUN | NOT RUN |
| [ ] Delete | NOT RUN | NOT RUN |
| [ ] Γ/Bag mixed transaction | NOT RUN | NOT RUN |
| [ ] Insert | NOT RUN | NOT RUN |
| [ ] Update | NOT RUN | NOT RUN |
| [ ] Scalar mixed transaction | NOT RUN | NOT RUN |
| [ ] Redo | NOT RUN | NOT RUN |
| [ ] Inverse | NOT RUN | NOT RUN |
| [ ] Ordered top with ties | NOT RUN | NOT RUN |
| [ ] Filter | NOT RUN | NOT RUN |
| [ ] Scalar seed | NOT RUN | NOT RUN |
| [ ] Point | NOT RUN | NOT RUN |
| [ ] Watch init | NOT RUN | NOT RUN |
| [ ] Γ/Bag reopen | NOT RUN | NOT RUN |
| [ ] Historical point | NOT RUN | NOT RUN |
| [ ] Scalar reopen | NOT RUN | NOT RUN |
