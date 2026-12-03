# CONT1119 — transformed materialization and admitted lifecycle derivatives

## R01 — Input
CONT1118 SHA256 8114dff51b9aca684a455d994f8612257d04ed88f0da0bb98f6367eebf43cd4f, 4791 manifest entries verified; input CRC checked. Supplied Rust 1.100.0 offline locked. External profiler package verified.
## R02 — Plan
Replace same-relation passthrough-only guard with exact target B1 producer derivative. Share already admitted nonrelation state under verified identity transport; extend exact dense lifecycle coordinates to graph edges and fields. Test zero crossing, rejection, durable recovery and resource counters.
## R03 — Implemented
- Existing direct global Join Count producer accepts signed borrowed rows; records old key contribution before first mutation, updates both aliases (including self-join), then updates total from new key contribution. Migration uses pinned prior B1 rank→handle→Physical row and exact inserted rows; no Join enumeration, second raw row owner or WAL publisher. Linear observations read the target B1. `advance_migration1119` requires exact previous context/revision/content and no causal chronology; static owner shared on retry. Initial producer construction remains necessary. Certified query shape/type, retained equivalence and schema checks preserved; other plan forms not admitted.
- Existing compiled I64 Γ AntiJoin/Count shared frame accepts exact changed target handles under relation classifier. Tests include zero crossing with right key disappearing/reappearing on retry. Source-derived target Filter and Union exercised, cross-count and same-column self-count; Cross-column self-join is exercised by an independent three-batch signed-delta unit test (not a separate durable matrix).
- Fixed-width transformed dependencies now receive pointwise admission charge; affected logical output coordinates include 8 work units per transformed-dependent materialization. This is accounting, not a proven CPU/dirty-page/IO ceiling. Variable-width source and graph admission existing guards preserved. Source and target nonrelation state shared for identity field transport, exact field definitions/rules and environment equivalent. Admitted source zero VMF, exact reader revision, target schema and record suffix checked. `derive_admitted_migration_mixed_successor1119` updates dense IDs/extents, reference postings and relation-rule witnesses; does not recompute source reachability on target retry. `DenseLifecycleProjection` persistent child sets share untouched pages, update exact edge/root changes with mapped stable local IDs. Existing source graph validation still runs outside FIFO. No universal complexity bound or automatic cascade-generation claim: tests explicitly submit canonical group removal delta. No new durable format. Objects, owned relationships, capabilities, entity rules, surviving subtype changes and field rewrites remain guarded; field-only and inverse/group ingress not closed. Query Group is not group commit.
## R04 — Verification
Intermediate B transformed 6/6, large 1/1; D paired 6/6; C fields 48/48 and flat 84/84; E graph 48/48. Final campaign F (or later as noted below): transformed 6/6 exit 0; paired 6/6 exit 0; large 1/1 exit 0; field 48/48 exit 0; graph 48/48 exit 0; graph SIGKILL 66/66 exit 0. F strengthens invalid field and anti zero crossing assertions. A initial compile failures (unqualified Value; test private fields) resolved; incomplete/failed logs are not PASS. Campaigns overlap; no full workspace suite claim. SIGKILL after PREPARE is not necessarily fsynced PREPARE.

Final F production code: workspace all-targets check exit 0; five library test campaigns 502 passed, 27 ignored, zero failed, including the independent new cross-column alias signed-delta test. The later change to kernel-lifecycle is test-only, separately compiled and executed: high-degree graph with 4096 children, exact equality of root/edge projection to full compilation in both directions, PASS (one additional test). No production source changed after F. Final F kernel-plan selected regressions 21 test functions pass, overlapping parameterized scenarios; the 66 new graph crash cases and 96 new lifecycle cases are nested fixtures, not separate libtest test functions. Phase instrumentation on large transformed Count succeeded. Baseline hot and final hot Heaptrack both 3,171,215 allocations, 219,103 temporary, peak heap 10.27M; baseline/target RSS 105.96/108.57M; fdatasync 2198, fsync 115 both. The hot profiles have different CPU contention, so wall time is not a comparable speed result. Large observation fixture (including bootstrap, oracle and recovery) 5,052,637 allocations and peak heap 37.55M, not a producer-only measurement.
Large transformed fixture n=4096 uses an additional sentinel row in each source relation. Initial target Filter keeps 4096 rows; right Union doubles 4096 matching-key occurrences (plus two sentinel rows), so initial retained cross-Count is 33,554,432 and right self-Count is 67,108,868. Oracle computes products of independent per-key cardinalities, not the Join output.
Public cfmd online-migration integration passed 9/9, including all nine 1/4/16-writer × storage profile combinations in nonlinear public test.


