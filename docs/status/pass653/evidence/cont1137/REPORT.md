# CONT1137 — sparse exception Difference and fixed-variable elimination

UTC measured start 2026-11-29T04:50:31+00:00; package 2026-11-29T05:09:51.976831+00:00; elapsed 0:19:20.976831.

Baseline CONT1136. Rust 1.100.0 offline locked. MAIN canonical source, no cumulative patch.

Extended product-left Difference for independent multi-origin I64Exact output classes when right projected class domain is bounded by one structural role. Enumerate only right-side candidates. Ignore nonmatching classes; fully canceled classes have no live map state; partially canceled classes retain exact first survivor via capped prefix counts. The default class state accepts the full left prefix domain. Sparse deterministic exception trie uses disjoint dyadic complements over local value alphabets; its terminal state selects the existing rank-cut guards. Only original Scan axes are serialized; derived controls reconstructed by the same owner. CFJP1136 remains the wire format because the physical history framing is unchanged. No old decoder, SQL fallback, or extra runtime state owner.

Storage of trie and symbol factors is O(sum_i A_i log(A_i+1) + C sum_i log(A_i+1)) for local alphabet sizes A_i and C right-side candidate classes. Rank-cut guard storage remains input/candidate bounded. No full class Cartesian dictionary is stored. Sparse factor elimination and signed quotient may still take Cartesian work or materialize large intermediate factors. General bilateral independent product Difference remains open. Two saturated counts still reject.

Fixed-variable elimination restricts all tables on constants implied by singleton tables and constant columns before building sparse factors. Repeated variables are checked, retained support variables are not fixed. Scalar-only factors are folded with the same capped sum-product arithmetic. Weighted visitor now certifies single-output-class signed runs and jumps over lexicographic intervals with constant projected payload, including deterministic trailing control axes.

## Actual checks (v3 final build; v1/v2 separately named)
- all-targets: exit 0
- baseline-check: exit 0
- check-sparse: exit 0
- check: exit 0
- cont1137_graph_fixed_variables_oracle: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1255 filtered out; finished in 0.09s
- cont1137_sparse_exception_trie_oracle: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1255 filtered out; finished in 0.09s
- final-large: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1255 filtered out; finished in 3.27s
- final-oracle: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1255 filtered out; finished in 0.13s
- final-passthrough: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1255 filtered out; finished in 23.85s
- final-transformed: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1255 filtered out; finished in 25.15s
- final-trie: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1255 filtered out; finished in 0.08s
- first-passthrough: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1255 filtered out; finished in 15.37s
- kernel-query: exit 0; test result: ok. 383 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 12.70s
- prior-crash: exit 143
- prior-large: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1255 filtered out; finished in 3.77s
- prior-one: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1255 filtered out; finished in 36.37s
- prior-profile-print: exit 0
- prior-profile-record: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1255 filtered out; finished in 6.80s
- prior-transformed: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1255 filtered out; finished in 391.94s
- reg-cycle: exit 0; test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 1249 filtered out; finished in 56.01s
- reg-negative: exit 0; test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 1251 filtered out; finished in 16.48s
- reg-structural: exit 0; test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 1251 filtered out; finished in 89.24s
- reg-tree: exit 0; test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 1245 filtered out; finished in 75.08s
- reg-union: exit 0; test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 1250 filtered out; finished in 11.53s
- sparse-profile-print: exit 0
- sparse-profile-record: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1255 filtered out; finished in 5.98s
- sparse-strace: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1255 filtered out; finished in 3.68s
- test-build: exit 0
- test-build2: exit 0
- test-build3: exit 0
- v3-all-targets: exit 0
- v3-crash: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1256 filtered out; finished in 197.78s
- v3-domains: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1256 filtered out; finished in 4.91s
- v3-large: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1256 filtered out; finished in 4.96s
- v3-oracle: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1256 filtered out; finished in 0.09s
- v3-passthrough: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1256 filtered out; finished in 117.11s
- v3-prior-large: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1256 filtered out; finished in 6.40s
- v3-profile-print: exit 0
- v3-profile-record: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1256 filtered out; finished in 10.97s
- v3-reg-cont1131_tree_signed_fifo_oracle: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1256 filtered out; finished in 11.32s
- v3-reg-cont1134_structural_large_runtime: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1256 filtered out; finished in 8.54s
- v3-reg-cont1135_anti_large_runtime: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1256 filtered out; finished in 5.38s
- v3-reg-cont1135_difference_exact_prefix_and_saturation: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1256 filtered out; finished in 0.01s
- v3-reg-oracle: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1256 filtered out; finished in 6.27s
- v3-sparse-profile-print: exit 0
- v3-sparse-profile-record: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1256 filtered out; finished in 7.49s
- v3-transformed: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1256 filtered out; finished in 180.86s
- v3-trie: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1256 filtered out; finished in 0.09s

v3-passthrough: 6 reported configurations/boundaries; exit 0
test tests::cont1137_sparse_passthrough ... CONT1137_RANK_RUNTIME sparse=true mode=0 staged=false passthrough=true PASS
CONT1137_RANK_RUNTIME sparse=true mode=0 staged=true passthrough=true PASS
CONT1137_RANK_RUNTIME sparse=true mode=1 staged=false passthrough=true PASS
CONT1137_RANK_RUNTIME sparse=true mode=1 staged=true passthrough=true PASS
CONT1137_RANK_RUNTIME sparse=true mode=2 staged=false passthrough=true PASS
CONT1137_RANK_RUNTIME sparse=true mode=2 staged=true passthrough=true PASS

