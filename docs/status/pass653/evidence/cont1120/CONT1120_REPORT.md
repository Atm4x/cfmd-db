# CONT1120 — signed Factor ingress and global AntiJoin Count

## R01 — Input
CONT1119 SHA256 f8e824a1210a440df0c29978bf4c576c274de217cc683ee1b8ca43fd2eb66216, 4799 manifest entries, CRC and hashes checked. Supplied Rust 1.100.0 offline locked. Start UTC 2026-11-28T12:30:19Z; sealed 2026-11-28T12:49:15.587829+00:00.
## R02 — Plan
Use same signed B1 stream for selected producer; avoid intermediate expansion and duplicate initialization. Preserve causal-order guard for multiple rows. Execute SQLite N4096 scalar and Gamma AB/BA paired diagnostics.
## R03 — Implemented
- Factor bridge shares canonical ingress planner between ordinary Carrier commit and signed target B1 rows. Allocator-aware scratch and phase counter; root effect and exact state patch without expanding consumer rows for global Count. Count range validated before commit. Exact retained query, context/revision, target Factor certificate and order guard. Non-global Factor remains restricted.
- Direct binary Gamma count law supports Join and AntiJoin. For anti, contribution is left mass only if right mass is zero; exact old/new key contribution, both aliases, no expansion.
- Selected single Factor and direct Blocker adopt forest's existing persistent state instead of seeding it twice. Direct multirow Blocker remains guarded, ordinary output delta semantics unchanged.
- Existing compact global Count causal checkpoint image accepts nested scan/JoinEq trees and direct AntiJoin. Independently restored native output remains authoritative. No durable format version change.
## R04 — Verification
Kernel-query 381 pass, 21 ignored; six targeted kernel-plan campaigns 22 tests PASS, overlapping with later reinforced 2-test rerun. New Factor/AntiJoin target cases 6/6 (three storage profiles, Building/Staged, two retries), plus N4096 Directory large case; all preserve producer static-owner identity and pass independent key-mass oracle, direct cold reopen, subsequent finite commit, checkpoint/compaction, second cold reopen. Initial target Factor count in large case: 4096 × 8192² = 274877906944 (not enumerated). Separate unit test 4096³ = 68719476736. Initial small test failed because before-image of key 8 in fixture was incorrectly key 7; corrected test only, final rerun PASS. Both forged Count certificate variants with valid encoded checksum rejected on independently recovered producer (12 checks). Earlier CONT1119 graph crash 66/66, field and graph 96/96; prior CONT1118 and CONT1117 scenarios revalidated. Full suite not run. Workspace all-targets PASS.
SQLite primary 31/31 valid, 15/31 median and 12/31 all paired ratios <=1.5. CONT1102 historical results not same-host rerun. Receipts absolute median CFMD 24.978 -> 62.664 us, SQLite 22.394 -> 21.913 us; suspected repeated canonical intent checking during ledger projection under durability lock, not profiled/confirmed. Reopen ratio improvement does not establish absolute speedup. Public source crate release benchmark binary hashes in raw evidence; no test/build/profiler overlap during primary benchmark. All four measured receipt ratios exceed 1.5.
Public online migration 9/9 PASS, including nine concurrent profile/writer combinations. Independent repeat Gamma N4096 8/8 oracle PASS, receipts median ratio 1.408, pair range 1.280–4.886, CFMD median 30.520 us, SQLite 19.465 us. Primary receipt regression not reproducible at same magnitude; keep original primary table and both raw results. No confirmed code regression.


| Campaign | Exit | Pass/fail/ignored |
|---|---:|---|
| check1120-final | 0 |  |
| final1120-cont1112 | 0 | 2/0/0 |
| final1120-cont1116 | 0 | 4/0/0 |
| final1120-cont1117 | 0 | 3/0/0 |
| final1120-cont1118 | 0 | 5/0/0 |
| final1120-cont1119 | 0 | 6/0/0 |
| final1120-cont1120 | 0 | 2/0/0 |
| forged1120build | 0 |  |
| forged1120test | 0 | 2/0/0 |
| plan1120build-final | 0 |  |
| plan1120build | 0 |  |
| prelim1120-factor | 101 | 0/1/0 |
| prelim1120-large | 0 | 1/0/0 |
| public1120 | 0 | 9/0/0 |
| query1120 | 0 | 381/0/21 |
| release1120-final | 0 |  |
| release1120 | 0 |  |
| sqlite-gamma-repeat | 0 |  |
| sqlite-gamma | 0 |  |
| sqlite-scalar | 0 |  |
## R05 — Profiling
baseline.report
total runtime: 17.10s.
calls to allocation functions: 3171215 (185472/s)
temporary memory allocations: 219103 (12814/s)
peak heap memory consumption: 10.27M
peak RSS (including heaptrack overhead): 105.44M
total memory leaked: 964B


