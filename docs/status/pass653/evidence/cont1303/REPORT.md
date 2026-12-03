# CONT1303 — exact owned batch for retained history

UTC начала 2026-12-03T19:16:38+00:00, cut 2026-12-03T19:40:01.769430+00:00, wall clock 1403s. Exact release measurement c1706 vs previous CONT c1705; selected source c1706. Original c1700 17/17; actual scoped original tests below, not new broad certification. PASS653 SQLite gate OPEN (6/7 original).

Scheduled 19:36:38 UTC cut did not fire because the execution turn and its pending command sessions were interrupted. This is the actual UTC cut after resumption at 19:37:56, not a backdated result. The restart reused completed paired matrices, exact large ladder and public tests, resumed only scoped recovery. Wall elapsed includes the interruption; it is not CPU time.

## Результат
Private persistent ordered upsert holds the exact original stable separator intervals for the complete batch and keeps resolver calls in strict input order. When retained input page is uniquely held by the same allocator issuer, its nonstructural changes use private in-place mutation; old pinned or foreign allocator pages use the original COW merge. Splits and bounds remain unchanged. No wire change or query fallback. Independent original BTreeMap oracle checks old pins, all ranks, scattered and dense edits, malformed/upstream abort; allocator-domain test measured 133,248 to 0 requested bytes in 2,048 exact same-key replacements in a privately owned 4,096 map. This does not measure large peak storage.
Exact two focused optimized-map tests, exit 0. Runtime and original scoped statuses below. No broader SQL-closure or format evidence from pointer equality.

## Exact original admission regression status
c1705 scoped original passes {'c1705-zdm-cont1685_real_writers_queue': '0', 'c1705-zdm-cont1696_archived_query': '0', 'c1705-zdm-cont1548_sparse_lineage_rechecks': '0', 'c1705-zdm-cont1697_nonrelation_proof': '0', 'c1705-zdm-cont1703_partition_': '0', 'c1705-zdm-cont1236_integrated_': '0'}. c1706 scoped original targeted passes {'c1706-zdm-cont1696_archived_query': '0', 'c1706-zdm-cont1703_partition_': '0', 'c1706-zdm-cont1548_sparse_lineage_rechecks': '0', 'c1706-zdm-cont1697_nonrelation_proof': '0', 'c1706-zdm-cont1685_real_writers_queue': '0', 'c1706-zdm-cont1236_integrated_': '0'}. #16 original 30 source plus 42 migration points if original 3 tests pass; no broad workspace claim. Scoped registration only alters unrelated tests in working copy, restored before switching source. RLIMIT_DATA 4 GiB, not cgroup certification.

## Сопоставимость и полный N4096
Rust 1.100.0 offline --locked release -j2 (test release -j1), SQLite 3.46.1 C -O3, 4 AB/BA CPU0, 8 cycles of which 2 warm-ups, original exact scalar effect/ρ and Γ/Bag output oracles. Same page-cache conditions; matched reopen warm OS cache, new runtime. WAL/FULL, no autocheckpoint close. Separate runtime windows excluding compilation and profiling. SQLite diagnostics do not implement full CFMD typed custody/causal contract.
c1706 pair window 2026-12-03T19:14:27Z → 2026-12-03T19:14:37Z. Exact process statuses {'release': '0', 'scalar-sqlite': '0', 'gamma-sqlite': '0', 'scalar-previous': '0', 'gamma-previous': '0', 'scope-tests': '0', 'owned-oracle-test': '0'}; six scope integration targets 28/28, exit 0. No historical CONT1125 data represented as contemporary.

| Operation | SQLite ms | c1706 ms | c1706/SQLite paired min–max | c1705 paired ms | c1706/c1705 paired | c1705/SQLite fresh baseline |
|---|---:|---:|---:|---:|---:|---:|
| Γ/Bag historical admission | 3.8272 | 0.1417 | 0.038× [0.018–0.042] | 0.1254 | 1.086× [0.910–2.499] | 0.037× [0.028–0.042] |
| Γ/Bag historical right | 0.3626 | 0.2685 | 0.732× [0.399–0.803] | 0.3459 | 0.909× [0.622–2.881] | 0.819× [0.747–1.559] |
| Γ/Bag historical left | 1.1501 | 0.7241 | 0.650× [0.195–0.760] | 0.6871 | 1.125× [0.571–1.239] | 0.735× [0.673–0.913] |
| Γ/Bag receipts | 0.0323 | 0.0354 | 1.139× [0.160–2.106] | 0.0321 | 1.323× [1.152–1.520] | 1.880× [0.851–2.163] |
| Delta | 0.0254 | 0.0284 | 1.084× [1.001–1.167] | 0.0270 | 1.012× [0.929–1.024] | 1.238× [1.121–1.381] |
| Γ/Bag final antijoin | 1.2014 | 1.5714 | 1.305× [0.928–1.331] | 1.6017 | 1.220× [1.005–1.491] | 1.326× [1.224–2.096] |
| Γ/Bag seed | 65.7271 | 98.6006 | 1.464× [1.209–6.092] | 67.9881 | 0.958× [0.876–1.029] | 1.121× [1.039–1.166] |
| Γ/Bag historical join | 2.1956 | 3.6933 | 1.623× [1.288–1.725] | 4.0206 | 1.036× [0.870–1.154] | 1.694× [1.641–2.103] |
| Γ/Bag left scan | 0.5552 | 0.6240 | 1.093× [0.573–1.127] | 0.6128 | 1.155× [0.981–1.328] | 1.161× [0.971–1.385] |
| Γ/Bag final join | 2.2200 | 3.7992 | 1.597× [1.248–1.953] | 3.7523 | 0.955× [0.935–1.051] | 1.771× [1.649–1.922] |
| History | 0.8905 | 0.7933 | 0.919× [0.772–1.080] | 0.8208 | 0.870× [0.832–0.895] | 0.983× [0.752–3.395] |
| Γ/Bag right scan | 0.2176 | 0.2422 | 1.042× [0.740–1.414] | 0.2408 | 0.975× [0.766–1.265] | 1.257× [1.195–1.414] |
| Γ/Bag historical antijoin | 1.2616 | 1.8002 | 1.382× [0.997–1.648] | 1.7248 | 1.216× [1.065–1.379] | 1.480× [1.409–1.778] |
| Γ/Bag join | 2.2022 | 3.8994 | 1.619× [1.275–1.902] | 3.5630 | 0.967× [0.903–1.103] | 1.758× [1.659–4.052] |
| Retry | 0.0192 | 0.0268 | 1.386× [1.307–1.551] | 0.0281 | 0.951× [0.888–0.984] | 1.756× [1.672–1.812] |
| Γ/Bag antijoin | 1.2431 | 1.7510 | 1.294× [1.047–1.495] | 1.6252 | 1.013× [0.959–1.082] | 1.371× [1.360–2.094] |
| Delete | 0.7114 | 1.4077 | 2.080× [1.851–2.109] | 1.2546 | 0.967× [0.868–1.072] | 2.588× [1.652–3.459] |
| Γ/Bag mixed transaction | 0.9545 | 1.9584 | 1.914× [1.152–2.408] | 1.3048 | 1.019× [0.871–1.272] | 1.936× [1.754–10.779] |
| Insert | 0.7117 | 1.5087 | 2.202× [1.733–2.342] | 1.3816 | 0.968× [0.904–1.051] | 2.284× [1.957–2.373] |
| Update | 0.6591 | 1.3657 | 2.210× [1.711–2.264] | 1.3574 | 0.946× [0.760–1.020] | 2.612× [1.844–3.309] |
| Scalar mixed transaction | 0.6238 | 1.5466 | 2.445× [2.100–2.849] | 1.7468 | 0.853× [0.673–0.974] | 2.473× [2.050–2.644] |
| Redo | 0.6186 | 1.4812 | 2.449× [2.009–2.494] | 1.3942 | 0.909× [0.869–1.019] | 2.746× [1.766–3.115] |
| Inverse | 0.6382 | 1.4856 | 2.218× [1.968–2.572] | 1.4783 | 0.873× [0.809–1.023] | 2.336× [2.263–2.894] |
| Ordered top with ties | 0.3607 | 0.3117 | 0.821× [0.783–0.966] | 0.3380 | 0.891× [0.857–0.924] | 0.974× [0.928–1.027] |
| Filter | 0.1482 | 0.3879 | 2.645× [2.540–3.121] | 0.4543 | 0.926× [0.742–0.978] | 2.777× [2.642–2.911] |
| Scalar seed | 47.8146 | 111.8451 | 2.318× [2.220–2.536] | 126.0594 | 0.892× [0.202–1.199] | 2.833× [2.478–11.825] |
| Point | 0.0054 | 0.0298 | 5.866× [4.696–5.910] | 0.0301 | 0.959× [0.815–1.041] | 5.409× [4.977–6.905] |
| Watch init | 0.4802 | 2.4207 | 4.979× [4.531–6.026] | 2.6032 | 0.870× [0.367–1.117] | 5.674× [5.311–21.220] |
| Γ/Bag reopen | 1.4835 | 24.8111 | 16.951× [1.157–18.259] | 21.7929 | 1.036× [0.931–1.101] | 16.809× [15.964–19.257] |
| Historical point | 0.0145 | 0.3523 | 25.328× [18.194–33.848] | 0.3106 | 1.081× [0.377–1.952] | 20.525× [6.415–62.957] |
| Scalar reopen | 1.2455 | 30.8805 | 25.885× [23.476–29.361] | 37.3701 | 0.857× [0.693–0.975] | 29.170× [24.899–31.116] |
Порог 1.5×: медианы 14/31; все четыре пары на операцию 10/31.
Порог 3×: медианы 26/31; все четыре пары на операцию 24/31.

## Absolute target gap priorities (raw engine medians)
Time difference uses CFMD ms minus 1.5 times SQLite ms from the same N4096 release window. This is a ranking of elapsed cost only, not a pass criterion.
- Scalar seed: 111.8451 ms vs 47.8146 ms, excess 40.1232 ms.
- Scalar reopen: 30.8805 ms vs 1.2455 ms, excess 29.0122 ms.
- Γ/Bag reopen: 24.8111 ms vs 1.4835 ms, excess 22.5858 ms.
- Watch init: 2.4207 ms vs 0.4802 ms, excess 1.7004 ms.
- Scalar mixed transaction: 1.5466 ms vs 0.6238 ms, excess 0.6108 ms.
- Γ/Bag join: 3.8994 ms vs 2.2022 ms, excess 0.5961 ms.

Largest remaining absolute excess is Scalar seed; reopen is still the worst latency ratio class and the next largest two absolute gaps. c1706 matched vs c1705 and fresh separately vs SQLite are different benchmark windows; do not multiply their medians or label all rows faster. Report exact paired bounds, including the largest Scalar/Γ cold and Historical-point tails and any independent Γ receipt changes.

### N4096 process resource evidence, plain release
- c1706-sqlite/scalar/A peak process RSS KiB samples [31640, 31640, 31640, 31632]; (CPU user,sys) s [(0.12, 0.03), (0.12, 0.03), (0.13, 0.01), (0.13, 0.01)].
- c1706-sqlite/scalar/B peak process RSS KiB samples [2304, 2304, 2304, 2304]; (CPU user,sys) s [(0.03, 0.01), (0.04, 0.0), (0.03, 0.01), (0.03, 0.0)].
- c1706-sqlite/gamma/cfmd peak process RSS KiB samples [28604, 28392, 28392, 28600]; (CPU user,sys) s not recorded in Γ timing harness.
- c1706-sqlite/gamma/sqlite peak process RSS KiB samples [3140, 3132, 3136, 3136]; (CPU user,sys) s not recorded in Γ timing harness.
- c1706-previous/scalar/A peak process RSS KiB samples [31428, 31292, 31784, 31636]; (CPU user,sys) s [(0.13, 0.01), (0.14, 0.03), (0.14, 0.01), (0.13, 0.02)].
- c1706-previous/scalar/B peak process RSS KiB samples [31892, 32136, 31828, 31840]; (CPU user,sys) s [(0.16, 0.0), (0.16, 0.01), (0.44, 0.06), (0.16, 0.02)].
- c1706-previous/gamma/cfmd peak process RSS KiB samples [28220, 28344, 28748, 28216]; (CPU user,sys) s not recorded in Γ timing harness.
- c1706-previous/gamma/sqlite peak process RSS KiB samples [28276, 28564, 28676, 28372]; (CPU user,sys) s not recorded in Γ timing harness.
- c1705-sqlite/scalar/A peak process RSS KiB samples [31416, 31432, 31456, 31564]; (CPU user,sys) s [(0.15, 0.03), (0.13, 0.03), (0.46, 0.09), (0.12, 0.02)].
- c1705-sqlite/scalar/B peak process RSS KiB samples [2304, 2304, 2304, 2304]; (CPU user,sys) s [(0.04, 0.0), (0.03, 0.0), (0.03, 0.0), (0.03, 0.0)].
- c1705-sqlite/gamma/cfmd peak process RSS KiB samples [28388, 28632, 28408, 28612]; (CPU user,sys) s not recorded in Γ timing harness.
- c1705-sqlite/gamma/sqlite peak process RSS KiB samples [3140, 3136, 3136, 3136]; (CPU user,sys) s not recorded in Γ timing harness.

## Large native-memory ladder
Scalar matched public authoritative seed N, 128 rows/transaction, five exact sample values, final COUNT and separate fresh-process reopen. Γ/Bag large scoped independently checked left/right/Join/AntiJoin masses over original case-insensitive fixture; prior c1705 and current c1706; exact 31 raw N4096 matrix above remains independent. Phase rss/io every ~10ms, PSS every ~50ms (extra steady); separate RSS and PSS peaks need not coincide. Native launcher forks engine only after exec small C control image; target wait4 avoids Python inherited ~7 MiB HWM floor observed in CONT1299; for SQLite prefer revised native HWM in this report and explicit per-image /proc peaks from CONT1299, not the old wrapper value. CPU0; separate processes; warm OS cache across seed→reopen, no artificial drop-cache. CFMD flags and SQLite original WAL/FULL/no-close-checkpoint. Timeout scalar600s/Γ180s, watchdog sampled 4 GiB target RSS, native RLIMIT_AS 6 GiB, host remaining 1.5 GiB MemAvailable and ≥3 GiB disk; guarded failures never converted to values. Native memory unlike SQLite WAL cache stays hot; physical/causal guarantees differ, no equivalence claim beyond exact observable operation.

| Workload/engine | N | Phase | exit/oracle | abort | phase seconds | native HWM KiB | phase RSS anon/file/shm KiB | phase PSS anon/file/shm KiB | steady RSS KiB | Γ verification seconds/RSS (KiB) |
|---|---:|---|---|---|---:|---:|---:|---:|---:|---|
| gamma-1705-131072 | 131072 | reopen | 0/True | — | 1.217 | 240892 | 194044/17208/0 | 194168/16588/0 | 212220 | join 0.356s/236932KiB, anti 0.094s/240732KiB |
| gamma-1705-131072 | 131072 | seed | 0/True | — | 2.991 | 246484 | 199940/17428/0 | 197396/16805/0 | 218152 | join 0.342s/242776KiB, anti 0.079s/246252KiB |
| gamma-1705-32768 | 32768 | reopen | 0/True | — | 0.414 | 73824 | 48796/16744/0 | 47804/16124/0 | 65900 | join 0.073s/72868KiB, anti 0.017s/73772KiB |
| gamma-1705-32768 | 32768 | seed | 0/True | — | 0.585 | 75492 | 49780/17400/0 | 47840/16777/0 | 67956 | join 0.074s/74824KiB, anti 0.021s/75148KiB |
| gamma-1706-131072 | 131072 | reopen | 0/True | — | 1.121 | 240396 | 194336/16712/0 | 192224/16092/0 | 211856 | join 0.539s/236376KiB, anti 0.110s/240428KiB |
| gamma-1706-131072 | 131072 | seed | 0/True | — | 2.788 | 246556 | 199940/17500/0 | 199956/16877/0 | 218232 | join 0.469s/242924KiB, anti 0.100s/246364KiB |
| gamma-1706-32768 | 32768 | reopen | 0/True | — | 0.228 | 74160 | 48412/16892/0 | 47416/16272/0 | 66112 | join 0.066s/73216KiB, anti 0.017s/74040KiB |
| gamma-1706-32768 | 32768 | seed | 0/True | — | 0.546 | 75688 | 50168/17500/0 | 47068/16877/0 | 68064 | join 0.065s/74868KiB, anti 0.017s/75568KiB |
| gamma-sqlite-131072 | 131072 | reopen | 0/True | — | 0.043 | 4096 | 268/1472/0 | —/—/— | 2092 | join 0.056s/4112KiB, anti 0.062s/4112KiB |
| gamma-sqlite-131072 | 131072 | seed | 0/True | — | 2.369 | 4480 | 2764/1872/0 | 2764/1181/0 | 4636 | join 0.060s/4644KiB, anti 0.055s/4644KiB |
| gamma-sqlite-32768 | 32768 | reopen | 0/True | — | 0.021 | 2944 | 284/1376/0 | —/—/— | 1968 | join 0.010s/2976KiB, anti 0.010s/—KiB |
| gamma-sqlite-32768 | 32768 | seed | 0/True | — | 0.528 | 4352 | 2748/1744/0 | 2748/1053/0 | 4492 | join 0.012s/4500KiB, anti 0.010s/4500KiB |
| scalar-1705-1000000 | 1000000 | reopen | 0/True | — | 50.346 | 1959220 | 1810268/16652/0 | 1810068/16024/0 | 1828144 | — |
| scalar-1705-1000000 | 1000000 | seed | 0/True | — | 90.051 | 1945696 | 1794552/18912/0 | 1794432/18286/0 | 1813528 | — |
| scalar-1705-131072 | 131072 | reopen | 0/True | — | 2.608 | 272044 | 236600/16820/0 | 235204/16200/0 | 254684 | — |
| scalar-1705-131072 | 131072 | seed | 0/True | — | 6.772 | 270860 | 234920/18572/0 | 233376/17950/0 | 254008 | — |
| scalar-1705-131072-repeat | 131072 | reopen | 0/True | — | 2.664 | 272588 | 236552/17236/0 | 235672/16616/0 | 255100 | — |
| scalar-1705-131072-repeat | 131072 | seed | 0/True | — | 6.990 | 271472 | 234956/19376/0 | 234692/18750/0 | 254752 | — |
| scalar-1705-32768 | 32768 | reopen | 0/True | — | 0.375 | 82044 | 59140/16852/0 | 59208/16232/0 | 77588 | — |
| scalar-1705-32768 | 32768 | seed | 0/True | — | 1.399 | 82116 | 59420/18756/0 | 58840/18133/0 | 78468 | — |
| scalar-1705-4096 | 4096 | reopen | 0/True | — | 0.030 | 27240 | 6568/17364/0 | —/—/— | 26560 | — |
| scalar-1705-4096 | 4096 | seed | 0/True | — | 0.135 | 27760 | 8096/19312/0 | 6540/18689/0 | 27844 | — |
| scalar-1706-1000000 | 1000000 | reopen | 0/True | — | 43.083 | 1968412 | 1819088/17184/0 | 1818216/16562/0 | 1837472 | — |
| scalar-1706-1000000 | 1000000 | seed | 0/True | — | 87.833 | 1945584 | 1794496/18800/0 | 1794504/18177/0 | 1813280 | — |
| scalar-1706-131072 | 131072 | reopen | 0/True | — | 2.613 | 272180 | 236556/16828/0 | 236644/16206/0 | 254784 | — |
| scalar-1706-131072 | 131072 | seed | 0/True | — | 6.470 | 270960 | 234944/18800/0 | 233680/18174/0 | 254196 | — |
| scalar-1706-131072-repeat | 131072 | reopen | 0/True | — | 2.276 | 272168 | 236552/16820/0 | 236640/16198/0 | 254768 | — |
| scalar-1706-131072-repeat | 131072 | seed | 0/True | — | 7.428 | 271044 | 234952/18820/0 | 233836/18194/0 | 254284 | — |
| scalar-1706-32768 | 32768 | reopen | 0/True | — | 0.424 | 82244 | 58964/16896/0 | 55268/16276/0 | 77672 | — |
| scalar-1706-32768 | 32768 | seed | 0/True | — | 1.413 | 82508 | 59472/19020/0 | 58732/18397/0 | 78816 | — |
| scalar-1706-4096 | 4096 | reopen | 0/True | — | 0.029 | 27112 | 6828/17140/0 | —/—/— | 26392 | — |
| scalar-1706-4096 | 4096 | seed | 0/True | — | 0.118 | 27500 | 8248/18924/0 | 7616/18301/0 | 27404 | — |
| scalar-sqlite-1000000 | 1000000 | reopen | 0/True | — | 0.132 | 4736 | 268/2172/0 | 268/1307/0 | 2872 | — |
| scalar-sqlite-1000000 | 1000000 | seed | 0/True | — | 14.047 | 5248 | 2708/2596/0 | 2708/1912/0 | 5304 | — |
| scalar-sqlite-131072 | 131072 | reopen | 0/True | — | 0.022 | 3200 | 272/1404/0 | —/—/— | 2356 | — |
| scalar-sqlite-131072 | 131072 | seed | 0/True | — | 1.352 | 4480 | 2688/1796/0 | 2688/1109/0 | 4484 | — |
| scalar-sqlite-131072-repeat | 131072 | reopen | 0/True | — | 0.022 | 3200 | 268/1404/0 | —/—/— | 2036 | — |
| scalar-sqlite-131072-repeat | 131072 | seed | 0/True | — | 1.366 | 4480 | 2688/1796/0 | 2688/1109/0 | 4484 | — |
| scalar-sqlite-32768 | 32768 | reopen | 0/True | — | 0.006 | 2048 | —/—/— | —/—/— | 1940 | — |
| scalar-sqlite-32768 | 32768 | seed | 0/True | — | 0.394 | 4096 | 2496/1692/0 | 2240/1016/0 | 4196 | — |
| scalar-sqlite-4096 | 4096 | reopen | 0/True | — | 0.001 | 1792 | —/—/— | —/—/— | 1940 | — |
| scalar-sqlite-4096 | 4096 | seed | 0/True | — | 0.061 | 2176 | 544/1692/0 | 508/1016/0 | 2276 | — |

- Scalar 4,096 seed: 27,760 → 27,500 KiB (+0.94% decrease); native SQLite 2176 KiB. No extrapolation.
- Scalar 4,096 reopen: 27,240 → 27,112 KiB (+0.47% decrease); native SQLite 1792 KiB. No extrapolation.
- Scalar 32,768 seed: 82,116 → 82,508 KiB (-0.48% decrease); native SQLite 4096 KiB. No extrapolation.
- Scalar 32,768 reopen: 82,044 → 82,244 KiB (-0.24% decrease); native SQLite 2048 KiB. No extrapolation.
- Scalar 131,072 seed: 270,860 → 270,960 KiB (-0.04% decrease); native SQLite 4480 KiB. No extrapolation.
- Scalar 131,072 reopen: 272,044 → 272,180 KiB (-0.05% decrease); native SQLite 3200 KiB. No extrapolation.
- Scalar 1,000,000 seed: 1,945,696 → 1,945,584 KiB (+0.01% decrease); native SQLite 5248 KiB. No extrapolation.
- Scalar 1,000,000 reopen: 1,959,220 → 1,968,412 KiB (-0.47% decrease); native SQLite 4736 KiB. No extrapolation.

The large release 1M result is one pair. Reopen RSS need not move in the direction of cumulative requested bytes; c1706 does not claim smaller steady peak. The N131072 allocator-control seed totals are byte-identical; variable seed wall ratios are not attributed to the privately consuming replay patch.
- Separate N131072 instrumented seed: Global live 213,308,703 → 213,308,703 B; cumulative requested 2,889,341,156 → 2,889,341,156 B. These are native allocator counters, not timing samples.
- Separate N131072 instrumented reopen: Global live 217,785,753 → 217,782,897 B; cumulative requested 1,220,951,989 → 1,090,026,493 B. These are native allocator counters, not timing samples.
c1706 original #16 exactly 72/72 physical crash points; test harness 3 passed with original source/migration workers. Other original test filters with 0 exits above have independent exact archive/lineage/fence scope.

## Independent Γ regression control
Reversed c1705/c1706 run status pending. Do not multiply matrix windows. Reopen gains are Scalar-only in the initial four fresh pairs, not a fully confirmed Γ improvement.

## Separately instrumented exact cold history allocations
N32768 c1705 replay 0, c1706 0. Native wall cannot be inferred from these HeapProbe phases.
- cold1059_single_runtime_replay/codec: requested 30,720 → 30,720 B; alloc 256 → 256; grow 768 → 768; instrumented inclusive 544.565 → 509.616 ms.
- cold1059_single_runtime_replay/global: requested 258,780,656 → 235,362,520 B; alloc 1,174,870 → 843,370; grow 47,464 → 129,435; instrumented inclusive 544.565 → 509.616 ms.
- cold1059_single_runtime_replay/history: requested 1,902,816 → 1,900,992 B; alloc 32,775 → 32,769; grow 6 → 2; instrumented inclusive 544.565 → 509.616 ms.
- cold1059_single_runtime_replay/history_scratch: requested 25,043,232 → 25,043,232 B; alloc 1,537 → 1,537; grow 5,120 → 5,120; instrumented inclusive 544.565 → 509.616 ms.
- cold1059_single_runtime_replay/journal: requested 0 → 0 B; alloc 0 → 0; grow 0 → 0; instrumented inclusive 544.565 → 509.616 ms.
- cold1059_single_runtime_replay/metadata: requested 27,970,920 → 27,970,920 B; alloc 19,678 → 19,678; grow 11,530 → 11,530; instrumented inclusive 544.565 → 509.616 ms.
- cold1059_single_runtime_replay/native: requested 6,829,904 → 6,829,904 B; alloc 5,883 → 5,883; grow 3,327 → 3,327; instrumented inclusive 544.565 → 509.616 ms.
- cold1059_single_runtime_replay/persistent: requested 110,892,392 → 100,670,240 B; alloc 374,209 → 207,645; grow 22,617 → 104,592; instrumented inclusive 544.565 → 509.616 ms.
- cold1059_single_runtime_replay/physical: requested 438,400 → 438,400 B; alloc 1,266 → 1,266; grow 256 → 256; instrumented inclusive 544.565 → 509.616 ms.
- cold1059_single_runtime_replay/value: requested 4,214,784 → 4,214,784 B; alloc 33,024 → 33,024; grow 0 → 0; instrumented inclusive 544.565 → 509.616 ms.
- history1060_timeline/codec: requested 0 → 0 B; alloc 0 → 0; grow 0 → 0; instrumented inclusive 124.980 → 118.706 ms.
- history1060_timeline/global: requested 85,464,768 → 62,046,632 B; alloc 454,921 → 123,421; grow 19,818 → 101,789; instrumented inclusive 124.980 → 118.706 ms.
- history1060_timeline/history: requested 2,272 → 448 B; alloc 7 → 1; grow 6 → 2; instrumented inclusive 124.980 → 118.706 ms.
- history1060_timeline/history_scratch: requested 12,435,744 → 12,435,744 B; alloc 1,281 → 1,281; grow 5,120 → 5,120; instrumented inclusive 124.980 → 118.706 ms.
- history1060_timeline/journal: requested 0 → 0 B; alloc 0 → 0; grow 0 → 0; instrumented inclusive 124.980 → 118.706 ms.
- history1060_timeline/metadata: requested 273,896 → 273,896 B; alloc 15,836 → 15,836; grow 0 → 0; instrumented inclusive 124.980 → 118.706 ms.
- history1060_timeline/native: requested 0 → 0 B; alloc 0 → 0; grow 0 → 0; instrumented inclusive 124.980 → 118.706 ms.
- history1060_timeline/persistent: requested 55,692,296 → 45,470,144 B; alloc 219,459 → 52,895; grow 14,692 → 96,667; instrumented inclusive 124.980 → 118.706 ms.
- history1060_timeline/physical: requested 0 → 0 B; alloc 0 → 0; grow 0 → 0; instrumented inclusive 124.980 → 118.706 ms.
- history1060_timeline/value: requested 0 → 0 B; alloc 0 → 0; grow 0 → 0; instrumented inclusive 124.980 → 118.706 ms.
- history1064_dense_upsert/codec: requested 0 → 0 B; alloc 0 → 0; grow 0 → 0; instrumented inclusive 81.540 → 95.850 ms.
- history1064_dense_upsert/global: requested 72,146,104 → 48,766,592 B; alloc 448,604 → 117,640; grow 14,615 → 96,590; instrumented inclusive 81.540 → 95.850 ms.
- history1064_dense_upsert/history: requested 0 → 0 B; alloc 0 → 0; grow 0 → 0; instrumented inclusive 81.540 → 95.850 ms.
- history1064_dense_upsert/history_scratch: requested 0 → 0 B; alloc 0 → 0; grow 0 → 0; instrumented inclusive 81.540 → 95.850 ms.
- history1064_dense_upsert/journal: requested 0 → 0 B; alloc 0 → 0; grow 0 → 0; instrumented inclusive 81.540 → 95.850 ms.
- history1064_dense_upsert/metadata: requested 273,896 → 273,896 B; alloc 15,836 → 15,836; grow 0 → 0; instrumented inclusive 81.540 → 95.850 ms.
- history1064_dense_upsert/native: requested 0 → 0 B; alloc 0 → 0; grow 0 → 0; instrumented inclusive 81.540 → 95.850 ms.
- history1064_dense_upsert/persistent: requested 55,291,048 → 45,084,496 B; alloc 217,204 → 50,902; grow 14,615 → 96,590; instrumented inclusive 81.540 → 95.850 ms.
- history1064_dense_upsert/physical: requested 0 → 0 B; alloc 0 → 0; grow 0 → 0; instrumented inclusive 81.540 → 95.850 ms.
- history1064_dense_upsert/value: requested 0 → 0 B; alloc 0 → 0; grow 0 → 0; instrumented inclusive 81.540 → 95.850 ms.
- replay1060_history/codec: requested 30,720 → 30,720 B; alloc 256 → 256; grow 768 → 768; instrumented inclusive 175.771 → 163.841 ms.
- replay1060_history/global: requested 101,868,304 → 78,450,168 B; alloc 524,399 → 192,899; grow 20,661 → 102,632; instrumented inclusive 175.771 → 163.841 ms.
- replay1060_history/history: requested 1,902,816 → 1,900,992 B; alloc 32,775 → 32,769; grow 6 → 2; instrumented inclusive 175.771 → 163.841 ms.
- replay1060_history/history_scratch: requested 25,043,232 → 25,043,232 B; alloc 1,537 → 1,537; grow 5,120 → 5,120; instrumented inclusive 175.771 → 163.841 ms.
- replay1060_history/journal: requested 0 → 0 B; alloc 0 → 0; grow 0 → 0; instrumented inclusive 175.771 → 163.841 ms.
- replay1060_history/metadata: requested 273,896 → 273,896 B; alloc 15,836 → 15,836; grow 0 → 0; instrumented inclusive 175.771 → 163.841 ms.
- replay1060_history/native: requested 0 → 0 B; alloc 0 → 0; grow 0 → 0; instrumented inclusive 175.771 → 163.841 ms.
- replay1060_history/persistent: requested 55,930,232 → 45,708,080 B; alloc 220,662 → 54,098; grow 14,767 → 96,742; instrumented inclusive 175.771 → 163.841 ms.
- replay1060_history/physical: requested 0 → 0 B; alloc 0 → 0; grow 0 → 0; instrumented inclusive 175.771 → 163.841 ms.
- replay1060_history/value: requested 20,480 → 20,480 B; alloc 256 → 256; grow 0 → 0; instrumented inclusive 175.771 → 163.841 ms.

## Native WAL fence hypothesis (separate instrumented census)
Source inspection: the internal deferred PREPARE contract does not promise persistence before COMMIT, but c1706 native append still unconditionally syncs each physical record while the outer barrier is a no-op. An extra native PREPARE fence is plausible; compare the actual typed endpoint and SQLite first. A c1708 isolated prototype would remove only that internal PREPARE fence, retaining exact token/source/digest/retry semantics and one successful COMMIT fdatasync on the same file. It is not selected. Torn-prefix/head recovery and original real source/migration crash scopes are required before promotion.
Diagnostic finished pending, C interposer build pending. No use of ptrace; counts libc fdatasync/fsync only and excludes plain benchmark timing.

## Next common owner and replay
c1707 isolated next experiment: exact immutable predecessor plus full ordered roster coalesces backing across different fixed coordinate scopes without merging their meanings. Different prior immutable owners, action, or coordinates are never coalesced; after diverging two scopes may never alias on merely equal updates. Tests separate pinned union allocation geometry from timing. Cold page backing remains separate larger research.
Forward c1707 status pending; c1707 not selected or present here.

### c1706 N131072 instrumented reopen.stdout
Fields: phase,domain,allocation calls,grows,frees,cumulative requested bytes,live bytes,peak absolute live bytes. Nested domains overlap Global; do not sum.
```csv
ALLOC_TOTAL,reopen,global,4293457,527187,2926401,1090026493,217782897,218362664
ALLOC_TOTAL,reopen,persistent,1002660,427830,810833,433814768,69363144,69538208
ALLOC_TOTAL,reopen,native,23549,13311,7163,27332592,17039464,17044112
ALLOC_TOTAL,reopen,physical,5267,1026,4991,1805488,35163,36924
ALLOC_TOTAL,reopen,metadata,77895,46090,77895,111838184,0,21552
ALLOC_TOTAL,reopen,history,131073,2,1,7602624,7602176,7602176
ALLOC_TOTAL,reopen,history_scratch,6145,20480,6145,100172064,0,74016
ALLOC_TOTAL,reopen,journal,1,0,1,37456,0,37456
ALLOC_TOTAL,reopen,codec,1027,3072,1027,124560,0,655
ALLOC_TOTAL,reopen,value,136192,0,0,17580032,17580032,17580032
ALLOC_TOTAL,steady,global,4293541,527187,2926452,1090044213,217790169,218362664
ALLOC_TOTAL,steady,persistent,1002660,427830,810833,433814768,69363144,69538208
ALLOC_TOTAL,steady,native,23549,13311,7163,27332592,17039464,17044112
ALLOC_TOTAL,steady,physical,5267,1026,4991,1805488,35163,36924
ALLOC_TOTAL,steady,metadata,77896,46090,77896,111838280,0,21552
ALLOC_TOTAL,steady,history,131073,2,1,7602624,7602176,7602176
ALLOC_TOTAL,steady,history_scratch,6145,20480,6145,100172064,0,74016
ALLOC_TOTAL,steady,journal,1,0,1,37456,0,37456
ALLOC_TOTAL,steady,codec,1027,3072,1027,124560,0,655
ALLOC_TOTAL,steady,value,136192,0,0,17580032,17580032,17580032
ALLOC_TOTAL,verify,global,4424643,527202,3057554,1108923261,217790169,233520817
ALLOC_TOTAL,verify,persistent,1002660,427830,810833,433814768,69363144,69538208
ALLOC_TOTAL,verify,native,23550,13311,7164,27332688,17039464,17044112
ALLOC_TOTAL,verify,physical,5267,1026,4991,1805488,35163,36924
ALLOC_TOTAL,verify,metadata,77898,46090,77898,111838472,0,21552
ALLOC_TOTAL,verify,history,131073,2,1,7602624,7602176,7602176
ALLOC_TOTAL,verify,history_scratch,6145,20480,6145,100172064,0,74016
ALLOC_TOTAL,verify,journal,1,0,1,37456,0,37456
ALLOC_TOTAL,verify,codec,1027,3072,1027,124560,0,655
ALLOC_TOTAL,verify,value,136192,0,0,17580032,17580032,17580032
ALLOC_TOTAL,allocator_trim_diagnostic,global,4424644,527202,3057555,1108923262,217790169,233520817
ALLOC_TOTAL,allocator_trim_diagnostic,persistent,1002660,427830,810833,433814768,69363144,69538208
ALLOC_TOTAL,allocator_trim_diagnostic,native,23550,13311,7164,27332688,17039464,17044112
ALLOC_TOTAL,allocator_trim_diagnostic,physical,5267,1026,4991,1805488,35163,36924
ALLOC_TOTAL,allocator_trim_diagnostic,metadata,77898,46090,77898,111838472,0,21552
ALLOC_TOTAL,allocator_trim_diagnostic,history,131073,2,1,7602624,7602176,7602176
ALLOC_TOTAL,allocator_trim_diagnostic,history_scratch,6145,20480,6145,100172064,0,74016
ALLOC_TOTAL,allocator_trim_diagnostic,journal,1,0,1,37456,0,37456
ALLOC_TOTAL,allocator_trim_diagnostic,codec,1027,3072,1027,124560,0,655
ALLOC_TOTAL,allocator_trim_diagnostic,value,136192,0,0,17580032,17580032,17580032
ALLOC_TOTAL,close,global,4424644,527202,4424636,1108923262,1849,233520817
ALLOC_TOTAL,close,persistent,1002660,427830,1002660,433814768,0,69538208
ALLOC_TOTAL,close,native,23550,13311,23550,27332688,0,17044112
ALLOC_TOTAL,close,physical,5267,1026,5267,1805488,0,36924
ALLOC_TOTAL,close,metadata,77898,46090,77898,111838472,0,21552
ALLOC_TOTAL,close,history,131073,2,131073,7602624,0,7602176
ALLOC_TOTAL,close,history_scratch,6145,20480,6145,100172064,0,74016
ALLOC_TOTAL,close,journal,1,0,1,37456,0,37456
ALLOC_TOTAL,close,codec,1027,3072,1027,124560,0,655
ALLOC_TOTAL,close,value,136192,0,136192,17580032,0,17580032
```
### c1706 N131072 instrumented seed.stdout
Fields: phase,domain,allocation calls,grows,frees,cumulative requested bytes,live bytes,peak absolute live bytes. Nested domains overlap Global; do not sum.
```csv
ALLOC_TOTAL,create,global,391,2,217,274388,35527,83264
ALLOC_TOTAL,create,persistent,21,0,5,3840,3008,3040
ALLOC_TOTAL,create,native,2,0,2,2112,0,2112
ALLOC_TOTAL,create,physical,5,2,3,432,203,251
ALLOC_TOTAL,create,metadata,1,0,1,4096,0,4096
ALLOC_TOTAL,create,history,0,0,0,0,0,0
ALLOC_TOTAL,create,history_scratch,0,0,0,0,0,0
ALLOC_TOTAL,create,journal,0,0,0,0,0,0
ALLOC_TOTAL,create,codec,5,0,5,197633,0,65536
ALLOC_TOTAL,create,value,0,0,0,0,0,0
ALLOC_TOTAL,seed,global,13279651,309381,11787628,2889341156,213308703,214086127
ALLOC_TOTAL,seed,persistent,2666255,169076,2474428,692061256,69366000,69807472
ALLOC_TOTAL,seed,native,23549,13311,7163,27334544,17039464,17044112
ALLOC_TOTAL,seed,physical,5267,1026,4991,1805488,35163,36924
ALLOC_TOTAL,seed,metadata,600135,46090,600135,161072104,0,20480
ALLOC_TOTAL,seed,history,131079,6,7,7604448,7602176,7602176
ALLOC_TOTAL,seed,history_scratch,6145,20480,6145,100172064,0,74016
ALLOC_TOTAL,seed,journal,2048,10240,2048,134217728,0,65536
ALLOC_TOTAL,seed,codec,1029,3072,1029,320513,0,65536
ALLOC_TOTAL,seed,value,270336,0,135168,34881536,17383424,17384128
ALLOC_TOTAL,steady,global,13279666,309381,11787643,2889343908,213308703,214086127
ALLOC_TOTAL,steady,persistent,2666255,169076,2474428,692061256,69366000,69807472
ALLOC_TOTAL,steady,native,23549,13311,7163,27334544,17039464,17044112
ALLOC_TOTAL,steady,physical,5267,1026,4991,1805488,35163,36924
ALLOC_TOTAL,steady,metadata,600136,46090,600136,161072200,0,20480
ALLOC_TOTAL,steady,history,131079,6,7,7604448,7602176,7602176
ALLOC_TOTAL,steady,history_scratch,6145,20480,6145,100172064,0,74016
ALLOC_TOTAL,steady,journal,2048,10240,2048,134217728,0,65536
ALLOC_TOTAL,steady,codec,1029,3072,1029,320513,0,65536
ALLOC_TOTAL,steady,value,270336,0,135168,34881536,17383424,17384128
ALLOC_TOTAL,verify,global,13410768,309396,11918745,2908222956,213308703,229039351
ALLOC_TOTAL,verify,persistent,2666255,169076,2474428,692061256,69366000,69807472
ALLOC_TOTAL,verify,native,23550,13311,7164,27334640,17039464,17044112
ALLOC_TOTAL,verify,physical,5267,1026,4991,1805488,35163,36924
ALLOC_TOTAL,verify,metadata,600138,46090,600138,161072392,0,20480
ALLOC_TOTAL,verify,history,131079,6,7,7604448,7602176,7602176
ALLOC_TOTAL,verify,history_scratch,6145,20480,6145,100172064,0,74016
ALLOC_TOTAL,verify,journal,2048,10240,2048,134217728,0,65536
ALLOC_TOTAL,verify,codec,1029,3072,1029,320513,0,65536
ALLOC_TOTAL,verify,value,270336,0,135168,34881536,17383424,17384128
ALLOC_TOTAL,allocator_trim_diagnostic,global,13410769,309396,11918746,2908222957,213308703,229039351
ALLOC_TOTAL,allocator_trim_diagnostic,persistent,2666255,169076,2474428,692061256,69366000,69807472
ALLOC_TOTAL,allocator_trim_diagnostic,native,23550,13311,7164,27334640,17039464,17044112
ALLOC_TOTAL,allocator_trim_diagnostic,physical,5267,1026,4991,1805488,35163,36924
ALLOC_TOTAL,allocator_trim_diagnostic,metadata,600138,46090,600138,161072392,0,20480
ALLOC_TOTAL,allocator_trim_diagnostic,history,131079,6,7,7604448,7602176,7602176
ALLOC_TOTAL,allocator_trim_diagnostic,history_scratch,6145,20480,6145,100172064,0,74016
ALLOC_TOTAL,allocator_trim_diagnostic,journal,2048,10240,2048,134217728,0,65536
ALLOC_TOTAL,allocator_trim_diagnostic,codec,1029,3072,1029,320513,0,65536
ALLOC_TOTAL,allocator_trim_diagnostic,value,270336,0,135168,34881536,17383424,17384128
ALLOC_TOTAL,close,global,13410769,309396,13410761,2908222957,1847,229039351
ALLOC_TOTAL,close,persistent,2666255,169076,2666255,692061256,0,69807472
ALLOC_TOTAL,close,native,23550,13311,23550,27334640,0,17044112
ALLOC_TOTAL,close,physical,5267,1026,5267,1805488,0,36924
ALLOC_TOTAL,close,metadata,600138,46090,600138,161072392,0,20480
ALLOC_TOTAL,close,history,131079,6,131079,7604448,0,7602176
ALLOC_TOTAL,close,history_scratch,6145,20480,6145,100172064,0,74016
ALLOC_TOTAL,close,journal,2048,10240,2048,134217728,0,65536
ALLOC_TOTAL,close,codec,1029,3072,1029,320513,0,65536
ALLOC_TOTAL,close,value,270336,0,270336,34881536,0,17384128
```
Native CPUID exposes SHA-NI; Valgrind CPUID masks it (same provided runtime tested). Vendored sha2 selects hardware at native startup and software in the instrument, so apparent inclusive SHA instruction hotspots cannot rank actual native wall latency. Independent native-phase timings decide priority.

## Prior c1704 separate cold profiling (instrumented, not matched wall)
Scope N32768 scalar + Γ with exact fresh process; same real extracted profiler package for Callgrind at N4096. Phase totals with nesting are inclusive and not additive. Time below includes effective diagnostic instrumentation. Γ plain driver has no global HeapProbe, so read its domain requests rather than zero Global.
- scalar cold1059_single_admission/global: calls=1, inclusive 0.618 ms, requested=16,470 B, max live-after=11,116 B.
- scalar cold1059_single_admission/history_scratch: calls=1, inclusive 0.618 ms, requested=0 B, max live-after=0 B.
- scalar cold1059_single_admission/metadata: calls=1, inclusive 0.618 ms, requested=0 B, max live-after=0 B.
- scalar cold1059_single_admission/native: calls=1, inclusive 0.618 ms, requested=0 B, max live-after=0 B.
- scalar cold1059_single_admission/persistent: calls=1, inclusive 0.618 ms, requested=544 B, max live-after=544 B.
- scalar cold1059_single_checkpoint_bind/global: calls=1, inclusive 0.463 ms, requested=11,522 B, max live-after=21,671 B.
- scalar cold1059_single_checkpoint_bind/history_scratch: calls=1, inclusive 0.463 ms, requested=0 B, max live-after=0 B.
- scalar cold1059_single_checkpoint_bind/metadata: calls=1, inclusive 0.463 ms, requested=0 B, max live-after=0 B.
- scalar cold1059_single_checkpoint_bind/native: calls=1, inclusive 0.463 ms, requested=0 B, max live-after=0 B.
- scalar cold1059_single_checkpoint_bind/persistent: calls=1, inclusive 0.463 ms, requested=640 B, max live-after=1,728 B.
- scalar cold1059_single_checkpoint_semantic/global: calls=1, inclusive 0.473 ms, requested=10,665 B, max live-after=14,516 B.
- scalar cold1059_single_checkpoint_semantic/history_scratch: calls=1, inclusive 0.473 ms, requested=0 B, max live-after=0 B.
- scalar cold1059_single_checkpoint_semantic/metadata: calls=1, inclusive 0.473 ms, requested=4,096 B, max live-after=0 B.
- scalar cold1059_single_checkpoint_semantic/native: calls=1, inclusive 0.473 ms, requested=160 B, max live-after=0 B.
- scalar cold1059_single_checkpoint_semantic/persistent: calls=1, inclusive 0.473 ms, requested=544 B, max live-after=1,088 B.
- scalar cold1059_single_durability_recover/global: calls=1, inclusive 46.247 ms, requested=32,113,226 B, max live-after=26,002,697 B.
- scalar cold1059_single_durability_recover/history_scratch: calls=1, inclusive 46.247 ms, requested=0 B, max live-after=0 B.
- scalar cold1059_single_durability_recover/metadata: calls=1, inclusive 46.247 ms, requested=0 B, max live-after=0 B.
- scalar cold1059_single_durability_recover/native: calls=1, inclusive 46.247 ms, requested=0 B, max live-after=0 B.
- scalar cold1059_single_durability_recover/persistent: calls=1, inclusive 46.247 ms, requested=972,840 B, max live-after=150,520 B.
- scalar cold1059_single_finalize/global: calls=1, inclusive 0.061 ms, requested=8,752 B, max live-after=59,231,209 B.
- scalar cold1059_single_finalize/history_scratch: calls=1, inclusive 0.061 ms, requested=0 B, max live-after=0 B.
- scalar cold1059_single_finalize/metadata: calls=1, inclusive 0.061 ms, requested=0 B, max live-after=0 B.
- scalar cold1059_single_finalize/native: calls=1, inclusive 0.061 ms, requested=0 B, max live-after=4,259,944 B.
- scalar cold1059_single_finalize/persistent: calls=1, inclusive 0.061 ms, requested=0 B, max live-after=17,219,712 B.
- scalar cold1059_single_retained_gamma/global: calls=1, inclusive 0.001 ms, requested=0 B, max live-after=59,222,457 B.
- scalar cold1059_single_retained_gamma/history_scratch: calls=1, inclusive 0.001 ms, requested=0 B, max live-after=0 B.
- scalar cold1059_single_retained_gamma/metadata: calls=1, inclusive 0.001 ms, requested=0 B, max live-after=0 B.
- scalar cold1059_single_retained_gamma/native: calls=1, inclusive 0.001 ms, requested=0 B, max live-after=4,259,944 B.
- scalar cold1059_single_retained_gamma/persistent: calls=1, inclusive 0.001 ms, requested=0 B, max live-after=17,219,712 B.
- scalar cold1059_single_runtime_replay/global: calls=1, inclusive 544.510 ms, requested=262,006,256 B, max live-after=59,222,457 B.
- scalar cold1059_single_runtime_replay/history_scratch: calls=1, inclusive 544.510 ms, requested=25,043,232 B, max live-after=0 B.
- scalar cold1059_single_runtime_replay/metadata: calls=1, inclusive 544.510 ms, requested=27,970,920 B, max live-after=0 B.
- scalar cold1059_single_runtime_replay/native: calls=1, inclusive 544.510 ms, requested=6,829,904 B, max live-after=4,259,944 B.
- scalar cold1059_single_runtime_replay/persistent: calls=1, inclusive 544.510 ms, requested=110,892,392 B, max live-after=17,219,712 B.
- scalar cold1059_single_store_recovery/global: calls=1, inclusive 45.617 ms, requested=32,103,346 B, max live-after=25,994,169 B.
- scalar cold1059_single_store_recovery/history_scratch: calls=1, inclusive 45.617 ms, requested=0 B, max live-after=0 B.
- scalar cold1059_single_store_recovery/metadata: calls=1, inclusive 45.617 ms, requested=0 B, max live-after=0 B.
- scalar cold1059_single_store_recovery/native: calls=1, inclusive 45.617 ms, requested=0 B, max live-after=0 B.
- scalar cold1059_single_store_recovery/persistent: calls=1, inclusive 45.617 ms, requested=972,840 B, max live-after=150,520 B.
- scalar cold1059_single_tail_certification/global: calls=1, inclusive 0.604 ms, requested=9,720 B, max live-after=26,002,857 B.
- scalar cold1059_single_tail_certification/history_scratch: calls=1, inclusive 0.604 ms, requested=0 B, max live-after=0 B.
- scalar cold1059_single_tail_certification/metadata: calls=1, inclusive 0.604 ms, requested=0 B, max live-after=0 B.
- scalar cold1059_single_tail_certification/native: calls=1, inclusive 0.604 ms, requested=0 B, max live-after=0 B.
- scalar cold1059_single_tail_certification/persistent: calls=1, inclusive 0.604 ms, requested=0 B, max live-after=150,520 B.
- scalar prepare1060_index_history/global: calls=256, inclusive 1.649 ms, requested=876,088 B, max live-after=59,488,785 B.
- scalar prepare1060_index_history/history_scratch: calls=256, inclusive 1.649 ms, requested=0 B, max live-after=0 B.
- scalar prepare1060_index_history/metadata: calls=256, inclusive 1.649 ms, requested=0 B, max live-after=48 B.
- scalar prepare1060_index_history/native: calls=256, inclusive 1.649 ms, requested=0 B, max live-after=4,264,592 B.
- scalar prepare1060_index_history/persistent: calls=256, inclusive 1.649 ms, requested=544,936 B, max live-after=17,368,920 B.
- scalar prepare1060_materialize/global: calls=256, inclusive 0.738 ms, requested=1,081,344 B, max live-after=59,485,321 B.
- scalar prepare1060_materialize/history_scratch: calls=256, inclusive 0.738 ms, requested=0 B, max live-after=0 B.
- scalar prepare1060_materialize/metadata: calls=256, inclusive 0.738 ms, requested=0 B, max live-after=48 B.
- scalar prepare1060_materialize/native: calls=256, inclusive 0.738 ms, requested=0 B, max live-after=4,264,592 B.
- scalar prepare1060_materialize/persistent: calls=256, inclusive 0.738 ms, requested=0 B, max live-after=17,366,768 B.
- scalar prepare1060_ordinary_semantic/global: calls=256, inclusive 155.175 ms, requested=60,117,952 B, max live-after=59,485,321 B.
- scalar prepare1060_ordinary_semantic/history_scratch: calls=256, inclusive 155.175 ms, requested=0 B, max live-after=0 B.
- scalar prepare1060_ordinary_semantic/metadata: calls=256, inclusive 155.175 ms, requested=7,008,128 B, max live-after=48 B.
- scalar prepare1060_ordinary_semantic/native: calls=256, inclusive 155.175 ms, requested=0 B, max live-after=4,264,592 B.
- scalar prepare1060_ordinary_semantic/persistent: calls=256, inclusive 155.175 ms, requested=42,997,040 B, max live-after=17,366,768 B.
- scalar prepare1060_vmf/global: calls=256, inclusive 1.156 ms, requested=0 B, max live-after=59,485,321 B.
- scalar prepare1060_vmf/history_scratch: calls=256, inclusive 1.156 ms, requested=0 B, max live-after=0 B.
- scalar prepare1060_vmf/metadata: calls=256, inclusive 1.156 ms, requested=0 B, max live-after=48 B.
- scalar prepare1060_vmf/native: calls=256, inclusive 1.156 ms, requested=0 B, max live-after=4,264,592 B.
- scalar prepare1060_vmf/persistent: calls=256, inclusive 1.156 ms, requested=0 B, max live-after=17,366,768 B.
- scalar replay1060_births/global: calls=256, inclusive 22.471 ms, requested=13,619,384 B, max live-after=59,491,473 B.
- scalar replay1060_births/history_scratch: calls=256, inclusive 22.471 ms, requested=0 B, max live-after=0 B.
- scalar replay1060_births/metadata: calls=256, inclusive 22.471 ms, requested=6,725,632 B, max live-after=48 B.
- scalar replay1060_births/native: calls=256, inclusive 22.471 ms, requested=0 B, max live-after=4,264,208 B.
- scalar replay1060_births/persistent: calls=256, inclusive 22.471 ms, requested=4,246,368 B, max live-after=17,372,136 B.
- scalar replay1060_descriptor/global: calls=256, inclusive 1.106 ms, requested=0 B, max live-after=59,097,105 B.
- scalar replay1060_descriptor/history_scratch: calls=256, inclusive 1.106 ms, requested=0 B, max live-after=0 B.
- scalar replay1060_descriptor/metadata: calls=256, inclusive 1.106 ms, requested=0 B, max live-after=0 B.
- scalar replay1060_descriptor/native: calls=256, inclusive 1.106 ms, requested=0 B, max live-after=4,243,304 B.
- scalar replay1060_descriptor/persistent: calls=256, inclusive 1.106 ms, requested=0 B, max live-after=17,157,424 B.
- scalar replay1060_exact_b1/global: calls=256, inclusive 48.013 ms, requested=31,579,096 B, max live-after=59,181,401 B.
- scalar replay1060_exact_b1/history_scratch: calls=256, inclusive 48.013 ms, requested=0 B, max live-after=0 B.
- scalar replay1060_exact_b1/metadata: calls=256, inclusive 48.013 ms, requested=13,950,976 B, max live-after=48 B.
- scalar replay1060_exact_b1/native: calls=256, inclusive 48.013 ms, requested=0 B, max live-after=4,243,304 B.
- scalar replay1060_exact_b1/persistent: calls=256, inclusive 48.013 ms, requested=5,763,864 B, max live-after=17,180,192 B.
- scalar replay1060_history/global: calls=256, inclusive 170.152 ms, requested=101,868,304 B, max live-after=59,367,689 B.
- scalar replay1060_history/history_scratch: calls=256, inclusive 170.152 ms, requested=25,043,232 B, max live-after=0 B.
- scalar replay1060_history/metadata: calls=256, inclusive 170.152 ms, requested=273,896 B, max live-after=48 B.
- scalar replay1060_history/native: calls=256, inclusive 170.152 ms, requested=0 B, max live-after=4,264,208 B.
- scalar replay1060_history/persistent: calls=256, inclusive 170.152 ms, requested=55,930,232 B, max live-after=17,299,736 B.
- scalar replay1060_prepare/global: calls=256, inclusive 237.572 ms, requested=105,130,536 B, max live-after=59,487,777 B.
- scalar replay1060_prepare/history_scratch: calls=256, inclusive 237.572 ms, requested=0 B, max live-after=0 B.
- scalar replay1060_prepare/metadata: calls=256, inclusive 237.572 ms, requested=7,008,128 B, max live-after=48 B.
- scalar replay1060_prepare/native: calls=256, inclusive 237.572 ms, requested=6,829,904 B, max live-after=4,264,208 B.
- scalar replay1060_prepare/persistent: calls=256, inclusive 237.572 ms, requested=44,951,928 B, max live-after=17,368,920 B.
- scalar replay1060_project/global: calls=256, inclusive 12.931 ms, requested=5,054,464 B, max live-after=59,113,153 B.
- scalar replay1060_project/history_scratch: calls=256, inclusive 12.931 ms, requested=0 B, max live-after=0 B.
- scalar replay1060_project/metadata: calls=256, inclusive 12.931 ms, requested=12,288 B, max live-after=48 B.
- scalar replay1060_project/native: calls=256, inclusive 12.931 ms, requested=0 B, max live-after=4,243,304 B.
- scalar replay1060_project/persistent: calls=256, inclusive 12.931 ms, requested=0 B, max live-after=17,157,424 B.
- scalar replay1060_publish/global: calls=256, inclusive 0.081 ms, requested=184,320 B, max live-after=59,367,689 B.
- scalar replay1060_publish/history_scratch: calls=256, inclusive 0.081 ms, requested=0 B, max live-after=0 B.
- scalar replay1060_publish/metadata: calls=256, inclusive 0.081 ms, requested=0 B, max live-after=48 B.
- scalar replay1060_publish/native: calls=256, inclusive 0.081 ms, requested=0 B, max live-after=4,264,208 B.
- scalar replay1060_publish/persistent: calls=256, inclusive 0.081 ms, requested=0 B, max live-after=17,299,736 B.
- scalar replay1060_receipt/global: calls=256, inclusive 21.023 ms, requested=1,404,928 B, max live-after=59,487,777 B.
- scalar replay1060_receipt/history_scratch: calls=256, inclusive 21.023 ms, requested=0 B, max live-after=0 B.
- scalar replay1060_receipt/metadata: calls=256, inclusive 21.023 ms, requested=0 B, max live-after=48 B.
- scalar replay1060_receipt/native: calls=256, inclusive 21.023 ms, requested=0 B, max live-after=4,264,208 B.
- scalar replay1060_receipt/persistent: calls=256, inclusive 21.023 ms, requested=0 B, max live-after=17,368,920 B.
- gamma cold1059_single_admission/global: calls=1, inclusive 0.416 ms, requested=0 B, max live-after=0 B.
- gamma cold1059_single_admission/history_scratch: calls=1, inclusive 0.416 ms, requested=0 B, max live-after=0 B.
- gamma cold1059_single_admission/metadata: calls=1, inclusive 0.416 ms, requested=0 B, max live-after=0 B.
- gamma cold1059_single_admission/native: calls=1, inclusive 0.416 ms, requested=0 B, max live-after=0 B.
- gamma cold1059_single_admission/persistent: calls=1, inclusive 0.416 ms, requested=1,056 B, max live-after=1,056 B.
- gamma cold1059_single_checkpoint_bind/global: calls=1, inclusive 0.399 ms, requested=0 B, max live-after=0 B.
- gamma cold1059_single_checkpoint_bind/history_scratch: calls=1, inclusive 0.399 ms, requested=0 B, max live-after=0 B.
- gamma cold1059_single_checkpoint_bind/metadata: calls=1, inclusive 0.399 ms, requested=0 B, max live-after=0 B.
- gamma cold1059_single_checkpoint_bind/native: calls=1, inclusive 0.399 ms, requested=0 B, max live-after=0 B.
- gamma cold1059_single_checkpoint_bind/persistent: calls=1, inclusive 0.399 ms, requested=1,152 B, max live-after=3,232 B.
- gamma cold1059_single_checkpoint_semantic/global: calls=1, inclusive 0.386 ms, requested=0 B, max live-after=0 B.
- gamma cold1059_single_checkpoint_semantic/history_scratch: calls=1, inclusive 0.386 ms, requested=0 B, max live-after=0 B.
- gamma cold1059_single_checkpoint_semantic/metadata: calls=1, inclusive 0.386 ms, requested=8,192 B, max live-after=0 B.
- gamma cold1059_single_checkpoint_semantic/native: calls=1, inclusive 0.386 ms, requested=320 B, max live-after=0 B.
- gamma cold1059_single_checkpoint_semantic/persistent: calls=1, inclusive 0.386 ms, requested=1,184 B, max live-after=2,208 B.
- gamma cold1059_single_durability_recover/global: calls=1, inclusive 30.134 ms, requested=0 B, max live-after=0 B.
- gamma cold1059_single_durability_recover/history_scratch: calls=1, inclusive 30.134 ms, requested=0 B, max live-after=0 B.
- gamma cold1059_single_durability_recover/metadata: calls=1, inclusive 30.134 ms, requested=0 B, max live-after=0 B.
- gamma cold1059_single_durability_recover/native: calls=1, inclusive 30.134 ms, requested=0 B, max live-after=0 B.
- gamma cold1059_single_durability_recover/persistent: calls=1, inclusive 30.134 ms, requested=972,840 B, max live-after=152,024 B.
- gamma cold1059_single_finalize/global: calls=1, inclusive 0.012 ms, requested=0 B, max live-after=0 B.
- gamma cold1059_single_finalize/history_scratch: calls=1, inclusive 0.012 ms, requested=0 B, max live-after=0 B.
- gamma cold1059_single_finalize/metadata: calls=1, inclusive 0.012 ms, requested=0 B, max live-after=0 B.
- gamma cold1059_single_finalize/native: calls=1, inclusive 0.012 ms, requested=0 B, max live-after=4,776,096 B.
- gamma cold1059_single_finalize/persistent: calls=1, inclusive 0.012 ms, requested=0 B, max live-after=8,107,024 B.
- gamma cold1059_single_retained_gamma/global: calls=1, inclusive 0.001 ms, requested=0 B, max live-after=0 B.
- gamma cold1059_single_retained_gamma/history_scratch: calls=1, inclusive 0.001 ms, requested=0 B, max live-after=0 B.
- gamma cold1059_single_retained_gamma/metadata: calls=1, inclusive 0.001 ms, requested=0 B, max live-after=0 B.
- gamma cold1059_single_retained_gamma/native: calls=1, inclusive 0.001 ms, requested=0 B, max live-after=4,776,096 B.
- gamma cold1059_single_retained_gamma/persistent: calls=1, inclusive 0.001 ms, requested=0 B, max live-after=8,107,024 B.
- gamma cold1059_single_runtime_replay/global: calls=1, inclusive 296.470 ms, requested=0 B, max live-after=0 B.
- gamma cold1059_single_runtime_replay/history_scratch: calls=1, inclusive 296.470 ms, requested=6,586,368 B, max live-after=0 B.
- gamma cold1059_single_runtime_replay/metadata: calls=1, inclusive 296.470 ms, requested=13,197,912 B, max live-after=0 B.
- gamma cold1059_single_runtime_replay/native: calls=1, inclusive 296.470 ms, requested=6,963,448 B, max live-after=4,776,096 B.
- gamma cold1059_single_runtime_replay/persistent: calls=1, inclusive 296.470 ms, requested=19,566,784 B, max live-after=8,107,024 B.
- gamma cold1059_single_store_recovery/global: calls=1, inclusive 29.838 ms, requested=0 B, max live-after=0 B.
- gamma cold1059_single_store_recovery/history_scratch: calls=1, inclusive 29.838 ms, requested=0 B, max live-after=0 B.
- gamma cold1059_single_store_recovery/metadata: calls=1, inclusive 29.838 ms, requested=0 B, max live-after=0 B.
- gamma cold1059_single_store_recovery/native: calls=1, inclusive 29.838 ms, requested=0 B, max live-after=0 B.
- gamma cold1059_single_store_recovery/persistent: calls=1, inclusive 29.838 ms, requested=972,840 B, max live-after=152,024 B.
- gamma cold1059_single_tail_certification/global: calls=1, inclusive 0.266 ms, requested=0 B, max live-after=0 B.
- gamma cold1059_single_tail_certification/history_scratch: calls=1, inclusive 0.266 ms, requested=0 B, max live-after=0 B.
- gamma cold1059_single_tail_certification/metadata: calls=1, inclusive 0.266 ms, requested=0 B, max live-after=0 B.
- gamma cold1059_single_tail_certification/native: calls=1, inclusive 0.266 ms, requested=0 B, max live-after=0 B.
- gamma cold1059_single_tail_certification/persistent: calls=1, inclusive 0.266 ms, requested=0 B, max live-after=152,024 B.
- gamma prepare1060_index_history/global: calls=256, inclusive 1.877 ms, requested=0 B, max live-after=0 B.
- gamma prepare1060_index_history/history_scratch: calls=256, inclusive 1.877 ms, requested=0 B, max live-after=0 B.
- gamma prepare1060_index_history/metadata: calls=256, inclusive 1.877 ms, requested=0 B, max live-after=96 B.
- gamma prepare1060_index_history/native: calls=256, inclusive 1.877 ms, requested=0 B, max live-after=4,783,800 B.
- gamma prepare1060_index_history/persistent: calls=256, inclusive 1.877 ms, requested=901,624 B, max live-after=8,103,552 B.
- gamma prepare1060_materialize/global: calls=256, inclusive 0.637 ms, requested=0 B, max live-after=0 B.
- gamma prepare1060_materialize/history_scratch: calls=256, inclusive 0.637 ms, requested=0 B, max live-after=0 B.
- gamma prepare1060_materialize/metadata: calls=256, inclusive 0.637 ms, requested=0 B, max live-after=96 B.
- gamma prepare1060_materialize/native: calls=256, inclusive 0.637 ms, requested=0 B, max live-after=4,783,800 B.
- gamma prepare1060_materialize/persistent: calls=256, inclusive 0.637 ms, requested=0 B, max live-after=8,100,248 B.
- gamma prepare1060_ordinary_semantic/global: calls=256, inclusive 15.569 ms, requested=0 B, max live-after=0 B.
- gamma prepare1060_ordinary_semantic/history_scratch: calls=256, inclusive 15.569 ms, requested=0 B, max live-after=0 B.
- gamma prepare1060_ordinary_semantic/metadata: calls=256, inclusive 15.569 ms, requested=1,081,344 B, max live-after=96 B.
- gamma prepare1060_ordinary_semantic/native: calls=256, inclusive 15.569 ms, requested=0 B, max live-after=4,783,800 B.
- gamma prepare1060_ordinary_semantic/persistent: calls=256, inclusive 15.569 ms, requested=0 B, max live-after=8,100,248 B.
- gamma prepare1060_vmf/global: calls=256, inclusive 1.355 ms, requested=0 B, max live-after=0 B.
- gamma prepare1060_vmf/history_scratch: calls=256, inclusive 1.355 ms, requested=0 B, max live-after=0 B.
- gamma prepare1060_vmf/metadata: calls=256, inclusive 1.355 ms, requested=0 B, max live-after=96 B.
- gamma prepare1060_vmf/native: calls=256, inclusive 1.355 ms, requested=0 B, max live-after=4,783,800 B.
- gamma prepare1060_vmf/persistent: calls=256, inclusive 1.355 ms, requested=0 B, max live-after=8,100,248 B.
- gamma replay1060_births/global: calls=256, inclusive 19.294 ms, requested=0 B, max live-after=0 B.
- gamma replay1060_births/history_scratch: calls=256, inclusive 19.294 ms, requested=0 B, max live-after=0 B.
- gamma replay1060_births/metadata: calls=256, inclusive 19.294 ms, requested=9,912,320 B, max live-after=96 B.
- gamma replay1060_births/native: calls=256, inclusive 19.294 ms, requested=0 B, max live-after=4,783,032 B.
- gamma replay1060_births/persistent: calls=256, inclusive 19.294 ms, requested=6,017,152 B, max live-after=8,107,968 B.
- gamma replay1060_descriptor/global: calls=256, inclusive 0.674 ms, requested=0 B, max live-after=0 B.
- gamma replay1060_descriptor/history_scratch: calls=256, inclusive 0.674 ms, requested=0 B, max live-after=0 B.
- gamma replay1060_descriptor/metadata: calls=256, inclusive 0.674 ms, requested=0 B, max live-after=0 B.
- gamma replay1060_descriptor/native: calls=256, inclusive 0.674 ms, requested=0 B, max live-after=4,759,128 B.
- gamma replay1060_descriptor/persistent: calls=256, inclusive 0.674 ms, requested=0 B, max live-after=8,076,640 B.
- gamma replay1060_exact_b1/global: calls=256, inclusive 90.266 ms, requested=0 B, max live-after=0 B.
- gamma replay1060_exact_b1/history_scratch: calls=256, inclusive 90.266 ms, requested=0 B, max live-after=0 B.
- gamma replay1060_exact_b1/metadata: calls=256, inclusive 90.266 ms, requested=2,162,688 B, max live-after=96 B.
- gamma replay1060_exact_b1/native: calls=256, inclusive 90.266 ms, requested=0 B, max live-after=4,759,128 B.
- gamma replay1060_exact_b1/persistent: calls=256, inclusive 90.266 ms, requested=7,583,456 B, max live-after=8,091,592 B.
- gamma replay1060_history/global: calls=256, inclusive 38.400 ms, requested=0 B, max live-after=0 B.
- gamma replay1060_history/history_scratch: calls=256, inclusive 38.400 ms, requested=6,586,368 B, max live-after=0 B.
- gamma replay1060_history/metadata: calls=256, inclusive 38.400 ms, requested=16,984 B, max live-after=96 B.
- gamma replay1060_history/native: calls=256, inclusive 38.400 ms, requested=0 B, max live-after=4,783,032 B.
- gamma replay1060_history/persistent: calls=256, inclusive 38.400 ms, requested=2,863,856 B, max live-after=8,109,768 B.
- gamma replay1060_prepare/global: calls=256, inclusive 120.458 ms, requested=0 B, max live-after=0 B.
- gamma replay1060_prepare/history_scratch: calls=256, inclusive 120.458 ms, requested=0 B, max live-after=0 B.
- gamma replay1060_prepare/metadata: calls=256, inclusive 120.458 ms, requested=1,081,344 B, max live-after=96 B.
- gamma replay1060_prepare/native: calls=256, inclusive 120.458 ms, requested=6,963,448 B, max live-after=4,783,032 B.
- gamma replay1060_prepare/persistent: calls=256, inclusive 120.458 ms, requested=3,102,320 B, max live-after=8,103,552 B.
- gamma replay1060_project/global: calls=256, inclusive 5.544 ms, requested=0 B, max live-after=0 B.
- gamma replay1060_project/history_scratch: calls=256, inclusive 5.544 ms, requested=0 B, max live-after=0 B.
- gamma replay1060_project/metadata: calls=256, inclusive 5.544 ms, requested=24,576 B, max live-after=96 B.
- gamma replay1060_project/native: calls=256, inclusive 5.544 ms, requested=0 B, max live-after=4,759,128 B.
- gamma replay1060_project/persistent: calls=256, inclusive 5.544 ms, requested=0 B, max live-after=8,076,640 B.
- gamma replay1060_publish/global: calls=256, inclusive 0.059 ms, requested=0 B, max live-after=0 B.
- gamma replay1060_publish/history_scratch: calls=256, inclusive 0.059 ms, requested=0 B, max live-after=0 B.
- gamma replay1060_publish/metadata: calls=256, inclusive 0.059 ms, requested=0 B, max live-after=96 B.
- gamma replay1060_publish/native: calls=256, inclusive 0.059 ms, requested=0 B, max live-after=4,783,032 B.
- gamma replay1060_publish/persistent: calls=256, inclusive 0.059 ms, requested=0 B, max live-after=8,109,768 B.
- gamma replay1060_receipt/global: calls=256, inclusive 2.326 ms, requested=0 B, max live-after=0 B.
- gamma replay1060_receipt/history_scratch: calls=256, inclusive 2.326 ms, requested=0 B, max live-after=0 B.
- gamma replay1060_receipt/metadata: calls=256, inclusive 2.326 ms, requested=0 B, max live-after=96 B.
- gamma replay1060_receipt/native: calls=256, inclusive 2.326 ms, requested=0 B, max live-after=4,783,032 B.
- gamma replay1060_receipt/persistent: calls=256, inclusive 2.326 ms, requested=0 B, max live-after=8,103,552 B.
- Extracted Callgrind Ir 350,317,088 in scoped N4096 cold process. Zero traces excluded. Not a wall-time result.

## Forward native recovery research (not a benchmark or closure claim)
# R&D — separated cold wall vs retained memory debt after c1703
- At N1M, scalar source remains far from SQLite: whole object-first model/Carrier/current B1 plus retained raw Γ receipts and full historical conflict index exist in heap. With history guarantees kept, near a few MiB is not plausible merely by smaller structs; SQLite uses a bounded on-disk page-cache and reconstructs a WAL page index, not our exact semantic commit timeline. Do not equate exact inputs/durability with a fully equivalent guarantee or force SQLite to eagerly keep content it does not need.
- Smaller c1703 index: proof is static injective product decomposition into schema scope and local raw coordinate, with each projected sequence order-preserving. Geometry under dynamic parent prefix alone can explode tree count; c1704 keeps pair as one local key. Independent old oracle checks all lanes and exact effect foreign keys.
- Different prior measured debt: hot retained PREPARE's independently decoded Carrier/payload and COMMIT's already-issued equivalent Carrier persist separately. c1704 coalesces only after whole original comparison, hot publication only, unique pending descriptor, no alias evasion. Cold already sources exact Carrier from independently scanned WAL and matching durable receipts; do not promise improvement on cold from this cut. Main proof not CPU timing. Drops of old duplicate may move into normal hot writer turn; instrument separately, preserve migration fixed residual.
- Shared reopen CPU subgraph: recovered Regular edges submit SourceIssuedSchemaReceipts410::exact_relation_effects643 into prepare_combined_volatile387; that is one B1 advance already, not two. publish_private_replay1085 already retires old cell root before exact history writes and retains external pins by COW. Repeating either wouldn't be a fix. Next phase evidence: per-batch cold exact B1/prepare/validation/history requested bytes and visited nodes, compare scalar and Γ; run instrumented smaller N before touching target. Dense upsert_page1064 builds touched branch/leaf pages regardless of unique private source. Potential unified ownership-aware ordered overlay: consume old page if exact unique/same allocator issuer, preserving immutable old pinned data otherwise; prove new sorted leaf sequence = stable merge under original exact coordinate, branch bounds from each child's unchanged/patched upper key, moved values never copied or interpreted differently; no alternate query routing. This attacks allocated traffic, not a proof of near-SQLite steady RSS.
- Long-term native paged authority: canonical immutable run/page IDs, scoped authenticated WAL locator with proof-carrying role/index pages, bounded hot page pin/cache, decouple retained exact history from whole expanded heap. Need cold validation/forge oracle, read view pin across old checkpoint/replacement, durable compaction/epoch release, encryption/no-plaintext spill, fallback-free all existing domains. Evaluate against full original 31 diagnosis and ZDM instead of claim from one fixture. Avoid new format until cost and proof justify keeping existing layout vs real authority improvement (legacy compatibility is not required).

## Measured c1704 and aim correction
- N1M matched previous c1703/new c1704 native wait4 seed 2,655,288→2,142,672 KiB, fresh reopen 2,105,744→2,105,396 KiB (cold identical as intended). N131072 c1704 Global retained seed −60,981,232 B; actual allocations unchanged 13,311,395; observed extra frees 528,384, Persistent owner bytes unchanged 69,366,000 and cold Global delta +16 B. File 293,661,957 B unchanged to the byte in matched seed cases. Keep live lifetime claim, not avoided decoding. Opposite order N131072 seed phase times are 6.789→7.271s and 6.446→6.826s; current memory win need not guarantee speed, and serialized owner drop costs should be staged if future tests establish real impact.
- Instrumented N32768 scalar runtime replay 544.51ms, rounded exact prepare 237.57ms / ordinary semantic nested 155.17 / history 170.15 with dense tree update nested 72.14 / exact B1 48.01; durability recovery 46.25 ms. Γ runtime replay 296.47ms / prepare120.46 / B1 90.27 / history38.40 / durability30.13. Separate from paired timings; overlapping phases not additive. Shared major path is exact Prepare/B1, while scalar allocates significant history owner updates and semantic model. Callgrind N4096 total 350,317,088 Ir; independently CPUID native SHA-NI=true, Valgrind false, vendored SHA backend dispatches accordingly. Do not select crypto based on high instrument-only SHA Ir. Copying physical effect assembly is only ~2.7% of replay Ir on that run, not the next macro target.
- For a source-aware replay epoch producer, define frozen admitted source + ordered edge sequence. Each edge must consume the same verified source handle and raw payload under exact causal guard and retain exact original snapshots only when an original observer, migration, group formation, or exact stored support requests them. A private consumable builder may reuse children with uniquely owned, same-issuer pages; borrowed/other snapshots still get original COW. Sorting by original leaf separator before sparse materialization yields the original exact local sorted union if key partition spans never overlap; compactor must retain identical revision/effect FK/tombstone semantics, last owner release and independent cold hash checks. Avoid calling this an improvement before native real wall/alloc numbers. A proven huge cold improvement ultimately likely needs durable native page-backed authority directly readable under exact seal, not a few struct size reductions; 1M rows do not fit SQLite-sized hot memory if CFMD retains all expanded indexes and histories resident.


# Native replay R&D: what would actually move the SQLite tail
Evidence baseline c1704: single-file N32768 exact replay phases Scalar runtime 544.51ms, including exact B1 48.01, Prepare 237.57, history 170.15; Γ runtime 296.47ms, B1 90.27, Prepare 120.46, history 38.40. Phase log is instrumented/non-additive, not the matched N4096 ratio. Callgrind masks SHA-NI that native target has; do not pivot to high Ir SHA alone. Existing physical chunks are only 32 slots and the canonical hash prefixes include mutable counts: no incorrect constant-time prefix-reuse claim from an append. c1706 attacks dense history allocated traffic with one ownership-aware sorted merge, not a proof of eliminating the entire reopen tail.

## Model: durable native page owner, ordinary writer and fresh reopen
Let P_r be a sealed immutable catalog of native Physical, B1/order, nonrelation, and required historical roots at relation revision r. WAL normal entries already validate exact source-issued handles/payload/provenance and publish an exact semantic successor; today ordinary incremental WAL transition images omit most physical pages, and cold recreates expanded per-revision runtime objects even when no historical formation needs a broad root. Begin research with an exact stream receipt over touched slots and changed page-directory spans, expressed over the same original raw input owner, rather than a second decoded row roster. Separate first admissible payload from derived cached index geometry.

**Candidate direct reading:** Store typed immutable witness pages incrementally alongside the same committed native entry. A fingerprint alone is not write/recovery proof: each changed page must either be the same admitted immutable prior owner or independently match the exact guarded affected-slot transition, canonical raw storage digest, B1 birth/order/count and semantic root. An old generation remains accessible while any exact historical pin or checkpoint wants it. Snapshot page reads use the original native operator/identity algebra, not generic SQL fallback. Recover ordinary source using a verified committed page directory and check only exact touched proofs; migration/group prep and archive semantics must retain their current independent chain and source proof.
 
**Avoid false comparison:** Do not call writing a full checkpoint before only CFMD's timed reopen a fair fix. Compare same WAL/FULL and no automatic close checkpoint; any extra normal durable work/temp disk/page IO must be part of the paired seed/write costs (old data ~294MB versus SQLite ~477MB WAL in matched 1M Scalar fixture). Prefer storing rows once and dependency metadata once, not duplicating exact Carrier raw payload as a whole image. Plain analytical minimum raw cells for a million pairs of fixed word-typed coordinates already exceeds a nominal couple-MiB RAM target if all expanded in heap. Near SQLite process RSS needs file-backed bounded page pins/cache and an explicit retained-history read authority, not merely smaller vectors.
 
**Reversible proof staging:** First disk-backed borrowed page reader on selected exact relation scope, verify original old/new page content/order oracle, forged wrong generation / equal quotient different raw / changed slot / same-HEAD rotation and crash recovery all pre-existing modes. Then show runtime page faults/bounded per-process scratch, actual disk sizes and native wall both before and after the writer path, W/F/L history pins exact. Where format changes are needed use published new native authority (no legacy branch necessary per user), and recertify original covered storage/ZDM scopes rather than quietly substituting digest equality for their independent raw checks. This is a roadmap, not a benchmark result or selected diff.

## Parallel proof staging without concurrent timing: exact fixed-history owner coalescence
The c1704 extracted Scalar measurements put dense history at 72.14 instrumented ms and 72,146,104 B requested at N32768. c1706 addresses temporary COW in a privately owned lane, not duplicated independent scope trees. Identical immutable predecessor trees paired with the exact same ordered action roster define a congruence: each output timeline value and all ordering ranks are equal by determinism of per-key history insertion; the scopes remain separate and may diverge on their next independent update. On authoritative scalar insert the lifecycle entity/root histories both apply EnsurePresent; some field/object-field or carrier scopes may have exact Opaque rosters as well, but that is a measurement hypothesis. A private c1707 prototype groups by live root identity and exact roster (no digest authority), processes the group once, and splits when an action, key, or predecessor differs. It never gives canonical equality or authorization to scopes with shared physical pages. Test planned: old independent timeline map, same-cardinality different action, divergent later batch then equal update over different predecessor, earlier frozen pins, independent union-of-real-pages geometry. No c1707 build, production promotion or RSS/wall evidence at this cut; Heaptrack c1706 is queued behind the true release/timing/large/recovery jobs. This may cut persistent duplication without changing WAL, but does not implement a file-backed recovery architecture or replace it when seeking SQLite-class RSS.


## Raw finished memory summaries: CPU user/sys, I/O, RSS/PSS and bytes on disk
<details><summary>gamma-1705-131072/reopen.json</summary>

```json
{
  "binary": "large-owner-c1705-gamma",
  "mode": "reopen",
  "n": 131072,
  "utc": "2026-12-03T19:17:02.314034+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 240892,
  "rss_accounting": "native_wait4",
  "cpu_user": 1.43377,
  "cpu_sys": 0.280798,
  "wall_s": 1.8739429139995991,
  "events": [
    [
      0.0029514319994632388,
      "begin",
      "reopen"
    ],
    [
      1.2202646659998209,
      "end",
      "reopen"
    ],
    [
      1.2202703439998004,
      "begin",
      "steady"
    ],
    [
      1.3203871219993744,
      "end",
      "steady"
    ],
    [
      1.3203922499997134,
      "begin",
      "left"
    ],
    [
      1.3206490259999555,
      "end",
      "left"
    ],
    [
      1.3206521499996597,
      "begin",
      "right"
    ],
    [
      1.3206557260000409,
      "end",
      "right"
    ],
    [
      1.32065805899947,
      "begin",
      "join"
    ],
    [
      1.6766542149998713,
      "end",
      "join"
    ],
    [
      1.6766593929996816,
      "begin",
      "anti"
    ],
    [
      1.7709296859993628,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "reopen": 1.2173132340003576,
    "steady": 0.10011677799957397,
    "left": 0.00025677600024209823,
    "right": 3.576000381144695e-06,
    "join": 0.35599615600040124,
    "anti": 0.09427029299968126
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
    "reopen": {
      "VmHWM": 211252,
      "VmRSS": 211252,
      "RssAnon": 194044,
      "RssFile": 17208,
      "RssShmem": 0,
      "rchar": 18593299,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 210756,
      "Pss_Anon": 194168,
      "Pss_File": 16588,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 212220,
      "VmRSS": 212220,
      "RssAnon": 195008,
      "RssFile": 17212,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 55,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 211597,
      "Pss_Anon": 195008,
      "Pss_File": 16589,
      "Pss_Shmem": 0
    },
    "left": {
      "VmHWM": 213180,
      "VmRSS": 213180,
      "RssAnon": 195008,
      "RssFile": 18172,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 189,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "join": {
      "VmHWM": 236932,
      "VmRSS": 236932,
      "RssAnon": 218120,
      "RssFile": 18812,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 189,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 236309,
      "Pss_Anon": 218120,
      "Pss_File": 18189,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 240892,
      "VmRSS": 240732,
      "RssAnon": 221792,
      "RssFile": 18940,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 238,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 239885,
      "Pss_Anon": 221568,
      "Pss_File": 18317,
      "Pss_Shmem": 0
    },
    "between": {
      "VmHWM": 240892,
      "VmRSS": 238660,
      "RssAnon": 219720,
      "RssFile": 18940,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 282,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 238037,
      "Pss_Anon": 219720,
      "Pss_File": 18317,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 211252,
      "VmRSS": 211252,
      "RssAnon": 194044,
      "RssFile": 17208,
      "RssShmem": 0,
      "rchar": 18593299,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 210756,
      "Pss_Anon": 194168,
      "Pss_File": 16588,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 212220,
      "VmRSS": 212220,
      "RssAnon": 195008,
      "RssFile": 17212,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 55,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 211597,
      "Pss_Anon": 195008,
      "Pss_File": 16589,
      "Pss_Shmem": 0
    },
    "left": {
      "VmHWM": 213180,
      "VmRSS": 213180,
      "RssAnon": 195008,
      "RssFile": 18172,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 189,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "right": {},
    "join": {
      "VmHWM": 236932,
      "VmRSS": 236932,
      "RssAnon": 218120,
      "RssFile": 18812,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 189,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "anti": {
      "VmHWM": 240892,
      "VmRSS": 239432,
      "RssAnon": 220492,
      "RssFile": 18940,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 238,
      "read_bytes": 0,
      "write_bytes": 0
    }
  },
  "final_sample": {
    "VmHWM": 240892,
    "VmRSS": 238660,
    "RssAnon": 219720,
    "RssFile": 18940,
    "RssShmem": 0,
    "rchar": 18593555,
    "wchar": 282,
    "read_bytes": 0,
    "write_bytes": 0,
    "Pss": 238037,
    "Pss_Anon": 219720,
    "Pss_File": 18317,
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

<details><summary>gamma-1705-131072/seed.json</summary>

```json
{
  "binary": "large-owner-c1705-gamma",
  "mode": "seed",
  "n": 131072,
  "utc": "2026-12-03T19:16:58.656681+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 246484,
  "rss_accounting": "native_wait4",
  "cpu_user": 1.799664,
  "cpu_sys": 0.433982,
  "wall_s": 3.6566698019996693,
  "events": [
    [
      0.0024094210002658656,
      "begin",
      "create"
    ],
    [
      0.0062828629997966345,
      "end",
      "create"
    ],
    [
      0.006286076999458601,
      "begin",
      "seed"
    ],
    [
      2.9974207739996928,
      "end",
      "seed"
    ],
    [
      2.997427925000011,
      "begin",
      "steady"
    ],
    [
      3.0975648519997776,
      "end",
      "steady"
    ],
    [
      3.097569839999778,
      "begin",
      "left"
    ],
    [
      3.097749720000138,
      "end",
      "left"
    ],
    [
      3.0977513629995883,
      "begin",
      "right"
    ],
    [
      3.0977539460000116,
      "end",
      "right"
    ],
    [
      3.0977556389998426,
      "begin",
      "join"
    ],
    [
      3.4401932149994536,
      "end",
      "join"
    ],
    [
      3.4401984329997504,
      "begin",
      "anti"
    ],
    [
      3.5195997109995005,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "create": 0.003873441999530769,
    "seed": 2.991134697000234,
    "steady": 0.10013692699976673,
    "left": 0.00017988000035984442,
    "right": 2.5830004233284853e-06,
    "join": 0.342437575999611,
    "anti": 0.07940127799975016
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
      "VmHWM": 217368,
      "VmRSS": 217368,
      "RssAnon": 199940,
      "RssFile": 17428,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18519524,
      "read_bytes": 0,
      "write_bytes": 26873856,
      "Pss": 214201,
      "Pss_Anon": 197396,
      "Pss_File": 16805,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 218152,
      "VmRSS": 218152,
      "RssAnon": 200724,
      "RssFile": 17428,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18592600,
      "read_bytes": 0,
      "write_bytes": 26980352,
      "Pss": 217529,
      "Pss_Anon": 200724,
      "Pss_File": 16805,
      "Pss_Shmem": 0
    },
    "left": {
      "VmHWM": 218664,
      "VmRSS": 218664,
      "RssAnon": 200724,
      "RssFile": 17940,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18592734,
      "read_bytes": 0,
      "write_bytes": 26980352
    },
    "join": {
      "VmHWM": 242776,
      "VmRSS": 242776,
      "RssAnon": 224324,
      "RssFile": 18452,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18592734,
      "read_bytes": 0,
      "write_bytes": 26980352,
      "Pss": 242153,
      "Pss_Anon": 224324,
      "Pss_File": 17829,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 246484,
      "VmRSS": 246252,
      "RssAnon": 227608,
      "RssFile": 18644,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18592783,
      "read_bytes": 0,
      "write_bytes": 26980352,
      "Pss": 243321,
      "Pss_Anon": 225300,
      "Pss_File": 18021,
      "Pss_Shmem": 0
    },
    "between": {
      "VmHWM": 246484,
      "VmRSS": 244320,
      "RssAnon": 225612,
      "RssFile": 18708,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18592827,
      "read_bytes": 0,
      "write_bytes": 26980352,
      "Pss": 243697,
      "Pss_Anon": 225612,
      "Pss_File": 18085,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 217368,
      "VmRSS": 217368,
      "RssAnon": 199940,
      "RssFile": 17428,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18519524,
      "read_bytes": 0,
      "write_bytes": 26873856
    },
    "steady": {
      "VmHWM": 218152,
      "VmRSS": 218152,
      "RssAnon": 200724,
      "RssFile": 17428,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18592600,
      "read_bytes": 0,
      "write_bytes": 26980352,
      "Pss": 217529,
      "Pss_Anon": 200724,
      "Pss_File": 16805,
      "Pss_Shmem": 0
    },
    "left": {
      "VmHWM": 218664,
      "VmRSS": 218664,
      "RssAnon": 200724,
      "RssFile": 17940,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18592734,
      "read_bytes": 0,
      "write_bytes": 26980352
    },
    "right": {},
    "join": {
      "VmHWM": 242776,
      "VmRSS": 242776,
      "RssAnon": 224324,
      "RssFile": 18452,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18592734,
      "read_bytes": 0,
      "write_bytes": 26980352
    },
    "anti": {
      "VmHWM": 246484,
      "VmRSS": 245028,
      "RssAnon": 226384,
      "RssFile": 18644,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18592783,
      "read_bytes": 0,
      "write_bytes": 26980352
    }
  },
  "final_sample": {
    "VmHWM": 246484,
    "VmRSS": 244320,
    "RssAnon": 225612,
    "RssFile": 18708,
    "RssShmem": 0,
    "rchar": 10963,
    "wchar": 18592827,
    "read_bytes": 0,
    "write_bytes": 26980352,
    "Pss": 243697,
    "Pss_Anon": 225612,
    "Pss_File": 18085,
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

<details><summary>gamma-1705-32768/reopen.json</summary>

```json
{
  "binary": "large-owner-c1705-gamma",
  "mode": "reopen",
  "n": 32768,
  "utc": "2026-12-03T19:16:47.469503+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 73824,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.449227,
  "cpu_sys": 0.056672,
  "wall_s": 0.6360921630002849,
  "events": [
    [
      0.002310579000550206,
      "begin",
      "reopen"
    ],
    [
      0.4158558010003617,
      "end",
      "reopen"
    ],
    [
      0.4158633329998338,
      "begin",
      "steady"
    ],
    [
      0.5160248749998573,
      "end",
      "steady"
    ],
    [
      0.5160311139998157,
      "begin",
      "left"
    ],
    [
      0.5167287430003853,
      "end",
      "left"
    ],
    [
      0.5167320279997512,
      "begin",
      "right"
    ],
    [
      0.5167345919999207,
      "end",
      "right"
    ],
    [
      0.5167369150003651,
      "begin",
      "join"
    ],
    [
      0.5895620999999664,
      "end",
      "join"
    ],
    [
      0.589567187999819,
      "begin",
      "anti"
    ],
    [
      0.6066236300002856,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "reopen": 0.4135452219998115,
    "steady": 0.10016154200002347,
    "left": 0.0006976290005695773,
    "right": 2.564000169513747e-06,
    "join": 0.07282518499960133,
    "anti": 0.01705644200046663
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
      "VmHWM": 65540,
      "VmRSS": 65540,
      "RssAnon": 48796,
      "RssFile": 16744,
      "RssShmem": 0,
      "rchar": 4595651,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 63928,
      "Pss_Anon": 47804,
      "Pss_File": 16124,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 65900,
      "VmRSS": 65900,
      "RssAnon": 49088,
      "RssFile": 16812,
      "RssShmem": 0,
      "rchar": 4595907,
      "wchar": 55,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 65277,
      "Pss_Anon": 49088,
      "Pss_File": 16189,
      "Pss_Shmem": 0
    },
    "join": {
      "VmHWM": 72868,
      "VmRSS": 72868,
      "RssAnon": 54584,
      "RssFile": 18284,
      "RssShmem": 0,
      "rchar": 4595907,
      "wchar": 188,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 71641,
      "Pss_Anon": 53980,
      "Pss_File": 17661,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 73772,
      "VmRSS": 73772,
      "RssAnon": 55424,
      "RssFile": 18348,
      "RssShmem": 0,
      "rchar": 4595907,
      "wchar": 236,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "between": {
      "VmHWM": 73824,
      "VmRSS": 73768,
      "RssAnon": 55292,
      "RssFile": 18476,
      "RssShmem": 0,
      "rchar": 4595907,
      "wchar": 278,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 73081,
      "Pss_Anon": 55292,
      "Pss_File": 17789,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 65540,
      "VmRSS": 65540,
      "RssAnon": 48796,
      "RssFile": 16744,
      "RssShmem": 0,
      "rchar": 4595651,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 65900,
      "VmRSS": 65900,
      "RssAnon": 49088,
      "RssFile": 16812,
      "RssShmem": 0,
      "rchar": 4595907,
      "wchar": 55,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 65277,
      "Pss_Anon": 49088,
      "Pss_File": 16189,
      "Pss_Shmem": 0
    },
    "left": {},
    "right": {},
    "join": {
      "VmHWM": 72868,
      "VmRSS": 72868,
      "RssAnon": 54584,
      "RssFile": 18284,
      "RssShmem": 0,
      "rchar": 4595907,
      "wchar": 188,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "anti": {
      "VmHWM": 73772,
      "VmRSS": 73772,
      "RssAnon": 55424,
      "RssFile": 18348,
      "RssShmem": 0,
      "rchar": 4595907,
      "wchar": 236,
      "read_bytes": 0,
      "write_bytes": 0
    }
  },
  "final_sample": {
    "VmHWM": 73824,
    "VmRSS": 73768,
    "RssAnon": 55292,
    "RssFile": 18476,
    "RssShmem": 0,
    "rchar": 4595907,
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

<details><summary>gamma-1705-32768/seed.json</summary>

```json
{
  "binary": "large-owner-c1705-gamma",
  "mode": "seed",
  "n": 32768,
  "utc": "2026-12-03T19:16:46.643289+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 75492,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.377909,
  "cpu_sys": 0.040232,
  "wall_s": 0.825673638999433,
  "events": [
    [
      0.008792458999778319,
      "begin",
      "create"
    ],
    [
      0.019234486999266664,
      "end",
      "create"
    ],
    [
      0.019240094999986468,
      "begin",
      "seed"
    ],
    [
      0.6047045459999936,
      "end",
      "seed"
    ],
    [
      0.6047092429998884,
      "begin",
      "steady"
    ],
    [
      0.7048682119993828,
      "end",
      "steady"
    ],
    [
      0.7048743209998065,
      "begin",
      "left"
    ],
    [
      0.7050563549992148,
      "end",
      "left"
    ],
    [
      0.7050582879992362,
      "begin",
      "right"
    ],
    [
      0.7050604809992365,
      "end",
      "right"
    ],
    [
      0.7050622229999135,
      "begin",
      "join"
    ],
    [
      0.7790489989993148,
      "end",
      "join"
    ],
    [
      0.7790525939999497,
      "begin",
      "anti"
    ],
    [
      0.7995531439992192,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "create": 0.010442027999488346,
    "seed": 0.5854644510000071,
    "steady": 0.10015896899949439,
    "left": 0.00018203399940830423,
    "right": 2.193000000261236e-06,
    "join": 0.07398677599940129,
    "anti": 0.020500549999269424
  },
  "phase_max": {
    "startup": {
      "VmHWM": 124,
      "VmRSS": 124,
      "RssAnon": 100,
      "RssFile": 24,
      "RssShmem": 0,
      "rchar": 0,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "create": {
      "VmHWM": 13384,
      "VmRSS": 13384,
      "RssAnon": 480,
      "RssFile": 12904,
      "RssShmem": 0,
      "rchar": 10707,
      "wchar": 24659,
      "read_bytes": 28270592,
      "write_bytes": 28672
    },
    "seed": {
      "VmHWM": 67180,
      "VmRSS": 67180,
      "RssAnon": 49780,
      "RssFile": 17400,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4523265,
      "read_bytes": 28270592,
      "write_bytes": 6590464,
      "Pss": 64617,
      "Pss_Anon": 47840,
      "Pss_File": 16777,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 67956,
      "VmRSS": 67956,
      "RssAnon": 50556,
      "RssFile": 17400,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4594912,
      "read_bytes": 28270592,
      "write_bytes": 6692864,
      "Pss": 67333,
      "Pss_Anon": 50556,
      "Pss_File": 16777,
      "Pss_Shmem": 0
    },
    "left": {
      "VmHWM": 68532,
      "VmRSS": 68532,
      "RssAnon": 50556,
      "RssFile": 17976,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4595045,
      "read_bytes": 28270592,
      "write_bytes": 6692864
    },
    "join": {
      "VmHWM": 74824,
      "VmRSS": 74824,
      "RssAnon": 56272,
      "RssFile": 18552,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4595093,
      "read_bytes": 28270592,
      "write_bytes": 6692864,
      "Pss": 73329,
      "Pss_Anon": 55528,
      "Pss_File": 17801,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 75148,
      "VmRSS": 75148,
      "RssAnon": 56532,
      "RssFile": 18616,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4595093,
      "read_bytes": 28270592,
      "write_bytes": 6692864
    },
    "between": {
      "VmHWM": 75492,
      "VmRSS": 75424,
      "RssAnon": 56744,
      "RssFile": 18680,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4595135,
      "read_bytes": 28270592,
      "write_bytes": 6692864,
      "Pss": 74801,
      "Pss_Anon": 56744,
      "Pss_File": 18057,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {
      "VmHWM": 13384,
      "VmRSS": 13384,
      "RssAnon": 480,
      "RssFile": 12904,
      "RssShmem": 0,
      "rchar": 10707,
      "wchar": 24659,
      "read_bytes": 28270592,
      "write_bytes": 28672
    },
    "seed": {
      "VmHWM": 67180,
      "VmRSS": 67180,
      "RssAnon": 49780,
      "RssFile": 17400,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4523265,
      "read_bytes": 28270592,
      "write_bytes": 6590464
    },
    "steady": {
      "VmHWM": 67956,
      "VmRSS": 67956,
      "RssAnon": 50556,
      "RssFile": 17400,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4594912,
      "read_bytes": 28270592,
      "write_bytes": 6692864,
      "Pss": 67333,
      "Pss_Anon": 50556,
      "Pss_File": 16777,
      "Pss_Shmem": 0
    },
    "left": {
      "VmHWM": 68532,
      "VmRSS": 68532,
      "RssAnon": 50556,
      "RssFile": 17976,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4595045,
      "read_bytes": 28270592,
      "write_bytes": 6692864
    },
    "right": {},
    "join": {
      "VmHWM": 74824,
      "VmRSS": 74824,
      "RssAnon": 56272,
      "RssFile": 18552,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4595093,
      "read_bytes": 28270592,
      "write_bytes": 6692864
    },
    "anti": {
      "VmHWM": 75148,
      "VmRSS": 75148,
      "RssAnon": 56532,
      "RssFile": 18616,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4595093,
      "read_bytes": 28270592,
      "write_bytes": 6692864
    }
  },
  "final_sample": {
    "VmHWM": 75492,
    "VmRSS": 75424,
    "RssAnon": 56744,
    "RssFile": 18680,
    "RssShmem": 0,
    "rchar": 10963,
    "wchar": 4595135,
    "read_bytes": 28270592,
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

<details><summary>gamma-1706-131072/reopen.json</summary>

```json
{
  "binary": "large-owner-c1706-gamma",
  "mode": "reopen",
  "n": 131072,
  "utc": "2026-12-03T19:16:56.646335+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 240396,
  "rss_accounting": "native_wait4",
  "cpu_user": 1.689696,
  "cpu_sys": 0.121963,
  "wall_s": 2.0026598629992804,
  "events": [
    [
      0.004071319000104268,
      "begin",
      "reopen"
    ],
    [
      1.1251447409995308,
      "end",
      "reopen"
    ],
    [
      1.1251492579995102,
      "begin",
      "steady"
    ],
    [
      1.2270144129997789,
      "end",
      "steady"
    ],
    [
      1.2270224549993145,
      "begin",
      "left"
    ],
    [
      1.2272861209994517,
      "end",
      "left"
    ],
    [
      1.2272882439992827,
      "begin",
      "right"
    ],
    [
      1.227290066999558,
      "end",
      "right"
    ],
    [
      1.2272914089999176,
      "begin",
      "join"
    ],
    [
      1.7660393930000282,
      "end",
      "join"
    ],
    [
      1.7660486869999659,
      "begin",
      "anti"
    ],
    [
      1.875830644999951,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "reopen": 1.1210734219994265,
    "steady": 0.10186515500026871,
    "left": 0.0002636660001371638,
    "right": 1.823000275180675e-06,
    "join": 0.5387479840001106,
    "anti": 0.10978195799998502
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
    "reopen": {
      "VmHWM": 211048,
      "VmRSS": 211048,
      "RssAnon": 194336,
      "RssFile": 16712,
      "RssShmem": 0,
      "rchar": 18593299,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 208316,
      "Pss_Anon": 192224,
      "Pss_File": 16092,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 211856,
      "VmRSS": 211856,
      "RssAnon": 195012,
      "RssFile": 16844,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 55,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 211233,
      "Pss_Anon": 195012,
      "Pss_File": 16221,
      "Pss_Shmem": 0
    },
    "left": {
      "VmHWM": 213264,
      "VmRSS": 213264,
      "RssAnon": 195012,
      "RssFile": 18252,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 189,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "join": {
      "VmHWM": 236376,
      "VmRSS": 236376,
      "RssAnon": 218124,
      "RssFile": 18252,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 189,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 235753,
      "Pss_Anon": 218124,
      "Pss_File": 17629,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 240428,
      "VmRSS": 240428,
      "RssAnon": 221984,
      "RssFile": 18444,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 238,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 239073,
      "Pss_Anon": 221252,
      "Pss_File": 17821,
      "Pss_Shmem": 0
    },
    "between": {
      "VmHWM": 240396,
      "VmRSS": 238300,
      "RssAnon": 219728,
      "RssFile": 18572,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 282,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 237677,
      "Pss_Anon": 219728,
      "Pss_File": 17949,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 211048,
      "VmRSS": 211048,
      "RssAnon": 194336,
      "RssFile": 16712,
      "RssShmem": 0,
      "rchar": 18593299,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 211856,
      "VmRSS": 211856,
      "RssAnon": 195012,
      "RssFile": 16844,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 55,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 211233,
      "Pss_Anon": 195012,
      "Pss_File": 16221,
      "Pss_Shmem": 0
    },
    "left": {
      "VmHWM": 213264,
      "VmRSS": 213264,
      "RssAnon": 195012,
      "RssFile": 18252,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 189,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "right": {},
    "join": {
      "VmHWM": 236376,
      "VmRSS": 236376,
      "RssAnon": 218124,
      "RssFile": 18252,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 189,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "anti": {
      "VmHWM": 240428,
      "VmRSS": 240428,
      "RssAnon": 221984,
      "RssFile": 18444,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 238,
      "read_bytes": 0,
      "write_bytes": 0
    }
  },
  "final_sample": {
    "VmHWM": 240396,
    "VmRSS": 238300,
    "RssAnon": 219728,
    "RssFile": 18572,
    "RssShmem": 0,
    "rchar": 18593555,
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

<details><summary>gamma-1706-131072/seed.json</summary>

```json
{
  "binary": "large-owner-c1706-gamma",
  "mode": "seed",
  "n": 131072,
  "utc": "2026-12-03T19:16:53.024995+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 246556,
  "rss_accounting": "native_wait4",
  "cpu_user": 1.935268,
  "cpu_sys": 0.313405,
  "wall_s": 3.620525053000165,
  "events": [
    [
      0.0037107390007804497,
      "begin",
      "create"
    ],
    [
      0.00960548100010783,
      "end",
      "create"
    ],
    [
      0.009661696000875963,
      "begin",
      "seed"
    ],
    [
      2.7975594220006315,
      "end",
      "seed"
    ],
    [
      2.7975644699999975,
      "begin",
      "steady"
    ],
    [
      2.901840237000215,
      "end",
      "steady"
    ],
    [
      2.901844794000681,
      "begin",
      "left"
    ],
    [
      2.9018470080000043,
      "end",
      "left"
    ],
    [
      2.901848610000343,
      "begin",
      "right"
    ],
    [
      2.901851464000174,
      "end",
      "right"
    ],
    [
      2.9018538180007454,
      "begin",
      "join"
    ],
    [
      3.370767586000511,
      "end",
      "join"
    ],
    [
      3.3707721620003213,
      "begin",
      "anti"
    ],
    [
      3.4710450690008656,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "create": 0.00589474199932738,
    "seed": 2.7878977259997555,
    "steady": 0.10427576700021746,
    "left": 2.213999323430471e-06,
    "right": 2.8539998311316594e-06,
    "join": 0.4689137679997657,
    "anti": 0.10027290700054436
  },
  "phase_max": {
    "startup": {
      "VmHWM": 120,
      "VmRSS": 120,
      "RssAnon": 100,
      "RssFile": 20,
      "RssShmem": 0,
      "rchar": 0,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "seed": {
      "VmHWM": 217440,
      "VmRSS": 217440,
      "RssAnon": 199940,
      "RssFile": 17500,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18519431,
      "read_bytes": 0,
      "write_bytes": 26869760,
      "Pss": 216833,
      "Pss_Anon": 199956,
      "Pss_File": 16877,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 218232,
      "VmRSS": 218232,
      "RssAnon": 200732,
      "RssFile": 17500,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18592600,
      "read_bytes": 0,
      "write_bytes": 26980352,
      "Pss": 218449,
      "Pss_Anon": 200740,
      "Pss_File": 17709,
      "Pss_Shmem": 0
    },
    "join": {
      "VmHWM": 242924,
      "VmRSS": 242924,
      "RssAnon": 224336,
      "RssFile": 18588,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18592734,
      "read_bytes": 0,
      "write_bytes": 26980352,
      "Pss": 242301,
      "Pss_Anon": 224336,
      "Pss_File": 17965,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 246556,
      "VmRSS": 246364,
      "RssAnon": 227648,
      "RssFile": 18716,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18592783,
      "read_bytes": 0,
      "write_bytes": 26980352,
      "Pss": 245825,
      "Pss_Anon": 227732,
      "Pss_File": 18093,
      "Pss_Shmem": 0
    },
    "between": {
      "VmHWM": 246556,
      "VmRSS": 244468,
      "RssAnon": 225624,
      "RssFile": 18844,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18592827,
      "read_bytes": 0,
      "write_bytes": 26980352,
      "Pss": 243845,
      "Pss_Anon": 225624,
      "Pss_File": 18221,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 217440,
      "VmRSS": 217440,
      "RssAnon": 199940,
      "RssFile": 17500,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18519431,
      "read_bytes": 0,
      "write_bytes": 26869760,
      "Pss": 216833,
      "Pss_Anon": 199956,
      "Pss_File": 16877,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 218232,
      "VmRSS": 218232,
      "RssAnon": 200732,
      "RssFile": 17500,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18592600,
      "read_bytes": 0,
      "write_bytes": 26980352,
      "Pss": 218449,
      "Pss_Anon": 200740,
      "Pss_File": 17709,
      "Pss_Shmem": 0
    },
    "left": {},
    "right": {},
    "join": {
      "VmHWM": 242924,
      "VmRSS": 242924,
      "RssAnon": 224336,
      "RssFile": 18588,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18592734,
      "read_bytes": 0,
      "write_bytes": 26980352
    },
    "anti": {
      "VmHWM": 246556,
      "VmRSS": 245112,
      "RssAnon": 226396,
      "RssFile": 18716,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18592783,
      "read_bytes": 0,
      "write_bytes": 26980352
    }
  },
  "final_sample": {
    "VmHWM": 246556,
    "VmRSS": 244468,
    "RssAnon": 225624,
    "RssFile": 18844,
    "RssShmem": 0,
    "rchar": 10963,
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

<details><summary>gamma-1706-32768/reopen.json</summary>

```json
{
  "binary": "large-owner-c1706-gamma",
  "mode": "reopen",
  "n": 32768,
  "utc": "2026-12-03T19:16:48.873155+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 74160,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.302945,
  "cpu_sys": 0.02528,
  "wall_s": 0.43266937299995334,
  "events": [
    [
      0.0021008880003137165,
      "begin",
      "reopen"
    ],
    [
      0.22965118100000836,
      "end",
      "reopen"
    ],
    [
      0.2296588030003477,
      "begin",
      "steady"
    ],
    [
      0.329978814000242,
      "end",
      "steady"
    ],
    [
      0.3299821789996713,
      "begin",
      "left"
    ],
    [
      0.3299843429995235,
      "end",
      "left"
    ],
    [
      0.3299859449998621,
      "begin",
      "right"
    ],
    [
      0.3299877480003488,
      "end",
      "right"
    ],
    [
      0.32998940000015864,
      "begin",
      "join"
    ],
    [
      0.3962439910001194,
      "end",
      "join"
    ],
    [
      0.39624800700039486,
      "begin",
      "anti"
    ],
    [
      0.4129445489998034,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "reopen": 0.22755029299969465,
    "steady": 0.1003200109998943,
    "left": 2.1639998522005044e-06,
    "right": 1.8030004866886884e-06,
    "join": 0.06625459099996078,
    "anti": 0.01669654199940851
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
      "VmHWM": 65304,
      "VmRSS": 65304,
      "RssAnon": 48412,
      "RssFile": 16892,
      "RssShmem": 0,
      "rchar": 4595651,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 63688,
      "Pss_Anon": 47416,
      "Pss_File": 16272,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 66112,
      "VmRSS": 66112,
      "RssAnon": 49088,
      "RssFile": 17024,
      "RssShmem": 0,
      "rchar": 4595907,
      "wchar": 55,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 65489,
      "Pss_Anon": 49088,
      "Pss_File": 16401,
      "Pss_Shmem": 0
    },
    "join": {
      "VmHWM": 73216,
      "VmRSS": 73216,
      "RssAnon": 54720,
      "RssFile": 18496,
      "RssShmem": 0,
      "rchar": 4595907,
      "wchar": 188,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 72033,
      "Pss_Anon": 54160,
      "Pss_File": 17873,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 74040,
      "VmRSS": 74040,
      "RssAnon": 55416,
      "RssFile": 18624,
      "RssShmem": 0,
      "rchar": 4595907,
      "wchar": 236,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "between": {
      "VmHWM": 74160,
      "VmRSS": 73980,
      "RssAnon": 55292,
      "RssFile": 18688,
      "RssShmem": 0,
      "rchar": 4595907,
      "wchar": 278,
      "read_bytes": 0,
      "write_bytes": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 65304,
      "VmRSS": 65304,
      "RssAnon": 48412,
      "RssFile": 16892,
      "RssShmem": 0,
      "rchar": 4595651,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 66112,
      "VmRSS": 66112,
      "RssAnon": 49088,
      "RssFile": 17024,
      "RssShmem": 0,
      "rchar": 4595907,
      "wchar": 55,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 65489,
      "Pss_Anon": 49088,
      "Pss_File": 16401,
      "Pss_Shmem": 0
    },
    "left": {},
    "right": {},
    "join": {
      "VmHWM": 73216,
      "VmRSS": 73216,
      "RssAnon": 54720,
      "RssFile": 18496,
      "RssShmem": 0,
      "rchar": 4595907,
      "wchar": 188,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "anti": {
      "VmHWM": 74040,
      "VmRSS": 74040,
      "RssAnon": 55416,
      "RssFile": 18624,
      "RssShmem": 0,
      "rchar": 4595907,
      "wchar": 236,
      "read_bytes": 0,
      "write_bytes": 0
    }
  },
  "final_sample": {
    "VmHWM": 74160,
    "VmRSS": 73980,
    "RssAnon": 55292,
    "RssFile": 18688,
    "RssShmem": 0,
    "rchar": 4595907,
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

<details><summary>gamma-1706-32768/seed.json</summary>

```json
{
  "binary": "large-owner-c1706-gamma",
  "mode": "seed",
  "n": 32768,
  "utc": "2026-12-03T19:16:48.110544+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 75688,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.354391,
  "cpu_sys": 0.050919,
  "wall_s": 0.7621563470002002,
  "events": [
    [
      0.003675044999909005,
      "begin",
      "create"
    ],
    [
      0.009396387000379036,
      "end",
      "create"
    ],
    [
      0.009399702000337129,
      "begin",
      "seed"
    ],
    [
      0.5549767649999922,
      "end",
      "seed"
    ],
    [
      0.5549826839996967,
      "begin",
      "steady"
    ],
    [
      0.655089253999904,
      "end",
      "steady"
    ],
    [
      0.6550926390000313,
      "begin",
      "left"
    ],
    [
      0.6553471819997867,
      "end",
      "left"
    ],
    [
      0.6553503659997659,
      "begin",
      "right"
    ],
    [
      0.6553531409999778,
      "end",
      "right"
    ],
    [
      0.6553551440001684,
      "begin",
      "join"
    ],
    [
      0.720184116999917,
      "end",
      "join"
    ],
    [
      0.7201883529996849,
      "begin",
      "anti"
    ],
    [
      0.7373199980002028,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "create": 0.005721342000470031,
    "seed": 0.545577062999655,
    "steady": 0.10010657000020728,
    "left": 0.0002545429997553583,
    "right": 2.775000211840961e-06,
    "join": 0.06482897299974866,
    "anti": 0.017131645000517892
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
      "VmHWM": 67668,
      "VmRSS": 67668,
      "RssAnon": 50168,
      "RssFile": 17500,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4558972,
      "read_bytes": 0,
      "write_bytes": 6639616,
      "Pss": 63945,
      "Pss_Anon": 47068,
      "Pss_File": 16877,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 68064,
      "VmRSS": 68064,
      "RssAnon": 50564,
      "RssFile": 17500,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4594912,
      "read_bytes": 0,
      "write_bytes": 6692864,
      "Pss": 67441,
      "Pss_Anon": 50564,
      "Pss_File": 16877,
      "Pss_Shmem": 0
    },
    "join": {
      "VmHWM": 74868,
      "VmRSS": 74868,
      "RssAnon": 56280,
      "RssFile": 18588,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4595045,
      "read_bytes": 0,
      "write_bytes": 6692864,
      "Pss": 73809,
      "Pss_Anon": 55844,
      "Pss_File": 17965,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 75568,
      "VmRSS": 75568,
      "RssAnon": 56852,
      "RssFile": 18716,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4595093,
      "read_bytes": 0,
      "write_bytes": 6692864
    },
    "between": {
      "VmHWM": 75688,
      "VmRSS": 75592,
      "RssAnon": 56748,
      "RssFile": 18844,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4595135,
      "read_bytes": 0,
      "write_bytes": 6692864,
      "Pss": 74969,
      "Pss_Anon": 56748,
      "Pss_File": 18221,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 67668,
      "VmRSS": 67668,
      "RssAnon": 50168,
      "RssFile": 17500,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4558972,
      "read_bytes": 0,
      "write_bytes": 6639616
    },
    "steady": {
      "VmHWM": 68064,
      "VmRSS": 68064,
      "RssAnon": 50564,
      "RssFile": 17500,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4594912,
      "read_bytes": 0,
      "write_bytes": 6692864,
      "Pss": 67441,
      "Pss_Anon": 50564,
      "Pss_File": 16877,
      "Pss_Shmem": 0
    },
    "left": {},
    "right": {},
    "join": {
      "VmHWM": 74868,
      "VmRSS": 74868,
      "RssAnon": 56280,
      "RssFile": 18588,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4595045,
      "read_bytes": 0,
      "write_bytes": 6692864
    },
    "anti": {
      "VmHWM": 75568,
      "VmRSS": 75568,
      "RssAnon": 56852,
      "RssFile": 18716,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4595093,
      "read_bytes": 0,
      "write_bytes": 6692864
    }
  },
  "final_sample": {
    "VmHWM": 75688,
    "VmRSS": 75592,
    "RssAnon": 56748,
    "RssFile": 18844,
    "RssShmem": 0,
    "rchar": 10963,
    "wchar": 4595135,
    "read_bytes": 0,
    "write_bytes": 6692864,
    "Pss": 74969,
    "Pss_Anon": 56748,
    "Pss_File": 18221,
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

<details><summary>gamma-sqlite-131072/reopen.json</summary>

```json
{
  "binary": "large-gamma-sqlite",
  "mode": "reopen",
  "n": 131072,
  "utc": "2026-12-03T19:16:52.741918+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 4096,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.107013,
  "cpu_sys": 0.059402,
  "wall_s": 0.2729382939996867,
  "events": [
    [
      0.006779413000003842,
      "begin",
      "reopen"
    ],
    [
      0.049916674999622046,
      "end",
      "reopen"
    ],
    [
      0.04994642000019667,
      "begin",
      "steady"
    ],
    [
      0.15086609199988743,
      "end",
      "steady"
    ],
    [
      0.1508705389996976,
      "begin",
      "left"
    ],
    [
      0.15476430199942115,
      "end",
      "left"
    ],
    [
      0.15476796799976,
      "begin",
      "right"
    ],
    [
      0.15477000099963334,
      "end",
      "right"
    ],
    [
      0.15477145299973927,
      "begin",
      "join"
    ],
    [
      0.21053734199995233,
      "end",
      "join"
    ],
    [
      0.2105581229998279,
      "begin",
      "anti"
    ],
    [
      0.27255095199961943,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "reopen": 0.043137261999618204,
    "steady": 0.10091967199969076,
    "left": 0.003893762999723549,
    "right": 2.032999873335939e-06,
    "join": 0.055765889000213065,
    "anti": 0.06199282899979153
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
      "VmHWM": 1740,
      "VmRSS": 1740,
      "RssAnon": 268,
      "RssFile": 1472,
      "RssShmem": 0,
      "rchar": 98321504,
      "wchar": 67,
      "read_bytes": 0,
      "write_bytes": 192512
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
      "Pss": 1419,
      "Pss_Anon": 324,
      "Pss_File": 1095,
      "Pss_Shmem": 0
    },
    "join": {
      "VmHWM": 4112,
      "VmRSS": 4112,
      "RssAnon": 2312,
      "RssFile": 1800,
      "RssShmem": 0,
      "rchar": 107730568,
      "wchar": 237,
      "read_bytes": 0,
      "write_bytes": 192512,
      "Pss": 3432,
      "Pss_Anon": 2312,
      "Pss_File": 1120,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 4112,
      "VmRSS": 4112,
      "RssAnon": 2312,
      "RssFile": 1800,
      "RssShmem": 0,
      "rchar": 111134344,
      "wchar": 286,
      "read_bytes": 0,
      "write_bytes": 192512,
      "Pss": 3432,
      "Pss_Anon": 2312,
      "Pss_File": 1120,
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
      "rchar": 98321504,
      "wchar": 67,
      "read_bytes": 0,
      "write_bytes": 192512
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
      "Pss": 1419,
      "Pss_Anon": 324,
      "Pss_File": 1095,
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
      "rchar": 107730568,
      "wchar": 237,
      "read_bytes": 0,
      "write_bytes": 192512
    },
    "anti": {
      "VmHWM": 4112,
      "VmRSS": 4112,
      "RssAnon": 2312,
      "RssFile": 1800,
      "RssShmem": 0,
      "rchar": 111134344,
      "wchar": 286,
      "read_bytes": 0,
      "write_bytes": 192512
    }
  },
  "final_sample": {
    "VmHWM": 4112,
    "VmRSS": 4112,
    "RssAnon": 2312,
    "RssFile": 1800,
    "RssShmem": 0,
    "rchar": 111134344,
    "wchar": 286,
    "read_bytes": 0,
    "write_bytes": 192512
  },
  "files": {
    "main.db-wal": {
      "bytes": 100519792,
      "blocks": 100524032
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
  "utc": "2026-12-03T19:16:50.138460+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 4480,
  "rss_accounting": "native_wait4",
  "cpu_user": 1.48684,
  "cpu_sys": 0.267469,
  "wall_s": 2.6024898449995817,
  "events": [
    [
      0.002307429000211414,
      "begin",
      "create"
    ],
    [
      0.010418257999845082,
      "end",
      "create"
    ],
    [
      0.010425548999592138,
      "begin",
      "seed"
    ],
    [
      2.3797557679999954,
      "end",
      "seed"
    ],
    [
      2.3797613469996577,
      "begin",
      "steady"
    ],
    [
      2.4798929540002064,
      "end",
      "steady"
    ],
    [
      2.47989748100008,
      "begin",
      "left"
    ],
    [
      2.4844507870002417,
      "end",
      "left"
    ],
    [
      2.484454602000369,
      "begin",
      "right"
    ],
    [
      2.4855006050001975,
      "end",
      "right"
    ],
    [
      2.485503109000092,
      "begin",
      "join"
    ],
    [
      2.5455046199995195,
      "end",
      "join"
    ],
    [
      2.5455122510002184,
      "begin",
      "anti"
    ],
    [
      2.600684091000403,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "create": 0.008110828999633668,
    "seed": 2.3693302190004033,
    "steady": 0.10013160700054868,
    "left": 0.004553306000161683,
    "right": 0.001046002999828488,
    "join": 0.06000151099942741,
    "anti": 0.0551718400001846
  },
  "phase_max": {
    "startup": {
      "VmHWM": 88,
      "VmRSS": 88,
      "RssAnon": 32,
      "RssFile": 56,
      "RssShmem": 0,
      "rchar": 2468,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "seed": {
      "VmHWM": 4636,
      "VmRSS": 4636,
      "RssAnon": 2764,
      "RssFile": 1872,
      "RssShmem": 0,
      "rchar": 394992,
      "wchar": 100223777,
      "read_bytes": 0,
      "write_bytes": 104648704,
      "Pss": 3945,
      "Pss_Anon": 2764,
      "Pss_File": 1181,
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
      "Pss": 3945,
      "Pss_Anon": 2764,
      "Pss_File": 1181,
      "Pss_Shmem": 0
    },
    "right": {
      "VmHWM": 4636,
      "VmRSS": 4636,
      "RssAnon": 2764,
      "RssFile": 1872,
      "RssShmem": 0,
      "rchar": 2877168,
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
      "rchar": 7317232,
      "wchar": 100524734,
      "read_bytes": 0,
      "write_bytes": 104955904,
      "Pss": 3953,
      "Pss_Anon": 2764,
      "Pss_File": 1189,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 4644,
      "VmRSS": 4644,
      "RssAnon": 2764,
      "RssFile": 1880,
      "RssShmem": 0,
      "rchar": 11372272,
      "wchar": 100524783,
      "read_bytes": 0,
      "write_bytes": 104955904,
      "Pss": 3953,
      "Pss_Anon": 2764,
      "Pss_File": 1189,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 4636,
      "VmRSS": 4636,
      "RssAnon": 2764,
      "RssFile": 1872,
      "RssShmem": 0,
      "rchar": 394992,
      "wchar": 100223777,
      "read_bytes": 0,
      "write_bytes": 104648704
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
      "Pss": 3945,
      "Pss_Anon": 2764,
      "Pss_File": 1181,
      "Pss_Shmem": 0
    },
    "left": {},
    "right": {
      "VmHWM": 4636,
      "VmRSS": 4636,
      "RssAnon": 2764,
      "RssFile": 1872,
      "RssShmem": 0,
      "rchar": 2877168,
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
      "rchar": 7317232,
      "wchar": 100524734,
      "read_bytes": 0,
      "write_bytes": 104955904
    },
    "anti": {
      "VmHWM": 4644,
      "VmRSS": 4644,
      "RssAnon": 2764,
      "RssFile": 1880,
      "RssShmem": 0,
      "rchar": 11372272,
      "wchar": 100524783,
      "read_bytes": 0,
      "write_bytes": 104955904
    }
  },
  "final_sample": {
    "VmHWM": 4644,
    "VmRSS": 4644,
    "RssAnon": 2764,
    "RssFile": 1880,
    "RssShmem": 0,
    "rchar": 11372272,
    "wchar": 100524783,
    "read_bytes": 0,
    "write_bytes": 104955904
  },
  "files": {
    "main.db-wal": {
      "bytes": 100519792,
      "blocks": 100524032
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
  "utc": "2026-12-03T19:16:49.977488+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 2944,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.024117,
  "cpu_sys": 0.020278,
  "wall_s": 0.15766368599997804,
  "events": [
    [
      0.004058251000060409,
      "begin",
      "reopen"
    ],
    [
      0.024832682999658573,
      "end",
      "reopen"
    ],
    [
      0.024835796999468585,
      "begin",
      "steady"
    ],
    [
      0.12497098099993309,
      "end",
      "steady"
    ],
    [
      0.12497510699995473,
      "begin",
      "left"
    ],
    [
      0.1257324560001507,
      "end",
      "left"
    ],
    [
      0.12573486899964337,
      "begin",
      "right"
    ],
    [
      0.12597675300003175,
      "end",
      "right"
    ],
    [
      0.1259785659995032,
      "begin",
      "join"
    ],
    [
      0.13640422400021635,
      "end",
      "join"
    ],
    [
      0.13640714899975137,
      "begin",
      "anti"
    ],
    [
      0.14651504499943258,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "reopen": 0.020774431999598164,
    "steady": 0.1001351840004645,
    "left": 0.0007573490001959726,
    "right": 0.00024188400038838154,
    "join": 0.010425658000713156,
    "anti": 0.010107895999681205
  },
  "phase_max": {
    "startup": {
      "VmHWM": 12,
      "VmRSS": 12,
      "RssAnon": 12,
      "RssFile": 0,
      "RssShmem": 0,
      "rchar": 1636,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "reopen": {
      "VmHWM": 1660,
      "VmRSS": 1660,
      "RssAnon": 284,
      "RssFile": 1376,
      "RssShmem": 0,
      "rchar": 24264480,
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
      "Pss": 1295,
      "Pss_Anon": 328,
      "Pss_File": 967,
      "Pss_Shmem": 0
    },
    "join": {
      "VmHWM": 2976,
      "VmRSS": 2976,
      "RssAnon": 1304,
      "RssFile": 1672,
      "RssShmem": 0,
      "rchar": 25272096,
      "wchar": 252,
      "read_bytes": 0,
      "write_bytes": 61440
    },
    "between": {
      "VmHWM": 2944,
      "VmRSS": 2848,
      "RssAnon": 1240,
      "RssFile": 1608,
      "RssShmem": 0,
      "rchar": 25272096,
      "wchar": 282,
      "read_bytes": 0,
      "write_bytes": 61440
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 1660,
      "VmRSS": 1660,
      "RssAnon": 284,
      "RssFile": 1376,
      "RssShmem": 0,
      "rchar": 24264480,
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
      "Pss": 1295,
      "Pss_Anon": 328,
      "Pss_File": 967,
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
      "wchar": 252,
      "read_bytes": 0,
      "write_bytes": 61440
    },
    "anti": {}
  },
  "final_sample": {
    "VmHWM": 2944,
    "VmRSS": 2848,
    "RssAnon": 1240,
    "RssFile": 1608,
    "RssShmem": 0,
    "rchar": 25272096,
    "wchar": 282,
    "read_bytes": 0,
    "write_bytes": 61440
  },
  "files": {
    "main.db-wal": {
      "bytes": 24254472,
      "blocks": 24260608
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
  "utc": "2026-12-03T19:16:49.306873+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 4352,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.340563,
  "cpu_sys": 0.059974,
  "wall_s": 0.6692951810000523,
  "events": [
    [
      0.0030468409995592083,
      "begin",
      "create"
    ],
    [
      0.013313770999957342,
      "end",
      "create"
    ],
    [
      0.013316303999999946,
      "begin",
      "seed"
    ],
    [
      0.5414255119994777,
      "end",
      "seed"
    ],
    [
      0.5414314409999861,
      "begin",
      "steady"
    ],
    [
      0.6415696240001125,
      "end",
      "steady"
    ],
    [
      0.64157417000024,
      "begin",
      "left"
    ],
    [
      0.6441553509994264,
      "end",
      "left"
    ],
    [
      0.6441584959993634,
      "begin",
      "right"
    ],
    [
      0.6449613129998397,
      "end",
      "right"
    ],
    [
      0.6449642070001573,
      "begin",
      "join"
    ],
    [
      0.6566372659999615,
      "end",
      "join"
    ],
    [
      0.6566414119997717,
      "begin",
      "anti"
    ],
    [
      0.667102438999791,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "create": 0.010266930000398133,
    "seed": 0.5281092079994778,
    "steady": 0.10013818300012645,
    "left": 0.002581180999186472,
    "right": 0.0008028170004763524,
    "join": 0.011673058999804198,
    "anti": 0.010461027000019385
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
      "read_bytes": 16384,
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
      "read_bytes": 32768,
      "write_bytes": 172032
    },
    "seed": {
      "VmHWM": 4492,
      "VmRSS": 4492,
      "RssAnon": 2748,
      "RssFile": 1744,
      "RssShmem": 0,
      "rchar": 46832,
      "wchar": 23876001,
      "read_bytes": 32768,
      "write_bytes": 25026560,
      "Pss": 3801,
      "Pss_Anon": 2748,
      "Pss_File": 1053,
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
      "read_bytes": 32768,
      "write_bytes": 25427968,
      "Pss": 3801,
      "Pss_Anon": 2748,
      "Pss_File": 1053,
      "Pss_Shmem": 0
    },
    "join": {
      "VmHWM": 4500,
      "VmRSS": 4500,
      "RssAnon": 2748,
      "RssFile": 1752,
      "RssShmem": 0,
      "rchar": 599792,
      "wchar": 24259341,
      "read_bytes": 32768,
      "write_bytes": 25427968
    },
    "anti": {
      "VmHWM": 4500,
      "VmRSS": 4500,
      "RssAnon": 2748,
      "RssFile": 1752,
      "RssShmem": 0,
      "rchar": 599792,
      "wchar": 24259419,
      "read_bytes": 32768,
      "write_bytes": 25427968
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
      "read_bytes": 32768,
      "write_bytes": 172032
    },
    "seed": {
      "VmHWM": 4492,
      "VmRSS": 4492,
      "RssAnon": 2748,
      "RssFile": 1744,
      "RssShmem": 0,
      "rchar": 46832,
      "wchar": 23876001,
      "read_bytes": 32768,
      "write_bytes": 25026560,
      "Pss": 3801,
      "Pss_Anon": 2748,
      "Pss_File": 1053,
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
      "read_bytes": 32768,
      "write_bytes": 25427968,
      "Pss": 3801,
      "Pss_Anon": 2748,
      "Pss_File": 1053,
      "Pss_Shmem": 0
    },
    "left": {},
    "right": {},
    "join": {
      "VmHWM": 4500,
      "VmRSS": 4500,
      "RssAnon": 2748,
      "RssFile": 1752,
      "RssShmem": 0,
      "rchar": 599792,
      "wchar": 24259341,
      "read_bytes": 32768,
      "write_bytes": 25427968
    },
    "anti": {
      "VmHWM": 4500,
      "VmRSS": 4500,
      "RssAnon": 2748,
      "RssFile": 1752,
      "RssShmem": 0,
      "rchar": 599792,
      "wchar": 24259419,
      "read_bytes": 32768,
      "write_bytes": 25427968
    }
  },
  "final_sample": {
    "VmHWM": 4500,
    "VmRSS": 4500,
    "RssAnon": 2748,
    "RssFile": 1752,
    "RssShmem": 0,
    "rchar": 599792,
    "wchar": 24259419,
    "read_bytes": 32768,
    "write_bytes": 25427968
  },
  "files": {
    "main.db-wal": {
      "bytes": 24254472,
      "blocks": 24260608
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

<details><summary>scalar-1705-1000000/reopen.json</summary>

```json
{
  "binary": "large-owner-c1705",
  "mode": "reopen",
  "n": 1000000,
  "utc": "2026-12-03T19:21:08.647411+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 1959220,
  "rss_accounting": "native_wait4",
  "cpu_user": 40.329237,
  "cpu_sys": 3.095345,
  "wall_s": 54.00682068700007,
  "events": [
    [
      0.003057873999750882,
      "begin",
      "reopen"
    ],
    [
      50.348927046000426,
      "end",
      "reopen"
    ],
    [
      50.348935469000025,
      "begin",
      "steady"
    ],
    [
      50.45971831499992,
      "end",
      "steady"
    ],
    [
      50.459723111999665,
      "begin",
      "verify"
    ],
    [
      51.22041372300009,
      "end",
      "verify"
    ],
    [
      51.22041975199954,
      "begin",
      "close"
    ]
  ],
  "phase_s": {
    "reopen": 50.345869172000675,
    "steady": 0.11078284599989274,
    "verify": 0.7606906110004275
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
    "reopen": {
      "VmHWM": 1826908,
      "VmRSS": 1826908,
      "RssAnon": 1810268,
      "RssFile": 16652,
      "RssShmem": 0,
      "rchar": 293658611,
      "wchar": 19,
      "read_bytes": 217088,
      "write_bytes": 0,
      "Pss": 1826080,
      "Pss_Anon": 1810068,
      "Pss_File": 16024,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 1828144,
      "VmRSS": 1828144,
      "RssAnon": 1810412,
      "RssFile": 17732,
      "RssShmem": 0,
      "rchar": 293658867,
      "wchar": 129,
      "read_bytes": 286720,
      "write_bytes": 0,
      "Pss": 1827512,
      "Pss_Anon": 1810412,
      "Pss_File": 17100,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 1959324,
      "VmRSS": 1959324,
      "RssAnon": 1940956,
      "RssFile": 18368,
      "RssShmem": 0,
      "rchar": 293658867,
      "wchar": 239,
      "read_bytes": 286720,
      "write_bytes": 0,
      "Pss": 1958692,
      "Pss_Anon": 1940956,
      "Pss_File": 17736,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 1959220,
      "VmRSS": 1935884,
      "RssAnon": 1917516,
      "RssFile": 18368,
      "RssShmem": 0,
      "rchar": 293658867,
      "wchar": 288,
      "read_bytes": 286720,
      "write_bytes": 0,
      "Pss": 1935252,
      "Pss_Anon": 1917516,
      "Pss_File": 17745,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 1826908,
      "VmRSS": 1826908,
      "RssAnon": 1810268,
      "RssFile": 16640,
      "RssShmem": 0,
      "rchar": 293658611,
      "wchar": 19,
      "read_bytes": 217088,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 1828144,
      "VmRSS": 1828144,
      "RssAnon": 1810412,
      "RssFile": 17732,
      "RssShmem": 0,
      "rchar": 293658867,
      "wchar": 129,
      "read_bytes": 286720,
      "write_bytes": 0,
      "Pss": 1827512,
      "Pss_Anon": 1810412,
      "Pss_File": 17100,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 1959324,
      "VmRSS": 1959324,
      "RssAnon": 1940956,
      "RssFile": 18368,
      "RssShmem": 0,
      "rchar": 293658867,
      "wchar": 239,
      "read_bytes": 286720,
      "write_bytes": 0,
      "Pss": 1958692,
      "Pss_Anon": 1940956,
      "Pss_File": 17736,
      "Pss_Shmem": 0
    }
  },
  "final_sample": {
    "VmHWM": 1959220,
    "VmRSS": 1828864,
    "RssAnon": 1810496,
    "RssFile": 18368,
    "RssShmem": 0,
    "rchar": 293658867,
    "wchar": 288,
    "read_bytes": 286720,
    "write_bytes": 0,
    "Pss": 1828241,
    "Pss_Anon": 1810496,
    "Pss_File": 17745,
    "Pss_Shmem": 0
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

<details><summary>scalar-1705-1000000/seed.json</summary>

```json
{
  "binary": "large-owner-c1705",
  "mode": "seed",
  "n": 1000000,
  "utc": "2026-12-03T19:19:35.099928+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 1945696,
  "rss_accounting": "native_wait4",
  "cpu_user": 63.726131,
  "cpu_sys": 6.772775,
  "wall_s": 93.54707111700009,
  "events": [
    [
      0.004101393000382814,
      "begin",
      "create"
    ],
    [
      0.01054165000005014,
      "end",
      "create"
    ],
    [
      0.010545115000240912,
      "begin",
      "seed"
    ],
    [
      90.0614783129995,
      "end",
      "seed"
    ],
    [
      90.06148378099988,
      "begin",
      "steady"
    ],
    [
      90.1648916690001,
      "end",
      "steady"
    ],
    [
      90.164896366,
      "begin",
      "verify"
    ],
    [
      90.98396861499987,
      "end",
      "verify"
    ],
    [
      90.98397519500031,
      "begin",
      "close"
    ]
  ],
  "phase_s": {
    "create": 0.0064402569996673265,
    "seed": 90.05093319799926,
    "steady": 0.10340788800021983,
    "verify": 0.8190722489998734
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
      "VmHWM": 1813464,
      "VmRSS": 1813464,
      "RssAnon": 1794552,
      "RssFile": 18912,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 293658134,
      "read_bytes": 2007040,
      "write_bytes": 357642240,
      "Pss": 1812712,
      "Pss_Anon": 1794432,
      "Pss_File": 18286,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 1813528,
      "VmRSS": 1813528,
      "RssAnon": 1794552,
      "RssFile": 18976,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 293658349,
      "read_bytes": 2007040,
      "write_bytes": 357646336,
      "Pss": 1812908,
      "Pss_Anon": 1794564,
      "Pss_File": 18344,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 1945816,
      "VmRSS": 1945816,
      "RssAnon": 1926840,
      "RssFile": 18976,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 293658459,
      "read_bytes": 2007040,
      "write_bytes": 357646336,
      "Pss": 1945184,
      "Pss_Anon": 1926840,
      "Pss_File": 18344,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 1945696,
      "VmRSS": 1922440,
      "RssAnon": 1903400,
      "RssFile": 19040,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 293658508,
      "read_bytes": 2007040,
      "write_bytes": 357646336,
      "Pss": 1921817,
      "Pss_Anon": 1903400,
      "Pss_File": 18417,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 1813464,
      "VmRSS": 1813464,
      "RssAnon": 1794552,
      "RssFile": 18912,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 293658134,
      "read_bytes": 2007040,
      "write_bytes": 357642240
    },
    "steady": {
      "VmHWM": 1813528,
      "VmRSS": 1813528,
      "RssAnon": 1794552,
      "RssFile": 18976,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 293658349,
      "read_bytes": 2007040,
      "write_bytes": 357646336,
      "Pss": 1812908,
      "Pss_Anon": 1794564,
      "Pss_File": 18344,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 1945816,
      "VmRSS": 1945816,
      "RssAnon": 1926840,
      "RssFile": 18976,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 293658459,
      "read_bytes": 2007040,
      "write_bytes": 357646336,
      "Pss": 1945184,
      "Pss_Anon": 1926840,
      "Pss_File": 18344,
      "Pss_Shmem": 0
    }
  },
  "final_sample": {
    "VmHWM": 1945696,
    "VmRSS": 1922440,
    "RssAnon": 1903400,
    "RssFile": 19040,
    "RssShmem": 0,
    "rchar": 10847,
    "wchar": 293658508,
    "read_bytes": 2007040,
    "write_bytes": 357646336,
    "Pss": 1921817,
    "Pss_Anon": 1903400,
    "Pss_File": 18417,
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

<details><summary>scalar-1705-131072/reopen.json</summary>

```json
{
  "binary": "large-owner-c1705",
  "mode": "reopen",
  "n": 131072,
  "utc": "2026-12-03T19:16:09.459118+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 272044,
  "rss_accounting": "native_wait4",
  "cpu_user": 2.729699,
  "cpu_sys": 0.155395,
  "wall_s": 3.0849457260001145,
  "events": [
    [
      0.002760078999926918,
      "begin",
      "reopen"
    ],
    [
      2.611034576999373,
      "end",
      "reopen"
    ],
    [
      2.6110396949998176,
      "begin",
      "steady"
    ],
    [
      2.713223796999955,
      "end",
      "steady"
    ],
    [
      2.7132280129999344,
      "begin",
      "verify"
    ],
    [
      2.7898476609998397,
      "end",
      "verify"
    ],
    [
      2.789852328000052,
      "begin",
      "close"
    ],
    [
      3.0717966599995634,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "reopen": 2.608274497999446,
    "steady": 0.1021841020001375,
    "verify": 0.07661964799990528,
    "close": 0.28194433199951163
  },
  "phase_max": {
    "startup": {
      "VmHWM": 104,
      "VmRSS": 104,
      "RssAnon": 100,
      "RssFile": 4,
      "RssShmem": 0,
      "rchar": 0,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "reopen": {
      "VmHWM": 253420,
      "VmRSS": 253420,
      "RssAnon": 236600,
      "RssFile": 16820,
      "RssShmem": 0,
      "rchar": 38512414,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 251402,
      "Pss_Anon": 235204,
      "Pss_File": 16200,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 254684,
      "VmRSS": 254684,
      "RssAnon": 236836,
      "RssFile": 17848,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 124,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 254058,
      "Pss_Anon": 236836,
      "Pss_File": 17222,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 272064,
      "VmRSS": 272064,
      "RssAnon": 253704,
      "RssFile": 18360,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 229,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 267674,
      "Pss_Anon": 250004,
      "Pss_File": 17670,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 272044,
      "VmRSS": 268988,
      "RssAnon": 250628,
      "RssFile": 18424,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 277,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 254702,
      "Pss_Anon": 236904,
      "Pss_File": 17798,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 253420,
      "VmRSS": 253420,
      "RssAnon": 236600,
      "RssFile": 16820,
      "RssShmem": 0,
      "rchar": 38512414,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 254684,
      "VmRSS": 254684,
      "RssAnon": 236836,
      "RssFile": 17848,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 124,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 254058,
      "Pss_Anon": 236836,
      "Pss_File": 17222,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 272064,
      "VmRSS": 272064,
      "RssAnon": 253704,
      "RssFile": 18360,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 229,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "close": {
      "VmHWM": 272044,
      "VmRSS": 255328,
      "RssAnon": 236904,
      "RssFile": 18424,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 277,
      "read_bytes": 0,
      "write_bytes": 0
    }
  },
  "final_sample": {
    "VmHWM": 272044,
    "VmRSS": 255328,
    "RssAnon": 236904,
    "RssFile": 18424,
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

<details><summary>scalar-1705-131072/seed.json</summary>

```json
{
  "binary": "large-owner-c1705",
  "mode": "seed",
  "n": 131072,
  "utc": "2026-12-03T19:16:02.243683+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 270860,
  "rss_accounting": "native_wait4",
  "cpu_user": 4.868646,
  "cpu_sys": 0.680815,
  "wall_s": 7.215099162000115,
  "events": [
    [
      0.002559719000601035,
      "begin",
      "create"
    ],
    [
      0.007621840000865632,
      "end",
      "create"
    ],
    [
      0.007625586000358453,
      "begin",
      "seed"
    ],
    [
      6.779339709000851,
      "end",
      "seed"
    ],
    [
      6.7793455180008095,
      "begin",
      "steady"
    ],
    [
      6.87980672499998,
      "end",
      "steady"
    ],
    [
      6.879814797000108,
      "begin",
      "verify"
    ],
    [
      6.960950222000065,
      "end",
      "verify"
    ],
    [
      6.960980538000513,
      "begin",
      "close"
    ],
    [
      7.202259741000489,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "create": 0.005062121000264597,
    "seed": 6.771714123000493,
    "steady": 0.10046120699917083,
    "verify": 0.08113542499995674,
    "close": 0.2412792029999764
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
    "seed": {
      "VmHWM": 253492,
      "VmRSS": 253492,
      "RssAnon": 234920,
      "RssFile": 18572,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38436566,
      "read_bytes": 0,
      "write_bytes": 46809088,
      "Pss": 251325,
      "Pss_Anon": 233376,
      "Pss_File": 17950,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 254008,
      "VmRSS": 254008,
      "RssAnon": 235372,
      "RssFile": 18636,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511874,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 253385,
      "Pss_Anon": 235372,
      "Pss_File": 18013,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 270132,
      "VmRSS": 270132,
      "RssAnon": 251432,
      "RssFile": 18700,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511979,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 263797,
      "Pss_Anon": 245720,
      "Pss_File": 18077,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 270860,
      "VmRSS": 267920,
      "RssAnon": 249156,
      "RssFile": 18764,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38512027,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 267297,
      "Pss_Anon": 249156,
      "Pss_File": 18141,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 253492,
      "VmRSS": 253492,
      "RssAnon": 234920,
      "RssFile": 18572,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38436566,
      "read_bytes": 0,
      "write_bytes": 46809088
    },
    "steady": {
      "VmHWM": 254008,
      "VmRSS": 254008,
      "RssAnon": 235372,
      "RssFile": 18636,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511874,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 253385,
      "Pss_Anon": 235372,
      "Pss_File": 18013,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 270132,
      "VmRSS": 270132,
      "RssAnon": 251432,
      "RssFile": 18700,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511979,
      "read_bytes": 0,
      "write_bytes": 46903296
    },
    "close": {
      "VmHWM": 270860,
      "VmRSS": 267920,
      "RssAnon": 249156,
      "RssFile": 18764,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38512027,
      "read_bytes": 0,
      "write_bytes": 46903296
    }
  },
  "final_sample": {
    "VmHWM": 270860,
    "VmRSS": 267920,
    "RssAnon": 249156,
    "RssFile": 18764,
    "RssShmem": 0,
    "rchar": 10847,
    "wchar": 38512027,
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

<details><summary>scalar-1705-131072-repeat/reopen.json</summary>

```json
{
  "binary": "large-owner-c1705",
  "mode": "reopen",
  "n": 131072,
  "utc": "2026-12-03T19:16:43.525680+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 272588,
  "rss_accounting": "native_wait4",
  "cpu_user": 2.747491,
  "cpu_sys": 0.188534,
  "wall_s": 3.1136795720003647,
  "events": [
    [
      0.00257758499992633,
      "begin",
      "reopen"
    ],
    [
      2.666947908000111,
      "end",
      "reopen"
    ],
    [
      2.6669525450006404,
      "begin",
      "steady"
    ],
    [
      2.770083571000214,
      "end",
      "steady"
    ],
    [
      2.7700874669999394,
      "begin",
      "verify"
    ],
    [
      2.8406911030006086,
      "end",
      "verify"
    ],
    [
      2.8406965809999747,
      "begin",
      "close"
    ],
    [
      3.1029985340001076,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "reopen": 2.6643703230001847,
    "steady": 0.10313102599957347,
    "verify": 0.07060363600066921,
    "close": 0.2623019530001329
  },
  "phase_max": {
    "startup": {
      "VmHWM": 220,
      "VmRSS": 220,
      "RssAnon": 104,
      "RssFile": 116,
      "RssShmem": 0,
      "rchar": 1524,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "reopen": {
      "VmHWM": 253788,
      "VmRSS": 253788,
      "RssAnon": 236552,
      "RssFile": 17236,
      "RssShmem": 0,
      "rchar": 38512414,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 252288,
      "Pss_Anon": 235672,
      "Pss_File": 16616,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 255100,
      "VmRSS": 255100,
      "RssAnon": 236836,
      "RssFile": 18264,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 124,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 254481,
      "Pss_Anon": 236840,
      "Pss_File": 17641,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 272612,
      "VmRSS": 272612,
      "RssAnon": 253708,
      "RssFile": 18904,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 229,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 269349,
      "Pss_Anon": 251132,
      "Pss_File": 18217,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 272588,
      "VmRSS": 269536,
      "RssAnon": 250632,
      "RssFile": 18904,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 277,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 255177,
      "Pss_Anon": 236896,
      "Pss_File": 18281,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 253788,
      "VmRSS": 253788,
      "RssAnon": 236552,
      "RssFile": 17236,
      "RssShmem": 0,
      "rchar": 38512414,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 255100,
      "VmRSS": 255100,
      "RssAnon": 236836,
      "RssFile": 18264,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 124,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 254481,
      "Pss_Anon": 236840,
      "Pss_File": 17641,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 272612,
      "VmRSS": 272612,
      "RssAnon": 253708,
      "RssFile": 18904,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 229,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "close": {
      "VmHWM": 272588,
      "VmRSS": 255800,
      "RssAnon": 236896,
      "RssFile": 18904,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 277,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 255177,
      "Pss_Anon": 236896,
      "Pss_File": 18281,
      "Pss_Shmem": 0
    }
  },
  "final_sample": {
    "VmHWM": 272588,
    "VmRSS": 255800,
    "RssAnon": 236896,
    "RssFile": 18904,
    "RssShmem": 0,
    "rchar": 38512670,
    "wchar": 277,
    "read_bytes": 0,
    "write_bytes": 0,
    "Pss": 255177,
    "Pss_Anon": 236896,
    "Pss_File": 18281,
    "Pss_Shmem": 0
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

<details><summary>scalar-1705-131072-repeat/seed.json</summary>

```json
{
  "binary": "large-owner-c1705",
  "mode": "seed",
  "n": 131072,
  "utc": "2026-12-03T19:16:36.080451+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 271472,
  "rss_accounting": "native_wait4",
  "cpu_user": 5.125444,
  "cpu_sys": 0.790171,
  "wall_s": 7.444560808999995,
  "events": [
    [
      0.0023346899997704895,
      "begin",
      "create"
    ],
    [
      0.006806162999964727,
      "end",
      "create"
    ],
    [
      0.006809607999457512,
      "begin",
      "seed"
    ],
    [
      6.996963752999363,
      "end",
      "seed"
    ],
    [
      6.996971554999618,
      "begin",
      "steady"
    ],
    [
      7.097545033999268,
      "end",
      "steady"
    ],
    [
      7.09754994099967,
      "begin",
      "verify"
    ],
    [
      7.1775187709999955,
      "end",
      "verify"
    ],
    [
      7.177523677999488,
      "begin",
      "close"
    ],
    [
      7.431318658999771,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "create": 0.004471473000194237,
    "seed": 6.990154144999906,
    "steady": 0.10057347899964952,
    "verify": 0.0799688300003254,
    "close": 0.25379498100028286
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
      "VmHWM": 254332,
      "VmRSS": 254332,
      "RssAnon": 234956,
      "RssFile": 19376,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38436566,
      "read_bytes": 0,
      "write_bytes": 46809088,
      "Pss": 253442,
      "Pss_Anon": 234692,
      "Pss_File": 18750,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 254752,
      "VmRSS": 254752,
      "RssAnon": 235376,
      "RssFile": 19376,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511874,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 254126,
      "Pss_Anon": 235376,
      "Pss_File": 18750,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 271612,
      "VmRSS": 271612,
      "RssAnon": 252236,
      "RssFile": 19376,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511979,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 266582,
      "Pss_Anon": 247832,
      "Pss_File": 18750,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 271472,
      "VmRSS": 268536,
      "RssAnon": 249160,
      "RssFile": 19376,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38512027,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 267910,
      "Pss_Anon": 249160,
      "Pss_File": 18750,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 254332,
      "VmRSS": 254332,
      "RssAnon": 234956,
      "RssFile": 19376,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38436566,
      "read_bytes": 0,
      "write_bytes": 46809088
    },
    "steady": {
      "VmHWM": 254752,
      "VmRSS": 254752,
      "RssAnon": 235376,
      "RssFile": 19376,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511874,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 254126,
      "Pss_Anon": 235376,
      "Pss_File": 18750,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 271612,
      "VmRSS": 271612,
      "RssAnon": 252236,
      "RssFile": 19376,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511979,
      "read_bytes": 0,
      "write_bytes": 46903296
    },
    "close": {
      "VmHWM": 271472,
      "VmRSS": 268536,
      "RssAnon": 249160,
      "RssFile": 19376,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38512027,
      "read_bytes": 0,
      "write_bytes": 46903296
    }
  },
  "final_sample": {
    "VmHWM": 271472,
    "VmRSS": 268536,
    "RssAnon": 249160,
    "RssFile": 19376,
    "RssShmem": 0,
    "rchar": 10847,
    "wchar": 38512027,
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

<details><summary>scalar-1705-32768/reopen.json</summary>

```json
{
  "binary": "large-owner-c1705",
  "mode": "reopen",
  "n": 32768,
  "utc": "2026-12-03T19:16:01.706278+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 82044,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.403799,
  "cpu_sys": 0.028374,
  "wall_s": 0.5359722050006894,
  "events": [
    [
      0.0029096950001985533,
      "begin",
      "reopen"
    ],
    [
      0.37792994400024327,
      "end",
      "reopen"
    ],
    [
      0.3779356420000113,
      "begin",
      "steady"
    ],
    [
      0.47841338100079156,
      "end",
      "steady"
    ],
    [
      0.4784170560005805,
      "begin",
      "verify"
    ],
    [
      0.4848663230004604,
      "end",
      "verify"
    ],
    [
      0.48487038900020707,
      "begin",
      "close"
    ],
    [
      0.532155806999981,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "reopen": 0.3750202490000447,
    "steady": 0.10047773900078028,
    "verify": 0.00644926699987991,
    "close": 0.04728541799977393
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
    "reopen": {
      "VmHWM": 75992,
      "VmRSS": 75992,
      "RssAnon": 59140,
      "RssFile": 16852,
      "RssShmem": 0,
      "rchar": 9647134,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 75440,
      "Pss_Anon": 59208,
      "Pss_File": 16232,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 77588,
      "VmRSS": 77588,
      "RssAnon": 59800,
      "RssFile": 17788,
      "RssShmem": 0,
      "rchar": 9647390,
      "wchar": 121,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 76965,
      "Pss_Anon": 59800,
      "Pss_File": 17165,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 82044,
      "VmRSS": 78296,
      "RssAnon": 59868,
      "RssFile": 18428,
      "RssShmem": 0,
      "rchar": 9647390,
      "wchar": 270,
      "read_bytes": 0,
      "write_bytes": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 75992,
      "VmRSS": 75992,
      "RssAnon": 59140,
      "RssFile": 16852,
      "RssShmem": 0,
      "rchar": 9647134,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 75440,
      "Pss_Anon": 59208,
      "Pss_File": 16232,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 77588,
      "VmRSS": 77588,
      "RssAnon": 59800,
      "RssFile": 17788,
      "RssShmem": 0,
      "rchar": 9647390,
      "wchar": 121,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 76965,
      "Pss_Anon": 59800,
      "Pss_File": 17165,
      "Pss_Shmem": 0
    },
    "verify": {},
    "close": {
      "VmHWM": 82044,
      "VmRSS": 78296,
      "RssAnon": 59868,
      "RssFile": 18428,
      "RssShmem": 0,
      "rchar": 9647390,
      "wchar": 270,
      "read_bytes": 0,
      "write_bytes": 0
    }
  },
  "final_sample": {
    "VmHWM": 82044,
    "VmRSS": 78296,
    "RssAnon": 59868,
    "RssFile": 18428,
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

<details><summary>scalar-1705-32768/seed.json</summary>

```json
{
  "binary": "large-owner-c1705",
  "mode": "seed",
  "n": 32768,
  "utc": "2026-12-03T19:16:00.140697+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 82116,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.959414,
  "cpu_sys": 0.145243,
  "wall_s": 1.5648876300001575,
  "events": [
    [
      0.002941644000202359,
      "begin",
      "create"
    ],
    [
      0.00878318200011563,
      "end",
      "create"
    ],
    [
      0.008787247999862302,
      "begin",
      "seed"
    ],
    [
      1.40794244800054,
      "end",
      "seed"
    ],
    [
      1.4079658730006486,
      "begin",
      "steady"
    ],
    [
      1.5085343569999168,
      "end",
      "steady"
    ],
    [
      1.5085381830003826,
      "begin",
      "verify"
    ],
    [
      1.5184461710005053,
      "end",
      "verify"
    ],
    [
      1.5184506969999347,
      "begin",
      "close"
    ],
    [
      1.56179389800036,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "create": 0.005841537999913271,
    "seed": 1.3991552000006777,
    "steady": 0.10056848399926821,
    "verify": 0.009907988000122714,
    "close": 0.043343201000425324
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
      "VmHWM": 78176,
      "VmRSS": 78176,
      "RssAnon": 59420,
      "RssFile": 18756,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 9608852,
      "read_bytes": 0,
      "write_bytes": 11698176,
      "Pss": 76973,
      "Pss_Anon": 58840,
      "Pss_File": 18133,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 78468,
      "VmRSS": 78468,
      "RssAnon": 59648,
      "RssFile": 18820,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 9646550,
      "read_bytes": 0,
      "write_bytes": 11747328,
      "Pss": 77845,
      "Pss_Anon": 59648,
      "Pss_File": 18197,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 82116,
      "VmRSS": 81604,
      "RssAnon": 62656,
      "RssFile": 18948,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 9646699,
      "read_bytes": 0,
      "write_bytes": 11747328,
      "Pss": 80981,
      "Pss_Anon": 62656,
      "Pss_File": 18325,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 78176,
      "VmRSS": 78176,
      "RssAnon": 59420,
      "RssFile": 18756,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 9608852,
      "read_bytes": 0,
      "write_bytes": 11698176
    },
    "steady": {
      "VmHWM": 78468,
      "VmRSS": 78468,
      "RssAnon": 59648,
      "RssFile": 18820,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 9646550,
      "read_bytes": 0,
      "write_bytes": 11747328,
      "Pss": 77845,
      "Pss_Anon": 59648,
      "Pss_File": 18197,
      "Pss_Shmem": 0
    },
    "verify": {},
    "close": {
      "VmHWM": 82116,
      "VmRSS": 81604,
      "RssAnon": 62656,
      "RssFile": 18948,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 9646699,
      "read_bytes": 0,
      "write_bytes": 11747328,
      "Pss": 80981,
      "Pss_Anon": 62656,
      "Pss_File": 18325,
      "Pss_Shmem": 0
    }
  },
  "final_sample": {
    "VmHWM": 82116,
    "VmRSS": 81604,
    "RssAnon": 62656,
    "RssFile": 18948,
    "RssShmem": 0,
    "rchar": 10847,
    "wchar": 9646699,
    "read_bytes": 0,
    "write_bytes": 11747328,
    "Pss": 80981,
    "Pss_Anon": 62656,
    "Pss_File": 18325,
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

<details><summary>scalar-1705-4096/reopen.json</summary>

```json
{
  "binary": "large-owner-c1705",
  "mode": "reopen",
  "n": 4096,
  "utc": "2026-12-03T19:15:56.571230+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 27240,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.031921,
  "cpu_sys": 0.004113,
  "wall_s": 0.13809064700035378,
  "events": [
    [
      0.0026346989998273784,
      "begin",
      "reopen"
    ],
    [
      0.03253476900044916,
      "end",
      "reopen"
    ],
    [
      0.032539175000238174,
      "begin",
      "steady"
    ],
    [
      0.13281567900048685,
      "end",
      "steady"
    ],
    [
      0.1328192239998316,
      "begin",
      "verify"
    ],
    [
      0.1339479799999026,
      "end",
      "verify"
    ],
    [
      0.13395021399992402,
      "begin",
      "close"
    ],
    [
      0.13671804400019028,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "reopen": 0.02990007000062178,
    "steady": 0.10027650400024868,
    "verify": 0.0011287560000710073,
    "close": 0.002767830000266258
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
      "VmHWM": 23932,
      "VmRSS": 23932,
      "RssAnon": 6568,
      "RssFile": 17364,
      "RssShmem": 0,
      "rchar": 1228094,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 26560,
      "VmRSS": 26560,
      "RssAnon": 8216,
      "RssFile": 18344,
      "RssShmem": 0,
      "rchar": 1228350,
      "wchar": 118,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 25937,
      "Pss_Anon": 8216,
      "Pss_File": 17721,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 23932,
      "VmRSS": 23932,
      "RssAnon": 6568,
      "RssFile": 17364,
      "RssShmem": 0,
      "rchar": 1228094,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 26560,
      "VmRSS": 26560,
      "RssAnon": 8216,
      "RssFile": 18344,
      "RssShmem": 0,
      "rchar": 1228350,
      "wchar": 118,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 25937,
      "Pss_Anon": 8216,
      "Pss_File": 17721,
      "Pss_Shmem": 0
    },
    "verify": {},
    "close": {}
  },
  "final_sample": {
    "VmHWM": 26560,
    "VmRSS": 26560,
    "RssAnon": 8216,
    "RssFile": 18344,
    "RssShmem": 0,
    "rchar": 1228350,
    "wchar": 118,
    "read_bytes": 0,
    "write_bytes": 0,
    "Pss": 25937,
    "Pss_Anon": 8216,
    "Pss_File": 17721,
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

<details><summary>scalar-1705-4096/seed.json</summary>

```json
{
  "binary": "large-owner-c1705",
  "mode": "seed",
  "n": 4096,
  "utc": "2026-12-03T19:15:56.311017+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 27760,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.097232,
  "cpu_sys": 0.007943,
  "wall_s": 0.25958182599970314,
  "events": [
    [
      0.004940169999827049,
      "begin",
      "create"
    ],
    [
      0.017714629999318277,
      "end",
      "create"
    ],
    [
      0.01772059899940359,
      "begin",
      "seed"
    ],
    [
      0.15301307099980477,
      "end",
      "seed"
    ],
    [
      0.15308340599949588,
      "begin",
      "steady"
    ],
    [
      0.2538342580000972,
      "end",
      "steady"
    ],
    [
      0.25383954599965364,
      "begin",
      "verify"
    ],
    [
      0.25490639899999223,
      "end",
      "verify"
    ],
    [
      0.254910265000035,
      "begin",
      "close"
    ],
    [
      0.25780679899980896,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "create": 0.012774459999491228,
    "seed": 0.13529247200040118,
    "steady": 0.1007508520006013,
    "verify": 0.0010668530003385968,
    "close": 0.0028965339997739648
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
      "VmHWM": 27408,
      "VmRSS": 27408,
      "RssAnon": 8096,
      "RssFile": 19312,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 1189719,
      "read_bytes": 0,
      "write_bytes": 1441792,
      "Pss": 25229,
      "Pss_Anon": 6540,
      "Pss_File": 18689,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 27844,
      "VmRSS": 27844,
      "RssAnon": 8468,
      "RssFile": 19376,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 1227506,
      "read_bytes": 0,
      "write_bytes": 1490944,
      "Pss": 27221,
      "Pss_Anon": 8468,
      "Pss_File": 18753,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 27408,
      "VmRSS": 27408,
      "RssAnon": 8096,
      "RssFile": 19312,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 1189719,
      "read_bytes": 0,
      "write_bytes": 1441792
    },
    "steady": {
      "VmHWM": 27844,
      "VmRSS": 27844,
      "RssAnon": 8468,
      "RssFile": 19376,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 1227506,
      "read_bytes": 0,
      "write_bytes": 1490944,
      "Pss": 27221,
      "Pss_Anon": 8468,
      "Pss_File": 18753,
      "Pss_Shmem": 0
    },
    "verify": {},
    "close": {}
  },
  "final_sample": {
    "VmHWM": 27844,
    "VmRSS": 27844,
    "RssAnon": 8468,
    "RssFile": 19376,
    "RssShmem": 0,
    "rchar": 10847,
    "wchar": 1227506,
    "read_bytes": 0,
    "write_bytes": 1490944,
    "Pss": 27221,
    "Pss_Anon": 8468,
    "Pss_File": 18753,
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

<details><summary>scalar-1706-1000000/reopen.json</summary>

```json
{
  "binary": "large-owner-c1706",
  "mode": "reopen",
  "n": 1000000,
  "utc": "2026-12-03T19:18:49.752475+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 1968412,
  "rss_accounting": "native_wait4",
  "cpu_user": 33.522441,
  "cpu_sys": 2.729722,
  "wall_s": 45.32609852799942,
  "events": [
    [
      0.0034219720000692178,
      "begin",
      "reopen"
    ],
    [
      43.08639259699976,
      "end",
      "reopen"
    ],
    [
      43.08639885699995,
      "begin",
      "steady"
    ],
    [
      43.198196911000196,
      "end",
      "steady"
    ],
    [
      43.198201176999646,
      "begin",
      "verify"
    ],
    [
      43.66919010199945,
      "end",
      "verify"
    ],
    [
      43.669196271000146,
      "begin",
      "close"
    ],
    [
      45.255844358000104,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "reopen": 43.08297062499969,
    "steady": 0.11179805400024634,
    "verify": 0.4709889249998014,
    "close": 1.5866480869999577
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
    "reopen": {
      "VmHWM": 1836272,
      "VmRSS": 1836272,
      "RssAnon": 1819088,
      "RssFile": 17184,
      "RssShmem": 0,
      "rchar": 293658611,
      "wchar": 19,
      "read_bytes": 876544,
      "write_bytes": 0,
      "Pss": 1834777,
      "Pss_Anon": 1818216,
      "Pss_File": 16562,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 1837472,
      "VmRSS": 1837472,
      "RssAnon": 1819152,
      "RssFile": 18320,
      "RssShmem": 0,
      "rchar": 293658867,
      "wchar": 129,
      "read_bytes": 1126400,
      "write_bytes": 0,
      "Pss": 1836845,
      "Pss_Anon": 1819152,
      "Pss_File": 17693,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 1968412,
      "VmRSS": 1968412,
      "RssAnon": 1949664,
      "RssFile": 18748,
      "RssShmem": 0,
      "rchar": 293658867,
      "wchar": 239,
      "read_bytes": 1126400,
      "write_bytes": 0,
      "Pss": 1967785,
      "Pss_Anon": 1949664,
      "Pss_File": 18121,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 1968412,
      "VmRSS": 1945036,
      "RssAnon": 1926224,
      "RssFile": 18812,
      "RssShmem": 0,
      "rchar": 293658867,
      "wchar": 288,
      "read_bytes": 1126400,
      "write_bytes": 0,
      "Pss": 1944409,
      "Pss_Anon": 1926224,
      "Pss_File": 18185,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 1836272,
      "VmRSS": 1836272,
      "RssAnon": 1819088,
      "RssFile": 17184,
      "RssShmem": 0,
      "rchar": 293658611,
      "wchar": 19,
      "read_bytes": 876544,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 1837472,
      "VmRSS": 1837472,
      "RssAnon": 1819152,
      "RssFile": 18320,
      "RssShmem": 0,
      "rchar": 293658867,
      "wchar": 129,
      "read_bytes": 1126400,
      "write_bytes": 0,
      "Pss": 1836845,
      "Pss_Anon": 1819152,
      "Pss_File": 17693,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 1968412,
      "VmRSS": 1968412,
      "RssAnon": 1949664,
      "RssFile": 18748,
      "RssShmem": 0,
      "rchar": 293658867,
      "wchar": 239,
      "read_bytes": 1126400,
      "write_bytes": 0,
      "Pss": 1967785,
      "Pss_Anon": 1949664,
      "Pss_File": 18121,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 1968412,
      "VmRSS": 1945036,
      "RssAnon": 1926224,
      "RssFile": 18812,
      "RssShmem": 0,
      "rchar": 293658867,
      "wchar": 288,
      "read_bytes": 1126400,
      "write_bytes": 0
    }
  },
  "final_sample": {
    "VmHWM": 1968412,
    "VmRSS": 1945036,
    "RssAnon": 1926224,
    "RssFile": 18812,
    "RssShmem": 0,
    "rchar": 293658867,
    "wchar": 288,
    "read_bytes": 1126400,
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

<details><summary>scalar-1706-1000000/seed.json</summary>

```json
{
  "binary": "large-owner-c1706",
  "mode": "seed",
  "n": 1000000,
  "utc": "2026-12-03T19:17:18.642381+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 1945584,
  "rss_accounting": "native_wait4",
  "cpu_user": 61.142109,
  "cpu_sys": 7.152807,
  "wall_s": 91.10972868099998,
  "events": [
    [
      0.002844024999831163,
      "begin",
      "create"
    ],
    [
      0.012876836999566876,
      "end",
      "create"
    ],
    [
      0.013073162000182492,
      "begin",
      "seed"
    ],
    [
      87.845652342,
      "end",
      "seed"
    ],
    [
      87.84565969300002,
      "begin",
      "steady"
    ],
    [
      87.9564122769998,
      "end",
      "steady"
    ],
    [
      87.95641651299957,
      "begin",
      "verify"
    ],
    [
      88.69452181100041,
      "end",
      "verify"
    ],
    [
      88.69452669899965,
      "begin",
      "close"
    ]
  ],
  "phase_s": {
    "create": 0.010032811999735713,
    "seed": 87.83257917999981,
    "steady": 0.11075258399978338,
    "verify": 0.7381052980008462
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
    "between": {
      "VmHWM": 13056,
      "VmRSS": 13056,
      "RssAnon": 520,
      "RssFile": 12536,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 24676,
      "read_bytes": 0,
      "write_bytes": 28672
    },
    "seed": {
      "VmHWM": 1813236,
      "VmRSS": 1813236,
      "RssAnon": 1794496,
      "RssFile": 18800,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 293639010,
      "read_bytes": 0,
      "write_bytes": 357621760,
      "Pss": 1812617,
      "Pss_Anon": 1794504,
      "Pss_File": 18177,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 1813280,
      "VmRSS": 1813280,
      "RssAnon": 1794540,
      "RssFile": 18740,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 293658349,
      "read_bytes": 0,
      "write_bytes": 357646336,
      "Pss": 1812713,
      "Pss_Anon": 1794600,
      "Pss_File": 18113,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 1945624,
      "VmRSS": 1945624,
      "RssAnon": 1926820,
      "RssFile": 18804,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 293658459,
      "read_bytes": 0,
      "write_bytes": 357646336,
      "Pss": 1944997,
      "Pss_Anon": 1926820,
      "Pss_File": 18177,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 1945584,
      "VmRSS": 1922196,
      "RssAnon": 1903380,
      "RssFile": 18816,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 293658508,
      "read_bytes": 12288,
      "write_bytes": 357646336,
      "Pss": 1921579,
      "Pss_Anon": 1903380,
      "Pss_File": 18199,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 1813236,
      "VmRSS": 1813236,
      "RssAnon": 1794496,
      "RssFile": 18740,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 293639010,
      "read_bytes": 0,
      "write_bytes": 357621760,
      "Pss": 1812617,
      "Pss_Anon": 1794504,
      "Pss_File": 18113,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 1813280,
      "VmRSS": 1813280,
      "RssAnon": 1794540,
      "RssFile": 18740,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 293658349,
      "read_bytes": 0,
      "write_bytes": 357646336,
      "Pss": 1812713,
      "Pss_Anon": 1794600,
      "Pss_File": 18113,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 1945624,
      "VmRSS": 1945624,
      "RssAnon": 1926820,
      "RssFile": 18804,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 293658459,
      "read_bytes": 0,
      "write_bytes": 357646336,
      "Pss": 1944997,
      "Pss_Anon": 1926820,
      "Pss_File": 18177,
      "Pss_Shmem": 0
    }
  },
  "final_sample": {
    "VmHWM": 1945584,
    "VmRSS": 1922196,
    "RssAnon": 1903380,
    "RssFile": 18816,
    "RssShmem": 0,
    "rchar": 10847,
    "wchar": 293658508,
    "read_bytes": 12288,
    "write_bytes": 357646336,
    "Pss": 1921579,
    "Pss_Anon": 1903380,
    "Pss_File": 18199,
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

<details><summary>scalar-1706-131072/reopen.json</summary>

```json
{
  "binary": "large-owner-c1706",
  "mode": "reopen",
  "n": 131072,
  "utc": "2026-12-03T19:16:19.474983+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 272180,
  "rss_accounting": "native_wait4",
  "cpu_user": 2.435955,
  "cpu_sys": 0.263134,
  "wall_s": 2.9201571589992454,
  "events": [
    [
      0.0023896919992694166,
      "begin",
      "reopen"
    ],
    [
      2.615158849999716,
      "end",
      "reopen"
    ],
    [
      2.6151646289999917,
      "begin",
      "steady"
    ],
    [
      2.7162307379994672,
      "end",
      "steady"
    ],
    [
      2.716234933999658,
      "begin",
      "verify"
    ],
    [
      2.7496508849999373,
      "end",
      "verify"
    ],
    [
      2.749655752999388,
      "begin",
      "close"
    ],
    [
      2.9068471939999654,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "reopen": 2.6127691580004466,
    "steady": 0.10106610899947555,
    "verify": 0.033415951000279165,
    "close": 0.15719144100057747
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
    "reopen": {
      "VmHWM": 253384,
      "VmRSS": 253384,
      "RssAnon": 236556,
      "RssFile": 16828,
      "RssShmem": 0,
      "rchar": 38512414,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 252850,
      "Pss_Anon": 236644,
      "Pss_File": 16206,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 254784,
      "VmRSS": 254784,
      "RssAnon": 236992,
      "RssFile": 17792,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 124,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 254158,
      "Pss_Anon": 236992,
      "Pss_File": 17166,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 272204,
      "VmRSS": 272204,
      "RssAnon": 253836,
      "RssFile": 18368,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 229,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "close": {
      "VmHWM": 272180,
      "VmRSS": 269192,
      "RssAnon": 250760,
      "RssFile": 18432,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 277,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 268566,
      "Pss_Anon": 250760,
      "Pss_File": 17806,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 253384,
      "VmRSS": 253384,
      "RssAnon": 236556,
      "RssFile": 16828,
      "RssShmem": 0,
      "rchar": 38512414,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 252850,
      "Pss_Anon": 236644,
      "Pss_File": 16206,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 254784,
      "VmRSS": 254784,
      "RssAnon": 236992,
      "RssFile": 17792,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 124,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 254158,
      "Pss_Anon": 236992,
      "Pss_File": 17166,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 272204,
      "VmRSS": 272204,
      "RssAnon": 253836,
      "RssFile": 18368,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 229,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "close": {
      "VmHWM": 272180,
      "VmRSS": 269192,
      "RssAnon": 250760,
      "RssFile": 18432,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 277,
      "read_bytes": 0,
      "write_bytes": 0
    }
  },
  "final_sample": {
    "VmHWM": 272180,
    "VmRSS": 269192,
    "RssAnon": 250760,
    "RssFile": 18432,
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

<details><summary>scalar-1706-131072/seed.json</summary>

```json
{
  "binary": "large-owner-c1706",
  "mode": "seed",
  "n": 131072,
  "utc": "2026-12-03T19:16:12.549987+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 270960,
  "rss_accounting": "native_wait4",
  "cpu_user": 4.830431,
  "cpu_sys": 0.516497,
  "wall_s": 6.924435156000072,
  "events": [
    [
      0.002269712000270374,
      "begin",
      "create"
    ],
    [
      0.00559084399992571,
      "end",
      "create"
    ],
    [
      0.005594179000581789,
      "begin",
      "seed"
    ],
    [
      6.475254590000077,
      "end",
      "seed"
    ],
    [
      6.475261560000035,
      "begin",
      "steady"
    ],
    [
      6.5756515690000015,
      "end",
      "steady"
    ],
    [
      6.575658288999875,
      "begin",
      "verify"
    ],
    [
      6.667004132000329,
      "end",
      "verify"
    ],
    [
      6.667008950000309,
      "begin",
      "close"
    ],
    [
      6.913149500000145,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "create": 0.0033211319996553357,
    "seed": 6.469660410999495,
    "steady": 0.10039000899996608,
    "verify": 0.0913458430004539,
    "close": 0.24614054999983637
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
      "VmHWM": 253744,
      "VmRSS": 253744,
      "RssAnon": 234944,
      "RssFile": 18800,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38436566,
      "read_bytes": 0,
      "write_bytes": 46809088,
      "Pss": 251854,
      "Pss_Anon": 233680,
      "Pss_File": 18174,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 254196,
      "VmRSS": 254196,
      "RssAnon": 235396,
      "RssFile": 18800,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511874,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 253570,
      "Pss_Anon": 235396,
      "Pss_File": 18174,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 271116,
      "VmRSS": 271116,
      "RssAnon": 252252,
      "RssFile": 18864,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511979,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 261606,
      "Pss_Anon": 243368,
      "Pss_File": 18238,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 270960,
      "VmRSS": 268040,
      "RssAnon": 249176,
      "RssFile": 18864,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38512027,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 267414,
      "Pss_Anon": 249176,
      "Pss_File": 18238,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 253744,
      "VmRSS": 253744,
      "RssAnon": 234944,
      "RssFile": 18800,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38436566,
      "read_bytes": 0,
      "write_bytes": 46809088
    },
    "steady": {
      "VmHWM": 254196,
      "VmRSS": 254196,
      "RssAnon": 235396,
      "RssFile": 18800,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511874,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 253570,
      "Pss_Anon": 235396,
      "Pss_File": 18174,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 271116,
      "VmRSS": 271116,
      "RssAnon": 252252,
      "RssFile": 18864,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511979,
      "read_bytes": 0,
      "write_bytes": 46903296
    },
    "close": {
      "VmHWM": 270960,
      "VmRSS": 268040,
      "RssAnon": 249176,
      "RssFile": 18864,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38512027,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 267414,
      "Pss_Anon": 249176,
      "Pss_File": 18238,
      "Pss_Shmem": 0
    }
  },
  "final_sample": {
    "VmHWM": 270960,
    "VmRSS": 268040,
    "RssAnon": 249176,
    "RssFile": 18864,
    "RssShmem": 0,
    "rchar": 10847,
    "wchar": 38512027,
    "read_bytes": 0,
    "write_bytes": 46903296,
    "Pss": 267414,
    "Pss_Anon": 249176,
    "Pss_File": 18238,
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

<details><summary>scalar-1706-131072-repeat/reopen.json</summary>

```json
{
  "binary": "large-owner-c1706",
  "mode": "reopen",
  "n": 131072,
  "utc": "2026-12-03T19:16:33.472553+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 272168,
  "rss_accounting": "native_wait4",
  "cpu_user": 2.282238,
  "cpu_sys": 0.136312,
  "wall_s": 2.6000232240003243,
  "events": [
    [
      0.0027567770002860925,
      "begin",
      "reopen"
    ],
    [
      2.2783358560000124,
      "end",
      "reopen"
    ],
    [
      2.2783405939999284,
      "begin",
      "steady"
    ],
    [
      2.3786188260000927,
      "end",
      "steady"
    ],
    [
      2.378622711999924,
      "begin",
      "verify"
    ],
    [
      2.4397251649997997,
      "end",
      "verify"
    ],
    [
      2.4397306130003926,
      "begin",
      "close"
    ]
  ],
  "phase_s": {
    "reopen": 2.2755790789997263,
    "steady": 0.10027823200016428,
    "verify": 0.06110245299987582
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
    "reopen": {
      "VmHWM": 253372,
      "VmRSS": 253372,
      "RssAnon": 236552,
      "RssFile": 16820,
      "RssShmem": 0,
      "rchar": 38512414,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 252838,
      "Pss_Anon": 236640,
      "Pss_File": 16198,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 254768,
      "VmRSS": 254768,
      "RssAnon": 236984,
      "RssFile": 17784,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 124,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 254142,
      "Pss_Anon": 236984,
      "Pss_File": 17158,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 272092,
      "VmRSS": 272092,
      "RssAnon": 253796,
      "RssFile": 18296,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 229,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 268926,
      "Pss_Anon": 251256,
      "Pss_File": 17670,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 272168,
      "VmRSS": 269180,
      "RssAnon": 250756,
      "RssFile": 18424,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 277,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 268564,
      "Pss_Anon": 250756,
      "Pss_File": 17808,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 253372,
      "VmRSS": 253372,
      "RssAnon": 236552,
      "RssFile": 16820,
      "RssShmem": 0,
      "rchar": 38512414,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 252838,
      "Pss_Anon": 236640,
      "Pss_File": 16198,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 254768,
      "VmRSS": 254768,
      "RssAnon": 236984,
      "RssFile": 17784,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 124,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 254142,
      "Pss_Anon": 236984,
      "Pss_File": 17158,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 272092,
      "VmRSS": 272092,
      "RssAnon": 253796,
      "RssFile": 18296,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 229,
      "read_bytes": 0,
      "write_bytes": 0
    }
  },
  "final_sample": {
    "VmHWM": 272168,
    "VmRSS": 269180,
    "RssAnon": 250756,
    "RssFile": 18424,
    "RssShmem": 0,
    "rchar": 38512670,
    "wchar": 277,
    "read_bytes": 0,
    "write_bytes": 0,
    "Pss": 268564,
    "Pss_Anon": 250756,
    "Pss_File": 17808,
    "Pss_Shmem": 0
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

<details><summary>scalar-1706-131072-repeat/seed.json</summary>

```json
{
  "binary": "large-owner-c1706",
  "mode": "seed",
  "n": 131072,
  "utc": "2026-12-03T19:16:25.667130+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 271044,
  "rss_accounting": "native_wait4",
  "cpu_user": 5.450988,
  "cpu_sys": 0.646813,
  "wall_s": 7.804843034999976,
  "events": [
    [
      0.0024388480005654856,
      "begin",
      "create"
    ],
    [
      0.006353306000164594,
      "end",
      "create"
    ],
    [
      0.006357301999742049,
      "begin",
      "seed"
    ],
    [
      7.434722607000367,
      "end",
      "seed"
    ],
    [
      7.434730148000199,
      "begin",
      "steady"
    ],
    [
      7.535108048000438,
      "end",
      "steady"
    ],
    [
      7.535112704999847,
      "begin",
      "verify"
    ],
    [
      7.5769098040000245,
      "end",
      "verify"
    ],
    [
      7.576915573000406,
      "begin",
      "close"
    ],
    [
      7.792839356000513,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "create": 0.003914457999599108,
    "seed": 7.428365305000625,
    "steady": 0.1003779000002396,
    "verify": 0.041797099000177695,
    "close": 0.2159237830001075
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
      "VmHWM": 253772,
      "VmRSS": 253772,
      "RssAnon": 234952,
      "RssFile": 18820,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38436566,
      "read_bytes": 0,
      "write_bytes": 46809088,
      "Pss": 252030,
      "Pss_Anon": 233836,
      "Pss_File": 18194,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 254284,
      "VmRSS": 254284,
      "RssAnon": 235400,
      "RssFile": 18884,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511874,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 253658,
      "Pss_Anon": 235400,
      "Pss_File": 18258,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 268452,
      "VmRSS": 268452,
      "RssAnon": 249568,
      "RssFile": 18884,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511979,
      "read_bytes": 0,
      "write_bytes": 46903296
    },
    "close": {
      "VmHWM": 271044,
      "VmRSS": 268132,
      "RssAnon": 249184,
      "RssFile": 18948,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38512027,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 267506,
      "Pss_Anon": 249184,
      "Pss_File": 18322,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 253772,
      "VmRSS": 253772,
      "RssAnon": 234952,
      "RssFile": 18820,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38436566,
      "read_bytes": 0,
      "write_bytes": 46809088
    },
    "steady": {
      "VmHWM": 254284,
      "VmRSS": 254284,
      "RssAnon": 235400,
      "RssFile": 18884,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511874,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 253658,
      "Pss_Anon": 235400,
      "Pss_File": 18258,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 268452,
      "VmRSS": 268452,
      "RssAnon": 249568,
      "RssFile": 18884,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511979,
      "read_bytes": 0,
      "write_bytes": 46903296
    },
    "close": {
      "VmHWM": 271044,
      "VmRSS": 268132,
      "RssAnon": 249184,
      "RssFile": 18948,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38512027,
      "read_bytes": 0,
      "write_bytes": 46903296
    }
  },
  "final_sample": {
    "VmHWM": 271044,
    "VmRSS": 268132,
    "RssAnon": 249184,
    "RssFile": 18948,
    "RssShmem": 0,
    "rchar": 10847,
    "wchar": 38512027,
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

<details><summary>scalar-1706-32768/reopen.json</summary>

```json
{
  "binary": "large-owner-c1706",
  "mode": "reopen",
  "n": 32768,
  "utc": "2026-12-03T19:15:59.553859+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 82244,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.458269,
  "cpu_sys": 0.02311,
  "wall_s": 0.5850230380001449,
  "events": [
    [
      0.002252437000606733,
      "begin",
      "reopen"
    ],
    [
      0.42602916000032565,
      "end",
      "reopen"
    ],
    [
      0.4260365010004534,
      "begin",
      "steady"
    ],
    [
      0.5263144640002793,
      "end",
      "steady"
    ],
    [
      0.526320652999857,
      "begin",
      "verify"
    ],
    [
      0.5372968370002127,
      "end",
      "verify"
    ],
    [
      0.5373005930005093,
      "begin",
      "close"
    ],
    [
      0.5813877520004098,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "reopen": 0.4237767229997189,
    "steady": 0.10027796299982583,
    "verify": 0.010976184000355715,
    "close": 0.044087158999900566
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
    "reopen": {
      "VmHWM": 75860,
      "VmRSS": 75860,
      "RssAnon": 58964,
      "RssFile": 16896,
      "RssShmem": 0,
      "rchar": 9647134,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 71544,
      "Pss_Anon": 55268,
      "Pss_File": 16276,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 77672,
      "VmRSS": 77672,
      "RssAnon": 59748,
      "RssFile": 17924,
      "RssShmem": 0,
      "rchar": 9647390,
      "wchar": 121,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 77049,
      "Pss_Anon": 59748,
      "Pss_File": 17301,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 82244,
      "VmRSS": 82244,
      "RssAnon": 63744,
      "RssFile": 18500,
      "RssShmem": 0,
      "rchar": 9647390,
      "wchar": 223,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "close": {
      "VmHWM": 82244,
      "VmRSS": 81600,
      "RssAnon": 62972,
      "RssFile": 18628,
      "RssShmem": 0,
      "rchar": 9647390,
      "wchar": 270,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 80977,
      "Pss_Anon": 62972,
      "Pss_File": 18005,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 75860,
      "VmRSS": 75860,
      "RssAnon": 58964,
      "RssFile": 16896,
      "RssShmem": 0,
      "rchar": 9647134,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 77672,
      "VmRSS": 77672,
      "RssAnon": 59748,
      "RssFile": 17924,
      "RssShmem": 0,
      "rchar": 9647390,
      "wchar": 121,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 77049,
      "Pss_Anon": 59748,
      "Pss_File": 17301,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 82244,
      "VmRSS": 82244,
      "RssAnon": 63744,
      "RssFile": 18500,
      "RssShmem": 0,
      "rchar": 9647390,
      "wchar": 223,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "close": {
      "VmHWM": 82244,
      "VmRSS": 81600,
      "RssAnon": 62972,
      "RssFile": 18628,
      "RssShmem": 0,
      "rchar": 9647390,
      "wchar": 270,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 80977,
      "Pss_Anon": 62972,
      "Pss_File": 18005,
      "Pss_Shmem": 0
    }
  },
  "final_sample": {
    "VmHWM": 82244,
    "VmRSS": 81600,
    "RssAnon": 62972,
    "RssFile": 18628,
    "RssShmem": 0,
    "rchar": 9647390,
    "wchar": 270,
    "read_bytes": 0,
    "write_bytes": 0,
    "Pss": 80977,
    "Pss_Anon": 62972,
    "Pss_File": 18005,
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

<details><summary>scalar-1706-32768/seed.json</summary>

```json
{
  "binary": "large-owner-c1706",
  "mode": "seed",
  "n": 32768,
  "utc": "2026-12-03T19:15:57.979367+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 82508,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.963906,
  "cpu_sys": 0.163464,
  "wall_s": 1.5739301469993734,
  "events": [
    [
      0.002383426999585936,
      "begin",
      "create"
    ],
    [
      0.0064341249999415595,
      "end",
      "create"
    ],
    [
      0.006437369999730436,
      "begin",
      "seed"
    ],
    [
      1.419458504999966,
      "end",
      "seed"
    ],
    [
      1.4194639729994378,
      "begin",
      "steady"
    ],
    [
      1.5197849899996072,
      "end",
      "steady"
    ],
    [
      1.5197897379994174,
      "begin",
      "verify"
    ],
    [
      1.528956234999896,
      "end",
      "verify"
    ],
    [
      1.5289612219994524,
      "begin",
      "close"
    ],
    [
      1.570612679000078,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "create": 0.004050698000355624,
    "seed": 1.4130211350002355,
    "steady": 0.10032101700016938,
    "verify": 0.009166497000478557,
    "close": 0.04165145700062567
  },
  "phase_max": {
    "startup": {
      "VmHWM": 204,
      "VmRSS": 204,
      "RssAnon": 104,
      "RssFile": 100,
      "RssShmem": 0,
      "rchar": 1524,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "seed": {
      "VmHWM": 78492,
      "VmRSS": 78492,
      "RssAnon": 59472,
      "RssFile": 19020,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 9608852,
      "read_bytes": 0,
      "write_bytes": 11698176,
      "Pss": 77129,
      "Pss_Anon": 58732,
      "Pss_File": 18397,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 78816,
      "VmRSS": 78816,
      "RssAnon": 59668,
      "RssFile": 19148,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 9646550,
      "read_bytes": 0,
      "write_bytes": 11747328,
      "Pss": 78193,
      "Pss_Anon": 59668,
      "Pss_File": 18525,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 78816,
      "VmRSS": 78816,
      "RssAnon": 59668,
      "RssFile": 19148,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 9646652,
      "read_bytes": 0,
      "write_bytes": 11747328
    },
    "close": {
      "VmHWM": 82508,
      "VmRSS": 81820,
      "RssAnon": 62672,
      "RssFile": 19148,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 9646699,
      "read_bytes": 0,
      "write_bytes": 11747328,
      "Pss": 81197,
      "Pss_Anon": 62672,
      "Pss_File": 18525,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 78492,
      "VmRSS": 78492,
      "RssAnon": 59472,
      "RssFile": 19020,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 9608852,
      "read_bytes": 0,
      "write_bytes": 11698176
    },
    "steady": {
      "VmHWM": 78816,
      "VmRSS": 78816,
      "RssAnon": 59668,
      "RssFile": 19148,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 9646550,
      "read_bytes": 0,
      "write_bytes": 11747328,
      "Pss": 78193,
      "Pss_Anon": 59668,
      "Pss_File": 18525,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 78816,
      "VmRSS": 78816,
      "RssAnon": 59668,
      "RssFile": 19148,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 9646652,
      "read_bytes": 0,
      "write_bytes": 11747328
    },
    "close": {
      "VmHWM": 82508,
      "VmRSS": 81820,
      "RssAnon": 62672,
      "RssFile": 19148,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 9646699,
      "read_bytes": 0,
      "write_bytes": 11747328,
      "Pss": 81197,
      "Pss_Anon": 62672,
      "Pss_File": 18525,
      "Pss_Shmem": 0
    }
  },
  "final_sample": {
    "VmHWM": 82508,
    "VmRSS": 81820,
    "RssAnon": 62672,
    "RssFile": 19148,
    "RssShmem": 0,
    "rchar": 10847,
    "wchar": 9646699,
    "read_bytes": 0,
    "write_bytes": 11747328,
    "Pss": 81197,
    "Pss_Anon": 62672,
    "Pss_File": 18525,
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

<details><summary>scalar-1706-4096/reopen.json</summary>

```json
{
  "binary": "large-owner-c1706",
  "mode": "reopen",
  "n": 4096,
  "utc": "2026-12-03T19:15:56.941462+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 27112,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.036405,
  "cpu_sys": 0.0,
  "wall_s": 0.13854202099992108,
  "events": [
    [
      0.0025641339998401236,
      "begin",
      "reopen"
    ],
    [
      0.031166943999778596,
      "end",
      "reopen"
    ],
    [
      0.031172471999525442,
      "begin",
      "steady"
    ],
    [
      0.13150832999963313,
      "end",
      "steady"
    ],
    [
      0.131514179000078,
      "begin",
      "verify"
    ],
    [
      0.13249830800032214,
      "end",
      "verify"
    ],
    [
      0.13250129300013214,
      "begin",
      "close"
    ],
    [
      0.1367798479996054,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "reopen": 0.028602809999938472,
    "steady": 0.10033585800010769,
    "verify": 0.0009841290002441383,
    "close": 0.004278554999473272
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
      "VmHWM": 23968,
      "VmRSS": 23968,
      "RssAnon": 6828,
      "RssFile": 17140,
      "RssShmem": 0,
      "rchar": 1228094,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 26392,
      "VmRSS": 26392,
      "RssAnon": 8176,
      "RssFile": 18216,
      "RssShmem": 0,
      "rchar": 1228350,
      "wchar": 118,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 25769,
      "Pss_Anon": 8176,
      "Pss_File": 17593,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 23968,
      "VmRSS": 23968,
      "RssAnon": 6828,
      "RssFile": 17140,
      "RssShmem": 0,
      "rchar": 1228094,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 26392,
      "VmRSS": 26392,
      "RssAnon": 8176,
      "RssFile": 18216,
      "RssShmem": 0,
      "rchar": 1228350,
      "wchar": 118,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 25769,
      "Pss_Anon": 8176,
      "Pss_File": 17593,
      "Pss_Shmem": 0
    },
    "verify": {},
    "close": {}
  },
  "final_sample": {
    "VmHWM": 26392,
    "VmRSS": 26392,
    "RssAnon": 8176,
    "RssFile": 18216,
    "RssShmem": 0,
    "rchar": 1228350,
    "wchar": 118,
    "read_bytes": 0,
    "write_bytes": 0,
    "Pss": 25769,
    "Pss_Anon": 8176,
    "Pss_File": 17593,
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

<details><summary>scalar-1706-4096/seed.json</summary>

```json
{
  "binary": "large-owner-c1706",
  "mode": "seed",
  "n": 4096,
  "utc": "2026-12-03T19:15:56.709972+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 27500,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.070281,
  "cpu_sys": 0.015696,
  "wall_s": 0.23119516699989617,
  "events": [
    [
      0.002840353999999934,
      "begin",
      "create"
    ],
    [
      0.007572575999802211,
      "end",
      "create"
    ],
    [
      0.007575630999781424,
      "begin",
      "seed"
    ],
    [
      0.12558971399994334,
      "end",
      "seed"
    ],
    [
      0.12559543299994402,
      "begin",
      "steady"
    ],
    [
      0.22585373899983097,
      "end",
      "steady"
    ],
    [
      0.22585802499997953,
      "begin",
      "verify"
    ],
    [
      0.2273898579996967,
      "end",
      "verify"
    ],
    [
      0.22739378400001442,
      "begin",
      "close"
    ],
    [
      0.2299045469999328,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "create": 0.004732221999802277,
    "seed": 0.11801408300016192,
    "steady": 0.10025830599988694,
    "verify": 0.0015318329997171531,
    "close": 0.00251076299991837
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
      "VmHWM": 27172,
      "VmRSS": 27172,
      "RssAnon": 8248,
      "RssFile": 18924,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 1189812,
      "read_bytes": 0,
      "write_bytes": 1445888,
      "Pss": 25917,
      "Pss_Anon": 7616,
      "Pss_File": 18301,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 27404,
      "VmRSS": 27404,
      "RssAnon": 8480,
      "RssFile": 18924,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 1227506,
      "read_bytes": 0,
      "write_bytes": 1490944,
      "Pss": 26781,
      "Pss_Anon": 8480,
      "Pss_File": 18301,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 27172,
      "VmRSS": 27172,
      "RssAnon": 8248,
      "RssFile": 18924,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 1189812,
      "read_bytes": 0,
      "write_bytes": 1445888
    },
    "steady": {
      "VmHWM": 27404,
      "VmRSS": 27404,
      "RssAnon": 8480,
      "RssFile": 18924,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 1227506,
      "read_bytes": 0,
      "write_bytes": 1490944,
      "Pss": 26781,
      "Pss_Anon": 8480,
      "Pss_File": 18301,
      "Pss_Shmem": 0
    },
    "verify": {},
    "close": {}
  },
  "final_sample": {
    "VmHWM": 27404,
    "VmRSS": 27404,
    "RssAnon": 8480,
    "RssFile": 18924,
    "RssShmem": 0,
    "rchar": 10847,
    "wchar": 1227506,
    "read_bytes": 0,
    "write_bytes": 1490944,
    "Pss": 26781,
    "Pss_Anon": 8480,
    "Pss_File": 18301,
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
  "utc": "2026-12-03T19:17:18.359100+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 4736,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.04676,
  "cpu_sys": 0.095191,
  "wall_s": 0.24785350899946934,
  "events": [
    [
      0.005605586999990919,
      "begin",
      "reopen"
    ],
    [
      0.1372128419998262,
      "end",
      "reopen"
    ],
    [
      0.1372460120001051,
      "begin",
      "steady"
    ],
    [
      0.23780985200028226,
      "end",
      "steady"
    ],
    [
      0.2378152700002829,
      "begin",
      "verify"
    ],
    [
      0.24706271600007312,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "reopen": 0.13160725499983528,
    "steady": 0.10056384000017715,
    "verify": 0.009247445999790216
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
      "VmHWM": 2440,
      "VmRSS": 2440,
      "RssAnon": 268,
      "RssFile": 2172,
      "RssShmem": 0,
      "rchar": 457111704,
      "wchar": 243,
      "read_bytes": 0,
      "write_bytes": 913408,
      "Pss": 1575,
      "Pss_Anon": 268,
      "Pss_File": 1307,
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
      "Pss": 2192,
      "Pss_Anon": 356,
      "Pss_File": 1836,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 2440,
      "VmRSS": 2440,
      "RssAnon": 268,
      "RssFile": 2172,
      "RssShmem": 0,
      "rchar": 457111704,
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
      "Pss": 2184,
      "Pss_Anon": 356,
      "Pss_File": 1828,
      "Pss_Shmem": 0
    },
    "verify": {}
  },
  "final_sample": {
    "VmHWM": 2872,
    "VmRSS": 2872,
    "RssAnon": 356,
    "RssFile": 2516,
    "RssShmem": 0,
    "rchar": 476833904,
    "wchar": 287,
    "read_bytes": 0,
    "write_bytes": 946176,
    "Pss": 2184,
    "Pss_Anon": 356,
    "Pss_File": 1828,
    "Pss_Shmem": 0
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
  "utc": "2026-12-03T19:17:04.193530+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 5248,
  "rss_accounting": "native_wait4",
  "cpu_user": 6.433475,
  "cpu_sys": 1.292093,
  "wall_s": 14.165266097999847,
  "events": [
    [
      0.0026598590002322453,
      "begin",
      "create"
    ],
    [
      0.00903705499968055,
      "end",
      "create"
    ],
    [
      0.009040420000019367,
      "begin",
      "seed"
    ],
    [
      14.0558404530002,
      "end",
      "seed"
    ],
    [
      14.055847913999969,
      "begin",
      "steady"
    ],
    [
      14.159227260999614,
      "end",
      "steady"
    ],
    [
      14.159232418000101,
      "begin",
      "verify"
    ],
    [
      14.163982738999948,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "create": 0.006377195999448304,
    "seed": 14.046800033000181,
    "steady": 0.10337934699964535,
    "verify": 0.0047503209998467355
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
      "wchar": 644829677,
      "read_bytes": 0,
      "write_bytes": 509558784,
      "Pss": 4620,
      "Pss_Anon": 2708,
      "Pss_File": 1912,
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
      "Pss": 4620,
      "Pss_Anon": 2708,
      "Pss_File": 1912,
      "Pss_Shmem": 0
    },
    "between": {
      "VmHWM": 5304,
      "VmRSS": 5304,
      "RssAnon": 2708,
      "RssFile": 2596,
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
      "wchar": 644829677,
      "read_bytes": 0,
      "write_bytes": 509558784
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
      "Pss": 4620,
      "Pss_Anon": 2708,
      "Pss_File": 1912,
      "Pss_Shmem": 0
    },
    "verify": {}
  },
  "final_sample": {
    "VmHWM": 5304,
    "VmRSS": 5304,
    "RssAnon": 2708,
    "RssFile": 2596,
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
  "utc": "2026-12-03T19:16:23.868464+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 3200,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.020381,
  "cpu_sys": 0.037027,
  "wall_s": 0.1621584479999001,
  "events": [
    [
      0.002491993999683473,
      "begin",
      "reopen"
    ],
    [
      0.024374884000280872,
      "end",
      "reopen"
    ],
    [
      0.024379139999837207,
      "begin",
      "steady"
    ],
    [
      0.1387141450004492,
      "end",
      "steady"
    ],
    [
      0.13871807099985745,
      "begin",
      "verify"
    ],
    [
      0.1595448469997791,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "reopen": 0.0218828900005974,
    "steady": 0.114335005000612,
    "verify": 0.020826775999921665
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
      "VmHWM": 1676,
      "VmRSS": 1676,
      "RssAnon": 272,
      "RssFile": 1404,
      "RssShmem": 0,
      "rchar": 57933144,
      "wchar": 51,
      "read_bytes": 0,
      "write_bytes": 126976
    },
    "steady": {
      "VmHWM": 2356,
      "VmRSS": 2356,
      "RssAnon": 640,
      "RssFile": 1716,
      "RssShmem": 0,
      "rchar": 61774560,
      "wchar": 192,
      "read_bytes": 0,
      "write_bytes": 126976,
      "Pss": 1773,
      "Pss_Anon": 740,
      "Pss_File": 1033,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 3200,
      "VmRSS": 3196,
      "RssAnon": 1608,
      "RssFile": 1716,
      "RssShmem": 0,
      "rchar": 62642912,
      "wchar": 291,
      "read_bytes": 0,
      "write_bytes": 126976
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 1676,
      "VmRSS": 1676,
      "RssAnon": 272,
      "RssFile": 1404,
      "RssShmem": 0,
      "rchar": 57933144,
      "wchar": 51,
      "read_bytes": 0,
      "write_bytes": 126976
    },
    "steady": {
      "VmHWM": 2356,
      "VmRSS": 2356,
      "RssAnon": 640,
      "RssFile": 1716,
      "RssShmem": 0,
      "rchar": 61774560,
      "wchar": 192,
      "read_bytes": 0,
      "write_bytes": 126976,
      "Pss": 1773,
      "Pss_Anon": 740,
      "Pss_File": 1033,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 3200,
      "VmRSS": 3196,
      "RssAnon": 1608,
      "RssFile": 1588,
      "RssShmem": 0,
      "rchar": 62642912,
      "wchar": 291,
      "read_bytes": 0,
      "write_bytes": 126976
    }
  },
  "final_sample": {
    "VmHWM": 3200,
    "VmRSS": 3196,
    "RssAnon": 1608,
    "RssFile": 1588,
    "RssShmem": 0,
    "rchar": 62642912,
    "wchar": 291,
    "read_bytes": 0,
    "write_bytes": 126976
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
  "utc": "2026-12-03T19:16:22.403785+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 4480,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.76821,
  "cpu_sys": 0.055428,
  "wall_s": 1.4642634010006077,
  "events": [
    [
      0.002999971999997797,
      "begin",
      "create"
    ],
    [
      0.010727180000685621,
      "end",
      "create"
    ],
    [
      0.010730845000580302,
      "begin",
      "seed"
    ],
    [
      1.3623097039999266,
      "end",
      "seed"
    ],
    [
      1.3623149320001176,
      "begin",
      "steady"
    ],
    [
      1.4625398940006562,
      "end",
      "steady"
    ],
    [
      1.4625476850005725,
      "begin",
      "verify"
    ],
    [
      1.4634059110003363,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "create": 0.007727208000687824,
    "seed": 1.3515788589993463,
    "steady": 0.10022496200053865,
    "verify": 0.0008582259997638175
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
    "seed": {
      "VmHWM": 4484,
      "VmRSS": 4484,
      "RssAnon": 2688,
      "RssFile": 1796,
      "RssShmem": 0,
      "rchar": 9968,
      "wchar": 61808317,
      "read_bytes": 4096,
      "write_bytes": 65175552,
      "Pss": 3797,
      "Pss_Anon": 2688,
      "Pss_File": 1109,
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
      "read_bytes": 4096,
      "write_bytes": 65695744,
      "Pss": 3797,
      "Pss_Anon": 2688,
      "Pss_File": 1109,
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
      "wchar": 61808317,
      "read_bytes": 4096,
      "write_bytes": 65175552,
      "Pss": 3797,
      "Pss_Anon": 2688,
      "Pss_File": 1109,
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
      "read_bytes": 4096,
      "write_bytes": 65695744,
      "Pss": 3797,
      "Pss_Anon": 2688,
      "Pss_File": 1109,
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
    "read_bytes": 4096,
    "write_bytes": 65695744,
    "Pss": 3797,
    "Pss_Anon": 2688,
    "Pss_File": 1109,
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

<details><summary>scalar-sqlite-131072-repeat/reopen.json</summary>

```json
{
  "binary": "large-sqlite",
  "mode": "reopen",
  "n": 131072,
  "utc": "2026-12-03T19:16:25.532457+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 3200,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.008726,
  "cpu_sys": 0.017022,
  "wall_s": 0.12815016500007914,
  "events": [
    [
      0.004137132999858295,
      "begin",
      "reopen"
    ],
    [
      0.025714181999319408,
      "end",
      "reopen"
    ],
    [
      0.02571782799986977,
      "begin",
      "steady"
    ],
    [
      0.12572989499949472,
      "end",
      "steady"
    ],
    [
      0.12573445199996058,
      "begin",
      "verify"
    ],
    [
      0.1272852439997223,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "reopen": 0.021577048999461113,
    "steady": 0.10001206699962495,
    "verify": 0.0015507919997617137
  },
  "phase_max": {
    "startup": {
      "VmHWM": 100,
      "VmRSS": 100,
      "RssAnon": 100,
      "RssFile": 0,
      "RssShmem": 0,
      "rchar": 0,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "reopen": {
      "VmHWM": 1672,
      "VmRSS": 1672,
      "RssAnon": 268,
      "RssFile": 1404,
      "RssShmem": 0,
      "rchar": 61344480,
      "wchar": 51,
      "read_bytes": 0,
      "write_bytes": 126976
    },
    "steady": {
      "VmHWM": 2036,
      "VmRSS": 2036,
      "RssAnon": 320,
      "RssFile": 1716,
      "RssShmem": 0,
      "rchar": 61364960,
      "wchar": 87,
      "read_bytes": 0,
      "write_bytes": 126976,
      "Pss": 1353,
      "Pss_Anon": 320,
      "Pss_File": 1033,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 1672,
      "VmRSS": 1672,
      "RssAnon": 268,
      "RssFile": 1404,
      "RssShmem": 0,
      "rchar": 61344480,
      "wchar": 51,
      "read_bytes": 0,
      "write_bytes": 126976
    },
    "steady": {
      "VmHWM": 2036,
      "VmRSS": 2036,
      "RssAnon": 320,
      "RssFile": 1716,
      "RssShmem": 0,
      "rchar": 61364960,
      "wchar": 87,
      "read_bytes": 0,
      "write_bytes": 126976,
      "Pss": 1353,
      "Pss_Anon": 320,
      "Pss_File": 1033,
      "Pss_Shmem": 0
    },
    "verify": {}
  },
  "final_sample": {
    "VmHWM": 2036,
    "VmRSS": 2036,
    "RssAnon": 320,
    "RssFile": 1716,
    "RssShmem": 0,
    "rchar": 61364960,
    "wchar": 87,
    "read_bytes": 0,
    "write_bytes": 126976,
    "Pss": 1353,
    "Pss_Anon": 320,
    "Pss_File": 1033,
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

<details><summary>scalar-sqlite-131072-repeat/seed.json</summary>

```json
{
  "binary": "large-sqlite",
  "mode": "seed",
  "n": 131072,
  "utc": "2026-12-03T19:16:24.051746+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 4480,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.716866,
  "cpu_sys": 0.139356,
  "wall_s": 1.4804464620001454,
  "events": [
    [
      0.004229902000588481,
      "begin",
      "create"
    ],
    [
      0.01053293300083169,
      "end",
      "create"
    ],
    [
      0.010536117000810918,
      "begin",
      "seed"
    ],
    [
      1.3769501100005073,
      "end",
      "seed"
    ],
    [
      1.376959204000741,
      "begin",
      "steady"
    ],
    [
      1.4779023960009,
      "end",
      "steady"
    ],
    [
      1.4779097370001182,
      "begin",
      "verify"
    ],
    [
      1.479006376000143,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "create": 0.006303031000243209,
    "seed": 1.3664139929996963,
    "steady": 0.10094319200015889,
    "verify": 0.0010966390000248794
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
    "seed": {
      "VmHWM": 4484,
      "VmRSS": 4484,
      "RssAnon": 2688,
      "RssFile": 1796,
      "RssShmem": 0,
      "rchar": 9968,
      "wchar": 62055517,
      "read_bytes": 4096,
      "write_bytes": 65437696,
      "Pss": 3797,
      "Pss_Anon": 2688,
      "Pss_File": 1109,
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
      "read_bytes": 4096,
      "write_bytes": 65695744,
      "Pss": 3797,
      "Pss_Anon": 2688,
      "Pss_File": 1109,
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
      "wchar": 62055517,
      "read_bytes": 4096,
      "write_bytes": 65437696
    },
    "steady": {
      "VmHWM": 4484,
      "VmRSS": 4484,
      "RssAnon": 2688,
      "RssFile": 1796,
      "RssShmem": 0,
      "rchar": 22256,
      "wchar": 62294565,
      "read_bytes": 4096,
      "write_bytes": 65695744,
      "Pss": 3797,
      "Pss_Anon": 2688,
      "Pss_File": 1109,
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
    "read_bytes": 4096,
    "write_bytes": 65695744,
    "Pss": 3797,
    "Pss_Anon": 2688,
    "Pss_File": 1109,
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
  "utc": "2026-12-03T19:15:57.867151+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 2048,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.003078,
  "cpu_sys": 0.005596,
  "wall_s": 0.11018075400079397,
  "events": [
    [
      0.002679277000424918,
      "begin",
      "reopen"
    ],
    [
      0.008998254000289307,
      "end",
      "reopen"
    ],
    [
      0.00900246099990909,
      "begin",
      "steady"
    ],
    [
      0.10913822700058518,
      "end",
      "steady"
    ],
    [
      0.10914231400056451,
      "begin",
      "verify"
    ],
    [
      0.10963427300066542,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "reopen": 0.00631897699986439,
    "steady": 0.10013576600067609,
    "verify": 0.0004919590001009055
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
      "Pss": 1260,
      "Pss_Anon": 320,
      "Pss_File": 940,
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
      "Pss": 1260,
      "Pss_Anon": 320,
      "Pss_File": 940,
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
    "Pss": 1260,
    "Pss_Anon": 320,
    "Pss_File": 940,
    "Pss_Shmem": 0
  },
  "files": {
    "main.db-wal": {
      "bytes": 14761992,
      "blocks": 14770176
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
  "utc": "2026-12-03T19:15:57.360977+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 4096,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.209908,
  "cpu_sys": 0.01546,
  "wall_s": 0.5058871779992842,
  "events": [
    [
      0.002078663999782293,
      "begin",
      "create"
    ],
    [
      0.010539479999351897,
      "end",
      "create"
    ],
    [
      0.010544807999394834,
      "begin",
      "seed"
    ],
    [
      0.404951042999528,
      "end",
      "seed"
    ],
    [
      0.4049552489996131,
      "begin",
      "steady"
    ],
    [
      0.5049755279997044,
      "end",
      "steady"
    ],
    [
      0.5049800239994511,
      "begin",
      "verify"
    ],
    [
      0.5051145569996152,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "create": 0.008460815999569604,
    "seed": 0.39440623500013317,
    "steady": 0.10002027900009125,
    "verify": 0.0001345330001640832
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
      "VmHWM": 4188,
      "VmRSS": 4188,
      "RssAnon": 2496,
      "RssFile": 1692,
      "RssShmem": 0,
      "rchar": 9968,
      "wchar": 14766720,
      "read_bytes": 0,
      "write_bytes": 15888384,
      "Pss": 3256,
      "Pss_Anon": 2240,
      "Pss_File": 1016,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 4196,
      "VmRSS": 4196,
      "RssAnon": 2496,
      "RssFile": 1700,
      "RssShmem": 0,
      "rchar": 9968,
      "wchar": 14766720,
      "read_bytes": 0,
      "write_bytes": 15888384,
      "Pss": 3512,
      "Pss_Anon": 2496,
      "Pss_File": 1016,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 4188,
      "VmRSS": 4188,
      "RssAnon": 2496,
      "RssFile": 1692,
      "RssShmem": 0,
      "rchar": 9968,
      "wchar": 14766720,
      "read_bytes": 0,
      "write_bytes": 15888384
    },
    "steady": {
      "VmHWM": 4196,
      "VmRSS": 4196,
      "RssAnon": 2496,
      "RssFile": 1700,
      "RssShmem": 0,
      "rchar": 9968,
      "wchar": 14766720,
      "read_bytes": 0,
      "write_bytes": 15888384,
      "Pss": 3512,
      "Pss_Anon": 2496,
      "Pss_File": 1016,
      "Pss_Shmem": 0
    },
    "verify": {}
  },
  "final_sample": {
    "VmHWM": 4196,
    "VmRSS": 4196,
    "RssAnon": 2496,
    "RssFile": 1700,
    "RssShmem": 0,
    "rchar": 9968,
    "wchar": 14766720,
    "read_bytes": 0,
    "write_bytes": 15888384,
    "Pss": 3512,
    "Pss_Anon": 2496,
    "Pss_File": 1016,
    "Pss_Shmem": 0
  },
  "files": {
    "main.db-wal": {
      "bytes": 14761992,
      "blocks": 14770176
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
  "utc": "2026-12-03T19:15:57.256377+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 1792,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.002574,
  "cpu_sys": 0.0,
  "wall_s": 0.1039373860003252,
  "events": [
    [
      0.0020669570003519766,
      "begin",
      "reopen"
    ],
    [
      0.003059348000533646,
      "end",
      "reopen"
    ],
    [
      0.0030622829999629175,
      "begin",
      "steady"
    ],
    [
      0.10325431900037074,
      "end",
      "steady"
    ],
    [
      0.10325836500032892,
      "begin",
      "verify"
    ],
    [
      0.10341729399988253,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "reopen": 0.0009923910001816694,
    "steady": 0.10019203600040782,
    "verify": 0.00015892899955360917
  },
  "phase_max": {
    "startup": {
      "VmHWM": 224,
      "VmRSS": 224,
      "RssAnon": 104,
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
      "Pss": 1260,
      "Pss_Anon": 320,
      "Pss_File": 940,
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
      "Pss": 1260,
      "Pss_Anon": 320,
      "Pss_File": 940,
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
    "Pss": 1260,
    "Pss_Anon": 320,
    "Pss_File": 940,
    "Pss_Shmem": 0
  },
  "files": {
    "main.db-wal": {
      "bytes": 1718072,
      "blocks": 1724416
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
  "utc": "2026-12-03T19:15:57.080597+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 2176,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.021295,
  "cpu_sys": 0.013736,
  "wall_s": 0.1754864880003879,
  "events": [
    [
      0.003326164000100107,
      "begin",
      "create"
    ],
    [
      0.01326628399965557,
      "end",
      "create"
    ],
    [
      0.013272934000269743,
      "begin",
      "seed"
    ],
    [
      0.0745644339995124,
      "end",
      "seed"
    ],
    [
      0.07457437900029618,
      "begin",
      "steady"
    ],
    [
      0.1747034009995332,
      "end",
      "steady"
    ],
    [
      0.17470812800002022,
      "begin",
      "verify"
    ],
    [
      0.1748158099999273,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "create": 0.009940119999555463,
    "seed": 0.06129149999924266,
    "steady": 0.10012902199923701,
    "verify": 0.00010768199990707217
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
      "VmHWM": 2236,
      "VmRSS": 2236,
      "RssAnon": 544,
      "RssFile": 1692,
      "RssShmem": 0,
      "rchar": 9968,
      "wchar": 1496153,
      "read_bytes": 0,
      "write_bytes": 1683456,
      "Pss": 1524,
      "Pss_Anon": 508,
      "Pss_File": 1016,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 2276,
      "VmRSS": 2276,
      "RssAnon": 576,
      "RssFile": 1700,
      "RssShmem": 0,
      "rchar": 9968,
      "wchar": 1722799,
      "read_bytes": 0,
      "write_bytes": 1925120,
      "Pss": 1592,
      "Pss_Anon": 576,
      "Pss_File": 1016,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 2236,
      "VmRSS": 2236,
      "RssAnon": 544,
      "RssFile": 1692,
      "RssShmem": 0,
      "rchar": 9968,
      "wchar": 1496153,
      "read_bytes": 0,
      "write_bytes": 1683456
    },
    "steady": {
      "VmHWM": 2276,
      "VmRSS": 2276,
      "RssAnon": 576,
      "RssFile": 1700,
      "RssShmem": 0,
      "rchar": 9968,
      "wchar": 1722799,
      "read_bytes": 0,
      "write_bytes": 1925120,
      "Pss": 1592,
      "Pss_Anon": 576,
      "Pss_File": 1016,
      "Pss_Shmem": 0
    },
    "verify": {}
  },
  "final_sample": {
    "VmHWM": 2276,
    "VmRSS": 2276,
    "RssAnon": 576,
    "RssFile": 1700,
    "RssShmem": 0,
    "rchar": 9968,
    "wchar": 1722799,
    "read_bytes": 0,
    "write_bytes": 1925120,
    "Pss": 1592,
    "Pss_Anon": 576,
    "Pss_File": 1016,
    "Pss_Shmem": 0
  },
  "files": {
    "main.db-wal": {
      "bytes": 1718072,
      "blocks": 1724416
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
### c1706-sqlite/scalar
SHA256 db261c4aacc0d233f68c4de78266a17541405f9a6dc7d30fe6759cbca64aa611
```csv
n,pair,order,engine,op,cycle,ns,included
4096,0,AB,A,delete,0,1325863,0
4096,0,AB,A,delete,1,1687489,0
4096,0,AB,A,delete,2,1512885,1
4096,0,AB,A,delete,3,1393726,1
4096,0,AB,A,delete,4,1288777,1
4096,0,AB,A,delete,5,1401467,1
4096,0,AB,A,delete,6,1236178,1
4096,0,AB,A,delete,7,1576311,1
4096,0,AB,A,delta,33,45018,0
4096,0,AB,A,delta,34,25028,0
4096,0,AB,A,delta,35,35053,0
4096,0,AB,A,delta,36,31718,0
4096,0,AB,A,delta,37,56255,0
4096,0,AB,A,delta,38,33070,0
4096,0,AB,A,delta,39,33040,0
4096,0,AB,A,delta,40,30596,0
4096,0,AB,A,delta,41,44708,0
4096,0,AB,A,delta,42,30736,0
4096,0,AB,A,delta,43,32839,0
4096,0,AB,A,delta,44,27411,0
4096,0,AB,A,delta,45,26781,1
4096,0,AB,A,delta,46,24036,1
4096,0,AB,A,delta,47,35895,1
4096,0,AB,A,delta,48,32248,1
4096,0,AB,A,delta,49,31688,1
4096,0,AB,A,delta,50,28433,1
4096,0,AB,A,delta,51,29765,1
4096,0,AB,A,delta,52,28013,1
4096,0,AB,A,delta,53,34182,1
4096,0,AB,A,delta,54,29414,1
4096,0,AB,A,delta,55,29495,1
4096,0,AB,A,delta,56,29925,1
4096,0,AB,A,delta,57,32138,1
4096,0,AB,A,delta,58,28583,1
4096,0,AB,A,delta,59,40712,1
4096,0,AB,A,delta,60,29995,1
4096,0,AB,A,delta,61,29825,1
4096,0,AB,A,delta,62,30426,1
4096,0,AB,A,delta,63,32089,1
4096,0,AB,A,delta,64,30546,1
4096,0,AB,A,delta,65,34562,1
4096,0,AB,A,delta,66,25399,1
4096,0,AB,A,delta,67,29635,1
4096,0,AB,A,delta,68,31177,1
4096,0,AB,A,delta,69,31768,1
4096,0,AB,A,delta,70,30516,1
4096,0,AB,A,delta,71,33600,1
4096,0,AB,A,delta,72,29284,1
4096,0,AB,A,delta,73,29785,1
4096,0,AB,A,delta,74,28874,1
4096,0,AB,A,delta,75,30486,1
4096,0,AB,A,delta,76,29064,1
4096,0,AB,A,delta,77,39600,1
4096,0,AB,A,delta,78,28914,1
4096,0,AB,A,delta,79,31317,1
4096,0,AB,A,delta,80,31488,1
4096,0,AB,A,filter,0,368717,0
4096,0,AB,A,filter,1,478313,0
4096,0,AB,A,filter,2,360525,1
4096,0,AB,A,filter,3,405884,1
4096,0,AB,A,filter,4,375147,1
4096,0,AB,A,filter,5,377100,1
4096,0,AB,A,filter,6,479144,1
4096,0,AB,A,filter,7,377129,1
4096,0,AB,A,history,0,835522,1
4096,0,AB,A,history_point,0,372603,1
4096,0,AB,A,insert,0,1475059,0
4096,0,AB,A,insert,1,1394817,0
4096,0,AB,A,insert,2,1614379,1
4096,0,AB,A,insert,3,1375838,1
4096,0,AB,A,insert,4,1357441,1
4096,0,AB,A,insert,5,1274426,1
4096,0,AB,A,insert,6,1542390,1
4096,0,AB,A,insert,7,1565596,1
4096,0,AB,A,inverse,0,1763655,0
4096,0,AB,A,inverse,1,1498885,0
4096,0,AB,A,inverse,2,1364902,1
4096,0,AB,A,inverse,3,1276118,1
4096,0,AB,A,inverse,4,1325924,1
4096,0,AB,A,inverse,5,1471282,1
4096,0,AB,A,inverse,6,1208406,1
4096,0,AB,A,inverse,7,1785288,1
4096,0,AB,A,mixed,0,1370321,0
4096,0,AB,A,mixed,1,1655321,0
4096,0,AB,A,mixed,2,1517182,1
4096,0,AB,A,mixed,3,1313735,1
4096,0,AB,A,mixed,4,1359364,1
4096,0,AB,A,mixed,5,1952870,1
4096,0,AB,A,mixed,6,1593698,1
4096,0,AB,A,mixed,7,1467227,1
4096,0,AB,A,point,0,27512,0
4096,0,AB,A,point,1,28173,0
4096,0,AB,A,point,2,32339,1
4096,0,AB,A,point,3,29234,1
4096,0,AB,A,point,4,26741,1
4096,0,AB,A,point,5,31587,1
4096,0,AB,A,point,6,36635,1
4096,0,AB,A,point,7,32299,1
4096,0,AB,A,redo,0,1484563,0
4096,0,AB,A,redo,1,1526957,0
4096,0,AB,A,redo,2,1388017,1
4096,0,AB,A,redo,3,1273364,1
4096,0,AB,A,redo,4,1351863,1
4096,0,AB,A,redo,5,1527528,1
4096,0,AB,A,redo,6,1261095,1
4096,0,AB,A,redo,7,1719719,1
4096,0,AB,A,reopen,0,30795916,1
4096,0,AB,A,retry,0,27772,0
4096,0,AB,A,retry,1,31528,0
4096,0,AB,A,retry,2,25008,1
4096,0,AB,A,retry,3,27332,1
4096,0,AB,A,retry,4,29955,1
4096,0,AB,A,retry,5,29104,1
4096,0,AB,A,retry,6,30486,1
4096,0,AB,A,retry,7,30155,1
4096,0,AB,A,seed,0,109930322,1
4096,0,AB,A,top,0,300825,0
4096,0,AB,A,top,1,333524,0
4096,0,AB,A,top,2,296698,1
4096,0,AB,A,top,3,298702,1
4096,0,AB,A,top,4,322227,1
4096,0,AB,A,top,5,334095,1
4096,0,AB,A,top,6,301295,1
4096,0,AB,A,top,7,296097,1
4096,0,AB,A,update,0,1374216,0
4096,0,AB,A,update,1,1418633,0
4096,0,AB,A,update,2,1145601,1
4096,0,AB,A,update,3,1475990,1
4096,0,AB,A,update,4,1214215,1
4096,0,AB,A,update,5,1327094,1
4096,0,AB,A,update,6,1430241,1
4096,0,AB,A,update,7,1225471,1
4096,0,AB,A,watch_init,0,2155637,1
4096,0,AB,B,delete,0,628389,0
4096,0,AB,B,delete,1,804004,0
4096,0,AB,B,delete,2,747780,1
4096,0,AB,B,delete,3,762552,1
4096,0,AB,B,delete,4,899389,1
4096,0,AB,B,delete,5,643742,1
4096,0,AB,B,delete,6,450330,1
4096,0,AB,B,delete,7,769122,1
4096,0,AB,B,delta,33,31839,0
4096,0,AB,B,delta,34,18228,0
4096,0,AB,B,delta,35,31508,0
4096,0,AB,B,delta,36,28413,0
4096,0,AB,B,delta,37,27822,0
4096,0,AB,B,delta,38,28002,0
4096,0,AB,B,delta,39,28763,0
4096,0,AB,B,delta,40,18998,0
4096,0,AB,B,delta,41,30887,0
4096,0,AB,B,delta,42,29585,0
4096,0,AB,B,delta,43,29735,0
4096,0,AB,B,delta,44,29905,0
4096,0,AB,B,delta,45,31217,1
4096,0,AB,B,delta,46,16996,1
4096,0,AB,B,delta,47,51177,1
4096,0,AB,B,delta,48,24177,1
4096,0,AB,B,delta,49,26801,1
4096,0,AB,B,delta,50,25729,1
4096,0,AB,B,delta,51,26060,1
4096,0,AB,B,delta,52,14431,1
4096,0,AB,B,delta,53,25368,1
4096,0,AB,B,delta,54,26570,1
4096,0,AB,B,delta,55,26841,1
4096,0,AB,B,delta,56,24697,1
4096,0,AB,B,delta,57,29485,1
4096,0,AB,B,delta,58,14562,1
4096,0,AB,B,delta,59,30776,1
4096,0,AB,B,delta,60,26551,1
4096,0,AB,B,delta,61,27712,1
4096,0,AB,B,delta,62,137017,1
4096,0,AB,B,delta,63,28613,1
4096,0,AB,B,delta,64,15073,1
4096,0,AB,B,delta,65,25498,1
4096,0,AB,B,delta,66,27942,1
4096,0,AB,B,delta,67,27101,1
4096,0,AB,B,delta,68,24106,1
4096,0,AB,B,delta,69,27722,1
4096,0,AB,B,delta,70,14191,1
4096,0,AB,B,delta,71,25178,1
4096,0,AB,B,delta,72,22595,1
4096,0,AB,B,delta,73,21692,1
4096,0,AB,B,delta,74,48443,1
4096,0,AB,B,delta,75,31637,1
4096,0,AB,B,delta,76,15483,1
4096,0,AB,B,delta,77,26851,1
4096,0,AB,B,delta,78,25228,1
4096,0,AB,B,delta,79,25108,1
4096,0,AB,B,delta,80,25379,1
4096,0,AB,B,filter,0,196307,0
4096,0,AB,B,filter,1,160924,0
4096,0,AB,B,filter,2,170408,1
4096,0,AB,B,filter,3,135445,1
4096,0,AB,B,filter,4,662531,1
4096,0,AB,B,filter,5,138470,1
4096,0,AB,B,filter,6,135735,1
4096,0,AB,B,filter,7,140632,1
4096,0,AB,B,history,0,844035,1
4096,0,AB,B,history_point,0,13831,1
4096,0,AB,B,insert,0,730493,0
4096,0,AB,B,insert,1,571623,0
4096,0,AB,B,insert,2,691314,1
4096,0,AB,B,insert,3,839749,1
4096,0,AB,B,insert,4,844616,1
4096,0,AB,B,insert,5,888863,1
4096,0,AB,B,insert,6,559565,1
4096,0,AB,B,insert,7,1339524,1
4096,0,AB,B,inverse,0,525264,0
4096,0,AB,B,inverse,1,697964,0
4096,0,AB,B,inverse,2,728991,1
4096,0,AB,B,inverse,3,1704134,1
4096,0,AB,B,inverse,4,883385,1
4096,0,AB,B,inverse,5,638024,1
4096,0,AB,B,inverse,6,521748,1
4096,0,AB,B,inverse,7,620878,1
4096,0,AB,B,mixed,0,601289,0
4096,0,AB,B,mixed,1,599596,0
4096,0,AB,B,mixed,2,575339,1
4096,0,AB,B,mixed,3,793159,1
4096,0,AB,B,mixed,4,1043426,1
4096,0,AB,B,mixed,5,697053,1
4096,0,AB,B,mixed,6,593547,1
4096,0,AB,B,mixed,7,723884,1
4096,0,AB,B,point,0,10116,0
4096,0,AB,B,point,1,6250,0
4096,0,AB,B,point,2,6721,1
4096,0,AB,B,point,3,5248,1
4096,0,AB,B,point,4,5438,1
4096,0,AB,B,point,5,7261,1
4096,0,AB,B,point,6,5198,1
4096,0,AB,B,point,7,5418,1
4096,0,AB,B,redo,0,639566,0
4096,0,AB,B,redo,1,822964,0
4096,0,AB,B,redo,2,737334,1
4096,0,AB,B,redo,3,626347,1
4096,0,AB,B,redo,4,1328247,1
4096,0,AB,B,redo,5,503751,1
4096,0,AB,B,redo,6,463490,1
4096,0,AB,B,redo,7,766548,1
4096,0,AB,B,reopen,0,1290369,1
4096,0,AB,B,retry,0,21543,0
4096,0,AB,B,retry,1,23415,0
4096,0,AB,B,retry,2,20551,1
4096,0,AB,B,retry,3,19089,1
4096,0,AB,B,retry,4,18958,1
4096,0,AB,B,retry,5,18979,1
4096,0,AB,B,retry,6,17776,1
4096,0,AB,B,retry,7,38868,1
4096,0,AB,B,seed,0,46748457,1
4096,0,AB,B,top,0,548088,0
4096,0,AB,B,top,1,361686,0
4096,0,AB,B,top,2,333364,1
4096,0,AB,B,top,3,320294,1
4096,0,AB,B,top,4,603081,1
4096,0,AB,B,top,5,1144890,1
4096,0,AB,B,top,6,433014,1
4096,0,AB,B,top,7,332572,1
4096,0,AB,B,update,0,667829,0
4096,0,AB,B,update,1,1453356,0
4096,0,AB,B,update,2,724204,1
4096,0,AB,B,update,3,1173774,1
4096,0,AB,B,update,4,712126,1
4096,0,AB,B,update,5,609601,1
4096,0,AB,B,update,6,767529,1
4096,0,AB,B,update,7,908703,1
4096,0,AB,B,watch_init,0,475709,1
4096,1,BA,B,delete,0,609872,0
4096,1,BA,B,delete,1,568279,0
4096,1,BA,B,delete,2,591133,1
4096,1,BA,B,delete,3,645165,1
4096,1,BA,B,delete,4,585169,1
4096,1,BA,B,delete,5,852628,1
4096,1,BA,B,delete,6,734059,1
4096,1,BA,B,delete,7,803704,1
4096,1,BA,B,delta,33,33400,0
4096,1,BA,B,delta,34,18478,0
4096,1,BA,B,delta,35,32068,0
4096,1,BA,B,delta,36,29665,0
4096,1,BA,B,delta,37,29644,0
4096,1,BA,B,delta,38,30015,0
4096,1,BA,B,delta,39,29124,0
4096,1,BA,B,delta,40,17616,0
4096,1,BA,B,delta,41,32409,0
4096,1,BA,B,delta,42,29184,0
4096,1,BA,B,delta,43,28904,0
4096,1,BA,B,delta,44,29535,0
4096,1,BA,B,delta,45,29585,1
4096,1,BA,B,delta,46,17597,1
4096,1,BA,B,delta,47,32319,1
4096,1,BA,B,delta,48,47051,1
4096,1,BA,B,delta,49,29054,1
4096,1,BA,B,delta,50,27572,1
4096,1,BA,B,delta,51,28142,1
4096,1,BA,B,delta,52,16314,1
4096,1,BA,B,delta,53,29985,1
4096,1,BA,B,delta,54,28343,1
4096,1,BA,B,delta,55,28613,1
4096,1,BA,B,delta,56,27021,1
4096,1,BA,B,delta,57,27852,1
4096,1,BA,B,delta,58,16745,1
4096,1,BA,B,delta,59,29885,1
4096,1,BA,B,delta,60,27682,1
4096,1,BA,B,delta,61,25057,1
4096,1,BA,B,delta,62,25027,1
4096,1,BA,B,delta,63,25399,1
4096,1,BA,B,delta,64,14452,1
4096,1,BA,B,delta,65,27902,1
4096,1,BA,B,delta,66,25769,1
4096,1,BA,B,delta,67,23124,1
4096,1,BA,B,delta,68,22494,1
4096,1,BA,B,delta,69,26600,1
4096,1,BA,B,delta,70,17446,1
4096,1,BA,B,delta,71,29775,1
4096,1,BA,B,delta,72,27672,1
4096,1,BA,B,delta,73,28203,1
4096,1,BA,B,delta,74,49565,1
4096,1,BA,B,delta,75,28693,1
4096,1,BA,B,delta,76,16595,1
4096,1,BA,B,delta,77,32279,1
4096,1,BA,B,delta,78,28964,1
4096,1,BA,B,delta,79,30957,1
4096,1,BA,B,delta,80,25308,1
4096,1,BA,B,filter,0,138509,0
4096,1,BA,B,filter,1,204359,0
4096,1,BA,B,filter,2,166551,1
4096,1,BA,B,filter,3,202165,1
4096,1,BA,B,filter,4,162355,1
4096,1,BA,B,filter,5,135785,1
4096,1,BA,B,filter,6,143497,1
4096,1,BA,B,filter,7,154403,1
4096,1,BA,B,history,0,895763,1
4096,1,BA,B,history_point,0,14001,1
4096,1,BA,B,insert,0,853559,0
4096,1,BA,B,insert,1,719527,0
4096,1,BA,B,insert,2,717353,1
4096,1,BA,B,insert,3,706107,1
4096,1,BA,B,insert,4,568268,1
4096,1,BA,B,insert,5,742923,1
4096,1,BA,B,insert,6,640252,1
4096,1,BA,B,insert,7,722141,1
4096,1,BA,B,inverse,0,639887,0
4096,1,BA,B,inverse,1,671134,0
4096,1,BA,B,inverse,2,588289,1
4096,1,BA,B,inverse,3,612084,1
4096,1,BA,B,inverse,4,633717,1
4096,1,BA,B,inverse,5,660448,1
4096,1,BA,B,inverse,6,773228,1
4096,1,BA,B,inverse,7,658404,1
4096,1,BA,B,mixed,0,746007,0
4096,1,BA,B,mixed,1,752276,0
4096,1,BA,B,mixed,2,726287,1
4096,1,BA,B,mixed,3,586346,1
4096,1,BA,B,mixed,4,657664,1
4096,1,BA,B,mixed,5,609426,1
4096,1,BA,B,mixed,6,624283,1
4096,1,BA,B,mixed,7,738385,1
4096,1,BA,B,point,0,11868,0
4096,1,BA,B,point,1,7922,0
4096,1,BA,B,point,2,6740,1
4096,1,BA,B,point,3,6029,1
4096,1,BA,B,point,4,6189,1
4096,1,BA,B,point,5,5869,1
4096,1,BA,B,point,6,5078,1
4096,1,BA,B,point,7,7461,1
4096,1,BA,B,redo,0,683904,0
4096,1,BA,B,redo,1,738496,0
4096,1,BA,B,redo,2,712126,1
4096,1,BA,B,redo,3,522079,1
4096,1,BA,B,redo,4,610903,1
4096,1,BA,B,redo,5,654879,1
4096,1,BA,B,redo,6,538033,1
4096,1,BA,B,redo,7,873700,1
4096,1,BA,B,reopen,0,1311261,1
4096,1,BA,B,retry,0,22675,0
4096,1,BA,B,retry,1,21162,0
4096,1,BA,B,retry,2,21192,1
4096,1,BA,B,retry,3,19820,1
4096,1,BA,B,retry,4,21502,1
4096,1,BA,B,retry,5,17767,1
4096,1,BA,B,retry,6,36475,1
4096,1,BA,B,retry,7,19089,1
4096,1,BA,B,seed,0,50480391,1
4096,1,BA,B,top,0,345552,0
4096,1,BA,B,top,1,445814,0
4096,1,BA,B,top,2,366614,1
4096,1,BA,B,top,3,325682,1
4096,1,BA,B,top,4,329438,1
4096,1,BA,B,top,5,390280,1
4096,1,BA,B,top,6,400575,1
4096,1,BA,B,top,7,405983,1
4096,1,BA,B,update,0,921483,0
4096,1,BA,B,update,1,719777,0
4096,1,BA,B,update,2,687438,1
4096,1,BA,B,update,3,552956,1
4096,1,BA,B,update,4,652956,1
4096,1,BA,B,update,5,704153,1
4096,1,BA,B,update,6,665330,1
4096,1,BA,B,update,7,553106,1
4096,1,BA,B,watch_init,0,509079,1
4096,1,BA,A,delete,0,1336629,0
4096,1,BA,A,delete,1,1806660,0
4096,1,BA,A,delete,2,1494473,1
4096,1,BA,A,delete,3,1619327,1
4096,1,BA,A,delete,4,1697344,1
4096,1,BA,A,delete,5,1152011,1
4096,1,BA,A,delete,6,1219572,1
4096,1,BA,A,delete,7,1413846,1
4096,1,BA,A,delta,33,157068,0
4096,1,BA,A,delta,34,26029,0
4096,1,BA,A,delta,35,34772,0
4096,1,BA,A,delta,36,25739,0
4096,1,BA,A,delta,37,27972,0
4096,1,BA,A,delta,38,27161,0
4096,1,BA,A,delta,39,27161,0
4096,1,BA,A,delta,40,25819,0
4096,1,BA,A,delta,41,35544,0
4096,1,BA,A,delta,42,27191,0
4096,1,BA,A,delta,43,83997,0
4096,1,BA,A,delta,44,26850,0
4096,1,BA,A,delta,45,27091,1
4096,1,BA,A,delta,46,24307,1
4096,1,BA,A,delta,47,34632,1
4096,1,BA,A,delta,48,33962,1
4096,1,BA,A,delta,49,31237,1
4096,1,BA,A,delta,50,206242,1
4096,1,BA,A,delta,51,33431,1
4096,1,BA,A,delta,52,27231,1
4096,1,BA,A,delta,53,43206,1
4096,1,BA,A,delta,54,27802,1
4096,1,BA,A,delta,55,27432,1
4096,1,BA,A,delta,56,27120,1
4096,1,BA,A,delta,57,29304,1
4096,1,BA,A,delta,58,25238,1
4096,1,BA,A,delta,59,34933,1
4096,1,BA,A,delta,60,27411,1
4096,1,BA,A,delta,61,27912,1
4096,1,BA,A,delta,62,26120,1
4096,1,BA,A,delta,63,46841,1
4096,1,BA,A,delta,64,24998,1
4096,1,BA,A,delta,65,33811,1
4096,1,BA,A,delta,66,24507,1
4096,1,BA,A,delta,67,27191,1
4096,1,BA,A,delta,68,27421,1
4096,1,BA,A,delta,69,31518,1
4096,1,BA,A,delta,70,30816,1
4096,1,BA,A,delta,71,56806,1
4096,1,BA,A,delta,72,27271,1
4096,1,BA,A,delta,73,27802,1
4096,1,BA,A,delta,74,26900,1
4096,1,BA,A,delta,75,26730,1
4096,1,BA,A,delta,76,25819,1
4096,1,BA,A,delta,77,33240,1
4096,1,BA,A,delta,78,24517,1
4096,1,BA,A,delta,79,31908,1
4096,1,BA,A,delta,80,29435,1
4096,1,BA,A,filter,0,442809,0
4096,1,BA,A,filter,1,381427,0
4096,1,BA,A,filter,2,671584,1
4096,1,BA,A,filter,3,519354,1
4096,1,BA,A,filter,4,521678,1
4096,1,BA,A,filter,5,393584,1
4096,1,BA,A,filter,6,377811,1
4096,1,BA,A,filter,7,469349,1
4096,1,BA,A,history,0,691926,1
4096,1,BA,A,history_point,0,332062,1
4096,1,BA,A,insert,0,1475369,0
4096,1,BA,A,insert,1,1341547,0
4096,1,BA,A,insert,2,1651715,1
4096,1,BA,A,insert,3,1741891,1
4096,1,BA,A,insert,4,2173429,1
4096,1,BA,A,insert,5,1570743,1
4096,1,BA,A,insert,6,1681986,1
4096,1,BA,A,insert,7,1473927,1
4096,1,BA,A,inverse,0,1283990,0
4096,1,BA,A,inverse,1,1299433,0
4096,1,BA,A,inverse,2,1741692,1
4096,1,BA,A,inverse,3,1575340,1
4096,1,BA,A,inverse,4,1771346,1
4096,1,BA,A,inverse,5,1500347,1
4096,1,BA,A,inverse,6,1237369,1
4096,1,BA,A,inverse,7,1332708,1
4096,1,BA,A,mixed,0,1234105,0
4096,1,BA,A,mixed,1,1605045,0
4096,1,BA,A,mixed,2,1464482,1
4096,1,BA,A,mixed,3,2350972,1
4096,1,BA,A,mixed,4,1651375,1
4096,1,BA,A,mixed,5,1440256,1
4096,1,BA,A,mixed,6,1334786,1
4096,1,BA,A,mixed,7,1263329,1
4096,1,BA,A,point,0,43465,0
4096,1,BA,A,point,1,30056,0
4096,1,BA,A,point,2,26069,1
4096,1,BA,A,point,3,32249,1
4096,1,BA,A,point,4,28783,1
4096,1,BA,A,point,5,24276,1
4096,1,BA,A,point,6,28593,1
4096,1,BA,A,point,7,30436,1
4096,1,BA,A,redo,0,1147474,0
4096,1,BA,A,redo,1,1390241,0
4096,1,BA,A,redo,2,1979201,1
4096,1,BA,A,redo,3,1446926,1
4096,1,BA,A,redo,4,1414066,1
4096,1,BA,A,redo,5,1606357,1
4096,1,BA,A,redo,6,1306018,1
4096,1,BA,A,redo,7,1794031,1
4096,1,BA,A,reopen,0,30782877,1
4096,1,BA,A,retry,0,29785,0
4096,1,BA,A,retry,1,27261,0
4096,1,BA,A,retry,2,26531,1
4096,1,BA,A,retry,3,28303,1
4096,1,BA,A,retry,4,26540,1
4096,1,BA,A,retry,5,27071,1
4096,1,BA,A,retry,6,27752,1
4096,1,BA,A,retry,7,25629,1
4096,1,BA,A,seed,0,112046665,1
4096,1,BA,A,top,0,342657,0
4096,1,BA,A,top,1,308486,0
4096,1,BA,A,top,2,310089,1
4096,1,BA,A,top,3,525474,1
4096,1,BA,A,top,4,310759,1
4096,1,BA,A,top,5,300784,1
4096,1,BA,A,top,6,336568,1
4096,1,BA,A,top,7,304320,1
4096,1,BA,A,update,0,1431493,0
4096,1,BA,A,update,1,2088355,0
4096,1,BA,A,update,2,1265692,1
4096,1,BA,A,update,3,1492436,1
4096,1,BA,A,update,4,1645276,1
4096,1,BA,A,update,5,1458193,1
4096,1,BA,A,update,6,1440446,1
4096,1,BA,A,update,7,1106322,1
4096,1,BA,A,watch_init,0,2508881,1
4096,2,AB,A,delete,0,1734781,0
4096,2,AB,A,delete,1,1342889,0
4096,2,AB,A,delete,2,1282137,1
4096,2,AB,A,delete,3,1525875,1
4096,2,AB,A,delete,4,1589992,1
4096,2,AB,A,delete,5,1489451,1
4096,2,AB,A,delete,6,1277631,1
4096,2,AB,A,delete,7,1494187,1
4096,2,AB,A,delta,33,48052,0
4096,2,AB,A,delta,34,26380,0
4096,2,AB,A,delta,35,34602,0
4096,2,AB,A,delta,36,27151,0
4096,2,AB,A,delta,37,28113,0
4096,2,AB,A,delta,38,27111,0
4096,2,AB,A,delta,39,65028,0
4096,2,AB,A,delta,40,26541,0
4096,2,AB,A,delta,41,36224,0
4096,2,AB,A,delta,42,26470,0
4096,2,AB,A,delta,43,25789,0
4096,2,AB,A,delta,44,27702,0
4096,2,AB,A,delta,45,48343,1
4096,2,AB,A,delta,46,26470,1
4096,2,AB,A,delta,47,34972,1
4096,2,AB,A,delta,48,31448,1
4096,2,AB,A,delta,49,25959,1
4096,2,AB,A,delta,50,25699,1
4096,2,AB,A,delta,51,26109,1
4096,2,AB,A,delta,52,25318,1
4096,2,AB,A,delta,53,42765,1
4096,2,AB,A,delta,54,30376,1
4096,2,AB,A,delta,55,29725,1
4096,2,AB,A,delta,56,31388,1
4096,2,AB,A,delta,57,30175,1
4096,2,AB,A,delta,58,26060,1
4096,2,AB,A,delta,59,112049,1
4096,2,AB,A,delta,60,32720,1
4096,2,AB,A,delta,61,27291,1
4096,2,AB,A,delta,62,27281,1
4096,2,AB,A,delta,63,26110,1
4096,2,AB,A,delta,64,25168,1
4096,2,AB,A,delta,65,34452,1
4096,2,AB,A,delta,66,25379,1
4096,2,AB,A,delta,67,25579,1
4096,2,AB,A,delta,68,30006,1
4096,2,AB,A,delta,69,24727,1
4096,2,AB,A,delta,70,24678,1
4096,2,AB,A,delta,71,34632,1
4096,2,AB,A,delta,72,25248,1
4096,2,AB,A,delta,73,26350,1
4096,2,AB,A,delta,74,26330,1
4096,2,AB,A,delta,75,26239,1
4096,2,AB,A,delta,76,24707,1
4096,2,AB,A,delta,77,36085,1
4096,2,AB,A,delta,78,27561,1
4096,2,AB,A,delta,79,32479,1
4096,2,AB,A,delta,80,26530,1
4096,2,AB,A,filter,0,375187,0
4096,2,AB,A,filter,1,484362,0
4096,2,AB,A,filter,2,384001,1
4096,2,AB,A,filter,3,420285,1
4096,2,AB,A,filter,4,383459,1
4096,2,AB,A,filter,5,392954,1
4096,2,AB,A,filter,6,650653,1
4096,2,AB,A,filter,7,375758,1
4096,2,AB,A,history,0,997146,1
4096,2,AB,A,history_point,0,294455,1
4096,2,AB,A,insert,0,1472079,0
4096,2,AB,A,insert,1,1335388,0
4096,2,AB,A,insert,2,1420726,1
4096,2,AB,A,insert,3,1242537,1
4096,2,AB,A,insert,4,1514523,1
4096,2,AB,A,insert,5,1371952,1
4096,2,AB,A,insert,6,1502950,1
4096,2,AB,A,insert,7,1612647,1
4096,2,AB,A,inverse,0,1576772,0
4096,2,AB,A,inverse,1,1269258,0
4096,2,AB,A,inverse,2,1205361,1
4096,2,AB,A,inverse,3,1274506,1
4096,2,AB,A,inverse,4,1532139,1
4096,2,AB,A,inverse,5,1320835,1
4096,2,AB,A,inverse,6,1321587,1
4096,2,AB,A,inverse,7,1736203,1
4096,2,AB,A,mixed,0,1307976,0
4096,2,AB,A,mixed,1,1644514,0
4096,2,AB,A,mixed,2,1479095,1
4096,2,AB,A,mixed,3,1598390,1
4096,2,AB,A,mixed,4,1614575,1
4096,2,AB,A,mixed,5,1921843,1
4096,2,AB,A,mixed,6,1575941,1
4096,2,AB,A,mixed,7,2043768,1
4096,2,AB,A,point,0,31147,0
4096,2,AB,A,point,1,22964,0
4096,2,AB,A,point,2,24587,1
4096,2,AB,A,point,3,21893,1
4096,2,AB,A,point,4,25759,1
4096,2,AB,A,point,5,32549,1
4096,2,AB,A,point,6,33070,1
4096,2,AB,A,point,7,33440,1
4096,2,AB,A,redo,0,1585395,0
4096,2,AB,A,redo,1,1514748,0
4096,2,AB,A,redo,2,1361867,1
4096,2,AB,A,redo,3,1333705,1
4096,2,AB,A,redo,4,1548014,1
4096,2,AB,A,redo,5,1668230,1
4096,2,AB,A,redo,6,2323501,1
4096,2,AB,A,redo,7,1424732,1
4096,2,AB,A,reopen,0,35253952,1
4096,2,AB,A,retry,0,27842,0
4096,2,AB,A,retry,1,27542,0
4096,2,AB,A,retry,2,26900,1
4096,2,AB,A,retry,3,25078,1
4096,2,AB,A,retry,4,26170,1
4096,2,AB,A,retry,5,28824,1
4096,2,AB,A,retry,6,24287,1
4096,2,AB,A,retry,7,27121,1
4096,2,AB,A,seed,0,114054323,1
4096,2,AB,A,top,0,313784,0
4096,2,AB,A,top,1,321666,0
4096,2,AB,A,top,2,385353,1
4096,2,AB,A,top,3,305521,1
4096,2,AB,A,top,4,341746,1
4096,2,AB,A,top,5,500136,1
4096,2,AB,A,top,6,300575,1
4096,2,AB,A,top,7,299062,1
4096,2,AB,A,update,0,1387707,0
4096,2,AB,A,update,1,1338688,0
4096,2,AB,A,update,2,1150298,1
4096,2,AB,A,update,3,1501529,1
4096,2,AB,A,update,4,1582551,1
4096,2,AB,A,update,5,1473226,1
4096,2,AB,A,update,6,1174074,1
4096,2,AB,A,update,7,1286393,1
4096,2,AB,A,watch_init,0,2403381,1
4096,2,AB,B,delete,0,586496,0
4096,2,AB,B,delete,1,600026,0
4096,2,AB,B,delete,2,853580,1
4096,2,AB,B,delete,3,586045,1
4096,2,AB,B,delete,4,907862,1
4096,2,AB,B,delete,5,556160,1
4096,2,AB,B,delete,6,915303,1
4096,2,AB,B,delete,7,587728,1
4096,2,AB,B,delta,33,26079,0
4096,2,AB,B,delta,34,14242,0
4096,2,AB,B,delta,35,26891,0
4096,2,AB,B,delta,36,22915,0
4096,2,AB,B,delta,37,26019,0
4096,2,AB,B,delta,38,25949,0
4096,2,AB,B,delta,39,26009,0
4096,2,AB,B,delta,40,14132,0
4096,2,AB,B,delta,41,27071,0
4096,2,AB,B,delta,42,23055,0
4096,2,AB,B,delta,43,22624,0
4096,2,AB,B,delta,44,24748,0
4096,2,AB,B,delta,45,23135,1
4096,2,AB,B,delta,46,14521,1
4096,2,AB,B,delta,47,25589,1
4096,2,AB,B,delta,48,27382,1
4096,2,AB,B,delta,49,72830,1
4096,2,AB,B,delta,50,23206,1
4096,2,AB,B,delta,51,25559,1
4096,2,AB,B,delta,52,14612,1
4096,2,AB,B,delta,53,48823,1
4096,2,AB,B,delta,54,24537,1
4096,2,AB,B,delta,55,24527,1
4096,2,AB,B,delta,56,22524,1
4096,2,AB,B,delta,57,52259,1
4096,2,AB,B,delta,58,20531,1
4096,2,AB,B,delta,59,23546,1
4096,2,AB,B,delta,60,25448,1
4096,2,AB,B,delta,61,24877,1
4096,2,AB,B,delta,62,23536,1
4096,2,AB,B,delta,63,24968,1
4096,2,AB,B,delta,64,13670,1
4096,2,AB,B,delta,65,25077,1
4096,2,AB,B,delta,66,25168,1
4096,2,AB,B,delta,67,24407,1
4096,2,AB,B,delta,68,24717,1
4096,2,AB,B,delta,69,42274,1
4096,2,AB,B,delta,70,13671,1
4096,2,AB,B,delta,71,26590,1
4096,2,AB,B,delta,72,50436,1
4096,2,AB,B,delta,73,26931,1
4096,2,AB,B,delta,74,27692,1
4096,2,AB,B,delta,75,29615,1
4096,2,AB,B,delta,76,16786,1
4096,2,AB,B,delta,77,31528,1
4096,2,AB,B,delta,78,29564,1
4096,2,AB,B,delta,79,27041,1
4096,2,AB,B,delta,80,27312,1
4096,2,AB,B,filter,0,138730,0
4096,2,AB,B,filter,1,140052,0
4096,2,AB,B,filter,2,136896,1
4096,2,AB,B,filter,3,138039,1
4096,2,AB,B,filter,4,314875,1
4096,2,AB,B,filter,5,167824,1
4096,2,AB,B,filter,6,136125,1
4096,2,AB,B,filter,7,207434,1
4096,2,AB,B,history,0,923045,1
4096,2,AB,B,history_point,0,16184,1
4096,2,AB,B,insert,0,623993,0
4096,2,AB,B,insert,1,739537,0
4096,2,AB,B,insert,2,607498,1
4096,2,AB,B,insert,3,635891,1
4096,2,AB,B,insert,4,720879,1
4096,2,AB,B,insert,5,814961,1
4096,2,AB,B,insert,6,566015,1
4096,2,AB,B,insert,7,731635,1
4096,2,AB,B,inverse,0,864256,0
4096,2,AB,B,inverse,1,673828,0
4096,2,AB,B,inverse,2,1153563,1
4096,2,AB,B,inverse,3,586416,1
4096,2,AB,B,inverse,4,646466,1
4096,2,AB,B,inverse,5,595410,1
4096,2,AB,B,inverse,6,726538,1
4096,2,AB,B,inverse,7,638455,1
4096,2,AB,B,mixed,0,763904,0
4096,2,AB,B,mixed,1,660698,0
4096,2,AB,B,mixed,2,690484,1
4096,2,AB,B,mixed,3,547357,1
4096,2,AB,B,mixed,4,538934,1
4096,2,AB,B,mixed,5,580507,1
4096,2,AB,B,mixed,6,644263,1
4096,2,AB,B,mixed,7,703753,1
4096,2,AB,B,point,0,9324,0
4096,2,AB,B,point,1,5148,0
4096,2,AB,B,point,2,5038,1
4096,2,AB,B,point,3,4908,1
4096,2,AB,B,point,4,4787,1
4096,2,AB,B,point,5,4958,1
4096,2,AB,B,point,6,4777,1
4096,2,AB,B,point,7,6290,1
4096,2,AB,B,redo,0,672736,0
4096,2,AB,B,redo,1,692076,0
4096,2,AB,B,redo,2,539966,1
4096,2,AB,B,redo,3,473805,1
4096,2,AB,B,redo,4,596812,1
4096,2,AB,B,redo,5,594939,1
4096,2,AB,B,redo,6,656492,1
4096,2,AB,B,redo,7,729823,1
4096,2,AB,B,reopen,0,1200704,1
4096,2,AB,B,retry,0,16265,0
4096,2,AB,B,retry,1,17907,0
4096,2,AB,B,retry,2,21282,1
4096,2,AB,B,retry,3,19280,1
4096,2,AB,B,retry,4,108103,1
4096,2,AB,B,retry,5,16755,1
4096,2,AB,B,retry,6,17426,1
4096,2,AB,B,retry,7,19710,1
4096,2,AB,B,seed,0,44975328,1
4096,2,AB,B,top,0,477291,0
4096,2,AB,B,top,1,361215,0
4096,2,AB,B,top,2,320374,1
4096,2,AB,B,top,3,615430,1
4096,2,AB,B,top,4,401276,1
4096,2,AB,B,top,5,386664,1
4096,2,AB,B,top,6,488648,1
4096,2,AB,B,top,7,373515,1
4096,2,AB,B,update,0,630693,0
4096,2,AB,B,update,1,668541,0
4096,2,AB,B,update,2,488909,1
4096,2,AB,B,update,3,617292,1
4096,2,AB,B,update,4,676171,1
4096,2,AB,B,update,5,596421,1
4096,2,AB,B,update,6,699016,1
4096,2,AB,B,update,7,624563,1
4096,2,AB,B,watch_init,0,398853,1
4096,3,BA,B,delete,0,826719,0
4096,3,BA,B,delete,1,594468,0
4096,3,BA,B,delete,2,688810,1
4096,3,BA,B,delete,3,616141,1
4096,3,BA,B,delete,4,543561,1
4096,3,BA,B,delete,5,413284,1
4096,3,BA,B,delete,6,1111590,1
4096,3,BA,B,delete,7,970847,1
4096,3,BA,B,delta,33,31938,0
4096,3,BA,B,delta,34,14882,0
4096,3,BA,B,delta,35,29765,0
4096,3,BA,B,delta,36,25719,0
4096,3,BA,B,delta,37,26810,0
4096,3,BA,B,delta,38,30426,0
4096,3,BA,B,delta,39,25148,0
4096,3,BA,B,delta,40,15264,0
4096,3,BA,B,delta,41,26790,0
4096,3,BA,B,delta,42,25679,0
4096,3,BA,B,delta,43,71548,0
4096,3,BA,B,delta,44,25779,0
4096,3,BA,B,delta,45,27091,1
4096,3,BA,B,delta,46,16194,1
4096,3,BA,B,delta,47,26660,1
4096,3,BA,B,delta,48,25909,1
4096,3,BA,B,delta,49,23556,1
4096,3,BA,B,delta,50,27382,1
4096,3,BA,B,delta,51,25568,1
4096,3,BA,B,delta,52,14642,1
4096,3,BA,B,delta,53,24838,1
4096,3,BA,B,delta,54,23376,1
4096,3,BA,B,delta,55,24317,1
4096,3,BA,B,delta,56,23115,1
4096,3,BA,B,delta,57,26369,1
4096,3,BA,B,delta,58,60942,1
4096,3,BA,B,delta,59,25729,1
4096,3,BA,B,delta,60,22614,1
4096,3,BA,B,delta,61,23736,1
4096,3,BA,B,delta,62,25298,1
4096,3,BA,B,delta,63,25198,1
4096,3,BA,B,delta,64,13591,1
4096,3,BA,B,delta,65,25338,1
4096,3,BA,B,delta,66,21863,1
4096,3,BA,B,delta,67,22844,1
4096,3,BA,B,delta,68,22514,1
4096,3,BA,B,delta,69,23386,1
4096,3,BA,B,delta,70,13210,1
4096,3,BA,B,delta,71,24988,1
4096,3,BA,B,delta,72,25278,1
4096,3,BA,B,delta,73,24367,1
4096,3,BA,B,delta,74,22104,1
4096,3,BA,B,delta,75,43025,1
4096,3,BA,B,delta,76,15083,1
4096,3,BA,B,delta,77,26761,1
4096,3,BA,B,delta,78,29835,1
4096,3,BA,B,delta,79,25278,1
4096,3,BA,B,delta,80,25238,1
4096,3,BA,B,filter,0,177148,0
4096,3,BA,B,filter,1,144188,0
4096,3,BA,B,filter,2,236848,1
4096,3,BA,B,filter,3,138148,1
4096,3,BA,B,filter,4,136967,1
4096,3,BA,B,filter,5,137277,1
4096,3,BA,B,filter,6,152951,1
4096,3,BA,B,filter,7,171870,1
4096,3,BA,B,history,0,885287,1
4096,3,BA,B,history_point,0,14923,1
4096,3,BA,B,insert,0,867591,0
4096,3,BA,B,insert,1,694970,0
4096,3,BA,B,insert,2,792396,1
4096,3,BA,B,insert,3,576010,1
4096,3,BA,B,insert,4,662536,1
4096,3,BA,B,insert,5,648229,1
4096,3,BA,B,insert,6,520446,1
4096,3,BA,B,insert,7,925122,1
4096,3,BA,B,inverse,0,757885,0
4096,3,BA,B,inverse,1,939089,0
4096,3,BA,B,inverse,2,540467,1
4096,3,BA,B,inverse,3,404962,1
4096,3,BA,B,inverse,4,597113,1
4096,3,BA,B,inverse,5,592506,1
4096,3,BA,B,inverse,6,876775,1
4096,3,BA,B,inverse,7,729201,1
4096,3,BA,B,mixed,0,670884,0
4096,3,BA,B,mixed,1,764996,0
4096,3,BA,B,mixed,2,623412,1
4096,3,BA,B,mixed,3,523311,1
4096,3,BA,B,mixed,4,479004,1
4096,3,BA,B,mixed,5,562791,1
4096,3,BA,B,mixed,6,453385,1
4096,3,BA,B,mixed,7,804796,1
4096,3,BA,B,point,0,11979,0
4096,3,BA,B,point,1,62785,0
4096,3,BA,B,point,2,5348,1
4096,3,BA,B,point,3,6259,1
4096,3,BA,B,point,4,5077,1
4096,3,BA,B,point,5,5878,1
4096,3,BA,B,point,6,4707,1
4096,3,BA,B,point,7,4848,1
4096,3,BA,B,redo,0,618965,0
4096,3,BA,B,redo,1,869063,0
4096,3,BA,B,redo,2,574764,1
4096,3,BA,B,redo,3,555248,1
4096,3,BA,B,redo,4,903275,1
4096,3,BA,B,redo,5,471082,1
4096,3,BA,B,redo,6,710463,1
4096,3,BA,B,redo,7,742581,1
4096,3,BA,B,reopen,0,1109737,1
4096,3,BA,B,retry,0,18247,0
4096,3,BA,B,retry,1,19329,0
4096,3,BA,B,retry,2,19649,1
4096,3,BA,B,retry,3,17927,1
4096,3,BA,B,retry,4,23014,1
4096,3,BA,B,retry,5,17577,1
4096,3,BA,B,retry,6,16996,1
4096,3,BA,B,retry,7,19129,1
4096,3,BA,B,seed,0,48880759,1
4096,3,BA,B,top,0,350890,0
4096,3,BA,B,top,1,366123,0
4096,3,BA,B,top,2,354876,1
4096,3,BA,B,top,3,344700,1
4096,3,BA,B,top,4,337670,1
4096,3,BA,B,top,5,329297,1
4096,3,BA,B,top,6,328156,1
4096,3,BA,B,top,7,332672,1
4096,3,BA,B,update,0,742141,0
4096,3,BA,B,update,1,724525,0
4096,3,BA,B,update,2,599766,1
4096,3,BA,B,update,3,599666,1
4096,3,BA,B,update,4,711004,1
4096,3,BA,B,update,5,454777,1
4096,3,BA,B,update,6,550993,1
4096,3,BA,B,update,7,952679,1
4096,3,BA,B,watch_init,0,484742,1
4096,3,BA,A,delete,0,1381758,0
4096,3,BA,A,delete,1,1499024,0
4096,3,BA,A,delete,2,1347957,1
4096,3,BA,A,delete,3,1055996,1
4096,3,BA,A,delete,4,1621930,1
4096,3,BA,A,delete,5,1736373,1
4096,3,BA,A,delete,6,1380120,1
4096,3,BA,A,delete,7,1317972,1
4096,3,BA,A,delta,33,43716,0
4096,3,BA,A,delta,34,23665,0
4096,3,BA,A,delta,35,49625,0
4096,3,BA,A,delta,36,26781,0
4096,3,BA,A,delta,37,27512,0
4096,3,BA,A,delta,38,28713,0
4096,3,BA,A,delta,39,27502,0
4096,3,BA,A,delta,40,24807,0
4096,3,BA,A,delta,41,36035,0
4096,3,BA,A,delta,42,26199,0
4096,3,BA,A,delta,43,27401,0
4096,3,BA,A,delta,44,28634,0
4096,3,BA,A,delta,45,26701,1
4096,3,BA,A,delta,46,25759,1
4096,3,BA,A,delta,47,34131,1
4096,3,BA,A,delta,48,25229,1
4096,3,BA,A,delta,49,27742,1
4096,3,BA,A,delta,50,27321,1
4096,3,BA,A,delta,51,26730,1
4096,3,BA,A,delta,52,24618,1
4096,3,BA,A,delta,53,33531,1
4096,3,BA,A,delta,54,25288,1
4096,3,BA,A,delta,55,26280,1
4096,3,BA,A,delta,56,28282,1
4096,3,BA,A,delta,57,27502,1
4096,3,BA,A,delta,58,26300,1
4096,3,BA,A,delta,59,36175,1
4096,3,BA,A,delta,60,27211,1
4096,3,BA,A,delta,61,28914,1
4096,3,BA,A,delta,62,27592,1
4096,3,BA,A,delta,63,28723,1
4096,3,BA,A,delta,64,27311,1
4096,3,BA,A,delta,65,37277,1
4096,3,BA,A,delta,66,26170,1
4096,3,BA,A,delta,67,26380,1
4096,3,BA,A,delta,68,29454,1
4096,3,BA,A,delta,69,27943,1
4096,3,BA,A,delta,70,25799,1
4096,3,BA,A,delta,71,35013,1
4096,3,BA,A,delta,72,27041,1
4096,3,BA,A,delta,73,26470,1
4096,3,BA,A,delta,74,26781,1
4096,3,BA,A,delta,75,27591,1
4096,3,BA,A,delta,76,24326,1
4096,3,BA,A,delta,77,35394,1
4096,3,BA,A,delta,78,25659,1
4096,3,BA,A,delta,79,28183,1
4096,3,BA,A,delta,80,27952,1
4096,3,BA,A,filter,0,387876,0
4096,3,BA,A,filter,1,408066,0
4096,3,BA,A,filter,2,405373,1
4096,3,BA,A,filter,3,377370,1
4096,3,BA,A,filter,4,355657,1
4096,3,BA,A,filter,5,391702,1
4096,3,BA,A,filter,6,375758,1
4096,3,BA,A,filter,7,366183,1
4096,3,BA,A,history,0,751044,1
4096,3,BA,A,history_point,0,505113,1
4096,3,BA,A,insert,0,1402419,0
4096,3,BA,A,insert,1,1655201,0
4096,3,BA,A,insert,2,1524584,1
4096,3,BA,A,insert,3,1455168,1
4096,3,BA,A,insert,4,1535540,1
4096,3,BA,A,insert,5,1493596,1
4096,3,BA,A,insert,6,1451212,1
4096,3,BA,A,insert,7,1399264,1
4096,3,BA,A,inverse,0,1472694,0
4096,3,BA,A,inverse,1,1471613,0
4096,3,BA,A,inverse,2,1540818,1
4096,3,BA,A,inverse,3,1452415,1
4096,3,BA,A,inverse,4,1727470,1
4096,3,BA,A,inverse,5,1499846,1
4096,3,BA,A,inverse,6,1518624,1
4096,3,BA,A,inverse,7,1793880,1
4096,3,BA,A,mixed,0,1377982,0
4096,3,BA,A,mixed,1,1698706,0
4096,3,BA,A,mixed,2,1454117,1
4096,3,BA,A,mixed,3,1233264,1
4096,3,BA,A,mixed,4,1611845,1
4096,3,BA,A,mixed,5,2078430,1
4096,3,BA,A,mixed,6,1482730,1
4096,3,BA,A,mixed,7,1932555,1
4096,3,BA,A,point,0,23566,0
4096,3,BA,A,point,1,28723,0
4096,3,BA,A,point,2,28883,1
4096,3,BA,A,point,3,46029,1
4096,3,BA,A,point,4,26370,1
4096,3,BA,A,point,5,35153,1
4096,3,BA,A,point,6,32069,1
4096,3,BA,A,point,7,28162,1
4096,3,BA,A,redo,0,1618505,0
4096,3,BA,A,redo,1,2019561,0
4096,3,BA,A,redo,2,1417662,1
4096,3,BA,A,redo,3,1721070,1
4096,3,BA,A,redo,4,1221555,1
4096,3,BA,A,redo,5,2256585,1
4096,3,BA,A,redo,6,1679092,1
4096,3,BA,A,redo,7,1515465,1
4096,3,BA,A,reopen,0,30965052,1
4096,3,BA,A,retry,0,25388,0
4096,3,BA,A,retry,1,27522,0
4096,3,BA,A,retry,2,26581,1
4096,3,BA,A,retry,3,25649,1
4096,3,BA,A,retry,4,27131,1
4096,3,BA,A,retry,5,26780,1
4096,3,BA,A,retry,6,25538,1
4096,3,BA,A,retry,7,25699,1
4096,3,BA,A,seed,0,111643481,1
4096,3,BA,A,top,0,289087,0
4096,3,BA,A,top,1,305171,0
4096,3,BA,A,top,2,312733,1
4096,3,BA,A,top,3,294765,1
4096,3,BA,A,top,4,370400,1
4096,3,BA,A,top,5,376218,1
4096,3,BA,A,top,6,321005,1
4096,3,BA,A,top,7,326263,1
4096,3,BA,A,update,0,1437943,0
4096,3,BA,A,update,1,1616622,0
4096,3,BA,A,update,2,1557463,1
4096,3,BA,A,update,3,1157729,1
4096,3,BA,A,update,4,1482890,1
4096,3,BA,A,update,5,1404212,1
4096,3,BA,A,update,6,1311331,1
4096,3,BA,A,update,7,1196738,1
4096,3,BA,A,watch_init,0,2438003,1
```
### c1706-sqlite/gamma
```csv
run,op,cycle,ns
n4096-p0-cfmd,seed,-1,387095089
n4096-p0-cfmd,join,0,10430829
n4096-p0-cfmd,anti,0,1897747
n4096-p0-cfmd,mixed,0,2891959
n4096-p0-cfmd,join,1,3506227
n4096-p0-cfmd,anti,1,1612325
n4096-p0-cfmd,mixed,1,1737405
n4096-p0-cfmd,join,2,3410293
n4096-p0-cfmd,anti,2,1568149
n4096-p0-cfmd,mixed,2,1766749
n4096-p0-cfmd,join,3,3450453
n4096-p0-cfmd,anti,3,1593197
n4096-p0-cfmd,mixed,3,1842774
n4096-p0-cfmd,join,4,4000674
n4096-p0-cfmd,anti,4,1555700
n4096-p0-cfmd,mixed,4,1406565
n4096-p0-cfmd,join,5,3290521
n4096-p0-cfmd,anti,5,1634049
n4096-p0-cfmd,mixed,5,1636292
n4096-p0-cfmd,join,6,3347307
n4096-p0-cfmd,anti,6,1559596
n4096-p0-cfmd,mixed,6,1662772
n4096-p0-cfmd,join,7,3408159
n4096-p0-cfmd,anti,7,1531594
n4096-p0-cfmd,mixed,7,1460086
n4096-p0-cfmd,reopen,-1,23733877
n4096-p0-cfmd,left,-1,614729
n4096-p0-cfmd,right,-1,253323
n4096-p0-cfmd,final_join,-1,3409251
n4096-p0-cfmd,final_anti,-1,1580488
n4096-p0-cfmd,history_admit,-1,143447
n4096-p0-cfmd,history_left,-1,716873
n4096-p0-cfmd,history_right,-1,257349
n4096-p0-cfmd,history_join,-1,3814844
n4096-p0-cfmd,history_anti,-1,1689372
n4096-p0-cfmd,receipts,-1,32569
n4096-p0-sqlite,seed,-1,63545204
n4096-p0-sqlite,join,0,2465094
n4096-p0-sqlite,anti,0,1197169
n4096-p0-sqlite,mixed,0,813549
n4096-p0-sqlite,join,1,2291472
n4096-p0-sqlite,anti,1,1187244
n4096-p0-sqlite,mixed,1,1021803
n4096-p0-sqlite,join,2,2143629
n4096-p0-sqlite,anti,2,1225672
n4096-p0-sqlite,mixed,2,805888
n4096-p0-sqlite,join,3,2191501
n4096-p0-sqlite,anti,3,1256168
n4096-p0-sqlite,mixed,3,1104479
n4096-p0-sqlite,join,4,2325233
n4096-p0-sqlite,anti,4,1392735
n4096-p0-sqlite,mixed,4,1004788
n4096-p0-sqlite,join,5,2203750
n4096-p0-sqlite,anti,5,1247625
n4096-p0-sqlite,mixed,5,737154
n4096-p0-sqlite,join,6,2179683
n4096-p0-sqlite,anti,6,1187704
n4096-p0-sqlite,mixed,6,694820
n4096-p0-sqlite,join,7,2143709
n4096-p0-sqlite,anti,7,1170619
n4096-p0-sqlite,mixed,7,808491
n4096-p0-sqlite,reopen,-1,1299864
n4096-p0-sqlite,left,-1,548388
n4096-p0-sqlite,right,-1,179091
n4096-p0-sqlite,final_join,-1,2199703
n4096-p0-sqlite,final_anti,-1,1200374
n4096-p0-sqlite,history_admit,-1,3663144
n4096-p0-sqlite,history_left,-1,1045930
n4096-p0-sqlite,history_right,-1,331091
n4096-p0-sqlite,history_join,-1,2211802
n4096-p0-sqlite,history_anti,-1,1183127
n4096-p0-sqlite,receipts,-1,20821
n4096-p1-cfmd,seed,-1,88170024
n4096-p1-cfmd,join,0,4509838
n4096-p1-cfmd,anti,0,1867836
n4096-p1-cfmd,mixed,0,2388415
n4096-p1-cfmd,join,1,5042786
n4096-p1-cfmd,anti,1,1661555
n4096-p1-cfmd,mixed,1,1781005
n4096-p1-cfmd,join,2,3451633
n4096-p1-cfmd,anti,2,1591749
n4096-p1-cfmd,mixed,2,2033551
n4096-p1-cfmd,join,3,3681069
n4096-p1-cfmd,anti,3,1559360
n4096-p1-cfmd,mixed,3,1899172
n4096-p1-cfmd,join,4,3665575
n4096-p1-cfmd,anti,4,1571739
n4096-p1-cfmd,mixed,4,2085463
n4096-p1-cfmd,join,5,3843704
n4096-p1-cfmd,anti,5,1714224
n4096-p1-cfmd,mixed,5,2443083
n4096-p1-cfmd,join,6,3765987
n4096-p1-cfmd,anti,6,2302401
n4096-p1-cfmd,mixed,6,1819593
n4096-p1-cfmd,join,7,4558125
n4096-p1-cfmd,anti,7,1925202
n4096-p1-cfmd,mixed,7,1707293
n4096-p1-cfmd,reopen,-1,27031021
n4096-p1-cfmd,left,-1,633235
n4096-p1-cfmd,right,-1,215535
n4096-p1-cfmd,final_join,-1,3682832
n4096-p1-cfmd,final_anti,-1,1554503
n4096-p1-cfmd,history_admit,-1,163016
n4096-p1-cfmd,history_left,-1,769681
n4096-p1-cfmd,history_right,-1,265760
n4096-p1-cfmd,history_join,-1,3472444
n4096-p1-cfmd,history_anti,-1,1735466
n4096-p1-cfmd,receipts,-1,31207
n4096-p1-sqlite,seed,-1,67823382
n4096-p1-sqlite,join,0,2766940
n4096-p1-sqlite,anti,0,1190819
n4096-p1-sqlite,mixed,0,1002224
n4096-p1-sqlite,join,1,2267285
n4096-p1-sqlite,anti,1,1290380
n4096-p1-sqlite,mixed,1,1101559
n4096-p1-sqlite,join,2,2226724
n4096-p1-sqlite,anti,2,1302628
n4096-p1-sqlite,mixed,2,890320
n4096-p1-sqlite,join,3,2068135
n4096-p1-sqlite,anti,3,1158150
n4096-p1-sqlite,mixed,3,907326
n4096-p1-sqlite,join,4,2259975
n4096-p1-sqlite,anti,4,1301386
n4096-p1-sqlite,mixed,4,781540
n4096-p1-sqlite,join,5,2210870
n4096-p1-sqlite,anti,5,1233884
n4096-p1-sqlite,mixed,5,813359
n4096-p1-sqlite,join,6,2479646
n4096-p1-sqlite,anti,6,1248272
n4096-p1-sqlite,mixed,6,819605
n4096-p1-sqlite,join,7,2128228
n4096-p1-sqlite,anti,7,1250936
n4096-p1-sqlite,mixed,7,792114
n4096-p1-sqlite,reopen,-1,1666191
n4096-p1-sqlite,left,-1,561987
n4096-p1-sqlite,right,-1,240923
n4096-p1-sqlite,final_join,-1,2240387
n4096-p1-sqlite,final_anti,-1,1202442
n4096-p1-sqlite,history_admit,-1,3865296
n4096-p1-sqlite,history_left,-1,1254291
n4096-p1-sqlite,history_right,-1,387314
n4096-p1-sqlite,history_join,-1,2160987
n4096-p1-sqlite,history_anti,-1,1299499
n4096-p1-sqlite,receipts,-1,43756
n4096-p2-cfmd,seed,-1,77920841
n4096-p2-cfmd,join,0,4826916
n4096-p2-cfmd,anti,0,1956079
n4096-p2-cfmd,mixed,0,1928367
n4096-p2-cfmd,join,1,4203697
n4096-p2-cfmd,anti,1,2267028
n4096-p2-cfmd,mixed,1,2073986
n4096-p2-cfmd,join,2,6251102
n4096-p2-cfmd,anti,2,1863259
n4096-p2-cfmd,mixed,2,1910360
n4096-p2-cfmd,join,3,3639266
n4096-p2-cfmd,anti,3,1888837
n4096-p2-cfmd,mixed,3,2068308
n4096-p2-cfmd,join,4,4663509
n4096-p2-cfmd,anti,4,2210321
n4096-p2-cfmd,mixed,4,2158964
n4096-p2-cfmd,join,5,4087933
n4096-p2-cfmd,anti,5,1678480
n4096-p2-cfmd,mixed,5,1417828
n4096-p2-cfmd,join,6,4072409
n4096-p2-cfmd,anti,6,1834646
n4096-p2-cfmd,mixed,6,1990370
n4096-p2-cfmd,join,7,3949093
n4096-p2-cfmd,anti,7,1668265
n4096-p2-cfmd,mixed,7,1540612
n4096-p2-cfmd,reopen,-1,22998758
n4096-p2-cfmd,left,-1,570259
n4096-p2-cfmd,right,-1,231018
n4096-p2-cfmd,final_join,-1,4239760
n4096-p2-cfmd,final_anti,-1,1568544
n4096-p2-cfmd,history_admit,-1,140032
n4096-p2-cfmd,history_left,-1,711393
n4096-p2-cfmd,history_right,-1,271339
n4096-p2-cfmd,history_join,-1,3571804
n4096-p2-cfmd,history_anti,-1,2016590
n4096-p2-cfmd,receipts,-1,38739
n4096-p2-sqlite,seed,-1,64446633
n4096-p2-sqlite,join,0,2431335
n4096-p2-sqlite,anti,0,1195482
n4096-p2-sqlite,mixed,0,908249
n4096-p2-sqlite,join,1,2277914
n4096-p2-sqlite,anti,1,1203233
n4096-p2-sqlite,mixed,1,922891
n4096-p2-sqlite,join,2,2134657
n4096-p2-sqlite,anti,2,1402454
n4096-p2-sqlite,mixed,2,1085887
n4096-p2-sqlite,join,3,2155759
n4096-p2-sqlite,anti,3,1184836
n4096-p2-sqlite,mixed,3,924183
n4096-p2-sqlite,join,4,2083010
n4096-p2-sqlite,anti,4,1722897
n4096-p2-sqlite,mixed,4,1115532
n4096-p2-sqlite,join,5,2199645
n4096-p2-sqlite,anti,5,1223935
n4096-p2-sqlite,mixed,5,942811
n4096-p2-sqlite,join,6,2078924
n4096-p2-sqlite,anti,6,1249403
n4096-p2-sqlite,mixed,6,1098986
n4096-p2-sqlite,join,7,2420859
n4096-p2-sqlite,anti,7,1194601
n4096-p2-sqlite,mixed,7,1148401
n4096-p2-sqlite,reopen,-1,1300901
n4096-p2-sqlite,left,-1,535547
n4096-p2-sqlite,right,-1,194303
n4096-p2-sqlite,final_join,-1,2171343
n4096-p2-sqlite,final_anti,-1,1178627
n4096-p2-sqlite,history_admit,-1,3789061
n4096-p2-sqlite,history_left,-1,936562
n4096-p2-sqlite,history_right,-1,337919
n4096-p2-sqlite,history_join,-1,2179356
n4096-p2-sqlite,history_anti,-1,1223624
n4096-p2-sqlite,receipts,-1,18398
n4096-p3-cfmd,seed,-1,109031209
n4096-p3-cfmd,join,0,6353047
n4096-p3-cfmd,anti,0,1882748
n4096-p3-cfmd,mixed,0,2150808
n4096-p3-cfmd,join,1,4786254
n4096-p3-cfmd,anti,1,2707951
n4096-p3-cfmd,mixed,1,1598008
n4096-p3-cfmd,join,2,4285170
n4096-p3-cfmd,anti,2,1793594
n4096-p3-cfmd,mixed,2,1880343
n4096-p3-cfmd,join,3,3602299
n4096-p3-cfmd,anti,3,1658109
n4096-p3-cfmd,mixed,3,2052995
n4096-p3-cfmd,join,4,4450648
n4096-p3-cfmd,anti,4,1913114
n4096-p3-cfmd,mixed,4,1705241
n4096-p3-cfmd,join,5,3947170
n4096-p3-cfmd,anti,5,2330583
n4096-p3-cfmd,mixed,5,2426087
n4096-p3-cfmd,join,6,4203526
n4096-p3-cfmd,anti,6,1769728
n4096-p3-cfmd,mixed,6,2326677
n4096-p3-cfmd,join,7,3664815
n4096-p3-cfmd,anti,7,2273096
n4096-p3-cfmd,mixed,7,1486170
n4096-p3-cfmd,reopen,-1,25888332
n4096-p3-cfmd,left,-1,886597
n4096-p3-cfmd,right,-1,301224
n4096-p3-cfmd,final_join,-1,3915482
n4096-p3-cfmd,final_anti,-1,1574223
n4096-p3-cfmd,history_admit,-1,118289
n4096-p3-cfmd,history_left,-1,731342
n4096-p3-cfmd,history_right,-1,274564
n4096-p3-cfmd,history_join,-1,4269075
n4096-p3-cfmd,history_anti,-1,1865031
n4096-p3-cfmd,receipts,-1,38288
n4096-p3-sqlite,seed,-1,67007574
n4096-p3-sqlite,join,0,2724808
n4096-p3-sqlite,anti,0,1721094
n4096-p3-sqlite,mixed,0,2138954
n4096-p3-sqlite,join,1,3765907
n4096-p3-sqlite,anti,1,2517735
n4096-p3-sqlite,mixed,1,1840003
n4096-p3-sqlite,join,2,3475088
n4096-p3-sqlite,anti,2,1785962
n4096-p3-sqlite,mixed,2,1121750
n4096-p3-sqlite,join,3,2917128
n4096-p3-sqlite,anti,3,1684759
n4096-p3-sqlite,mixed,3,1491909
n4096-p3-sqlite,join,4,14328157
n4096-p3-sqlite,anti,4,6599598
n4096-p3-sqlite,mixed,4,4168012
n4096-p3-sqlite,join,5,4784111
n4096-p3-sqlite,anti,5,1821145
n4096-p3-sqlite,mixed,5,1797645
n4096-p3-sqlite,join,6,2447690
n4096-p3-sqlite,anti,6,1622055
n4096-p3-sqlite,mixed,6,1671775
n4096-p3-sqlite,join,7,2485216
n4096-p3-sqlite,anti,7,1752722
n4096-p3-sqlite,mixed,7,1744008
n4096-p3-sqlite,reopen,-1,22372013
n4096-p3-sqlite,left,-1,1548614
n4096-p3-sqlite,right,-1,407053
n4096-p3-sqlite,final_join,-1,3137109
n4096-p3-sqlite,final_anti,-1,1695486
n4096-p3-sqlite,history_admit,-1,6551085
n4096-p3-sqlite,history_left,-1,3756923
n4096-p3-sqlite,history_right,-1,687286
n4096-p3-sqlite,history_join,-1,3314987
n4096-p3-sqlite,history_anti,-1,1870590
n4096-p3-sqlite,receipts,-1,239131
```
### c1706-previous/scalar
SHA256 9e78d8b3526603b8e41fbd01a1f7670cda286bb81228d9d99b206fbc04c5abae
```csv
n,pair,order,engine,op,cycle,ns,included
4096,0,AB,A,delete,0,1158176,0
4096,0,AB,A,delete,1,1443345,0
4096,0,AB,A,delete,2,1214480,1
4096,0,AB,A,delete,3,1281682,1
4096,0,AB,A,delete,4,1251336,1
4096,0,AB,A,delete,5,1283425,1
4096,0,AB,A,delete,6,1327921,1
4096,0,AB,A,delete,7,1455720,1
4096,0,AB,A,delta,33,43375,0
4096,0,AB,A,delta,34,24497,0
4096,0,AB,A,delta,35,34452,0
4096,0,AB,A,delta,36,24908,0
4096,0,AB,A,delta,37,27251,0
4096,0,AB,A,delta,38,26941,0
4096,0,AB,A,delta,39,33611,0
4096,0,AB,A,delta,40,29063,0
4096,0,AB,A,delta,41,40931,0
4096,0,AB,A,delta,42,31538,0
4096,0,AB,A,delta,43,31557,0
4096,0,AB,A,delta,44,27582,0
4096,0,AB,A,delta,45,28613,1
4096,0,AB,A,delta,46,27441,1
4096,0,AB,A,delta,47,36044,1
4096,0,AB,A,delta,48,26630,1
4096,0,AB,A,delta,49,29675,1
4096,0,AB,A,delta,50,29945,1
4096,0,AB,A,delta,51,27311,1
4096,0,AB,A,delta,52,27081,1
4096,0,AB,A,delta,53,36485,1
4096,0,AB,A,delta,54,27721,1
4096,0,AB,A,delta,55,27631,1
4096,0,AB,A,delta,56,26740,1
4096,0,AB,A,delta,57,28023,1
4096,0,AB,A,delta,58,25008,1
4096,0,AB,A,delta,59,36966,1
4096,0,AB,A,delta,60,26741,1
4096,0,AB,A,delta,61,29244,1
4096,0,AB,A,delta,62,27662,1
4096,0,AB,A,delta,63,27030,1
4096,0,AB,A,delta,64,25027,1
4096,0,AB,A,delta,65,35894,1
4096,0,AB,A,delta,66,26890,1
4096,0,AB,A,delta,67,25318,1
4096,0,AB,A,delta,68,26640,1
4096,0,AB,A,delta,69,51097,1
4096,0,AB,A,delta,70,26500,1
4096,0,AB,A,delta,71,32990,1
4096,0,AB,A,delta,72,25288,1
4096,0,AB,A,delta,73,25398,1
4096,0,AB,A,delta,74,25308,1
4096,0,AB,A,delta,75,26751,1
4096,0,AB,A,delta,76,25057,1
4096,0,AB,A,delta,77,110346,1
4096,0,AB,A,delta,78,25930,1
4096,0,AB,A,delta,79,26109,1
4096,0,AB,A,delta,80,26370,1
4096,0,AB,A,filter,0,350458,0
4096,0,AB,A,filter,1,357028,0
4096,0,AB,A,filter,2,392832,1
4096,0,AB,A,filter,3,526563,1
4096,0,AB,A,filter,4,378110,1
4096,0,AB,A,filter,5,404610,1
4096,0,AB,A,filter,6,374495,1
4096,0,AB,A,filter,7,432132,1
4096,0,AB,A,history,0,636089,1
4096,0,AB,A,history_point,0,405882,1
4096,0,AB,A,insert,0,1351707,0
4096,0,AB,A,insert,1,1314922,0
4096,0,AB,A,insert,2,1556126,1
4096,0,AB,A,insert,3,1429094,1
4096,0,AB,A,insert,4,1369204,1
4096,0,AB,A,insert,5,1406260,1
4096,0,AB,A,insert,6,1873719,1
4096,0,AB,A,insert,7,1361803,1
4096,0,AB,A,inverse,0,1237246,0
4096,0,AB,A,inverse,1,1548104,0
4096,0,AB,A,inverse,2,1674074,1
4096,0,AB,A,inverse,3,1302773,1
4096,0,AB,A,inverse,4,1511338,1
4096,0,AB,A,inverse,5,1241622,1
4096,0,AB,A,inverse,6,1270275,1
4096,0,AB,A,inverse,7,1425939,1
4096,0,AB,A,mixed,0,1414422,0
4096,0,AB,A,mixed,1,1505519,0
4096,0,AB,A,mixed,2,1574914,1
4096,0,AB,A,mixed,3,1337937,1
4096,0,AB,A,mixed,4,1493421,1
4096,0,AB,A,mixed,5,1467702,1
4096,0,AB,A,mixed,6,1401533,1
4096,0,AB,A,mixed,7,1554684,1
4096,0,AB,A,point,0,25198,0
4096,0,AB,A,point,1,25178,0
4096,0,AB,A,point,2,19660,1
4096,0,AB,A,point,3,28493,1
4096,0,AB,A,point,4,35384,1
4096,0,AB,A,point,5,30115,1
4096,0,AB,A,point,6,28924,1
4096,0,AB,A,point,7,27492,1
4096,0,AB,A,redo,0,1378168,0
4096,0,AB,A,redo,1,1501959,0
4096,0,AB,A,redo,2,2044111,1
4096,0,AB,A,redo,3,1274070,1
4096,0,AB,A,redo,4,1357165,1
4096,0,AB,A,redo,5,1573061,1
4096,0,AB,A,redo,6,1235873,1
4096,0,AB,A,redo,7,1393340,1
4096,0,AB,A,reopen,0,30532413,1
4096,0,AB,A,retry,0,26470,0
4096,0,AB,A,retry,1,29344,0
4096,0,AB,A,retry,2,28814,1
4096,0,AB,A,retry,3,29876,1
4096,0,AB,A,retry,4,27651,1
4096,0,AB,A,retry,5,27231,1
4096,0,AB,A,retry,6,27502,1
4096,0,AB,A,retry,7,25718,1
4096,0,AB,A,seed,0,111680748,1
4096,0,AB,A,top,0,312071,0
4096,0,AB,A,top,1,329437,0
4096,0,AB,A,top,2,333182,1
4096,0,AB,A,top,3,347744,1
4096,0,AB,A,top,4,543779,1
4096,0,AB,A,top,5,341915,1
4096,0,AB,A,top,6,309356,1
4096,0,AB,A,top,7,317057,1
4096,0,AB,A,update,0,1263004,0
4096,0,AB,A,update,1,1452690,0
4096,0,AB,A,update,2,1763919,1
4096,0,AB,A,update,3,1453191,1
4096,0,AB,A,update,4,1315993,1
4096,0,AB,A,update,5,1196934,1
4096,0,AB,A,update,6,1613001,1
4096,0,AB,A,update,7,1102201,1
4096,0,AB,A,watch_init,0,2597705,1
4096,0,AB,B,delete,0,1330696,0
4096,0,AB,B,delete,1,1922488,0
4096,0,AB,B,delete,2,1719201,1
4096,0,AB,B,delete,3,1260830,1
4096,0,AB,B,delete,4,1109082,1
4096,0,AB,B,delete,5,1132007,1
4096,0,AB,B,delete,6,1479860,1
4096,0,AB,B,delete,7,1107089,1
4096,0,AB,B,delta,33,77027,0
4096,0,AB,B,delta,34,26489,0
4096,0,AB,B,delta,35,37677,0
4096,0,AB,B,delta,36,30536,0
4096,0,AB,B,delta,37,30236,0
4096,0,AB,B,delta,38,28072,0
4096,0,AB,B,delta,39,30466,0
4096,0,AB,B,delta,40,26721,0
4096,0,AB,B,delta,41,36836,0
4096,0,AB,B,delta,42,27491,0
4096,0,AB,B,delta,43,28192,0
4096,0,AB,B,delta,44,26580,0
4096,0,AB,B,delta,45,63696,1
4096,0,AB,B,delta,46,26880,1
4096,0,AB,B,delta,47,37086,1
4096,0,AB,B,delta,48,25678,1
4096,0,AB,B,delta,49,32028,1
4096,0,AB,B,delta,50,30646,1
4096,0,AB,B,delta,51,30055,1
4096,0,AB,B,delta,52,28923,1
4096,0,AB,B,delta,53,36686,1
4096,0,AB,B,delta,54,25759,1
4096,0,AB,B,delta,55,28162,1
4096,0,AB,B,delta,56,27191,1
4096,0,AB,B,delta,57,26339,1
4096,0,AB,B,delta,58,26049,1
4096,0,AB,B,delta,59,34021,1
4096,0,AB,B,delta,60,24928,1
4096,0,AB,B,delta,61,26941,1
4096,0,AB,B,delta,62,25548,1
4096,0,AB,B,delta,63,27111,1
4096,0,AB,B,delta,64,26289,1
4096,0,AB,B,delta,65,33771,1
4096,0,AB,B,delta,66,25348,1
4096,0,AB,B,delta,67,27552,1
4096,0,AB,B,delta,68,26469,1
4096,0,AB,B,delta,69,27251,1
4096,0,AB,B,delta,70,24307,1
4096,0,AB,B,delta,71,36115,1
4096,0,AB,B,delta,72,25238,1
4096,0,AB,B,delta,73,26149,1
4096,0,AB,B,delta,74,45649,1
4096,0,AB,B,delta,75,85108,1
4096,0,AB,B,delta,76,26851,1
4096,0,AB,B,delta,77,57587,1
4096,0,AB,B,delta,78,24758,1
4096,0,AB,B,delta,79,26550,1
4096,0,AB,B,delta,80,25970,1
4096,0,AB,B,filter,0,1400946,0
4096,0,AB,B,filter,1,390008,0
4096,0,AB,B,filter,2,543539,1
4096,0,AB,B,filter,3,464681,1
4096,0,AB,B,filter,4,411080,1
4096,0,AB,B,filter,5,368806,1
4096,0,AB,B,filter,6,400434,1
4096,0,AB,B,filter,7,404360,1
4096,0,AB,B,history,0,729740,1
4096,0,AB,B,history_point,0,302867,1
4096,0,AB,B,insert,0,1657037,0
4096,0,AB,B,insert,1,1738220,0
4096,0,AB,B,insert,2,1490927,1
4096,0,AB,B,insert,3,1637779,1
4096,0,AB,B,insert,4,1222202,1
4096,0,AB,B,insert,5,1110103,1
4096,0,AB,B,insert,6,1367822,1
4096,0,AB,B,insert,7,1574087,1
4096,0,AB,B,inverse,0,1833925,0
4096,0,AB,B,inverse,1,1417937,0
4096,0,AB,B,inverse,2,1604294,1
4096,0,AB,B,inverse,3,1566406,1
4096,0,AB,B,inverse,4,1345568,1
4096,0,AB,B,inverse,5,1462900,1
4096,0,AB,B,inverse,6,1395033,1
4096,0,AB,B,inverse,7,1622826,1
4096,0,AB,B,mixed,0,1509370,0
4096,0,AB,B,mixed,1,1880485,0
4096,0,AB,B,mixed,2,1760784,1
4096,0,AB,B,mixed,3,1882789,1
4096,0,AB,B,mixed,4,1278778,1
4096,0,AB,B,mixed,5,1230044,1
4096,0,AB,B,mixed,6,1878571,1
4096,0,AB,B,mixed,7,1266039,1
4096,0,AB,B,point,0,26500,0
4096,0,AB,B,point,1,28383,0
4096,0,AB,B,point,2,95504,1
4096,0,AB,B,point,3,34262,1
4096,0,AB,B,point,4,29555,1
4096,0,AB,B,point,5,26851,1
4096,0,AB,B,point,6,28763,1
4096,0,AB,B,point,7,30326,1
4096,0,AB,B,redo,0,1479099,0
4096,0,AB,B,redo,1,1571940,0
4096,0,AB,B,redo,2,1644548,1
4096,0,AB,B,redo,3,1314757,1
4096,0,AB,B,redo,4,1158476,1
4096,0,AB,B,redo,5,1252318,1
4096,0,AB,B,redo,6,1622756,1
4096,0,AB,B,redo,7,1385057,1
4096,0,AB,B,reopen,0,39342093,1
4096,0,AB,B,retry,0,27511,0
4096,0,AB,B,retry,1,29234,0
4096,0,AB,B,retry,2,45188,1
4096,0,AB,B,retry,3,89415,1
4096,0,AB,B,retry,4,28192,1
4096,0,AB,B,retry,5,27252,1
4096,0,AB,B,retry,6,25469,1
4096,0,AB,B,retry,7,27872,1
4096,0,AB,B,seed,0,108929671,1
4096,0,AB,B,top,0,330328,0
4096,0,AB,B,top,1,537190,0
4096,0,AB,B,top,2,331900,1
4096,0,AB,B,top,3,485812,1
4096,0,AB,B,top,4,405862,1
4096,0,AB,B,top,5,338450,1
4096,0,AB,B,top,6,352792,1
4096,0,AB,B,top,7,414404,1
4096,0,AB,B,update,0,1429715,0
4096,0,AB,B,update,1,1370285,0
4096,0,AB,B,update,2,1435343,1
4096,0,AB,B,update,3,1359599,1
4096,0,AB,B,update,4,1265628,1
4096,0,AB,B,update,5,1355192,1
4096,0,AB,B,update,6,1284707,1
4096,0,AB,B,update,7,2577805,1
4096,0,AB,B,watch_init,0,2325546,1
4096,1,BA,B,delete,0,1425369,0
4096,1,BA,B,delete,1,1498409,0
4096,1,BA,B,delete,2,1536256,1
4096,1,BA,B,delete,3,1260821,1
4096,1,BA,B,delete,4,1482444,1
4096,1,BA,B,delete,5,1419635,1
4096,1,BA,B,delete,6,1292669,1
4096,1,BA,B,delete,7,1225918,1
4096,1,BA,B,delta,33,50266,0
4096,1,BA,B,delta,34,23495,0
4096,1,BA,B,delta,35,69896,0
4096,1,BA,B,delta,36,25979,0
4096,1,BA,B,delta,37,26530,0
4096,1,BA,B,delta,38,29234,0
4096,1,BA,B,delta,39,33981,0
4096,1,BA,B,delta,40,29014,0
4096,1,BA,B,delta,41,39269,0
4096,1,BA,B,delta,42,62924,0
4096,1,BA,B,delta,43,27451,0
4096,1,BA,B,delta,44,32769,0
4096,1,BA,B,delta,45,29565,1
4096,1,BA,B,delta,46,57306,1
4096,1,BA,B,delta,47,42504,1
4096,1,BA,B,delta,48,27642,1
4096,1,BA,B,delta,49,71238,1
4096,1,BA,B,delta,50,27622,1
4096,1,BA,B,delta,51,26460,1
4096,1,BA,B,delta,52,25869,1
4096,1,BA,B,delta,53,44587,1
4096,1,BA,B,delta,54,27341,1
4096,1,BA,B,delta,55,27161,1
4096,1,BA,B,delta,56,26089,1
4096,1,BA,B,delta,57,27081,1
4096,1,BA,B,delta,58,25348,1
4096,1,BA,B,delta,59,38618,1
4096,1,BA,B,delta,60,27040,1
4096,1,BA,B,delta,61,27021,1
4096,1,BA,B,delta,62,29004,1
4096,1,BA,B,delta,63,28133,1
4096,1,BA,B,delta,64,25248,1
4096,1,BA,B,delta,65,34552,1
4096,1,BA,B,delta,66,25639,1
4096,1,BA,B,delta,67,26890,1
4096,1,BA,B,delta,68,27321,1
4096,1,BA,B,delta,69,25398,1
4096,1,BA,B,delta,70,27171,1
4096,1,BA,B,delta,71,34402,1
4096,1,BA,B,delta,72,24157,1
4096,1,BA,B,delta,73,25859,1
4096,1,BA,B,delta,74,25178,1
4096,1,BA,B,delta,75,27331,1
4096,1,BA,B,delta,76,26259,1
4096,1,BA,B,delta,77,36816,1
4096,1,BA,B,delta,78,66039,1
4096,1,BA,B,delta,79,25538,1
4096,1,BA,B,delta,80,25668,1
4096,1,BA,B,filter,0,382527,0
4096,1,BA,B,filter,1,391070,0
4096,1,BA,B,filter,2,499352,1
4096,1,BA,B,filter,3,476388,1
4096,1,BA,B,filter,4,428826,1
4096,1,BA,B,filter,5,424801,1
4096,1,BA,B,filter,6,371490,1
4096,1,BA,B,filter,7,380504,1
4096,1,BA,B,history,0,865995,1
4096,1,BA,B,history_point,0,318360,1
4096,1,BA,B,insert,0,2713806,0
4096,1,BA,B,insert,1,2532462,0
4096,1,BA,B,insert,2,1573812,1
4096,1,BA,B,insert,3,1303836,1
4096,1,BA,B,insert,4,1395433,1
4096,1,BA,B,insert,5,1410451,1
4096,1,BA,B,insert,6,1326600,1
4096,1,BA,B,insert,7,1586591,1
4096,1,BA,B,inverse,0,1203665,0
4096,1,BA,B,inverse,1,1557563,0
4096,1,BA,B,inverse,2,1761876,1
4096,1,BA,B,inverse,3,1493602,1
4096,1,BA,B,inverse,4,1870184,1
4096,1,BA,B,inverse,5,1410426,1
4096,1,BA,B,inverse,6,1704058,1
4096,1,BA,B,inverse,7,1202182,1
4096,1,BA,B,mixed,0,1548515,0
4096,1,BA,B,mixed,1,1867290,0
4096,1,BA,B,mixed,2,2635443,1
4096,1,BA,B,mixed,3,1471157,1
4096,1,BA,B,mixed,4,2032369,1
4096,1,BA,B,mixed,5,2039789,1
4096,1,BA,B,mixed,6,1445739,1
4096,1,BA,B,mixed,7,1732722,1
4096,1,BA,B,point,0,28793,0
4096,1,BA,B,point,1,34282,0
4096,1,BA,B,point,2,38909,1
4096,1,BA,B,point,3,27842,1
4096,1,BA,B,point,4,28022,1
4096,1,BA,B,point,5,30847,1
4096,1,BA,B,point,6,27922,1
4096,1,BA,B,point,7,29986,1
4096,1,BA,B,redo,0,1305629,0
4096,1,BA,B,redo,1,1743388,0
4096,1,BA,B,redo,2,1467893,1
4096,1,BA,B,redo,3,1204396,1
4096,1,BA,B,redo,4,1491273,1
4096,1,BA,B,redo,5,1462230,1
4096,1,BA,B,redo,6,1466660,1
4096,1,BA,B,redo,7,1509495,1
4096,1,BA,B,reopen,0,45538804,1
4096,1,BA,B,retry,0,28764,0
4096,1,BA,B,retry,1,30246,0
4096,1,BA,B,retry,2,34432,1
4096,1,BA,B,retry,3,28103,1
4096,1,BA,B,retry,4,45699,1
4096,1,BA,B,retry,5,26350,1
4096,1,BA,B,retry,6,26540,1
4096,1,BA,B,retry,7,29825,1
4096,1,BA,B,seed,0,114966841,1
4096,1,BA,B,top,0,353102,0
4096,1,BA,B,top,1,829710,0
4096,1,BA,B,top,2,398831,1
4096,1,BA,B,top,3,426843,1
4096,1,BA,B,top,4,420454,1
4096,1,BA,B,top,5,317929,1
4096,1,BA,B,top,6,322096,1
4096,1,BA,B,top,7,364619,1
4096,1,BA,B,update,0,1551048,0
4096,1,BA,B,update,1,1652872,0
4096,1,BA,B,update,2,1983790,1
4096,1,BA,B,update,3,1282954,1
4096,1,BA,B,update,4,1228341,1
4096,1,BA,B,update,5,1371006,1
4096,1,BA,B,update,6,1309083,1
4096,1,BA,B,update,7,1302834,1
4096,1,BA,B,watch_init,0,2491936,1
4096,1,BA,A,delete,0,1484658,0
4096,1,BA,A,delete,1,1321687,0
4096,1,BA,A,delete,2,1083994,1
4096,1,BA,A,delete,3,1242663,1
4096,1,BA,A,delete,4,1287110,1
4096,1,BA,A,delete,5,1225698,1
4096,1,BA,A,delete,6,1308162,1
4096,1,BA,A,delete,7,1217210,1
4096,1,BA,A,delta,33,62935,0
4096,1,BA,A,delta,34,38258,0
4096,1,BA,A,delta,35,41402,0
4096,1,BA,A,delta,36,28793,0
4096,1,BA,A,delta,37,32429,0
4096,1,BA,A,delta,38,28893,0
4096,1,BA,A,delta,39,30466,0
4096,1,BA,A,delta,40,27111,0
4096,1,BA,A,delta,41,43806,0
4096,1,BA,A,delta,42,28072,0
4096,1,BA,A,delta,43,28313,0
4096,1,BA,A,delta,44,28083,0
4096,1,BA,A,delta,45,28143,1
4096,1,BA,A,delta,46,28724,1
4096,1,BA,A,delta,47,36926,1
4096,1,BA,A,delta,48,25709,1
4096,1,BA,A,delta,49,26620,1
4096,1,BA,A,delta,50,26570,1
4096,1,BA,A,delta,51,57557,1
4096,1,BA,A,delta,52,25759,1
4096,1,BA,A,delta,53,41513,1
4096,1,BA,A,delta,54,26109,1
4096,1,BA,A,delta,55,27392,1
4096,1,BA,A,delta,56,26360,1
4096,1,BA,A,delta,57,27421,1
4096,1,BA,A,delta,58,24156,1
4096,1,BA,A,delta,59,37196,1
4096,1,BA,A,delta,60,29905,1
4096,1,BA,A,delta,61,76595,1
4096,1,BA,A,delta,62,30526,1
4096,1,BA,A,delta,63,31257,1
4096,1,BA,A,delta,64,26329,1
4096,1,BA,A,delta,65,36285,1
4096,1,BA,A,delta,66,30266,1
4096,1,BA,A,delta,67,30085,1
4096,1,BA,A,delta,68,30316,1
4096,1,BA,A,delta,69,27100,1
4096,1,BA,A,delta,70,25799,1
4096,1,BA,A,delta,71,36185,1
4096,1,BA,A,delta,72,28323,1
4096,1,BA,A,delta,73,26610,1
4096,1,BA,A,delta,74,26029,1
4096,1,BA,A,delta,75,24958,1
4096,1,BA,A,delta,76,24667,1
4096,1,BA,A,delta,77,33861,1
4096,1,BA,A,delta,78,25609,1
4096,1,BA,A,delta,79,29745,1
4096,1,BA,A,delta,80,27291,1
4096,1,BA,A,filter,0,411380,0
4096,1,BA,A,filter,1,515057,0
4096,1,BA,A,filter,2,544601,1
4096,1,BA,A,filter,3,376348,1
4096,1,BA,A,filter,4,367074,1
4096,1,BA,A,filter,5,375566,1
4096,1,BA,A,filter,6,485331,1
4096,1,BA,A,filter,7,447534,1
4096,1,BA,A,history,0,720416,1
4096,1,BA,A,history_point,0,261894,1
4096,1,BA,A,insert,0,4437629,0
4096,1,BA,A,insert,1,1418428,0
4096,1,BA,A,insert,2,1333129,1
4096,1,BA,A,insert,3,1564408,1
4096,1,BA,A,insert,4,1268913,1
4096,1,BA,A,insert,5,2563113,1
4096,1,BA,A,insert,6,1260505,1
4096,1,BA,A,insert,7,1318037,1
4096,1,BA,A,inverse,0,1391653,0
4096,1,BA,A,inverse,1,1465759,0
4096,1,BA,A,inverse,2,1201771,1
4096,1,BA,A,inverse,3,1374962,1
4096,1,BA,A,inverse,4,1245107,1
4096,1,BA,A,inverse,5,1184025,1
4096,1,BA,A,inverse,6,1340485,1
4096,1,BA,A,inverse,7,1557868,1
4096,1,BA,A,mixed,0,1904751,0
4096,1,BA,A,mixed,1,1881250,0
4096,1,BA,A,mixed,2,1357987,1
4096,1,BA,A,mixed,3,1749367,1
4096,1,BA,A,mixed,4,1539135,1
4096,1,BA,A,mixed,5,1533596,1
4096,1,BA,A,mixed,6,1289689,1
4096,1,BA,A,mixed,7,1481924,1
4096,1,BA,A,point,0,27551,0
4096,1,BA,A,point,1,172050,0
4096,1,BA,A,point,2,27992,1
4096,1,BA,A,point,3,38979,1
4096,1,BA,A,point,4,27451,1
4096,1,BA,A,point,5,33180,1
4096,1,BA,A,point,6,32368,1
4096,1,BA,A,point,7,27040,1
4096,1,BA,A,redo,0,1312583,0
4096,1,BA,A,redo,1,1297556,0
4096,1,BA,A,redo,2,1299900,1
4096,1,BA,A,redo,3,1100048,1
4096,1,BA,A,redo,4,1346370,1
4096,1,BA,A,redo,5,1310796,1
4096,1,BA,A,redo,6,1158686,1
4096,1,BA,A,redo,7,1251126,1
4096,1,BA,A,reopen,0,31550368,1
4096,1,BA,A,retry,0,93822,0
4096,1,BA,A,retry,1,27131,0
4096,1,BA,A,retry,2,49244,1
4096,1,BA,A,retry,3,26821,1
4096,1,BA,A,retry,4,26960,1
4096,1,BA,A,retry,5,83326,1
4096,1,BA,A,retry,6,27342,1
4096,1,BA,A,retry,7,25328,1
4096,1,BA,A,seed,0,137844406,1
4096,1,BA,A,top,0,331009,0
4096,1,BA,A,top,1,323627,0
4096,1,BA,A,top,2,430178,1
4096,1,BA,A,top,3,316928,1
4096,1,BA,A,top,4,361384,1
4096,1,BA,A,top,5,313262,1
4096,1,BA,A,top,6,308886,1
4096,1,BA,A,top,7,337609,1
4096,1,BA,A,update,0,3516305,0
4096,1,BA,A,update,1,1530577,0
4096,1,BA,A,update,2,1272438,1
4096,1,BA,A,update,3,1264466,1
4096,1,BA,A,update,4,1186408,1
4096,1,BA,A,update,5,1214616,1
4096,1,BA,A,update,6,1171566,1
4096,1,BA,A,update,7,1142853,1
4096,1,BA,A,watch_init,0,2265104,1
4096,2,AB,A,delete,0,1309153,0
4096,2,AB,A,delete,1,1195231,0
4096,2,AB,A,delete,2,1094220,1
4096,2,AB,A,delete,3,1246079,1
4096,2,AB,A,delete,4,1474673,1
4096,2,AB,A,delete,5,1225097,1
4096,2,AB,A,delete,6,1104965,1
4096,2,AB,A,delete,7,1152828,1
4096,2,AB,A,delta,33,46670,0
4096,2,AB,A,delta,34,25518,0
4096,2,AB,A,delta,35,36625,0
4096,2,AB,A,delta,36,26190,0
4096,2,AB,A,delta,37,27381,0
4096,2,AB,A,delta,38,27732,0
4096,2,AB,A,delta,39,27902,0
4096,2,AB,A,delta,40,25519,0
4096,2,AB,A,delta,41,35643,0
4096,2,AB,A,delta,42,27521,0
4096,2,AB,A,delta,43,27031,0
4096,2,AB,A,delta,44,27792,0
4096,2,AB,A,delta,45,26640,1
4096,2,AB,A,delta,46,25208,1
4096,2,AB,A,delta,47,36475,1
4096,2,AB,A,delta,48,25748,1
4096,2,AB,A,delta,49,40200,1
4096,2,AB,A,delta,50,25699,1
4096,2,AB,A,delta,51,27441,1
4096,2,AB,A,delta,52,25358,1
4096,2,AB,A,delta,53,34301,1
4096,2,AB,A,delta,54,25428,1
4096,2,AB,A,delta,55,41483,1
4096,2,AB,A,delta,56,25819,1
4096,2,AB,A,delta,57,25248,1
4096,2,AB,A,delta,58,23485,1
4096,2,AB,A,delta,59,36265,1
4096,2,AB,A,delta,60,25538,1
4096,2,AB,A,delta,61,26049,1
4096,2,AB,A,delta,62,26369,1
4096,2,AB,A,delta,63,27141,1
4096,2,AB,A,delta,64,23986,1
4096,2,AB,A,delta,65,33651,1
4096,2,AB,A,delta,66,25018,1
4096,2,AB,A,delta,67,25228,1
4096,2,AB,A,delta,68,30496,1
4096,2,AB,A,delta,69,29755,1
4096,2,AB,A,delta,70,25939,1
4096,2,AB,A,delta,71,33521,1
4096,2,AB,A,delta,72,24377,1
4096,2,AB,A,delta,73,26209,1
4096,2,AB,A,delta,74,25608,1
4096,2,AB,A,delta,75,25168,1
4096,2,AB,A,delta,76,52479,1
4096,2,AB,A,delta,77,33651,1
4096,2,AB,A,delta,78,24236,1
4096,2,AB,A,delta,79,25598,1
4096,2,AB,A,delta,80,26099,1
4096,2,AB,A,filter,0,385691,0
4096,2,AB,A,filter,1,438801,0
4096,2,AB,A,filter,2,396708,1
4096,2,AB,A,filter,3,384970,1
4096,2,AB,A,filter,4,355195,1
4096,2,AB,A,filter,5,363528,1
4096,2,AB,A,filter,6,423658,1
4096,2,AB,A,filter,7,367975,1
4096,2,AB,A,history,0,696931,1
4096,2,AB,A,history_point,0,253562,1
4096,2,AB,A,insert,0,1501454,0
4096,2,AB,A,insert,1,1220339,0
4096,2,AB,A,insert,2,1327561,1
4096,2,AB,A,insert,3,1150374,1
4096,2,AB,A,insert,4,1116312,1
4096,2,AB,A,insert,5,1190715,1
4096,2,AB,A,insert,6,1274111,1
4096,2,AB,A,insert,7,1327461,1
4096,2,AB,A,inverse,0,1361202,0
4096,2,AB,A,inverse,1,1507021,0
4096,2,AB,A,inverse,2,1341192,1
4096,2,AB,A,inverse,3,1275062,1
4096,2,AB,A,inverse,4,1437237,1
4096,2,AB,A,inverse,5,1018696,1
4096,2,AB,A,inverse,6,1375303,1
4096,2,AB,A,inverse,7,1200820,1
4096,2,AB,A,mixed,0,1392129,0
4096,2,AB,A,mixed,1,1430256,0
4096,2,AB,A,mixed,2,1279699,1
4096,2,AB,A,mixed,3,1238217,1
4096,2,AB,A,mixed,4,1458989,1
4096,2,AB,A,mixed,5,1310976,1
4096,2,AB,A,mixed,6,1386099,1
4096,2,AB,A,mixed,7,1322944,1
4096,2,AB,A,point,0,31427,0
4096,2,AB,A,point,1,25699,0
4096,2,AB,A,point,2,30115,1
4096,2,AB,A,point,3,21012,1
4096,2,AB,A,point,4,26550,1
4096,2,AB,A,point,5,23285,1
4096,2,AB,A,point,6,30927,1
4096,2,AB,A,point,7,22754,1
4096,2,AB,A,redo,0,1275092,0
4096,2,AB,A,redo,1,1568554,0
4096,2,AB,A,redo,2,1194411,1
4096,2,AB,A,redo,3,1056082,1
4096,2,AB,A,redo,4,1314702,1
4096,2,AB,A,redo,5,1200200,1
4096,2,AB,A,redo,6,1228912,1
4096,2,AB,A,redo,7,1408263,1
4096,2,AB,A,reopen,0,32502574,1
4096,2,AB,A,retry,0,29835,0
4096,2,AB,A,retry,1,27442,0
4096,2,AB,A,retry,2,26359,1
4096,2,AB,A,retry,3,24858,1
4096,2,AB,A,retry,4,25299,1
4096,2,AB,A,retry,5,25619,1
4096,2,AB,A,retry,6,26850,1
4096,2,AB,A,retry,7,23957,1
4096,2,AB,A,seed,0,106366497,1
4096,2,AB,A,top,0,304189,0
4096,2,AB,A,top,1,320072,0
4096,2,AB,A,top,2,304680,1
4096,2,AB,A,top,3,303738,1
4096,2,AB,A,top,4,298560,1
4096,2,AB,A,top,5,313573,1
4096,2,AB,A,top,6,303137,1
4096,2,AB,A,top,7,325581,1
4096,2,AB,A,update,0,1233840,0
4096,2,AB,A,update,1,1187400,0
4096,2,AB,A,update,2,1308953,1
4096,2,AB,A,update,3,1145036,1
4096,2,AB,A,update,4,1293609,1
4096,2,AB,A,update,5,1120939,1
4096,2,AB,A,update,6,1110823,1
4096,2,AB,A,update,7,1276934,1
4096,2,AB,A,watch_init,0,2681282,1
4096,2,AB,B,delete,0,1327932,0
4096,2,AB,B,delete,1,2008367,0
4096,2,AB,B,delete,2,1174100,1
4096,2,AB,B,delete,3,1666112,1
4096,2,AB,B,delete,4,1223284,1
4096,2,AB,B,delete,5,1364277,1
4096,2,AB,B,delete,6,1490718,1
4096,2,AB,B,delete,7,1376536,1
4096,2,AB,B,delta,33,275705,0
4096,2,AB,B,delta,34,25178,0
4096,2,AB,B,delta,35,35373,0
4096,2,AB,B,delta,36,25688,0
4096,2,AB,B,delta,37,26330,0
4096,2,AB,B,delta,38,26529,0
4096,2,AB,B,delta,39,27571,0
4096,2,AB,B,delta,40,23665,0
4096,2,AB,B,delta,41,34993,0
4096,2,AB,B,delta,42,27371,0
4096,2,AB,B,delta,43,168133,0
4096,2,AB,B,delta,44,27631,0
4096,2,AB,B,delta,45,27992,1
4096,2,AB,B,delta,46,26309,1
4096,2,AB,B,delta,47,35343,1
4096,2,AB,B,delta,48,25288,1
4096,2,AB,B,delta,49,26350,1
4096,2,AB,B,delta,50,25829,1
4096,2,AB,B,delta,51,27992,1
4096,2,AB,B,delta,52,28654,1
4096,2,AB,B,delta,53,88544,1
4096,2,AB,B,delta,54,27061,1
4096,2,AB,B,delta,55,25508,1
4096,2,AB,B,delta,56,26780,1
4096,2,AB,B,delta,57,27732,1
4096,2,AB,B,delta,58,24828,1
4096,2,AB,B,delta,59,33881,1
4096,2,AB,B,delta,60,24668,1
4096,2,AB,B,delta,61,25739,1
4096,2,AB,B,delta,62,25759,1
4096,2,AB,B,delta,63,24617,1
4096,2,AB,B,delta,64,23486,1
4096,2,AB,B,delta,65,44447,1
4096,2,AB,B,delta,66,31698,1
4096,2,AB,B,delta,67,28103,1
4096,2,AB,B,delta,68,25559,1
4096,2,AB,B,delta,69,31697,1
4096,2,AB,B,delta,70,25969,1
4096,2,AB,B,delta,71,41923,1
4096,2,AB,B,delta,72,50677,1
4096,2,AB,B,delta,73,26530,1
4096,2,AB,B,delta,74,28473,1
4096,2,AB,B,delta,75,31017,1
4096,2,AB,B,delta,76,31928,1
4096,2,AB,B,delta,77,54332,1
4096,2,AB,B,delta,78,29364,1
4096,2,AB,B,delta,79,29184,1
4096,2,AB,B,delta,80,27942,1
4096,2,AB,B,filter,0,735578,0
4096,2,AB,B,filter,1,505803,0
4096,2,AB,B,filter,2,452642,1
4096,2,AB,B,filter,3,506974,1
4096,2,AB,B,filter,4,512693,1
4096,2,AB,B,filter,5,434495,1
4096,2,AB,B,filter,6,531882,1
4096,2,AB,B,filter,7,507825,1
4096,2,AB,B,history,0,778484,1
4096,2,AB,B,history_point,0,671742,1
4096,2,AB,B,insert,0,2263963,0
4096,2,AB,B,insert,1,1497838,0
4096,2,AB,B,insert,2,1461152,1
4096,2,AB,B,insert,3,1566502,1
4096,2,AB,B,insert,4,1219158,1
4096,2,AB,B,insert,5,1085647,1
4096,2,AB,B,insert,6,1661124,1
4096,2,AB,B,insert,7,1265418,1
4096,2,AB,B,inverse,0,1780103,0
4096,2,AB,B,inverse,1,1693443,0
4096,2,AB,B,inverse,2,1496396,1
4096,2,AB,B,inverse,3,1161932,1
4096,2,AB,B,inverse,4,1595936,1
4096,2,AB,B,inverse,5,1627994,1
4096,2,AB,B,inverse,6,1692041,1
4096,2,AB,B,inverse,7,1319499,1
4096,2,AB,B,mixed,0,3749863,0
4096,2,AB,B,mixed,1,1545059,0
4096,2,AB,B,mixed,2,1996189,1
4096,2,AB,B,mixed,3,1920404,1
4096,2,AB,B,mixed,4,1598810,1
4096,2,AB,B,mixed,5,1767024,1
4096,2,AB,B,mixed,6,2176806,1
4096,2,AB,B,mixed,7,2065203,1
4096,2,AB,B,point,0,95804,0
4096,2,AB,B,point,1,23896,0
4096,2,AB,B,point,2,30826,1
4096,2,AB,B,point,3,67071,1
4096,2,AB,B,point,4,29244,1
4096,2,AB,B,point,5,30296,1
4096,2,AB,B,point,6,19700,1
4096,2,AB,B,point,7,36555,1
4096,2,AB,B,redo,0,1441242,0
4096,2,AB,B,redo,1,1386100,0
4096,2,AB,B,redo,2,1595425,1
4096,2,AB,B,redo,3,1230906,1
4096,2,AB,B,redo,4,1430957,1
4096,2,AB,B,redo,5,1333560,1
4096,2,AB,B,redo,6,1945303,1
4096,2,AB,B,redo,7,1202502,1
4096,2,AB,B,reopen,0,33325974,1
4096,2,AB,B,retry,0,28994,0
4096,2,AB,B,retry,1,24537,0
4096,2,AB,B,retry,2,29164,1
4096,2,AB,B,retry,3,32759,1
4096,2,AB,B,retry,4,26420,1
4096,2,AB,B,retry,5,26931,1
4096,2,AB,B,retry,6,99110,1
4096,2,AB,B,retry,7,28172,1
4096,2,AB,B,seed,0,527336220,1
4096,2,AB,B,top,0,527526,0
4096,2,AB,B,top,1,404529,0
4096,2,AB,B,top,2,329387,1
4096,2,AB,B,top,3,328936,1
4096,2,AB,B,top,4,305491,1
4096,2,AB,B,top,5,335125,1
4096,2,AB,B,top,6,337579,1
4096,2,AB,B,top,7,325631,1
4096,2,AB,B,update,0,1816098,0
4096,2,AB,B,update,1,1277787,0
4096,2,AB,B,update,2,1809938,1
4096,2,AB,B,update,3,4946957,1
4096,2,AB,B,update,4,1628014,1
4096,2,AB,B,update,5,1559060,1
4096,2,AB,B,update,6,1395484,1
4096,2,AB,B,update,7,1215812,1
4096,2,AB,B,watch_init,0,7303870,1
4096,3,BA,B,delete,0,1372770,0
4096,3,BA,B,delete,1,1392228,0
4096,3,BA,B,delete,2,1007759,1
4096,3,BA,B,delete,3,1248472,1
4096,3,BA,B,delete,4,1114279,1
4096,3,BA,B,delete,5,1214531,1
4096,3,BA,B,delete,6,1132097,1
4096,3,BA,B,delete,7,1143864,1
4096,3,BA,B,delta,33,78949,0
4096,3,BA,B,delta,34,32429,0
4096,3,BA,B,delta,35,44877,0
4096,3,BA,B,delta,36,31838,0
4096,3,BA,B,delta,37,31037,0
4096,3,BA,B,delta,38,32349,0
4096,3,BA,B,delta,39,32569,0
4096,3,BA,B,delta,40,31888,0
4096,3,BA,B,delta,41,43857,0
4096,3,BA,B,delta,42,31187,0
4096,3,BA,B,delta,43,32990,0
4096,3,BA,B,delta,44,30576,0
4096,3,BA,B,delta,45,38578,1
4096,3,BA,B,delta,46,28373,1
4096,3,BA,B,delta,47,40441,1
4096,3,BA,B,delta,48,26610,1
4096,3,BA,B,delta,49,26370,1
4096,3,BA,B,delta,50,26540,1
4096,3,BA,B,delta,51,39580,1
4096,3,BA,B,delta,52,29835,1
4096,3,BA,B,delta,53,43716,1
4096,3,BA,B,delta,54,25769,1
4096,3,BA,B,delta,55,28022,1
4096,3,BA,B,delta,56,26720,1
4096,3,BA,B,delta,57,25188,1
4096,3,BA,B,delta,58,22695,1
4096,3,BA,B,delta,59,34412,1
4096,3,BA,B,delta,60,25048,1
4096,3,BA,B,delta,61,26029,1
4096,3,BA,B,delta,62,25999,1
4096,3,BA,B,delta,63,24547,1
4096,3,BA,B,delta,64,23505,1
4096,3,BA,B,delta,65,32840,1
4096,3,BA,B,delta,66,25087,1
4096,3,BA,B,delta,67,24547,1
4096,3,BA,B,delta,68,25869,1
4096,3,BA,B,delta,69,25047,1
4096,3,BA,B,delta,70,24628,1
4096,3,BA,B,delta,71,33800,1
4096,3,BA,B,delta,72,24737,1
4096,3,BA,B,delta,73,25398,1
4096,3,BA,B,delta,74,24917,1
4096,3,BA,B,delta,75,25959,1
4096,3,BA,B,delta,76,24186,1
4096,3,BA,B,delta,77,41483,1
4096,3,BA,B,delta,78,25048,1
4096,3,BA,B,delta,79,24838,1
4096,3,BA,B,delta,80,25338,1
4096,3,BA,B,filter,0,607636,0
4096,3,BA,B,filter,1,506914,0
4096,3,BA,B,filter,2,2374650,1
4096,3,BA,B,filter,3,482858,1
4096,3,BA,B,filter,4,455937,1
4096,3,BA,B,filter,5,444400,1
4096,3,BA,B,filter,6,367584,1
4096,3,BA,B,filter,7,549889,1
4096,3,BA,B,history,0,863141,1
4096,3,BA,B,history_point,0,245440,1
4096,3,BA,B,insert,0,1714675,0
4096,3,BA,B,insert,1,1613812,0
4096,3,BA,B,insert,2,4266161,1
4096,3,BA,B,insert,3,1448213,1
4096,3,BA,B,insert,4,1217175,1
4096,3,BA,B,insert,5,1001951,1
4096,3,BA,B,insert,6,1183885,1
4096,3,BA,B,insert,7,1274180,1
4096,3,BA,B,inverse,0,1216984,0
4096,3,BA,B,inverse,1,1225818,0
4096,3,BA,B,inverse,2,1258988,1
4096,3,BA,B,inverse,3,2421355,1
4096,3,BA,B,inverse,4,1364116,1
4096,3,BA,B,inverse,5,1138085,1
4096,3,BA,B,inverse,6,1186749,1
4096,3,BA,B,inverse,7,1153839,1
4096,3,BA,B,mixed,0,1424878,0
4096,3,BA,B,mixed,1,1637909,0
4096,3,BA,B,mixed,2,1442665,1
4096,3,BA,B,mixed,3,3298177,1
4096,3,BA,B,mixed,4,1515404,1
4096,3,BA,B,mixed,5,1178687,1
4096,3,BA,B,mixed,6,1546141,1
4096,3,BA,B,mixed,7,1359008,1
4096,3,BA,B,point,0,33290,0
4096,3,BA,B,point,1,24978,0
4096,3,BA,B,point,2,29174,1
4096,3,BA,B,point,3,23235,1
4096,3,BA,B,point,4,47381,1
4096,3,BA,B,point,5,30165,1
4096,3,BA,B,point,6,28393,1
4096,3,BA,B,point,7,32709,1
4096,3,BA,B,redo,0,1168371,0
4096,3,BA,B,redo,1,1282003,0
4096,3,BA,B,redo,2,1403345,1
4096,3,BA,B,redo,3,1362093,1
4096,3,BA,B,redo,4,1295743,1
4096,3,BA,B,redo,5,1471207,1
4096,3,BA,B,redo,6,1217826,1
4096,3,BA,B,redo,7,1363195,1
4096,3,BA,B,reopen,0,35398158,1
4096,3,BA,B,retry,0,33931,0
4096,3,BA,B,retry,1,29615,0
4096,3,BA,B,retry,2,31387,1
4096,3,BA,B,retry,3,29855,1
4096,3,BA,B,retry,4,24336,1
4096,3,BA,B,retry,5,25238,1
4096,3,BA,B,retry,6,27952,1
4096,3,BA,B,retry,7,26039,1
4096,3,BA,B,seed,0,137152012,1
4096,3,BA,B,top,0,358961,0
4096,3,BA,B,top,1,696610,0
4096,3,BA,B,top,2,381776,1
4096,3,BA,B,top,3,6460879,1
4096,3,BA,B,top,4,334304,1
4096,3,BA,B,top,5,346592,1
4096,3,BA,B,top,6,334334,1
4096,3,BA,B,top,7,318159,1
4096,3,BA,B,update,0,1417417,0
4096,3,BA,B,update,1,1313730,0
4096,3,BA,B,update,2,1556507,1
4096,3,BA,B,update,3,3227275,1
4096,3,BA,B,update,4,1076082,1
4096,3,BA,B,update,5,1238336,1
4096,3,BA,B,update,6,1324827,1
4096,3,BA,B,update,7,1043944,1
4096,3,BA,B,watch_init,0,2714552,1
4096,3,BA,A,delete,0,1045366,0
4096,3,BA,A,delete,1,1126488,0
4096,3,BA,A,delete,2,956241,1
4096,3,BA,A,delete,3,1157084,1
4096,3,BA,A,delete,4,1174179,1
4096,3,BA,A,delete,5,1330957,1
4096,3,BA,A,delete,6,1266860,1
4096,3,BA,A,delete,7,1110534,1
4096,3,BA,A,delta,33,119771,0
4096,3,BA,A,delta,34,24637,0
4096,3,BA,A,delta,35,33070,0
4096,3,BA,A,delta,36,25719,0
4096,3,BA,A,delta,37,26099,0
4096,3,BA,A,delta,38,26070,0
4096,3,BA,A,delta,39,25399,0
4096,3,BA,A,delta,40,22644,0
4096,3,BA,A,delta,41,33260,0
4096,3,BA,A,delta,42,25328,0
4096,3,BA,A,delta,43,26590,0
4096,3,BA,A,delta,44,25979,0
4096,3,BA,A,delta,45,26310,1
4096,3,BA,A,delta,46,23616,1
4096,3,BA,A,delta,47,62794,1
4096,3,BA,A,delta,48,24697,1
4096,3,BA,A,delta,49,23836,1
4096,3,BA,A,delta,50,261815,1
4096,3,BA,A,delta,51,26050,1
4096,3,BA,A,delta,52,23946,1
4096,3,BA,A,delta,53,33601,1
4096,3,BA,A,delta,54,24396,1
4096,3,BA,A,delta,55,27351,1
4096,3,BA,A,delta,56,26921,1
4096,3,BA,A,delta,57,28052,1
4096,3,BA,A,delta,58,27481,1
4096,3,BA,A,delta,59,67422,1
4096,3,BA,A,delta,60,24757,1
4096,3,BA,A,delta,61,26540,1
4096,3,BA,A,delta,62,27382,1
4096,3,BA,A,delta,63,26941,1
4096,3,BA,A,delta,64,23836,1
4096,3,BA,A,delta,65,34282,1
4096,3,BA,A,delta,66,25619,1
4096,3,BA,A,delta,67,25559,1
4096,3,BA,A,delta,68,26660,1
4096,3,BA,A,delta,69,27722,1
4096,3,BA,A,delta,70,25008,1
4096,3,BA,A,delta,71,36194,1
4096,3,BA,A,delta,72,26240,1
4096,3,BA,A,delta,73,25098,1
4096,3,BA,A,delta,74,25729,1
4096,3,BA,A,delta,75,26640,1
4096,3,BA,A,delta,76,25388,1
4096,3,BA,A,delta,77,35664,1
4096,3,BA,A,delta,78,24717,1
4096,3,BA,A,delta,79,33751,1
4096,3,BA,A,delta,80,26530,1
4096,3,BA,A,filter,0,511561,0
4096,3,BA,A,filter,1,352892,0
4096,3,BA,A,filter,2,369437,1
4096,3,BA,A,filter,3,364159,1
4096,3,BA,A,filter,4,443939,1
4096,3,BA,A,filter,5,408186,1
4096,3,BA,A,filter,6,656049,1
4096,3,BA,A,filter,7,424981,1
4096,3,BA,A,history,0,749350,1
4096,3,BA,A,history_point,0,479032,1
4096,3,BA,A,insert,0,1365118,0
4096,3,BA,A,insert,1,1235883,0
4096,3,BA,A,insert,2,1038635,1
4096,3,BA,A,insert,3,1267240,1
4096,3,BA,A,insert,4,1505419,1
4096,3,BA,A,insert,5,1275393,1
4096,3,BA,A,insert,6,1343756,1
4096,3,BA,A,insert,7,1880434,1
4096,3,BA,A,inverse,0,1416005,0
4096,3,BA,A,inverse,1,1200149,0
4096,3,BA,A,inverse,2,1060879,1
4096,3,BA,A,inverse,3,1587824,1
4096,3,BA,A,inverse,4,1284996,1
4096,3,BA,A,inverse,5,1203344,1
4096,3,BA,A,inverse,6,1249373,1
4096,3,BA,A,inverse,7,1252352,1
4096,3,BA,A,mixed,0,1119958,0
4096,3,BA,A,mixed,1,1293860,0
4096,3,BA,A,mixed,2,1158496,1
4096,3,BA,A,mixed,3,1379629,1
4096,3,BA,A,mixed,4,1327320,1
4096,3,BA,A,mixed,5,1351557,1
4096,3,BA,A,mixed,6,2218664,1
4096,3,BA,A,mixed,7,1205557,1
4096,3,BA,A,point,0,116285,0
4096,3,BA,A,point,1,19820,0
4096,3,BA,A,point,2,21302,1
4096,3,BA,A,point,3,22875,1
4096,3,BA,A,point,4,31047,1
4096,3,BA,A,point,5,27572,1
4096,3,BA,A,point,6,29364,1
4096,3,BA,A,point,7,38458,1
4096,3,BA,A,redo,0,1050434,0
4096,3,BA,A,redo,1,1172037,0
4096,3,BA,A,redo,2,1149483,1
4096,3,BA,A,redo,3,1451658,1
4096,3,BA,A,redo,4,1219669,1
4096,3,BA,A,redo,5,1291377,1
4096,3,BA,A,redo,6,1269383,1
4096,3,BA,A,redo,7,1474112,1
4096,3,BA,A,reopen,0,33191462,1
4096,3,BA,A,retry,0,27461,0
4096,3,BA,A,retry,1,24497,0
4096,3,BA,A,retry,2,24567,1
4096,3,BA,A,retry,3,24287,1
4096,3,BA,A,retry,4,26570,1
4096,3,BA,A,retry,5,26239,1
4096,3,BA,A,retry,6,26750,1
4096,3,BA,A,retry,7,25849,1
4096,3,BA,A,seed,0,104076350,1
4096,3,BA,A,top,0,352261,0
4096,3,BA,A,top,1,358360,0
4096,3,BA,A,top,2,294244,1
4096,3,BA,A,top,3,297328,1
4096,3,BA,A,top,4,296387,1
4096,3,BA,A,top,5,352652,1
4096,3,BA,A,top,6,309607,1
4096,3,BA,A,top,7,321856,1
4096,3,BA,A,update,0,2852971,0
4096,3,BA,A,update,1,1165436,0
4096,3,BA,A,update,2,1040989,1
4096,3,BA,A,update,3,1046577,1
4096,3,BA,A,update,4,1401983,1
4096,3,BA,A,update,5,1205197,1
4096,3,BA,A,update,6,1286870,1
4096,3,BA,A,update,7,1314281,1
4096,3,BA,A,watch_init,0,2253327,1
```
### c1706-previous/gamma
```csv
run,op,cycle,ns
n4096-p0-cfmd,seed,-1,66169841
n4096-p0-cfmd,join,0,4208494
n4096-p0-cfmd,anti,0,1695095
n4096-p0-cfmd,mixed,0,1389765
n4096-p0-cfmd,join,1,3566295
n4096-p0-cfmd,anti,1,1685831
n4096-p0-cfmd,mixed,1,1420471
n4096-p0-cfmd,join,2,3317090
n4096-p0-cfmd,anti,2,1576326
n4096-p0-cfmd,mixed,2,1189023
n4096-p0-cfmd,join,3,3309088
n4096-p0-cfmd,anti,3,1539721
n4096-p0-cfmd,mixed,3,1499260
n4096-p0-cfmd,join,4,3488739
n4096-p0-cfmd,anti,4,1632561
n4096-p0-cfmd,mixed,4,1175602
n4096-p0-cfmd,join,5,3675931
n4096-p0-cfmd,anti,5,1635726
n4096-p0-cfmd,mixed,5,1153959
n4096-p0-cfmd,join,6,3503481
n4096-p0-cfmd,anti,6,1569585
n4096-p0-cfmd,mixed,6,1147830
n4096-p0-cfmd,join,7,3286524
n4096-p0-cfmd,anti,7,1547753
n4096-p0-cfmd,mixed,7,1144586
n4096-p0-cfmd,reopen,-1,22683552
n4096-p0-cfmd,left,-1,615077
n4096-p0-cfmd,right,-1,218279
n4096-p0-cfmd,final_join,-1,3388117
n4096-p0-cfmd,final_anti,-1,1982689
n4096-p0-cfmd,history_admit,-1,127912
n4096-p0-cfmd,history_left,-1,846696
n4096-p0-cfmd,history_right,-1,266451
n4096-p0-cfmd,history_join,-1,3450481
n4096-p0-cfmd,history_anti,-1,1791500
n4096-p0-cfmd,receipts,-1,38288
n4096-p0-sqlite,seed,-1,73624028
n4096-p0-sqlite,join,0,5137684
n4096-p0-sqlite,anti,0,1722417
n4096-p0-sqlite,mixed,0,1459419
n4096-p0-sqlite,join,1,3573736
n4096-p0-sqlite,anti,1,1665080
n4096-p0-sqlite,mixed,1,1575995
n4096-p0-sqlite,join,2,3566857
n4096-p0-sqlite,anti,2,1683558
n4096-p0-sqlite,mixed,2,1217165
n4096-p0-sqlite,join,3,3407917
n4096-p0-sqlite,anti,3,1587112
n4096-p0-sqlite,mixed,3,1394822
n4096-p0-sqlite,join,4,3510221
n4096-p0-sqlite,anti,4,1571719
n4096-p0-sqlite,mixed,4,3582380
n4096-p0-sqlite,join,5,3709582
n4096-p0-sqlite,anti,5,1685391
n4096-p0-sqlite,mixed,5,1279058
n4096-p0-sqlite,join,6,3414627
n4096-p0-sqlite,anti,6,1671840
n4096-p0-sqlite,mixed,6,1447382
n4096-p0-sqlite,join,7,3685686
n4096-p0-sqlite,anti,7,1609726
n4096-p0-sqlite,mixed,7,1228331
n4096-p0-sqlite,reopen,-1,21791438
n4096-p0-sqlite,left,-1,627005
n4096-p0-sqlite,right,-1,220513
n4096-p0-sqlite,final_join,-1,3549470
n4096-p0-sqlite,final_anti,-1,1617668
n4096-p0-sqlite,history_admit,-1,140632
n4096-p0-sqlite,history_left,-1,690251
n4096-p0-sqlite,history_right,-1,268324
n4096-p0-sqlite,history_join,-1,3967350
n4096-p0-sqlite,history_anti,-1,1675265
n4096-p0-sqlite,receipts,-1,27682
n4096-p1-cfmd,seed,-1,58861406
n4096-p1-cfmd,join,0,5445738
n4096-p1-cfmd,anti,0,1627533
n4096-p1-cfmd,mixed,0,1198096
n4096-p1-cfmd,join,1,3620428
n4096-p1-cfmd,anti,1,1608875
n4096-p1-cfmd,mixed,1,1416626
n4096-p1-cfmd,join,2,3509250
n4096-p1-cfmd,anti,2,1566251
n4096-p1-cfmd,mixed,2,1143103
n4096-p1-cfmd,join,3,3662009
n4096-p1-cfmd,anti,3,1597418
n4096-p1-cfmd,mixed,3,1203875
n4096-p1-cfmd,join,4,3474427
n4096-p1-cfmd,anti,4,1555474
n4096-p1-cfmd,mixed,4,1152888
n4096-p1-cfmd,join,5,3382759
n4096-p1-cfmd,anti,5,1627443
n4096-p1-cfmd,mixed,5,1118505
n4096-p1-cfmd,join,6,3582680
n4096-p1-cfmd,anti,6,1860294
n4096-p1-cfmd,mixed,6,1198897
n4096-p1-cfmd,join,7,3398213
n4096-p1-cfmd,anti,7,1556316
n4096-p1-cfmd,mixed,7,1424818
n4096-p1-cfmd,reopen,-1,22229819
n4096-p1-cfmd,left,-1,771623
n4096-p1-cfmd,right,-1,294874
n4096-p1-cfmd,final_join,-1,3757293
n4096-p1-cfmd,final_anti,-1,1926243
n4096-p1-cfmd,history_admit,-1,134963
n4096-p1-cfmd,history_left,-1,817212
n4096-p1-cfmd,history_right,-1,258069
n4096-p1-cfmd,history_join,-1,4165739
n4096-p1-cfmd,history_anti,-1,1863900
n4096-p1-cfmd,receipts,-1,37597
n4096-p1-sqlite,seed,-1,57849800
n4096-p1-sqlite,join,0,5083823
n4096-p1-sqlite,anti,0,1732842
n4096-p1-sqlite,mixed,0,1506957
n4096-p1-sqlite,join,1,3504182
n4096-p1-sqlite,anti,1,1630187
n4096-p1-sqlite,mixed,1,1318327
n4096-p1-sqlite,join,2,3687508
n4096-p1-sqlite,anti,2,1595745
n4096-p1-sqlite,mixed,2,1179388
n4096-p1-sqlite,join,3,3471042
n4096-p1-sqlite,anti,3,1604088
n4096-p1-sqlite,mixed,3,1335603
n4096-p1-sqlite,join,4,3543601
n4096-p1-sqlite,anti,4,1567503
n4096-p1-sqlite,mixed,4,1255863
n4096-p1-sqlite,join,5,3570972
n4096-p1-sqlite,anti,5,1591629
n4096-p1-sqlite,mixed,5,1188141
n4096-p1-sqlite,join,6,3604093
n4096-p1-sqlite,anti,6,1645791
n4096-p1-sqlite,mixed,6,1468643
n4096-p1-sqlite,join,7,3699156
n4096-p1-sqlite,anti,7,1965693
n4096-p1-sqlite,mixed,7,1214511
n4096-p1-sqlite,reopen,-1,21571736
n4096-p1-sqlite,left,-1,598662
n4096-p1-sqlite,right,-1,233191
n4096-p1-sqlite,final_join,-1,3574939
n4096-p1-sqlite,final_anti,-1,1585740
n4096-p1-sqlite,history_admit,-1,110156
n4096-p1-sqlite,history_left,-1,659494
n4096-p1-sqlite,history_right,-1,415216
n4096-p1-sqlite,history_join,-1,4087551
n4096-p1-sqlite,history_anti,-1,1750879
n4096-p1-sqlite,receipts,-1,32649
n4096-p2-cfmd,seed,-1,65995099
n4096-p2-cfmd,join,0,4961559
n4096-p2-cfmd,anti,0,1796989
n4096-p2-cfmd,mixed,0,2654396
n4096-p2-cfmd,join,1,3690223
n4096-p2-cfmd,anti,1,1995238
n4096-p2-cfmd,mixed,1,1486691
n4096-p2-cfmd,join,2,3493366
n4096-p2-cfmd,anti,2,1865912
n4096-p2-cfmd,mixed,2,1194430
n4096-p2-cfmd,join,3,3241786
n4096-p2-cfmd,anti,3,2716365
n4096-p2-cfmd,mixed,3,1653107
n4096-p2-cfmd,join,4,3276589
n4096-p2-cfmd,anti,4,1754595
n4096-p2-cfmd,mixed,4,1344166
n4096-p2-cfmd,join,5,3297380
n4096-p2-cfmd,anti,5,1719161
n4096-p2-cfmd,mixed,5,1436164
n4096-p2-cfmd,join,6,4102704
n4096-p2-cfmd,anti,6,1549386
n4096-p2-cfmd,mixed,6,1495635
n4096-p2-cfmd,join,7,3441387
n4096-p2-cfmd,anti,7,1545619
n4096-p2-cfmd,mixed,7,3572024
n4096-p2-cfmd,reopen,-1,23996511
n4096-p2-cfmd,left,-1,783140
n4096-p2-cfmd,right,-1,238340
n4096-p2-cfmd,final_join,-1,3674559
n4096-p2-cfmd,final_anti,-1,2311915
n4096-p2-cfmd,history_admit,-1,268184
n4096-p2-cfmd,history_left,-1,699404
n4096-p2-cfmd,history_right,-1,270297
n4096-p2-cfmd,history_join,-1,4285981
n4096-p2-cfmd,history_anti,-1,2341820
n4096-p2-cfmd,receipts,-1,47822
n4096-p2-sqlite,seed,-1,64163438
n4096-p2-sqlite,join,0,4760465
n4096-p2-sqlite,anti,0,1682696
n4096-p2-sqlite,mixed,0,1398839
n4096-p2-sqlite,join,1,3870615
n4096-p2-sqlite,anti,1,2056059
n4096-p2-sqlite,mixed,1,1543096
n4096-p2-sqlite,join,2,3789412
n4096-p2-sqlite,anti,2,1584098
n4096-p2-sqlite,mixed,2,1349134
n4096-p2-sqlite,join,3,3555579
n4096-p2-sqlite,anti,3,1654023
n4096-p2-sqlite,mixed,3,1322334
n4096-p2-sqlite,join,4,3670673
n4096-p2-sqlite,anti,4,1593422
n4096-p2-sqlite,mixed,4,1262543
n4096-p2-sqlite,join,5,3817484
n4096-p2-sqlite,anti,5,1755746
n4096-p2-sqlite,mixed,5,1351187
n4096-p2-sqlite,join,6,3820799
n4096-p2-sqlite,anti,6,1717279
n4096-p2-sqlite,mixed,6,1632331
n4096-p2-sqlite,join,7,3530201
n4096-p2-sqlite,anti,7,1693853
n4096-p2-sqlite,mixed,7,1506591
n4096-p2-sqlite,reopen,-1,21794432
n4096-p2-sqlite,left,-1,589619
n4096-p2-sqlite,right,-1,248355
n4096-p2-sqlite,final_join,-1,3929643
n4096-p2-sqlite,final_anti,-1,1550807
n4096-p2-sqlite,history_admit,-1,107301
n4096-p2-sqlite,history_left,-1,683931
n4096-p2-sqlite,history_right,-1,327784
n4096-p2-sqlite,history_join,-1,4073791
n4096-p2-sqlite,history_anti,-1,1698640
n4096-p2-sqlite,receipts,-1,31467
n4096-p3-cfmd,seed,-1,62886142
n4096-p3-cfmd,join,0,4998144
n4096-p3-cfmd,anti,0,1731019
n4096-p3-cfmd,mixed,0,1270425
n4096-p3-cfmd,join,1,3506055
n4096-p3-cfmd,anti,1,1611128
n4096-p3-cfmd,mixed,1,1483827
n4096-p3-cfmd,join,2,3380155
n4096-p3-cfmd,anti,2,1911912
n4096-p3-cfmd,mixed,2,1322163
n4096-p3-cfmd,join,3,3775251
n4096-p3-cfmd,anti,3,1707625
n4096-p3-cfmd,mixed,3,1497167
n4096-p3-cfmd,join,4,4024095
n4096-p3-cfmd,anti,4,1586321
n4096-p3-cfmd,mixed,4,1671279
n4096-p3-cfmd,join,5,3800579
n4096-p3-cfmd,anti,5,1644549
n4096-p3-cfmd,mixed,5,1827034
n4096-p3-cfmd,join,6,3898767
n4096-p3-cfmd,anti,6,2123621
n4096-p3-cfmd,mixed,6,2661302
n4096-p3-cfmd,join,7,3889553
n4096-p3-cfmd,anti,7,1776608
n4096-p3-cfmd,mixed,7,1566031
n4096-p3-cfmd,reopen,-1,30150567
n4096-p3-cfmd,left,-1,646114
n4096-p3-cfmd,right,-1,219080
n4096-p3-cfmd,final_join,-1,4444119
n4096-p3-cfmd,final_anti,-1,1728275
n4096-p3-cfmd,history_admit,-1,159621
n4096-p3-cfmd,history_left,-1,762660
n4096-p3-cfmd,history_right,-1,1048651
n4096-p3-cfmd,history_join,-1,4360793
n4096-p3-cfmd,history_anti,-1,2528241
n4096-p3-cfmd,receipts,-1,54993
n4096-p3-sqlite,seed,-1,71812817
n4096-p3-sqlite,join,0,4028002
n4096-p3-sqlite,anti,0,1662776
n4096-p3-sqlite,mixed,0,1206359
n4096-p3-sqlite,join,1,3837004
n4096-p3-sqlite,anti,1,1635966
n4096-p3-sqlite,mixed,1,1242313
n4096-p3-sqlite,join,2,3528519
n4096-p3-sqlite,anti,2,1640813
n4096-p3-sqlite,mixed,2,1322423
n4096-p3-sqlite,join,3,3560697
n4096-p3-sqlite,anti,3,1629206
n4096-p3-sqlite,mixed,3,1316124
n4096-p3-sqlite,join,4,3739247
n4096-p3-sqlite,anti,4,1690788
n4096-p3-sqlite,mixed,4,1215723
n4096-p3-sqlite,join,5,3444993
n4096-p3-sqlite,anti,5,1541223
n4096-p3-sqlite,mixed,5,1229283
n4096-p3-sqlite,join,6,3387986
n4096-p3-sqlite,anti,6,1590117
n4096-p3-sqlite,mixed,6,1385879
n4096-p3-sqlite,join,7,3403030
n4096-p3-sqlite,anti,7,1579430
n4096-p3-sqlite,mixed,7,1200670
n4096-p3-sqlite,reopen,-1,32390265
n4096-p3-sqlite,left,-1,633344
n4096-p3-sqlite,right,-1,285821
n4096-p3-sqlite,final_join,-1,4654937
n4096-p3-sqlite,final_anti,-1,1719411
n4096-p3-sqlite,history_admit,-1,168574
n4096-p3-sqlite,history_left,-1,1335093
n4096-p3-sqlite,history_right,-1,364019
n4096-p3-sqlite,history_join,-1,3777254
n4096-p3-sqlite,history_anti,-1,1856399
n4096-p3-sqlite,receipts,-1,43565
```
### c1705-sqlite/scalar
SHA256 14db3b0218428798d075c4ec931513905c012399ad536d0d3f12a9677b020bb4
```csv
n,pair,order,engine,op,cycle,ns,included
4096,0,AB,A,delete,0,1234333,0
4096,0,AB,A,delete,1,1218619,0
4096,0,AB,A,delete,2,1206351,1
4096,0,AB,A,delete,3,1186611,1
4096,0,AB,A,delete,4,1467900,1
4096,0,AB,A,delete,5,1281264,1
4096,0,AB,A,delete,6,1275805,1
4096,0,AB,A,delete,7,1173070,1
4096,0,AB,A,delta,33,44086,0
4096,0,AB,A,delta,34,23536,0
4096,0,AB,A,delta,35,32549,0
4096,0,AB,A,delta,36,24857,0
4096,0,AB,A,delta,37,52269,0
4096,0,AB,A,delta,38,26730,0
4096,0,AB,A,delta,39,27081,0
4096,0,AB,A,delta,40,22954,0
4096,0,AB,A,delta,41,33491,0
4096,0,AB,A,delta,42,25178,0
4096,0,AB,A,delta,43,28093,0
4096,0,AB,A,delta,44,26570,0
4096,0,AB,A,delta,45,29705,1
4096,0,AB,A,delta,46,24928,1
4096,0,AB,A,delta,47,34392,1
4096,0,AB,A,delta,48,25088,1
4096,0,AB,A,delta,49,26079,1
4096,0,AB,A,delta,50,25879,1
4096,0,AB,A,delta,51,55533,1
4096,0,AB,A,delta,52,25348,1
4096,0,AB,A,delta,53,32870,1
4096,0,AB,A,delta,54,25388,1
4096,0,AB,A,delta,55,26009,1
4096,0,AB,A,delta,56,25829,1
4096,0,AB,A,delta,57,28963,1
4096,0,AB,A,delta,58,26390,1
4096,0,AB,A,delta,59,38518,1
4096,0,AB,A,delta,60,32950,1
4096,0,AB,A,delta,61,31478,1
4096,0,AB,A,delta,62,30496,1
4096,0,AB,A,delta,63,31347,1
4096,0,AB,A,delta,64,25418,1
4096,0,AB,A,delta,65,41323,1
4096,0,AB,A,delta,66,30566,1
4096,0,AB,A,delta,67,29394,1
4096,0,AB,A,delta,68,30196,1
4096,0,AB,A,delta,69,52259,1
4096,0,AB,A,delta,70,30306,1
4096,0,AB,A,delta,71,39530,1
4096,0,AB,A,delta,72,28463,1
4096,0,AB,A,delta,73,29996,1
4096,0,AB,A,delta,74,53791,1
4096,0,AB,A,delta,75,30075,1
4096,0,AB,A,delta,76,28303,1
4096,0,AB,A,delta,77,37206,1
4096,0,AB,A,delta,78,27872,1
4096,0,AB,A,delta,79,28193,1
4096,0,AB,A,delta,80,29935,1
4096,0,AB,A,filter,0,347945,0
4096,0,AB,A,filter,1,356979,0
4096,0,AB,A,filter,2,425342,1
4096,0,AB,A,filter,3,394385,1
4096,0,AB,A,filter,4,358541,1
4096,0,AB,A,filter,5,375928,1
4096,0,AB,A,filter,6,368887,1
4096,0,AB,A,filter,7,407676,1
4096,0,AB,A,history,0,627097,1
4096,0,AB,A,history_point,0,274794,1
4096,0,AB,A,insert,0,1350708,0
4096,0,AB,A,insert,1,1267093,0
4096,0,AB,A,insert,2,1744183,1
4096,0,AB,A,insert,3,1524331,1
4096,0,AB,A,insert,4,1591442,1
4096,0,AB,A,insert,5,1778354,1
4096,0,AB,A,insert,6,1280132,1
4096,0,AB,A,insert,7,1274844,1
4096,0,AB,A,inverse,0,1292210,0
4096,0,AB,A,inverse,1,1487174,0
4096,0,AB,A,inverse,2,1305731,1
4096,0,AB,A,inverse,3,1184567,1
4096,0,AB,A,inverse,4,1659144,1
4096,0,AB,A,inverse,5,1239070,1
4096,0,AB,A,inverse,6,1268554,1
4096,0,AB,A,inverse,7,1195184,1
4096,0,AB,A,mixed,0,1376788,0
4096,0,AB,A,mixed,1,1549409,0
4096,0,AB,A,mixed,2,1392401,1
4096,0,AB,A,mixed,3,1265440,1
4096,0,AB,A,mixed,4,2088398,1
4096,0,AB,A,mixed,5,1720146,1
4096,0,AB,A,mixed,6,1311389,1
4096,0,AB,A,mixed,7,1433504,1
4096,0,AB,A,point,0,23355,0
4096,0,AB,A,point,1,24557,0
4096,0,AB,A,point,2,25929,1
4096,0,AB,A,point,3,26279,1
4096,0,AB,A,point,4,26800,1
4096,0,AB,A,point,5,33621,1
4096,0,AB,A,point,6,32930,1
4096,0,AB,A,point,7,32849,1
4096,0,AB,A,redo,0,1336537,0
4096,0,AB,A,redo,1,1453083,0
4096,0,AB,A,redo,2,1290678,1
4096,0,AB,A,redo,3,1423919,1
4096,0,AB,A,redo,4,1501446,1
4096,0,AB,A,redo,5,1346091,1
4096,0,AB,A,redo,6,1242004,1
4096,0,AB,A,redo,7,1486093,1
4096,0,AB,A,reopen,0,30292741,1
4096,0,AB,A,retry,0,27201,0
4096,0,AB,A,retry,1,26380,0
4096,0,AB,A,retry,2,27461,1
4096,0,AB,A,retry,3,28884,1
4096,0,AB,A,retry,4,54492,1
4096,0,AB,A,retry,5,29595,1
4096,0,AB,A,retry,6,29865,1
4096,0,AB,A,retry,7,29034,1
4096,0,AB,A,seed,0,134638030,1
4096,0,AB,A,top,0,354295,0
4096,0,AB,A,top,1,338071,0
4096,0,AB,A,top,2,354656,1
4096,0,AB,A,top,3,325541,1
4096,0,AB,A,top,4,538032,1
4096,0,AB,A,top,5,337650,1
4096,0,AB,A,top,6,322867,1
4096,0,AB,A,top,7,335516,1
4096,0,AB,A,update,0,1322166,0
4096,0,AB,A,update,1,1157447,0
4096,0,AB,A,update,2,1600125,1
4096,0,AB,A,update,3,1655889,1
4096,0,AB,A,update,4,1709931,1
4096,0,AB,A,update,5,1620265,1
4096,0,AB,A,update,6,1272741,1
4096,0,AB,A,update,7,1195194,1
4096,0,AB,A,watch_init,0,2125348,1
4096,0,AB,B,delete,0,700768,0
4096,0,AB,B,delete,1,479483,0
4096,0,AB,B,delete,2,456750,1
4096,0,AB,B,delete,3,500335,1
4096,0,AB,B,delete,4,436128,1
4096,0,AB,B,delete,5,481377,1
4096,0,AB,B,delete,6,797042,1
4096,0,AB,B,delete,7,509029,1
4096,0,AB,B,delta,33,41853,0
4096,0,AB,B,delta,34,14071,0
4096,0,AB,B,delta,35,29435,0
4096,0,AB,B,delta,36,26029,0
4096,0,AB,B,delta,37,22925,0
4096,0,AB,B,delta,38,23315,0
4096,0,AB,B,delta,39,23756,0
4096,0,AB,B,delta,40,13410,0
4096,0,AB,B,delta,41,25378,0
4096,0,AB,B,delta,42,24767,0
4096,0,AB,B,delta,43,21252,0
4096,0,AB,B,delta,44,24687,0
4096,0,AB,B,delta,45,23796,1
4096,0,AB,B,delta,46,12820,1
4096,0,AB,B,delta,47,24156,1
4096,0,AB,B,delta,48,23606,1
4096,0,AB,B,delta,49,23095,1
4096,0,AB,B,delta,50,26159,1
4096,0,AB,B,delta,51,25889,1
4096,0,AB,B,delta,52,14281,1
4096,0,AB,B,delta,53,24407,1
4096,0,AB,B,delta,54,23084,1
4096,0,AB,B,delta,55,21082,1
4096,0,AB,B,delta,56,110386,1
4096,0,AB,B,delta,57,24998,1
4096,0,AB,B,delta,58,12940,1
4096,0,AB,B,delta,59,24157,1
4096,0,AB,B,delta,60,45499,1
4096,0,AB,B,delta,61,27221,1
4096,0,AB,B,delta,62,54822,1
4096,0,AB,B,delta,63,26270,1
4096,0,AB,B,delta,64,13500,1
4096,0,AB,B,delta,65,25779,1
4096,0,AB,B,delta,66,22855,1
4096,0,AB,B,delta,67,21863,1
4096,0,AB,B,delta,68,22794,1
4096,0,AB,B,delta,69,23385,1
4096,0,AB,B,delta,70,13120,1
4096,0,AB,B,delta,71,23776,1
4096,0,AB,B,delta,72,28082,1
4096,0,AB,B,delta,73,25739,1
4096,0,AB,B,delta,74,26830,1
4096,0,AB,B,delta,75,24126,1
4096,0,AB,B,delta,76,12969,1
4096,0,AB,B,delta,77,24948,1
4096,0,AB,B,delta,78,22143,1
4096,0,AB,B,delta,79,23125,1
4096,0,AB,B,delta,80,23675,1
4096,0,AB,B,filter,0,138870,0
4096,0,AB,B,filter,1,139360,0
4096,0,AB,B,filter,2,136285,1
4096,0,AB,B,filter,3,147222,1
4096,0,AB,B,filter,4,136957,1
4096,0,AB,B,filter,5,270087,1
4096,0,AB,B,filter,6,136096,1
4096,0,AB,B,filter,7,137187,1
4096,0,AB,B,history,0,833748,1
4096,0,AB,B,history_point,0,14221,1
4096,0,AB,B,insert,0,600136,0
4096,0,AB,B,insert,1,598624,0
4096,0,AB,B,insert,2,699736,1
4096,0,AB,B,insert,3,700928,1
4096,0,AB,B,insert,4,635690,1
4096,0,AB,B,insert,5,678725,1
4096,0,AB,B,insert,6,617351,1
4096,0,AB,B,insert,7,621698,1
4096,0,AB,B,inverse,0,566836,0
4096,0,AB,B,inverse,1,536450,0
4096,0,AB,B,inverse,2,646466,1
4096,0,AB,B,inverse,3,490971,1
4096,0,AB,B,inverse,4,586701,1
4096,0,AB,B,inverse,5,519945,1
4096,0,AB,B,inverse,6,656020,1
4096,0,AB,B,inverse,7,502368,1
4096,0,AB,B,mixed,0,625148,0
4096,0,AB,B,mixed,1,591864,0
4096,0,AB,B,mixed,2,545823,1
4096,0,AB,B,mixed,3,581077,1
4096,0,AB,B,mixed,4,605645,1
4096,0,AB,B,mixed,5,546304,1
4096,0,AB,B,mixed,6,625484,1
4096,0,AB,B,mixed,7,557041,1
4096,0,AB,B,point,0,9163,0
4096,0,AB,B,point,1,5137,0
4096,0,AB,B,point,2,5338,1
4096,0,AB,B,point,3,5458,1
4096,0,AB,B,point,4,6180,1
4096,0,AB,B,point,5,8263,1
4096,0,AB,B,point,6,4727,1
4096,0,AB,B,point,7,5539,1
4096,0,AB,B,redo,0,541478,0
4096,0,AB,B,redo,1,534097,0
4096,0,AB,B,redo,2,464010,1
4096,0,AB,B,redo,3,444330,1
4096,0,AB,B,redo,4,484561,1
4096,0,AB,B,redo,5,807910,1
4096,0,AB,B,redo,6,521056,1
4096,0,AB,B,redo,7,506384,1
4096,0,AB,B,reopen,0,1076965,1
4096,0,AB,B,retry,0,15914,0
4096,0,AB,B,retry,1,15964,0
4096,0,AB,B,retry,2,15303,1
4096,0,AB,B,retry,3,17566,1
4096,0,AB,B,retry,4,16826,1
4096,0,AB,B,retry,5,16084,1
4096,0,AB,B,retry,6,16265,1
4096,0,AB,B,retry,7,15643,1
4096,0,AB,B,seed,0,42536801,1
4096,0,AB,B,top,0,343449,0
4096,0,AB,B,top,1,322977,0
4096,0,AB,B,top,2,323679,1
4096,0,AB,B,top,3,324860,1
4096,0,AB,B,top,4,321285,1
4096,0,AB,B,top,5,338301,1
4096,0,AB,B,top,6,330809,1
4096,0,AB,B,top,7,332912,1
4096,0,AB,B,update,0,683492,0
4096,0,AB,B,update,1,447245,0
4096,0,AB,B,update,2,442368,1
4096,0,AB,B,update,3,510381,1
4096,0,AB,B,update,4,442648,1
4096,0,AB,B,update,5,462779,1
4096,0,AB,B,update,6,574647,1
4096,0,AB,B,update,7,529669,1
4096,0,AB,B,watch_init,0,395137,1
4096,1,BA,B,delete,0,589970,0
4096,1,BA,B,delete,1,553486,0
4096,1,BA,B,delete,2,419633,1
4096,1,BA,B,delete,3,446735,1
4096,1,BA,B,delete,4,393654,1
4096,1,BA,B,delete,5,408397,1
4096,1,BA,B,delete,6,500396,1
4096,1,BA,B,delete,7,714699,1
4096,1,BA,B,delta,33,28794,0
4096,1,BA,B,delta,34,15042,0
4096,1,BA,B,delta,35,27001,0
4096,1,BA,B,delta,36,25488,0
4096,1,BA,B,delta,37,26650,0
4096,1,BA,B,delta,38,24918,0
4096,1,BA,B,delta,39,25308,0
4096,1,BA,B,delta,40,14261,0
4096,1,BA,B,delta,41,26530,0
4096,1,BA,B,delta,42,24728,0
4096,1,BA,B,delta,43,25078,0
4096,1,BA,B,delta,44,25058,0
4096,1,BA,B,delta,45,29284,1
4096,1,BA,B,delta,46,14452,1
4096,1,BA,B,delta,47,25018,1
4096,1,BA,B,delta,48,25889,1
4096,1,BA,B,delta,49,24937,1
4096,1,BA,B,delta,50,131319,1
4096,1,BA,B,delta,51,25338,1
4096,1,BA,B,delta,52,14112,1
4096,1,BA,B,delta,53,26780,1
4096,1,BA,B,delta,54,23856,1
4096,1,BA,B,delta,55,22454,1
4096,1,BA,B,delta,56,27201,1
4096,1,BA,B,delta,57,25539,1
4096,1,BA,B,delta,58,13320,1
4096,1,BA,B,delta,59,25499,1
4096,1,BA,B,delta,60,21993,1
4096,1,BA,B,delta,61,24176,1
4096,1,BA,B,delta,62,46110,1
4096,1,BA,B,delta,63,24757,1
4096,1,BA,B,delta,64,13030,1
4096,1,BA,B,delta,65,24337,1
4096,1,BA,B,delta,66,22394,1
4096,1,BA,B,delta,67,22043,1
4096,1,BA,B,delta,68,21903,1
4096,1,BA,B,delta,69,50206,1
4096,1,BA,B,delta,70,13139,1
4096,1,BA,B,delta,71,25198,1
4096,1,BA,B,delta,72,21612,1
4096,1,BA,B,delta,73,22825,1
4096,1,BA,B,delta,74,24517,1
4096,1,BA,B,delta,75,23596,1
4096,1,BA,B,delta,76,13100,1
4096,1,BA,B,delta,77,26159,1
4096,1,BA,B,delta,78,23576,1
4096,1,BA,B,delta,79,24707,1
4096,1,BA,B,delta,80,22084,1
4096,1,BA,B,filter,0,138809,0
4096,1,BA,B,filter,1,136366,0
4096,1,BA,B,filter,2,135995,1
4096,1,BA,B,filter,3,137818,1
4096,1,BA,B,filter,4,143787,1
4096,1,BA,B,filter,5,141204,1
4096,1,BA,B,filter,6,140372,1
4096,1,BA,B,filter,7,141664,1
4096,1,BA,B,history,0,805055,1
4096,1,BA,B,history_point,0,39600,1
4096,1,BA,B,insert,0,567667,0
4096,1,BA,B,insert,1,586405,0
4096,1,BA,B,insert,2,801620,1
4096,1,BA,B,insert,3,572925,1
4096,1,BA,B,insert,4,726957,1
4096,1,BA,B,insert,5,640647,1
4096,1,BA,B,insert,6,576370,1
4096,1,BA,B,insert,7,586415,1
4096,1,BA,B,inverse,0,521136,0
4096,1,BA,B,inverse,1,564052,0
4096,1,BA,B,inverse,2,586125,1
4096,1,BA,B,inverse,3,485883,1
4096,1,BA,B,inverse,4,552283,1
4096,1,BA,B,inverse,5,494686,1
4096,1,BA,B,inverse,6,483440,1
4096,1,BA,B,inverse,7,545864,1
4096,1,BA,B,mixed,0,509860,0
4096,1,BA,B,mixed,1,535428,0
4096,1,BA,B,mixed,2,621418,1
4096,1,BA,B,mixed,3,539705,1
4096,1,BA,B,mixed,4,599835,1
4096,1,BA,B,mixed,5,554597,1
4096,1,BA,B,mixed,6,536901,1
4096,1,BA,B,mixed,7,777604,1
4096,1,BA,B,point,0,8883,0
4096,1,BA,B,point,1,5018,0
4096,1,BA,B,point,2,5178,1
4096,1,BA,B,point,3,5939,1
4096,1,BA,B,point,4,6039,1
4096,1,BA,B,point,5,6590,1
4096,1,BA,B,point,6,4818,1
4096,1,BA,B,point,7,4597,1
4096,1,BA,B,redo,0,560616,0
4096,1,BA,B,redo,1,522118,0
4096,1,BA,B,redo,2,635359,1
4096,1,BA,B,redo,3,500455,1
4096,1,BA,B,redo,4,412282,1
4096,1,BA,B,redo,5,437089,1
4096,1,BA,B,redo,6,510070,1
4096,1,BA,B,redo,7,414806,1
4096,1,BA,B,reopen,0,1080311,1
4096,1,BA,B,retry,0,18448,0
4096,1,BA,B,retry,1,18318,0
4096,1,BA,B,retry,2,16966,1
4096,1,BA,B,retry,3,18969,1
4096,1,BA,B,retry,4,16104,1
4096,1,BA,B,retry,5,15724,1
4096,1,BA,B,retry,6,16905,1
4096,1,BA,B,retry,7,16485,1
4096,1,BA,B,seed,0,42130808,1
4096,1,BA,B,top,0,380955,0
4096,1,BA,B,top,1,363799,0
4096,1,BA,B,top,2,322978,1
4096,1,BA,B,top,3,368366,1
4096,1,BA,B,top,4,328716,1
4096,1,BA,B,top,5,332542,1
4096,1,BA,B,top,6,360404,1
4096,1,BA,B,top,7,356829,1
4096,1,BA,B,update,0,602930,0
4096,1,BA,B,update,1,708289,0
4096,1,BA,B,update,2,644753,1
4096,1,BA,B,update,3,471061,1
4096,1,BA,B,update,4,465142,1
4096,1,BA,B,update,5,447465,1
4096,1,BA,B,update,6,634157,1
4096,1,BA,B,update,7,550370,1
4096,1,BA,B,watch_init,0,388857,1
4096,1,BA,A,delete,0,1218850,0
4096,1,BA,A,delete,1,1387314,0
4096,1,BA,A,delete,2,2143685,1
4096,1,BA,A,delete,3,1384870,1
4096,1,BA,A,delete,4,1529508,1
4096,1,BA,A,delete,5,1830964,1
4096,1,BA,A,delete,6,1467685,1
4096,1,BA,A,delete,7,1416018,1
4096,1,BA,A,delta,33,43666,0
4096,1,BA,A,delta,34,23175,0
4096,1,BA,A,delta,35,32819,0
4096,1,BA,A,delta,36,24957,0
4096,1,BA,A,delta,37,25949,0
4096,1,BA,A,delta,38,28784,0
4096,1,BA,A,delta,39,27903,0
4096,1,BA,A,delta,40,23326,0
4096,1,BA,A,delta,41,32970,0
4096,1,BA,A,delta,42,26179,0
4096,1,BA,A,delta,43,26570,0
4096,1,BA,A,delta,44,27612,0
4096,1,BA,A,delta,45,26941,1
4096,1,BA,A,delta,46,24277,1
4096,1,BA,A,delta,47,33431,1
4096,1,BA,A,delta,48,26130,1
4096,1,BA,A,delta,49,79821,1
4096,1,BA,A,delta,50,26219,1
4096,1,BA,A,delta,51,168675,1
4096,1,BA,A,delta,52,25288,1
4096,1,BA,A,delta,53,35644,1
4096,1,BA,A,delta,54,31007,1
4096,1,BA,A,delta,55,31027,1
4096,1,BA,A,delta,56,30596,1
4096,1,BA,A,delta,57,30165,1
4096,1,BA,A,delta,58,29234,1
4096,1,BA,A,delta,59,298441,1
4096,1,BA,A,delta,60,27071,1
4096,1,BA,A,delta,61,28193,1
4096,1,BA,A,delta,62,56936,1
4096,1,BA,A,delta,63,26089,1
4096,1,BA,A,delta,64,25538,1
4096,1,BA,A,delta,65,34152,1
4096,1,BA,A,delta,66,26540,1
4096,1,BA,A,delta,67,86651,1
4096,1,BA,A,delta,68,63476,1
4096,1,BA,A,delta,69,24757,1
4096,1,BA,A,delta,70,25078,1
4096,1,BA,A,delta,71,32869,1
4096,1,BA,A,delta,72,25138,1
4096,1,BA,A,delta,73,25548,1
4096,1,BA,A,delta,74,27331,1
4096,1,BA,A,delta,75,26379,1
4096,1,BA,A,delta,76,24678,1
4096,1,BA,A,delta,77,33410,1
4096,1,BA,A,delta,78,25408,1
4096,1,BA,A,delta,79,25218,1
4096,1,BA,A,delta,80,25489,1
4096,1,BA,A,filter,0,343489,0
4096,1,BA,A,filter,1,360293,0
4096,1,BA,A,filter,2,366493,1
4096,1,BA,A,filter,3,430600,1
4096,1,BA,A,filter,4,408196,1
4096,1,BA,A,filter,5,376679,1
4096,1,BA,A,filter,6,367365,1
4096,1,BA,A,filter,7,361906,1
4096,1,BA,A,history,0,2733426,1
4096,1,BA,A,history_point,0,254043,1
4096,1,BA,A,insert,0,1264148,0
4096,1,BA,A,insert,1,1469288,0
4096,1,BA,A,insert,2,1353503,1
4096,1,BA,A,insert,3,1444921,1
4096,1,BA,A,insert,4,1481517,1
4096,1,BA,A,insert,5,1631923,1
4096,1,BA,A,insert,6,1466884,1
4096,1,BA,A,insert,7,1413994,1
4096,1,BA,A,inverse,0,1416938,0
4096,1,BA,A,inverse,1,1557030,0
4096,1,BA,A,inverse,2,1627866,1
4096,1,BA,A,inverse,3,1484170,1
4096,1,BA,A,inverse,4,1799446,1
4096,1,BA,A,inverse,5,1527085,1
4096,1,BA,A,inverse,6,1367023,1
4096,1,BA,A,inverse,7,1388365,1
4096,1,BA,A,mixed,0,1230477,0
4096,1,BA,A,mixed,1,1519964,0
4096,1,BA,A,mixed,2,1377600,1
4096,1,BA,A,mixed,3,1776691,1
4096,1,BA,A,mixed,4,1397969,1
4096,1,BA,A,mixed,5,1767528,1
4096,1,BA,A,mixed,6,1501406,1
4096,1,BA,A,mixed,7,1551061,1
4096,1,BA,A,point,0,24087,0
4096,1,BA,A,point,1,24898,0
4096,1,BA,A,point,2,26750,1
4096,1,BA,A,point,3,26430,1
4096,1,BA,A,point,4,34412,1
4096,1,BA,A,point,5,33260,1
4096,1,BA,A,point,6,27321,1
4096,1,BA,A,point,7,28012,1
4096,1,BA,A,redo,0,1335967,0
4096,1,BA,A,redo,1,1531211,0
4096,1,BA,A,redo,2,1463438,1
4096,1,BA,A,redo,3,1560676,1
4096,1,BA,A,redo,4,1393473,1
4096,1,BA,A,redo,5,1606424,1
4096,1,BA,A,redo,6,1456999,1
4096,1,BA,A,redo,7,1256376,1
4096,1,BA,A,reopen,0,33614955,1
4096,1,BA,A,retry,0,26570,0
4096,1,BA,A,retry,1,50045,0
4096,1,BA,A,retry,2,27411,1
4096,1,BA,A,retry,3,29664,1
4096,1,BA,A,retry,4,31308,1
4096,1,BA,A,retry,5,29365,1
4096,1,BA,A,retry,6,26991,1
4096,1,BA,A,retry,7,26840,1
4096,1,BA,A,seed,0,105398288,1
4096,1,BA,A,top,0,297239,0
4096,1,BA,A,top,1,417320,0
4096,1,BA,A,top,2,306002,1
4096,1,BA,A,top,3,306593,1
4096,1,BA,A,top,4,324861,1
4096,1,BA,A,top,5,321845,1
4096,1,BA,A,top,6,336718,1
4096,1,BA,A,top,7,318200,1
4096,1,BA,A,update,0,1280943,0
4096,1,BA,A,update,1,1379071,0
4096,1,BA,A,update,2,1388165,1
4096,1,BA,A,update,3,1741829,1
4096,1,BA,A,update,4,1434415,1
4096,1,BA,A,update,5,1658683,1
4096,1,BA,A,update,6,1449237,1
4096,1,BA,A,update,7,1343108,1
4096,1,BA,A,watch_init,0,2065026,1
4096,2,AB,A,delete,0,1157998,0
4096,2,AB,A,delete,1,1011737,0
4096,2,AB,A,delete,2,957255,1
4096,2,AB,A,delete,3,1094876,1
4096,2,AB,A,delete,4,986283,1
4096,2,AB,A,delete,5,998411,1
4096,2,AB,A,delete,6,1367516,1
4096,2,AB,A,delete,7,1258382,1
4096,2,AB,A,delta,33,439033,0
4096,2,AB,A,delta,34,29134,0
4096,2,AB,A,delta,35,84217,0
4096,2,AB,A,delta,36,28663,0
4096,2,AB,A,delta,37,33520,0
4096,2,AB,A,delta,38,29876,0
4096,2,AB,A,delta,39,31347,0
4096,2,AB,A,delta,40,28233,0
4096,2,AB,A,delta,41,34672,0
4096,2,AB,A,delta,42,27181,0
4096,2,AB,A,delta,43,25489,0
4096,2,AB,A,delta,44,26390,0
4096,2,AB,A,delta,45,26350,1
4096,2,AB,A,delta,46,25469,1
4096,2,AB,A,delta,47,34883,1
4096,2,AB,A,delta,48,25528,1
4096,2,AB,A,delta,49,26059,1
4096,2,AB,A,delta,50,25909,1
4096,2,AB,A,delta,51,26050,1
4096,2,AB,A,delta,52,24837,1
4096,2,AB,A,delta,53,33560,1
4096,2,AB,A,delta,54,25448,1
4096,2,AB,A,delta,55,25788,1
4096,2,AB,A,delta,56,25499,1
4096,2,AB,A,delta,57,25749,1
4096,2,AB,A,delta,58,23626,1
4096,2,AB,A,delta,59,34652,1
4096,2,AB,A,delta,60,25348,1
4096,2,AB,A,delta,61,25939,1
4096,2,AB,A,delta,62,25959,1
4096,2,AB,A,delta,63,25028,1
4096,2,AB,A,delta,64,23956,1
4096,2,AB,A,delta,65,31577,1
4096,2,AB,A,delta,66,24226,1
4096,2,AB,A,delta,67,25729,1
4096,2,AB,A,delta,68,25468,1
4096,2,AB,A,delta,69,27842,1
4096,2,AB,A,delta,70,28262,1
4096,2,AB,A,delta,71,50627,1
4096,2,AB,A,delta,72,29014,1
4096,2,AB,A,delta,73,27301,1
4096,2,AB,A,delta,74,26139,1
4096,2,AB,A,delta,75,32329,1
4096,2,AB,A,delta,76,27982,1
4096,2,AB,A,delta,77,35443,1
4096,2,AB,A,delta,78,28963,1
4096,2,AB,A,delta,79,26059,1
4096,2,AB,A,delta,80,27451,1
4096,2,AB,A,filter,0,680537,0
4096,2,AB,A,filter,1,403138,0
4096,2,AB,A,filter,2,396438,1
4096,2,AB,A,filter,3,390567,1
4096,2,AB,A,filter,4,353591,1
4096,2,AB,A,filter,5,366181,1
4096,2,AB,A,filter,6,560953,1
4096,2,AB,A,filter,7,536346,1
4096,2,AB,A,history,0,822557,1
4096,2,AB,A,history_point,0,820894,1
4096,2,AB,A,insert,0,2394604,0
4096,2,AB,A,insert,1,1528487,0
4096,2,AB,A,insert,2,1400834,1
4096,2,AB,A,insert,3,1120064,1
4096,2,AB,A,insert,4,1065011,1
4096,2,AB,A,insert,5,1008737,1
4096,2,AB,A,insert,6,2775613,1
4096,2,AB,A,insert,7,1465644,1
4096,2,AB,A,inverse,0,2253371,0
4096,2,AB,A,inverse,1,1005307,0
4096,2,AB,A,inverse,2,1320383,1
4096,2,AB,A,inverse,3,1040294,1
4096,2,AB,A,inverse,4,1141866,1
4096,2,AB,A,inverse,5,1218321,1
4096,2,AB,A,inverse,6,1377470,1
4096,2,AB,A,inverse,7,1270530,1
4096,2,AB,A,mixed,0,1888801,0
4096,2,AB,A,mixed,1,1162744,0
4096,2,AB,A,mixed,2,1084797,1
4096,2,AB,A,mixed,3,1106133,1
4096,2,AB,A,mixed,4,1204551,1
4096,2,AB,A,mixed,5,1265903,1
4096,2,AB,A,mixed,6,5332426,1
4096,2,AB,A,mixed,7,1377241,1
4096,2,AB,A,point,0,345821,0
4096,2,AB,A,point,1,60201,0
4096,2,AB,A,point,2,28773,1
4096,2,AB,A,point,3,24727,1
4096,2,AB,A,point,4,26850,1
4096,2,AB,A,point,5,27501,1
4096,2,AB,A,point,6,25849,1
4096,2,AB,A,point,7,33210,1
4096,2,AB,A,redo,0,2763560,0
4096,2,AB,A,redo,1,1014952,0
4096,2,AB,A,redo,2,1159574,1
4096,2,AB,A,redo,3,1088887,1
4096,2,AB,A,redo,4,1187465,1
4096,2,AB,A,redo,5,1025942,1
4096,2,AB,A,redo,6,1347505,1
4096,2,AB,A,redo,7,1080123,1
4096,2,AB,A,reopen,0,35465018,1
4096,2,AB,A,retry,0,58088,0
4096,2,AB,A,retry,1,27452,0
4096,2,AB,A,retry,2,25549,1
4096,2,AB,A,retry,3,25528,1
4096,2,AB,A,retry,4,25959,1
4096,2,AB,A,retry,5,25859,1
4096,2,AB,A,retry,6,30095,1
4096,2,AB,A,retry,7,28182,1
4096,2,AB,A,seed,0,538508454,1
4096,2,AB,A,top,0,550091,0
4096,2,AB,A,top,1,467045,0
4096,2,AB,A,top,2,336277,1
4096,2,AB,A,top,3,319410,1
4096,2,AB,A,top,4,312911,1
4096,2,AB,A,top,5,312290,1
4096,2,AB,A,top,6,471318,1
4096,2,AB,A,top,7,363206,1
4096,2,AB,A,update,0,2345461,0
4096,2,AB,A,update,1,1197858,0
4096,2,AB,A,update,2,1111137,1
4096,2,AB,A,update,3,1005702,1
4096,2,AB,A,update,4,1007304,1
4096,2,AB,A,update,5,1011992,1
4096,2,AB,A,update,6,2334019,1
4096,2,AB,A,update,7,1236099,1
4096,2,AB,A,watch_init,0,8768714,1
4096,2,AB,B,delete,0,539911,0
4096,2,AB,B,delete,1,581734,0
4096,2,AB,B,delete,2,725861,1
4096,2,AB,B,delete,3,666643,1
4096,2,AB,B,delete,4,541133,1
4096,2,AB,B,delete,5,606522,1
4096,2,AB,B,delete,6,516256,1
4096,2,AB,B,delete,7,660783,1
4096,2,AB,B,delta,33,27581,0
4096,2,AB,B,delta,34,14872,0
4096,2,AB,B,delta,35,24697,0
4096,2,AB,B,delta,36,20651,0
4096,2,AB,B,delta,37,21553,0
4096,2,AB,B,delta,38,24737,0
4096,2,AB,B,delta,39,23395,0
4096,2,AB,B,delta,40,13641,0
4096,2,AB,B,delta,41,26139,0
4096,2,AB,B,delta,42,23626,0
4096,2,AB,B,delta,43,24917,0
4096,2,AB,B,delta,44,20801,0
4096,2,AB,B,delta,45,23245,1
4096,2,AB,B,delta,46,12939,1
4096,2,AB,B,delta,47,22794,1
4096,2,AB,B,delta,48,22514,1
4096,2,AB,B,delta,49,20481,1
4096,2,AB,B,delta,50,20882,1
4096,2,AB,B,delta,51,22433,1
4096,2,AB,B,delta,52,13531,1
4096,2,AB,B,delta,53,24817,1
4096,2,AB,B,delta,54,24516,1
4096,2,AB,B,delta,55,22834,1
4096,2,AB,B,delta,56,53090,1
4096,2,AB,B,delta,57,24427,1
4096,2,AB,B,delta,58,13641,1
4096,2,AB,B,delta,59,24086,1
4096,2,AB,B,delta,60,21252,1
4096,2,AB,B,delta,61,19660,1
4096,2,AB,B,delta,62,21001,1
4096,2,AB,B,delta,63,23525,1
4096,2,AB,B,delta,64,12609,1
4096,2,AB,B,delta,65,21542,1
4096,2,AB,B,delta,66,21072,1
4096,2,AB,B,delta,67,19590,1
4096,2,AB,B,delta,68,21312,1
4096,2,AB,B,delta,69,55533,1
4096,2,AB,B,delta,70,13220,1
4096,2,AB,B,delta,71,22885,1
4096,2,AB,B,delta,72,21222,1
4096,2,AB,B,delta,73,20731,1
4096,2,AB,B,delta,74,19249,1
4096,2,AB,B,delta,75,25598,1
4096,2,AB,B,delta,76,12609,1
4096,2,AB,B,delta,77,24828,1
4096,2,AB,B,delta,78,25127,1
4096,2,AB,B,delta,79,20060,1
4096,2,AB,B,delta,80,24937,1
4096,2,AB,B,filter,0,138938,0
4096,2,AB,B,filter,1,135574,0
4096,2,AB,B,filter,2,160892,1
4096,2,AB,B,filter,3,134842,1
4096,2,AB,B,filter,4,135543,1
4096,2,AB,B,filter,5,131808,1
4096,2,AB,B,filter,6,132950,1
4096,2,AB,B,filter,7,151378,1
4096,2,AB,B,history,0,781665,1
4096,2,AB,B,history_point,0,13039,1
4096,2,AB,B,insert,0,802125,0
4096,2,AB,B,insert,1,676086,0
4096,2,AB,B,insert,2,584679,1
4096,2,AB,B,insert,3,556256,1
4096,2,AB,B,insert,4,699562,1
4096,2,AB,B,insert,5,588505,1
4096,2,AB,B,insert,6,809527,1
4096,2,AB,B,insert,7,728105,1
4096,2,AB,B,inverse,0,669767,0
4096,2,AB,B,inverse,1,787343,0
4096,2,AB,B,inverse,2,548034,1
4096,2,AB,B,inverse,3,711520,1
4096,2,AB,B,inverse,4,535605,1
4096,2,AB,B,inverse,5,533131,1
4096,2,AB,B,inverse,6,602025,1
4096,2,AB,B,inverse,7,551930,1
4096,2,AB,B,mixed,0,677268,0
4096,2,AB,B,mixed,1,673213,0
4096,2,AB,B,mixed,2,690598,1
4096,2,AB,B,mixed,3,635305,1
4096,2,AB,B,mixed,4,622727,1
4096,2,AB,B,mixed,5,580903,1
4096,2,AB,B,mixed,6,582215,1
4096,2,AB,B,mixed,7,581364,1
4096,2,AB,B,point,0,10035,0
4096,2,AB,B,point,1,5508,0
4096,2,AB,B,point,2,4757,1
4096,2,AB,B,point,3,5128,1
4096,2,AB,B,point,4,5458,1
4096,2,AB,B,point,5,5028,1
4096,2,AB,B,point,6,5048,1
4096,2,AB,B,point,7,4637,1
4096,2,AB,B,redo,0,803428,0
4096,2,AB,B,redo,1,535114,0
4096,2,AB,B,redo,2,628435,1
4096,2,AB,B,redo,3,645590,1
4096,2,AB,B,redo,4,596047,1
4096,2,AB,B,redo,5,697118,1
4096,2,AB,B,redo,6,591309,1
4096,2,AB,B,redo,7,644899,1
4096,2,AB,B,reopen,0,1173855,1
4096,2,AB,B,retry,0,17226,0
4096,2,AB,B,retry,1,16595,0
4096,2,AB,B,retry,2,14281,1
4096,2,AB,B,retry,3,17747,1
4096,2,AB,B,retry,4,17156,1
4096,2,AB,B,retry,5,15484,1
4096,2,AB,B,retry,6,15503,1
4096,2,AB,B,retry,7,14372,1
4096,2,AB,B,seed,0,45539633,1
4096,2,AB,B,top,0,371088,0
4096,2,AB,B,top,1,329916,0
4096,2,AB,B,top,2,325008,1
4096,2,AB,B,top,3,322655,1
4096,2,AB,B,top,4,329235,1
4096,2,AB,B,top,5,319470,1
4096,2,AB,B,top,6,341584,1
4096,2,AB,B,top,7,325570,1
4096,2,AB,B,update,0,735446,0
4096,2,AB,B,update,1,622536,0
4096,2,AB,B,update,2,521494,1
4096,2,AB,B,update,3,806753,1
4096,2,AB,B,update,4,585170,1
4096,2,AB,B,update,5,532651,1
4096,2,AB,B,update,6,600012,1
4096,2,AB,B,update,7,566321,1
4096,2,AB,B,watch_init,0,413231,1
4096,3,BA,B,delete,0,495144,0
4096,3,BA,B,delete,1,723247,0
4096,3,BA,B,delete,2,404868,1
4096,3,BA,B,delete,3,444198,1
4096,3,BA,B,delete,4,390487,1
4096,3,BA,B,delete,5,1004370,1
4096,3,BA,B,delete,6,432039,1
4096,3,BA,B,delete,7,457798,1
4096,3,BA,B,delta,33,24688,0
4096,3,BA,B,delta,34,14081,0
4096,3,BA,B,delta,35,25768,0
4096,3,BA,B,delta,36,21663,0
4096,3,BA,B,delta,37,20271,0
4096,3,BA,B,delta,38,21252,0
4096,3,BA,B,delta,39,25408,0
4096,3,BA,B,delta,40,14742,0
4096,3,BA,B,delta,41,25388,0
4096,3,BA,B,delta,42,25098,0
4096,3,BA,B,delta,43,21993,0
4096,3,BA,B,delta,44,20330,0
4096,3,BA,B,delta,45,22133,1
4096,3,BA,B,delta,46,12659,1
4096,3,BA,B,delta,47,21943,1
4096,3,BA,B,delta,48,21393,1
4096,3,BA,B,delta,49,20040,1
4096,3,BA,B,delta,50,19299,1
4096,3,BA,B,delta,51,37877,1
4096,3,BA,B,delta,52,12148,1
4096,3,BA,B,delta,53,21683,1
4096,3,BA,B,delta,54,20992,1
4096,3,BA,B,delta,55,19369,1
4096,3,BA,B,delta,56,20320,1
4096,3,BA,B,delta,57,23145,1
4096,3,BA,B,delta,58,11818,1
4096,3,BA,B,delta,59,23295,1
4096,3,BA,B,delta,60,19740,1
4096,3,BA,B,delta,61,21192,1
4096,3,BA,B,delta,62,20261,1
4096,3,BA,B,delta,63,53280,1
4096,3,BA,B,delta,64,13049,1
4096,3,BA,B,delta,65,27501,1
4096,3,BA,B,delta,66,26750,1
4096,3,BA,B,delta,67,26910,1
4096,3,BA,B,delta,68,25999,1
4096,3,BA,B,delta,69,24537,1
4096,3,BA,B,delta,70,13581,1
4096,3,BA,B,delta,71,23195,1
4096,3,BA,B,delta,72,20561,1
4096,3,BA,B,delta,73,21242,1
4096,3,BA,B,delta,74,20060,1
4096,3,BA,B,delta,75,22253,1
4096,3,BA,B,delta,76,12639,1
4096,3,BA,B,delta,77,21742,1
4096,3,BA,B,delta,78,21613,1
4096,3,BA,B,delta,79,19819,1
4096,3,BA,B,delta,80,20951,1
4096,3,BA,B,filter,0,136335,0
4096,3,BA,B,filter,1,139560,0
4096,3,BA,B,filter,2,139780,1
4096,3,BA,B,filter,3,159761,1
4096,3,BA,B,filter,4,137997,1
4096,3,BA,B,filter,5,138899,1
4096,3,BA,B,filter,6,141462,1
4096,3,BA,B,filter,7,140461,1
4096,3,BA,B,history,0,788265,1
4096,3,BA,B,history_point,0,12819,1
4096,3,BA,B,insert,0,462716,0
4096,3,BA,B,insert,1,588675,0
4096,3,BA,B,insert,2,569837,1
4096,3,BA,B,insert,3,473262,1
4096,3,BA,B,insert,4,526191,1
4096,3,BA,B,insert,5,726292,1
4096,3,BA,B,insert,6,538380,1
4096,3,BA,B,insert,7,522576,1
4096,3,BA,B,inverse,0,382815,0
4096,3,BA,B,inverse,1,526672,0
4096,3,BA,B,inverse,2,434073,1
4096,3,BA,B,inverse,3,383547,1
4096,3,BA,B,inverse,4,471900,1
4096,3,BA,B,inverse,5,1051360,1
4096,3,BA,B,inverse,6,501194,1
4096,3,BA,B,inverse,7,536877,1
4096,3,BA,B,mixed,0,636156,0
4096,3,BA,B,mixed,1,904520,0
4096,3,BA,B,mixed,2,390557,1
4096,3,BA,B,mixed,3,417337,1
4096,3,BA,B,mixed,4,507273,1
4096,3,BA,B,mixed,5,1104120,1
4096,3,BA,B,mixed,6,739622,1
4096,3,BA,B,mixed,7,487934,1
4096,3,BA,B,point,0,8693,0
4096,3,BA,B,point,1,4727,0
4096,3,BA,B,point,2,4387,1
4096,3,BA,B,point,3,4236,1
4096,3,BA,B,point,4,4396,1
4096,3,BA,B,point,5,4267,1
4096,3,BA,B,point,6,6660,1
4096,3,BA,B,point,7,4677,1
4096,3,BA,B,redo,0,447213,0
4096,3,BA,B,redo,1,500432,0
4096,3,BA,B,redo,2,379070,1
4096,3,BA,B,redo,3,462715,1
4096,3,BA,B,redo,4,418930,1
4096,3,BA,B,redo,5,808516,1
4096,3,BA,B,redo,6,419681,1
4096,3,BA,B,redo,7,465940,1
4096,3,BA,B,reopen,0,1171191,1
4096,3,BA,B,retry,0,16585,0
4096,3,BA,B,retry,1,18808,0
4096,3,BA,B,retry,2,15323,1
4096,3,BA,B,retry,3,14231,1
4096,3,BA,B,retry,4,13751,1
4096,3,BA,B,retry,5,16895,1
4096,3,BA,B,retry,6,16655,1
4096,3,BA,B,retry,7,15584,1
4096,3,BA,B,seed,0,39897221,1
4096,3,BA,B,top,0,393481,0
4096,3,BA,B,top,1,869648,0
4096,3,BA,B,top,2,459811,1
4096,3,BA,B,top,3,331138,1
4096,3,BA,B,top,4,330447,1
4096,3,BA,B,top,5,348765,1
4096,3,BA,B,top,6,465159,1
4096,3,BA,B,top,7,354323,1
4096,3,BA,B,update,0,535315,0
4096,3,BA,B,update,1,606712,0
4096,3,BA,B,update,2,465580,1
4096,3,BA,B,update,3,459481,1
4096,3,BA,B,update,4,434272,1
4096,3,BA,B,update,5,488745,1
4096,3,BA,B,update,6,545049,1
4096,3,BA,B,update,7,527022,1
4096,3,BA,B,watch_init,0,386431,1
4096,3,BA,A,delete,0,1125873,0
4096,3,BA,A,delete,1,1108016,0
4096,3,BA,A,delete,2,1059262,1
4096,3,BA,A,delete,3,1179934,1
4096,3,BA,A,delete,4,1162127,1
4096,3,BA,A,delete,5,1098782,1
4096,3,BA,A,delete,6,1237861,1
4096,3,BA,A,delete,7,1158562,1
4096,3,BA,A,delta,33,51317,0
4096,3,BA,A,delta,34,56365,0
4096,3,BA,A,delta,35,39239,0
4096,3,BA,A,delta,36,28984,0
4096,3,BA,A,delta,37,29805,0
4096,3,BA,A,delta,38,29985,0
4096,3,BA,A,delta,39,31106,0
4096,3,BA,A,delta,40,27852,0
4096,3,BA,A,delta,41,39549,0
4096,3,BA,A,delta,42,29655,0
4096,3,BA,A,delta,43,29784,0
4096,3,BA,A,delta,44,30746,0
4096,3,BA,A,delta,45,30646,1
4096,3,BA,A,delta,46,28423,1
4096,3,BA,A,delta,47,40240,1
4096,3,BA,A,delta,48,28603,1
4096,3,BA,A,delta,49,30015,1
4096,3,BA,A,delta,50,28763,1
4096,3,BA,A,delta,51,30155,1
4096,3,BA,A,delta,52,27922,1
4096,3,BA,A,delta,53,37877,1
4096,3,BA,A,delta,54,29134,1
4096,3,BA,A,delta,55,29414,1
4096,3,BA,A,delta,56,29405,1
4096,3,BA,A,delta,57,29094,1
4096,3,BA,A,delta,58,26680,1
4096,3,BA,A,delta,59,36865,1
4096,3,BA,A,delta,60,28372,1
4096,3,BA,A,delta,61,28893,1
4096,3,BA,A,delta,62,28422,1
4096,3,BA,A,delta,63,30596,1
4096,3,BA,A,delta,64,26840,1
4096,3,BA,A,delta,65,36725,1
4096,3,BA,A,delta,66,29564,1
4096,3,BA,A,delta,67,29344,1
4096,3,BA,A,delta,68,54532,1
4096,3,BA,A,delta,69,29935,1
4096,3,BA,A,delta,70,28293,1
4096,3,BA,A,delta,71,36736,1
4096,3,BA,A,delta,72,27972,1
4096,3,BA,A,delta,73,29795,1
4096,3,BA,A,delta,74,28693,1
4096,3,BA,A,delta,75,27601,1
4096,3,BA,A,delta,76,27571,1
4096,3,BA,A,delta,77,38108,1
4096,3,BA,A,delta,78,43766,1
4096,3,BA,A,delta,79,28623,1
4096,3,BA,A,delta,80,29274,1
4096,3,BA,A,filter,0,343336,0
4096,3,BA,A,filter,1,508575,0
4096,3,BA,A,filter,2,440012,1
4096,3,BA,A,filter,3,371839,1
4096,3,BA,A,filter,4,367953,1
4096,3,BA,A,filter,5,458399,1
4096,3,BA,A,filter,6,397367,1
4096,3,BA,A,filter,7,360051,1
4096,3,BA,A,history,0,720874,1
4096,3,BA,A,history_point,0,278519,1
4096,3,BA,A,insert,0,1232403,0
4096,3,BA,A,insert,1,1170810,0
4096,3,BA,A,insert,2,1237730,1
4096,3,BA,A,insert,3,1116829,1
4096,3,BA,A,insert,4,1145472,1
4096,3,BA,A,insert,5,1113845,1
4096,3,BA,A,insert,6,1254747,1
4096,3,BA,A,insert,7,1193905,1
4096,3,BA,A,inverse,0,1229949,0
4096,3,BA,A,inverse,1,1174005,0
4096,3,BA,A,inverse,2,1141827,1
4096,3,BA,A,inverse,3,1060014,1
4096,3,BA,A,inverse,4,1128917,1
4096,3,BA,A,inverse,5,1200265,1
4096,3,BA,A,inverse,6,1305693,1
4096,3,BA,A,inverse,7,1367496,1
4096,3,BA,A,mixed,0,1487957,0
4096,3,BA,A,mixed,1,1570962,0
4096,3,BA,A,mixed,2,1330090,1
4096,3,BA,A,mixed,3,1119743,1
4096,3,BA,A,mixed,4,1406635,1
4096,3,BA,A,mixed,5,1199042,1
4096,3,BA,A,mixed,6,1180966,1
4096,3,BA,A,mixed,7,1252353,1
4096,3,BA,A,point,0,22814,0
4096,3,BA,A,point,1,27822,0
4096,3,BA,A,point,2,29544,1
4096,3,BA,A,point,3,29133,1
4096,3,BA,A,point,4,31848,1
4096,3,BA,A,point,5,28583,1
4096,3,BA,A,point,6,31106,1
4096,3,BA,A,point,7,31548,1
4096,3,BA,A,redo,0,1305342,0
4096,3,BA,A,redo,1,1240845,0
4096,3,BA,A,redo,2,1172904,1
4096,3,BA,A,redo,3,1133894,1
4096,3,BA,A,redo,4,1206634,1
4096,3,BA,A,redo,5,1127525,1
4096,3,BA,A,redo,6,1292603,1
4096,3,BA,A,redo,7,1211892,1
4096,3,BA,A,reopen,0,29161351,1
4096,3,BA,A,retry,0,29845,0
4096,3,BA,A,retry,1,29054,0
4096,3,BA,A,retry,2,28522,1
4096,3,BA,A,retry,3,28273,1
4096,3,BA,A,retry,4,27431,1
4096,3,BA,A,retry,5,27482,1
4096,3,BA,A,retry,6,27702,1
4096,3,BA,A,retry,7,28893,1
4096,3,BA,A,seed,0,98850694,1
4096,3,BA,A,top,0,317407,0
4096,3,BA,A,top,1,324177,0
4096,3,BA,A,top,2,326180,1
4096,3,BA,A,top,3,354483,1
4096,3,BA,A,top,4,307342,1
4096,3,BA,A,top,5,310647,1
4096,3,BA,A,top,6,334152,1
4096,3,BA,A,top,7,345289,1
4096,3,BA,A,update,0,1105172,0
4096,3,BA,A,update,1,1143659,0
4096,3,BA,A,update,2,1163329,1
4096,3,BA,A,update,3,1208547,1
4096,3,BA,A,update,4,1104871,1
4096,3,BA,A,update,5,1127105,1
4096,3,BA,A,update,6,1048597,1
4096,3,BA,A,update,7,1260205,1
4096,3,BA,A,watch_init,0,2306598,1
```
### c1705-sqlite/gamma
```csv
run,op,cycle,ns
n4096-p0-cfmd,seed,-1,61265297
n4096-p0-cfmd,join,0,4234126
n4096-p0-cfmd,anti,0,1749219
n4096-p0-cfmd,mixed,0,1390050
n4096-p0-cfmd,join,1,3510758
n4096-p0-cfmd,anti,1,1583581
n4096-p0-cfmd,mixed,1,1337981
n4096-p0-cfmd,join,2,3485571
n4096-p0-cfmd,anti,2,1567807
n4096-p0-cfmd,mixed,2,1187776
n4096-p0-cfmd,join,3,3429205
n4096-p0-cfmd,anti,3,1574437
n4096-p0-cfmd,mixed,3,1272173
n4096-p0-cfmd,join,4,3444649
n4096-p0-cfmd,anti,4,1641438
n4096-p0-cfmd,mixed,4,1175037
n4096-p0-cfmd,join,5,3435645
n4096-p0-cfmd,anti,5,1562068
n4096-p0-cfmd,mixed,5,1436680
n4096-p0-cfmd,join,6,3614954
n4096-p0-cfmd,anti,6,1578383
n4096-p0-cfmd,mixed,6,1379574
n4096-p0-cfmd,join,7,3432841
n4096-p0-cfmd,anti,7,1552163
n4096-p0-cfmd,mixed,7,1114516
n4096-p0-cfmd,reopen,-1,21493283
n4096-p0-cfmd,left,-1,597428
n4096-p0-cfmd,right,-1,221763
n4096-p0-cfmd,final_join,-1,4246945
n4096-p0-cfmd,final_anti,-1,1589890
n4096-p0-cfmd,history_admit,-1,159360
n4096-p0-cfmd,history_left,-1,670759
n4096-p0-cfmd,history_right,-1,272690
n4096-p0-cfmd,history_join,-1,3527524
n4096-p0-cfmd,history_anti,-1,1763021
n4096-p0-cfmd,receipts,-1,42564
n4096-p0-sqlite,seed,-1,53563651
n4096-p0-sqlite,join,0,2324287
n4096-p0-sqlite,anti,0,1138849
n4096-p0-sqlite,mixed,0,666686
n4096-p0-sqlite,join,1,2097185
n4096-p0-sqlite,anti,1,1159139
n4096-p0-sqlite,mixed,1,649340
n4096-p0-sqlite,join,2,1995471
n4096-p0-sqlite,anti,2,1122704
n4096-p0-sqlite,mixed,2,740247
n4096-p0-sqlite,join,3,2027499
n4096-p0-sqlite,anti,3,1120831
n4096-p0-sqlite,mixed,3,621247
n4096-p0-sqlite,join,4,2018876
n4096-p0-sqlite,anti,4,1115353
n4096-p0-sqlite,mixed,4,851605
n4096-p0-sqlite,join,5,2003012
n4096-p0-sqlite,anti,5,1166379
n4096-p0-sqlite,mixed,5,662349
n4096-p0-sqlite,join,6,2091005
n4096-p0-sqlite,anti,6,1221823
n4096-p0-sqlite,mixed,6,876843
n4096-p0-sqlite,join,7,2141471
n4096-p0-sqlite,anti,7,1395365
n4096-p0-sqlite,mixed,7,633626
n4096-p0-sqlite,reopen,-1,1288975
n4096-p0-sqlite,left,-1,560515
n4096-p0-sqlite,right,-1,179160
n4096-p0-sqlite,final_join,-1,2209664
n4096-p0-sqlite,final_anti,-1,1243746
n4096-p0-sqlite,history_admit,-1,3769417
n4096-p0-sqlite,history_left,-1,967350
n4096-p0-sqlite,history_right,-1,337970
n4096-p0-sqlite,history_join,-1,2073198
n4096-p0-sqlite,history_anti,-1,1147761
n4096-p0-sqlite,receipts,-1,19880
n4096-p1-cfmd,seed,-1,62473369
n4096-p1-cfmd,join,0,4098875
n4096-p1-cfmd,anti,0,1677111
n4096-p1-cfmd,mixed,0,1363357
n4096-p1-cfmd,join,1,3608886
n4096-p1-cfmd,anti,1,1607615
n4096-p1-cfmd,mixed,1,1209365
n4096-p1-cfmd,join,2,3510597
n4096-p1-cfmd,anti,2,1606323
n4096-p1-cfmd,mixed,2,1238969
n4096-p1-cfmd,join,3,3523927
n4096-p1-cfmd,anti,3,1561596
n4096-p1-cfmd,mixed,3,1313471
n4096-p1-cfmd,join,4,3967917
n4096-p1-cfmd,anti,4,1670671
n4096-p1-cfmd,mixed,4,1143385
n4096-p1-cfmd,join,5,3473150
n4096-p1-cfmd,anti,5,1625793
n4096-p1-cfmd,mixed,5,1236305
n4096-p1-cfmd,join,6,3468183
n4096-p1-cfmd,anti,6,1554115
n4096-p1-cfmd,mixed,6,1301264
n4096-p1-cfmd,join,7,3442935
n4096-p1-cfmd,anti,7,1545642
n4096-p1-cfmd,mixed,7,1172639
n4096-p1-cfmd,reopen,-1,21223041
n4096-p1-cfmd,left,-1,691233
n4096-p1-cfmd,right,-1,253363
n4096-p1-cfmd,final_join,-1,3487892
n4096-p1-cfmd,final_anti,-1,1550369
n4096-p1-cfmd,history_admit,-1,102665
n4096-p1-cfmd,history_left,-1,617241
n4096-p1-cfmd,history_right,-1,249928
n4096-p1-cfmd,history_join,-1,3508754
n4096-p1-cfmd,history_anti,-1,1657891
n4096-p1-cfmd,receipts,-1,27652
n4096-p1-sqlite,seed,-1,56921933
n4096-p1-sqlite,join,0,2400822
n4096-p1-sqlite,anti,0,1145889
n4096-p1-sqlite,mixed,0,634367
n4096-p1-sqlite,join,1,2286980
n4096-p1-sqlite,anti,1,1127391
n4096-p1-sqlite,mixed,1,738504
n4096-p1-sqlite,join,2,2277186
n4096-p1-sqlite,anti,2,1166771
n4096-p1-sqlite,mixed,2,663871
n4096-p1-sqlite,join,3,2082793
n4096-p1-sqlite,anti,3,1124036
n4096-p1-sqlite,mixed,3,624753
n4096-p1-sqlite,join,4,2097846
n4096-p1-sqlite,anti,4,1147682
n4096-p1-sqlite,mixed,4,891936
n4096-p1-sqlite,join,5,2073919
n4096-p1-sqlite,anti,5,1534154
n4096-p1-sqlite,mixed,5,900178
n4096-p1-sqlite,join,6,2331648
n4096-p1-sqlite,anti,6,1134111
n4096-p1-sqlite,mixed,6,625954
n4096-p1-sqlite,join,7,2111526
n4096-p1-sqlite,anti,7,1242685
n4096-p1-sqlite,mixed,7,622859
n4096-p1-sqlite,reopen,-1,1252580
n4096-p1-sqlite,left,-1,499013
n4096-p1-sqlite,right,-1,179130
n4096-p1-sqlite,final_join,-1,2114570
n4096-p1-sqlite,final_anti,-1,1129184
n4096-p1-sqlite,history_admit,-1,3604960
n4096-p1-sqlite,history_left,-1,916533
n4096-p1-sqlite,history_right,-1,300624
n4096-p1-sqlite,history_join,-1,2079879
n4096-p1-sqlite,history_anti,-1,1176886
n4096-p1-sqlite,receipts,-1,32499
n4096-p2-cfmd,seed,-1,59915128
n4096-p2-cfmd,join,0,3970561
n4096-p2-cfmd,anti,0,1652894
n4096-p2-cfmd,mixed,0,4180427
n4096-p2-cfmd,join,1,3708665
n4096-p2-cfmd,anti,1,2467172
n4096-p2-cfmd,mixed,1,4165065
n4096-p2-cfmd,join,2,13204011
n4096-p2-cfmd,anti,2,45001466
n4096-p2-cfmd,mixed,2,28268180
n4096-p2-cfmd,join,3,17587005
n4096-p2-cfmd,anti,3,6071741
n4096-p2-cfmd,mixed,3,38902745
n4096-p2-cfmd,join,4,58881278
n4096-p2-cfmd,anti,4,3623767
n4096-p2-cfmd,mixed,4,15972959
n4096-p2-cfmd,join,5,3928036
n4096-p2-cfmd,anti,5,1628527
n4096-p2-cfmd,mixed,5,1937954
n4096-p2-cfmd,join,6,3554243
n4096-p2-cfmd,anti,6,1588897
n4096-p2-cfmd,mixed,6,1463368
n4096-p2-cfmd,join,7,3816989
n4096-p2-cfmd,anti,7,2115031
n4096-p2-cfmd,mixed,7,2341142
n4096-p2-cfmd,reopen,-1,26625451
n4096-p2-cfmd,left,-1,634267
n4096-p2-cfmd,right,-1,230328
n4096-p2-cfmd,final_join,-1,3845552
n4096-p2-cfmd,final_anti,-1,1658182
n4096-p2-cfmd,history_admit,-1,129195
n4096-p2-cfmd,history_left,-1,724163
n4096-p2-cfmd,history_right,-1,323077
n4096-p2-cfmd,history_join,-1,3770149
n4096-p2-cfmd,history_anti,-1,1704741
n4096-p2-cfmd,receipts,-1,45729
n4096-p2-sqlite,seed,-1,57672053
n4096-p2-sqlite,join,0,2372039
n4096-p2-sqlite,anti,0,1145909
n4096-p2-sqlite,mixed,0,969423
n4096-p2-sqlite,join,1,2104445
n4096-p2-sqlite,anti,1,1139279
n4096-p2-sqlite,mixed,1,1139599
n4096-p2-sqlite,join,2,2088071
n4096-p2-sqlite,anti,2,1332520
n4096-p2-sqlite,mixed,2,960569
n4096-p2-sqlite,join,3,2062973
n4096-p2-sqlite,anti,3,1407473
n4096-p2-sqlite,mixed,3,822180
n4096-p2-sqlite,join,4,2140439
n4096-p2-sqlite,anti,4,1123935
n4096-p2-sqlite,mixed,4,753618
n4096-p2-sqlite,join,5,2159458
n4096-p2-sqlite,anti,5,1414194
n4096-p2-sqlite,mixed,5,755560
n4096-p2-sqlite,join,6,2413261
n4096-p2-sqlite,anti,6,1436538
n4096-p2-sqlite,mixed,6,942352
n4096-p2-sqlite,join,7,2031846
n4096-p2-sqlite,anti,7,1171057
n4096-p2-sqlite,mixed,7,876933
n4096-p2-sqlite,reopen,-1,1382616
n4096-p2-sqlite,left,-1,504901
n4096-p2-sqlite,right,-1,180522
n4096-p2-sqlite,final_join,-1,2137455
n4096-p2-sqlite,final_anti,-1,1354513
n4096-p2-sqlite,history_admit,-1,3885662
n4096-p2-sqlite,history_left,-1,932827
n4096-p2-sqlite,history_right,-1,432412
n4096-p2-sqlite,history_join,-1,2297667
n4096-p2-sqlite,history_anti,-1,1197316
n4096-p2-sqlite,receipts,-1,28263
n4096-p3-cfmd,seed,-1,75258011
n4096-p3-cfmd,join,0,11022881
n4096-p3-cfmd,anti,0,1799355
n4096-p3-cfmd,mixed,0,2503067
n4096-p3-cfmd,join,1,4440749
n4096-p3-cfmd,anti,1,2283094
n4096-p3-cfmd,mixed,1,2157535
n4096-p3-cfmd,join,2,4064492
n4096-p3-cfmd,anti,2,1637010
n4096-p3-cfmd,mixed,2,1473863
n4096-p3-cfmd,join,3,3536636
n4096-p3-cfmd,anti,3,1721467
n4096-p3-cfmd,mixed,3,1557019
n4096-p3-cfmd,join,4,3973224
n4096-p3-cfmd,anti,4,1883872
n4096-p3-cfmd,mixed,4,1987739
n4096-p3-cfmd,join,5,3970831
n4096-p3-cfmd,anti,5,1701147
n4096-p3-cfmd,mixed,5,1722529
n4096-p3-cfmd,join,6,3752322
n4096-p3-cfmd,anti,6,1683921
n4096-p3-cfmd,mixed,6,1597110
n4096-p3-cfmd,join,7,3844670
n4096-p3-cfmd,anti,7,1569618
n4096-p3-cfmd,mixed,7,1406983
n4096-p3-cfmd,reopen,-1,22106553
n4096-p3-cfmd,left,-1,625724
n4096-p3-cfmd,right,-1,225830
n4096-p3-cfmd,final_join,-1,3821776
n4096-p3-cfmd,final_anti,-1,2612872
n4096-p3-cfmd,history_admit,-1,148283
n4096-p3-cfmd,history_left,-1,859246
n4096-p3-cfmd,history_right,-1,496369
n4096-p3-cfmd,history_join,-1,4423374
n4096-p3-cfmd,history_anti,-1,2048431
n4096-p3-cfmd,receipts,-1,45018
n4096-p3-sqlite,seed,-1,64541258
n4096-p3-sqlite,join,0,2507203
n4096-p3-sqlite,anti,0,1155654
n4096-p3-sqlite,mixed,0,886107
n4096-p3-sqlite,join,1,2232979
n4096-p3-sqlite,anti,1,1155594
n4096-p3-sqlite,mixed,1,691844
n4096-p3-sqlite,join,2,2136323
n4096-p3-sqlite,anti,2,1403617
n4096-p3-sqlite,mixed,2,964976
n4096-p3-sqlite,join,3,2168432
n4096-p3-sqlite,anti,3,1203606
n4096-p3-sqlite,mixed,3,715339
n4096-p3-sqlite,join,4,2127660
n4096-p3-sqlite,anti,4,1159559
n4096-p3-sqlite,mixed,4,948201
n4096-p3-sqlite,join,5,2265458
n4096-p3-sqlite,anti,5,1285881
n4096-p3-sqlite,mixed,5,775460
n4096-p3-sqlite,join,6,2093168
n4096-p3-sqlite,anti,6,1608226
n4096-p3-sqlite,mixed,6,840338
n4096-p3-sqlite,join,7,2451870
n4096-p3-sqlite,anti,7,1138417
n4096-p3-sqlite,mixed,7,690632
n4096-p3-sqlite,reopen,-1,1384789
n4096-p3-sqlite,left,-1,644352
n4096-p3-sqlite,right,-1,189035
n4096-p3-sqlite,final_join,-1,2194011
n4096-p3-sqlite,final_anti,-1,1246571
n4096-p3-sqlite,history_admit,-1,3664418
n4096-p3-sqlite,history_left,-1,941330
n4096-p3-sqlite,history_right,-1,318410
n4096-p3-sqlite,history_join,-1,2103444
n4096-p3-sqlite,history_anti,-1,1152388
n4096-p3-sqlite,receipts,-1,20811
```
