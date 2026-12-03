# CONT1117 — stable-handle reverse-reference index and live-reference Query migration

## R01 — FOLLOW PLANS / СЛЕДОВАТЬ ПЛАНАМ
Received CONT1116 SHA256 `4b8f56a9e5ffff8d1d574dc1e1036347e35d09eacbfa7304013efcf9bdfe87bc`, 4775 manifest entries, original CRC and all SHA256 verified. Rust 1.100.0 (`0ef1bc386`, offline locked). PASS653_GLOBAL_ROADMAP.md, CONT_REPORT_CONTRACT.md, GATE_DEFAULT_DATABASE.md, WORK_ITEMS.tsv preserved. Original F/S/I/P itemization remains archival missing; official reconstructed counts unchanged. Active work is the existing online migration diagnostic's arbitrary Query rewrite and reference identity blocker; no new normative task IDs or denominator.

## R02 — CURRENT PLAN
Restore the unsupplied CONT1117 changes described in the pasted progress log from the actual CONT1116 source, cut over native reverse consumers to B1 stable handles, preserve independent finite positional oracle, carry exact inserted handle identities, exercise nonlinear live refs, freeze lifecycle during positive lease until its cost and semantic proof exist, reuse external profiler. No backward durable format change. No Legacy/Obsolete edits.

## R03 — IMPLEMENTED / REAL PROGRESS
- `kernel-model/live_refs.rs`: native postings `Stable(StableRowHandle)`; narrow `NativeRelationOrder1117` pinned resolver; B1 `RelationBaseContent` shares Arc with existing witness (no second row catalog). Rank is resolved only when required by an API/diagnostic. Cold compilation and promotion bind the actual native B1 order; positional Base/Tail only for independent finite model. Same-handle replacements certified by old rank -> handle and exact target membership, inserted identities from B1, uniqueness and cardinality checked. Sparse grouped persistent reverse map patch, allocator-aware scratch (`MetadataAllocation` and `PersistentAllocation`), no full relation scan in delta. This depends on already admitted B1 producer/physical root; trait is not an untrusted issuer certificate.
- `RowlessRelationChange1052` and `MigrationSemanticDelta1089` carry exact inserted handles, never infer identity by matching equal values. `revision_prepare`, `rowless_runtime371` and cold checkpoint owner use shared target pin. `historical_query1043` consumes stable posting directly, resolves rank only for diagnostic validation. Ordered query graph allows source-derived closed guarded types under frozen nonrelation state. Pointwise Bag Filter/Project supports reappearance at middle and compound copied cells; no positional fallback for active native path. No disk-format change.
- `PointwiseAdmission1116` caches compiled BagOccurrenceQuery1104 in immutable lease plan. Preview uses pinned map and charges exact encoded before/after payload as before. Repeated compilation still exists elsewhere in migration catch-up; physical placement debt remains open for pointwise. Native graph's existing page debt and rolling refunds retained.
- Frozen lifecycle remains mandatory during positive-credit Query migration. New test after cutover adds a live entity and referencing row atomically, rejects unresolved ref and deletion with surviving consumer, then deletes entity and consumer in one native mixed commit, verifies external membership/oracle and cold reopen. Internal dense tombstone retention is legal; C test failed comparing raw dense IDs, D fixed the test to compare external memberships and consumers, not production semantics. No claim mixed lease supported.
- New durable independent finite oracle across six operator forms (Filter/Project, Union, Join, TopK, Distinct, AntiJoin), scalar and Seq live refs, three storage profiles. 36/36 scenarios pass on E; 3/3 post-cutover lifecycle scenarios pass. Each migration makes three accepted source updates and checks candidate rows, exact stable posting coordinates, txid retry/credit, middle reappearance, order, cold reopen, checkpoint/compaction and post-cutover same-handle update. Closed guarded recursive *nonlive* case existing regression; recursive live types are not exhaustively verified.

## R04 — TESTS / HOSTILE VERIFICATION
| Campaign | Exit | PASS/FAIL/ignored |
|---|---:|---|
| baseline build | 0 | no complete summary |
| build a | 0 | no complete summary |
| build b | 0 | no complete summary |
| build c | 0 | no complete summary |
| build d | 0 | no complete summary |
| build e | 0 | no complete summary |
| build f | 0 | no complete summary |
| baseline check | not recorded | no complete summary |
| workspace all targets | 0 | no complete summary |
| live matrix b | 0 | 1/0/0 |
| live matrix c | 101 | 0/1/0 |
| live matrix d | 0 | 1/0/0 |
| live matrix e | 0 | 1/0/0 |
| live matrix F | 0 | 1/0/0 |
| new live crash matrix | 0 | 1/0/0 |
| E cont1116 | 0 | 4/0/0 |
| E cont1112 | 0 | 2/0/0 |
| E cont1114 | 0 | 2/0/0 |
| E cont1107 | 0 | 6/0/0 |
| E cont1115_guarded_recursive_query_lease | 0 | 1/0/0 |
| E cont105 | 0 | 4/0/0 |
| E cont106 | 0 | 6/0/0 |
| E cont108 | 0 | 8/0/0 |
| E cont109 | 0 | 15/0/1 |
| crates | 0 | 38/0/1 / 376/0/21 / 39/0/3 / 36/0/0 |
| public integration | 0 | 9/0/0 |
| base heaptrack hot | 0 | 1/0/0 |
| base heaptrack pointwise | 0 | 1/0/0 |
| base strace | 0 | 1/0/0 |
| final heaptrack hot | 0 | 1/0/0 |
| final heaptrack pointwise | 0 | 1/0/0 |
| final strace | 0 | 1/0/0 |
| instrumented phases | 0 | 1/0/0 |

