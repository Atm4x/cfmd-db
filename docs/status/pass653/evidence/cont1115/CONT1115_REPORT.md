# CONT1115 — bootstrap lease revocation / arbitrary Query progress

## R01 — FOLLOW PLANS
CONT1114 input SHA256 f45ab387b5b80f5487cb39773c46c69f1a6a47edd5fa6c6eac89c758e77aa29e, 4759 manifest entries, CRC and source hashes verified. Rust 1.100.0 offline locked. Profiler package reused from Library.
## R02 — PLAN
Eliminate early blocking via same admission owner, preserve post-staging FIFO behavior, check actual reserved/partial extents and SIGKILL; extend source-derived type coverage where independently verified; run profiler A/B and regressions.
## R03 — IMPLEMENTED
- Building/Staged/Closed lease state. Exhaustion and unsupported ingress revoke Building lease before publication; source writer retains existing FIFO ticket, continues original durable PREPARE/COMMIT, no duplicate publisher. Retirement moves private graph/debt to owner control and drops outside lane mutex. Unique Arc identity gates all holder acquisitions, old owner cannot acquire/retire replacement. First staged transition occurs under active holder after last native chunk is synced. Revocation consumes one existing max_attempts slot, restarts from fresh HEAD while budget remains, otherwise surfaces as retryable schema-aware transition unavailability; duplicate winning txid/conflict checked. Initial online start uses supported admission, checks active owner and returns stale rather than evicting it. Public concurrent test verifies exact pre-cutover receipts and explicit same-txid restart if finite budget exhausted; retains an actual concurrent-success assertion. No durable format change, no fallback.
- Physically oversized 9,524,874-byte chunk: writer completes with owner suspended before staging in all three profiles, parked_ns=0 (prior 536/721/4845ms). Full source COMMIT 194.147/117.817/106.617ms in first build, not a comparable isolated latency benchmark. Old staged physical parking checks retained and moved to actual synced prefix.
- Actual before_build / extent_reserved / extent_partial: 9/9 with source COMMIT while owner suspended, cold exact reopen and same migration txid restart, compaction; reserved/partial SIGKILL after source COMMIT: 6/6. ABA replacement unit passes. These exercise real storage, not only simulated lane. Test hooks around actual extent boundary and post-stage callback for prior parked fixtures. Crash workers are not counted as standalone scenario when run without env.
- Closed guarded finite recursive Mu/Var types now admitted via existing schema validation, semantic equivalence and canonical codec. Durable recursive list Distinct over Union finite update/exact insert, duplicate txid, exact history and cold compaction verified 3/3. Live refs excluded, variable-width specialized unary/RowLocal, materializations and mixed/object/inverse/group publication remain partial. No universal progress under adversarial writers, no full native/fence budget or fsync wall bound.
## R04 — TESTS / HOSTILE VERIFICATION
| Campaign | Exit | Result |
|---|---:|---|
| alltargets1115 | 0 | no complete test summary |
| b1115-cont1098 | 0 | 2/0/0 PASS/FAIL/ignored |
| b1115-cont1099_rule_lease_crash | 0 | 2/0/0 PASS/FAIL/ignored |
| b1115-cont1100_gamma_lease_staging_wal_crash | 101 | 0/1/0 PASS/FAIL/ignored |
| b1115-cont1107 | 0 | 6/0/0 PASS/FAIL/ignored |
| b1115-cont1108 | 0 | 4/0/0 PASS/FAIL/ignored |
| b1115-cont1111 | 0 | 3/0/0 PASS/FAIL/ignored |
| b1115-cont1112 | 0 | 2/0/0 PASS/FAIL/ignored |
| b1115-cont1113 | 0 | 2/0/0 PASS/FAIL/ignored |
| b1115-cont1115_bootstrap_revocation_at_actual_boundaries | 0 | 1/0/0 PASS/FAIL/ignored |
| b1115-cont1115_revoked_extent_source_commit_sigkill | 0 | 1/0/0 PASS/FAIL/ignored |
| b1115-cont1115_revoked_lease_cannot_capture_replacement | 0 | 1/0/0 PASS/FAIL/ignored |
| build1115 | 0 | no complete test summary |
| build1115b | 0 | no complete test summary |
| build1115c | 0 | no complete test summary |
| build1115d-pre | 0 | no complete test summary |
| build1115d | 0 | no complete test summary |
| c1115-checkpoint_compaction | 0 | 7/0/0 PASS/FAIL/ignored |
| c1115-cont1109 | 0 | 1/0/0 PASS/FAIL/ignored |
| c1115-cont1110 | 0 | 1/0/0 PASS/FAIL/ignored |
| c1115-cont1111 | 0 | 3/0/0 PASS/FAIL/ignored |
| c1115-cont1112 | 0 | 2/0/0 PASS/FAIL/ignored |
| c1115-cont1114_physical_only_budget_parks | 0 | 1/0/0 PASS/FAIL/ignored |
| c1115-cont1115 | 0 | 6/0/0 PASS/FAIL/ignored |
| c1115-inverse | 0 | 36/0/0 PASS/FAIL/ignored |
| c1115-migration | 0 | 25/0/0 PASS/FAIL/ignored |
| c1115-recursive | 0 | 1/0/0 PASS/FAIL/ignored |
| c1115-retention | 0 | 15/0/2 PASS/FAIL/ignored |
| check1115 | 0 | no complete test summary |
| d1115-alltargets | 0 | no complete test summary |
| d1115-cont1098 | 0 | 2/0/0 PASS/FAIL/ignored |
| d1115-cont1112 | 0 | 2/0/0 PASS/FAIL/ignored |
| d1115-cont1115_guarded_recursive_query_lease | 0 | 1/0/0 PASS/FAIL/ignored |
| d1115-cont1115_revoked_lease_cannot_capture_replacement | 0 | 1/0/0 PASS/FAIL/ignored |
| d1115-gamma-final | 143 | no complete test summary |
| d1115-public | 0 | 9/0/0 PASS/FAIL/ignored |
| first1115-cont1098_lease_handoff | 0 | 1/0/0 PASS/FAIL/ignored |
| first1115-cont1098_positive_credit_oversize | 0 | 1/0/0 PASS/FAIL/ignored |
| first1115-cont1114_physical_only_budget_parks | 0 | 1/0/0 PASS/FAIL/ignored |
| first1115-cont1115_bootstrap_physical_budget_revokes | 0 | 1/0/0 PASS/FAIL/ignored |
| final-typed.callgrind | 0 | 1/0/0 PASS/FAIL/ignored |
| final.flame | 0 | no complete test summary |
| final.heap | 0 | 1/0/0 PASS/FAIL/ignored |
| final.strace | 0 | 1/0/0 PASS/FAIL/ignored |
| public1115 | 101 | 8/1/0 PASS/FAIL/ignored |
| reg1115-checkpoint_compaction | 0 | 7/0/0 PASS/FAIL/ignored |
| reg1115-cont1109 | 0 | 1/0/0 PASS/FAIL/ignored |
| reg1115-cont1110 | 0 | 1/0/0 PASS/FAIL/ignored |
| reg1115-inverse | 0 | 36/0/0 PASS/FAIL/ignored |
| reg1115-kernel-query | 0 | 376/0/21 PASS/FAIL/ignored |
| reg1115-migration | 0 | 25/0/0 PASS/FAIL/ignored |
| reg1115-retention | 0 | 15/0/2 PASS/FAIL/ignored |
| reg1115-rowlocal | 0 | 15/0/0 PASS/FAIL/ignored |

