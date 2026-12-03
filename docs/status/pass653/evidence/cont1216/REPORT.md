# CONT1216 — Projected typed tree contraction and atomic group certification

Canonical E: D production and integration tests plus one E query-only budget oracle. Input CONT1215 D; all 5204 source hashes matched. Start UTC 2026-12-01T15:35:05+00:00, evidence cutoff 2026-12-01T15:55:15.825656+00:00, elapsed 0:20:10.825656; packaging excluded. Rust 1.100.0 offline locked, check -j2, test -j1, test debug=0, codegen-units=256, incremental=0. 4 GiB cgroup. PASS653 6/7; ZDM 13/17; I strict 2/10; H scoped 5/10. No gate promotion.

## Active #14 cutover

Physical nonempty Group (Count and ExactF64Sum) over a single-consumer tree of at least three Join leaves no longer lowers only the outer binary Join. Safe single-consumer Bag projection/pass before Group is absorbed; Set projection remains a quotient barrier. Each role has a stable leaf ordinal and projected group coordinates, canonical typed separators, persistent local class membership and child-key postings. Original nested pair order is reconstructed from leaf orders, even when oriented at a different role to place the sole measured input at the root. The persistent separator table stores exact natural mass, first original-order witness and raw projected values per projected key. Products enumerate child **group messages**, not logical occurrence tuples. Root also carries exact weighted sum. Update all local classes from signed old/new edits, find affected classes through old/new postings, retract old terms before adding new terms, compare exact separator mass and first witness to propagate changes. Pinned old graph remains unchanged. Child non-root sums unnecessary because the measured input is root. Dormant nonfinite measure only rejects when all children have support. No second physical row owner or old-format adapters.

For fixed local class and child projected groups, the support product is a disjoint Cartesian product of subtree supports; distinct subtree role/coordinate positions are disjoint. Mass is local multiplicity times child masses. Root sum is exact local sum times their masses. Independent earliest witnesses combine into the earliest original left/right leaf tuple within each product; minimum over contributing products gives the representative. Exact group class identity is projected canonical key, raw values are retained from the winning tuple. Signed retraction/addition preserves this partition; only mass/first witness need propagate from unmeasured child. This is a scoped correctness argument, not a universal bound on class-product count, arithmetic limb work, or allocations.

Fresh cold evaluator independently flattens AST, scans leaves, groups canonical local classes, then folds projected messages, retaining only the first witness. It does not read incremental messages or persisted target masses. Explicit finite Join followed by group is the independent oracle; 2048 bootstrap + 2048 signed checks across two associations, four group-coordinate lists (including reordered/repeated coordinates), Count and Sum from each input, with static admission bound checked for finite edits. Cold results checked against explicit finite Join. 32 N4096 profiles (same folded output group) at 68,719,476,736 logical combinations; bootstrap 69,659–81,947 logical units, insertion and earliest representative deletion 18–42 logical units. Pinned old roots checked. These are charged logical work, not CPU instructions/latency.

For selected projected-tree physical plans, initial cardinality-only overestimate no longer redirects to the explicit path. Stage under unchanged 1,048,576 actual graph-work ceiling and existing source cardinality check; budget exceed is a rejection, not an alternate executor. Finite and physical tests retain original assertions. E adds genuinely large distinct group output (64^3 = 262,144) under cap 8192: both bootstrap and incremental patch reject, unchanged pinned root and successful smaller retry. No guard or limit raise. Physical N4096 3 profiles × 3 attempts, eight output groups, 34,334,580,735 initial logical combinations; three target queries (Count, Sum A/C), edits 49/54 coordinates, 3828/4456 bytes, 281/328 lease work. Independent expected values, pinned source, checkpoint, compaction, cold reopen, folded first witness and dormant nonfinite test.

Limits: group message products can be large if projected outputs/classes are large; new persistent witness map retains one witness per contributing class product. Static update admission still conservative and may overreject. Cold fresh evaluator and transient BTreeMap/BTreeSet/exact limb allocations include Global; no cumulative scratch bound or universal output-sensitive guarantee. Rust allocator-specific BTreeMap attempt failed under this toolchain (allocator_ext/btreemap_alloc/AllocatorClone), so cold map uses ordinary BTreeMap. This is explicitly not a memory certification. Arbitrary filter/quotient/shared/compound boundaries and typed crossing/Bag Rank remain. Physical projected output supports acyclic eligible single-consumer joins, not all arbitrary graphs. Existing binary and global contraction remain scoped implementations of the same weighted principle.