factor.report
total runtime: 20.89s.
calls to allocation functions: 5378345 (257460/s)
temporary memory allocations: 463306 (22178/s)
peak heap memory consumption: 37.72M
peak RSS (including heaptrack overhead): 130.83M
total memory leaked: 964B


final.report
total runtime: 16.66s.
calls to allocation functions: 3171215 (190360/s)
temporary memory allocations: 219103 (13152/s)
peak heap memory consumption: 10.27M
peak RSS (including heaptrack overhead): 107.39M
total memory leaked: 964B


baseline.strace
  3.85    0.021820           9      2198           fdatasync
  0.55    0.003134          27       115           fsync

factor.strace
  0.11    0.000429           4        86           fsync
  0.05    0.000206          14        14           fdatasync

final.strace
  4.05    0.017595           8      2198           fdatasync
  0.36    0.001561          13       115           fsync

baseline-print.exit: 0

baseline-strace.exit: 0

baseline.exit: 0

factor-print.exit: 0

factor-strace.exit: 0

factor.exit: 0

final-print.exit: 0

final-strace.exit: 0

final.exit: 0

Native allocator phase samples (not global heap):
CONT1055_ALLOC_DOMAIN phase=factor1120_signed_ingress domain=native elapsed_ns=1050840 alloc=1 grow=2 shrink=0 free=1 requested=1792 adopted=0 live_before=1672392 live_after=1672392 peak_absolute=1928864 failures=0
CONT1055_ALLOC_DOMAIN phase=factor1120_signed_ingress domain=native elapsed_ns=673222 alloc=1 grow=2 shrink=0 free=1 requested=1792 adopted=0 live_before=1672392 live_after=1672392 peak_absolute=1928864 failures=0
CONT1055_ALLOC_DOMAIN phase=factor1120_signed_ingress domain=native elapsed_ns=928296 alloc=3 grow=3 shrink=0 free=3 requested=3936 adopted=0 live_before=1684408 live_after=1684408 peak_absolute=1928864 failures=0
CONT1055_ALLOC_DOMAIN phase=factor1120_signed_ingress domain=native elapsed_ns=694184 alloc=1 grow=2 shrink=0 free=1 requested=1792 adopted=0 live_before=1688816 live_after=1688816 peak_absolute=1928864 failures=0
CONT1055_ALLOC_DOMAIN phase=factor1120_signed_ingress domain=native elapsed_ns=678701 alloc=1 grow=2 shrink=0 free=1 requested=1792 adopted=0 live_before=1688816 live_after=1688816 peak_absolute=1928864 failures=0
CONT1055_ALLOC_DOMAIN phase=factor1120_signed_ingress domain=native elapsed_ns=1038291 alloc=3 grow=3 shrink=0 free=3 requested=3936 adopted=0 live_before=1685776 live_after=1685776 peak_absolute=1928864 failures=0
CONT1055_ALLOC_DOMAIN phase=factor1120_signed_ingress domain=native elapsed_ns=996148 alloc=1 grow=2 shrink=0 free=1 requested=1792 adopted=0 live_before=674472 live_after=674472 peak_absolute=1928864 failures=0
CONT1055_ALLOC_DOMAIN phase=factor1120_signed_ingress domain=native elapsed_ns=894074 alloc=1 grow=2 shrink=0 free=1 requested=1792 adopted=0 live_before=680096 live_after=680096 peak_absolute=1928864 failures=0
CONT1055_ALLOC_DOMAIN phase=factor1120_signed_ingress domain=native elapsed_ns=308905 alloc=1 grow=0 shrink=0 free=1 requested=256 adopted=0 live_before=1669952 live_after=1669952 peak_absolute=1928864 failures=0
CONT1055_ALLOC_DOMAIN phase=factor1120_signed_ingress domain=native elapsed_ns=336456 alloc=1 grow=0 shrink=0 free=1 requested=256 adopted=0 live_before=1669952 live_after=1669952 peak_absolute=1928864 failures=0

Profiler package SHA256 74ce93964ce3830164f2fad0c3eb8e6d7b0703df753684922361ade209de4e4f

Binary hashes:
89bc4c80cb6ca4b937fefd2052b98f8f0aed878b4637cb93fe0552753387cf97  /tmp/kp1119-f
d10c822edfba1d6f101de62620fd6a822311e5bff684b7735d43690da06eee23  /tmp/kp1120-final
20e16dd0e810ad439ec88636095c2113d3bfb4e13aab6c9437e66be111a2c966  /tmp/kp1120-forged

No wall-time improvement claimed. Instrumented domains are distinct from global heap. Prior hot-group reference 3171215 allocation calls, 219103 temporary allocations, 10.27 MB peak heap, fdatasync 2198/fsync 115.
## R06 — SQLite N4096
## Diagnostic checklist — N=4096

