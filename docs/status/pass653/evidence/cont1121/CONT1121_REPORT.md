# CONT1121 — extensional Factor Set producer cutover

## R01 — Input
CONT1120 SHA256 ed09fe6ab833067e38c5e74bdfd41d7245782f105cab95b5b763b4af9917940f, 4809 manifest entries, CRC and hashes checked. Supplied Rust 1.100.0 offline locked. Started approximately 2026-11-28T12:52Z; sealed 2026-11-28T13:10:17.386312+00:00.
## R02 — Plan
Separate Set extensional output from Bag FIFO/historical occurrence order; expand exact signed B1 derivative to canonical Factor Set, without eager output enumeration. Retain Bag guard. Verify durable rebase, checkpoint/recovery, profile, SQLite N4096.
## R03 — Implemented
- For a selected Factor owner, certify Set result, root scope exactly the unique observable boundary, primitive canonical sections, and matching ordered overlay. Ordered empty-boundary case deliberately excluded. Reuse actual producer on migration retry through signed B1 ingress, check each affected Count's representability before applying patch. No second eager output owner; initial producer seed remains necessary, one owner per selected observation plan (cross-materialization runtime sharing not established).
- Direct root projection when boundary equals root; no temporary regrouping BTreeMap. TopK overlay uses double-ended persistent iterator and stops at requested count including ties; no collection/reversal of all ordered buckets. Result materialization when explicitly requested still costs output size. Ordinary observation delivery is not converted to compressed run deltas.
- New CFSF1121 typed image (136 bytes) commits to deterministic canonical root coordinates, including groups outside TopK, query and physical checkpoint binding. Cold recovery independently rebuilds retained producer and rejects forged digest. This is compact evidence, not a constant-time checkpoint or recovery: hashing iterates groups, existing physical binding scans and recovery seeding remain. Existing global Count image preserved.
- Set extensional contract in docs/architecture/CFMD_DATAFLOW_MAP.md; canonical sections reject non-section primitive equivalences. Existing Bag/FIFO guard and causal witness preserved, no changes to Legacy/Obsolete.
## R04 — Verification
Final retest exit 0: four unit-test entry points, including twelve regular durable Factor Set configurations (three profiles x two phases x two sizes, exact TopK ties and old snapshot), one large 4096 Directory scenario, and 15/15 explicit SIGKILL cutover cases (five fault points x three profiles). Forged typed images with correct outer hash rejected in the regular and large tests (three variants per case). Earlier strengthened run failed because kill attempt was set to 3 rather than zero-based 2; fixture corrected and full filter rerun. No production code changes after the successful release benchmark. Kernel-query 381 PASS, 21 ignored; six prior targeted kernel-plan filters 22 PASS, including prior graph SIGKILL matrix; workspace all-targets check exit 0, public online migration 9/9 PASS. Initial parallel release was voluntarily interrupted under the 4GiB memory limit; serial rebuild passed. The complete workspace test suite was not run.


| Campaign | Exit | Pass/fail/ignored |
|---|---:|---|
| check1121-a | 0 |  |
| check1121-final | 0 |  |
| crash1121fixbuild | 0 |  |
| early1121-test | 0 | 2/0/0 |
| final1121-factor-set | 101 | 0/1/0, 3/1/0 |
| final1121-retest | 0 | 4/0/0 |
| package1121-result | None |  |
| plan1121build | 0 |  |
| plan1121finalbuild | 0 |  |
| public1121 | 0 | 9/0/0 |
| query1121 | 0 | 381/0/21 |
| reg1121-cont1112 | 0 | 2/0/0 |
| reg1121-cont1116 | 0 | 4/0/0 |
| reg1121-cont1117 | 0 | 3/0/0 |
| reg1121-cont1118 | 0 | 5/0/0 |
| reg1121-cont1119 | 0 | 6/0/0 |
| reg1121-cont1120 | 0 | 2/0/0 |
| release1121-interrupted | 143 |  |
| release1121 | 0 |  |
| sqlite-gamma | 0 |  |
| sqlite-scalar | 0 |  |
## R05 — Profiling
factor-set.report
total runtime: 23.62s.
calls to allocation functions: 6331321 (268003/s)
temporary memory allocations: 794817 (33644/s)
peak heap memory consumption: 37.46M
peak RSS (including heaptrack overhead): 141.61M
total memory leaked: 964B