## #15 required evidence

No group production modification in CONT1216. New Building revoke fixture uses existing common publisher: reject cumulative over-credit leaves exact budget/graph/debt and source unchanged; Park drops private prefix and revokes lease, returns stale formation, drains FIFO, exact reissue commits on unchanged source, then cold retry and migration reissue verify old/new state. All three profiles PASS. Dedicated annotated object-group fault matrix: before_write/torn_body/torn_root/after_sync/uncertain, 3 profiles, exact source or entire group on cold, explicit original retry, reject shortened/forged retry, second reopen. 15 markers PASS. No grouped historical inverse implementation: current member is value mutation + optional model/cascade and has no exact historical source-handle/lineage authority; simply reusing model complement or relaxing guard is incorrect. Guarded source-issued prefix remains open. Prior Staged FIFO four writers regressed on C; no universal pause bound.

## Exact build exits
- `query-check` exit 101 — error[E0277]: a value of type `Vec<(usize, CanonicalEqKey), NativeAllocation>` cannot be built from an iterator over elements of type `(usize, CanonicalEqKey)`; error[E0277]: a value of type `Vec<(usize, kernel_model::Value), NativeAllocation>` cannot be built from an iterator over elements of type `(usize, kernel_model::Value)`; error[E0277]: a value of type `Vec<(usize, kernel_semantics::CanonicalEqKey), NativeAllocation>` cannot be built from an iterator over elements of type `(usize, kernel_semantics::CanonicalEqKey)`
- `query-test` exit 0 — Finished `test` profile [unoptimized] target(s) in 37.53s; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 408 filtered out; finished in 9.12s; Elapsed (wall clock) time (h:mm:ss or m:ss): 0:46.67; Maximum resident set size (kbytes): 1067272
- `A-build` exit 101 — error[E0658]: use of unstable library feature `allocator_ext`; error[E0277]: the trait bound `NativeAllocation: AllocatorClone` is not satisfied; error[E0277]: the trait bound `NativeAllocation: AllocatorClone` is not satisfied; Elapsed (wall clock) time (h:mm:ss or m:ss): 0:15.51; Maximum resident set size (kbytes): 472912
- `query-testB` exit 101 — error[E0658]: use of unstable library feature `allocator_ext`; error[E0277]: the trait bound `NativeAllocation: AllocatorClone` is not satisfied; error[E0277]: the trait bound `NativeAllocation: AllocatorClone` is not satisfied; Elapsed (wall clock) time (h:mm:ss or m:ss): 0:21.24; Maximum resident set size (kbytes): 675056
- `query-testC` exit 0 — Finished `test` profile [unoptimized] target(s) in 24.51s; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 408 filtered out; finished in 10.36s; Elapsed (wall clock) time (h:mm:ss or m:ss): 0:34.88; Maximum resident set size (kbytes): 1071252
- `build-C` exit 0 — Finished `test` profile [unoptimized] target(s) in 2m 04s; Elapsed (wall clock) time (h:mm:ss or m:ss): 2:04.49; Maximum resident set size (kbytes): 2974596
- `checkfull` exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 52.86s; Elapsed (wall clock) time (h:mm:ss or m:ss): 0:52.89; Maximum resident set size (kbytes): 2209712
- `full-check` exit 143 — Command terminated by signal 15; Elapsed (wall clock) time (h:mm:ss or m:ss): 0:22.42; Maximum resident set size (kbytes): 30292
- `D-build` exit 0 — Finished `test` profile [unoptimized] target(s) in 1m 15s; Elapsed (wall clock) time (h:mm:ss or m:ss): 1:15.56; Maximum resident set size (kbytes): 2958188
- `D-checkfull` exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 34.78s; Elapsed (wall clock) time (h:mm:ss or m:ss): 0:34.80; Maximum resident set size (kbytes): 30372
- `E-query-budget` exit 0 — Finished `test` profile [unoptimized] target(s) in 28.21s; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 409 filtered out; finished in 0.14s; Elapsed (wall clock) time (h:mm:ss or m:ss): 0:28.37; Maximum resident set size (kbytes): 1069792
- `query-all` exit 0 — test result: ok. 388 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 23.55s; WALL=23.72 CPU=31.52 RSS=63472
- `E-query-all` exit 0 — test result: ok. 389 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 18.91s; WALL=18.91 CPU=28.55 RSS=59844

