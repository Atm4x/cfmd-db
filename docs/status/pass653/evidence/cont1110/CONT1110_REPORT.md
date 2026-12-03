# CONT1110 — durable sparse historical logical order / PASS653

## R01 — СЛЕДОВАТЬ ПЛАНАМ / FOLLOW PLANS
Input CONT1109 verified against handoff SHA256 83a8d405f5147f64c67b341c1ca7f31d00dea49c6667ac0d302838890fdcc836, 4708 manifest entries and CRC. Supplied Rust 1.100.0 offline locked. Read PASS653_START_HERE, roadmap (top CONT1052 main 6/7), original seven GATE files, WORK_ITEMS and CONT1110 handoff. No new gate. Scope D06/D08, retained recovery and F7.3 durable formation. Prioritize same-epoch history blocker before broader rewrite work.
## R02 — ТЕКУЩИЙ ПЛАН / CURRENT PLAN
Extend original source-issued Carrier deletion authority to preserve logical predecessor under explicit B1, including cold collapse. Reverse only touched identities, use source semantic and durable causal chain, independently compare ordered reads across storage modes. No extra WAL, no full evaluator fallback.
## R03 — ПРОГРЕСС / REAL PROGRESS
- `CarrierDeleteOrder1110` in kernel-semantics holds source identity, immediate predecessor and explicit flag; allocator-aware metadata vector behind shared Arc. New delete tag3 in revision change codec adds two bytes plus optional sixteen-byte handle; old tag2 still decodable but absence of proof cannot authorize sparse historical restoration. No backward compatibility promised. Existing native descriptor publisher issues from pinned source B1 rank/select, binds exact durable record and updates candidate history. No client-provided order. Native and archived incremental Physical replay verify predecessor against source. Full-image anchors are not a substitute for whole-chain recertification.
- `SourceHistoricalOrder1110` reconstructs sparse predecessor forest over the original Carrier overlay: restored handles are grouped by anchor, siblings ordered by forward deletion chronology, iterative traversal, exact coverage. Head order stays unchanged within epoch; appended births obey frontier. Scratch and retained metadata use separate allocator domains. History streams original HEAD logical order plus restored preimages. Typed HistoricalEntityId filter path ranks exact matching postings and restored coordinates; not separately exercised by I64 durable fixture. No new row owner. O(K log K) sparse order construction plus B1 lookup; scan uses O(N log K) binary lookups, not a proof of sublinear full result or latency. K means touched suffix events, not arbitrary chain size omitted from accounting.
- Exact source finite preview was initially bound to raw intent before source enrichment, causing parking and two terminated intermediate tests. Corrected active finite path to compute graph preview from enriched prepared durable descriptor; strict record identity equality preserved. Retry uses same source/target/raw mutations and any explicitly provided proof; accepted COMMIT remains sole charge. Mixed source-issued retry comparison updated too; full mixed positive-credit scope remains open.
- Random independent vector oracle: 512 initial permutations × 7 historical endpoints = 3584, 1976 cold-collapsed explicit markers, all PASS. Actual durable nine cases = Union/TopK/Join × directory/plain single file/AES single file. Four deletion/update/create batches per case, historical Scan and I64 filter, repeated txid, checkpoint/compaction and cold reopen after each batch, final removal of originally unordered handles. Independent audit run PASS. `cont1109` chained migration and other regressions are recorded below, not new gates.
- Final strengthened fixture verifies wrong but well-formed predecessor and omitted explicit proof rejected against actual B1 (9 cases).
- Public online migration campaign 9/9 includes expanded Database::at same-epoch Union history after concurrent cutover, deletion, compaction and reopen, three profiles × 1/4/16 writers. The test harness captured successful fixture stdout; the parent test result certifies assertions.
## R04 — TESTS / HOSTILE VERIFICATION / PERF
| Campaign | Exit | Result |
|---|---:|---|
| c1110check | 101 | no complete test summary |
| c1110check2 | 101 | no complete test summary |
| query1110 | 101 | no complete test summary |
| query1110b | 0 | 1/0/0 PASS/FAIL/ignored |
| queryall1110 | 0 | 373/0/21 PASS/FAIL/ignored |
| codec1110 | 0 | 1/0/0 PASS/FAIL/ignored |
| durcarrier1110 | 0 | 22/0/0 PASS/FAIL/ignored |
| durcp1110 | 0 | 1/0/0 PASS/FAIL/ignored |
| plan1110 | 101 | no complete test summary |
| plan1110b | 101 | no complete test summary |
| plan1110c | 0 | 1/0/0 PASS/FAIL/ignored |
| profile1110 | 0 | 1/0/0 PASS/FAIL/ignored |
| alltargets1110 | 0 | no complete test summary |
| public1110 | 0 | 9/0/0 PASS/FAIL/ignored |
| finite1110 | 0 | 7/0/0 PASS/FAIL/ignored |
| reference1110 | 0 | 8/0/0 PASS/FAIL/ignored |
| gamma1110 | 0 | 86/0/9 PASS/FAIL/ignored |
| plan1110final | 0 | 1/0/0 PASS/FAIL/ignored |
| reg1110-cont1109 | 0 | 1/0/0 PASS/FAIL/ignored |
| reg1110-cont1108 | 0 | 4/0/0 PASS/FAIL/ignored |
| reg1110-cont1107 | 0 | 6/0/0 PASS/FAIL/ignored |
| reg1110-inverse | 0 | 36/0/0 PASS/FAIL/ignored |
| reg1110-migration | 0 | 25/0/0 PASS/FAIL/ignored |
| reg1110-checkpoint_compaction | 0 | 7/0/0 PASS/FAIL/ignored |

