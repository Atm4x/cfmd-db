# CONT1300 — факторизованный native history index

UTC начала 2026-12-03T18:16:38+00:00, cut 2026-12-03T18:36:38.185862+00:00, wall clock 1200s. Exact release candidate c1703; previous CONT c1702; original ZDM c1700 17/17 not inherited as new universal proof. PASS653 SQLite gate OPEN (6/7 original).

## Результат
Largest demonstrated common retained subsystem: persistent ordered history writes. A coordinate decomposes injectively as (domain, invariant scope, local key). For each fixed role, subsequence order is the original local ordering, even ObjectField projected by fixed relation+field. Exact effect-id directory, per-revision history, immutable snapshots, authorization and wire unchanged; no SQL fallback. New custody/graph proofs do not trust hashes as equality. Independent pre-change full-coordinate BTreeMap oracle checks all 9 forms against 12 revisions (including conflicts, coefficients, same ids across roles, old immutable snapshots, narrow and long histories); original batch oracle unchanged. High-cardinality KeepsAlive parent overhead review proceeds in the separate c1704, not part of this archive.
History memory and previous quadratic scalar stage are different. An actual 1M GiB process was reproduced against previous CFMD, independent of cargo/profiler/cache. A decrease in current verified process phase is a measured improvement, not a proof of meeting SQLite RSS or latency.

## Exact original admission regression status
c1702 full test registration LLVM OOM under 4 GiB RLIMIT_DATA; targeted registration retained original bodies and workers and restored the 51 affected source registration copies. Changed-source c1703 similarly executes exact compiled scoped runner independent from matched timings. RLIMIT_DATA and maxRSS are not cgroup certification. Original #16 consists of 30 source plus 42 migration cases when all original tests pass. No whole-workspace or broader grammar claim.
c1702 exit ledger {'c1702-zdm-final16.scoped': '0', 'c1702-zdm-final16.full-registration': '101', 'c1702-zdm-final16': '0'}; c1703 exit ledger {'c1703-zdm-cont1685_real_writers_queue': '0', 'c1703-zdm-cont1548_sparse_lineage_rechecks': '0', 'c1703-zdm-cont1696_archived_query': '0', 'c1703-zdm-cont1236_integrated_': '0', 'c1703-zdm-cont1697_nonrelation_proof': '0'}. Snapshot physical lineage, exact archived Query and nonrelation/fence verification targets distinct from #16. Only nonempty tests count.

## Сопоставимость и полный N4096
Rust 1.100.0 offline --locked release -j2 (test release -j1), SQLite 3.46.1 C -O3, 4 AB/BA CPU0, 8 cycles of which 2 warm-ups, original exact scalar effect/ρ and Γ/Bag output oracles. Same page-cache conditions; matched reopen warm OS cache, new runtime. WAL/FULL, no autocheckpoint close. Separate runtime windows excluding compilation and profiling. SQLite diagnostics do not implement full CFMD typed custody/causal contract.
c1703 pair window 2026-12-03T18:22:46Z → 2026-12-03T18:22:55Z. Exact process statuses {'release': '0', 'scalar-sqlite': '0', 'gamma-sqlite': '0', 'scalar-previous': '0', 'gamma-previous': '0', 'scope-tests': '0', 'history-oracle': '0', 'old-history-oracle': '0'}; six scope integration targets 28/28, exit 0. No historical CONT1125 data represented as contemporary.

| Operation | SQLite ms | c1703 ms | c1703/SQLite paired min–max | c1702 paired ms | c1703/c1702 paired | c1702/SQLite fresh baseline |
|---|---:|---:|---:|---:|---:|---:|
| Γ/Bag historical admission | 3.6850 | 0.1014 | 0.028× [0.005–0.032] | 0.1204 | 0.901× [0.588–1.961] | 0.027× [0.026–0.031] |
| Γ/Bag historical right | 0.3427 | 0.2734 | 0.756× [0.298–0.938] | 0.2641 | 0.988× [0.848–1.068] | 0.921× [0.691–0.976] |
| Γ/Bag historical left | 1.2315 | 0.6716 | 0.561× [0.123–0.695] | 0.7767 | 1.001× [0.912–1.139] | 0.739× [0.638–0.790] |
| Γ/Bag receipts | 0.0232 | 0.0306 | 1.397× [0.095–1.594] | 0.0302 | 2.154× [1.904–3.565] | 1.356× [1.118–1.669] |
| Delta | 0.0240 | 0.0272 | 1.150× [0.822–1.329] | 0.0260 | 1.027× [0.993–1.126] | 1.245× [0.961–1.454] |
| Γ/Bag final antijoin | 1.2936 | 1.5349 | 1.192× [0.857–1.362] | 1.5923 | 0.960× [0.793–1.118] | 1.328× [1.126–1.440] |
| Γ/Bag seed | 57.2183 | 62.9942 | 1.081× [0.999–1.233] | 65.9099 | 0.943× [0.880–3.376] | 1.082× [1.047–1.157] |
| Γ/Bag historical join | 2.1654 | 3.1356 | 1.469× [0.724–1.546] | 3.1395 | 1.047× [0.994–1.172] | 1.494× [1.391–1.758] |
| Γ/Bag left scan | 0.5087 | 0.5681 | 1.129× [0.458–1.342] | 0.6163 | 1.033× [0.950–1.174] | 1.227× [1.110–1.593] |
| Γ/Bag final join | 2.2036 | 2.9764 | 1.357× [0.756–1.427] | 3.1269 | 0.978× [0.960–1.013] | 1.393× [1.311–1.561] |
| History | 0.8764 | 0.8508 | 1.087× [0.136–1.182] | 0.8058 | 1.035× [0.927–1.154] | 1.248× [1.151–1.379] |
| Γ/Bag right scan | 0.1873 | 0.2143 | 1.145× [0.691–1.209] | 0.2166 | 0.983× [0.900–1.018] | 1.175× [0.975–1.234] |
| Γ/Bag historical antijoin | 1.1880 | 1.6695 | 1.427× [0.829–1.498] | 1.6892 | 1.026× [0.961–1.050] | 1.468× [1.386–1.756] |
| Γ/Bag join | 2.0973 | 3.4385 | 1.642× [0.929–1.707] | 3.5723 | 1.036× [0.961–1.062] | 1.631× [1.523–1.711] |
| Retry | 0.0168 | 0.0262 | 1.549× [0.460–1.811] | 0.0243 | 1.036× [0.992–1.100] | 1.676× [1.237–2.026] |
| Γ/Bag antijoin | 1.1498 | 1.5805 | 1.373× [0.796–1.417] | 1.5786 | 1.016× [0.974–1.059] | 1.341× [1.255–1.382] |
| Delete | 0.7574 | 1.1376 | 1.438× [0.971–2.723] | 1.1823 | 0.922× [0.759–1.017] | 2.517× [1.263–2.889] |
| Γ/Bag mixed transaction | 0.7522 | 1.2213 | 1.655× [0.795–1.817] | 1.4007 | 0.936× [0.876–1.053] | 1.924× [1.608–1.975] |
| Insert | 0.6252 | 1.1823 | 1.780× [1.029–2.366] | 1.2827 | 0.925× [0.845–1.025] | 2.226× [1.250–2.583] |
| Update | 0.6272 | 1.1278 | 1.789× [0.790–2.500] | 1.1597 | 0.992× [0.836–1.044] | 2.072× [1.073–2.704] |
| Scalar mixed transaction | 0.6717 | 1.2502 | 1.762× [0.762–2.634] | 1.3561 | 0.892× [0.763–0.922] | 2.416× [1.320–3.496] |
| Redo | 0.6344 | 1.1837 | 1.889× [0.901–2.631] | 1.2480 | 0.958× [0.796–0.984] | 2.474× [1.258–3.433] |
| Inverse | 0.7415 | 1.1592 | 1.833× [1.016–2.570] | 1.1856 | 0.959× [0.818–0.979] | 2.723× [1.189–2.945] |
| Ordered top with ties | 0.3546 | 0.3234 | 0.888× [0.646–1.011] | 0.3152 | 0.983× [0.896–1.010] | 0.889× [0.626–1.116] |
| Filter | 0.1488 | 0.3986 | 2.605× [1.207–2.850] | 0.3934 | 0.939× [0.766–1.063] | 2.800× [1.489–3.272] |
| Scalar seed | 49.6328 | 105.1773 | 2.148× [1.732–2.684] | 101.7718 | 0.967× [0.292–0.982] | 2.448× [2.303–3.034] |
| Point | 0.0052 | 0.0275 | 5.381× [0.911–6.639] | 0.0253 | 1.100× [0.593–1.327] | 5.900× [3.039–7.080] |
| Watch init | 0.4486 | 2.7703 | 6.043× [1.457–7.309] | 2.1329 | 1.011× [0.394–1.995] | 5.193× [1.682–6.687] |
| Γ/Bag reopen | 1.3397 | 20.9880 | 15.670× [1.478–17.407] | 23.1291 | 0.976× [0.952–1.113] | 17.074× [15.556–18.556] |
| Historical point | 0.0146 | 0.3096 | 20.786× [0.491–25.544] | 0.2450 | 1.278× [1.254–1.650] | 30.397× [5.212–37.098] |
| Scalar reopen | 1.6363 | 34.3386 | 22.593× [0.555–33.475] | 32.1727 | 1.006× [0.944–1.036] | 29.232× [2.397–35.619] |
Порог 1.5×: медианы 16/31; все четыре пары на операцию 13/31.
Порог 3×: медианы 26/31; все четыре пары на операцию 26/31.

Largest measured remaining deficits are still replay/latency; historical point has a direct paired regression vs c1702 (1.278× [1.254–1.650]), not hidden by global average. Γ receipts also shows direct 2.154× [1.904–3.565], ~62.3vs30.2µs, despite separate SQLite-window c1703 median ~30.6µs vs c1702 ~33.3µs. This is a real reproduced paired direction in that window, not yet causally attributed to the compact index; rerun isolated before diagnosing. Read ordered results and exact raw samples.

### N4096 process resource evidence, plain release
- c1703-sqlite/scalar/A peak process RSS KiB samples [34640, 34516, 34564, 34872]; (CPU user,sys) s [(0.13, 0.02), (0.11, 0.03), (0.12, 0.02), (0.16, 0.02)].
- c1703-sqlite/scalar/B peak process RSS KiB samples [2304, 2304, 2304, 2304]; (CPU user,sys) s [(0.03, 0.0), (0.03, 0.0), (0.1, 0.07), (0.05, 0.02)].
- c1703-sqlite/gamma/cfmd peak process RSS KiB samples [31620, 31128, 31316, 31052]; (CPU user,sys) s not recorded in Γ timing harness.
- c1703-sqlite/gamma/sqlite peak process RSS KiB samples [3136, 3136, 3140, 3100]; (CPU user,sys) s not recorded in Γ timing harness.
- c1703-previous/scalar/A peak process RSS KiB samples [34688, 35180, 35048, 34980]; (CPU user,sys) s [(0.12, 0.02), (0.13, 0.0), (0.12, 0.02), (0.14, 0.0)].
- c1703-previous/scalar/B peak process RSS KiB samples [36484, 36592, 36408, 36764]; (CPU user,sys) s [(0.12, 0.02), (0.13, 0.01), (0.32, 0.05), (0.13, 0.02)].
- c1703-previous/gamma/cfmd peak process RSS KiB samples [31532, 31384, 31548, 31268]; (CPU user,sys) s not recorded in Γ timing harness.
- c1703-previous/gamma/sqlite peak process RSS KiB samples [31096, 31320, 31320, 31500]; (CPU user,sys) s not recorded in Γ timing harness.
- c1702-sqlite/scalar/A peak process RSS KiB samples [35816, 35896, 35816, 35936]; (CPU user,sys) s [(0.14, 0.03), (0.15, 0.06), (0.15, 0.03), (0.13, 0.02)].
- c1702-sqlite/scalar/B peak process RSS KiB samples [2304, 2304, 2304, 2304]; (CPU user,sys) s [(0.04, 0.0), (0.04, 0.05), (0.02, 0.01), (0.03, 0.0)].
- c1702-sqlite/gamma/cfmd peak process RSS KiB samples [31180, 31744, 31432, 31584]; (CPU user,sys) s not recorded in Γ timing harness.
- c1702-sqlite/gamma/sqlite peak process RSS KiB samples [3100, 3132, 3136, 3132]; (CPU user,sys) s not recorded in Γ timing harness.

## Large native-memory ladder
Scalar matched public authoritative seed N, 128 rows/transaction, five exact sample values, final COUNT and separate fresh-process reopen. Γ/Bag large scoped independently checked left/right/Join/AntiJoin masses over original case-insensitive fixture; base c1700, prior c1702 and current c1703; exact 31 raw N4096 matrix above remains independent. Phase rss/io every ~10ms, PSS every ~50ms (extra steady); separate RSS and PSS peaks need not coincide. Native launcher forks engine only after exec small C control image; target wait4 avoids Python inherited ~7 MiB HWM floor observed in CONT1299; for SQLite prefer revised native HWM in this report and explicit per-image /proc peaks from CONT1299, not the old wrapper value. CPU0; separate processes; warm OS cache across seed→reopen, no artificial drop-cache. CFMD flags and SQLite original WAL/FULL/no-close-checkpoint. Timeout scalar600s/Γ180s, watchdog sampled 4 GiB target RSS, native RLIMIT_AS 6 GiB, host remaining 1.5 GiB MemAvailable and ≥3 GiB disk; guarded failures never converted to values. Native memory unlike SQLite WAL cache stays hot; physical/causal guarantees differ, no equivalence claim beyond exact observable operation.

| Workload/engine | N | Phase | exit/oracle | abort | phase seconds | native HWM KiB | phase RSS anon/file/shm KiB | phase PSS anon/file/shm KiB | steady RSS KiB | Γ verification seconds/RSS (KiB) |
|---|---:|---|---|---|---:|---:|---:|---:|---:|---|
| gamma-1700-131072 | 131072 | reopen | 0/True | — | 0.995 | 247156 | 201528/16884/0 | 201332/16273/0 | 218680 | join 0.324s/243264KiB, anti 0.073s/247124KiB |
| gamma-1700-131072 | 131072 | seed | 0/True | — | 3.193 | 345148 | 297976/17540/0 | 294220/16926/0 | 316644 | join 0.325s/341540KiB, anti 0.070s/344920KiB |
| gamma-1700-32768 | 32768 | reopen | 0/True | — | 0.238 | 75912 | 49936/16980/0 | 47700/16378/0 | 67732 | join 0.070s/75036KiB, anti 0.017s/75832KiB |
| gamma-1700-32768 | 32768 | seed | 0/True | — | 0.714 | 100252 | 74392/17684/0 | 72176/17078/0 | 92772 | join 0.079s/99524KiB, anti 0.023s/100348KiB |
| gamma-1702-131072 | 131072 | reopen | 0/True | — | 1.122 | 247508 | 201144/17088/0 | 197224/16477/0 | 219016 | join 0.337s/243424KiB, anti 0.090s/247316KiB |
| gamma-1702-131072 | 131072 | seed | 0/True | — | 2.673 | 345076 | 298548/17460/0 | 296740/16846/0 | 316568 | join 0.362s/341472KiB, anti 0.080s/344904KiB |
| gamma-1702-32768 | 32768 | reopen | 0/True | — | 0.206 | 75936 | 49644/17040/0 | 43936/16438/0 | 67996 | join 0.128s/74996KiB, anti 0.018s/75848KiB |
| gamma-1702-32768 | 32768 | seed | 0/True | — | 0.582 | 100140 | 74620/17552/0 | 74692/16946/0 | 92644 | join 0.065s/99412KiB, anti 0.017s/100068KiB |
| gamma-1703-131072 | 131072 | reopen | 0/True | — | 0.992 | 241420 | 195040/17288/0 | 193892/16677/0 | 212972 | join 0.399s/237428KiB, anti 0.087s/241408KiB |
| gamma-1703-131072 | 131072 | seed | 0/True | — | 3.647 | 338980 | 292280/17892/0 | 290452/17278/0 | 310848 | join 0.402s/335496KiB, anti 0.087s/339016KiB |
| gamma-1703-32768 | 32768 | reopen | 0/True | — | 0.217 | 74348 | 48216/17176/0 | 48276/16565/0 | 66480 | join 0.072s/73460KiB, anti 0.018s/74208KiB |
| gamma-1703-32768 | 32768 | seed | 0/True | — | 0.601 | 98972 | 73552/17732/0 | 71268/17126/0 | 91284 | join 0.075s/98184KiB, anti 0.017s/98916KiB |
| gamma-sqlite-131072 | 131072 | reopen | 0/True | — | 0.053 | 4096 | 268/1472/0 | 268/809/0 | 2092 | join 0.051s/4112KiB, anti 0.050s/4112KiB |
| gamma-sqlite-131072 | 131072 | seed | 0/True | — | 2.357 | 4480 | 2764/1872/0 | 2764/1191/0 | 4636 | join 0.051s/4644KiB, anti 0.048s/4644KiB |
| gamma-sqlite-32768 | 32768 | reopen | 0/True | — | 0.062 | 2944 | 272/1344/0 | 272/681/0 | 1968 | join 0.012s/2976KiB, anti 0.010s/—KiB |
| gamma-sqlite-32768 | 32768 | seed | 0/True | — | 0.495 | 4352 | 2748/1744/0 | 2748/1063/0 | 4492 | join 0.031s/4500KiB, anti 0.010s/4500KiB |
| scalar-1702-1000000 | 1000000 | reopen | 0/True | — | 64.794 | 2427992 | 2279284/16980/0 | 2278904/16239/0 | 2297208 | — |
| scalar-1702-1000000 | 1000000 | seed | 0/True | — | 117.845 | 2969708 | 2818372/18988/0 | 2817704/18371/0 | 2837424 | — |
| scalar-1702-131072 | 131072 | reopen | 0/True | — | 3.381 | 333680 | 298244/16976/0 | 296724/16374/0 | 316328 | — |
| scalar-1702-131072 | 131072 | seed | 0/True | — | 7.159 | 405852 | 369276/18908/0 | 368204/18302/0 | 389224 | — |
| scalar-1702-32768 | 32768 | reopen | 0/True | — | 0.647 | 98032 | 75744/16976/0 | 74928/16374/0 | 93648 | — |
| scalar-1702-32768 | 32768 | seed | 0/True | — | 1.348 | 116568 | 93568/18968/0 | 91344/18362/0 | 112868 | — |
| scalar-1702-4096 | 4096 | reopen | 0/True | — | 0.040 | 29020 | 8836/17048/0 | —/—/— | 28400 | — |
| scalar-1702-4096 | 4096 | seed | 0/True | — | 0.130 | 31616 | 12432/18880/0 | 10652/18274/0 | 31688 | — |
| scalar-1703-1000000 | 1000000 | reopen | 0/True | — | 47.755 | 2105332 | 1956264/17068/0 | 1956264/16453/0 | 1974408 | — |
| scalar-1703-1000000 | 1000000 | seed | 0/True | — | 93.467 | 2655224 | 2503880/19000/0 | 2503932/18388/0 | 2522996 | — |
| scalar-1703-131072 | 131072 | reopen | 0/True | — | 2.529 | 291044 | 255688/16884/0 | 253904/16282/0 | 273924 | — |
| scalar-1703-131072 | 131072 | seed | 0/True | — | 6.099 | 364316 | 327632/19100/0 | 325896/18494/0 | 347560 | — |
| scalar-1703-32768 | 32768 | reopen | 0/True | — | 0.457 | 87068 | 64400/16984/0 | 63548/16382/0 | 82704 | — |
| scalar-1703-32768 | 32768 | seed | 0/True | — | 1.554 | 105572 | 82328/19044/0 | 81780/18438/0 | 101784 | — |
| scalar-1703-4096 | 4096 | reopen | 0/True | — | 0.031 | 27980 | 8812/17380/0 | —/—/— | 27192 | — |
| scalar-1703-4096 | 4096 | seed | 0/True | — | 0.152 | 30496 | 11120/19104/0 | 8344/18498/0 | 30432 | — |
| scalar-sqlite-1000000 | 1000000 | reopen | 0/True | — | 0.136 | 4736 | 268/2172/0 | 268/1285/0 | 2872 | — |
| scalar-sqlite-1000000 | 1000000 | seed | 0/True | — | 13.035 | 5248 | 2708/2596/0 | 2708/1922/0 | 5304 | — |
| scalar-sqlite-131072 | 131072 | reopen | 0/True | — | 0.019 | 3200 | 272/1372/0 | —/—/— | 2040 | — |
| scalar-sqlite-131072 | 131072 | seed | 0/True | — | 1.581 | 4480 | 2688/1796/0 | 2688/1132/0 | 4484 | — |
| scalar-sqlite-32768 | 32768 | reopen | 0/True | — | 0.005 | 2048 | —/—/— | —/—/— | 1940 | — |
| scalar-sqlite-32768 | 32768 | seed | 0/True | — | 0.418 | 4096 | 2500/1692/0 | 2424/1035/0 | 4200 | — |
| scalar-sqlite-4096 | 4096 | reopen | 0/True | — | 0.001 | 1792 | —/—/— | —/—/— | 1940 | — |
| scalar-sqlite-4096 | 4096 | seed | 0/True | — | 0.051 | 2176 | 548/1692/0 | 548/1035/0 | 2280 | — |

- Scalar 4,096 seed: 31,616 → 30,496 KiB (+3.54% decrease); native SQLite 2176 KiB. No extrapolation.
- Scalar 4,096 reopen: 29,020 → 27,980 KiB (+3.58% decrease); native SQLite 1792 KiB. No extrapolation.
- Scalar 32,768 seed: 116,568 → 105,572 KiB (+9.43% decrease); native SQLite 4096 KiB. No extrapolation.
- Scalar 32,768 reopen: 98,032 → 87,068 KiB (+11.18% decrease); native SQLite 2048 KiB. No extrapolation.
- Scalar 131,072 seed: 405,852 → 364,316 KiB (+10.23% decrease); native SQLite 4480 KiB. No extrapolation.
- Scalar 131,072 reopen: 333,680 → 291,044 KiB (+12.78% decrease); native SQLite 3200 KiB. No extrapolation.
- Scalar 1,000,000 seed: 2,969,708 → 2,655,224 KiB (+10.59% decrease); native SQLite 5248 KiB. No extrapolation.
- Scalar 1,000,000 reopen: 2,427,992 → 2,105,332 KiB (+13.29% decrease); native SQLite 4736 KiB. No extrapolation.

Allocator-causal comparison at N131072: Persistent live 104,337,512 → 69,366,000 B in both phases (−33.5%). Global live after seed 341,239,503 → 300,307,727 B and after fresh replay 278,165,321 → 237,233,545 B (−40,931,776 B each). Therefore this is retained ownership, not RSS sample noise. Global total requests (including grows) seed 3,074,706,468 → 2,968,377,556 B and reopen 1,360,072,981 → 1,253,285,781 B; actual timings reported from separate native runs.
Original c1703 #16 matrix executed against immutable scoped binary, 72/72 physical crash points; test harness 3 passed with original source/migration workers. Other original test filters with 0 exits above have nonempty results (separate exact archive/lineage/fence; full workspace not implied).

## Allocator profile and actual next owner
Baseline c1702 HeapProbe N131072: 341,239,503 B retained after seed; 278,165,321 B after open. Same 104,337,512 B persistent-domain live both; actual Global already contains the tracked domains. Heaptrack N32768 strongest common stack typed History coordinate pages plus branch bounds ~13.29 MB (non-overlapping rounded stack bins). Large anonymous resident confirmed, c1702 malloc_trim diagnostic had negligible effect, all owner census drops when DB closes. Candidate c1703 changed exactly that index. Flat factorization works for fixed scopes; c1704 scopes data-variable parent edges as compound local key instead of nesting one page per parent.
Isolated c1704 forward scope: ordinary native PREPARE had independently decoded Carrier row and canonical request copies, same retained content as a typed live COMMIT. Only after original exact whole-projection matching, try to share the original Arc/PayloadVec inside uniquely mutable committed binding. Raw intent vs realized identity, source epoch, physical/WAL frame and cold decode untouched. No new fallback and no claim covering unexecuted live app attestations, published timings or remaining role domains.
Forward c1704 status {'c1704-native-owner-test.initial': '101', 'c1704-native-owner-test': '0'}, is not present in the selected c1703 source archive. Initial c1704 fixture intentionally retained legacy realized row projection accidentally; independent decoder correctly cleared it, so initial exit 101 was not accepted. Exact fixture uses canonical producer form (no legacy realized duplication), with wrong-raw and same-owner proofs in retry.

### c1703 N131072 instrumented reopen.stdout
Fields: phase,domain,allocation calls,grows,frees,cumulative requested bytes,live bytes,peak absolute live bytes. Nested domains overlap Global; do not sum.
```csv
ALLOC_TOTAL,reopen,global,6064808,192661,4688536,1253285781,237233545,237813312
ALLOC_TOTAL,reopen,persistent,1882876,93300,1691049,494841000,69366000,69541064
ALLOC_TOTAL,reopen,native,23549,13311,7163,27332592,17039464,17044112
ALLOC_TOTAL,reopen,physical,5267,1026,4991,1805488,35163,36924
ALLOC_TOTAL,reopen,metadata,77895,46090,77895,111838184,0,21552
ALLOC_TOTAL,reopen,history,131079,6,7,7604448,7602176,7602176
ALLOC_TOTAL,reopen,history_scratch,6145,20480,6145,100172064,0,74016
ALLOC_TOTAL,reopen,journal,1,0,1,37456,0,37456
ALLOC_TOTAL,reopen,codec,1027,3072,1027,124560,0,655
ALLOC_TOTAL,reopen,value,133120,0,0,16990208,16990208,16990208
ALLOC_TOTAL,steady,global,6064892,192661,4688587,1253303661,237240817,237813312
ALLOC_TOTAL,steady,persistent,1882876,93300,1691049,494841000,69366000,69541064
ALLOC_TOTAL,steady,native,23549,13311,7163,27332592,17039464,17044112
ALLOC_TOTAL,steady,physical,5267,1026,4991,1805488,35163,36924
ALLOC_TOTAL,steady,metadata,77896,46090,77896,111838280,0,21552
ALLOC_TOTAL,steady,history,131079,6,7,7604448,7602176,7602176
ALLOC_TOTAL,steady,history_scratch,6145,20480,6145,100172064,0,74016
ALLOC_TOTAL,steady,journal,1,0,1,37456,0,37456
ALLOC_TOTAL,steady,codec,1027,3072,1027,124560,0,655
ALLOC_TOTAL,steady,value,133120,0,0,16990208,16990208,16990208
ALLOC_TOTAL,verify,global,6195994,192676,4819689,1272182869,237240817,252971625
ALLOC_TOTAL,verify,persistent,1882876,93300,1691049,494841000,69366000,69541064
ALLOC_TOTAL,verify,native,23550,13311,7164,27332688,17039464,17044112
ALLOC_TOTAL,verify,physical,5267,1026,4991,1805488,35163,36924
ALLOC_TOTAL,verify,metadata,77898,46090,77898,111838472,0,21552
ALLOC_TOTAL,verify,history,131079,6,7,7604448,7602176,7602176
ALLOC_TOTAL,verify,history_scratch,6145,20480,6145,100172064,0,74016
ALLOC_TOTAL,verify,journal,1,0,1,37456,0,37456
ALLOC_TOTAL,verify,codec,1027,3072,1027,124560,0,655
ALLOC_TOTAL,verify,value,133120,0,0,16990208,16990208,16990208
ALLOC_TOTAL,allocator_trim_diagnostic,global,6195995,192676,4819690,1272182870,237240817,252971625
ALLOC_TOTAL,allocator_trim_diagnostic,persistent,1882876,93300,1691049,494841000,69366000,69541064
ALLOC_TOTAL,allocator_trim_diagnostic,native,23550,13311,7164,27332688,17039464,17044112
ALLOC_TOTAL,allocator_trim_diagnostic,physical,5267,1026,4991,1805488,35163,36924
ALLOC_TOTAL,allocator_trim_diagnostic,metadata,77898,46090,77898,111838472,0,21552
ALLOC_TOTAL,allocator_trim_diagnostic,history,131079,6,7,7604448,7602176,7602176
ALLOC_TOTAL,allocator_trim_diagnostic,history_scratch,6145,20480,6145,100172064,0,74016
ALLOC_TOTAL,allocator_trim_diagnostic,journal,1,0,1,37456,0,37456
ALLOC_TOTAL,allocator_trim_diagnostic,codec,1027,3072,1027,124560,0,655
ALLOC_TOTAL,allocator_trim_diagnostic,value,133120,0,0,16990208,16990208,16990208
ALLOC_TOTAL,close,global,6195995,192676,6195987,1272182870,1849,252971625
ALLOC_TOTAL,close,persistent,1882876,93300,1882876,494841000,0,69541064
ALLOC_TOTAL,close,native,23550,13311,23550,27332688,0,17044112
ALLOC_TOTAL,close,physical,5267,1026,5267,1805488,0,36924
ALLOC_TOTAL,close,metadata,77898,46090,77898,111838472,0,21552
ALLOC_TOTAL,close,history,131079,6,131079,7604448,0,7602176
ALLOC_TOTAL,close,history_scratch,6145,20480,6145,100172064,0,74016
ALLOC_TOTAL,close,journal,1,0,1,37456,0,37456
ALLOC_TOTAL,close,codec,1027,3072,1027,124560,0,655
ALLOC_TOTAL,close,value,133120,0,133120,16990208,0,16990208
```
### c1703 N131072 instrumented seed.stdout
Fields: phase,domain,allocation calls,grows,frees,cumulative requested bytes,live bytes,peak absolute live bytes. Nested domains overlap Global; do not sum.
```csv
ALLOC_TOTAL,create,global,391,2,217,274372,35511,83264
ALLOC_TOTAL,create,persistent,21,0,5,3840,3008,3040
ALLOC_TOTAL,create,native,2,0,2,2112,0,2112
ALLOC_TOTAL,create,physical,5,2,3,432,203,251
ALLOC_TOTAL,create,metadata,1,0,1,4096,0,4096
ALLOC_TOTAL,create,history,0,0,0,0,0,0
ALLOC_TOTAL,create,history_scratch,0,0,0,0,0,0
ALLOC_TOTAL,create,journal,0,0,0,0,0,0
ALLOC_TOTAL,create,codec,5,0,5,197633,0,65536
ALLOC_TOTAL,create,value,0,0,0,0,0,0
ALLOC_TOTAL,seed,global,13311395,309381,11276652,2968377556,300307727,301057071
ALLOC_TOTAL,seed,persistent,2666255,169076,2474428,692061256,69366000,69807472
ALLOC_TOTAL,seed,native,23549,13311,7163,27334544,17039464,17044112
ALLOC_TOTAL,seed,physical,5267,1026,4991,1805488,35163,36924
ALLOC_TOTAL,seed,metadata,600135,46090,600135,161072104,0,20480
ALLOC_TOTAL,seed,history,131079,6,7,7604448,7602176,7602176
ALLOC_TOTAL,seed,history_scratch,6145,20480,6145,100172064,0,74016
ALLOC_TOTAL,seed,journal,2048,10240,2048,134217728,0,65536
ALLOC_TOTAL,seed,codec,1029,3072,1029,320513,0,65536
ALLOC_TOTAL,seed,value,265216,0,131072,33898496,17121280,17121280
ALLOC_TOTAL,steady,global,13311410,309381,11276667,2968380468,300307727,301057071
ALLOC_TOTAL,steady,persistent,2666255,169076,2474428,692061256,69366000,69807472
ALLOC_TOTAL,steady,native,23549,13311,7163,27334544,17039464,17044112
ALLOC_TOTAL,steady,physical,5267,1026,4991,1805488,35163,36924
ALLOC_TOTAL,steady,metadata,600136,46090,600136,161072200,0,20480
ALLOC_TOTAL,steady,history,131079,6,7,7604448,7602176,7602176
ALLOC_TOTAL,steady,history_scratch,6145,20480,6145,100172064,0,74016
ALLOC_TOTAL,steady,journal,2048,10240,2048,134217728,0,65536
ALLOC_TOTAL,steady,codec,1029,3072,1029,320513,0,65536
ALLOC_TOTAL,steady,value,265216,0,131072,33898496,17121280,17121280
ALLOC_TOTAL,verify,global,13442512,309396,11407769,2987259676,300307727,316038535
ALLOC_TOTAL,verify,persistent,2666255,169076,2474428,692061256,69366000,69807472
ALLOC_TOTAL,verify,native,23550,13311,7164,27334640,17039464,17044112
ALLOC_TOTAL,verify,physical,5267,1026,4991,1805488,35163,36924
ALLOC_TOTAL,verify,metadata,600138,46090,600138,161072392,0,20480
ALLOC_TOTAL,verify,history,131079,6,7,7604448,7602176,7602176
ALLOC_TOTAL,verify,history_scratch,6145,20480,6145,100172064,0,74016
ALLOC_TOTAL,verify,journal,2048,10240,2048,134217728,0,65536
ALLOC_TOTAL,verify,codec,1029,3072,1029,320513,0,65536
ALLOC_TOTAL,verify,value,265216,0,131072,33898496,17121280,17121280
ALLOC_TOTAL,allocator_trim_diagnostic,global,13442513,309396,11407770,2987259677,300307727,316038535
ALLOC_TOTAL,allocator_trim_diagnostic,persistent,2666255,169076,2474428,692061256,69366000,69807472
ALLOC_TOTAL,allocator_trim_diagnostic,native,23550,13311,7164,27334640,17039464,17044112
ALLOC_TOTAL,allocator_trim_diagnostic,physical,5267,1026,4991,1805488,35163,36924
ALLOC_TOTAL,allocator_trim_diagnostic,metadata,600138,46090,600138,161072392,0,20480
ALLOC_TOTAL,allocator_trim_diagnostic,history,131079,6,7,7604448,7602176,7602176
ALLOC_TOTAL,allocator_trim_diagnostic,history_scratch,6145,20480,6145,100172064,0,74016
ALLOC_TOTAL,allocator_trim_diagnostic,journal,2048,10240,2048,134217728,0,65536
ALLOC_TOTAL,allocator_trim_diagnostic,codec,1029,3072,1029,320513,0,65536
ALLOC_TOTAL,allocator_trim_diagnostic,value,265216,0,131072,33898496,17121280,17121280
ALLOC_TOTAL,close,global,13442513,309396,13442505,2987259677,1847,316038535
ALLOC_TOTAL,close,persistent,2666255,169076,2666255,692061256,0,69807472
ALLOC_TOTAL,close,native,23550,13311,23550,27334640,0,17044112
ALLOC_TOTAL,close,physical,5267,1026,5267,1805488,0,36924
ALLOC_TOTAL,close,metadata,600138,46090,600138,161072392,0,20480
ALLOC_TOTAL,close,history,131079,6,131079,7604448,0,7602176
ALLOC_TOTAL,close,history_scratch,6145,20480,6145,100172064,0,74016
ALLOC_TOTAL,close,journal,2048,10240,2048,134217728,0,65536
ALLOC_TOTAL,close,codec,1029,3072,1029,320513,0,65536
ALLOC_TOTAL,close,value,265216,0,265216,33898496,0,17121280
```

## Forward native recovery research (not a benchmark or closure claim)
# R&D — separated cold wall vs retained memory debt after c1703
- At N1M, scalar source remains far from SQLite: whole object-first model/Carrier/current B1 plus retained raw Γ receipts and full historical conflict index exist in heap. With history guarantees kept, near a few MiB is not plausible merely by smaller structs; SQLite uses a bounded on-disk page-cache and reconstructs a WAL page index, not our exact semantic commit timeline. Do not equate exact inputs/durability with a fully equivalent guarantee or force SQLite to eagerly keep content it does not need.
- Smaller c1703 index: proof is static injective product decomposition into schema scope and local raw coordinate, with each projected sequence order-preserving. Geometry under dynamic parent prefix alone can explode tree count; c1704 keeps pair as one local key. Independent old oracle checks all lanes and exact effect foreign keys.
- Different prior measured debt: hot retained PREPARE's independently decoded Carrier/payload and COMMIT's already-issued equivalent Carrier persist separately. c1704 coalesces only after whole original comparison, hot publication only, unique pending descriptor, no alias evasion. Cold already sources exact Carrier from independently scanned WAL and matching durable receipts; do not promise improvement on cold from this cut. Main proof not CPU timing. Drops of old duplicate may move into normal hot writer turn; instrument separately, preserve migration fixed residual.
- Shared reopen CPU subgraph: recovered Regular edges submit SourceIssuedSchemaReceipts410::exact_relation_effects643 into prepare_combined_volatile387; that is one B1 advance already, not two. publish_private_replay1085 already retires old cell root before exact history writes and retains external pins by COW. Repeating either wouldn't be a fix. Next phase evidence: per-batch cold exact B1/prepare/validation/history requested bytes and visited nodes, compare scalar and Γ; run instrumented smaller N before touching target. Dense upsert_page1064 builds touched branch/leaf pages regardless of unique private source. Potential unified ownership-aware ordered overlay: consume old page if exact unique/same allocator issuer, preserving immutable old pinned data otherwise; prove new sorted leaf sequence = stable merge under original exact coordinate, branch bounds from each child's unchanged/patched upper key, moved values never copied or interpreted differently; no alternate query routing. This attacks allocated traffic, not a proof of near-SQLite steady RSS.
- Long-term native paged authority: canonical immutable run/page IDs, scoped authenticated WAL locator with proof-carrying role/index pages, bounded hot page pin/cache, decouple retained exact history from whole expanded heap. Need cold validation/forge oracle, read view pin across old checkpoint/replacement, durable compaction/epoch release, encryption/no-plaintext spill, fallback-free all existing domains. Evaluate against full original 31 diagnosis and ZDM instead of claim from one fixture. Avoid new format until cost and proof justify keeping existing layout vs real authority improvement (legacy compatibility is not required).


## Raw finished memory summaries: CPU user/sys, I/O, RSS/PSS and bytes on disk
<details><summary>gamma-1700-131072/reopen.json</summary>

```json
{
  "binary": "large-gamma-base",
  "mode": "reopen",
  "n": 131072,
  "utc": "2026-12-03T18:24:51.693331+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 247156,
  "rss_accounting": "native_wait4",
  "cpu_user": 1.362758,
  "cpu_sys": 0.082602,
  "wall_s": 1.5931465910002771,
  "events": [
    [
      0.0025973850001719256,
      "begin",
      "reopen"
    ],
    [
      0.9972850480003217,
      "end",
      "reopen"
    ],
    [
      0.9972899150002377,
      "begin",
      "steady"
    ],
    [
      1.0975321860000804,
      "end",
      "steady"
    ],
    [
      1.0975375840002926,
      "begin",
      "left"
    ],
    [
      1.098504879000302,
      "end",
      "left"
    ],
    [
      1.0986036869999225,
      "begin",
      "right"
    ],
    [
      1.0986064910002824,
      "end",
      "right"
    ],
    [
      1.0986085039999125,
      "begin",
      "join"
    ],
    [
      1.4222193909999987,
      "end",
      "join"
    ],
    [
      1.4222245380001368,
      "begin",
      "anti"
    ],
    [
      1.4952078110000002,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "reopen": 0.9946876630001498,
    "steady": 0.10024227099984273,
    "left": 0.0009672950000094716,
    "right": 2.8040003599016927e-06,
    "join": 0.3236108870000862,
    "anti": 0.0729832729998634
  },
  "phase_max": {
    "startup": {
      "VmHWM": 228,
      "VmRSS": 228,
      "RssAnon": 108,
      "RssFile": 120,
      "RssShmem": 0,
      "rchar": 1524,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "reopen": {
      "VmHWM": 218412,
      "VmRSS": 218412,
      "RssAnon": 201528,
      "RssFile": 16884,
      "RssShmem": 0,
      "rchar": 18593271,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 217605,
      "Pss_Anon": 201332,
      "Pss_File": 16273,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 218680,
      "VmRSS": 218680,
      "RssAnon": 201728,
      "RssFile": 16952,
      "RssShmem": 0,
      "rchar": 18593527,
      "wchar": 55,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 218066,
      "Pss_Anon": 201728,
      "Pss_File": 16338,
      "Pss_Shmem": 0
    },
    "join": {
      "VmHWM": 243264,
      "VmRSS": 243264,
      "RssAnon": 224856,
      "RssFile": 18408,
      "RssShmem": 0,
      "rchar": 18593527,
      "wchar": 189,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 241978,
      "Pss_Anon": 224184,
      "Pss_File": 17794,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 247124,
      "VmRSS": 247124,
      "RssAnon": 228588,
      "RssFile": 18536,
      "RssShmem": 0,
      "rchar": 18593527,
      "wchar": 238,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 246602,
      "Pss_Anon": 228680,
      "Pss_File": 17922,
      "Pss_Shmem": 0
    },
    "between": {
      "VmHWM": 247156,
      "VmRSS": 245052,
      "RssAnon": 226452,
      "RssFile": 18600,
      "RssShmem": 0,
      "rchar": 18593527,
      "wchar": 282,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 244438,
      "Pss_Anon": 226452,
      "Pss_File": 17986,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 218412,
      "VmRSS": 218412,
      "RssAnon": 201528,
      "RssFile": 16884,
      "RssShmem": 0,
      "rchar": 18593271,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 218680,
      "VmRSS": 218680,
      "RssAnon": 201728,
      "RssFile": 16952,
      "RssShmem": 0,
      "rchar": 18593527,
      "wchar": 55,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 218066,
      "Pss_Anon": 201728,
      "Pss_File": 16338,
      "Pss_Shmem": 0
    },
    "left": {},
    "right": {},
    "join": {
      "VmHWM": 243264,
      "VmRSS": 243264,
      "RssAnon": 224856,
      "RssFile": 18408,
      "RssShmem": 0,
      "rchar": 18593527,
      "wchar": 189,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "anti": {
      "VmHWM": 247124,
      "VmRSS": 247124,
      "RssAnon": 228588,
      "RssFile": 18536,
      "RssShmem": 0,
      "rchar": 18593527,
      "wchar": 238,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 246602,
      "Pss_Anon": 228680,
      "Pss_File": 17922,
      "Pss_Shmem": 0
    }
  },
  "final_sample": {
    "VmHWM": 247156,
    "VmRSS": 245052,
    "RssAnon": 226452,
    "RssFile": 18600,
    "RssShmem": 0,
    "rchar": 18593527,
    "wchar": 282,
    "read_bytes": 0,
    "write_bytes": 0
  },
  "files": {
    "main.db": {
      "bytes": 18596556,
      "blocks": 18599936
    }
  },
  "last_progress": []
}
```

</details>

<details><summary>gamma-1700-131072/seed.json</summary>

```json
{
  "binary": "large-gamma-base",
  "mode": "seed",
  "n": 131072,
  "utc": "2026-12-03T18:24:47.848498+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 345148,
  "rss_accounting": "native_wait4",
  "cpu_user": 1.864126,
  "cpu_sys": 0.664666,
  "wall_s": 3.844247600000017,
  "events": [
    [
      0.0026006789998973545,
      "begin",
      "create"
    ],
    [
      0.006695248999676551,
      "end",
      "create"
    ],
    [
      0.006698834999951941,
      "begin",
      "seed"
    ],
    [
      3.1999328120000428,
      "end",
      "seed"
    ],
    [
      3.1999379099997896,
      "begin",
      "steady"
    ],
    [
      3.300051512999744,
      "end",
      "steady"
    ],
    [
      3.3000554289997126,
      "begin",
      "left"
    ],
    [
      3.300499076000051,
      "end",
      "left"
    ],
    [
      3.3005011089999243,
      "begin",
      "right"
    ],
    [
      3.3005038429996603,
      "end",
      "right"
    ],
    [
      3.3005056749998403,
      "begin",
      "join"
    ],
    [
      3.6255755419997513,
      "end",
      "join"
    ],
    [
      3.6255810309999106,
      "begin",
      "anti"
    ],
    [
      3.6951679280000462,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "create": 0.004094569999779196,
    "seed": 3.193233977000091,
    "steady": 0.10011360299995431,
    "left": 0.00044364700033838744,
    "right": 2.7339997359376866e-06,
    "join": 0.32506986699991103,
    "anti": 0.06958689700013565
  },
  "phase_max": {
    "startup": {
      "VmHWM": 212,
      "VmRSS": 212,
      "RssAnon": 100,
      "RssFile": 112,
      "RssShmem": 0,
      "rchar": 0,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "seed": {
      "VmHWM": 315516,
      "VmRSS": 315516,
      "RssAnon": 297976,
      "RssFile": 17540,
      "RssShmem": 0,
      "rchar": 10935,
      "wchar": 18519524,
      "read_bytes": 0,
      "write_bytes": 26873856,
      "Pss": 311146,
      "Pss_Anon": 294220,
      "Pss_File": 16926,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 316644,
      "VmRSS": 316644,
      "RssAnon": 299104,
      "RssFile": 17540,
      "RssShmem": 0,
      "rchar": 10935,
      "wchar": 18592600,
      "read_bytes": 0,
      "write_bytes": 26980352,
      "Pss": 316030,
      "Pss_Anon": 299104,
      "Pss_File": 16926,
      "Pss_Shmem": 0
    },
    "join": {
      "VmHWM": 341540,
      "VmRSS": 341540,
      "RssAnon": 322792,
      "RssFile": 18748,
      "RssShmem": 0,
      "rchar": 10935,
      "wchar": 18592734,
      "read_bytes": 0,
      "write_bytes": 26980352,
      "Pss": 339830,
      "Pss_Anon": 321696,
      "Pss_File": 18134,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 344920,
      "VmRSS": 344920,
      "RssAnon": 326044,
      "RssFile": 18876,
      "RssShmem": 0,
      "rchar": 10935,
      "wchar": 18592783,
      "read_bytes": 0,
      "write_bytes": 26980352,
      "Pss": 344438,
      "Pss_Anon": 326176,
      "Pss_File": 18262,
      "Pss_Shmem": 0
    },
    "between": {
      "VmHWM": 345148,
      "VmRSS": 342960,
      "RssAnon": 324084,
      "RssFile": 18876,
      "RssShmem": 0,
      "rchar": 10935,
      "wchar": 18592827,
      "read_bytes": 0,
      "write_bytes": 26980352,
      "Pss": 342346,
      "Pss_Anon": 324084,
      "Pss_File": 18262,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 315516,
      "VmRSS": 315516,
      "RssAnon": 297976,
      "RssFile": 17540,
      "RssShmem": 0,
      "rchar": 10935,
      "wchar": 18519524,
      "read_bytes": 0,
      "write_bytes": 26873856
    },
    "steady": {
      "VmHWM": 316644,
      "VmRSS": 316644,
      "RssAnon": 299104,
      "RssFile": 17540,
      "RssShmem": 0,
      "rchar": 10935,
      "wchar": 18592600,
      "read_bytes": 0,
      "write_bytes": 26980352,
      "Pss": 316030,
      "Pss_Anon": 299104,
      "Pss_File": 16926,
      "Pss_Shmem": 0
    },
    "left": {},
    "right": {},
    "join": {
      "VmHWM": 341540,
      "VmRSS": 341540,
      "RssAnon": 322792,
      "RssFile": 18748,
      "RssShmem": 0,
      "rchar": 10935,
      "wchar": 18592734,
      "read_bytes": 0,
      "write_bytes": 26980352
    },
    "anti": {
      "VmHWM": 344920,
      "VmRSS": 344920,
      "RssAnon": 326044,
      "RssFile": 18876,
      "RssShmem": 0,
      "rchar": 10935,
      "wchar": 18592783,
      "read_bytes": 0,
      "write_bytes": 26980352,
      "Pss": 344438,
      "Pss_Anon": 326176,
      "Pss_File": 18262,
      "Pss_Shmem": 0
    }
  },
  "final_sample": {
    "VmHWM": 345148,
    "VmRSS": 342960,
    "RssAnon": 324084,
    "RssFile": 18876,
    "RssShmem": 0,
    "rchar": 10935,
    "wchar": 18592827,
    "read_bytes": 0,
    "write_bytes": 26980352
  },
  "files": {
    "main.db": {
      "bytes": 18596556,
      "blocks": 18599936
    }
  },
  "last_progress": [
    [
      "PROGRESS",
      "1024",
      "32704"
    ]
  ]
}
```

</details>

<details><summary>gamma-1700-32768/reopen.json</summary>

```json
{
  "binary": "large-gamma-base",
  "mode": "reopen",
  "n": 32768,
  "utc": "2026-12-03T18:24:29.815319+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 75912,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.328554,
  "cpu_sys": 0.020267,
  "wall_s": 0.45750641099994027,
  "events": [
    [
      0.0032645989999764424,
      "begin",
      "reopen"
    ],
    [
      0.24141508200000317,
      "end",
      "reopen"
    ],
    [
      0.24141944900020462,
      "begin",
      "steady"
    ],
    [
      0.3454133870000078,
      "end",
      "steady"
    ],
    [
      0.3454198260001249,
      "begin",
      "left"
    ],
    [
      0.34542313100018873,
      "end",
      "left"
    ],
    [
      0.3454258550000304,
      "begin",
      "right"
    ],
    [
      0.34542868000016824,
      "end",
      "right"
    ],
    [
      0.3454311130003589,
      "begin",
      "join"
    ],
    [
      0.4158771840002373,
      "end",
      "join"
    ],
    [
      0.4158931480001229,
      "begin",
      "anti"
    ],
    [
      0.43292338200035374,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "reopen": 0.23815048300002672,
    "steady": 0.10399393799980317,
    "left": 3.305000063846819e-06,
    "right": 2.8250001378182787e-06,
    "join": 0.07044607099987843,
    "anti": 0.01703023400023085
  },
  "phase_max": {
    "startup": {
      "VmHWM": 180,
      "VmRSS": 180,
      "RssAnon": 100,
      "RssFile": 80,
      "RssShmem": 0,
      "rchar": 0,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "reopen": {
      "VmHWM": 66916,
      "VmRSS": 66916,
      "RssAnon": 49936,
      "RssFile": 16980,
      "RssShmem": 0,
      "rchar": 4595623,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 64078,
      "Pss_Anon": 47700,
      "Pss_File": 16378,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 67732,
      "VmRSS": 67732,
      "RssAnon": 50748,
      "RssFile": 16984,
      "RssShmem": 0,
      "rchar": 4595879,
      "wchar": 55,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 67126,
      "Pss_Anon": 50748,
      "Pss_File": 16378,
      "Pss_Shmem": 0
    },
    "join": {
      "VmHWM": 75036,
      "VmRSS": 75036,
      "RssAnon": 56404,
      "RssFile": 18632,
      "RssShmem": 0,
      "rchar": 4595879,
      "wchar": 188,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 73686,
      "Pss_Anon": 55660,
      "Pss_File": 18026,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 75832,
      "VmRSS": 75832,
      "RssAnon": 57072,
      "RssFile": 18760,
      "RssShmem": 0,
      "rchar": 4595879,
      "wchar": 236,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "between": {
      "VmHWM": 75912,
      "VmRSS": 75724,
      "RssAnon": 56964,
      "RssFile": 18760,
      "RssShmem": 0,
      "rchar": 4595879,
      "wchar": 278,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 75118,
      "Pss_Anon": 56964,
      "Pss_File": 18154,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 66916,
      "VmRSS": 66916,
      "RssAnon": 49936,
      "RssFile": 16980,
      "RssShmem": 0,
      "rchar": 4595623,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 67732,
      "VmRSS": 67732,
      "RssAnon": 50748,
      "RssFile": 16984,
      "RssShmem": 0,
      "rchar": 4595879,
      "wchar": 55,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 67126,
      "Pss_Anon": 50748,
      "Pss_File": 16378,
      "Pss_Shmem": 0
    },
    "left": {},
    "right": {},
    "join": {
      "VmHWM": 75036,
      "VmRSS": 75036,
      "RssAnon": 56404,
      "RssFile": 18632,
      "RssShmem": 0,
      "rchar": 4595879,
      "wchar": 188,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "anti": {
      "VmHWM": 75832,
      "VmRSS": 75832,
      "RssAnon": 57072,
      "RssFile": 18760,
      "RssShmem": 0,
      "rchar": 4595879,
      "wchar": 236,
      "read_bytes": 0,
      "write_bytes": 0
    }
  },
  "final_sample": {
    "VmHWM": 75912,
    "VmRSS": 75724,
    "RssAnon": 56964,
    "RssFile": 18760,
    "RssShmem": 0,
    "rchar": 4595879,
    "wchar": 278,
    "read_bytes": 0,
    "write_bytes": 0,
    "Pss": 75118,
    "Pss_Anon": 56964,
    "Pss_File": 18154,
    "Pss_Shmem": 0
  },
  "files": {
    "main.db": {
      "bytes": 4598908,
      "blocks": 4599808
    }
  },
  "last_progress": []
}
```

</details>

<details><summary>gamma-1700-32768/seed.json</summary>

```json
{
  "binary": "large-gamma-base",
  "mode": "seed",
  "n": 32768,
  "utc": "2026-12-03T18:24:28.833303+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 100252,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.4959,
  "cpu_sys": 0.122995,
  "wall_s": 0.9813725369999702,
  "events": [
    [
      0.00612465800031714,
      "begin",
      "create"
    ],
    [
      0.018602492000354687,
      "end",
      "create"
    ],
    [
      0.01860582700010127,
      "begin",
      "seed"
    ],
    [
      0.7324835740000708,
      "end",
      "seed"
    ],
    [
      0.7324893929999234,
      "begin",
      "steady"
    ],
    [
      0.8325964820000991,
      "end",
      "steady"
    ],
    [
      0.8326013290002265,
      "begin",
      "left"
    ],
    [
      0.8329654570002276,
      "end",
      "left"
    ],
    [
      0.8329675899999529,
      "begin",
      "right"
    ],
    [
      0.8329699330001858,
      "end",
      "right"
    ],
    [
      0.8329715260001649,
      "begin",
      "join"
    ],
    [
      0.9116267340000377,
      "end",
      "join"
    ],
    [
      0.9116346260002501,
      "begin",
      "anti"
    ],
    [
      0.9345022160000553,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "create": 0.012477834000037547,
    "seed": 0.7138777469999695,
    "steady": 0.10010708900017562,
    "left": 0.0003641280000010738,
    "right": 2.3430002329405397e-06,
    "join": 0.0786552079998728,
    "anti": 0.022867589999805205
  },
  "phase_max": {
    "startup": {
      "VmHWM": 184,
      "VmRSS": 184,
      "RssAnon": 104,
      "RssFile": 80,
      "RssShmem": 0,
      "rchar": 0,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "create": {
      "VmHWM": 12212,
      "VmRSS": 12212,
      "RssAnon": 444,
      "RssFile": 11768,
      "RssShmem": 0,
      "rchar": 7770,
      "wchar": 4115,
      "read_bytes": 16838656,
      "write_bytes": 4096
    },
    "seed": {
      "VmHWM": 92076,
      "VmRSS": 92076,
      "RssAnon": 74392,
      "RssFile": 17684,
      "RssShmem": 0,
      "rchar": 10935,
      "wchar": 4541165,
      "read_bytes": 16941056,
      "write_bytes": 6615040,
      "Pss": 89254,
      "Pss_Anon": 72176,
      "Pss_File": 17078,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 92772,
      "VmRSS": 92772,
      "RssAnon": 75088,
      "RssFile": 17684,
      "RssShmem": 0,
      "rchar": 10935,
      "wchar": 4594912,
      "read_bytes": 16941056,
      "write_bytes": 6692864,
      "Pss": 92166,
      "Pss_Anon": 75088,
      "Pss_File": 17078,
      "Pss_Shmem": 0
    },
    "left": {
      "VmHWM": 92772,
      "VmRSS": 92772,
      "RssAnon": 75088,
      "RssFile": 17684,
      "RssShmem": 0,
      "rchar": 10935,
      "wchar": 4594946,
      "read_bytes": 16941056,
      "write_bytes": 6692864
    },
    "join": {
      "VmHWM": 99524,
      "VmRSS": 99524,
      "RssAnon": 80896,
      "RssFile": 18628,
      "RssShmem": 0,
      "rchar": 10935,
      "wchar": 4595045,
      "read_bytes": 16941056,
      "write_bytes": 6692864,
      "Pss": 98170,
      "Pss_Anon": 80148,
      "Pss_File": 18022,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 100348,
      "VmRSS": 100348,
      "RssAnon": 81656,
      "RssFile": 18692,
      "RssShmem": 0,
      "rchar": 10935,
      "wchar": 4595093,
      "read_bytes": 16941056,
      "write_bytes": 6692864,
      "Pss": 99450,
      "Pss_Anon": 81364,
      "Pss_File": 18086,
      "Pss_Shmem": 0
    },
    "between": {
      "VmHWM": 100252,
      "VmRSS": 100056,
      "RssAnon": 81364,
      "RssFile": 18692,
      "RssShmem": 0,
      "rchar": 10935,
      "wchar": 4595135,
      "read_bytes": 16941056,
      "write_bytes": 6692864
    }
  },
  "phase_end": {
    "create": {
      "VmHWM": 12212,
      "VmRSS": 12212,
      "RssAnon": 444,
      "RssFile": 11768,
      "RssShmem": 0,
      "rchar": 7770,
      "wchar": 4115,
      "read_bytes": 16838656,
      "write_bytes": 4096
    },
    "seed": {
      "VmHWM": 92076,
      "VmRSS": 92076,
      "RssAnon": 74392,
      "RssFile": 17684,
      "RssShmem": 0,
      "rchar": 10935,
      "wchar": 4541165,
      "read_bytes": 16941056,
      "write_bytes": 6615040
    },
    "steady": {
      "VmHWM": 92772,
      "VmRSS": 92772,
      "RssAnon": 75088,
      "RssFile": 17684,
      "RssShmem": 0,
      "rchar": 10935,
      "wchar": 4594912,
      "read_bytes": 16941056,
      "write_bytes": 6692864,
      "Pss": 92166,
      "Pss_Anon": 75088,
      "Pss_File": 17078,
      "Pss_Shmem": 0
    },
    "left": {
      "VmHWM": 92772,
      "VmRSS": 92772,
      "RssAnon": 75088,
      "RssFile": 17684,
      "RssShmem": 0,
      "rchar": 10935,
      "wchar": 4594946,
      "read_bytes": 16941056,
      "write_bytes": 6692864
    },
    "right": {},
    "join": {
      "VmHWM": 99524,
      "VmRSS": 99524,
      "RssAnon": 80896,
      "RssFile": 18628,
      "RssShmem": 0,
      "rchar": 10935,
      "wchar": 4595045,
      "read_bytes": 16941056,
      "write_bytes": 6692864
    },
    "anti": {
      "VmHWM": 100348,
      "VmRSS": 100348,
      "RssAnon": 81656,
      "RssFile": 18692,
      "RssShmem": 0,
      "rchar": 10935,
      "wchar": 4595093,
      "read_bytes": 16941056,
      "write_bytes": 6692864,
      "Pss": 99450,
      "Pss_Anon": 81364,
      "Pss_File": 18086,
      "Pss_Shmem": 0
    }
  },
  "final_sample": {
    "VmHWM": 100252,
    "VmRSS": 100056,
    "RssAnon": 81364,
    "RssFile": 18692,
    "RssShmem": 0,
    "rchar": 10935,
    "wchar": 4595135,
    "read_bytes": 16941056,
    "write_bytes": 6692864
  },
  "files": {
    "main.db": {
      "bytes": 4598908,
      "blocks": 4599808
    }
  },
  "last_progress": []
}
```

</details>

<details><summary>gamma-1702-131072/reopen.json</summary>

```json
{
  "binary": "large-gamma-current",
  "mode": "reopen",
  "n": 131072,
  "utc": "2026-12-03T18:24:46.069087+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 247508,
  "rss_accounting": "native_wait4",
  "cpu_user": 1.488651,
  "cpu_sys": 0.141447,
  "wall_s": 1.7733603090000543,
  "events": [
    [
      0.0022606580000683607,
      "begin",
      "reopen"
    ],
    [
      1.1247003080002287,
      "end",
      "reopen"
    ],
    [
      1.124704524000208,
      "begin",
      "steady"
    ],
    [
      1.2248788780002542,
      "end",
      "steady"
    ],
    [
      1.2248836550002125,
      "begin",
      "left"
    ],
    [
      1.2251008620000903,
      "end",
      "left"
    ],
    [
      1.2251030349998473,
      "begin",
      "right"
    ],
    [
      1.2251050979998581,
      "end",
      "right"
    ],
    [
      1.2251067400002285,
      "begin",
      "join"
    ],
    [
      1.5624737449998065,
      "end",
      "join"
    ],
    [
      1.5624793739998495,
      "begin",
      "anti"
    ],
    [
      1.652490354999827,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "reopen": 1.1224396500001603,
    "steady": 0.10017435400004615,
    "left": 0.000217206999877817,
    "right": 2.06300001082127e-06,
    "join": 0.33736700499957806,
    "anti": 0.09001098099997762
  },
  "phase_max": {
    "startup": {
      "VmHWM": 228,
      "VmRSS": 228,
      "RssAnon": 108,
      "RssFile": 120,
      "RssShmem": 0,
      "rchar": 1524,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "reopen": {
      "VmHWM": 218232,
      "VmRSS": 218232,
      "RssAnon": 201144,
      "RssFile": 17088,
      "RssShmem": 0,
      "rchar": 18593283,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 213701,
      "Pss_Anon": 197224,
      "Pss_File": 16477,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 219016,
      "VmRSS": 219016,
      "RssAnon": 201732,
      "RssFile": 17284,
      "RssShmem": 0,
      "rchar": 18593539,
      "wchar": 55,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 218402,
      "Pss_Anon": 201732,
      "Pss_File": 16670,
      "Pss_Shmem": 0
    },
    "left": {
      "VmHWM": 219528,
      "VmRSS": 219528,
      "RssAnon": 201732,
      "RssFile": 17796,
      "RssShmem": 0,
      "rchar": 18593539,
      "wchar": 89,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "join": {
      "VmHWM": 243424,
      "VmRSS": 243424,
      "RssAnon": 224860,
      "RssFile": 18564,
      "RssShmem": 0,
      "rchar": 18593539,
      "wchar": 189,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 242810,
      "Pss_Anon": 224860,
      "Pss_File": 17950,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 247508,
      "VmRSS": 247316,
      "RssAnon": 228496,
      "RssFile": 18820,
      "RssShmem": 0,
      "rchar": 18593539,
      "wchar": 238,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 245434,
      "Pss_Anon": 227228,
      "Pss_File": 18206,
      "Pss_Shmem": 0
    },
    "between": {
      "VmHWM": 247508,
      "VmRSS": 245340,
      "RssAnon": 226456,
      "RssFile": 18884,
      "RssShmem": 0,
      "rchar": 18593539,
      "wchar": 282,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 244737,
      "Pss_Anon": 226456,
      "Pss_File": 18281,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 218232,
      "VmRSS": 218232,
      "RssAnon": 201144,
      "RssFile": 17088,
      "RssShmem": 0,
      "rchar": 18593283,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 219016,
      "VmRSS": 219016,
      "RssAnon": 201732,
      "RssFile": 17284,
      "RssShmem": 0,
      "rchar": 18593539,
      "wchar": 55,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 218402,
      "Pss_Anon": 201732,
      "Pss_File": 16670,
      "Pss_Shmem": 0
    },
    "left": {
      "VmHWM": 219528,
      "VmRSS": 219528,
      "RssAnon": 201732,
      "RssFile": 17796,
      "RssShmem": 0,
      "rchar": 18593539,
      "wchar": 89,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "right": {},
    "join": {
      "VmHWM": 243424,
      "VmRSS": 243424,
      "RssAnon": 224860,
      "RssFile": 18564,
      "RssShmem": 0,
      "rchar": 18593539,
      "wchar": 189,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "anti": {
      "VmHWM": 247508,
      "VmRSS": 246048,
      "RssAnon": 227228,
      "RssFile": 18820,
      "RssShmem": 0,
      "rchar": 18593539,
      "wchar": 238,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 245434,
      "Pss_Anon": 227228,
      "Pss_File": 18206,
      "Pss_Shmem": 0
    }
  },
  "final_sample": {
    "VmHWM": 247508,
    "VmRSS": 245340,
    "RssAnon": 226456,
    "RssFile": 18884,
    "RssShmem": 0,
    "rchar": 18593539,
    "wchar": 282,
    "read_bytes": 0,
    "write_bytes": 0,
    "Pss": 244737,
    "Pss_Anon": 226456,
    "Pss_File": 18281,
    "Pss_Shmem": 0
  },
  "files": {
    "main.db": {
      "bytes": 18596556,
      "blocks": 18599936
    }
  },
  "last_progress": []
}
```

</details>

<details><summary>gamma-1702-131072/seed.json</summary>

```json
{
  "binary": "large-gamma-current",
  "mode": "seed",
  "n": 131072,
  "utc": "2026-12-03T18:24:42.707659+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 345076,
  "rss_accounting": "native_wait4",
  "cpu_user": 1.601538,
  "cpu_sys": 0.502147,
  "wall_s": 3.360977567000191,
  "events": [
    [
      0.003553822000412765,
      "begin",
      "create"
    ],
    [
      0.00781527700019069,
      "end",
      "create"
    ],
    [
      0.00781998399997974,
      "begin",
      "seed"
    ],
    [
      2.6808232790003785,
      "end",
      "seed"
    ],
    [
      2.680828837000263,
      "begin",
      "steady"
    ],
    [
      2.7809596960000817,
      "end",
      "steady"
    ],
    [
      2.7809641430003467,
      "begin",
      "left"
    ],
    [
      2.781222942000113,
      "end",
      "left"
    ],
    [
      2.781225075000293,
      "begin",
      "right"
    ],
    [
      2.7812273180002194,
      "end",
      "right"
    ],
    [
      2.7812290710003253,
      "begin",
      "join"
    ],
    [
      3.1429067850003776,
      "end",
      "join"
    ],
    [
      3.142911662000188,
      "begin",
      "anti"
    ],
    [
      3.22256200000038,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "create": 0.004261454999777925,
    "seed": 2.673003295000399,
    "steady": 0.10013085899981888,
    "left": 0.00025879899976644083,
    "right": 2.2429999262385536e-06,
    "join": 0.3616777140000522,
    "anti": 0.07965033800019228
  },
  "phase_max": {
    "startup": {
      "VmHWM": 228,
      "VmRSS": 228,
      "RssAnon": 108,
      "RssFile": 120,
      "RssShmem": 0,
      "rchar": 1524,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "seed": {
      "VmHWM": 316008,
      "VmRSS": 316008,
      "RssAnon": 298548,
      "RssFile": 17460,
      "RssShmem": 0,
      "rchar": 10947,
      "wchar": 18556028,
      "read_bytes": 0,
      "write_bytes": 26927104,
      "Pss": 313586,
      "Pss_Anon": 296740,
      "Pss_File": 16846,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 316568,
      "VmRSS": 316568,
      "RssAnon": 299108,
      "RssFile": 17460,
      "RssShmem": 0,
      "rchar": 10947,
      "wchar": 18592600,
      "read_bytes": 0,
      "write_bytes": 26980352,
      "Pss": 315954,
      "Pss_Anon": 299108,
      "Pss_File": 16846,
      "Pss_Shmem": 0
    },
    "left": {
      "VmHWM": 317144,
      "VmRSS": 317144,
      "RssAnon": 299108,
      "RssFile": 18036,
      "RssShmem": 0,
      "rchar": 10947,
      "wchar": 18592734,
      "read_bytes": 0,
      "write_bytes": 26980352
    },
    "join": {
      "VmHWM": 341472,
      "VmRSS": 341472,
      "RssAnon": 322796,
      "RssFile": 18676,
      "RssShmem": 0,
      "rchar": 10947,
      "wchar": 18592734,
      "read_bytes": 0,
      "write_bytes": 26980352,
      "Pss": 340290,
      "Pss_Anon": 322228,
      "Pss_File": 18062,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 344904,
      "VmRSS": 344904,
      "RssAnon": 326100,
      "RssFile": 18804,
      "RssShmem": 0,
      "rchar": 10947,
      "wchar": 18592783,
      "read_bytes": 0,
      "write_bytes": 26980352,
      "Pss": 344394,
      "Pss_Anon": 326204,
      "Pss_File": 18190,
      "Pss_Shmem": 0
    },
    "between": {
      "VmHWM": 345076,
      "VmRSS": 342892,
      "RssAnon": 324088,
      "RssFile": 18804,
      "RssShmem": 0,
      "rchar": 10947,
      "wchar": 18592827,
      "read_bytes": 0,
      "write_bytes": 26980352,
      "Pss": 342278,
      "Pss_Anon": 324088,
      "Pss_File": 18190,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 316008,
      "VmRSS": 316008,
      "RssAnon": 298548,
      "RssFile": 17460,
      "RssShmem": 0,
      "rchar": 10947,
      "wchar": 18556028,
      "read_bytes": 0,
      "write_bytes": 26927104
    },
    "steady": {
      "VmHWM": 316568,
      "VmRSS": 316568,
      "RssAnon": 299108,
      "RssFile": 17460,
      "RssShmem": 0,
      "rchar": 10947,
      "wchar": 18592600,
      "read_bytes": 0,
      "write_bytes": 26980352,
      "Pss": 315954,
      "Pss_Anon": 299108,
      "Pss_File": 16846,
      "Pss_Shmem": 0
    },
    "left": {
      "VmHWM": 317144,
      "VmRSS": 317144,
      "RssAnon": 299108,
      "RssFile": 18036,
      "RssShmem": 0,
      "rchar": 10947,
      "wchar": 18592734,
      "read_bytes": 0,
      "write_bytes": 26980352
    },
    "right": {},
    "join": {
      "VmHWM": 341472,
      "VmRSS": 341472,
      "RssAnon": 322796,
      "RssFile": 18676,
      "RssShmem": 0,
      "rchar": 10947,
      "wchar": 18592734,
      "read_bytes": 0,
      "write_bytes": 26980352
    },
    "anti": {
      "VmHWM": 344904,
      "VmRSS": 344904,
      "RssAnon": 326100,
      "RssFile": 18804,
      "RssShmem": 0,
      "rchar": 10947,
      "wchar": 18592783,
      "read_bytes": 0,
      "write_bytes": 26980352,
      "Pss": 344394,
      "Pss_Anon": 326204,
      "Pss_File": 18190,
      "Pss_Shmem": 0
    }
  },
  "final_sample": {
    "VmHWM": 345076,
    "VmRSS": 342892,
    "RssAnon": 324088,
    "RssFile": 18804,
    "RssShmem": 0,
    "rchar": 10947,
    "wchar": 18592827,
    "read_bytes": 0,
    "write_bytes": 26980352
  },
  "files": {
    "main.db": {
      "bytes": 18596556,
      "blocks": 18599936
    }
  },
  "last_progress": [
    [
      "PROGRESS",
      "1024",
      "32704"
    ]
  ]
}
```

</details>

<details><summary>gamma-1702-32768/reopen.json</summary>

```json
{
  "binary": "large-gamma-current",
  "mode": "reopen",
  "n": 32768,
  "utc": "2026-12-03T18:24:31.090181+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 75936,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.355527,
  "cpu_sys": 0.04437,
  "wall_s": 0.5039092430001801,
  "events": [
    [
      0.0022250850001910294,
      "begin",
      "reopen"
    ],
    [
      0.20850534300006984,
      "end",
      "reopen"
    ],
    [
      0.20851025100000697,
      "begin",
      "steady"
    ],
    [
      0.31503488299995297,
      "end",
      "steady"
    ],
    [
      0.31537737799999377,
      "begin",
      "left"
    ],
    [
      0.32489598799975283,
      "end",
      "left"
    ],
    [
      0.32492676499987283,
      "begin",
      "right"
    ],
    [
      0.3249298790001376,
      "end",
      "right"
    ],
    [
      0.32493153199993685,
      "begin",
      "join"
    ],
    [
      0.452834423999775,
      "end",
      "join"
    ],
    [
      0.45283848999997645,
      "begin",
      "anti"
    ],
    [
      0.4706765070000074,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "reopen": 0.2062802579998788,
    "steady": 0.106524631999946,
    "left": 0.009518609999759065,
    "right": 3.1140002647589426e-06,
    "join": 0.12790289199983818,
    "anti": 0.01783801700003096
  },
  "phase_max": {
    "startup": {
      "VmHWM": 228,
      "VmRSS": 228,
      "RssAnon": 108,
      "RssFile": 120,
      "RssShmem": 0,
      "rchar": 1524,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "reopen": {
      "VmHWM": 66684,
      "VmRSS": 66684,
      "RssAnon": 49644,
      "RssFile": 17040,
      "RssShmem": 0,
      "rchar": 4595635,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 60374,
      "Pss_Anon": 43936,
      "Pss_File": 16438,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 67996,
      "VmRSS": 67996,
      "RssAnon": 50760,
      "RssFile": 17236,
      "RssShmem": 0,
      "rchar": 4595891,
      "wchar": 55,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 67390,
      "Pss_Anon": 50760,
      "Pss_File": 16630,
      "Pss_Shmem": 0
    },
    "left": {
      "VmHWM": 69276,
      "VmRSS": 69276,
      "RssAnon": 50760,
      "RssFile": 18516,
      "RssShmem": 0,
      "rchar": 4595891,
      "wchar": 188,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "join": {
      "VmHWM": 74996,
      "VmRSS": 74996,
      "RssAnon": 56416,
      "RssFile": 18580,
      "RssShmem": 0,
      "rchar": 4595891,
      "wchar": 188,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 74070,
      "Pss_Anon": 56096,
      "Pss_File": 17974,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 75848,
      "VmRSS": 75848,
      "RssAnon": 57076,
      "RssFile": 18772,
      "RssShmem": 0,
      "rchar": 4595891,
      "wchar": 236,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "between": {
      "VmHWM": 75936,
      "VmRSS": 75812,
      "RssAnon": 56976,
      "RssFile": 18836,
      "RssShmem": 0,
      "rchar": 4595891,
      "wchar": 278,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 75206,
      "Pss_Anon": 56976,
      "Pss_File": 18230,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 66684,
      "VmRSS": 66684,
      "RssAnon": 49644,
      "RssFile": 17040,
      "RssShmem": 0,
      "rchar": 4595635,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 67996,
      "VmRSS": 67996,
      "RssAnon": 50760,
      "RssFile": 17236,
      "RssShmem": 0,
      "rchar": 4595891,
      "wchar": 55,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 67390,
      "Pss_Anon": 50760,
      "Pss_File": 16630,
      "Pss_Shmem": 0
    },
    "left": {
      "VmHWM": 69276,
      "VmRSS": 69276,
      "RssAnon": 50760,
      "RssFile": 18516,
      "RssShmem": 0,
      "rchar": 4595891,
      "wchar": 188,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "right": {},
    "join": {
      "VmHWM": 74996,
      "VmRSS": 74996,
      "RssAnon": 56416,
      "RssFile": 18580,
      "RssShmem": 0,
      "rchar": 4595891,
      "wchar": 188,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "anti": {
      "VmHWM": 75848,
      "VmRSS": 75848,
      "RssAnon": 57076,
      "RssFile": 18772,
      "RssShmem": 0,
      "rchar": 4595891,
      "wchar": 236,
      "read_bytes": 0,
      "write_bytes": 0
    }
  },
  "final_sample": {
    "VmHWM": 75936,
    "VmRSS": 75812,
    "RssAnon": 56976,
    "RssFile": 18836,
    "RssShmem": 0,
    "rchar": 4595891,
    "wchar": 278,
    "read_bytes": 0,
    "write_bytes": 0,
    "Pss": 75206,
    "Pss_Anon": 56976,
    "Pss_File": 18230,
    "Pss_Shmem": 0
  },
  "files": {
    "main.db": {
      "bytes": 4598908,
      "blocks": 4599808
    }
  },
  "last_progress": []
}
```

</details>

<details><summary>gamma-1702-32768/seed.json</summary>

```json
{
  "binary": "large-gamma-current",
  "mode": "seed",
  "n": 32768,
  "utc": "2026-12-03T18:24:30.276573+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 100140,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.339015,
  "cpu_sys": 0.090134,
  "wall_s": 0.8127745919996414,
  "events": [
    [
      0.009532261000003928,
      "begin",
      "create"
    ],
    [
      0.01566983899965635,
      "end",
      "create"
    ],
    [
      0.01591466699983357,
      "begin",
      "seed"
    ],
    [
      0.5974594599997545,
      "end",
      "seed"
    ],
    [
      0.5974660599999879,
      "begin",
      "steady"
    ],
    [
      0.6975721539997721,
      "end",
      "steady"
    ],
    [
      0.6975760399996034,
      "begin",
      "left"
    ],
    [
      0.6977220389999275,
      "end",
      "left"
    ],
    [
      0.6977239319999171,
      "begin",
      "right"
    ],
    [
      0.6977266559997588,
      "end",
      "right"
    ],
    [
      0.6977281279996532,
      "begin",
      "join"
    ],
    [
      0.7626001389999146,
      "end",
      "join"
    ],
    [
      0.7626039639999362,
      "begin",
      "anti"
    ],
    [
      0.7796548689998417,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "create": 0.006137577999652422,
    "seed": 0.5815447929999209,
    "steady": 0.10010609399978421,
    "left": 0.00014599900032408186,
    "right": 2.7239998416916933e-06,
    "join": 0.06487201100026141,
    "anti": 0.01705090499990547
  },
  "phase_max": {
    "startup": {
      "VmHWM": 228,
      "VmRSS": 228,
      "RssAnon": 108,
      "RssFile": 120,
      "RssShmem": 0,
      "rchar": 0,
      "wchar": 0,
      "read_bytes": 16384,
      "write_bytes": 0
    },
    "between": {
      "VmHWM": 100140,
      "VmRSS": 100008,
      "RssAnon": 81368,
      "RssFile": 18640,
      "RssShmem": 0,
      "rchar": 10947,
      "wchar": 4595135,
      "read_bytes": 14204928,
      "write_bytes": 6692864,
      "Pss": 99402,
      "Pss_Anon": 81368,
      "Pss_File": 18034,
      "Pss_Shmem": 0
    },
    "seed": {
      "VmHWM": 92172,
      "VmRSS": 92172,
      "RssAnon": 74620,
      "RssFile": 17552,
      "RssShmem": 0,
      "rchar": 10947,
      "wchar": 4559065,
      "read_bytes": 14204928,
      "write_bytes": 6643712,
      "Pss": 91638,
      "Pss_Anon": 74692,
      "Pss_File": 16946,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 92644,
      "VmRSS": 92644,
      "RssAnon": 75092,
      "RssFile": 17552,
      "RssShmem": 0,
      "rchar": 10947,
      "wchar": 4594912,
      "read_bytes": 14204928,
      "write_bytes": 6692864,
      "Pss": 92038,
      "Pss_Anon": 75092,
      "Pss_File": 16946,
      "Pss_Shmem": 0
    },
    "left": {
      "VmHWM": 92900,
      "VmRSS": 92900,
      "RssAnon": 75092,
      "RssFile": 17808,
      "RssShmem": 0,
      "rchar": 10947,
      "wchar": 4595045,
      "read_bytes": 14204928,
      "write_bytes": 6692864
    },
    "join": {
      "VmHWM": 99412,
      "VmRSS": 99412,
      "RssAnon": 80900,
      "RssFile": 18512,
      "RssShmem": 0,
      "rchar": 10947,
      "wchar": 4595045,
      "read_bytes": 14204928,
      "write_bytes": 6692864,
      "Pss": 98058,
      "Pss_Anon": 80152,
      "Pss_File": 17906,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 100068,
      "VmRSS": 100068,
      "RssAnon": 81492,
      "RssFile": 18576,
      "RssShmem": 0,
      "rchar": 10947,
      "wchar": 4595093,
      "read_bytes": 14204928,
      "write_bytes": 6692864
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 92172,
      "VmRSS": 92172,
      "RssAnon": 74620,
      "RssFile": 17552,
      "RssShmem": 0,
      "rchar": 10947,
      "wchar": 4559065,
      "read_bytes": 14204928,
      "write_bytes": 6643712,
      "Pss": 91638,
      "Pss_Anon": 74692,
      "Pss_File": 16946,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 92644,
      "VmRSS": 92644,
      "RssAnon": 75092,
      "RssFile": 17552,
      "RssShmem": 0,
      "rchar": 10947,
      "wchar": 4594912,
      "read_bytes": 14204928,
      "write_bytes": 6692864,
      "Pss": 92038,
      "Pss_Anon": 75092,
      "Pss_File": 16946,
      "Pss_Shmem": 0
    },
    "left": {
      "VmHWM": 92900,
      "VmRSS": 92900,
      "RssAnon": 75092,
      "RssFile": 17808,
      "RssShmem": 0,
      "rchar": 10947,
      "wchar": 4595045,
      "read_bytes": 14204928,
      "write_bytes": 6692864
    },
    "right": {},
    "join": {
      "VmHWM": 99412,
      "VmRSS": 99412,
      "RssAnon": 80900,
      "RssFile": 18512,
      "RssShmem": 0,
      "rchar": 10947,
      "wchar": 4595045,
      "read_bytes": 14204928,
      "write_bytes": 6692864
    },
    "anti": {
      "VmHWM": 100068,
      "VmRSS": 100068,
      "RssAnon": 81492,
      "RssFile": 18576,
      "RssShmem": 0,
      "rchar": 10947,
      "wchar": 4595093,
      "read_bytes": 14204928,
      "write_bytes": 6692864
    }
  },
  "final_sample": {
    "VmHWM": 100140,
    "VmRSS": 100008,
    "RssAnon": 81368,
    "RssFile": 18640,
    "RssShmem": 0,
    "rchar": 10947,
    "wchar": 4595135,
    "read_bytes": 14204928,
    "write_bytes": 6692864
  },
  "files": {
    "main.db": {
      "bytes": 4598908,
      "blocks": 4599808
    }
  },
  "last_progress": []
}
```

</details>

<details><summary>gamma-1703-131072/reopen.json</summary>

```json
{
  "binary": "large-next-gamma",
  "mode": "reopen",
  "n": 131072,
  "utc": "2026-12-03T18:24:41.007691+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 241420,
  "rss_accounting": "native_wait4",
  "cpu_user": 1.44247,
  "cpu_sys": 0.109643,
  "wall_s": 1.6943399820002014,
  "events": [
    [
      0.0025870790000226407,
      "begin",
      "reopen"
    ],
    [
      0.9944519030000265,
      "end",
      "reopen"
    ],
    [
      0.9944559790001222,
      "begin",
      "steady"
    ],
    [
      1.1043847089999872,
      "end",
      "steady"
    ],
    [
      1.1045179190000454,
      "begin",
      "left"
    ],
    [
      1.1045213649999823,
      "end",
      "left"
    ],
    [
      1.1045621860002939,
      "begin",
      "right"
    ],
    [
      1.1045653510000193,
      "end",
      "right"
    ],
    [
      1.104616167000131,
      "begin",
      "join"
    ],
    [
      1.5036942320002709,
      "end",
      "join"
    ],
    [
      1.503699300000335,
      "begin",
      "anti"
    ],
    [
      1.590904473000137,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "reopen": 0.9918648240000039,
    "steady": 0.10992872999986503,
    "left": 3.445999936957378e-06,
    "right": 3.1649997254135087e-06,
    "join": 0.39907806500013976,
    "anti": 0.08720517299980202
  },
  "phase_max": {
    "startup": {
      "VmHWM": 228,
      "VmRSS": 228,
      "RssAnon": 108,
      "RssFile": 120,
      "RssShmem": 0,
      "rchar": 1524,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "reopen": {
      "VmHWM": 212328,
      "VmRSS": 212328,
      "RssAnon": 195040,
      "RssFile": 17288,
      "RssShmem": 0,
      "rchar": 18593320,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 210569,
      "Pss_Anon": 193892,
      "Pss_File": 16677,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 212972,
      "VmRSS": 212972,
      "RssAnon": 195616,
      "RssFile": 17356,
      "RssShmem": 0,
      "rchar": 18593576,
      "wchar": 55,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 212358,
      "Pss_Anon": 195616,
      "Pss_File": 16742,
      "Pss_Shmem": 0
    },
    "join": {
      "VmHWM": 237428,
      "VmRSS": 237428,
      "RssAnon": 218728,
      "RssFile": 18700,
      "RssShmem": 0,
      "rchar": 18593576,
      "wchar": 189,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 236814,
      "Pss_Anon": 218728,
      "Pss_File": 18086,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 241420,
      "VmRSS": 241408,
      "RssAnon": 222516,
      "RssFile": 18892,
      "RssShmem": 0,
      "rchar": 18593576,
      "wchar": 238,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 239442,
      "Pss_Anon": 221164,
      "Pss_File": 18278,
      "Pss_Shmem": 0
    },
    "between": {
      "VmHWM": 241420,
      "VmRSS": 239288,
      "RssAnon": 220332,
      "RssFile": 18956,
      "RssShmem": 0,
      "rchar": 18593576,
      "wchar": 282,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 238674,
      "Pss_Anon": 220332,
      "Pss_File": 18342,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 212328,
      "VmRSS": 212328,
      "RssAnon": 195040,
      "RssFile": 17288,
      "RssShmem": 0,
      "rchar": 18593320,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 212972,
      "VmRSS": 212972,
      "RssAnon": 195616,
      "RssFile": 17356,
      "RssShmem": 0,
      "rchar": 18593576,
      "wchar": 55,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 212358,
      "Pss_Anon": 195616,
      "Pss_File": 16742,
      "Pss_Shmem": 0
    },
    "left": {},
    "right": {},
    "join": {
      "VmHWM": 237428,
      "VmRSS": 237428,
      "RssAnon": 218728,
      "RssFile": 18700,
      "RssShmem": 0,
      "rchar": 18593576,
      "wchar": 189,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 236814,
      "Pss_Anon": 218728,
      "Pss_File": 18086,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 241420,
      "VmRSS": 239996,
      "RssAnon": 221104,
      "RssFile": 18892,
      "RssShmem": 0,
      "rchar": 18593576,
      "wchar": 238,
      "read_bytes": 0,
      "write_bytes": 0
    }
  },
  "final_sample": {
    "VmHWM": 241420,
    "VmRSS": 239288,
    "RssAnon": 220332,
    "RssFile": 18956,
    "RssShmem": 0,
    "rchar": 18593576,
    "wchar": 282,
    "read_bytes": 0,
    "write_bytes": 0
  },
  "files": {
    "main.db": {
      "bytes": 18596556,
      "blocks": 18599936
    }
  },
  "last_progress": []
}
```

</details>

<details><summary>gamma-1703-131072/seed.json</summary>

```json
{
  "binary": "large-next-gamma",
  "mode": "seed",
  "n": 131072,
  "utc": "2026-12-03T18:24:36.617847+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 338980,
  "rss_accounting": "native_wait4",
  "cpu_user": 1.896457,
  "cpu_sys": 0.995762,
  "wall_s": 4.38931529599995,
  "events": [
    [
      0.0021571229999608477,
      "begin",
      "create"
    ],
    [
      0.005788122000012663,
      "end",
      "create"
    ],
    [
      0.005791517000034219,
      "begin",
      "seed"
    ],
    [
      3.6530483339997772,
      "end",
      "seed"
    ],
    [
      3.653053701999852,
      "begin",
      "steady"
    ],
    [
      3.753189531999851,
      "end",
      "steady"
    ],
    [
      3.7531947299999047,
      "begin",
      "left"
    ],
    [
      3.7533359419999215,
      "end",
      "left"
    ],
    [
      3.7533390369999324,
      "begin",
      "right"
    ],
    [
      3.7533417409999856,
      "end",
      "right"
    ],
    [
      3.7533434530000704,
      "begin",
      "join"
    ],
    [
      4.154897810999955,
      "end",
      "join"
    ],
    [
      4.154906484000094,
      "begin",
      "anti"
    ],
    [
      4.241573416999927,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "create": 0.0036309990000518155,
    "seed": 3.647256816999743,
    "steady": 0.10013582999999926,
    "left": 0.00014121200001682155,
    "right": 2.7040000531997066e-06,
    "join": 0.4015543579998848,
    "anti": 0.08666693299983308
  },
  "phase_max": {
    "startup": {
      "VmHWM": 220,
      "VmRSS": 220,
      "RssAnon": 100,
      "RssFile": 120,
      "RssShmem": 0,
      "rchar": 1524,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "seed": {
      "VmHWM": 310172,
      "VmRSS": 310172,
      "RssAnon": 292280,
      "RssFile": 17892,
      "RssShmem": 0,
      "rchar": 10984,
      "wchar": 18537776,
      "read_bytes": 0,
      "write_bytes": 26898432,
      "Pss": 307730,
      "Pss_Anon": 290452,
      "Pss_File": 17278,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 310848,
      "VmRSS": 310848,
      "RssAnon": 292956,
      "RssFile": 17892,
      "RssShmem": 0,
      "rchar": 10984,
      "wchar": 18592600,
      "read_bytes": 0,
      "write_bytes": 26980352,
      "Pss": 310234,
      "Pss_Anon": 292956,
      "Pss_File": 17278,
      "Pss_Shmem": 0
    },
    "left": {
      "VmHWM": 311296,
      "VmRSS": 311296,
      "RssAnon": 292956,
      "RssFile": 18340,
      "RssShmem": 0,
      "rchar": 10984,
      "wchar": 18592734,
      "read_bytes": 0,
      "write_bytes": 26980352
    },
    "join": {
      "VmHWM": 335496,
      "VmRSS": 335496,
      "RssAnon": 316644,
      "RssFile": 18852,
      "RssShmem": 0,
      "rchar": 10984,
      "wchar": 18592734,
      "read_bytes": 0,
      "write_bytes": 26980352,
      "Pss": 334882,
      "Pss_Anon": 316644,
      "Pss_File": 18238,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 339016,
      "VmRSS": 339016,
      "RssAnon": 320100,
      "RssFile": 18916,
      "RssShmem": 0,
      "rchar": 10984,
      "wchar": 18592783,
      "read_bytes": 0,
      "write_bytes": 26980352,
      "Pss": 335950,
      "Pss_Anon": 317648,
      "Pss_File": 18302,
      "Pss_Shmem": 0
    },
    "between": {
      "VmHWM": 338980,
      "VmRSS": 336916,
      "RssAnon": 317936,
      "RssFile": 18980,
      "RssShmem": 0,
      "rchar": 10984,
      "wchar": 18592827,
      "read_bytes": 0,
      "write_bytes": 26980352,
      "Pss": 336302,
      "Pss_Anon": 317936,
      "Pss_File": 18366,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 310172,
      "VmRSS": 310172,
      "RssAnon": 292280,
      "RssFile": 17892,
      "RssShmem": 0,
      "rchar": 10984,
      "wchar": 18537776,
      "read_bytes": 0,
      "write_bytes": 26898432
    },
    "steady": {
      "VmHWM": 310848,
      "VmRSS": 310848,
      "RssAnon": 292956,
      "RssFile": 17892,
      "RssShmem": 0,
      "rchar": 10984,
      "wchar": 18592600,
      "read_bytes": 0,
      "write_bytes": 26980352,
      "Pss": 310234,
      "Pss_Anon": 292956,
      "Pss_File": 17278,
      "Pss_Shmem": 0
    },
    "left": {
      "VmHWM": 311296,
      "VmRSS": 311296,
      "RssAnon": 292956,
      "RssFile": 18340,
      "RssShmem": 0,
      "rchar": 10984,
      "wchar": 18592734,
      "read_bytes": 0,
      "write_bytes": 26980352
    },
    "right": {},
    "join": {
      "VmHWM": 335496,
      "VmRSS": 335496,
      "RssAnon": 316644,
      "RssFile": 18852,
      "RssShmem": 0,
      "rchar": 10984,
      "wchar": 18592734,
      "read_bytes": 0,
      "write_bytes": 26980352
    },
    "anti": {
      "VmHWM": 339016,
      "VmRSS": 339016,
      "RssAnon": 320100,
      "RssFile": 18916,
      "RssShmem": 0,
      "rchar": 10984,
      "wchar": 18592783,
      "read_bytes": 0,
      "write_bytes": 26980352
    }
  },
  "final_sample": {
    "VmHWM": 338980,
    "VmRSS": 336916,
    "RssAnon": 317936,
    "RssFile": 18980,
    "RssShmem": 0,
    "rchar": 10984,
    "wchar": 18592827,
    "read_bytes": 0,
    "write_bytes": 26980352,
    "Pss": 336302,
    "Pss_Anon": 317936,
    "Pss_File": 18366,
    "Pss_Shmem": 0
  },
  "files": {
    "main.db": {
      "bytes": 18596556,
      "blocks": 18599936
    }
  },
  "last_progress": [
    [
      "PROGRESS",
      "1024",
      "32704"
    ]
  ]
}
```

</details>

<details><summary>gamma-1703-32768/reopen.json</summary>

```json
{
  "binary": "large-next-gamma",
  "mode": "reopen",
  "n": 32768,
  "utc": "2026-12-03T18:24:32.433346+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 74348,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.299763,
  "cpu_sys": 0.028317,
  "wall_s": 0.4319360389999929,
  "events": [
    [
      0.001978384000267397,
      "begin",
      "reopen"
    ],
    [
      0.21906052300028023,
      "end",
      "reopen"
    ],
    [
      0.219064740000249,
      "begin",
      "steady"
    ],
    [
      0.31919252700026846,
      "end",
      "steady"
    ],
    [
      0.319196323000142,
      "begin",
      "left"
    ],
    [
      0.319256403000054,
      "end",
      "left"
    ],
    [
      0.31925805500031856,
      "begin",
      "right"
    ],
    [
      0.3192604189998747,
      "end",
      "right"
    ],
    [
      0.3192618210000546,
      "begin",
      "join"
    ],
    [
      0.3908460970001215,
      "end",
      "join"
    ],
    [
      0.390850453999974,
      "begin",
      "anti"
    ],
    [
      0.40924707000021954,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "reopen": 0.21708213900001283,
    "steady": 0.10012778700001945,
    "left": 6.007999991197721e-05,
    "right": 2.363999556109775e-06,
    "join": 0.0715842760000669,
    "anti": 0.018396616000245558
  },
  "phase_max": {
    "startup": {
      "VmHWM": 20,
      "VmRSS": 20,
      "RssAnon": 20,
      "RssFile": 0,
      "RssShmem": 0,
      "rchar": 1524,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "reopen": {
      "VmHWM": 65392,
      "VmRSS": 65392,
      "RssAnon": 48216,
      "RssFile": 17176,
      "RssShmem": 0,
      "rchar": 4595672,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 64841,
      "Pss_Anon": 48276,
      "Pss_File": 16565,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 66480,
      "VmRSS": 66480,
      "RssAnon": 49236,
      "RssFile": 17244,
      "RssShmem": 0,
      "rchar": 4595928,
      "wchar": 55,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 65866,
      "Pss_Anon": 49236,
      "Pss_File": 16630,
      "Pss_Shmem": 0
    },
    "join": {
      "VmHWM": 73460,
      "VmRSS": 73460,
      "RssAnon": 54872,
      "RssFile": 18588,
      "RssShmem": 0,
      "rchar": 4595928,
      "wchar": 188,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 72122,
      "Pss_Anon": 54148,
      "Pss_File": 17974,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 74208,
      "VmRSS": 74208,
      "RssAnon": 55492,
      "RssFile": 18716,
      "RssShmem": 0,
      "rchar": 4595928,
      "wchar": 236,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "between": {
      "VmHWM": 74348,
      "VmRSS": 74348,
      "RssAnon": 55440,
      "RssFile": 18908,
      "RssShmem": 0,
      "rchar": 4595928,
      "wchar": 278,
      "read_bytes": 0,
      "write_bytes": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 65392,
      "VmRSS": 65392,
      "RssAnon": 48216,
      "RssFile": 17176,
      "RssShmem": 0,
      "rchar": 4595672,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 64841,
      "Pss_Anon": 48276,
      "Pss_File": 16565,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 66480,
      "VmRSS": 66480,
      "RssAnon": 49236,
      "RssFile": 17244,
      "RssShmem": 0,
      "rchar": 4595928,
      "wchar": 55,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 65866,
      "Pss_Anon": 49236,
      "Pss_File": 16630,
      "Pss_Shmem": 0
    },
    "left": {},
    "right": {},
    "join": {
      "VmHWM": 73460,
      "VmRSS": 73460,
      "RssAnon": 54872,
      "RssFile": 18588,
      "RssShmem": 0,
      "rchar": 4595928,
      "wchar": 188,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "anti": {
      "VmHWM": 74208,
      "VmRSS": 74208,
      "RssAnon": 55492,
      "RssFile": 18716,
      "RssShmem": 0,
      "rchar": 4595928,
      "wchar": 236,
      "read_bytes": 0,
      "write_bytes": 0
    }
  },
  "final_sample": {
    "VmHWM": 74348,
    "VmRSS": 74348,
    "RssAnon": 55440,
    "RssFile": 18908,
    "RssShmem": 0,
    "rchar": 4595928,
    "wchar": 278,
    "read_bytes": 0,
    "write_bytes": 0
  },
  "files": {
    "main.db": {
      "bytes": 4598908,
      "blocks": 4599808
    }
  },
  "last_progress": []
}
```

</details>

<details><summary>gamma-1703-32768/seed.json</summary>

```json
{
  "binary": "large-next-gamma",
  "mode": "seed",
  "n": 32768,
  "utc": "2026-12-03T18:24:31.598381+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 98972,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.364856,
  "cpu_sys": 0.081771,
  "wall_s": 0.8345796990001872,
  "events": [
    [
      0.0030225489999793353,
      "begin",
      "create"
    ],
    [
      0.007228612999824691,
      "end",
      "create"
    ],
    [
      0.007232529000248178,
      "begin",
      "seed"
    ],
    [
      0.6083231769998747,
      "end",
      "seed"
    ],
    [
      0.6083608240001013,
      "begin",
      "steady"
    ],
    [
      0.7085433030001695,
      "end",
      "steady"
    ],
    [
      0.7085474489999797,
      "begin",
      "left"
    ],
    [
      0.7086015300001236,
      "end",
      "left"
    ],
    [
      0.7086030730001767,
      "begin",
      "right"
    ],
    [
      0.7086054659998808,
      "end",
      "right"
    ],
    [
      0.7086072590000185,
      "begin",
      "join"
    ],
    [
      0.7838475210000979,
      "end",
      "join"
    ],
    [
      0.7838530290000563,
      "begin",
      "anti"
    ],
    [
      0.801228951000212,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "create": 0.004206063999845355,
    "seed": 0.6010906479996265,
    "steady": 0.10018247900006827,
    "left": 5.408100014392403e-05,
    "right": 2.3929997041705064e-06,
    "join": 0.07524026200007938,
    "anti": 0.017375922000155697
  },
  "phase_max": {
    "startup": {
      "VmHWM": 224,
      "VmRSS": 224,
      "RssAnon": 104,
      "RssFile": 120,
      "RssShmem": 0,
      "rchar": 1524,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "seed": {
      "VmHWM": 91284,
      "VmRSS": 91284,
      "RssAnon": 73552,
      "RssFile": 17732,
      "RssShmem": 0,
      "rchar": 10984,
      "wchar": 4594865,
      "read_bytes": 0,
      "write_bytes": 6692864,
      "Pss": 88394,
      "Pss_Anon": 71268,
      "Pss_File": 17126,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 91284,
      "VmRSS": 91284,
      "RssAnon": 73552,
      "RssFile": 17732,
      "RssShmem": 0,
      "rchar": 10984,
      "wchar": 4594912,
      "read_bytes": 0,
      "write_bytes": 6692864,
      "Pss": 90678,
      "Pss_Anon": 73552,
      "Pss_File": 17126,
      "Pss_Shmem": 0
    },
    "join": {
      "VmHWM": 98184,
      "VmRSS": 98184,
      "RssAnon": 79364,
      "RssFile": 18820,
      "RssShmem": 0,
      "rchar": 10984,
      "wchar": 4595045,
      "read_bytes": 0,
      "write_bytes": 6692864,
      "Pss": 96826,
      "Pss_Anon": 78612,
      "Pss_File": 18214,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 98916,
      "VmRSS": 98916,
      "RssAnon": 79968,
      "RssFile": 18948,
      "RssShmem": 0,
      "rchar": 10984,
      "wchar": 4595093,
      "read_bytes": 0,
      "write_bytes": 6692864
    },
    "between": {
      "VmHWM": 98972,
      "VmRSS": 98776,
      "RssAnon": 79828,
      "RssFile": 18948,
      "RssShmem": 0,
      "rchar": 10984,
      "wchar": 4595135,
      "read_bytes": 0,
      "write_bytes": 6692864,
      "Pss": 98162,
      "Pss_Anon": 79828,
      "Pss_File": 18334,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 91284,
      "VmRSS": 91284,
      "RssAnon": 73552,
      "RssFile": 17732,
      "RssShmem": 0,
      "rchar": 10984,
      "wchar": 4594865,
      "read_bytes": 0,
      "write_bytes": 6692864
    },
    "steady": {
      "VmHWM": 91284,
      "VmRSS": 91284,
      "RssAnon": 73552,
      "RssFile": 17732,
      "RssShmem": 0,
      "rchar": 10984,
      "wchar": 4594912,
      "read_bytes": 0,
      "write_bytes": 6692864,
      "Pss": 90678,
      "Pss_Anon": 73552,
      "Pss_File": 17126,
      "Pss_Shmem": 0
    },
    "left": {},
    "right": {},
    "join": {
      "VmHWM": 98184,
      "VmRSS": 98184,
      "RssAnon": 79364,
      "RssFile": 18820,
      "RssShmem": 0,
      "rchar": 10984,
      "wchar": 4595045,
      "read_bytes": 0,
      "write_bytes": 6692864
    },
    "anti": {
      "VmHWM": 98916,
      "VmRSS": 98916,
      "RssAnon": 79968,
      "RssFile": 18948,
      "RssShmem": 0,
      "rchar": 10984,
      "wchar": 4595093,
      "read_bytes": 0,
      "write_bytes": 6692864
    }
  },
  "final_sample": {
    "VmHWM": 98972,
    "VmRSS": 98776,
    "RssAnon": 79828,
    "RssFile": 18948,
    "RssShmem": 0,
    "rchar": 10984,
    "wchar": 4595135,
    "read_bytes": 0,
    "write_bytes": 6692864
  },
  "files": {
    "main.db": {
      "bytes": 4598908,
      "blocks": 4599808
    }
  },
  "last_progress": []
}
```

</details>

<details><summary>gamma-sqlite-131072/reopen.json</summary>

```json
{
  "binary": "large-gamma-sqlite",
  "mode": "reopen",
  "n": 131072,
  "utc": "2026-12-03T18:24:36.346940+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 4096,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.127443,
  "cpu_sys": 0.030183,
  "wall_s": 0.2596946130001925,
  "events": [
    [
      0.0028378070001053857,
      "begin",
      "reopen"
    ],
    [
      0.05564747900007205,
      "end",
      "reopen"
    ],
    [
      0.05565133500022057,
      "begin",
      "steady"
    ],
    [
      0.1558304479999606,
      "end",
      "steady"
    ],
    [
      0.15583542600006695,
      "begin",
      "left"
    ],
    [
      0.1581206010000642,
      "end",
      "left"
    ],
    [
      0.15812384600030782,
      "begin",
      "right"
    ],
    [
      0.15864610100015852,
      "end",
      "right"
    ],
    [
      0.15864854500023284,
      "begin",
      "join"
    ],
    [
      0.20928919600009976,
      "end",
      "join"
    ],
    [
      0.20929385299996284,
      "begin",
      "anti"
    ],
    [
      0.25901490100022784,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "reopen": 0.05280967199996667,
    "steady": 0.10017911299974003,
    "left": 0.0022851749999972526,
    "right": 0.000522254999850702,
    "join": 0.05064065099986692,
    "anti": 0.049721048000265
  },
  "phase_max": {
    "startup": {
      "VmHWM": 108,
      "VmRSS": 108,
      "RssAnon": 104,
      "RssFile": 4,
      "RssShmem": 0,
      "rchar": 0,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "reopen": {
      "VmHWM": 1740,
      "VmRSS": 1740,
      "RssAnon": 268,
      "RssFile": 1472,
      "RssShmem": 0,
      "rchar": 98692304,
      "wchar": 67,
      "read_bytes": 0,
      "write_bytes": 192512,
      "Pss": 1077,
      "Pss_Anon": 268,
      "Pss_File": 809,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 2092,
      "VmRSS": 2092,
      "RssAnon": 324,
      "RssFile": 1768,
      "RssShmem": 0,
      "rchar": 100542088,
      "wchar": 103,
      "read_bytes": 0,
      "write_bytes": 192512,
      "Pss": 1429,
      "Pss_Anon": 324,
      "Pss_File": 1105,
      "Pss_Shmem": 0
    },
    "join": {
      "VmHWM": 4112,
      "VmRSS": 4112,
      "RssAnon": 2312,
      "RssFile": 1800,
      "RssShmem": 0,
      "rchar": 107292296,
      "wchar": 237,
      "read_bytes": 0,
      "write_bytes": 192512,
      "Pss": 3442,
      "Pss_Anon": 2312,
      "Pss_File": 1130,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 4112,
      "VmRSS": 4112,
      "RssAnon": 2312,
      "RssFile": 1800,
      "RssShmem": 0,
      "rchar": 111085192,
      "wchar": 286,
      "read_bytes": 0,
      "write_bytes": 192512,
      "Pss": 3442,
      "Pss_Anon": 2312,
      "Pss_File": 1130,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 1740,
      "VmRSS": 1740,
      "RssAnon": 268,
      "RssFile": 1472,
      "RssShmem": 0,
      "rchar": 98692304,
      "wchar": 67,
      "read_bytes": 0,
      "write_bytes": 192512,
      "Pss": 1077,
      "Pss_Anon": 268,
      "Pss_File": 809,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 2092,
      "VmRSS": 2092,
      "RssAnon": 324,
      "RssFile": 1768,
      "RssShmem": 0,
      "rchar": 100542088,
      "wchar": 103,
      "read_bytes": 0,
      "write_bytes": 192512,
      "Pss": 1429,
      "Pss_Anon": 324,
      "Pss_File": 1105,
      "Pss_Shmem": 0
    },
    "left": {},
    "right": {},
    "join": {
      "VmHWM": 4112,
      "VmRSS": 4112,
      "RssAnon": 2312,
      "RssFile": 1800,
      "RssShmem": 0,
      "rchar": 107292296,
      "wchar": 237,
      "read_bytes": 0,
      "write_bytes": 192512,
      "Pss": 3442,
      "Pss_Anon": 2312,
      "Pss_File": 1130,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 4112,
      "VmRSS": 4112,
      "RssAnon": 2312,
      "RssFile": 1800,
      "RssShmem": 0,
      "rchar": 111085192,
      "wchar": 286,
      "read_bytes": 0,
      "write_bytes": 192512,
      "Pss": 3442,
      "Pss_Anon": 2312,
      "Pss_File": 1130,
      "Pss_Shmem": 0
    }
  },
  "final_sample": {
    "VmHWM": 4112,
    "VmRSS": 4112,
    "RssAnon": 2312,
    "RssFile": 1800,
    "RssShmem": 0,
    "rchar": 111085192,
    "wchar": 286,
    "read_bytes": 0,
    "write_bytes": 192512,
    "Pss": 3442,
    "Pss_Anon": 2312,
    "Pss_File": 1130,
    "Pss_Shmem": 0
  },
  "files": {
    "main.db-wal": {
      "bytes": 100519792,
      "blocks": 100519936
    },
    "main.db-shm": {
      "bytes": 196608,
      "blocks": 196608
    },
    "main.db": {
      "bytes": 4096,
      "blocks": 4096
    }
  },
  "last_progress": []
}
```

</details>

<details><summary>gamma-sqlite-131072/seed.json</summary>

```json
{
  "binary": "large-gamma-sqlite",
  "mode": "seed",
  "n": 131072,
  "utc": "2026-12-03T18:24:33.762809+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 4480,
  "rss_accounting": "native_wait4",
  "cpu_user": 1.506877,
  "cpu_sys": 0.19996,
  "wall_s": 2.582658077999895,
  "events": [
    [
      0.0029400100002021645,
      "begin",
      "create"
    ],
    [
      0.015002894000190281,
      "end",
      "create"
    ],
    [
      0.015006538999841723,
      "begin",
      "seed"
    ],
    [
      2.3716758800001116,
      "end",
      "seed"
    ],
    [
      2.371681797999827,
      "begin",
      "steady"
    ],
    [
      2.4717708560001483,
      "end",
      "steady"
    ],
    [
      2.4717747320000854,
      "begin",
      "left"
    ],
    [
      2.4802147509999486,
      "end",
      "left"
    ],
    [
      2.4802181660002134,
      "begin",
      "right"
    ],
    [
      2.482388257999901,
      "end",
      "right"
    ],
    [
      2.482391092999933,
      "begin",
      "join"
    ],
    [
      2.5330021989998386,
      "end",
      "join"
    ],
    [
      2.533007776999966,
      "begin",
      "anti"
    ],
    [
      2.58111823299987,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "create": 0.012062883999988117,
    "seed": 2.35666934100027,
    "steady": 0.10008905800032153,
    "left": 0.008440018999863241,
    "right": 0.002170091999687429,
    "join": 0.0506111059999057,
    "anti": 0.048110455999903934
  },
  "phase_max": {
    "startup": {
      "VmHWM": 88,
      "VmRSS": 88,
      "RssAnon": 32,
      "RssFile": 56,
      "RssShmem": 0,
      "rchar": 1636,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "create": {
      "VmHWM": 2028,
      "VmRSS": 2028,
      "RssAnon": 344,
      "RssFile": 1684,
      "RssShmem": 0,
      "rchar": 9968,
      "wchar": 82959,
      "read_bytes": 0,
      "write_bytes": 172032
    },
    "seed": {
      "VmHWM": 4636,
      "VmRSS": 4636,
      "RssAnon": 2764,
      "RssFile": 1872,
      "RssShmem": 0,
      "rchar": 394992,
      "wchar": 100437993,
      "read_bytes": 0,
      "write_bytes": 104865792,
      "Pss": 3955,
      "Pss_Anon": 2764,
      "Pss_File": 1191,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 4636,
      "VmRSS": 4636,
      "RssAnon": 2764,
      "RssFile": 1872,
      "RssShmem": 0,
      "rchar": 394992,
      "wchar": 100524600,
      "read_bytes": 0,
      "write_bytes": 104955904,
      "Pss": 3955,
      "Pss_Anon": 2764,
      "Pss_File": 1191,
      "Pss_Shmem": 0
    },
    "right": {
      "VmHWM": 4636,
      "VmRSS": 4636,
      "RssAnon": 2764,
      "RssFile": 1872,
      "RssShmem": 0,
      "rchar": 2811632,
      "wchar": 100524684,
      "read_bytes": 0,
      "write_bytes": 104955904
    },
    "join": {
      "VmHWM": 4644,
      "VmRSS": 4644,
      "RssAnon": 2764,
      "RssFile": 1880,
      "RssShmem": 0,
      "rchar": 7120624,
      "wchar": 100524734,
      "read_bytes": 0,
      "write_bytes": 104955904,
      "Pss": 3963,
      "Pss_Anon": 2764,
      "Pss_File": 1199,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 4644,
      "VmRSS": 4644,
      "RssAnon": 2764,
      "RssFile": 1880,
      "RssShmem": 0,
      "rchar": 11007728,
      "wchar": 100524783,
      "read_bytes": 0,
      "write_bytes": 104955904,
      "Pss": 3963,
      "Pss_Anon": 2764,
      "Pss_File": 1199,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {
      "VmHWM": 2028,
      "VmRSS": 2028,
      "RssAnon": 344,
      "RssFile": 1684,
      "RssShmem": 0,
      "rchar": 9968,
      "wchar": 82959,
      "read_bytes": 0,
      "write_bytes": 172032
    },
    "seed": {
      "VmHWM": 4636,
      "VmRSS": 4636,
      "RssAnon": 2764,
      "RssFile": 1872,
      "RssShmem": 0,
      "rchar": 394992,
      "wchar": 100437993,
      "read_bytes": 0,
      "write_bytes": 104865792
    },
    "steady": {
      "VmHWM": 4636,
      "VmRSS": 4636,
      "RssAnon": 2764,
      "RssFile": 1872,
      "RssShmem": 0,
      "rchar": 394992,
      "wchar": 100524600,
      "read_bytes": 0,
      "write_bytes": 104955904,
      "Pss": 3955,
      "Pss_Anon": 2764,
      "Pss_File": 1191,
      "Pss_Shmem": 0
    },
    "left": {},
    "right": {
      "VmHWM": 4636,
      "VmRSS": 4636,
      "RssAnon": 2764,
      "RssFile": 1872,
      "RssShmem": 0,
      "rchar": 2811632,
      "wchar": 100524684,
      "read_bytes": 0,
      "write_bytes": 104955904
    },
    "join": {
      "VmHWM": 4644,
      "VmRSS": 4644,
      "RssAnon": 2764,
      "RssFile": 1880,
      "RssShmem": 0,
      "rchar": 7120624,
      "wchar": 100524734,
      "read_bytes": 0,
      "write_bytes": 104955904,
      "Pss": 3963,
      "Pss_Anon": 2764,
      "Pss_File": 1199,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 4644,
      "VmRSS": 4644,
      "RssAnon": 2764,
      "RssFile": 1880,
      "RssShmem": 0,
      "rchar": 11007728,
      "wchar": 100524783,
      "read_bytes": 0,
      "write_bytes": 104955904,
      "Pss": 3963,
      "Pss_Anon": 2764,
      "Pss_File": 1199,
      "Pss_Shmem": 0
    }
  },
  "final_sample": {
    "VmHWM": 4644,
    "VmRSS": 4644,
    "RssAnon": 2764,
    "RssFile": 1880,
    "RssShmem": 0,
    "rchar": 11007728,
    "wchar": 100524783,
    "read_bytes": 0,
    "write_bytes": 104955904,
    "Pss": 3963,
    "Pss_Anon": 2764,
    "Pss_File": 1199,
    "Pss_Shmem": 0
  },
  "files": {
    "main.db-wal": {
      "bytes": 100519792,
      "blocks": 100519936
    },
    "main.db-shm": {
      "bytes": 196608,
      "blocks": 196608
    },
    "main.db": {
      "bytes": 4096,
      "blocks": 4096
    }
  },
  "last_progress": [
    [
      "PROGRESS",
      "1024",
      "32704"
    ]
  ]
}
```

</details>

<details><summary>gamma-sqlite-32768/reopen.json</summary>

```json
{
  "binary": "large-gamma-sqlite",
  "mode": "reopen",
  "n": 32768,
  "utc": "2026-12-03T18:24:33.557676+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 2944,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.03235,
  "cpu_sys": 0.05986,
  "wall_s": 0.19832123600008345,
  "events": [
    [
      0.009958912000001874,
      "begin",
      "reopen"
    ],
    [
      0.0718805810001868,
      "end",
      "reopen"
    ],
    [
      0.07188564799980668,
      "begin",
      "steady"
    ],
    [
      0.17200110700014193,
      "end",
      "steady"
    ],
    [
      0.17200600500018481,
      "begin",
      "left"
    ],
    [
      0.17426706400010517,
      "end",
      "left"
    ],
    [
      0.1742699179999363,
      "begin",
      "right"
    ],
    [
      0.17476610399990022,
      "end",
      "right"
    ],
    [
      0.17476822700018602,
      "begin",
      "join"
    ],
    [
      0.18663268399996014,
      "end",
      "join"
    ],
    [
      0.18663603899994996,
      "begin",
      "anti"
    ],
    [
      0.19650492600021607,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "reopen": 0.06192166900018492,
    "steady": 0.10011545900033525,
    "left": 0.002261058999920351,
    "right": 0.0004961859999639273,
    "join": 0.01186445699977412,
    "anti": 0.009868887000266113
  },
  "phase_max": {
    "startup": {
      "VmHWM": 232,
      "VmRSS": 232,
      "RssAnon": 44,
      "RssFile": 188,
      "RssShmem": 0,
      "rchar": 4980,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "reopen": {
      "VmHWM": 1616,
      "VmRSS": 1616,
      "RssAnon": 272,
      "RssFile": 1344,
      "RssShmem": 0,
      "rchar": 18175144,
      "wchar": 35,
      "read_bytes": 0,
      "write_bytes": 61440,
      "Pss": 953,
      "Pss_Anon": 272,
      "Pss_File": 681,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 1968,
      "VmRSS": 1968,
      "RssAnon": 328,
      "RssFile": 1640,
      "RssShmem": 0,
      "rchar": 24268576,
      "wchar": 71,
      "read_bytes": 0,
      "write_bytes": 61440,
      "Pss": 1305,
      "Pss_Anon": 328,
      "Pss_File": 977,
      "Pss_Shmem": 0
    },
    "join": {
      "VmHWM": 2976,
      "VmRSS": 2976,
      "RssAnon": 1304,
      "RssFile": 1672,
      "RssShmem": 0,
      "rchar": 25272096,
      "wchar": 204,
      "read_bytes": 0,
      "write_bytes": 61440
    },
    "between": {
      "VmHWM": 2944,
      "VmRSS": 2072,
      "RssAnon": 460,
      "RssFile": 1612,
      "RssShmem": 0,
      "rchar": 25272096,
      "wchar": 282,
      "read_bytes": 0,
      "write_bytes": 61440
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 1616,
      "VmRSS": 1616,
      "RssAnon": 272,
      "RssFile": 1344,
      "RssShmem": 0,
      "rchar": 18175144,
      "wchar": 35,
      "read_bytes": 0,
      "write_bytes": 61440
    },
    "steady": {
      "VmHWM": 1968,
      "VmRSS": 1968,
      "RssAnon": 328,
      "RssFile": 1640,
      "RssShmem": 0,
      "rchar": 24268576,
      "wchar": 71,
      "read_bytes": 0,
      "write_bytes": 61440,
      "Pss": 1305,
      "Pss_Anon": 328,
      "Pss_File": 977,
      "Pss_Shmem": 0
    },
    "left": {},
    "right": {},
    "join": {
      "VmHWM": 2976,
      "VmRSS": 2976,
      "RssAnon": 1304,
      "RssFile": 1672,
      "RssShmem": 0,
      "rchar": 25272096,
      "wchar": 204,
      "read_bytes": 0,
      "write_bytes": 61440
    },
    "anti": {}
  },
  "final_sample": {
    "VmHWM": 2944,
    "VmRSS": 2072,
    "RssAnon": 460,
    "RssFile": 1612,
    "RssShmem": 0,
    "rchar": 25272096,
    "wchar": 282,
    "read_bytes": 0,
    "write_bytes": 61440
  },
  "files": {
    "main.db-wal": {
      "bytes": 24254472,
      "blocks": 24256512
    },
    "main.db-shm": {
      "bytes": 65536,
      "blocks": 65536
    },
    "main.db": {
      "bytes": 4096,
      "blocks": 4096
    }
  },
  "last_progress": []
}
```

</details>

<details><summary>gamma-sqlite-32768/seed.json</summary>

```json
{
  "binary": "large-gamma-sqlite",
  "mode": "seed",
  "n": 32768,
  "utc": "2026-12-03T18:24:32.866636+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 4352,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.352734,
  "cpu_sys": 0.052998,
  "wall_s": 0.6772624420000284,
  "events": [
    [
      0.0032213029999184073,
      "begin",
      "create"
    ],
    [
      0.012459161000151653,
      "end",
      "create"
    ],
    [
      0.012462827000035759,
      "begin",
      "seed"
    ],
    [
      0.5078617640001539,
      "end",
      "seed"
    ],
    [
      0.5078693450000173,
      "begin",
      "steady"
    ],
    [
      0.6096654449997914,
      "end",
      "steady"
    ],
    [
      0.6097073579999233,
      "begin",
      "left"
    ],
    [
      0.6136742119997507,
      "end",
      "left"
    ],
    [
      0.613678637999783,
      "begin",
      "right"
    ],
    [
      0.6156378840000798,
      "end",
      "right"
    ],
    [
      0.6156402470001012,
      "begin",
      "join"
    ],
    [
      0.6462503749999087,
      "end",
      "join"
    ],
    [
      0.6462962539999353,
      "begin",
      "anti"
    ],
    [
      0.656558591999783,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "create": 0.009237858000233246,
    "seed": 0.49539893700011817,
    "steady": 0.10179609999977401,
    "left": 0.0039668539998274355,
    "right": 0.0019592460002968437,
    "join": 0.030610127999807446,
    "anti": 0.01026233799984766
  },
  "phase_max": {
    "startup": {
      "VmHWM": 220,
      "VmRSS": 220,
      "RssAnon": 100,
      "RssFile": 120,
      "RssShmem": 0,
      "rchar": 0,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "seed": {
      "VmHWM": 4492,
      "VmRSS": 4492,
      "RssAnon": 2748,
      "RssFile": 1744,
      "RssShmem": 0,
      "rchar": 46832,
      "wchar": 23682361,
      "read_bytes": 20480,
      "write_bytes": 24825856,
      "Pss": 3811,
      "Pss_Anon": 2748,
      "Pss_File": 1063,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 4492,
      "VmRSS": 4492,
      "RssAnon": 2748,
      "RssFile": 1744,
      "RssShmem": 0,
      "rchar": 46832,
      "wchar": 24259208,
      "read_bytes": 20480,
      "write_bytes": 25427968,
      "Pss": 3811,
      "Pss_Anon": 2748,
      "Pss_File": 1063,
      "Pss_Shmem": 0
    },
    "right": {
      "VmHWM": 4500,
      "VmRSS": 4500,
      "RssAnon": 2748,
      "RssFile": 1752,
      "RssShmem": 0,
      "rchar": 546544,
      "wchar": 24259341,
      "read_bytes": 20480,
      "write_bytes": 25427968
    },
    "join": {
      "VmHWM": 4500,
      "VmRSS": 4500,
      "RssAnon": 2748,
      "RssFile": 1752,
      "RssShmem": 0,
      "rchar": 599792,
      "wchar": 24259389,
      "read_bytes": 20480,
      "write_bytes": 25427968
    },
    "anti": {
      "VmHWM": 4500,
      "VmRSS": 4500,
      "RssAnon": 2748,
      "RssFile": 1752,
      "RssShmem": 0,
      "rchar": 599792,
      "wchar": 24259389,
      "read_bytes": 20480,
      "write_bytes": 25427968
    },
    "between": {
      "VmHWM": 4436,
      "VmRSS": 4436,
      "RssAnon": 2748,
      "RssFile": 1688,
      "RssShmem": 0,
      "rchar": 599792,
      "wchar": 24259419,
      "read_bytes": 20480,
      "write_bytes": 25427968,
      "Pss": 3755,
      "Pss_Anon": 2748,
      "Pss_File": 1007,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 4492,
      "VmRSS": 4492,
      "RssAnon": 2748,
      "RssFile": 1744,
      "RssShmem": 0,
      "rchar": 46832,
      "wchar": 23682361,
      "read_bytes": 20480,
      "write_bytes": 24825856
    },
    "steady": {
      "VmHWM": 4492,
      "VmRSS": 4492,
      "RssAnon": 2748,
      "RssFile": 1744,
      "RssShmem": 0,
      "rchar": 46832,
      "wchar": 24259208,
      "read_bytes": 20480,
      "write_bytes": 25427968,
      "Pss": 3811,
      "Pss_Anon": 2748,
      "Pss_File": 1063,
      "Pss_Shmem": 0
    },
    "left": {},
    "right": {
      "VmHWM": 4500,
      "VmRSS": 4500,
      "RssAnon": 2748,
      "RssFile": 1752,
      "RssShmem": 0,
      "rchar": 546544,
      "wchar": 24259341,
      "read_bytes": 20480,
      "write_bytes": 25427968
    },
    "join": {
      "VmHWM": 4500,
      "VmRSS": 4500,
      "RssAnon": 2748,
      "RssFile": 1752,
      "RssShmem": 0,
      "rchar": 599792,
      "wchar": 24259389,
      "read_bytes": 20480,
      "write_bytes": 25427968
    },
    "anti": {
      "VmHWM": 4500,
      "VmRSS": 4500,
      "RssAnon": 2748,
      "RssFile": 1752,
      "RssShmem": 0,
      "rchar": 599792,
      "wchar": 24259389,
      "read_bytes": 20480,
      "write_bytes": 25427968
    }
  },
  "final_sample": {
    "VmHWM": 4436,
    "VmRSS": 4436,
    "RssAnon": 2748,
    "RssFile": 1688,
    "RssShmem": 0,
    "rchar": 599792,
    "wchar": 24259419,
    "read_bytes": 20480,
    "write_bytes": 25427968,
    "Pss": 3755,
    "Pss_Anon": 2748,
    "Pss_File": 1007,
    "Pss_Shmem": 0
  },
  "files": {
    "main.db-wal": {
      "bytes": 24254472,
      "blocks": 24256512
    },
    "main.db-shm": {
      "bytes": 65536,
      "blocks": 65536
    },
    "main.db": {
      "bytes": 4096,
      "blocks": 4096
    }
  },
  "last_progress": []
}
```

</details>

<details><summary>scalar-1702-1000000/reopen.json</summary>

```json
{
  "binary": "large-current",
  "mode": "reopen",
  "n": 1000000,
  "utc": "2026-12-03T18:29:38.095698+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 2427992,
  "rss_accounting": "native_wait4",
  "cpu_user": 49.100745,
  "cpu_sys": 4.201412,
  "wall_s": 69.16561404899994,
  "events": [
    [
      0.0026673430002119858,
      "begin",
      "reopen"
    ],
    [
      64.79626255700032,
      "end",
      "reopen"
    ],
    [
      64.79626736499995,
      "begin",
      "steady"
    ],
    [
      64.91254825600026,
      "end",
      "steady"
    ],
    [
      64.91255440500026,
      "begin",
      "verify"
    ],
    [
      65.73754999600033,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "reopen": 64.7935952140001,
    "steady": 0.11628089100031502,
    "verify": 0.8249955910000608
  },
  "phase_max": {
    "startup": {
      "VmHWM": 88,
      "VmRSS": 88,
      "RssAnon": 36,
      "RssFile": 52,
      "RssShmem": 0,
      "rchar": 1524,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "reopen": {
      "VmHWM": 2296264,
      "VmRSS": 2296264,
      "RssAnon": 2279284,
      "RssFile": 16980,
      "RssShmem": 0,
      "rchar": 293658851,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 2295136,
      "Pss_Anon": 2278904,
      "Pss_File": 16239,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 2297208,
      "VmRSS": 2297208,
      "RssAnon": 2279284,
      "RssFile": 17924,
      "RssShmem": 0,
      "rchar": 293658851,
      "wchar": 129,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 2296585,
      "Pss_Anon": 2279284,
      "Pss_File": 17301,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 2428032,
      "VmRSS": 2428032,
      "RssAnon": 2409660,
      "RssFile": 18372,
      "RssShmem": 0,
      "rchar": 293658851,
      "wchar": 239,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 2427409,
      "Pss_Anon": 2409660,
      "Pss_File": 17749,
      "Pss_Shmem": 0
    },
    "between": {
      "VmHWM": 2427992,
      "VmRSS": 2404720,
      "RssAnon": 2386220,
      "RssFile": 18500,
      "RssShmem": 0,
      "rchar": 293658851,
      "wchar": 270,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 2404097,
      "Pss_Anon": 2386220,
      "Pss_File": 17877,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 2296264,
      "VmRSS": 2296264,
      "RssAnon": 2279284,
      "RssFile": 16980,
      "RssShmem": 0,
      "rchar": 293658851,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 2297208,
      "VmRSS": 2297208,
      "RssAnon": 2279284,
      "RssFile": 17924,
      "RssShmem": 0,
      "rchar": 293658851,
      "wchar": 129,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 2296585,
      "Pss_Anon": 2279284,
      "Pss_File": 17301,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 2428032,
      "VmRSS": 2428032,
      "RssAnon": 2409660,
      "RssFile": 18372,
      "RssShmem": 0,
      "rchar": 293658851,
      "wchar": 239,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 2427409,
      "Pss_Anon": 2409660,
      "Pss_File": 17749,
      "Pss_Shmem": 0
    }
  },
  "final_sample": {
    "VmHWM": 2427992,
    "VmRSS": 2297920,
    "RssAnon": 2279420,
    "RssFile": 18500,
    "RssShmem": 0,
    "rchar": 293658851,
    "wchar": 270,
    "read_bytes": 0,
    "write_bytes": 0
  },
  "files": {
    "main.db": {
      "bytes": 293661957,
      "blocks": 293662720
    }
  },
  "last_progress": []
}
```

</details>

<details><summary>scalar-1702-1000000/seed.json</summary>

```json
{
  "binary": "large-current",
  "mode": "seed",
  "n": 1000000,
  "utc": "2026-12-03T18:27:35.427793+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 2969708,
  "rss_accounting": "native_wait4",
  "cpu_user": 75.956688,
  "cpu_sys": 8.699658,
  "wall_s": 122.66667948399981,
  "events": [
    [
      0.0022004120000929106,
      "begin",
      "create"
    ],
    [
      0.005930345999786368,
      "end",
      "create"
    ],
    [
      0.005933761000051163,
      "begin",
      "seed"
    ],
    [
      117.85081711300018,
      "end",
      "seed"
    ],
    [
      117.85082446500019,
      "begin",
      "steady"
    ],
    [
      117.95120078899981,
      "end",
      "steady"
    ],
    [
      117.95120661800001,
      "begin",
      "verify"
    ],
    [
      118.6172927739999,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "create": 0.0037299339996934577,
    "seed": 117.84488335200012,
    "steady": 0.10037632399962604,
    "verify": 0.6660861559998921
  },
  "phase_max": {
    "startup": {
      "VmHWM": 24,
      "VmRSS": 24,
      "RssAnon": 24,
      "RssFile": 0,
      "RssShmem": 0,
      "rchar": 1524,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "seed": {
      "VmHWM": 2837360,
      "VmRSS": 2837360,
      "RssAnon": 2818372,
      "RssFile": 18988,
      "RssShmem": 0,
      "rchar": 10831,
      "wchar": 293639010,
      "read_bytes": 0,
      "write_bytes": 357621760,
      "Pss": 2836073,
      "Pss_Anon": 2817704,
      "Pss_File": 18371,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 2837424,
      "VmRSS": 2837424,
      "RssAnon": 2818372,
      "RssFile": 19052,
      "RssShmem": 0,
      "rchar": 10831,
      "wchar": 293658349,
      "read_bytes": 0,
      "write_bytes": 357646336,
      "Pss": 2836805,
      "Pss_Anon": 2818372,
      "Pss_File": 18433,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 2969788,
      "VmRSS": 2969788,
      "RssAnon": 2950672,
      "RssFile": 19116,
      "RssShmem": 0,
      "rchar": 10831,
      "wchar": 293658459,
      "read_bytes": 0,
      "write_bytes": 357646336,
      "Pss": 2969169,
      "Pss_Anon": 2950672,
      "Pss_File": 18497,
      "Pss_Shmem": 0
    },
    "between": {
      "VmHWM": 2969708,
      "VmRSS": 2946476,
      "RssAnon": 2927232,
      "RssFile": 19244,
      "RssShmem": 0,
      "rchar": 10831,
      "wchar": 293658490,
      "read_bytes": 0,
      "write_bytes": 357646336,
      "Pss": 2945857,
      "Pss_Anon": 2927232,
      "Pss_File": 18625,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 2837360,
      "VmRSS": 2837360,
      "RssAnon": 2818372,
      "RssFile": 18988,
      "RssShmem": 0,
      "rchar": 10831,
      "wchar": 293639010,
      "read_bytes": 0,
      "write_bytes": 357621760
    },
    "steady": {
      "VmHWM": 2837424,
      "VmRSS": 2837424,
      "RssAnon": 2818372,
      "RssFile": 19052,
      "RssShmem": 0,
      "rchar": 10831,
      "wchar": 293658349,
      "read_bytes": 0,
      "write_bytes": 357646336,
      "Pss": 2836805,
      "Pss_Anon": 2818372,
      "Pss_File": 18433,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 2969788,
      "VmRSS": 2969788,
      "RssAnon": 2950672,
      "RssFile": 19116,
      "RssShmem": 0,
      "rchar": 10831,
      "wchar": 293658459,
      "read_bytes": 0,
      "write_bytes": 357646336,
      "Pss": 2969169,
      "Pss_Anon": 2950672,
      "Pss_File": 18497,
      "Pss_Shmem": 0
    }
  },
  "final_sample": {
    "VmHWM": 2969708,
    "VmRSS": 2946476,
    "RssAnon": 2927232,
    "RssFile": 19244,
    "RssShmem": 0,
    "rchar": 10831,
    "wchar": 293658490,
    "read_bytes": 0,
    "write_bytes": 357646336
  },
  "files": {
    "main.db": {
      "bytes": 293661957,
      "blocks": 293662720
    }
  },
  "last_progress": [
    [
      "PROGRESS",
      "7680",
      "982785"
    ]
  ]
}
```

</details>

<details><summary>scalar-1702-131072/reopen.json</summary>

```json
{
  "binary": "large-current",
  "mode": "reopen",
  "n": 131072,
  "utc": "2026-12-03T18:24:13.676845+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 333680,
  "rss_accounting": "native_wait4",
  "cpu_user": 3.368925,
  "cpu_sys": 0.1807,
  "wall_s": 3.8107377629999064,
  "events": [
    [
      0.0038470489998871926,
      "begin",
      "reopen"
    ],
    [
      3.3851656609999736,
      "end",
      "reopen"
    ],
    [
      3.385169978000249,
      "begin",
      "steady"
    ],
    [
      3.4880189280002014,
      "end",
      "steady"
    ],
    [
      3.4880279510002765,
      "begin",
      "verify"
    ],
    [
      3.5439825870003006,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "reopen": 3.3813186120000864,
    "steady": 0.10284894999995231,
    "verify": 0.05595463600002404
  },
  "phase_max": {
    "startup": {
      "VmHWM": 184,
      "VmRSS": 184,
      "RssAnon": 104,
      "RssFile": 80,
      "RssShmem": 0,
      "rchar": 956,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "reopen": {
      "VmHWM": 315220,
      "VmRSS": 315220,
      "RssAnon": 298244,
      "RssFile": 16976,
      "RssShmem": 0,
      "rchar": 38512398,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 313098,
      "Pss_Anon": 296724,
      "Pss_File": 16374,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 316328,
      "VmRSS": 316328,
      "RssAnon": 298424,
      "RssFile": 17904,
      "RssShmem": 0,
      "rchar": 38512654,
      "wchar": 124,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 315722,
      "Pss_Anon": 298424,
      "Pss_File": 17298,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 332604,
      "VmRSS": 332604,
      "RssAnon": 314252,
      "RssFile": 18352,
      "RssShmem": 0,
      "rchar": 38512654,
      "wchar": 229,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 332098,
      "Pss_Anon": 314352,
      "Pss_File": 17746,
      "Pss_Shmem": 0
    },
    "between": {
      "VmHWM": 333680,
      "VmRSS": 330604,
      "RssAnon": 312060,
      "RssFile": 18544,
      "RssShmem": 0,
      "rchar": 38512654,
      "wchar": 259,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 329998,
      "Pss_Anon": 312060,
      "Pss_File": 17938,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 315220,
      "VmRSS": 315220,
      "RssAnon": 298244,
      "RssFile": 16976,
      "RssShmem": 0,
      "rchar": 38512398,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 316328,
      "VmRSS": 316328,
      "RssAnon": 298424,
      "RssFile": 17904,
      "RssShmem": 0,
      "rchar": 38512654,
      "wchar": 124,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 315722,
      "Pss_Anon": 298424,
      "Pss_File": 17298,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 332604,
      "VmRSS": 332604,
      "RssAnon": 314252,
      "RssFile": 18352,
      "RssShmem": 0,
      "rchar": 38512654,
      "wchar": 229,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 332098,
      "Pss_Anon": 314352,
      "Pss_File": 17746,
      "Pss_Shmem": 0
    }
  },
  "final_sample": {
    "VmHWM": 333680,
    "VmRSS": 330604,
    "RssAnon": 312060,
    "RssFile": 18544,
    "RssShmem": 0,
    "rchar": 38512654,
    "wchar": 259,
    "read_bytes": 0,
    "write_bytes": 0
  },
  "files": {
    "main.db": {
      "bytes": 38515760,
      "blocks": 38518784
    }
  },
  "last_progress": []
}
```

</details>

<details><summary>scalar-1702-131072/seed.json</summary>

```json
{
  "binary": "large-current",
  "mode": "seed",
  "n": 131072,
  "utc": "2026-12-03T18:24:05.974662+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 405852,
  "rss_accounting": "native_wait4",
  "cpu_user": 5.154714,
  "cpu_sys": 0.874194,
  "wall_s": 7.701801269000043,
  "events": [
    [
      0.0053780150001330185,
      "begin",
      "create"
    ],
    [
      0.009502265000264742,
      "end",
      "create"
    ],
    [
      0.00953569500006779,
      "begin",
      "seed"
    ],
    [
      7.168463256999985,
      "end",
      "seed"
    ],
    [
      7.16846989700025,
      "begin",
      "steady"
    ],
    [
      7.2701131600001645,
      "end",
      "steady"
    ],
    [
      7.270117596000091,
      "begin",
      "verify"
    ],
    [
      7.3061034490001475,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "create": 0.004124250000131724,
    "seed": 7.158927561999917,
    "steady": 0.10164326299991444,
    "verify": 0.03598585300005652
  },
  "phase_max": {
    "startup": {
      "VmHWM": 8,
      "VmRSS": 8,
      "RssAnon": 8,
      "RssFile": 0,
      "RssShmem": 0,
      "rchar": 1524,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "seed": {
      "VmHWM": 388184,
      "VmRSS": 388184,
      "RssAnon": 369276,
      "RssFile": 18908,
      "RssShmem": 0,
      "rchar": 10831,
      "wchar": 38436473,
      "read_bytes": 0,
      "write_bytes": 46804992,
      "Pss": 386506,
      "Pss_Anon": 368204,
      "Pss_File": 18302,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 389224,
      "VmRSS": 389224,
      "RssAnon": 370252,
      "RssFile": 18972,
      "RssShmem": 0,
      "rchar": 10831,
      "wchar": 38511874,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 388618,
      "Pss_Anon": 370252,
      "Pss_File": 18366,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 406004,
      "VmRSS": 406004,
      "RssAnon": 387032,
      "RssFile": 18972,
      "RssShmem": 0,
      "rchar": 10831,
      "wchar": 38511979,
      "read_bytes": 0,
      "write_bytes": 46903296
    },
    "between": {
      "VmHWM": 405852,
      "VmRSS": 402928,
      "RssAnon": 383956,
      "RssFile": 18972,
      "RssShmem": 0,
      "rchar": 10831,
      "wchar": 38512009,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 402322,
      "Pss_Anon": 383956,
      "Pss_File": 18366,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 388184,
      "VmRSS": 388184,
      "RssAnon": 369276,
      "RssFile": 18908,
      "RssShmem": 0,
      "rchar": 10831,
      "wchar": 38436473,
      "read_bytes": 0,
      "write_bytes": 46804992
    },
    "steady": {
      "VmHWM": 389224,
      "VmRSS": 389224,
      "RssAnon": 370252,
      "RssFile": 18972,
      "RssShmem": 0,
      "rchar": 10831,
      "wchar": 38511874,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 388618,
      "Pss_Anon": 370252,
      "Pss_File": 18366,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 406004,
      "VmRSS": 406004,
      "RssAnon": 387032,
      "RssFile": 18972,
      "RssShmem": 0,
      "rchar": 10831,
      "wchar": 38511979,
      "read_bytes": 0,
      "write_bytes": 46903296
    }
  },
  "final_sample": {
    "VmHWM": 405852,
    "VmRSS": 402928,
    "RssAnon": 383956,
    "RssFile": 18972,
    "RssShmem": 0,
    "rchar": 10831,
    "wchar": 38512009,
    "read_bytes": 0,
    "write_bytes": 46903296
  },
  "files": {
    "main.db": {
      "bytes": 38515760,
      "blocks": 38518784
    }
  },
  "last_progress": [
    [
      "PROGRESS",
      "1024",
      "130817"
    ]
  ]
}
```

</details>

<details><summary>scalar-1702-32768/reopen.json</summary>

```json
{
  "binary": "large-current",
  "mode": "reopen",
  "n": 32768,
  "utc": "2026-12-03T18:24:05.146117+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 98032,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.610596,
  "cpu_sys": 0.065064,
  "wall_s": 0.8210893359996589,
  "events": [
    [
      0.0025666639999144536,
      "begin",
      "reopen"
    ],
    [
      0.6495063150000533,
      "end",
      "reopen"
    ],
    [
      0.6500957909997851,
      "begin",
      "steady"
    ],
    [
      0.754603398999734,
      "end",
      "steady"
    ],
    [
      0.7546080659999461,
      "begin",
      "verify"
    ],
    [
      0.759093639999719,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "reopen": 0.6469396510001388,
    "steady": 0.10450760799994896,
    "verify": 0.004485573999772896
  },
  "phase_max": {
    "startup": {
      "VmHWM": 228,
      "VmRSS": 228,
      "RssAnon": 108,
      "RssFile": 120,
      "RssShmem": 0,
      "rchar": 1524,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "reopen": {
      "VmHWM": 92720,
      "VmRSS": 92720,
      "RssAnon": 75744,
      "RssFile": 16976,
      "RssShmem": 0,
      "rchar": 9647374,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 91302,
      "Pss_Anon": 74928,
      "Pss_File": 16374,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 93648,
      "VmRSS": 93648,
      "RssAnon": 75744,
      "RssFile": 17904,
      "RssShmem": 0,
      "rchar": 9647374,
      "wchar": 121,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 93042,
      "Pss_Anon": 75744,
      "Pss_File": 17298,
      "Pss_Shmem": 0
    },
    "between": {
      "VmHWM": 98032,
      "VmRSS": 97372,
      "RssAnon": 78828,
      "RssFile": 18544,
      "RssShmem": 0,
      "rchar": 9647374,
      "wchar": 252,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 96766,
      "Pss_Anon": 78828,
      "Pss_File": 17938,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 92720,
      "VmRSS": 92720,
      "RssAnon": 75744,
      "RssFile": 16976,
      "RssShmem": 0,
      "rchar": 9647374,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 93648,
      "VmRSS": 93648,
      "RssAnon": 75744,
      "RssFile": 17904,
      "RssShmem": 0,
      "rchar": 9647374,
      "wchar": 121,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 93042,
      "Pss_Anon": 75744,
      "Pss_File": 17298,
      "Pss_Shmem": 0
    },
    "verify": {}
  },
  "final_sample": {
    "VmHWM": 98032,
    "VmRSS": 97372,
    "RssAnon": 78828,
    "RssFile": 18544,
    "RssShmem": 0,
    "rchar": 9647374,
    "wchar": 252,
    "read_bytes": 0,
    "write_bytes": 0,
    "Pss": 96766,
    "Pss_Anon": 78828,
    "Pss_File": 17938,
    "Pss_Shmem": 0
  },
  "files": {
    "main.db": {
      "bytes": 9650480,
      "blocks": 9654272
    }
  },
  "last_progress": []
}
```

</details>

<details><summary>scalar-1702-32768/seed.json</summary>

```json
{
  "binary": "large-current",
  "mode": "seed",
  "n": 32768,
  "utc": "2026-12-03T18:24:03.598254+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 116568,
  "rss_accounting": "native_wait4",
  "cpu_user": 1.011862,
  "cpu_sys": 0.051974,
  "wall_s": 1.5475499250001121,
  "events": [
    [
      0.002427705000172864,
      "begin",
      "create"
    ],
    [
      0.009768627000084962,
      "end",
      "create"
    ],
    [
      0.009772952999810514,
      "begin",
      "seed"
    ],
    [
      1.3577912579999065,
      "end",
      "seed"
    ],
    [
      1.357796345999759,
      "begin",
      "steady"
    ],
    [
      1.4585167360000924,
      "end",
      "steady"
    ],
    [
      1.4585216229997968,
      "begin",
      "verify"
    ],
    [
      1.465450045000125,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "create": 0.007340921999912098,
    "seed": 1.348018305000096,
    "steady": 0.10072039000033328,
    "verify": 0.006928422000328283
  },
  "phase_max": {
    "startup": {
      "VmHWM": 232,
      "VmRSS": 232,
      "RssAnon": 112,
      "RssFile": 120,
      "RssShmem": 0,
      "rchar": 1524,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "seed": {
      "VmHWM": 112536,
      "VmRSS": 112536,
      "RssAnon": 93568,
      "RssFile": 18968,
      "RssShmem": 0,
      "rchar": 10831,
      "wchar": 9646344,
      "read_bytes": 0,
      "write_bytes": 11743232,
      "Pss": 109706,
      "Pss_Anon": 91344,
      "Pss_File": 18362,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 112868,
      "VmRSS": 112868,
      "RssAnon": 93836,
      "RssFile": 19032,
      "RssShmem": 0,
      "rchar": 10831,
      "wchar": 9646550,
      "read_bytes": 0,
      "write_bytes": 11747328,
      "Pss": 112262,
      "Pss_Anon": 93836,
      "Pss_File": 18426,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 112868,
      "VmRSS": 112868,
      "RssAnon": 93836,
      "RssFile": 19032,
      "RssShmem": 0,
      "rchar": 10831,
      "wchar": 9646586,
      "read_bytes": 0,
      "write_bytes": 11747328
    },
    "between": {
      "VmHWM": 116568,
      "VmRSS": 115884,
      "RssAnon": 96788,
      "RssFile": 19096,
      "RssShmem": 0,
      "rchar": 10831,
      "wchar": 9646681,
      "read_bytes": 0,
      "write_bytes": 11747328,
      "Pss": 115278,
      "Pss_Anon": 96788,
      "Pss_File": 18490,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 112536,
      "VmRSS": 112536,
      "RssAnon": 93568,
      "RssFile": 18968,
      "RssShmem": 0,
      "rchar": 10831,
      "wchar": 9646344,
      "read_bytes": 0,
      "write_bytes": 11743232
    },
    "steady": {
      "VmHWM": 112868,
      "VmRSS": 112868,
      "RssAnon": 93836,
      "RssFile": 19032,
      "RssShmem": 0,
      "rchar": 10831,
      "wchar": 9646550,
      "read_bytes": 0,
      "write_bytes": 11747328,
      "Pss": 112262,
      "Pss_Anon": 93836,
      "Pss_File": 18426,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 112868,
      "VmRSS": 112868,
      "RssAnon": 93836,
      "RssFile": 19032,
      "RssShmem": 0,
      "rchar": 10831,
      "wchar": 9646586,
      "read_bytes": 0,
      "write_bytes": 11747328
    }
  },
  "final_sample": {
    "VmHWM": 116568,
    "VmRSS": 115884,
    "RssAnon": 96788,
    "RssFile": 19096,
    "RssShmem": 0,
    "rchar": 10831,
    "wchar": 9646681,
    "read_bytes": 0,
    "write_bytes": 11747328
  },
  "files": {
    "main.db": {
      "bytes": 9650480,
      "blocks": 9654272
    }
  },
  "last_progress": []
}
```

</details>

<details><summary>scalar-1702-4096/reopen.json</summary>

```json
{
  "binary": "large-current",
  "mode": "reopen",
  "n": 4096,
  "utc": "2026-12-03T18:23:59.764609+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 29020,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.044477,
  "cpu_sys": 0.004592,
  "wall_s": 0.15072947799990288,
  "events": [
    [
      0.004551292999622092,
      "begin",
      "reopen"
    ],
    [
      0.04449560399962138,
      "end",
      "reopen"
    ],
    [
      0.04450294499974916,
      "begin",
      "steady"
    ],
    [
      0.14476699399983772,
      "end",
      "steady"
    ],
    [
      0.14477122999960557,
      "begin",
      "verify"
    ],
    [
      0.14601346799963721,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "reopen": 0.03994431099999929,
    "steady": 0.10026404900008856,
    "verify": 0.001242238000031648
  },
  "phase_max": {
    "startup": {
      "VmHWM": 228,
      "VmRSS": 228,
      "RssAnon": 108,
      "RssFile": 120,
      "RssShmem": 0,
      "rchar": 1524,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "reopen": {
      "VmHWM": 25884,
      "VmRSS": 25884,
      "RssAnon": 8836,
      "RssFile": 17048,
      "RssShmem": 0,
      "rchar": 1228078,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 28400,
      "VmRSS": 28400,
      "RssAnon": 10388,
      "RssFile": 18012,
      "RssShmem": 0,
      "rchar": 1228334,
      "wchar": 118,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 27794,
      "Pss_Anon": 10388,
      "Pss_File": 17406,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 25884,
      "VmRSS": 25884,
      "RssAnon": 8836,
      "RssFile": 17048,
      "RssShmem": 0,
      "rchar": 1228078,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 28400,
      "VmRSS": 28400,
      "RssAnon": 10388,
      "RssFile": 18012,
      "RssShmem": 0,
      "rchar": 1228334,
      "wchar": 118,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 27794,
      "Pss_Anon": 10388,
      "Pss_File": 17406,
      "Pss_Shmem": 0
    },
    "verify": {}
  },
  "final_sample": {
    "VmHWM": 28400,
    "VmRSS": 28400,
    "RssAnon": 10388,
    "RssFile": 18012,
    "RssShmem": 0,
    "rchar": 1228334,
    "wchar": 118,
    "read_bytes": 0,
    "write_bytes": 0,
    "Pss": 27794,
    "Pss_Anon": 10388,
    "Pss_File": 17406,
    "Pss_Shmem": 0
  },
  "files": {
    "main.db": {
      "bytes": 1231440,
      "blocks": 1232896
    }
  },
  "last_progress": []
}
```

</details>

<details><summary>scalar-1702-4096/seed.json</summary>

```json
{
  "binary": "large-current",
  "mode": "seed",
  "n": 4096,
  "utc": "2026-12-03T18:23:59.517852+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 31616,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.063458,
  "cpu_sys": 0.037904,
  "wall_s": 0.24637944400001288,
  "events": [
    [
      0.0024779650002528797,
      "begin",
      "create"
    ],
    [
      0.00674193099985132,
      "end",
      "create"
    ],
    [
      0.0067460370000844705,
      "begin",
      "seed"
    ],
    [
      0.13666339500014146,
      "end",
      "seed"
    ],
    [
      0.13667212900008963,
      "begin",
      "steady"
    ],
    [
      0.23716300900014176,
      "end",
      "steady"
    ],
    [
      0.23716784599992025,
      "begin",
      "verify"
    ],
    [
      0.23839485600001353,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "create": 0.00426396599959844,
    "seed": 0.129917358000057,
    "steady": 0.10049088000005213,
    "verify": 0.001227010000093287
  },
  "phase_max": {
    "startup": {
      "VmHWM": 8,
      "VmRSS": 8,
      "RssAnon": 8,
      "RssFile": 0,
      "RssShmem": 0,
      "rchar": 1524,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "seed": {
      "VmHWM": 31312,
      "VmRSS": 31312,
      "RssAnon": 12432,
      "RssFile": 18880,
      "RssShmem": 0,
      "rchar": 10831,
      "wchar": 1189812,
      "read_bytes": 0,
      "write_bytes": 1445888,
      "Pss": 28926,
      "Pss_Anon": 10652,
      "Pss_File": 18274,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 31688,
      "VmRSS": 31688,
      "RssAnon": 12808,
      "RssFile": 18880,
      "RssShmem": 0,
      "rchar": 10831,
      "wchar": 1227506,
      "read_bytes": 0,
      "write_bytes": 1490944,
      "Pss": 31082,
      "Pss_Anon": 12808,
      "Pss_File": 18274,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 31312,
      "VmRSS": 31312,
      "RssAnon": 12432,
      "RssFile": 18880,
      "RssShmem": 0,
      "rchar": 10831,
      "wchar": 1189812,
      "read_bytes": 0,
      "write_bytes": 1445888
    },
    "steady": {
      "VmHWM": 31688,
      "VmRSS": 31688,
      "RssAnon": 12808,
      "RssFile": 18880,
      "RssShmem": 0,
      "rchar": 10831,
      "wchar": 1227506,
      "read_bytes": 0,
      "write_bytes": 1490944,
      "Pss": 31082,
      "Pss_Anon": 12808,
      "Pss_File": 18274,
      "Pss_Shmem": 0
    },
    "verify": {}
  },
  "final_sample": {
    "VmHWM": 31688,
    "VmRSS": 31688,
    "RssAnon": 12808,
    "RssFile": 18880,
    "RssShmem": 0,
    "rchar": 10831,
    "wchar": 1227506,
    "read_bytes": 0,
    "write_bytes": 1490944,
    "Pss": 31082,
    "Pss_Anon": 12808,
    "Pss_File": 18274,
    "Pss_Shmem": 0
  },
  "files": {
    "main.db": {
      "bytes": 1231440,
      "blocks": 1232896
    }
  },
  "last_progress": []
}
```

</details>

<details><summary>scalar-1703-1000000/reopen.json</summary>

```json
{
  "binary": "large-next-scalar",
  "mode": "reopen",
  "n": 1000000,
  "utc": "2026-12-03T18:26:43.956595+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 2105332,
  "rss_accounting": "native_wait4",
  "cpu_user": 37.650981,
  "cpu_sys": 2.915043,
  "wall_s": 51.450245886000175,
  "events": [
    [
      0.0026251180001963803,
      "begin",
      "reopen"
    ],
    [
      47.757769155999995,
      "end",
      "reopen"
    ],
    [
      47.75777291199984,
      "begin",
      "steady"
    ],
    [
      47.85951583099995,
      "end",
      "steady"
    ],
    [
      47.859520028000134,
      "begin",
      "verify"
    ],
    [
      48.75460850099989,
      "end",
      "verify"
    ],
    [
      48.75461264700016,
      "begin",
      "close"
    ],
    [
      51.384695761999865,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "reopen": 47.7551440379998,
    "steady": 0.10174291900011667,
    "verify": 0.8950884729997597,
    "close": 2.6300831149997066
  },
  "phase_max": {
    "startup": {
      "VmHWM": 220,
      "VmRSS": 220,
      "RssAnon": 100,
      "RssFile": 120,
      "RssShmem": 0,
      "rchar": 1524,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "reopen": {
      "VmHWM": 1973332,
      "VmRSS": 1973332,
      "RssAnon": 1956264,
      "RssFile": 17068,
      "RssShmem": 0,
      "rchar": 293658611,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 1972717,
      "Pss_Anon": 1956264,
      "Pss_File": 16453,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 1974408,
      "VmRSS": 1974408,
      "RssAnon": 1956264,
      "RssFile": 18144,
      "RssShmem": 0,
      "rchar": 293658867,
      "wchar": 129,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 1973789,
      "Pss_Anon": 1956264,
      "Pss_File": 17525,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 2105404,
      "VmRSS": 2105404,
      "RssAnon": 2086812,
      "RssFile": 18592,
      "RssShmem": 0,
      "rchar": 293658867,
      "wchar": 239,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 2104785,
      "Pss_Anon": 2086812,
      "Pss_File": 17973,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 2105332,
      "VmRSS": 2081964,
      "RssAnon": 2063372,
      "RssFile": 18720,
      "RssShmem": 0,
      "rchar": 293658867,
      "wchar": 288,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 2081345,
      "Pss_Anon": 2063372,
      "Pss_File": 18101,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 1973332,
      "VmRSS": 1973332,
      "RssAnon": 1956264,
      "RssFile": 17068,
      "RssShmem": 0,
      "rchar": 293658611,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 1972717,
      "Pss_Anon": 1956264,
      "Pss_File": 16453,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 1974408,
      "VmRSS": 1974408,
      "RssAnon": 1956264,
      "RssFile": 18144,
      "RssShmem": 0,
      "rchar": 293658867,
      "wchar": 129,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 1973789,
      "Pss_Anon": 1956264,
      "Pss_File": 17525,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 2105404,
      "VmRSS": 2105404,
      "RssAnon": 2086812,
      "RssFile": 18592,
      "RssShmem": 0,
      "rchar": 293658867,
      "wchar": 239,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 2104785,
      "Pss_Anon": 2086812,
      "Pss_File": 17973,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 2105332,
      "VmRSS": 1975076,
      "RssAnon": 1956356,
      "RssFile": 18720,
      "RssShmem": 0,
      "rchar": 293658867,
      "wchar": 288,
      "read_bytes": 0,
      "write_bytes": 0
    }
  },
  "final_sample": {
    "VmHWM": 2105332,
    "VmRSS": 1975076,
    "RssAnon": 1956356,
    "RssFile": 18720,
    "RssShmem": 0,
    "rchar": 293658867,
    "wchar": 288,
    "read_bytes": 0,
    "write_bytes": 0
  },
  "files": {
    "main.db": {
      "bytes": 293661957,
      "blocks": 293662720
    }
  },
  "last_progress": []
}
```

</details>

<details><summary>scalar-1703-1000000/seed.json</summary>

```json
{
  "binary": "large-next-scalar",
  "mode": "seed",
  "n": 1000000,
  "utc": "2026-12-03T18:25:06.727264+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 2655224,
  "rss_accounting": "native_wait4",
  "cpu_user": 58.077299,
  "cpu_sys": 9.103167,
  "wall_s": 97.22881748600003,
  "events": [
    [
      0.0026913479996437673,
      "begin",
      "create"
    ],
    [
      0.00630922099981035,
      "end",
      "create"
    ],
    [
      0.006312835999779054,
      "begin",
      "seed"
    ],
    [
      93.47300397499976,
      "end",
      "seed"
    ],
    [
      93.47300982399975,
      "begin",
      "steady"
    ],
    [
      93.56048288900001,
      "end",
      "steady"
    ],
    [
      93.5604883269998,
      "begin",
      "verify"
    ],
    [
      94.43981998799973,
      "end",
      "verify"
    ],
    [
      94.43982407399972,
      "begin",
      "close"
    ]
  ],
  "phase_s": {
    "create": 0.0036178730001665826,
    "seed": 93.46669113899998,
    "steady": 0.08747306500026752,
    "verify": 0.8793316609999238
  },
  "phase_max": {
    "startup": {
      "VmHWM": 224,
      "VmRSS": 224,
      "RssAnon": 104,
      "RssFile": 120,
      "RssShmem": 0,
      "rchar": 1524,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "seed": {
      "VmHWM": 2522880,
      "VmRSS": 2522880,
      "RssAnon": 2503880,
      "RssFile": 19000,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 293639010,
      "read_bytes": 0,
      "write_bytes": 357621760,
      "Pss": 2522318,
      "Pss_Anon": 2503932,
      "Pss_File": 18388,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 2522996,
      "VmRSS": 2522996,
      "RssAnon": 2503932,
      "RssFile": 19064,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 293658349,
      "read_bytes": 0,
      "write_bytes": 357646336,
      "Pss": 2522382,
      "Pss_Anon": 2503932,
      "Pss_File": 18450,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 2655340,
      "VmRSS": 2655340,
      "RssAnon": 2636276,
      "RssFile": 19064,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 293658459,
      "read_bytes": 0,
      "write_bytes": 357646336,
      "Pss": 2654726,
      "Pss_Anon": 2636276,
      "Pss_File": 18450,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 2655224,
      "VmRSS": 2631964,
      "RssAnon": 2612836,
      "RssFile": 19128,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 293658508,
      "read_bytes": 0,
      "write_bytes": 357646336,
      "Pss": 2631361,
      "Pss_Anon": 2612836,
      "Pss_File": 18525,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 2522880,
      "VmRSS": 2522880,
      "RssAnon": 2503880,
      "RssFile": 19000,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 293639010,
      "read_bytes": 0,
      "write_bytes": 357621760,
      "Pss": 2522318,
      "Pss_Anon": 2503932,
      "Pss_File": 18386,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 2522996,
      "VmRSS": 2522996,
      "RssAnon": 2503932,
      "RssFile": 19064,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 293658349,
      "read_bytes": 0,
      "write_bytes": 357646336,
      "Pss": 2522382,
      "Pss_Anon": 2503932,
      "Pss_File": 18450,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 2655340,
      "VmRSS": 2655340,
      "RssAnon": 2636276,
      "RssFile": 19064,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 293658459,
      "read_bytes": 0,
      "write_bytes": 357646336,
      "Pss": 2654726,
      "Pss_Anon": 2636276,
      "Pss_File": 18450,
      "Pss_Shmem": 0
    }
  },
  "final_sample": {
    "VmHWM": 2655224,
    "VmRSS": 2631964,
    "RssAnon": 2612836,
    "RssFile": 19128,
    "RssShmem": 0,
    "rchar": 10847,
    "wchar": 293658508,
    "read_bytes": 0,
    "write_bytes": 357646336,
    "Pss": 2631361,
    "Pss_Anon": 2612836,
    "Pss_File": 18525,
    "Pss_Shmem": 0
  },
  "files": {
    "main.db": {
      "bytes": 293661957,
      "blocks": 293662720
    }
  },
  "last_progress": [
    [
      "PROGRESS",
      "7680",
      "982785"
    ]
  ]
}
```

</details>

<details><summary>scalar-1703-131072/reopen.json</summary>

```json
{
  "binary": "large-next-scalar",
  "mode": "reopen",
  "n": 131072,
  "utc": "2026-12-03T18:24:24.073457+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 291044,
  "rss_accounting": "native_wait4",
  "cpu_user": 2.624861,
  "cpu_sys": 0.09672,
  "wall_s": 2.9212040379998143,
  "events": [
    [
      0.0031297649998123234,
      "begin",
      "reopen"
    ],
    [
      2.531642305999867,
      "end",
      "reopen"
    ],
    [
      2.5316480649998994,
      "begin",
      "steady"
    ],
    [
      2.6336733159996584,
      "end",
      "steady"
    ],
    [
      2.6336777319997964,
      "begin",
      "verify"
    ],
    [
      2.6588760179997735,
      "end",
      "verify"
    ],
    [
      2.6588821969999117,
      "begin",
      "close"
    ],
    [
      2.908793293999679,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "reopen": 2.5285125410000546,
    "steady": 0.10202525099975901,
    "verify": 0.025198285999977088,
    "close": 0.24991109699976732
  },
  "phase_max": {
    "startup": {
      "VmHWM": 220,
      "VmRSS": 220,
      "RssAnon": 100,
      "RssFile": 120,
      "RssShmem": 0,
      "rchar": 1524,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "reopen": {
      "VmHWM": 272572,
      "VmRSS": 272572,
      "RssAnon": 255688,
      "RssFile": 16884,
      "RssShmem": 0,
      "rchar": 38512414,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 270186,
      "Pss_Anon": 253904,
      "Pss_File": 16282,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 273924,
      "VmRSS": 273924,
      "RssAnon": 255968,
      "RssFile": 17956,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 124,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 273326,
      "Pss_Anon": 255976,
      "Pss_File": 17350,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 291184,
      "VmRSS": 291184,
      "RssAnon": 272844,
      "RssFile": 18340,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 229,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "close": {
      "VmHWM": 291044,
      "VmRSS": 288108,
      "RssAnon": 269768,
      "RssFile": 18532,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 277,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 273954,
      "Pss_Anon": 256028,
      "Pss_File": 17926,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 272572,
      "VmRSS": 272572,
      "RssAnon": 255688,
      "RssFile": 16884,
      "RssShmem": 0,
      "rchar": 38512414,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 273924,
      "VmRSS": 273924,
      "RssAnon": 255968,
      "RssFile": 17956,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 124,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 273326,
      "Pss_Anon": 255976,
      "Pss_File": 17350,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 291184,
      "VmRSS": 291184,
      "RssAnon": 272844,
      "RssFile": 18340,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 229,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "close": {
      "VmHWM": 291044,
      "VmRSS": 274560,
      "RssAnon": 256028,
      "RssFile": 18532,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 277,
      "read_bytes": 0,
      "write_bytes": 0
    }
  },
  "final_sample": {
    "VmHWM": 291044,
    "VmRSS": 274560,
    "RssAnon": 256028,
    "RssFile": 18532,
    "RssShmem": 0,
    "rchar": 38512670,
    "wchar": 277,
    "read_bytes": 0,
    "write_bytes": 0
  },
  "files": {
    "main.db": {
      "bytes": 38515760,
      "blocks": 38518784
    }
  },
  "last_progress": []
}
```

</details>

<details><summary>scalar-1703-131072/seed.json</summary>

```json
{
  "binary": "large-next-scalar",
  "mode": "seed",
  "n": 131072,
  "utc": "2026-12-03T18:24:17.494637+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 364316,
  "rss_accounting": "native_wait4",
  "cpu_user": 4.517219,
  "cpu_sys": 0.653237,
  "wall_s": 6.578233072999865,
  "events": [
    [
      0.005828663000102097,
      "begin",
      "create"
    ],
    [
      0.009677890000148182,
      "end",
      "create"
    ],
    [
      0.00969877199986513,
      "begin",
      "seed"
    ],
    [
      6.108381927999744,
      "end",
      "seed"
    ],
    [
      6.108389128999988,
      "begin",
      "steady"
    ],
    [
      6.208708947000105,
      "end",
      "steady"
    ],
    [
      6.208712943000137,
      "begin",
      "verify"
    ],
    [
      6.29006493199995,
      "end",
      "verify"
    ],
    [
      6.290068907999739,
      "begin",
      "close"
    ],
    [
      6.562410653999905,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "create": 0.003849227000046085,
    "seed": 6.098683155999879,
    "steady": 0.10031981800011636,
    "verify": 0.08135198899981333,
    "close": 0.2723417460001656
  },
  "phase_max": {
    "startup": {
      "VmHWM": 16,
      "VmRSS": 16,
      "RssAnon": 16,
      "RssFile": 0,
      "RssShmem": 0,
      "rchar": 1524,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "seed": {
      "VmHWM": 346732,
      "VmRSS": 346732,
      "RssAnon": 327632,
      "RssFile": 19100,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38436473,
      "read_bytes": 0,
      "write_bytes": 46804992,
      "Pss": 344390,
      "Pss_Anon": 325896,
      "Pss_File": 18494,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 347560,
      "VmRSS": 347560,
      "RssAnon": 328396,
      "RssFile": 19164,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511874,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 346954,
      "Pss_Anon": 328396,
      "Pss_File": 18558,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 364436,
      "VmRSS": 364436,
      "RssAnon": 345272,
      "RssFile": 19164,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511979,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 359250,
      "Pss_Anon": 340692,
      "Pss_File": 18558,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 364316,
      "VmRSS": 361488,
      "RssAnon": 342196,
      "RssFile": 19292,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38512027,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 360882,
      "Pss_Anon": 342196,
      "Pss_File": 18686,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 346732,
      "VmRSS": 346732,
      "RssAnon": 327632,
      "RssFile": 19100,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38436473,
      "read_bytes": 0,
      "write_bytes": 46804992
    },
    "steady": {
      "VmHWM": 347560,
      "VmRSS": 347560,
      "RssAnon": 328396,
      "RssFile": 19164,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511874,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 346954,
      "Pss_Anon": 328396,
      "Pss_File": 18558,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 364436,
      "VmRSS": 364436,
      "RssAnon": 345272,
      "RssFile": 19164,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511979,
      "read_bytes": 0,
      "write_bytes": 46903296
    },
    "close": {
      "VmHWM": 364316,
      "VmRSS": 361488,
      "RssAnon": 342196,
      "RssFile": 19292,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38512027,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 360882,
      "Pss_Anon": 342196,
      "Pss_File": 18686,
      "Pss_Shmem": 0
    }
  },
  "final_sample": {
    "VmHWM": 364316,
    "VmRSS": 361488,
    "RssAnon": 342196,
    "RssFile": 19292,
    "RssShmem": 0,
    "rchar": 10847,
    "wchar": 38512027,
    "read_bytes": 0,
    "write_bytes": 46903296,
    "Pss": 360882,
    "Pss_Anon": 342196,
    "Pss_File": 18686,
    "Pss_Shmem": 0
  },
  "files": {
    "main.db": {
      "bytes": 38515760,
      "blocks": 38518784
    }
  },
  "last_progress": [
    [
      "PROGRESS",
      "1024",
      "130817"
    ]
  ]
}
```

</details>

<details><summary>scalar-1703-32768/reopen.json</summary>

```json
{
  "binary": "large-next-scalar",
  "mode": "reopen",
  "n": 32768,
  "utc": "2026-12-03T18:24:02.975318+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 87068,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.455895,
  "cpu_sys": 0.040037,
  "wall_s": 0.6201060030002736,
  "events": [
    [
      0.0024054360001173336,
      "begin",
      "reopen"
    ],
    [
      0.45988012599991634,
      "end",
      "reopen"
    ],
    [
      0.45988432300009663,
      "begin",
      "steady"
    ],
    [
      0.5607764659998793,
      "end",
      "steady"
    ],
    [
      0.560779611000271,
      "begin",
      "verify"
    ],
    [
      0.5685147200001666,
      "end",
      "verify"
    ],
    [
      0.5685187459998815,
      "begin",
      "close"
    ],
    [
      0.6161547930000779,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "reopen": 0.457474689999799,
    "steady": 0.10089214299978266,
    "verify": 0.007735108999895601,
    "close": 0.04763604700019641
  },
  "phase_max": {
    "startup": {
      "VmHWM": 220,
      "VmRSS": 220,
      "RssAnon": 100,
      "RssFile": 120,
      "RssShmem": 0,
      "rchar": 1524,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "reopen": {
      "VmHWM": 81384,
      "VmRSS": 81384,
      "RssAnon": 64400,
      "RssFile": 16984,
      "RssShmem": 0,
      "rchar": 9647134,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 79930,
      "Pss_Anon": 63548,
      "Pss_File": 16382,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 82704,
      "VmRSS": 82704,
      "RssAnon": 64564,
      "RssFile": 18140,
      "RssShmem": 0,
      "rchar": 9647390,
      "wchar": 121,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 82098,
      "Pss_Anon": 64564,
      "Pss_File": 17534,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 87068,
      "VmRSS": 86540,
      "RssAnon": 67824,
      "RssFile": 18780,
      "RssShmem": 0,
      "rchar": 9647390,
      "wchar": 270,
      "read_bytes": 0,
      "write_bytes": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 81384,
      "VmRSS": 81384,
      "RssAnon": 64400,
      "RssFile": 16984,
      "RssShmem": 0,
      "rchar": 9647134,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 82704,
      "VmRSS": 82704,
      "RssAnon": 64564,
      "RssFile": 18140,
      "RssShmem": 0,
      "rchar": 9647390,
      "wchar": 121,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 82098,
      "Pss_Anon": 64564,
      "Pss_File": 17534,
      "Pss_Shmem": 0
    },
    "verify": {},
    "close": {
      "VmHWM": 87068,
      "VmRSS": 83416,
      "RssAnon": 64636,
      "RssFile": 18780,
      "RssShmem": 0,
      "rchar": 9647390,
      "wchar": 270,
      "read_bytes": 0,
      "write_bytes": 0
    }
  },
  "final_sample": {
    "VmHWM": 87068,
    "VmRSS": 83416,
    "RssAnon": 64636,
    "RssFile": 18780,
    "RssShmem": 0,
    "rchar": 9647390,
    "wchar": 270,
    "read_bytes": 0,
    "write_bytes": 0
  },
  "files": {
    "main.db": {
      "bytes": 9650480,
      "blocks": 9654272
    }
  },
  "last_progress": []
}
```

</details>

<details><summary>scalar-1703-32768/seed.json</summary>

```json
{
  "binary": "large-next-scalar",
  "mode": "seed",
  "n": 32768,
  "utc": "2026-12-03T18:24:01.241625+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 105572,
  "rss_accounting": "native_wait4",
  "cpu_user": 1.036219,
  "cpu_sys": 0.242613,
  "wall_s": 1.7328684569997677,
  "events": [
    [
      0.002363271999911376,
      "begin",
      "create"
    ],
    [
      0.0071284159998867835,
      "end",
      "create"
    ],
    [
      0.007132251999792061,
      "begin",
      "seed"
    ],
    [
      1.5609855949996927,
      "end",
      "seed"
    ],
    [
      1.5609917839997252,
      "begin",
      "steady"
    ],
    [
      1.6612768949999008,
      "end",
      "steady"
    ],
    [
      1.6612815220000812,
      "begin",
      "verify"
    ],
    [
      1.6743156570000792,
      "end",
      "verify"
    ],
    [
      1.6743185420000373,
      "begin",
      "close"
    ],
    [
      1.7286724579998918,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "create": 0.0047651439999754075,
    "seed": 1.5538533429999006,
    "steady": 0.10028511100017568,
    "verify": 0.01303413499999806,
    "close": 0.05435391599985451
  },
  "phase_max": {
    "startup": {
      "VmHWM": 232,
      "VmRSS": 232,
      "RssAnon": 112,
      "RssFile": 120,
      "RssShmem": 0,
      "rchar": 1524,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "seed": {
      "VmHWM": 101372,
      "VmRSS": 101372,
      "RssAnon": 82328,
      "RssFile": 19044,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 9608759,
      "read_bytes": 0,
      "write_bytes": 11694080,
      "Pss": 100218,
      "Pss_Anon": 81780,
      "Pss_File": 18438,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 101784,
      "VmRSS": 101784,
      "RssAnon": 82740,
      "RssFile": 19044,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 9646550,
      "read_bytes": 0,
      "write_bytes": 11747328,
      "Pss": 101178,
      "Pss_Anon": 82740,
      "Pss_File": 18438,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 105536,
      "VmRSS": 105536,
      "RssAnon": 86492,
      "RssFile": 19044,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 9646652,
      "read_bytes": 0,
      "write_bytes": 11747328
    },
    "close": {
      "VmHWM": 105572,
      "VmRSS": 104888,
      "RssAnon": 85780,
      "RssFile": 19108,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 9646699,
      "read_bytes": 0,
      "write_bytes": 11747328,
      "Pss": 104282,
      "Pss_Anon": 85780,
      "Pss_File": 18502,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 101372,
      "VmRSS": 101372,
      "RssAnon": 82328,
      "RssFile": 19044,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 9608759,
      "read_bytes": 0,
      "write_bytes": 11694080
    },
    "steady": {
      "VmHWM": 101784,
      "VmRSS": 101784,
      "RssAnon": 82740,
      "RssFile": 19044,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 9646550,
      "read_bytes": 0,
      "write_bytes": 11747328,
      "Pss": 101178,
      "Pss_Anon": 82740,
      "Pss_File": 18438,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 105536,
      "VmRSS": 105536,
      "RssAnon": 86492,
      "RssFile": 19044,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 9646652,
      "read_bytes": 0,
      "write_bytes": 11747328
    },
    "close": {
      "VmHWM": 105572,
      "VmRSS": 104888,
      "RssAnon": 85780,
      "RssFile": 19108,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 9646699,
      "read_bytes": 0,
      "write_bytes": 11747328
    }
  },
  "final_sample": {
    "VmHWM": 105572,
    "VmRSS": 104888,
    "RssAnon": 85780,
    "RssFile": 19108,
    "RssShmem": 0,
    "rchar": 10847,
    "wchar": 9646699,
    "read_bytes": 0,
    "write_bytes": 11747328
  },
  "files": {
    "main.db": {
      "bytes": 9650480,
      "blocks": 9654272
    }
  },
  "last_progress": []
}
```

</details>

<details><summary>scalar-1703-4096/reopen.json</summary>

```json
{
  "binary": "large-next-scalar",
  "mode": "reopen",
  "n": 4096,
  "utc": "2026-12-03T18:24:00.191469+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 27980,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.0333,
  "cpu_sys": 0.003923,
  "wall_s": 0.1387282599998798,
  "events": [
    [
      0.002035359999808861,
      "begin",
      "reopen"
    ],
    [
      0.03300214499995491,
      "end",
      "reopen"
    ],
    [
      0.03300578999960635,
      "begin",
      "steady"
    ],
    [
      0.13336515699984375,
      "end",
      "steady"
    ],
    [
      0.13337044499985495,
      "begin",
      "verify"
    ],
    [
      0.13445236199959254,
      "end",
      "verify"
    ],
    [
      0.13445469499993123,
      "begin",
      "close"
    ],
    [
      0.1374548759999925,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "reopen": 0.030966785000146047,
    "steady": 0.1003593670002374,
    "verify": 0.0010819169997375866,
    "close": 0.003000181000061275
  },
  "phase_max": {
    "startup": {
      "VmHWM": 8,
      "VmRSS": 8,
      "RssAnon": 8,
      "RssFile": 0,
      "RssShmem": 0,
      "rchar": 1524,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "reopen": {
      "VmHWM": 26192,
      "VmRSS": 26192,
      "RssAnon": 8812,
      "RssFile": 17380,
      "RssShmem": 0,
      "rchar": 1228094,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 27192,
      "VmRSS": 27192,
      "RssAnon": 8812,
      "RssFile": 18380,
      "RssShmem": 0,
      "rchar": 1228350,
      "wchar": 118,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 26586,
      "Pss_Anon": 8812,
      "Pss_File": 17774,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 26192,
      "VmRSS": 26192,
      "RssAnon": 8812,
      "RssFile": 17380,
      "RssShmem": 0,
      "rchar": 1228094,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 27192,
      "VmRSS": 27192,
      "RssAnon": 8812,
      "RssFile": 18380,
      "RssShmem": 0,
      "rchar": 1228350,
      "wchar": 118,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 26586,
      "Pss_Anon": 8812,
      "Pss_File": 17774,
      "Pss_Shmem": 0
    },
    "verify": {},
    "close": {}
  },
  "final_sample": {
    "VmHWM": 27192,
    "VmRSS": 27192,
    "RssAnon": 8812,
    "RssFile": 18380,
    "RssShmem": 0,
    "rchar": 1228350,
    "wchar": 118,
    "read_bytes": 0,
    "write_bytes": 0,
    "Pss": 26586,
    "Pss_Anon": 8812,
    "Pss_File": 17774,
    "Pss_Shmem": 0
  },
  "files": {
    "main.db": {
      "bytes": 1231440,
      "blocks": 1232896
    }
  },
  "last_progress": []
}
```

</details>

<details><summary>scalar-1703-4096/seed.json</summary>

```json
{
  "binary": "large-next-scalar",
  "mode": "seed",
  "n": 4096,
  "utc": "2026-12-03T18:23:59.915944+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 30496,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.084392,
  "cpu_sys": 0.02377,
  "wall_s": 0.27502746799973465,
  "events": [
    [
      0.0025645959999565093,
      "begin",
      "create"
    ],
    [
      0.008610815999873012,
      "end",
      "create"
    ],
    [
      0.008615191999979288,
      "begin",
      "seed"
    ],
    [
      0.16087713799970516,
      "end",
      "seed"
    ],
    [
      0.16088357799981168,
      "begin",
      "steady"
    ],
    [
      0.26634184499971525,
      "end",
      "steady"
    ],
    [
      0.2677334619997964,
      "begin",
      "verify"
    ],
    [
      0.2694169129999864,
      "end",
      "verify"
    ],
    [
      0.26942134000000806,
      "begin",
      "close"
    ],
    [
      0.2732193100000586,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "create": 0.006046219999916502,
    "seed": 0.15226194599972587,
    "steady": 0.10545826699990357,
    "verify": 0.0016834510001899616,
    "close": 0.0037979700000505545
  },
  "phase_max": {
    "startup": {
      "VmHWM": 208,
      "VmRSS": 208,
      "RssAnon": 100,
      "RssFile": 108,
      "RssShmem": 0,
      "rchar": 1524,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "seed": {
      "VmHWM": 30224,
      "VmRSS": 30224,
      "RssAnon": 11120,
      "RssFile": 19104,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 1227304,
      "read_bytes": 0,
      "write_bytes": 1486848,
      "Pss": 26842,
      "Pss_Anon": 8344,
      "Pss_File": 18498,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 30432,
      "VmRSS": 30432,
      "RssAnon": 11328,
      "RssFile": 19104,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 1227506,
      "read_bytes": 0,
      "write_bytes": 1490944,
      "Pss": 29826,
      "Pss_Anon": 11328,
      "Pss_File": 18498,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 30224,
      "VmRSS": 30224,
      "RssAnon": 11120,
      "RssFile": 19104,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 1227304,
      "read_bytes": 0,
      "write_bytes": 1486848
    },
    "steady": {
      "VmHWM": 30432,
      "VmRSS": 30432,
      "RssAnon": 11328,
      "RssFile": 19104,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 1227506,
      "read_bytes": 0,
      "write_bytes": 1490944,
      "Pss": 29823,
      "Pss_Anon": 11328,
      "Pss_File": 18495,
      "Pss_Shmem": 0
    },
    "verify": {},
    "close": {}
  },
  "final_sample": {
    "VmHWM": 30432,
    "VmRSS": 30432,
    "RssAnon": 11328,
    "RssFile": 19104,
    "RssShmem": 0,
    "rchar": 10847,
    "wchar": 1227506,
    "read_bytes": 0,
    "write_bytes": 1490944,
    "Pss": 29823,
    "Pss_Anon": 11328,
    "Pss_File": 18495,
    "Pss_Shmem": 0
  },
  "files": {
    "main.db": {
      "bytes": 1231440,
      "blocks": 1232896
    }
  },
  "last_progress": []
}
```

</details>

<details><summary>scalar-sqlite-1000000/reopen.json</summary>

```json
{
  "binary": "large-sqlite",
  "mode": "reopen",
  "n": 1000000,
  "utc": "2026-12-03T18:25:06.445361+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 4736,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.049109,
  "cpu_sys": 0.096967,
  "wall_s": 0.24755605199970887,
  "events": [
    [
      0.0020775859998138912,
      "begin",
      "reopen"
    ],
    [
      0.13791383099987797,
      "end",
      "reopen"
    ],
    [
      0.13791793800010055,
      "begin",
      "steady"
    ],
    [
      0.23811919599984321,
      "end",
      "steady"
    ],
    [
      0.2381232419998014,
      "begin",
      "verify"
    ],
    [
      0.2467109710000841,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "reopen": 0.13583624500006408,
    "steady": 0.10020125799974267,
    "verify": 0.008587729000282707
  },
  "phase_max": {
    "startup": {
      "VmHWM": 232,
      "VmRSS": 232,
      "RssAnon": 112,
      "RssFile": 120,
      "RssShmem": 0,
      "rchar": 1636,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "reopen": {
      "VmHWM": 2440,
      "VmRSS": 2440,
      "RssAnon": 268,
      "RssFile": 2172,
      "RssShmem": 0,
      "rchar": 472376304,
      "wchar": 243,
      "read_bytes": 0,
      "write_bytes": 913408,
      "Pss": 1553,
      "Pss_Anon": 268,
      "Pss_File": 1285,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 2872,
      "VmRSS": 2872,
      "RssAnon": 356,
      "RssFile": 2516,
      "RssShmem": 0,
      "rchar": 476833904,
      "wchar": 287,
      "read_bytes": 0,
      "write_bytes": 946176,
      "Pss": 2202,
      "Pss_Anon": 356,
      "Pss_File": 1846,
      "Pss_Shmem": 0
    },
    "between": {
      "VmHWM": 4736,
      "VmRSS": 4156,
      "RssAnon": 2312,
      "RssFile": 1844,
      "RssShmem": 0,
      "rchar": 486824048,
      "wchar": 502,
      "read_bytes": 0,
      "write_bytes": 946176
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 2440,
      "VmRSS": 2440,
      "RssAnon": 268,
      "RssFile": 2172,
      "RssShmem": 0,
      "rchar": 472376304,
      "wchar": 243,
      "read_bytes": 0,
      "write_bytes": 913408
    },
    "steady": {
      "VmHWM": 2872,
      "VmRSS": 2872,
      "RssAnon": 356,
      "RssFile": 2516,
      "RssShmem": 0,
      "rchar": 476833904,
      "wchar": 287,
      "read_bytes": 0,
      "write_bytes": 946176,
      "Pss": 2202,
      "Pss_Anon": 356,
      "Pss_File": 1846,
      "Pss_Shmem": 0
    },
    "verify": {}
  },
  "final_sample": {
    "VmHWM": 4736,
    "VmRSS": 4156,
    "RssAnon": 2312,
    "RssFile": 1844,
    "RssShmem": 0,
    "rchar": 486824048,
    "wchar": 502,
    "read_bytes": 0,
    "write_bytes": 946176
  },
  "files": {
    "main.db-wal": {
      "bytes": 476787032,
      "blocks": 476794880
    },
    "main.db-shm": {
      "bytes": 950272,
      "blocks": 950272
    },
    "main.db": {
      "bytes": 4096,
      "blocks": 4096
    }
  },
  "last_progress": []
}
```

</details>

<details><summary>scalar-sqlite-1000000/seed.json</summary>

```json
{
  "binary": "large-sqlite",
  "mode": "seed",
  "n": 1000000,
  "utc": "2026-12-03T18:24:53.289750+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 5248,
  "rss_accounting": "native_wait4",
  "cpu_user": 6.141371,
  "cpu_sys": 1.35089,
  "wall_s": 13.155087497000295,
  "events": [
    [
      0.0028375910001159355,
      "begin",
      "create"
    ],
    [
      0.009606197000266548,
      "end",
      "create"
    ],
    [
      0.009627449000163324,
      "begin",
      "seed"
    ],
    [
      13.04417557700026,
      "end",
      "seed"
    ],
    [
      13.04418032400008,
      "begin",
      "steady"
    ],
    [
      13.144402193000133,
      "end",
      "steady"
    ],
    [
      13.144405618000292,
      "begin",
      "verify"
    ],
    [
      13.154138310000235,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "create": 0.006768606000150612,
    "seed": 13.034548128000097,
    "steady": 0.10022186900005181,
    "verify": 0.0097326919999432
  },
  "phase_max": {
    "startup": {
      "VmHWM": 220,
      "VmRSS": 220,
      "RssAnon": 100,
      "RssFile": 120,
      "RssShmem": 0,
      "rchar": 1636,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "seed": {
      "VmHWM": 5304,
      "VmRSS": 5304,
      "RssAnon": 2708,
      "RssFile": 2596,
      "RssShmem": 0,
      "rchar": 145136,
      "wchar": 644652517,
      "read_bytes": 0,
      "write_bytes": 509370368,
      "Pss": 4630,
      "Pss_Anon": 2708,
      "Pss_File": 1922,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 5304,
      "VmRSS": 5304,
      "RssAnon": 2708,
      "RssFile": 2596,
      "RssShmem": 0,
      "rchar": 165616,
      "wchar": 644986598,
      "read_bytes": 0,
      "write_bytes": 509730816,
      "Pss": 4630,
      "Pss_Anon": 2708,
      "Pss_File": 1922,
      "Pss_Shmem": 0
    },
    "between": {
      "VmHWM": 5248,
      "VmRSS": 4472,
      "RssAnon": 2708,
      "RssFile": 1764,
      "RssShmem": 0,
      "rchar": 10155760,
      "wchar": 644986813,
      "read_bytes": 0,
      "write_bytes": 509730816
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 5304,
      "VmRSS": 5304,
      "RssAnon": 2708,
      "RssFile": 2596,
      "RssShmem": 0,
      "rchar": 145136,
      "wchar": 644652517,
      "read_bytes": 0,
      "write_bytes": 509370368
    },
    "steady": {
      "VmHWM": 5304,
      "VmRSS": 5304,
      "RssAnon": 2708,
      "RssFile": 2596,
      "RssShmem": 0,
      "rchar": 165616,
      "wchar": 644986598,
      "read_bytes": 0,
      "write_bytes": 509730816,
      "Pss": 4630,
      "Pss_Anon": 2708,
      "Pss_File": 1922,
      "Pss_Shmem": 0
    },
    "verify": {}
  },
  "final_sample": {
    "VmHWM": 5248,
    "VmRSS": 4472,
    "RssAnon": 2708,
    "RssFile": 1764,
    "RssShmem": 0,
    "rchar": 10155760,
    "wchar": 644986813,
    "read_bytes": 0,
    "write_bytes": 509730816
  },
  "files": {
    "main.db-wal": {
      "bytes": 476787032,
      "blocks": 476794880
    },
    "main.db-shm": {
      "bytes": 950272,
      "blocks": 950272
    },
    "main.db": {
      "bytes": 4096,
      "blocks": 4096
    }
  },
  "last_progress": [
    [
      "PROGRESS",
      "7680",
      "982785"
    ]
  ]
}
```

</details>

<details><summary>scalar-sqlite-131072/reopen.json</summary>

```json
{
  "binary": "large-sqlite",
  "mode": "reopen",
  "n": 131072,
  "utc": "2026-12-03T18:24:28.701770+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 3200,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.010961,
  "cpu_sys": 0.010845,
  "wall_s": 0.12416363700003785,
  "events": [
    [
      0.003199149000010948,
      "begin",
      "reopen"
    ],
    [
      0.021712888999900315,
      "end",
      "reopen"
    ],
    [
      0.02171923900004913,
      "begin",
      "steady"
    ],
    [
      0.12188308800023151,
      "end",
      "steady"
    ],
    [
      0.12188720399990416,
      "begin",
      "verify"
    ],
    [
      0.12340834099995845,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "reopen": 0.018513739999889367,
    "steady": 0.10016384900018238,
    "verify": 0.0015211370000542956
  },
  "phase_max": {
    "startup": {
      "VmHWM": 8,
      "VmRSS": 8,
      "RssAnon": 8,
      "RssFile": 0,
      "RssShmem": 0,
      "rchar": 1636,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "reopen": {
      "VmHWM": 1644,
      "VmRSS": 1644,
      "RssAnon": 272,
      "RssFile": 1372,
      "RssShmem": 0,
      "rchar": 34136024,
      "wchar": 43,
      "read_bytes": 0,
      "write_bytes": 94208
    },
    "steady": {
      "VmHWM": 2040,
      "VmRSS": 2040,
      "RssAnon": 324,
      "RssFile": 1716,
      "RssShmem": 0,
      "rchar": 61364960,
      "wchar": 87,
      "read_bytes": 0,
      "write_bytes": 126976,
      "Pss": 1379,
      "Pss_Anon": 324,
      "Pss_File": 1055,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 1644,
      "VmRSS": 1644,
      "RssAnon": 272,
      "RssFile": 1372,
      "RssShmem": 0,
      "rchar": 34136024,
      "wchar": 43,
      "read_bytes": 0,
      "write_bytes": 94208
    },
    "steady": {
      "VmHWM": 2040,
      "VmRSS": 2040,
      "RssAnon": 324,
      "RssFile": 1716,
      "RssShmem": 0,
      "rchar": 61364960,
      "wchar": 87,
      "read_bytes": 0,
      "write_bytes": 126976,
      "Pss": 1379,
      "Pss_Anon": 324,
      "Pss_File": 1055,
      "Pss_Shmem": 0
    },
    "verify": {}
  },
  "final_sample": {
    "VmHWM": 2040,
    "VmRSS": 2040,
    "RssAnon": 324,
    "RssFile": 1716,
    "RssShmem": 0,
    "rchar": 61364960,
    "wchar": 87,
    "read_bytes": 0,
    "write_bytes": 126976,
    "Pss": 1379,
    "Pss_Anon": 324,
    "Pss_File": 1055,
    "Pss_Shmem": 0
  },
  "files": {
    "main.db-wal": {
      "bytes": 61334472,
      "blocks": 61341696
    },
    "main.db-shm": {
      "bytes": 131072,
      "blocks": 131072
    },
    "main.db": {
      "bytes": 4096,
      "blocks": 4096
    }
  },
  "last_progress": []
}
```

</details>

<details><summary>scalar-sqlite-131072/seed.json</summary>

```json
{
  "binary": "large-sqlite",
  "mode": "seed",
  "n": 131072,
  "utc": "2026-12-03T18:24:27.002352+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 4480,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.796077,
  "cpu_sys": 0.139005,
  "wall_s": 1.6982174069999019,
  "events": [
    [
      0.003827554999588756,
      "begin",
      "create"
    ],
    [
      0.014479524999842397,
      "end",
      "create"
    ],
    [
      0.014567997999620275,
      "begin",
      "seed"
    ],
    [
      1.5952020400000038,
      "end",
      "seed"
    ],
    [
      1.5952062259998456,
      "begin",
      "steady"
    ],
    [
      1.6954647989996374,
      "end",
      "steady"
    ],
    [
      1.6954688349997014,
      "begin",
      "verify"
    ],
    [
      1.6965442819996497,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "create": 0.010651970000253641,
    "seed": 1.5806340420003835,
    "steady": 0.1002585729997918,
    "verify": 0.0010754469999483263
  },
  "phase_max": {
    "startup": {
      "VmHWM": 560,
      "VmRSS": 560,
      "RssAnon": 104,
      "RssFile": 456,
      "RssShmem": 0,
      "rchar": 5812,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "seed": {
      "VmHWM": 4484,
      "VmRSS": 4484,
      "RssAnon": 2688,
      "RssFile": 1796,
      "RssShmem": 0,
      "rchar": 9968,
      "wchar": 62294477,
      "read_bytes": 0,
      "write_bytes": 65695744,
      "Pss": 3820,
      "Pss_Anon": 2688,
      "Pss_File": 1132,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 4484,
      "VmRSS": 4484,
      "RssAnon": 2688,
      "RssFile": 1796,
      "RssShmem": 0,
      "rchar": 22256,
      "wchar": 62294565,
      "read_bytes": 0,
      "write_bytes": 65695744,
      "Pss": 3820,
      "Pss_Anon": 2688,
      "Pss_File": 1132,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 4484,
      "VmRSS": 4484,
      "RssAnon": 2688,
      "RssFile": 1796,
      "RssShmem": 0,
      "rchar": 9968,
      "wchar": 62294477,
      "read_bytes": 0,
      "write_bytes": 65695744
    },
    "steady": {
      "VmHWM": 4484,
      "VmRSS": 4484,
      "RssAnon": 2688,
      "RssFile": 1796,
      "RssShmem": 0,
      "rchar": 22256,
      "wchar": 62294565,
      "read_bytes": 0,
      "write_bytes": 65695744,
      "Pss": 3820,
      "Pss_Anon": 2688,
      "Pss_File": 1132,
      "Pss_Shmem": 0
    },
    "verify": {}
  },
  "final_sample": {
    "VmHWM": 4484,
    "VmRSS": 4484,
    "RssAnon": 2688,
    "RssFile": 1796,
    "RssShmem": 0,
    "rchar": 22256,
    "wchar": 62294565,
    "read_bytes": 0,
    "write_bytes": 65695744,
    "Pss": 3820,
    "Pss_Anon": 2688,
    "Pss_File": 1132,
    "Pss_Shmem": 0
  },
  "files": {
    "main.db-wal": {
      "bytes": 61334472,
      "blocks": 61341696
    },
    "main.db-shm": {
      "bytes": 131072,
      "blocks": 131072
    },
    "main.db": {
      "bytes": 4096,
      "blocks": 4096
    }
  },
  "last_progress": [
    [
      "PROGRESS",
      "1024",
      "130817"
    ]
  ]
}
```

</details>

<details><summary>scalar-sqlite-32768/reopen.json</summary>

```json
{
  "binary": "large-sqlite",
  "mode": "reopen",
  "n": 32768,
  "utc": "2026-12-03T18:24:01.131105+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 2048,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.0,
  "cpu_sys": 0.007117,
  "wall_s": 0.10857271499980925,
  "events": [
    [
      0.0022084150000409863,
      "begin",
      "reopen"
    ],
    [
      0.007396754999717814,
      "end",
      "reopen"
    ],
    [
      0.007400119999601884,
      "begin",
      "steady"
    ],
    [
      0.1075837280000087,
      "end",
      "steady"
    ],
    [
      0.10758808399987174,
      "begin",
      "verify"
    ],
    [
      0.10803744999975606,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "reopen": 0.005188339999676828,
    "steady": 0.10018360800040682,
    "verify": 0.00044936599988432135
  },
  "phase_max": {
    "startup": {
      "VmHWM": 228,
      "VmRSS": 228,
      "RssAnon": 108,
      "RssFile": 120,
      "RssShmem": 0,
      "rchar": 1636,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 1940,
      "VmRSS": 1940,
      "RssAnon": 320,
      "RssFile": 1620,
      "RssShmem": 0,
      "rchar": 14792480,
      "wchar": 63,
      "read_bytes": 0,
      "write_bytes": 28672,
      "Pss": 1279,
      "Pss_Anon": 320,
      "Pss_File": 959,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {},
    "steady": {
      "VmHWM": 1940,
      "VmRSS": 1940,
      "RssAnon": 320,
      "RssFile": 1620,
      "RssShmem": 0,
      "rchar": 14792480,
      "wchar": 63,
      "read_bytes": 0,
      "write_bytes": 28672,
      "Pss": 1279,
      "Pss_Anon": 320,
      "Pss_File": 959,
      "Pss_Shmem": 0
    },
    "verify": {}
  },
  "final_sample": {
    "VmHWM": 1940,
    "VmRSS": 1940,
    "RssAnon": 320,
    "RssFile": 1620,
    "RssShmem": 0,
    "rchar": 14792480,
    "wchar": 63,
    "read_bytes": 0,
    "write_bytes": 28672,
    "Pss": 1279,
    "Pss_Anon": 320,
    "Pss_File": 959,
    "Pss_Shmem": 0
  },
  "files": {
    "main.db-wal": {
      "bytes": 14761992,
      "blocks": 14766080
    },
    "main.db-shm": {
      "bytes": 32768,
      "blocks": 32768
    },
    "main.db": {
      "bytes": 4096,
      "blocks": 4096
    }
  },
  "last_progress": []
}
```

</details>

<details><summary>scalar-sqlite-32768/seed.json</summary>

```json
{
  "binary": "large-sqlite",
  "mode": "seed",
  "n": 32768,
  "utc": "2026-12-03T18:24:00.601235+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 4096,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.213791,
  "cpu_sys": 0.034454,
  "wall_s": 0.529443865000303,
  "events": [
    [
      0.002257374000237178,
      "begin",
      "create"
    ],
    [
      0.009809378000227298,
      "end",
      "create"
    ],
    [
      0.00981304300012198,
      "begin",
      "seed"
    ],
    [
      0.42804143600005773,
      "end",
      "seed"
    ],
    [
      0.42804721400034396,
      "begin",
      "steady"
    ],
    [
      0.5282234100000096,
      "end",
      "steady"
    ],
    [
      0.5282275560002745,
      "begin",
      "verify"
    ],
    [
      0.5284116729999369,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "create": 0.00755200399999012,
    "seed": 0.41822839299993575,
    "steady": 0.10017619599966565,
    "verify": 0.00018411699966236483
  },
  "phase_max": {
    "startup": {
      "VmHWM": 220,
      "VmRSS": 220,
      "RssAnon": 104,
      "RssFile": 116,
      "RssShmem": 0,
      "rchar": 1636,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "seed": {
      "VmHWM": 4192,
      "VmRSS": 4192,
      "RssAnon": 2500,
      "RssFile": 1692,
      "RssShmem": 0,
      "rchar": 9968,
      "wchar": 14676057,
      "read_bytes": 0,
      "write_bytes": 15790080,
      "Pss": 3459,
      "Pss_Anon": 2424,
      "Pss_File": 1035,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 4200,
      "VmRSS": 4200,
      "RssAnon": 2500,
      "RssFile": 1700,
      "RssShmem": 0,
      "rchar": 9968,
      "wchar": 14766720,
      "read_bytes": 0,
      "write_bytes": 15888384,
      "Pss": 3536,
      "Pss_Anon": 2500,
      "Pss_File": 1036,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 4192,
      "VmRSS": 4192,
      "RssAnon": 2500,
      "RssFile": 1692,
      "RssShmem": 0,
      "rchar": 9968,
      "wchar": 14676057,
      "read_bytes": 0,
      "write_bytes": 15790080
    },
    "steady": {
      "VmHWM": 4200,
      "VmRSS": 4200,
      "RssAnon": 2500,
      "RssFile": 1700,
      "RssShmem": 0,
      "rchar": 9968,
      "wchar": 14766720,
      "read_bytes": 0,
      "write_bytes": 15888384,
      "Pss": 3536,
      "Pss_Anon": 2500,
      "Pss_File": 1036,
      "Pss_Shmem": 0
    },
    "verify": {}
  },
  "final_sample": {
    "VmHWM": 4200,
    "VmRSS": 4200,
    "RssAnon": 2500,
    "RssFile": 1700,
    "RssShmem": 0,
    "rchar": 9968,
    "wchar": 14766720,
    "read_bytes": 0,
    "write_bytes": 15888384,
    "Pss": 3536,
    "Pss_Anon": 2500,
    "Pss_File": 1036,
    "Pss_Shmem": 0
  },
  "files": {
    "main.db-wal": {
      "bytes": 14761992,
      "blocks": 14766080
    },
    "main.db-shm": {
      "bytes": 32768,
      "blocks": 32768
    },
    "main.db": {
      "bytes": 4096,
      "blocks": 4096
    }
  },
  "last_progress": []
}
```

</details>

<details><summary>scalar-sqlite-4096/reopen.json</summary>

```json
{
  "binary": "large-sqlite",
  "mode": "reopen",
  "n": 4096,
  "utc": "2026-12-03T18:24:00.495699+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 1792,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.003141,
  "cpu_sys": 0.0,
  "wall_s": 0.10469493999971746,
  "events": [
    [
      0.002219586999672174,
      "begin",
      "reopen"
    ],
    [
      0.003328152999984013,
      "end",
      "reopen"
    ],
    [
      0.003330506999645877,
      "begin",
      "steady"
    ],
    [
      0.10352449999982127,
      "end",
      "steady"
    ],
    [
      0.10352866599987465,
      "begin",
      "verify"
    ],
    [
      0.10365117999981521,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "reopen": 0.0011085660003118392,
    "steady": 0.1001939930001754,
    "verify": 0.00012251399994056555
  },
  "phase_max": {
    "startup": {
      "VmHWM": 220,
      "VmRSS": 220,
      "RssAnon": 100,
      "RssFile": 120,
      "RssShmem": 0,
      "rchar": 1636,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 1940,
      "VmRSS": 1940,
      "RssAnon": 320,
      "RssFile": 1620,
      "RssShmem": 0,
      "rchar": 1748560,
      "wchar": 63,
      "read_bytes": 0,
      "write_bytes": 28672,
      "Pss": 1279,
      "Pss_Anon": 320,
      "Pss_File": 959,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {},
    "steady": {
      "VmHWM": 1940,
      "VmRSS": 1940,
      "RssAnon": 320,
      "RssFile": 1620,
      "RssShmem": 0,
      "rchar": 1748560,
      "wchar": 63,
      "read_bytes": 0,
      "write_bytes": 28672,
      "Pss": 1279,
      "Pss_Anon": 320,
      "Pss_File": 959,
      "Pss_Shmem": 0
    },
    "verify": {}
  },
  "final_sample": {
    "VmHWM": 1940,
    "VmRSS": 1940,
    "RssAnon": 320,
    "RssFile": 1620,
    "RssShmem": 0,
    "rchar": 1748560,
    "wchar": 63,
    "read_bytes": 0,
    "write_bytes": 28672,
    "Pss": 1279,
    "Pss_Anon": 320,
    "Pss_File": 959,
    "Pss_Shmem": 0
  },
  "files": {
    "main.db-wal": {
      "bytes": 1718072,
      "blocks": 1720320
    },
    "main.db-shm": {
      "bytes": 32768,
      "blocks": 32768
    },
    "main.db": {
      "bytes": 4096,
      "blocks": 4096
    }
  },
  "last_progress": []
}
```

</details>

<details><summary>scalar-sqlite-4096/seed.json</summary>

```json
{
  "binary": "large-sqlite",
  "mode": "seed",
  "n": 4096,
  "utc": "2026-12-03T18:24:00.330812+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 2176,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.028659,
  "cpu_sys": 0.00341,
  "wall_s": 0.16444513599981292,
  "events": [
    [
      0.002533458000016253,
      "begin",
      "create"
    ],
    [
      0.0128656920001049,
      "end",
      "create"
    ],
    [
      0.012868496000010055,
      "begin",
      "seed"
    ],
    [
      0.06343979799976296,
      "end",
      "seed"
    ],
    [
      0.06344795999984854,
      "begin",
      "steady"
    ],
    [
      0.1636158390001583,
      "end",
      "steady"
    ],
    [
      0.16361986499987324,
      "begin",
      "verify"
    ],
    [
      0.1637173320000329,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "create": 0.010332234000088647,
    "seed": 0.050571301999752905,
    "steady": 0.10016787900030977,
    "verify": 9.74670001596678e-05
  },
  "phase_max": {
    "startup": {
      "VmHWM": 104,
      "VmRSS": 104,
      "RssAnon": 104,
      "RssFile": 0,
      "RssShmem": 0,
      "rchar": 0,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "create": {
      "VmHWM": 2020,
      "VmRSS": 2020,
      "RssAnon": 340,
      "RssFile": 1680,
      "RssShmem": 0,
      "rchar": 9968,
      "wchar": 54119,
      "read_bytes": 0,
      "write_bytes": 126976
    },
    "seed": {
      "VmHWM": 2240,
      "VmRSS": 2240,
      "RssAnon": 548,
      "RssFile": 1692,
      "RssShmem": 0,
      "rchar": 9968,
      "wchar": 1430233,
      "read_bytes": 0,
      "write_bytes": 1613824,
      "Pss": 1583,
      "Pss_Anon": 548,
      "Pss_File": 1035,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 2280,
      "VmRSS": 2280,
      "RssAnon": 580,
      "RssFile": 1700,
      "RssShmem": 0,
      "rchar": 9968,
      "wchar": 1722799,
      "read_bytes": 0,
      "write_bytes": 1925120,
      "Pss": 1616,
      "Pss_Anon": 580,
      "Pss_File": 1036,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {
      "VmHWM": 2020,
      "VmRSS": 2020,
      "RssAnon": 340,
      "RssFile": 1680,
      "RssShmem": 0,
      "rchar": 9968,
      "wchar": 54119,
      "read_bytes": 0,
      "write_bytes": 126976
    },
    "seed": {
      "VmHWM": 2240,
      "VmRSS": 2240,
      "RssAnon": 548,
      "RssFile": 1692,
      "RssShmem": 0,
      "rchar": 9968,
      "wchar": 1430233,
      "read_bytes": 0,
      "write_bytes": 1613824,
      "Pss": 1583,
      "Pss_Anon": 548,
      "Pss_File": 1035,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 2280,
      "VmRSS": 2280,
      "RssAnon": 580,
      "RssFile": 1700,
      "RssShmem": 0,
      "rchar": 9968,
      "wchar": 1722799,
      "read_bytes": 0,
      "write_bytes": 1925120,
      "Pss": 1616,
      "Pss_Anon": 580,
      "Pss_File": 1036,
      "Pss_Shmem": 0
    },
    "verify": {}
  },
  "final_sample": {
    "VmHWM": 2280,
    "VmRSS": 2280,
    "RssAnon": 580,
    "RssFile": 1700,
    "RssShmem": 0,
    "rchar": 9968,
    "wchar": 1722799,
    "read_bytes": 0,
    "write_bytes": 1925120,
    "Pss": 1616,
    "Pss_Anon": 580,
    "Pss_File": 1036,
    "Pss_Shmem": 0
  },
  "files": {
    "main.db-wal": {
      "bytes": 1718072,
      "blocks": 1720320
    },
    "main.db-shm": {
      "bytes": 32768,
      "blocks": 32768
    },
    "main.db": {
      "bytes": 4096,
      "blocks": 4096
    }
  },
  "last_progress": []
}
```

</details>


## Raw timing ns
### c1703-sqlite/scalar
SHA256 4a05eeef7861f807b972795f1410287be970c5a40794fe63d87e410b5de1d216
```csv
n,pair,order,engine,op,cycle,ns,included
4096,0,AB,A,delete,0,1109178,0
4096,0,AB,A,delete,1,1001806,0
4096,0,AB,A,delete,2,1218588,1
4096,0,AB,A,delete,3,1249980,1
4096,0,AB,A,delete,4,1054105,1
4096,0,AB,A,delete,5,1259093,1
4096,0,AB,A,delete,6,1150139,1
4096,0,AB,A,delete,7,1182668,1
4096,0,AB,A,delta,33,48033,0
4096,0,AB,A,delta,34,28482,0
4096,0,AB,A,delta,35,42664,0
4096,0,AB,A,delta,36,29374,0
4096,0,AB,A,delta,37,28012,0
4096,0,AB,A,delta,38,45118,0
4096,0,AB,A,delta,39,28763,0
4096,0,AB,A,delta,40,24968,0
4096,0,AB,A,delta,41,34212,0
4096,0,AB,A,delta,42,26861,0
4096,0,AB,A,delta,43,26189,0
4096,0,AB,A,delta,44,27792,0
4096,0,AB,A,delta,45,28803,1
4096,0,AB,A,delta,46,25759,1
4096,0,AB,A,delta,47,34312,1
4096,0,AB,A,delta,48,56175,1
4096,0,AB,A,delta,49,27962,1
4096,0,AB,A,delta,50,28783,1
4096,0,AB,A,delta,51,28133,1
4096,0,AB,A,delta,52,25128,1
4096,0,AB,A,delta,53,34191,1
4096,0,AB,A,delta,54,27421,1
4096,0,AB,A,delta,55,27512,1
4096,0,AB,A,delta,56,27061,1
4096,0,AB,A,delta,57,37176,1
4096,0,AB,A,delta,58,24036,1
4096,0,AB,A,delta,59,34432,1
4096,0,AB,A,delta,60,25789,1
4096,0,AB,A,delta,61,26290,1
4096,0,AB,A,delta,62,25808,1
4096,0,AB,A,delta,63,26720,1
4096,0,AB,A,delta,64,23455,1
4096,0,AB,A,delta,65,32319,1
4096,0,AB,A,delta,66,25679,1
4096,0,AB,A,delta,67,24457,1
4096,0,AB,A,delta,68,25408,1
4096,0,AB,A,delta,69,25829,1
4096,0,AB,A,delta,70,24537,1
4096,0,AB,A,delta,71,33330,1
4096,0,AB,A,delta,72,24948,1
4096,0,AB,A,delta,73,25378,1
4096,0,AB,A,delta,74,26229,1
4096,0,AB,A,delta,75,26510,1
4096,0,AB,A,delta,76,84067,1
4096,0,AB,A,delta,77,49354,1
4096,0,AB,A,delta,78,30195,1
4096,0,AB,A,delta,79,29925,1
4096,0,AB,A,delta,80,28093,1
4096,0,AB,A,filter,0,388494,0
4096,0,AB,A,filter,1,424298,0
4096,0,AB,A,filter,2,398930,1
4096,0,AB,A,filter,3,431219,1
4096,0,AB,A,filter,4,356696,1
4096,0,AB,A,filter,5,371919,1
4096,0,AB,A,filter,6,353432,1
4096,0,AB,A,filter,7,371319,1
4096,0,AB,A,history,0,786813,1
4096,0,AB,A,history_point,0,342996,1
4096,0,AB,A,insert,0,1334777,0
4096,0,AB,A,insert,1,1179804,0
4096,0,AB,A,insert,2,1227876,1
4096,0,AB,A,insert,3,1259845,1
4096,0,AB,A,insert,4,1328457,1
4096,0,AB,A,insert,5,1222838,1
4096,0,AB,A,insert,6,1180946,1
4096,0,AB,A,insert,7,1463611,1
4096,0,AB,A,inverse,0,1291853,0
4096,0,AB,A,inverse,1,1078812,0
4096,0,AB,A,inverse,2,1266875,1
4096,0,AB,A,inverse,3,1224982,1
4096,0,AB,A,inverse,4,1165552,1
4096,0,AB,A,inverse,5,994055,1
4096,0,AB,A,inverse,6,1177731,1
4096,0,AB,A,inverse,7,1330636,1
4096,0,AB,A,mixed,0,1697868,0
4096,0,AB,A,mixed,1,1280235,0
4096,0,AB,A,mixed,2,1177330,1
4096,0,AB,A,mixed,3,1193264,1
4096,0,AB,A,mixed,4,1424056,1
4096,0,AB,A,mixed,5,1277952,1
4096,0,AB,A,mixed,6,1371763,1
4096,0,AB,A,mixed,7,1714658,1
4096,0,AB,A,point,0,30866,0
4096,0,AB,A,point,1,28483,0
4096,0,AB,A,point,2,28443,1
4096,0,AB,A,point,3,28193,1
4096,0,AB,A,point,4,29134,1
4096,0,AB,A,point,5,24668,1
4096,0,AB,A,point,6,27772,1
4096,0,AB,A,point,7,31087,1
4096,0,AB,A,redo,0,1234046,0
4096,0,AB,A,redo,1,1128767,0
4096,0,AB,A,redo,2,1383781,1
4096,0,AB,A,redo,3,1199834,1
4096,0,AB,A,redo,4,1420526,1
4096,0,AB,A,redo,5,1112503,1
4096,0,AB,A,redo,6,1341748,1
4096,0,AB,A,redo,7,1249359,1
4096,0,AB,A,reopen,0,37579156,1
4096,0,AB,A,retry,0,30385,0
4096,0,AB,A,retry,1,41192,0
4096,0,AB,A,retry,2,25478,1
4096,0,AB,A,retry,3,26259,1
4096,0,AB,A,retry,4,26480,1
4096,0,AB,A,retry,5,24457,1
4096,0,AB,A,retry,6,24647,1
4096,0,AB,A,retry,7,108053,1
4096,0,AB,A,seed,0,107657367,1
4096,0,AB,A,top,0,352650,0
4096,0,AB,A,top,1,304047,0
4096,0,AB,A,top,2,635366,1
4096,0,AB,A,top,3,302936,1
4096,0,AB,A,top,4,560883,1
4096,0,AB,A,top,5,336976,1
4096,0,AB,A,top,6,300312,1
4096,0,AB,A,top,7,298960,1
4096,0,AB,A,update,0,1212624,0
4096,0,AB,A,update,1,1229388,0
4096,0,AB,A,update,2,1064701,1
4096,0,AB,A,update,3,1085803,1
4096,0,AB,A,update,4,1372894,1
4096,0,AB,A,update,5,1128717,1
4096,0,AB,A,update,6,1119884,1
4096,0,AB,A,update,7,1373871,1
4096,0,AB,A,watch_init,0,2822014,1
4096,0,AB,B,delete,0,484058,0
4096,0,AB,B,delete,1,472140,0
4096,0,AB,B,delete,2,434493,1
4096,0,AB,B,delete,3,456417,1
4096,0,AB,B,delete,4,541424,1
4096,0,AB,B,delete,5,394533,1
4096,0,AB,B,delete,6,447192,1
4096,0,AB,B,delete,7,432440,1
4096,0,AB,B,delta,33,26249,0
4096,0,AB,B,delta,34,14191,0
4096,0,AB,B,delta,35,24787,0
4096,0,AB,B,delta,36,22824,0
4096,0,AB,B,delta,37,23675,0
4096,0,AB,B,delta,38,21963,0
4096,0,AB,B,delta,39,23586,0
4096,0,AB,B,delta,40,13841,0
4096,0,AB,B,delta,41,23596,0
4096,0,AB,B,delta,42,23195,0
4096,0,AB,B,delta,43,22914,0
4096,0,AB,B,delta,44,22044,0
4096,0,AB,B,delta,45,23205,1
4096,0,AB,B,delta,46,37216,1
4096,0,AB,B,delta,47,25068,1
4096,0,AB,B,delta,48,22573,1
4096,0,AB,B,delta,49,24186,1
4096,0,AB,B,delta,50,23536,1
4096,0,AB,B,delta,51,24247,1
4096,0,AB,B,delta,52,13821,1
4096,0,AB,B,delta,53,25518,1
4096,0,AB,B,delta,54,22273,1
4096,0,AB,B,delta,55,21623,1
4096,0,AB,B,delta,56,22093,1
4096,0,AB,B,delta,57,23225,1
4096,0,AB,B,delta,58,13180,1
4096,0,AB,B,delta,59,24306,1
4096,0,AB,B,delta,60,24006,1
4096,0,AB,B,delta,61,22424,1
4096,0,AB,B,delta,62,23225,1
4096,0,AB,B,delta,63,23335,1
4096,0,AB,B,delta,64,12960,1
4096,0,AB,B,delta,65,24246,1
4096,0,AB,B,delta,66,22043,1
4096,0,AB,B,delta,67,83004,1
4096,0,AB,B,delta,68,23105,1
4096,0,AB,B,delta,69,23405,1
4096,0,AB,B,delta,70,13700,1
4096,0,AB,B,delta,71,24197,1
4096,0,AB,B,delta,72,22253,1
4096,0,AB,B,delta,73,21863,1
4096,0,AB,B,delta,74,27712,1
4096,0,AB,B,delta,75,25398,1
4096,0,AB,B,delta,76,14482,1
4096,0,AB,B,delta,77,28813,1
4096,0,AB,B,delta,78,22844,1
4096,0,AB,B,delta,79,22764,1
4096,0,AB,B,delta,80,38117,1
4096,0,AB,B,filter,0,138588,0
4096,0,AB,B,filter,1,138889,0
4096,0,AB,B,filter,2,139640,1
4096,0,AB,B,filter,3,157266,1
4096,0,AB,B,filter,4,139860,1
4096,0,AB,B,filter,5,139179,1
4096,0,AB,B,filter,6,139690,1
4096,0,AB,B,filter,7,136676,1
4096,0,AB,B,history,0,758291,1
4096,0,AB,B,history_point,0,13710,1
4096,0,AB,B,insert,0,635025,0
4096,0,AB,B,insert,1,537548,0
4096,0,AB,B,insert,2,539421,1
4096,0,AB,B,insert,3,546412,1
4096,0,AB,B,insert,4,511840,1
4096,0,AB,B,insert,5,485040,1
4096,0,AB,B,insert,6,484879,1
4096,0,AB,B,insert,7,579551,1
4096,0,AB,B,inverse,0,470698,0
4096,0,AB,B,inverse,1,450928,0
4096,0,AB,B,inverse,2,518080,1
4096,0,AB,B,inverse,3,395244,1
4096,0,AB,B,inverse,4,475705,1
4096,0,AB,B,inverse,5,459090,1
4096,0,AB,B,inverse,6,429646,1
4096,0,AB,B,inverse,7,519080,1
4096,0,AB,B,mixed,0,500643,0
4096,0,AB,B,mixed,1,452981,0
4096,0,AB,B,mixed,2,516898,1
4096,0,AB,B,mixed,3,463246,1
4096,0,AB,B,mixed,4,657088,1
4096,0,AB,B,mixed,5,489215,1
4096,0,AB,B,mixed,6,409386,1
4096,0,AB,B,mixed,7,558700,1
4096,0,AB,B,point,0,9004,0
4096,0,AB,B,point,1,4557,0
4096,0,AB,B,point,2,4647,1
4096,0,AB,B,point,3,4687,1
4096,0,AB,B,point,4,4707,1
4096,0,AB,B,point,5,5057,1
4096,0,AB,B,point,6,4838,1
4096,0,AB,B,point,7,6239,1
4096,0,AB,B,redo,0,471950,0
4096,0,AB,B,redo,1,536096,0
4096,0,AB,B,redo,2,436446,1
4096,0,AB,B,redo,3,544318,1
4096,0,AB,B,redo,4,578670,1
4096,0,AB,B,redo,5,401083,1
4096,0,AB,B,redo,6,540103,1
4096,0,AB,B,redo,7,444819,1
4096,0,AB,B,reopen,0,1122598,1
4096,0,AB,B,retry,0,16495,0
4096,0,AB,B,retry,1,17356,0
4096,0,AB,B,retry,2,15673,1
4096,0,AB,B,retry,3,16305,1
4096,0,AB,B,retry,4,16285,1
4096,0,AB,B,retry,5,16545,1
4096,0,AB,B,retry,6,16875,1
4096,0,AB,B,retry,7,16595,1
4096,0,AB,B,seed,0,40114572,1
4096,0,AB,B,top,0,364618,0
4096,0,AB,B,top,1,349786,0
4096,0,AB,B,top,2,329526,1
4096,0,AB,B,top,3,346881,1
4096,0,AB,B,top,4,349045,1
4096,0,AB,B,top,5,332099,1
4096,0,AB,B,top,6,359851,1
4096,0,AB,B,top,7,331628,1
4096,0,AB,B,update,0,589727,0
4096,0,AB,B,update,1,600443,0
4096,0,AB,B,update,2,452851,1
4096,0,AB,B,update,3,483146,1
4096,0,AB,B,update,4,446532,1
4096,0,AB,B,update,5,400893,1
4096,0,AB,B,update,6,536457,1
4096,0,AB,B,update,7,423256,1
4096,0,AB,B,watch_init,0,398479,1
4096,1,BA,B,delete,0,447993,0
4096,1,BA,B,delete,1,456186,0
4096,1,BA,B,delete,2,675686,1
4096,1,BA,B,delete,3,676718,1
4096,1,BA,B,delete,4,700343,1
4096,1,BA,B,delete,5,640974,1
4096,1,BA,B,delete,6,497588,1
4096,1,BA,B,delete,7,501013,1
4096,1,BA,B,delta,33,25959,0
4096,1,BA,B,delta,34,13871,0
4096,1,BA,B,delta,35,26510,0
4096,1,BA,B,delta,36,22163,0
4096,1,BA,B,delta,37,22754,0
4096,1,BA,B,delta,38,21452,0
4096,1,BA,B,delta,39,23516,0
4096,1,BA,B,delta,40,13240,0
4096,1,BA,B,delta,41,24857,0
4096,1,BA,B,delta,42,22644,0
4096,1,BA,B,delta,43,22273,0
4096,1,BA,B,delta,44,21893,0
4096,1,BA,B,delta,45,24857,1
4096,1,BA,B,delta,46,12890,1
4096,1,BA,B,delta,47,24187,1
4096,1,BA,B,delta,48,26039,1
4096,1,BA,B,delta,49,23665,1
4096,1,BA,B,delta,50,23916,1
4096,1,BA,B,delta,51,23235,1
4096,1,BA,B,delta,52,16114,1
4096,1,BA,B,delta,53,26209,1
4096,1,BA,B,delta,54,23145,1
4096,1,BA,B,delta,55,22934,1
4096,1,BA,B,delta,56,23185,1
4096,1,BA,B,delta,57,24027,1
4096,1,BA,B,delta,58,13600,1
4096,1,BA,B,delta,59,23566,1
4096,1,BA,B,delta,60,24757,1
4096,1,BA,B,delta,61,23465,1
4096,1,BA,B,delta,62,22514,1
4096,1,BA,B,delta,63,23355,1
4096,1,BA,B,delta,64,13360,1
4096,1,BA,B,delta,65,23205,1
4096,1,BA,B,delta,66,24326,1
4096,1,BA,B,delta,67,21602,1
4096,1,BA,B,delta,68,23155,1
4096,1,BA,B,delta,69,23726,1
4096,1,BA,B,delta,70,12759,1
4096,1,BA,B,delta,71,24878,1
4096,1,BA,B,delta,72,25348,1
4096,1,BA,B,delta,73,21432,1
4096,1,BA,B,delta,74,38417,1
4096,1,BA,B,delta,75,23315,1
4096,1,BA,B,delta,76,13200,1
4096,1,BA,B,delta,77,24807,1
4096,1,BA,B,delta,78,23425,1
4096,1,BA,B,delta,79,27812,1
4096,1,BA,B,delta,80,23545,1
4096,1,BA,B,filter,0,139961,0
4096,1,BA,B,filter,1,140552,0
4096,1,BA,B,filter,2,140741,1
4096,1,BA,B,filter,3,140171,1
4096,1,BA,B,filter,4,154022,1
4096,1,BA,B,filter,5,135544,1
4096,1,BA,B,filter,6,158038,1
4096,1,BA,B,filter,7,149886,1
4096,1,BA,B,history,0,804910,1
4096,1,BA,B,history_point,0,13971,1
4096,1,BA,B,insert,0,547724,0
4096,1,BA,B,insert,1,552581,0
4096,1,BA,B,insert,2,488525,1
4096,1,BA,B,insert,3,530027,1
4096,1,BA,B,insert,4,583547,1
4096,1,BA,B,insert,5,569987,1
4096,1,BA,B,insert,6,525330,1
4096,1,BA,B,insert,7,609797,1
4096,1,BA,B,inverse,0,487092,0
4096,1,BA,B,inverse,1,387613,0
4096,1,BA,B,inverse,2,534383,1
4096,1,BA,B,inverse,3,562015,1
4096,1,BA,B,inverse,4,458178,1
4096,1,BA,B,inverse,5,461123,1
4096,1,BA,B,inverse,6,479962,1
4096,1,BA,B,inverse,7,2040367,1
4096,1,BA,B,mixed,0,559701,0
4096,1,BA,B,mixed,1,437909,0
4096,1,BA,B,mixed,2,820413,1
4096,1,BA,B,mixed,3,606422,1
4096,1,BA,B,mixed,4,488865,1
4096,1,BA,B,mixed,5,472210,1
4096,1,BA,B,mixed,6,555666,1
4096,1,BA,B,mixed,7,441103,1
4096,1,BA,B,point,0,12089,0
4096,1,BA,B,point,1,4867,0
4096,1,BA,B,point,2,5158,1
4096,1,BA,B,point,3,4837,1
4096,1,BA,B,point,4,4958,1
4096,1,BA,B,point,5,4597,1
4096,1,BA,B,point,6,4968,1
4096,1,BA,B,point,7,5308,1
4096,1,BA,B,redo,0,388314,0
4096,1,BA,B,redo,1,391619,0
4096,1,BA,B,redo,2,516487,1
4096,1,BA,B,redo,3,618440,1
4096,1,BA,B,redo,4,538059,1
4096,1,BA,B,redo,5,479841,1
4096,1,BA,B,redo,6,407583,1
4096,1,BA,B,redo,7,574474,1
4096,1,BA,B,reopen,0,1142468,1
4096,1,BA,B,retry,0,16544,0
4096,1,BA,B,retry,1,15563,0
4096,1,BA,B,retry,2,15223,1
4096,1,BA,B,retry,3,19239,1
4096,1,BA,B,retry,4,16745,1
4096,1,BA,B,retry,5,17056,1
4096,1,BA,B,retry,6,15564,1
4096,1,BA,B,retry,7,14803,1
4096,1,BA,B,seed,0,38065687,1
4096,1,BA,B,top,0,343737,0
4096,1,BA,B,top,1,374503,0
4096,1,BA,B,top,2,330477,1
4096,1,BA,B,top,3,349416,1
4096,1,BA,B,top,4,383467,1
4096,1,BA,B,top,5,367092,1
4096,1,BA,B,top,6,335334,1
4096,1,BA,B,top,7,332150,1
4096,1,BA,B,update,0,510578,0
4096,1,BA,B,update,1,482406,0
4096,1,BA,B,update,2,458800,1
4096,1,BA,B,update,3,505059,1
4096,1,BA,B,update,4,543087,1
4096,1,BA,B,update,5,544069,1
4096,1,BA,B,update,6,463276,1
4096,1,BA,B,update,7,477818,1
4096,1,BA,B,watch_init,0,457177,1
4096,1,BA,A,delete,0,1254656,0
4096,1,BA,A,delete,1,1256078,0
4096,1,BA,A,delete,2,1123079,1
4096,1,BA,A,delete,3,1179684,1
4096,1,BA,A,delete,4,1051431,1
4096,1,BA,A,delete,5,1225062,1
4096,1,BA,A,delete,6,1079573,1
4096,1,BA,A,delete,7,1157781,1
4096,1,BA,A,delta,33,56334,0
4096,1,BA,A,delta,34,31307,0
4096,1,BA,A,delta,35,42133,0
4096,1,BA,A,delta,36,34802,0
4096,1,BA,A,delta,37,37256,0
4096,1,BA,A,delta,38,38357,0
4096,1,BA,A,delta,39,33811,0
4096,1,BA,A,delta,40,30546,0
4096,1,BA,A,delta,41,61242,0
4096,1,BA,A,delta,42,31688,0
4096,1,BA,A,delta,43,33621,0
4096,1,BA,A,delta,44,33740,0
4096,1,BA,A,delta,45,32729,1
4096,1,BA,A,delta,46,28102,1
4096,1,BA,A,delta,47,40662,1
4096,1,BA,A,delta,48,30506,1
4096,1,BA,A,delta,49,33310,1
4096,1,BA,A,delta,50,33310,1
4096,1,BA,A,delta,51,31578,1
4096,1,BA,A,delta,52,32649,1
4096,1,BA,A,delta,53,39990,1
4096,1,BA,A,delta,54,31227,1
4096,1,BA,A,delta,55,34112,1
4096,1,BA,A,delta,56,33140,1
4096,1,BA,A,delta,57,31087,1
4096,1,BA,A,delta,58,28483,1
4096,1,BA,A,delta,59,39830,1
4096,1,BA,A,delta,60,29704,1
4096,1,BA,A,delta,61,31607,1
4096,1,BA,A,delta,62,33109,1
4096,1,BA,A,delta,63,31337,1
4096,1,BA,A,delta,64,27030,1
4096,1,BA,A,delta,65,38748,1
4096,1,BA,A,delta,66,26530,1
4096,1,BA,A,delta,67,27221,1
4096,1,BA,A,delta,68,33069,1
4096,1,BA,A,delta,69,27761,1
4096,1,BA,A,delta,70,24406,1
4096,1,BA,A,delta,71,32910,1
4096,1,BA,A,delta,72,25949,1
4096,1,BA,A,delta,73,25969,1
4096,1,BA,A,delta,74,27071,1
4096,1,BA,A,delta,75,26660,1
4096,1,BA,A,delta,76,24176,1
4096,1,BA,A,delta,77,33160,1
4096,1,BA,A,delta,78,25789,1
4096,1,BA,A,delta,79,25729,1
4096,1,BA,A,delta,80,25579,1
4096,1,BA,A,filter,0,467523,0
4096,1,BA,A,filter,1,450607,0
4096,1,BA,A,filter,2,543467,1
4096,1,BA,A,filter,3,409336,1
4096,1,BA,A,filter,4,418890,1
4096,1,BA,A,filter,5,405059,1
4096,1,BA,A,filter,6,833934,1
4096,1,BA,A,filter,7,387182,1
4096,1,BA,A,history,0,914716,1
4096,1,BA,A,history_point,0,231278,1
4096,1,BA,A,insert,0,1469900,0
4096,1,BA,A,insert,1,1212523,0
4096,1,BA,A,insert,2,1183590,1
4096,1,BA,A,insert,3,1212773,1
4096,1,BA,A,insert,4,1106304,1
4096,1,BA,A,insert,5,1133444,1
4096,1,BA,A,insert,6,1179563,1
4096,1,BA,A,insert,7,1034956,1
4096,1,BA,A,inverse,0,1558914,0
4096,1,BA,A,inverse,1,1131801,0
4096,1,BA,A,inverse,2,1204731,1
4096,1,BA,A,inverse,3,1083970,1
4096,1,BA,A,inverse,4,1152794,1
4096,1,BA,A,inverse,5,1691603,1
4096,1,BA,A,inverse,6,1262127,1
4096,1,BA,A,inverse,7,1041916,1
4096,1,BA,A,mixed,0,1462109,0
4096,1,BA,A,mixed,1,1457182,0
4096,1,BA,A,mixed,2,1208026,1
4096,1,BA,A,mixed,3,1275859,1
4096,1,BA,A,mixed,4,1138642,1
4096,1,BA,A,mixed,5,1293995,1
4096,1,BA,A,mixed,6,1178582,1
4096,1,BA,A,mixed,7,1075487,1
4096,1,BA,A,point,0,26199,0
4096,1,BA,A,point,1,35233,0
4096,1,BA,A,point,2,33480,1
4096,1,BA,A,point,3,32419,1
4096,1,BA,A,point,4,33621,1
4096,1,BA,A,point,5,32028,1
4096,1,BA,A,point,6,33761,1
4096,1,BA,A,point,7,25519,1
4096,1,BA,A,redo,0,1240294,0
4096,1,BA,A,redo,1,1107766,0
4096,1,BA,A,redo,2,1247085,1
4096,1,BA,A,redo,3,1256759,1
4096,1,BA,A,redo,4,1220976,1
4096,1,BA,A,redo,5,1354877,1
4096,1,BA,A,redo,6,1120985,1
4096,1,BA,A,redo,7,1075838,1
4096,1,BA,A,reopen,0,32654691,1
4096,1,BA,A,retry,0,33230,0
4096,1,BA,A,retry,1,32469,0
4096,1,BA,A,retry,2,29424,1
4096,1,BA,A,retry,3,29084,1
4096,1,BA,A,retry,4,30707,1
4096,1,BA,A,retry,5,29504,1
4096,1,BA,A,retry,6,24887,1
4096,1,BA,A,retry,7,28653,1
4096,1,BA,A,seed,0,97463299,1
4096,1,BA,A,top,0,314132,0
4096,1,BA,A,top,1,342454,0
4096,1,BA,A,top,2,488995,1
4096,1,BA,A,top,3,346871,1
4096,1,BA,A,top,4,328614,1
4096,1,BA,A,top,5,368835,1
4096,1,BA,A,top,6,345709,1
4096,1,BA,A,top,7,295334,1
4096,1,BA,A,update,0,1471273,0
4096,1,BA,A,update,1,1255228,0
4096,1,BA,A,update,2,1084381,1
4096,1,BA,A,update,3,1066664,1
4096,1,BA,A,update,4,1318012,1
4096,1,BA,A,update,5,1101757,1
4096,1,BA,A,update,6,1126895,1
4096,1,BA,A,update,7,1041426,1
4096,1,BA,A,watch_init,0,2287941,1
4096,2,AB,A,delete,0,946473,0
4096,2,AB,A,delete,1,1805835,0
4096,2,AB,A,delete,2,1050580,1
4096,2,AB,A,delete,3,1286575,1
4096,2,AB,A,delete,4,1059523,1
4096,2,AB,A,delete,5,1415308,1
4096,2,AB,A,delete,6,1012702,1
4096,2,AB,A,delete,7,1455389,1
4096,2,AB,A,delta,33,44316,0
4096,2,AB,A,delta,34,24177,0
4096,2,AB,A,delta,35,34462,0
4096,2,AB,A,delta,36,27091,0
4096,2,AB,A,delta,37,28443,0
4096,2,AB,A,delta,38,28884,0
4096,2,AB,A,delta,39,34602,0
4096,2,AB,A,delta,40,29043,0
4096,2,AB,A,delta,41,79249,0
4096,2,AB,A,delta,42,59520,0
4096,2,AB,A,delta,43,29014,0
4096,2,AB,A,delta,44,28983,0
4096,2,AB,A,delta,45,28042,1
4096,2,AB,A,delta,46,25828,1
4096,2,AB,A,delta,47,36756,1
4096,2,AB,A,delta,48,26400,1
4096,2,AB,A,delta,49,28262,1
4096,2,AB,A,delta,50,28553,1
4096,2,AB,A,delta,51,27642,1
4096,2,AB,A,delta,52,24968,1
4096,2,AB,A,delta,53,33911,1
4096,2,AB,A,delta,54,86220,1
4096,2,AB,A,delta,55,26810,1
4096,2,AB,A,delta,56,27661,1
4096,2,AB,A,delta,57,27201,1
4096,2,AB,A,delta,58,22974,1
4096,2,AB,A,delta,59,33721,1
4096,2,AB,A,delta,60,77296,1
4096,2,AB,A,delta,61,26790,1
4096,2,AB,A,delta,62,27391,1
4096,2,AB,A,delta,63,28072,1
4096,2,AB,A,delta,64,24176,1
4096,2,AB,A,delta,65,36195,1
4096,2,AB,A,delta,66,26880,1
4096,2,AB,A,delta,67,26519,1
4096,2,AB,A,delta,68,30536,1
4096,2,AB,A,delta,69,28252,1
4096,2,AB,A,delta,70,41442,1
4096,2,AB,A,delta,71,35304,1
4096,2,AB,A,delta,72,25328,1
4096,2,AB,A,delta,73,26569,1
4096,2,AB,A,delta,74,26059,1
4096,2,AB,A,delta,75,28423,1
4096,2,AB,A,delta,76,25548,1
4096,2,AB,A,delta,77,36905,1
4096,2,AB,A,delta,78,47451,1
4096,2,AB,A,delta,79,26850,1
4096,2,AB,A,delta,80,26460,1
4096,2,AB,A,filter,0,362735,0
4096,2,AB,A,filter,1,409436,0
4096,2,AB,A,filter,2,453492,1
4096,2,AB,A,filter,3,554795,1
4096,2,AB,A,filter,4,361935,1
4096,2,AB,A,filter,5,398199,1
4096,2,AB,A,filter,6,399120,1
4096,2,AB,A,filter,7,358379,1
4096,2,AB,A,history,0,762557,1
4096,2,AB,A,history_point,0,276166,1
4096,2,AB,A,insert,0,1290090,0
4096,2,AB,A,insert,1,1165012,0
4096,2,AB,A,insert,2,1255588,1
4096,2,AB,A,insert,3,1593867,1
4096,2,AB,A,insert,4,1213284,1
4096,2,AB,A,insert,5,1329209,1
4096,2,AB,A,insert,6,1150039,1
4096,2,AB,A,insert,7,1398373,1
4096,2,AB,A,inverse,0,1666546,0
4096,2,AB,A,inverse,1,1311742,0
4096,2,AB,A,inverse,2,1129918,1
4096,2,AB,A,inverse,3,1776651,1
4096,2,AB,A,inverse,4,1370981,1
4096,2,AB,A,inverse,5,1095927,1
4096,2,AB,A,inverse,6,1139544,1
4096,2,AB,A,inverse,7,1436269,1
4096,2,AB,A,mixed,0,1085152,0
4096,2,AB,A,mixed,1,1490952,0
4096,2,AB,A,mixed,2,2013758,1
4096,2,AB,A,mixed,3,1309630,1
4096,2,AB,A,mixed,4,1232363,1
4096,2,AB,A,mixed,5,1422098,1
4096,2,AB,A,mixed,6,1292233,1
4096,2,AB,A,mixed,7,1256650,1
4096,2,AB,A,point,0,26170,0
4096,2,AB,A,point,1,26780,0
4096,2,AB,A,point,2,27271,1
4096,2,AB,A,point,3,25258,1
4096,2,AB,A,point,4,25108,1
4096,2,AB,A,point,5,69304,1
4096,2,AB,A,point,6,29494,1
4096,2,AB,A,point,7,26780,1
4096,2,AB,A,redo,0,1241537,0
4096,2,AB,A,redo,1,1419133,0
4096,2,AB,A,redo,2,1136889,1
4096,2,AB,A,redo,3,1077981,1
4096,2,AB,A,redo,4,1155747,1
4096,2,AB,A,redo,5,3136887,1
4096,2,AB,A,redo,6,1096549,1
4096,2,AB,A,redo,7,1123439,1
4096,2,AB,A,reopen,0,33310938,1
4096,2,AB,A,retry,0,27581,0
4096,2,AB,A,retry,1,49364,0
4096,2,AB,A,retry,2,26339,1
4096,2,AB,A,retry,3,26240,1
4096,2,AB,A,retry,4,25519,1
4096,2,AB,A,retry,5,25689,1
4096,2,AB,A,retry,6,25378,1
4096,2,AB,A,retry,7,50396,1
4096,2,AB,A,seed,0,102697214,1
4096,2,AB,A,top,0,314643,0
4096,2,AB,A,top,1,434333,0
4096,2,AB,A,top,2,301183,1
4096,2,AB,A,top,3,360362,1
4096,2,AB,A,top,4,295074,1
4096,2,AB,A,top,5,429135,1
4096,2,AB,A,top,6,299730,1
4096,2,AB,A,top,7,330698,1
4096,2,AB,A,update,0,1213655,0
4096,2,AB,A,update,1,1131371,0
4096,2,AB,A,update,2,1584573,1
4096,2,AB,A,update,3,1342519,1
4096,2,AB,A,update,4,1316349,1
4096,2,AB,A,update,5,1197831,1
4096,2,AB,A,update,6,1020244,1
4096,2,AB,A,update,7,1210230,1
4096,2,AB,A,watch_init,0,2718627,1
4096,2,AB,B,delete,0,1940811,0
4096,2,AB,B,delete,1,1165519,0
4096,2,AB,B,delete,2,2921692,1
4096,2,AB,B,delete,3,1164107,1
4096,2,AB,B,delete,4,1252158,1
4096,2,AB,B,delete,5,938668,1
4096,2,AB,B,delete,6,1262934,1
4096,2,AB,B,delete,7,1124077,1
4096,2,AB,B,delta,33,33530,0
4096,2,AB,B,delta,34,18007,0
4096,2,AB,B,delta,35,706840,0
4096,2,AB,B,delta,36,51888,0
4096,2,AB,B,delta,37,45479,0
4096,2,AB,B,delta,38,411266,0
4096,2,AB,B,delta,39,52008,0
4096,2,AB,B,delta,40,18477,0
4096,2,AB,B,delta,41,34121,0
4096,2,AB,B,delta,42,33150,0
4096,2,AB,B,delta,43,32649,0
4096,2,AB,B,delta,44,30645,0
4096,2,AB,B,delta,45,62504,1
4096,2,AB,B,delta,46,153210,1
4096,2,AB,B,delta,47,596875,1
4096,2,AB,B,delta,48,28964,1
4096,2,AB,B,delta,49,27020,1
4096,2,AB,B,delta,50,54331,1
4096,2,AB,B,delta,51,33821,1
4096,2,AB,B,delta,52,22634,1
4096,2,AB,B,delta,53,35323,1
4096,2,AB,B,delta,54,34582,1
4096,2,AB,B,delta,55,33440,1
4096,2,AB,B,delta,56,32840,1
4096,2,AB,B,delta,57,28373,1
4096,2,AB,B,delta,58,75033,1
4096,2,AB,B,delta,59,32810,1
4096,2,AB,B,delta,60,30005,1
4096,2,AB,B,delta,61,30656,1
4096,2,AB,B,delta,62,54862,1
4096,2,AB,B,delta,63,73921,1
4096,2,AB,B,delta,64,18448,1
4096,2,AB,B,delta,65,31067,1
4096,2,AB,B,delta,66,27752,1
4096,2,AB,B,delta,67,31477,1
4096,2,AB,B,delta,68,31837,1
4096,2,AB,B,delta,69,867692,1
4096,2,AB,B,delta,70,20581,1
4096,2,AB,B,delta,71,573430,1
4096,2,AB,B,delta,72,27371,1
4096,2,AB,B,delta,73,34211,1
4096,2,AB,B,delta,74,104777,1
4096,2,AB,B,delta,75,37506,1
4096,2,AB,B,delta,76,18698,1
4096,2,AB,B,delta,77,53330,1
4096,2,AB,B,delta,78,32609,1
4096,2,AB,B,delta,79,110525,1
4096,2,AB,B,delta,80,555944,1
4096,2,AB,B,filter,0,141933,0
4096,2,AB,B,filter,1,1162914,0
4096,2,AB,B,filter,2,163605,1
4096,2,AB,B,filter,3,643596,1
4096,2,AB,B,filter,4,385088,1
4096,2,AB,B,filter,5,275232,1
4096,2,AB,B,filter,6,217186,1
4096,2,AB,B,filter,7,7956294,1
4096,2,AB,B,history,0,5589224,1
4096,2,AB,B,history_point,0,562824,1
4096,2,AB,B,insert,0,2778868,0
4096,2,AB,B,insert,1,2695573,0
4096,2,AB,B,insert,2,1251788,1
4096,2,AB,B,insert,3,1728663,1
4096,2,AB,B,insert,4,921862,1
4096,2,AB,B,insert,5,1261252,1
4096,2,AB,B,insert,6,841092,1
4096,2,AB,B,insert,7,3507861,1
4096,2,AB,B,inverse,0,1224897,0
4096,2,AB,B,inverse,1,1352258,0
4096,2,AB,B,inverse,2,1353670,1
4096,2,AB,B,inverse,3,1585128,1
4096,2,AB,B,inverse,4,1553110,1
4096,2,AB,B,inverse,5,806690,1
4096,2,AB,B,inverse,6,1118297,1
4096,2,AB,B,inverse,7,1030325,1
4096,2,AB,B,mixed,0,9551815,0
4096,2,AB,B,mixed,1,1181111,0
4096,2,AB,B,mixed,2,5844227,1
4096,2,AB,B,mixed,3,1726500,1
4096,2,AB,B,mixed,4,1685949,1
4096,2,AB,B,mixed,5,1145017,1
4096,2,AB,B,mixed,6,9011037,1
4096,2,AB,B,mixed,7,654692,1
4096,2,AB,B,point,0,16465,0
4096,2,AB,B,point,1,2604437,0
4096,2,AB,B,point,2,8633,1
4096,2,AB,B,point,3,105979,1
4096,2,AB,B,point,4,6961,1
4096,2,AB,B,point,5,10135,1
4096,2,AB,B,point,6,49204,1
4096,2,AB,B,point,7,218798,1
4096,2,AB,B,redo,0,7206809,0
4096,2,AB,B,redo,1,1032859,0
4096,2,AB,B,redo,2,2494897,1
4096,2,AB,B,redo,3,1245729,1
4096,2,AB,B,redo,4,1262003,1
4096,2,AB,B,redo,5,946109,1
4096,2,AB,B,redo,6,883064,1
4096,2,AB,B,redo,7,7136755,1
4096,2,AB,B,reopen,0,60043244,1
4096,2,AB,B,retry,0,47411,0
4096,2,AB,B,retry,1,21763,0
4096,2,AB,B,retry,2,222754,1
4096,2,AB,B,retry,3,57557,1
4096,2,AB,B,retry,4,67081,1
4096,2,AB,B,retry,5,19950,1
4096,2,AB,B,retry,6,23405,1
4096,2,AB,B,retry,7,55383,1
4096,2,AB,B,seed,0,59150932,1
4096,2,AB,B,top,0,418279,0
4096,2,AB,B,top,1,1786019,0
4096,2,AB,B,top,2,477246,1
4096,2,AB,B,top,3,1105809,1
4096,2,AB,B,top,4,500971,1
4096,2,AB,B,top,5,454962,1
4096,2,AB,B,top,6,456665,1
4096,2,AB,B,top,7,3030135,1
4096,2,AB,B,update,0,1436700,0
4096,2,AB,B,update,1,1206149,0
4096,2,AB,B,update,2,5490095,1
4096,2,AB,B,update,3,7217826,1
4096,2,AB,B,update,4,991246,1
4096,2,AB,B,update,5,1339379,1
4096,2,AB,B,update,6,1857436,1
4096,2,AB,B,update,7,786370,1
4096,2,AB,B,watch_init,0,1866026,1
4096,3,BA,B,delete,0,795363,0
4096,3,BA,B,delete,1,786064,0
4096,3,BA,B,delete,2,817316,1
4096,3,BA,B,delete,3,814391,1
4096,3,BA,B,delete,4,934962,1
4096,3,BA,B,delete,5,876786,1
4096,3,BA,B,delete,6,951287,1
4096,3,BA,B,delete,7,1053380,1
4096,3,BA,B,delta,33,27822,0
4096,3,BA,B,delta,34,14582,0
4096,3,BA,B,delta,35,27130,0
4096,3,BA,B,delta,36,21522,0
4096,3,BA,B,delta,37,26630,0
4096,3,BA,B,delta,38,24146,0
4096,3,BA,B,delta,39,24807,0
4096,3,BA,B,delta,40,14181,0
4096,3,BA,B,delta,41,24797,0
4096,3,BA,B,delta,42,28553,0
4096,3,BA,B,delta,43,24667,0
4096,3,BA,B,delta,44,23235,0
4096,3,BA,B,delta,45,25128,1
4096,3,BA,B,delta,46,13750,1
4096,3,BA,B,delta,47,26500,1
4096,3,BA,B,delta,48,22664,1
4096,3,BA,B,delta,49,22333,1
4096,3,BA,B,delta,50,22123,1
4096,3,BA,B,delta,51,21572,1
4096,3,BA,B,delta,52,12779,1
4096,3,BA,B,delta,53,24738,1
4096,3,BA,B,delta,54,23946,1
4096,3,BA,B,delta,55,21573,1
4096,3,BA,B,delta,56,20431,1
4096,3,BA,B,delta,57,22333,1
4096,3,BA,B,delta,58,13270,1
4096,3,BA,B,delta,59,27972,1
4096,3,BA,B,delta,60,25197,1
4096,3,BA,B,delta,61,22804,1
4096,3,BA,B,delta,62,23025,1
4096,3,BA,B,delta,63,24947,1
4096,3,BA,B,delta,64,12999,1
4096,3,BA,B,delta,65,24827,1
4096,3,BA,B,delta,66,25398,1
4096,3,BA,B,delta,67,24897,1
4096,3,BA,B,delta,68,27902,1
4096,3,BA,B,delta,69,34332,1
4096,3,BA,B,delta,70,27561,1
4096,3,BA,B,delta,71,27972,1
4096,3,BA,B,delta,72,25228,1
4096,3,BA,B,delta,73,20822,1
4096,3,BA,B,delta,74,23244,1
4096,3,BA,B,delta,75,22915,1
4096,3,BA,B,delta,76,13721,1
4096,3,BA,B,delta,77,24056,1
4096,3,BA,B,delta,78,23104,1
4096,3,BA,B,delta,79,23405,1
4096,3,BA,B,delta,80,26680,1
4096,3,BA,B,filter,0,140040,0
4096,3,BA,B,filter,1,138277,0
4096,3,BA,B,filter,2,161462,1
4096,3,BA,B,filter,3,141733,1
4096,3,BA,B,filter,4,180871,1
4096,3,BA,B,filter,5,141722,1
4096,3,BA,B,filter,6,137626,1
4096,3,BA,B,filter,7,147801,1
4096,3,BA,B,history,0,947791,1
4096,3,BA,B,history_point,0,15273,1
4096,3,BA,B,insert,0,903445,0
4096,3,BA,B,insert,1,739700,0
4096,3,BA,B,insert,2,736415,1
4096,3,BA,B,insert,3,640641,1
4096,3,BA,B,insert,4,1183325,1
4096,3,BA,B,insert,5,737646,1
4096,3,BA,B,insert,6,1119038,1
4096,3,BA,B,insert,7,766279,1
4096,3,BA,B,inverse,0,3179720,0
4096,3,BA,B,inverse,1,965247,0
4096,3,BA,B,inverse,2,795763,1
4096,3,BA,B,inverse,3,818247,1
4096,3,BA,B,inverse,4,898438,1
4096,3,BA,B,inverse,5,830285,1
4096,3,BA,B,inverse,6,687311,1
4096,3,BA,B,inverse,7,1127571,1
4096,3,BA,B,mixed,0,988603,0
4096,3,BA,B,mixed,1,856164,0
4096,3,BA,B,mixed,2,962314,1
4096,3,BA,B,mixed,3,826620,1
4096,3,BA,B,mixed,4,1211588,1
4096,3,BA,B,mixed,5,929645,1
4096,3,BA,B,mixed,6,1253691,1
4096,3,BA,B,mixed,7,686379,1
4096,3,BA,B,point,0,11297,0
4096,3,BA,B,point,1,5929,0
4096,3,BA,B,point,2,5278,1
4096,3,BA,B,point,3,5038,1
4096,3,BA,B,point,4,4547,1
4096,3,BA,B,point,5,5167,1
4096,3,BA,B,point,6,5768,1
4096,3,BA,B,point,7,5899,1
4096,3,BA,B,redo,0,869564,0
4096,3,BA,B,redo,1,670236,0
4096,3,BA,B,redo,2,829905,1
4096,3,BA,B,redo,3,650286,1
4096,3,BA,B,redo,4,794151,1
4096,3,BA,B,redo,5,911737,1
4096,3,BA,B,redo,6,667301,1
4096,3,BA,B,redo,7,847331,1
4096,3,BA,B,reopen,0,2130045,1
4096,3,BA,B,retry,0,17907,0
4096,3,BA,B,retry,1,19940,0
4096,3,BA,B,retry,2,17115,1
4096,3,BA,B,retry,3,16174,1
4096,3,BA,B,retry,4,17546,1
4096,3,BA,B,retry,5,15112,1
4096,3,BA,B,retry,6,67021,1
4096,3,BA,B,retry,7,16204,1
4096,3,BA,B,seed,0,78253949,1
4096,3,BA,B,top,0,349674,0
4096,3,BA,B,top,1,362143,0
4096,3,BA,B,top,2,332539,1
4096,3,BA,B,top,3,347181,1
4096,3,BA,B,top,4,335593,1
4096,3,BA,B,top,5,668613,1
4096,3,BA,B,top,6,2373020,1
4096,3,BA,B,top,7,386049,1
4096,3,BA,B,update,0,837717,0
4096,3,BA,B,update,1,724396,0
4096,3,BA,B,update,2,808703,1
4096,3,BA,B,update,3,811817,1
4096,3,BA,B,update,4,944076,1
4096,3,BA,B,update,5,710315,1
4096,3,BA,B,update,6,1501327,1
4096,3,BA,B,update,7,808443,1
4096,3,BA,B,watch_init,0,440060,1
4096,3,BA,A,delete,0,1068913,0
4096,3,BA,A,delete,1,1043105,0
4096,3,BA,A,delete,2,1224406,1
4096,3,BA,A,delete,3,1125158,1
4096,3,BA,A,delete,4,1030956,1
4096,3,BA,A,delete,5,990786,1
4096,3,BA,A,delete,6,1040881,1
4096,3,BA,A,delete,7,1024496,1
4096,3,BA,A,delta,33,284647,0
4096,3,BA,A,delta,34,26810,0
4096,3,BA,A,delta,35,69975,0
4096,3,BA,A,delta,36,27852,0
4096,3,BA,A,delta,37,28293,0
4096,3,BA,A,delta,38,47120,0
4096,3,BA,A,delta,39,27432,0
4096,3,BA,A,delta,40,24147,0
4096,3,BA,A,delta,41,35073,0
4096,3,BA,A,delta,42,26580,0
4096,3,BA,A,delta,43,25538,0
4096,3,BA,A,delta,44,26951,0
4096,3,BA,A,delta,45,26519,1
4096,3,BA,A,delta,46,25409,1
4096,3,BA,A,delta,47,34091,1
4096,3,BA,A,delta,48,26450,1
4096,3,BA,A,delta,49,26900,1
4096,3,BA,A,delta,50,26530,1
4096,3,BA,A,delta,51,27551,1
4096,3,BA,A,delta,52,25148,1
4096,3,BA,A,delta,53,33300,1
4096,3,BA,A,delta,54,26680,1
4096,3,BA,A,delta,55,26450,1
4096,3,BA,A,delta,56,26230,1
4096,3,BA,A,delta,57,25979,1
4096,3,BA,A,delta,58,23455,1
4096,3,BA,A,delta,59,33591,1
4096,3,BA,A,delta,60,44146,1
4096,3,BA,A,delta,61,26260,1
4096,3,BA,A,delta,62,26389,1
4096,3,BA,A,delta,63,26330,1
4096,3,BA,A,delta,64,22995,1
4096,3,BA,A,delta,65,35313,1
4096,3,BA,A,delta,66,25207,1
4096,3,BA,A,delta,67,25488,1
4096,3,BA,A,delta,68,26090,1
4096,3,BA,A,delta,69,48192,1
4096,3,BA,A,delta,70,23476,1
4096,3,BA,A,delta,71,33471,1
4096,3,BA,A,delta,72,25438,1
4096,3,BA,A,delta,73,25869,1
4096,3,BA,A,delta,74,25679,1
4096,3,BA,A,delta,75,26390,1
4096,3,BA,A,delta,76,25588,1
4096,3,BA,A,delta,77,33511,1
4096,3,BA,A,delta,78,26089,1
4096,3,BA,A,delta,79,25108,1
4096,3,BA,A,delta,80,25979,1
4096,3,BA,A,filter,0,438098,0
4096,3,BA,A,filter,1,366299,0
4096,3,BA,A,filter,2,358508,1
4096,3,BA,A,filter,3,486820,1
4096,3,BA,A,filter,4,373450,1
4096,3,BA,A,filter,5,411958,1
4096,3,BA,A,filter,6,349244,1
4096,3,BA,A,filter,7,364657,1
4096,3,BA,A,history,0,1120250,1
4096,3,BA,A,history_point,0,390126,1
4096,3,BA,A,insert,0,1405588,0
4096,3,BA,A,insert,1,1043986,0
4096,3,BA,A,insert,2,1156484,1
4096,3,BA,A,insert,3,1109735,1
4096,3,BA,A,insert,4,1082864,1
4096,3,BA,A,insert,5,1067061,1
4096,3,BA,A,insert,6,1005949,1
4096,3,BA,A,insert,7,1109454,1
4096,3,BA,A,inverse,0,1301362,0
4096,3,BA,A,inverse,1,979139,0
4096,3,BA,A,inverse,2,1251887,1
4096,3,BA,A,inverse,3,1139119,1
4096,3,BA,A,inverse,4,1076595,1
4096,3,BA,A,inverse,5,1035514,1
4096,3,BA,A,inverse,6,1136054,1
4096,3,BA,A,inverse,7,1028823,1
4096,3,BA,A,mixed,0,1445088,0
4096,3,BA,A,mixed,1,1150476,0
4096,3,BA,A,mixed,2,1243745,1
4096,3,BA,A,mixed,3,1206961,1
4096,3,BA,A,mixed,4,1137627,1
4096,3,BA,A,mixed,5,1130936,1
4096,3,BA,A,mixed,6,1332730,1
4096,3,BA,A,mixed,7,1117736,1
4096,3,BA,A,point,0,128622,0
4096,3,BA,A,point,1,24807,0
4096,3,BA,A,point,2,26550,1
4096,3,BA,A,point,3,25198,1
4096,3,BA,A,point,4,25618,1
4096,3,BA,A,point,5,25238,1
4096,3,BA,A,point,6,25098,1
4096,3,BA,A,point,7,24116,1
4096,3,BA,A,redo,0,1056805,0
4096,3,BA,A,redo,1,1085758,0
4096,3,BA,A,redo,2,1124296,1
4096,3,BA,A,redo,3,1167661,1
4096,3,BA,A,redo,4,1205208,1
4096,3,BA,A,redo,5,1167551,1
4096,3,BA,A,redo,6,1018829,1
4096,3,BA,A,redo,7,1344446,1
4096,3,BA,A,reopen,0,35366238,1
4096,3,BA,A,retry,0,26770,0
4096,3,BA,A,retry,1,24536,0
4096,3,BA,A,retry,2,25348,1
4096,3,BA,A,retry,3,24277,1
4096,3,BA,A,retry,4,27051,1
4096,3,BA,A,retry,5,25368,1
4096,3,BA,A,retry,6,24197,1
4096,3,BA,A,retry,7,30926,1
4096,3,BA,A,seed,0,135534570,1
4096,3,BA,A,top,0,459019,0
4096,3,BA,A,top,1,307571,0
4096,3,BA,A,top,2,315814,1
4096,3,BA,A,top,3,407391,1
4096,3,BA,A,top,4,293961,1
4096,3,BA,A,top,5,318217,1
4096,3,BA,A,top,6,292499,1
4096,3,BA,A,top,7,294682,1
4096,3,BA,A,update,0,1644737,0
4096,3,BA,A,update,1,929885,0
4096,3,BA,A,update,2,1013059,1
4096,3,BA,A,update,3,1029133,1
4096,3,BA,A,update,4,1054241,1
4096,3,BA,A,update,5,1140411,1
4096,3,BA,A,update,6,1161031,1
4096,3,BA,A,update,7,1864356,1
4096,3,BA,A,watch_init,0,3216475,1
```
### c1703-sqlite/gamma
```csv
run,op,cycle,ns
n4096-p0-cfmd,seed,-1,58988887
n4096-p0-cfmd,join,0,4348453
n4096-p0-cfmd,anti,0,1773680
n4096-p0-cfmd,mixed,0,1280761
n4096-p0-cfmd,join,1,3442824
n4096-p0-cfmd,anti,1,1571608
n4096-p0-cfmd,mixed,1,1200321
n4096-p0-cfmd,join,2,3381663
n4096-p0-cfmd,anti,2,1552318
n4096-p0-cfmd,mixed,2,1428693
n4096-p0-cfmd,join,3,3503876
n4096-p0-cfmd,anti,3,1593751
n4096-p0-cfmd,mixed,3,1197386
n4096-p0-cfmd,join,4,3350205
n4096-p0-cfmd,anti,4,1534692
n4096-p0-cfmd,mixed,4,1185128
n4096-p0-cfmd,join,5,3296374
n4096-p0-cfmd,anti,5,1541852
n4096-p0-cfmd,mixed,5,1028052
n4096-p0-cfmd,join,6,3327391
n4096-p0-cfmd,anti,6,1771307
n4096-p0-cfmd,mixed,6,1332800
n4096-p0-cfmd,join,7,3513450
n4096-p0-cfmd,anti,7,1560361
n4096-p0-cfmd,mixed,7,1174622
n4096-p0-cfmd,reopen,-1,21435803
n4096-p0-cfmd,left,-1,687001
n4096-p0-cfmd,right,-1,215524
n4096-p0-cfmd,final_join,-1,3009925
n4096-p0-cfmd,final_anti,-1,1476945
n4096-p0-cfmd,history_admit,-1,120140
n4096-p0-cfmd,history_left,-1,644026
n4096-p0-cfmd,history_right,-1,245338
n4096-p0-cfmd,history_join,-1,3084447
n4096-p0-cfmd,history_anti,-1,1680481
n4096-p0-cfmd,receipts,-1,29815
n4096-p0-sqlite,seed,-1,55678842
n4096-p0-sqlite,join,0,2279339
n4096-p0-sqlite,anti,0,1258067
n4096-p0-sqlite,mixed,0,661863
n4096-p0-sqlite,join,1,2134392
n4096-p0-sqlite,anti,1,1146049
n4096-p0-sqlite,mixed,1,646761
n4096-p0-sqlite,join,2,2051618
n4096-p0-sqlite,anti,2,1160180
n4096-p0-sqlite,mixed,2,649214
n4096-p0-sqlite,join,3,2064938
n4096-p0-sqlite,anti,3,1235103
n4096-p0-sqlite,mixed,3,832679
n4096-p0-sqlite,join,4,2135363
n4096-p0-sqlite,anti,4,1130626
n4096-p0-sqlite,mixed,4,774833
n4096-p0-sqlite,join,5,2066620
n4096-p0-sqlite,anti,5,1128753
n4096-p0-sqlite,mixed,5,724357
n4096-p0-sqlite,join,6,2056815
n4096-p0-sqlite,anti,6,1126470
n4096-p0-sqlite,mixed,6,751897
n4096-p0-sqlite,join,7,2029674
n4096-p0-sqlite,anti,7,1156735
n4096-p0-sqlite,mixed,7,822314
n4096-p0-sqlite,reopen,-1,1231467
n4096-p0-sqlite,left,-1,511958
n4096-p0-sqlite,right,-1,192439
n4096-p0-sqlite,final_join,-1,2207511
n4096-p0-sqlite,final_anti,-1,1324817
n4096-p0-sqlite,history_admit,-1,3726519
n4096-p0-sqlite,history_left,-1,926320
n4096-p0-sqlite,history_right,-1,298327
n4096-p0-sqlite,history_join,-1,2200141
n4096-p0-sqlite,history_anti,-1,1134432
n4096-p0-sqlite,receipts,-1,18708
n4096-p1-cfmd,seed,-1,69034897
n4096-p1-cfmd,join,0,3970246
n4096-p1-cfmd,anti,0,1560050
n4096-p1-cfmd,mixed,0,1516665
n4096-p1-cfmd,join,1,3595834
n4096-p1-cfmd,anti,1,1598237
n4096-p1-cfmd,mixed,1,1501312
n4096-p1-cfmd,join,2,3378217
n4096-p1-cfmd,anti,2,1520912
n4096-p1-cfmd,mixed,2,3555634
n4096-p1-cfmd,join,3,3544887
n4096-p1-cfmd,anti,3,1629694
n4096-p1-cfmd,mixed,3,1318988
n4096-p1-cfmd,join,4,3557016
n4096-p1-cfmd,anti,4,1629525
n4096-p1-cfmd,mixed,4,1186109
n4096-p1-cfmd,join,5,3346860
n4096-p1-cfmd,anti,5,1645208
n4096-p1-cfmd,mixed,5,1276865
n4096-p1-cfmd,join,6,3534832
n4096-p1-cfmd,anti,6,1571727
n4096-p1-cfmd,mixed,6,1226750
n4096-p1-cfmd,join,7,3526540
n4096-p1-cfmd,anti,7,1521021
n4096-p1-cfmd,mixed,7,1315202
n4096-p1-cfmd,reopen,-1,20927521
n4096-p1-cfmd,left,-1,571858
n4096-p1-cfmd,right,-1,218798
n4096-p1-cfmd,final_join,-1,2980631
n4096-p1-cfmd,final_anti,-1,1602985
n4096-p1-cfmd,history_admit,-1,105408
n4096-p1-cfmd,history_left,-1,698187
n4096-p1-cfmd,history_right,-1,279700
n4096-p1-cfmd,history_join,-1,3186690
n4096-p1-cfmd,history_anti,-1,1658508
n4096-p1-cfmd,receipts,-1,29695
n4096-p1-sqlite,seed,-1,56006809
n4096-p1-sqlite,join,0,2304196
n4096-p1-sqlite,anti,0,1231246
n4096-p1-sqlite,mixed,0,689785
n4096-p1-sqlite,join,1,2140090
n4096-p1-sqlite,anti,1,1136385
n4096-p1-sqlite,mixed,1,674932
n4096-p1-sqlite,join,2,2089063
n4096-p1-sqlite,anti,2,1133390
n4096-p1-sqlite,mixed,2,682954
n4096-p1-sqlite,join,3,2094311
n4096-p1-sqlite,anti,3,1131337
n4096-p1-sqlite,mixed,3,663375
n4096-p1-sqlite,join,4,2014682
n4096-p1-sqlite,anti,4,1156816
n4096-p1-sqlite,mixed,4,707791
n4096-p1-sqlite,join,5,2177296
n4096-p1-sqlite,anti,5,1160651
n4096-p1-sqlite,mixed,5,774212
n4096-p1-sqlite,join,6,2038878
n4096-p1-sqlite,anti,6,1310676
n4096-p1-sqlite,mixed,6,913340
n4096-p1-sqlite,join,7,2046900
n4096-p1-sqlite,anti,7,1153951
n4096-p1-sqlite,mixed,7,1050736
n4096-p1-sqlite,reopen,-1,1365068
n4096-p1-sqlite,left,-1,500831
n4096-p1-sqlite,right,-1,180941
n4096-p1-sqlite,final_join,-1,2088853
n4096-p1-sqlite,final_anti,-1,1262464
n4096-p1-sqlite,history_admit,-1,3519519
n4096-p1-sqlite,history_left,-1,1258578
n4096-p1-sqlite,history_right,-1,298047
n4096-p1-sqlite,history_join,-1,2074302
n4096-p1-sqlite,history_anti,-1,1208854
n4096-p1-sqlite,receipts,-1,22714
n4096-p2-cfmd,seed,-1,58397305
n4096-p2-cfmd,join,0,3797106
n4096-p2-cfmd,anti,0,1837135
n4096-p2-cfmd,mixed,0,1236304
n4096-p2-cfmd,join,1,3279780
n4096-p2-cfmd,anti,1,1609895
n4096-p2-cfmd,mixed,1,1057507
n4096-p2-cfmd,join,2,3235663
n4096-p2-cfmd,anti,2,1569314
n4096-p2-cfmd,mixed,2,1268322
n4096-p2-cfmd,join,3,3308583
n4096-p2-cfmd,anti,3,1529775
n4096-p2-cfmd,mixed,3,1174762
n4096-p2-cfmd,join,4,3711016
n4096-p2-cfmd,anti,4,1549494
n4096-p2-cfmd,mixed,4,1326179
n4096-p2-cfmd,join,5,3371137
n4096-p2-cfmd,anti,5,1583214
n4096-p2-cfmd,mixed,5,1087071
n4096-p2-cfmd,join,6,3333239
n4096-p2-cfmd,anti,6,1551447
n4096-p2-cfmd,mixed,6,1136865
n4096-p2-cfmd,join,7,3464787
n4096-p2-cfmd,anti,7,1765068
n4096-p2-cfmd,mixed,7,1157497
n4096-p2-cfmd,reopen,-1,20934752
n4096-p2-cfmd,left,-1,563205
n4096-p2-cfmd,right,-1,211988
n4096-p2-cfmd,final_join,-1,2867891
n4096-p2-cfmd,final_anti,-1,1510846
n4096-p2-cfmd,history_admit,-1,96685
n4096-p2-cfmd,history_left,-1,660280
n4096-p2-cfmd,history_right,-1,296155
n4096-p2-cfmd,history_join,-1,3031317
n4096-p2-cfmd,history_anti,-1,1635413
n4096-p2-cfmd,receipts,-1,31287
n4096-p2-sqlite,seed,-1,58429879
n4096-p2-sqlite,join,0,2379219
n4096-p2-sqlite,anti,0,1162945
n4096-p2-sqlite,mixed,0,780230
n4096-p2-sqlite,join,1,2204567
n4096-p2-sqlite,anti,1,1268583
n4096-p2-sqlite,mixed,1,792869
n4096-p2-sqlite,join,2,2073219
n4096-p2-sqlite,anti,2,4214972
n4096-p2-sqlite,mixed,2,1694241
n4096-p2-sqlite,join,3,3248583
n4096-p2-sqlite,anti,3,1788012
n4096-p2-sqlite,mixed,3,1465638
n4096-p2-sqlite,join,4,4699569
n4096-p2-sqlite,anti,4,2024577
n4096-p2-sqlite,mixed,4,1421222
n4096-p2-sqlite,join,5,4116945
n4096-p2-sqlite,anti,5,1921543
n4096-p2-sqlite,mixed,5,1467611
n4096-p2-sqlite,join,6,3969544
n4096-p2-sqlite,anti,6,1625709
n4096-p2-sqlite,mixed,6,1212218
n4096-p2-sqlite,join,7,3042464
n4096-p2-sqlite,anti,7,1999209
n4096-p2-sqlite,mixed,7,1764637
n4096-p2-sqlite,reopen,-1,14163055
n4096-p2-sqlite,left,-1,1228673
n4096-p2-sqlite,right,-1,306740
n4096-p2-sqlite,final_join,-1,3795463
n4096-p2-sqlite,final_anti,-1,1763225
n4096-p2-sqlite,history_admit,-1,18166680
n4096-p2-sqlite,history_left,-1,5366499
n4096-p2-sqlite,history_right,-1,994562
n4096-p2-sqlite,history_join,-1,4185127
n4096-p2-sqlite,history_anti,-1,1973661
n4096-p2-sqlite,receipts,-1,328402
n4096-p3-cfmd,seed,-1,66999559
n4096-p3-cfmd,join,0,8975644
n4096-p3-cfmd,anti,0,1738708
n4096-p3-cfmd,mixed,0,1516144
n4096-p3-cfmd,join,1,3695022
n4096-p3-cfmd,anti,1,1648032
n4096-p3-cfmd,mixed,1,1267391
n4096-p3-cfmd,join,2,3522223
n4096-p3-cfmd,anti,2,1629054
n4096-p3-cfmd,mixed,2,1248503
n4096-p3-cfmd,join,3,3487400
n4096-p3-cfmd,anti,3,1608853
n4096-p3-cfmd,mixed,3,1352779
n4096-p3-cfmd,join,4,3641321
n4096-p3-cfmd,anti,4,1614392
n4096-p3-cfmd,mixed,4,1302404
n4096-p3-cfmd,join,5,3517586
n4096-p3-cfmd,anti,5,1705809
n4096-p3-cfmd,mixed,5,1178868
n4096-p3-cfmd,join,6,3504666
n4096-p3-cfmd,anti,6,1587201
n4096-p3-cfmd,mixed,6,1254382
n4096-p3-cfmd,join,7,3480331
n4096-p3-cfmd,anti,7,1635593
n4096-p3-cfmd,mixed,7,1216595
n4096-p3-cfmd,reopen,-1,21041312
n4096-p3-cfmd,left,-1,564407
n4096-p3-cfmd,right,-1,212999
n4096-p3-cfmd,final_join,-1,2972118
n4096-p3-cfmd,final_anti,-1,1558989
n4096-p3-cfmd,history_admit,-1,97357
n4096-p3-cfmd,history_left,-1,683004
n4096-p3-cfmd,history_right,-1,267151
n4096-p3-cfmd,history_join,-1,3294582
n4096-p3-cfmd,history_anti,-1,1747741
n4096-p3-cfmd,receipts,-1,35153
n4096-p3-sqlite,seed,-1,60750645
n4096-p3-sqlite,join,0,2991638
n4096-p3-sqlite,anti,0,1213400
n4096-p3-sqlite,mixed,0,693851
n4096-p3-sqlite,join,1,2170155
n4096-p3-sqlite,anti,1,1127351
n4096-p3-sqlite,mixed,1,708002
n4096-p3-sqlite,join,2,2185097
n4096-p3-sqlite,anti,2,1125608
n4096-p3-sqlite,mixed,2,677306
n4096-p3-sqlite,join,3,2125899
n4096-p3-sqlite,anti,3,1143606
n4096-p3-sqlite,mixed,3,614401
n4096-p3-sqlite,join,4,2085108
n4096-p3-sqlite,anti,4,1144818
n4096-p3-sqlite,mixed,4,832409
n4096-p3-sqlite,join,5,2176594
n4096-p3-sqlite,anti,5,1307471
n4096-p3-sqlite,mixed,5,900590
n4096-p3-sqlite,join,6,2127281
n4096-p3-sqlite,anti,6,1156545
n4096-p3-sqlite,mixed,6,663825
n4096-p3-sqlite,join,7,2083856
n4096-p3-sqlite,anti,7,1121813
n4096-p3-sqlite,mixed,7,700280
n4096-p3-sqlite,reopen,-1,1314271
n4096-p3-sqlite,left,-1,505478
n4096-p3-sqlite,right,-1,182103
n4096-p3-sqlite,final_join,-1,2199710
n4096-p3-sqlite,final_anti,-1,1144917
n4096-p3-sqlite,history_admit,-1,3643555
n4096-p3-sqlite,history_left,-1,1204446
n4096-p3-sqlite,history_right,-1,387141
n4096-p3-sqlite,history_join,-1,2130736
n4096-p3-sqlite,history_anti,-1,1167061
n4096-p3-sqlite,receipts,-1,23655
```
### c1703-previous/scalar
SHA256 d47ef1a801f029cbb4ae09a81f754840207a693520e7a622c992fe25d4e3ea4a
```csv
n,pair,order,engine,op,cycle,ns,included
4096,0,AB,A,delete,0,982036,0
4096,0,AB,A,delete,1,1036118,0
4096,0,AB,A,delete,2,1037329,1
4096,0,AB,A,delete,3,1046503,1
4096,0,AB,A,delete,4,997810,1
4096,0,AB,A,delete,5,986423,1
4096,0,AB,A,delete,6,893553,1
4096,0,AB,A,delete,7,1115587,1
4096,0,AB,A,delta,33,101692,0
4096,0,AB,A,delta,34,28683,0
4096,0,AB,A,delta,35,40140,0
4096,0,AB,A,delta,36,31257,0
4096,0,AB,A,delta,37,30225,0
4096,0,AB,A,delta,38,30757,0
4096,0,AB,A,delta,39,31017,0
4096,0,AB,A,delta,40,27742,0
4096,0,AB,A,delta,41,39760,0
4096,0,AB,A,delta,42,30036,0
4096,0,AB,A,delta,43,30165,0
4096,0,AB,A,delta,44,31487,0
4096,0,AB,A,delta,45,29434,1
4096,0,AB,A,delta,46,28152,1
4096,0,AB,A,delta,47,37817,1
4096,0,AB,A,delta,48,29234,1
4096,0,AB,A,delta,49,30165,1
4096,0,AB,A,delta,50,28833,1
4096,0,AB,A,delta,51,31017,1
4096,0,AB,A,delta,52,28914,1
4096,0,AB,A,delta,53,37045,1
4096,0,AB,A,delta,54,29535,1
4096,0,AB,A,delta,55,29264,1
4096,0,AB,A,delta,56,29644,1
4096,0,AB,A,delta,57,29805,1
4096,0,AB,A,delta,58,27181,1
4096,0,AB,A,delta,59,37276,1
4096,0,AB,A,delta,60,28894,1
4096,0,AB,A,delta,61,29184,1
4096,0,AB,A,delta,62,30406,1
4096,0,AB,A,delta,63,29875,1
4096,0,AB,A,delta,64,25909,1
4096,0,AB,A,delta,65,33921,1
4096,0,AB,A,delta,66,24837,1
4096,0,AB,A,delta,67,25759,1
4096,0,AB,A,delta,68,25378,1
4096,0,AB,A,delta,69,25318,1
4096,0,AB,A,delta,70,23846,1
4096,0,AB,A,delta,71,31748,1
4096,0,AB,A,delta,72,25198,1
4096,0,AB,A,delta,73,25628,1
4096,0,AB,A,delta,74,27702,1
4096,0,AB,A,delta,75,26389,1
4096,0,AB,A,delta,76,23936,1
4096,0,AB,A,delta,77,34111,1
4096,0,AB,A,delta,78,25308,1
4096,0,AB,A,delta,79,26060,1
4096,0,AB,A,delta,80,27922,1
4096,0,AB,A,filter,0,390115,0
4096,0,AB,A,filter,1,368945,0
4096,0,AB,A,filter,2,366862,1
4096,0,AB,A,filter,3,350567,1
4096,0,AB,A,filter,4,402935,1
4096,0,AB,A,filter,5,404418,1
4096,0,AB,A,filter,6,346351,1
4096,0,AB,A,filter,7,367162,1
4096,0,AB,A,history,0,819792,1
4096,0,AB,A,history_point,0,294823,1
4096,0,AB,A,insert,0,1169084,0
4096,0,AB,A,insert,1,1079733,0
4096,0,AB,A,insert,2,1114315,1
4096,0,AB,A,insert,3,1125992,1
4096,0,AB,A,insert,4,1172533,1
4096,0,AB,A,insert,5,1050890,1
4096,0,AB,A,insert,6,1044690,1
4096,0,AB,A,insert,7,1085381,1
4096,0,AB,A,inverse,0,1113343,0
4096,0,AB,A,inverse,1,1099242,0
4096,0,AB,A,inverse,2,1164110,1
4096,0,AB,A,inverse,3,1052201,1
4096,0,AB,A,inverse,4,1067134,1
4096,0,AB,A,inverse,5,959432,1
4096,0,AB,A,inverse,6,978430,1
4096,0,AB,A,inverse,7,1116459,1
4096,0,AB,A,mixed,0,1259372,0
4096,0,AB,A,mixed,1,1386173,0
4096,0,AB,A,mixed,2,1142537,1
4096,0,AB,A,mixed,3,1160975,1
4096,0,AB,A,mixed,4,1209979,1
4096,0,AB,A,mixed,5,1144601,1
4096,0,AB,A,mixed,6,1011801,1
4096,0,AB,A,mixed,7,1112502,1
4096,0,AB,A,point,0,31547,0
4096,0,AB,A,point,1,29645,0
4096,0,AB,A,point,2,30977,1
4096,0,AB,A,point,3,35824,1
4096,0,AB,A,point,4,31618,1
4096,0,AB,A,point,5,25539,1
4096,0,AB,A,point,6,26159,1
4096,0,AB,A,point,7,25157,1
4096,0,AB,A,redo,0,1134025,0
4096,0,AB,A,redo,1,1148897,0
4096,0,AB,A,redo,2,1084601,1
4096,0,AB,A,redo,3,1068375,1
4096,0,AB,A,redo,4,1054015,1
4096,0,AB,A,redo,5,1044751,1
4096,0,AB,A,redo,6,1134806,1
4096,0,AB,A,redo,7,1022046,1
4096,0,AB,A,reopen,0,31812654,1
4096,0,AB,A,retry,0,27672,0
4096,0,AB,A,retry,1,27491,0
4096,0,AB,A,retry,2,26459,1
4096,0,AB,A,retry,3,26671,1
4096,0,AB,A,retry,4,26960,1
4096,0,AB,A,retry,5,156695,1
4096,0,AB,A,retry,6,23996,1
4096,0,AB,A,retry,7,24407,1
4096,0,AB,A,seed,0,99604315,1
4096,0,AB,A,top,0,301642,0
4096,0,AB,A,top,1,298148,0
4096,0,AB,A,top,2,320581,1
4096,0,AB,A,top,3,294623,1
4096,0,AB,A,top,4,294723,1
4096,0,AB,A,top,5,295555,1
4096,0,AB,A,top,6,313331,1
4096,0,AB,A,top,7,317777,1
4096,0,AB,A,update,0,1225749,0
4096,0,AB,A,update,1,1070610,0
4096,0,AB,A,update,2,1132532,1
4096,0,AB,A,update,3,981745,1
4096,0,AB,A,update,4,1085561,1
4096,0,AB,A,update,5,1236319,1
4096,0,AB,A,update,6,1093894,1
4096,0,AB,A,update,7,1014155,1
4096,0,AB,A,watch_init,0,4371156,1
4096,0,AB,B,delete,0,1089728,0
4096,0,AB,B,delete,1,953252,0
4096,0,AB,B,delete,2,1181596,1
4096,0,AB,B,delete,3,1208191,1
4096,0,AB,B,delete,4,949597,1
4096,0,AB,B,delete,5,932442,1
4096,0,AB,B,delete,6,984530,1
4096,0,AB,B,delete,7,1016518,1
4096,0,AB,B,delta,33,41343,0
4096,0,AB,B,delta,34,22804,0
4096,0,AB,B,delta,35,32699,0
4096,0,AB,B,delta,36,27261,0
4096,0,AB,B,delta,37,26299,0
4096,0,AB,B,delta,38,138628,0
4096,0,AB,B,delta,39,104898,0
4096,0,AB,B,delta,40,22543,0
4096,0,AB,B,delta,41,33020,0
4096,0,AB,B,delta,42,25248,0
4096,0,AB,B,delta,43,25738,0
4096,0,AB,B,delta,44,26019,0
4096,0,AB,B,delta,45,25598,1
4096,0,AB,B,delta,46,23355,1
4096,0,AB,B,delta,47,34442,1
4096,0,AB,B,delta,48,25829,1
4096,0,AB,B,delta,49,27431,1
4096,0,AB,B,delta,50,25939,1
4096,0,AB,B,delta,51,26349,1
4096,0,AB,B,delta,52,23926,1
4096,0,AB,B,delta,53,34101,1
4096,0,AB,B,delta,54,27090,1
4096,0,AB,B,delta,55,26931,1
4096,0,AB,B,delta,56,27361,1
4096,0,AB,B,delta,57,25969,1
4096,0,AB,B,delta,58,22904,1
4096,0,AB,B,delta,59,32158,1
4096,0,AB,B,delta,60,24968,1
4096,0,AB,B,delta,61,24456,1
4096,0,AB,B,delta,62,25058,1
4096,0,AB,B,delta,63,25729,1
4096,0,AB,B,delta,64,40841,1
4096,0,AB,B,delta,65,31027,1
4096,0,AB,B,delta,66,24066,1
4096,0,AB,B,delta,67,24717,1
4096,0,AB,B,delta,68,25258,1
4096,0,AB,B,delta,69,25358,1
4096,0,AB,B,delta,70,22644,1
4096,0,AB,B,delta,71,33300,1
4096,0,AB,B,delta,72,23856,1
4096,0,AB,B,delta,73,43185,1
4096,0,AB,B,delta,74,24667,1
4096,0,AB,B,delta,75,47031,1
4096,0,AB,B,delta,76,22544,1
4096,0,AB,B,delta,77,31798,1
4096,0,AB,B,delta,78,24948,1
4096,0,AB,B,delta,79,24747,1
4096,0,AB,B,delta,80,24457,1
4096,0,AB,B,filter,0,397588,0
4096,0,AB,B,filter,1,353561,0
4096,0,AB,B,filter,2,388044,1
4096,0,AB,B,filter,3,355464,1
4096,0,AB,B,filter,4,353131,1
4096,0,AB,B,filter,5,346811,1
4096,0,AB,B,filter,6,425750,1
4096,0,AB,B,filter,7,345650,1
4096,0,AB,B,history,0,770117,1
4096,0,AB,B,history_point,0,229425,1
4096,0,AB,B,insert,0,1195397,0
4096,0,AB,B,insert,1,1053854,0
4096,0,AB,B,insert,2,1067174,1
4096,0,AB,B,insert,3,1250219,1
4096,0,AB,B,insert,4,1106694,1
4096,0,AB,B,insert,5,987935,1
4096,0,AB,B,insert,6,1079873,1
4096,0,AB,B,insert,7,1013283,1
4096,0,AB,B,inverse,0,1417951,0
4096,0,AB,B,inverse,1,1056708,0
4096,0,AB,B,inverse,2,1316599,1
4096,0,AB,B,inverse,3,1301551,1
4096,0,AB,B,inverse,4,1060764,1
4096,0,AB,B,inverse,5,962286,1
4096,0,AB,B,inverse,6,1103529,1
4096,0,AB,B,inverse,7,1052862,1
4096,0,AB,B,mixed,0,1182658,0
4096,0,AB,B,mixed,1,1197841,0
4096,0,AB,B,mixed,2,1605964,1
4096,0,AB,B,mixed,3,1525974,1
4096,0,AB,B,mixed,4,1077229,1
4096,0,AB,B,mixed,5,1032973,1
4096,0,AB,B,mixed,6,1344250,1
4096,0,AB,B,mixed,7,1213755,1
4096,0,AB,B,point,0,24737,0
4096,0,AB,B,point,1,15323,0
4096,0,AB,B,point,2,21131,1
4096,0,AB,B,point,3,20130,1
4096,0,AB,B,point,4,21892,1
4096,0,AB,B,point,5,26409,1
4096,0,AB,B,point,6,21171,1
4096,0,AB,B,point,7,28002,1
4096,0,AB,B,redo,0,1122457,0
4096,0,AB,B,redo,1,1090259,0
4096,0,AB,B,redo,2,1265101,1
4096,0,AB,B,redo,3,1255867,1
4096,0,AB,B,redo,4,1106813,1
4096,0,AB,B,redo,5,1152782,1
4096,0,AB,B,redo,6,1018661,1
4096,0,AB,B,redo,7,1096928,1
4096,0,AB,B,reopen,0,31562668,1
4096,0,AB,B,retry,0,24596,0
4096,0,AB,B,retry,1,23886,0
4096,0,AB,B,retry,2,23845,1
4096,0,AB,B,retry,3,24436,1
4096,0,AB,B,retry,4,24907,1
4096,0,AB,B,retry,5,22164,1
4096,0,AB,B,retry,6,22674,1
4096,0,AB,B,retry,7,40070,1
4096,0,AB,B,seed,0,102172474,1
4096,0,AB,B,top,0,301272,0
4096,0,AB,B,top,1,353231,0
4096,0,AB,B,top,2,296786,1
4096,0,AB,B,top,3,306321,1
4096,0,AB,B,top,4,360472,1
4096,0,AB,B,top,5,294393,1
4096,0,AB,B,top,6,384378,1
4096,0,AB,B,top,7,294523,1
4096,0,AB,B,update,0,1163809,0
4096,0,AB,B,update,1,1040765,0
4096,0,AB,B,update,2,1075146,1
4096,0,AB,B,update,3,1173624,1
4096,0,AB,B,update,4,1089157,1
4096,0,AB,B,update,5,980273,1
4096,0,AB,B,update,6,923859,1
4096,0,AB,B,update,7,1012782,1
4096,0,AB,B,watch_init,0,2191453,1
4096,1,BA,B,delete,0,1032772,0
4096,1,BA,B,delete,1,920974,0
4096,1,BA,B,delete,2,1285091,1
4096,1,BA,B,delete,3,1256298,1
4096,1,BA,B,delete,4,1246814,1
4096,1,BA,B,delete,5,1219363,1
4096,1,BA,B,delete,6,1188637,1
4096,1,BA,B,delete,7,1272443,1
4096,1,BA,B,delta,33,39649,0
4096,1,BA,B,delta,34,22033,0
4096,1,BA,B,delta,35,32669,0
4096,1,BA,B,delta,36,42313,0
4096,1,BA,B,delta,37,26149,0
4096,1,BA,B,delta,38,31837,0
4096,1,BA,B,delta,39,26059,0
4096,1,BA,B,delta,40,22443,0
4096,1,BA,B,delta,41,32960,0
4096,1,BA,B,delta,42,24978,0
4096,1,BA,B,delta,43,26540,0
4096,1,BA,B,delta,44,26460,0
4096,1,BA,B,delta,45,26139,1
4096,1,BA,B,delta,46,23706,1
4096,1,BA,B,delta,47,35273,1
4096,1,BA,B,delta,48,27301,1
4096,1,BA,B,delta,49,25308,1
4096,1,BA,B,delta,50,26109,1
4096,1,BA,B,delta,51,26019,1
4096,1,BA,B,delta,52,24327,1
4096,1,BA,B,delta,53,33059,1
4096,1,BA,B,delta,54,52789,1
4096,1,BA,B,delta,55,26520,1
4096,1,BA,B,delta,56,26279,1
4096,1,BA,B,delta,57,25609,1
4096,1,BA,B,delta,58,22854,1
4096,1,BA,B,delta,59,32449,1
4096,1,BA,B,delta,60,25698,1
4096,1,BA,B,delta,61,25789,1
4096,1,BA,B,delta,62,25759,1
4096,1,BA,B,delta,63,25568,1
4096,1,BA,B,delta,64,22464,1
4096,1,BA,B,delta,65,33069,1
4096,1,BA,B,delta,66,24357,1
4096,1,BA,B,delta,67,25248,1
4096,1,BA,B,delta,68,25749,1
4096,1,BA,B,delta,69,26479,1
4096,1,BA,B,delta,70,23936,1
4096,1,BA,B,delta,71,32379,1
4096,1,BA,B,delta,72,25077,1
4096,1,BA,B,delta,73,25468,1
4096,1,BA,B,delta,74,26049,1
4096,1,BA,B,delta,75,26149,1
4096,1,BA,B,delta,76,23065,1
4096,1,BA,B,delta,77,32158,1
4096,1,BA,B,delta,78,25499,1
4096,1,BA,B,delta,79,26100,1
4096,1,BA,B,delta,80,25729,1
4096,1,BA,B,filter,0,336886,0
4096,1,BA,B,filter,1,394462,0
4096,1,BA,B,filter,2,351558,1
4096,1,BA,B,filter,3,410997,1
4096,1,BA,B,filter,4,398679,1
4096,1,BA,B,filter,5,349135,1
4096,1,BA,B,filter,6,366251,1
4096,1,BA,B,filter,7,343907,1
4096,1,BA,B,history,0,729016,1
4096,1,BA,B,history_point,0,221903,1
4096,1,BA,B,insert,0,1235907,0
4096,1,BA,B,insert,1,1076838,0
4096,1,BA,B,insert,2,1451081,1
4096,1,BA,B,insert,3,1290339,1
4096,1,BA,B,insert,4,1396799,1
4096,1,BA,B,insert,5,1338241,1
4096,1,BA,B,insert,6,1296689,1
4096,1,BA,B,insert,7,1281446,1
4096,1,BA,B,inverse,0,1253575,0
4096,1,BA,B,inverse,1,1109127,0
4096,1,BA,B,inverse,2,1370209,1
4096,1,BA,B,inverse,3,1484190,1
4096,1,BA,B,inverse,4,1266253,1
4096,1,BA,B,inverse,5,1156489,1
4096,1,BA,B,inverse,6,1244080,1
4096,1,BA,B,inverse,7,1271672,1
4096,1,BA,B,mixed,0,1161565,0
4096,1,BA,B,mixed,1,1072642,0
4096,1,BA,B,mixed,2,1410730,1
4096,1,BA,B,mixed,3,1390370,1
4096,1,BA,B,mixed,4,1376419,1
4096,1,BA,B,mixed,5,1443730,1
4096,1,BA,B,mixed,6,1519674,1
4096,1,BA,B,mixed,7,1394386,1
4096,1,BA,B,point,0,25378,0
4096,1,BA,B,point,1,66790,0
4096,1,BA,B,point,2,26109,1
4096,1,BA,B,point,3,14391,1
4096,1,BA,B,point,4,24456,1
4096,1,BA,B,point,5,20541,1
4096,1,BA,B,point,6,21472,1
4096,1,BA,B,point,7,26109,1
4096,1,BA,B,redo,0,1226434,0
4096,1,BA,B,redo,1,1432694,0
4096,1,BA,B,redo,2,1253404,1
4096,1,BA,B,redo,3,1339363,1
4096,1,BA,B,redo,4,1367945,1
4096,1,BA,B,redo,5,1433504,1
4096,1,BA,B,redo,6,1348377,1
4096,1,BA,B,redo,7,1542439,1
4096,1,BA,B,reopen,0,31145271,1
4096,1,BA,B,retry,0,24797,0
4096,1,BA,B,retry,1,24036,0
4096,1,BA,B,retry,2,50627,1
4096,1,BA,B,retry,3,23956,1
4096,1,BA,B,retry,4,24417,1
4096,1,BA,B,retry,5,23946,1
4096,1,BA,B,retry,6,23805,1
4096,1,BA,B,retry,7,24187,1
4096,1,BA,B,seed,0,101247874,1
4096,1,BA,B,top,0,306401,0
4096,1,BA,B,top,1,300672,0
4096,1,BA,B,top,2,338769,1
4096,1,BA,B,top,3,297497,1
4096,1,BA,B,top,4,369756,1
4096,1,BA,B,top,5,326210,1
4096,1,BA,B,top,6,355605,1
4096,1,BA,B,top,7,339770,1
4096,1,BA,B,update,0,1046542,0
4096,1,BA,B,update,1,944620,0
4096,1,BA,B,update,2,1194886,1
4096,1,BA,B,update,3,1350651,1
4096,1,BA,B,update,4,1357410,1
4096,1,BA,B,update,5,1314766,1
4096,1,BA,B,update,6,1185192,1
4096,1,BA,B,update,7,1181786,1
4096,1,BA,B,watch_init,0,2074408,1
4096,1,BA,A,delete,0,1038151,0
4096,1,BA,A,delete,1,1312292,0
4096,1,BA,A,delete,2,1116678,1
4096,1,BA,A,delete,3,968045,1
4096,1,BA,A,delete,4,907664,1
4096,1,BA,A,delete,5,932982,1
4096,1,BA,A,delete,6,921364,1
4096,1,BA,A,delete,7,1040624,1
4096,1,BA,A,delta,33,44186,0
4096,1,BA,A,delta,34,24927,0
4096,1,BA,A,delta,35,34512,0
4096,1,BA,A,delta,36,28503,0
4096,1,BA,A,delta,37,26810,0
4096,1,BA,A,delta,38,27281,0
4096,1,BA,A,delta,39,27552,0
4096,1,BA,A,delta,40,25107,0
4096,1,BA,A,delta,41,40992,0
4096,1,BA,A,delta,42,26510,0
4096,1,BA,A,delta,43,27952,0
4096,1,BA,A,delta,44,26981,0
4096,1,BA,A,delta,45,26440,1
4096,1,BA,A,delta,46,23125,1
4096,1,BA,A,delta,47,32609,1
4096,1,BA,A,delta,48,25548,1
4096,1,BA,A,delta,49,26129,1
4096,1,BA,A,delta,50,26470,1
4096,1,BA,A,delta,51,25428,1
4096,1,BA,A,delta,52,25628,1
4096,1,BA,A,delta,53,32919,1
4096,1,BA,A,delta,54,26289,1
4096,1,BA,A,delta,55,25669,1
4096,1,BA,A,delta,56,26009,1
4096,1,BA,A,delta,57,25919,1
4096,1,BA,A,delta,58,22734,1
4096,1,BA,A,delta,59,48473,1
4096,1,BA,A,delta,60,24487,1
4096,1,BA,A,delta,61,25639,1
4096,1,BA,A,delta,62,31417,1
4096,1,BA,A,delta,63,27741,1
4096,1,BA,A,delta,64,23465,1
4096,1,BA,A,delta,65,32910,1
4096,1,BA,A,delta,66,26680,1
4096,1,BA,A,delta,67,26079,1
4096,1,BA,A,delta,68,25449,1
4096,1,BA,A,delta,69,25548,1
4096,1,BA,A,delta,70,23486,1
4096,1,BA,A,delta,71,34973,1
4096,1,BA,A,delta,72,73150,1
4096,1,BA,A,delta,73,26580,1
4096,1,BA,A,delta,74,28062,1
4096,1,BA,A,delta,75,26449,1
4096,1,BA,A,delta,76,24437,1
4096,1,BA,A,delta,77,33249,1
4096,1,BA,A,delta,78,24497,1
4096,1,BA,A,delta,79,25228,1
4096,1,BA,A,delta,80,26049,1
4096,1,BA,A,filter,0,367843,0
4096,1,BA,A,filter,1,355384,0
4096,1,BA,A,filter,2,392439,1
4096,1,BA,A,filter,3,370617,1
4096,1,BA,A,filter,4,344538,1
4096,1,BA,A,filter,5,475995,1
4096,1,BA,A,filter,6,344739,1
4096,1,BA,A,filter,7,402425,1
4096,1,BA,A,history,0,841534,1
4096,1,BA,A,history_point,0,281893,1
4096,1,BA,A,insert,0,1167194,0
4096,1,BA,A,insert,1,1077750,0
4096,1,BA,A,insert,2,1213714,1
4096,1,BA,A,insert,3,1103900,1
4096,1,BA,A,insert,4,1057629,1
4096,1,BA,A,insert,5,1164430,1
4096,1,BA,A,insert,6,1095286,1
4096,1,BA,A,insert,7,1121455,1
4096,1,BA,A,inverse,0,1025902,0
4096,1,BA,A,inverse,1,1029437,0
4096,1,BA,A,inverse,2,1022006,1
4096,1,BA,A,inverse,3,982076,1
4096,1,BA,A,inverse,4,1286453,1
4096,1,BA,A,inverse,5,973764,1
4096,1,BA,A,inverse,6,1158822,1
4096,1,BA,A,inverse,7,1055126,1
4096,1,BA,A,mixed,0,1363359,0
4096,1,BA,A,mixed,1,1366734,0
4096,1,BA,A,mixed,2,1178722,1
4096,1,BA,A,mixed,3,1068096,1
4096,1,BA,A,mixed,4,1070709,1
4096,1,BA,A,mixed,5,1292693,1
4096,1,BA,A,mixed,6,1050900,1
4096,1,BA,A,mixed,7,1069477,1
4096,1,BA,A,point,0,29364,0
4096,1,BA,A,point,1,19880,0
4096,1,BA,A,point,2,26159,1
4096,1,BA,A,point,3,23075,1
4096,1,BA,A,point,4,22914,1
4096,1,BA,A,point,5,41933,1
4096,1,BA,A,point,6,25759,1
4096,1,BA,A,point,7,32689,1
4096,1,BA,A,redo,0,1133965,0
4096,1,BA,A,redo,1,1164460,0
4096,1,BA,A,redo,2,1061386,1
4096,1,BA,A,redo,3,987925,1
4096,1,BA,A,redo,4,1202928,1
4096,1,BA,A,redo,5,1100093,1
4096,1,BA,A,redo,6,2356912,1
4096,1,BA,A,redo,7,960223,1
4096,1,BA,A,reopen,0,31254364,1
4096,1,BA,A,retry,0,26810,0
4096,1,BA,A,retry,1,27301,0
4096,1,BA,A,retry,2,47632,1
4096,1,BA,A,retry,3,24096,1
4096,1,BA,A,retry,4,23885,1
4096,1,BA,A,retry,5,24397,1
4096,1,BA,A,retry,6,24227,1
4096,1,BA,A,retry,7,25499,1
4096,1,BA,A,seed,0,99442265,1
4096,1,BA,A,top,0,304438,0
4096,1,BA,A,top,1,342775,0
4096,1,BA,A,top,2,295454,1
4096,1,BA,A,top,3,293050,1
4096,1,BA,A,top,4,291188,1
4096,1,BA,A,top,5,312660,1
4096,1,BA,A,top,6,359741,1
4096,1,BA,A,top,7,395785,1
4096,1,BA,A,update,0,1253213,0
4096,1,BA,A,update,1,1125967,0
4096,1,BA,A,update,2,1087324,1
4096,1,BA,A,update,3,1108977,1
4096,1,BA,A,update,4,949978,1
4096,1,BA,A,update,5,1082177,1
4096,1,BA,A,update,6,1016087,1
4096,1,BA,A,update,7,883137,1
4096,1,BA,A,watch_init,0,2057312,1
4096,2,AB,A,delete,0,1020754,0
4096,2,AB,A,delete,1,956738,0
4096,2,AB,A,delete,2,1025090,1
4096,2,AB,A,delete,3,1002227,1
4096,2,AB,A,delete,4,1002597,1
4096,2,AB,A,delete,5,870048,1
4096,2,AB,A,delete,6,1375497,1
4096,2,AB,A,delete,7,1338892,1
4096,2,AB,A,delta,33,51858,0
4096,2,AB,A,delta,34,33701,0
4096,2,AB,A,delta,35,38017,0
4096,2,AB,A,delta,36,29435,0
4096,2,AB,A,delta,37,26930,0
4096,2,AB,A,delta,38,28343,0
4096,2,AB,A,delta,39,30176,0
4096,2,AB,A,delta,40,24777,0
4096,2,AB,A,delta,41,34892,0
4096,2,AB,A,delta,42,26029,0
4096,2,AB,A,delta,43,28053,0
4096,2,AB,A,delta,44,27261,0
4096,2,AB,A,delta,45,28012,1
4096,2,AB,A,delta,46,52308,1
4096,2,AB,A,delta,47,35794,1
4096,2,AB,A,delta,48,27702,1
4096,2,AB,A,delta,49,27582,1
4096,2,AB,A,delta,50,26900,1
4096,2,AB,A,delta,51,27461,1
4096,2,AB,A,delta,52,25838,1
4096,2,AB,A,delta,53,34101,1
4096,2,AB,A,delta,54,26310,1
4096,2,AB,A,delta,55,25228,1
4096,2,AB,A,delta,56,27301,1
4096,2,AB,A,delta,57,26961,1
4096,2,AB,A,delta,58,24957,1
4096,2,AB,A,delta,59,33010,1
4096,2,AB,A,delta,60,24908,1
4096,2,AB,A,delta,61,26039,1
4096,2,AB,A,delta,62,43405,1
4096,2,AB,A,delta,63,25028,1
4096,2,AB,A,delta,64,23195,1
4096,2,AB,A,delta,65,32860,1
4096,2,AB,A,delta,66,25157,1
4096,2,AB,A,delta,67,26710,1
4096,2,AB,A,delta,68,32039,1
4096,2,AB,A,delta,69,29765,1
4096,2,AB,A,delta,70,26460,1
4096,2,AB,A,delta,71,34181,1
4096,2,AB,A,delta,72,74692,1
4096,2,AB,A,delta,73,26520,1
4096,2,AB,A,delta,74,52499,1
4096,2,AB,A,delta,75,26580,1
4096,2,AB,A,delta,76,25017,1
4096,2,AB,A,delta,77,33300,1
4096,2,AB,A,delta,78,25979,1
4096,2,AB,A,delta,79,25108,1
4096,2,AB,A,delta,80,27592,1
4096,2,AB,A,filter,0,408484,0
4096,2,AB,A,filter,1,465689,0
4096,2,AB,A,filter,2,357167,1
4096,2,AB,A,filter,3,378999,1
4096,2,AB,A,filter,4,394192,1
4096,2,AB,A,filter,5,353612,1
4096,2,AB,A,filter,6,426281,1
4096,2,AB,A,filter,7,383186,1
4096,2,AB,A,history,0,790417,1
4096,2,AB,A,history_point,0,331148,1
4096,2,AB,A,insert,0,2118123,0
4096,2,AB,A,insert,1,1040394,0
4096,2,AB,A,insert,2,1170619,1
4096,2,AB,A,insert,3,1179112,1
4096,2,AB,A,insert,4,1202197,1
4096,2,AB,A,insert,5,1035707,1
4096,2,AB,A,insert,6,1827687,1
4096,2,AB,A,insert,7,1443650,1
4096,2,AB,A,inverse,0,1107315,0
4096,2,AB,A,inverse,1,1272683,0
4096,2,AB,A,inverse,2,1170639,1
4096,2,AB,A,inverse,3,975246,1
4096,2,AB,A,inverse,4,1082908,1
4096,2,AB,A,inverse,5,1162977,1
4096,2,AB,A,inverse,6,1410389,1
4096,2,AB,A,inverse,7,992141,1
4096,2,AB,A,mixed,0,1320886,0
4096,2,AB,A,mixed,1,1137550,0
4096,2,AB,A,mixed,2,1173494,1
4096,2,AB,A,mixed,3,1061405,1
4096,2,AB,A,mixed,4,1221075,1
4096,2,AB,A,mixed,5,1227114,1
4096,2,AB,A,mixed,6,1428377,1
4096,2,AB,A,mixed,7,1264811,1
4096,2,AB,A,point,0,29584,0
4096,2,AB,A,point,1,23485,0
4096,2,AB,A,point,2,25328,1
4096,2,AB,A,point,3,24176,1
4096,2,AB,A,point,4,30065,1
4096,2,AB,A,point,5,17676,1
4096,2,AB,A,point,6,40381,1
4096,2,AB,A,point,7,29284,1
4096,2,AB,A,redo,0,1135317,0
4096,2,AB,A,redo,1,1020533,0
4096,2,AB,A,redo,2,1045752,1
4096,2,AB,A,redo,3,1243870,1
4096,2,AB,A,redo,4,1002847,1
4096,2,AB,A,redo,5,1205787,1
4096,2,AB,A,redo,6,1438502,1
4096,2,AB,A,redo,7,1351271,1
4096,2,AB,A,reopen,0,33714954,1
4096,2,AB,A,retry,0,28603,0
4096,2,AB,A,retry,1,24817,0
4096,2,AB,A,retry,2,27241,1
4096,2,AB,A,retry,3,23986,1
4096,2,AB,A,retry,4,26530,1
4096,2,AB,A,retry,5,24056,1
4096,2,AB,A,retry,6,66920,1
4096,2,AB,A,retry,7,25778,1
4096,2,AB,A,seed,0,96770830,1
4096,2,AB,A,top,0,300011,0
4096,2,AB,A,top,1,311979,0
4096,2,AB,A,top,2,568154,1
4096,2,AB,A,top,3,294783,1
4096,2,AB,A,top,4,318890,1
4096,2,AB,A,top,5,294232,1
4096,2,AB,A,top,6,439441,1
4096,2,AB,A,top,7,300272,1
4096,2,AB,A,update,0,1205733,0
4096,2,AB,A,update,1,1030900,0
4096,2,AB,A,update,2,1129418,1
4096,2,AB,A,update,3,962056,1
4096,2,AB,A,update,4,1098491,1
4096,2,AB,A,update,5,1000935,1
4096,2,AB,A,update,6,1418492,1
4096,2,AB,A,update,7,1317000,1
4096,2,AB,A,watch_init,0,2363312,1
4096,2,AB,B,delete,0,1108046,0
4096,2,AB,B,delete,1,1030579,0
4096,2,AB,B,delete,2,1136728,1
4096,2,AB,B,delete,3,1254755,1
4096,2,AB,B,delete,4,1314856,1
4096,2,AB,B,delete,5,1049227,1
4096,2,AB,B,delete,6,1183018,1
4096,2,AB,B,delete,7,1169288,1
4096,2,AB,B,delta,33,45348,0
4096,2,AB,B,delta,34,23535,0
4096,2,AB,B,delta,35,34111,0
4096,2,AB,B,delta,36,26650,0
4096,2,AB,B,delta,37,26851,0
4096,2,AB,B,delta,38,26269,0
4096,2,AB,B,delta,39,27401,0
4096,2,AB,B,delta,40,23706,0
4096,2,AB,B,delta,41,32860,0
4096,2,AB,B,delta,42,25398,0
4096,2,AB,B,delta,43,26079,0
4096,2,AB,B,delta,44,26500,0
4096,2,AB,B,delta,45,25959,1
4096,2,AB,B,delta,46,23555,1
4096,2,AB,B,delta,47,34212,1
4096,2,AB,B,delta,48,25869,1
4096,2,AB,B,delta,49,26039,1
4096,2,AB,B,delta,50,74001,1
4096,2,AB,B,delta,51,27892,1
4096,2,AB,B,delta,52,23636,1
4096,2,AB,B,delta,53,33150,1
4096,2,AB,B,delta,54,25959,1
4096,2,AB,B,delta,55,27171,1
4096,2,AB,B,delta,56,27050,1
4096,2,AB,B,delta,57,25698,1
4096,2,AB,B,delta,58,23735,1
4096,2,AB,B,delta,59,32619,1
4096,2,AB,B,delta,60,25929,1
4096,2,AB,B,delta,61,27021,1
4096,2,AB,B,delta,62,26069,1
4096,2,AB,B,delta,63,26360,1
4096,2,AB,B,delta,64,22233,1
4096,2,AB,B,delta,65,32619,1
4096,2,AB,B,delta,66,24597,1
4096,2,AB,B,delta,67,25038,1
4096,2,AB,B,delta,68,25899,1
4096,2,AB,B,delta,69,25969,1
4096,2,AB,B,delta,70,23174,1
4096,2,AB,B,delta,71,32479,1
4096,2,AB,B,delta,72,25248,1
4096,2,AB,B,delta,73,26139,1
4096,2,AB,B,delta,74,26500,1
4096,2,AB,B,delta,75,28142,1
4096,2,AB,B,delta,76,31578,1
4096,2,AB,B,delta,77,33240,1
4096,2,AB,B,delta,78,24817,1
4096,2,AB,B,delta,79,25739,1
4096,2,AB,B,delta,80,24998,1
4096,2,AB,B,filter,0,713853,0
4096,2,AB,B,filter,1,559932,0
4096,2,AB,B,filter,2,356546,1
4096,2,AB,B,filter,3,502475,1
4096,2,AB,B,filter,4,546821,1
4096,2,AB,B,filter,5,568264,1
4096,2,AB,B,filter,6,492310,1
4096,2,AB,B,filter,7,483977,1
4096,2,AB,B,history,0,852602,1
4096,2,AB,B,history_point,0,264107,1
4096,2,AB,B,insert,0,1673014,0
4096,2,AB,B,insert,1,1159613,0
4096,2,AB,B,insert,2,1357070,1
4096,2,AB,B,insert,3,1331721,1
4096,2,AB,B,insert,4,1056598,1
4096,2,AB,B,insert,5,1283890,1
4096,2,AB,B,insert,6,1303850,1
4096,2,AB,B,insert,7,1378542,1
4096,2,AB,B,inverse,0,1565854,0
4096,2,AB,B,inverse,1,1125121,0
4096,2,AB,B,inverse,2,1163649,1
4096,2,AB,B,inverse,3,1423339,1
4096,2,AB,B,inverse,4,1485072,1
4096,2,AB,B,inverse,5,1030479,1
4096,2,AB,B,inverse,6,1199022,1
4096,2,AB,B,inverse,7,1122577,1
4096,2,AB,B,mixed,0,1499945,0
4096,2,AB,B,mixed,1,1391371,0
4096,2,AB,B,mixed,2,1411812,1
4096,2,AB,B,mixed,3,1173724,1
4096,2,AB,B,mixed,4,1320655,1
4096,2,AB,B,mixed,5,1849560,1
4096,2,AB,B,mixed,6,1334997,1
4096,2,AB,B,mixed,7,1203088,1
4096,2,AB,B,point,0,157487,0
4096,2,AB,B,point,1,31758,0
4096,2,AB,B,point,2,37166,1
4096,2,AB,B,point,3,19820,1
4096,2,AB,B,point,4,26580,1
4096,2,AB,B,point,5,24517,1
4096,2,AB,B,point,6,23235,1
4096,2,AB,B,point,7,161053,1
4096,2,AB,B,redo,0,1194235,0
4096,2,AB,B,redo,1,1284761,0
4096,2,AB,B,redo,2,1144711,1
4096,2,AB,B,redo,3,1273675,1
4096,2,AB,B,redo,4,1266163,1
4096,2,AB,B,redo,5,1242578,1
4096,2,AB,B,redo,6,1433665,1
4096,2,AB,B,redo,7,1191952,1
4096,2,AB,B,reopen,0,35726015,1
4096,2,AB,B,retry,0,26460,0
4096,2,AB,B,retry,1,25038,0
4096,2,AB,B,retry,2,24707,1
4096,2,AB,B,retry,3,24587,1
4096,2,AB,B,retry,4,24807,1
4096,2,AB,B,retry,5,23926,1
4096,2,AB,B,retry,6,23966,1
4096,2,AB,B,retry,7,25018,1
4096,2,AB,B,seed,0,331026552,1
4096,2,AB,B,top,0,506361,0
4096,2,AB,B,top,1,337327,0
4096,2,AB,B,top,2,329825,1
4096,2,AB,B,top,3,297778,1
4096,2,AB,B,top,4,299240,1
4096,2,AB,B,top,5,362775,1
4096,2,AB,B,top,6,373080,1
4096,2,AB,B,top,7,298539,1
4096,2,AB,B,update,0,1846025,0
4096,2,AB,B,update,1,1362738,0
4096,2,AB,B,update,2,1190329,1
4096,2,AB,B,update,3,1108176,1
4096,2,AB,B,update,4,1315698,1
4096,2,AB,B,update,5,1014345,1
4096,2,AB,B,update,6,1145712,1
4096,2,AB,B,update,7,1253244,1
4096,2,AB,B,watch_init,0,5993278,1
4096,3,BA,B,delete,0,921725,0
4096,3,BA,B,delete,1,1037209,0
4096,3,BA,B,delete,2,987564,1
4096,3,BA,B,delete,3,1077449,1
4096,3,BA,B,delete,4,1055146,1
4096,3,BA,B,delete,5,1373224,1
4096,3,BA,B,delete,6,1142137,1
4096,3,BA,B,delete,7,1200625,1
4096,3,BA,B,delta,33,45158,0
4096,3,BA,B,delta,34,23736,0
4096,3,BA,B,delta,35,33180,0
4096,3,BA,B,delta,36,24957,0
4096,3,BA,B,delta,37,26680,0
4096,3,BA,B,delta,38,26870,0
4096,3,BA,B,delta,39,26590,0
4096,3,BA,B,delta,40,23696,0
4096,3,BA,B,delta,41,33100,0
4096,3,BA,B,delta,42,25068,0
4096,3,BA,B,delta,43,27271,0
4096,3,BA,B,delta,44,24978,0
4096,3,BA,B,delta,45,24788,1
4096,3,BA,B,delta,46,23105,1
4096,3,BA,B,delta,47,32379,1
4096,3,BA,B,delta,48,24747,1
4096,3,BA,B,delta,49,24697,1
4096,3,BA,B,delta,50,26690,1
4096,3,BA,B,delta,51,25468,1
4096,3,BA,B,delta,52,23976,1
4096,3,BA,B,delta,53,32979,1
4096,3,BA,B,delta,54,42474,1
4096,3,BA,B,delta,55,148133,1
4096,3,BA,B,delta,56,37957,1
4096,3,BA,B,delta,57,30265,1
4096,3,BA,B,delta,58,25739,1
4096,3,BA,B,delta,59,36695,1
4096,3,BA,B,delta,60,25878,1
4096,3,BA,B,delta,61,26139,1
4096,3,BA,B,delta,62,27962,1
4096,3,BA,B,delta,63,28123,1
4096,3,BA,B,delta,64,27050,1
4096,3,BA,B,delta,65,35193,1
4096,3,BA,B,delta,66,26029,1
4096,3,BA,B,delta,67,24517,1
4096,3,BA,B,delta,68,26610,1
4096,3,BA,B,delta,69,26079,1
4096,3,BA,B,delta,70,26450,1
4096,3,BA,B,delta,71,33981,1
4096,3,BA,B,delta,72,25268,1
4096,3,BA,B,delta,73,25729,1
4096,3,BA,B,delta,74,25728,1
4096,3,BA,B,delta,75,27171,1
4096,3,BA,B,delta,76,24738,1
4096,3,BA,B,delta,77,35674,1
4096,3,BA,B,delta,78,25639,1
4096,3,BA,B,delta,79,25939,1
4096,3,BA,B,delta,80,25368,1
4096,3,BA,B,filter,0,355935,0
4096,3,BA,B,filter,1,375915,0
4096,3,BA,B,filter,2,376446,1
4096,3,BA,B,filter,3,379991,1
4096,3,BA,B,filter,4,444087,1
4096,3,BA,B,filter,5,436676,1
4096,3,BA,B,filter,6,498179,1
4096,3,BA,B,filter,7,427753,1
4096,3,BA,B,history,0,841544,1
4096,3,BA,B,history_point,0,260611,1
4096,3,BA,B,insert,0,1076808,0
4096,3,BA,B,insert,1,1077319,0
4096,3,BA,B,insert,2,1036007,1
4096,3,BA,B,insert,3,1227145,1
4096,3,BA,B,insert,4,1328917,1
4096,3,BA,B,insert,5,1489979,1
4096,3,BA,B,insert,6,1187154,1
4096,3,BA,B,insert,7,1088476,1
4096,3,BA,B,inverse,0,1652363,0
4096,3,BA,B,inverse,1,1160134,0
4096,3,BA,B,inverse,2,1000984,1
4096,3,BA,B,inverse,3,1318602,1
4096,3,BA,B,inverse,4,1142277,1
4096,3,BA,B,inverse,5,1172192,1
4096,3,BA,B,inverse,6,1116879,1
4096,3,BA,B,inverse,7,1207635,1
4096,3,BA,B,mixed,0,1096158,0
4096,3,BA,B,mixed,1,1081285,0
4096,3,BA,B,mixed,2,1167345,1
4096,3,BA,B,mixed,3,1027675,1
4096,3,BA,B,mixed,4,1367866,1
4096,3,BA,B,mixed,5,1315858,1
4096,3,BA,B,mixed,6,1484571,1
4096,3,BA,B,mixed,7,1308927,1
4096,3,BA,B,point,0,24737,0
4096,3,BA,B,point,1,25398,0
4096,3,BA,B,point,2,28703,1
4096,3,BA,B,point,3,23365,1
4096,3,BA,B,point,4,50345,1
4096,3,BA,B,point,5,50405,1
4096,3,BA,B,point,6,26279,1
4096,3,BA,B,point,7,46901,1
4096,3,BA,B,redo,0,1230179,0
4096,3,BA,B,redo,1,1156128,0
4096,3,BA,B,redo,2,970369,1
4096,3,BA,B,redo,3,1775108,1
4096,3,BA,B,redo,4,1214415,1
4096,3,BA,B,redo,5,1155717,1
4096,3,BA,B,redo,6,1168877,1
4096,3,BA,B,redo,7,1133012,1
4096,3,BA,B,reopen,0,32782722,1
4096,3,BA,B,retry,0,25368,0
4096,3,BA,B,retry,1,24437,0
4096,3,BA,B,retry,2,23575,1
4096,3,BA,B,retry,3,23385,1
4096,3,BA,B,retry,4,25719,1
4096,3,BA,B,retry,5,31156,1
4096,3,BA,B,retry,6,25348,1
4096,3,BA,B,retry,7,23606,1
4096,3,BA,B,seed,0,101371134,1
4096,3,BA,B,top,0,311639,0
4096,3,BA,B,top,1,314783,0
4096,3,BA,B,top,2,311948,1
4096,3,BA,B,top,3,293882,1
4096,3,BA,B,top,4,318439,1
4096,3,BA,B,top,5,310477,1
4096,3,BA,B,top,6,332469,1
4096,3,BA,B,top,7,298238,1
4096,3,BA,B,update,0,1110179,0
4096,3,BA,B,update,1,995866,0
4096,3,BA,B,update,2,1081736,1
4096,3,BA,B,update,3,1018410,1
4096,3,BA,B,update,4,1135937,1
4096,3,BA,B,update,5,1365553,1
4096,3,BA,B,update,6,1254685,1
4096,3,BA,B,update,7,1055877,1
4096,3,BA,B,watch_init,0,2025515,1
4096,3,BA,A,delete,0,1332723,0
4096,3,BA,A,delete,1,1127644,0
4096,3,BA,A,delete,2,1035166,1
4096,3,BA,A,delete,3,1137089,1
4096,3,BA,A,delete,4,1090740,1
4096,3,BA,A,delete,5,1173083,1
4096,3,BA,A,delete,6,1032301,1
4096,3,BA,A,delete,7,1087765,1
4096,3,BA,A,delta,33,125790,0
4096,3,BA,A,delta,34,25939,0
4096,3,BA,A,delta,35,66510,0
4096,3,BA,A,delta,36,27431,0
4096,3,BA,A,delta,37,28833,0
4096,3,BA,A,delta,38,27151,0
4096,3,BA,A,delta,39,26890,0
4096,3,BA,A,delta,40,24076,0
4096,3,BA,A,delta,41,34031,0
4096,3,BA,A,delta,42,27271,0
4096,3,BA,A,delta,43,26791,0
4096,3,BA,A,delta,44,26941,0
4096,3,BA,A,delta,45,26049,1
4096,3,BA,A,delta,46,23726,1
4096,3,BA,A,delta,47,33380,1
4096,3,BA,A,delta,48,26019,1
4096,3,BA,A,delta,49,27471,1
4096,3,BA,A,delta,50,26490,1
4096,3,BA,A,delta,51,26490,1
4096,3,BA,A,delta,52,24006,1
4096,3,BA,A,delta,53,34772,1
4096,3,BA,A,delta,54,24898,1
4096,3,BA,A,delta,55,25328,1
4096,3,BA,A,delta,56,26210,1
4096,3,BA,A,delta,57,26079,1
4096,3,BA,A,delta,58,22434,1
4096,3,BA,A,delta,59,32328,1
4096,3,BA,A,delta,60,25708,1
4096,3,BA,A,delta,61,25769,1
4096,3,BA,A,delta,62,26630,1
4096,3,BA,A,delta,63,26449,1
4096,3,BA,A,delta,64,23605,1
4096,3,BA,A,delta,65,33350,1
4096,3,BA,A,delta,66,25809,1
4096,3,BA,A,delta,67,26379,1
4096,3,BA,A,delta,68,25829,1
4096,3,BA,A,delta,69,27371,1
4096,3,BA,A,delta,70,24858,1
4096,3,BA,A,delta,71,33921,1
4096,3,BA,A,delta,72,24557,1
4096,3,BA,A,delta,73,25248,1
4096,3,BA,A,delta,74,25709,1
4096,3,BA,A,delta,75,26269,1
4096,3,BA,A,delta,76,24787,1
4096,3,BA,A,delta,77,52328,1
4096,3,BA,A,delta,78,24607,1
4096,3,BA,A,delta,79,25158,1
4096,3,BA,A,delta,80,25538,1
4096,3,BA,A,filter,0,349615,0
4096,3,BA,A,filter,1,361864,0
4096,3,BA,A,filter,2,383686,1
4096,3,BA,A,filter,3,428865,1
4096,3,BA,A,filter,4,344938,1
4096,3,BA,A,filter,5,349274,1
4096,3,BA,A,filter,6,350637,1
4096,3,BA,A,filter,7,377007,1
4096,3,BA,A,history,0,845461,1
4096,3,BA,A,history_point,0,430036,1
4096,3,BA,A,insert,0,1352332,0
4096,3,BA,A,insert,1,1197910,0
4096,3,BA,A,insert,2,1070299,1
4096,3,BA,A,insert,3,1130679,1
4096,3,BA,A,insert,4,1070950,1
4096,3,BA,A,insert,5,1152372,1
4096,3,BA,A,insert,6,1175686,1
4096,3,BA,A,insert,7,1179142,1
4096,3,BA,A,inverse,0,1827006,0
4096,3,BA,A,inverse,1,1242177,0
4096,3,BA,A,inverse,2,1114215,1
4096,3,BA,A,inverse,3,1054304,1
4096,3,BA,A,inverse,4,1126413,1
4096,3,BA,A,inverse,5,1202497,1
4096,3,BA,A,inverse,6,1109768,1
4096,3,BA,A,inverse,7,1128637,1
4096,3,BA,A,mixed,0,1355658,0
4096,3,BA,A,mixed,1,1338903,0
4096,3,BA,A,mixed,2,1375488,1
4096,3,BA,A,mixed,3,1166373,1
4096,3,BA,A,mixed,4,1131190,1
4096,3,BA,A,mixed,5,1210640,1
4096,3,BA,A,mixed,6,1167024,1
4096,3,BA,A,mixed,7,1156688,1
4096,3,BA,A,point,0,121923,0
4096,3,BA,A,point,1,26991,0
4096,3,BA,A,point,2,29675,1
4096,3,BA,A,point,3,22344,1
4096,3,BA,A,point,4,22484,1
4096,3,BA,A,point,5,17216,1
4096,3,BA,A,point,6,21572,1
4096,3,BA,A,point,7,27111,1
4096,3,BA,A,redo,0,1246763,0
4096,3,BA,A,redo,1,1191661,0
4096,3,BA,A,redo,2,1069157,1
4096,3,BA,A,redo,3,1035116,1
4096,3,BA,A,redo,4,1206283,1
4096,3,BA,A,redo,5,1081335,1
4096,3,BA,A,redo,6,1238311,1
4096,3,BA,A,redo,7,1254165,1
4096,3,BA,A,reopen,0,33975525,1
4096,3,BA,A,retry,0,25558,0
4096,3,BA,A,retry,1,24888,0
4096,3,BA,A,retry,2,24937,1
4096,3,BA,A,retry,3,23135,1
4096,3,BA,A,retry,4,24276,1
4096,3,BA,A,retry,5,24266,1
4096,3,BA,A,retry,6,26570,1
4096,3,BA,A,retry,7,24107,1
4096,3,BA,A,seed,0,97220481,1
4096,3,BA,A,top,0,361744,0
4096,3,BA,A,top,1,304157,0
4096,3,BA,A,top,2,294633,1
4096,3,BA,A,top,3,297487,1
4096,3,BA,A,top,4,294833,1
4096,3,BA,A,top,5,316225,1
4096,3,BA,A,top,6,314112,1
4096,3,BA,A,top,7,324358,1
4096,3,BA,A,update,0,1214665,0
4096,3,BA,A,update,1,1236518,0
4096,3,BA,A,update,2,1260274,1
4096,3,BA,A,update,3,1089267,1
4096,3,BA,A,update,4,1027565,1
4096,3,BA,A,update,5,1194987,1
4096,3,BA,A,update,6,1058931,1
4096,3,BA,A,update,7,1252773,1
4096,3,BA,A,watch_init,0,2086386,1
```
### c1703-previous/gamma
```csv
run,op,cycle,ns
n4096-p0-cfmd,seed,-1,60744388
n4096-p0-cfmd,join,0,4301305
n4096-p0-cfmd,anti,0,1691863
n4096-p0-cfmd,mixed,0,1447145
n4096-p0-cfmd,join,1,3681493
n4096-p0-cfmd,anti,1,1574327
n4096-p0-cfmd,mixed,1,1225642
n4096-p0-cfmd,join,2,3673010
n4096-p0-cfmd,anti,2,1700095
n4096-p0-cfmd,mixed,2,1378592
n4096-p0-cfmd,join,3,3612039
n4096-p0-cfmd,anti,3,1602900
n4096-p0-cfmd,mixed,3,1359193
n4096-p0-cfmd,join,4,3486530
n4096-p0-cfmd,anti,4,1659675
n4096-p0-cfmd,mixed,4,1405492
n4096-p0-cfmd,join,5,3517417
n4096-p0-cfmd,anti,5,1593615
n4096-p0-cfmd,mixed,5,1352753
n4096-p0-cfmd,join,6,3524478
n4096-p0-cfmd,anti,6,1605393
n4096-p0-cfmd,mixed,6,1397040
n4096-p0-cfmd,join,7,3805499
n4096-p0-cfmd,anti,7,1806445
n4096-p0-cfmd,mixed,7,1276649
n4096-p0-cfmd,reopen,-1,22136921
n4096-p0-cfmd,left,-1,770057
n4096-p0-cfmd,right,-1,219670
n4096-p0-cfmd,final_join,-1,3129684
n4096-p0-cfmd,final_anti,-1,1710240
n4096-p0-cfmd,history_admit,-1,106631
n4096-p0-cfmd,history_left,-1,785741
n4096-p0-cfmd,history_right,-1,257097
n4096-p0-cfmd,history_join,-1,3537497
n4096-p0-cfmd,history_anti,-1,1673725
n4096-p0-cfmd,receipts,-1,59420
n4096-p0-sqlite,seed,-1,64274754
n4096-p0-sqlite,join,0,4321024
n4096-p0-sqlite,anti,0,1592514
n4096-p0-sqlite,mixed,0,1516489
n4096-p0-sqlite,join,1,3521523
n4096-p0-sqlite,anti,1,1668748
n4096-p0-sqlite,mixed,1,1342027
n4096-p0-sqlite,join,2,3248632
n4096-p0-sqlite,anti,2,1569089
n4096-p0-sqlite,mixed,2,1366994
n4096-p0-sqlite,join,3,3467943
n4096-p0-sqlite,anti,3,1526424
n4096-p0-sqlite,mixed,3,1405863
n4096-p0-sqlite,join,4,3292719
n4096-p0-sqlite,anti,4,1859555
n4096-p0-sqlite,mixed,4,1330670
n4096-p0-sqlite,join,5,3366129
n4096-p0-sqlite,anti,5,1535658
n4096-p0-sqlite,mixed,5,1202217
n4096-p0-sqlite,join,6,3354091
n4096-p0-sqlite,anti,6,1736520
n4096-p0-sqlite,mixed,6,1268606
n4096-p0-sqlite,join,7,3614462
n4096-p0-sqlite,anti,7,1542589
n4096-p0-sqlite,mixed,7,1131040
n4096-p0-sqlite,reopen,-1,23251246
n4096-p0-sqlite,left,-1,705270
n4096-p0-sqlite,right,-1,215714
n4096-p0-sqlite,final_join,-1,3187761
n4096-p0-sqlite,final_anti,-1,1529739
n4096-p0-sqlite,history_admit,-1,181232
n4096-p0-sqlite,history_left,-1,689667
n4096-p0-sqlite,history_right,-1,251418
n4096-p0-sqlite,history_join,-1,3018807
n4096-p0-sqlite,history_anti,-1,1638653
n4096-p0-sqlite,receipts,-1,28733
n4096-p1-cfmd,seed,-1,57437097
n4096-p1-cfmd,join,0,4046372
n4096-p1-cfmd,anti,0,1596840
n4096-p1-cfmd,mixed,0,1297370
n4096-p1-cfmd,join,1,3306650
n4096-p1-cfmd,anti,1,1602799
n4096-p1-cfmd,mixed,1,1142047
n4096-p1-cfmd,join,2,3351777
n4096-p1-cfmd,anti,2,1557962
n4096-p1-cfmd,mixed,2,1152212
n4096-p1-cfmd,join,3,3616255
n4096-p1-cfmd,anti,3,1514847
n4096-p1-cfmd,mixed,3,1205752
n4096-p1-cfmd,join,4,3461693
n4096-p1-cfmd,anti,4,1559845
n4096-p1-cfmd,mixed,4,1148166
n4096-p1-cfmd,join,5,3357216
n4096-p1-cfmd,anti,5,1534816
n4096-p1-cfmd,mixed,5,1487916
n4096-p1-cfmd,join,6,3306930
n4096-p1-cfmd,anti,6,1516740
n4096-p1-cfmd,mixed,6,1344420
n4096-p1-cfmd,join,7,3431738
n4096-p1-cfmd,anti,7,1524230
n4096-p1-cfmd,mixed,7,1214525
n4096-p1-cfmd,reopen,-1,20765280
n4096-p1-cfmd,left,-1,562285
n4096-p1-cfmd,right,-1,209424
n4096-p1-cfmd,final_join,-1,2990945
n4096-p1-cfmd,final_anti,-1,1527796
n4096-p1-cfmd,history_admit,-1,105218
n4096-p1-cfmd,history_left,-1,768515
n4096-p1-cfmd,history_right,-1,261753
n4096-p1-cfmd,history_join,-1,3102263
n4096-p1-cfmd,history_anti,-1,1677051
n4096-p1-cfmd,receipts,-1,60281
n4096-p1-sqlite,seed,-1,65234321
n4096-p1-sqlite,join,0,4043828
n4096-p1-sqlite,anti,0,1666014
n4096-p1-sqlite,mixed,0,1273775
n4096-p1-sqlite,join,1,3562064
n4096-p1-sqlite,anti,1,1547306
n4096-p1-sqlite,mixed,1,1198061
n4096-p1-sqlite,join,2,3341592
n4096-p1-sqlite,anti,2,1560425
n4096-p1-sqlite,mixed,2,1329659
n4096-p1-sqlite,join,3,3539930
n4096-p1-sqlite,anti,3,1553095
n4096-p1-sqlite,mixed,3,1237530
n4096-p1-sqlite,join,4,3522594
n4096-p1-sqlite,anti,4,1553936
n4096-p1-sqlite,mixed,4,1148256
n4096-p1-sqlite,join,5,3616636
n4096-p1-sqlite,anti,5,1579915
n4096-p1-sqlite,mixed,5,1110479
n4096-p1-sqlite,join,6,3543576
n4096-p1-sqlite,anti,6,1611583
n4096-p1-sqlite,mixed,6,1430611
n4096-p1-sqlite,join,7,3438699
n4096-p1-sqlite,anti,7,1514016
n4096-p1-sqlite,mixed,7,1235307
n4096-p1-sqlite,reopen,-1,21113303
n4096-p1-sqlite,left,-1,591589
n4096-p1-sqlite,right,-1,217197
n4096-p1-sqlite,final_join,-1,2952367
n4096-p1-sqlite,final_anti,-1,1590340
n4096-p1-sqlite,history_admit,-1,108343
n4096-p1-sqlite,history_left,-1,801004
n4096-p1-sqlite,history_right,-1,245009
n4096-p1-sqlite,history_join,-1,3086399
n4096-p1-sqlite,history_anti,-1,1596910
n4096-p1-sqlite,receipts,-1,31668
n4096-p2-cfmd,seed,-1,224806875
n4096-p2-cfmd,join,0,12288950
n4096-p2-cfmd,anti,0,2109381
n4096-p2-cfmd,mixed,0,2335790
n4096-p2-cfmd,join,1,3559089
n4096-p2-cfmd,anti,1,1635148
n4096-p2-cfmd,mixed,1,1235327
n4096-p2-cfmd,join,2,3429245
n4096-p2-cfmd,anti,2,1645173
n4096-p2-cfmd,mixed,2,1308688
n4096-p2-cfmd,join,3,3897628
n4096-p2-cfmd,anti,3,1630741
n4096-p2-cfmd,mixed,3,1475277
n4096-p2-cfmd,join,4,3974093
n4096-p2-cfmd,anti,4,1645734
n4096-p2-cfmd,mixed,4,1443459
n4096-p2-cfmd,join,5,3689615
n4096-p2-cfmd,anti,5,1533325
n4096-p2-cfmd,mixed,5,1258762
n4096-p2-cfmd,join,6,3948264
n4096-p2-cfmd,anti,6,1594837
n4096-p2-cfmd,mixed,6,1375487
n4096-p2-cfmd,join,7,3972821
n4096-p2-cfmd,anti,7,1575909
n4096-p2-cfmd,mixed,7,1262137
n4096-p2-cfmd,reopen,-1,25605104
n4096-p2-cfmd,left,-1,624860
n4096-p2-cfmd,right,-1,214522
n4096-p2-cfmd,final_join,-1,3012798
n4096-p2-cfmd,final_anti,-1,1529759
n4096-p2-cfmd,history_admit,-1,249615
n4096-p2-cfmd,history_left,-1,806512
n4096-p2-cfmd,history_right,-1,264167
n4096-p2-cfmd,history_join,-1,3340471
n4096-p2-cfmd,history_anti,-1,1883702
n4096-p2-cfmd,receipts,-1,118057
n4096-p2-sqlite,seed,-1,66585397
n4096-p2-sqlite,join,0,4170768
n4096-p2-sqlite,anti,0,1734527
n4096-p2-sqlite,mixed,0,1448306
n4096-p2-sqlite,join,1,3606200
n4096-p2-sqlite,anti,1,1933015
n4096-p2-sqlite,mixed,1,1332622
n4096-p2-sqlite,join,2,3704758
n4096-p2-sqlite,anti,2,1655558
n4096-p2-sqlite,mixed,2,1360955
n4096-p2-sqlite,join,3,3377586
n4096-p2-sqlite,anti,3,1656860
n4096-p2-sqlite,mixed,3,1560896
n4096-p2-sqlite,join,4,3762044
n4096-p2-sqlite,anti,4,1651422
n4096-p2-sqlite,mixed,4,1446134
n4096-p2-sqlite,join,5,3631889
n4096-p2-sqlite,anti,5,1865083
n4096-p2-sqlite,mixed,5,1557481
n4096-p2-sqlite,join,6,3720862
n4096-p2-sqlite,anti,6,1635999
n4096-p2-sqlite,mixed,6,1721487
n4096-p2-sqlite,join,7,3757698
n4096-p2-sqlite,anti,7,1675438
n4096-p2-sqlite,mixed,7,1428006
n4096-p2-sqlite,reopen,-1,23006939
n4096-p2-sqlite,left,-1,641013
n4096-p2-sqlite,right,-1,238468
n4096-p2-sqlite,final_join,-1,3093009
n4096-p2-sqlite,final_anti,-1,1594226
n4096-p2-sqlite,history_admit,-1,127281
n4096-p2-sqlite,history_left,-1,774274
n4096-p2-sqlite,history_right,-1,276826
n4096-p2-sqlite,history_join,-1,3359158
n4096-p2-sqlite,history_anti,-1,1827907
n4096-p2-sqlite,receipts,-1,33120
n4096-p3-cfmd,seed,-1,62845913
n4096-p3-cfmd,join,0,7324658
n4096-p3-cfmd,anti,0,1917642
n4096-p3-cfmd,mixed,0,1460154
n4096-p3-cfmd,join,1,3438689
n4096-p3-cfmd,anti,1,1601827
n4096-p3-cfmd,mixed,1,1157500
n4096-p3-cfmd,join,2,3347812
n4096-p3-cfmd,anti,2,1725323
n4096-p3-cfmd,mixed,2,1196148
n4096-p3-cfmd,join,3,3599109
n4096-p3-cfmd,anti,3,1668097
n4096-p3-cfmd,mixed,3,1183308
n4096-p3-cfmd,join,4,4695677
n4096-p3-cfmd,anti,4,1581166
n4096-p3-cfmd,mixed,4,1495497
n4096-p3-cfmd,join,5,3741734
n4096-p3-cfmd,anti,5,1859865
n4096-p3-cfmd,mixed,5,1356098
n4096-p3-cfmd,join,6,3764658
n4096-p3-cfmd,anti,6,1720406
n4096-p3-cfmd,mixed,6,1403540
n4096-p3-cfmd,join,7,3526861
n4096-p3-cfmd,anti,7,1541607
n4096-p3-cfmd,mixed,7,1303118
n4096-p3-cfmd,reopen,-1,22671855
n4096-p3-cfmd,left,-1,671268
n4096-p3-cfmd,right,-1,216455
n4096-p3-cfmd,final_join,-1,3035783
n4096-p3-cfmd,final_anti,-1,1525954
n4096-p3-cfmd,history_admit,-1,94422
n4096-p3-cfmd,history_left,-1,710478
n4096-p3-cfmd,history_right,-1,250607
n4096-p3-cfmd,history_join,-1,3474021
n4096-p3-cfmd,history_anti,-1,1672033
n4096-p3-cfmd,receipts,-1,64276
n4096-p3-sqlite,seed,-1,66733589
n4096-p3-sqlite,join,0,4368646
n4096-p3-sqlite,anti,0,1698433
n4096-p3-sqlite,mixed,0,1476639
n4096-p3-sqlite,join,1,3464166
n4096-p3-sqlite,anti,1,1588848
n4096-p3-sqlite,mixed,1,1431381
n4096-p3-sqlite,join,2,3484608
n4096-p3-sqlite,anti,2,1873316
n4096-p3-sqlite,mixed,2,1418682
n4096-p3-sqlite,join,3,3623707
n4096-p3-sqlite,anti,3,1601507
n4096-p3-sqlite,mixed,3,1848198
n4096-p3-sqlite,join,4,3741193
n4096-p3-sqlite,anti,4,1645353
n4096-p3-sqlite,mixed,4,1568056
n4096-p3-sqlite,join,5,3602884
n4096-p3-sqlite,anti,5,1598362
n4096-p3-sqlite,mixed,5,1468848
n4096-p3-sqlite,join,6,3649575
n4096-p3-sqlite,anti,6,1553605
n4096-p3-sqlite,mixed,6,1465833
n4096-p3-sqlite,join,7,3580622
n4096-p3-sqlite,anti,7,1528417
n4096-p3-sqlite,mixed,7,1651783
n4096-p3-sqlite,reopen,-1,23416824
n4096-p3-sqlite,left,-1,571569
n4096-p3-sqlite,right,-1,216085
n4096-p3-sqlite,final_join,-1,3160790
n4096-p3-sqlite,final_anti,-1,1924582
n4096-p3-sqlite,history_admit,-1,113550
n4096-p3-sqlite,history_left,-1,779061
n4096-p3-sqlite,history_right,-1,295665
n4096-p3-sqlite,history_join,-1,3192538
n4096-p3-sqlite,history_anti,-1,1739845
n4096-p3-sqlite,receipts,-1,28693
```
### c1702-sqlite/scalar
SHA256 cdaffb3c1f36fa9dd2cd1078af44460c46fe161ea3ba13ec158591775bfea899
```csv
n,pair,order,engine,op,cycle,ns,included
4096,0,AB,A,delete,0,1209031,0
4096,0,AB,A,delete,1,1412726,0
4096,0,AB,A,delete,2,1545174,1
4096,0,AB,A,delete,3,1586375,1
4096,0,AB,A,delete,4,1372756,1
4096,0,AB,A,delete,5,1330422,1
4096,0,AB,A,delete,6,1455650,1
4096,0,AB,A,delete,7,1517713,1
4096,0,AB,A,delta,33,47131,0
4096,0,AB,A,delta,34,25749,0
4096,0,AB,A,delta,35,35714,0
4096,0,AB,A,delta,36,28433,0
4096,0,AB,A,delta,37,30837,0
4096,0,AB,A,delta,38,31186,0
4096,0,AB,A,delta,39,32259,0
4096,0,AB,A,delta,40,31677,0
4096,0,AB,A,delta,41,41423,0
4096,0,AB,A,delta,42,30205,0
4096,0,AB,A,delta,43,30285,0
4096,0,AB,A,delta,44,133850,0
4096,0,AB,A,delta,45,30325,1
4096,0,AB,A,delta,46,27451,1
4096,0,AB,A,delta,47,39129,1
4096,0,AB,A,delta,48,57907,1
4096,0,AB,A,delta,49,29284,1
4096,0,AB,A,delta,50,29564,1
4096,0,AB,A,delta,51,29775,1
4096,0,AB,A,delta,52,27121,1
4096,0,AB,A,delta,53,184586,1
4096,0,AB,A,delta,54,29094,1
4096,0,AB,A,delta,55,52498,1
4096,0,AB,A,delta,56,33570,1
4096,0,AB,A,delta,57,27762,1
4096,0,AB,A,delta,58,30416,1
4096,0,AB,A,delta,59,42804,1
4096,0,AB,A,delta,60,27761,1
4096,0,AB,A,delta,61,34973,1
4096,0,AB,A,delta,62,31717,1
4096,0,AB,A,delta,63,28863,1
4096,0,AB,A,delta,64,25878,1
4096,0,AB,A,delta,65,46610,1
4096,0,AB,A,delta,66,28192,1
4096,0,AB,A,delta,67,27872,1
4096,0,AB,A,delta,68,28482,1
4096,0,AB,A,delta,69,35553,1
4096,0,AB,A,delta,70,31097,1
4096,0,AB,A,delta,71,39980,1
4096,0,AB,A,delta,72,27942,1
4096,0,AB,A,delta,73,45999,1
4096,0,AB,A,delta,74,27361,1
4096,0,AB,A,delta,75,30876,1
4096,0,AB,A,delta,76,25768,1
4096,0,AB,A,delta,77,39530,1
4096,0,AB,A,delta,78,29053,1
4096,0,AB,A,delta,79,29194,1
4096,0,AB,A,delta,80,28683,1
4096,0,AB,A,filter,0,398336,0
4096,0,AB,A,filter,1,460430,0
4096,0,AB,A,filter,2,406239,1
4096,0,AB,A,filter,3,451667,1
4096,0,AB,A,filter,4,418938,1
4096,0,AB,A,filter,5,434000,1
4096,0,AB,A,filter,6,474481,1
4096,0,AB,A,filter,7,389183,1
4096,0,AB,A,history,0,1022432,1
4096,0,AB,A,history_point,0,346018,1
4096,0,AB,A,insert,0,1393988,0
4096,0,AB,A,insert,1,1650101,0
4096,0,AB,A,insert,2,1375089,1
4096,0,AB,A,insert,3,1479776,1
4096,0,AB,A,insert,4,1384484,1
4096,0,AB,A,insert,5,1389070,1
4096,0,AB,A,insert,6,1600627,1
4096,0,AB,A,insert,7,2894215,1
4096,0,AB,A,inverse,0,2861215,0
4096,0,AB,A,inverse,1,1436952,0
4096,0,AB,A,inverse,2,1280167,1
4096,0,AB,A,inverse,3,1465730,1
4096,0,AB,A,inverse,4,1479365,1
4096,0,AB,A,inverse,5,1379065,1
4096,0,AB,A,inverse,6,1666566,1
4096,0,AB,A,inverse,7,1302310,1
4096,0,AB,A,mixed,0,1262205,0
4096,0,AB,A,mixed,1,2235558,0
4096,0,AB,A,mixed,2,2171882,1
4096,0,AB,A,mixed,3,1576500,1
4096,0,AB,A,mixed,4,1275170,1
4096,0,AB,A,mixed,5,1822510,1
4096,0,AB,A,mixed,6,1678564,1
4096,0,AB,A,mixed,7,1784778,1
4096,0,AB,A,point,0,33610,0
4096,0,AB,A,point,1,28603,0
4096,0,AB,A,point,2,30496,1
4096,0,AB,A,point,3,27371,1
4096,0,AB,A,point,4,28733,1
4096,0,AB,A,point,5,33480,1
4096,0,AB,A,point,6,28343,1
4096,0,AB,A,point,7,34151,1
4096,0,AB,A,redo,0,1548954,0
4096,0,AB,A,redo,1,1493657,0
4096,0,AB,A,redo,2,1392565,1
4096,0,AB,A,redo,3,1499160,1
4096,0,AB,A,redo,4,1853896,1
4096,0,AB,A,redo,5,1549430,1
4096,0,AB,A,redo,6,1241299,1
4096,0,AB,A,redo,7,1331584,1
4096,0,AB,A,reopen,0,36222716,1
4096,0,AB,A,retry,0,27111,0
4096,0,AB,A,retry,1,52078,0
4096,0,AB,A,retry,2,28412,1
4096,0,AB,A,retry,3,26309,1
4096,0,AB,A,retry,4,36235,1
4096,0,AB,A,retry,5,26930,1
4096,0,AB,A,retry,6,29134,1
4096,0,AB,A,retry,7,30196,1
4096,0,AB,A,seed,0,131823879,1
4096,0,AB,A,top,0,306859,0
4096,0,AB,A,top,1,348091,0
4096,0,AB,A,top,2,363885,1
4096,0,AB,A,top,3,375843,1
4096,0,AB,A,top,4,314861,1
4096,0,AB,A,top,5,312408,1
4096,0,AB,A,top,6,345868,1
4096,0,AB,A,top,7,322844,1
4096,0,AB,A,update,0,1513757,0
4096,0,AB,A,update,1,1416431,0
4096,0,AB,A,update,2,1379515,1
4096,0,AB,A,update,3,1420296,1
4096,0,AB,A,update,4,1595390,1
4096,0,AB,A,update,5,1414939,1
4096,0,AB,A,update,6,1260698,1
4096,0,AB,A,update,7,1433406,1
4096,0,AB,A,watch_init,0,2199083,1
4096,0,AB,B,delete,0,909211,0
4096,0,AB,B,delete,1,601751,0
4096,0,AB,B,delete,2,1382545,1
4096,0,AB,B,delete,3,541982,1
4096,0,AB,B,delete,4,487150,1
4096,0,AB,B,delete,5,398547,1
4096,0,AB,B,delete,6,452327,1
4096,0,AB,B,delete,7,602638,1
4096,0,AB,B,delta,33,29264,0
4096,0,AB,B,delta,34,14452,0
4096,0,AB,B,delta,35,59108,0
4096,0,AB,B,delta,36,26610,0
4096,0,AB,B,delta,37,23465,0
4096,0,AB,B,delta,38,27862,0
4096,0,AB,B,delta,39,25358,0
4096,0,AB,B,delta,40,14191,0
4096,0,AB,B,delta,41,26940,0
4096,0,AB,B,delta,42,25569,0
4096,0,AB,B,delta,43,22995,0
4096,0,AB,B,delta,44,22193,0
4096,0,AB,B,delta,45,23284,1
4096,0,AB,B,delta,46,14102,1
4096,0,AB,B,delta,47,25268,1
4096,0,AB,B,delta,48,29164,1
4096,0,AB,B,delta,49,25198,1
4096,0,AB,B,delta,50,25388,1
4096,0,AB,B,delta,51,23485,1
4096,0,AB,B,delta,52,13660,1
4096,0,AB,B,delta,53,23365,1
4096,0,AB,B,delta,54,22594,1
4096,0,AB,B,delta,55,23786,1
4096,0,AB,B,delta,56,26881,1
4096,0,AB,B,delta,57,26350,1
4096,0,AB,B,delta,58,13941,1
4096,0,AB,B,delta,59,24877,1
4096,0,AB,B,delta,60,22744,1
4096,0,AB,B,delta,61,35653,1
4096,0,AB,B,delta,62,21943,1
4096,0,AB,B,delta,63,24006,1
4096,0,AB,B,delta,64,13550,1
4096,0,AB,B,delta,65,24487,1
4096,0,AB,B,delta,66,60190,1
4096,0,AB,B,delta,67,22384,1
4096,0,AB,B,delta,68,22914,1
4096,0,AB,B,delta,69,24657,1
4096,0,AB,B,delta,70,13189,1
4096,0,AB,B,delta,71,24286,1
4096,0,AB,B,delta,72,23155,1
4096,0,AB,B,delta,73,21822,1
4096,0,AB,B,delta,74,21683,1
4096,0,AB,B,delta,75,22714,1
4096,0,AB,B,delta,76,13390,1
4096,0,AB,B,delta,77,23455,1
4096,0,AB,B,delta,78,41322,1
4096,0,AB,B,delta,79,26800,1
4096,0,AB,B,delta,80,25248,1
4096,0,AB,B,filter,0,137375,0
4096,0,AB,B,filter,1,136004,0
4096,0,AB,B,filter,2,136474,1
4096,0,AB,B,filter,3,202814,1
4096,0,AB,B,filter,4,151807,1
4096,0,AB,B,filter,5,155774,1
4096,0,AB,B,filter,6,139218,1
4096,0,AB,B,filter,7,139148,1
4096,0,AB,B,history,0,787219,1
4096,0,AB,B,history_point,0,14391,1
4096,0,AB,B,insert,0,564094,0
4096,0,AB,B,insert,1,695402,0
4096,0,AB,B,insert,2,643864,1
4096,0,AB,B,insert,3,562852,1
4096,0,AB,B,insert,4,646819,1
4096,0,AB,B,insert,5,530675,1
4096,0,AB,B,insert,6,547861,1
4096,0,AB,B,insert,7,511546,1
4096,0,AB,B,inverse,0,601130,0
4096,0,AB,B,inverse,1,665297,0
4096,0,AB,B,inverse,2,473970,1
4096,0,AB,B,inverse,3,615752,1
4096,0,AB,B,inverse,4,392227,1
4096,0,AB,B,inverse,5,466259,1
4096,0,AB,B,inverse,6,491857,1
4096,0,AB,B,inverse,7,531641,1
4096,0,AB,B,mixed,0,674920,0
4096,0,AB,B,mixed,1,741610,0
4096,0,AB,B,mixed,2,638987,1
4096,0,AB,B,mixed,3,457826,1
4096,0,AB,B,mixed,4,480529,1
4096,0,AB,B,mixed,5,510254,1
4096,0,AB,B,mixed,6,546599,1
4096,0,AB,B,mixed,7,421061,1
4096,0,AB,B,point,0,9825,0
4096,0,AB,B,point,1,7051,0
4096,0,AB,B,point,2,5148,1
4096,0,AB,B,point,3,5167,1
4096,0,AB,B,point,4,5589,1
4096,0,AB,B,point,5,4877,1
4096,0,AB,B,point,6,4867,1
4096,0,AB,B,point,7,4768,1
4096,0,AB,B,redo,0,710314,0
4096,0,AB,B,redo,1,666709,0
4096,0,AB,B,redo,2,550754,1
4096,0,AB,B,redo,3,489529,1
4096,0,AB,B,redo,4,527640,1
4096,0,AB,B,redo,5,479979,1
4096,0,AB,B,redo,6,408772,1
4096,0,AB,B,redo,7,488256,1
4096,0,AB,B,reopen,0,1484293,1
4096,0,AB,B,retry,0,17736,0
4096,0,AB,B,retry,1,17286,0
4096,0,AB,B,retry,2,17887,1
4096,0,AB,B,retry,3,16235,1
4096,0,AB,B,retry,4,17717,1
4096,0,AB,B,retry,5,17386,1
4096,0,AB,B,retry,6,16274,1
4096,0,AB,B,retry,7,17145,1
4096,0,AB,B,seed,0,43448822,1
4096,0,AB,B,top,0,419749,0
4096,0,AB,B,top,1,411015,0
4096,0,AB,B,top,2,395182,1
4096,0,AB,B,top,3,392147,1
4096,0,AB,B,top,4,413238,1
4096,0,AB,B,top,5,398447,1
4096,0,AB,B,top,6,347711,1
4096,0,AB,B,top,7,392108,1
4096,0,AB,B,update,0,652367,0
4096,0,AB,B,update,1,643123,0
4096,0,AB,B,update,2,660209,1
4096,0,AB,B,update,3,509102,1
4096,0,AB,B,update,4,520259,1
4096,0,AB,B,update,5,422143,1
4096,0,AB,B,update,6,548201,1
4096,0,AB,B,update,7,528261,1
4096,0,AB,B,watch_init,0,403284,1
4096,1,BA,B,delete,0,1185105,0
4096,1,BA,B,delete,1,1361308,0
4096,1,BA,B,delete,2,1119307,1
4096,1,BA,B,delete,3,942471,1
4096,1,BA,B,delete,4,1188780,1
4096,1,BA,B,delete,5,1038175,1
4096,1,BA,B,delete,6,1075911,1
4096,1,BA,B,delete,7,1092677,1
4096,1,BA,B,delta,33,105428,0
4096,1,BA,B,delta,34,18498,0
4096,1,BA,B,delta,35,89815,0
4096,1,BA,B,delta,36,29314,0
4096,1,BA,B,delta,37,62815,0
4096,1,BA,B,delta,38,28723,0
4096,1,BA,B,delta,39,24907,0
4096,1,BA,B,delta,40,221461,0
4096,1,BA,B,delta,41,84757,0
4096,1,BA,B,delta,42,85568,0
4096,1,BA,B,delta,43,33901,0
4096,1,BA,B,delta,44,37866,0
4096,1,BA,B,delta,45,39309,1
4096,1,BA,B,delta,46,22183,1
4096,1,BA,B,delta,47,31907,1
4096,1,BA,B,delta,48,38447,1
4096,1,BA,B,delta,49,35964,1
4096,1,BA,B,delta,50,67441,1
4096,1,BA,B,delta,51,105898,1
4096,1,BA,B,delta,52,15633,1
4096,1,BA,B,delta,53,111808,1
4096,1,BA,B,delta,54,36324,1
4096,1,BA,B,delta,55,889191,1
4096,1,BA,B,delta,56,40511,1
4096,1,BA,B,delta,57,30856,1
4096,1,BA,B,delta,58,15223,1
4096,1,BA,B,delta,59,34511,1
4096,1,BA,B,delta,60,24977,1
4096,1,BA,B,delta,61,48993,1
4096,1,BA,B,delta,62,24567,1
4096,1,BA,B,delta,63,107501,1
4096,1,BA,B,delta,64,18297,1
4096,1,BA,B,delta,65,35513,1
4096,1,BA,B,delta,66,32819,1
4096,1,BA,B,delta,67,33440,1
4096,1,BA,B,delta,68,29174,1
4096,1,BA,B,delta,69,25769,1
4096,1,BA,B,delta,70,20631,1
4096,1,BA,B,delta,71,48412,1
4096,1,BA,B,delta,72,114131,1
4096,1,BA,B,delta,73,35823,1
4096,1,BA,B,delta,74,30306,1
4096,1,BA,B,delta,75,28122,1
4096,1,BA,B,delta,76,15693,1
4096,1,BA,B,delta,77,27572,1
4096,1,BA,B,delta,78,25829,1
4096,1,BA,B,delta,79,25107,1
4096,1,BA,B,delta,80,25999,1
4096,1,BA,B,filter,0,225538,0
4096,1,BA,B,filter,1,287160,0
4096,1,BA,B,filter,2,348632,1
4096,1,BA,B,filter,3,262593,1
4096,1,BA,B,filter,4,832257,1
4096,1,BA,B,filter,5,141922,1
4096,1,BA,B,filter,6,292748,1
4096,1,BA,B,filter,7,209714,1
4096,1,BA,B,history,0,920959,1
4096,1,BA,B,history_point,0,131266,1
4096,1,BA,B,insert,0,2409839,0
4096,1,BA,B,insert,1,1115821,0
4096,1,BA,B,insert,2,941801,1
4096,1,BA,B,insert,3,977183,1
4096,1,BA,B,insert,4,1595279,1
4096,1,BA,B,insert,5,1166877,1
4096,1,BA,B,insert,6,992186,1
4096,1,BA,B,insert,7,1270002,1
4096,1,BA,B,inverse,0,892817,0
4096,1,BA,B,inverse,1,1627647,0
4096,1,BA,B,inverse,2,1006006,1
4096,1,BA,B,inverse,3,7275967,1
4096,1,BA,B,inverse,4,1315810,1
4096,1,BA,B,inverse,5,1301679,1
4096,1,BA,B,inverse,6,1176752,1
4096,1,BA,B,inverse,7,1101018,1
4096,1,BA,B,mixed,0,1666385,0
4096,1,BA,B,mixed,1,1187563,0
4096,1,BA,B,mixed,2,1237323,1
4096,1,BA,B,mixed,3,999291,1
4096,1,BA,B,mixed,4,1689140,1
4096,1,BA,B,mixed,5,1455019,1
4096,1,BA,B,mixed,6,864335,1
4096,1,BA,B,mixed,7,1163633,1
4096,1,BA,B,point,0,22063,0
4096,1,BA,B,point,1,50886,0
4096,1,BA,B,point,2,102012,1
4096,1,BA,B,point,3,9654,1
4096,1,BA,B,point,4,295683,1
4096,1,BA,B,point,5,5328,1
4096,1,BA,B,point,6,9804,1
4096,1,BA,B,point,7,12068,1
4096,1,BA,B,redo,0,886217,0
4096,1,BA,B,redo,1,1055320,0
4096,1,BA,B,redo,2,1137068,1
4096,1,BA,B,redo,3,3800402,1
4096,1,BA,B,redo,4,1083292,1
4096,1,BA,B,redo,5,1100879,1
4096,1,BA,B,redo,6,1267879,1
4096,1,BA,B,redo,7,1193177,1
4096,1,BA,B,reopen,0,17605094,1
4096,1,BA,B,retry,0,32628,0
4096,1,BA,B,retry,1,23194,0
4096,1,BA,B,retry,2,28873,1
4096,1,BA,B,retry,3,21542,1
4096,1,BA,B,retry,4,22804,1
4096,1,BA,B,retry,5,25889,1
4096,1,BA,B,retry,6,24307,1
4096,1,BA,B,retry,7,21372,1
4096,1,BA,B,seed,0,56247869,1
4096,1,BA,B,top,0,570985,0
4096,1,BA,B,top,1,417936,0
4096,1,BA,B,top,2,615391,1
4096,1,BA,B,top,3,423183,1
4096,1,BA,B,top,4,1548800,1
4096,1,BA,B,top,5,439288,1
4096,1,BA,B,top,6,479308,1
4096,1,BA,B,top,7,487520,1
4096,1,BA,B,update,0,1111424,0
4096,1,BA,B,update,1,1002171,0
4096,1,BA,B,update,2,1132637,1
4096,1,BA,B,update,3,1063062,1
4096,1,BA,B,update,4,1419386,1
4096,1,BA,B,update,5,1347568,1
4096,1,BA,B,update,6,1557122,1
4096,1,BA,B,update,7,1086718,1
4096,1,BA,B,watch_init,0,2364301,1
4096,1,BA,A,delete,0,989011,0
4096,1,BA,A,delete,1,1102310,0
4096,1,BA,A,delete,2,1722590,1
4096,1,BA,A,delete,3,1252766,1
4096,1,BA,A,delete,4,1279937,1
4096,1,BA,A,delete,5,1727732,1
4096,1,BA,A,delete,6,1427418,1
4096,1,BA,A,delete,7,1311865,1
4096,1,BA,A,delta,33,161653,0
4096,1,BA,A,delta,34,27752,0
4096,1,BA,A,delta,35,39710,0
4096,1,BA,A,delta,36,27561,0
4096,1,BA,A,delta,37,30316,0
4096,1,BA,A,delta,38,29163,0
4096,1,BA,A,delta,39,46700,0
4096,1,BA,A,delta,40,23896,0
4096,1,BA,A,delta,41,38188,0
4096,1,BA,A,delta,42,27091,0
4096,1,BA,A,delta,43,27662,0
4096,1,BA,A,delta,44,27301,0
4096,1,BA,A,delta,45,59950,1
4096,1,BA,A,delta,46,25008,1
4096,1,BA,A,delta,47,37997,1
4096,1,BA,A,delta,48,35453,1
4096,1,BA,A,delta,49,28483,1
4096,1,BA,A,delta,50,29915,1
4096,1,BA,A,delta,51,29895,1
4096,1,BA,A,delta,52,27290,1
4096,1,BA,A,delta,53,110986,1
4096,1,BA,A,delta,54,27370,1
4096,1,BA,A,delta,55,28503,1
4096,1,BA,A,delta,56,52588,1
4096,1,BA,A,delta,57,27872,1
4096,1,BA,A,delta,58,26299,1
4096,1,BA,A,delta,59,37556,1
4096,1,BA,A,delta,60,28072,1
4096,1,BA,A,delta,61,27251,1
4096,1,BA,A,delta,62,30205,1
4096,1,BA,A,delta,63,27952,1
4096,1,BA,A,delta,64,24687,1
4096,1,BA,A,delta,65,35483,1
4096,1,BA,A,delta,66,33860,1
4096,1,BA,A,delta,67,32829,1
4096,1,BA,A,delta,68,32929,1
4096,1,BA,A,delta,69,33410,1
4096,1,BA,A,delta,70,28533,1
4096,1,BA,A,delta,71,41171,1
4096,1,BA,A,delta,72,32017,1
4096,1,BA,A,delta,73,32709,1
4096,1,BA,A,delta,74,33039,1
4096,1,BA,A,delta,75,31317,1
4096,1,BA,A,delta,76,30325,1
4096,1,BA,A,delta,77,42934,1
4096,1,BA,A,delta,78,30886,1
4096,1,BA,A,delta,79,31347,1
4096,1,BA,A,delta,80,30826,1
4096,1,BA,A,filter,0,591035,0
4096,1,BA,A,filter,1,382673,0
4096,1,BA,A,filter,2,613599,1
4096,1,BA,A,filter,3,446008,1
4096,1,BA,A,filter,4,384906,1
4096,1,BA,A,filter,5,431777,1
4096,1,BA,A,filter,6,395222,1
4096,1,BA,A,filter,7,377555,1
4096,1,BA,A,history,0,1270011,1
4096,1,BA,A,history_point,0,684094,1
4096,1,BA,A,insert,0,1832905,0
4096,1,BA,A,insert,1,1302481,0
4096,1,BA,A,insert,2,1403932,1
4096,1,BA,A,insert,3,1611484,1
4096,1,BA,A,insert,4,1457242,1
4096,1,BA,A,insert,5,1193738,1
4096,1,BA,A,insert,6,1295150,1
4096,1,BA,A,insert,7,1244283,1
4096,1,BA,A,inverse,0,1622871,0
4096,1,BA,A,inverse,1,1234248,0
4096,1,BA,A,inverse,2,1512235,1
4096,1,BA,A,inverse,3,1697102,1
4096,1,BA,A,inverse,4,1566376,1
4096,1,BA,A,inverse,5,1434458,1
4096,1,BA,A,inverse,6,1317063,1
4096,1,BA,A,inverse,7,1250713,1
4096,1,BA,A,mixed,0,1155771,0
4096,1,BA,A,mixed,1,1300718,0
4096,1,BA,A,mixed,2,1663411,1
4096,1,BA,A,mixed,3,1679435,1
4096,1,BA,A,mixed,4,1692535,1
4096,1,BA,A,mixed,5,1382651,1
4096,1,BA,A,mixed,6,1352185,1
4096,1,BA,A,mixed,7,1506135,1
4096,1,BA,A,point,0,137556,0
4096,1,BA,A,point,1,22094,0
4096,1,BA,A,point,2,21051,1
4096,1,BA,A,point,3,25909,1
4096,1,BA,A,point,4,24156,1
4096,1,BA,A,point,5,70406,1
4096,1,BA,A,point,6,40560,1
4096,1,BA,A,point,7,44367,1
4096,1,BA,A,redo,0,1382291,0
4096,1,BA,A,redo,1,1219366,0
4096,1,BA,A,redo,2,1585445,1
4096,1,BA,A,redo,3,1380277,1
4096,1,BA,A,redo,4,1428529,1
4096,1,BA,A,redo,5,1381609,1
4096,1,BA,A,redo,6,1646966,1
4096,1,BA,A,redo,7,1501900,1
4096,1,BA,A,reopen,0,42201930,1
4096,1,BA,A,retry,0,30836,0
4096,1,BA,A,retry,1,24537,0
4096,1,BA,A,retry,2,25398,1
4096,1,BA,A,retry,3,29464,1
4096,1,BA,A,retry,4,28813,1
4096,1,BA,A,retry,5,27792,1
4096,1,BA,A,retry,6,30456,1
4096,1,BA,A,retry,7,30676,1
4096,1,BA,A,seed,0,142414940,1
4096,1,BA,A,top,0,330184,0
4096,1,BA,A,top,1,551256,0
4096,1,BA,A,top,2,368001,1
4096,1,BA,A,top,3,352007,1
4096,1,BA,A,top,4,297946,1
4096,1,BA,A,top,5,299528,1
4096,1,BA,A,top,6,298107,1
4096,1,BA,A,top,7,306169,1
4096,1,BA,A,update,0,1515189,0
4096,1,BA,A,update,1,1160157,0
4096,1,BA,A,update,2,1286466,1
4096,1,BA,A,update,3,1758454,1
4096,1,BA,A,update,4,1335380,1
4096,1,BA,A,update,5,1515820,1
4096,1,BA,A,update,6,1327058,1
4096,1,BA,A,update,7,1303221,1
4096,1,BA,A,watch_init,0,3975835,1
4096,2,AB,A,delete,0,1420477,0
4096,2,AB,A,delete,1,1094379,0
4096,2,AB,A,delete,2,1744687,1
4096,2,AB,A,delete,3,1106688,1
4096,2,AB,A,delete,4,1314239,1
4096,2,AB,A,delete,5,4377646,1
4096,2,AB,A,delete,6,1457223,1
4096,2,AB,A,delete,7,2208978,1
4096,2,AB,A,delta,33,54261,0
4096,2,AB,A,delta,34,35033,0
4096,2,AB,A,delta,35,50987,0
4096,2,AB,A,delta,36,69194,0
4096,2,AB,A,delta,37,37586,0
4096,2,AB,A,delta,38,33400,0
4096,2,AB,A,delta,39,34372,0
4096,2,AB,A,delta,40,29474,0
4096,2,AB,A,delta,41,55082,0
4096,2,AB,A,delta,42,28934,0
4096,2,AB,A,delta,43,31156,0
4096,2,AB,A,delta,44,30716,0
4096,2,AB,A,delta,45,35693,1
4096,2,AB,A,delta,46,29304,1
4096,2,AB,A,delta,47,46970,1
4096,2,AB,A,delta,48,31296,1
4096,2,AB,A,delta,49,39319,1
4096,2,AB,A,delta,50,38298,1
4096,2,AB,A,delta,51,36104,1
4096,2,AB,A,delta,52,31077,1
4096,2,AB,A,delta,53,46420,1
4096,2,AB,A,delta,54,31808,1
4096,2,AB,A,delta,55,28934,1
4096,2,AB,A,delta,56,30196,1
4096,2,AB,A,delta,57,27942,1
4096,2,AB,A,delta,58,23846,1
4096,2,AB,A,delta,59,36715,1
4096,2,AB,A,delta,60,32458,1
4096,2,AB,A,delta,61,48062,1
4096,2,AB,A,delta,62,33741,1
4096,2,AB,A,delta,63,33450,1
4096,2,AB,A,delta,64,30546,1
4096,2,AB,A,delta,65,63885,1
4096,2,AB,A,delta,66,33650,1
4096,2,AB,A,delta,67,40901,1
4096,2,AB,A,delta,68,123895,1
4096,2,AB,A,delta,69,37716,1
4096,2,AB,A,delta,70,64086,1
4096,2,AB,A,delta,71,54441,1
4096,2,AB,A,delta,72,37226,1
4096,2,AB,A,delta,73,34061,1
4096,2,AB,A,delta,74,35653,1
4096,2,AB,A,delta,75,36565,1
4096,2,AB,A,delta,76,31066,1
4096,2,AB,A,delta,77,41352,1
4096,2,AB,A,delta,78,36494,1
4096,2,AB,A,delta,79,37035,1
4096,2,AB,A,delta,80,45498,1
4096,2,AB,A,filter,0,401561,0
4096,2,AB,A,filter,1,465337,0
4096,2,AB,A,filter,2,486950,1
4096,2,AB,A,filter,3,457525,1
4096,2,AB,A,filter,4,380300,1
4096,2,AB,A,filter,5,381982,1
4096,2,AB,A,filter,6,526689,1
4096,2,AB,A,filter,7,487720,1
4096,2,AB,A,history,0,1010603,1
4096,2,AB,A,history_point,0,504987,1
4096,2,AB,A,insert,0,1345856,0
4096,2,AB,A,insert,1,1311374,0
4096,2,AB,A,insert,2,1868113,1
4096,2,AB,A,insert,3,1365295,1
4096,2,AB,A,insert,4,1103963,1
4096,2,AB,A,insert,5,1258144,1
4096,2,AB,A,insert,6,1570723,1
4096,2,AB,A,insert,7,1864982,1
4096,2,AB,A,inverse,0,1564192,0
4096,2,AB,A,inverse,1,1345059,0
4096,2,AB,A,inverse,2,1675950,1
4096,2,AB,A,inverse,3,1173627,1
4096,2,AB,A,inverse,4,1360468,1
4096,2,AB,A,inverse,5,1821117,1
4096,2,AB,A,inverse,6,1587788,1
4096,2,AB,A,inverse,7,1511003,1
4096,2,AB,A,mixed,0,1665694,0
4096,2,AB,A,mixed,1,1427107,0
4096,2,AB,A,mixed,2,1566156,1
4096,2,AB,A,mixed,3,1488459,1
4096,2,AB,A,mixed,4,1256121,1
4096,2,AB,A,mixed,5,1480527,1
4096,2,AB,A,mixed,6,2153775,1
4096,2,AB,A,mixed,7,1538423,1
4096,2,AB,A,point,0,38338,0
4096,2,AB,A,point,1,31798,0
4096,2,AB,A,point,2,32709,1
4096,2,AB,A,point,3,36415,1
4096,2,AB,A,point,4,28593,1
4096,2,AB,A,point,5,34281,1
4096,2,AB,A,point,6,38958,1
4096,2,AB,A,point,7,41112,1
4096,2,AB,A,redo,0,1228139,0
4096,2,AB,A,redo,1,1569961,0
4096,2,AB,A,redo,2,1471353,1
4096,2,AB,A,redo,3,1520567,1
4096,2,AB,A,redo,4,1380097,1
4096,2,AB,A,redo,5,2152123,1
4096,2,AB,A,redo,6,2893904,1
4096,2,AB,A,redo,7,1962499,1
4096,2,AB,A,reopen,0,42228855,1
4096,2,AB,A,retry,0,35624,0
4096,2,AB,A,retry,1,32199,0
4096,2,AB,A,retry,2,33290,1
4096,2,AB,A,retry,3,30295,1
4096,2,AB,A,retry,4,26600,1
4096,2,AB,A,retry,5,34912,1
4096,2,AB,A,retry,6,36455,1
4096,2,AB,A,retry,7,39910,1
4096,2,AB,A,seed,0,125365758,1
4096,2,AB,A,top,0,344546,0
4096,2,AB,A,top,1,394882,0
4096,2,AB,A,top,2,402693,1
4096,2,AB,A,top,3,377275,1
4096,2,AB,A,top,4,315833,1
4096,2,AB,A,top,5,327280,1
4096,2,AB,A,top,6,470264,1
4096,2,AB,A,top,7,350094,1
4096,2,AB,A,update,0,1873936,0
4096,2,AB,A,update,1,1243582,0
4096,2,AB,A,update,2,1694137,1
4096,2,AB,A,update,3,1138295,1
4096,2,AB,A,update,4,1166416,1
4096,2,AB,A,update,5,1168290,1
4096,2,AB,A,update,6,1289110,1
4096,2,AB,A,update,7,1610923,1
4096,2,AB,A,watch_init,0,2186073,1
4096,2,AB,B,delete,0,560139,0
4096,2,AB,B,delete,1,421311,0
4096,2,AB,B,delete,2,475643,1
4096,2,AB,B,delete,3,596664,1
4096,2,AB,B,delete,4,895602,1
4096,2,AB,B,delete,5,518366,1
4096,2,AB,B,delete,6,441351,1
4096,2,AB,B,delete,7,718616,1
4096,2,AB,B,delta,33,28713,0
4096,2,AB,B,delta,34,14642,0
4096,2,AB,B,delta,35,30445,0
4096,2,AB,B,delta,36,25318,0
4096,2,AB,B,delta,37,23475,0
4096,2,AB,B,delta,38,23565,0
4096,2,AB,B,delta,39,24176,0
4096,2,AB,B,delta,40,13209,0
4096,2,AB,B,delta,41,23636,0
4096,2,AB,B,delta,42,37336,0
4096,2,AB,B,delta,43,26489,0
4096,2,AB,B,delta,44,25539,0
4096,2,AB,B,delta,45,24457,1
4096,2,AB,B,delta,46,12629,1
4096,2,AB,B,delta,47,23736,1
4096,2,AB,B,delta,48,299218,1
4096,2,AB,B,delta,49,23455,1
4096,2,AB,B,delta,50,24527,1
4096,2,AB,B,delta,51,23265,1
4096,2,AB,B,delta,52,13150,1
4096,2,AB,B,delta,53,23435,1
4096,2,AB,B,delta,54,77596,1
4096,2,AB,B,delta,55,23716,1
4096,2,AB,B,delta,56,23265,1
4096,2,AB,B,delta,57,27992,1
4096,2,AB,B,delta,58,39008,1
4096,2,AB,B,delta,59,30135,1
4096,2,AB,B,delta,60,28874,1
4096,2,AB,B,delta,61,26780,1
4096,2,AB,B,delta,62,25658,1
4096,2,AB,B,delta,63,27902,1
4096,2,AB,B,delta,64,17456,1
4096,2,AB,B,delta,65,31908,1
4096,2,AB,B,delta,66,39860,1
4096,2,AB,B,delta,67,22564,1
4096,2,AB,B,delta,68,26951,1
4096,2,AB,B,delta,69,25538,1
4096,2,AB,B,delta,70,14542,1
4096,2,AB,B,delta,71,27571,1
4096,2,AB,B,delta,72,22514,1
4096,2,AB,B,delta,73,23766,1
4096,2,AB,B,delta,74,21442,1
4096,2,AB,B,delta,75,23876,1
4096,2,AB,B,delta,76,29124,1
4096,2,AB,B,delta,77,25588,1
4096,2,AB,B,delta,78,23455,1
4096,2,AB,B,delta,79,26129,1
4096,2,AB,B,delta,80,25408,1
4096,2,AB,B,filter,0,136325,0
4096,2,AB,B,filter,1,136104,0
4096,2,AB,B,filter,2,134551,1
4096,2,AB,B,filter,3,134421,1
4096,2,AB,B,filter,4,162783,1
4096,2,AB,B,filter,5,136855,1
4096,2,AB,B,filter,6,158116,1
4096,2,AB,B,filter,7,151837,1
4096,2,AB,B,history,0,843433,1
4096,2,AB,B,history_point,0,13741,1
4096,2,AB,B,insert,0,681200,0
4096,2,AB,B,insert,1,605516,0
4096,2,AB,B,insert,2,675917,1
4096,2,AB,B,insert,3,645848,1
4096,2,AB,B,insert,4,667365,1
4096,2,AB,B,insert,5,780569,1
4096,2,AB,B,insert,6,623924,1
4096,2,AB,B,insert,7,704836,1
4096,2,AB,B,inverse,0,454821,0
4096,2,AB,B,inverse,1,546553,0
4096,2,AB,B,inverse,2,600319,1
4096,2,AB,B,inverse,3,766247,1
4096,2,AB,B,inverse,4,619949,1
4096,2,AB,B,inverse,5,466890,1
4096,2,AB,B,inverse,6,504836,1
4096,2,AB,B,inverse,7,553143,1
4096,2,AB,B,mixed,0,676628,0
4096,2,AB,B,mixed,1,501121,0
4096,2,AB,B,mixed,2,657364,1
4096,2,AB,B,mixed,3,561251,1
4096,2,AB,B,mixed,4,774350,1
4096,2,AB,B,mixed,5,2268226,1
4096,2,AB,B,mixed,6,591596,1
4096,2,AB,B,mixed,7,666288,1
4096,2,AB,B,point,0,12789,0
4096,2,AB,B,point,1,5818,0
4096,2,AB,B,point,2,5058,1
4096,2,AB,B,point,3,4927,1
4096,2,AB,B,point,4,4597,1
4096,2,AB,B,point,5,5638,1
4096,2,AB,B,point,6,5769,1
4096,2,AB,B,point,7,4476,1
4096,2,AB,B,redo,0,545817,0
4096,2,AB,B,redo,1,484936,0
4096,2,AB,B,redo,2,598897,1
4096,2,AB,B,redo,3,504085,1
4096,2,AB,B,redo,4,510625,1
4096,2,AB,B,redo,5,441607,1
4096,2,AB,B,redo,6,456865,1
4096,2,AB,B,redo,7,636573,1
4096,2,AB,B,reopen,0,1185576,1
4096,2,AB,B,retry,0,18047,0
4096,2,AB,B,retry,1,15343,0
4096,2,AB,B,retry,2,15153,1
4096,2,AB,B,retry,3,16065,1
4096,2,AB,B,retry,4,17786,1
4096,2,AB,B,retry,5,21793,1
4096,2,AB,B,retry,6,17596,1
4096,2,AB,B,retry,7,15724,1
4096,2,AB,B,seed,0,54431960,1
4096,2,AB,B,top,0,338217,0
4096,2,AB,B,top,1,327130,0
4096,2,AB,B,top,2,319659,1
4096,2,AB,B,top,3,324305,1
4096,2,AB,B,top,4,327440,1
4096,2,AB,B,top,5,348832,1
4096,2,AB,B,top,6,323034,1
4096,2,AB,B,top,7,343965,1
4096,2,AB,B,update,0,617475,0
4096,2,AB,B,update,1,408471,0
4096,2,AB,B,update,2,407511,1
4096,2,AB,B,update,3,604746,1
4096,2,AB,B,update,4,954319,1
4096,2,AB,B,update,5,722942,1
4096,2,AB,B,update,6,659337,1
4096,2,AB,B,update,7,519088,1
4096,2,AB,B,watch_init,0,443064,1
4096,3,BA,B,delete,0,617795,0
4096,3,BA,B,delete,1,516804,0
4096,3,BA,B,delete,2,544646,1
4096,3,BA,B,delete,3,590304,1
4096,3,BA,B,delete,4,553680,1
4096,3,BA,B,delete,5,534470,1
4096,3,BA,B,delete,6,537866,1
4096,3,BA,B,delete,7,361611,1
4096,3,BA,B,delta,33,27861,0
4096,3,BA,B,delta,34,14652,0
4096,3,BA,B,delta,35,41332,0
4096,3,BA,B,delta,36,24116,0
4096,3,BA,B,delta,37,22203,0
4096,3,BA,B,delta,38,26890,0
4096,3,BA,B,delta,39,27101,0
4096,3,BA,B,delta,40,14802,0
4096,3,BA,B,delta,41,23375,0
4096,3,BA,B,delta,42,24226,0
4096,3,BA,B,delta,43,23114,0
4096,3,BA,B,delta,44,23285,0
4096,3,BA,B,delta,45,24427,1
4096,3,BA,B,delta,46,13650,1
4096,3,BA,B,delta,47,23115,1
4096,3,BA,B,delta,48,22924,1
4096,3,BA,B,delta,49,21972,1
4096,3,BA,B,delta,50,22063,1
4096,3,BA,B,delta,51,22864,1
4096,3,BA,B,delta,52,13350,1
4096,3,BA,B,delta,53,23876,1
4096,3,BA,B,delta,54,22554,1
4096,3,BA,B,delta,55,22904,1
4096,3,BA,B,delta,56,22754,1
4096,3,BA,B,delta,57,25008,1
4096,3,BA,B,delta,58,13410,1
4096,3,BA,B,delta,59,26610,1
4096,3,BA,B,delta,60,24757,1
4096,3,BA,B,delta,61,24396,1
4096,3,BA,B,delta,62,22163,1
4096,3,BA,B,delta,63,22313,1
4096,3,BA,B,delta,64,13671,1
4096,3,BA,B,delta,65,24627,1
4096,3,BA,B,delta,66,24046,1
4096,3,BA,B,delta,67,22804,1
4096,3,BA,B,delta,68,21823,1
4096,3,BA,B,delta,69,22434,1
4096,3,BA,B,delta,70,13410,1
4096,3,BA,B,delta,71,23545,1
4096,3,BA,B,delta,72,22784,1
4096,3,BA,B,delta,73,21512,1
4096,3,BA,B,delta,74,23024,1
4096,3,BA,B,delta,75,23335,1
4096,3,BA,B,delta,76,13130,1
4096,3,BA,B,delta,77,24657,1
4096,3,BA,B,delta,78,21812,1
4096,3,BA,B,delta,79,22113,1
4096,3,BA,B,delta,80,21532,1
4096,3,BA,B,filter,0,142334,0
4096,3,BA,B,filter,1,136775,0
4096,3,BA,B,filter,2,137385,1
4096,3,BA,B,filter,3,136034,1
4096,3,BA,B,filter,4,136024,1
4096,3,BA,B,filter,5,155032,1
4096,3,BA,B,filter,6,136775,1
4096,3,BA,B,filter,7,135673,1
4096,3,BA,B,history,0,792277,1
4096,3,BA,B,history_point,0,13290,1
4096,3,BA,B,insert,0,640249,0
4096,3,BA,B,insert,1,753649,0
4096,3,BA,B,insert,2,539127,1
4096,3,BA,B,insert,3,491766,1
4096,3,BA,B,insert,4,664305,1
4096,3,BA,B,insert,5,540118,1
4096,3,BA,B,insert,6,503133,1
4096,3,BA,B,insert,7,504766,1
4096,3,BA,B,inverse,0,452127,0
4096,3,BA,B,inverse,1,428111,0
4096,3,BA,B,inverse,2,467660,1
4096,3,BA,B,inverse,3,475572,1
4096,3,BA,B,inverse,4,689683,1
4096,3,BA,B,inverse,5,485777,1
4096,3,BA,B,inverse,6,418077,1
4096,3,BA,B,inverse,7,415772,1
4096,3,BA,B,mixed,0,503353,0
4096,3,BA,B,mixed,1,479207,0
4096,3,BA,B,mixed,2,435983,1
4096,3,BA,B,mixed,3,539488,1
4096,3,BA,B,mixed,4,542322,1
4096,3,BA,B,mixed,5,457104,1
4096,3,BA,B,mixed,6,548210,1
4096,3,BA,B,mixed,7,486128,1
4096,3,BA,B,point,0,14202,0
4096,3,BA,B,point,1,5398,0
4096,3,BA,B,point,2,5248,1
4096,3,BA,B,point,3,4687,1
4096,3,BA,B,point,4,4607,1
4096,3,BA,B,point,5,5618,1
4096,3,BA,B,point,6,4747,1
4096,3,BA,B,point,7,4857,1
4096,3,BA,B,redo,0,566839,0
4096,3,BA,B,redo,1,674290,0
4096,3,BA,B,redo,2,774260,1
4096,3,BA,B,redo,3,639958,1
4096,3,BA,B,redo,4,679277,1
4096,3,BA,B,redo,5,480981,1
4096,3,BA,B,redo,6,527771,1
4096,3,BA,B,redo,7,462473,1
4096,3,BA,B,reopen,0,1081970,1
4096,3,BA,B,retry,0,18537,0
4096,3,BA,B,retry,1,18097,0
4096,3,BA,B,retry,2,17306,1
4096,3,BA,B,retry,3,15874,1
4096,3,BA,B,retry,4,16875,1
4096,3,BA,B,retry,5,17316,1
4096,3,BA,B,retry,6,16354,1
4096,3,BA,B,retry,7,15343,1
4096,3,BA,B,seed,0,46364579,1
4096,3,BA,B,top,0,358157,0
4096,3,BA,B,top,1,326629,0
4096,3,BA,B,top,2,358226,1
4096,3,BA,B,top,3,349433,1
4096,3,BA,B,top,4,393359,1
4096,3,BA,B,top,5,325348,1
4096,3,BA,B,top,6,344455,1
4096,3,BA,B,top,7,324976,1
4096,3,BA,B,update,0,573659,0
4096,3,BA,B,update,1,597906,0
4096,3,BA,B,update,2,532217,1
4096,3,BA,B,update,3,426059,1
4096,3,BA,B,update,4,596544,1
4096,3,BA,B,update,5,507360,1
4096,3,BA,B,update,6,524906,1
4096,3,BA,B,update,7,377605,1
4096,3,BA,B,watch_init,0,523503,1
4096,3,BA,A,delete,0,1156902,0
4096,3,BA,A,delete,1,1085646,0
4096,3,BA,A,delete,2,1107959,1
4096,3,BA,A,delete,3,1161399,1
4096,3,BA,A,delete,4,1328139,1
4096,3,BA,A,delete,5,1111986,1
4096,3,BA,A,delete,6,1180448,1
4096,3,BA,A,delete,7,1566280,1
4096,3,BA,A,delta,33,81161,0
4096,3,BA,A,delta,34,33880,0
4096,3,BA,A,delta,35,40991,0
4096,3,BA,A,delta,36,30977,0
4096,3,BA,A,delta,37,30996,0
4096,3,BA,A,delta,38,30235,0
4096,3,BA,A,delta,39,30376,0
4096,3,BA,A,delta,40,24757,0
4096,3,BA,A,delta,41,35002,0
4096,3,BA,A,delta,42,27622,0
4096,3,BA,A,delta,43,29263,0
4096,3,BA,A,delta,44,35734,0
4096,3,BA,A,delta,45,27881,1
4096,3,BA,A,delta,46,26209,1
4096,3,BA,A,delta,47,37706,1
4096,3,BA,A,delta,48,27491,1
4096,3,BA,A,delta,49,28443,1
4096,3,BA,A,delta,50,28433,1
4096,3,BA,A,delta,51,27781,1
4096,3,BA,A,delta,52,25718,1
4096,3,BA,A,delta,53,35974,1
4096,3,BA,A,delta,54,27351,1
4096,3,BA,A,delta,55,52939,1
4096,3,BA,A,delta,56,31066,1
4096,3,BA,A,delta,57,28503,1
4096,3,BA,A,delta,58,25368,1
4096,3,BA,A,delta,59,49223,1
4096,3,BA,A,delta,60,29665,1
4096,3,BA,A,delta,61,29294,1
4096,3,BA,A,delta,62,28553,1
4096,3,BA,A,delta,63,27971,1
4096,3,BA,A,delta,64,25067,1
4096,3,BA,A,delta,65,34251,1
4096,3,BA,A,delta,66,26700,1
4096,3,BA,A,delta,67,26390,1
4096,3,BA,A,delta,68,27261,1
4096,3,BA,A,delta,69,25288,1
4096,3,BA,A,delta,70,25949,1
4096,3,BA,A,delta,71,33740,1
4096,3,BA,A,delta,72,26830,1
4096,3,BA,A,delta,73,28593,1
4096,3,BA,A,delta,74,27711,1
4096,3,BA,A,delta,75,26059,1
4096,3,BA,A,delta,76,26280,1
4096,3,BA,A,delta,77,36155,1
4096,3,BA,A,delta,78,29124,1
4096,3,BA,A,delta,79,28863,1
4096,3,BA,A,delta,80,26259,1
4096,3,BA,A,filter,0,464365,0
4096,3,BA,A,filter,1,479488,0
4096,3,BA,A,filter,2,464726,1
4096,3,BA,A,filter,3,387591,1
4096,3,BA,A,filter,4,360890,1
4096,3,BA,A,filter,5,367491,1
4096,3,BA,A,filter,6,349833,1
4096,3,BA,A,filter,7,350055,1
4096,3,BA,A,history,0,912166,1
4096,3,BA,A,history_point,0,493038,1
4096,3,BA,A,insert,0,1443031,0
4096,3,BA,A,insert,1,1224344,0
4096,3,BA,A,insert,2,1151184,1
4096,3,BA,A,insert,3,1099747,1
4096,3,BA,A,insert,4,1490312,1
4096,3,BA,A,insert,5,1214729,1
4096,3,BA,A,insert,6,1067108,1
4096,3,BA,A,insert,7,1264544,1
4096,3,BA,A,inverse,0,1310072,0
4096,3,BA,A,inverse,1,1299746,0
4096,3,BA,A,inverse,2,1168730,1
4096,3,BA,A,inverse,3,1286857,1
4096,3,BA,A,inverse,4,1355415,1
4096,3,BA,A,inverse,5,1315380,1
4096,3,BA,A,inverse,6,1038361,1
4096,3,BA,A,inverse,7,1521778,1
4096,3,BA,A,mixed,0,1717432,0
4096,3,BA,A,mixed,1,1284263,0
4096,3,BA,A,mixed,2,1391534,1
4096,3,BA,A,mixed,3,1243543,1
4096,3,BA,A,mixed,4,1713245,1
4096,3,BA,A,mixed,5,1235420,1
4096,3,BA,A,mixed,6,1263932,1
4096,3,BA,A,mixed,7,1345525,1
4096,3,BA,A,point,0,30196,0
4096,3,BA,A,point,1,27451,0
4096,3,BA,A,point,2,29564,1
4096,3,BA,A,point,3,20911,1
4096,3,BA,A,point,4,30195,1
4096,3,BA,A,point,5,27441,1
4096,3,BA,A,point,6,29143,1
4096,3,BA,A,point,7,26349,1
4096,3,BA,A,redo,0,1610753,0
4096,3,BA,A,redo,1,1286396,0
4096,3,BA,A,redo,2,1143542,1
4096,3,BA,A,redo,3,1334639,1
4096,3,BA,A,redo,4,1138706,1
4096,3,BA,A,redo,5,1144714,1
4096,3,BA,A,redo,6,1301424,1
4096,3,BA,A,redo,7,1178736,1
4096,3,BA,A,reopen,0,36852869,1
4096,3,BA,A,retry,0,31518,0
4096,3,BA,A,retry,1,26159,0
4096,3,BA,A,retry,2,27721,1
4096,3,BA,A,retry,3,50415,1
4096,3,BA,A,retry,4,28823,1
4096,3,BA,A,retry,5,25719,1
4096,3,BA,A,retry,6,26630,1
4096,3,BA,A,retry,7,28312,1
4096,3,BA,A,seed,0,109634695,1
4096,3,BA,A,top,0,344336,0
4096,3,BA,A,top,1,340179,0
4096,3,BA,A,top,2,317336,1
4096,3,BA,A,top,3,299037,1
4096,3,BA,A,top,4,358196,1
4096,3,BA,A,top,5,327381,1
4096,3,BA,A,top,6,345277,1
4096,3,BA,A,top,7,317095,1
4096,3,BA,A,update,0,1504072,0
4096,3,BA,A,update,1,1159036,0
4096,3,BA,A,update,2,1151665,1
4096,3,BA,A,update,3,1075591,1
4096,3,BA,A,update,4,1462511,1
4096,3,BA,A,update,5,1120517,1
4096,3,BA,A,update,6,1093357,1
4096,3,BA,A,update,7,1149667,1
4096,3,BA,A,watch_init,0,3500662,1
```
### c1702-sqlite/gamma
```csv
run,op,cycle,ns
n4096-p0-cfmd,seed,-1,64378175
n4096-p0-cfmd,join,0,3891207
n4096-p0-cfmd,anti,0,1713125
n4096-p0-cfmd,mixed,0,1289942
n4096-p0-cfmd,join,1,3658679
n4096-p0-cfmd,anti,1,1605985
n4096-p0-cfmd,mixed,1,1285645
n4096-p0-cfmd,join,2,3325229
n4096-p0-cfmd,anti,2,1667378
n4096-p0-cfmd,mixed,2,1315571
n4096-p0-cfmd,join,3,3356376
n4096-p0-cfmd,anti,3,1586846
n4096-p0-cfmd,mixed,3,1198976
n4096-p0-cfmd,join,4,3339071
n4096-p0-cfmd,anti,4,1532084
n4096-p0-cfmd,mixed,4,1248840
n4096-p0-cfmd,join,5,3277949
n4096-p0-cfmd,anti,5,1574388
n4096-p0-cfmd,mixed,5,1311023
n4096-p0-cfmd,join,6,3319601
n4096-p0-cfmd,anti,6,1571644
n4096-p0-cfmd,mixed,6,1375240
n4096-p0-cfmd,join,7,3427603
n4096-p0-cfmd,anti,7,1585965
n4096-p0-cfmd,mixed,7,1261670
n4096-p0-cfmd,reopen,-1,22279104
n4096-p0-cfmd,left,-1,606979
n4096-p0-cfmd,right,-1,222113
n4096-p0-cfmd,final_join,-1,3047444
n4096-p0-cfmd,final_anti,-1,1516961
n4096-p0-cfmd,history_admit,-1,112319
n4096-p0-cfmd,history_left,-1,742832
n4096-p0-cfmd,history_right,-1,288672
n4096-p0-cfmd,history_join,-1,3186402
n4096-p0-cfmd,history_anti,-1,1745574
n4096-p0-cfmd,receipts,-1,38168
n4096-p0-sqlite,seed,-1,58423629
n4096-p0-sqlite,join,0,2765151
n4096-p0-sqlite,anti,0,1189231
n4096-p0-sqlite,mixed,0,826042
n4096-p0-sqlite,join,1,2158473
n4096-p0-sqlite,anti,1,1136723
n4096-p0-sqlite,mixed,1,874209
n4096-p0-sqlite,join,2,2078943
n4096-p0-sqlite,anti,2,1136081
n4096-p0-sqlite,mixed,2,755662
n4096-p0-sqlite,join,3,2059875
n4096-p0-sqlite,anti,3,1142962
n4096-p0-sqlite,mixed,3,782372
n4096-p0-sqlite,join,4,2049420
n4096-p0-sqlite,anti,4,1245265
n4096-p0-sqlite,mixed,4,833628
n4096-p0-sqlite,join,5,2042568
n4096-p0-sqlite,anti,5,1134449
n4096-p0-sqlite,mixed,5,817474
n4096-p0-sqlite,join,6,2057551
n4096-p0-sqlite,anti,6,1143372
n4096-p0-sqlite,mixed,6,845656
n4096-p0-sqlite,join,7,2057461
n4096-p0-sqlite,anti,7,1156232
n4096-p0-sqlite,mixed,7,760840
n4096-p0-sqlite,reopen,-1,1278605
n4096-p0-sqlite,left,-1,502051
n4096-p0-sqlite,right,-1,227781
n4096-p0-sqlite,final_join,-1,2069198
n4096-p0-sqlite,final_anti,-1,1149772
n4096-p0-sqlite,history_admit,-1,3967141
n4096-p0-sqlite,history_left,-1,988621
n4096-p0-sqlite,history_right,-1,302493
n4096-p0-sqlite,history_join,-1,2068347
n4096-p0-sqlite,history_anti,-1,1146286
n4096-p0-sqlite,receipts,-1,34151
n4096-p1-cfmd,seed,-1,69747963
n4096-p1-cfmd,join,0,4563284
n4096-p1-cfmd,anti,0,1758261
n4096-p1-cfmd,mixed,0,1425397
n4096-p1-cfmd,join,1,3525396
n4096-p1-cfmd,anti,1,1636403
n4096-p1-cfmd,mixed,1,1367517
n4096-p1-cfmd,join,2,3604970
n4096-p1-cfmd,anti,2,1674382
n4096-p1-cfmd,mixed,2,1368839
n4096-p1-cfmd,join,3,3417961
n4096-p1-cfmd,anti,3,1593647
n4096-p1-cfmd,mixed,3,1367917
n4096-p1-cfmd,join,4,3680137
n4096-p1-cfmd,anti,4,1562398
n4096-p1-cfmd,mixed,4,1337280
n4096-p1-cfmd,join,5,3591870
n4096-p1-cfmd,anti,5,1570832
n4096-p1-cfmd,mixed,5,1394679
n4096-p1-cfmd,join,6,3763496
n4096-p1-cfmd,anti,6,1551221
n4096-p1-cfmd,mixed,6,1465398
n4096-p1-cfmd,join,7,3309973
n4096-p1-cfmd,anti,7,1560555
n4096-p1-cfmd,mixed,7,1222512
n4096-p1-cfmd,reopen,-1,22385651
n4096-p1-cfmd,left,-1,586348
n4096-p1-cfmd,right,-1,215744
n4096-p1-cfmd,final_join,-1,3356235
n4096-p1-cfmd,final_anti,-1,1528185
n4096-p1-cfmd,history_admit,-1,98202
n4096-p1-cfmd,history_left,-1,672881
n4096-p1-cfmd,history_right,-1,292342
n4096-p1-cfmd,history_join,-1,3033876
n4096-p1-cfmd,history_anti,-1,1661822
n4096-p1-cfmd,receipts,-1,28384
n4096-p1-sqlite,seed,-1,60272722
n4096-p1-sqlite,join,0,2335257
n4096-p1-sqlite,anti,0,1150373
n4096-p1-sqlite,mixed,0,750944
n4096-p1-sqlite,join,1,2171873
n4096-p1-sqlite,anti,1,1278976
n4096-p1-sqlite,mixed,1,667439
n4096-p1-sqlite,join,2,2064051
n4096-p1-sqlite,anti,2,1239937
n4096-p1-sqlite,mixed,2,664294
n4096-p1-sqlite,join,3,2141767
n4096-p1-sqlite,anti,3,1976930
n4096-p1-sqlite,mixed,3,715021
n4096-p1-sqlite,join,4,2048839
n4096-p1-sqlite,anti,4,1209661
n4096-p1-sqlite,mixed,4,704966
n4096-p1-sqlite,join,5,2280435
n4096-p1-sqlite,anti,5,1255961
n4096-p1-sqlite,mixed,5,656152
n4096-p1-sqlite,join,6,2201427
n4096-p1-sqlite,anti,6,1147869
n4096-p1-sqlite,mixed,6,686739
n4096-p1-sqlite,join,7,2032824
n4096-p1-sqlite,anti,7,2020926
n4096-p1-sqlite,mixed,7,820519
n4096-p1-sqlite,reopen,-1,1206387
n4096-p1-sqlite,left,-1,528111
n4096-p1-sqlite,right,-1,188272
n4096-p1-sqlite,final_join,-1,2150530
n4096-p1-sqlite,final_anti,-1,1143683
n4096-p1-sqlite,history_admit,-1,3843787
n4096-p1-sqlite,history_left,-1,925446
n4096-p1-sqlite,history_right,-1,299588
n4096-p1-sqlite,history_join,-1,2094927
n4096-p1-sqlite,history_anti,-1,1175991
n4096-p1-sqlite,receipts,-1,21633
n4096-p2-cfmd,seed,-1,60630865
n4096-p2-cfmd,join,0,3978238
n4096-p2-cfmd,anti,0,1778343
n4096-p2-cfmd,mixed,0,1334977
n4096-p2-cfmd,join,1,3531677
n4096-p2-cfmd,anti,1,1591774
n4096-p2-cfmd,mixed,1,1174838
n4096-p2-cfmd,join,2,3309743
n4096-p2-cfmd,anti,2,1604664
n4096-p2-cfmd,mixed,2,1221661
n4096-p2-cfmd,join,3,3403047
n4096-p2-cfmd,anti,3,1642813
n4096-p2-cfmd,mixed,3,1228742
n4096-p2-cfmd,join,4,3470782
n4096-p2-cfmd,anti,4,1561557
n4096-p2-cfmd,mixed,4,1207259
n4096-p2-cfmd,join,5,3632293
n4096-p2-cfmd,anti,5,1560386
n4096-p2-cfmd,mixed,5,1200133
n4096-p2-cfmd,join,6,3521080
n4096-p2-cfmd,anti,6,1615320
n4096-p2-cfmd,mixed,6,1614610
n4096-p2-cfmd,join,7,3371398
n4096-p2-cfmd,anti,7,1789300
n4096-p2-cfmd,mixed,7,1689355
n4096-p2-cfmd,reopen,-1,22280928
n4096-p2-cfmd,left,-1,778104
n4096-p2-cfmd,right,-1,217146
n4096-p2-cfmd,final_join,-1,3042730
n4096-p2-cfmd,final_anti,-1,1632587
n4096-p2-cfmd,history_admit,-1,108318
n4096-p2-cfmd,history_left,-1,832578
n4096-p2-cfmd,history_right,-1,267915
n4096-p2-cfmd,history_join,-1,3123685
n4096-p2-cfmd,history_anti,-1,2064525
n4096-p2-cfmd,receipts,-1,33672
n4096-p2-sqlite,seed,-1,57129670
n4096-p2-sqlite,join,0,2276474
n4096-p2-sqlite,anti,0,1273060
n4096-p2-sqlite,mixed,0,698111
n4096-p2-sqlite,join,1,2134434
n4096-p2-sqlite,anti,1,1502306
n4096-p2-sqlite,mixed,1,709218
n4096-p2-sqlite,join,2,2347914
n4096-p2-sqlite,anti,2,1178253
n4096-p2-sqlite,mixed,2,633510
n4096-p2-sqlite,join,3,2133813
n4096-p2-sqlite,anti,3,1231416
n4096-p2-sqlite,mixed,3,655074
n4096-p2-sqlite,join,4,2036812
n4096-p2-sqlite,anti,4,1354527
n4096-p2-sqlite,mixed,4,628152
n4096-p2-sqlite,join,5,2145191
n4096-p2-sqlite,anti,5,1188099
n4096-p2-sqlite,mixed,5,676046
n4096-p2-sqlite,join,6,2039377
n4096-p2-sqlite,anti,6,1210313
n4096-p2-sqlite,mixed,6,647832
n4096-p2-sqlite,join,7,2051375
n4096-p2-sqlite,anti,7,1146635
n4096-p2-sqlite,mixed,7,848574
n4096-p2-sqlite,reopen,-1,1432277
n4096-p2-sqlite,left,-1,488316
n4096-p2-sqlite,right,-1,175952
n4096-p2-sqlite,final_join,-1,2316135
n4096-p2-sqlite,final_anti,-1,1133414
n4096-p2-sqlite,history_admit,-1,3535002
n4096-p2-sqlite,history_left,-1,1053280
n4096-p2-sqlite,history_right,-1,301547
n4096-p2-sqlite,history_join,-1,2245706
n4096-p2-sqlite,history_anti,-1,1175530
n4096-p2-sqlite,receipts,-1,20171
n4096-p3-cfmd,seed,-1,62991143
n4096-p3-cfmd,join,0,4004338
n4096-p3-cfmd,anti,0,1625646
n4096-p3-cfmd,mixed,0,1319813
n4096-p3-cfmd,join,1,3437290
n4096-p3-cfmd,anti,1,1571683
n4096-p3-cfmd,mixed,1,1214320
n4096-p3-cfmd,join,2,3434476
n4096-p3-cfmd,anti,2,1688203
n4096-p3-cfmd,mixed,2,1391373
n4096-p3-cfmd,join,3,3408736
n4096-p3-cfmd,anti,3,1547305
n4096-p3-cfmd,mixed,3,1520594
n4096-p3-cfmd,join,4,3398270
n4096-p3-cfmd,anti,4,1574988
n4096-p3-cfmd,mixed,4,1365444
n4096-p3-cfmd,join,5,3750565
n4096-p3-cfmd,anti,5,1559865
n4096-p3-cfmd,mixed,5,1381568
n4096-p3-cfmd,join,6,3380172
n4096-p3-cfmd,anti,6,1654931
n4096-p3-cfmd,mixed,6,1254292
n4096-p3-cfmd,join,7,3396458
n4096-p3-cfmd,anti,7,1512241
n4096-p3-cfmd,mixed,7,1400517
n4096-p3-cfmd,reopen,-1,20976449
n4096-p3-cfmd,left,-1,616233
n4096-p3-cfmd,right,-1,221102
n4096-p3-cfmd,final_join,-1,2963277
n4096-p3-cfmd,final_anti,-1,1511419
n4096-p3-cfmd,history_admit,-1,102589
n4096-p3-cfmd,history_left,-1,707114
n4096-p3-cfmd,history_right,-1,268766
n4096-p3-cfmd,history_join,-1,3671503
n4096-p3-cfmd,history_anti,-1,1721194
n4096-p3-cfmd,receipts,-1,32911
n4096-p3-sqlite,seed,-1,60184369
n4096-p3-sqlite,join,0,2545981
n4096-p3-sqlite,anti,0,1352594
n4096-p3-sqlite,mixed,0,767548
n4096-p3-sqlite,join,1,2256183
n4096-p3-sqlite,anti,1,1398454
n4096-p3-sqlite,mixed,1,666402
n4096-p3-sqlite,join,2,2420306
n4096-p3-sqlite,anti,2,1138532
n4096-p3-sqlite,mixed,2,700344
n4096-p3-sqlite,join,3,2099259
n4096-p3-sqlite,anti,3,1241222
n4096-p3-sqlite,mixed,3,703789
n4096-p3-sqlite,join,4,2052226
n4096-p3-sqlite,anti,4,1209141
n4096-p3-sqlite,mixed,4,751473
n4096-p3-sqlite,join,5,2442250
n4096-p3-sqlite,anti,5,1168138
n4096-p3-sqlite,mixed,5,690078
n4096-p3-sqlite,join,6,2258486
n4096-p3-sqlite,anti,6,1161928
n4096-p3-sqlite,mixed,6,704560
n4096-p3-sqlite,join,7,2211594
n4096-p3-sqlite,anti,7,1173666
n4096-p3-sqlite,mixed,7,696007
n4096-p3-sqlite,reopen,-1,1254342
n4096-p3-sqlite,left,-1,495036
n4096-p3-sqlite,right,-1,183644
n4096-p3-sqlite,final_join,-1,2260139
n4096-p3-sqlite,final_anti,-1,1342598
n4096-p3-sqlite,history_admit,-1,3961932
n4096-p3-sqlite,history_left,-1,1107615
n4096-p3-sqlite,history_right,-1,389173
n4096-p3-sqlite,history_join,-1,2088052
n4096-p3-sqlite,history_anti,-1,1241732
n4096-p3-sqlite,receipts,-1,23496
```