C and D plan test binaries registered selected tests only to fit memory; original test_parts restored byte-for-byte before full type check. E only adds one kernel-query test; identical production to C/D. Query full suite D-equivalent 388 PASS, 21 ignored, no failure; final E full suite 389 PASS, 21 ignored, no failure. Full workspace suite not executed.

## Exact selected test ledger

- `C-group-cont1168_group_cumulative_credit_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 443 filtered out; finished in 0.94s | WALL=0.94 CPU=0.83 RSS=63248
- `C-group-cont1214_mixed_group_crash_matrix` exit 0 — test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 444 filtered out; finished in 0.00s | WALL=0.00 CPU=0.00 RSS=8224
- `C-group-cont1215_cascade_crash_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 443 filtered out; finished in 0.08s | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 443 filtered out; finished in 0.02s | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 443 filtered out; finished in 0.03s | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 443 filtered out; finished in 1.47s | WALL=1.47 CPU=1.09 RSS=61176
- `C-group-cont1215_cascade_group_lease_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 443 filtered out; finished in 0.69s | WALL=0.69 CPU=0.55 RSS=62300
- `C-group-cont1215_cascade_group_storage_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 443 filtered out; finished in 0.28s | WALL=0.28 CPU=0.19 RSS=60376
- `C-group-cont1215_group_fifo_parking_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 443 filtered out; finished in 0.30s | WALL=0.31 CPU=0.29 RSS=66964
- `C-group-cont1215_object_group_lease_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 443 filtered out; finished in 0.40s | WALL=0.40 CPU=0.28 RSS=60176
- `C-group-cont1215_object_group_storage_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 443 filtered out; finished in 0.31s | WALL=0.32 CPU=0.21 RSS=59280
- `C-local-cont1216_tree_group_rolling_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 443 filtered out; finished in 33.10s | WALL=33.10 CPU=32.71 RSS=104568
- `C-physical-cont1213_multiway_global_rolling_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 443 filtered out; finished in 31.14s | WALL=31.14 CPU=30.71 RSS=98656
- `C-physical-cont1214_tree_global_rolling_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 443 filtered out; finished in 32.49s | WALL=32.49 CPU=32.13 RSS=98564
- `C-physical-cont1216_tree_group_rolling_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 443 filtered out; finished in 34.37s | WALL=34.37 CPU=33.54 RSS=105168
- `C-query-cont1105_group_sum_empty_representative_and_generation` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 408 filtered out; finished in 0.00s | WALL=0.00 CPU=0.00 RSS=15248
- `C-query-cont1105_join_fanout_budget_and_fixed_suffix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 408 filtered out; finished in 1.04s | WALL=1.04 CPU=0.82 RSS=46936
- `C-query-cont1105_ordered_graph_all_operator_compositions` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 408 filtered out; finished in 0.48s | WALL=0.48 CPU=0.48 RSS=17572
- `C-query-cont1108_count_join_factorized_work` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 408 filtered out; finished in 0.12s | WALL=0.12 CPU=0.11 RSS=22728
- `C-query-cont1111_group_join_factorized_work` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 408 filtered out; finished in 0.34s | WALL=0.34 CPU=0.31 RSS=25512
- `C-query-cont1111_two_sided_projected_group_join` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 408 filtered out; finished in 0.20s | WALL=0.20 CPU=0.18 RSS=25308
- `C-query-cont1212_weighted_sum_join_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 408 filtered out; finished in 0.42s | WALL=0.42 CPU=0.35 RSS=26748
- `C-query-cont1213_multiway_global_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 408 filtered out; finished in 1.37s | WALL=1.37 CPU=1.32 RSS=26864
- `C-query-cont1214_tree_global_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 408 filtered out; finished in 1.70s | WALL=1.69 CPU=1.65 RSS=28816
- `D-alloc-cont1216_tree_group_rolling_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 446 filtered out; finished in 32.00s | WALL=32.00 CPU=31.62 RSS=104676
- `D-group-cont1215_object_group_lease_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 446 filtered out; finished in 0.32s | WALL=0.32 CPU=0.23 RSS=60660
- `D-group-cont1215_object_group_storage_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 446 filtered out; finished in 0.17s | WALL=0.17 CPU=0.10 RSS=60004
- `D-group-cont1216_group_building_revocation_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 446 filtered out; finished in 0.97s | WALL=0.98 CPU=0.88 RSS=64188
- `D-group-cont1216_object_crash_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 446 filtered out; finished in 0.02s | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 446 filtered out; finished in 0.02s | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 446 filtered out; finished in 0.03s | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 446 filtered out; finished in 1.05s | WALL=1.05 CPU=0.68 RSS=59920
- `D-new-cont1216_group_building_revocation_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 446 filtered out; finished in 1.04s | WALL=1.04 CPU=0.97 RSS=64412
- `D-new-cont1216_object_crash_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 446 filtered out; finished in 0.02s | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 446 filtered out; finished in 0.02s | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 446 filtered out; finished in 0.02s | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 446 filtered out; finished in 0.97s | WALL=0.97 CPU=0.68 RSS=59344
- `D-physical-cont1216_tree_group_rolling_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 446 filtered out; finished in 31.89s | WALL=31.90 CPU=31.43 RSS=104476
- `D-rank-cont1172_compound_rank_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 446 filtered out; finished in 20.68s | WALL=20.68 CPU=20.41 RSS=102592
- `D-rank-cont1179_shared_rank_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 446 filtered out; finished in 73.33s | WALL=73.33 CPU=69.90 RSS=72112
- `D-rank-cont1179_shared_rank_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 446 filtered out; finished in 10.85s | WALL=10.85 CPU=10.68 RSS=105984
- `D-reduction-cont1171_reduction_crash_matrix` exit 143 — Command terminated by signal 15 | WALL=331.40 CPU=320.58 RSS=77664