Median ratio ≤1.5: 15/31; all paired ratios ≤1.5: 12/31. Not official gate acceptance; incomplete B00 scope.

| Операция, 4096 строк | CONT1102 | CONT1120 |
|---|---:|---:|
| [x] Γ/Bag historical admission | 0,04× | 0,03× |
| [x] Γ/Bag historical right | 0,77× | 0,90× |
| [x] Γ/Bag historical left | 0,75× | 0,68× |
| [ ] Γ/Bag receipts | 1,25× | 2,86× |
| [x] Delta | 1,27× | 1,31× |
| [x] Γ/Bag final antijoin | 1,28× | 1,32× |
| [x] Γ/Bag seed | 1,11× | 1,07× |
| [x] Γ/Bag historical join | 1,24× | 1,22× |
| [x] Γ/Bag left scan | 1,26× | 1,17× |
| [x] Γ/Bag final join | 1,24× | 1,22× |
| [x] History | 0,88× | 1,03× |
| [x] Γ/Bag right scan | 1,10× | 1,37× |
| [x] Γ/Bag historical antijoin | 1,30× | 1,40× |
| [x] Γ/Bag join | 1,42× | 1,39× |
| [ ] Retry | 1,65× | 1,52× |
| [x] Γ/Bag antijoin | 1,36× | 1,40× |
| [ ] Delete | 2,69× | 2,69× |
| [ ] Γ/Bag mixed transaction | 1,88× | 1,84× |
| [ ] Insert | 2,27× | 2,39× |
| [ ] Update | 2,57× | 2,26× |
| [ ] Scalar mixed transaction | 2,66× | 2,91× |
| [ ] Redo | 2,98× | 2,66× |
| [ ] Inverse | 2,88× | 2,80× |
| [x] Ordered top with ties | 1,06× | 1,01× |
| [ ] Filter | 3,36× | 3,12× |
| [ ] Scalar seed | 5,99× | 6,07× |
| [ ] Point | 5,63× | 6,35× |
| [ ] Watch init | 10,26× | 7,19× |
| [ ] Γ/Bag reopen | 21,03× | 17,70× |
| [ ] Historical point | 16,24× | 17,67× |
| [ ] Scalar reopen | 38,25× | 34,87× |


Current benchmark: unchanged C controls, release Rust examples, 4 paired AB/BA runs per family, 8 cycles/2 warmup, CPU0. Ratio is median of paired CFMD/SQLite ratios, not ratio of medians. Previous CONT1102 from archived evidence, not rerun on current host. Not official B07, no substitution of prior timing.
## R07 — Official PASS653
Finite ingress 7/7; Recovery 2/2; Native serving 3/3; Native inverse 11/11; Replication 4/4; Default Database 1/1; SQLite 0/1. 6/7 unchanged; B00–B12 unchanged.
## R08 — Diagnostic scenarios 13/17
[x] Old immutable snapshot reads
[x] Concurrent source writes during target preparation
[x] Exact RowLocal causal catch-up
[x] Atomic Physical/B1 publication
[x] Positive-credit admission
[x] Exhausted credit parks FIFO writer without losing ticket
[x] 1/4/16 writers
[x] Concurrent migrations (prior verified scope)
[x] Idempotent txid
[x] Stable-handle lineage / ABA
[x] Cold reopen three storage profiles
[x] Relation-only incremental model rules
[x] Incremental Γ I64 AntiJoin/Count and independent Query coexistence
[ ] Arbitrary Query rewrite (global Factor and binary AntiJoin Count derivative; multirow Factor/Blocker/CarrierSelected causal chronology, object schema, broader aggregates and huge intermediate classes remain)
[ ] Mixed/object/inverse/group commit under rolling positive-credit lease (source-issued mixed graph/fields extended in CONT1119; field-only/inverse/group ingress, object/capability/subtype lifecycle remain)
[ ] Complete crash recertification (prior selective mixed graph campaigns; uncertain COMMIT and complete cross-product remain)
[ ] Proven bounded writer pause (actual pointwise placement/page debt, post-staging wait, producer per-key/page work and graph source validation open)
## R09 — Evidence
Raw test and profiling logs, SQLite raw and summary in separate evidence ZIP; SHA256 36c7b68d7805e594d9048f9c440a0edfe7805e9b6d9c974551aac38eb557dd66. Compact SQLite data and reversible source patch included in source archive.
## R10 — Integrity
6 original paths modified; none removed. Legacy/Obsolete untouched. Verified forward/reverse patch.
## R11 — Next
See NEXT_DESIGN.md.
## R12 — Limits
Full workspace test suite not run. No general arbitrary Query proof, no universal writer-pause proof, no official SQLite gate promotion.
