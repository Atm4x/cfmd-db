# CONT1139 — lookup symbol quotient and forced equality propagation

UTC first inspected 2026-11-29T13:03:59+00:00; package 2026-11-29T13:24:34.970402+00:00; elapsed 0:20:35.970402. Rust 1.100.0 offline locked. MAIN directly modifies canonical sources.

## Cutover
Minimize deterministic suffix states by bottom-up exact interning and coalesce equal adjacent transitions into disjoint dyadic runs. Only referenced dyadic nodes are emitted. For unmatched bilateral projections, intern each alphabet value's exact set of observable ancestor nodes. The compiler annotates derived B1 axes with symbol class IDs rather than forcing raw payload equality variables into the graph. Retain original values for output. Exact set equality guarantees identical successor for every current state. Distinct node sets can still have equivalent transitions; this is not a minimal alphabet in general. V1 (suffix minimization alone) did not solve N4096; stopped at 211.80s. V2 removes raw payload from lookup equality graph, N4096 PASS 12.12s. V5 additionally propagates forced equality assignments until fixed point with incidence worklist, and skips rank calls for provably unique compatible coordinates. N4096 PASS 8.51s. Not isolated A/B timings.

The new lookup oracle checks 105000 labels + 4096 values, repeated suffix case with two symbol classes and four transitions; duplicate keys rejected. Bilateral oracle 4000 scenarios / 12053 coordinates. Graph count/support oracle 6000. V5 12 migration configurations and 15 crash boundaries passed with compiler admitting structural operands; the final source reinstates the original direct-Scan guard to reject unverified structural operands. Structural experiment included inactive hidden roles in local signature and neutral signature binding. Its end-to-end case did not complete during budget; candidate query/compiler and test saved in raw evidence. No claim of structural bilateral support. CFJP1136 framing unchanged. Worst-case signature interactions still Cartesian; no universal work bound.