final.report
total runtime: 17.08s.
calls to allocation functions: 3171215 (185668/s)
temporary memory allocations: 219103 (12828/s)
peak heap memory consumption: 10.27M
peak RSS (including heaptrack overhead): 108.53M
total memory leaked: 964B


scalar-public.report
total runtime: 1.24s.
calls to allocation functions: 1987968 (1600618/s)
temporary memory allocations: 48148 (38766/s)
peak heap memory consumption: 13.92M
peak RSS (including heaptrack overhead): 37.75M
total memory leaked: 548B


factor-set.strace
  0.70    0.002225          23        95           fsync
  0.04    0.000139           9        14           fdatasync

final.strace
  3.98    0.013233           6      2198           fdatasync
  0.36    0.001199          10       115           fsync

factor-set-print.exit: 0

factor-set-strace.exit: 0

factor-set.exit: 0

final-print.exit: 0

final-strace.exit: 0

final.exit: 0

scalar-public-print.exit: 0

scalar-public.exit: 0

Native allocator phase samples (not global heap):
CONT1055_ALLOC_DOMAIN phase=factor1120_signed_ingress domain=native elapsed_ns=1688108 alloc=1 grow=2 shrink=0 free=1 requested=1792 adopted=0 live_before=1672392 live_after=1672392 peak_absolute=1928864 failures=0
CONT1055_ALLOC_DOMAIN phase=factor1120_signed_ingress domain=native elapsed_ns=903368 alloc=1 grow=2 shrink=0 free=1 requested=1792 adopted=0 live_before=1672392 live_after=1672392 peak_absolute=1928864 failures=0
CONT1055_ALLOC_DOMAIN phase=factor1120_signed_ingress domain=native elapsed_ns=868806 alloc=1 grow=2 shrink=0 free=1 requested=1792 adopted=0 live_before=1672392 live_after=1672392 peak_absolute=1928864 failures=0
CONT1055_ALLOC_DOMAIN phase=factor1120_signed_ingress domain=native elapsed_ns=1226524 alloc=1 grow=2 shrink=0 free=1 requested=1792 adopted=0 live_before=1672392 live_after=1672392 peak_absolute=1928864 failures=0
CONT1055_ALLOC_DOMAIN phase=factor1120_signed_ingress domain=native elapsed_ns=1220645 alloc=1 grow=2 shrink=0 free=1 requested=1792 adopted=0 live_before=1672392 live_after=1672392 peak_absolute=1928864 failures=0
CONT1055_ALLOC_DOMAIN phase=factor1120_signed_ingress domain=native elapsed_ns=860745 alloc=1 grow=2 shrink=0 free=1 requested=1792 adopted=0 live_before=1672392 live_after=1672392 peak_absolute=1928864 failures=0
CONT1055_ALLOC_DOMAIN phase=factor1120_signed_ingress domain=native elapsed_ns=856528 alloc=1 grow=2 shrink=0 free=1 requested=1792 adopted=0 live_before=1672392 live_after=1672392 peak_absolute=1928864 failures=0
CONT1055_ALLOC_DOMAIN phase=factor1120_signed_ingress domain=native elapsed_ns=962117 alloc=1 grow=2 shrink=0 free=1 requested=1792 adopted=0 live_before=1672392 live_after=1672392 peak_absolute=1928864 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1119_observation_derivative domain=native elapsed_ns=2083 alloc=0 grow=0 shrink=0 free=0 requested=0 adopted=0 live_before=1684408 live_after=1684408 peak_absolute=1928864 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1119_observation_derivative domain=native elapsed_ns=551 alloc=0 grow=0 shrink=0 free=0 requested=0 adopted=0 live_before=1684408 live_after=1684408 peak_absolute=1928864 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1119_observation_derivative domain=native elapsed_ns=319490 alloc=2 grow=0 shrink=0 free=2 requested=96 adopted=0 live_before=1684408 live_after=1684408 peak_absolute=1928864 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1119_observation_derivative domain=native elapsed_ns=64146 alloc=1 grow=0 shrink=0 free=1 requested=48 adopted=0 live_before=1684408 live_after=1684408 peak_absolute=1928864 failures=0
CONT1055_ALLOC_DOMAIN phase=factor1120_signed_ingress domain=native elapsed_ns=1273325 alloc=3 grow=3 shrink=0 free=3 requested=3936 adopted=0 live_before=1684408 live_after=1684408 peak_absolute=1928864 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1119_observation_derivative domain=native elapsed_ns=1314096 alloc=3 grow=3 shrink=0 free=3 requested=3936 adopted=0 live_before=1684408 live_after=1684408 peak_absolute=1928864 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1119_observation_derivative domain=native elapsed_ns=69345 alloc=2 grow=0 shrink=0 free=2 requested=96 adopted=0 live_before=1684408 live_after=1684408 peak_absolute=1928864 failures=0
CONT1055_ALLOC_DOMAIN phase=factor1120_signed_ingress domain=native elapsed_ns=984250 alloc=2 grow=3 shrink=0 free=2 requested=3888 adopted=0 live_before=1684408 live_after=1684408 peak_absolute=1928864 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1119_observation_derivative domain=native elapsed_ns=1024490 alloc=2 grow=3 shrink=0 free=2 requested=3888 adopted=0 live_before=1684408 live_after=1684408 peak_absolute=1928864 failures=0
CONT1055_ALLOC_DOMAIN phase=factor1120_signed_ingress domain=native elapsed_ns=976589 alloc=2 grow=3 shrink=0 free=2 requested=3888 adopted=0 live_before=1684408 live_after=1684408 peak_absolute=1928864 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1119_observation_derivative domain=native elapsed_ns=1004070 alloc=2 grow=3 shrink=0 free=2 requested=3888 adopted=0 live_before=1684408 live_after=1684408 peak_absolute=1928864 failures=0
CONT1055_ALLOC_DOMAIN phase=factor1120_signed_ingress domain=native elapsed_ns=1239754 alloc=2 grow=3 shrink=0 free=2 requested=3888 adopted=0 live_before=1684408 live_after=1684408 peak_absolute=1928864 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1119_observation_derivative domain=native elapsed_ns=1268588 alloc=2 grow=3 shrink=0 free=2 requested=3888 adopted=0 live_before=1684408 live_after=1684408 peak_absolute=1928864 failures=0
CONT1055_ALLOC_DOMAIN phase=factor1120_signed_ingress domain=native elapsed_ns=934295 alloc=1 grow=2 shrink=0 free=1 requested=1792 adopted=0 live_before=1688816 live_after=1688816 peak_absolute=1928864 failures=0
CONT1055_ALLOC_DOMAIN phase=factor1120_signed_ingress domain=native elapsed_ns=664239 alloc=1 grow=2 shrink=0 free=1 requested=1792 adopted=0 live_before=1688816 live_after=1688816 peak_absolute=1928864 failures=0
CONT1055_ALLOC_DOMAIN phase=factor1120_signed_ingress domain=native elapsed_ns=608896 alloc=1 grow=2 shrink=0 free=1 requested=1792 adopted=0 live_before=1688816 live_after=1688816 peak_absolute=1928864 failures=0
CONT1055_ALLOC_DOMAIN phase=factor1120_signed_ingress domain=native elapsed_ns=900544 alloc=1 grow=2 shrink=0 free=1 requested=1792 adopted=0 live_before=1688816 live_after=1688816 peak_absolute=1928864 failures=0
CONT1055_ALLOC_DOMAIN phase=factor1120_signed_ingress domain=native elapsed_ns=703558 alloc=1 grow=2 shrink=0 free=1 requested=1792 adopted=0 live_before=1688816 live_after=1688816 peak_absolute=1928864 failures=0
CONT1055_ALLOC_DOMAIN phase=factor1120_signed_ingress domain=native elapsed_ns=614564 alloc=1 grow=2 shrink=0 free=1 requested=1792 adopted=0 live_before=1688816 live_after=1688816 peak_absolute=1928864 failures=0
CONT1055_ALLOC_DOMAIN phase=factor1120_signed_ingress domain=native elapsed_ns=637149 alloc=1 grow=2 shrink=0 free=1 requested=1792 adopted=0 live_before=1688816 live_after=1688816 peak_absolute=1928864 failures=0
CONT1055_ALLOC_DOMAIN phase=factor1120_signed_ingress domain=native elapsed_ns=791600 alloc=1 grow=2 shrink=0 free=1 requested=1792 adopted=0 live_before=1688816 live_after=1688816 peak_absolute=1928864 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1119_observation_derivative domain=native elapsed_ns=2333 alloc=0 grow=0 shrink=0 free=0 requested=0 adopted=0 live_before=1685776 live_after=1685776 peak_absolute=1928864 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1119_observation_derivative domain=native elapsed_ns=511 alloc=0 grow=0 shrink=0 free=0 requested=0 adopted=0 live_before=1685776 live_after=1685776 peak_absolute=1928864 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1119_observation_derivative domain=native elapsed_ns=178559 alloc=2 grow=0 shrink=0 free=2 requested=96 adopted=0 live_before=1685776 live_after=1685776 peak_absolute=1928864 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1119_observation_derivative domain=native elapsed_ns=78728 alloc=1 grow=0 shrink=0 free=1 requested=48 adopted=0 live_before=1685776 live_after=1685776 peak_absolute=1928864 failures=0
CONT1055_ALLOC_DOMAIN phase=factor1120_signed_ingress domain=native elapsed_ns=949518 alloc=3 grow=3 shrink=0 free=3 requested=3936 adopted=0 live_before=1685776 live_after=1685776 peak_absolute=1928864 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1119_observation_derivative domain=native elapsed_ns=977280 alloc=3 grow=3 shrink=0 free=3 requested=3936 adopted=0 live_before=1685776 live_after=1685776 peak_absolute=1928864 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1119_observation_derivative domain=native elapsed_ns=63435 alloc=2 grow=0 shrink=0 free=2 requested=96 adopted=0 live_before=1685776 live_after=1685776 peak_absolute=1928864 failures=0
CONT1055_ALLOC_DOMAIN phase=factor1120_signed_ingress domain=native elapsed_ns=1210670 alloc=2 grow=3 shrink=0 free=2 requested=3888 adopted=0 live_before=1685776 live_after=1685776 peak_absolute=1928864 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1119_observation_derivative domain=native elapsed_ns=1255608 alloc=2 grow=3 shrink=0 free=2 requested=3888 adopted=0 live_before=1685776 live_after=1685776 peak_absolute=1928864 failures=0
CONT1055_ALLOC_DOMAIN phase=factor1120_signed_ingress domain=native elapsed_ns=1120445 alloc=2 grow=3 shrink=0 free=2 requested=3888 adopted=0 live_before=1685776 live_after=1685776 peak_absolute=1928864 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1119_observation_derivative domain=native elapsed_ns=1156780 alloc=2 grow=3 shrink=0 free=2 requested=3888 adopted=0 live_before=1685776 live_after=1685776 peak_absolute=1928864 failures=0
CONT1055_ALLOC_DOMAIN phase=factor1120_signed_ingress domain=native elapsed_ns=1146113 alloc=2 grow=3 shrink=0 free=2 requested=3888 adopted=0 live_before=1685776 live_after=1685776 peak_absolute=1928864 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1119_observation_derivative domain=native elapsed_ns=1191852 alloc=2 grow=3 shrink=0 free=2 requested=3888 adopted=0 live_before=1685776 live_after=1685776 peak_absolute=1928864 failures=0
CONT1055_ALLOC_DOMAIN phase=factor1120_signed_ingress domain=native elapsed_ns=1180075 alloc=1 grow=2 shrink=0 free=1 requested=1792 adopted=0 live_before=674472 live_after=674472 peak_absolute=1928864 failures=0
CONT1055_ALLOC_DOMAIN phase=factor1120_signed_ingress domain=native elapsed_ns=950219 alloc=1 grow=2 shrink=0 free=1 requested=1792 adopted=0 live_before=674472 live_after=674472 peak_absolute=1928864 failures=0
CONT1055_ALLOC_DOMAIN phase=factor1120_signed_ingress domain=native elapsed_ns=832521 alloc=1 grow=2 shrink=0 free=1 requested=1792 adopted=0 live_before=674472 live_after=674472 peak_absolute=1928864 failures=0
CONT1055_ALLOC_DOMAIN phase=factor1120_signed_ingress domain=native elapsed_ns=971451 alloc=1 grow=2 shrink=0 free=1 requested=1792 adopted=0 live_before=674472 live_after=674472 peak_absolute=1928864 failures=0
CONT1055_ALLOC_DOMAIN phase=factor1120_signed_ingress domain=native elapsed_ns=751419 alloc=1 grow=2 shrink=0 free=1 requested=1792 adopted=0 live_before=680096 live_after=680096 peak_absolute=1928864 failures=0
CONT1055_ALLOC_DOMAIN phase=factor1120_signed_ingress domain=native elapsed_ns=921586 alloc=1 grow=2 shrink=0 free=1 requested=1792 adopted=0 live_before=680096 live_after=680096 peak_absolute=1928864 failures=0
CONT1055_ALLOC_DOMAIN phase=factor1120_signed_ingress domain=native elapsed_ns=787264 alloc=1 grow=2 shrink=0 free=1 requested=1792 adopted=0 live_before=680096 live_after=680096 peak_absolute=1928864 failures=0
CONT1055_ALLOC_DOMAIN phase=factor1120_signed_ingress domain=native elapsed_ns=758079 alloc=1 grow=2 shrink=0 free=1 requested=1792 adopted=0 live_before=680096 live_after=680096 peak_absolute=1928864 failures=0
CONT1055_ALLOC_DOMAIN phase=factor1120_signed_ingress domain=native elapsed_ns=296937 alloc=1 grow=0 shrink=0 free=1 requested=256 adopted=0 live_before=1669952 live_after=1669952 peak_absolute=1928864 failures=0
CONT1055_ALLOC_DOMAIN phase=factor1120_signed_ingress domain=native elapsed_ns=264077 alloc=1 grow=0 shrink=0 free=1 requested=256 adopted=0 live_before=1669952 live_after=1669952 peak_absolute=1928864 failures=0
CONT1055_ALLOC_DOMAIN phase=factor1120_signed_ingress domain=native elapsed_ns=212088 alloc=1 grow=0 shrink=0 free=1 requested=256 adopted=0 live_before=1669952 live_after=1669952 peak_absolute=1928864 failures=0
CONT1055_ALLOC_DOMAIN phase=factor1120_signed_ingress domain=native elapsed_ns=400322 alloc=1 grow=0 shrink=0 free=1 requested=256 adopted=0 live_before=1669952 live_after=1669952 peak_absolute=1928864 failures=0
CONT1055_ALLOC_DOMAIN phase=factor1120_signed_ingress domain=native elapsed_ns=327573 alloc=1 grow=0 shrink=0 free=1 requested=256 adopted=0 live_before=1669952 live_after=1669952 peak_absolute=1928864 failures=0
CONT1055_ALLOC_DOMAIN phase=factor1120_signed_ingress domain=native elapsed_ns=227672 alloc=1 grow=0 shrink=0 free=1 requested=256 adopted=0 live_before=1669952 live_after=1669952 peak_absolute=1928864 failures=0
CONT1055_ALLOC_DOMAIN phase=factor1120_signed_ingress domain=native elapsed_ns=327272 alloc=1 grow=0 shrink=0 free=1 requested=256 adopted=0 live_before=1669952 live_after=1669952 peak_absolute=1928864 failures=0
CONT1055_ALLOC_DOMAIN phase=factor1120_signed_ingress domain=native elapsed_ns=383236 alloc=1 grow=0 shrink=0 free=1 requested=256 adopted=0 live_before=1669952 live_after=1669952 peak_absolute=1928864 failures=0

