> **CONT1097: native issuer and B1 cutover; main 6/7 B0/1 B00–B12 0/13.** No gate promotion. B07 FAIL. [Diagnostics](evidence/cont1097/SCENARIO_CHECKLIST.md), [next design](evidence/cont1097/NEXT_DESIGN.md). Lineage and positive credits remain OPEN.

> **CONT1096: typed migration graph; main 6/7 B0/1 B00–B12 0/13.** No gate promotion. B07 FAIL. [Diagnostics](evidence/cont1096/SCENARIO_CHECKLIST.md), [next design](evidence/cont1096/NEXT_DESIGN.md). Full native issuer work and positive credit remain OPEN.

> **CONT1094: shared persistent page-directory cutover; main 6/7 B0/1 B00–B12 0/13.** No gate promotion. B07 FAIL. [Diagnostics](evidence/cont1094/SCENARIO_CHECKLIST.md), [next design](evidence/cont1094/NEXT_DESIGN.md). Full canonical CPU work and positive credit remain OPEN.

> **CONT1093: immutable pack staging; main 6/7 B0/1 B00–B12 0/13.** No gate promotion. B07 FAIL. [Diagnostics](evidence/cont1093/SCENARIO_CHECKLIST.md), [next design](evidence/cont1093/NEXT_DESIGN.md). Positive admission credit and bounded final pause remain OPEN.

> **CONT1092: durable immutable extent staging; main 6/7 B0/1 B00–B12 0/13.** No gate promotion. B07 FAIL. [Diagnostics](evidence/cont1092/SCENARIO_CHECKLIST.md), [next design](evidence/cont1092/NEXT_DESIGN.md). Positive admission credit and bounded final pause remain OPEN.

> **CONT1091: exact-cut PREPARE preseal, causal receipt staging, narrow final retry progress reservation; main 6/7 B0/1 B00–B12 0/13.** No gate promotion. B07 FAIL. [Diagnostics](evidence/cont1091/SCENARIO_CHECKLIST.md), [next design](evidence/cont1091/NEXT_DESIGN.md). Full inline WAL/fsync and unbounded writer pause remain.

> **CONT1090: shared FIFO durable admission, old root readable during migration WAL, in-memory source-bound staged PREPARE; main 6/7 B0/1 B00–B12 0/13.** No gate promotion. B07 FAIL. [Diagnostics](evidence/cont1090/SCENARIO_CHECKLIST.md), [next design](evidence/cont1090/NEXT_DESIGN.md). Full WAL publication remains unbounded.

> **CONT1089: sparse semantic checkpoint, unchanged Passthrough Γ reuse, causal retention reservation; main 6/7 B0/1 B00–B12 0/13.** No gate promotion. B07 FAIL. [Diagnostics](evidence/cont1089/SCENARIO_CHECKLIST.md), [next design](evidence/cont1089/NEXT_DESIGN.md). Full model rule and changed Γ admission, WAL publication still unbounded.

> **CONT1088: sparse RowLocal B1 + physical catch-up, exact historical identity, compressed birth runs; main 6/7 B0/1 B00–B12 0/13.** No gate promotion. B07 FAIL. [Diagnostics](evidence/cont1088/SCENARIO_CHECKLIST.md), [next design](evidence/cont1088/NEXT_DESIGN.md). Full semantic checkpoint/Γ and migration publication still unbounded.

> **CONT1087: exact RowLocal Carrier catch-up + immutable frame reuse; main 6/7 B0/1 B00–B12 0/13.** No gate promotion. B07 FAIL. [Diagnostics](evidence/cont1087/SCENARIO_CHECKLIST.md), [next design](evidence/cont1087/NEXT_DESIGN.md). Full migration publication still unbounded.

> **CONT1086: online migration restoration; main 6/7 B0/1 B00–B12 0/13.** B09/B11 PARTIAL, no gate promotion. [Diagnostics](evidence/cont1086/SCENARIO_CHECKLIST.md).

> **CONT1085: consuming recovery publication; main 6/7 B0/1 B00–B12 0/13.** [Diagnostics](evidence/cont1085/SCENARIO_CHECKLIST.md), [macro audit](evidence/cont1085/MACRO_AUDIT.md). B09/B11 PARTIAL, no gate promotion.