| Campaign | Exit | PASS / FAIL / ignored |
|---|---:|---|
| build1119a | 101 | — |
| build1119b | 0 | — |
| build1119c | 0 | — |
| build1119d | 0 | — |
| build1119e | 0 | — |
| build1119f | 0 | — |
| check1119a | 101 | — |
| check1119final | 0 | — |
| check1119graph | 0 | — |
| crates1119final | 0 | 11/0/2, 38/0/1, 378/0/21, 39/0/3, 36/0/0 |
| field1119c | 0 | 1/0/0 |
| final1119-crash | 0 | 1/0/0 |
| final1119-field | 0 | 1/0/0 |
| final1119-gamma | 0 | 1/0/0 |
| final1119-graph | 0 | 1/0/0 |
| final1119-large | 0 | 1/0/0 |
| final1119-obs | 0 | 1/0/0 |
| gamma1119d | 0 | 1/0/0 |
| graph1119e | 0 | 1/0/0 |
| highdegree1119 | 0 | 1/0/0 |
| large1119b | 0 | 1/0/0 |
| life1119c | 0 | 1/0/0 |
| obs1119b | 0 | 1/0/0 |
| phase1119-large | 0 | 1/0/0 |
| public1119final | 0 | 9/0/0 |
| reg1119-cont1100_gamma_factorized_positive_lease_all_profiles | 0 | 1/0/0 |
| reg1119-cont1107 | 0 | 6/0/0 |
| reg1119-cont1112 | 0 | 2/0/0 |
| reg1119-cont1116 | 0 | 4/0/0 |
| reg1119-cont1117 | 0 | 3/0/0 |
| reg1119-cont1118 | 0 | 5/0/0 |
## R05 — External profiling
Same hot-group workload 1080 source commits / three profiles. Baseline actual CONT1118 binary, exact hashes and global heap counters; raw traces separate. Target-specific large transformed observation workload reported independently. Baseline and final were not run under identical CPU contention; no timing comparison or improvement claim. Global Heaptrack counts are not instrumented allocator phase counters; the derivative phase begins after the target producer clone and dependency frontier binding, so it excludes those operations.

base-hot.report
total runtime: 16.13s.
calls to allocation functions: 3171215 (196627/s)
temporary memory allocations: 219103 (13585/s)
peak heap memory consumption: 10.27M
peak RSS (including heaptrack overhead): 105.96M
total memory leaked: 964B


final-hot.report
total runtime: 47.82s.
calls to allocation functions: 3171215 (66314/s)
temporary memory allocations: 219103 (4581/s)
peak heap memory consumption: 10.27M
peak RSS (including heaptrack overhead): 108.57M
total memory leaked: 964B


final-obs.report
total runtime: 49.69s.
calls to allocation functions: 5052637 (101687/s)
temporary memory allocations: 320419 (6448/s)
peak heap memory consumption: 37.55M
peak RSS (including heaptrack overhead): 133.06M
total memory leaked: 964B


base-hot.strace
  4.58    0.018961           8      2198           fdatasync
  0.60    0.002502          21       115           fsync

final-hot.strace
  4.24    0.018157           8      2198           fdatasync
  0.23    0.000979           8       115           fsync

final-obs.strace
  0.48    0.001159          14        80           fsync
  0.01    0.000026           1        14           fdatasync