## Executed checks (exact statuses, version scoped)
- all-targets: exit 0
- check: exit 0
- check2: exit 0
- check3: exit 0
- check4: exit 101
- check5: exit 0
- final-all-targets: exit 0
- final-cont1137_graph_fixed_variables_oracle: exit 0; test runtime_impl::cont1137_graph_fixed_variables_oracle ... CONT1137_GRAPH_FIXED oracle=6000 count_and_support PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1267 filtered out; finished in 0.04s
- final-cont1138_bilateral_signature_oracle: exit 0; test runtime_impl::cont1138_bilateral_signature_oracle ... CONT1138_SIGNATURE_ORACLE scenarios=4000 checked=12053 survived=10803 large_classes=16777216 exception_classes=4194304 signatures=1 | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1267 filtered out; finished in 1.36s
- final-cont1138_unaligned_large_runtime: exit 0; test tests::cont1138_unaligned_large_runtime ... CONT1138_BILATERAL_LARGE unaligned=true before=(20522, 12582912, 590176, 12582912) after=(39000, 15728640, 590248, 15728640) births=3145728 ranges=1 | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1267 filtered out; finished in 8.96s
- final-cont1139_lookup_quotient_oracle: exit 0; test runtime_impl::cont1139_lookup_quotient_oracle ... CONT1139_LOOKUP oracle=105000 large_keys=4096 symbol_classes=2 transitions=4 | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1267 filtered out; finished in 0.30s
- final-test-build: exit 0
- kernel-query: exit 0; test result: ok. 383 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 5.82s
- profile-print: exit 0
- profile-record: exit 0; test tests::cont1138_unaligned_large_runtime ... CONT1138_BILATERAL_LARGE unaligned=true before=(20522, 12582912, 590176, 12582912) after=(39000, 15728640, 590248, 15728640) births=3145728 ranges=1 | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1271 filtered out; finished in 22.10s
- strace: exit 0; CONT1138_BILATERAL_LARGE unaligned=true before=(20522, 12582912, 590176, 12582912) after=(39000, 15728640, 590248, 15728640) births=3145728 ranges=1 | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1271 filtered out; finished in 10.94s
- test-build: exit 0
- test-build2: exit 0
- test-build3: exit 0
- test-build4: exit 101
- test-build5: exit 0
- v1-oracle: exit 0; test runtime_impl::cont1138_bilateral_signature_oracle ... CONT1138_SIGNATURE_ORACLE scenarios=4000 checked=12053 survived=10803 large_classes=16777216 exception_classes=4194304 signatures=1 | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1266 filtered out; finished in 0.91s
- v1-trie: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1266 filtered out; finished in 0.04s
- v1-unaligned-crash: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1266 filtered out; finished in 90.93s
- v1-unaligned-large: exit 143
- v1-unaligned-passthrough: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1266 filtered out; finished in 43.30s
- v1-unaligned-transformed: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1266 filtered out; finished in 61.06s
- v2-aligned-large: exit 0; test tests::cont1138_bilateral_large_runtime ... CONT1138_BILATERAL_LARGE unaligned=false before=(20503, 12582912, 590176, 12582912) after=(38958, 15728640, 590248, 15728640) births=3145728 ranges=1 | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1266 filtered out; finished in 8.23s
- v2-oracle: exit 0; test runtime_impl::cont1138_bilateral_signature_oracle ... CONT1138_SIGNATURE_ORACLE scenarios=4000 checked=12053 survived=10803 large_classes=16777216 exception_classes=4194304 signatures=1 | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1266 filtered out; finished in 1.18s
- v2-unaligned-crash: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1266 filtered out; finished in 88.97s
- v2-unaligned-large: exit 0; test tests::cont1138_unaligned_large_runtime ... CONT1138_BILATERAL_LARGE unaligned=true before=(20522, 12582912, 590176, 12582912) after=(39000, 15728640, 590248, 15728640) births=3145728 ranges=1 | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1266 filtered out; finished in 12.12s
- v2-unaligned-one: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1266 filtered out; finished in 7.19s
- v2-unaligned-passthrough: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1266 filtered out; finished in 40.63s
- v2-unaligned-transformed: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1266 filtered out; finished in 55.95s
- v3-bilateral-oracle: exit 0; test runtime_impl::cont1138_bilateral_signature_oracle ... CONT1138_SIGNATURE_ORACLE scenarios=4000 checked=12053 survived=10803 large_classes=16777216 exception_classes=4194304 signatures=1 | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1271 filtered out; finished in 1.33s
- v3-lookup-oracle: exit 0; test runtime_impl::cont1139_lookup_quotient_oracle ... CONT1139_LOOKUP oracle=105000 large_keys=4096 symbol_classes=2 transitions=4 | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1271 filtered out; finished in 0.53s
- v3-structural-one: exit 143
- v3-unaligned-crash: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1271 filtered out; finished in 90.01s
- v3-unaligned-large: exit 0; test tests::cont1138_unaligned_large_runtime ... CONT1138_BILATERAL_LARGE unaligned=true before=(20522, 12582912, 590176, 12582912) after=(39000, 15728640, 590248, 15728640) births=3145728 ranges=1 | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1271 filtered out; finished in 11.43s
- v3-unaligned-passthrough: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1271 filtered out; finished in 46.14s
- v3-unaligned-transformed: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1271 filtered out; finished in 64.54s
- v5-all-targets: exit 0
- v5-bilateral-oracle: exit 0; test runtime_impl::cont1138_bilateral_signature_oracle ... CONT1138_SIGNATURE_ORACLE scenarios=4000 checked=12053 survived=10803 large_classes=16777216 exception_classes=4194304 signatures=1 | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1271 filtered out; finished in 1.27s
- v5-graph-oracle: exit 0; test runtime_impl::cont1137_graph_fixed_variables_oracle ... CONT1137_GRAPH_FIXED oracle=6000 count_and_support PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1271 filtered out; finished in 0.04s
- v5-lookup-oracle: exit 0; test runtime_impl::cont1139_lookup_quotient_oracle ... CONT1139_LOOKUP oracle=105000 large_keys=4096 symbol_classes=2 transitions=4 | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1271 filtered out; finished in 0.36s
- v5-reg-bilateral-large: exit 0; test tests::cont1138_bilateral_large_runtime ... CONT1138_BILATERAL_LARGE unaligned=false before=(20503, 12582912, 590176, 12582912) after=(38958, 15728640, 590248, 15728640) births=3145728 ranges=1 | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1271 filtered out; finished in 7.13s
- v5-reg-rank-large: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1271 filtered out; finished in 2.94s
- v5-reg-sparse-large: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1271 filtered out; finished in 2.12s
- v5-structural-one: exit 143
- v5-unaligned-crash: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1271 filtered out; finished in 37.22s
- v5-unaligned-large: exit 0; test tests::cont1138_unaligned_large_runtime ... CONT1138_BILATERAL_LARGE unaligned=true before=(20522, 12582912, 590176, 12582912) after=(39000, 15728640, 590248, 15728640) births=3145728 ranges=1 | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1271 filtered out; finished in 8.51s
- v5-unaligned-passthrough: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1271 filtered out; finished in 18.79s
- v5-unaligned-transformed: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1271 filtered out; finished in 24.28s

## Profile
V3 unaligned N4096: Heaptrack PASS 22.11s, allocations 10,297,182, temporary 2,174,270, peak heap 57.48 MB, peak RSS 147.89 MB including profiler. strace PASS. Hot allocation path TreeGroup1131::bounds -> TreeSignature1131::new -> tree_signature_axis1131 -> TreeRank1131::rank/select. V5 timing is not a Heaptrack comparison. Remaining macro: prepare prefix signatures once per selected axis and use existing full suffix axes instead of rebuilding all signatures on every binary search.

Remaining: structural bilateral operands, compound/typed equivalence, Set/Aggregate, general factorized quotient work bounds, integration of I/H once complete, bounded writer pause. No new SQLite matrix. PASS653 6/7, zero downtime 13/17.