> **CONT1080: shared canonical intent + bounded causal group overlay + borrowed physical handoff + scan scratch; main 6/7, B 0/1, B00–B12 0/13 closed.** No gate promotion. [Current diagnostic](evidence/cont1080/SCENARIO_CHECKLIST.md), [measurements](evidence/cont1080/PUBLIC_MEASUREMENTS.json), [profiles](evidence/cont1080/PROFILES.json). Incomplete B00 and B07.

> **CONT1079: streaming Carrier postings + independent exact certification; main 6/7, B 0/1, B00–B12 0/13 closed.** No gate promotion. [Current diagnostic](evidence/cont1079/SCENARIO_CHECKLIST.md), [measurements](evidence/cont1079/PUBLIC_MEASUREMENTS.json), [profiles](evidence/cont1079/PROFILES.json). Incomplete B00 and B07.

> **CONT1078: sparse historical certification + inline Branch; main 6/7, B 0/1, B00–B12 0/13 closed.** No gate promotion. [Current diagnostic](evidence/cont1078/SCENARIO_CHECKLIST.md), [matched](evidence/cont1078/MATCHED_COMPARISON.md), [profiles](evidence/cont1078/PROFILES.json). Incomplete B00 and B07.

> **CONT1077: combined route + exact diff; main 6/7, B 0/1, B00–B12 0/13 closed.** No gate promotion. [Current diagnostic](evidence/cont1077/SCENARIO_CHECKLIST.md), [matched](evidence/cont1077/MATCHED_COMPARISON.md), [profiles](evidence/cont1077/PROFILES.json). Incomplete B00 and B07.

> **CONT1076: main 6/7, B 0/1, B00–B12 0/13 closed.** Sparse exact-capacity history tree batch upsert. Exact shared schema owner, conservative static generated typed-point and compiled contract binding with live permission checks, linear causal ideal proof and small canonical/raw mass certificate. No wire change. Median ratio ≤1.5: 16/31; all paired ratios ≤1.5: 7/31. Not official gate acceptance; incomplete B00 scope. [Checklist](evidence/cont1076/SCENARIO_CHECKLIST.md), [matched](evidence/cont1076/MATCHED_COMPARISON.md). No gate promotion.

> **CONT1075: main 6/7, B 0/1, B00–B12 0/13 closed.** Fixed-width entity decoding, exact unique replacement ordinal, direct single Carrier row, shared empty semantic coordinates, authenticated chunk read_exact and reusable CodecAllocation envelope. No wire change. N4096 HEAD alloc 52971→44699; WAL 170217→161945. Median ratio ≤1.5: 14/31; all paired ratios ≤1.5: 10/31. Not official gate acceptance; incomplete B00 scope. [Checklist](evidence/cont1075/SCENARIO_CHECKLIST.md), [profiles](evidence/cont1075/HOT_FUNCTIONS.json), [matched](evidence/cont1075/HEAD_COMPARISON.md). No gate promotion.

> **CONT1074: main 6/7, B 0/1; B00–B12 0/13 closed.** Native checkpoint v4 exact retained Carrier references remove duplicate logical raw rows when provable; literal rows for absence of exact source; corrupt reference rejects. Physical and causal payload remain distinct. Ordered dirty frontier batch COW Merkle publication with unchanged proofs. Median ratio ≤1.5: 15/31; all paired ratios ≤1.5: 13/31. Not official gate acceptance; incomplete B00 scope. External profile artifacts summarized; no full crash/CI recertification. [Checklist](evidence/cont1074/SCENARIO_CHECKLIST.md), [HEAD](evidence/cont1074/HEAD_COMPARISON.md), [profiles](evidence/cont1074/EXTERNAL_PROFILE.md). No gate promotion.

> **CONT1073: main 6/7, B 0/1; B00–B12 0/13 closed.** Direct canonical frame-to-native cell install, exact order and free/FIFO checks, original immutable frames retained. Bulk exact radix Merkle directory construction and borrowed page serialization with PhysicalAllocation. N4096 HEAD requested 15,284,004→11,519,704 B; 67,169→53,647 allocations; matched median 20.905→19.623 ms. Median ratio ≤1.5: 15/31; all paired ratios ≤1.5: 11/31. Not official gate acceptance; incomplete B00 scope. No wire change or automatic checkpoint. [Checklist](evidence/cont1073/SCENARIO_CHECKLIST.md), [head comparison](evidence/cont1073/HEAD_COMPARISON.md), [measurements](evidence/cont1073/measurements.json). No gate promotion.

