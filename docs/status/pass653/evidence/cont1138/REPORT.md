# CONT1138 — bilateral product Difference

UTC start 2026-11-29T12:09:05Z; package 2026-11-29T12:29:39.318407+00:00; elapsed 0:20:34.318407. Rust 1.100.0 offline locked. MAIN works directly on source.

## Cutover
Bilateral independent I64Exact Join/Project/Filter operands (direct Scan axes). Intern ordered left equality-key sequences and right histograms. Exact aligned partitions share one signature; unmatched right projected partitions use deterministic dyadic lookup factors. The cutoff is selected with exact capped graph counts and stored in local class ranks, not global tuple positions. Scope permits hidden scan roles and differing alias order. A projected value not referenced by actual equality edges cannot affect a signature's count; retaining equality keys preserves correlations. Right lookups certify actual class correspondence. No explicit result-class dictionary; signature combinations and sparse elimination can still be Cartesian. CFJP1136 physical-only framing unchanged; all new controls reconstructed from physical axes. Both saturated counts still reject. Structural operator controls inside bilateral operands remain unsupported. No global gate promotion.

First build: production check PASS; small aligned runtime PASS; initial large fixture indexed a single range as though per-row, corrected. V2 aligned oracle 2000 scenarios/6079 coordinates, large runtime PASS: before=(20505,12582912,590176,12582912), after=(38962,15728640,590248,15728640), 3145728 births in one range, cold recovery, compaction, reverse removal; 12 migration configurations and 15 crash boundaries PASS. V3 generalized mismatch compiler passed small cases, failed large mass (8388608 instead of 12582912); fixed a double origin remap of lookup outputs in V4. Do not count V3 small tests as V4 certification.

## Completed and incomplete checks (actual exits)
- all-targets: exit 0
- check: exit 0
- check-general: exit 0
- cont1138_bilateral_large_runtime: exit 101; test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1260 filtered out; finished in 2.45s
- cont1138_bilateral_one: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1260 filtered out; finished in 4.14s
- final-crash: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1261 filtered out; finished in 49.82s
- final-large: exit 0; test tests::cont1138_bilateral_large_runtime ... CONT1138_BILATERAL_LARGE before=(20505, 12582912, 590176, 12582912) after=(38962, 15728640, 590248, 15728640) births=3145728 ranges=1 | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1261 filtered out; finished in 8.28s
- final-oracle: exit 0; test runtime_impl::cont1138_bilateral_signature_oracle ... CONT1138_SIGNATURE_ORACLE scenarios=2000 checked=6079 survived=5146 large_classes=16777216 exception_classes=4194304 signatures=1 | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1261 filtered out; finished in 0.39s
- final-passthrough: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1261 filtered out; finished in 24.80s
- final-transformed: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1261 filtered out; finished in 28.74s
- kernel-query: exit 0; test result: ok. 383 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 6.37s
- reg-anti-large: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1261 filtered out; finished in 3.14s
- reg-rank-large: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1261 filtered out; finished in 3.07s
- reg-sparse-large: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1261 filtered out; finished in 2.27s
- reg-structural-large: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1261 filtered out; finished in 5.37s
- test-build: exit 0
- test-build2: exit 0
- test-build3: exit 0
- test-build4: exit 0
- v3-aligned-large: exit 0; test tests::cont1138_bilateral_large_runtime ... CONT1138_BILATERAL_LARGE unaligned=false before=(20505, 12582912, 590176, 12582912) after=(38962, 15728640, 590248, 15728640) births=3145728 ranges=1 | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1266 filtered out; finished in 7.87s
- v3-aligned-passthrough: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1266 filtered out; finished in 24.50s
- v3-aligned-transformed: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1266 filtered out; finished in 27.64s
- v3-crash: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1266 filtered out; finished in 92.94s
- v3-large: exit 101; test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1266 filtered out; finished in 5.69s
- v3-one: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1266 filtered out; finished in 7.30s
- v3-oracle: exit 0; test runtime_impl::cont1138_bilateral_signature_oracle ... CONT1138_SIGNATURE_ORACLE scenarios=4000 checked=12053 survived=10803 large_classes=16777216 exception_classes=4194304 signatures=1 | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1266 filtered out; finished in 1.01s
- v3-passthrough: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1266 filtered out; finished in 45.38s
- v3-reg-oracle: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1266 filtered out; finished in 0.05s
- v3-reg-rank-large: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1266 filtered out; finished in 2.74s
- v3-reg-sparse-large: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1266 filtered out; finished in 2.11s
- v3-transformed: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1266 filtered out; finished in 64.74s
- v4-aligned-large: exit 0; test tests::cont1138_bilateral_large_runtime ... CONT1138_BILATERAL_LARGE unaligned=false before=(20505, 12582912, 590176, 12582912) after=(38962, 15728640, 590248, 15728640) births=3145728 ranges=1 | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1266 filtered out; finished in 10.79s
- v4-oracle: exit 0; test runtime_impl::cont1138_bilateral_signature_oracle ... CONT1138_SIGNATURE_ORACLE scenarios=4000 checked=12053 survived=10803 large_classes=16777216 exception_classes=4194304 signatures=1 | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1266 filtered out; finished in 1.21s
- v4-passthrough-early: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1266 filtered out; finished in 59.27s
- v4-transformed-early: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1266 filtered out; finished in 81.17s
- v4-unaligned-large: exit 143
- v4-unaligned-one: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1266 filtered out; finished in 10.47s
- v4-unaligned-crash: NOT COMPLETED at packaging; 0 reported scenario markers.
- profile-record: NOT COMPLETED at packaging; 0 reported scenario markers.
- profile-print: NOT COMPLETED at packaging; 0 reported scenario markers.

Remaining: nested structural bilateral operands (inactive/outer activation), exact typed equivalence, Set/Aggregate, general signature-product work bound, historical authority and bounded writer pause. No release SQLite N4096 matrix this cycle. PASS653 6/7; zero downtime 13/17.
