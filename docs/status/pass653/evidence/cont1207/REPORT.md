# CONT1207 — persistent nonpositional Rank Cut

Canonical input CONT1206 B; output canonical B. First observed UTC 2026-12-01T08:55:16+00:00, evidence cutoff 2026-12-01T09:15:56.897177+00:00, elapsed 0:20:40.897177. Excludes final packaging. Rust 1.100.0 offline locked; jobs 2 check, jobs 1 test; test debug 0, codegen-units 256, incremental off. Input SHA256 manifest verified (5183 entries). PASS653 6/7; ZDM 13/17; I strict 2/10; H scoped 5/10. No gate promotion.

## Active architecture

`RankCutSupport1207` directly replaces cut recomputation for nonempty-output, non-shared, non-bilateral structural Rank Difference with a single explicit candidate alphabet (including sparse exceptions). One persistent candidate directory retains exact active origin counts and optional stable source-label cutoff. Both sides retain role-local weighted class support keyed by transitive equality bindings; partial projection uses reverse demand postings, full projection direct lookup, unbound uses all demanded keys. Gate and same-role equality consistency are enforced before adding support. Left order-sensitive events and right weight changes coalesce affected demands, candidate presence is maintained separately. Only affected candidate cuts are recounted; no persistent dense rank in cutoff. Ambiguous double saturation is rejected as before. Existing rank select checks exact admissibility of selected tuple. The first derived rank role owns state, not the physical rows; visible equality alone cannot substitute stale support during sharing or cold recovery. Independent decode rebuilds the state from validated roles. Existing full producer remains active for genuinely distinct bilateral/shared/zero-width shapes, and is used as the independent prior producer oracle for the admitted shape, not a fallback when patch fails. The derived renderer remains positional: all emitted classes and bins are rendered from stable cuts. This is intentionally a scoped intermediate architectural cutover, not proof of touched-work bound. No durable byte format changes.

Changed sources (compared all input hashes): `causal_bilateral_difference1138.rs`, `causal_payload_product1130.rs`, `causal_rank_difference1136.rs`, `causal_structural_product1134.rs`, `causal_rank_support1207.rs` (new), `test_parts/rank_difference1136.rs`. No removed source files, no Legacy/vendor changes.

## Exact build evidence

- `check1207a` exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 35.36s; Elapsed (wall clock) time (h:mm:ss or m:ss): 0:35.42; Maximum resident set size (kbytes): 2127044
- `check1207b` exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 34.89s; Elapsed (wall clock) time (h:mm:ss or m:ss): 0:34.92; Maximum resident set size (kbytes): 2130476
- `build1207a` exit 0 — Finished `test` profile [unoptimized] target(s) in 1m 49s; Elapsed (wall clock) time (h:mm:ss or m:ss): 1:49.07; Maximum resident set size (kbytes): 3624724
- `build1207b` exit 0 — Finished `test` profile [unoptimized] target(s) in 3m 33s; Elapsed (wall clock) time (h:mm:ss or m:ss): 3:34.01; Maximum resident set size (kbytes): 3621564

B changes only N4096 test expectation for the conditioned fiber: key zero includes one neutral class in the second role, which the equality gate rejects during contraction. The correct input cardinality is four, not three. A's failed assertion is not a production-correctness pass. No production changes between A and B. 

## Filter ledger

{'A': {'success': 12, 'failed': 2, 'empty': 0, 'passed': 12, 'ignored': 0, 'pending': 0}, 'B': {'success': 3, 'failed': 0, 'empty': 0, 'passed': 3, 'ignored': 0, 'pending': 0}}