Campaigns overlap. First/b/c binaries distinguished by build logs. Full workspace test suite not run. Missing exits are not PASS. New bootstrap tests verified prior to optional type expansion, which does not alter phase protocol. Intermediate errors recorded in COMMANDS.json. Original public campaign failed 8/9 on retryable bootstrap revocation; final public campaign (if completed) uses finite restart and still verifies every receipt. Original Gamma fixture killed attempt zero before the expected source commit; updated fixture targets residual phase for parked cases with sufficient right rows to form multi-chunk extent. Final d Gamma matrix intentionally stopped at iteration close after recorded passing scenario markers; termination is not a full test PASS, uncompleted cases remain open. Re-run the full matrix next iteration. See exact final campaign status, do not treat an unrun case as PASS. d=public retry/competing start adjustment plus updated Gamma test fixture.
## R05 — Allocator-aware external profiling
CONT1114 Heaptrack:
total runtime: 44.60s.
calls to allocation functions: 3183749 (71379/s)
temporary memory allocations: 217078 (4866/s)
peak heap memory consumption: 10.27M
peak RSS (including heaptrack overhead): 99.66M
total memory leaked: 964B

CONT1115 Heaptrack:
total runtime: 28.59s.
calls to allocation functions: 3183752 (111366/s)
temporary memory allocations: 217078 (7593/s)
peak heap memory consumption: 10.27M
peak RSS (including heaptrack overhead): 99.46M
total memory leaked: 964B