Scalar public inclusive allocation stacks:
{
  "total_stack_allocation_weight": 1987968,
  "inclusive_overlapping_stack_counts": {
    "stage_source_plan943": 1555136,
    "SourcePlan4799mutations": 591136,
    "SourcePlan47916causal_prefix489": 296888,
    "canonical_source_relation_intent1042": 277000,
    "ExactChange478": 276856,
    "open_single_file_rowless_inner1027": 174303,
    "replay_native_relation_wal_observed794": 153575,
    "bind_durable_relation_history1085": 128936
  },
  "interpretation": "Inclusive allocation stack weights; not exclusive costs or CPU timing."
}


Profiler package SHA256 74ce93964ce3830164f2fad0c3eb8e6d7b0703df753684922361ade209de4e4f

Binary hashes:
20e16dd0e810ad439ec88636095c2113d3bfb4e13aab6c9437e66be111a2c966  /tmp/kp1120-forged
8243c9d50a6b089e902e16e4b726c43033e11c6ce8cc8c41c3a4de4251186664  /tmp/kp1121-early
10f90b8929d386c31428bb8dc1cca36074abe851d95fd61dbb197d8fefbd9526  /tmp/kp1121-final

Profiles on early build, same production code; strengthened subsequent test-only fixture. No wall-time speedup claim; tests/release compilation overlapped profiling. Instrumented domains are distinct from global heap. Prior hot-group reference 3171215 calls, 219103 temporary allocations, 10.27 MB peak heap, fdatasync 2198/fsync 115.
## R06 — SQLite N4096
## Diagnostic checklist — N=4096