Campaigns overlap; do not add distinct campaign counts as a total workspace result. E production binary is measured; F only adds crash test/fixture plumbing. New selective SIGKILL campaign: 30/30 printed PASS, process exit 0; no whole-chain claim. Points extent_reserved, extent_staged, before_prepare, after_prepare, after_commit, at attempt 3; Filter/Project and nested TopK across three profiles. Partial extent is not exercised by this small fixture. Existing CONT1107 crash regression separate. Public integration status: 0. Full kernel-plan/workspace tests not run.

## R05 — Allocator-aware external profiling
Same environment rebuilt CONT1116 and E production CONT1117 with identical build flags; 1080 source commits, migration and recovery three profiles. Tool package SHA256 `74ce93964ce3830164f2fad0c3eb8e6d7b0703df753684922361ade209de4e4f` verified. Full source binary hashes, exact stack parser and raw traces in separate archive.

| Metric | CONT1116 fresh | CONT1117-E |
|---|---:|---:|
| Global allocations | 3,183,752 | 3,171,230 |
| Temporary allocations | 217,078 | 219,100 |
| Peak heap | 10.27 MB | 10.27 MB |
| Peak RSS with Heaptrack overhead | 108.44 MB | 108.51 MB |
| fdatasync | 2198 | 2198 |
| fsync | 115 | 115 |
| Global pointwise fixture allocations | 125,209 | 125,167 |
| Pointwise preview stack allocations (exact preview symbol) | 87 | 27 |
| BagOccurrenceQuery1104 inside preview | 60 | 0 |

Overall -12,522 allocations (-0.3933%), temporary +2,022, no wall-time gain claim. User-supplied intermediate CONT1117 numbers 3,169,016 and 90→30 refer to different unsupplied build/symbol attribution; not substituted for actual measurement. Current exact preview-symbol filter measures 87→27 (-69.0%), compile substack 60→0. Native delta phase samples use instrumented domains, not global Heaptrack counts. `RelationBaseWitness` stack family remains large; don't equate that family to clone alone. Raw profiler ZIP `CONT1117_EXTERNAL_PROFILER_EVIDENCE_2026-11-28.zip`, bytes 10524033, SHA256 `bfd40df9ae2d3fa9e7d77f732814b4313a16eaaa63a17524f7ee5295fefe0d7e`, CRC verified.

## R06 — PERFORMANCE
N4096 SQLite NOT RUN; prior complete CONT1102 16/31 median, 12/31 all pairs. No speed gate promotion.

## R07 — OFFICIAL PASS653 MAP
| Gate | Before | After |
|---|---:|---:|
| Finite ingress | 7/7 | 7/7 |
| Recovery | 2/2 | 2/2 |
| Native serving | 3/3 | 3/3 |
| Native inverse | 11/11 | 11/11 |
| Replication | 4/4 | 4/4 |
| Default Database | 1/1 | 1/1 |
| SQLite ≤1.5× | 0/1 | 0/1 |
Main 6/7 unchanged; B00–B12 0/13 B07 FAIL B10 OPEN. No new normative gate.

## R08 — Diagnostic scenarios
[x] Old immutable snapshot reads
[x] Concurrent source writes during target preparation
[x] Exact RowLocal causal catch-up
[x] Atomic Physical/B1 publication
[x] Positive-credit admission (including scalar/nested live-reference Query with frozen lifecycle)
[x] Exhausted credit parks FIFO writer without losing ticket
[x] 1/4/16 writers (previous and CONT1107 regression)
[x] Concurrent migrations (prior verified scope)
[x] Idempotent txid
[x] Stable-handle lineage / ABA
[x] Cold reopen three storage profiles
[x] Relation-only incremental model rules
[x] Incremental Γ I64 AntiJoin/Count; independent Text Query coexistence
[ ] Arbitrary Query rewrite (stable live-reference ordering blocker removed for tested class; lifecycle, broader materializations and factorization remain)
[ ] Mixed/object/inverse/group commit under rolling positive-credit lease
[ ] Complete crash recertification of new lease (selective live ref campaign above, whole-chain/uncertain source COMMIT remain)
[ ] Proven bounded writer pause (pointwise physical placement/page debt and post-staging wait open)

13/17 unchanged. New test subcases do not add diagnostic gates.

## R09 — EVIDENCE
COMMANDS.json, PROFILE.txt, REPRO.md, NEXT_DESIGN.md, exact hashes and reversible patch. Raw traces/logs separate. Original report and pasted progress differed; rebuilt from actual source, not recovered unsupplied binary.

## R10 — INTEGRITY
16 original files changed (including start-page documentation), no removals. Forward and reverse patch checked against every changed original hash. Source ZIP regenerated manifest and CRC/byte comparison. Original archive untouched. No target, binaries or raw traces in source ZIP. Existing historical evidence retained byte-identically except manifest.

## R11 — NEXT
Prioritize actual arbitrary Query closure: lifecycle admission and model-rule exact sparse producer; generalized materializations; huge intermediate algebra, not additional ad-hoc fallback. Pointwise physical placement use existing native B1/physical location witness and unique page debt; no handle.slot assumption. See NEXT_DESIGN.md.

## R12 — WALL CLOCK / SQLITE
Started approximately 2026-11-28 10:50 UTC; evidence sealed 2026-11-28T11:07:09.830232+00:00. NOT RUN N4096 both CONT1116 and CONT1117. Last complete CONT1102 16/31 median, 12/31 all pairs. Stable operation order from scenario_checklist1068.py.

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