Reduction matrix candidate D: 14/15 verified markers, exit 143. Incomplete, no claim of unobserved modes; terminated at this cycle cutoff if exit 143/124. No per-marker timeout adjustment.
- CONT1171_REDUCTION_CRASH mode=0 point=extent_reserved PASS
- CONT1171_REDUCTION_CRASH mode=0 point=extent_staged PASS
- CONT1171_REDUCTION_CRASH mode=0 point=before_prepare PASS
- CONT1171_REDUCTION_CRASH mode=0 point=after_prepare PASS
- CONT1171_REDUCTION_CRASH mode=0 point=after_commit PASS
- CONT1171_REDUCTION_CRASH mode=1 point=extent_reserved PASS
- CONT1171_REDUCTION_CRASH mode=1 point=extent_staged PASS
- CONT1171_REDUCTION_CRASH mode=1 point=before_prepare PASS
- CONT1171_REDUCTION_CRASH mode=1 point=after_prepare PASS
- CONT1171_REDUCTION_CRASH mode=1 point=after_commit PASS
- CONT1171_REDUCTION_CRASH mode=2 point=extent_reserved PASS
- CONT1171_REDUCTION_CRASH mode=2 point=extent_staged PASS
- CONT1171_REDUCTION_CRASH mode=2 point=before_prepare PASS
- CONT1171_REDUCTION_CRASH mode=2 point=after_prepare PASS

## Selected physical evidence

