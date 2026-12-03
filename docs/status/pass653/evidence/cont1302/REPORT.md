# CONT1302 — shared frozen nonrelation model delta

UTC начала 2026-12-03T18:56:38+00:00, cut 2026-12-03T19:16:38.191273+00:00, wall clock 1200s. Exact release measurement c1705 vs previous CONT c1704; selected source c1705. Original c1700 17/17; actual scoped original tests below, not new broad certification. PASS653 SQLite gate OPEN (6/7 original).

## Результат
Canonical frozen nonrelation model delta owns one immutable payload (seven arrays: carrier patches, field writes, entity/root born/retired, keeps-alive). Clones share typed owner; a mutating builder COWs before mutation. Empty delta remains allocation-free. Intent, independently obtained realized output, and exact inverse remain distinct semantic roles; only equal matching roles are coalesced in uniquely owned live PREPARE/COMMIT after original full projection proof. No alternate query route; raw wire format, capabilities, causal history and exact older pins remain. Source API construction takes DurableModelDeltaFields into the frozen type; this does not change the durable wire. Independently handwritten golden old bytes compare with production encoding and fragmented decode; pointer and mutation oracle proves independent raw equality and COW. Reversed N131072 repeats separate healthy peak from benchmark noise. Γ-only workloads have no model delta and need not show the same peak reduction.
Initial mechanical type-check 101: struct-update base had been a frozen wrapper instead of typed fields. Restored explicit owned field conversion through the accessible builder. Initial unit compile 101: disjoint borrow of frozen wrapper in old fixture construction, repaired without changing inputs. Both remain documented; subsequent exact exit ledger below. No broader SQL-closure or format evidence from pointer equality.

## Exact original admission regression status
c1704 scoped original passes {'c1704-zdm-cont1548_sparse_lineage_rechecks': '0', 'c1704-zdm-cont1685_real_writers_queue': '0', 'c1704-zdm-cont1236_integrated_': '0', 'c1704-zdm-cont1703_partition_': '0', 'c1704-zdm-cont1696_archived_query': '0', 'c1704-zdm-cont1697_nonrelation_proof': '0'}. c1705 scoped original targeted passes {'c1705-zdm-cont1685_real_writers_queue': '0', 'c1705-zdm-cont1696_archived_query': '0', 'c1705-zdm-cont1548_sparse_lineage_rechecks': '0', 'c1705-zdm-cont1697_nonrelation_proof': '0', 'c1705-zdm-cont1703_partition_': '0', 'c1705-zdm-cont1236_integrated_': '0'}. #16 original 30 source plus 42 migration points if original 3 tests pass; no broad workspace claim. Scoped registration only alters unrelated tests in working copy, restored before switching source. RLIMIT_DATA 4 GiB, not cgroup certification.

## Сопоставимость и полный N4096
Rust 1.100.0 offline --locked release -j2 (test release -j1), SQLite 3.46.1 C -O3, 4 AB/BA CPU0, 8 cycles of which 2 warm-ups, original exact scalar effect/ρ and Γ/Bag output oracles. Same page-cache conditions; matched reopen warm OS cache, new runtime. WAL/FULL, no autocheckpoint close. Separate runtime windows excluding compilation and profiling. SQLite diagnostics do not implement full CFMD typed custody/causal contract.
c1705 pair window 2026-12-03T18:57:13Z → 2026-12-03T18:57:23Z. Exact process statuses {'release': '0', 'scalar-sqlite': '0', 'gamma-sqlite': '0', 'scalar-previous': '0', 'gamma-previous': '0', 'scope-tests': '0', 'check': '0', 'model-owner-test': '0'}; six scope integration targets 28/28, exit 0. No historical CONT1125 data represented as contemporary.

| Operation | SQLite ms | c1705 ms | c1705/SQLite paired min–max | c1704 paired ms | c1705/c1704 paired | c1704/SQLite fresh baseline |
|---|---:|---:|---:|---:|---:|---:|
| Γ/Bag historical admission | 3.7169 | 0.1387 | 0.037× [0.028–0.042] | 0.1629 | 0.651× [0.596–0.825] | 0.043× [0.033–0.077] |
| Γ/Bag historical right | 0.3282 | 0.2979 | 0.819× [0.747–1.559] | 0.3557 | 0.718× [0.683–0.933] | 0.923× [0.797–1.296] |
| Γ/Bag historical left | 0.9371 | 0.6975 | 0.735× [0.673–0.913] | 0.9089 | 0.749× [0.659–1.125] | 0.803× [0.717–1.015] |
| Γ/Bag receipts | 0.0245 | 0.0438 | 1.880× [0.851–2.163] | 0.0450 | 0.738× [0.531–0.879] | 2.283× [2.008–5.368] |
| Delta | 0.0228 | 0.0286 | 1.238× [1.121–1.381] | 0.0277 | 0.987× [0.831–1.285] | 1.070× [1.016–1.177] |
| Γ/Bag final antijoin | 1.2452 | 1.6240 | 1.326× [1.224–2.096] | 1.8924 | 0.893× [0.694–1.101] | 1.377× [1.288–1.517] |
| Γ/Bag seed | 57.2970 | 61.8693 | 1.121× [1.039–1.166] | 70.2174 | 0.862× [0.755–1.081] | 1.212× [1.101–1.570] |
| Γ/Bag historical join | 2.0917 | 3.6488 | 1.694× [1.641–2.103] | 4.1104 | 0.881× [0.632–1.048] | 1.934× [1.697–2.179] |
| Γ/Bag left scan | 0.5327 | 0.6300 | 1.161× [0.971–1.385] | 0.5971 | 1.050× [0.673–1.134] | 1.137× [0.694–1.339] |
| Γ/Bag final join | 2.1657 | 3.8337 | 1.771× [1.649–1.922] | 3.8168 | 0.974× [0.722–1.097] | 1.717× [1.466–1.890] |
| History | 0.7967 | 0.7717 | 0.983× [0.752–3.395] | 0.9291 | 0.863× [0.670–1.820] | 0.946× [0.879–1.093] |
| Γ/Bag right scan | 0.1798 | 0.2281 | 1.257× [1.195–1.414] | 0.2451 | 0.959× [0.695–1.042] | 1.228× [1.125–1.286] |
| Γ/Bag historical antijoin | 1.1646 | 1.7339 | 1.480× [1.409–1.778] | 2.0440 | 0.816× [0.680–0.912] | 1.497× [1.416–1.568] |
| Γ/Bag join | 2.1095 | 3.6998 | 1.758× [1.659–4.052] | 3.6450 | 1.000× [0.713–1.078] | 1.749× [1.652–1.910] |
| Retry | 0.0161 | 0.0282 | 1.756× [1.672–1.812] | 0.0260 | 1.105× [1.061–1.317] | 1.367× [1.269–1.547] |
| Γ/Bag antijoin | 1.2010 | 1.6382 | 1.371× [1.360–2.094] | 1.7158 | 1.003× [0.687–1.070] | 1.343× [1.281–1.464] |
| Delete | 0.4909 | 1.2221 | 2.588× [1.652–3.459] | 1.1088 | 1.270× [0.921–1.476] | 2.211× [1.972–2.417] |
| Γ/Bag mixed transaction | 0.7546 | 1.4074 | 1.936× [1.754–10.779] | 1.2231 | 0.959× [0.681–1.151] | 2.113× [1.918–2.634] |
| Insert | 0.6195 | 1.3772 | 2.284× [1.957–2.373] | 1.1654 | 1.297× [1.113–2.082] | 2.067× [1.740–2.314] |
| Update | 0.5243 | 1.2665 | 2.612× [1.844–3.309] | 1.1408 | 1.206× [0.975–1.421] | 2.064× [1.926–2.272] |
| Scalar mixed transaction | 0.5812 | 1.3774 | 2.473× [2.050–2.644] | 1.2840 | 1.098× [0.791–1.298] | 2.348× [2.105–2.577] |
| Redo | 0.5034 | 1.2735 | 2.746× [1.766–3.115] | 1.2215 | 1.115× [0.916–1.649] | 2.329× [2.052–2.448] |
| Inverse | 0.5362 | 1.2881 | 2.336× [2.263–2.894] | 1.1721 | 1.316× [0.939–1.735] | 2.412× [2.119–2.552] |
| Ordered top with ties | 0.3310 | 0.3259 | 0.974× [0.928–1.027] | 0.3159 | 1.047× [0.940–1.179] | 0.910× [0.879–0.947] |
| Filter | 0.1393 | 0.3836 | 2.777× [2.642–2.911] | 0.4172 | 0.963× [0.922–1.422] | 2.276× [1.780–2.686] |
| Scalar seed | 42.3338 | 120.0182 | 2.833× [2.478–11.825] | 106.2241 | 0.975× [0.835–3.144] | 2.515× [2.421–9.386] |
| Point | 0.0051 | 0.0287 | 5.409× [4.977–6.905] | 0.0272 | 1.091× [0.939–1.498] | 4.418× [3.664–4.899] |
| Watch init | 0.3920 | 2.2160 | 5.674× [5.311–21.220] | 2.2730 | 1.052× [0.892–4.543] | 5.585× [4.134–12.926] |
| Γ/Bag reopen | 1.3358 | 21.7999 | 16.809× [15.964–19.257] | 23.2333 | 0.965× [0.691–1.024] | 18.972× [13.541–22.897] |
| Historical point | 0.0136 | 0.2767 | 20.525× [6.415–62.957] | 0.3058 | 1.329× [0.784–3.481] | 17.207× [15.008–44.108] |
| Scalar reopen | 1.1258 | 31.9538 | 29.170× [24.899–31.116] | 32.6792 | 1.011× [0.905–1.383] | 25.231× [20.620–27.079] |
Порог 1.5×: медианы 12/31; все четыре пары на операцию 7/31.
Порог 3×: медианы 26/31; все четыре пары на операцию 19/31.

Largest remaining latency excess remains reopen. c1705 matched vs c1704 and fresh separately vs SQLite are different benchmark windows; do not multiply their medians or label all rows faster. Report exact paired bounds, including the noisy c1705/SQLite scalar seed tail and receipts.

### N4096 process resource evidence, plain release
- c1705-sqlite/scalar/A peak process RSS KiB samples [31416, 31432, 31456, 31564]; (CPU user,sys) s [(0.15, 0.03), (0.13, 0.03), (0.46, 0.09), (0.12, 0.02)].
- c1705-sqlite/scalar/B peak process RSS KiB samples [2304, 2304, 2304, 2304]; (CPU user,sys) s [(0.04, 0.0), (0.03, 0.0), (0.03, 0.0), (0.03, 0.0)].
- c1705-sqlite/gamma/cfmd peak process RSS KiB samples [28388, 28632, 28408, 28612]; (CPU user,sys) s not recorded in Γ timing harness.
- c1705-sqlite/gamma/sqlite peak process RSS KiB samples [3140, 3136, 3136, 3136]; (CPU user,sys) s not recorded in Γ timing harness.
- c1705-previous/scalar/A peak process RSS KiB samples [31476, 31416, 31628, 31476]; (CPU user,sys) s [(0.13, 0.0), (0.25, 0.09), (0.11, 0.03), (0.14, 0.01)].
- c1705-previous/scalar/B peak process RSS KiB samples [33096, 33100, 33068, 33240]; (CPU user,sys) s [(0.14, 0.02), (0.13, 0.01), (0.11, 0.04), (0.13, 0.01)].
- c1705-previous/gamma/cfmd peak process RSS KiB samples [28596, 28632, 28440, 28636]; (CPU user,sys) s not recorded in Γ timing harness.
- c1705-previous/gamma/sqlite peak process RSS KiB samples [28504, 28724, 28708, 28620]; (CPU user,sys) s not recorded in Γ timing harness.
- c1704-sqlite/scalar/A peak process RSS KiB samples [32992, 32884, 32324, 32328]; (CPU user,sys) s [(0.14, 0.01), (0.12, 0.03), (0.42, 0.07), (0.12, 0.03)].
- c1704-sqlite/scalar/B peak process RSS KiB samples [2304, 2304, 2304, 2304]; (CPU user,sys) s [(0.03, 0.01), (0.04, 0.0), (0.03, 0.01), (0.03, 0.01)].
- c1704-sqlite/gamma/cfmd peak process RSS KiB samples [28492, 29008, 29012, 29008]; (CPU user,sys) s not recorded in Γ timing harness.
- c1704-sqlite/gamma/sqlite peak process RSS KiB samples [3100, 3136, 3136, 3136]; (CPU user,sys) s not recorded in Γ timing harness.

## Large native-memory ladder
Scalar matched public authoritative seed N, 128 rows/transaction, five exact sample values, final COUNT and separate fresh-process reopen. Γ/Bag large scoped independently checked left/right/Join/AntiJoin masses over original case-insensitive fixture; prior c1704 and current c1705; exact 31 raw N4096 matrix above remains independent. Phase rss/io every ~10ms, PSS every ~50ms (extra steady); separate RSS and PSS peaks need not coincide. Native launcher forks engine only after exec small C control image; target wait4 avoids Python inherited ~7 MiB HWM floor observed in CONT1299; for SQLite prefer revised native HWM in this report and explicit per-image /proc peaks from CONT1299, not the old wrapper value. CPU0; separate processes; warm OS cache across seed→reopen, no artificial drop-cache. CFMD flags and SQLite original WAL/FULL/no-close-checkpoint. Timeout scalar600s/Γ180s, watchdog sampled 4 GiB target RSS, native RLIMIT_AS 6 GiB, host remaining 1.5 GiB MemAvailable and ≥3 GiB disk; guarded failures never converted to values. Native memory unlike SQLite WAL cache stays hot; physical/causal guarantees differ, no equivalence claim beyond exact observable operation.

| Workload/engine | N | Phase | exit/oracle | abort | phase seconds | native HWM KiB | phase RSS anon/file/shm KiB | phase PSS anon/file/shm KiB | steady RSS KiB | Γ verification seconds/RSS (KiB) |
|---|---:|---|---|---|---:|---:|---:|---:|---:|---|
| gamma-1704-131072 | 131072 | reopen | 0/True | — | 1.197 | 240952 | 195624/16908/0 | 195624/16306/0 | 212600 | join 0.341s/236984KiB, anti 0.081s/240920KiB |
| gamma-1704-131072 | 131072 | seed | 0/True | — | 2.544 | 247404 | 201152/17900/0 | 201152/17294/0 | 219244 | join 0.389s/243932KiB, anti 0.090s/247580KiB |
| gamma-1704-32768 | 32768 | reopen | 0/True | — | 0.217 | 74532 | 48464/17244/0 | 48512/16642/0 | 66480 | join 0.068s/73656KiB, anti 0.017s/74404KiB |
| gamma-1704-32768 | 32768 | seed | 0/True | — | 0.801 | 76020 | 50724/17760/0 | 50724/17154/0 | 68484 | join 0.070s/75276KiB, anti 0.017s/76008KiB |
| gamma-1705-131072 | 131072 | reopen | 0/True | — | 0.951 | 240168 | 194908/16740/0 | 191512/16138/0 | 211812 | join 0.317s/236332KiB, anti 0.173s/240292KiB |
| gamma-1705-131072 | 131072 | seed | 0/True | — | 2.675 | 246792 | 199928/17672/0 | 197008/17066/0 | 218396 | join 0.358s/243212KiB, anti 0.081s/246604KiB |
| gamma-1705-32768 | 32768 | reopen | 0/True | — | 0.215 | 74420 | 48328/17216/0 | 48408/16614/0 | 66304 | join 0.161s/73476KiB, anti 0.020s/74236KiB |
| gamma-1705-32768 | 32768 | seed | 0/True | — | 0.521 | 75652 | 49768/17488/0 | 46080/16882/0 | 68044 | join 0.068s/74784KiB, anti 0.017s/75572KiB |
| gamma-sqlite-131072 | 131072 | reopen | 0/True | — | 0.041 | 4096 | 316/1700/0 | —/—/— | 2092 | join 0.047s/4112KiB, anti 0.055s/4112KiB |
| gamma-sqlite-131072 | 131072 | seed | 0/True | — | 2.148 | 4480 | 2764/1872/0 | 2764/1201/0 | 4636 | join 0.049s/4644KiB, anti 0.049s/4644KiB |
| gamma-sqlite-32768 | 32768 | reopen | 0/True | — | 0.008 | 2944 | —/—/— | —/—/— | 1964 | join 0.010s/—KiB, anti 0.009s/2972KiB |
| gamma-sqlite-32768 | 32768 | seed | 0/True | — | 0.468 | 4352 | 2752/1744/0 | 2752/1073/0 | 4496 | join 0.010s/4504KiB, anti 0.010s/—KiB |
| scalar-1704-1000000 | 1000000 | reopen | 0/True | — | 48.205 | 2105400 | 1956300/17160/0 | 1956300/16542/0 | 1974388 | — |
| scalar-1704-1000000 | 1000000 | seed | 0/True | — | 97.935 | 2142600 | 1991184/19080/0 | 1990708/18466/0 | 2010328 | — |
| scalar-1704-131072 | 131072 | reopen | 0/True | — | 2.897 | 291688 | 255948/17404/0 | 255472/16802/0 | 274292 | — |
| scalar-1704-131072 | 131072 | seed | 0/True | — | 6.700 | 296976 | 261096/19088/0 | 260832/18482/0 | 280184 | — |
| scalar-1704-131072-repeat | 131072 | reopen | 0/True | — | 2.669 | 291308 | 255592/17016/0 | 254476/16414/0 | 273916 | — |
| scalar-1704-131072-repeat | 131072 | seed | 0/True | — | 6.302 | 297324 | 260620/19308/0 | 259356/18702/0 | 280476 | — |
| scalar-1704-32768 | 32768 | reopen | 0/True | — | 0.355 | 87084 | 63888/17064/0 | 61156/16462/0 | 82664 | — |
| scalar-1704-32768 | 32768 | seed | 0/True | — | 1.321 | 89196 | 65964/19308/0 | 65488/18702/0 | 85440 | — |
| scalar-1704-4096 | 4096 | reopen | 0/True | — | 0.032 | 27624 | 7588/17040/0 | —/—/— | 26828 | — |
| scalar-1704-4096 | 4096 | seed | 0/True | — | 0.111 | 28548 | 8784/19204/0 | 8784/18598/0 | 28508 | — |
| scalar-1705-1000000 | 1000000 | reopen | 0/True | — | 52.544 | 1959588 | 1810404/17236/0 | 1810196/16628/0 | 1828592 | — |
| scalar-1705-1000000 | 1000000 | seed | 0/True | — | 84.862 | 1945832 | 1794540/19048/0 | 1794136/18442/0 | 1813600 | — |
| scalar-1705-131072 | 131072 | reopen | 0/True | — | 2.630 | 272072 | 236404/16660/0 | 235908/16058/0 | 254584 | — |
| scalar-1705-131072 | 131072 | seed | 0/True | — | 6.879 | 270664 | 235372/18440/0 | 235076/17834/0 | 253876 | — |
| scalar-1705-131072-repeat | 131072 | reopen | 0/True | — | 2.662 | 271808 | 236684/16532/0 | 235064/15930/0 | 254384 | — |
| scalar-1705-131072-repeat | 131072 | seed | 0/True | — | 7.178 | 270796 | 234848/18572/0 | 233660/17966/0 | 254012 | — |
| scalar-1705-32768 | 32768 | reopen | 0/True | — | 0.381 | 82132 | 59552/16660/0 | 58632/16058/0 | 77548 | — |
| scalar-1705-32768 | 32768 | seed | 0/True | — | 1.509 | 81976 | 59532/18680/0 | 59652/18074/0 | 78332 | — |
| scalar-1705-4096 | 4096 | reopen | 0/True | — | 0.033 | 27160 | 7920/17236/0 | —/—/— | 26416 | — |
| scalar-1705-4096 | 4096 | seed | 0/True | — | 0.108 | 27200 | 8240/18688/0 | 8240/18082/0 | 27156 | — |
| scalar-sqlite-1000000 | 1000000 | reopen | 0/True | — | 0.136 | 4736 | 268/2204/0 | 268/1295/0 | 2872 | — |
| scalar-sqlite-1000000 | 1000000 | seed | 0/True | — | 13.281 | 5248 | 2704/2596/0 | 2704/1932/0 | 5300 | — |
| scalar-sqlite-131072 | 131072 | reopen | 0/True | — | 0.036 | 3200 | 268/1372/0 | —/—/— | 2036 | — |
| scalar-sqlite-131072 | 131072 | seed | 0/True | — | 1.781 | 4480 | 2688/1796/0 | 2688/1132/0 | 4484 | — |
| scalar-sqlite-131072-repeat | 131072 | reopen | 0/True | — | 0.056 | 3200 | 268/1372/0 | 268/719/0 | 2036 | — |
| scalar-sqlite-131072-repeat | 131072 | seed | 0/True | — | 1.581 | 4480 | 2688/1796/0 | 2688/1132/0 | 4484 | — |
| scalar-sqlite-32768 | 32768 | reopen | 0/True | — | 0.005 | 2048 | —/—/— | —/—/— | 1944 | — |
| scalar-sqlite-32768 | 32768 | seed | 0/True | — | 0.358 | 4096 | 2488/1692/0 | 2488/1035/0 | 4196 | — |
| scalar-sqlite-4096 | 4096 | reopen | 0/True | — | 0.001 | 1792 | —/—/— | —/—/— | 1940 | — |
| scalar-sqlite-4096 | 4096 | seed | 0/True | — | 0.040 | 2176 | 524/1692/0 | —/—/— | 2276 | — |

- Scalar 4,096 seed: 28,548 → 27,200 KiB (+4.72% decrease); native SQLite 2176 KiB. No extrapolation.
- Scalar 4,096 reopen: 27,624 → 27,160 KiB (+1.68% decrease); native SQLite 1792 KiB. No extrapolation.
- Scalar 32,768 seed: 89,196 → 81,976 KiB (+8.09% decrease); native SQLite 4096 KiB. No extrapolation.
- Scalar 32,768 reopen: 87,084 → 82,132 KiB (+5.69% decrease); native SQLite 2048 KiB. No extrapolation.
- Scalar 131,072 seed: 296,976 → 270,664 KiB (+8.86% decrease); native SQLite 4480 KiB. No extrapolation.
- Scalar 131,072 reopen: 291,688 → 272,072 KiB (+6.72% decrease); native SQLite 3200 KiB. No extrapolation.
- Scalar 1,000,000 seed: 2,142,600 → 1,945,832 KiB (+9.18% decrease); native SQLite 5248 KiB. No extrapolation.
- Scalar 1,000,000 reopen: 2,105,400 → 1,959,588 KiB (+6.93% decrease); native SQLite 4736 KiB. No extrapolation.

- Separate N131072 instrumented seed: Global live 239,326,495 → 213,308,703 B; cumulative requested 2,968,393,956 → 2,889,341,156 B. These are native allocator counters, not timing samples.
- Separate N131072 instrumented reopen: Global live 237,233,561 → 217,785,753 B; cumulative requested 1,253,302,197 → 1,220,951,989 B. These are native allocator counters, not timing samples.
c1705 N131072: Global live after seed 239,326,495 → 213,308,703 B and after fresh replay 237,233,561 → 217,785,753 B (−26,017,792 and −19,447,808 B). Requested including realloc grows seed 2,968,393,956 → 2,889,341,156 B; reopen 1,253,302,197 → 1,220,951,989 B. Persistent domain remains exact 69,366,000 B, while accounting for the new consolidated holder raises Value-domain live slightly and reduces Global live substantially. Typed-graph Scalar gains both hot and cold; native Γ/Bag payload (no model delta) is approximately flat in this pair. Do not equate fewer owner-clone allocations and lower live peak with a release throughput claim.
c1705 original #16 exactly 72/72 physical crash points; test harness 3 passed with original source/migration workers. Other original test filters with 0 exits above have independent exact archive/lineage/fence scope.

## Next common owner and replay
c1706 isolated next experiment: same exact ordered page merge in a consuming private owner, with in-place leaf change only when unique and same allocator issuer; preserved pinned/aliased pages still use their original COW. A pure sorted union proves unchanged separator domains, with source-original span decomposition before any branch split, and callbacks retain strict input order. Private error drops unpublished owner; no query routing. Independent old BTreeMap with old pins, rank, malformed orders/unwind and a precise zero-new-page allocation test on 2,048 unique same-key updates. Only claim timings/memory when c1706 actually passes and is benchmarked, and do not treat private allocations as a new steady-state bound.
Forward c1706 status {'c1706-scalar-sqlite': '0', 'c1706-large-scalar-build': '0', 'c1706-release': '0', 'c1706-owned-oracle-test': '0', 'c1706-large-gamma-build': '0', 'c1706-gamma-sqlite': '0', 'c1706-gamma-previous': '0', 'c1706-scope-tests': '0', 'c1706-scalar-previous': '0'}; c1706 not selected or present here.

### c1705 N131072 instrumented reopen.stdout
Fields: phase,domain,allocation calls,grows,frees,cumulative requested bytes,live bytes,peak absolute live bytes. Nested domains overlap Global; do not sum.
```csv
ALLOC_TOTAL,reopen,global,6047400,192661,4680344,1220951989,217785753,218365520
ALLOC_TOTAL,reopen,persistent,1882876,93300,1691049,494841000,69366000,69541064
ALLOC_TOTAL,reopen,native,23549,13311,7163,27332592,17039464,17044112
ALLOC_TOTAL,reopen,physical,5267,1026,4991,1805488,35163,36924
ALLOC_TOTAL,reopen,metadata,77895,46090,77895,111838184,0,21552
ALLOC_TOTAL,reopen,history,131079,6,7,7604448,7602176,7602176
ALLOC_TOTAL,reopen,history_scratch,6145,20480,6145,100172064,0,74016
ALLOC_TOTAL,reopen,journal,1,0,1,37456,0,37456
ALLOC_TOTAL,reopen,codec,1027,3072,1027,124560,0,655
ALLOC_TOTAL,reopen,value,136192,0,0,17580032,17580032,17580032
ALLOC_TOTAL,steady,global,6047484,192661,4680395,1220969709,217793025,218365520
ALLOC_TOTAL,steady,persistent,1882876,93300,1691049,494841000,69366000,69541064
ALLOC_TOTAL,steady,native,23549,13311,7163,27332592,17039464,17044112
ALLOC_TOTAL,steady,physical,5267,1026,4991,1805488,35163,36924
ALLOC_TOTAL,steady,metadata,77896,46090,77896,111838280,0,21552
ALLOC_TOTAL,steady,history,131079,6,7,7604448,7602176,7602176
ALLOC_TOTAL,steady,history_scratch,6145,20480,6145,100172064,0,74016
ALLOC_TOTAL,steady,journal,1,0,1,37456,0,37456
ALLOC_TOTAL,steady,codec,1027,3072,1027,124560,0,655
ALLOC_TOTAL,steady,value,136192,0,0,17580032,17580032,17580032
ALLOC_TOTAL,verify,global,6178586,192676,4811497,1239848757,217793025,233523673
ALLOC_TOTAL,verify,persistent,1882876,93300,1691049,494841000,69366000,69541064
ALLOC_TOTAL,verify,native,23550,13311,7164,27332688,17039464,17044112
ALLOC_TOTAL,verify,physical,5267,1026,4991,1805488,35163,36924
ALLOC_TOTAL,verify,metadata,77898,46090,77898,111838472,0,21552
ALLOC_TOTAL,verify,history,131079,6,7,7604448,7602176,7602176
ALLOC_TOTAL,verify,history_scratch,6145,20480,6145,100172064,0,74016
ALLOC_TOTAL,verify,journal,1,0,1,37456,0,37456
ALLOC_TOTAL,verify,codec,1027,3072,1027,124560,0,655
ALLOC_TOTAL,verify,value,136192,0,0,17580032,17580032,17580032
ALLOC_TOTAL,allocator_trim_diagnostic,global,6178587,192676,4811498,1239848758,217793025,233523673
ALLOC_TOTAL,allocator_trim_diagnostic,persistent,1882876,93300,1691049,494841000,69366000,69541064
ALLOC_TOTAL,allocator_trim_diagnostic,native,23550,13311,7164,27332688,17039464,17044112
ALLOC_TOTAL,allocator_trim_diagnostic,physical,5267,1026,4991,1805488,35163,36924
ALLOC_TOTAL,allocator_trim_diagnostic,metadata,77898,46090,77898,111838472,0,21552
ALLOC_TOTAL,allocator_trim_diagnostic,history,131079,6,7,7604448,7602176,7602176
ALLOC_TOTAL,allocator_trim_diagnostic,history_scratch,6145,20480,6145,100172064,0,74016
ALLOC_TOTAL,allocator_trim_diagnostic,journal,1,0,1,37456,0,37456
ALLOC_TOTAL,allocator_trim_diagnostic,codec,1027,3072,1027,124560,0,655
ALLOC_TOTAL,allocator_trim_diagnostic,value,136192,0,0,17580032,17580032,17580032
ALLOC_TOTAL,close,global,6178587,192676,6178579,1239848758,1849,233523673
ALLOC_TOTAL,close,persistent,1882876,93300,1882876,494841000,0,69541064
ALLOC_TOTAL,close,native,23550,13311,23550,27332688,0,17044112
ALLOC_TOTAL,close,physical,5267,1026,5267,1805488,0,36924
ALLOC_TOTAL,close,metadata,77898,46090,77898,111838472,0,21552
ALLOC_TOTAL,close,history,131079,6,131079,7604448,0,7602176
ALLOC_TOTAL,close,history_scratch,6145,20480,6145,100172064,0,74016
ALLOC_TOTAL,close,journal,1,0,1,37456,0,37456
ALLOC_TOTAL,close,codec,1027,3072,1027,124560,0,655
ALLOC_TOTAL,close,value,136192,0,136192,17580032,0,17580032
```
### c1705 N131072 instrumented seed.stdout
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

## Separate cold profiling (instrumented, not matched wall)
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
<details><summary>gamma-1704-131072/reopen.json</summary>