> **CONT1072: main 6/7, B 0/1; B00–B12 0/13 closed.** One pinned semantic checkpoint owner, reused compressed birth ranks and exact model/key comparison without duplicate allocation. N4096 HEAD requested 15,997,068→15,284,004 B, matched median 23.989→21.445 ms. Fresh diagnostic median ≤1.5: 14/31; all paired ratios ≤1.5: 11/31. No gate promotion, B00 incomplete. [Checklist](evidence/cont1072/SCENARIO_CHECKLIST.md), [head comparison](evidence/cont1072/HEAD_COMPARISON.md), [measurements](evidence/cont1072/measurements.json). No automatic checkpoint or wire change.

> **CONT1071: main 6/7, B 0/1; B00–B12 0/13 closed.** Stage 2: streamed native checkpoint/B1 recovery, shared exact checkpoint membership and single physical slot validation bitmap. Median ratio ≤1.5: 13/31; all paired ratios ≤1.5: 8/31. Not official gate acceptance; incomplete B00 scope. [Checklist](evidence/cont1071/SCENARIO_CHECKLIST.md), [head comparison](evidence/cont1071/HEAD_COMPARISON.md), [measurements](evidence/cont1071/measurements.json). No automatic checkpoint policy; no gate promotion.

> **CONT1070: main 6/7, B 0/1; B00–B12 0/13 closed.** CFNA v2 normalized COMMIT, scalar DB −49.0%, durability recovery requested 11.57→7.15 MB. Fresh N4096 diagnostic median ≤1.5: 12/31, all pairs 3/31; B07 FAIL. Explicit checkpoint head eliminates replay but reconstructs Physical/semantic basis and increases disk. [Scenario checklist](evidence/cont1070/SCENARIO_CHECKLIST.md), [measurements](evidence/cont1070/measurements.json). No gate promotion.

> **CONT1069: main 6/7, B 0/1; B00–B12 0/13 closed.** Shared immutable receipt and committed descriptor, exact causal verification. N4096 reopen requested 49,468,971→44,959,547 B. Diagnostic median ≤1.5: 10/31, all pairs 3/31; B07 FAIL, no promotion. [Scenario checklist](evidence/cont1069/SCENARIO_CHECKLIST.md), [measurements](evidence/cont1069/measurements.json).

> **CONT1068: main 6/7, B 0/1; B00–B12 0/13 closed.** Shared exact immutable membership (stage2); N4096 reopen requested 52,711,451→49,468,971 B. Diagnostic median ≤1.5: 11/31, all pairs ≤1.5: 4/31; B07 FAIL, no gate promotion. [Scenario checklist](evidence/cont1068/SCENARIO_CHECKLIST.md) and [measurements](evidence/cont1068/measurements.json).

> **CONT1067: main 6/7, B 0/1; B00–B12 0/13 fully closed.** Single exact history effect identity directory and exact-capacity HistoryScratch footprint. 701 PASS / 0 FAIL / 58 SKIP deduplicated observed test results, repeated exact workload oracles. N4096 runtime replay requested bytes 41.91→36.58 MB; history 16.12→10.80 MB; no repeatable latency improvement. Fresh scalar/Γ diagnostic fails B07; no full crash recertification or promotion. [Current measurements](evidence/cont1067/measurements.json).

> **CONT1066: main 6/7, B 0/1; B00–B12 0/13 fully closed.** Exact typed point and client contract compilation reuse; stage2 sealed. No full crash recertification or benchmark promotion. [Current measurements](evidence/cont1066/measurements.json).

> **CONT1064: main 6/7, B 0/1; B00–B12 0/13 fully closed.** immutable HistoryAllocation canonical keys, packed One/Short/Many timeline, insertion/update-only sorted persistent upsert. 596 PASS/0 FAIL/23 SKIP. Current [measurements](evidence/cont1064/measurements.json). No new full crash matrix or benchmark promotion. Historical evidence links refer to previous archives.

