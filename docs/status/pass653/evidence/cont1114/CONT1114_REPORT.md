# CONT1114 — physical page debt before PREPARE and historical Γ ownership / PASS653

## R01 — FOLLOW PLANS
Input CONT1113 SHA256 c0477bdf6d115c62c2eb375a1a69c0738f660b18f29a1ebebe33e783fe77aafb, 4748 manifest entries/CRC verified. Rust 1.100.0 offline locked. Supplied profiler reused from Library. Priority zero downtime, no alternative WAL/fallback.
## R02 — PLAN
Remove measured historical Γ copy-on-write deep cloning, reserve conservative nonlinear native page bytes before PREPARE, prove exact payload mass and page coverage against real encoded physical image, externally profile the full change and regressions.
## R03 — IMPLEMENTED
- HistoricalGammaContract1114: existing allocator-aware PayloadBox owns RelType, shared SchemaBinding and immutable canonicalizers; compact history transitions path-share the contract. `matches_gamma` directly compares ordered mass iterators instead of rebuilding a map. `RelationSupportWitness::result_type` no longer const (PayloadBox Deref); no durable format change. 256 transitions verify pointer sharing and exact restored masses.
- OrderedPhysicalPlacement1114: project canonical row payload mass from existing private target chunks once; sparse before/after codec length updates, stable handle neighbor links, header and free pages; conservative slot overhead. No new raw row owner. Exact pinned graph preview outside FIFO forms page spans. OrderedPhysicalDebt1114 unique page multiset reserves 2*max endpoint bytes per page, ceil(max/64KiB) fragments, max 16MiB and 4096 fragments, checked arithmetic; speculative debt merged inside existing PREPARE admission and installed only on accepted COMMIT; exact prefix receipt retired after synchronized staging. No duplicate publisher or new persisted authority. Bootstrap records already committed before exact graph formed can cause safe migration abort. Leased incremental open stage now also uses bounded encoder, not just final fence. This intentionally fails closed on excessive other native work rather than running unrestricted encoder. Page header included whenever a chunk changes because its commitment changes. Bound is for nonlinear target native page replacement, not actual total pack / Merkle traversal / metadata / passthrough / RowLocal / fsync or universal pause.
- Direct physical-only park test: 31 large Text values plus short update share native chunk (9,524,874 bytes), despite sufficient logical credits the physical page debt exceeds 16 MiB; explicit test-only rejection marker set only after logical cost fits, unchanged credits/HEAD, preserved ticket, source writer rejected after schema cutover, cold exact rows. Directory, single-file exact insertion and encrypted ordinary update strengthened test status below. Independent actual native directory/frame oracle across 210 transitions and 7 query families, plus net windows if final oracle passed. Unit test 90 repeats on one 4MiB page, second page then refund and reject extra page. Initial-stage physical park reveals a separate blocker: encrypted initial target stage measured roughly 4.845s of writer parking in this debug workload, so phase-aware abort/restart or outside-fence staging is next priority. Queue wait instrumentation opt-in CFMD_FIFO_WAIT1114=1, records ordinary PREPARE/park turns, emits after lane release; stale turns not reaching prepare/park omitted, not whole transaction latency.
## R04 — TESTS / HOSTILE VERIFICATION
| Campaign | Exit | Result |
|---|---:|---|
| query1114 | 0 | 376/0/21 PASS/FAIL/ignored |
| plan1114 | 0 | no complete test summary |
| physical1114 | 0 | no complete test summary |
| finalbuild1114 | 0 | no complete test summary |
| public1114 | 0 | 9/0/0 PASS/FAIL/ignored |
| dur1114 | 0 | 0/0/0 PASS/FAIL/ignored |
| alltargets1114 | 0 | no complete test summary |
| oracle1114-first | 0 | 1/0/0 PASS/FAIL/ignored |
| park1114-first | 0 | 1/0/0 PASS/FAIL/ignored |
| native1114 | 0 | 1/0/0 PASS/FAIL/ignored |
| strengthbuild1114 | 0 | no complete test summary |
| strength1114 | 0 | 2/0/0 PASS/FAIL/ignored |
| publicstrength1114 | 0 | 9/0/0 PASS/FAIL/ignored |
| rowlocal1114 | 0 | 15/0/0 PASS/FAIL/ignored |
| durfull1114 | 0 | 28/0/1 PASS/FAIL/ignored |
| early1114-cont1107 | 0 | 6/0/0 PASS/FAIL/ignored |
| early1114-cont1111 | 0 | 3/0/0 PASS/FAIL/ignored |
| early1114-cont1112 | 0 | 2/0/0 PASS/FAIL/ignored |
| reg1114-checkpoint_compaction | 0 | 7/0/0 PASS/FAIL/ignored |
| reg1114-cont1106_private_graph_stable_placement_and_cold_fifo | 0 | 1/0/0 PASS/FAIL/ignored |
| reg1114-cont1107 | 0 | 6/0/0 PASS/FAIL/ignored |
| reg1114-cont1108 | 0 | 4/0/0 PASS/FAIL/ignored |
| reg1114-cont1109 | 0 | 1/0/0 PASS/FAIL/ignored |
| reg1114-cont1110 | 0 | 1/0/0 PASS/FAIL/ignored |
| reg1114-cont1111 | 0 | 3/0/0 PASS/FAIL/ignored |
| reg1114-cont1112 | 0 | 2/0/0 PASS/FAIL/ignored |
| reg1114-cont1113 | 0 | 2/0/0 PASS/FAIL/ignored |
| reg1114-cont1114 | 0 | 2/0/0 PASS/FAIL/ignored |
| reg1114-gamma | 0 | 86/0/9 PASS/FAIL/ignored |
| reg1114-inverse | 0 | 36/0/0 PASS/FAIL/ignored |
| reg1114-migration | 0 | 25/0/0 PASS/FAIL/ignored |
| reg1114-retention | 0 | 15/0/2 PASS/FAIL/ignored |
| strength1114-cont1107 | 0 | 6/0/0 PASS/FAIL/ignored |
| strength1114-cont1108 | 0 | 4/0/0 PASS/FAIL/ignored |
| strength1114-cont1111 | 0 | 3/0/0 PASS/FAIL/ignored |
| strength1114-cont1112 | 0 | 2/0/0 PASS/FAIL/ignored |
| strength1114-cont1113 | 0 | 2/0/0 PASS/FAIL/ignored |
| strength1114-runner | NOT RECORDED | no complete test summary |
| final-typed.callgrind | 0 | 1/0/0 PASS/FAIL/ignored |
| final.flame | 0 | no complete test summary |
| final.heap | 0 | 1/0/0 PASS/FAIL/ignored |
| final.strace | 0 | 1/0/0 PASS/FAIL/ignored |
| history.flame | 0 | no complete test summary |
| history.heap | 0 | 1/0/0 PASS/FAIL/ignored |
| run-final | NOT RECORDED | no complete test summary |
| run-history | NOT RECORDED | no complete test summary |
| run-strength | NOT RECORDED | no complete test summary |
| strength-typed.callgrind | 0 | 1/0/0 PASS/FAIL/ignored |
| strength.flame | 0 | no complete test summary |
| strength.heap | 0 | 1/0/0 PASS/FAIL/ignored |
| strength.strace | 0 | 1/0/0 PASS/FAIL/ignored |