Instrumented derivative phases, not global heap; includes four stateless and four retained producer samples from two retries:
CONT1037_PHASE phase=migration1119_observation_derivative alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=17100056 live_after=17100056 failures=0 elapsed_ns=2754 peak=19205871
CONT1037_PHASE phase=migration1119_observation_derivative alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=17101416 live_after=17101416 failures=0 elapsed_ns=591 peak=19205871
CONT1037_PHASE phase=migration1119_observation_derivative alloc=29 grow=0 shrink=0 free=22 bytes=1752 live_before=17103440 live_after=17104048 failures=0 elapsed_ns=153951 peak=19205871
CONT1037_PHASE phase=migration1119_observation_derivative alloc=42 grow=0 shrink=0 free=34 bytes=2096 live_before=17104920 live_after=17105800 failures=0 elapsed_ns=51748 peak=19205871
CONT1037_PHASE phase=migration1119_observation_derivative alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=17121958 live_after=17121958 failures=0 elapsed_ns=1923 peak=22834539
CONT1037_PHASE phase=migration1119_observation_derivative alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=17123318 live_after=17123318 failures=0 elapsed_ns=371 peak=22834539
CONT1037_PHASE phase=migration1119_observation_derivative alloc=29 grow=0 shrink=0 free=21 bytes=1752 live_before=17125342 live_after=17125958 failures=0 elapsed_ns=58888 peak=22834539
CONT1037_PHASE phase=migration1119_observation_derivative alloc=39 grow=0 shrink=0 free=29 bytes=2064 live_before=17126830 live_after=17127726 failures=0 elapsed_ns=24077 peak=22834539

Profiler package SHA256 74ce93964ce3830164f2fad0c3eb8e6d7b0703df753684922361ade209de4e4f

Binary hashes:
43313a04b4d35d764389c5101d3fee9c60fa6d2d68179d925de87844a64ac693  /tmp/kp1118-h
b46a6e363407b0822564e38fd5bd5bf3d3e748bef15e80493c9b2ecc32dcb8c1  /tmp/kp1119-b
f58b81c7070d80168360806af7d98f9735512c2d0079783bcfcc2a8c4cbf2817  /tmp/kp1119-c
33fa282e20ec8d76e5014d0470de98e870bdb7e85ea86e953adc6169982c8299  /tmp/kp1119-d
04f9f5023f5f4833e6e7b52dda47c4300d31f1b4a6a9c4f63a793b764f11a3ff  /tmp/kp1119-e
89bc4c80cb6ca4b937fefd2052b98f8f0aed878b4637cb93fe0552753387cf97  /tmp/kp1119-f

base-hot-print.exit: 0

base-hot-strace.exit: 0

base-hot.exit: 0

final-hot-print.exit: 0

final-hot-strace.exit: 0

final-hot.exit: 0

final-obs-print.exit: 0

final-obs-strace.exit: 0

final-obs.exit: 0

## R06 — Performance
N4096 SQLite gate NOT RUN; last complete CONT1102 16/31 median, 12/31 all pairs.
## R07 — Official PASS653
Finite ingress 7/7; Recovery 2/2; Native serving 3/3; Native inverse 11/11; Replication 4/4; Default Database 1/1; SQLite 0/1. 6/7 unchanged. B00–B12 unchanged, B07 FAIL, B10 OPEN.
## R08 — Diagnostic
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
[ ] Arbitrary Query rewrite (transformed Linear/global Join Count and Γ pair, graph/identity fields extended; Factor/Blocker/CarrierSelected, chronology, object schema, broader aggregate and huge intermediate classes remain)
[ ] Mixed/object/inverse/group commit under rolling positive-credit lease (source-issued mixed graph/fields extended, field-only/inverse/group ingress and object/capability/subtype lifecycle remain)
[ ] Complete crash recertification (selective source and cutover mixed graph campaigns; uncertain COMMIT and complete cross-product remain)
[ ] Proven bounded writer pause (actual pointwise placement/page debt, post-staging wait, producer per-key/page work and graph source validation open)
13/17 unchanged.
## R09 — Evidence
COMMANDS.json, PROFILE.txt, REPRO.md, NEXT_DESIGN.md, reversible patch and exact source hashes. Raw profiler evidence separate: CONT1119_EXTERNAL_PROFILER_EVIDENCE_2026-11-28.zip, 8822837 bytes, SHA256 a90a4ccc8742ee202f53618c266d9a22a4765d820986594bf7f96117c055fed0.
## R10 — Integrity
11 original files changed including start page; no removals. Forward/reverse patch exact file hashes verified. Source-only original manifest plus new compact evidence, no binaries/target/raw traces. No Legacy/Obsolete edits.
## R11 — Next
See NEXT_DESIGN.md; prioritize remaining semantic architecture rather than performance-only iteration.
## R12 — Wall clock / SQLite
Started approximately 2026-11-28 11:34:28 UTC, sealed 2026-11-28T11:53:20.568234+00:00. N4096 NOT RUN in CONT1118/1119. Stable order:
| Операция, 4096 строк | CONT1118 | CONT1119 |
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