Median ratio ≤1.5: 15/31; all paired ratios ≤1.5: 12/31. Not official gate acceptance; incomplete B00 scope.

| Операция, 4096 строк | CONT1120 | CONT1121 |
|---|---:|---:|
| [x] Γ/Bag historical admission | 0,03× | 0,03× |
| [x] Γ/Bag historical right | 0,90× | 0,98× |
| [x] Γ/Bag historical left | 0,68× | 0,72× |
| [ ] Γ/Bag receipts | 2,86× | 2,26× |
| [x] Delta | 1,31× | 1,28× |
| [x] Γ/Bag final antijoin | 1,32× | 1,12× |
| [x] Γ/Bag seed | 1,07× | 1,00× |
| [x] Γ/Bag historical join | 1,22× | 1,22× |
| [x] Γ/Bag left scan | 1,17× | 1,33× |
| [x] Γ/Bag final join | 1,22× | 1,20× |
| [x] History | 1,03× | 1,04× |
| [x] Γ/Bag right scan | 1,37× | 1,13× |
| [x] Γ/Bag historical antijoin | 1,40× | 1,42× |
| [x] Γ/Bag join | 1,39× | 1,44× |
| [ ] Retry | 1,52× | 1,55× |
| [x] Γ/Bag antijoin | 1,40× | 1,41× |
| [ ] Delete | 2,69× | 2,53× |
| [ ] Γ/Bag mixed transaction | 1,84× | 1,51× |
| [ ] Insert | 2,39× | 2,34× |
| [ ] Update | 2,26× | 2,73× |
| [ ] Scalar mixed transaction | 2,91× | 2,63× |
| [ ] Redo | 2,66× | 2,28× |
| [ ] Inverse | 2,80× | 2,49× |
| [x] Ordered top with ties | 1,01× | 1,09× |
| [ ] Filter | 3,12× | 3,80× |
| [ ] Scalar seed | 6,07× | 5,58× |
| [ ] Point | 6,35× | 6,06× |
| [ ] Watch init | 7,19× | 7,85× |
| [ ] Γ/Bag reopen | 17,70× | 19,52× |
| [ ] Historical point | 17,67× | 16,13× |
| [ ] Scalar reopen | 34,87× | 33,08× |