Campaigns overlap. See exact statuses; final production and test binary distinguished from history-only / early builds. Full workspace test suite not run. Strengthened physical-only test is not a universal liveness proof. Earlier full regression binary precedes final logical-admission-before-physical-reservation check (successful path unchanged); strengthened reruns explicitly recorded.
## R05 — Allocator-aware external profiling
External package from Library SHA256 74ce93964ce3830164f2fad0c3eb8e6d7b0703df753684922361ade209de4e4f. 44 internal checks. Same hot-group workload, 1080 commits + recovery, debug0, separate intermediate history-only and final full-code run, no production latency or total allocator-domain claim. Perf sampling forbidden (CONT1113).

CONT1113 Heaptrack:
total runtime: 24.75s.
calls to allocation functions: 3282227 (132642/s)
temporary memory allocations: 215854 (8723/s)
peak heap memory consumption: 10.73M
peak RSS (including heaptrack overhead): 100.23M
total memory leaked: 964B

history Heaptrack:
total runtime: 24.26s.
calls to allocation functions: 3161801 (130345/s)
temporary memory allocations: 216922 (8942/s)
peak heap memory consumption: 10.27M
peak RSS (including heaptrack overhead): 99.36M
total memory leaked: 964B

pre-strength Heaptrack:
total runtime: 27.36s.
calls to allocation functions: 3183749 (116369/s)
temporary memory allocations: 217078 (7934/s)
peak heap memory consumption: 10.27M
peak RSS (including heaptrack overhead): 99.48M
total memory leaked: 964B

