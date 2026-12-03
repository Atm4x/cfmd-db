# CONT1147 — indexed prefix ranks and restricted nonaligned bilateral quotient

Canonical V4. Rust 1.100.0 offline locked. UTC start 2026-11-29T17:17:50Z; packaging start 2026-11-29T17:36:53.519226+00:00; elapsed at packaging start 1144s. PASS653 6/7; zero downtime 13/17. Six active Rust files changed. No I/H changes, SQL routing or fallback, no legacy/obsolete changes.

## Production
1. TreePrefixAxis1147 replaces repeated prefix signature census with immutable allocator-aware signature buckets. A bucket of homogeneous groups with multiplicity m and G groups, m <= G, stores sorted positions for every ordinal. At bound p let B_k be the count of kth occurrences strictly preceding p. The number of groups with k preceding occurrences is B_(k-1)-B_k, adjusted for the one group fixed exactly at p; k=0 uses G, k=m uses zero. The full/old signature is shared in this bucket. Posting slots O(input occurrences); a homogeneous bucket uses O(m log G) rank probes before sorting/merging signature states. Multi-key groups and homogeneous groups with m>G retain individual prefix construction, not an all-workload constant/sublinear bound. This is an index over local physical inputs, not over output products. All TreeRank1131 rank/select and prepared rank consumers use the index. Independent 15,642 prefix bounds and tree/cyclic FIFO oracles (3,240 transitions / 6,480 signed sections each) passed.
2. Restricted nonaligned bilateral Difference. For two direct left scan axes, right direct scan factors may independently refine each local projected partition. Also admitted: one mixed right factor observes both left axes, all remaining right factors observe only the second left axis. All active gates connected, equality closure of projected origins (including duplicate projections) must agree on both operands; hidden predicates, absent output roles, multiple mixed factors and derived axes still denied. Local projected class determines every join predicate. FIFO survives iff r1*a2+r2 >= b1*b2, where b1 is mixed frequency (or first-axis product of local counts), b2 product of second-axis local counts. Exact raw B1 output retained. Sparse mixed function uses sorted projected alphabets and positive right pairs (x,y,count). Missing pairs get zero from disjoint dyadic covers of gaps for each x, each y visits its ancestors; exactly one matching interval for each (x,y). No original Cartesian-pair loop or owner in cover construction. O((|X|+P)log |Y|) frequency rows and O(|Y|log |Y|) membership rows, P distinct positive projected pairs. Existing arithmetic threshold still enumerates distinct local frequencies/signatures, not guaranteed small for arbitrary cases. Allocator-aware sorted vectors used for overlap alphabets, points and postings; standard BTreeMap scratch nodes are not comprehensively tracked by the domain census.
3. V4 recomputes the variable elimination order after invariant assignments are propagated, on scopes with fixed variables removed. In V3 sparse mixed geometry was compact but the static pre-propagation order generated large intermediate factors; V3 initial N4096 build 91.274s, full timeout 120s, peak RSS 2,551,268 KiB. V4 initial build 2.616s, full recovery and compaction PASS 24.91s, peak 328,976 KiB. Identical output mass and encoded bytes. Approximately 34.9x improvement in initial build, not an isolated graph phase or universal complexity result. Original elimination sums remain exact; no new fallback. Prepared count/support/subset oracle and tree/cyclic weighted FIFO oracles pass.

## Validation
V1 full First Witness N4096 all 2048 receipt ranges, 5.02s; baseline V5 isolated rerun timed out at 35s, inherited CONT1146 full traversal stopped at >104s. V2 overlap migration and SIGKILL and prefix oracle pass; V3 homogeneous repeated-group index and allocator-aware sparse points, passes same finite tests but N4096 crossing times out. V4 elimination schedule fix; all final validation below on V4. Three migration profiles each test crossing and split-refinement materializations, two hidden attempts, finite updates, transform, concurrent writes, independent finite class/row/B1 oracle, weighted receipts, cold reopen and compaction. 15 distinct crash cases compare recovered full coordinates with oracle states before/after cutover. Large diagonal crossing stress verifies full mass and encoded stats through cold recovery and compaction; does not enumerate 16.77 million rows or verify incremental N4096 crossing changes. First Witness stress verifies every 2048 receipt range, exact raw A{range}/A2048 and qualified physical handles. Additional scaling runs are in raw logs.

### N4096 (canonical V4)
First Witness, isolated:
```
CONT1147_EXHAUSTIVE_RECEIPTS ranges=2048 elapsed_ns=222004914
CONT1146_WITNESS_LARGE input_mass=16777216 before=(4096, 4194304, 346092, 4194304) after=(8193, 4196352, 346326, 4196352) births=2048 ranges=2048 PASS
	Elapsed (wall clock) time (h:mm:ss or m:ss): 0:05.09
	Maximum resident set size (kbytes): 96556
```
First Witness instrumented:
```
CONT1147_EXHAUSTIVE_RECEIPTS ranges=2048 elapsed_ns=412041868
CONT1146_WITNESS_LARGE input_mass=16777216 before=(4096, 4194304, 346092, 4194304) after=(8193, 4196352, 346326, 4196352) births=2048 ranges=2048 PASS
	Elapsed (wall clock) time (h:mm:ss or m:ss): 0:05.09
	Maximum resident set size (kbytes): 95984
```
Crossing instrumented:
```
CONT1147_OVERLAP_LARGE_BUILD n=4096 stats=(135177, 16773120, 1224840, 16773120) elapsed_ns=2615761529
CONT1147_OVERLAP_LARGE n=4096 stats=(135177, 16773120, 1224840, 16773120) PASS
	Elapsed (wall clock) time (h:mm:ss or m:ss): 0:24.91
	Maximum resident set size (kbytes): 328976
```
Wall clock and RSS are full runtime tests, not query latency. Allocation domains recorded in raw phase logs. No external sampled profiler available; no SQLite comparison run. Full workspace suite not run.

