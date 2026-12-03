# CONT1110 — finish arbitrary Query and native residual admission
Read CONT1109 report, PASS653_START_HERE, normative gates, WORK_ITEMS, evidence/cont1109. Rust 1.100.0 offline locked; direct cutover, no new WAL authority, no fallback/Legacy/Obsolete. PASS653 6/7, F7/7 R2/2 S3/3 I11/11 P4/4 D1/1 B0/1, B00–B12 0/13 B07 FAIL B10 OPEN. Diagnostics 13/17.

1. Complete arbitrary Query: chained Union→Filter→RowLocal now passes on 3 storage profiles, with hidden reentry, sparse highest-slot frontier, checkpoint/compaction between migrations, archived historical read and exact cold oracle. Public chained API 1/4/16 writers, mixed rewrites and Γ/inverse still need explicit certification. Same-epoch sparse historical reads on explicitly ordered B1 deliberately reject: historical overlay formerly merged by identity, cannot resurrect a deleted nonmonotone occurrence at its exact logical position without retained order provenance. Extend original durable source-issued Carrier effect/order proof or epoch order owner to preserve deleted order keys (not handle renumbering, rank cache, or full evaluator fallback). General exact recovery consumers that lack archived checkpoint frontier remain to audit, as do retention/replication/Forget. Prior cont723 Forget baseline not claimed repaired.
2. Extend CONT1108 factorized global Count/Join existing graph to keyed Count and safe filter/projection pushdown, AntiJoin/Set/TopK if semantically equivalent; no second evaluator. For arbitrary variable-width/reference types derive payload/provenance and exact admission, retain overflow/tie/Bag order. No irreducible output-size claim below emitted cardinality.
3. Actual residual work: derive unique dirty chunks/FIFO links/Merkle pages and canonical WAL/causal receipt work, pre-stage admitted prefixes outside final reservation. Existing credits 256 records, 4096 coordinates, 8 MiB logical bytes, 1,048,576 work and 65,536 graph units are not physical/time bounds. Instrument allocator domains and FIFO hold/p99/RSS, conditional fsync limits. No fabricated bound.
4. Mixed/object/inverse/group positive credit: reuse exact source-bound formation and sole publisher, no source mutation bypass, verify concurrent migrations, cancellation, uncertain COMMIT, full crash/retention/replication physical deletion. Selective prior crash campaigns do not close whole-chain. No gate promotion without original acceptance proof.
5. Source-only ZIP <20 MB, actual R01–R12, reversible patch, verify CRC, SHA and input manifest. No cumulative raw logs, no target/binaries. N4096 SQLite CONT1108 and CONT1109 NOT RUN; last complete CONT1102 16/31 median, 12/31 all paired. Prioritize zero downtime.

## Diagnostic scenarios (not a new normative gate)
[x] Old immutable snapshot reads
[x] Concurrent source writes during target preparation
[x] Exact RowLocal causal catch-up (including chained nonmonotone scope, three profiles)
[x] Atomic Physical/B1 publication
[x] Positive-credit admission (fixed-width scalar nonlinear incl global Count/Join, no materializations)
[x] Exhausted credit parks FIFO writer without losing ticket (ordinary and exact fanout)
[x] 1/4/16 writers (prior nonlinear + public integration)
[x] Concurrent migrations (prior verified scope; nonlinear-specific full race still open)
[x] Idempotent txid
[x] Stable-handle lineage / ABA
[x] Cold reopen three storage profiles
[x] Relation-only incremental model rules
[x] Incremental Γ I64 AntiJoin/Count
[ ] Arbitrary Query rewrite (factorized global Count/Join, chained nonmonotone unary/RowLocal verified; general types, arbitrary huge intermediates, same-epoch historical order remain)
[ ] Mixed/object/inverse/group commit under positive-credit lease
[ ] Complete crash recertification of new lease (selective parked matrix see CONT1108 actual report; whole-chain/uncertain source COMMIT remain)
[ ] Proven bounded writer pause
13/17 diagnostic; PASS653 6/7 unchanged.

N4096 NOT RUN both CONT1108 and CONT1109. Last complete CONT1102 16/31 median and 12/31 all paired; no promotion. Generated using stable operation order of scenario_checklist1068.py, no fabricated ratios.

| Операция, 4096 строк | CONT1108 | CONT1109 |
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