final Heaptrack:
total runtime: 44.60s.
calls to allocation functions: 3183749 (71379/s)
temporary memory allocations: 217078 (4866/s)
peak heap memory consumption: 10.27M
peak RSS (including heaptrack overhead): 99.66M
total memory leaked: 964B

CONT1113 Strace:
 86.66    0.765770         229      3339           futex
  7.06    0.062344          28      2198           fdatasync
  1.52    0.013464           1      6867           write
  0.42    0.003735          32       115           fsync
100.00    0.883630          39     22147        32 total

pre-strength Strace:
 89.01    0.594829         178      3338           futex
  4.77    0.031885          14      2198           fdatasync
  1.46    0.009736           1      6867           write
  0.54    0.003599          31       115           fsync
100.00    0.668275          30     22034        32 total

final Strace:
 86.91    1.015460         304      3339           futex
  7.96    0.093021          42      2198           fdatasync
  2.16    0.025259           3      6867           write
  1.02    0.011868         103       115           fsync
100.00    1.168343          52     22047        32 total

CONT1113 Callgrind:
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1119 filtered out; finished in 80.19s
==26526== Collected : 5440129777
==26526== I   refs:      5,440,129,777

pre-strength Callgrind:
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1122 filtered out; finished in 62.94s
==33636== Collected : 5440351274
==33636== I   refs:      5,440,351,274

final Callgrind:
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1122 filtered out; finished in 94.81s
==35516== Collected : 5440243883
==35516== I   refs:      5,440,243,883

Overlapping full-stack allocation counts
{
  "CONT1113": {
    "total": 3282227,
    "gamma_clone_type": 60216,
    "gamma_clone": 120432,
    "type_clone": 311196,
    "physical_debt_reserve": 0,
    "physical_placement_preview": 0
  },
  "history": {
    "total": 3161801,
    "gamma_clone_type": 0,
    "gamma_clone": 0,
    "type_clone": 250980,
    "physical_debt_reserve": 0,
    "physical_placement_preview": 0
  },
  "pre-strength": {
    "total": 3183749,
    "gamma_clone_type": 0,
    "gamma_clone": 0,
    "type_clone": 250980,
    "physical_debt_reserve": 14775,
    "physical_placement_preview": 4320
  },
  "final": {
    "total": 3183749,
    "gamma_clone_type": 0,
    "gamma_clone": 0,
    "type_clone": 250980,
    "physical_debt_reserve": 14775,
    "physical_placement_preview": 4320
  }
}

Binary hashes
4e63e0669e4683b13937936d7a02b1e6a65f9613a0ab14e7061cc8ad72dc11b1  /tmp/kp1113
6c909e33cb0081ffaf854c932d202352125668ca9589c825bd18be8feed0a7cb  /tmp/kp1114-history
f697325f5ec9639da9cce1da4a0c92acbc06d8da8b04254b0f7752869b3d1774  /tmp/kp1114-final
a313695512d9084b58d227c99d126a603984a325308c508b8a8caab0746ea62b  /tmp/kp1114-strength


Public instrumented writer admission samples (all recorded PREPARE/park turns; not whole-transaction latency, stale turns not reaching PREPARE excluded):
{
  "campaign": "publicstrength1114",
  "writer_turns": 415,
  "queue_median_ns": 371245,
  "queue_p99_ns": 28855731,
  "queue_max_ns": 48189264,
  "parked_count": 6,
  "park_max_ns": 1140477921
}