## Completed test exits
| Run | Exit | Evidence |
|---|---:|---|
| baseline-v5-exhaustive | 124 | 0 marked passes;  |
| build-v1 | 0 | 0 marked passes;  |
| build-v2 | 0 | 0 marked passes;  |
| build-v3 | 0 | 0 marked passes;  |
| build-v4 | 0 | 0 marked passes;  |
| overlap-check | 0 | 0 marked passes;  |
| v1-exhaustive-profile | 0 | 1 marked passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1328 filtered out; finished in 4.76s |
| v1-exhaustive | 0 | 1 marked passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1328 filtered out; finished in 5.02s |
| v1-tree-oracles | 0 | 0 marked passes; test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 1323 filtered out; finished in 4.45s |
| v2-aligned-migration | 0 | 6 marked passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1333 filtered out; finished in 39.93s |
| v2-exhaustive | 0 | 1 marked passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1333 filtered out; finished in 5.31s |
| v2-overlap-crash | 0 | 15 marked passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1333 filtered out; finished in 29.63s |
| v2-overlap-migration | 0 | 3 marked passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1333 filtered out; finished in 10.24s |
| v2-overlap-one | 0 | 1 marked passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1333 filtered out; finished in 1.10s |
| v2-prefix-oracle | 0 | 1 marked passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1333 filtered out; finished in 0.61s |
| v2-witness-migration | 0 | 6 marked passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1333 filtered out; finished in 2.44s |
| v3-exhaustive-profile | 0 | 1 marked passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1334 filtered out; finished in 4.97s |
| v3-exhaustive | 0 | 1 marked passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1334 filtered out; finished in 5.42s |
| v3-overlap-crash | 0 | 15 marked passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1334 filtered out; finished in 26.46s |
| v3-overlap-large | 124 | 0 marked passes;  |
| v3-overlap-migration | 0 | 3 marked passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1334 filtered out; finished in 10.73s |
| v3-tree-oracles | 0 | 0 marked passes; test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 1328 filtered out; finished in 5.30s |
| v4-aligned-migration | 0 | 6 marked passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1334 filtered out; finished in 38.08s |
| v4-cyclic-witness | 0 | 1 marked passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1334 filtered out; finished in 0.08s |
| v4-exhaustive-isolated | 0 | 1 marked passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1334 filtered out; finished in 5.08s |
| v4-exhaustive-profile | 0 | 1 marked passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1334 filtered out; finished in 5.09s |
| v4-first-witness-migration | 0 | 6 marked passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1334 filtered out; finished in 2.58s |
| v4-fixed-oracle | 0 | 0 marked passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1334 filtered out; finished in 0.04s |
| v4-overlap-crash | 0 | 15 marked passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1334 filtered out; finished in 29.33s |
| v4-overlap-large | 0 | 1 marked passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1334 filtered out; finished in 24.91s |
| v4-overlap-migration | 0 | 3 marked passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1334 filtered out; finished in 10.71s |
| v4-overlap-one | 0 | 1 marked passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1334 filtered out; finished in 1.29s |
| v4-prepared-oracle | 0 | 0 marked passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1334 filtered out; finished in 0.11s |
| v4-recursive-crash | 0 | 15 marked passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1334 filtered out; finished in 27.70s |
| v4-recursive-migration | 0 | 9 marked passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1334 filtered out; finished in 24.00s |
| v4-scale-1024 | 0 | 1 marked passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1334 filtered out; finished in 5.16s |
| v4-scale-2048 | 0 | 1 marked passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1334 filtered out; finished in 10.37s |
| v4-scale-512 | 0 | 1 marked passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1334 filtered out; finished in 2.36s |
| v4-tree-oracles | 0 | 0 marked passes; test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 1328 filtered out; finished in 5.48s |
| v4-witness-crash | 0 | 15 marked passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1334 filtered out; finished in 2.74s |

## Remaining blockers and next construction
- General multiple-crossing right factors remain guarded. Even if each right factor has a sparse positive support and a compact zero complement, combining them can reproduce a cyclic graph with expensive contraction. Two crossing factors can express a four-cycle: left scans A(a,b), B(c,d), right scans F(a,c), G(b,d). Merely adding another dyadic factor does not prove nonquadratic counting. Use cancellation-first signed rank algebra or a proven sparse weighted contraction (e.g. degree decomposition for the four-cycle), not product-sized positive materialization. Product of local right multiplicities must use checked arithmetic. The same projected key must be attached to both rank and class frequency; preserve original lexicographic B1 cancellation. Reuse a common projected partition when possible; for additional local first-axis factors multiply local and crossing frequencies with an explicit deterministic arithmetic constraint and a cost ledger. Do not enumerate all original classes/signatures. No general complexity claim for variable elimination after fixed variables or mixed local multiplicities.
- General relational Set/Group/Aggregate, hidden-key or derived-axis first witness, historical lineage after WAL pruning, nested ID migration/crash breadth, bounded writer pause remain open. Large crossing incremental updates/range-select not certified. No full workspace/SQLite comparison. Do not increment gate counters for scoped tests.