- `A-cont1136_rank_large_runtime` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1730 filtered out; finished in 3.63s | WALL=3.63 CPU=3.49 RSS=102632
- `A-cont1136_rank_passthrough` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1730 filtered out; finished in 13.04s | WALL=13.05 CPU=12.82 RSS=80924
- `A-cont1136_rank_transformed` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1730 filtered out; finished in 17.49s | WALL=17.49 CPU=17.29 RSS=82044
- `A-cont1137_sparse_passthrough` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1730 filtered out; finished in 9.39s | WALL=9.39 CPU=9.14 RSS=81136
- `A-cont1137_sparse_transformed` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1730 filtered out; finished in 9.08s | WALL=9.08 CPU=8.82 RSS=81532
- `A-cont1138_bilateral_one` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1730 filtered out; finished in 1.07s | WALL=1.07 CPU=0.99 RSS=76460
- `A-cont1145_aligned_rank_arithmetic_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1730 filtered out; finished in 0.06s | WALL=0.06 CPU=0.05 RSS=15084
- `A-cont1171_reduction_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1730 filtered out; finished in 4.14s | WALL=4.14 CPU=4.00 RSS=106036
- `A-cont1179_shared_rank_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1730 filtered out; finished in 10.00s | WALL=10.00 CPU=9.75 RSS=120780
- `A-cont1185_order_predicate_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1730 filtered out; finished in 4.20s | WALL=4.20 CPU=4.06 RSS=103912
- `A-cont1207_rank_rolling_n4096_directory` exit 143 — no completed summary | WALL=231.34 CPU=130.45 RSS=149740
- `A-cont1207_rank_support_finite` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1730 filtered out; finished in 0.59s | WALL=0.58 CPU=0.56 RSS=46308
- `A-cont1207_rank_support_saturated` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1730 filtered out; finished in 0.00s | WALL=0.01 CPU=0.00 RSS=42956
- `A-cont1207_rank_support_sparse_n4096` exit 101 — test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1730 filtered out; finished in 0.51s | WALL=0.51 CPU=0.47 RSS=73516
- `B-cont1207_rank_support_finite` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1730 filtered out; finished in 0.46s | WALL=0.46 CPU=0.46 RSS=45664
- `B-cont1207_rank_support_saturated` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1730 filtered out; finished in 0.00s | WALL=0.00 CPU=0.00 RSS=43084
- `B-cont1207_rank_support_sparse_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1730 filtered out; finished in 0.75s | WALL=0.75 CPU=0.72 RSS=49552

## Completed and partial work evidence

- `A: test tests::cont1171_reduction_runtime_n4096 ... CONT1171_REDUCTION_N4096 mass=68719476736 groups=64 build_ms=561.800 commit_ms=8.697 native_requested=10203376 PASS`
- `A: CONT1179_SHARED_RANK_N4096 input_mass=68719476736 projected_classes=4096 intersection=16 selected=68585259008->68585324544 build_ms=811.435 commit_ms=1254.039 native_requested=25397032 before=(35781, 68585259008, 1442968, 68585259008) after=(71561, 68585324544, 1443152, 68585324544) PASS`
- `A: test tests::cont1185_order_predicate_runtime_n4096 ... CONT1185_ORDER_N4096 filter=true input_mass=68719476736 selected=34359738368->34376515584 build_ms=633.263 commit_ms=10.646 native_requested=11528584 before=(10240, 34359738368, 491748, 34359738368) after=(20481, 34376515584, 491877, 34376515584) PASS`
- `A: test tests::cont1207_rank_rolling_n4096_directory ... CONT1207_RANK_EDIT mode=0 tx=2607020 ms=45333.596 work=RankSupportWork1207 { builds: 0, patches: 2, source_events: 4, demand_visits: 4, recounts: 4, conditioned_classes: 12, rendered_classes: 4104 }`
- `A: CONT1207_RANK_CAPTURE mode=0 attempt=0 ms=664.849 scan_rows=10249 work=RankSupportWork1207 { builds: 1, patches: 0, source_events: 0, demand_visits: 0, recounts: 4096, conditioned_classes: 10241, rendered_classes: 2051 } persistent_requested=29018728 metadata_requested=5397204 native_requested=14191120`
- `A: test runtime_impl::cont1207_rank_support_finite ... CONT1207_RANK_FINITE checks=1200 PASS`
- `A: test runtime_impl::cont1207_rank_support_saturated ... CONT1207_RANK_SATURATED ambiguous=reject zero_right=survive PASS`
- `B: test runtime_impl::cont1207_rank_support_finite ... CONT1207_RANK_FINITE checks=1200 PASS`
- `B: test runtime_impl::cont1207_rank_support_saturated ... CONT1207_RANK_SATURATED ambiguous=reject zero_right=survive PASS`
- `B: test runtime_impl::cont1207_rank_support_sparse_n4096 ... CONT1207_RANK_N4096 shared=(270, 273) persistent_requested=1664 metadata_requested=7816 native_requested=1944 work=RankSupportWork1207 { builds: 0, patches: 1, source_events: 1, demand_visits: 1, recounts: 1, conditioned_classes: 4, rendered_classes: 0 }`
- `B: CONT1207_RANK_N4096 right=RankSupportWork1207 { builds: 0, patches: 1, source_events: 1, demand_visits: 1, recounts: 1, conditioned_classes: 2, rendered_classes: 0 } PASS`

## Interpretation and outstanding work

Finite oracle 1200 comparisons checks explicit tuple enumeration and the prior full producer, with fresh successor construction and pinned prior state. The saturated test rejects ambiguous double saturation and accepts the zero-right case. N4096 local oracle tests a front insertion that shifts ranks of many existing cutoffs and then removal of a right key; see exact exit above. Counters `conditioned_classes` report the sum of input class counts for each recount, not all visits inside prefix selection/elimination. `rendered_classes` reports emitted class records rendered, not all subsequent dyadic control generation or signed range work. Rolling N4096 tests use three physical relations and a composed left Join. Directory A was manually terminated at the nominal cycle boundary (SIGTERM, recorded as 143); initial capture and one ordinary commit completed, but neither a complete rolling migration nor its recovery was certified. SingleFile and Encrypted were not started. Phases printed before a test exits are partial evidence only. Final B build completed after nominal cutoff; the three local B filters were then rerun. Ordinary HEAD native allocation counters for three inherited workloads must be distinguished from actual new rank path. No controlled ABBA, new process heap probe, complete workspace suite or SQLite comparison. Do not equate sparse cut-state maintenance with complete incremental geometry, aggregate scratch, or production complexity: dense-rank translation, dyadic controls, bilateral and shared exact rank remain. Partial/unbound binding can still touch many demands and per-key count may be large. Resource admission equivalence for restricted schedules not proved. No broad gate promotion.