Public lease holder samples:
CONT1112_LEASE closed_ns=1741878 max_holder_ns=11257435 p99_holder_ns=11257435 holder_turns=55 retired_records=22 outstanding_records=2
CONT1112_LEASE closed_ns=36339958 max_holder_ns=1170126 p99_holder_ns=1170126 holder_turns=7 retired_records=0 outstanding_records=0
CONT1112_LEASE closed_ns=98694343 max_holder_ns=6640069 p99_holder_ns=6640069 holder_turns=7 retired_records=0 outstanding_records=0
CONT1112_LEASE closed_ns=294955273 max_holder_ns=7461798 p99_holder_ns=7461798 holder_turns=7 retired_records=0 outstanding_records=0
CONT1112_LEASE closed_ns=41986868 max_holder_ns=22766777 p99_holder_ns=22766777 holder_turns=17 retired_records=0 outstanding_records=4
CONT1112_LEASE closed_ns=832318064 max_holder_ns=28798858 p99_holder_ns=28798858 holder_turns=14 retired_records=0 outstanding_records=10
CONT1112_LEASE closed_ns=1140601779 max_holder_ns=26563098 p99_holder_ns=26563098 holder_turns=14 retired_records=0 outstanding_records=10
CONT1112_LEASE closed_ns=2183518 max_holder_ns=2191829 p99_holder_ns=2191829 holder_turns=17 retired_records=0 outstanding_records=4
CONT1112_LEASE closed_ns=1083055673 max_holder_ns=25470959 p99_holder_ns=25470959 holder_turns=14 retired_records=0 outstanding_records=10
CONT1112_LEASE closed_ns=1042416756 max_holder_ns=44966189 p99_holder_ns=44966189 holder_turns=14 retired_records=0 outstanding_records=10
CONT1112_LEASE closed_ns=1486977 max_holder_ns=4175191 p99_holder_ns=4175191 holder_turns=17 retired_records=0 outstanding_records=4
CONT1112_LEASE closed_ns=991847219 max_holder_ns=137379984 p99_holder_ns=137379984 holder_turns=14 retired_records=0 outstanding_records=10
CONT1112_LEASE closed_ns=881890727 max_holder_ns=20986377 p99_holder_ns=20986377 holder_turns=14 retired_records=0 outstanding_records=10
CONT1112_LEASE closed_ns=1352951 max_holder_ns=1358735 p99_holder_ns=1358735 holder_turns=3 retired_records=0 outstanding_records=0
CONT1112_LEASE closed_ns=819547 max_holder_ns=1500339 p99_holder_ns=1500339 holder_turns=3 retired_records=0 outstanding_records=0
CONT1112_LEASE closed_ns=1039951 max_holder_ns=1046660 p99_holder_ns=1046660 holder_turns=3 retired_records=0 outstanding_records=0
CONT1112_LEASE closed_ns=1155776 max_holder_ns=1160847 p99_holder_ns=1160847 holder_turns=3 retired_records=0 outstanding_records=0
CONT1112_LEASE closed_ns=1349749 max_holder_ns=1355554 p99_holder_ns=1355554 holder_turns=3 retired_records=0 outstanding_records=0
CONT1112_LEASE closed_ns=961591 max_holder_ns=2777770 p99_holder_ns=2777770 holder_turns=10 retired_records=0 outstanding_records=12

Physical-only hostile park markers (actual initial-stage wait, not a bound):
test tests::cont1114_physical_only_budget_parks ... CONT1114_PHYSICAL_ONLY_PARK mode=0 chunk_bytes=9524874 exact=false logical_admission_passed physical_rejected PASS
CONT1114_FIFO_WRITER wait_ns=1399 parked_ns=535916847
CONT1114_PHYSICAL_ONLY_PARK mode=1 chunk_bytes=9524874 exact=true logical_admission_passed physical_rejected PASS
CONT1114_FIFO_WRITER wait_ns=104782 parked_ns=720821446
CONT1114_PHYSICAL_ONLY_PARK mode=2 chunk_bytes=9524874 exact=false logical_admission_passed physical_rejected PASS
CONT1114_FIFO_WRITER wait_ns=1832 parked_ns=4845133315