v3-transformed: 6 reported configurations/boundaries; exit 0
test tests::cont1137_sparse_transformed ... CONT1137_RANK_RUNTIME sparse=true mode=0 staged=false passthrough=false PASS
CONT1137_RANK_RUNTIME sparse=true mode=0 staged=true passthrough=false PASS
CONT1137_RANK_RUNTIME sparse=true mode=1 staged=false passthrough=false PASS
CONT1137_RANK_RUNTIME sparse=true mode=1 staged=true passthrough=false PASS
CONT1137_RANK_RUNTIME sparse=true mode=2 staged=false passthrough=false PASS
CONT1137_RANK_RUNTIME sparse=true mode=2 staged=true passthrough=false PASS

v3-crash: 15 reported configurations/boundaries; exit 0
CONT1137_RANK_CRASH sparse=true mode=0 point=extent_reserved PASS
CONT1137_RANK_CRASH sparse=true mode=0 point=extent_staged PASS
CONT1137_RANK_CRASH sparse=true mode=0 point=before_prepare PASS
CONT1137_RANK_CRASH sparse=true mode=0 point=after_prepare PASS
CONT1137_RANK_CRASH sparse=true mode=0 point=after_commit PASS
CONT1137_RANK_CRASH sparse=true mode=1 point=extent_reserved PASS
CONT1137_RANK_CRASH sparse=true mode=1 point=extent_staged PASS
CONT1137_RANK_CRASH sparse=true mode=1 point=before_prepare PASS
CONT1137_RANK_CRASH sparse=true mode=1 point=after_prepare PASS
CONT1137_RANK_CRASH sparse=true mode=1 point=after_commit PASS
CONT1137_RANK_CRASH sparse=true mode=2 point=extent_reserved PASS
CONT1137_RANK_CRASH sparse=true mode=2 point=extent_staged PASS
CONT1137_RANK_CRASH sparse=true mode=2 point=before_prepare PASS
CONT1137_RANK_CRASH sparse=true mode=2 point=after_prepare PASS
CONT1137_RANK_CRASH sparse=true mode=2 point=after_commit PASS

prior-transformed: 6 reported configurations/boundaries; exit 0
test tests::cont1136_rank_transformed ... CONT1137_RANK_RUNTIME sparse=false mode=0 staged=false passthrough=false PASS
CONT1137_RANK_RUNTIME sparse=false mode=0 staged=true passthrough=false PASS
CONT1137_RANK_RUNTIME sparse=false mode=1 staged=false passthrough=false PASS
CONT1137_RANK_RUNTIME sparse=false mode=1 staged=true passthrough=false PASS
CONT1137_RANK_RUNTIME sparse=false mode=2 staged=false passthrough=false PASS
CONT1137_RANK_RUNTIME sparse=false mode=2 staged=true passthrough=false PASS

prior-crash: 4 reported configurations/boundaries; exit 143
CONT1137_RANK_CRASH sparse=false mode=0 point=extent_reserved PASS
CONT1137_RANK_CRASH sparse=false mode=0 point=extent_staged PASS
CONT1137_RANK_CRASH sparse=false mode=0 point=before_prepare PASS
CONT1137_RANK_CRASH sparse=false mode=0 point=after_prepare PASS

## Large N4096 and profiles
v3-large:
test tests::cont1137_sparse_large_runtime ... CONT1137_SPARSE_LARGE before=(20505, 12582912, 590176, 12582912) after=(38979, 15728640, 590248, 15728640) cancelled=1048576 births=3145728 ranges=1
v3-prior-large:
test tests::cont1136_rank_large_runtime ... CONT1136_RANK_LARGE before=(24584, 0, 786784, 0) after=(45096, 12578815, 786856, 12578815) cancelled=4198401 births=12578815 ranges=1
v3-profile-print:
total runtime: 10.97s.
calls to allocation functions: 929829 (84745/s)
temporary memory allocations: 43839 (3995/s)
peak heap memory consumption: 22.40M
peak RSS (including heaptrack overhead): 105.96M
v3-sparse-profile-print:
total runtime: 7.50s.
calls to allocation functions: 854308 (113983/s)
temporary memory allocations: 62764 (8374/s)
peak heap memory consumption: 17.57M
peak RSS (including heaptrack overhead): 100.78M
v3-trie:
test runtime_impl::cont1137_sparse_exception_trie_oracle ... CONT1137_TRIE checked=8192 domain=16777216 exceptions=4096 transitions=57345
v3-oracle:
test runtime_impl::cont1137_graph_fixed_variables_oracle ... CONT1137_GRAPH_FIXED oracle=6000 count_and_support PASS

Allocation counters are comparable for the previous N4096 test with CONT1136 (978501 allocations; 40694 temporary; 22.40M peak heap); timings are not isolated A/B. Native allocator for retained class/cut/symbol/transition vectors; metadata allocator for sparse keys. Standard BTreeMap nodes, scratch outer vectors and Arc control blocks still Global. No release SQLite matrix run. No complete workspace test suite. PASS653 6/7 and zero downtime 13/17 unchanged.

Repro: cargo test --offline --locked -p kernel-plan --lib --features allocation-probe cont1137 -- --nocapture --test-threads=1; cargo check --offline --locked --workspace --all-targets.