CONT1114 Strace:
  7.96    0.093021          42      2198           fdatasync
  1.02    0.011868         103       115           fsync
100.00    1.168343          52     22047        32 total

CONT1115 Strace:
  8.47    0.114643          52      2198           fdatasync
  0.60    0.008152          70       115           fsync
100.00    1.353465          61     22106        32 total

CONT1114 Callgrind:
==35516== Collected : 5440243883
==35516== I   refs:      5,440,243,883

CONT1115 Callgrind:
==40767== Collected : 5439719391
==40767== I   refs:      5,439,719,391
Only comparable workloads, debug; concurrent system load; no CPU latency or release throughput claim. CONT1115 profiling binary c precedes the last public retry-budget/competing-start adjustment; no final-d profiler claim. BaseWitness type clone stacks 153690 allocations on both binaries, support witness clone 62868 (stack categories may overlap).

Profiler raw evidence: CONT1115_EXTERNAL_PROFILER_EVIDENCE_2026-11-28.zip, 7,929,230 bytes, SHA256 519b1db5222365f9a9e09cf7643efacd6a55892183993e5d2d28136598c9693a, CRC and byte equality verified.
## R06 — Performance
SQLite N4096 NOT RUN; last CONT1102 16/31 median, 12/31 all pairs. No release speedup claim.
## R07 — OFFICIAL PASS653 MAP
Finite ingress 7/7; Recovery 2/2; Native serving 3/3; Native inverse 11/11; Replication 4/4; Default Database 1/1; SQLite 0/1. 6/7 unchanged. B00–B12 0/13 B07 FAIL B10 OPEN.
## R08 — Diagnostic scenarios
[x] Old immutable snapshot reads
[x] Concurrent source writes during target preparation
[x] Exact RowLocal causal catch-up (including chained nonmonotone scope, three profiles)
[x] Atomic Physical/B1 publication
[x] Positive-credit admission (scalar nonlinear incl fixed-width + Text Query, grouped Count/Join; no materializations)
[x] Exhausted credit parks FIFO writer without losing ticket (ordinary and exact coordinate fanout + Text byte fanout, nonlinear native chunk span)
[x] 1/4/16 writers (prior nonlinear + public integration)
[x] Concurrent migrations (prior verified scope; nonlinear-specific full race still open)
[x] Idempotent txid
[x] Stable-handle lineage / ABA
[x] Cold reopen three storage profiles
[x] Relation-only incremental model rules
[x] Incremental Γ I64 AntiJoin/Count
[ ] Arbitrary Query rewrite (factorized global/keyed Count/Join, Bag Project absorption, restricted source-derived variable-value graph lease (Text, HistoricalEntityId, nested Seq verified), chained nonmonotone unary/RowLocal; guarded finite recursive list values verified on Distinct/Union; live refs, broader compound/recursive shapes and other huge intermediate classes remain; typed scalar historical postings checked on nested Seq Union)
[ ] Mixed/object/inverse/group commit under rolling positive-credit lease
[ ] Complete crash recertification of new lease (selective parked matrix see CONT1108 actual report; rolling-refund crash matrix 18/18 (new); whole-chain/uncertain source COMMIT remain)
[ ] Proven bounded writer pause (exact staged-prefix debt, net placement windows and measured closure/holder times, native residual pack/encoder ceilings plus pre-PREPARE unique nonlinear target page span; bootstrap budget exhaustion revokes owner instead of parking; actual post-staging pause remains unbounded)
13/17 diagnostic; PASS653 6/7 unchanged.
## R09 — Evidence
COMMANDS.json, PROFILE.txt, REPRO.md, NEXT_DESIGN.md, source hashes and reversible patch. Raw profile separate.
## R10 — Integrity
7 modified original files excluding manifest, no removals, reversible patch verified.
## R11 — Next
See NEXT_DESIGN.md.
## R12 — Wall clock / SQLite
Sealed 2026-11-28T09:34:06.892116+00:00; began approximately 09:11 UTC.

N4096 NOT RUN both CONT1114 and CONT1115. Last complete CONT1102 16/31 median, 12/31 all paired; no promotion. Stable order from scenario_checklist1068.py.

| Операция, 4096 строк | CONT1114 | CONT1115 |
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