Native debug markers:
CONT1055_ALLOC_DOMAIN phase=migration1087_initial_target domain=persistent elapsed_ns=1822627 alloc=19 grow=13 shrink=0 free=1 requested=4936 adopted=152 live_before=5440 live_after=8784 peak_absolute=17152 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1087_initial_target domain=native elapsed_ns=1822627 alloc=7 grow=0 shrink=0 free=4 requested=2768 adopted=0 live_before=5184 live_after=7776 peak_absolute=7832 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1087_initial_target domain=physical elapsed_ns=1822627 alloc=4 grow=0 shrink=0 free=2 requested=346 adopted=0 live_before=2062 live_after=2208 peak_absolute=2929 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1087_initial_target domain=metadata elapsed_ns=1822627 alloc=2 grow=0 shrink=0 free=2 requested=4128 adopted=0 live_before=20480 live_after=20480 peak_absolute=262144 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1087_initial_target domain=value elapsed_ns=1822627 alloc=33 grow=0 shrink=0 free=30 requested=2640 adopted=0 live_before=160 live_after=400 peak_absolute=480 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1089_semantic_full domain=persistent elapsed_ns=385491 alloc=2 grow=0 shrink=0 free=0 requested=512 adopted=0 live_before=8784 live_after=9296 peak_absolute=17152 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1089_semantic_full domain=native elapsed_ns=385491 alloc=1 grow=0 shrink=0 free=1 requested=48 adopted=0 live_before=7776 live_after=7776 peak_absolute=7832 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1089_semantic_checkpoint domain=persistent elapsed_ns=413868 alloc=2 grow=0 shrink=0 free=0 requested=512 adopted=0 live_before=8784 live_after=9296 peak_absolute=17152 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1089_semantic_checkpoint domain=native elapsed_ns=413868 alloc=1 grow=0 shrink=0 free=1 requested=48 adopted=0 live_before=7776 live_after=7776 peak_absolute=7832 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1088_lineage domain=persistent elapsed_ns=14564 alloc=1 grow=0 shrink=0 free=0 requested=32 adopted=0 live_before=9296 live_after=9328 peak_absolute=17152 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1089_bundle domain=persistent elapsed_ns=112943 alloc=3 grow=0 shrink=0 free=0 requested=208 adopted=0 live_before=9328 live_after=9536 peak_absolute=17152 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1089_bundle domain=native elapsed_ns=112943 alloc=1 grow=0 shrink=0 free=1 requested=48 adopted=0 live_before=7776 live_after=7776 peak_absolute=7832 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1107_graph_preflight domain=persistent elapsed_ns=293269 alloc=15 grow=0 shrink=0 free=2 requested=1888 adopted=0 live_before=12528 live_after=14352 peak_absolute=17152 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1107_graph_preflight domain=metadata elapsed_ns=293269 alloc=3 grow=0 shrink=0 free=2 requested=368 adopted=0 live_before=20512 live_after=20704 peak_absolute=262144 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1107_graph_preflight domain=value elapsed_ns=293269 alloc=1 grow=0 shrink=0 free=0 requested=80 adopted=0 live_before=528 live_after=608 peak_absolute=608 failures=0
CONT1112_NATIVE_PACK chunks=1 free_pages=0 changed_fragments=3 removed_fragments=0 merkle_records=53 pack_bytes=3944 prerequisites=0
CONT1055_ALLOC_DOMAIN phase=migration1096_typed_graph domain=physical elapsed_ns=3200118 alloc=2 grow=0 shrink=0 free=0 requested=69 adopted=0 live_before=2256 live_after=2325 peak_absolute=4109 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1096_typed_graph domain=journal elapsed_ns=3200118 alloc=7 grow=21 shrink=0 free=4 requested=22225 adopted=0 live_before=1024 live_after=11552 peak_absolute=12578 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1092_reserve_extent domain=journal elapsed_ns=9138178 alloc=1 grow=0 shrink=0 free=1 requested=45 adopted=0 live_before=11552 live_after=11552 peak_absolute=12578 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1090_stage_prepare domain=physical elapsed_ns=13494064 alloc=2 grow=0 shrink=0 free=0 requested=69 adopted=0 live_before=2256 live_after=2325 peak_absolute=4109 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1090_stage_prepare domain=journal elapsed_ns=13494064 alloc=9 grow=21 shrink=0 free=6 requested=22302 adopted=0 live_before=1024 live_after=6368 peak_absolute=12578 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1106_graph_placement domain=persistent elapsed_ns=480077 alloc=10 grow=0 shrink=0 free=3 requested=576 adopted=0 live_before=325512 live_after=325960 peak_absolute=332728 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1106_graph_placement domain=native elapsed_ns=480077 alloc=5 grow=0 shrink=0 free=1 requested=400 adopted=0 live_before=17064 live_after=17208 peak_absolute=23600 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1106_graph_placement domain=physical elapsed_ns=480077 alloc=2 grow=0 shrink=0 free=1 requested=61 adopted=0 live_before=2325 live_after=2341 peak_absolute=4109 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1106_graph_placement domain=metadata elapsed_ns=480077 alloc=1 grow=0 shrink=0 free=1 requested=48 adopted=0 live_before=39616 live_after=39616 peak_absolute=262144 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1106_graph_placement domain=value elapsed_ns=480077 alloc=1 grow=0 shrink=0 free=0 requested=80 adopted=0 live_before=37840 live_after=37920 peak_absolute=37920 failures=0
CONT1112_RESIDUAL records=90 placements=1 input_edits=90 output_edits=1
CONT1055_ALLOC_DOMAIN phase=migration1105_ordered_query domain=persistent elapsed_ns=792073 alloc=10 grow=0 shrink=0 free=3 requested=576 adopted=0 live_before=325512 live_after=325960 peak_absolute=332728 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1105_ordered_query domain=native elapsed_ns=792073 alloc=5 grow=0 shrink=0 free=1 requested=400 adopted=0 live_before=17064 live_after=17208 peak_absolute=23600 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1105_ordered_query domain=physical elapsed_ns=792073 alloc=2 grow=0 shrink=0 free=1 requested=61 adopted=0 live_before=2325 live_after=2341 peak_absolute=4109 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1105_ordered_query domain=metadata elapsed_ns=792073 alloc=2 grow=0 shrink=0 free=2 requested=96 adopted=0 live_before=39568 live_after=39568 peak_absolute=262144 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1105_ordered_query domain=value elapsed_ns=792073 alloc=1 grow=0 shrink=0 free=0 requested=80 adopted=0 live_before=37840 live_after=37920 peak_absolute=37920 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1087_retry_target domain=persistent elapsed_ns=1039581 alloc=11 grow=0 shrink=0 free=3 requested=608 adopted=0 live_before=325512 live_after=325992 peak_absolute=332728 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1087_retry_target domain=native elapsed_ns=1039581 alloc=5 grow=0 shrink=0 free=1 requested=400 adopted=0 live_before=17064 live_after=17208 peak_absolute=23600 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1087_retry_target domain=physical elapsed_ns=1039581 alloc=3 grow=0 shrink=0 free=1 requested=191 adopted=0 live_before=2325 live_after=2471 peak_absolute=4109 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1087_retry_target domain=metadata elapsed_ns=1039581 alloc=2 grow=0 shrink=0 free=2 requested=96 adopted=0 live_before=39568 live_after=39568 peak_absolute=262144 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1087_retry_target domain=value elapsed_ns=1039581 alloc=1 grow=0 shrink=0 free=0 requested=80 adopted=0 live_before=37840 live_after=37920 peak_absolute=37920 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1089_semantic_sparse domain=native elapsed_ns=112507 alloc=1 grow=0 shrink=0 free=1 requested=448 adopted=0 live_before=17912 live_after=17912 peak_absolute=23600 failures=0
CONT1112_NATIVE_PACK chunks=1 free_pages=0 changed_fragments=3 removed_fragments=0 merkle_records=53 pack_bytes=3944 prerequisites=1
CONT1055_ALLOC_DOMAIN phase=migration1090_publication_ticket domain=persistent elapsed_ns=627005 alloc=48 grow=0 shrink=0 free=69 requested=15264 adopted=0 live_before=702456 live_after=698016 peak_absolute=711216 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1090_publication_ticket domain=metadata elapsed_ns=627005 alloc=1 grow=0 shrink=0 free=1 requested=720 adopted=0 live_before=57872 live_after=57872 peak_absolute=262144 failures=0
CONT1112_RESIDUAL records=90 placements=1 input_edits=90 output_edits=1
CONT1112_NATIVE_PACK chunks=1 free_pages=0 changed_fragments=3 removed_fragments=0 merkle_records=53 pack_bytes=3944 prerequisites=2
CONT1112_RESIDUAL records=90 placements=1 input_edits=90 output_edits=1
CONT1112_NATIVE_PACK chunks=1 free_pages=0 changed_fragments=3 removed_fragments=0 merkle_records=53 pack_bytes=3944 prerequisites=3
CONT1112_RESIDUAL records=90 placements=1 input_edits=90 output_edits=1
CONT1112_NATIVE_PACK chunks=1 free_pages=0 changed_fragments=3 removed_fragments=0 merkle_records=53 pack_bytes=3944 prerequisites=4
CONT1055_ALLOC_DOMAIN phase=migration1090_bind_epoch domain=persistent elapsed_ns=8715 alloc=1 grow=0 shrink=0 free=0 requested=672 adopted=0 live_before=1192200 live_after=1192872 peak_absolute=1212032 failures=0
CONT1112_LEASE closed_ns=19973715 max_holder_ns=19791418 p99_holder_ns=19791418 holder_turns=17 retired_records=180 outstanding_records=180
CONT1055_ALLOC_DOMAIN phase=migration1098_residual_fence domain=persistent elapsed_ns=19721070 alloc=16 grow=0 shrink=0 free=3 requested=1520 adopted=0 live_before=1191480 live_after=1192872 peak_absolute=1212032 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1098_residual_fence domain=native elapsed_ns=19721070 alloc=14 grow=5 shrink=0 free=9 requested=9632 adopted=0 live_before=42312 live_after=42464 peak_absolute=47312 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1098_residual_fence domain=physical elapsed_ns=19721070 alloc=5 grow=0 shrink=0 free=1 requested=260 adopted=0 live_before=2477 live_after=2692 peak_absolute=4612 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1098_residual_fence domain=metadata elapsed_ns=19721070 alloc=2 grow=1 shrink=0 free=5 requested=352 adopted=0 live_before=58656 live_after=36000 peak_absolute=262144 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1098_residual_fence domain=journal elapsed_ns=19721070 alloc=12 grow=22 shrink=0 free=9 requested=22526 adopted=0 live_before=25368 live_after=30712 peak_absolute=36986 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1098_residual_fence domain=value elapsed_ns=19721070 alloc=1 grow=0 shrink=0 free=0 requested=80 adopted=0 live_before=135680 live_after=135760 peak_absolute=135840 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1090_publication_ticket domain=journal elapsed_ns=4439750 alloc=2 grow=0 shrink=0 free=15 requested=128 adopted=0 live_before=30776 live_after=4096 peak_absolute=36986 failures=0
CONT1112_WRITER mode=0 samples=360 median_ns=4881377 p99_ns=42636597 max_ns=79560440
CONT1055_ALLOC_DOMAIN phase=migration1089_oracle_checkpoint domain=persistent elapsed_ns=410417 alloc=2 grow=0 shrink=0 free=2 requested=512 adopted=0 live_before=748688 live_after=748688 peak_absolute=1212032 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1089_oracle_checkpoint domain=native elapsed_ns=410417 alloc=2 grow=0 shrink=0 free=2 requested=96 adopted=0 live_before=7776 live_after=7776 peak_absolute=47312 failures=0
CONT1112_NATIVE_PACK chunks=1 free_pages=0 changed_fragments=3 removed_fragments=0 merkle_records=53 pack_bytes=3944 prerequisites=0
CONT1112_RESIDUAL records=90 placements=1 input_edits=90 output_edits=1
CONT1112_NATIVE_PACK chunks=1 free_pages=0 changed_fragments=3 removed_fragments=0 merkle_records=53 pack_bytes=3944 prerequisites=1
CONT1112_RESIDUAL records=90 placements=1 input_edits=90 output_edits=1
CONT1112_NATIVE_PACK chunks=1 free_pages=0 changed_fragments=3 removed_fragments=0 merkle_records=53 pack_bytes=3944 prerequisites=2
CONT1112_RESIDUAL records=90 placements=1 input_edits=90 output_edits=1
CONT1112_NATIVE_PACK chunks=1 free_pages=0 changed_fragments=3 removed_fragments=0 merkle_records=53 pack_bytes=3944 prerequisites=3
CONT1112_RESIDUAL records=90 placements=1 input_edits=90 output_edits=1
CONT1112_NATIVE_PACK chunks=1 free_pages=0 changed_fragments=3 removed_fragments=0 merkle_records=53 pack_bytes=3944 prerequisites=4
CONT1112_LEASE closed_ns=6572364 max_holder_ns=9238687 p99_holder_ns=9238687 holder_turns=17 retired_records=180 outstanding_records=180
CONT1112_WRITER mode=1 samples=360 median_ns=9129299 p99_ns=37864671 max_ns=82829184
CONT1112_NATIVE_PACK chunks=1 free_pages=0 changed_fragments=3 removed_fragments=0 merkle_records=53 pack_bytes=3944 prerequisites=0
CONT1112_RESIDUAL records=90 placements=1 input_edits=90 output_edits=1
CONT1112_NATIVE_PACK chunks=1 free_pages=0 changed_fragments=3 removed_fragments=0 merkle_records=53 pack_bytes=3944 prerequisites=1
CONT1112_RESIDUAL records=90 placements=1 input_edits=90 output_edits=1
CONT1112_NATIVE_PACK chunks=1 free_pages=0 changed_fragments=3 removed_fragments=0 merkle_records=53 pack_bytes=3944 prerequisites=2
CONT1112_RESIDUAL records=90 placements=1 input_edits=90 output_edits=1
CONT1112_NATIVE_PACK chunks=1 free_pages=0 changed_fragments=3 removed_fragments=0 merkle_records=53 pack_bytes=3944 prerequisites=3
CONT1112_RESIDUAL records=90 placements=1 input_edits=90 output_edits=1
CONT1112_NATIVE_PACK chunks=1 free_pages=0 changed_fragments=3 removed_fragments=0 merkle_records=53 pack_bytes=3944 prerequisites=4
CONT1112_LEASE closed_ns=33700319 max_holder_ns=33516862 p99_holder_ns=33516862 holder_turns=17 retired_records=180 outstanding_records=180
CONT1112_WRITER mode=2 samples=360 median_ns=7791799 p99_ns=38521233 max_ns=53594621
	Maximum resident set size (kbytes): 74580