```json
{
  "binary": "large-owner-c1704-gamma",
  "mode": "reopen",
  "n": 131072,
  "utc": "2026-12-03T18:59:32.238396+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 240952,
  "rss_accounting": "native_wait4",
  "cpu_user": 1.547449,
  "cpu_sys": 0.106699,
  "wall_s": 1.8273899109999547,
  "events": [
    [
      0.002903360000345856,
      "begin",
      "reopen"
    ],
    [
      1.1995548799995959,
      "end",
      "reopen"
    ],
    [
      1.1995582250001462,
      "begin",
      "steady"
    ],
    [
      1.297363507999762,
      "end",
      "steady"
    ],
    [
      1.297367404000397,
      "begin",
      "left"
    ],
    [
      1.2975963290000436,
      "end",
      "left"
    ],
    [
      1.2975978510003188,
      "begin",
      "right"
    ],
    [
      1.2977246720001858,
      "end",
      "right"
    ],
    [
      1.2977261240002917,
      "begin",
      "join"
    ],
    [
      1.6388558660000854,
      "end",
      "join"
    ],
    [
      1.6388593809997474,
      "begin",
      "anti"
    ],
    [
      1.7195498689998203,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "reopen": 1.19665151999925,
    "steady": 0.09780528299961588,
    "left": 0.00022892499964655144,
    "right": 0.00012682099986704998,
    "join": 0.3411297419997936,
    "anti": 0.08069048800007295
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
      "VmHWM": 212532,
      "VmRSS": 212532,
      "RssAnon": 195624,
      "RssFile": 16908,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 211930,
      "Pss_Anon": 195624,
      "Pss_File": 16306,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 212600,
      "VmRSS": 212600,
      "RssAnon": 195624,
      "RssFile": 16976,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 55,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 211994,
      "Pss_Anon": 195624,
      "Pss_File": 16370,
      "Pss_Shmem": 0
    },
    "join": {
      "VmHWM": 236984,
      "VmRSS": 236984,
      "RssAnon": 218728,
      "RssFile": 18256,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 189,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 236378,
      "Pss_Anon": 218728,
      "Pss_File": 17650,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 240920,
      "VmRSS": 240920,
      "RssAnon": 222536,
      "RssFile": 18384,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 238,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 236538,
      "Pss_Anon": 218760,
      "Pss_File": 17778,
      "Pss_Shmem": 0
    },
    "between": {
      "VmHWM": 240952,
      "VmRSS": 238848,
      "RssAnon": 220336,
      "RssFile": 18512,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 282,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 238242,
      "Pss_Anon": 220336,
      "Pss_File": 17906,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 212532,
      "VmRSS": 212532,
      "RssAnon": 195624,
      "RssFile": 16908,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 211930,
      "Pss_Anon": 195624,
      "Pss_File": 16306,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 212600,
      "VmRSS": 212600,
      "RssAnon": 195624,
      "RssFile": 16976,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 55,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 211994,
      "Pss_Anon": 195624,
      "Pss_File": 16370,
      "Pss_Shmem": 0
    },
    "left": {},
    "right": {},
    "join": {
      "VmHWM": 236984,
      "VmRSS": 236984,
      "RssAnon": 218728,
      "RssFile": 18256,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 189,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "anti": {
      "VmHWM": 240920,
      "VmRSS": 240920,
      "RssAnon": 222536,
      "RssFile": 18384,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 238,
      "read_bytes": 0,
      "write_bytes": 0
    }
  },
  "final_sample": {
    "VmHWM": 240952,
    "VmRSS": 238848,
    "RssAnon": 220336,
    "RssFile": 18512,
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

<details><summary>gamma-1704-131072/seed.json</summary>

```json
{
  "binary": "large-owner-c1704-gamma",
  "mode": "seed",
  "n": 131072,
  "utc": "2026-12-03T18:59:28.963035+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 247404,
  "rss_accounting": "native_wait4",
  "cpu_user": 1.778709,
  "cpu_sys": 0.324866,
  "wall_s": 3.274755362000178,
  "events": [
    [
      0.002629032000186271,
      "begin",
      "create"
    ],
    [
      0.007069115999911446,
      "end",
      "create"
    ],
    [
      0.00707189000058861,
      "begin",
      "seed"
    ],
    [
      2.5506750140002623,
      "end",
      "seed"
    ],
    [
      2.5506792800006224,
      "begin",
      "steady"
    ],
    [
      2.6507912630004284,
      "end",
      "steady"
    ],
    [
      2.6507948980006404,
      "begin",
      "left"
    ],
    [
      2.650958394000554,
      "end",
      "left"
    ],
    [
      2.650959946000512,
      "begin",
      "right"
    ],
    [
      2.650962970999899,
      "end",
      "right"
    ],
    [
      2.6509644429997934,
      "begin",
      "join"
    ],
    [
      3.0404066979999698,
      "end",
      "join"
    ],
    [
      3.040413097000055,
      "begin",
      "anti"
    ],
    [
      3.1308714819997476,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "create": 0.004440083999725175,
    "seed": 2.5436031239996737,
    "steady": 0.10011198299980606,
    "left": 0.00016349599991372088,
    "right": 3.0249993869801983e-06,
    "join": 0.3894422550001764,
    "anti": 0.0904583849996925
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
    "seed": {
      "VmHWM": 219052,
      "VmRSS": 219052,
      "RssAnon": 201152,
      "RssFile": 17900,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18574280,
      "read_bytes": 0,
      "write_bytes": 26951680,
      "Pss": 218446,
      "Pss_Anon": 201152,
      "Pss_File": 17294,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 219244,
      "VmRSS": 219244,
      "RssAnon": 201344,
      "RssFile": 17900,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18592600,
      "read_bytes": 0,
      "write_bytes": 26980352,
      "Pss": 218638,
      "Pss_Anon": 201344,
      "Pss_File": 17294,
      "Pss_Shmem": 0
    },
    "join": {
      "VmHWM": 243932,
      "VmRSS": 243932,
      "RssAnon": 224944,
      "RssFile": 18988,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18592734,
      "read_bytes": 0,
      "write_bytes": 26980352,
      "Pss": 243326,
      "Pss_Anon": 224944,
      "Pss_File": 18382,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 247580,
      "VmRSS": 247580,
      "RssAnon": 228464,
      "RssFile": 19116,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18592783,
      "read_bytes": 0,
      "write_bytes": 26980352,
      "Pss": 245090,
      "Pss_Anon": 226580,
      "Pss_File": 18510,
      "Pss_Shmem": 0
    },
    "between": {
      "VmHWM": 247404,
      "VmRSS": 245412,
      "RssAnon": 226232,
      "RssFile": 19180,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18592827,
      "read_bytes": 0,
      "write_bytes": 26980352,
      "Pss": 244806,
      "Pss_Anon": 226232,
      "Pss_File": 18574,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 219052,
      "VmRSS": 219052,
      "RssAnon": 201152,
      "RssFile": 17900,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18574280,
      "read_bytes": 0,
      "write_bytes": 26951680,
      "Pss": 218446,
      "Pss_Anon": 201152,
      "Pss_File": 17294,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 219244,
      "VmRSS": 219244,
      "RssAnon": 201344,
      "RssFile": 17900,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18592600,
      "read_bytes": 0,
      "write_bytes": 26980352,
      "Pss": 218638,
      "Pss_Anon": 201344,
      "Pss_File": 17294,
      "Pss_Shmem": 0
    },
    "left": {},
    "right": {},
    "join": {
      "VmHWM": 243932,
      "VmRSS": 243932,
      "RssAnon": 224944,
      "RssFile": 18988,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18592734,
      "read_bytes": 0,
      "write_bytes": 26980352,
      "Pss": 243326,
      "Pss_Anon": 224944,
      "Pss_File": 18382,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 247580,
      "VmRSS": 247580,
      "RssAnon": 228464,
      "RssFile": 19116,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18592783,
      "read_bytes": 0,
      "write_bytes": 26980352
    }
  },
  "final_sample": {
    "VmHWM": 247404,
    "VmRSS": 245412,
    "RssAnon": 226232,
    "RssFile": 19180,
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

<details><summary>gamma-1704-32768/reopen.json</summary>

```json
{
  "binary": "large-owner-c1704-gamma",
  "mode": "reopen",
  "n": 32768,
  "utc": "2026-12-03T18:59:18.779679+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 74532,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.317701,
  "cpu_sys": 0.020441,
  "wall_s": 0.44327214599979925,
  "events": [
    [
      0.003258654000092065,
      "begin",
      "reopen"
    ],
    [
      0.22006488099941635,
      "end",
      "reopen"
    ],
    [
      0.2200698189999457,
      "begin",
      "steady"
    ],
    [
      0.3201788110000052,
      "end",
      "steady"
    ],
    [
      0.32018315699951927,
      "begin",
      "left"
    ],
    [
      0.3203132429998732,
      "end",
      "left"
    ],
    [
      0.32031789000029676,
      "begin",
      "right"
    ],
    [
      0.32034196599943243,
      "end",
      "right"
    ],
    [
      0.32034385899987683,
      "begin",
      "join"
    ],
    [
      0.3885378459999629,
      "end",
      "join"
    ],
    [
      0.3885430840000481,
      "begin",
      "anti"
    ],
    [
      0.40572567700019135,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "reopen": 0.21680622699932428,
    "steady": 0.10010899200005952,
    "left": 0.00013008600035391282,
    "right": 2.4075999135675374e-05,
    "join": 0.06819398700008605,
    "anti": 0.017182593000143243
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
      "VmHWM": 65708,
      "VmRSS": 65708,
      "RssAnon": 48464,
      "RssFile": 17244,
      "RssShmem": 0,
      "rchar": 4595651,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 65154,
      "Pss_Anon": 48512,
      "Pss_File": 16642,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 66480,
      "VmRSS": 66480,
      "RssAnon": 49232,
      "RssFile": 17248,
      "RssShmem": 0,
      "rchar": 4595907,
      "wchar": 55,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 65874,
      "Pss_Anon": 49232,
      "Pss_File": 16642,
      "Pss_Shmem": 0
    },
    "join": {
      "VmHWM": 73656,
      "VmRSS": 73656,
      "RssAnon": 54872,
      "RssFile": 18784,
      "RssShmem": 0,
      "rchar": 4595907,
      "wchar": 188,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 72574,
      "Pss_Anon": 54396,
      "Pss_File": 18178,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 74404,
      "VmRSS": 74404,
      "RssAnon": 55556,
      "RssFile": 18848,
      "RssShmem": 0,
      "rchar": 4595907,
      "wchar": 236,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "between": {
      "VmHWM": 74532,
      "VmRSS": 74348,
      "RssAnon": 55436,
      "RssFile": 18912,
      "RssShmem": 0,
      "rchar": 4595907,
      "wchar": 278,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 73742,
      "Pss_Anon": 55436,
      "Pss_File": 18306,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 65708,
      "VmRSS": 65708,
      "RssAnon": 48464,
      "RssFile": 17244,
      "RssShmem": 0,
      "rchar": 4595651,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 65154,
      "Pss_Anon": 48512,
      "Pss_File": 16642,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 66480,
      "VmRSS": 66480,
      "RssAnon": 49232,
      "RssFile": 17248,
      "RssShmem": 0,
      "rchar": 4595907,
      "wchar": 55,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 65874,
      "Pss_Anon": 49232,
      "Pss_File": 16642,
      "Pss_Shmem": 0
    },
    "left": {},
    "right": {},
    "join": {
      "VmHWM": 73656,
      "VmRSS": 73656,
      "RssAnon": 54872,
      "RssFile": 18784,
      "RssShmem": 0,
      "rchar": 4595907,
      "wchar": 188,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "anti": {
      "VmHWM": 74404,
      "VmRSS": 74404,
      "RssAnon": 55556,
      "RssFile": 18848,
      "RssShmem": 0,
      "rchar": 4595907,
      "wchar": 236,
      "read_bytes": 0,
      "write_bytes": 0
    }
  },
  "final_sample": {
    "VmHWM": 74532,
    "VmRSS": 74348,
    "RssAnon": 55436,
    "RssFile": 18912,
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

<details><summary>gamma-1704-32768/seed.json</summary>

```json
{
  "binary": "large-owner-c1704-gamma",
  "mode": "seed",
  "n": 32768,
  "utc": "2026-12-03T18:59:17.730537+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 76020,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.525021,
  "cpu_sys": 0.108181,
  "wall_s": 1.0482493680001426,
  "events": [
    [
      0.01079301600020699,
      "begin",
      "create"
    ],
    [
      0.01965564900001482,
      "end",
      "create"
    ],
    [
      0.01966006499969808,
      "begin",
      "seed"
    ],
    [
      0.8211196390002442,
      "end",
      "seed"
    ],
    [
      0.8211239960000967,
      "begin",
      "steady"
    ],
    [
      0.9205835100001423,
      "end",
      "steady"
    ],
    [
      0.9205880870003966,
      "begin",
      "left"
    ],
    [
      0.9208044409997456,
      "end",
      "left"
    ],
    [
      0.9208061930003169,
      "begin",
      "right"
    ],
    [
      0.9208086270000422,
      "end",
      "right"
    ],
    [
      0.9208099090001269,
      "begin",
      "join"
    ],
    [
      0.9906338520004283,
      "end",
      "join"
    ],
    [
      0.9906389300003866,
      "begin",
      "anti"
    ],
    [
      1.0075308209998184,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "create": 0.008862632999807829,
    "seed": 0.8014595740005461,
    "steady": 0.0994595140000456,
    "left": 0.0002163539993489394,
    "right": 2.43399972532643e-06,
    "join": 0.06982394300030137,
    "anti": 0.01689189099943178
  },
  "phase_max": {
    "startup": {
      "VmHWM": 224,
      "VmRSS": 224,
      "RssAnon": 104,
      "RssFile": 120,
      "RssShmem": 0,
      "rchar": 0,
      "wchar": 0,
      "read_bytes": 16384,
      "write_bytes": 0
    },
    "seed": {
      "VmHWM": 68484,
      "VmRSS": 68484,
      "RssAnon": 50724,
      "RssFile": 17760,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4594865,
      "read_bytes": 29089792,
      "write_bytes": 6692864,
      "Pss": 67878,
      "Pss_Anon": 50724,
      "Pss_File": 17154,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 68484,
      "VmRSS": 68484,
      "RssAnon": 50724,
      "RssFile": 17760,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4594912,
      "read_bytes": 29089792,
      "write_bytes": 6692864,
      "Pss": 67878,
      "Pss_Anon": 50724,
      "Pss_File": 17154,
      "Pss_Shmem": 0
    },
    "join": {
      "VmHWM": 75276,
      "VmRSS": 75276,
      "RssAnon": 56428,
      "RssFile": 18848,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4595045,
      "read_bytes": 29089792,
      "write_bytes": 6692864,
      "Pss": 73958,
      "Pss_Anon": 55716,
      "Pss_File": 18242,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 76008,
      "VmRSS": 76008,
      "RssAnon": 57032,
      "RssFile": 18976,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4595093,
      "read_bytes": 29089792,
      "write_bytes": 6692864
    },
    "between": {
      "VmHWM": 76020,
      "VmRSS": 75952,
      "RssAnon": 56912,
      "RssFile": 19040,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4595135,
      "read_bytes": 29089792,
      "write_bytes": 6692864,
      "Pss": 75346,
      "Pss_Anon": 56912,
      "Pss_File": 18434,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 68484,
      "VmRSS": 68484,
      "RssAnon": 50724,
      "RssFile": 17760,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4594865,
      "read_bytes": 29089792,
      "write_bytes": 6692864,
      "Pss": 67878,
      "Pss_Anon": 50724,
      "Pss_File": 17154,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 68484,
      "VmRSS": 68484,
      "RssAnon": 50724,
      "RssFile": 17760,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4594912,
      "read_bytes": 29089792,
      "write_bytes": 6692864,
      "Pss": 67878,
      "Pss_Anon": 50724,
      "Pss_File": 17154,
      "Pss_Shmem": 0
    },
    "left": {},
    "right": {},
    "join": {
      "VmHWM": 75276,
      "VmRSS": 75276,
      "RssAnon": 56428,
      "RssFile": 18848,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4595045,
      "read_bytes": 29089792,
      "write_bytes": 6692864
    },
    "anti": {
      "VmHWM": 76008,
      "VmRSS": 76008,
      "RssAnon": 57032,
      "RssFile": 18976,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4595093,
      "read_bytes": 29089792,
      "write_bytes": 6692864
    }
  },
  "final_sample": {
    "VmHWM": 76020,
    "VmRSS": 75952,
    "RssAnon": 56912,
    "RssFile": 19040,
    "RssShmem": 0,
    "rchar": 10963,
    "wchar": 4595135,
    "read_bytes": 29089792,
    "write_bytes": 6692864,
    "Pss": 75346,
    "Pss_Anon": 56912,
    "Pss_File": 18434,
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

<details><summary>gamma-1705-131072/reopen.json</summary>

```json
{
  "binary": "large-owner-c1705-gamma",
  "mode": "reopen",
  "n": 131072,
  "utc": "2026-12-03T18:59:27.260576+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 240168,
  "rss_accounting": "native_wait4",
  "cpu_user": 1.444001,
  "cpu_sys": 0.086955,
  "wall_s": 1.6953604460004499,
  "events": [
    [
      0.002474087999871699,
      "begin",
      "reopen"
    ],
    [
      0.9530009979998795,
      "end",
      "reopen"
    ],
    [
      0.9530043630002183,
      "begin",
      "steady"
    ],
    [
      1.0531611129999874,
      "end",
      "steady"
    ],
    [
      1.0531649989998186,
      "begin",
      "left"
    ],
    [
      1.0532681439999578,
      "end",
      "left"
    ],
    [
      1.0532702470000004,
      "begin",
      "right"
    ],
    [
      1.0532726100000218,
      "end",
      "right"
    ],
    [
      1.0532743029998528,
      "begin",
      "join"
    ],
    [
      1.3705642659997466,
      "end",
      "join"
    ],
    [
      1.3705679020004027,
      "begin",
      "anti"
    ],
    [
      1.5437852470004145,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "reopen": 0.9505269100000078,
    "steady": 0.10015674999976909,
    "left": 0.00010314500013919314,
    "right": 2.3630000214325264e-06,
    "join": 0.31728996299989376,
    "anti": 0.17321734500001185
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
      "VmHWM": 211648,
      "VmRSS": 211648,
      "RssAnon": 194908,
      "RssFile": 16740,
      "RssShmem": 0,
      "rchar": 18593299,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 207650,
      "Pss_Anon": 191512,
      "Pss_File": 16138,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 211812,
      "VmRSS": 211812,
      "RssAnon": 195004,
      "RssFile": 16808,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 55,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 211206,
      "Pss_Anon": 195004,
      "Pss_File": 16202,
      "Pss_Shmem": 0
    },
    "join": {
      "VmHWM": 236332,
      "VmRSS": 236332,
      "RssAnon": 218116,
      "RssFile": 18216,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 189,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 235562,
      "Pss_Anon": 217952,
      "Pss_File": 17610,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 240292,
      "VmRSS": 240292,
      "RssAnon": 222012,
      "RssFile": 18280,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 238,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 239686,
      "Pss_Anon": 222012,
      "Pss_File": 17674,
      "Pss_Shmem": 0
    },
    "between": {
      "VmHWM": 240168,
      "VmRSS": 238124,
      "RssAnon": 219716,
      "RssFile": 18408,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 282,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 237518,
      "Pss_Anon": 219716,
      "Pss_File": 17802,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 211648,
      "VmRSS": 211648,
      "RssAnon": 194908,
      "RssFile": 16740,
      "RssShmem": 0,
      "rchar": 18593299,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 211812,
      "VmRSS": 211812,
      "RssAnon": 195004,
      "RssFile": 16808,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 55,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 211206,
      "Pss_Anon": 195004,
      "Pss_File": 16202,
      "Pss_Shmem": 0
    },
    "left": {},
    "right": {},
    "join": {
      "VmHWM": 236332,
      "VmRSS": 236332,
      "RssAnon": 218116,
      "RssFile": 18216,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 189,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "anti": {
      "VmHWM": 240168,
      "VmRSS": 238768,
      "RssAnon": 220488,
      "RssFile": 18280,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 238,
      "read_bytes": 0,
      "write_bytes": 0
    }
  },
  "final_sample": {
    "VmHWM": 240168,
    "VmRSS": 238124,
    "RssAnon": 219716,
    "RssFile": 18408,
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

<details><summary>gamma-1705-131072/seed.json</summary>

```json
{
  "binary": "large-owner-c1705-gamma",
  "mode": "seed",
  "n": 131072,
  "utc": "2026-12-03T18:59:23.908960+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 246792,
  "rss_accounting": "native_wait4",
  "cpu_user": 1.638659,
  "cpu_sys": 0.537054,
  "wall_s": 3.3510848220003027,
  "events": [
    [
      0.003349798999806808,
      "begin",
      "create"
    ],
    [
      0.007566119999864895,
      "end",
      "create"
    ],
    [
      0.007570095999653859,
      "begin",
      "seed"
    ],
    [
      2.682306621999487,
      "end",
      "seed"
    ],
    [
      2.682312269999784,
      "begin",
      "steady"
    ],
    [
      2.7824432420002267,
      "end",
      "steady"
    ],
    [
      2.7824469469996984,
      "begin",
      "left"
    ],
    [
      2.782572156000242,
      "end",
      "left"
    ],
    [
      2.7825741990000097,
      "begin",
      "right"
    ],
    [
      2.782576853000137,
      "end",
      "right"
    ],
    [
      2.782578405000095,
      "begin",
      "join"
    ],
    [
      3.1405221409995647,
      "end",
      "join"
    ],
    [
      3.1405264980003267,
      "begin",
      "anti"
    ],
    [
      3.2220211909998397,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "create": 0.0042163210000580875,
    "seed": 2.6747365259998332,
    "steady": 0.10013097200044285,
    "left": 0.00012520900054369122,
    "right": 2.654000127222389e-06,
    "join": 0.35794373599946994,
    "anti": 0.08149469299951306
  },
  "phase_max": {
    "startup": {
      "VmHWM": 172,
      "VmRSS": 172,
      "RssAnon": 100,
      "RssFile": 72,
      "RssShmem": 0,
      "rchar": 0,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "seed": {
      "VmHWM": 217600,
      "VmRSS": 217600,
      "RssAnon": 199928,
      "RssFile": 17672,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18519431,
      "read_bytes": 0,
      "write_bytes": 26869760,
      "Pss": 214074,
      "Pss_Anon": 197008,
      "Pss_File": 17066,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 218396,
      "VmRSS": 218396,
      "RssAnon": 200724,
      "RssFile": 17672,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18592600,
      "read_bytes": 0,
      "write_bytes": 26980352,
      "Pss": 217790,
      "Pss_Anon": 200724,
      "Pss_File": 17066,
      "Pss_Shmem": 0
    },
    "join": {
      "VmHWM": 243212,
      "VmRSS": 243212,
      "RssAnon": 224324,
      "RssFile": 18888,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18592734,
      "read_bytes": 0,
      "write_bytes": 26980352,
      "Pss": 242374,
      "Pss_Anon": 224092,
      "Pss_File": 18282,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 246792,
      "VmRSS": 246604,
      "RssAnon": 227588,
      "RssFile": 19016,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18592783,
      "read_bytes": 0,
      "write_bytes": 26980352,
      "Pss": 246094,
      "Pss_Anon": 227684,
      "Pss_File": 18410,
      "Pss_Shmem": 0
    },
    "between": {
      "VmHWM": 246792,
      "VmRSS": 244628,
      "RssAnon": 225612,
      "RssFile": 19016,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18592827,
      "read_bytes": 0,
      "write_bytes": 26980352,
      "Pss": 244022,
      "Pss_Anon": 225612,
      "Pss_File": 18410,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 217600,
      "VmRSS": 217600,
      "RssAnon": 199928,
      "RssFile": 17672,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18519431,
      "read_bytes": 0,
      "write_bytes": 26869760
    },
    "steady": {
      "VmHWM": 218396,
      "VmRSS": 218396,
      "RssAnon": 200724,
      "RssFile": 17672,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18592600,
      "read_bytes": 0,
      "write_bytes": 26980352,
      "Pss": 217781,
      "Pss_Anon": 200724,
      "Pss_File": 17057,
      "Pss_Shmem": 0
    },
    "left": {},
    "right": {},
    "join": {
      "VmHWM": 243212,
      "VmRSS": 243212,
      "RssAnon": 224324,
      "RssFile": 18888,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18592734,
      "read_bytes": 0,
      "write_bytes": 26980352
    },
    "anti": {
      "VmHWM": 246792,
      "VmRSS": 245400,
      "RssAnon": 226384,
      "RssFile": 19016,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18592783,
      "read_bytes": 0,
      "write_bytes": 26980352
    }
  },
  "final_sample": {
    "VmHWM": 246792,
    "VmRSS": 244628,
    "RssAnon": 225612,
    "RssFile": 19016,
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

<details><summary>gamma-1705-32768/reopen.json</summary>

```json
{
  "binary": "large-owner-c1705-gamma",
  "mode": "reopen",
  "n": 32768,
  "utc": "2026-12-03T18:59:19.967043+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 74420,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.418116,
  "cpu_sys": 0.035104,
  "wall_s": 0.5720194759996957,
  "events": [
    [
      0.0028009309999106335,
      "begin",
      "reopen"
    ],
    [
      0.21761562499978027,
      "end",
      "reopen"
    ],
    [
      0.21762013099942124,
      "begin",
      "steady"
    ],
    [
      0.3355720069994277,
      "end",
      "steady"
    ],
    [
      0.335831497000072,
      "begin",
      "left"
    ],
    [
      0.33595246899949416,
      "end",
      "left"
    ],
    [
      0.33595665499979077,
      "begin",
      "right"
    ],
    [
      0.336006229999839,
      "end",
      "right"
    ],
    [
      0.33603674599999067,
      "begin",
      "join"
    ],
    [
      0.4969557200001873,
      "end",
      "join"
    ],
    [
      0.4969604679999975,
      "begin",
      "anti"
    ],
    [
      0.5171087999997326,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "reopen": 0.21481469399986963,
    "steady": 0.11795187600000645,
    "left": 0.0001209719994221814,
    "right": 4.9575000048207585e-05,
    "join": 0.1609189740001966,
    "anti": 0.020148331999735092
  },
  "phase_max": {
    "startup": {
      "VmHWM": 220,
      "VmRSS": 220,
      "RssAnon": 100,
      "RssFile": 120,
      "RssShmem": 0,
      "rchar": 956,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "reopen": {
      "VmHWM": 65544,
      "VmRSS": 65544,
      "RssAnon": 48328,
      "RssFile": 17216,
      "RssShmem": 0,
      "rchar": 4595651,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 65022,
      "Pss_Anon": 48408,
      "Pss_File": 16614,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 66304,
      "VmRSS": 66304,
      "RssAnon": 49084,
      "RssFile": 17220,
      "RssShmem": 0,
      "rchar": 4595907,
      "wchar": 55,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 65698,
      "Pss_Anon": 49084,
      "Pss_File": 16614,
      "Pss_Shmem": 0
    },
    "join": {
      "VmHWM": 73476,
      "VmRSS": 73476,
      "RssAnon": 54720,
      "RssFile": 18756,
      "RssShmem": 0,
      "rchar": 4595907,
      "wchar": 188,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 72126,
      "Pss_Anon": 53976,
      "Pss_File": 18150,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 74236,
      "VmRSS": 74236,
      "RssAnon": 55352,
      "RssFile": 18884,
      "RssShmem": 0,
      "rchar": 4595907,
      "wchar": 236,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "between": {
      "VmHWM": 74420,
      "VmRSS": 74172,
      "RssAnon": 55288,
      "RssFile": 18884,
      "RssShmem": 0,
      "rchar": 4595907,
      "wchar": 278,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 73566,
      "Pss_Anon": 55288,
      "Pss_File": 18278,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 65544,
      "VmRSS": 65544,
      "RssAnon": 48328,
      "RssFile": 17216,
      "RssShmem": 0,
      "rchar": 4595651,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 65022,
      "Pss_Anon": 48408,
      "Pss_File": 16614,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 66304,
      "VmRSS": 66304,
      "RssAnon": 49084,
      "RssFile": 17220,
      "RssShmem": 0,
      "rchar": 4595907,
      "wchar": 55,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 65698,
      "Pss_Anon": 49084,
      "Pss_File": 16614,
      "Pss_Shmem": 0
    },
    "left": {},
    "right": {},
    "join": {
      "VmHWM": 73476,
      "VmRSS": 73476,
      "RssAnon": 54720,
      "RssFile": 18756,
      "RssShmem": 0,
      "rchar": 4595907,
      "wchar": 188,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "anti": {
      "VmHWM": 74236,
      "VmRSS": 74236,
      "RssAnon": 55352,
      "RssFile": 18884,
      "RssShmem": 0,
      "rchar": 4595907,
      "wchar": 236,
      "read_bytes": 0,
      "write_bytes": 0
    }
  },
  "final_sample": {
    "VmHWM": 74420,
    "VmRSS": 74172,
    "RssAnon": 55288,
    "RssFile": 18884,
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
  "utc": "2026-12-03T18:59:19.224822+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 75652,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.400347,
  "cpu_sys": 0.006811,
  "wall_s": 0.7418477849996634,
  "events": [
    [
      0.003184291999787092,
      "begin",
      "create"
    ],
    [
      0.007989525999619218,
      "end",
      "create"
    ],
    [
      0.0079931319996831,
      "begin",
      "seed"
    ],
    [
      0.528798108999581,
      "end",
      "seed"
    ],
    [
      0.5288035679996028,
      "begin",
      "steady"
    ],
    [
      0.6289461280002797,
      "end",
      "steady"
    ],
    [
      0.628950383999836,
      "begin",
      "left"
    ],
    [
      0.6290957829996842,
      "end",
      "left"
    ],
    [
      0.6290975949996209,
      "begin",
      "right"
    ],
    [
      0.62910003900015,
      "end",
      "right"
    ],
    [
      0.6291016309996849,
      "begin",
      "join"
    ],
    [
      0.6971585170003891,
      "end",
      "join"
    ],
    [
      0.6971633739995013,
      "begin",
      "anti"
    ],
    [
      0.7142097630003263,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "create": 0.004805233999832126,
    "seed": 0.5208049769998979,
    "steady": 0.1001425600006769,
    "left": 0.000145398999848112,
    "right": 2.444000529067125e-06,
    "join": 0.06805688600070425,
    "anti": 0.017046389000825002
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
    "seed": {
      "VmHWM": 67256,
      "VmRSS": 67256,
      "RssAnon": 49768,
      "RssFile": 17488,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4523172,
      "read_bytes": 0,
      "write_bytes": 6586368,
      "Pss": 62962,
      "Pss_Anon": 46080,
      "Pss_File": 16882,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 68044,
      "VmRSS": 68044,
      "RssAnon": 50556,
      "RssFile": 17488,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4594912,
      "read_bytes": 0,
      "write_bytes": 6692864,
      "Pss": 67438,
      "Pss_Anon": 50556,
      "Pss_File": 16882,
      "Pss_Shmem": 0
    },
    "join": {
      "VmHWM": 74784,
      "VmRSS": 74784,
      "RssAnon": 56272,
      "RssFile": 18512,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4595045,
      "read_bytes": 0,
      "write_bytes": 6692864,
      "Pss": 73566,
      "Pss_Anon": 55660,
      "Pss_File": 17906,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 75572,
      "VmRSS": 75572,
      "RssAnon": 56868,
      "RssFile": 18704,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4595093,
      "read_bytes": 0,
      "write_bytes": 6692864
    },
    "between": {
      "VmHWM": 75652,
      "VmRSS": 75512,
      "RssAnon": 56744,
      "RssFile": 18768,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4595135,
      "read_bytes": 0,
      "write_bytes": 6692864,
      "Pss": 74906,
      "Pss_Anon": 56744,
      "Pss_File": 18162,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 67256,
      "VmRSS": 67256,
      "RssAnon": 49768,
      "RssFile": 17488,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4523172,
      "read_bytes": 0,
      "write_bytes": 6586368
    },
    "steady": {
      "VmHWM": 68044,
      "VmRSS": 68044,
      "RssAnon": 50556,
      "RssFile": 17488,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4594912,
      "read_bytes": 0,
      "write_bytes": 6692864,
      "Pss": 67438,
      "Pss_Anon": 50556,
      "Pss_File": 16882,
      "Pss_Shmem": 0
    },
    "left": {},
    "right": {},
    "join": {
      "VmHWM": 74784,
      "VmRSS": 74784,
      "RssAnon": 56272,
      "RssFile": 18512,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4595045,
      "read_bytes": 0,
      "write_bytes": 6692864
    },
    "anti": {
      "VmHWM": 75572,
      "VmRSS": 75572,
      "RssAnon": 56868,
      "RssFile": 18704,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4595093,
      "read_bytes": 0,
      "write_bytes": 6692864
    }
  },
  "final_sample": {
    "VmHWM": 75652,
    "VmRSS": 75512,
    "RssAnon": 56744,
    "RssFile": 18768,
    "RssShmem": 0,
    "rchar": 10963,
    "wchar": 4595135,
    "read_bytes": 0,
    "write_bytes": 6692864,
    "Pss": 74906,
    "Pss_Anon": 56744,
    "Pss_File": 18162,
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
  "utc": "2026-12-03T18:59:23.647030+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 4096,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.101316,
  "cpu_sys": 0.046388,
  "wall_s": 0.25025139300032606,
  "events": [
    [
      0.0032363360005547293,
      "begin",
      "reopen"
    ],
    [
      0.04439288300000044,
      "end",
      "reopen"
    ],
    [
      0.04439608800021233,
      "begin",
      "steady"
    ],
    [
      0.14456812200023705,
      "end",
      "steady"
    ],
    [
      0.1445726090005337,
      "begin",
      "left"
    ],
    [
      0.1469312050003282,
      "end",
      "left"
    ],
    [
      0.1469342600003074,
      "begin",
      "right"
    ],
    [
      0.14738664000014978,
      "end",
      "right"
    ],
    [
      0.14738867300002312,
      "begin",
      "join"
    ],
    [
      0.1948049210004683,
      "end",
      "join"
    ],
    [
      0.19480854599987651,
      "begin",
      "anti"
    ],
    [
      0.2493194240005323,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "reopen": 0.04115654699944571,
    "steady": 0.10017203400002472,
    "left": 0.0023585959997944883,
    "right": 0.0004523799998423783,
    "join": 0.047416248000445194,
    "anti": 0.054510878000655794
  },
  "phase_max": {
    "startup": {
      "VmHWM": 180,
      "VmRSS": 180,
      "RssAnon": 100,
      "RssFile": 80,
      "RssShmem": 0,
      "rchar": 1068,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "reopen": {
      "VmHWM": 2016,
      "VmRSS": 2016,
      "RssAnon": 316,
      "RssFile": 1700,
      "RssShmem": 0,
      "rchar": 100529800,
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
      "Pss": 1439,
      "Pss_Anon": 324,
      "Pss_File": 1115,
      "Pss_Shmem": 0
    },
    "join": {
      "VmHWM": 4112,
      "VmRSS": 4112,
      "RssAnon": 2312,
      "RssFile": 1800,
      "RssShmem": 0,
      "rchar": 107509384,
      "wchar": 237,
      "read_bytes": 0,
      "write_bytes": 192512,
      "Pss": 3451,
      "Pss_Anon": 2312,
      "Pss_File": 1139,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 4112,
      "VmRSS": 4112,
      "RssAnon": 2312,
      "RssFile": 1800,
      "RssShmem": 0,
      "rchar": 111564424,
      "wchar": 286,
      "read_bytes": 0,
      "write_bytes": 192512,
      "Pss": 3451,
      "Pss_Anon": 2312,
      "Pss_File": 1139,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 2016,
      "VmRSS": 2016,
      "RssAnon": 316,
      "RssFile": 1700,
      "RssShmem": 0,
      "rchar": 100529800,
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
      "Pss": 1439,
      "Pss_Anon": 324,
      "Pss_File": 1115,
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
      "rchar": 107509384,
      "wchar": 237,
      "read_bytes": 0,
      "write_bytes": 192512,
      "Pss": 3451,
      "Pss_Anon": 2312,
      "Pss_File": 1139,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 4112,
      "VmRSS": 4112,
      "RssAnon": 2312,
      "RssFile": 1800,
      "RssShmem": 0,
      "rchar": 111564424,
      "wchar": 286,
      "read_bytes": 0,
      "write_bytes": 192512,
      "Pss": 3451,
      "Pss_Anon": 2312,
      "Pss_File": 1139,
      "Pss_Shmem": 0
    }
  },
  "final_sample": {
    "VmHWM": 4112,
    "VmRSS": 4112,
    "RssAnon": 2312,
    "RssFile": 1800,
    "RssShmem": 0,
    "rchar": 111564424,
    "wchar": 286,
    "read_bytes": 0,
    "write_bytes": 192512,
    "Pss": 3451,
    "Pss_Anon": 2312,
    "Pss_File": 1139,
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
  "utc": "2026-12-03T18:59:21.280329+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 4480,
  "rss_accounting": "native_wait4",
  "cpu_user": 1.393283,
  "cpu_sys": 0.181471,
  "wall_s": 2.365619139000046,
  "events": [
    [
      0.0023084559998096665,
      "begin",
      "create"
    ],
    [
      0.012658786999963922,
      "end",
      "create"
    ],
    [
      0.012660980999498861,
      "begin",
      "seed"
    ],
    [
      2.1607095069994102,
      "end",
      "seed"
    ],
    [
      2.1607140739997703,
      "begin",
      "steady"
    ],
    [
      2.260907699999734,
      "end",
      "steady"
    ],
    [
      2.2609127079995233,
      "begin",
      "left"
    ],
    [
      2.264507221999338,
      "end",
      "left"
    ],
    [
      2.2645092249995287,
      "begin",
      "right"
    ],
    [
      2.265605734000019,
      "end",
      "right"
    ],
    [
      2.2656076869998287,
      "begin",
      "join"
    ],
    [
      2.3149190939993787,
      "end",
      "join"
    ],
    [
      2.3149236909994215,
      "begin",
      "anti"
    ],
    [
      2.3644067359991823,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "create": 0.010350331000154256,
    "seed": 2.1480485259999114,
    "steady": 0.10019362599996384,
    "left": 0.003594513999814808,
    "right": 0.0010965090004901867,
    "join": 0.049311406999549945,
    "anti": 0.04948304499976075
  },
  "phase_max": {
    "startup": {
      "VmHWM": 180,
      "VmRSS": 180,
      "RssAnon": 100,
      "RssFile": 80,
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
      "wchar": 82993,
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
      "wchar": 100005393,
      "read_bytes": 0,
      "write_bytes": 104419328,
      "Pss": 3965,
      "Pss_Anon": 2764,
      "Pss_File": 1201,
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
      "Pss": 3965,
      "Pss_Anon": 2764,
      "Pss_File": 1201,
      "Pss_Shmem": 0
    },
    "right": {
      "VmHWM": 4636,
      "VmRSS": 4636,
      "RssAnon": 2764,
      "RssFile": 1872,
      "RssShmem": 0,
      "rchar": 2864880,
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
      "rchar": 7218928,
      "wchar": 100524734,
      "read_bytes": 0,
      "write_bytes": 104955904,
      "Pss": 3973,
      "Pss_Anon": 2764,
      "Pss_File": 1209,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 4644,
      "VmRSS": 4644,
      "RssAnon": 2764,
      "RssFile": 1880,
      "RssShmem": 0,
      "rchar": 10958576,
      "wchar": 100524783,
      "read_bytes": 0,
      "write_bytes": 104955904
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
      "wchar": 82993,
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
      "wchar": 100005393,
      "read_bytes": 0,
      "write_bytes": 104419328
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
      "Pss": 3965,
      "Pss_Anon": 2764,
      "Pss_File": 1201,
      "Pss_Shmem": 0
    },
    "left": {},
    "right": {
      "VmHWM": 4636,
      "VmRSS": 4636,
      "RssAnon": 2764,
      "RssFile": 1872,
      "RssShmem": 0,
      "rchar": 2864880,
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
      "rchar": 7218928,
      "wchar": 100524734,
      "read_bytes": 0,
      "write_bytes": 104955904,
      "Pss": 3973,
      "Pss_Anon": 2764,
      "Pss_File": 1209,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 4644,
      "VmRSS": 4644,
      "RssAnon": 2764,
      "RssFile": 1880,
      "RssShmem": 0,
      "rchar": 10958576,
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
    "rchar": 10958576,
    "wchar": 100524783,
    "read_bytes": 0,
    "write_bytes": 104955904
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
  "utc": "2026-12-03T18:59:21.146413+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 2944,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.020848,
  "cpu_sys": 0.008383,
  "wall_s": 0.13106732800042664,
  "events": [
    [
      0.002611957000226539,
      "begin",
      "reopen"
    ],
    [
      0.010211372000412666,
      "end",
      "reopen"
    ],
    [
      0.010214847000497684,
      "begin",
      "steady"
    ],
    [
      0.11036154300018097,
      "end",
      "steady"
    ],
    [
      0.11036580000018148,
      "begin",
      "left"
    ],
    [
      0.1109411249999539,
      "end",
      "left"
    ],
    [
      0.11094303800018679,
      "begin",
      "right"
    ],
    [
      0.11112977799984947,
      "end",
      "right"
    ],
    [
      0.11113243199997669,
      "begin",
      "join"
    ],
    [
      0.12092514100004337,
      "end",
      "join"
    ],
    [
      0.12092905600002268,
      "begin",
      "anti"
    ],
    [
      0.13036837799973,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "reopen": 0.007599415000186127,
    "steady": 0.10014669599968329,
    "left": 0.0005753249997724197,
    "right": 0.0001867399996626773,
    "join": 0.00979270900006668,
    "anti": 0.009439321999707317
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
      "VmHWM": 1964,
      "VmRSS": 1964,
      "RssAnon": 324,
      "RssFile": 1640,
      "RssShmem": 0,
      "rchar": 24268576,
      "wchar": 71,
      "read_bytes": 0,
      "write_bytes": 61440,
      "Pss": 1311,
      "Pss_Anon": 324,
      "Pss_File": 987,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 2972,
      "VmRSS": 2972,
      "RssAnon": 1300,
      "RssFile": 1672,
      "RssShmem": 0,
      "rchar": 25272096,
      "wchar": 252,
      "read_bytes": 0,
      "write_bytes": 61440
    }
  },
  "phase_end": {
    "reopen": {},
    "steady": {
      "VmHWM": 1964,
      "VmRSS": 1964,
      "RssAnon": 324,
      "RssFile": 1640,
      "RssShmem": 0,
      "rchar": 24268576,
      "wchar": 71,
      "read_bytes": 0,
      "write_bytes": 61440,
      "Pss": 1311,
      "Pss_Anon": 324,
      "Pss_File": 987,
      "Pss_Shmem": 0
    },
    "left": {},
    "right": {},
    "join": {},
    "anti": {
      "VmHWM": 2972,
      "VmRSS": 2972,
      "RssAnon": 1300,
      "RssFile": 1672,
      "RssShmem": 0,
      "rchar": 25272096,
      "wchar": 252,
      "read_bytes": 0,
      "write_bytes": 61440
    }
  },
  "final_sample": {
    "VmHWM": 2972,
    "VmRSS": 2972,
    "RssAnon": 1300,
    "RssFile": 1672,
    "RssShmem": 0,
    "rchar": 25272096,
    "wchar": 252,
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
  "utc": "2026-12-03T18:59:20.542641+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 4352,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.340351,
  "cpu_sys": 0.01362,
  "wall_s": 0.6033637710006587,
  "events": [
    [
      0.004215838000163785,
      "begin",
      "create"
    ],
    [
      0.013925136000580096,
      "end",
      "create"
    ],
    [
      0.01392836100058048,
      "begin",
      "seed"
    ],
    [
      0.4820271260005029,
      "end",
      "seed"
    ],
    [
      0.48203341500084207,
      "begin",
      "steady"
    ],
    [
      0.5821365770007105,
      "end",
      "steady"
    ],
    [
      0.5821412230006899,
      "begin",
      "left"
    ],
    [
      0.5824459120003667,
      "end",
      "left"
    ],
    [
      0.5824480150004092,
      "begin",
      "right"
    ],
    [
      0.582530248000694,
      "end",
      "right"
    ],
    [
      0.5825317310000173,
      "begin",
      "join"
    ],
    [
      0.5928218610006297,
      "end",
      "join"
    ],
    [
      0.5928247760002705,
      "begin",
      "anti"
    ],
    [
      0.6025104080008532,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "create": 0.009709298000416311,
    "seed": 0.4680987649999224,
    "steady": 0.10010316199986846,
    "left": 0.0003046889996767277,
    "right": 8.223300028475933e-05,
    "join": 0.010290130000612407,
    "anti": 0.0096856320005827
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
      "VmHWM": 4496,
      "VmRSS": 4496,
      "RssAnon": 2752,
      "RssFile": 1744,
      "RssShmem": 0,
      "rchar": 46832,
      "wchar": 23773001,
      "read_bytes": 32768,
      "write_bytes": 24920064,
      "Pss": 3825,
      "Pss_Anon": 2752,
      "Pss_File": 1073,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 4496,
      "VmRSS": 4496,
      "RssAnon": 2752,
      "RssFile": 1744,
      "RssShmem": 0,
      "rchar": 46832,
      "wchar": 24259208,
      "read_bytes": 32768,
      "write_bytes": 25427968,
      "Pss": 3825,
      "Pss_Anon": 2752,
      "Pss_File": 1073,
      "Pss_Shmem": 0
    },
    "join": {
      "VmHWM": 4504,
      "VmRSS": 4504,
      "RssAnon": 2752,
      "RssFile": 1752,
      "RssShmem": 0,
      "rchar": 599792,
      "wchar": 24259389,
      "read_bytes": 32768,
      "write_bytes": 25427968
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 4496,
      "VmRSS": 4496,
      "RssAnon": 2752,
      "RssFile": 1744,
      "RssShmem": 0,
      "rchar": 46832,
      "wchar": 23773001,
      "read_bytes": 32768,
      "write_bytes": 24920064,
      "Pss": 3825,
      "Pss_Anon": 2752,
      "Pss_File": 1073,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 4496,
      "VmRSS": 4496,
      "RssAnon": 2752,
      "RssFile": 1744,
      "RssShmem": 0,
      "rchar": 46832,
      "wchar": 24259208,
      "read_bytes": 32768,
      "write_bytes": 25427968,
      "Pss": 3825,
      "Pss_Anon": 2752,
      "Pss_File": 1073,
      "Pss_Shmem": 0
    },
    "left": {},
    "right": {},
    "join": {
      "VmHWM": 4504,
      "VmRSS": 4504,
      "RssAnon": 2752,
      "RssFile": 1752,
      "RssShmem": 0,
      "rchar": 599792,
      "wchar": 24259389,
      "read_bytes": 32768,
      "write_bytes": 25427968
    },
    "anti": {}
  },
  "final_sample": {
    "VmHWM": 4504,
    "VmRSS": 4504,
    "RssAnon": 2752,
    "RssFile": 1752,
    "RssShmem": 0,
    "rchar": 599792,
    "wchar": 24259389,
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

<details><summary>scalar-1704-1000000/reopen.json</summary>

```json
{
  "binary": "large-owner-c1704",
  "mode": "reopen",
  "n": 1000000,
  "utc": "2026-12-03T19:03:54.448357+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 2105400,
  "rss_accounting": "native_wait4",
  "cpu_user": 37.898619,
  "cpu_sys": 3.05689,
  "wall_s": 52.231604700999924,
  "events": [
    [
      0.002555303999542957,
      "begin",
      "reopen"
    ],
    [
      48.20735668799989,
      "end",
      "reopen"
    ],
    [
      48.20736003299953,
      "begin",
      "steady"
    ],
    [
      48.309818255999744,
      "end",
      "steady"
    ],
    [
      48.30982357399989,
      "begin",
      "verify"
    ],
    [
      49.15210559600018,
      "end",
      "verify"
    ],
    [
      49.15210992299944,
      "begin",
      "close"
    ]
  ],
  "phase_s": {
    "reopen": 48.20480138400035,
    "steady": 0.10245822300021246,
    "verify": 0.8422820220002905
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
      "VmHWM": 1973460,
      "VmRSS": 1973460,
      "RssAnon": 1956300,
      "RssFile": 17160,
      "RssShmem": 0,
      "rchar": 293658611,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 1972841,
      "Pss_Anon": 1956300,
      "Pss_File": 16542,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 1974388,
      "VmRSS": 1974388,
      "RssAnon": 1956300,
      "RssFile": 18088,
      "RssShmem": 0,
      "rchar": 293658867,
      "wchar": 129,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 1973765,
      "Pss_Anon": 1956300,
      "Pss_File": 17465,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 2105444,
      "VmRSS": 2105444,
      "RssAnon": 2086844,
      "RssFile": 18600,
      "RssShmem": 0,
      "rchar": 293658867,
      "wchar": 239,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 2104821,
      "Pss_Anon": 2086844,
      "Pss_File": 17977,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 2105400,
      "VmRSS": 2082004,
      "RssAnon": 2063404,
      "RssFile": 18600,
      "RssShmem": 0,
      "rchar": 293658867,
      "wchar": 288,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 2081381,
      "Pss_Anon": 2063404,
      "Pss_File": 17987,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 1973460,
      "VmRSS": 1973460,
      "RssAnon": 1956300,
      "RssFile": 17160,
      "RssShmem": 0,
      "rchar": 293658611,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 1972841,
      "Pss_Anon": 1956300,
      "Pss_File": 16541,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 1974388,
      "VmRSS": 1974388,
      "RssAnon": 1956300,
      "RssFile": 18088,
      "RssShmem": 0,
      "rchar": 293658867,
      "wchar": 129,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 1973765,
      "Pss_Anon": 1956300,
      "Pss_File": 17465,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 2105444,
      "VmRSS": 2105444,
      "RssAnon": 2086844,
      "RssFile": 18600,
      "RssShmem": 0,
      "rchar": 293658867,
      "wchar": 239,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 2104821,
      "Pss_Anon": 2086844,
      "Pss_File": 17977,
      "Pss_Shmem": 0
    }
  },
  "final_sample": {
    "VmHWM": 2105400,
    "VmRSS": 1974988,
    "RssAnon": 1956388,
    "RssFile": 18600,
    "RssShmem": 0,
    "rchar": 293658867,
    "wchar": 288,
    "read_bytes": 0,
    "write_bytes": 0,
    "Pss": 1974375,
    "Pss_Anon": 1956388,
    "Pss_File": 17987,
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

<details><summary>scalar-1704-1000000/seed.json</summary>

```json
{
  "binary": "large-owner-c1704",
  "mode": "seed",
  "n": 1000000,
  "utc": "2026-12-03T19:02:13.050899+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 2142600,
  "rss_accounting": "native_wait4",
  "cpu_user": 66.38739,
  "cpu_sys": 7.268752,
  "wall_s": 101.39702074800061,
  "events": [
    [
      0.011131750999993528,
      "begin",
      "create"
    ],
    [
      0.02253376400039997,
      "end",
      "create"
    ],
    [
      0.0225374900001043,
      "begin",
      "seed"
    ],
    [
      97.95771132500067,
      "end",
      "seed"
    ],
    [
      97.95771622200027,
      "begin",
      "steady"
    ],
    [
      98.06970681199982,
      "end",
      "steady"
    ],
    [
      98.06971092799995,
      "begin",
      "verify"
    ],
    [
      98.81990064000001,
      "end",
      "verify"
    ],
    [
      98.81990469599987,
      "begin",
      "close"
    ],
    [
      101.32053173800068,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "create": 0.011402013000406441,
    "seed": 97.93517383500057,
    "steady": 0.11199058999955014,
    "verify": 0.7501897120000649,
    "close": 2.500627042000815
  },
  "phase_max": {
    "startup": {
      "VmHWM": 232,
      "VmRSS": 232,
      "RssAnon": 112,
      "RssFile": 120,
      "RssShmem": 0,
      "rchar": 0,
      "wchar": 0,
      "read_bytes": 16384,
      "write_bytes": 0
    },
    "create": {
      "VmHWM": 13060,
      "VmRSS": 13060,
      "RssAnon": 460,
      "RssFile": 12600,
      "RssShmem": 0,
      "rchar": 10591,
      "wchar": 24595,
      "read_bytes": 7516160,
      "write_bytes": 24576
    },
    "seed": {
      "VmHWM": 2010264,
      "VmRSS": 2010264,
      "RssAnon": 1991184,
      "RssFile": 19080,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 293658227,
      "read_bytes": 7516160,
      "write_bytes": 357646336,
      "Pss": 2009165,
      "Pss_Anon": 1990708,
      "Pss_File": 18466,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 2010328,
      "VmRSS": 2010328,
      "RssAnon": 1991184,
      "RssFile": 19144,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 293658349,
      "read_bytes": 7516160,
      "write_bytes": 357646336,
      "Pss": 2009765,
      "Pss_Anon": 1991244,
      "Pss_File": 18521,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 2142660,
      "VmRSS": 2142660,
      "RssAnon": 2123452,
      "RssFile": 19208,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 293658459,
      "read_bytes": 7516160,
      "write_bytes": 357646336,
      "Pss": 2142037,
      "Pss_Anon": 2123452,
      "Pss_File": 18585,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 2142600,
      "VmRSS": 2119220,
      "RssAnon": 2100012,
      "RssFile": 19208,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 293658508,
      "read_bytes": 7516160,
      "write_bytes": 357646336,
      "Pss": 2118598,
      "Pss_Anon": 2100012,
      "Pss_File": 18586,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {
      "VmHWM": 13060,
      "VmRSS": 13060,
      "RssAnon": 460,
      "RssFile": 12600,
      "RssShmem": 0,
      "rchar": 10591,
      "wchar": 24595,
      "read_bytes": 7516160,
      "write_bytes": 24576
    },
    "seed": {
      "VmHWM": 2010264,
      "VmRSS": 2010264,
      "RssAnon": 1991184,
      "RssFile": 19080,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 293658227,
      "read_bytes": 7516160,
      "write_bytes": 357646336
    },
    "steady": {
      "VmHWM": 2010328,
      "VmRSS": 2010328,
      "RssAnon": 1991184,
      "RssFile": 19144,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 293658349,
      "read_bytes": 7516160,
      "write_bytes": 357646336,
      "Pss": 2009765,
      "Pss_Anon": 1991244,
      "Pss_File": 18521,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 2142660,
      "VmRSS": 2142660,
      "RssAnon": 2123452,
      "RssFile": 19208,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 293658459,
      "read_bytes": 7516160,
      "write_bytes": 357646336,
      "Pss": 2142037,
      "Pss_Anon": 2123452,
      "Pss_File": 18585,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 2142600,
      "VmRSS": 2119220,
      "RssAnon": 2100012,
      "RssFile": 19208,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 293658508,
      "read_bytes": 7516160,
      "write_bytes": 357646336
    }
  },
  "final_sample": {
    "VmHWM": 2142600,
    "VmRSS": 2119220,
    "RssAnon": 2100012,
    "RssFile": 19208,
    "RssShmem": 0,
    "rchar": 10847,
    "wchar": 293658508,
    "read_bytes": 7516160,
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

<details><summary>scalar-1704-131072/reopen.json</summary>

```json
{
  "binary": "large-owner-c1704",
  "mode": "reopen",
  "n": 131072,
  "utc": "2026-12-03T18:58:39.366937+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 291688,
  "rss_accounting": "native_wait4",
  "cpu_user": 2.850576,
  "cpu_sys": 0.236487,
  "wall_s": 3.356329301000187,
  "events": [
    [
      0.0027441669999461737,
      "begin",
      "reopen"
    ],
    [
      2.8995465899997726,
      "end",
      "reopen"
    ],
    [
      2.8995515269998577,
      "begin",
      "steady"
    ],
    [
      3.000040074000026,
      "end",
      "steady"
    ],
    [
      3.0000443700000687,
      "begin",
      "verify"
    ],
    [
      3.083378561000245,
      "end",
      "verify"
    ],
    [
      3.083382898000309,
      "begin",
      "close"
    ],
    [
      3.3394809640003587,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "reopen": 2.8968024229998264,
    "steady": 0.10048854700016818,
    "verify": 0.08333419100017636,
    "close": 0.2560980660000496
  },
  "phase_max": {
    "startup": {
      "VmHWM": 148,
      "VmRSS": 148,
      "RssAnon": 100,
      "RssFile": 48,
      "RssShmem": 0,
      "rchar": 0,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "reopen": {
      "VmHWM": 273352,
      "VmRSS": 273352,
      "RssAnon": 255948,
      "RssFile": 17404,
      "RssShmem": 0,
      "rchar": 38512414,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 272274,
      "Pss_Anon": 255472,
      "Pss_File": 16802,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 274292,
      "VmRSS": 274292,
      "RssAnon": 255948,
      "RssFile": 18344,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 124,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 273686,
      "Pss_Anon": 255948,
      "Pss_File": 17738,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 291708,
      "VmRSS": 291708,
      "RssAnon": 272788,
      "RssFile": 18920,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 229,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 286482,
      "Pss_Anon": 268168,
      "Pss_File": 18314,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 291688,
      "VmRSS": 288736,
      "RssAnon": 269752,
      "RssFile": 19112,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 277,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 274522,
      "Pss_Anon": 256016,
      "Pss_File": 18506,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 273352,
      "VmRSS": 273352,
      "RssAnon": 255948,
      "RssFile": 17404,
      "RssShmem": 0,
      "rchar": 38512414,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 274292,
      "VmRSS": 274292,
      "RssAnon": 255948,
      "RssFile": 18344,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 124,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 273686,
      "Pss_Anon": 255948,
      "Pss_File": 17738,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 291708,
      "VmRSS": 291708,
      "RssAnon": 272788,
      "RssFile": 18920,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 229,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "close": {
      "VmHWM": 291688,
      "VmRSS": 275128,
      "RssAnon": 256016,
      "RssFile": 19112,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 277,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 274522,
      "Pss_Anon": 256016,
      "Pss_File": 18506,
      "Pss_Shmem": 0
    }
  },
  "final_sample": {
    "VmHWM": 291688,
    "VmRSS": 275128,
    "RssAnon": 256016,
    "RssFile": 19112,
    "RssShmem": 0,
    "rchar": 38512670,
    "wchar": 277,
    "read_bytes": 0,
    "write_bytes": 0,
    "Pss": 274522,
    "Pss_Anon": 256016,
    "Pss_File": 18506,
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

<details><summary>scalar-1704-131072/seed.json</summary>

```json
{
  "binary": "large-owner-c1704",
  "mode": "seed",
  "n": 131072,
  "utc": "2026-12-03T18:58:32.158530+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 296976,
  "rss_accounting": "native_wait4",
  "cpu_user": 4.643228,
  "cpu_sys": 0.83693,
  "wall_s": 7.2080285530000765,
  "events": [
    [
      0.002076742999634007,
      "begin",
      "create"
    ],
    [
      0.006282807999923534,
      "end",
      "create"
    ],
    [
      0.0062865639993106015,
      "begin",
      "seed"
    ],
    [
      6.706292399999256,
      "end",
      "seed"
    ],
    [
      6.706298458999299,
      "begin",
      "steady"
    ],
    [
      6.812688209999578,
      "end",
      "steady"
    ],
    [
      6.812691945999177,
      "begin",
      "verify"
    ],
    [
      6.901086488999681,
      "end",
      "verify"
    ],
    [
      6.901096293999217,
      "begin",
      "close"
    ],
    [
      7.193818712999928,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "create": 0.004206065000289527,
    "seed": 6.700005835999946,
    "steady": 0.10638975100027892,
    "verify": 0.0883945430005042,
    "close": 0.29272241900071094
  },
  "phase_max": {
    "startup": {
      "VmHWM": 92,
      "VmRSS": 92,
      "RssAnon": 36,
      "RssFile": 56,
      "RssShmem": 0,
      "rchar": 1524,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "seed": {
      "VmHWM": 280184,
      "VmRSS": 280184,
      "RssAnon": 261096,
      "RssFile": 19088,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511757,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 279314,
      "Pss_Anon": 260832,
      "Pss_File": 18482,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 280184,
      "VmRSS": 280184,
      "RssAnon": 261096,
      "RssFile": 19088,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511874,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 279578,
      "Pss_Anon": 261096,
      "Pss_File": 18482,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 297016,
      "VmRSS": 297016,
      "RssAnon": 277928,
      "RssFile": 19088,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511979,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 289798,
      "Pss_Anon": 271316,
      "Pss_File": 18482,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 296976,
      "VmRSS": 293940,
      "RssAnon": 274852,
      "RssFile": 19088,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38512027,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 293334,
      "Pss_Anon": 274852,
      "Pss_File": 18482,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 280184,
      "VmRSS": 280184,
      "RssAnon": 261096,
      "RssFile": 19088,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511757,
      "read_bytes": 0,
      "write_bytes": 46903296
    },
    "steady": {
      "VmHWM": 280184,
      "VmRSS": 280184,
      "RssAnon": 261096,
      "RssFile": 19088,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511874,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 279578,
      "Pss_Anon": 261096,
      "Pss_File": 18482,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 297016,
      "VmRSS": 297016,
      "RssAnon": 277928,
      "RssFile": 19088,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511979,
      "read_bytes": 0,
      "write_bytes": 46903296
    },
    "close": {
      "VmHWM": 296976,
      "VmRSS": 293940,
      "RssAnon": 274852,
      "RssFile": 19088,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38512027,
      "read_bytes": 0,
      "write_bytes": 46903296
    }
  },
  "final_sample": {
    "VmHWM": 296976,
    "VmRSS": 293940,
    "RssAnon": 274852,
    "RssFile": 19088,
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

<details><summary>scalar-1704-131072-repeat/reopen.json</summary>

```json
{
  "binary": "large-owner-c1704",
  "mode": "reopen",
  "n": 131072,
  "utc": "2026-12-03T18:59:14.590444+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 291308,
  "rss_accounting": "native_wait4",
  "cpu_user": 2.740169,
  "cpu_sys": 0.182051,
  "wall_s": 3.1322668200000408,
  "events": [
    [
      0.0023966750004547066,
      "begin",
      "reopen"
    ],
    [
      2.6715324940005303,
      "end",
      "reopen"
    ],
    [
      2.671536890000425,
      "begin",
      "steady"
    ],
    [
      2.7719796480005243,
      "end",
      "steady"
    ],
    [
      2.771984775000419,
      "begin",
      "verify"
    ],
    [
      2.844722386000285,
      "end",
      "verify"
    ],
    [
      2.8447273829997357,
      "begin",
      "close"
    ],
    [
      3.1084455979998893,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "reopen": 2.6691358190000756,
    "steady": 0.10044275800009927,
    "verify": 0.07273761099986586,
    "close": 0.2637182150001536
  },
  "phase_max": {
    "startup": {
      "VmHWM": 204,
      "VmRSS": 204,
      "RssAnon": 104,
      "RssFile": 100,
      "RssShmem": 0,
      "rchar": 0,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "reopen": {
      "VmHWM": 272608,
      "VmRSS": 272608,
      "RssAnon": 255592,
      "RssFile": 17016,
      "RssShmem": 0,
      "rchar": 38512414,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 270890,
      "Pss_Anon": 254476,
      "Pss_File": 16414,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 273916,
      "VmRSS": 273916,
      "RssAnon": 255952,
      "RssFile": 17964,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 124,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 273310,
      "Pss_Anon": 255952,
      "Pss_File": 17358,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 291304,
      "VmRSS": 291304,
      "RssAnon": 272828,
      "RssFile": 18476,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 229,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 285398,
      "Pss_Anon": 267528,
      "Pss_File": 17870,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 291308,
      "VmRSS": 288292,
      "RssAnon": 269752,
      "RssFile": 18668,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 277,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 274078,
      "Pss_Anon": 256016,
      "Pss_File": 18062,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 272608,
      "VmRSS": 272608,
      "RssAnon": 255592,
      "RssFile": 17016,
      "RssShmem": 0,
      "rchar": 38512414,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 273916,
      "VmRSS": 273916,
      "RssAnon": 255952,
      "RssFile": 17964,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 124,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 273310,
      "Pss_Anon": 255952,
      "Pss_File": 17358,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 291304,
      "VmRSS": 291304,
      "RssAnon": 272828,
      "RssFile": 18476,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 229,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "close": {
      "VmHWM": 291308,
      "VmRSS": 274684,
      "RssAnon": 256016,
      "RssFile": 18668,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 277,
      "read_bytes": 0,
      "write_bytes": 0
    }
  },
  "final_sample": {
    "VmHWM": 291308,
    "VmRSS": 274684,
    "RssAnon": 256016,
    "RssFile": 18668,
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

<details><summary>scalar-1704-131072-repeat/seed.json</summary>

```json
{
  "binary": "large-owner-c1704",
  "mode": "seed",
  "n": 131072,
  "utc": "2026-12-03T18:59:07.860045+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 297324,
  "rss_accounting": "native_wait4",
  "cpu_user": 4.752907,
  "cpu_sys": 0.574034,
  "wall_s": 6.730067036999571,
  "events": [
    [
      0.0025889979997373302,
      "begin",
      "create"
    ],
    [
      0.00834539199968276,
      "end",
      "create"
    ],
    [
      0.008348778000254242,
      "begin",
      "seed"
    ],
    [
      6.310214379999707,
      "end",
      "seed"
    ],
    [
      6.310222461999729,
      "begin",
      "steady"
    ],
    [
      6.412966410000081,
      "end",
      "steady"
    ],
    [
      6.412971337000272,
      "begin",
      "verify"
    ],
    [
      6.490997992999837,
      "end",
      "verify"
    ],
    [
      6.491002851000303,
      "begin",
      "close"
    ],
    [
      6.716838880999603,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "create": 0.0057563939999454306,
    "seed": 6.301865601999452,
    "steady": 0.10274394800035225,
    "verify": 0.07802665599956526,
    "close": 0.22583602999930008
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
      "VmHWM": 279928,
      "VmRSS": 279928,
      "RssAnon": 260620,
      "RssFile": 19308,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38436566,
      "read_bytes": 0,
      "write_bytes": 46809088,
      "Pss": 278058,
      "Pss_Anon": 259356,
      "Pss_File": 18702,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 280476,
      "VmRSS": 280476,
      "RssAnon": 261104,
      "RssFile": 19372,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511874,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 279870,
      "Pss_Anon": 261104,
      "Pss_File": 18766,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 297368,
      "VmRSS": 297368,
      "RssAnon": 277932,
      "RssFile": 19436,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511979,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 292558,
      "Pss_Anon": 273728,
      "Pss_File": 18830,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 297324,
      "VmRSS": 294292,
      "RssAnon": 274856,
      "RssFile": 19436,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38512027,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 293686,
      "Pss_Anon": 274856,
      "Pss_File": 18830,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 279928,
      "VmRSS": 279928,
      "RssAnon": 260620,
      "RssFile": 19308,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38436566,
      "read_bytes": 0,
      "write_bytes": 46809088
    },
    "steady": {
      "VmHWM": 280476,
      "VmRSS": 280476,
      "RssAnon": 261104,
      "RssFile": 19372,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511874,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 279870,
      "Pss_Anon": 261104,
      "Pss_File": 18766,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 297368,
      "VmRSS": 297368,
      "RssAnon": 277932,
      "RssFile": 19436,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511979,
      "read_bytes": 0,
      "write_bytes": 46903296
    },
    "close": {
      "VmHWM": 297324,
      "VmRSS": 294292,
      "RssAnon": 274856,
      "RssFile": 19436,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38512027,
      "read_bytes": 0,
      "write_bytes": 46903296
    }
  },
  "final_sample": {
    "VmHWM": 297324,
    "VmRSS": 294292,
    "RssAnon": 274856,
    "RssFile": 19436,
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

<details><summary>scalar-1704-32768/reopen.json</summary>

```json
{
  "binary": "large-owner-c1704",
  "mode": "reopen",
  "n": 32768,
  "utc": "2026-12-03T18:58:31.644123+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 87084,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.391856,
  "cpu_sys": 0.016077,
  "wall_s": 0.5127495799997632,
  "events": [
    [
      0.0028866109996670275,
      "begin",
      "reopen"
    ],
    [
      0.3583042109994494,
      "end",
      "reopen"
    ],
    [
      0.3583099500001481,
      "begin",
      "steady"
    ],
    [
      0.45861872299974493,
      "end",
      "steady"
    ],
    [
      0.45862290900004155,
      "begin",
      "verify"
    ],
    [
      0.46537167899987253,
      "end",
      "verify"
    ],
    [
      0.46537602599983074,
      "begin",
      "close"
    ],
    [
      0.5095341240003108,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "reopen": 0.3554175999997824,
    "steady": 0.10030877299959684,
    "verify": 0.006748769999830984,
    "close": 0.044158098000480095
  },
  "phase_max": {
    "startup": {
      "VmHWM": 196,
      "VmRSS": 196,
      "RssAnon": 100,
      "RssFile": 96,
      "RssShmem": 0,
      "rchar": 928,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "reopen": {
      "VmHWM": 80952,
      "VmRSS": 80952,
      "RssAnon": 63888,
      "RssFile": 17064,
      "RssShmem": 0,
      "rchar": 9647134,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 77618,
      "Pss_Anon": 61156,
      "Pss_File": 16462,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 82664,
      "VmRSS": 82664,
      "RssAnon": 64572,
      "RssFile": 18092,
      "RssShmem": 0,
      "rchar": 9647390,
      "wchar": 121,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 82058,
      "Pss_Anon": 64572,
      "Pss_File": 17486,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 87084,
      "VmRSS": 86492,
      "RssAnon": 67824,
      "RssFile": 18796,
      "RssShmem": 0,
      "rchar": 9647390,
      "wchar": 270,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 82830,
      "Pss_Anon": 64640,
      "Pss_File": 18190,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 80952,
      "VmRSS": 80952,
      "RssAnon": 63888,
      "RssFile": 17064,
      "RssShmem": 0,
      "rchar": 9647134,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 82664,
      "VmRSS": 82664,
      "RssAnon": 64572,
      "RssFile": 18092,
      "RssShmem": 0,
      "rchar": 9647390,
      "wchar": 121,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 82058,
      "Pss_Anon": 64572,
      "Pss_File": 17486,
      "Pss_Shmem": 0
    },
    "verify": {},
    "close": {
      "VmHWM": 87084,
      "VmRSS": 83436,
      "RssAnon": 64640,
      "RssFile": 18796,
      "RssShmem": 0,
      "rchar": 9647390,
      "wchar": 270,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 82830,
      "Pss_Anon": 64640,
      "Pss_File": 18190,
      "Pss_Shmem": 0
    }
  },
  "final_sample": {
    "VmHWM": 87084,
    "VmRSS": 83436,
    "RssAnon": 64640,
    "RssFile": 18796,
    "RssShmem": 0,
    "rchar": 9647390,
    "wchar": 270,
    "read_bytes": 0,
    "write_bytes": 0,
    "Pss": 82830,
    "Pss_Anon": 64640,
    "Pss_File": 18190,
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

<details><summary>scalar-1704-32768/seed.json</summary>

```json
{
  "binary": "large-owner-c1704",
  "mode": "seed",
  "n": 32768,
  "utc": "2026-12-03T18:58:30.155328+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 89196,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.902013,
  "cpu_sys": 0.124172,
  "wall_s": 1.4878645660000984,
  "events": [
    [
      0.0031423849995917408,
      "begin",
      "create"
    ],
    [
      0.01107341299939435,
      "end",
      "create"
    ],
    [
      0.011076828000113892,
      "begin",
      "seed"
    ],
    [
      1.332486214999335,
      "end",
      "seed"
    ],
    [
      1.332491361999928,
      "begin",
      "steady"
    ],
    [
      1.4328991940001288,
      "end",
      "steady"
    ],
    [
      1.4329033909998543,
      "begin",
      "verify"
    ],
    [
      1.4428780319994985,
      "end",
      "verify"
    ],
    [
      1.4428826989997106,
      "begin",
      "close"
    ],
    [
      1.4857026149993544,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "create": 0.007931027999802609,
    "seed": 1.3214093869992212,
    "steady": 0.10040783200020087,
    "verify": 0.00997464099964418,
    "close": 0.042819915999643854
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
      "VmHWM": 85272,
      "VmRSS": 85272,
      "RssAnon": 65964,
      "RssFile": 19308,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 9646344,
      "read_bytes": 0,
      "write_bytes": 11743232,
      "Pss": 84190,
      "Pss_Anon": 65488,
      "Pss_File": 18702,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 85440,
      "VmRSS": 85440,
      "RssAnon": 66068,
      "RssFile": 19372,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 9646550,
      "read_bytes": 0,
      "write_bytes": 11747328,
      "Pss": 84834,
      "Pss_Anon": 66068,
      "Pss_File": 18766,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 89196,
      "VmRSS": 88472,
      "RssAnon": 69036,
      "RssFile": 19436,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 9646699,
      "read_bytes": 0,
      "write_bytes": 11747328,
      "Pss": 87866,
      "Pss_Anon": 69036,
      "Pss_File": 18830,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 85272,
      "VmRSS": 85272,
      "RssAnon": 65964,
      "RssFile": 19308,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 9646344,
      "read_bytes": 0,
      "write_bytes": 11743232
    },
    "steady": {
      "VmHWM": 85440,
      "VmRSS": 85440,
      "RssAnon": 66068,
      "RssFile": 19372,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 9646550,
      "read_bytes": 0,
      "write_bytes": 11747328,
      "Pss": 84834,
      "Pss_Anon": 66068,
      "Pss_File": 18766,
      "Pss_Shmem": 0
    },
    "verify": {},
    "close": {
      "VmHWM": 89196,
      "VmRSS": 88472,
      "RssAnon": 69036,
      "RssFile": 19436,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 9646699,
      "read_bytes": 0,
      "write_bytes": 11747328,
      "Pss": 87866,
      "Pss_Anon": 69036,
      "Pss_File": 18830,
      "Pss_Shmem": 0
    }
  },
  "final_sample": {
    "VmHWM": 89196,
    "VmRSS": 88472,
    "RssAnon": 69036,
    "RssFile": 19436,
    "RssShmem": 0,
    "rchar": 10847,
    "wchar": 9646699,
    "read_bytes": 0,
    "write_bytes": 11747328,
    "Pss": 87866,
    "Pss_Anon": 69036,
    "Pss_File": 18830,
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

<details><summary>scalar-1704-4096/reopen.json</summary>

```json
{
  "binary": "large-owner-c1704",
  "mode": "reopen",
  "n": 4096,
  "utc": "2026-12-03T18:58:26.558307+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 27624,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.029918,
  "cpu_sys": 0.007901,
  "wall_s": 0.13979639599983784,
  "events": [
    [
      0.0025081499998123036,
      "begin",
      "reopen"
    ],
    [
      0.03447999899981369,
      "end",
      "reopen"
    ],
    [
      0.03448390500034293,
      "begin",
      "steady"
    ],
    [
      0.13485583799956657,
      "end",
      "steady"
    ],
    [
      0.13486973799990665,
      "begin",
      "verify"
    ],
    [
      0.13604407399998308,
      "end",
      "verify"
    ],
    [
      0.13604635800038523,
      "begin",
      "close"
    ],
    [
      0.13870367300023645,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "reopen": 0.031971849000001384,
    "steady": 0.10037193299922365,
    "verify": 0.001174336000076437,
    "close": 0.0026573149998512235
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
      "VmHWM": 24628,
      "VmRSS": 24628,
      "RssAnon": 7588,
      "RssFile": 17040,
      "RssShmem": 0,
      "rchar": 1228094,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 26828,
      "VmRSS": 26828,
      "RssAnon": 8804,
      "RssFile": 18024,
      "RssShmem": 0,
      "rchar": 1228350,
      "wchar": 118,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 26222,
      "Pss_Anon": 8804,
      "Pss_File": 17418,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 24628,
      "VmRSS": 24628,
      "RssAnon": 7588,
      "RssFile": 17040,
      "RssShmem": 0,
      "rchar": 1228094,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 26828,
      "VmRSS": 26828,
      "RssAnon": 8804,
      "RssFile": 18024,
      "RssShmem": 0,
      "rchar": 1228350,
      "wchar": 118,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 26222,
      "Pss_Anon": 8804,
      "Pss_File": 17418,
      "Pss_Shmem": 0
    },
    "verify": {},
    "close": {}
  },
  "final_sample": {
    "VmHWM": 26828,
    "VmRSS": 26828,
    "RssAnon": 8804,
    "RssFile": 18024,
    "RssShmem": 0,
    "rchar": 1228350,
    "wchar": 118,
    "read_bytes": 0,
    "write_bytes": 0,
    "Pss": 26222,
    "Pss_Anon": 8804,
    "Pss_File": 17418,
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

<details><summary>scalar-1704-4096/seed.json</summary>

```json
{
  "binary": "large-owner-c1704",
  "mode": "seed",
  "n": 4096,
  "utc": "2026-12-03T18:58:26.333256+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 28548,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.075039,
  "cpu_sys": 0.008655,
  "wall_s": 0.22457864100033476,
  "events": [
    [
      0.0032099860000016633,
      "begin",
      "create"
    ],
    [
      0.006247393000194279,
      "end",
      "create"
    ],
    [
      0.0062673729999005445,
      "begin",
      "seed"
    ],
    [
      0.11739556700013054,
      "end",
      "seed"
    ],
    [
      0.1174024769998141,
      "begin",
      "steady"
    ],
    [
      0.2235471800004234,
      "end",
      "steady"
    ],
    [
      0.22355277899987414,
      "begin",
      "verify"
    ],
    [
      0.22356054000010772,
      "end",
      "verify"
    ],
    [
      0.22356226299962145,
      "begin",
      "close"
    ],
    [
      0.22356335499989655,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "create": 0.0030374070001926157,
    "seed": 0.11112819400023,
    "steady": 0.1061447030006093,
    "verify": 7.761000233585946e-06,
    "close": 1.0920002750935964e-06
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
    "seed": {
      "VmHWM": 27988,
      "VmRSS": 27988,
      "RssAnon": 8784,
      "RssFile": 19204,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 1152227,
      "read_bytes": 0,
      "write_bytes": 1400832,
      "Pss": 27382,
      "Pss_Anon": 8784,
      "Pss_File": 18598,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 28508,
      "VmRSS": 28508,
      "RssAnon": 9304,
      "RssFile": 19204,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 1227506,
      "read_bytes": 0,
      "write_bytes": 1490944,
      "Pss": 27902,
      "Pss_Anon": 9304,
      "Pss_File": 18598,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 27988,
      "VmRSS": 27988,
      "RssAnon": 8784,
      "RssFile": 19204,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 1152227,
      "read_bytes": 0,
      "write_bytes": 1400832,
      "Pss": 27382,
      "Pss_Anon": 8784,
      "Pss_File": 18598,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 28508,
      "VmRSS": 28508,
      "RssAnon": 9304,
      "RssFile": 19204,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 1227506,
      "read_bytes": 0,
      "write_bytes": 1490944,
      "Pss": 27902,
      "Pss_Anon": 9304,
      "Pss_File": 18598,
      "Pss_Shmem": 0
    },
    "verify": {},
    "close": {}
  },
  "final_sample": {
    "VmHWM": 28508,
    "VmRSS": 28508,
    "RssAnon": 9304,
    "RssFile": 19204,
    "RssShmem": 0,
    "rchar": 10847,
    "wchar": 1227506,
    "read_bytes": 0,
    "write_bytes": 1490944,
    "Pss": 27902,
    "Pss_Anon": 9304,
    "Pss_File": 18598,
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

<details><summary>scalar-1705-1000000/reopen.json</summary>

```json
{
  "binary": "large-owner-c1705",
  "mode": "reopen",
  "n": 1000000,
  "utc": "2026-12-03T19:01:15.913052+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 1959588,
  "rss_accounting": "native_wait4",
  "cpu_user": 41.532338,
  "cpu_sys": 2.688718,
  "wall_s": 57.10799990800024,
  "events": [
    [
      0.00292591099969286,
      "begin",
      "reopen"
    ],
    [
      52.5464432889994,
      "end",
      "reopen"
    ],
    [
      52.546448266999505,
      "begin",
      "steady"
    ],
    [
      52.68792275399937,
      "end",
      "steady"
    ],
    [
      52.6879290629995,
      "begin",
      "verify"
    ],
    [
      53.69589899699986,
      "end",
      "verify"
    ],
    [
      53.69590717899973,
      "begin",
      "close"
    ],
    [
      57.006980350999584,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "reopen": 52.543517377999706,
    "steady": 0.14147448699986853,
    "verify": 1.0079699340003572,
    "close": 3.311073171999851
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
      "VmHWM": 1827640,
      "VmRSS": 1827640,
      "RssAnon": 1810404,
      "RssFile": 17236,
      "RssShmem": 0,
      "rchar": 293658867,
      "wchar": 19,
      "read_bytes": 122880,
      "write_bytes": 0,
      "Pss": 1826821,
      "Pss_Anon": 1810196,
      "Pss_File": 16628,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 1828592,
      "VmRSS": 1828592,
      "RssAnon": 1810404,
      "RssFile": 18188,
      "RssShmem": 0,
      "rchar": 293658867,
      "wchar": 165,
      "read_bytes": 675840,
      "write_bytes": 0,
      "Pss": 1827978,
      "Pss_Anon": 1810404,
      "Pss_File": 17574,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 1959624,
      "VmRSS": 1959624,
      "RssAnon": 1940948,
      "RssFile": 18676,
      "RssShmem": 0,
      "rchar": 293658867,
      "wchar": 239,
      "read_bytes": 675840,
      "write_bytes": 0,
      "Pss": 1959010,
      "Pss_Anon": 1940948,
      "Pss_File": 18062,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 1959588,
      "VmRSS": 1936184,
      "RssAnon": 1917508,
      "RssFile": 18740,
      "RssShmem": 0,
      "rchar": 293658867,
      "wchar": 288,
      "read_bytes": 675840,
      "write_bytes": 0,
      "Pss": 1935570,
      "Pss_Anon": 1917508,
      "Pss_File": 18126,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 1827640,
      "VmRSS": 1827640,
      "RssAnon": 1810404,
      "RssFile": 17236,
      "RssShmem": 0,
      "rchar": 293658867,
      "wchar": 19,
      "read_bytes": 122880,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 1828592,
      "VmRSS": 1828592,
      "RssAnon": 1810404,
      "RssFile": 18188,
      "RssShmem": 0,
      "rchar": 293658867,
      "wchar": 165,
      "read_bytes": 675840,
      "write_bytes": 0,
      "Pss": 1827978,
      "Pss_Anon": 1810404,
      "Pss_File": 17574,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 1959624,
      "VmRSS": 1959624,
      "RssAnon": 1940948,
      "RssFile": 18676,
      "RssShmem": 0,
      "rchar": 293658867,
      "wchar": 239,
      "read_bytes": 675840,
      "write_bytes": 0,
      "Pss": 1959010,
      "Pss_Anon": 1940948,
      "Pss_File": 18062,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 1959588,
      "VmRSS": 1829228,
      "RssAnon": 1810488,
      "RssFile": 18740,
      "RssShmem": 0,
      "rchar": 293658867,
      "wchar": 288,
      "read_bytes": 675840,
      "write_bytes": 0
    }
  },
  "final_sample": {
    "VmHWM": 1959588,
    "VmRSS": 1829228,
    "RssAnon": 1810488,
    "RssFile": 18740,
    "RssShmem": 0,
    "rchar": 293658867,
    "wchar": 288,
    "read_bytes": 675840,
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

<details><summary>scalar-1705-1000000/seed.json</summary>

```json
{
  "binary": "large-owner-c1705",
  "mode": "seed",
  "n": 1000000,
  "utc": "2026-12-03T18:59:47.763368+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 1945832,
  "rss_accounting": "native_wait4",
  "cpu_user": 58.110103,
  "cpu_sys": 6.84839,
  "wall_s": 88.14913584899932,
  "events": [
    [
      0.0022651859999314183,
      "begin",
      "create"
    ],
    [
      0.00676577299964265,
      "end",
      "create"
    ],
    [
      0.00676991000000271,
      "begin",
      "seed"
    ],
    [
      84.86868818199946,
      "end",
      "seed"
    ],
    [
      84.86869311899954,
      "begin",
      "steady"
    ],
    [
      84.98419551400002,
      "end",
      "steady"
    ],
    [
      84.98420025199994,
      "begin",
      "verify"
    ],
    [
      85.75113394499931,
      "end",
      "verify"
    ],
    [
      85.75113879299988,
      "begin",
      "close"
    ]
  ],
  "phase_s": {
    "create": 0.004500586999711231,
    "seed": 84.86191827199946,
    "steady": 0.1155023950004761,
    "verify": 0.7669336929993733
  },
  "phase_max": {
    "startup": {
      "VmHWM": 72,
      "VmRSS": 72,
      "RssAnon": 36,
      "RssFile": 36,
      "RssShmem": 0,
      "rchar": 1524,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "seed": {
      "VmHWM": 1813588,
      "VmRSS": 1813588,
      "RssAnon": 1794540,
      "RssFile": 19048,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 293658134,
      "read_bytes": 0,
      "write_bytes": 357642240,
      "Pss": 1812570,
      "Pss_Anon": 1794136,
      "Pss_File": 18442,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 1813600,
      "VmRSS": 1813600,
      "RssAnon": 1794552,
      "RssFile": 19048,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 293658349,
      "read_bytes": 0,
      "write_bytes": 357646336,
      "Pss": 1812998,
      "Pss_Anon": 1794564,
      "Pss_File": 18434,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 1945888,
      "VmRSS": 1945888,
      "RssAnon": 1926840,
      "RssFile": 19048,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 293658459,
      "read_bytes": 0,
      "write_bytes": 357646336,
      "Pss": 1945274,
      "Pss_Anon": 1926840,
      "Pss_File": 18434,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 1945832,
      "VmRSS": 1922512,
      "RssAnon": 1903400,
      "RssFile": 19112,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 293658508,
      "read_bytes": 0,
      "write_bytes": 357646336,
      "Pss": 1921909,
      "Pss_Anon": 1903400,
      "Pss_File": 18509,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 1813588,
      "VmRSS": 1813588,
      "RssAnon": 1794540,
      "RssFile": 19048,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 293658134,
      "read_bytes": 0,
      "write_bytes": 357642240
    },
    "steady": {
      "VmHWM": 1813600,
      "VmRSS": 1813600,
      "RssAnon": 1794552,
      "RssFile": 19048,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 293658349,
      "read_bytes": 0,
      "write_bytes": 357646336,
      "Pss": 1812998,
      "Pss_Anon": 1794564,
      "Pss_File": 18434,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 1945888,
      "VmRSS": 1945888,
      "RssAnon": 1926840,
      "RssFile": 19048,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 293658459,
      "read_bytes": 0,
      "write_bytes": 357646336
    }
  },
  "final_sample": {
    "VmHWM": 1945832,
    "VmRSS": 1922512,
    "RssAnon": 1903400,
    "RssFile": 19112,
    "RssShmem": 0,
    "rchar": 10847,
    "wchar": 293658508,
    "read_bytes": 0,
    "write_bytes": 357646336,
    "Pss": 1921909,
    "Pss_Anon": 1903400,
    "Pss_File": 18509,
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
  "utc": "2026-12-03T18:58:50.086863+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 272072,
  "rss_accounting": "native_wait4",
  "cpu_user": 2.649451,
  "cpu_sys": 0.205066,
  "wall_s": 3.063596547999623,
  "events": [
    [
      0.0031562229996779934,
      "begin",
      "reopen"
    ],
    [
      2.6332675720004772,
      "end",
      "reopen"
    ],
    [
      2.6332754029999705,
      "begin",
      "steady"
    ],
    [
      2.7336789379996844,
      "end",
      "steady"
    ],
    [
      2.7336837459997696,
      "begin",
      "verify"
    ],
    [
      2.8024301570003445,
      "end",
      "verify"
    ],
    [
      2.8024360959998376,
      "begin",
      "close"
    ],
    [
      3.0510333649999666,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "reopen": 2.6301113490007992,
    "steady": 0.10040353499971388,
    "verify": 0.06874641100057488,
    "close": 0.24859726900012902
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
      "VmHWM": 253064,
      "VmRSS": 253064,
      "RssAnon": 236404,
      "RssFile": 16660,
      "RssShmem": 0,
      "rchar": 38512414,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 251966,
      "Pss_Anon": 235908,
      "Pss_File": 16058,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 254584,
      "VmRSS": 254584,
      "RssAnon": 236836,
      "RssFile": 17748,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 124,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 253978,
      "Pss_Anon": 236836,
      "Pss_File": 17142,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 272028,
      "VmRSS": 272028,
      "RssAnon": 253704,
      "RssFile": 18324,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 229,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 266858,
      "Pss_Anon": 249204,
      "Pss_File": 17654,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 272072,
      "VmRSS": 269016,
      "RssAnon": 250628,
      "RssFile": 18388,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 277,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 254686,
      "Pss_Anon": 236904,
      "Pss_File": 17782,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 253064,
      "VmRSS": 253064,
      "RssAnon": 236404,
      "RssFile": 16660,
      "RssShmem": 0,
      "rchar": 38512414,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 254584,
      "VmRSS": 254584,
      "RssAnon": 236836,
      "RssFile": 17748,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 124,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 253978,
      "Pss_Anon": 236836,
      "Pss_File": 17142,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 272028,
      "VmRSS": 272028,
      "RssAnon": 253704,
      "RssFile": 18324,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 229,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "close": {
      "VmHWM": 272072,
      "VmRSS": 255292,
      "RssAnon": 236904,
      "RssFile": 18388,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 277,
      "read_bytes": 0,
      "write_bytes": 0
    }
  },
  "final_sample": {
    "VmHWM": 272072,
    "VmRSS": 255292,
    "RssAnon": 236904,
    "RssFile": 18388,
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
  "utc": "2026-12-03T18:58:42.734201+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 270664,
  "rss_accounting": "native_wait4",
  "cpu_user": 5.148242,
  "cpu_sys": 0.58807,
  "wall_s": 7.351859118999528,
  "events": [
    [
      0.0029381689992078464,
      "begin",
      "create"
    ],
    [
      0.009645024999372254,
      "end",
      "create"
    ],
    [
      0.009650041999520909,
      "begin",
      "seed"
    ],
    [
      6.888813690999996,
      "end",
      "seed"
    ],
    [
      6.888820010000018,
      "begin",
      "steady"
    ],
    [
      6.989354286999514,
      "end",
      "steady"
    ],
    [
      6.989358572999663,
      "begin",
      "verify"
    ],
    [
      7.077710711999316,
      "end",
      "verify"
    ],
    [
      7.077717321999444,
      "begin",
      "close"
    ],
    [
      7.338099804999729,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "create": 0.006706856000164407,
    "seed": 6.879163649000475,
    "steady": 0.1005342769994968,
    "verify": 0.08835213899965311,
    "close": 0.260382483000285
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
      "VmHWM": 253812,
      "VmRSS": 253812,
      "RssAnon": 235372,
      "RssFile": 18440,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511757,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 252910,
      "Pss_Anon": 235076,
      "Pss_File": 17834,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 253876,
      "VmRSS": 253876,
      "RssAnon": 235372,
      "RssFile": 18504,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511874,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 253270,
      "Pss_Anon": 235372,
      "Pss_File": 17898,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 270244,
      "VmRSS": 270244,
      "RssAnon": 251740,
      "RssFile": 18504,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511979,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 268590,
      "Pss_Anon": 250692,
      "Pss_File": 17898,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 270664,
      "VmRSS": 267724,
      "RssAnon": 249156,
      "RssFile": 18568,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38512027,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 267118,
      "Pss_Anon": 249156,
      "Pss_File": 17962,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 253812,
      "VmRSS": 253812,
      "RssAnon": 235372,
      "RssFile": 18440,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511757,
      "read_bytes": 0,
      "write_bytes": 46903296
    },
    "steady": {
      "VmHWM": 253876,
      "VmRSS": 253876,
      "RssAnon": 235372,
      "RssFile": 18504,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511874,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 253270,
      "Pss_Anon": 235372,
      "Pss_File": 17898,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 270244,
      "VmRSS": 270244,
      "RssAnon": 251740,
      "RssFile": 18504,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511979,
      "read_bytes": 0,
      "write_bytes": 46903296
    },
    "close": {
      "VmHWM": 270664,
      "VmRSS": 267724,
      "RssAnon": 249156,
      "RssFile": 18568,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38512027,
      "read_bytes": 0,
      "write_bytes": 46903296
    }
  },
  "final_sample": {
    "VmHWM": 270664,
    "VmRSS": 267724,
    "RssAnon": 249156,
    "RssFile": 18568,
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
  "utc": "2026-12-03T18:59:04.742235+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 271808,
  "rss_accounting": "native_wait4",
  "cpu_user": 2.683406,
  "cpu_sys": 0.216793,
  "wall_s": 3.113604271999975,
  "events": [
    [
      0.00297787999988941,
      "begin",
      "reopen"
    ],
    [
      2.66542970699993,
      "end",
      "reopen"
    ],
    [
      2.6654354660004174,
      "begin",
      "steady"
    ],
    [
      2.765824639999664,
      "end",
      "steady"
    ],
    [
      2.7658290859999397,
      "begin",
      "verify"
    ],
    [
      2.8446122000004834,
      "end",
      "verify"
    ],
    [
      2.84461626600023,
      "begin",
      "close"
    ]
  ],
  "phase_s": {
    "reopen": 2.662451827000041,
    "steady": 0.10038917399924685,
    "verify": 0.07878311400054372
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
      "VmHWM": 253216,
      "VmRSS": 253216,
      "RssAnon": 236684,
      "RssFile": 16532,
      "RssShmem": 0,
      "rchar": 38512414,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 250994,
      "Pss_Anon": 235064,
      "Pss_File": 15930,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 254384,
      "VmRSS": 254384,
      "RssAnon": 236836,
      "RssFile": 17548,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 124,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 253778,
      "Pss_Anon": 236836,
      "Pss_File": 16942,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 271832,
      "VmRSS": 271832,
      "RssAnon": 253708,
      "RssFile": 18124,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 229,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 267078,
      "Pss_Anon": 249688,
      "Pss_File": 17390,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 271808,
      "VmRSS": 268756,
      "RssAnon": 250632,
      "RssFile": 18252,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 277,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 254555,
      "Pss_Anon": 236896,
      "Pss_File": 17659,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 253216,
      "VmRSS": 253216,
      "RssAnon": 236684,
      "RssFile": 16532,
      "RssShmem": 0,
      "rchar": 38512414,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 254384,
      "VmRSS": 254384,
      "RssAnon": 236836,
      "RssFile": 17548,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 124,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 253778,
      "Pss_Anon": 236836,
      "Pss_File": 16942,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 271832,
      "VmRSS": 271832,
      "RssAnon": 253708,
      "RssFile": 18124,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 229,
      "read_bytes": 0,
      "write_bytes": 0
    }
  },
  "final_sample": {
    "VmHWM": 271808,
    "VmRSS": 255148,
    "RssAnon": 236896,
    "RssFile": 18252,
    "RssShmem": 0,
    "rchar": 38512670,
    "wchar": 277,
    "read_bytes": 0,
    "write_bytes": 0,
    "Pss": 254555,
    "Pss_Anon": 236896,
    "Pss_File": 17659,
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
  "utc": "2026-12-03T18:58:57.090810+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 270796,
  "rss_accounting": "native_wait4",
  "cpu_user": 5.296929,
  "cpu_sys": 0.571119,
  "wall_s": 7.6508919059997424,
  "events": [
    [
      0.002786052000374184,
      "begin",
      "create"
    ],
    [
      0.008571806999498222,
      "end",
      "create"
    ],
    [
      0.008575122000365809,
      "begin",
      "seed"
    ],
    [
      7.186555938999845,
      "end",
      "seed"
    ],
    [
      7.1865628989999095,
      "begin",
      "steady"
    ],
    [
      7.2869024000001446,
      "end",
      "steady"
    ],
    [
      7.286906426999849,
      "begin",
      "verify"
    ],
    [
      7.360977960999662,
      "end",
      "verify"
    ],
    [
      7.360982709000382,
      "begin",
      "close"
    ],
    [
      7.635851733999516,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "create": 0.005785754999124038,
    "seed": 7.177980816999479,
    "steady": 0.10033950100023503,
    "verify": 0.07407153399981325,
    "close": 0.2748690249991341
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
      "VmHWM": 253420,
      "VmRSS": 253420,
      "RssAnon": 234848,
      "RssFile": 18572,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38436473,
      "read_bytes": 0,
      "write_bytes": 46804992,
      "Pss": 251626,
      "Pss_Anon": 233660,
      "Pss_File": 17966,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 254012,
      "VmRSS": 254012,
      "RssAnon": 235376,
      "RssFile": 18636,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511874,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 253406,
      "Pss_Anon": 235376,
      "Pss_File": 18030,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 270900,
      "VmRSS": 270900,
      "RssAnon": 252200,
      "RssFile": 18700,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511979,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 264646,
      "Pss_Anon": 246552,
      "Pss_File": 18094,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 270796,
      "VmRSS": 267924,
      "RssAnon": 249160,
      "RssFile": 18764,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38512027,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 267318,
      "Pss_Anon": 249160,
      "Pss_File": 18158,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 253420,
      "VmRSS": 253420,
      "RssAnon": 234848,
      "RssFile": 18572,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38436473,
      "read_bytes": 0,
      "write_bytes": 46804992
    },
    "steady": {
      "VmHWM": 254012,
      "VmRSS": 254012,
      "RssAnon": 235376,
      "RssFile": 18636,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511874,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 253406,
      "Pss_Anon": 235376,
      "Pss_File": 18030,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 270900,
      "VmRSS": 270900,
      "RssAnon": 252200,
      "RssFile": 18700,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511979,
      "read_bytes": 0,
      "write_bytes": 46903296
    },
    "close": {
      "VmHWM": 270796,
      "VmRSS": 267924,
      "RssAnon": 249160,
      "RssFile": 18764,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38512027,
      "read_bytes": 0,
      "write_bytes": 46903296
    }
  },
  "final_sample": {
    "VmHWM": 270796,
    "VmRSS": 267924,
    "RssAnon": 249160,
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

<details><summary>scalar-1705-32768/reopen.json</summary>

```json
{
  "binary": "large-owner-c1705",
  "mode": "reopen",
  "n": 32768,
  "utc": "2026-12-03T18:58:29.597185+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 82132,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.401473,
  "cpu_sys": 0.05024,
  "wall_s": 0.5563001199998325,
  "events": [
    [
      0.004930113999762398,
      "begin",
      "reopen"
    ],
    [
      0.38636325299921737,
      "end",
      "reopen"
    ],
    [
      0.38636758899974666,
      "begin",
      "steady"
    ],
    [
      0.48684463199970196,
      "end",
      "steady"
    ],
    [
      0.4868497799998295,
      "begin",
      "verify"
    ],
    [
      0.4957794179999837,
      "end",
      "verify"
    ],
    [
      0.49578601799930766,
      "begin",
      "close"
    ],
    [
      0.5528647729997829,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "reopen": 0.38143313899945497,
    "steady": 0.1004770429999553,
    "verify": 0.008929638000154227,
    "close": 0.05707875500047521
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
      "VmHWM": 76212,
      "VmRSS": 76212,
      "RssAnon": 59552,
      "RssFile": 16660,
      "RssShmem": 0,
      "rchar": 9647134,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 74690,
      "Pss_Anon": 58632,
      "Pss_File": 16058,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 77548,
      "VmRSS": 77548,
      "RssAnon": 59800,
      "RssFile": 17748,
      "RssShmem": 0,
      "rchar": 9647390,
      "wchar": 121,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 76942,
      "Pss_Anon": 59800,
      "Pss_File": 17142,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 82132,
      "VmRSS": 81440,
      "RssAnon": 63052,
      "RssFile": 18388,
      "RssShmem": 0,
      "rchar": 9647390,
      "wchar": 270,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 77650,
      "Pss_Anon": 59868,
      "Pss_File": 17782,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 76212,
      "VmRSS": 76212,
      "RssAnon": 59552,
      "RssFile": 16660,
      "RssShmem": 0,
      "rchar": 9647134,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 77548,
      "VmRSS": 77548,
      "RssAnon": 59800,
      "RssFile": 17748,
      "RssShmem": 0,
      "rchar": 9647390,
      "wchar": 121,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 76942,
      "Pss_Anon": 59800,
      "Pss_File": 17142,
      "Pss_Shmem": 0
    },
    "verify": {},
    "close": {
      "VmHWM": 82132,
      "VmRSS": 78256,
      "RssAnon": 59868,
      "RssFile": 18388,
      "RssShmem": 0,
      "rchar": 9647390,
      "wchar": 270,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 77650,
      "Pss_Anon": 59868,
      "Pss_File": 17782,
      "Pss_Shmem": 0
    }
  },
  "final_sample": {
    "VmHWM": 82132,
    "VmRSS": 78256,
    "RssAnon": 59868,
    "RssFile": 18388,
    "RssShmem": 0,
    "rchar": 9647390,
    "wchar": 270,
    "read_bytes": 0,
    "write_bytes": 0,
    "Pss": 77650,
    "Pss_Anon": 59868,
    "Pss_File": 17782,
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

<details><summary>scalar-1705-32768/seed.json</summary>

```json
{
  "binary": "large-owner-c1705",
  "mode": "seed",
  "n": 32768,
  "utc": "2026-12-03T18:58:27.898661+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 81976,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.932095,
  "cpu_sys": 0.275986,
  "wall_s": 1.697531691000222,
  "events": [
    [
      0.002273358999445918,
      "begin",
      "create"
    ],
    [
      0.006493033999504405,
      "end",
      "create"
    ],
    [
      0.006496709999737504,
      "begin",
      "seed"
    ],
    [
      1.5152585519999775,
      "end",
      "seed"
    ],
    [
      1.5152650519994495,
      "begin",
      "steady"
    ],
    [
      1.6159558800000013,
      "end",
      "steady"
    ],
    [
      1.6159600559994942,
      "begin",
      "verify"
    ],
    [
      1.6362309619998996,
      "end",
      "verify"
    ],
    [
      1.636235117999604,
      "begin",
      "close"
    ],
    [
      1.6820939150002232,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "create": 0.004219675000058487,
    "seed": 1.50876184200024,
    "steady": 0.10069082800055185,
    "verify": 0.020270906000405375,
    "close": 0.045858797000619234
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
      "VmHWM": 78212,
      "VmRSS": 78212,
      "RssAnon": 59532,
      "RssFile": 18680,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 9646344,
      "read_bytes": 0,
      "write_bytes": 11743232,
      "Pss": 77726,
      "Pss_Anon": 59652,
      "Pss_File": 18074,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 78332,
      "VmRSS": 78332,
      "RssAnon": 59652,
      "RssFile": 18680,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 9646550,
      "read_bytes": 0,
      "write_bytes": 11747328,
      "Pss": 77726,
      "Pss_Anon": 59652,
      "Pss_File": 18074,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 80408,
      "VmRSS": 80408,
      "RssAnon": 61728,
      "RssFile": 18680,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 9646652,
      "read_bytes": 0,
      "write_bytes": 11747328
    },
    "close": {
      "VmHWM": 81976,
      "VmRSS": 81404,
      "RssAnon": 62660,
      "RssFile": 18744,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 9646699,
      "read_bytes": 0,
      "write_bytes": 11747328,
      "Pss": 80798,
      "Pss_Anon": 62660,
      "Pss_File": 18138,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 78212,
      "VmRSS": 78212,
      "RssAnon": 59532,
      "RssFile": 18680,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 9646344,
      "read_bytes": 0,
      "write_bytes": 11743232,
      "Pss": 77726,
      "Pss_Anon": 59652,
      "Pss_File": 18074,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 78332,
      "VmRSS": 78332,
      "RssAnon": 59652,
      "RssFile": 18680,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 9646550,
      "read_bytes": 0,
      "write_bytes": 11747328,
      "Pss": 77726,
      "Pss_Anon": 59652,
      "Pss_File": 18074,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 80408,
      "VmRSS": 80408,
      "RssAnon": 61728,
      "RssFile": 18680,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 9646652,
      "read_bytes": 0,
      "write_bytes": 11747328
    },
    "close": {
      "VmHWM": 81976,
      "VmRSS": 81404,
      "RssAnon": 62660,
      "RssFile": 18744,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 9646699,
      "read_bytes": 0,
      "write_bytes": 11747328
    }
  },
  "final_sample": {
    "VmHWM": 81976,
    "VmRSS": 81404,
    "RssAnon": 62660,
    "RssFile": 18744,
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

<details><summary>scalar-1705-4096/reopen.json</summary>

```json
{
  "binary": "large-owner-c1705",
  "mode": "reopen",
  "n": 4096,
  "utc": "2026-12-03T18:58:26.919554+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 27160,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.035039,
  "cpu_sys": 0.004631,
  "wall_s": 0.14126154800032964,
  "events": [
    [
      0.0026171350000367966,
      "begin",
      "reopen"
    ],
    [
      0.03577837500051828,
      "end",
      "reopen"
    ],
    [
      0.035782902000391914,
      "begin",
      "steady"
    ],
    [
      0.136238427000535,
      "end",
      "steady"
    ],
    [
      0.13624238300053548,
      "begin",
      "verify"
    ],
    [
      0.1374851110003874,
      "end",
      "verify"
    ],
    [
      0.13748800499979552,
      "begin",
      "close"
    ],
    [
      0.14004764299988892,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "reopen": 0.033161240000481484,
    "steady": 0.1004555250001431,
    "verify": 0.0012427279998519225,
    "close": 0.0025596380000934005
  },
  "phase_max": {
    "startup": {
      "VmHWM": 92,
      "VmRSS": 92,
      "RssAnon": 36,
      "RssFile": 56,
      "RssShmem": 0,
      "rchar": 1524,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "reopen": {
      "VmHWM": 25156,
      "VmRSS": 25156,
      "RssAnon": 7920,
      "RssFile": 17236,
      "RssShmem": 0,
      "rchar": 1228094,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 26416,
      "VmRSS": 26416,
      "RssAnon": 8216,
      "RssFile": 18200,
      "RssShmem": 0,
      "rchar": 1228350,
      "wchar": 118,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 25810,
      "Pss_Anon": 8216,
      "Pss_File": 17594,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 25156,
      "VmRSS": 25156,
      "RssAnon": 7920,
      "RssFile": 17236,
      "RssShmem": 0,
      "rchar": 1228094,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 26416,
      "VmRSS": 26416,
      "RssAnon": 8216,
      "RssFile": 18200,
      "RssShmem": 0,
      "rchar": 1228350,
      "wchar": 118,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 25810,
      "Pss_Anon": 8216,
      "Pss_File": 17594,
      "Pss_Shmem": 0
    },
    "verify": {},
    "close": {}
  },
  "final_sample": {
    "VmHWM": 26416,
    "VmRSS": 26416,
    "RssAnon": 8216,
    "RssFile": 18200,
    "RssShmem": 0,
    "rchar": 1228350,
    "wchar": 118,
    "read_bytes": 0,
    "write_bytes": 0,
    "Pss": 25810,
    "Pss_Anon": 8216,
    "Pss_File": 17594,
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
  "utc": "2026-12-03T18:58:26.698825+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 27200,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.068246,
  "cpu_sys": 0.013882,
  "wall_s": 0.22044708000066748,
  "events": [
    [
      0.002851717000339704,
      "begin",
      "create"
    ],
    [
      0.006573923000360082,
      "end",
      "create"
    ],
    [
      0.0065771580002547125,
      "begin",
      "seed"
    ],
    [
      0.11457795600017562,
      "end",
      "seed"
    ],
    [
      0.11458316400057811,
      "begin",
      "steady"
    ],
    [
      0.21479918800014275,
      "end",
      "steady"
    ],
    [
      0.2148038750001433,
      "begin",
      "verify"
    ],
    [
      0.21623476600052527,
      "end",
      "verify"
    ],
    [
      0.21623685900067358,
      "begin",
      "close"
    ],
    [
      0.2188917110006514,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "create": 0.0037222060000203783,
    "seed": 0.1080007979999209,
    "steady": 0.10021602399956464,
    "verify": 0.001430891000381962,
    "close": 0.0026548519999778364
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
      "VmHWM": 26928,
      "VmRSS": 26928,
      "RssAnon": 8240,
      "RssFile": 18688,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 1189812,
      "read_bytes": 0,
      "write_bytes": 1445888,
      "Pss": 26322,
      "Pss_Anon": 8240,
      "Pss_File": 18082,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 27156,
      "VmRSS": 27156,
      "RssAnon": 8468,
      "RssFile": 18688,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 1227506,
      "read_bytes": 0,
      "write_bytes": 1490944,
      "Pss": 26550,
      "Pss_Anon": 8468,
      "Pss_File": 18082,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 26928,
      "VmRSS": 26928,
      "RssAnon": 8240,
      "RssFile": 18688,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 1189812,
      "read_bytes": 0,
      "write_bytes": 1445888,
      "Pss": 26322,
      "Pss_Anon": 8240,
      "Pss_File": 18082,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 27156,
      "VmRSS": 27156,
      "RssAnon": 8468,
      "RssFile": 18688,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 1227506,
      "read_bytes": 0,
      "write_bytes": 1490944,
      "Pss": 26550,
      "Pss_Anon": 8468,
      "Pss_File": 18082,
      "Pss_Shmem": 0
    },
    "verify": {},
    "close": {}
  },
  "final_sample": {
    "VmHWM": 27156,
    "VmRSS": 27156,
    "RssAnon": 8468,
    "RssFile": 18688,
    "RssShmem": 0,
    "rchar": 10847,
    "wchar": 1227506,
    "read_bytes": 0,
    "write_bytes": 1490944,
    "Pss": 26550,
    "Pss_Anon": 8468,
    "Pss_File": 18082,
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
  "utc": "2026-12-03T18:59:47.474349+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 4736,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.063347,
  "cpu_sys": 0.083293,
  "wall_s": 0.24883618500007287,
  "events": [
    [
      0.0028173259997856803,
      "begin",
      "reopen"
    ],
    [
      0.13877986299939948,
      "end",
      "reopen"
    ],
    [
      0.13878365900018252,
      "begin",
      "steady"
    ],
    [
      0.23899866200008546,
      "end",
      "steady"
    ],
    [
      0.23900313899957837,
      "begin",
      "verify"
    ],
    [
      0.24799058299959142,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "reopen": 0.1359625369996138,
    "steady": 0.10021500299990294,
    "verify": 0.008987444000013056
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
      "VmHWM": 2472,
      "VmRSS": 2472,
      "RssAnon": 268,
      "RssFile": 2204,
      "RssShmem": 0,
      "rchar": 473229144,
      "wchar": 251,
      "read_bytes": 0,
      "write_bytes": 946176,
      "Pss": 1563,
      "Pss_Anon": 268,
      "Pss_File": 1295,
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
      "Pss": 2211,
      "Pss_Anon": 356,
      "Pss_File": 1855,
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
      "VmHWM": 2472,
      "VmRSS": 2472,
      "RssAnon": 268,
      "RssFile": 2204,
      "RssShmem": 0,
      "rchar": 473229144,
      "wchar": 251,
      "read_bytes": 0,
      "write_bytes": 946176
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
      "Pss": 2211,
      "Pss_Anon": 356,
      "Pss_File": 1855,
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
  "utc": "2026-12-03T18:59:34.072453+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 5248,
  "rss_accounting": "native_wait4",
  "cpu_user": 6.201394,
  "cpu_sys": 1.283312,
  "wall_s": 13.40142362000006,
  "events": [
    [
      0.0031438670002899016,
      "begin",
      "create"
    ],
    [
      0.01067719999991823,
      "end",
      "create"
    ],
    [
      0.0107087380001758,
      "begin",
      "seed"
    ],
    [
      13.292143540000325,
      "end",
      "seed"
    ],
    [
      13.292147697000473,
      "begin",
      "steady"
    ],
    [
      13.39246792799986,
      "end",
      "steady"
    ],
    [
      13.392471864000072,
      "begin",
      "verify"
    ],
    [
      13.400542670000505,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "create": 0.007533332999628328,
    "seed": 13.281434802000149,
    "steady": 0.1003202309993867,
    "verify": 0.00807080600043264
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
    "seed": {
      "VmHWM": 5300,
      "VmRSS": 5300,
      "RssAnon": 2704,
      "RssFile": 2596,
      "RssShmem": 0,
      "rchar": 145136,
      "wchar": 644945037,
      "read_bytes": 0,
      "write_bytes": 509685760,
      "Pss": 4636,
      "Pss_Anon": 2704,
      "Pss_File": 1932,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 5300,
      "VmRSS": 5300,
      "RssAnon": 2704,
      "RssFile": 2596,
      "RssShmem": 0,
      "rchar": 165616,
      "wchar": 644986598,
      "read_bytes": 0,
      "write_bytes": 509730816,
      "Pss": 4636,
      "Pss_Anon": 2704,
      "Pss_File": 1932,
      "Pss_Shmem": 0
    },
    "between": {
      "VmHWM": 5248,
      "VmRSS": 4500,
      "RssAnon": 2704,
      "RssFile": 1796,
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
      "VmHWM": 5300,
      "VmRSS": 5300,
      "RssAnon": 2704,
      "RssFile": 2596,
      "RssShmem": 0,
      "rchar": 145136,
      "wchar": 644945037,
      "read_bytes": 0,
      "write_bytes": 509685760
    },
    "steady": {
      "VmHWM": 5300,
      "VmRSS": 5300,
      "RssAnon": 2704,
      "RssFile": 2596,
      "RssShmem": 0,
      "rchar": 165616,
      "wchar": 644986598,
      "read_bytes": 0,
      "write_bytes": 509730816,
      "Pss": 4636,
      "Pss_Anon": 2704,
      "Pss_File": 1932,
      "Pss_Shmem": 0
    },
    "verify": {}
  },
  "final_sample": {
    "VmHWM": 5248,
    "VmRSS": 4500,
    "RssAnon": 2704,
    "RssFile": 1796,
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
  "utc": "2026-12-03T18:58:55.061683+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 3200,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.011867,
  "cpu_sys": 0.027087,
  "wall_s": 0.14129501399929723,
  "events": [
    [
      0.003056058999391098,
      "begin",
      "reopen"
    ],
    [
      0.03898564099927171,
      "end",
      "reopen"
    ],
    [
      0.03899015699971642,
      "begin",
      "steady"
    ],
    [
      0.13921906999985367,
      "end",
      "steady"
    ],
    [
      0.1392247089997909,
      "begin",
      "verify"
    ],
    [
      0.14071633299954556,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "reopen": 0.03592958199988061,
    "steady": 0.10022891300013725,
    "verify": 0.0014916239997546654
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
      "VmHWM": 1640,
      "VmRSS": 1640,
      "RssAnon": 268,
      "RssFile": 1372,
      "RssShmem": 0,
      "rchar": 46487784,
      "wchar": 43,
      "read_bytes": 0,
      "write_bytes": 94208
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
      "Pss": 1375,
      "Pss_Anon": 320,
      "Pss_File": 1055,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 1640,
      "VmRSS": 1640,
      "RssAnon": 268,
      "RssFile": 1372,
      "RssShmem": 0,
      "rchar": 46487784,
      "wchar": 43,
      "read_bytes": 0,
      "write_bytes": 94208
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
      "Pss": 1375,
      "Pss_Anon": 320,
      "Pss_File": 1055,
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
    "Pss": 1375,
    "Pss_Anon": 320,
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
  "utc": "2026-12-03T18:58:53.156801+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 4480,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.856445,
  "cpu_sys": 0.144963,
  "wall_s": 1.9037444060004418,
  "events": [
    [
      0.002844540000296547,
      "begin",
      "create"
    ],
    [
      0.016606848000265018,
      "end",
      "create"
    ],
    [
      0.016609933000836463,
      "begin",
      "seed"
    ],
    [
      1.7971733060003316,
      "end",
      "seed"
    ],
    [
      1.797233387000233,
      "begin",
      "steady"
    ],
    [
      1.8973223830007555,
      "end",
      "steady"
    ],
    [
      1.8973260290003964,
      "begin",
      "verify"
    ],
    [
      1.901461792000191,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "create": 0.01376230799996847,
    "seed": 1.7805633729994952,
    "steady": 0.10008899600052246,
    "verify": 0.004135762999794679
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
    "create": {
      "VmHWM": 2004,
      "VmRSS": 2004,
      "RssAnon": 332,
      "RssFile": 1672,
      "RssShmem": 0,
      "rchar": 9968,
      "wchar": 41759,
      "read_bytes": 0,
      "write_bytes": 102400
    },
    "seed": {
      "VmHWM": 4484,
      "VmRSS": 4484,
      "RssAnon": 2688,
      "RssFile": 1796,
      "RssShmem": 0,
      "rchar": 9968,
      "wchar": 62113197,
      "read_bytes": 0,
      "write_bytes": 65499136,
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
    },
    "between": {
      "VmHWM": 4480,
      "VmRSS": 4356,
      "RssAnon": 2688,
      "RssFile": 1668,
      "RssShmem": 0,
      "rchar": 1189616,
      "wchar": 62294769,
      "read_bytes": 0,
      "write_bytes": 65695744
    }
  },
  "phase_end": {
    "create": {
      "VmHWM": 2004,
      "VmRSS": 2004,
      "RssAnon": 332,
      "RssFile": 1672,
      "RssShmem": 0,
      "rchar": 9968,
      "wchar": 41759,
      "read_bytes": 0,
      "write_bytes": 102400
    },
    "seed": {
      "VmHWM": 4484,
      "VmRSS": 4484,
      "RssAnon": 2688,
      "RssFile": 1796,
      "RssShmem": 0,
      "rchar": 9968,
      "wchar": 62113197,
      "read_bytes": 0,
      "write_bytes": 65499136,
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
    },
    "verify": {}
  },
  "final_sample": {
    "VmHWM": 4480,
    "VmRSS": 4356,
    "RssAnon": 2688,
    "RssFile": 1668,
    "RssShmem": 0,
    "rchar": 1189616,
    "wchar": 62294769,
    "read_bytes": 0,
    "write_bytes": 65695744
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
  "utc": "2026-12-03T18:58:56.919836+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 3200,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.008076,
  "cpu_sys": 0.051348,
  "wall_s": 0.1626801210004487,
  "events": [
    [
      0.004146588999901724,
      "begin",
      "reopen"
    ],
    [
      0.06050786900050298,
      "end",
      "reopen"
    ],
    [
      0.0605123060004189,
      "begin",
      "steady"
    ],
    [
      0.16068742700008443,
      "end",
      "steady"
    ],
    [
      0.16069215400057146,
      "begin",
      "verify"
    ],
    [
      0.16205650700067054,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "reopen": 0.056361280000601255,
    "steady": 0.10017512099966552,
    "verify": 0.0013643530000990722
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
    "reopen": {
      "VmHWM": 1640,
      "VmRSS": 1640,
      "RssAnon": 268,
      "RssFile": 1372,
      "RssShmem": 0,
      "rchar": 50381184,
      "wchar": 43,
      "read_bytes": 0,
      "write_bytes": 94208,
      "Pss": 987,
      "Pss_Anon": 268,
      "Pss_File": 719,
      "Pss_Shmem": 0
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
      "Pss": 1375,
      "Pss_Anon": 320,
      "Pss_File": 1055,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 1640,
      "VmRSS": 1640,
      "RssAnon": 268,
      "RssFile": 1372,
      "RssShmem": 0,
      "rchar": 50381184,
      "wchar": 43,
      "read_bytes": 0,
      "write_bytes": 94208,
      "Pss": 987,
      "Pss_Anon": 268,
      "Pss_File": 719,
      "Pss_Shmem": 0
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
      "Pss": 1375,
      "Pss_Anon": 320,
      "Pss_File": 1055,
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
    "Pss": 1375,
    "Pss_Anon": 320,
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

<details><summary>scalar-sqlite-131072-repeat/seed.json</summary>

```json
{
  "binary": "large-sqlite",
  "mode": "seed",
  "n": 131072,
  "utc": "2026-12-03T18:58:55.209625+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 4480,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.837872,
  "cpu_sys": 0.112163,
  "wall_s": 1.708048227999825,
  "events": [
    [
      0.0025749950000317767,
      "begin",
      "create"
    ],
    [
      0.011462417999609897,
      "end",
      "create"
    ],
    [
      0.011466844999631576,
      "begin",
      "seed"
    ],
    [
      1.592117409999446,
      "end",
      "seed"
    ],
    [
      1.5921244299997852,
      "begin",
      "steady"
    ],
    [
      1.692748056999335,
      "end",
      "steady"
    ],
    [
      1.692752362999272,
      "begin",
      "verify"
    ],
    [
      1.7058242209996024,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "create": 0.00888742299957812,
    "seed": 1.5806505649998144,
    "steady": 0.10062362699954974,
    "verify": 0.013071858000330394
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
    "seed": {
      "VmHWM": 4484,
      "VmRSS": 4484,
      "RssAnon": 2688,
      "RssFile": 1796,
      "RssShmem": 0,
      "rchar": 9968,
      "wchar": 61989597,
      "read_bytes": 4096,
      "write_bytes": 65368064,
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
      "read_bytes": 4096,
      "write_bytes": 65695744,
      "Pss": 3820,
      "Pss_Anon": 2688,
      "Pss_File": 1132,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 4484,
      "VmRSS": 4484,
      "RssAnon": 2688,
      "RssFile": 1796,
      "RssShmem": 0,
      "rchar": 800496,
      "wchar": 62294670,
      "read_bytes": 4096,
      "write_bytes": 65695744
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
      "wchar": 61989597,
      "read_bytes": 4096,
      "write_bytes": 65368064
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
      "Pss": 3820,
      "Pss_Anon": 2688,
      "Pss_File": 1132,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 4484,
      "VmRSS": 4484,
      "RssAnon": 2688,
      "RssFile": 1796,
      "RssShmem": 0,
      "rchar": 800496,
      "wchar": 62294670,
      "read_bytes": 4096,
      "write_bytes": 65695744
    }
  },
  "final_sample": {
    "VmHWM": 4484,
    "VmRSS": 4484,
    "RssAnon": 2688,
    "RssFile": 1796,
    "RssShmem": 0,
    "rchar": 800496,
    "wchar": 62294670,
    "read_bytes": 4096,
    "write_bytes": 65695744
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
  "utc": "2026-12-03T18:58:27.788243+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 2048,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.0,
  "cpu_sys": 0.006984,
  "wall_s": 0.10859493000043585,
  "events": [
    [
      0.0022344799999700626,
      "begin",
      "reopen"
    ],
    [
      0.007181499000580516,
      "end",
      "reopen"
    ],
    [
      0.007185165000009874,
      "begin",
      "steady"
    ],
    [
      0.10741532100018958,
      "end",
      "steady"
    ],
    [
      0.10741991800023243,
      "begin",
      "verify"
    ],
    [
      0.10787855699982174,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "reopen": 0.004947019000610453,
    "steady": 0.1002301560001797,
    "verify": 0.0004586389995893114
  },
  "phase_max": {
    "startup": {
      "VmHWM": 32,
      "VmRSS": 32,
      "RssAnon": 28,
      "RssFile": 4,
      "RssShmem": 0,
      "rchar": 1636,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 1944,
      "VmRSS": 1944,
      "RssAnon": 324,
      "RssFile": 1620,
      "RssShmem": 0,
      "rchar": 14792480,
      "wchar": 63,
      "read_bytes": 0,
      "write_bytes": 28672,
      "Pss": 1283,
      "Pss_Anon": 324,
      "Pss_File": 959,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {},
    "steady": {
      "VmHWM": 1944,
      "VmRSS": 1944,
      "RssAnon": 324,
      "RssFile": 1620,
      "RssShmem": 0,
      "rchar": 14792480,
      "wchar": 63,
      "read_bytes": 0,
      "write_bytes": 28672,
      "Pss": 1283,
      "Pss_Anon": 324,
      "Pss_File": 959,
      "Pss_Shmem": 0
    },
    "verify": {}
  },
  "final_sample": {
    "VmHWM": 1944,
    "VmRSS": 1944,
    "RssAnon": 324,
    "RssFile": 1620,
    "RssShmem": 0,
    "rchar": 14792480,
    "wchar": 63,
    "read_bytes": 0,
    "write_bytes": 28672,
    "Pss": 1283,
    "Pss_Anon": 324,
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
  "utc": "2026-12-03T18:58:27.318035+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 4096,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.172533,
  "cpu_sys": 0.040506,
  "wall_s": 0.46973671999967337,
  "events": [
    [
      0.002348111000173958,
      "begin",
      "create"
    ],
    [
      0.010050095000224246,
      "end",
      "create"
    ],
    [
      0.010053590000097756,
      "begin",
      "seed"
    ],
    [
      0.3682796330003839,
      "end",
      "seed"
    ],
    [
      0.36828540100032114,
      "begin",
      "steady"
    ],
    [
      0.46850501199969585,
      "end",
      "steady"
    ],
    [
      0.4685091290002674,
      "begin",
      "verify"
    ],
    [
      0.46860844799994084,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "create": 0.007701984000050288,
    "seed": 0.35822604300028615,
    "steady": 0.10021961099937471,
    "verify": 9.931899967341451e-05
  },
  "phase_max": {
    "startup": {
      "VmHWM": 216,
      "VmRSS": 216,
      "RssAnon": 104,
      "RssFile": 112,
      "RssShmem": 0,
      "rchar": 1068,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "seed": {
      "VmHWM": 4180,
      "VmRSS": 4180,
      "RssAnon": 2488,
      "RssFile": 1692,
      "RssShmem": 0,
      "rchar": 9968,
      "wchar": 14651313,
      "read_bytes": 0,
      "write_bytes": 15761408,
      "Pss": 3523,
      "Pss_Anon": 2488,
      "Pss_File": 1035,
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
      "Pss": 3532,
      "Pss_Anon": 2496,
      "Pss_File": 1036,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 4180,
      "VmRSS": 4180,
      "RssAnon": 2488,
      "RssFile": 1692,
      "RssShmem": 0,
      "rchar": 9968,
      "wchar": 14651313,
      "read_bytes": 0,
      "write_bytes": 15761408,
      "Pss": 3523,
      "Pss_Anon": 2488,
      "Pss_File": 1035,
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
      "Pss": 3532,
      "Pss_Anon": 2496,
      "Pss_File": 1036,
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
    "Pss": 3532,
    "Pss_Anon": 2496,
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
  "utc": "2026-12-03T18:58:27.212776+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 1792,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.0,
  "cpu_sys": 0.002643,
  "wall_s": 0.10445991899996443,
  "events": [
    [
      0.0022992869999143295,
      "begin",
      "reopen"
    ],
    [
      0.0033502870001029805,
      "end",
      "reopen"
    ],
    [
      0.0033525899998494424,
      "begin",
      "steady"
    ],
    [
      0.10359022099964932,
      "end",
      "steady"
    ],
    [
      0.10359459800019977,
      "begin",
      "verify"
    ],
    [
      0.10369566999997915,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "reopen": 0.001051000000188651,
    "steady": 0.10023763099979988,
    "verify": 0.00010107199977937853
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
  "utc": "2026-12-03T18:58:27.061458+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 2176,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.023035,
  "cpu_sys": 0.004451,
  "wall_s": 0.15095157700034179,
  "events": [
    [
      0.0025649560002420912,
      "begin",
      "create"
    ],
    [
      0.010134847000699665,
      "end",
      "create"
    ],
    [
      0.010138663000361703,
      "begin",
      "seed"
    ],
    [
      0.05012341200017545,
      "end",
      "seed"
    ],
    [
      0.050128740000218386,
      "begin",
      "steady"
    ],
    [
      0.15034032800031127,
      "end",
      "steady"
    ],
    [
      0.15034462500079826,
      "begin",
      "verify"
    ],
    [
      0.15042414400068083,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "create": 0.007569891000457574,
    "seed": 0.039984748999813746,
    "steady": 0.10021158800009289,
    "verify": 7.951899988256628e-05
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
    "seed": {
      "VmHWM": 2216,
      "VmRSS": 2216,
      "RssAnon": 524,
      "RssFile": 1692,
      "RssShmem": 0,
      "rchar": 9968,
      "wchar": 1286033,
      "read_bytes": 0,
      "write_bytes": 1454080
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
      "Pss": 1612,
      "Pss_Anon": 576,
      "Pss_File": 1036,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 2216,
      "VmRSS": 2216,
      "RssAnon": 524,
      "RssFile": 1692,
      "RssShmem": 0,
      "rchar": 9968,
      "wchar": 1286033,
      "read_bytes": 0,
      "write_bytes": 1454080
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
      "Pss": 1612,
      "Pss_Anon": 576,
      "Pss_File": 1036,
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
    "Pss": 1612,
    "Pss_Anon": 576,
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
### c1705-previous/scalar
SHA256 a4db407fc3391e67c84ebefbd7012a549f2b387115c86fcc0c8c431448a101b4
```csv
n,pair,order,engine,op,cycle,ns,included
4096,0,AB,A,delete,0,1036454,0
4096,0,AB,A,delete,1,1037856,0
4096,0,AB,A,delete,2,1373072,1
4096,0,AB,A,delete,3,1437038,1
4096,0,AB,A,delete,4,1288223,1
4096,0,AB,A,delete,5,1325500,1
4096,0,AB,A,delete,6,1259260,1
4096,0,AB,A,delete,7,1075994,1
4096,0,AB,A,delta,33,43796,0
4096,0,AB,A,delta,34,22945,0
4096,0,AB,A,delta,35,32429,0
4096,0,AB,A,delta,36,24938,0
4096,0,AB,A,delta,37,26000,0
4096,0,AB,A,delta,38,25588,0
4096,0,AB,A,delta,39,27131,0
4096,0,AB,A,delta,40,22804,0
4096,0,AB,A,delta,41,34583,0
4096,0,AB,A,delta,42,24577,0
4096,0,AB,A,delta,43,47381,0
4096,0,AB,A,delta,44,27231,0
4096,0,AB,A,delta,45,27712,1
4096,0,AB,A,delta,46,25749,1
4096,0,AB,A,delta,47,73731,1
4096,0,AB,A,delta,48,25378,1
4096,0,AB,A,delta,49,27371,1
4096,0,AB,A,delta,50,51588,1
4096,0,AB,A,delta,51,27391,1
4096,0,AB,A,delta,52,25388,1
4096,0,AB,A,delta,53,33631,1
4096,0,AB,A,delta,54,26270,1
4096,0,AB,A,delta,55,25900,1
4096,0,AB,A,delta,56,26730,1
4096,0,AB,A,delta,57,26891,1
4096,0,AB,A,delta,58,24497,1
4096,0,AB,A,delta,59,32619,1
4096,0,AB,A,delta,60,26440,1
4096,0,AB,A,delta,61,25889,1
4096,0,AB,A,delta,62,26270,1
4096,0,AB,A,delta,63,26159,1
4096,0,AB,A,delta,64,24758,1
4096,0,AB,A,delta,65,32158,1
4096,0,AB,A,delta,66,24647,1
4096,0,AB,A,delta,67,25368,1
4096,0,AB,A,delta,68,25910,1
4096,0,AB,A,delta,69,27501,1
4096,0,AB,A,delta,70,66701,1
4096,0,AB,A,delta,71,32118,1
4096,0,AB,A,delta,72,25248,1
4096,0,AB,A,delta,73,26089,1
4096,0,AB,A,delta,74,26580,1
4096,0,AB,A,delta,75,26309,1
4096,0,AB,A,delta,76,24938,1
4096,0,AB,A,delta,77,32359,1
4096,0,AB,A,delta,78,24297,1
4096,0,AB,A,delta,79,25438,1
4096,0,AB,A,delta,80,26700,1
4096,0,AB,A,filter,0,361305,0
4096,0,AB,A,filter,1,391260,0
4096,0,AB,A,filter,2,359382,1
4096,0,AB,A,filter,3,376217,1
4096,0,AB,A,filter,4,353563,1
4096,0,AB,A,filter,5,388967,1
4096,0,AB,A,filter,6,355586,1
4096,0,AB,A,filter,7,415437,1
4096,0,AB,A,history,0,707968,1
4096,0,AB,A,history_point,0,246512,1
4096,0,AB,A,insert,0,1281724,0
4096,0,AB,A,insert,1,1101792,0
4096,0,AB,A,insert,2,1299911,1
4096,0,AB,A,insert,3,1541556,1
4096,0,AB,A,insert,4,1359521,1
4096,0,AB,A,insert,5,1521996,1
4096,0,AB,A,insert,6,1339621,1
4096,0,AB,A,insert,7,1394925,1
4096,0,AB,A,inverse,0,1155764,0
4096,0,AB,A,inverse,1,1003585,0
4096,0,AB,A,inverse,2,1331720,1
4096,0,AB,A,inverse,3,1339761,1
4096,0,AB,A,inverse,4,1360182,1
4096,0,AB,A,inverse,5,1340993,1
4096,0,AB,A,inverse,6,1430298,1
4096,0,AB,A,inverse,7,1344959,1
4096,0,AB,A,mixed,0,1217116,0
4096,0,AB,A,mixed,1,1174252,0
4096,0,AB,A,mixed,2,2011225,1
4096,0,AB,A,mixed,3,1562107,1
4096,0,AB,A,mixed,4,1324829,1
4096,0,AB,A,mixed,5,1525361,1
4096,0,AB,A,mixed,6,1398750,1
4096,0,AB,A,mixed,7,1400593,1
4096,0,AB,A,point,0,43616,0
4096,0,AB,A,point,1,24096,0
4096,0,AB,A,point,2,26460,1
4096,0,AB,A,point,3,26190,1
4096,0,AB,A,point,4,26620,1
4096,0,AB,A,point,5,26660,1
4096,0,AB,A,point,6,61493,1
4096,0,AB,A,point,7,26780,1
4096,0,AB,A,redo,0,1037084,0
4096,0,AB,A,redo,1,1476588,0
4096,0,AB,A,redo,2,1265259,1
4096,0,AB,A,redo,3,1357218,1
4096,0,AB,A,redo,4,1344148,1
4096,0,AB,A,redo,5,1298129,1
4096,0,AB,A,redo,6,1282415,1
4096,0,AB,A,redo,7,1501856,1
4096,0,AB,A,reopen,0,30433697,1
4096,0,AB,A,retry,0,27562,0
4096,0,AB,A,retry,1,26069,0
4096,0,AB,A,retry,2,28543,1
4096,0,AB,A,retry,3,26340,1
4096,0,AB,A,retry,4,27021,1
4096,0,AB,A,retry,5,26460,1
4096,0,AB,A,retry,6,25959,1
4096,0,AB,A,retry,7,26710,1
4096,0,AB,A,seed,0,96759528,1
4096,0,AB,A,top,0,298470,0
4096,0,AB,A,top,1,391871,0
4096,0,AB,A,top,2,329177,1
4096,0,AB,A,top,3,324099,1
4096,0,AB,A,top,4,308255,1
4096,0,AB,A,top,5,336247,1
4096,0,AB,A,top,6,320413,1
4096,0,AB,A,top,7,306803,1
4096,0,AB,A,update,0,1005968,0
4096,0,AB,A,update,1,978085,0
4096,0,AB,A,update,2,1414639,1
4096,0,AB,A,update,3,1339330,1
4096,0,AB,A,update,4,1425300,1
4096,0,AB,A,update,5,1450118,1
4096,0,AB,A,update,6,1276466,1
4096,0,AB,A,update,7,1415636,1
4096,0,AB,A,watch_init,0,2135963,1
4096,0,AB,B,delete,0,1180050,0
4096,0,AB,B,delete,1,1116134,0
4096,0,AB,B,delete,2,1154401,1
4096,0,AB,B,delete,3,1914669,1
4096,0,AB,B,delete,4,1003884,1
4096,0,AB,B,delete,5,1003034,1
4096,0,AB,B,delete,6,1099819,1
4096,0,AB,B,delete,7,1200431,1
4096,0,AB,B,delta,33,63947,0
4096,0,AB,B,delta,34,30216,0
4096,0,AB,B,delta,35,34802,0
4096,0,AB,B,delta,36,27652,0
4096,0,AB,B,delta,37,47762,0
4096,0,AB,B,delta,38,27802,0
4096,0,AB,B,delta,39,30175,0
4096,0,AB,B,delta,40,25388,0
4096,0,AB,B,delta,41,36105,0
4096,0,AB,B,delta,42,27572,0
4096,0,AB,B,delta,43,27201,0
4096,0,AB,B,delta,44,28222,0
4096,0,AB,B,delta,45,28153,1
4096,0,AB,B,delta,46,25839,1
4096,0,AB,B,delta,47,58519,1
4096,0,AB,B,delta,48,27261,1
4096,0,AB,B,delta,49,26400,1
4096,0,AB,B,delta,50,27632,1
4096,0,AB,B,delta,51,26650,1
4096,0,AB,B,delta,52,25759,1
4096,0,AB,B,delta,53,40161,1
4096,0,AB,B,delta,54,29965,1
4096,0,AB,B,delta,55,32118,1
4096,0,AB,B,delta,56,29014,1
4096,0,AB,B,delta,57,27582,1
4096,0,AB,B,delta,58,24397,1
4096,0,AB,B,delta,59,34942,1
4096,0,AB,B,delta,60,26520,1
4096,0,AB,B,delta,61,25588,1
4096,0,AB,B,delta,62,26730,1
4096,0,AB,B,delta,63,26030,1
4096,0,AB,B,delta,64,24157,1
4096,0,AB,B,delta,65,34192,1
4096,0,AB,B,delta,66,25939,1
4096,0,AB,B,delta,67,25459,1
4096,0,AB,B,delta,68,26259,1
4096,0,AB,B,delta,69,25949,1
4096,0,AB,B,delta,70,25087,1
4096,0,AB,B,delta,71,35284,1
4096,0,AB,B,delta,72,26120,1
4096,0,AB,B,delta,73,24988,1
4096,0,AB,B,delta,74,28673,1
4096,0,AB,B,delta,75,27232,1
4096,0,AB,B,delta,76,24166,1
4096,0,AB,B,delta,77,33871,1
4096,0,AB,B,delta,78,25789,1
4096,0,AB,B,delta,79,27501,1
4096,0,AB,B,delta,80,26359,1
4096,0,AB,B,filter,0,502749,0
4096,0,AB,B,filter,1,357900,0
4096,0,AB,B,filter,2,456548,1
4096,0,AB,B,filter,3,431521,1
4096,0,AB,B,filter,4,478792,1
4096,0,AB,B,filter,5,351901,1
4096,0,AB,B,filter,6,346403,1
4096,0,AB,B,filter,7,351040,1
4096,0,AB,B,history,0,955482,1
4096,0,AB,B,history_point,0,314425,1
4096,0,AB,B,insert,0,1179509,0
4096,0,AB,B,insert,1,1225149,0
4096,0,AB,B,insert,2,1157697,1
4096,0,AB,B,insert,3,1086209,1
4096,0,AB,B,insert,4,1345029,1
4096,0,AB,B,insert,5,987981,1
4096,0,AB,B,insert,6,1094311,1
4096,0,AB,B,insert,7,1072047,1
4096,0,AB,B,inverse,0,1172338,0
4096,0,AB,B,inverse,1,1127471,0
4096,0,AB,B,inverse,2,1233411,1
4096,0,AB,B,inverse,3,1284998,1
4096,0,AB,B,inverse,4,1139549,1
4096,0,AB,B,inverse,5,1048712,1
4096,0,AB,B,inverse,6,980930,1
4096,0,AB,B,inverse,7,1185188,1
4096,0,AB,B,mixed,0,1156024,0
4096,0,AB,B,mixed,1,1365821,0
4096,0,AB,B,mixed,2,1105718,1
4096,0,AB,B,mixed,3,1219981,1
4096,0,AB,B,mixed,4,1299350,1
4096,0,AB,B,mixed,5,1100791,1
4096,0,AB,B,mixed,6,1268694,1
4096,0,AB,B,mixed,7,1080991,1
4096,0,AB,B,point,0,25569,0
4096,0,AB,B,point,1,25669,0
4096,0,AB,B,point,2,30456,1
4096,0,AB,B,point,3,27282,1
4096,0,AB,B,point,4,31949,1
4096,0,AB,B,point,5,26249,1
4096,0,AB,B,point,6,25318,1
4096,0,AB,B,point,7,27171,1
4096,0,AB,B,redo,0,1158738,0
4096,0,AB,B,redo,1,1155844,0
4096,0,AB,B,redo,2,1121642,1
4096,0,AB,B,redo,3,1394123,1
4096,0,AB,B,redo,4,1026789,1
4096,0,AB,B,redo,5,986539,1
4096,0,AB,B,redo,6,1084596,1
4096,0,AB,B,redo,7,1119589,1
4096,0,AB,B,reopen,0,33624090,1
4096,0,AB,B,retry,0,25979,0
4096,0,AB,B,retry,1,24297,0
4096,0,AB,B,retry,2,25318,1
4096,0,AB,B,retry,3,25459,1
4096,0,AB,B,retry,4,25208,1
4096,0,AB,B,retry,5,24908,1
4096,0,AB,B,retry,6,23726,1
4096,0,AB,B,retry,7,23576,1
4096,0,AB,B,seed,0,115923917,1
4096,0,AB,B,top,0,311550,0
4096,0,AB,B,top,1,339583,0
4096,0,AB,B,top,2,334094,1
4096,0,AB,B,top,3,300334,1
4096,0,AB,B,top,4,356158,1
4096,0,AB,B,top,5,351400,1
4096,0,AB,B,top,6,383849,1
4096,0,AB,B,top,7,299101,1
4096,0,AB,B,update,0,1221263,0
4096,0,AB,B,update,1,1091147,0
4096,0,AB,B,update,2,1070916,1
4096,0,AB,B,update,3,1372971,1
4096,0,AB,B,update,4,1150335,1
4096,0,AB,B,update,5,949463,1
4096,0,AB,B,update,6,963384,1
4096,0,AB,B,update,7,985867,1
4096,0,AB,B,watch_init,0,2394873,1
4096,1,BA,B,delete,0,1066449,0
4096,1,BA,B,delete,1,959668,0
4096,1,BA,B,delete,2,1023654,1
4096,1,BA,B,delete,3,1123385,1
4096,1,BA,B,delete,4,956874,1
4096,1,BA,B,delete,5,1001071,1
4096,1,BA,B,delete,6,913849,1
4096,1,BA,B,delete,7,1031706,1
4096,1,BA,B,delta,33,55604,0
4096,1,BA,B,delta,34,34332,0
4096,1,BA,B,delta,35,41373,0
4096,1,BA,B,delta,36,31257,0
4096,1,BA,B,delta,37,28503,0
4096,1,BA,B,delta,38,27571,0
4096,1,BA,B,delta,39,27802,0
4096,1,BA,B,delta,40,25629,0
4096,1,BA,B,delta,41,52269,0
4096,1,BA,B,delta,42,26270,0
4096,1,BA,B,delta,43,25999,0
4096,1,BA,B,delta,44,28012,0
4096,1,BA,B,delta,45,27412,1
4096,1,BA,B,delta,46,23986,1
4096,1,BA,B,delta,47,34613,1
4096,1,BA,B,delta,48,25068,1
4096,1,BA,B,delta,49,25759,1
4096,1,BA,B,delta,50,27271,1
4096,1,BA,B,delta,51,27302,1
4096,1,BA,B,delta,52,24377,1
4096,1,BA,B,delta,53,33761,1
4096,1,BA,B,delta,54,26349,1
4096,1,BA,B,delta,55,27481,1
4096,1,BA,B,delta,56,26300,1
4096,1,BA,B,delta,57,26270,1
4096,1,BA,B,delta,58,24718,1
4096,1,BA,B,delta,59,75134,1
4096,1,BA,B,delta,60,25649,1
4096,1,BA,B,delta,61,25488,1
4096,1,BA,B,delta,62,144508,1
4096,1,BA,B,delta,63,27892,1
4096,1,BA,B,delta,64,24497,1
4096,1,BA,B,delta,65,33431,1
4096,1,BA,B,delta,66,25749,1
4096,1,BA,B,delta,67,25509,1
4096,1,BA,B,delta,68,25919,1
4096,1,BA,B,delta,69,25829,1
4096,1,BA,B,delta,70,23795,1
4096,1,BA,B,delta,71,32719,1
4096,1,BA,B,delta,72,26079,1
4096,1,BA,B,delta,73,25118,1
4096,1,BA,B,delta,74,26139,1
4096,1,BA,B,delta,75,27312,1
4096,1,BA,B,delta,76,24587,1
4096,1,BA,B,delta,77,35925,1
4096,1,BA,B,delta,78,27351,1
4096,1,BA,B,delta,79,26280,1
4096,1,BA,B,delta,80,25709,1
4096,1,BA,B,filter,0,352512,0
4096,1,BA,B,filter,1,441306,0
4096,1,BA,B,filter,2,384660,1
4096,1,BA,B,filter,3,348095,1
4096,1,BA,B,filter,4,368776,1
4096,1,BA,B,filter,5,510941,1
4096,1,BA,B,filter,6,348035,1
4096,1,BA,B,filter,7,368616,1
4096,1,BA,B,history,0,902631,1
4096,1,BA,B,history_point,0,255386,1
4096,1,BA,B,insert,0,1378650,0
4096,1,BA,B,insert,1,978786,0
4096,1,BA,B,insert,2,1117767,1
4096,1,BA,B,insert,3,1110615,1
4096,1,BA,B,insert,4,1034581,1
4096,1,BA,B,insert,5,1173090,1
4096,1,BA,B,insert,6,1089684,1
4096,1,BA,B,insert,7,1009814,1
4096,1,BA,B,inverse,0,1213406,0
4096,1,BA,B,inverse,1,947830,0
4096,1,BA,B,inverse,2,1030364,1
4096,1,BA,B,inverse,3,1345190,1
4096,1,BA,B,inverse,4,1158928,1
4096,1,BA,B,inverse,5,994621,1
4096,1,BA,B,inverse,6,1036624,1
4096,1,BA,B,inverse,7,1002062,1
4096,1,BA,B,mixed,0,1232370,0
4096,1,BA,B,mixed,1,1212820,0
4096,1,BA,B,mixed,2,1251488,1
4096,1,BA,B,mixed,3,1108993,1
4096,1,BA,B,mixed,4,1144106,1
4096,1,BA,B,mixed,5,1250226,1
4096,1,BA,B,mixed,6,1033119,1
4096,1,BA,B,mixed,7,1208384,1
4096,1,BA,B,point,0,28663,0
4096,1,BA,B,point,1,25889,0
4096,1,BA,B,point,2,24437,1
4096,1,BA,B,point,3,23595,1
4096,1,BA,B,point,4,25409,1
4096,1,BA,B,point,5,77056,1
4096,1,BA,B,point,6,47772,1
4096,1,BA,B,point,7,25348,1
4096,1,BA,B,redo,0,973078,0
4096,1,BA,B,redo,1,1097466,0
4096,1,BA,B,redo,2,1122934,1
4096,1,BA,B,redo,3,1042533,1
4096,1,BA,B,redo,4,1012878,1
4096,1,BA,B,redo,5,977324,1
4096,1,BA,B,redo,6,971456,1
4096,1,BA,B,redo,7,996373,1
4096,1,BA,B,reopen,0,32285931,1
4096,1,BA,B,retry,0,28894,0
4096,1,BA,B,retry,1,24557,0
4096,1,BA,B,retry,2,25108,1
4096,1,BA,B,retry,3,25138,1
4096,1,BA,B,retry,4,24357,1
4096,1,BA,B,retry,5,24326,1
4096,1,BA,B,retry,6,26309,1
4096,1,BA,B,retry,7,28603,1
4096,1,BA,B,seed,0,101163151,1
4096,1,BA,B,top,0,310619,0
4096,1,BA,B,top,1,309887,0
4096,1,BA,B,top,2,301695,1
4096,1,BA,B,top,3,313714,1
4096,1,BA,B,top,4,301896,1
4096,1,BA,B,top,5,309968,1
4096,1,BA,B,top,6,314425,1
4096,1,BA,B,top,7,297809,1
4096,1,BA,B,update,0,1140411,0
4096,1,BA,B,update,1,1017965,0
4096,1,BA,B,update,2,1211858,1
4096,1,BA,B,update,3,1059709,1
4096,1,BA,B,update,4,1087841,1
4096,1,BA,B,update,5,1188202,1
4096,1,BA,B,update,6,992587,1
4096,1,BA,B,update,7,1489006,1
4096,1,BA,B,watch_init,0,2090904,1
4096,1,BA,A,delete,0,1234122,0
4096,1,BA,A,delete,1,1062122,0
4096,1,BA,A,delete,2,1173661,1
4096,1,BA,A,delete,3,1644121,1
4096,1,BA,A,delete,4,1356627,1
4096,1,BA,A,delete,5,1364679,1
4096,1,BA,A,delete,6,1503058,1
4096,1,BA,A,delete,7,1430168,1
4096,1,BA,A,delta,33,170427,0
4096,1,BA,A,delta,34,26690,0
4096,1,BA,A,delta,35,35203,0
4096,1,BA,A,delta,36,25659,0
4096,1,BA,A,delta,37,90366,0
4096,1,BA,A,delta,38,27211,0
4096,1,BA,A,delta,39,28743,0
4096,1,BA,A,delta,40,24407,0
4096,1,BA,A,delta,41,33821,0
4096,1,BA,A,delta,42,26009,0
4096,1,BA,A,delta,43,28402,0
4096,1,BA,A,delta,44,47852,0
4096,1,BA,A,delta,45,27491,1
4096,1,BA,A,delta,46,24337,1
4096,1,BA,A,delta,47,35153,1
4096,1,BA,A,delta,48,25428,1
4096,1,BA,A,delta,49,94712,1
4096,1,BA,A,delta,50,57848,1
4096,1,BA,A,delta,51,47101,1
4096,1,BA,A,delta,52,37176,1
4096,1,BA,A,delta,53,69815,1
4096,1,BA,A,delta,54,34302,1
4096,1,BA,A,delta,55,34041,1
4096,1,BA,A,delta,56,54162,1
4096,1,BA,A,delta,57,42063,1
4096,1,BA,A,delta,58,32058,1
4096,1,BA,A,delta,59,50576,1
4096,1,BA,A,delta,60,36105,1
4096,1,BA,A,delta,61,34853,1
4096,1,BA,A,delta,62,33310,1
4096,1,BA,A,delta,63,36235,1
4096,1,BA,A,delta,64,30256,1
4096,1,BA,A,delta,65,42644,1
4096,1,BA,A,delta,66,32038,1
4096,1,BA,A,delta,67,32319,1
4096,1,BA,A,delta,68,32369,1
4096,1,BA,A,delta,69,57807,1
4096,1,BA,A,delta,70,30356,1
4096,1,BA,A,delta,71,66330,1
4096,1,BA,A,delta,72,30777,1
4096,1,BA,A,delta,73,32038,1
4096,1,BA,A,delta,74,29765,1
4096,1,BA,A,delta,75,32278,1
4096,1,BA,A,delta,76,30667,1
4096,1,BA,A,delta,77,39730,1
4096,1,BA,A,delta,78,29564,1
4096,1,BA,A,delta,79,29285,1
4096,1,BA,A,delta,80,31047,1
4096,1,BA,A,filter,0,742210,0
4096,1,BA,A,filter,1,493675,0
4096,1,BA,A,filter,2,451361,1
4096,1,BA,A,filter,3,583691,1
4096,1,BA,A,filter,4,678294,1
4096,1,BA,A,filter,5,513275,1
4096,1,BA,A,filter,6,466133,1
4096,1,BA,A,filter,7,534957,1
4096,1,BA,A,history,0,888651,1
4096,1,BA,A,history_point,0,889121,1
4096,1,BA,A,insert,0,2558450,0
4096,1,BA,A,insert,1,1243717,0
4096,1,BA,A,insert,2,1241724,1
4096,1,BA,A,insert,3,1764402,1
4096,1,BA,A,insert,4,1981540,1
4096,1,BA,A,insert,5,1511630,1
4096,1,BA,A,insert,6,1397769,1
4096,1,BA,A,insert,7,1417679,1
4096,1,BA,A,inverse,0,2783099,0
4096,1,BA,A,inverse,1,1103415,0
4096,1,BA,A,inverse,2,3266123,1
4096,1,BA,A,inverse,3,1957984,1
4096,1,BA,A,inverse,4,1610730,1
4096,1,BA,A,inverse,5,1369987,1
4096,1,BA,A,inverse,6,1442546,1
4096,1,BA,A,inverse,7,1345229,1
4096,1,BA,A,mixed,0,1927869,0
4096,1,BA,A,mixed,1,1458530,0
4096,1,BA,A,mixed,2,1340973,1
4096,1,BA,A,mixed,3,1945325,1
4096,1,BA,A,mixed,4,1576409,1
4096,1,BA,A,mixed,5,1597550,1
4096,1,BA,A,mixed,6,1477920,1
4096,1,BA,A,mixed,7,1453343,1
4096,1,BA,A,point,0,258941,0
4096,1,BA,A,point,1,26881,0
4096,1,BA,A,point,2,26740,1
4096,1,BA,A,point,3,52339,1
4096,1,BA,A,point,4,57657,1
4096,1,BA,A,point,5,38618,1
4096,1,BA,A,point,6,34492,1
4096,1,BA,A,point,7,37396,1
4096,1,BA,A,redo,0,1210035,0
4096,1,BA,A,redo,1,1360162,0
4096,1,BA,A,redo,2,3162702,1
4096,1,BA,A,redo,3,2439360,1
4096,1,BA,A,redo,4,1297588,1
4096,1,BA,A,redo,5,1259641,1
4096,1,BA,A,redo,6,1508115,1
4096,1,BA,A,redo,7,1806045,1
4096,1,BA,A,reopen,0,44659696,1
4096,1,BA,A,retry,0,100251,0
4096,1,BA,A,retry,1,25048,0
4096,1,BA,A,retry,2,25479,1
4096,1,BA,A,retry,3,43115,1
4096,1,BA,A,retry,4,41683,1
4096,1,BA,A,retry,5,31727,1
4096,1,BA,A,retry,6,31137,1
4096,1,BA,A,retry,7,34422,1
4096,1,BA,A,seed,0,318091556,1
4096,1,BA,A,top,0,445232,0
4096,1,BA,A,top,1,429077,0
4096,1,BA,A,top,2,329958,1
4096,1,BA,A,top,3,381846,1
4096,1,BA,A,top,4,472694,1
4096,1,BA,A,top,5,373023,1
4096,1,BA,A,top,6,342277,1
4096,1,BA,A,top,7,348566,1
4096,1,BA,A,update,0,2445991,0
4096,1,BA,A,update,1,1214422,0
4096,1,BA,A,update,2,1150045,1
4096,1,BA,A,update,3,1922941,1
4096,1,BA,A,update,4,1898124,1
4096,1,BA,A,update,5,1521957,1
4096,1,BA,A,update,6,1406702,1
4096,1,BA,A,update,7,1711533,1
4096,1,BA,A,watch_init,0,9498631,1
4096,2,AB,A,delete,0,1232330,0
4096,2,AB,A,delete,1,2888328,0
4096,2,AB,A,delete,2,1370057,1
4096,2,AB,A,delete,3,2470347,1
4096,2,AB,A,delete,4,1083365,1
4096,2,AB,A,delete,5,6265162,1
4096,2,AB,A,delete,6,1008192,1
4096,2,AB,A,delete,7,2151085,1
4096,2,AB,A,delta,33,46340,0
4096,2,AB,A,delta,34,23966,0
4096,2,AB,A,delta,35,35213,0
4096,2,AB,A,delta,36,25008,0
4096,2,AB,A,delta,37,27281,0
4096,2,AB,A,delta,38,26951,0
4096,2,AB,A,delta,39,28543,0
4096,2,AB,A,delta,40,26169,0
4096,2,AB,A,delta,41,36265,0
4096,2,AB,A,delta,42,29004,0
4096,2,AB,A,delta,43,29264,0
4096,2,AB,A,delta,44,27872,0
4096,2,AB,A,delta,45,30676,1
4096,2,AB,A,delta,46,26570,1
4096,2,AB,A,delta,47,36115,1
4096,2,AB,A,delta,48,26360,1
4096,2,AB,A,delta,49,28563,1
4096,2,AB,A,delta,50,26671,1
4096,2,AB,A,delta,51,28132,1
4096,2,AB,A,delta,52,27762,1
4096,2,AB,A,delta,53,33711,1
4096,2,AB,A,delta,54,26390,1
4096,2,AB,A,delta,55,26871,1
4096,2,AB,A,delta,56,25488,1
4096,2,AB,A,delta,57,27682,1
4096,2,AB,A,delta,58,24237,1
4096,2,AB,A,delta,59,40320,1
4096,2,AB,A,delta,60,24908,1
4096,2,AB,A,delta,61,29485,1
4096,2,AB,A,delta,62,27161,1
4096,2,AB,A,delta,63,26670,1
4096,2,AB,A,delta,64,27521,1
4096,2,AB,A,delta,65,38308,1
4096,2,AB,A,delta,66,41783,1
4096,2,AB,A,delta,67,26269,1
4096,2,AB,A,delta,68,26981,1
4096,2,AB,A,delta,69,28212,1
4096,2,AB,A,delta,70,26710,1
4096,2,AB,A,delta,71,36855,1
4096,2,AB,A,delta,72,25358,1
4096,2,AB,A,delta,73,25228,1
4096,2,AB,A,delta,74,28343,1
4096,2,AB,A,delta,75,28703,1
4096,2,AB,A,delta,76,25989,1
4096,2,AB,A,delta,77,34973,1
4096,2,AB,A,delta,78,27832,1
4096,2,AB,A,delta,79,27191,1
4096,2,AB,A,delta,80,25609,1
4096,2,AB,A,filter,0,691724,0
4096,2,AB,A,filter,1,368847,0
4096,2,AB,A,filter,2,413003,1
4096,2,AB,A,filter,3,405502,1
4096,2,AB,A,filter,4,398121,1
4096,2,AB,A,filter,5,409728,1
4096,2,AB,A,filter,6,431180,1
4096,2,AB,A,filter,7,441005,1
4096,2,AB,A,history,0,654758,1
4096,2,AB,A,history_point,0,800298,1
4096,2,AB,A,insert,0,1253832,0
4096,2,AB,A,insert,1,1197917,0
4096,2,AB,A,insert,2,3304466,1
4096,2,AB,A,insert,3,3363235,1
4096,2,AB,A,insert,4,3245767,1
4096,2,AB,A,insert,5,1950272,1
4096,2,AB,A,insert,6,1350238,1
4096,2,AB,A,insert,7,1364138,1
4096,2,AB,A,inverse,0,1322325,0
4096,2,AB,A,inverse,1,3510517,0
4096,2,AB,A,inverse,2,3138285,1
4096,2,AB,A,inverse,3,2812564,1
4096,2,AB,A,inverse,4,3501533,1
4096,2,AB,A,inverse,5,1443848,1
4096,2,AB,A,inverse,6,1355796,1
4096,2,AB,A,inverse,7,1483839,1
4096,2,AB,A,mixed,0,1223986,0
4096,2,AB,A,mixed,1,1469837,0
4096,2,AB,A,mixed,2,1582618,1
4096,2,AB,A,mixed,3,1330136,1
4096,2,AB,A,mixed,4,1195443,1
4096,2,AB,A,mixed,5,2938233,1
4096,2,AB,A,mixed,6,1419782,1
4096,2,AB,A,mixed,7,1378380,1
4096,2,AB,A,point,0,28263,0
4096,2,AB,A,point,1,24657,0
4096,2,AB,A,point,2,71107,1
4096,2,AB,A,point,3,27612,1
4096,2,AB,A,point,4,29114,1
4096,2,AB,A,point,5,30096,1
4096,2,AB,A,point,6,34261,1
4096,2,AB,A,point,7,32439,1
4096,2,AB,A,redo,0,1212108,0
4096,2,AB,A,redo,1,2992766,0
4096,2,AB,A,redo,2,1131217,1
4096,2,AB,A,redo,3,1342225,1
4096,2,AB,A,redo,4,3477537,1
4096,2,AB,A,redo,5,1379642,1
4096,2,AB,A,redo,6,1943102,1
4096,2,AB,A,redo,7,1667716,1
4096,2,AB,A,reopen,0,30174416,1
4096,2,AB,A,retry,0,28243,0
4096,2,AB,A,retry,1,29845,0
4096,2,AB,A,retry,2,28993,1
4096,2,AB,A,retry,3,52769,1
4096,2,AB,A,retry,4,26030,1
4096,2,AB,A,retry,5,48543,1
4096,2,AB,A,retry,6,27992,1
4096,2,AB,A,retry,7,26190,1
4096,2,AB,A,seed,0,101478547,1
4096,2,AB,A,top,0,313473,0
4096,2,AB,A,top,1,345641,0
4096,2,AB,A,top,2,317649,1
4096,2,AB,A,top,3,319062,1
4096,2,AB,A,top,4,317779,1
4096,2,AB,A,top,5,331460,1
4096,2,AB,A,top,6,348556,1
4096,2,AB,A,top,7,444019,1
4096,2,AB,A,update,0,1260973,0
4096,2,AB,A,update,1,3249783,0
4096,2,AB,A,update,2,1330928,1
4096,2,AB,A,update,3,1425321,1
4096,2,AB,A,update,4,1262805,1
4096,2,AB,A,update,5,2818172,1
4096,2,AB,A,update,6,1174983,1
4096,2,AB,A,update,7,1186290,1
4096,2,AB,A,watch_init,0,2429465,1
4096,2,AB,B,delete,0,1215323,0
4096,2,AB,B,delete,1,1277067,0
4096,2,AB,B,delete,2,1427263,1
4096,2,AB,B,delete,3,1267563,1
4096,2,AB,B,delete,4,1027992,1
4096,2,AB,B,delete,5,1095463,1
4096,2,AB,B,delete,6,1388936,1
4096,2,AB,B,delete,7,1117787,1
4096,2,AB,B,delta,33,153281,0
4096,2,AB,B,delta,34,57797,0
4096,2,AB,B,delta,35,42825,0
4096,2,AB,B,delta,36,30215,0
4096,2,AB,B,delta,37,31718,0
4096,2,AB,B,delta,38,34892,0
4096,2,AB,B,delta,39,32709,0
4096,2,AB,B,delta,40,27121,0
4096,2,AB,B,delta,41,41843,0
4096,2,AB,B,delta,42,29665,0
4096,2,AB,B,delta,43,28633,0
4096,2,AB,B,delta,44,30736,0
4096,2,AB,B,delta,45,30356,1
4096,2,AB,B,delta,46,26170,1
4096,2,AB,B,delta,47,37807,1
4096,2,AB,B,delta,48,27632,1
4096,2,AB,B,delta,49,27582,1
4096,2,AB,B,delta,50,29965,1
4096,2,AB,B,delta,51,36985,1
4096,2,AB,B,delta,52,27842,1
4096,2,AB,B,delta,53,38208,1
4096,2,AB,B,delta,54,29044,1
4096,2,AB,B,delta,55,28162,1
4096,2,AB,B,delta,56,29164,1
4096,2,AB,B,delta,57,29245,1
4096,2,AB,B,delta,58,26289,1
4096,2,AB,B,delta,59,58038,1
4096,2,AB,B,delta,60,26901,1
4096,2,AB,B,delta,61,26730,1
4096,2,AB,B,delta,62,28393,1
4096,2,AB,B,delta,63,26520,1
4096,2,AB,B,delta,64,24447,1
4096,2,AB,B,delta,65,36976,1
4096,2,AB,B,delta,66,26680,1
4096,2,AB,B,delta,67,25789,1
4096,2,AB,B,delta,68,26110,1
4096,2,AB,B,delta,69,27101,1
4096,2,AB,B,delta,70,26420,1
4096,2,AB,B,delta,71,36525,1
4096,2,AB,B,delta,72,27572,1
4096,2,AB,B,delta,73,27681,1
4096,2,AB,B,delta,74,26681,1
4096,2,AB,B,delta,75,28092,1
4096,2,AB,B,delta,76,25268,1
4096,2,AB,B,delta,77,39309,1
4096,2,AB,B,delta,78,25879,1
4096,2,AB,B,delta,79,31387,1
4096,2,AB,B,delta,80,55403,1
4096,2,AB,B,filter,0,445112,0
4096,2,AB,B,filter,1,490550,0
4096,2,AB,B,filter,2,476529,1
4096,2,AB,B,filter,3,384210,1
4096,2,AB,B,filter,4,490810,1
4096,2,AB,B,filter,5,492943,1
4096,2,AB,B,filter,6,415317,1
4096,2,AB,B,filter,7,415437,1
4096,2,AB,B,history,0,977875,1
4096,2,AB,B,history_point,0,454466,1
4096,2,AB,B,insert,0,1293461,0
4096,2,AB,B,insert,1,1382396,0
4096,2,AB,B,insert,2,1301584,1
4096,2,AB,B,insert,3,1462296,1
4096,2,AB,B,insert,4,1247893,1
4096,2,AB,B,insert,5,1247832,1
4096,2,AB,B,insert,6,1176946,1
4096,2,AB,B,insert,7,1129785,1
4096,2,AB,B,inverse,0,1284067,0
4096,2,AB,B,inverse,1,1252910,0
4096,2,AB,B,inverse,2,1137897,1
4096,2,AB,B,inverse,3,1258298,1
4096,2,AB,B,inverse,4,1217798,1
4096,2,AB,B,inverse,5,1121472,1
4096,2,AB,B,inverse,6,1377368,1
4096,2,AB,B,inverse,7,1260202,1
4096,2,AB,B,mixed,0,1315074,0
4096,2,AB,B,mixed,1,1822930,0
4096,2,AB,B,mixed,2,1431120,1
4096,2,AB,B,mixed,3,1430328,1
4096,2,AB,B,mixed,4,1353462,1
4096,2,AB,B,mixed,5,1549918,1
4096,2,AB,B,mixed,6,1607535,1
4096,2,AB,B,mixed,7,1607065,1
4096,2,AB,B,point,0,33030,0
4096,2,AB,B,point,1,38218,0
4096,2,AB,B,point,2,26921,1
4096,2,AB,B,point,3,27251,1
4096,2,AB,B,point,4,34271,1
4096,2,AB,B,point,5,20190,1
4096,2,AB,B,point,6,24998,1
4096,2,AB,B,point,7,23295,1
4096,2,AB,B,redo,0,1776981,0
4096,2,AB,B,redo,1,1359081,0
4096,2,AB,B,redo,2,1588427,1
4096,2,AB,B,redo,3,1524830,1
4096,2,AB,B,redo,4,1367683,1
4096,2,AB,B,redo,5,1433032,1
4096,2,AB,B,redo,6,1243787,1
4096,2,AB,B,redo,7,1993818,1
4096,2,AB,B,reopen,0,33072468,1
4096,2,AB,B,retry,0,47962,0
4096,2,AB,B,retry,1,27171,0
4096,2,AB,B,retry,2,29525,1
4096,2,AB,B,retry,3,28874,1
4096,2,AB,B,retry,4,27392,1
4096,2,AB,B,retry,5,25819,1
4096,2,AB,B,retry,6,26179,1
4096,2,AB,B,retry,7,26119,1
4096,2,AB,B,seed,0,101866703,1
4096,2,AB,B,top,0,391761,0
4096,2,AB,B,top,1,508907,0
4096,2,AB,B,top,2,318501,1
4096,2,AB,B,top,3,302546,1
4096,2,AB,B,top,4,318891,1
4096,2,AB,B,top,5,309387,1
4096,2,AB,B,top,6,333593,1
4096,2,AB,B,top,7,301295,1
4096,2,AB,B,update,0,1473504,0
4096,2,AB,B,update,1,1429086,0
4096,2,AB,B,update,2,1354263,1
4096,2,AB,B,update,3,1368775,1
4096,2,AB,B,update,4,1313502,1
4096,2,AB,B,update,5,1140802,1
4096,2,AB,B,update,6,1067060,1
4096,2,AB,B,update,7,1188624,1
4096,2,AB,B,watch_init,0,2306690,1
4096,3,BA,B,delete,0,1302966,0
4096,3,BA,B,delete,1,1364789,0
4096,3,BA,B,delete,2,1165468,1
4096,3,BA,B,delete,3,1330958,1
4096,3,BA,B,delete,4,1076033,1
4096,3,BA,B,delete,5,1064316,1
4096,3,BA,B,delete,6,1154622,1
4096,3,BA,B,delete,7,1370047,1
4096,3,BA,B,delta,33,46400,0
4096,3,BA,B,delta,34,28613,0
4096,3,BA,B,delta,35,36546,0
4096,3,BA,B,delta,36,28042,0
4096,3,BA,B,delta,37,36205,0
4096,3,BA,B,delta,38,35844,0
4096,3,BA,B,delta,39,35283,0
4096,3,BA,B,delta,40,32569,0
4096,3,BA,B,delta,41,44768,0
4096,3,BA,B,delta,42,34202,0
4096,3,BA,B,delta,43,35283,0
4096,3,BA,B,delta,44,38118,0
4096,3,BA,B,delta,45,37667,1
4096,3,BA,B,delta,46,31658,1
4096,3,BA,B,delta,47,50577,1
4096,3,BA,B,delta,48,33310,1
4096,3,BA,B,delta,49,35954,1
4096,3,BA,B,delta,50,34953,1
4096,3,BA,B,delta,51,36365,1
4096,3,BA,B,delta,52,30166,1
4096,3,BA,B,delta,53,47953,1
4096,3,BA,B,delta,54,35033,1
4096,3,BA,B,delta,55,32579,1
4096,3,BA,B,delta,56,33741,1
4096,3,BA,B,delta,57,30887,1
4096,3,BA,B,delta,58,29134,1
4096,3,BA,B,delta,59,40582,1
4096,3,BA,B,delta,60,30967,1
4096,3,BA,B,delta,61,29955,1
4096,3,BA,B,delta,62,32769,1
4096,3,BA,B,delta,63,29745,1
4096,3,BA,B,delta,64,27572,1
4096,3,BA,B,delta,65,38919,1
4096,3,BA,B,delta,66,60352,1
4096,3,BA,B,delta,67,49014,1
4096,3,BA,B,delta,68,30726,1
4096,3,BA,B,delta,69,28643,1
4096,3,BA,B,delta,70,28393,1
4096,3,BA,B,delta,71,39720,1
4096,3,BA,B,delta,72,30156,1
4096,3,BA,B,delta,73,30186,1
4096,3,BA,B,delta,74,31318,1
4096,3,BA,B,delta,75,31187,1
4096,3,BA,B,delta,76,27482,1
4096,3,BA,B,delta,77,39289,1
4096,3,BA,B,delta,78,29764,1
4096,3,BA,B,delta,79,31027,1
4096,3,BA,B,delta,80,32669,1
4096,3,BA,B,filter,0,440324,0
4096,3,BA,B,filter,1,500946,0
4096,3,BA,B,filter,2,533085,1
4096,3,BA,B,filter,3,541227,1
4096,3,BA,B,filter,4,494085,1
4096,3,BA,B,filter,5,471311,1
4096,3,BA,B,filter,6,418882,1
4096,3,BA,B,filter,7,409147,1
4096,3,BA,B,history,0,868951,1
4096,3,BA,B,history_point,0,297108,1
4096,3,BA,B,insert,0,1525131,0
4096,3,BA,B,insert,1,1367693,0
4096,3,BA,B,insert,2,1302536,1
4096,3,BA,B,insert,3,1327723,1
4096,3,BA,B,insert,4,1235985,1
4096,3,BA,B,insert,5,1076685,1
4096,3,BA,B,insert,6,1187271,1
4096,3,BA,B,insert,7,1177647,1
4096,3,BA,B,inverse,0,1652679,0
4096,3,BA,B,inverse,1,1565161,0
4096,3,BA,B,inverse,2,1859666,1
4096,3,BA,B,inverse,3,1418590,1
4096,3,BA,B,inverse,4,1251198,1
4096,3,BA,B,inverse,5,1158828,1
4096,3,BA,B,inverse,6,1131367,1
4096,3,BA,B,inverse,7,1341344,1
4096,3,BA,B,mixed,0,1623590,0
4096,3,BA,B,mixed,1,1738533,0
4096,3,BA,B,mixed,2,1986607,1
4096,3,BA,B,mixed,3,1717802,1
4096,3,BA,B,mixed,4,1331579,1
4096,3,BA,B,mixed,5,1469538,1
4096,3,BA,B,mixed,6,1432121,1
4096,3,BA,B,mixed,7,1116565,1
4096,3,BA,B,point,0,34482,0
4096,3,BA,B,point,1,37487,0
4096,3,BA,B,point,2,34942,1
4096,3,BA,B,point,3,33090,1
4096,3,BA,B,point,4,26009,1
4096,3,BA,B,point,5,36916,1
4096,3,BA,B,point,6,29014,1
4096,3,BA,B,point,7,30687,1
4096,3,BA,B,redo,0,1312460,0
4096,3,BA,B,redo,1,2131666,0
4096,3,BA,B,redo,2,1431249,1
4096,3,BA,B,redo,3,1443568,1
4096,3,BA,B,redo,4,1199239,1
4096,3,BA,B,redo,5,1352581,1
4096,3,BA,B,redo,6,1270998,1
4096,3,BA,B,redo,7,1328344,1
4096,3,BA,B,reopen,0,30365705,1
4096,3,BA,B,retry,0,26009,0
4096,3,BA,B,retry,1,31057,0
4096,3,BA,B,retry,2,34341,1
4096,3,BA,B,retry,3,30385,1
4096,3,BA,B,retry,4,28332,1
4096,3,BA,B,retry,5,27983,1
4096,3,BA,B,retry,6,27632,1
4096,3,BA,B,retry,7,25769,1
4096,3,BA,B,seed,0,110581582,1
4096,3,BA,B,top,0,295776,0
4096,3,BA,B,top,1,362146,0
4096,3,BA,B,top,2,331981,1
4096,3,BA,B,top,3,361316,1
4096,3,BA,B,top,4,350168,1
4096,3,BA,B,top,5,300303,1
4096,3,BA,B,top,6,330819,1
4096,3,BA,B,top,7,317279,1
4096,3,BA,B,update,0,1370678,0
4096,3,BA,B,update,1,1238369,0
4096,3,BA,B,update,2,1140711,1
4096,3,BA,B,update,3,1139118,1
4096,3,BA,B,update,4,1237617,1
4096,3,BA,B,update,5,1133741,1
4096,3,BA,B,update,6,1208834,1
4096,3,BA,B,update,7,1080780,1
4096,3,BA,B,watch_init,0,2239359,1
4096,3,BA,A,delete,0,1069383,0
4096,3,BA,A,delete,1,1305219,0
4096,3,BA,A,delete,2,2232643,1
4096,3,BA,A,delete,3,1513965,1
4096,3,BA,A,delete,4,1168843,1
4096,3,BA,A,delete,5,968952,1
4096,3,BA,A,delete,6,968021,1
4096,3,BA,A,delete,7,966788,1
4096,3,BA,A,delta,33,51888,0
4096,3,BA,A,delta,34,31728,0
4096,3,BA,A,delta,35,44978,0
4096,3,BA,A,delta,36,32569,0
4096,3,BA,A,delta,37,34652,0
4096,3,BA,A,delta,38,64027,0
4096,3,BA,A,delta,39,47291,0
4096,3,BA,A,delta,40,38798,0
4096,3,BA,A,delta,41,53951,0
4096,3,BA,A,delta,42,35794,0
4096,3,BA,A,delta,43,35583,0
4096,3,BA,A,delta,44,34322,0
4096,3,BA,A,delta,45,35444,1
4096,3,BA,A,delta,46,37386,1
4096,3,BA,A,delta,47,76014,1
4096,3,BA,A,delta,48,89014,1
4096,3,BA,A,delta,49,67251,1
4096,3,BA,A,delta,50,40842,1
4096,3,BA,A,delta,51,38388,1
4096,3,BA,A,delta,52,41182,1
4096,3,BA,A,delta,53,44888,1
4096,3,BA,A,delta,54,35253,1
4096,3,BA,A,delta,55,28352,1
4096,3,BA,A,delta,56,26230,1
4096,3,BA,A,delta,57,26851,1
4096,3,BA,A,delta,58,25048,1
4096,3,BA,A,delta,59,33200,1
4096,3,BA,A,delta,60,24577,1
4096,3,BA,A,delta,61,26360,1
4096,3,BA,A,delta,62,24927,1
4096,3,BA,A,delta,63,24947,1
4096,3,BA,A,delta,64,50316,1
4096,3,BA,A,delta,65,31798,1
4096,3,BA,A,delta,66,24407,1
4096,3,BA,A,delta,67,25999,1
4096,3,BA,A,delta,68,26520,1
4096,3,BA,A,delta,69,25639,1
4096,3,BA,A,delta,70,24217,1
4096,3,BA,A,delta,71,104868,1
4096,3,BA,A,delta,72,150937,1
4096,3,BA,A,delta,73,25288,1
4096,3,BA,A,delta,74,25919,1
4096,3,BA,A,delta,75,26099,1
4096,3,BA,A,delta,76,25048,1
4096,3,BA,A,delta,77,31558,1
4096,3,BA,A,delta,78,24527,1
4096,3,BA,A,delta,79,24807,1
4096,3,BA,A,delta,80,24106,1
4096,3,BA,A,filter,0,415277,0
4096,3,BA,A,filter,1,616500,0
4096,3,BA,A,filter,2,487476,1
4096,3,BA,A,filter,3,693536,1
4096,3,BA,A,filter,4,442437,1
4096,3,BA,A,filter,5,516760,1
4096,3,BA,A,filter,6,398842,1
4096,3,BA,A,filter,7,466014,1
4096,3,BA,A,history,0,1581686,1
4096,3,BA,A,history_point,0,266762,1
4096,3,BA,A,insert,0,1545943,0
4096,3,BA,A,insert,1,1867257,0
4096,3,BA,A,insert,2,1586754,1
4096,3,BA,A,insert,3,2073368,1
4096,3,BA,A,insert,4,1082253,1
4096,3,BA,A,insert,5,992498,1
4096,3,BA,A,insert,6,1457900,1
4096,3,BA,A,insert,7,1239560,1
4096,3,BA,A,inverse,0,1812835,0
4096,3,BA,A,inverse,1,1304909,0
4096,3,BA,A,inverse,2,1773276,1
4096,3,BA,A,inverse,3,1259751,1
4096,3,BA,A,inverse,4,1175213,1
4096,3,BA,A,inverse,5,1512492,1
4096,3,BA,A,inverse,6,1075523,1
4096,3,BA,A,inverse,7,1087230,1
4096,3,BA,A,mixed,0,1276316,0
4096,3,BA,A,mixed,1,1341524,0
4096,3,BA,A,mixed,2,2221568,1
4096,3,BA,A,mixed,3,4434200,1
4096,3,BA,A,mixed,4,1120551,1
4096,3,BA,A,mixed,5,1173641,1
4096,3,BA,A,mixed,6,1046710,1
4096,3,BA,A,mixed,7,1075542,1
4096,3,BA,A,point,0,35013,0
4096,3,BA,A,point,1,53481,0
4096,3,BA,A,point,2,38798,1
4096,3,BA,A,point,3,46781,1
4096,3,BA,A,point,4,33690,1
4096,3,BA,A,point,5,23876,1
4096,3,BA,A,point,6,24537,1
4096,3,BA,A,point,7,26209,1
4096,3,BA,A,redo,0,2917868,0
4096,3,BA,A,redo,1,1270987,0
4096,3,BA,A,redo,2,2173550,1
4096,3,BA,A,redo,3,1365550,1
4096,3,BA,A,redo,4,1004075,1
4096,3,BA,A,redo,5,1170365,1
4096,3,BA,A,redo,6,1284358,1
4096,3,BA,A,redo,7,968741,1
4096,3,BA,A,reopen,0,33713766,1
4096,3,BA,A,retry,0,35073,0
4096,3,BA,A,retry,1,36245,0
4096,3,BA,A,retry,2,44517,1
4096,3,BA,A,retry,3,38128,1
4096,3,BA,A,retry,4,26480,1
4096,3,BA,A,retry,5,98108,1
4096,3,BA,A,retry,6,24878,1
4096,3,BA,A,retry,7,24937,1
4096,3,BA,A,seed,0,105436293,1
4096,3,BA,A,top,0,348286,0
4096,3,BA,A,top,1,366263,0
4096,3,BA,A,top,2,627627,1
4096,3,BA,A,top,3,360624,1
4096,3,BA,A,top,4,608809,1
4096,3,BA,A,top,5,309367,1
4096,3,BA,A,top,6,304340,1
4096,3,BA,A,top,7,340894,1
4096,3,BA,A,update,0,1340352,0
4096,3,BA,A,update,1,1342635,0
4096,3,BA,A,update,2,2939039,1
4096,3,BA,A,update,3,1882830,1
4096,3,BA,A,update,4,1228994,1
4096,3,BA,A,update,5,943954,1
4096,3,BA,A,update,6,940779,1
4096,3,BA,A,update,7,993199,1
4096,3,BA,A,watch_init,0,2352469,1
```
### c1705-previous/gamma
```csv
run,op,cycle,ns
n4096-p0-cfmd,seed,-1,60044984
n4096-p0-cfmd,join,0,4018683
n4096-p0-cfmd,anti,0,1710631
n4096-p0-cfmd,mixed,0,1471450
n4096-p0-cfmd,join,1,3593312
n4096-p0-cfmd,anti,1,1594626
n4096-p0-cfmd,mixed,1,1448906
n4096-p0-cfmd,join,2,3545730
n4096-p0-cfmd,anti,2,1671902
n4096-p0-cfmd,mixed,2,1192669
n4096-p0-cfmd,join,3,3561093
n4096-p0-cfmd,anti,3,1925615
n4096-p0-cfmd,mixed,3,1641196
n4096-p0-cfmd,join,4,3741465
n4096-p0-cfmd,anti,4,2064435
n4096-p0-cfmd,mixed,4,1385991
n4096-p0-cfmd,join,5,4078142
n4096-p0-cfmd,anti,5,1578301
n4096-p0-cfmd,mixed,5,1277919
n4096-p0-cfmd,join,6,3451908
n4096-p0-cfmd,anti,6,1763591
n4096-p0-cfmd,mixed,6,1337348
n4096-p0-cfmd,join,7,3539129
n4096-p0-cfmd,anti,7,1994149
n4096-p0-cfmd,mixed,7,1719084
n4096-p0-cfmd,reopen,-1,22932721
n4096-p0-cfmd,left,-1,613936
n4096-p0-cfmd,right,-1,215586
n4096-p0-cfmd,final_join,-1,3517818
n4096-p0-cfmd,final_anti,-1,1702518
n4096-p0-cfmd,history_admit,-1,101773
n4096-p0-cfmd,history_left,-1,691974
n4096-p0-cfmd,history_right,-1,258480
n4096-p0-cfmd,history_join,-1,3548945
n4096-p0-cfmd,history_anti,-1,1652133
n4096-p0-cfmd,receipts,-1,33009
n4096-p0-sqlite,seed,-1,79552887
n4096-p0-sqlite,join,0,9351950
n4096-p0-sqlite,anti,0,1634016
n4096-p0-sqlite,mixed,0,1295935
n4096-p0-sqlite,join,1,3535975
n4096-p0-sqlite,anti,1,1584020
n4096-p0-sqlite,mixed,1,1256717
n4096-p0-sqlite,join,2,3639982
n4096-p0-sqlite,anti,2,1772234
n4096-p0-sqlite,mixed,2,1230957
n4096-p0-sqlite,join,3,3373440
n4096-p0-sqlite,anti,3,1559112
n4096-p0-sqlite,mixed,3,1204718
n4096-p0-sqlite,join,4,3951813
n4096-p0-sqlite,anti,4,1897583
n4096-p0-sqlite,mixed,4,1133540
n4096-p0-sqlite,join,5,3910660
n4096-p0-sqlite,anti,5,1892726
n4096-p0-sqlite,mixed,5,1149865
n4096-p0-sqlite,join,6,3838421
n4096-p0-sqlite,anti,6,1759915
n4096-p0-sqlite,mixed,6,1337257
n4096-p0-sqlite,join,7,3634003
n4096-p0-sqlite,anti,7,1908549
n4096-p0-sqlite,mixed,7,1160991
n4096-p0-sqlite,reopen,-1,22402319
n4096-p0-sqlite,left,-1,593385
n4096-p0-sqlite,right,-1,222255
n4096-p0-sqlite,final_join,-1,3928207
n4096-p0-sqlite,final_anti,-1,1674686
n4096-p0-sqlite,history_admit,-1,151820
n4096-p0-sqlite,history_left,-1,840188
n4096-p0-sqlite,history_right,-1,351310
n4096-p0-sqlite,history_join,-1,4135049
n4096-p0-sqlite,history_anti,-1,2208122
n4096-p0-sqlite,receipts,-1,37546
n4096-p1-cfmd,seed,-1,65749535
n4096-p1-cfmd,join,0,5648583
n4096-p1-cfmd,anti,0,1782029
n4096-p1-cfmd,mixed,0,1755148
n4096-p1-cfmd,join,1,3898873
n4096-p1-cfmd,anti,1,1634706
n4096-p1-cfmd,mixed,1,1346742
n4096-p1-cfmd,join,2,3648215
n4096-p1-cfmd,anti,2,1564360
n4096-p1-cfmd,mixed,2,1185299
n4096-p1-cfmd,join,3,3541183
n4096-p1-cfmd,anti,3,1617820
n4096-p1-cfmd,mixed,3,1492842
n4096-p1-cfmd,join,4,3766603
n4096-p1-cfmd,anti,4,1577500
n4096-p1-cfmd,mixed,4,1148844
n4096-p1-cfmd,join,5,3374982
n4096-p1-cfmd,anti,5,1590950
n4096-p1-cfmd,mixed,5,1211958
n4096-p1-cfmd,join,6,3789157
n4096-p1-cfmd,anti,6,1610280
n4096-p1-cfmd,mixed,6,1448276
n4096-p1-cfmd,join,7,3472248
n4096-p1-cfmd,anti,7,1611200
n4096-p1-cfmd,mixed,7,1210927
n4096-p1-cfmd,reopen,-1,21166896
n4096-p1-cfmd,left,-1,586184
n4096-p1-cfmd,right,-1,226752
n4096-p1-cfmd,final_join,-1,3579491
n4096-p1-cfmd,final_anti,-1,1575828
n4096-p1-cfmd,history_admit,-1,116646
n4096-p1-cfmd,history_left,-1,660046
n4096-p1-cfmd,history_right,-1,252140
n4096-p1-cfmd,history_join,-1,3493982
n4096-p1-cfmd,history_anti,-1,1691972
n4096-p1-cfmd,receipts,-1,27642
n4096-p1-sqlite,seed,-1,83961433
n4096-p1-sqlite,join,0,14776970
n4096-p1-sqlite,anti,0,3711535
n4096-p1-sqlite,mixed,0,2527814
n4096-p1-sqlite,join,1,5125512
n4096-p1-sqlite,anti,1,2509716
n4096-p1-sqlite,mixed,1,2141651
n4096-p1-sqlite,join,2,5207537
n4096-p1-sqlite,anti,2,2298928
n4096-p1-sqlite,mixed,2,2478279
n4096-p1-sqlite,join,3,5016339
n4096-p1-sqlite,anti,3,2314923
n4096-p1-sqlite,mixed,3,1801328
n4096-p1-sqlite,join,4,5068527
n4096-p1-sqlite,anti,4,2333471
n4096-p1-sqlite,mixed,4,1600084
n4096-p1-sqlite,join,5,4756096
n4096-p1-sqlite,anti,5,2334562
n4096-p1-sqlite,mixed,5,1572072
n4096-p1-sqlite,join,6,5207167
n4096-p1-sqlite,anti,6,2419260
n4096-p1-sqlite,mixed,6,1756239
n4096-p1-sqlite,join,7,4984580
n4096-p1-sqlite,anti,7,2328884
n4096-p1-sqlite,mixed,7,3646712
n4096-p1-sqlite,reopen,-1,30612707
n4096-p1-sqlite,left,-1,871044
n4096-p1-sqlite,right,-1,326263
n4096-p1-sqlite,final_join,-1,4956298
n4096-p1-sqlite,final_anti,-1,2270246
n4096-p1-sqlite,history_admit,-1,195826
n4096-p1-sqlite,history_left,-1,977575
n4096-p1-sqlite,history_right,-1,360004
n4096-p1-sqlite,history_join,-1,5530024
n4096-p1-sqlite,history_anti,-1,2486882
n4096-p1-sqlite,receipts,-1,52079
n4096-p2-cfmd,seed,-1,57293106
n4096-p2-cfmd,join,0,4381390
n4096-p2-cfmd,anti,0,1708668
n4096-p2-cfmd,mixed,0,1279170
n4096-p2-cfmd,join,1,3646692
n4096-p2-cfmd,anti,1,1961269
n4096-p2-cfmd,mixed,1,1441996
n4096-p2-cfmd,join,2,3851741
n4096-p2-cfmd,anti,2,2075701
n4096-p2-cfmd,mixed,2,1512452
n4096-p2-cfmd,join,3,3792452
n4096-p2-cfmd,anti,3,1758533
n4096-p2-cfmd,mixed,3,1251458
n4096-p2-cfmd,join,4,3526510
n4096-p2-cfmd,anti,4,1589498
n4096-p2-cfmd,mixed,4,1143886
n4096-p2-cfmd,join,5,3391787
n4096-p2-cfmd,anti,5,1641176
n4096-p2-cfmd,mixed,5,1134882
n4096-p2-cfmd,join,6,3650277
n4096-p2-cfmd,anti,6,1826525
n4096-p2-cfmd,mixed,6,1170305
n4096-p2-cfmd,join,7,3477837
n4096-p2-cfmd,anti,7,1664331
n4096-p2-cfmd,mixed,7,1073820
n4096-p2-cfmd,reopen,-1,21934223
n4096-p2-cfmd,left,-1,681428
n4096-p2-cfmd,right,-1,221143
n4096-p2-cfmd,final_join,-1,3517847
n4096-p2-cfmd,final_anti,-1,1715238
n4096-p2-cfmd,history_admit,-1,99219
n4096-p2-cfmd,history_left,-1,777533
n4096-p2-cfmd,history_right,-1,248735
n4096-p2-cfmd,history_join,-1,3615455
n4096-p2-cfmd,history_anti,-1,1633754
n4096-p2-cfmd,receipts,-1,29034
n4096-p2-sqlite,seed,-1,60881877
n4096-p2-sqlite,join,0,3947025
n4096-p2-sqlite,anti,0,1699414
n4096-p2-sqlite,mixed,0,1342455
n4096-p2-sqlite,join,1,3267900
n4096-p2-sqlite,anti,1,1661908
n4096-p2-sqlite,mixed,1,1234783
n4096-p2-sqlite,join,2,3399459
n4096-p2-sqlite,anti,2,1656619
n4096-p2-sqlite,mixed,2,1116825
n4096-p2-sqlite,join,3,3347921
n4096-p2-sqlite,anti,3,1558071
n4096-p2-sqlite,mixed,3,1145849
n4096-p2-sqlite,join,4,3330935
n4096-p2-sqlite,anti,4,1620806
n4096-p2-sqlite,mixed,4,1389016
n4096-p2-sqlite,join,5,3303433
n4096-p2-sqlite,anti,5,1715729
n4096-p2-sqlite,mixed,5,1186190
n4096-p2-sqlite,join,6,3324896
n4096-p2-sqlite,anti,6,1577461
n4096-p2-sqlite,mixed,6,1203236
n4096-p2-sqlite,join,7,3221921
n4096-p2-sqlite,anti,7,1533885
n4096-p2-sqlite,mixed,7,1115092
n4096-p2-sqlite,reopen,-1,23037919
n4096-p2-sqlite,left,-1,600746
n4096-p2-sqlite,right,-1,212171
n4096-p2-sqlite,final_join,-1,3342082
n4096-p2-sqlite,final_anti,-1,1558191
n4096-p2-sqlite,history_admit,-1,120281
n4096-p2-sqlite,history_left,-1,690862
n4096-p2-sqlite,history_right,-1,266522
n4096-p2-sqlite,history_join,-1,3450205
n4096-p2-sqlite,history_anti,-1,1847758
n4096-p2-sqlite,receipts,-1,38468
n4096-p3-cfmd,seed,-1,63081795
n4096-p3-cfmd,join,0,5528110
n4096-p3-cfmd,anti,0,1652313
n4096-p3-cfmd,mixed,0,1287462
n4096-p3-cfmd,join,1,3734324
n4096-p3-cfmd,anti,1,1750240
n4096-p3-cfmd,mixed,1,1040059
n4096-p3-cfmd,join,2,3670649
n4096-p3-cfmd,anti,2,1576840
n4096-p3-cfmd,mixed,2,1112639
n4096-p3-cfmd,join,3,3709016
n4096-p3-cfmd,anti,3,1589789
n4096-p3-cfmd,mixed,3,1119850
n4096-p3-cfmd,join,4,3746092
n4096-p3-cfmd,anti,4,1562257
n4096-p3-cfmd,mixed,4,1216566
n4096-p3-cfmd,join,5,3699902
n4096-p3-cfmd,anti,5,1586443
n4096-p3-cfmd,mixed,5,1031056
n4096-p3-cfmd,join,6,3794776
n4096-p3-cfmd,anti,6,2344187
n4096-p3-cfmd,mixed,6,1776310
n4096-p3-cfmd,join,7,4327740
n4096-p3-cfmd,anti,7,1968169
n4096-p3-cfmd,mixed,7,1263926
n4096-p3-cfmd,reopen,-1,22912730
n4096-p3-cfmd,left,-1,615679
n4096-p3-cfmd,right,-1,253853
n4096-p3-cfmd,final_join,-1,4066045
n4096-p3-cfmd,final_anti,-1,1623540
n4096-p3-cfmd,history_admit,-1,109925
n4096-p3-cfmd,history_left,-1,693476
n4096-p3-cfmd,history_right,-1,278360
n4096-p3-cfmd,history_join,-1,3695415
n4096-p3-cfmd,history_anti,-1,1714747
n4096-p3-cfmd,receipts,-1,37266
n4096-p3-sqlite,seed,-1,58376016
n4096-p3-sqlite,join,0,4067087
n4096-p3-sqlite,anti,0,1631993
n4096-p3-sqlite,mixed,0,1299450
n4096-p3-sqlite,join,1,3584688
n4096-p3-sqlite,anti,1,1563369
n4096-p3-sqlite,mixed,1,1065838
n4096-p3-sqlite,join,2,3616727
n4096-p3-sqlite,anti,2,1584390
n4096-p3-sqlite,mixed,2,1043665
n4096-p3-sqlite,join,3,3524978
n4096-p3-sqlite,anti,3,1575127
n4096-p3-sqlite,mixed,3,1274723
n4096-p3-sqlite,join,4,3718961
n4096-p3-sqlite,anti,4,1592553
n4096-p3-sqlite,mixed,4,1356046
n4096-p3-sqlite,join,5,3476084
n4096-p3-sqlite,anti,5,1634046
n4096-p3-sqlite,mixed,5,1188464
n4096-p3-sqlite,join,6,3576757
n4096-p3-sqlite,anti,6,1610059
n4096-p3-sqlite,mixed,6,1266180
n4096-p3-sqlite,join,7,3418037
n4096-p3-sqlite,anti,7,1560415
n4096-p3-sqlite,mixed,7,1260442
n4096-p3-sqlite,reopen,-1,23428609
n4096-p3-sqlite,left,-1,577501
n4096-p3-sqlite,right,-1,267875
n4096-p3-sqlite,final_join,-1,3705451
n4096-p3-sqlite,final_anti,-1,2110163
n4096-p3-sqlite,history_admit,-1,174053
n4096-p3-sqlite,history_left,-1,1052528
n4096-p3-sqlite,history_right,-1,407345
n4096-p3-sqlite,history_join,-1,4085774
n4096-p3-sqlite,history_anti,-1,1879907
n4096-p3-sqlite,receipts,-1,51618
```
### c1704-sqlite/scalar
SHA256 e09adc1a31534b6402af7156f070ab13fec7f49df57bbba9a855cfda9895bfdd
```csv
n,pair,order,engine,op,cycle,ns,included
4096,0,AB,A,delete,0,1151427,0
4096,0,AB,A,delete,1,1256446,0
4096,0,AB,A,delete,2,1377027,1
4096,0,AB,A,delete,3,1067871,1
4096,0,AB,A,delete,4,1281193,1
4096,0,AB,A,delete,5,1032919,1
4096,0,AB,A,delete,6,1457839,1
4096,0,AB,A,delete,7,1351909,1
4096,0,AB,A,delta,33,102034,0
4096,0,AB,A,delta,34,26039,0
4096,0,AB,A,delta,35,36414,0
4096,0,AB,A,delta,36,27781,0
4096,0,AB,A,delta,37,27201,0
4096,0,AB,A,delta,38,27842,0
4096,0,AB,A,delta,39,27121,0
4096,0,AB,A,delta,40,23646,0
4096,0,AB,A,delta,41,36114,0
4096,0,AB,A,delta,42,25990,0
4096,0,AB,A,delta,43,26210,0
4096,0,AB,A,delta,44,27312,0
4096,0,AB,A,delta,45,26691,1
4096,0,AB,A,delta,46,24487,1
4096,0,AB,A,delta,47,34863,1
4096,0,AB,A,delta,48,25869,1
4096,0,AB,A,delta,49,27591,1
4096,0,AB,A,delta,50,28233,1
4096,0,AB,A,delta,51,28302,1
4096,0,AB,A,delta,52,24086,1
4096,0,AB,A,delta,53,34302,1
4096,0,AB,A,delta,54,26790,1
4096,0,AB,A,delta,55,27081,1
4096,0,AB,A,delta,56,27421,1
4096,0,AB,A,delta,57,27962,1
4096,0,AB,A,delta,58,24347,1
4096,0,AB,A,delta,59,33160,1
4096,0,AB,A,delta,60,26310,1
4096,0,AB,A,delta,61,26761,1
4096,0,AB,A,delta,62,27111,1
4096,0,AB,A,delta,63,26931,1
4096,0,AB,A,delta,64,27311,1
4096,0,AB,A,delta,65,39350,1
4096,0,AB,A,delta,66,28973,1
4096,0,AB,A,delta,67,29704,1
4096,0,AB,A,delta,68,29794,1
4096,0,AB,A,delta,69,29214,1
4096,0,AB,A,delta,70,32619,1
4096,0,AB,A,delta,71,41953,1
4096,0,AB,A,delta,72,34893,1
4096,0,AB,A,delta,73,34292,1
4096,0,AB,A,delta,74,34733,1
4096,0,AB,A,delta,75,31958,1
4096,0,AB,A,delta,76,30406,1
4096,0,AB,A,delta,77,43566,1
4096,0,AB,A,delta,78,31268,1
4096,0,AB,A,delta,79,28163,1
4096,0,AB,A,delta,80,27001,1
4096,0,AB,A,filter,0,367945,0
4096,0,AB,A,filter,1,372912,0
4096,0,AB,A,filter,2,349217,1
4096,0,AB,A,filter,3,407294,1
4096,0,AB,A,filter,4,347354,1
4096,0,AB,A,filter,5,359111,1
4096,0,AB,A,filter,6,361906,1
4096,0,AB,A,filter,7,361625,1
4096,0,AB,A,history,0,792806,1
4096,0,AB,A,history_point,0,273262,1
4096,0,AB,A,insert,0,1432962,0
4096,0,AB,A,insert,1,1122584,0
4096,0,AB,A,insert,2,1135062,1
4096,0,AB,A,insert,3,1342905,1
4096,0,AB,A,insert,4,1205639,1
4096,0,AB,A,insert,5,1347894,1
4096,0,AB,A,insert,6,1299440,1
4096,0,AB,A,insert,7,1441184,1
4096,0,AB,A,inverse,0,1286260,0
4096,0,AB,A,inverse,1,1167251,0
4096,0,AB,A,inverse,2,1280733,1
4096,0,AB,A,inverse,3,1154522,1
4096,0,AB,A,inverse,4,1365921,1
4096,0,AB,A,inverse,5,1139249,1
4096,0,AB,A,inverse,6,1548566,1
4096,0,AB,A,inverse,7,1645162,1
4096,0,AB,A,mixed,0,1292039,0
4096,0,AB,A,mixed,1,1277608,0
4096,0,AB,A,mixed,2,1487554,1
4096,0,AB,A,mixed,3,1082844,1
4096,0,AB,A,mixed,4,1735629,1
4096,0,AB,A,mixed,5,1320793,1
4096,0,AB,A,mixed,6,1548106,1
4096,0,AB,A,mixed,7,1475586,1
4096,0,AB,A,point,0,40531,0
4096,0,AB,A,point,1,25268,0
4096,0,AB,A,point,2,24076,1
4096,0,AB,A,point,3,24016,1
4096,0,AB,A,point,4,20180,1
4096,0,AB,A,point,5,28573,1
4096,0,AB,A,point,6,31507,1
4096,0,AB,A,point,7,33341,1
4096,0,AB,A,redo,0,1185759,0
4096,0,AB,A,redo,1,1125929,0
4096,0,AB,A,redo,2,1230456,1
4096,0,AB,A,redo,3,1334923,1
4096,0,AB,A,redo,4,1275635,1
4096,0,AB,A,redo,5,1362605,1
4096,0,AB,A,redo,6,1683570,1
4096,0,AB,A,redo,7,1390117,1
4096,0,AB,A,reopen,0,30780345,1
4096,0,AB,A,retry,0,28653,0
4096,0,AB,A,retry,1,25208,0
4096,0,AB,A,retry,2,24387,1
4096,0,AB,A,retry,3,25359,1
4096,0,AB,A,retry,4,25649,1
4096,0,AB,A,retry,5,29024,1
4096,0,AB,A,retry,6,33090,1
4096,0,AB,A,retry,7,32689,1
4096,0,AB,A,seed,0,111880565,1
4096,0,AB,A,top,0,303779,0
4096,0,AB,A,top,1,305891,0
4096,0,AB,A,top,2,294414,1
4096,0,AB,A,top,3,353844,1
4096,0,AB,A,top,4,290949,1
4096,0,AB,A,top,5,310799,1
4096,0,AB,A,top,6,344981,1
4096,0,AB,A,top,7,337810,1
4096,0,AB,A,update,0,1276226,0
4096,0,AB,A,update,1,1140010,0
4096,0,AB,A,update,2,1070155,1
4096,0,AB,A,update,3,1128863,1
4096,0,AB,A,update,4,1344428,1
4096,0,AB,A,update,5,1180320,1
4096,0,AB,A,update,6,1364528,1
4096,0,AB,A,update,7,1575276,1
4096,0,AB,A,watch_init,0,2427632,1
4096,0,AB,B,delete,0,801660,0
4096,0,AB,B,delete,1,475187,0
4096,0,AB,B,delete,2,629640,1
4096,0,AB,B,delete,3,545883,1
4096,0,AB,B,delete,4,580756,1
4096,0,AB,B,delete,5,514756,1
4096,0,AB,B,delete,6,496389,1
4096,0,AB,B,delete,7,543410,1
4096,0,AB,B,delta,33,28413,0
4096,0,AB,B,delta,34,14491,0
4096,0,AB,B,delta,35,27532,0
4096,0,AB,B,delta,36,23956,0
4096,0,AB,B,delta,37,25348,0
4096,0,AB,B,delta,38,24336,0
4096,0,AB,B,delta,39,24737,0
4096,0,AB,B,delta,40,13550,0
4096,0,AB,B,delta,41,26480,0
4096,0,AB,B,delta,42,66961,0
4096,0,AB,B,delta,43,24437,0
4096,0,AB,B,delta,44,31096,0
4096,0,AB,B,delta,45,28904,1
4096,0,AB,B,delta,46,17526,1
4096,0,AB,B,delta,47,26620,1
4096,0,AB,B,delta,48,25248,1
4096,0,AB,B,delta,49,23266,1
4096,0,AB,B,delta,50,23255,1
4096,0,AB,B,delta,51,24667,1
4096,0,AB,B,delta,52,14011,1
4096,0,AB,B,delta,53,48904,1
4096,0,AB,B,delta,54,23776,1
4096,0,AB,B,delta,55,23766,1
4096,0,AB,B,delta,56,22784,1
4096,0,AB,B,delta,57,24557,1
4096,0,AB,B,delta,58,13381,1
4096,0,AB,B,delta,59,23335,1
4096,0,AB,B,delta,60,24276,1
4096,0,AB,B,delta,61,21433,1
4096,0,AB,B,delta,62,25970,1
4096,0,AB,B,delta,63,23095,1
4096,0,AB,B,delta,64,14081,1
4096,0,AB,B,delta,65,25008,1
4096,0,AB,B,delta,66,23325,1
4096,0,AB,B,delta,67,39971,1
4096,0,AB,B,delta,68,21652,1
4096,0,AB,B,delta,69,114693,1
4096,0,AB,B,delta,70,14091,1
4096,0,AB,B,delta,71,25979,1
4096,0,AB,B,delta,72,22985,1
4096,0,AB,B,delta,73,24737,1
4096,0,AB,B,delta,74,78108,1
4096,0,AB,B,delta,75,27311,1
4096,0,AB,B,delta,76,13480,1
4096,0,AB,B,delta,77,25549,1
4096,0,AB,B,delta,78,24267,1
4096,0,AB,B,delta,79,21573,1
4096,0,AB,B,delta,80,29014,1
4096,0,AB,B,filter,0,136546,0
4096,0,AB,B,filter,1,139911,0
4096,0,AB,B,filter,2,158039,1
4096,0,AB,B,filter,3,134432,1
4096,0,AB,B,filter,4,139080,1
4096,0,AB,B,filter,5,135274,1
4096,0,AB,B,filter,6,139720,1
4096,0,AB,B,filter,7,190678,1
4096,0,AB,B,history,0,901801,1
4096,0,AB,B,history_point,0,17056,1
4096,0,AB,B,insert,0,608748,0
4096,0,AB,B,insert,1,564993,0
4096,0,AB,B,insert,2,602999,1
4096,0,AB,B,insert,3,712305,1
4096,0,AB,B,insert,4,518503,1
4096,0,AB,B,insert,5,526234,1
4096,0,AB,B,insert,6,584461,1
4096,0,AB,B,insert,7,949452,1
4096,0,AB,B,inverse,0,591632,0
4096,0,AB,B,inverse,1,526003,0
4096,0,AB,B,inverse,2,646635,1
4096,0,AB,B,inverse,3,506384,1
4096,0,AB,B,inverse,4,464170,1
4096,0,AB,B,inverse,5,462548,1
4096,0,AB,B,inverse,6,541457,1
4096,0,AB,B,inverse,7,530650,1
4096,0,AB,B,mixed,0,674398,0
4096,0,AB,B,mixed,1,570211,0
4096,0,AB,B,mixed,2,609089,1
4096,0,AB,B,mixed,3,482378,1
4096,0,AB,B,mixed,4,500556,1
4096,0,AB,B,mixed,5,602399,1
4096,0,AB,B,mixed,6,547526,1
4096,0,AB,B,mixed,7,692535,1
4096,0,AB,B,point,0,9214,0
4096,0,AB,B,point,1,5258,0
4096,0,AB,B,point,2,7962,1
4096,0,AB,B,point,3,4987,1
4096,0,AB,B,point,4,4597,1
4096,0,AB,B,point,5,5759,1
4096,0,AB,B,point,6,4597,1
4096,0,AB,B,point,7,8022,1
4096,0,AB,B,redo,0,571672,0
4096,0,AB,B,redo,1,538613,0
4096,0,AB,B,redo,2,545053,1
4096,0,AB,B,redo,3,477440,1
4096,0,AB,B,redo,4,613656,1
4096,0,AB,B,redo,5,556770,1
4096,0,AB,B,redo,6,458521,1
4096,0,AB,B,redo,7,576209,1
4096,0,AB,B,reopen,0,1172279,1
4096,0,AB,B,retry,0,17356,0
4096,0,AB,B,retry,1,16245,0
4096,0,AB,B,retry,2,19660,1
4096,0,AB,B,retry,3,17446,1
4096,0,AB,B,retry,4,16094,1
4096,0,AB,B,retry,5,18318,1
4096,0,AB,B,retry,6,17887,1
4096,0,AB,B,retry,7,16125,1
4096,0,AB,B,seed,0,43745426,1
4096,0,AB,B,top,0,407295,0
4096,0,AB,B,top,1,331129,0
4096,0,AB,B,top,2,329698,1
4096,0,AB,B,top,3,557481,1
4096,0,AB,B,top,4,362557,1
4096,0,AB,B,top,5,348967,1
4096,0,AB,B,top,6,430119,1
4096,0,AB,B,top,7,340064,1
4096,0,AB,B,update,0,640627,0
4096,0,AB,B,update,1,424991,0
4096,0,AB,B,update,2,454086,1
4096,0,AB,B,update,3,630992,1
4096,0,AB,B,update,4,532143,1
4096,0,AB,B,update,5,682700,1
4096,0,AB,B,update,6,617411,1
4096,0,AB,B,update,7,561908,1
4096,0,AB,B,watch_init,0,398371,1
4096,1,BA,B,delete,0,529468,0
4096,1,BA,B,delete,1,501987,0
4096,1,BA,B,delete,2,517350,1
4096,1,BA,B,delete,3,457279,1
4096,1,BA,B,delete,4,456108,1
4096,1,BA,B,delete,5,483490,1
4096,1,BA,B,delete,6,486785,1
4096,1,BA,B,delete,7,712825,1
4096,1,BA,B,delta,33,34081,0
4096,1,BA,B,delta,34,17376,0
4096,1,BA,B,delta,35,29775,0
4096,1,BA,B,delta,36,26710,0
4096,1,BA,B,delta,37,25729,0
4096,1,BA,B,delta,38,28092,0
4096,1,BA,B,delta,39,28072,0
4096,1,BA,B,delta,40,16686,0
4096,1,BA,B,delta,41,28223,0
4096,1,BA,B,delta,42,27000,0
4096,1,BA,B,delta,43,27922,0
4096,1,BA,B,delta,44,27181,0
4096,1,BA,B,delta,45,26981,1
4096,1,BA,B,delta,46,15964,1
4096,1,BA,B,delta,47,28954,1
4096,1,BA,B,delta,48,26570,1
4096,1,BA,B,delta,49,27161,1
4096,1,BA,B,delta,50,25899,1
4096,1,BA,B,delta,51,29574,1
4096,1,BA,B,delta,52,16986,1
4096,1,BA,B,delta,53,30246,1
4096,1,BA,B,delta,54,25909,1
4096,1,BA,B,delta,55,26059,1
4096,1,BA,B,delta,56,25158,1
4096,1,BA,B,delta,57,43897,1
4096,1,BA,B,delta,58,14562,1
4096,1,BA,B,delta,59,29655,1
4096,1,BA,B,delta,60,26290,1
4096,1,BA,B,delta,61,26259,1
4096,1,BA,B,delta,62,26179,1
4096,1,BA,B,delta,63,27321,1
4096,1,BA,B,delta,64,16064,1
4096,1,BA,B,delta,65,28033,1
4096,1,BA,B,delta,66,25709,1
4096,1,BA,B,delta,67,28773,1
4096,1,BA,B,delta,68,25569,1
4096,1,BA,B,delta,69,27071,1
4096,1,BA,B,delta,70,16184,1
4096,1,BA,B,delta,71,29314,1
4096,1,BA,B,delta,72,25889,1
4096,1,BA,B,delta,73,26681,1
4096,1,BA,B,delta,74,24958,1
4096,1,BA,B,delta,75,27862,1
4096,1,BA,B,delta,76,16175,1
4096,1,BA,B,delta,77,28102,1
4096,1,BA,B,delta,78,26631,1
4096,1,BA,B,delta,79,26180,1
4096,1,BA,B,delta,80,26820,1
4096,1,BA,B,filter,0,138599,0
4096,1,BA,B,filter,1,155845,0
4096,1,BA,B,filter,2,153572,1
4096,1,BA,B,filter,3,183327,1
4096,1,BA,B,filter,4,239331,1
4096,1,BA,B,filter,5,207934,1
4096,1,BA,B,filter,6,209446,1
4096,1,BA,B,filter,7,152821,1
4096,1,BA,B,history,0,781408,1
4096,1,BA,B,history_point,0,16635,1
4096,1,BA,B,insert,0,601598,0
4096,1,BA,B,insert,1,515838,0
4096,1,BA,B,insert,2,517651,1
4096,1,BA,B,insert,3,582909,1
4096,1,BA,B,insert,4,506815,1
4096,1,BA,B,insert,5,538082,1
4096,1,BA,B,insert,6,505883,1
4096,1,BA,B,insert,7,522739,1
4096,1,BA,B,inverse,0,479293,0
4096,1,BA,B,inverse,1,535618,0
4096,1,BA,B,inverse,2,514216,1
4096,1,BA,B,inverse,3,518101,1
4096,1,BA,B,inverse,4,530680,1
4096,1,BA,B,inverse,5,633756,1
4096,1,BA,B,inverse,6,463429,1
4096,1,BA,B,inverse,7,498482,1
4096,1,BA,B,mixed,0,498401,0
4096,1,BA,B,mixed,1,554236,0
4096,1,BA,B,mixed,2,539745,1
4096,1,BA,B,mixed,3,554907,1
4096,1,BA,B,mixed,4,577431,1
4096,1,BA,B,mixed,5,526144,1
4096,1,BA,B,mixed,6,509349,1
4096,1,BA,B,mixed,7,507275,1
4096,1,BA,B,point,0,12208,0
4096,1,BA,B,point,1,6470,0
4096,1,BA,B,point,2,6429,1
4096,1,BA,B,point,3,5888,1
4096,1,BA,B,point,4,5939,1
4096,1,BA,B,point,5,5789,1
4096,1,BA,B,point,6,6049,1
4096,1,BA,B,point,7,5778,1
4096,1,BA,B,redo,0,528648,0
4096,1,BA,B,redo,1,543510,0
4096,1,BA,B,redo,2,461456,1
4096,1,BA,B,redo,3,451691,1
4096,1,BA,B,redo,4,454646,1
4096,1,BA,B,redo,5,477240,1
4096,1,BA,B,redo,6,526495,1
4096,1,BA,B,redo,7,523049,1
4096,1,BA,B,reopen,0,1269235,1
4096,1,BA,B,retry,0,19770,0
4096,1,BA,B,retry,1,18678,0
4096,1,BA,B,retry,2,18518,1
4096,1,BA,B,retry,3,20090,1
4096,1,BA,B,retry,4,19069,1
4096,1,BA,B,retry,5,18127,1
4096,1,BA,B,retry,6,19259,1
4096,1,BA,B,retry,7,19469,1
4096,1,BA,B,seed,0,43935842,1
4096,1,BA,B,top,0,344219,0
4096,1,BA,B,top,1,333343,0
4096,1,BA,B,top,2,324219,1
4096,1,BA,B,top,3,326984,1
4096,1,BA,B,top,4,336167,1
4096,1,BA,B,top,5,337980,1
4096,1,BA,B,top,6,333233,1
4096,1,BA,B,top,7,378080,1
4096,1,BA,B,update,0,627827,0
4096,1,BA,B,update,1,459172,0
4096,1,BA,B,update,2,457169,1
4096,1,BA,B,update,3,600967,1
4096,1,BA,B,update,4,714427,1
4096,1,BA,B,update,5,504011,1
4096,1,BA,B,update,6,573846,1
4096,1,BA,B,update,7,499654,1
4096,1,BA,B,watch_init,0,487175,1
4096,1,BA,A,delete,0,1412200,0
4096,1,BA,A,delete,1,1173731,0
4096,1,BA,A,delete,2,1138317,1
4096,1,BA,A,delete,3,1180666,1
4096,1,BA,A,delete,4,1137836,1
4096,1,BA,A,delete,5,1119730,1
4096,1,BA,A,delete,6,1062783,1
4096,1,BA,A,delete,7,1221062,1
4096,1,BA,A,delta,33,52960,0
4096,1,BA,A,delta,34,29955,0
4096,1,BA,A,delta,35,42294,0
4096,1,BA,A,delta,36,31648,0
4096,1,BA,A,delta,37,31978,0
4096,1,BA,A,delta,38,31046,0
4096,1,BA,A,delta,39,32730,0
4096,1,BA,A,delta,40,27111,0
4096,1,BA,A,delta,41,38769,0
4096,1,BA,A,delta,42,31097,0
4096,1,BA,A,delta,43,30275,0
4096,1,BA,A,delta,44,31397,0
4096,1,BA,A,delta,45,29895,1
4096,1,BA,A,delta,46,27902,1
4096,1,BA,A,delta,47,39510,1
4096,1,BA,A,delta,48,29705,1
4096,1,BA,A,delta,49,30065,1
4096,1,BA,A,delta,50,31187,1
4096,1,BA,A,delta,51,29545,1
4096,1,BA,A,delta,52,28794,1
4096,1,BA,A,delta,53,39760,1
4096,1,BA,A,delta,54,28864,1
4096,1,BA,A,delta,55,27993,1
4096,1,BA,A,delta,56,28123,1
4096,1,BA,A,delta,57,26580,1
4096,1,BA,A,delta,58,23305,1
4096,1,BA,A,delta,59,32929,1
4096,1,BA,A,delta,60,25589,1
4096,1,BA,A,delta,61,26560,1
4096,1,BA,A,delta,62,26500,1
4096,1,BA,A,delta,63,26129,1
4096,1,BA,A,delta,64,23655,1
4096,1,BA,A,delta,65,33590,1
4096,1,BA,A,delta,66,25409,1
4096,1,BA,A,delta,67,25739,1
4096,1,BA,A,delta,68,26690,1
4096,1,BA,A,delta,69,25398,1
4096,1,BA,A,delta,70,23795,1
4096,1,BA,A,delta,71,32610,1
4096,1,BA,A,delta,72,25078,1
4096,1,BA,A,delta,73,27031,1
4096,1,BA,A,delta,74,26139,1
4096,1,BA,A,delta,75,25989,1
4096,1,BA,A,delta,76,24126,1
4096,1,BA,A,delta,77,33701,1
4096,1,BA,A,delta,78,26630,1
4096,1,BA,A,delta,79,27121,1
4096,1,BA,A,delta,80,26450,1
4096,1,BA,A,filter,0,356277,0
4096,1,BA,A,filter,1,405912,0
4096,1,BA,A,filter,2,345892,1
4096,1,BA,A,filter,3,366142,1
4096,1,BA,A,filter,4,348646,1
4096,1,BA,A,filter,5,347955,1
4096,1,BA,A,filter,6,349998,1
4096,1,BA,A,filter,7,347424,1
4096,1,BA,A,history,0,710922,1
4096,1,BA,A,history_point,0,249657,1
4096,1,BA,A,insert,0,1407394,0
4096,1,BA,A,insert,1,1251939,0
4096,1,BA,A,insert,2,1195413,1
4096,1,BA,A,insert,3,1375485,1
4096,1,BA,A,insert,4,1252329,1
4096,1,BA,A,insert,5,1212039,1
4096,1,BA,A,insert,6,1165318,1
4096,1,BA,A,insert,7,1121752,1
4096,1,BA,A,inverse,0,1414483,0
4096,1,BA,A,inverse,1,1154512,0
4096,1,BA,A,inverse,2,1255875,1
4096,1,BA,A,inverse,3,1264317,1
4096,1,BA,A,inverse,4,1056974,1
4096,1,BA,A,inverse,5,1145388,1
4096,1,BA,A,inverse,6,1398110,1
4096,1,BA,A,inverse,7,1425531,1
4096,1,BA,A,mixed,0,1410608,0
4096,1,BA,A,mixed,1,1216235,0
4096,1,BA,A,mixed,2,1294643,1
4096,1,BA,A,mixed,3,1235904,1
4096,1,BA,A,mixed,4,1161312,1
4096,1,BA,A,mixed,5,1212940,1
4096,1,BA,A,mixed,6,1236035,1
4096,1,BA,A,mixed,7,1269976,1
4096,1,BA,A,point,0,33170,0
4096,1,BA,A,point,1,30296,0
4096,1,BA,A,point,2,23676,1
4096,1,BA,A,point,3,27872,1
4096,1,BA,A,point,4,26320,1
4096,1,BA,A,point,5,25469,1
4096,1,BA,A,point,6,21763,1
4096,1,BA,A,point,7,25708,1
4096,1,BA,A,redo,0,1426862,0
4096,1,BA,A,redo,1,1418670,0
4096,1,BA,A,redo,2,1320302,1
4096,1,BA,A,redo,3,1084556,1
4096,1,BA,A,redo,4,1059779,1
4096,1,BA,A,redo,5,1099148,1
4096,1,BA,A,redo,6,1081231,1
4096,1,BA,A,redo,7,1094701,1
4096,1,BA,A,reopen,0,30721266,1
4096,1,BA,A,retry,0,29224,0
4096,1,BA,A,retry,1,26469,0
4096,1,BA,A,retry,2,30506,1
4096,1,BA,A,retry,3,27522,1
4096,1,BA,A,retry,4,24547,1
4096,1,BA,A,retry,5,24096,1
4096,1,BA,A,retry,6,23385,1
4096,1,BA,A,retry,7,23816,1
4096,1,BA,A,seed,0,106363421,1
4096,1,BA,A,top,0,361836,0
4096,1,BA,A,top,1,302907,0
4096,1,BA,A,top,2,296407,1
4096,1,BA,A,top,3,294804,1
4096,1,BA,A,top,4,296888,1
4096,1,BA,A,top,5,323238,1
4096,1,BA,A,top,6,313563,1
4096,1,BA,A,top,7,311210,1
4096,1,BA,A,update,0,1221182,0
4096,1,BA,A,update,1,1222554,0
4096,1,BA,A,update,2,1206380,1
4096,1,BA,A,update,3,1099439,1
4096,1,BA,A,update,4,1067550,1
4096,1,BA,A,update,5,1073930,1
4096,1,BA,A,update,6,995732,1
4096,1,BA,A,update,7,995392,1
4096,1,BA,A,watch_init,0,2473251,1
4096,2,AB,A,delete,0,1140280,0
4096,2,AB,A,delete,1,1260382,0
4096,2,AB,A,delete,2,1264387,1
4096,2,AB,A,delete,3,1335134,1
4096,2,AB,A,delete,4,1319731,1
4096,2,AB,A,delete,5,3185065,1
4096,2,AB,A,delete,6,1558221,1
4096,2,AB,A,delete,7,1778863,1
4096,2,AB,A,delta,33,296056,0
4096,2,AB,A,delta,34,71188,0
4096,2,AB,A,delta,35,69705,0
4096,2,AB,A,delta,36,27181,0
4096,2,AB,A,delta,37,28073,0
4096,2,AB,A,delta,38,28713,0
4096,2,AB,A,delta,39,26700,0
4096,2,AB,A,delta,40,24177,0
4096,2,AB,A,delta,41,40000,0
4096,2,AB,A,delta,42,27101,0
4096,2,AB,A,delta,43,27972,0
4096,2,AB,A,delta,44,27391,0
4096,2,AB,A,delta,45,105149,1
4096,2,AB,A,delta,46,24316,1
4096,2,AB,A,delta,47,35053,1
4096,2,AB,A,delta,48,27000,1
4096,2,AB,A,delta,49,26289,1
4096,2,AB,A,delta,50,28013,1
4096,2,AB,A,delta,51,26590,1
4096,2,AB,A,delta,52,24717,1
4096,2,AB,A,delta,53,34181,1
4096,2,AB,A,delta,54,71588,1
4096,2,AB,A,delta,55,77697,1
4096,2,AB,A,delta,56,27291,1
4096,2,AB,A,delta,57,26219,1
4096,2,AB,A,delta,58,22754,1
4096,2,AB,A,delta,59,33791,1
4096,2,AB,A,delta,60,26109,1
4096,2,AB,A,delta,61,27621,1
4096,2,AB,A,delta,62,30265,1
4096,2,AB,A,delta,63,26960,1
4096,2,AB,A,delta,64,23225,1
4096,2,AB,A,delta,65,33621,1
4096,2,AB,A,delta,66,28273,1
4096,2,AB,A,delta,67,28143,1
4096,2,AB,A,delta,68,30526,1
4096,2,AB,A,delta,69,32048,1
4096,2,AB,A,delta,70,28703,1
4096,2,AB,A,delta,71,40461,1
4096,2,AB,A,delta,72,28913,1
4096,2,AB,A,delta,73,31127,1
4096,2,AB,A,delta,74,28854,1
4096,2,AB,A,delta,75,32740,1
4096,2,AB,A,delta,76,30166,1
4096,2,AB,A,delta,77,39169,1
4096,2,AB,A,delta,78,50486,1
4096,2,AB,A,delta,79,30846,1
4096,2,AB,A,delta,80,29925,1
4096,2,AB,A,filter,0,901269,0
4096,2,AB,A,filter,1,386573,0
4096,2,AB,A,filter,2,382066,1
4096,2,AB,A,filter,3,442898,1
4096,2,AB,A,filter,4,407325,1
4096,2,AB,A,filter,5,458191,1
4096,2,AB,A,filter,6,502418,1
4096,2,AB,A,filter,7,371731,1
4096,2,AB,A,history,0,955922,1
4096,2,AB,A,history_point,0,713847,1
4096,2,AB,A,insert,0,1964824,0
4096,2,AB,A,insert,1,1072457,0
4096,2,AB,A,insert,2,1395205,1
4096,2,AB,A,insert,3,1252009,1
4096,2,AB,A,insert,4,1311038,1
4096,2,AB,A,insert,5,1391319,1
4096,2,AB,A,insert,6,1530479,1
4096,2,AB,A,insert,7,1434895,1
4096,2,AB,A,inverse,0,1944955,0
4096,2,AB,A,inverse,1,1370727,0
4096,2,AB,A,inverse,2,1408284,1
4096,2,AB,A,inverse,3,1314964,1
4096,2,AB,A,inverse,4,1377839,1
4096,2,AB,A,inverse,5,2437958,1
4096,2,AB,A,inverse,6,1472492,1
4096,2,AB,A,inverse,7,2556917,1
4096,2,AB,A,mixed,0,1574786,0
4096,2,AB,A,mixed,1,1472101,0
4096,2,AB,A,mixed,2,1343787,1
4096,2,AB,A,mixed,3,1287111,1
4096,2,AB,A,mixed,4,1789269,1
4096,2,AB,A,mixed,5,1261913,1
4096,2,AB,A,mixed,6,1736259,1
4096,2,AB,A,mixed,7,1657490,1
4096,2,AB,A,point,0,127903,0
4096,2,AB,A,point,1,21743,0
4096,2,AB,A,point,2,24457,1
4096,2,AB,A,point,3,24517,1
4096,2,AB,A,point,4,24637,1
4096,2,AB,A,point,5,52849,1
4096,2,AB,A,point,6,34162,1
4096,2,AB,A,point,7,33470,1
4096,2,AB,A,redo,0,1246521,0
4096,2,AB,A,redo,1,1510178,0
4096,2,AB,A,redo,2,1150376,1
4096,2,AB,A,redo,3,1340863,1
4096,2,AB,A,redo,4,2848137,1
4096,2,AB,A,redo,5,1828468,1
4096,2,AB,A,redo,6,1633905,1
4096,2,AB,A,redo,7,1466623,1
4096,2,AB,A,reopen,0,37027561,1
4096,2,AB,A,retry,0,28153,0
4096,2,AB,A,retry,1,25809,0
4096,2,AB,A,retry,2,25779,1
4096,2,AB,A,retry,3,23816,1
4096,2,AB,A,retry,4,26971,1
4096,2,AB,A,retry,5,25178,1
4096,2,AB,A,retry,6,29124,1
4096,2,AB,A,retry,7,28483,1
4096,2,AB,A,seed,0,502366602,1
4096,2,AB,A,top,0,630911,0
4096,2,AB,A,top,1,297459,0
4096,2,AB,A,top,2,349968,1
4096,2,AB,A,top,3,304790,1
4096,2,AB,A,top,4,354815,1
4096,2,AB,A,top,5,321235,1
4096,2,AB,A,top,6,382436,1
4096,2,AB,A,top,7,299031,1
4096,2,AB,A,update,0,2063062,0
4096,2,AB,A,update,1,1274123,0
4096,2,AB,A,update,2,1588647,1
4096,2,AB,A,update,3,1096224,1
4096,2,AB,A,update,4,1399582,1
4096,2,AB,A,update,5,1389516,1
4096,2,AB,A,update,6,1379251,1
4096,2,AB,A,update,7,1466031,1
4096,2,AB,A,watch_init,0,5950116,1
4096,2,AB,B,delete,0,565342,0
4096,2,AB,B,delete,1,684283,0
4096,2,AB,B,delete,2,777193,1
4096,2,AB,B,delete,3,765705,1
4096,2,AB,B,delete,4,745104,1
4096,2,AB,B,delete,5,579835,1
4096,2,AB,B,delete,6,722339,1
4096,2,AB,B,delete,7,547206,1
4096,2,AB,B,delta,33,32730,0
4096,2,AB,B,delta,34,17526,0
4096,2,AB,B,delta,35,33871,0
4096,2,AB,B,delta,36,26991,0
4096,2,AB,B,delta,37,28172,0
4096,2,AB,B,delta,38,28263,0
4096,2,AB,B,delta,39,28313,0
4096,2,AB,B,delta,40,16645,0
4096,2,AB,B,delta,41,29865,0
4096,2,AB,B,delta,42,28633,0
4096,2,AB,B,delta,43,29605,0
4096,2,AB,B,delta,44,27101,0
4096,2,AB,B,delta,45,29034,1
4096,2,AB,B,delta,46,16986,1
4096,2,AB,B,delta,47,29404,1
4096,2,AB,B,delta,48,26510,1
4096,2,AB,B,delta,49,22494,1
4096,2,AB,B,delta,50,22504,1
4096,2,AB,B,delta,51,86350,1
4096,2,AB,B,delta,52,13630,1
4096,2,AB,B,delta,53,26199,1
4096,2,AB,B,delta,54,26099,1
4096,2,AB,B,delta,55,29014,1
4096,2,AB,B,delta,56,27802,1
4096,2,AB,B,delta,57,29064,1
4096,2,AB,B,delta,58,16655,1
4096,2,AB,B,delta,59,30135,1
4096,2,AB,B,delta,60,27962,1
4096,2,AB,B,delta,61,26780,1
4096,2,AB,B,delta,62,27982,1
4096,2,AB,B,delta,63,27391,1
4096,2,AB,B,delta,64,16345,1
4096,2,AB,B,delta,65,29564,1
4096,2,AB,B,delta,66,26710,1
4096,2,AB,B,delta,67,28042,1
4096,2,AB,B,delta,68,27452,1
4096,2,AB,B,delta,69,28283,1
4096,2,AB,B,delta,70,16515,1
4096,2,AB,B,delta,71,29585,1
4096,2,AB,B,delta,72,30005,1
4096,2,AB,B,delta,73,26890,1
4096,2,AB,B,delta,74,27712,1
4096,2,AB,B,delta,75,28904,1
4096,2,AB,B,delta,76,16295,1
4096,2,AB,B,delta,77,30606,1
4096,2,AB,B,delta,78,27612,1
4096,2,AB,B,delta,79,28634,1
4096,2,AB,B,delta,80,28333,1
4096,2,AB,B,filter,0,139951,0
4096,2,AB,B,filter,1,202666,0
4096,2,AB,B,filter,2,183006,1
4096,2,AB,B,filter,3,134533,1
4096,2,AB,B,filter,4,174583,1
4096,2,AB,B,filter,5,158429,1
4096,2,AB,B,filter,6,136285,1
4096,2,AB,B,filter,7,158129,1
4096,2,AB,B,history,0,874609,1
4096,2,AB,B,history_point,0,16184,1
4096,2,AB,B,insert,0,731784,0
4096,2,AB,B,insert,1,563360,0
4096,2,AB,B,insert,2,781559,1
4096,2,AB,B,insert,3,925366,1
4096,2,AB,B,insert,4,971165,1
4096,2,AB,B,insert,5,602108,1
4096,2,AB,B,insert,6,678173,1
4096,2,AB,B,insert,7,649250,1
4096,2,AB,B,inverse,0,645894,0
4096,2,AB,B,inverse,1,705524,0
4096,2,AB,B,inverse,2,593205,1
4096,2,AB,B,inverse,3,569068,1
4096,2,AB,B,inverse,4,512483,1
4096,2,AB,B,inverse,5,897624,1
4096,2,AB,B,inverse,6,616029,1
4096,2,AB,B,inverse,7,688569,1
4096,2,AB,B,mixed,0,1019869,0
4096,2,AB,B,mixed,1,636410,0
4096,2,AB,B,mixed,2,668899,1
4096,2,AB,B,mixed,3,679485,1
4096,2,AB,B,mixed,4,775309,1
4096,2,AB,B,mixed,5,588608,1
4096,2,AB,B,mixed,6,745965,1
4096,2,AB,B,mixed,7,832366,1
4096,2,AB,B,point,0,13460,0
4096,2,AB,B,point,1,6379,0
4096,2,AB,B,point,2,6370,1
4096,2,AB,B,point,3,5148,1
4096,2,AB,B,point,4,6580,1
4096,2,AB,B,point,5,6520,1
4096,2,AB,B,point,6,7221,1
4096,2,AB,B,point,7,6330,1
4096,2,AB,B,redo,0,916122,0
4096,2,AB,B,redo,1,472703,0
4096,2,AB,B,redo,2,705705,1
4096,2,AB,B,redo,3,629589,1
4096,2,AB,B,redo,4,543090,1
4096,2,AB,B,redo,5,849091,1
4096,2,AB,B,redo,6,586405,1
4096,2,AB,B,redo,7,697753,1
4096,2,AB,B,reopen,0,1367403,1
4096,2,AB,B,retry,0,21743,0
4096,2,AB,B,retry,1,20431,0
4096,2,AB,B,retry,2,20091,1
4096,2,AB,B,retry,3,16194,1
4096,2,AB,B,retry,4,20030,1
4096,2,AB,B,retry,5,19860,1
4096,2,AB,B,retry,6,20541,1
4096,2,AB,B,retry,7,20501,1
4096,2,AB,B,seed,0,53520918,1
4096,2,AB,B,top,0,345501,0
4096,2,AB,B,top,1,326322,0
4096,2,AB,B,top,2,322267,1
4096,2,AB,B,top,3,456289,1
4096,2,AB,B,top,4,431981,1
4096,2,AB,B,top,5,356618,1
4096,2,AB,B,top,6,407374,1
4096,2,AB,B,top,7,328556,1
4096,2,AB,B,update,0,618102,0
4096,2,AB,B,update,1,721739,0
4096,2,AB,B,update,2,514446,1
4096,2,AB,B,update,3,566765,1
4096,2,AB,B,update,4,506023,1
4096,2,AB,B,update,5,689751,1
4096,2,AB,B,update,6,660707,1
4096,2,AB,B,update,7,786817,1
4096,2,AB,B,watch_init,0,460325,1
4096,3,BA,B,delete,0,1253561,0
4096,3,BA,B,delete,1,3337435,0
4096,3,BA,B,delete,2,1028352,1
4096,3,BA,B,delete,3,813808,1
4096,3,BA,B,delete,4,779877,1
4096,3,BA,B,delete,5,542839,1
4096,3,BA,B,delete,6,560796,1
4096,3,BA,B,delete,7,570611,1
4096,3,BA,B,delta,33,31798,0
4096,3,BA,B,delta,34,16745,0
4096,3,BA,B,delta,35,33911,0
4096,3,BA,B,delta,36,27221,0
4096,3,BA,B,delta,37,25609,0
4096,3,BA,B,delta,38,209085,0
4096,3,BA,B,delta,39,25068,0
4096,3,BA,B,delta,40,14141,0
4096,3,BA,B,delta,41,58077,0
4096,3,BA,B,delta,42,29825,0
4096,3,BA,B,delta,43,26330,0
4096,3,BA,B,delta,44,24847,0
4096,3,BA,B,delta,45,25789,1
4096,3,BA,B,delta,46,14411,1
4096,3,BA,B,delta,47,93230,1
4096,3,BA,B,delta,48,205580,1
4096,3,BA,B,delta,49,112620,1
4096,3,BA,B,delta,50,330209,1
4096,3,BA,B,delta,51,25639,1
4096,3,BA,B,delta,52,14241,1
4096,3,BA,B,delta,53,31408,1
4096,3,BA,B,delta,54,25929,1
4096,3,BA,B,delta,55,25098,1
4096,3,BA,B,delta,56,52850,1
4096,3,BA,B,delta,57,25899,1
4096,3,BA,B,delta,58,13691,1
4096,3,BA,B,delta,59,48393,1
4096,3,BA,B,delta,60,24287,1
4096,3,BA,B,delta,61,32690,1
4096,3,BA,B,delta,62,29284,1
4096,3,BA,B,delta,63,28333,1
4096,3,BA,B,delta,64,17717,1
4096,3,BA,B,delta,65,29815,1
4096,3,BA,B,delta,66,25919,1
4096,3,BA,B,delta,67,25819,1
4096,3,BA,B,delta,68,25819,1
4096,3,BA,B,delta,69,27512,1
4096,3,BA,B,delta,70,17977,1
4096,3,BA,B,delta,71,34773,1
4096,3,BA,B,delta,72,27121,1
4096,3,BA,B,delta,73,26000,1
4096,3,BA,B,delta,74,25849,1
4096,3,BA,B,delta,75,24678,1
4096,3,BA,B,delta,76,13891,1
4096,3,BA,B,delta,77,26130,1
4096,3,BA,B,delta,78,25669,1
4096,3,BA,B,delta,79,24587,1
4096,3,BA,B,delta,80,21272,1
4096,3,BA,B,filter,0,147212,0
4096,3,BA,B,filter,1,256207,0
4096,3,BA,B,filter,2,136366,1
4096,3,BA,B,filter,3,180462,1
4096,3,BA,B,filter,4,215124,1
4096,3,BA,B,filter,5,213181,1
4096,3,BA,B,filter,6,211989,1
4096,3,BA,B,filter,7,135424,1
4096,3,BA,B,history,0,910614,1
4096,3,BA,B,history_point,0,14201,1
4096,3,BA,B,insert,0,1749444,0
4096,3,BA,B,insert,1,727127,0
4096,3,BA,B,insert,2,1221873,1
4096,3,BA,B,insert,3,909002,1
4096,3,BA,B,insert,4,908049,1
4096,3,BA,B,insert,5,603982,1
4096,3,BA,B,insert,6,505203,1
4096,3,BA,B,insert,7,561717,1
4096,3,BA,B,inverse,0,589129,0
4096,3,BA,B,inverse,1,790593,0
4096,3,BA,B,inverse,2,718083,1
4096,3,BA,B,inverse,3,664933,1
4096,3,BA,B,inverse,4,1120220,1
4096,3,BA,B,inverse,5,537211,1
4096,3,BA,B,inverse,6,458061,1
4096,3,BA,B,inverse,7,641688,1
4096,3,BA,B,mixed,0,969973,0
4096,3,BA,B,mixed,1,715920,0
4096,3,BA,B,mixed,2,742100,1
4096,3,BA,B,mixed,3,598403,1
4096,3,BA,B,mixed,4,697823,1
4096,3,BA,B,mixed,5,619975,1
4096,3,BA,B,mixed,6,681498,1
4096,3,BA,B,mixed,7,577752,1
4096,3,BA,B,point,0,124788,0
4096,3,BA,B,point,1,14973,0
4096,3,BA,B,point,2,5488,1
4096,3,BA,B,point,3,14281,1
4096,3,BA,B,point,4,25038,1
4096,3,BA,B,point,5,7071,1
4096,3,BA,B,point,6,6800,1
4096,3,BA,B,point,7,5318,1
4096,3,BA,B,redo,0,802631,0
4096,3,BA,B,redo,1,675199,0
4096,3,BA,B,redo,2,815110,1
4096,3,BA,B,redo,3,722450,1
4096,3,BA,B,redo,4,597111,1
4096,3,BA,B,redo,5,506774,1
4096,3,BA,B,redo,6,794749,1
4096,3,BA,B,redo,7,491672,1
4096,3,BA,B,reopen,0,1462776,1
4096,3,BA,B,retry,0,20000,0
4096,3,BA,B,retry,1,17406,0
4096,3,BA,B,retry,2,18418,1
4096,3,BA,B,retry,3,17566,1
4096,3,BA,B,retry,4,17597,1
4096,3,BA,B,retry,5,19860,1
4096,3,BA,B,retry,6,21112,1
4096,3,BA,B,retry,7,17747,1
4096,3,BA,B,seed,0,49510022,1
4096,3,BA,B,top,0,859577,0
4096,3,BA,B,top,1,404150,0
4096,3,BA,B,top,2,337199,1
4096,3,BA,B,top,3,332301,1
4096,3,BA,B,top,4,335336,1
4096,3,BA,B,top,5,382046,1
4096,3,BA,B,top,6,327514,1
4096,3,BA,B,top,7,433775,1
4096,3,BA,B,update,0,1277162,0
4096,3,BA,B,update,1,755730,0
4096,3,BA,B,update,2,777583,1
4096,3,BA,B,update,3,603530,1
4096,3,BA,B,update,4,714999,1
4096,3,BA,B,update,5,677522,1
4096,3,BA,B,update,6,971045,1
4096,3,BA,B,update,7,585814,1
4096,3,BA,B,watch_init,0,708609,1
4096,3,BA,A,delete,0,1294052,0
4096,3,BA,A,delete,1,1098296,0
4096,3,BA,A,delete,2,1102272,1
4096,3,BA,A,delete,3,1563008,1
4096,3,BA,A,delete,4,1593304,1
4096,3,BA,A,delete,5,1459842,1
4096,3,BA,A,delete,6,1208523,1
4096,3,BA,A,delete,7,1343026,1
4096,3,BA,A,delta,33,47922,0
4096,3,BA,A,delta,34,31918,0
4096,3,BA,A,delta,35,64207,0
4096,3,BA,A,delta,36,27632,0
4096,3,BA,A,delta,37,27482,0
4096,3,BA,A,delta,38,28403,0
4096,3,BA,A,delta,39,27621,0
4096,3,BA,A,delta,40,23776,0
4096,3,BA,A,delta,41,34191,0
4096,3,BA,A,delta,42,26040,0
4096,3,BA,A,delta,43,26450,0
4096,3,BA,A,delta,44,27522,0
4096,3,BA,A,delta,45,27802,1
4096,3,BA,A,delta,46,24076,1
4096,3,BA,A,delta,47,34362,1
4096,3,BA,A,delta,48,25348,1
4096,3,BA,A,delta,49,26209,1
4096,3,BA,A,delta,50,26760,1
4096,3,BA,A,delta,51,27431,1
4096,3,BA,A,delta,52,23856,1
4096,3,BA,A,delta,53,81203,1
4096,3,BA,A,delta,54,36274,1
4096,3,BA,A,delta,55,27221,1
4096,3,BA,A,delta,56,28032,1
4096,3,BA,A,delta,57,28272,1
4096,3,BA,A,delta,58,26831,1
4096,3,BA,A,delta,59,35283,1
4096,3,BA,A,delta,60,28293,1
4096,3,BA,A,delta,61,29905,1
4096,3,BA,A,delta,62,28403,1
4096,3,BA,A,delta,63,26650,1
4096,3,BA,A,delta,64,23796,1
4096,3,BA,A,delta,65,34102,1
4096,3,BA,A,delta,66,51027,1
4096,3,BA,A,delta,67,33350,1
4096,3,BA,A,delta,68,33170,1
4096,3,BA,A,delta,69,27762,1
4096,3,BA,A,delta,70,27912,1
4096,3,BA,A,delta,71,42214,1
4096,3,BA,A,delta,72,32920,1
4096,3,BA,A,delta,73,32869,1
4096,3,BA,A,delta,74,28162,1
4096,3,BA,A,delta,75,27862,1
4096,3,BA,A,delta,76,25148,1
4096,3,BA,A,delta,77,34542,1
4096,3,BA,A,delta,78,25388,1
4096,3,BA,A,delta,79,25719,1
4096,3,BA,A,delta,80,26050,1
4096,3,BA,A,filter,0,580726,0
4096,3,BA,A,filter,1,410099,0
4096,3,BA,A,filter,2,352852,1
4096,3,BA,A,filter,3,463740,1
4096,3,BA,A,filter,4,396698,1
4096,3,BA,A,filter,5,479674,1
4096,3,BA,A,filter,6,363068,1
4096,3,BA,A,filter,7,375547,1
4096,3,BA,A,history,0,894489,1
4096,3,BA,A,history_point,0,261204,1
4096,3,BA,A,insert,0,1473413,0
4096,3,BA,A,insert,1,1245790,0
4096,3,BA,A,insert,2,1104166,1
4096,3,BA,A,insert,3,1172228,1
4096,3,BA,A,insert,4,1716375,1
4096,3,BA,A,insert,5,1461274,1
4096,3,BA,A,insert,6,1263586,1
4096,3,BA,A,insert,7,1367103,1
4096,3,BA,A,inverse,0,1289025,0
4096,3,BA,A,inverse,1,1222664,0
4096,3,BA,A,inverse,2,1391539,1
4096,3,BA,A,inverse,3,1376757,1
4096,3,BA,A,inverse,4,1482586,1
4096,3,BA,A,inverse,5,1420643,1
4096,3,BA,A,inverse,6,1244037,1
4096,3,BA,A,inverse,7,1266510,1
4096,3,BA,A,mixed,0,1252569,0
4096,3,BA,A,mixed,1,1315214,0
4096,3,BA,A,mixed,2,1237317,1
4096,3,BA,A,mixed,3,4043920,1
4096,3,BA,A,mixed,4,1585031,1
4096,3,BA,A,mixed,5,1507684,1
4096,3,BA,A,mixed,6,1658002,1
4096,3,BA,A,mixed,7,1397768,1
4096,3,BA,A,point,0,99009,0
4096,3,BA,A,point,1,19960,0
4096,3,BA,A,point,2,19600,1
4096,3,BA,A,point,3,23235,1
4096,3,BA,A,point,4,24588,1
4096,3,BA,A,point,5,26240,1
4096,3,BA,A,point,6,33000,1
4096,3,BA,A,point,7,28132,1
4096,3,BA,A,redo,0,1118578,0
4096,3,BA,A,redo,1,1189024,0
4096,3,BA,A,redo,2,1151437,1
4096,3,BA,A,redo,3,1329696,1
4096,3,BA,A,redo,4,1420733,1
4096,3,BA,A,redo,5,1377669,1
4096,3,BA,A,redo,6,1537154,1
4096,3,BA,A,redo,7,1274032,1
4096,3,BA,A,reopen,0,30162142,1
4096,3,BA,A,retry,0,28974,0
4096,3,BA,A,retry,1,24617,0
4096,3,BA,A,retry,2,24577,1
4096,3,BA,A,retry,3,25869,1
4096,3,BA,A,retry,4,28944,1
4096,3,BA,A,retry,5,25128,1
4096,3,BA,A,retry,6,33951,1
4096,3,BA,A,retry,7,25429,1
4096,3,BA,A,seed,0,122388864,1
4096,3,BA,A,top,0,299291,0
4096,3,BA,A,top,1,300513,0
4096,3,BA,A,top,2,334564,1
4096,3,BA,A,top,3,301124,1
4096,3,BA,A,top,4,299602,1
4096,3,BA,A,top,5,330488,1
4096,3,BA,A,top,6,306122,1
4096,3,BA,A,top,7,379363,1
4096,3,BA,A,update,0,1522737,0
4096,3,BA,A,update,1,1029814,0
4096,3,BA,A,update,2,1133360,1
4096,3,BA,A,update,3,1054751,1
4096,3,BA,A,update,4,1573619,1
4096,3,BA,A,update,5,1228393,1
4096,3,BA,A,update,6,1485531,1
4096,3,BA,A,update,7,1453653,1
4096,3,BA,A,watch_init,0,2929559,1
```
### c1704-sqlite/gamma
```csv
run,op,cycle,ns
n4096-p0-cfmd,seed,-1,70897487
n4096-p0-cfmd,join,0,9635426
n4096-p0-cfmd,anti,0,1718612
n4096-p0-cfmd,mixed,0,1772705
n4096-p0-cfmd,join,1,3647463
n4096-p0-cfmd,anti,1,1623049
n4096-p0-cfmd,mixed,1,1966872
n4096-p0-cfmd,join,2,3700663
n4096-p0-cfmd,anti,2,1614065
n4096-p0-cfmd,mixed,2,1900768
n4096-p0-cfmd,join,3,3704950
n4096-p0-cfmd,anti,3,1773345
n4096-p0-cfmd,mixed,3,2037233
n4096-p0-cfmd,join,4,4479868
n4096-p0-cfmd,anti,4,1707055
n4096-p0-cfmd,mixed,4,2279259
n4096-p0-cfmd,join,5,4024522
n4096-p0-cfmd,anti,5,2061841
n4096-p0-cfmd,mixed,5,1973558
n4096-p0-cfmd,join,6,4482623
n4096-p0-cfmd,anti,6,1639223
n4096-p0-cfmd,mixed,6,1833376
n4096-p0-cfmd,join,7,4154208
n4096-p0-cfmd,anti,7,2530388
n4096-p0-cfmd,mixed,7,2126507
n4096-p0-cfmd,reopen,-1,23275444
n4096-p0-cfmd,left,-1,613586
n4096-p0-cfmd,right,-1,221384
n4096-p0-cfmd,final_join,-1,3552850
n4096-p0-cfmd,final_anti,-1,1824483
n4096-p0-cfmd,history_admit,-1,294415
n4096-p0-cfmd,history_left,-1,1035531
n4096-p0-cfmd,history_right,-1,294584
n4096-p0-cfmd,history_join,-1,4095738
n4096-p0-cfmd,history_anti,-1,1864262
n4096-p0-cfmd,receipts,-1,134072
n4096-p0-sqlite,seed,-1,64395759
n4096-p0-sqlite,join,0,2352509
n4096-p0-sqlite,anti,0,1198318
n4096-p0-sqlite,mixed,0,759165
n4096-p0-sqlite,join,1,2317166
n4096-p0-sqlite,anti,1,1357888
n4096-p0-sqlite,mixed,1,836382
n4096-p0-sqlite,join,2,2340391
n4096-p0-sqlite,anti,2,1272841
n4096-p0-sqlite,mixed,2,770132
n4096-p0-sqlite,join,3,2212648
n4096-p0-sqlite,anti,3,1354423
n4096-p0-sqlite,mixed,3,850593
n4096-p0-sqlite,join,4,2182362
n4096-p0-sqlite,anti,4,1413833
n4096-p0-sqlite,mixed,4,721408
n4096-p0-sqlite,join,5,2451328
n4096-p0-sqlite,anti,5,1181833
n4096-p0-sqlite,mixed,5,750422
n4096-p0-sqlite,join,6,2165047
n4096-p0-sqlite,anti,6,1362906
n4096-p0-sqlite,mixed,6,760317
n4096-p0-sqlite,join,7,2220180
n4096-p0-sqlite,anti,7,1383387
n4096-p0-sqlite,mixed,7,762380
n4096-p0-sqlite,reopen,-1,1718943
n4096-p0-sqlite,left,-1,883894
n4096-p0-sqlite,right,-1,182645
n4096-p0-sqlite,final_join,-1,2423547
n4096-p0-sqlite,final_anti,-1,1202774
n4096-p0-sqlite,history_admit,-1,3805852
n4096-p0-sqlite,history_left,-1,1020670
n4096-p0-sqlite,history_right,-1,369548
n4096-p0-sqlite,history_join,-1,2407952
n4096-p0-sqlite,history_anti,-1,1316877
n4096-p0-sqlite,receipts,-1,24978
n4096-p1-cfmd,seed,-1,67317113
n4096-p1-cfmd,join,0,4178911
n4096-p1-cfmd,anti,0,1724823
n4096-p1-cfmd,mixed,0,1658012
n4096-p1-cfmd,join,1,3675535
n4096-p1-cfmd,anti,1,2013046
n4096-p1-cfmd,mixed,1,1551983
n4096-p1-cfmd,join,2,3368493
n4096-p1-cfmd,anti,2,1693285
n4096-p1-cfmd,mixed,2,1366063
n4096-p1-cfmd,join,3,3250566
n4096-p1-cfmd,anti,3,1563100
n4096-p1-cfmd,mixed,3,1318262
n4096-p1-cfmd,join,4,3338899
n4096-p1-cfmd,anti,4,1546464
n4096-p1-cfmd,mixed,4,1310840
n4096-p1-cfmd,join,5,4138120
n4096-p1-cfmd,anti,5,1823491
n4096-p1-cfmd,mixed,5,1705673
n4096-p1-cfmd,join,6,3703607
n4096-p1-cfmd,anti,6,2999839
n4096-p1-cfmd,mixed,6,2010041
n4096-p1-cfmd,join,7,3983828
n4096-p1-cfmd,anti,7,1898413
n4096-p1-cfmd,mixed,7,3903728
n4096-p1-cfmd,reopen,-1,31447618
n4096-p1-cfmd,left,-1,730408
n4096-p1-cfmd,right,-1,239200
n4096-p1-cfmd,final_join,-1,4215707
n4096-p1-cfmd,final_anti,-1,1628478
n4096-p1-cfmd,history_admit,-1,167892
n4096-p1-cfmd,history_left,-1,867764
n4096-p1-cfmd,history_right,-1,390206
n4096-p1-cfmd,history_join,-1,4454566
n4096-p1-cfmd,history_anti,-1,2074969
n4096-p1-cfmd,receipts,-1,56966
n4096-p1-sqlite,seed,-1,60617238
n4096-p1-sqlite,join,0,2560589
n4096-p1-sqlite,anti,0,1291581
n4096-p1-sqlite,mixed,0,811499
n4096-p1-sqlite,join,1,2271144
n4096-p1-sqlite,anti,1,1271231
n4096-p1-sqlite,mixed,1,912331
n4096-p1-sqlite,join,2,2007467
n4096-p1-sqlite,anti,2,1256478
n4096-p1-sqlite,mixed,2,782927
n4096-p1-sqlite,join,3,2281630
n4096-p1-sqlite,anti,3,1178852
n4096-p1-sqlite,mixed,3,2242331
n4096-p1-sqlite,join,4,2135691
n4096-p1-sqlite,anti,4,1471081
n4096-p1-sqlite,mixed,4,791500
n4096-p1-sqlite,join,5,2136401
n4096-p1-sqlite,anti,5,1531993
n4096-p1-sqlite,mixed,5,759121
n4096-p1-sqlite,join,6,2165775
n4096-p1-sqlite,anti,6,1349589
n4096-p1-sqlite,mixed,6,843358
n4096-p1-sqlite,join,7,2141198
n4096-p1-sqlite,anti,7,1165242
n4096-p1-sqlite,mixed,7,809697
n4096-p1-sqlite,reopen,-1,1373414
n4096-p1-sqlite,left,-1,669066
n4096-p1-sqlite,right,-1,186030
n4096-p1-sqlite,final_join,-1,2230042
n4096-p1-sqlite,final_anti,-1,1264560
n4096-p1-sqlite,history_admit,-1,3733281
n4096-p1-sqlite,history_left,-1,1087805
n4096-p1-sqlite,history_right,-1,301013
n4096-p1-sqlite,history_join,-1,2056141
n4096-p1-sqlite,history_anti,-1,1322908
n4096-p1-sqlite,receipts,-1,25728
n4096-p2-cfmd,seed,-1,93269508
n4096-p2-cfmd,join,0,4733715
n4096-p2-cfmd,anti,0,1838293
n4096-p2-cfmd,mixed,0,1926580
n4096-p2-cfmd,join,1,3691799
n4096-p2-cfmd,anti,1,1643691
n4096-p2-cfmd,mixed,1,1658743
n4096-p2-cfmd,join,2,4148486
n4096-p2-cfmd,anti,2,1773135
n4096-p2-cfmd,mixed,2,1522308
n4096-p2-cfmd,join,3,4834707
n4096-p2-cfmd,anti,3,1698663
n4096-p2-cfmd,mixed,3,1710050
n4096-p2-cfmd,join,4,4000062
n4096-p2-cfmd,anti,4,1560485
n4096-p2-cfmd,mixed,4,1408417
n4096-p2-cfmd,join,5,4521276
n4096-p2-cfmd,anti,5,1974048
n4096-p2-cfmd,mixed,5,1716290
n4096-p2-cfmd,join,6,3620722
n4096-p2-cfmd,anti,6,1630280
n4096-p2-cfmd,mixed,6,1395307
n4096-p2-cfmd,join,7,3759892
n4096-p2-cfmd,anti,7,1612204
n4096-p2-cfmd,mixed,7,1378582
n4096-p2-cfmd,reopen,-1,26839843
n4096-p2-cfmd,left,-1,586963
n4096-p2-cfmd,right,-1,223506
n4096-p2-cfmd,final_join,-1,3608013
n4096-p2-cfmd,final_anti,-1,1617452
n4096-p2-cfmd,history_admit,-1,116105
n4096-p2-cfmd,history_left,-1,735465
n4096-p2-cfmd,history_right,-1,265449
n4096-p2-cfmd,history_join,-1,3566110
n4096-p2-cfmd,history_anti,-1,1754957
n4096-p2-cfmd,receipts,-1,43705
n4096-p2-sqlite,seed,-1,59407086
n4096-p2-sqlite,join,0,2391354
n4096-p2-sqlite,anti,0,1251942
n4096-p2-sqlite,mixed,0,740072
n4096-p2-sqlite,join,1,2160117
n4096-p2-sqlite,anti,1,1153694
n4096-p2-sqlite,mixed,1,2226376
n4096-p2-sqlite,join,2,2141579
n4096-p2-sqlite,anti,2,1134986
n4096-p2-sqlite,mixed,2,694474
n4096-p2-sqlite,join,3,2142660
n4096-p2-sqlite,anti,3,1222718
n4096-p2-sqlite,mixed,3,690437
n4096-p2-sqlite,join,4,2124343
n4096-p2-sqlite,anti,4,1138391
n4096-p2-sqlite,mixed,4,675305
n4096-p2-sqlite,join,5,2367488
n4096-p2-sqlite,anti,5,1132092
n4096-p2-sqlite,mixed,5,902617
n4096-p2-sqlite,join,6,2112896
n4096-p2-sqlite,anti,6,1125602
n4096-p2-sqlite,mixed,6,680052
n4096-p2-sqlite,join,7,2097303
n4096-p2-sqlite,anti,7,1270720
n4096-p2-sqlite,mixed,7,679922
n4096-p2-sqlite,reopen,-1,1280776
n4096-p2-sqlite,left,-1,496536
n4096-p2-sqlite,right,-1,179590
n4096-p2-sqlite,final_join,-1,2074428
n4096-p2-sqlite,final_anti,-1,1141426
n4096-p2-sqlite,history_admit,-1,3512259
n4096-p2-sqlite,history_left,-1,910308
n4096-p2-sqlite,history_right,-1,291738
n4096-p2-sqlite,history_join,-1,2101088
n4096-p2-sqlite,history_anti,-1,1149548
n4096-p2-sqlite,receipts,-1,18587
n4096-p3-cfmd,seed,-1,80767355
n4096-p3-cfmd,join,0,7740966
n4096-p3-cfmd,anti,0,1766285
n4096-p3-cfmd,mixed,0,1858413
n4096-p3-cfmd,join,1,3469315
n4096-p3-cfmd,anti,1,1543030
n4096-p3-cfmd,mixed,1,1471803
n4096-p3-cfmd,join,2,3337697
n4096-p3-cfmd,anti,2,1530290
n4096-p3-cfmd,mixed,2,1422038
n4096-p3-cfmd,join,3,3334462
n4096-p3-cfmd,anti,3,1575317
n4096-p3-cfmd,mixed,3,2583874
n4096-p3-cfmd,join,4,3840503
n4096-p3-cfmd,anti,4,1657061
n4096-p3-cfmd,mixed,4,1557220
n4096-p3-cfmd,join,5,3561834
n4096-p3-cfmd,anti,5,1526975
n4096-p3-cfmd,mixed,5,1455307
n4096-p3-cfmd,join,6,3612510
n4096-p3-cfmd,anti,6,1627386
n4096-p3-cfmd,mixed,6,1726124
n4096-p3-cfmd,join,7,3532720
n4096-p3-cfmd,anti,7,1535918
n4096-p3-cfmd,mixed,7,1374656
n4096-p3-cfmd,reopen,-1,22326579
n4096-p3-cfmd,left,-1,668234
n4096-p3-cfmd,right,-1,220101
n4096-p3-cfmd,final_join,-1,3642084
n4096-p3-cfmd,final_anti,-1,1561187
n4096-p3-cfmd,history_admit,-1,148874
n4096-p3-cfmd,history_left,-1,670768
n4096-p3-cfmd,history_right,-1,310937
n4096-p3-cfmd,history_join,-1,4570450
n4096-p3-cfmd,history_anti,-1,1775109
n4096-p3-cfmd,receipts,-1,44788
n4096-p3-sqlite,seed,-1,61514712
n4096-p3-sqlite,join,0,2469412
n4096-p3-sqlite,anti,0,1227635
n4096-p3-sqlite,mixed,0,946102
n4096-p3-sqlite,join,1,2234419
n4096-p3-sqlite,anti,1,1176558
n4096-p3-sqlite,mixed,1,931210
n4096-p3-sqlite,join,2,2137474
n4096-p3-sqlite,anti,2,1183418
n4096-p3-sqlite,mixed,2,730618
n4096-p3-sqlite,join,3,2148118
n4096-p3-sqlite,anti,3,1169457
n4096-p3-sqlite,mixed,3,793343
n4096-p3-sqlite,join,4,2142461
n4096-p3-sqlite,anti,4,1151010
n4096-p3-sqlite,mixed,4,712441
n4096-p3-sqlite,join,5,2153207
n4096-p3-sqlite,anti,5,1202267
n4096-p3-sqlite,mixed,5,1048476
n4096-p3-sqlite,join,6,2151734
n4096-p3-sqlite,anti,6,1158792
n4096-p3-sqlite,mixed,6,699041
n4096-p3-sqlite,join,7,2145405
n4096-p3-sqlite,anti,7,1154505
n4096-p3-sqlite,mixed,7,654473
n4096-p3-sqlite,reopen,-1,1314195
n4096-p3-sqlite,left,-1,499070
n4096-p3-sqlite,right,-1,195625
n4096-p3-sqlite,final_join,-1,2148109
n4096-p3-sqlite,final_anti,-1,1168035
n4096-p3-sqlite,history_admit,-1,3687272
n4096-p3-sqlite,history_left,-1,935686
n4096-p3-sqlite,history_right,-1,331809
n4096-p3-sqlite,history_join,-1,2097653
n4096-p3-sqlite,history_anti,-1,1208917
n4096-p3-sqlite,receipts,-1,22303
```