> **CONT1063: main 6/7, B 0/1; B00–B12 0/13 fully closed.** Stage 2, canonical pair source validation; allocator-aware COW field write stream; borrowed bulk membership, shared preflight, explicit history scratch. 349 PASS/0 FAIL/9 SKIP; diagnostic only, no new full crash matrix. B07 FAIL, B10 OPEN, other 11 PARTIAL. Current [measurements](evidence/cont1063/measurements.json). Historical evidence links refer to previous archives, not duplicated here.

> **CONT1062: main 6/7, B 0/1; B00–B12 0/13 fully closed.** Field-aware sparse VMF, shared-page ModelFields diff, allocator-aware replay. 297 PASS/0 FAIL/9 SKIP; diagnostic scalar and Γ/Bag workloads, no new full crash suite. B07 FAIL, B10 OPEN, other 11 PARTIAL. Historical evidence links below refer to prior archives and are intentionally excluded from the compact source-only package. Current evidence: [measurements](evidence/cont1062/measurements.json). Read accompanying CONT1062 report/handoff.

> **CONT1055: main 6/7; B 0/1.** Same-epoch historical admission derives Set Γ mass and semantic zero validity from an audited immutable HEAD and exact sparse Carrier edits. No historical semantic checkpoint/ref-index rebuild; flat whole-entity COW extent derivative; allocation phase census in active runtime. B09 remains PARTIAL, full source audit and global model rules remain. See [report](evidence/cont1055/CONT1055_ALLOCATOR_AWARE_HISTORICAL_DERIVATIVE_REPORT_2026-11-26.md). No SQLite gate promotion.

> **CONT1054: main 6/7; B 0/1.** Same-epoch historical readers pin original HEAD and sparse immutable Carrier preimages, use admitted B1 postings for exact typed point reads and stream other queries through the common evaluator. No detached historical Physical/B1 rebuild. Full admission/semantic verification remains eager; no B00–B12 promotion. See [report](evidence/cont1054/CONT1054_SOURCE_BACKED_HISTORY_REPORT_2026-11-26.md).

> **CONT1053: main 6/7; B 0/1.** B00–B12 unchanged, 0/13. Explicit history scratch vs pinned transcript ownership; sparse same-epoch Carrier endpoint eliminates intermediate copied worlds; production still builds full endpoint. Component release A/B only, not SQLite acceptance. See [report](evidence/cont1053/CONT1053_ALLOCATOR_AWARE_HISTORY_REPORT_2026-11-26.md).

> **CONT1052: main 6/7; B 0/1.** F7/7 S3/3 I11/11 P4/4 reconstructed; R2/2 D1/1 unchanged. B00–B12 fixed, no promotion. Flat mixed source-issued semantic derivative and exact same-handle reverse-reference replacement; complex graph/field/rule class remains full validation. Scalar benchmark is diagnostic only; A15 OPEN-BENCHMARK, A16 OPEN-RELEASE. See [report](evidence/cont1052/CONT1052_MIXED_SEMANTIC_DERIVATIVE_REPORT_2026-11-26.md).

> **CONT1051: B 0/1 (measured; fails threshold).** Frozen scalar tranches [contract](../../../tools/cont100_sqlite_gate/B1051_CONTRACT.md), public C reference and AB/BA raw evidence under [cont1051](evidence/cont1051/). Existing B00–B12 remain open/partial; no gate promotion. B1 postings accelerate identity FilterEq; relation-only zero-VMF derives from admitted exact B1 delta. Mixed semantic basis rebuild, inverse/history/reopen and context/WAL fixed overhead remain major blockers. No new index owner, durability weakening, legacy fallback, SQL runtime or format change. See [report](evidence/cont1051/CONT1051_SQLITE_BASELINE_REPORT_2026-11-26.md).

> **CONT1050:** B stays **0/1**. The D prerequisite is now bounded closed. Public probe: `tools/cont100_sqlite_gate/PUBLIC_PROBE.md`; `cfmd` example `cont1050_public_sqlite_probe`, SQLite C reference and `public_probe_abba.py`. Debug smoke N=16, 3 cycles, AB/BA: exact point/final-state/receipt parity. Full matched workload, release profile, failure/retention/watch/Γ parity, scale and ratio still open. No latency acceptance based on this probe.

# B — SQLite ≤ 1.5× acceptance

