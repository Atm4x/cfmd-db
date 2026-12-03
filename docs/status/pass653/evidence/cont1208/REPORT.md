# CONT1208 — key-local nonpositional Rank geometry

Canonical input CONT1207 B. First observed UTC 2026-12-01T09:22:40+00:00, evidence cutoff 2026-12-01T09:42:39.729227+00:00, elapsed 0:19:59.729227. Excludes final packaging. Rust 1.100.0 offline locked. Input archive and working source verified against all 5186 SHA256 entries. PASS653 6/7; ZDM 13/17; I strict 2/10; H scoped 5/10. No broad gate promotion.

## Active cutover

For non-sparse, non-shared Rank Difference, the compiler admits key-local geometry only if every live left axis can determine every retained semantic key column and has its activation bit linked to the left gate via certified equality edges. This is a static graph condition, not an observed accidental functional dependency. The admitted compiler emits no RankBin roles. RankSlice retains exact source order labels, compares each row against its key's stable cutoff (-1, 0, +1), and appends the comparison trit. RankClass emits a unique semantic key with a constant control identity; fixed-size RankGuard relations enforce lexicographic >=, with exactly one neutral row. Other query shapes retain their existing distinct native geometry, not an error fallback. Old source/durable plan compatibility is not provided. Scan checkpoint codec is unchanged; derived shape is changed. The first slice owns RankCutSupport1207. Exact source row changes and cutoff interval changes update only affected slice rows, visiting the successor key's class postings and seeking the inclusive interval between old/new cutoff (or prefix when a cutoff appears/disappears). Candidate presence differences patch the ordered semantic class map. Guards share roots. All source-labelled slices are protected against equality-only sharing and cold decode reuse, and the active TreeRole projected support uses its existing source-issued sparse patch for the new slice/map. Cold reconstruction remains independent. No second persistent physical owner, no SQL fallback, no factor-limit increase, no Legacy/vendor changes.

The original two-column CONT1207 physical rolling fixture does not meet the full-key binding criterion: the second axis only determines the join column. It remains unchanged in scope; new one-column join-key variants use the fully-bound path with independent qualified coordinate/history oracles, and assert absence of RankBin. Finite role oracle compares patch versus fresh reconstruction and explicit FIFO tuple cancellation; N4096 oracle tests a right debt removal and a front insertion. Only completed exit-0 nonempty test filters are certified. The class posting traversal in a changed fiber can still be large; global graph contraction and signed census may dominate. No universal end-to-end bound.

## Scope

Changed: ['crates/kernel-plan/src/test_parts/rank_difference1136.rs', 'crates/kernel-plan/src/runtime_impl/causal_tree_rank1131.rs', 'crates/kernel-plan/src/runtime_impl/causal_structural_product1134.rs', 'crates/kernel-plan/src/runtime_impl/causal_rank_support1207.rs', 'crates/kernel-plan/src/runtime_impl/causal_rank_difference1136.rs', 'crates/kernel-plan/src/runtime_impl/causal_payload_product1130.rs', 'crates/kernel-query/src/structural_product1134.rs']

Added: ['crates/kernel-plan/src/runtime_impl/causal_rank_local1208.rs']

Removed: []

## Build evidence

- `check1208a` exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 48.76s; Elapsed (wall clock) time (h:mm:ss or m:ss): 0:48.79; Maximum resident set size (kbytes): 2133836
- `build1208a` exit 143 — Elapsed (wall clock) time (h:mm:ss or m:ss): 1:27.99; Maximum resident set size (kbytes): 1065320
- `build1208b` exit 101 — Elapsed (wall clock) time (h:mm:ss or m:ss): 1:55.28; Maximum resident set size (kbytes): 3623488
- `build1208c` exit 101 — Elapsed (wall clock) time (h:mm:ss or m:ss): 2:08.75; Maximum resident set size (kbytes): 3623112
- `build1208d` exit 0 — Finished `test` profile [unoptimized] target(s) in 38.46s; Elapsed (wall clock) time (h:mm:ss or m:ss): 0:38.49; Maximum resident set size (kbytes): 1842680
- `check1208final` exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 48.11s; Elapsed (wall clock) time (h:mm:ss or m:ss): 0:48.13; Maximum resident set size (kbytes): 2140516

A type-check completed before the final gate/single-neutral, sharing and TreeRole patch changes; A test build interrupted to integrate those changes. B full test build killed by cgroup OOM. C retried the same final source using two CPU affinity and 512 codegen units, and also failed with cgroup OOM. D temporarily excluded only the top-level integration module `#[cfg(test)] mod tests;` in lib.rs, leaving all runtime unit tests and production code identical. D compiled successfully with 256 codegen units and ran the listed runtime filters. The original lib.rs was restored byte-for-byte before the final full-harness type check and packaging. D is not a full integration build. None of the four physical rolling profiles was executed on CONT1208; no new crash/recovery result. No test result inherited from previous CONT or from a partial build.