## R06 — Performance
SQLite N4096 NOT RUN; last CONT1102 16/31 median, 12/31 all pairs. No release benchmark or universal latency claim.
## R07 — OFFICIAL PASS653 MAP
Finite ingress 7/7; Recovery 2/2; Native serving 3/3; Native inverse 11/11; Replication 4/4; Default Database 1/1; SQLite 0/1. 6/7 unchanged. B00–B12 0/13 B07 FAIL B10 OPEN.
## R08 — Diagnostic scenarios
## Diagnostic scenarios (not a new normative gate)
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
[ ] Arbitrary Query rewrite (factorized global/keyed Count/Join, Bag Project absorption, restricted source-derived variable-value graph lease (Text, HistoricalEntityId, nested Seq verified), chained nonmonotone unary/RowLocal; live refs/recursive types, general compound and other huge intermediate classes remain; typed scalar historical postings checked on nested Seq Union)
[ ] Mixed/object/inverse/group commit under rolling positive-credit lease
[ ] Complete crash recertification of new lease (selective parked matrix see CONT1108 actual report; rolling-refund crash matrix 18/18 (new); whole-chain/uncertain source COMMIT remain)
[ ] Proven bounded writer pause (exact staged-prefix debt, net placement windows and measured closure/holder times, native residual pack/encoder ceilings plus pre-PREPARE unique nonlinear target page span; initial encrypted stage parks writer 4.845s in hostile debug fixture; not universal bound)
13/17 diagnostic; PASS653 6/7 unchanged.
## R09 — Evidence
Compact command results, profile summary, reproducibility, source hashes/reversible patch; raw profiles separate: CONT1114_EXTERNAL_PROFILER_EVIDENCE_2026-11-28.zip, SHA256 c143f8267618c4f8183158af9132e0b353795026688580223c4e3f649cd256dd (10,796,754 bytes), CRC and raw entry equality verified. Raw allocator log was filtered to selected phase markers and timing summaries; no cumulative raw log in source ZIP.
## R10 — Integrity
11 modified original files excluding manifest, 1 new source file, no removals, reversible patch verified.
## R11 — Next
See NEXT_DESIGN.md. Pre-admission beyond nonlinear native leaf pages and full physical/Merkle/causal/fsync pause bound remain open; no new gate.
## R12 — Wall clock / SQLite
Sealed 2026-11-28T09:03:00.823980+00:00; began approximately 08:43 UTC.

N4096 NOT RUN both CONT1113 and CONT1114. Last complete CONT1102 16/31 median, 12/31 all paired; no promotion. Stable order from scenario_checklist1068.py.

| Операция, 4096 строк | CONT1113 | CONT1114 |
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