Campaigns overlap; compile checks have no test summaries. Intermediate terminated candidates not final production failures. Selective crash matrices only, no whole-chain or universal physical deletion certification. Prior CONT723 Forget baseline not claimed repaired. Full workspace test suite not run. Actual commands, markers and timestamps: COMMANDS.json; repro: REPRO.md.
## R05 — Allocator-aware evidence
CONT1055_ALLOC_DOMAIN phase=cont1110_issue_delete_order domain=metadata elapsed_ns=13532 alloc=1 grow=0 shrink=0 free=0 requested=384 adopted=0 live_before=40 live_after=424 peak_absolute=262144 failures=0
CONT1055_ALLOC_DOMAIN phase=cont1110_sparse_restore_order domain=history elapsed_ns=28380 alloc=1 grow=0 shrink=0 free=0 requested=80 adopted=0 live_before=508 live_after=588 peak_absolute=588 failures=0
CONT1055_ALLOC_DOMAIN phase=cont1110_sparse_restore_order domain=history_scratch elapsed_ns=28380 alloc=4 grow=0 shrink=0 free=4 requested=328 adopted=0 live_before=264 live_after=264 peak_absolute=712 failures=0
	Elapsed (wall clock) time (h:mm:ss or m:ss): 0:18.20
	Maximum resident set size (kbytes): 61464
	Exit status: 0
Instrumented phases only, debug sample, nested phases and global Arc/BTreeMap/Vec allocations not fully counted. No release throughput or guaranteed pause claim.
## R06 — Performance
SQLite N4096 NOT RUN. Last complete CONT1102 16/31 median, 12/31 all paired. No substitute microbenchmark.

## R07 — OFFICIAL PASS653 MAP
| Gate | Before | After |
|---|---:|---:|
| Finite Ingress | 7/7 | 7/7 |
| Recovery | 2/2 | 2/2 |
| Native Serving | 3/3 | 3/3 |
| Native Inverse | 11/11 | 11/11 |
| Replication | 4/4 | 4/4 |
| Default Database | 1/1 | 1/1 |
| SQLite ≤1.5× | 0/1 | 0/1 |
PASS653 6/7 unchanged; B00–B12 0/13 B07 FAIL B10 OPEN. No gate or task denominator promotion.
## R08 — Diagnostics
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
[ ] Arbitrary Query rewrite (factorized global Count/Join, chained nonmonotone unary/RowLocal verified; general types, arbitrary huge intermediates, typed posting coverage remain)
[ ] Mixed/object/inverse/group commit under positive-credit lease
[ ] Complete crash recertification of new lease (selective parked matrix see CONT1108 actual report; whole-chain/uncertain source COMMIT remain)
[ ] Proven bounded writer pause
13/17 diagnostic; PASS653 6/7 unchanged.


## R09 — Evidence
Source paths and before/after hashes, reversible patch, compact actual commands, profile and next design. No raw cumulative logs or binaries.
## R10 — FILES / BUNDLE INTEGRITY
Modified 15 input entries excluding manifest; all other original source entries byte-identical; reversible patch PASS in both directions. External seal contains final SHA256 and CRC.
## R11 — CLOSED THIS PASS / OPEN IMMEDIATE / DEFERRED / SUPERSEDED / NEXT
Closed (diagnostic scope only): source-ordered sparse historical restoration for tested same-epoch native Query. Open: arbitrary typed rewrite, keyed Count/Join, complete archive/retention/replication and typed posting certification, actual residual dirty-page work, mixed/object/inverse/group admission, uncertain COMMIT/whole-chain, proven pause. Superseded: historical rejection solely for explicit B1 order in active same-epoch path. Deferred: unrelated consuming batch and performance campaigns. Next: NEXT_DESIGN.md.
## R12 — wall clock / SQLite
Sealed 2026-11-28T07:14:45.618936+00:00; started ~06:56 UTC. No new SQLite campaign.

N4096 NOT RUN both CONT1109 and CONT1110. Last complete CONT1102 16/31 median, 12/31 all paired; no promotion. Stable order from scenario_checklist1068.py.

| Операция, 4096 строк | CONT1109 | CONT1110 |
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