Current benchmark: same C controls as CONT1120, release Rust examples, four paired AB/BA runs per family, 8 cycles/2 warmup, CPU0. Median of paired ratios, not ratio of medians. All 16 oracle runs succeeded. No test/compiler/profiler overlap during primary benchmark. CONT1120 archived results, not rerun now. Absolute CFMD reopen and historical point do not establish speedup: scalar reopen 32.96 -> 35.18 ms, historical point 220.78 -> 227.38 us. Receipts 62.66 -> 60.09 us and SQLite 21.91 -> 24.08 us; all four current ratios >1.5. Not official B07.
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
[ ] Arbitrary Query rewrite (global and keyed Factor Set Count/Distinct/TopK with exact section; Bag/Blocker/CarrierSelected causal chronology, broader compositions, object schema and huge intermediate classes remain)
[ ] Mixed/object/inverse/group commit under rolling positive-credit lease (source-issued mixed graph/fields extended in CONT1119; field-only/inverse/group ingress, object/capability/subtype lifecycle remain)
[ ] Complete crash recertification (prior selective mixed graph campaigns; uncertain COMMIT and complete cross-product remain)
[ ] Proven bounded writer pause (actual pointwise placement/page debt, post-staging wait, producer per-key/page work and graph source validation open)
## R09 — Evidence
Raw test and profiling logs, SQLite raw and summary in separate evidence ZIP; SHA256 20e2e3db37e9d14411637bbcc319deabab55c248c41146750da5427b224b1cd4. Compact SQLite data and reversible source patch included in source archive.
## R10 — Integrity
5 original paths modified; none removed. Legacy/Obsolete untouched. Verified forward/reverse patch.
## R11 — Next
See NEXT_DESIGN.md.
## R12 — Limits
Full workspace test suite not run. No general arbitrary Query proof, no universal writer-pause proof, no official SQLite gate promotion. F64Sum and broad compositions not independently verified by the new durable matrix; do not claim them closed.