- test tests::cont1216_tree_group_rolling_n4096 ... CONT1216_TREE_GROUP_EDIT mode=0 attempt=0 coordinates=49 bytes=3828 work=281
- CONT1216_TREE_GROUP_EDIT mode=0 attempt=1 coordinates=54 bytes=4456 work=328
- CONT1216_TREE_GROUP_ROLLING mode=0 n=4096 mass=34334580735 groups=8 attempts=3 ms=12563.544 PASS
- CONT1216_TREE_GROUP_EDIT mode=1 attempt=0 coordinates=49 bytes=3828 work=281
- CONT1216_TREE_GROUP_EDIT mode=1 attempt=1 coordinates=54 bytes=4456 work=328
- CONT1216_TREE_GROUP_ROLLING mode=1 n=4096 mass=34334580735 groups=8 attempts=3 ms=7187.242 PASS
- CONT1216_TREE_GROUP_EDIT mode=2 attempt=0 coordinates=49 bytes=3828 work=281
- CONT1216_TREE_GROUP_EDIT mode=2 attempt=1 coordinates=54 bytes=4456 work=328
- CONT1216_TREE_GROUP_ROLLING mode=2 n=4096 mass=34334580735 groups=8 attempts=3 ms=9378.319 PASS
- test tests::cont1216_group_building_revocation_matrix ... CONT1216_BUILDING_REVOCATION mode=0 exact_prefix_refund=true reissue=true PASS
- CONT1216_BUILDING_REVOCATION mode=1 exact_prefix_refund=true reissue=true PASS
- CONT1216_BUILDING_REVOCATION mode=2 exact_prefix_refund=true reissue=true PASS
- CONT1216_OBJECT_CRASH mode=0 point=before_write committed=false PASS
- CONT1216_OBJECT_CRASH mode=0 point=torn_body committed=false PASS
- CONT1216_OBJECT_CRASH mode=0 point=torn_root committed=false PASS
- CONT1216_OBJECT_CRASH mode=0 point=after_sync committed=true PASS
- CONT1216_OBJECT_CRASH mode=0 point=uncertain committed=true PASS
- CONT1216_OBJECT_CRASH mode=1 point=before_write committed=false PASS
- CONT1216_OBJECT_CRASH mode=1 point=torn_body committed=false PASS
- CONT1216_OBJECT_CRASH mode=1 point=torn_root committed=false PASS
- CONT1216_OBJECT_CRASH mode=1 point=after_sync committed=true PASS
- CONT1216_OBJECT_CRASH mode=1 point=uncertain committed=true PASS
- CONT1216_OBJECT_CRASH mode=2 point=before_write committed=false PASS
- CONT1216_OBJECT_CRASH mode=2 point=torn_body committed=false PASS
- CONT1216_OBJECT_CRASH mode=2 point=torn_root committed=false PASS
- CONT1216_OBJECT_CRASH mode=2 point=after_sync committed=true PASS
- CONT1216_OBJECT_CRASH mode=2 point=uncertain committed=true PASS
- CONT1179_SHARED_RANK_N4096 input_mass=68719476736 projected_classes=4096 intersection=16 selected=68585259008->68585324544 build_ms=940.375 commit_ms=1269.304 native_requested=25346488 before=(35781, 68585259008, 1442968, 68585259008) after=(71561, 68585324544, 1443152, 68585324544) PASS
- test tests::cont1179_shared_rank_migration_matrix ... CONT1179_SHARED_RANK mode=0 roots=10 attempts=3 PASS
- CONT1179_SHARED_RANK mode=1 roots=10 attempts=3 PASS
- CONT1179_SHARED_RANK mode=2 roots=10 attempts=3 PASS
- test tests::cont1172_compound_rank_n4096 ... CONT1172_RANK_N4096 left_mass=8192 cancelled=4096 survivors=4096 groups=32 build_ms=989.485 commit_ms=3997.798 native_requested=19072144 PASS

## Source scope

Changed:
- crates/kernel-plan/src/direct_relation_root.rs
- crates/kernel-plan/src/test_parts/cont1168_relation_group.rs
- crates/kernel-plan/src/test_parts/cont1171_native_reduction.rs
- crates/kernel-plan/src/test_parts/parallel_ingress_i0018.rs
- crates/kernel-query/src/differential_program/ordered_occurrence1105.rs
- crates/kernel-query/src/parts/relational_tests.rs
- crates/kernel-query/src/rel_eval.rs

Added:
- crates/kernel-query/src/differential_program/tree_group1216.rs
- crates/kernel-query/src/rel_eval_group1216.rs

Removed: none. Legacy/vendor unchanged.

low 0
high 0
max 43242
oom 0
oom_kill 0
oom_group_kill 0

## Next

Close required quotient/filter/shared/compound and crossing/Bag Rank; aggregate scratch/work admission. Grouped historical inverse and guarded source-issued prefixes; integrated Q/I/H and bounded writer pause. Do not spend cycles on optional extensions. No gate promotion.