**Official status: 0/1 (CONT741).** Earlier microbenchmarks are useful but **not** proof for the current default product.

## Available instrumentation / reuse

- `tools/cont100_sqlite_gate`: matched C SQLite vs Rust source-native pair-root gamma/antijoin benchmark; compares output/Bag lists, uses AB/BA alternating order and scopes with/without retained copy. **It tests a specific internal root, not `cfmd::Database`**.
- `tools/rnd99/run_ab.py`, `tools/rnd106/ab_reopen.py`, `tools/rnd118_gate_abba.py`, `tools/rnd135_public_abba.py`, `tools/rnd135_analyze.py`: existing benchmarking scripts. Run/review them, do not invent a third ad-hoc harness.
- Source profiles: `CFMD_PASS653_PROFILE` in `kernel-plan/src/runtime_impl/bundle/revision_prepare.rs` and `bundle/snapshot.rs`; query `relation_state.rs`; `kernel-query/src/maintained_plan` and `factor_program.rs`.
- Existing benchmark-style tests: `pass652_cont24_*gamma*`, `pass652_cont25_*antijoin*`, `rnd108_rooted_100k_performance_gate`, `cont82_durable_steady_insert_benchmark`, `cont75_recover_derive_prepare_publish_benchmark` and query scale tests. They do not automatically count toward global 1/1.

## Mandatory measurement law and closure checklist

- **B00 — OPEN:** freeze a documented **matched workload contract** representative of the *default public* database: data sizes, key distribution, Γ semantics, indexes and schema, client concurrency, WAL sync, encryption, cold/warm and retained history policy. Reject incomparable setup. Record SQLite version and compile flags.
- **B01 — OPEN:** correctness parity before timing: exact returned rows, Bag multiplicity/FIFO, final persistent state, errors and transaction durability, not just aggregate count.
- **B02 — OPEN:** public `cfmd::Database` and `sqlite3` matched harness (no internal `kernel-plan` substitution for global test); identical operation semantics and fsync/transaction settings.
- **B03 — OPEN:** explicit workload classes: singleton/point lookup, filter/order, join/antijoin, insert, update, delete, mixed transaction, history/reopen and exact maintained-delta/Γ where matched SQLite baseline can reproduce semantics; conditionally document classes SQLite cannot express exactly.
- **B04 — OPEN:** sizes + distribution/scaling: at least small/medium/large, steady and burst writes, index-building vs amortized costs, cold/warm cache, long-lived handles/retained copy memory; report absolute time and bytes, not ratio only.
- **B05 — OPEN:** deterministic environment/provenance: CPU, OS/filesystem, power governor, Rust profile, SQLite C flags, page size, journal/WAL/synchronous settings, threads, disk, artifact hash, CPU pin if used.
- **B06 — OPEN:** AB/BA balanced runs, warmup, sufficient repetitions, medians and spread (e.g. p95/bootstrapped CI), smoke failure and outlier rules specified *before* measurement.
- **B07 — OPEN:** define `ratio = CFMD_latency / SQLite_latency` and matched throughput/space rules. Global 1/1 requires ≤1.5 **for each required accepted scenario/aggregate defined in B00**; do not cherry-pick a geometric mean that hides a failing core workload.
- **B08 — OPEN:** retain durable read/write/Recovery overhead, transaction batching and encrypted profile separately; do not claim SQLite parity while disabling safety semantics on CFMD only.
- **B09 — OPEN:** profile the actual failing stage (`prepare`, Γ-DTC, physical root, WAL barriers, runtime publication, query materialization); optimize within one canonical owner; forbid O(N)/O(history-depth) fallback.
- **B10 — OPEN:** regression guard and running-size benchmark suite in CI/on target machine; allow hardware-specific evidence only with explicit scope.
- **B11 — OPEN:** memory and disk amplification, startup/reopen and tail latency documented next to ≤1.5×; separate acceptance if not in normative threshold.
- **B12 — OPEN:** freeze results JSON/TSV + reproducer + exact threshold and implementation commit; global 0/1→1/1 only with audited public workload parity.

**No benchmark was run in the documentation audit.** A plausible optimization is not proof of 1.5×. Preserve every observed per-scenario failure as a tracked blocker with trace, rather than creating unconstrained performance passes.
