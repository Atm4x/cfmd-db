# CONT1109 — remove nonmonotone preimage restriction and finish native residual work
Input CONT1108 source-only ZIP (SHA256 in final external report). Read R01–R12, PASS653_START_HERE, official gate docs, WORK_ITEMS, evidence/cont1108. Rust 1.100.0 supplied offline locked; no external repository or legacy edits. Direct architectural cutover, no fallback/compatibility wrappers.

1. Prioritize arbitrary Query rewrite: replace active unary Bag/RowLocal source-order/preimage contract which rejects nonmonotone stable handles after nonlinear Query migration. Reuse persisted Physical/B1 logical order keys and archived source preimage authority, separate identity from rank; preserve hidden reentry and new births across exact suffix, epochs, inverse, compaction and independent cold oracle. No handle renumbering, full evaluator fallback or second raw owner. Public chained nonlinear→unary→RowLocal, 1/4/16 writers, all three profiles, exact order/identity plus cold compaction; test reordered deleted and resurrected preimages, repeated migrations and Γ.
2. CONT1108 now factors global Count directly over JoinEq using persistent per-key cardinalities and sum of products. Extend the existing graph (not a second evaluator) to keyed Count, projections/filters with semantically safe pushdown, AntiJoin/Set/TopK where equivalent; separate unavoidable output-size lower bounds from removable intermediate expansion. Independent explicit evaluator remains the oracle. Fixed-width lease currently only Unit/Bool/I64/F64; add variable-width text/ref semantic payload provenance and exact admission accounting (including canonicalization cost), no artificial fixed-width accounting. Preserve ordinal/tie/overflow semantics and stable handles.
3. Rolling certified prefix staging now takes place with lease open when attempts remain; exact relation-only source candidates form off FIFO and bind immutable root, lineage, lease identity and canonical record before PREPARE. Final reserved residual can still be large when exhausted/parked. Derive actual touched chunks/FIFO links/Merkle pages and canonical WAL/causal receipt work; pre-stage as much as possible before reservation and bound final work, with conditional fsync assumptions. Measure actual FIFO hold/p99, allocator-domain live/requested/peak, RSS; do not confuse logical work with dirty bytes or time. Current credits unchanged (256 records, 4096 coordinates, 8 MiB logical envelope, 1,048,576 work, 65,536 graph units). No new durable authority.
4. Mixed/object/inverse/group exact positive lease remains OPEN. General exact mixed/object forms off FIFO but fences final; group commit is distinct from Query Group. Derive source-bound model/reference/frame and inverse proofs, extend existing exact candidate/publisher, ensure no bypass across admin/replication/retention. Test simultaneous migrations, cancellation/uncertain COMMIT, parked FIFO + actual staging/WAL crashes, full recovery and physical deletion. Prior cont723 Forget fixture baseline not claimed repaired.
5. PASS653 6/7 unchanged F7/7 R2/2 S3/3 I11/11 P4/4 D1/1 B0/1; B00–B12 0/13 B07 FAIL B10 OPEN. No new gates. SQLite N4096 CONT1108 NOT RUN; last complete CONT1102 16/31 median, 12/31 all paired. Prioritize zero downtime per user, report NOT RUN if no completed paired campaign. Compact source-only ZIP <20 MB, R01–R12 evidence and next prompt; no target/binaries or cumulative raw logs. Preserve all normative docs and old evidence, verify reversible patch and ZIP manifest/CRC.

## Diagnostic scenarios (not a new normative gate)
[x] Old immutable snapshot reads
[x] Concurrent source writes during target preparation
[x] Exact RowLocal causal catch-up (monotone scope)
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
[ ] Arbitrary Query rewrite (factorized global Count/Join, general types, nonmonotone unary/RowLocal, arbitrary huge intermediates remain)
[ ] Mixed/object/inverse/group commit under positive-credit lease
[ ] Complete crash recertification of new lease (selective parked matrix see CONT1108 actual report; whole-chain/uncertain source COMMIT remain)
[ ] Proven bounded writer pause
13/17 diagnostic; PASS653 6/7 unchanged.
N4096 NOT RUN both CONT1107 and CONT1108. Last complete CONT1102 16/31 median and 12/31 all paired; no promotion. Generated using stable operation order of scenario_checklist1068.py, no fabricated ratios.

| Операция, 4096 строк | CONT1107 | CONT1108 |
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