## Filter ledger

{'success': 8, 'failed': 0, 'empty': 0, 'pending': 0, 'passed': 8, 'ignored': 0}

- `d-cont1136_rank_dyadic_cover` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 381 filtered out; finished in 3.43s | WALL=3.43 CPU=3.40 RSS=8176
- `d-cont1145_aligned_rank_arithmetic_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 381 filtered out; finished in 0.06s | WALL=0.06 CPU=0.05 RSS=8912
- `d-cont1179_exact_wide_rank_and_support_budget` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 381 filtered out; finished in 0.09s | WALL=0.09 CPU=0.08 RSS=29872
- `d-cont1207_rank_support_finite` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 381 filtered out; finished in 0.54s | WALL=0.53 CPU=0.53 RSS=28224
- `d-cont1207_rank_support_saturated` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 381 filtered out; finished in 0.00s | WALL=0.00 CPU=0.00 RSS=27364
- `d-cont1207_rank_support_sparse_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 381 filtered out; finished in 0.84s | WALL=0.84 CPU=0.83 RSS=38904
- `d-cont1208_rank_local_finite` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 381 filtered out; finished in 0.35s | WALL=0.36 CPU=0.35 RSS=28764
- `d-cont1208_rank_local_sparse_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 381 filtered out; finished in 1.50s | WALL=1.50 CPU=1.48 RSS=46968

## Completed / partial observations

- `d-cont1207_rank_support_finite: test runtime_impl::cont1207_rank_support_finite ... CONT1207_RANK_FINITE checks=1200 PASS`
- `d-cont1207_rank_support_saturated: test runtime_impl::cont1207_rank_support_saturated ... CONT1207_RANK_SATURATED ambiguous=reject zero_right=survive PASS`
- `d-cont1207_rank_support_sparse_n4096: test runtime_impl::cont1207_rank_support_sparse_n4096 ... CONT1207_RANK_N4096 shared=(270, 273) persistent_requested=1664 metadata_requested=7816 native_requested=1944 work=RankSupportWork1207 { builds: 0, patches: 1, source_events: 1, demand_visits: 1, recounts: 1, conditioned_classes: 4, rendered_classes: 0, local_slice_rows1208: 0, local_interval_labels1208: 0, local_postings1208: 0, local_map_changes1208: 0 }`
- `d-cont1207_rank_support_sparse_n4096: CONT1207_RANK_N4096 right=RankSupportWork1207 { builds: 0, patches: 1, source_events: 1, demand_visits: 1, recounts: 1, conditioned_classes: 2, rendered_classes: 0, local_slice_rows1208: 0, local_interval_labels1208: 0, local_postings1208: 0, local_map_changes1208: 0 } PASS`
- `d-cont1208_rank_local_finite: test runtime_impl::cont1208_rank_local_finite ... CONT1208_RANK_LOCAL_FINITE checks=480 PASS`
- `d-cont1208_rank_local_sparse_n4096: test runtime_impl::cont1208_rank_local_sparse_n4096 ... CONT1208_RANK_LOCAL_N4096 work=RankSupportWork1207 { builds: 0, patches: 1, source_events: 1, demand_visits: 1, recounts: 1, conditioned_classes: 4, rendered_classes: 0, local_slice_rows1208: 3, local_interval_labels1208: 3, local_postings1208: 4, local_map_changes1208: 0 } persistent_requested=8512 metadata_requested=520 native_requested=152 PASS`
- `d-cont1208_rank_local_sparse_n4096: CONT1208_RANK_LOCAL_N4096 front_insert=RankSupportWork1207 { builds: 0, patches: 1, source_events: 1, demand_visits: 1, recounts: 1, conditioned_classes: 5, rendered_classes: 0, local_slice_rows1208: 1, local_interval_labels1208: 0, local_postings1208: 0, local_map_changes1208: 0 } PASS`

## Limits and next cutover

Do not promote this scoped local renderer into a general nonpositional Rank geometry claim. Partial-bound and unbound axes, sparse exceptions, bilateral/shared exact paths, global graph preparation/contraction and signed census remain. Need a stable identity for nonlocal interval/control factors, preserving exact semantic key association and deterministic cold reconstruction (not positional IDs or digest-only equality). Generalize key-local comparisons where bindings permit; design output-conditioned nonlocal ordered intervals with exact boundary identities and sparse changes, no second persistent row owner. Profiling end-to-end on original rolling fixture remains required. Finish incomplete profiles and crash regressions on canonical source. Measure source-issued patch, signed census, qualified address, durable publication, independent oracle separately, and total scratch including Global. No controlled ABBA, complete workspace suite, or SQLite comparison claimed. Full #14 acceptance retained.
