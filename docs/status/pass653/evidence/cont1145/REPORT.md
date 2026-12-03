# CONT1145 — aligned bilateral semantic Difference and unordered values

Canonical V4. Rust 1.100.0, offline locked. Recorded work start 2026-11-29T16:26:59Z; packaging 2026-11-29T16:44:00.736402+00:00; recorded interval 1022s (does not include initial context inspection). PASS653 6/7, zero downtime 13/17 unchanged.

## Implementation
- Extend reversible raw atom identity to finite structural Set/Bag/Map values. Collection metadata, raw order, exact F64 bit patterns and entity IDs remain part of raw identity. ClassTransform1144 recursively normalizes child keys and sorts atoms. It deliberately retains collisions and stored Bag counts, matching registry canonical finite counting measure semantics rather than set union or aggregated count. Normalized atoms are private dictionary keys, not returned row representatives. Recursive Mu/Var and relational Set/Group/Aggregate are separate, not solved here.
- Fuse semantic keys into physical scan roles; normalize once per distinct atom and annotation using PersistentOrdMap. Preserve raw projection and exact B1 handles. Validate restored scan annotations against source raw words. Derived roles still use semantic factors. No promise of prior checkpoint compatibility.
- Scoped native bilateral quotient on exactly two direct scan axes in each operand, with aligned projected partitions. Both operand predicates must be the same function of projected class coordinates (checked statically). Local scan filters are respected. Unsupported semantic cross-axis shapes remain rejected rather than routed through SQL or eager fallback. For fixed projected class, with left local multiplicities a1,a2, right b1,b2, left ranks r1,r2, the surviving left row satisfies r1*a2+r2 >= b1*b2. Encode ceil(max(0,b1*b2-r2)/a2) as a dyadic suffix cover over first-axis ranks. Each left rank has a unique matching cover node, or none. Use u128 arithmetic. Retain original raw qualified B1 coordinates from left axes. Geometry is cached within the active structural capture.
- Local factor cardinality: O(N1+N2+R log(R+1)+d*u log(R+1)), R maximum first-axis class multiplicity, d number of distinct right local counts on first axis (including zero), u number of distinct (a2,b2,r2) signatures <= N2. Distinct positive counts sum to at most M1, so d <= 1+floor((sqrt(1+8*M1)-1)/2). This is a subquadratic row bound in physical input scale for this restricted geometry, not a universal execution-time, encoded-byte, or intermediate counting bound. Frequency/signature pairs are still enumerated; actual projected class pairs are not. No output-mass owner is added by this factor. Persistent/native allocations used for core geometry and cache; temporary BTreeMap metadata still uses global allocator.

## Verification
V2 production implementation: arithmetic oracle 342225 rank cases, scoped unordered comparison/storage and six migrations, scoped aligned bilateral raw/FIFO comparison and six migrations with scalar and unordered keys. All three storage profiles, independent finite oracle, same-class replacement, competing migration retries, cold reopen and compaction. V2 selected CONT1143 folded and CONT1144 semantic tests passed. V3 adds crash and large-runtime tests only (no production change). V4 additionally tests nonuniform local counts, missing classes and permuted right partitions.

Nonuniform aligned runtime: PASS.

Aligned crash matrix: 15/15 PASS.

N4096 aligned independent class stress: stats (descriptors, logical mass, encoded payload bytes, frontier) = (28684, 12582912, 968988, 12582912); RSS 123376 KiB; complete test 6.03s. Includes bootstrap, cold recovery and compaction, not query latency. Allocator domain census in raw evidence.

| Test run | Exit | Evidence |
|---|---:|---|
| aligned-check | 0 | 0 marked passes;  |
| build-v2 | 0 | 0 marked passes;  |
| build-v3 | 0 | 0 marked passes;  |
| build-v4 | 0 | 0 marked passes;  |
| build | 0 | 0 marked passes;  |
| check | 0 | 0 marked passes;  |
| scan-check | 0 | 0 marked passes;  |
| unordered-v1 | 0 | 5 marked passes; test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 1308 filtered out; finished in 15.61s |
| v2-cont1143_fold | 0 | 28 marked passes; test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 1308 filtered out; finished in 17.13s |
| v2-cont1144_semantic | 0 | 27 marked passes; test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 1311 filtered out; finished in 8.28s |
| v2-cont1145_aligned_bilateral_migration | 0 | 6 marked passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1313 filtered out; finished in 33.78s |
| v2-cont1145_aligned_bilateral_one | 0 | 1 marked passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1313 filtered out; finished in 0.68s |
| v2-cont1145_aligned_rank_arithmetic_oracle | 0 | 1 marked passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1313 filtered out; finished in 0.06s |
| v2-cont1145_unordered | 0 | 8 marked passes; test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 1311 filtered out; finished in 5.86s |
| v3-crash | 0 | 15 marked passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1315 filtered out; finished in 27.27s |
| v3-large | 0 | 1 marked passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1315 filtered out; finished in 6.03s |
| v4-nonuniform | 0 | 1 marked passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1316 filtered out; finished in 0.26s |

## Limits and decisions
The original general bilateral quotient task is only partially closed. Nonaligned partitions, additional axes, predicates on unprojected columns, arbitrary nesting, recursive Mu/Var, nested relational Set/Group/Aggregate, nested live reference lifecycle, history after WAL pruning, bounded writer pause and arbitrary Query rewrite remain open. No new PASS653/zero downtime gate claimed. Full workspace suite not run. No new SQLite N4096 comparison. External heaptrack and strace unavailable; allocator-aware domain census when measured, not global allocator coverage. No I/H merge or Legacy/Obsolete changes. No backward compatibility claim.
