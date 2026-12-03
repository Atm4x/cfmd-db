# CONT1141 — nested structural Difference and consumed-axis elimination
UTC start 2026-11-29T14:24:13+00:00; packaging 2026-11-29T14:44:16.133313+00:00; elapsed 0:20:03.133313. Rust 1.100.0 offline locked. Production V3 = V4 (V4 added tests and parameterized crash driver only).

## Changes
- Removed positive-only bilateral compiler restriction; nested negative roles use the same native structural factor graph and FIFO owner.
- Compiler derives ordered live left axes, shares consumed operands' unique inactive coordinates rather than cloning them into outer rank cuts. Cutoff geometry, signatures and guard chain use the same live-axis mapping. No output-row owner and no alternate query execution path.
- Cutoff selection shares one equality assignment worklist and skips uniquely determined positions. Endpoint graphs prepare immutable fixed values once. Opposite epoch counts use their own prepared topology. Direct source prefix count when the output class cannot overlap opposite epoch; no extra total-source calculation for overlapping signed sections.
- New tests exercise direct Difference/AntiJoin inside bilateral cuts (kind=5), rank-cut inside bilateral cut and optional Union (kind=6), nested double bilateral uniform N4096, restricted-table count/support oracle.

## Results (completed exits only)
- build1: exit 0
- build2: exit 0
- build3: exit 0
- build4: exit 0
- check1: exit 0
- check2: exit 0
- check3: exit 0
- check4: exit 0
- nested-v1: exit 0; test tests::cont1141_nested_negative_one ... CONT1137_RANK_RUNTIME kind=5 mode=0 staged=false passthrough=true PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1274 filtered out; finished in 0.79s | real 0.79
- positive-v1: exit 0; CONT1137_RANK_RUNTIME kind=4 mode=0 staged=false passthrough=true PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1274 filtered out; finished in 106.28s | real 106.28
- positive-v2: exit 0; CONT1137_RANK_RUNTIME kind=4 mode=0 staged=false passthrough=true PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1274 filtered out; finished in 98.43s | real 98.43
- positive-v3: exit 0; CONT1137_RANK_RUNTIME kind=4 mode=0 staged=false passthrough=true PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1276 filtered out; finished in 102.48s | real 102.49
- v1-nested-0-0-0: exit 0; test tests::cont1141_nested_negative_config ... CONT1137_RANK_RUNTIME kind=5 mode=0 staged=false passthrough=false PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1274 filtered out; finished in 1.24s | real 1.24
- v1-nested-0-0-1: exit 0; test tests::cont1141_nested_negative_config ... CONT1137_RANK_RUNTIME kind=5 mode=0 staged=false passthrough=true PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1274 filtered out; finished in 0.65s | real 0.65
- v1-nested-0-1-0: exit 0; test tests::cont1141_nested_negative_config ... CONT1137_RANK_RUNTIME kind=5 mode=0 staged=true passthrough=false PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1274 filtered out; finished in 0.93s | real 0.93
- v1-nested-0-1-1: exit 0; test tests::cont1141_nested_negative_config ... CONT1137_RANK_RUNTIME kind=5 mode=0 staged=true passthrough=true PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1274 filtered out; finished in 0.68s | real 0.68
- v1-nested-1-0-0: exit 0; test tests::cont1141_nested_negative_config ... CONT1137_RANK_RUNTIME kind=5 mode=1 staged=false passthrough=false PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1274 filtered out; finished in 0.83s | real 0.83
- v1-nested-1-0-1: exit 0; test tests::cont1141_nested_negative_config ... CONT1137_RANK_RUNTIME kind=5 mode=1 staged=false passthrough=true PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1274 filtered out; finished in 0.61s | real 0.61
- v1-nested-1-1-0: exit 0; test tests::cont1141_nested_negative_config ... CONT1137_RANK_RUNTIME kind=5 mode=1 staged=true passthrough=false PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1274 filtered out; finished in 1.04s | real 1.04
- v1-nested-1-1-1: exit 0; test tests::cont1141_nested_negative_config ... CONT1137_RANK_RUNTIME kind=5 mode=1 staged=true passthrough=true PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1274 filtered out; finished in 0.57s | real 0.57
- v1-nested-2-0-0: exit 0; test tests::cont1141_nested_negative_config ... CONT1137_RANK_RUNTIME kind=5 mode=2 staged=false passthrough=false PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1274 filtered out; finished in 0.88s | real 0.88
- v1-nested-2-0-1: exit 0; test tests::cont1141_nested_negative_config ... CONT1137_RANK_RUNTIME kind=5 mode=2 staged=false passthrough=true PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1274 filtered out; finished in 0.62s | real 0.62
- v1-nested-2-1-0: exit 0; test tests::cont1141_nested_negative_config ... CONT1137_RANK_RUNTIME kind=5 mode=2 staged=true passthrough=false PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1274 filtered out; finished in 0.87s | real 0.87
- v1-nested-2-1-1: exit 0; test tests::cont1141_nested_negative_config ... CONT1137_RANK_RUNTIME kind=5 mode=2 staged=true passthrough=true PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1274 filtered out; finished in 0.65s | real 0.65
- v2-nested-0-0-0: exit 0; test tests::cont1141_nested_negative_config ... CONT1137_RANK_RUNTIME kind=5 mode=0 staged=false passthrough=false PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1274 filtered out; finished in 0.74s | real 0.75
- v2-nested-0-0-1: exit 0; test tests::cont1141_nested_negative_config ... CONT1137_RANK_RUNTIME kind=5 mode=0 staged=false passthrough=true PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1274 filtered out; finished in 0.57s | real 0.57
- v2-nested-0-1-0: exit 0; test tests::cont1141_nested_negative_config ... CONT1137_RANK_RUNTIME kind=5 mode=0 staged=true passthrough=false PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1274 filtered out; finished in 0.75s | real 0.75
- v2-nested-0-1-1: exit 0; test tests::cont1141_nested_negative_config ... CONT1137_RANK_RUNTIME kind=5 mode=0 staged=true passthrough=true PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1274 filtered out; finished in 0.58s | real 0.58
- v2-nested-1-0-0: exit 0; test tests::cont1141_nested_negative_config ... CONT1137_RANK_RUNTIME kind=5 mode=1 staged=false passthrough=false PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1274 filtered out; finished in 0.63s | real 0.63
- v2-nested-1-0-1: exit 0; test tests::cont1141_nested_negative_config ... CONT1137_RANK_RUNTIME kind=5 mode=1 staged=false passthrough=true PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1274 filtered out; finished in 0.45s | real 0.45
- v2-nested-1-1-0: exit 0; test tests::cont1141_nested_negative_config ... CONT1137_RANK_RUNTIME kind=5 mode=1 staged=true passthrough=false PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1274 filtered out; finished in 0.67s | real 0.67
- v2-nested-1-1-1: exit 0; test tests::cont1141_nested_negative_config ... CONT1137_RANK_RUNTIME kind=5 mode=1 staged=true passthrough=true PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1274 filtered out; finished in 0.46s | real 0.46
- v2-nested-2-0-0: exit 0; test tests::cont1141_nested_negative_config ... CONT1137_RANK_RUNTIME kind=5 mode=2 staged=false passthrough=false PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1274 filtered out; finished in 0.66s | real 0.66
- v2-nested-2-0-1: exit 0; test tests::cont1141_nested_negative_config ... CONT1137_RANK_RUNTIME kind=5 mode=2 staged=false passthrough=true PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1274 filtered out; finished in 0.49s | real 0.49
- v2-nested-2-1-0: exit 0; test tests::cont1141_nested_negative_config ... CONT1137_RANK_RUNTIME kind=5 mode=2 staged=true passthrough=false PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1274 filtered out; finished in 0.70s | real 0.70
- v2-nested-2-1-1: exit 0; test tests::cont1141_nested_negative_config ... CONT1137_RANK_RUNTIME kind=5 mode=2 staged=true passthrough=true PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1274 filtered out; finished in 0.50s | real 0.50
- v3-cont1131_tree_signed_fifo_oracle: exit 0; test runtime_impl::cont1131_tree_oracle::cont1131_tree_signed_fifo_oracle ... TREE_GRAPH_ORACLE cyclic=false transitions=3240 signed_sections=6480 PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1276 filtered out; finished in 2.97s | real 2.97
- v3-cont1132_graph_signed_fifo_oracle: exit 0; test runtime_impl::cont1131_tree_oracle::cont1132_graph_signed_fifo_oracle ... TREE_GRAPH_ORACLE cyclic=true transitions=3240 signed_sections=6480 PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1276 filtered out; finished in 1.40s | real 1.41
- v3-cont1136_rank_large_runtime: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1276 filtered out; finished in 2.77s | real 2.76
- v3-cont1137_graph_fixed_variables_oracle: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1276 filtered out; finished in 0.05s | real 0.05
- v3-cont1137_sparse_large_runtime: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1276 filtered out; finished in 2.11s | real 2.12
- v3-cont1138_bilateral_large_runtime: exit 0; test tests::cont1138_bilateral_large_runtime ... CONT1138_BILATERAL_LARGE unaligned=false before=(20503, 12582912, 590176, 12582912) after=(38958, 15728640, 590248, 15728640) births=3145728 ranges=1 | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1276 filtered out; finished in 7.11s | real 7.11
- v3-cont1138_bilateral_signature_oracle: exit 0; test runtime_impl::cont1138_bilateral_signature_oracle ... CONT1138_SIGNATURE_ORACLE scenarios=4000 checked=12053 survived=10803 large_classes=16777216 exception_classes=4194304 signatures=1 | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1276 filtered out; finished in 1.07s | real 1.07
- v3-cont1138_unaligned_large_runtime: exit 0; test tests::cont1138_unaligned_large_runtime ... CONT1138_BILATERAL_LARGE unaligned=true before=(20522, 12582912, 590176, 12582912) after=(39000, 15728640, 590248, 15728640) births=3145728 ranges=1 | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1276 filtered out; finished in 6.33s | real 6.33
- v3-cont1139_lookup_quotient_oracle: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1276 filtered out; finished in 0.29s | real 0.29
- v3-cont1141_nested_rank_one: exit 0; CONT1137_RANK_RUNTIME kind=6 mode=0 staged=false passthrough=true PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1276 filtered out; finished in 14.89s | real 14.89
- v3-deep-0-0-0: exit 0; CONT1137_RANK_RUNTIME kind=6 mode=0 staged=false passthrough=false PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1276 filtered out; finished in 65.69s | real 65.70
- v3-deep-0-0-1: exit 0; CONT1137_RANK_RUNTIME kind=6 mode=0 staged=false passthrough=true PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1276 filtered out; finished in 29.07s | real 29.07
- v3-deep-0-1-0: exit 0; CONT1137_RANK_RUNTIME kind=6 mode=0 staged=true passthrough=false PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1276 filtered out; finished in 61.20s | real 61.20
- v3-deep-0-1-1: exit 0; CONT1137_RANK_RUNTIME kind=6 mode=0 staged=true passthrough=true PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1276 filtered out; finished in 30.19s | real 30.19
- v3-deep-1-0-0: exit 0; CONT1137_RANK_RUNTIME kind=6 mode=1 staged=false passthrough=false PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1276 filtered out; finished in 93.00s | real 93.01
- v3-deep-1-0-1: exit 0; CONT1137_RANK_RUNTIME kind=6 mode=1 staged=false passthrough=true PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1276 filtered out; finished in 36.68s | real 36.68
- v3-deep-1-1-0: exit 0; CONT1137_RANK_RUNTIME kind=6 mode=1 staged=true passthrough=false PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1276 filtered out; finished in 78.93s | real 78.94
- v3-deep-1-1-1: exit 0; CONT1137_RANK_RUNTIME kind=6 mode=1 staged=true passthrough=true PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1276 filtered out; finished in 23.43s | real 23.44
- v3-deep-2-0-1: exit 0; CONT1137_RANK_RUNTIME kind=6 mode=2 staged=false passthrough=true PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1276 filtered out; finished in 29.29s | real 29.31
- v3-nested-0-0-0: exit 0; CONT1137_RANK_RUNTIME kind=5 mode=0 staged=false passthrough=false PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1276 filtered out; finished in 0.78s | real 0.80
- v3-nested-0-0-1: exit 0; CONT1137_RANK_RUNTIME kind=5 mode=0 staged=false passthrough=true PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1276 filtered out; finished in 0.64s | real 0.64
- v3-nested-0-1-0: exit 0; CONT1137_RANK_RUNTIME kind=5 mode=0 staged=true passthrough=false PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1276 filtered out; finished in 0.73s | real 0.75
- v3-nested-0-1-1: exit 0; CONT1137_RANK_RUNTIME kind=5 mode=0 staged=true passthrough=true PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1276 filtered out; finished in 0.65s | real 0.65
- v3-nested-1-0-0: exit 0; CONT1137_RANK_RUNTIME kind=5 mode=1 staged=false passthrough=false PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1276 filtered out; finished in 0.66s | real 0.67
- v3-nested-1-0-1: exit 0; CONT1137_RANK_RUNTIME kind=5 mode=1 staged=false passthrough=true PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1276 filtered out; finished in 0.48s | real 0.49
- v3-nested-1-1-0: exit 0; CONT1137_RANK_RUNTIME kind=5 mode=1 staged=true passthrough=false PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1276 filtered out; finished in 0.63s | real 0.63
- v3-nested-1-1-1: exit 0; CONT1137_RANK_RUNTIME kind=5 mode=1 staged=true passthrough=true PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1276 filtered out; finished in 0.48s | real 0.48
- v3-nested-2-0-0: exit 0; CONT1137_RANK_RUNTIME kind=5 mode=2 staged=false passthrough=false PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1276 filtered out; finished in 0.69s | real 0.69
- v3-nested-2-0-1: exit 0; CONT1137_RANK_RUNTIME kind=5 mode=2 staged=false passthrough=true PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1276 filtered out; finished in 0.64s | real 0.64
- v3-nested-2-1-0: exit 0; CONT1137_RANK_RUNTIME kind=5 mode=2 staged=true passthrough=false PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1276 filtered out; finished in 0.77s | real 0.77
- v3-nested-2-1-1: exit 0; CONT1137_RANK_RUNTIME kind=5 mode=2 staged=true passthrough=true PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1276 filtered out; finished in 0.57s | real 0.57
- v3-positive-0-0-0: exit 0; CONT1137_RANK_RUNTIME kind=4 mode=0 staged=false passthrough=false PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1276 filtered out; finished in 83.97s | real 83.97
- v3-positive-0-0-1: exit 0; CONT1137_RANK_RUNTIME kind=4 mode=0 staged=false passthrough=true PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1276 filtered out; finished in 100.85s | real 100.85
- v3-positive-0-1-0: exit 0; CONT1137_RANK_RUNTIME kind=4 mode=0 staged=true passthrough=false PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1276 filtered out; finished in 83.04s | real 83.05
- v3-positive-0-1-1: exit 0; CONT1137_RANK_RUNTIME kind=4 mode=0 staged=true passthrough=true PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1276 filtered out; finished in 115.40s | real 115.41
- v3-positive-1-0-0: exit 0; CONT1137_RANK_RUNTIME kind=4 mode=1 staged=false passthrough=false PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1276 filtered out; finished in 103.43s | real 103.44
- v3-positive-1-0-1: exit 0; CONT1137_RANK_RUNTIME kind=4 mode=1 staged=false passthrough=true PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1276 filtered out; finished in 135.67s | real 135.70
- v3-positive-1-1-0: exit 0; CONT1137_RANK_RUNTIME kind=4 mode=1 staged=true passthrough=false PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1276 filtered out; finished in 148.26s | real 148.26
- v3-positive-1-1-1: exit 0; CONT1137_RANK_RUNTIME kind=4 mode=1 staged=true passthrough=true PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1276 filtered out; finished in 177.00s | real 177.00
- v3-positive-2-0-0: exit 0; CONT1137_RANK_RUNTIME kind=4 mode=2 staged=false passthrough=false PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1276 filtered out; finished in 153.24s | real 153.25
- v4-all-targets: exit 0
- v4-cont1141_nested_rank_large_runtime: exit 0; test tests::cont1141_nested_rank_large_runtime ... CONT1141_NESTED_LARGE roles=73 before=(33018, 8388608, 786896, 8388608) after=(61940, 14680064, 787016, 14680064) births=6291456 ranges=1 | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1280 filtered out; finished in 10.60s | real 10.65
- v4-cont1141_prepared_subset_oracle: exit 0; test runtime_impl::cont1141_prepared_subset_oracle ... CONT1141_PREPARED_ORACLE checked=9600 fixed=2722 feasible=5043 | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1280 filtered out; finished in 0.24s | real 0.25
- v4-deep-crash: exit 124; CONT1137_RANK_CRASH kind=6 mode=0 point=extent_reserved PASS | CONT1137_RANK_CRASH kind=6 mode=0 point=extent_staged PASS | CONT1137_RANK_CRASH kind=6 mode=0 point=before_prepare PASS | real 125.03
- v4-negative-crash: exit 0; CONT1137_RANK_CRASH kind=5 mode=2 point=after_prepare PASS | CONT1137_RANK_CRASH kind=5 mode=2 point=after_commit PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1280 filtered out; finished in 14.12s | real 14.13
- v4-profile-print: exit 0
- v4-profile-record: exit 0; test tests::cont1141_nested_rank_large_runtime ... CONT1141_NESTED_LARGE roles=73 before=(33018, 8388608, 786896, 8388608) after=(61940, 14680064, 787016, 14680064) births=6291456 ranges=1 | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1280 filtered out; finished in 15.50s
- v3-deep-2-0-0: INCOMPLETE at packaging. 
- v3-deep-2-1-0: INCOMPLETE at packaging. 
- v3-positive-2-0-1: INCOMPLETE at packaging. 
- v3-positive-2-1-0: INCOMPLETE at packaging. 
- v3-positive-2-1-1: INCOMPLETE at packaging. 

## Heaptrack (new nested N4096 workload, not isolated latency)
```text
total runtime: 15.53s.
calls to allocation functions: 2380044 (153264/s)
temporary memory allocations: 1046587 (67395/s)
peak heap memory consumption: 23.38M
peak RSS (including heaptrack overhead): 110.46M
total memory leaked: 964B
```

## Limits
No universal structural composition proof or universal bound on overlap signature products. Positive structural fixture still takes about 100 seconds; endpoint preparation is not a demonstrated latency improvement on that workload. Nested negative scope is verified only by executed tests. No new SQLite N4096 matrix. PASS653 6/7, zero downtime 13/17. Do not claim unfinished matrices complete. Existing checkpoint wire magic remains CFJP1136; physical scan axes remain checkpoint authority. No compatibility guarantee for historic images from prior versions is claimed.
