# CONT1301 — shared live PREPARE/COMMIT and native memory

UTC начала 2026-12-03T18:36:38+00:00, cut 2026-12-03T18:56:38.188973+00:00, wall clock 1200s. Exact release measurement c1704; previous CONT c1703; selected source c1704. Original ZDM c1700 17/17; independently run scoped regression below, not new broad certification. PASS653 SQLite gate OPEN (6/7 original).

## Результат
Independently decoded PREPARE still generated, validated and synced unchanged. Ordinary live COMMIT still independently compares whole canonical projection, exact raw client intent, Carrier payload, source epoch/provenance and original independent causal token/frontier. Only then publish one admitted raw Arc/PayloadVec into uniquely available committed binding instead of retaining a second equally decoded copy. Raw intent vs realized semantics stay separate and the durable wire/rollback/cold paths are unchanged. External descriptor pins retain their original backing; no new query route. Native owner test uses independent wrong raw rejection with unchanged WAL, weak-pointer retirement, same Arc ownership and exact byte-derived cold result across three plain/encrypted journal profiles. CAPS not changed; placement move applies only ordinary mixed/relation records, not the staged migration residual. Retiring the discarded owner occurs at normal publication and is not assumed CPU-free. Additional dynamic KeepsAlive parent+child keeps compound local key in one scope, avoiding one retained subtree per data parent; original full-coordinate oracle still governs exact dirty scopes.
Initial fixture exit 101: invalid redundant legacy realized field normalized by existing decoder, not accepted as production regression or suppressed. Corrected fixture matches canonical Carrier producer and passes independently. No correctness or whole SQLite closure from shared pointer.

## Exact original admission regression status
c1703 scoped original passes {'c1703-zdm-cont1685_real_writers_queue': '0', 'c1703-zdm-cont1548_sparse_lineage_rechecks': '0', 'c1703-zdm-cont1696_archived_query': '0', 'c1703-zdm-cont1236_integrated_': '0', 'c1703-zdm-cont1697_nonrelation_proof': '0'}. c1704 scoped original targeted passes {'c1704-zdm-cont1548_sparse_lineage_rechecks': '0', 'c1704-zdm-cont1685_real_writers_queue': '0', 'c1704-zdm-cont1236_integrated_': '0', 'c1704-zdm-cont1703_partition_': '0', 'c1704-zdm-cont1696_archived_query': '0', 'c1704-zdm-cont1697_nonrelation_proof': '0'}. #16 original 30 source plus 42 migration points if original 3 tests pass; no broad workspace claim. Scoped registration only alters unrelated test registration in working copy, restored before compilation of the selected snapshot. RLIMIT_DATA 4 GiB, not cgroup certification.

## Сопоставимость и полный N4096
Rust 1.100.0 offline --locked release -j2 (test release -j1), SQLite 3.46.1 C -O3, 4 AB/BA CPU0, 8 cycles of which 2 warm-ups, original exact scalar effect/ρ and Γ/Bag output oracles. Same page-cache conditions; matched reopen warm OS cache, new runtime. WAL/FULL, no autocheckpoint close. Separate runtime windows excluding compilation and profiling. SQLite diagnostics do not implement full CFMD typed custody/causal contract.
c1704 pair window 2026-12-03T18:38:26Z → 2026-12-03T18:38:37Z. Exact process statuses {'release': '0', 'scalar-sqlite': '0', 'gamma-sqlite': '0', 'scalar-previous': '0', 'gamma-previous': '0', 'scope-tests': '0', 'native-owner-test': '0'}; six scope integration targets 28/28, exit 0. No historical CONT1125 data represented as contemporary.

| Operation | SQLite ms | c1704 ms | c1704/SQLite paired min–max | c1703 paired ms | c1704/c1703 paired | c1703/SQLite fresh baseline |
|---|---:|---:|---:|---:|---:|---:|
| Γ/Bag historical admission | 3.7103 | 0.1584 | 0.043× [0.033–0.077] | 0.3935 | 0.650× [0.030–1.387] | 0.028× [0.005–0.032] |
| Γ/Bag historical right | 0.3164 | 0.3028 | 0.923× [0.797–1.296] | 0.2701 | 1.024× [0.640–1.137] | 0.756× [0.298–0.938] |
| Γ/Bag historical left | 0.9782 | 0.8016 | 0.803× [0.717–1.015] | 0.7875 | 1.000× [0.347–1.043] | 0.561× [0.123–0.695] |
| Γ/Bag receipts | 0.0236 | 0.0509 | 2.283× [2.008–5.368] | 0.1158 | 0.357× [0.180–0.710] | 1.397× [0.095–1.594] |
| Delta | 0.0261 | 0.0282 | 1.070× [1.016–1.177] | 0.0267 | 1.095× [0.951–1.231] | 1.150× [0.822–1.329] |
| Γ/Bag final antijoin | 1.1854 | 1.6230 | 1.377× [1.288–1.517] | 1.5815 | 0.989× [0.032–1.156] | 1.192× [0.857–1.362] |
| Γ/Bag seed | 61.0660 | 75.8324 | 1.212× [1.101–1.570] | 75.7808 | 1.065× [0.143–1.475] | 1.081× [0.999–1.233] |
| Γ/Bag historical join | 2.0994 | 4.2752 | 1.934× [1.697–2.179] | 3.2007 | 1.189× [0.585–1.288] | 1.469× [0.724–1.546] |
| Γ/Bag left scan | 0.5841 | 0.6409 | 1.137× [0.694–1.339] | 0.7806 | 0.851× [0.437–0.994] | 1.129× [0.458–1.342] |
| Γ/Bag final join | 2.1891 | 3.6250 | 1.717× [1.466–1.890] | 3.5169 | 1.067× [0.755–1.191] | 1.357× [0.756–1.427] |
| History | 0.8882 | 0.8436 | 0.946× [0.879–1.093] | 0.8253 | 0.941× [0.456–1.303] | 1.087× [0.136–1.182] |
| Γ/Bag right scan | 0.1843 | 0.2224 | 1.228× [1.125–1.286] | 0.2279 | 0.945× [0.857–1.379] | 1.145× [0.691–1.209] |
| Γ/Bag historical antijoin | 1.2629 | 1.8197 | 1.497× [1.416–1.568] | 1.6863 | 1.085× [0.644–1.183] | 1.427× [0.829–1.498] |
| Γ/Bag join | 2.1428 | 3.8108 | 1.749× [1.652–1.910] | 3.6545 | 1.026× [0.956–1.137] | 1.642× [0.929–1.707] |
| Retry | 0.0188 | 0.0257 | 1.367× [1.269–1.547] | 0.0256 | 1.051× [0.918–1.202] | 1.549× [0.460–1.811] |
| Γ/Bag antijoin | 1.2336 | 1.7023 | 1.343× [1.281–1.464] | 1.6219 | 1.004× [0.924–1.042] | 1.373× [0.796–1.417] |
| Delete | 0.5657 | 1.3005 | 2.211× [1.972–2.417] | 1.2142 | 1.021× [0.714–1.139] | 1.438× [0.971–2.723] |
| Γ/Bag mixed transaction | 0.7414 | 1.5211 | 2.113× [1.918–2.634] | 1.6675 | 1.160× [0.843–1.203] | 1.655× [0.795–1.817] |
| Insert | 0.6026 | 1.3052 | 2.067× [1.740–2.314] | 1.2971 | 1.050× [0.843–1.124] | 1.780× [1.029–2.366] |
| Update | 0.6022 | 1.2174 | 2.064× [1.926–2.272] | 1.2918 | 0.956× [0.843–1.048] | 1.789× [0.790–2.500] |
| Scalar mixed transaction | 0.6004 | 1.3708 | 2.348× [2.105–2.577] | 1.4631 | 0.900× [0.740–1.211] | 1.762× [0.762–2.634] |
| Redo | 0.5509 | 1.3323 | 2.329× [2.052–2.448] | 1.3497 | 1.015× [0.894–1.080] | 1.889× [0.901–2.631] |
| Inverse | 0.5393 | 1.3773 | 2.412× [2.119–2.552] | 1.3205 | 0.986× [0.834–1.066] | 1.833× [1.016–2.570] |
| Ordered top with ties | 0.3390 | 0.3124 | 0.910× [0.879–0.947] | 0.3138 | 1.090× [0.938–1.135] | 0.888× [0.646–1.011] |
| Filter | 0.1583 | 0.3646 | 2.276× [1.780–2.686] | 0.4350 | 0.935× [0.850–1.151] | 2.605× [1.207–2.850] |
| Scalar seed | 46.7229 | 117.1347 | 2.515× [2.421–9.386] | 118.1214 | 0.935× [0.254–1.085] | 2.148× [1.732–2.684] |
| Point | 0.0062 | 0.0256 | 4.418× [3.664–4.899] | 0.0271 | 1.030× [0.785–1.080] | 5.381× [0.911–6.639] |
| Watch init | 0.4738 | 2.7014 | 5.585× [4.134–12.926] | 4.4514 | 0.557× [0.243–1.121] | 6.043× [1.457–7.309] |
| Γ/Bag reopen | 1.3438 | 25.0576 | 18.972× [13.541–22.897] | 27.5894 | 0.813× [0.572–1.107] | 15.670× [1.478–17.407] |
| Historical point | 0.0164 | 0.2672 | 17.207× [15.008–44.108] | 0.2698 | 1.064× [0.434–1.387] | 20.786× [0.491–25.544] |
| Scalar reopen | 1.3183 | 30.7508 | 25.231× [20.620–27.079] | 35.0310 | 0.903× [0.685–0.970] | 22.593× [0.555–33.475] |
Порог 1.5×: медианы 13/31; все четыре пары на операцию 9/31.
Порог 3×: медианы 26/31; все четыре пары на операцию 24/31.

Largest remaining latency excess remains reopen. c1704 matched vs c1703 and fresh separately vs SQLite are different benchmark windows; do not multiply their medians or label all rows faster. Report exact paired bounds, including the noisy c1704/SQLite scalar seed tail and receipts.

### N4096 process resource evidence, plain release
- c1704-sqlite/scalar/A peak process RSS KiB samples [32992, 32884, 32324, 32328]; (CPU user,sys) s [(0.14, 0.01), (0.12, 0.03), (0.42, 0.07), (0.12, 0.03)].
- c1704-sqlite/scalar/B peak process RSS KiB samples [2304, 2304, 2304, 2304]; (CPU user,sys) s [(0.03, 0.01), (0.04, 0.0), (0.03, 0.01), (0.03, 0.01)].
- c1704-sqlite/gamma/cfmd peak process RSS KiB samples [28492, 29008, 29012, 29008]; (CPU user,sys) s not recorded in Γ timing harness.
- c1704-sqlite/gamma/sqlite peak process RSS KiB samples [3100, 3136, 3136, 3136]; (CPU user,sys) s not recorded in Γ timing harness.
- c1704-previous/scalar/A peak process RSS KiB samples [32748, 32884, 32748, 32884]; (CPU user,sys) s [(0.12, 0.04), (0.15, 0.01), (0.14, 0.0), (0.12, 0.02)].
- c1704-previous/scalar/B peak process RSS KiB samples [34964, 35380, 35268, 34896]; (CPU user,sys) s [(0.14, 0.01), (0.38, 0.07), (0.11, 0.03), (0.14, 0.03)].
- c1704-previous/gamma/cfmd peak process RSS KiB samples [28636, 28672, 28556, 28524]; (CPU user,sys) s not recorded in Γ timing harness.
- c1704-previous/gamma/sqlite peak process RSS KiB samples [31320, 31524, 31468, 31344]; (CPU user,sys) s not recorded in Γ timing harness.
- c1703-sqlite/scalar/A peak process RSS KiB samples [34640, 34516, 34564, 34872]; (CPU user,sys) s [(0.13, 0.02), (0.11, 0.03), (0.12, 0.02), (0.16, 0.02)].
- c1703-sqlite/scalar/B peak process RSS KiB samples [2304, 2304, 2304, 2304]; (CPU user,sys) s [(0.03, 0.0), (0.03, 0.0), (0.1, 0.07), (0.05, 0.02)].
- c1703-sqlite/gamma/cfmd peak process RSS KiB samples [31620, 31128, 31316, 31052]; (CPU user,sys) s not recorded in Γ timing harness.
- c1703-sqlite/gamma/sqlite peak process RSS KiB samples [3136, 3136, 3140, 3100]; (CPU user,sys) s not recorded in Γ timing harness.

## Large native-memory ladder
Scalar matched public authoritative seed N, 128 rows/transaction, five exact sample values, final COUNT and separate fresh-process reopen. Γ/Bag large scoped independently checked left/right/Join/AntiJoin masses over original case-insensitive fixture; prior c1703 and current c1704; exact 31 raw N4096 matrix above remains independent. Phase rss/io every ~10ms, PSS every ~50ms (extra steady); separate RSS and PSS peaks need not coincide. Native launcher forks engine only after exec small C control image; target wait4 avoids Python inherited ~7 MiB HWM floor observed in CONT1299; for SQLite prefer revised native HWM in this report and explicit per-image /proc peaks from CONT1299, not the old wrapper value. CPU0; separate processes; warm OS cache across seed→reopen, no artificial drop-cache. CFMD flags and SQLite original WAL/FULL/no-close-checkpoint. Timeout scalar600s/Γ180s, watchdog sampled 4 GiB target RSS, native RLIMIT_AS 6 GiB, host remaining 1.5 GiB MemAvailable and ≥3 GiB disk; guarded failures never converted to values. Native memory unlike SQLite WAL cache stays hot; physical/causal guarantees differ, no equivalence claim beyond exact observable operation.

| Workload/engine | N | Phase | exit/oracle | abort | phase seconds | native HWM KiB | phase RSS anon/file/shm KiB | phase PSS anon/file/shm KiB | steady RSS KiB | Γ verification seconds/RSS (KiB) |
|---|---:|---|---|---|---:|---:|---:|---:|---:|---|
| gamma-1703-131072 | 131072 | reopen | 0/True | — | 0.950 | 241248 | 195360/17180/0 | 190704/16569/0 | 212860 | join 0.314s/237316KiB, anti 0.075s/241184KiB |
| gamma-1703-131072 | 131072 | seed | 0/True | — | 3.031 | 338868 | 292376/17660/0 | 292448/17046/0 | 310616 | join 0.407s/335320KiB, anti 0.083s/338912KiB |
| gamma-1703-32768 | 32768 | reopen | 0/True | — | 0.212 | 74144 | 48940/16852/0 | 48940/16241/0 | 66344 | join 0.158s/73328KiB, anti 0.017s/74080KiB |
| gamma-1703-32768 | 32768 | seed | 0/True | — | 0.526 | 99176 | 72404/17996/0 | 71004/17382/0 | 91552 | join 0.072s/98368KiB, anti 0.018s/99080KiB |
| gamma-1704-131072 | 131072 | reopen | 0/True | — | 1.061 | 241364 | 195436/17192/0 | 190796/16581/0 | 212884 | join 0.314s/237460KiB, anti 0.088s/241336KiB |
| gamma-1704-131072 | 131072 | seed | 0/True | — | 2.794 | 247456 | 200952/17952/0 | 198840/17338/0 | 219296 | join 0.395s/244048KiB, anti 0.105s/247472KiB |
| gamma-1704-32768 | 32768 | reopen | 0/True | — | 0.219 | 74608 | 48084/17252/0 | 48132/16641/0 | 66492 | join 0.066s/73668KiB, anti 0.017s/74480KiB |
| gamma-1704-32768 | 32768 | seed | 0/True | — | 0.529 | 76216 | 50536/17952/0 | 50536/17338/0 | 68680 | join 0.067s/75552KiB, anti 0.017s/76208KiB |
| gamma-sqlite-131072 | 131072 | reopen | 0/True | — | 0.061 | 4096 | 272/1440/0 | 272/777/0 | 2096 | join 0.064s/4116KiB, anti 0.050s/4116KiB |
| gamma-sqlite-131072 | 131072 | seed | 0/True | — | 2.227 | 4480 | 2764/1872/0 | 2764/1191/0 | 4636 | join 0.055s/4644KiB, anti 0.056s/4644KiB |
| gamma-sqlite-32768 | 32768 | reopen | 0/True | — | 0.006 | 2944 | —/—/— | —/—/— | 2132 | join 0.017s/2972KiB, anti 0.015s/2972KiB |
| gamma-sqlite-32768 | 32768 | seed | 0/True | — | 0.451 | 4352 | 2748/1744/0 | 2748/1063/0 | 4492 | join 0.011s/4500KiB, anti 0.011s/4500KiB |
| scalar-1703-1000000 | 1000000 | reopen | 0/True | — | 58.064 | 2105744 | 1956264/17252/0 | 1955772/16638/0 | 1974504 | — |
| scalar-1703-1000000 | 1000000 | seed | 0/True | — | 105.791 | 2655288 | 2503828/19004/0 | 2503928/18387/0 | 2522968 | — |
| scalar-1703-131072 | 131072 | reopen | 0/True | — | 2.838 | 291052 | 255684/16820/0 | 253488/16209/0 | 273864 | — |
| scalar-1703-131072 | 131072 | seed | 0/True | — | 6.789 | 364256 | 327916/19104/0 | 328040/18490/0 | 347504 | — |
| scalar-1703-131072-repeat | 131072 | reopen | 0/True | — | 2.770 | 291624 | 255540/17416/0 | 255656/16805/0 | 274300 | — |
| scalar-1703-131072-repeat | 131072 | seed | 0/True | — | 6.446 | 364388 | 327772/19044/0 | 327176/18430/0 | 347512 | — |
| scalar-1703-32768 | 32768 | reopen | 0/True | — | 0.366 | 86700 | 64120/16816/0 | 60444/16205/0 | 82464 | — |
| scalar-1703-32768 | 32768 | seed | 0/True | — | 1.136 | 105832 | 82740/19368/0 | 80516/18754/0 | 102108 | — |
| scalar-1703-4096 | 4096 | reopen | 0/True | — | 0.030 | 27492 | 7080/16828/0 | —/—/— | 26772 | — |
| scalar-1703-4096 | 4096 | seed | 0/True | — | 0.150 | 30860 | 11328/19276/0 | 10464/18662/0 | 30716 | — |
| scalar-1704-1000000 | 1000000 | reopen | 0/True | — | 51.495 | 2105396 | 1956300/17092/0 | 1956092/16479/0 | 1974420 | — |
| scalar-1704-1000000 | 1000000 | seed | 0/True | — | 92.300 | 2142672 | 1991148/19216/0 | 1990708/18604/0 | 2010524 | — |
| scalar-1704-131072 | 131072 | reopen | 0/True | — | 2.694 | 291368 | 255944/17152/0 | 255944/16606/0 | 274032 | — |
| scalar-1704-131072 | 131072 | seed | 0/True | — | 7.271 | 296544 | 261096/18720/0 | 259616/18106/0 | 279816 | — |
| scalar-1704-131072-repeat | 131072 | reopen | 0/True | — | 2.513 | 291396 | 255900/17156/0 | 255512/16545/0 | 274192 | — |
| scalar-1704-131072-repeat | 131072 | seed | 0/True | — | 6.826 | 297164 | 260608/19276/0 | 258972/18662/0 | 280444 | — |
| scalar-1704-32768 | 32768 | reopen | 0/True | — | 0.398 | 87080 | 64188/17152/0 | 62864/16541/0 | 82660 | — |
| scalar-1704-32768 | 32768 | seed | 0/True | — | 1.299 | 89000 | 65916/19048/0 | 64540/18434/0 | 85240 | — |
| scalar-1704-4096 | 4096 | reopen | 0/True | — | 0.032 | 27956 | 8732/17216/0 | —/—/— | 27060 | — |
| scalar-1704-4096 | 4096 | seed | 0/True | — | 0.114 | 28304 | 8524/19024/0 | 8524/18410/0 | 28328 | — |
| scalar-sqlite-1000000 | 1000000 | reopen | 0/True | — | 0.152 | 4736 | 268/2140/0 | 268/1253/0 | 2872 | — |
| scalar-sqlite-1000000 | 1000000 | seed | 0/True | — | 13.763 | 5248 | 2704/2596/0 | 2704/1922/0 | 5300 | — |
| scalar-sqlite-131072 | 131072 | reopen | 0/True | — | 0.027 | 3200 | 272/1372/0 | —/—/— | 2040 | — |
| scalar-sqlite-131072 | 131072 | seed | 0/True | — | 1.460 | 4480 | 2688/1796/0 | 2688/1122/0 | 4484 | — |
| scalar-sqlite-131072-repeat | 131072 | reopen | 0/True | — | 0.052 | 3200 | 320/1716/0 | 320/1046/0 | 2036 | — |
| scalar-sqlite-131072-repeat | 131072 | seed | 0/True | — | 1.543 | 4480 | 2692/1796/0 | 2692/1122/0 | 4488 | — |
| scalar-sqlite-32768 | 32768 | reopen | 0/True | — | 0.006 | 2048 | —/—/— | —/—/— | 1940 | — |
| scalar-sqlite-32768 | 32768 | seed | 0/True | — | 0.380 | 4096 | 2460/1692/0 | 2320/1025/0 | 4196 | — |
| scalar-sqlite-4096 | 4096 | reopen | 0/True | — | 0.001 | 1792 | —/—/— | —/—/— | 1936 | — |
| scalar-sqlite-4096 | 4096 | seed | 0/True | — | 0.046 | 2176 | 544/1692/0 | 544/1025/0 | 2276 | — |

- Scalar 4,096 seed: 30,860 → 28,304 KiB (+8.28% decrease); native SQLite 2176 KiB. No extrapolation.
- Scalar 4,096 reopen: 27,492 → 27,956 KiB (-1.69% decrease); native SQLite 1792 KiB. No extrapolation.
- Scalar 32,768 seed: 105,832 → 89,000 KiB (+15.90% decrease); native SQLite 4096 KiB. No extrapolation.
- Scalar 32,768 reopen: 86,700 → 87,080 KiB (-0.44% decrease); native SQLite 2048 KiB. No extrapolation.
- Scalar 131,072 seed: 364,256 → 296,544 KiB (+18.59% decrease); native SQLite 4480 KiB. No extrapolation.
- Scalar 131,072 reopen: 291,052 → 291,368 KiB (-0.11% decrease); native SQLite 3200 KiB. No extrapolation.
- Scalar 1,000,000 seed: 2,655,288 → 2,142,672 KiB (+19.31% decrease); native SQLite 5248 KiB. No extrapolation.
- Scalar 1,000,000 reopen: 2,105,744 → 2,105,396 KiB (+0.02% decrease); native SQLite 4736 KiB. No extrapolation.

- Separate N131072 instrumented seed: Global live 300,307,727 → 239,326,495 B; cumulative requested 2,968,377,556 → 2,968,393,956 B. These are native allocator counters, not timing samples.
- Separate N131072 instrumented reopen: Global live 237,233,545 → 237,233,561 B; cumulative requested 1,253,285,781 → 1,253,302,197 B. These are native allocator counters, not timing samples.
At N131072 c1704 frees +528,384 allocations before seed phase end = 4×131,072 + 4×1,024 batch allocations; allocation calls unchanged at 13,311,395. Global seed live drops 60,981,232 B, about 465 B/input row. Independently rounded c1702 per-row raw Carrier/Vec/intent leaf stack widths sum to 464 B (112+40+96+96+96+24); that predicts 60,817,408 B payload/layout plus batch framing. The observed remainder is 163,824 B, about 160 B per exact batch; assigning that remainder to individual framing/header owners is an inference, not an independently measured split. This geometry is specific to the Scalar fixture/ABI, not a generic whole-heap bound. Persistent live remains 69,366,000 B and cold Global live changes only +16 B. The native seed anonymous-page peak improves because the lifetime of the duplicate ends; no claim that encoding/decoding work disappeared. At N131072 seed phase wall c1703→c1704 6.789→7.271s and 6.446→6.826s in the reverse order control, so CPU/allocator reclamation trade-off must stay visible. Cold path is unchanged by design.
c1704 original #16 exactly 72/72 physical crash points; test harness 3 passed with original source/migration workers. Other original test filters with 0 exits above have independent exact archive/lineage/fence scope.

## Next common owner and replay
c1705 isolated next experiment: full canonical non-relation model delta moves its seven builder arrays into one immutable COW payload owner used by descriptor, exact receipt and private copies. Intent and realized semantics remain independently derivable; unrelated edits COW, exact old bytes and forged/independent identity still required. Evidence driven by repeated retained decode/clone carrier/lifecycle vectors from Heaptrack (CONT1300). Do not attribute any c1705 improvement before actual compiled and matched runs.
Forward c1705 status {'c1705-check.initial': '101', 'c1705-check': '0', 'c1705-model-owner-test': '0', 'c1705-model-owner-test.initial': '101'}; c1705 not selected or present here.

### c1704 N131072 instrumented reopen.stdout
Fields: phase,domain,allocation calls,grows,frees,cumulative requested bytes,live bytes,peak absolute live bytes. Nested domains overlap Global; do not sum.
```csv
ALLOC_TOTAL,reopen,global,6064808,192661,4688536,1253302197,237233561,237813328
ALLOC_TOTAL,reopen,persistent,1882876,93300,1691049,494841000,69366000,69541064
ALLOC_TOTAL,reopen,native,23549,13311,7163,27332592,17039464,17044112
ALLOC_TOTAL,reopen,physical,5267,1026,4991,1805488,35163,36924
ALLOC_TOTAL,reopen,metadata,77895,46090,77895,111838184,0,21552
ALLOC_TOTAL,reopen,history,131079,6,7,7604448,7602176,7602176
ALLOC_TOTAL,reopen,history_scratch,6145,20480,6145,100172064,0,74016
ALLOC_TOTAL,reopen,journal,1,0,1,37456,0,37456
ALLOC_TOTAL,reopen,codec,1027,3072,1027,124560,0,655
ALLOC_TOTAL,reopen,value,133120,0,0,16990208,16990208,16990208
ALLOC_TOTAL,steady,global,6064892,192661,4688587,1253320077,237240833,237813328
ALLOC_TOTAL,steady,persistent,1882876,93300,1691049,494841000,69366000,69541064
ALLOC_TOTAL,steady,native,23549,13311,7163,27332592,17039464,17044112
ALLOC_TOTAL,steady,physical,5267,1026,4991,1805488,35163,36924
ALLOC_TOTAL,steady,metadata,77896,46090,77896,111838280,0,21552
ALLOC_TOTAL,steady,history,131079,6,7,7604448,7602176,7602176
ALLOC_TOTAL,steady,history_scratch,6145,20480,6145,100172064,0,74016
ALLOC_TOTAL,steady,journal,1,0,1,37456,0,37456
ALLOC_TOTAL,steady,codec,1027,3072,1027,124560,0,655
ALLOC_TOTAL,steady,value,133120,0,0,16990208,16990208,16990208
ALLOC_TOTAL,verify,global,6195994,192676,4819689,1272199285,237240833,252971641
ALLOC_TOTAL,verify,persistent,1882876,93300,1691049,494841000,69366000,69541064
ALLOC_TOTAL,verify,native,23550,13311,7164,27332688,17039464,17044112
ALLOC_TOTAL,verify,physical,5267,1026,4991,1805488,35163,36924
ALLOC_TOTAL,verify,metadata,77898,46090,77898,111838472,0,21552
ALLOC_TOTAL,verify,history,131079,6,7,7604448,7602176,7602176
ALLOC_TOTAL,verify,history_scratch,6145,20480,6145,100172064,0,74016
ALLOC_TOTAL,verify,journal,1,0,1,37456,0,37456
ALLOC_TOTAL,verify,codec,1027,3072,1027,124560,0,655
ALLOC_TOTAL,verify,value,133120,0,0,16990208,16990208,16990208
ALLOC_TOTAL,allocator_trim_diagnostic,global,6195995,192676,4819690,1272199286,237240833,252971641
ALLOC_TOTAL,allocator_trim_diagnostic,persistent,1882876,93300,1691049,494841000,69366000,69541064
ALLOC_TOTAL,allocator_trim_diagnostic,native,23550,13311,7164,27332688,17039464,17044112
ALLOC_TOTAL,allocator_trim_diagnostic,physical,5267,1026,4991,1805488,35163,36924
ALLOC_TOTAL,allocator_trim_diagnostic,metadata,77898,46090,77898,111838472,0,21552
ALLOC_TOTAL,allocator_trim_diagnostic,history,131079,6,7,7604448,7602176,7602176
ALLOC_TOTAL,allocator_trim_diagnostic,history_scratch,6145,20480,6145,100172064,0,74016
ALLOC_TOTAL,allocator_trim_diagnostic,journal,1,0,1,37456,0,37456
ALLOC_TOTAL,allocator_trim_diagnostic,codec,1027,3072,1027,124560,0,655
ALLOC_TOTAL,allocator_trim_diagnostic,value,133120,0,0,16990208,16990208,16990208
ALLOC_TOTAL,close,global,6195995,192676,6195987,1272199286,1849,252971641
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
### c1704 N131072 instrumented seed.stdout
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
ALLOC_TOTAL,seed,global,13311395,309381,11805036,2968393956,239326495,240135391
ALLOC_TOTAL,seed,persistent,2666255,169076,2474428,692061256,69366000,69807472
ALLOC_TOTAL,seed,native,23549,13311,7163,27334544,17039464,17044112
ALLOC_TOTAL,seed,physical,5267,1026,4991,1805488,35163,36924
ALLOC_TOTAL,seed,metadata,600135,46090,600135,161072104,0,20480
ALLOC_TOTAL,seed,history,131079,6,7,7604448,7602176,7602176
ALLOC_TOTAL,seed,history_scratch,6145,20480,6145,100172064,0,74016
ALLOC_TOTAL,seed,journal,2048,10240,2048,134217728,0,65536
ALLOC_TOTAL,seed,codec,1029,3072,1029,320513,0,65536
ALLOC_TOTAL,seed,value,265216,0,132096,33898496,16990208,16990336
ALLOC_TOTAL,steady,global,13311410,309381,11805051,2968396868,239326495,240135391
ALLOC_TOTAL,steady,persistent,2666255,169076,2474428,692061256,69366000,69807472
ALLOC_TOTAL,steady,native,23549,13311,7163,27334544,17039464,17044112
ALLOC_TOTAL,steady,physical,5267,1026,4991,1805488,35163,36924
ALLOC_TOTAL,steady,metadata,600136,46090,600136,161072200,0,20480
ALLOC_TOTAL,steady,history,131079,6,7,7604448,7602176,7602176
ALLOC_TOTAL,steady,history_scratch,6145,20480,6145,100172064,0,74016
ALLOC_TOTAL,steady,journal,2048,10240,2048,134217728,0,65536
ALLOC_TOTAL,steady,codec,1029,3072,1029,320513,0,65536
ALLOC_TOTAL,steady,value,265216,0,132096,33898496,16990208,16990336
ALLOC_TOTAL,verify,global,13442512,309396,11936153,2987276076,239326495,255057303
ALLOC_TOTAL,verify,persistent,2666255,169076,2474428,692061256,69366000,69807472
ALLOC_TOTAL,verify,native,23550,13311,7164,27334640,17039464,17044112
ALLOC_TOTAL,verify,physical,5267,1026,4991,1805488,35163,36924
ALLOC_TOTAL,verify,metadata,600138,46090,600138,161072392,0,20480
ALLOC_TOTAL,verify,history,131079,6,7,7604448,7602176,7602176
ALLOC_TOTAL,verify,history_scratch,6145,20480,6145,100172064,0,74016
ALLOC_TOTAL,verify,journal,2048,10240,2048,134217728,0,65536
ALLOC_TOTAL,verify,codec,1029,3072,1029,320513,0,65536
ALLOC_TOTAL,verify,value,265216,0,132096,33898496,16990208,16990336
ALLOC_TOTAL,allocator_trim_diagnostic,global,13442513,309396,11936154,2987276077,239326495,255057303
ALLOC_TOTAL,allocator_trim_diagnostic,persistent,2666255,169076,2474428,692061256,69366000,69807472
ALLOC_TOTAL,allocator_trim_diagnostic,native,23550,13311,7164,27334640,17039464,17044112
ALLOC_TOTAL,allocator_trim_diagnostic,physical,5267,1026,4991,1805488,35163,36924
ALLOC_TOTAL,allocator_trim_diagnostic,metadata,600138,46090,600138,161072392,0,20480
ALLOC_TOTAL,allocator_trim_diagnostic,history,131079,6,7,7604448,7602176,7602176
ALLOC_TOTAL,allocator_trim_diagnostic,history_scratch,6145,20480,6145,100172064,0,74016
ALLOC_TOTAL,allocator_trim_diagnostic,journal,2048,10240,2048,134217728,0,65536
ALLOC_TOTAL,allocator_trim_diagnostic,codec,1029,3072,1029,320513,0,65536
ALLOC_TOTAL,allocator_trim_diagnostic,value,265216,0,132096,33898496,16990208,16990336
ALLOC_TOTAL,close,global,13442513,309396,13442505,2987276077,1847,255057303
ALLOC_TOTAL,close,persistent,2666255,169076,2666255,692061256,0,69807472
ALLOC_TOTAL,close,native,23550,13311,23550,27334640,0,17044112
ALLOC_TOTAL,close,physical,5267,1026,5267,1805488,0,36924
ALLOC_TOTAL,close,metadata,600138,46090,600138,161072392,0,20480
ALLOC_TOTAL,close,history,131079,6,131079,7604448,0,7602176
ALLOC_TOTAL,close,history_scratch,6145,20480,6145,100172064,0,74016
ALLOC_TOTAL,close,journal,2048,10240,2048,134217728,0,65536
ALLOC_TOTAL,close,codec,1029,3072,1029,320513,0,65536
ALLOC_TOTAL,close,value,265216,0,265216,33898496,0,16990336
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


## Raw finished memory summaries: CPU user/sys, I/O, RSS/PSS and bytes on disk
<details><summary>gamma-1703-131072/reopen.json</summary>

```json
{
  "binary": "large-next-gamma",
  "mode": "reopen",
  "n": 131072,
  "utc": "2026-12-03T18:40:48.235399+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 241248,
  "rss_accounting": "native_wait4",
  "cpu_user": 1.324759,
  "cpu_sys": 0.09052,
  "wall_s": 1.5443541909999112,
  "events": [
    [
      0.0027557819998946798,
      "begin",
      "reopen"
    ],
    [
      0.952512489000128,
      "end",
      "reopen"
    ],
    [
      0.9525928390003173,
      "begin",
      "steady"
    ],
    [
      1.05267401600031,
      "end",
      "steady"
    ],
    [
      1.0526782820002154,
      "begin",
      "left"
    ],
    [
      1.052785784000207,
      "end",
      "left"
    ],
    [
      1.0527874059998794,
      "begin",
      "right"
    ],
    [
      1.0527895989998797,
      "end",
      "right"
    ],
    [
      1.052791051999975,
      "begin",
      "join"
    ],
    [
      1.3668311370001902,
      "end",
      "join"
    ],
    [
      1.3668344820002858,
      "begin",
      "anti"
    ],
    [
      1.4415355810001529,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "reopen": 0.9497567070002333,
    "steady": 0.10008117699999275,
    "left": 0.00010750199999165488,
    "right": 2.193000000261236e-06,
    "join": 0.3140400850002152,
    "anti": 0.0747010989998671
  },
  "phase_max": {
    "startup": {
      "VmHWM": 204,
      "VmRSS": 204,
      "RssAnon": 104,
      "RssFile": 100,
      "RssShmem": 0,
      "rchar": 956,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "reopen": {
      "VmHWM": 212540,
      "VmRSS": 212540,
      "RssAnon": 195360,
      "RssFile": 17180,
      "RssShmem": 0,
      "rchar": 18593320,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 207273,
      "Pss_Anon": 190704,
      "Pss_File": 16569,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 212860,
      "VmRSS": 212860,
      "RssAnon": 195612,
      "RssFile": 17248,
      "RssShmem": 0,
      "rchar": 18593576,
      "wchar": 55,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 212246,
      "Pss_Anon": 195612,
      "Pss_File": 16634,
      "Pss_Shmem": 0
    },
    "join": {
      "VmHWM": 237316,
      "VmRSS": 237316,
      "RssAnon": 218724,
      "RssFile": 18592,
      "RssShmem": 0,
      "rchar": 18593576,
      "wchar": 189,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 236498,
      "Pss_Anon": 218520,
      "Pss_File": 17978,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 241184,
      "VmRSS": 241184,
      "RssAnon": 222464,
      "RssFile": 18720,
      "RssShmem": 0,
      "rchar": 18593576,
      "wchar": 238,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 240654,
      "Pss_Anon": 222548,
      "Pss_File": 18106,
      "Pss_Shmem": 0
    },
    "between": {
      "VmHWM": 241248,
      "VmRSS": 239240,
      "RssAnon": 220328,
      "RssFile": 18912,
      "RssShmem": 0,
      "rchar": 18593576,
      "wchar": 282,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 238562,
      "Pss_Anon": 220328,
      "Pss_File": 18234,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 212540,
      "VmRSS": 212540,
      "RssAnon": 195360,
      "RssFile": 17180,
      "RssShmem": 0,
      "rchar": 18593320,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 212860,
      "VmRSS": 212860,
      "RssAnon": 195612,
      "RssFile": 17248,
      "RssShmem": 0,
      "rchar": 18593576,
      "wchar": 55,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 212246,
      "Pss_Anon": 195612,
      "Pss_File": 16634,
      "Pss_Shmem": 0
    },
    "left": {},
    "right": {},
    "join": {
      "VmHWM": 237316,
      "VmRSS": 237316,
      "RssAnon": 218724,
      "RssFile": 18592,
      "RssShmem": 0,
      "rchar": 18593576,
      "wchar": 189,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "anti": {
      "VmHWM": 241184,
      "VmRSS": 241184,
      "RssAnon": 222464,
      "RssFile": 18720,
      "RssShmem": 0,
      "rchar": 18593576,
      "wchar": 238,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 240654,
      "Pss_Anon": 222548,
      "Pss_File": 18106,
      "Pss_Shmem": 0
    }
  },
  "final_sample": {
    "VmHWM": 241248,
    "VmRSS": 239240,
    "RssAnon": 220328,
    "RssFile": 18912,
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
  "utc": "2026-12-03T18:40:44.462307+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 338868,
  "rss_accounting": "native_wait4",
  "cpu_user": 1.861842,
  "cpu_sys": 0.646668,
  "wall_s": 3.772289338000064,
  "events": [
    [
      0.003034851000393246,
      "begin",
      "create"
    ],
    [
      0.0059985259999848495,
      "end",
      "create"
    ],
    [
      0.006001641000239033,
      "begin",
      "seed"
    ],
    [
      3.037240048000058,
      "end",
      "seed"
    ],
    [
      3.037245616000291,
      "begin",
      "steady"
    ],
    [
      3.137318475000029,
      "end",
      "steady"
    ],
    [
      3.137323352000294,
      "begin",
      "left"
    ],
    [
      3.1378861680000227,
      "end",
      "left"
    ],
    [
      3.1378888520002874,
      "begin",
      "right"
    ],
    [
      3.13794026900041,
      "end",
      "right"
    ],
    [
      3.137942853000368,
      "begin",
      "join"
    ],
    [
      3.5445620670002427,
      "end",
      "join"
    ],
    [
      3.5445666640002855,
      "begin",
      "anti"
    ],
    [
      3.628055312000015,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "create": 0.0029636749995916034,
    "seed": 3.031238406999819,
    "steady": 0.10007285899973795,
    "left": 0.0005628159997286275,
    "right": 5.141700012245565e-05,
    "join": 0.4066192139998748,
    "anti": 0.08348864799972944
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
      "VmHWM": 310036,
      "VmRSS": 310036,
      "RssAnon": 292376,
      "RssFile": 17660,
      "RssShmem": 0,
      "rchar": 10984,
      "wchar": 18555935,
      "read_bytes": 163840,
      "write_bytes": 26923008,
      "Pss": 309494,
      "Pss_Anon": 292448,
      "Pss_File": 17046,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 310616,
      "VmRSS": 310616,
      "RssAnon": 292956,
      "RssFile": 17660,
      "RssShmem": 0,
      "rchar": 10984,
      "wchar": 18592600,
      "read_bytes": 163840,
      "write_bytes": 26980352,
      "Pss": 310002,
      "Pss_Anon": 292956,
      "Pss_File": 17046,
      "Pss_Shmem": 0
    },
    "join": {
      "VmHWM": 335320,
      "VmRSS": 335320,
      "RssAnon": 316644,
      "RssFile": 18676,
      "RssShmem": 0,
      "rchar": 10984,
      "wchar": 18592734,
      "read_bytes": 163840,
      "write_bytes": 26980352,
      "Pss": 334706,
      "Pss_Anon": 316644,
      "Pss_File": 18062,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 338912,
      "VmRSS": 338912,
      "RssAnon": 320108,
      "RssFile": 18804,
      "RssShmem": 0,
      "rchar": 10984,
      "wchar": 18592783,
      "read_bytes": 163840,
      "write_bytes": 26980352,
      "Pss": 335942,
      "Pss_Anon": 317752,
      "Pss_File": 18190,
      "Pss_Shmem": 0
    },
    "between": {
      "VmHWM": 338868,
      "VmRSS": 336740,
      "RssAnon": 317936,
      "RssFile": 18804,
      "RssShmem": 0,
      "rchar": 10984,
      "wchar": 18592827,
      "read_bytes": 163840,
      "write_bytes": 26980352,
      "Pss": 336126,
      "Pss_Anon": 317936,
      "Pss_File": 18190,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 310036,
      "VmRSS": 310036,
      "RssAnon": 292376,
      "RssFile": 17660,
      "RssShmem": 0,
      "rchar": 10984,
      "wchar": 18555935,
      "read_bytes": 163840,
      "write_bytes": 26923008,
      "Pss": 309494,
      "Pss_Anon": 292448,
      "Pss_File": 17046,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 310616,
      "VmRSS": 310616,
      "RssAnon": 292956,
      "RssFile": 17660,
      "RssShmem": 0,
      "rchar": 10984,
      "wchar": 18592600,
      "read_bytes": 163840,
      "write_bytes": 26980352,
      "Pss": 310002,
      "Pss_Anon": 292956,
      "Pss_File": 17046,
      "Pss_Shmem": 0
    },
    "left": {},
    "right": {},
    "join": {
      "VmHWM": 335320,
      "VmRSS": 335320,
      "RssAnon": 316644,
      "RssFile": 18676,
      "RssShmem": 0,
      "rchar": 10984,
      "wchar": 18592734,
      "read_bytes": 163840,
      "write_bytes": 26980352
    },
    "anti": {
      "VmHWM": 338912,
      "VmRSS": 338912,
      "RssAnon": 320108,
      "RssFile": 18804,
      "RssShmem": 0,
      "rchar": 10984,
      "wchar": 18592783,
      "read_bytes": 163840,
      "write_bytes": 26980352
    }
  },
  "final_sample": {
    "VmHWM": 338868,
    "VmRSS": 336740,
    "RssAnon": 317936,
    "RssFile": 18804,
    "RssShmem": 0,
    "rchar": 10984,
    "wchar": 18592827,
    "read_bytes": 163840,
    "write_bytes": 26980352,
    "Pss": 336126,
    "Pss_Anon": 317936,
    "Pss_File": 18190,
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
  "utc": "2026-12-03T18:40:33.793116+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 74144,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.387005,
  "cpu_sys": 0.036097,
  "wall_s": 0.5478307329999552,
  "events": [
    [
      0.0027334899996276363,
      "begin",
      "reopen"
    ],
    [
      0.21444946599967807,
      "end",
      "reopen"
    ],
    [
      0.21445379199985837,
      "begin",
      "steady"
    ],
    [
      0.3260380889996668,
      "end",
      "steady"
    ],
    [
      0.32604526999966765,
      "begin",
      "left"
    ],
    [
      0.3260492859999431,
      "end",
      "left"
    ],
    [
      0.3261301669999739,
      "begin",
      "right"
    ],
    [
      0.3261331319999954,
      "end",
      "right"
    ],
    [
      0.3261352149997947,
      "begin",
      "join"
    ],
    [
      0.4838984879997952,
      "end",
      "join"
    ],
    [
      0.4839020639997216,
      "begin",
      "anti"
    ],
    [
      0.5007008659999883,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "reopen": 0.21171597600005043,
    "steady": 0.11158429699980843,
    "left": 4.016000275441911e-06,
    "right": 2.9650000215042382e-06,
    "join": 0.15776327300000048,
    "anti": 0.016798802000266733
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
      "VmHWM": 65792,
      "VmRSS": 65792,
      "RssAnon": 48940,
      "RssFile": 16852,
      "RssShmem": 0,
      "rchar": 4595672,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 65181,
      "Pss_Anon": 48940,
      "Pss_File": 16241,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 66344,
      "VmRSS": 66344,
      "RssAnon": 49232,
      "RssFile": 17112,
      "RssShmem": 0,
      "rchar": 4595928,
      "wchar": 89,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 66178,
      "Pss_Anon": 49232,
      "Pss_File": 16946,
      "Pss_Shmem": 0
    },
    "join": {
      "VmHWM": 73328,
      "VmRSS": 73328,
      "RssAnon": 54872,
      "RssFile": 18456,
      "RssShmem": 0,
      "rchar": 4595928,
      "wchar": 236,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 72714,
      "Pss_Anon": 54872,
      "Pss_File": 17842,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 74080,
      "VmRSS": 74080,
      "RssAnon": 55560,
      "RssFile": 18520,
      "RssShmem": 0,
      "rchar": 4595928,
      "wchar": 236,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "between": {
      "VmHWM": 74144,
      "VmRSS": 74020,
      "RssAnon": 55436,
      "RssFile": 18584,
      "RssShmem": 0,
      "rchar": 4595928,
      "wchar": 278,
      "read_bytes": 0,
      "write_bytes": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 65792,
      "VmRSS": 65792,
      "RssAnon": 48940,
      "RssFile": 16852,
      "RssShmem": 0,
      "rchar": 4595672,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 65181,
      "Pss_Anon": 48940,
      "Pss_File": 16241,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 66344,
      "VmRSS": 66344,
      "RssAnon": 49232,
      "RssFile": 17112,
      "RssShmem": 0,
      "rchar": 4595928,
      "wchar": 89,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 66178,
      "Pss_Anon": 49232,
      "Pss_File": 16946,
      "Pss_Shmem": 0
    },
    "left": {},
    "right": {},
    "join": {
      "VmHWM": 73328,
      "VmRSS": 73328,
      "RssAnon": 54872,
      "RssFile": 18456,
      "RssShmem": 0,
      "rchar": 4595928,
      "wchar": 236,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 72714,
      "Pss_Anon": 54872,
      "Pss_File": 17842,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 74080,
      "VmRSS": 74080,
      "RssAnon": 55560,
      "RssFile": 18520,
      "RssShmem": 0,
      "rchar": 4595928,
      "wchar": 236,
      "read_bytes": 0,
      "write_bytes": 0
    }
  },
  "final_sample": {
    "VmHWM": 74144,
    "VmRSS": 74020,
    "RssAnon": 55436,
    "RssFile": 18584,
    "RssShmem": 0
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
  "utc": "2026-12-03T18:40:33.025143+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 99176,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.357639,
  "cpu_sys": 0.067575,
  "wall_s": 0.7676048059997811,
  "events": [
    [
      0.01088176899975224,
      "begin",
      "create"
    ],
    [
      0.019693675999860716,
      "end",
      "create"
    ],
    [
      0.019698073000199656,
      "begin",
      "seed"
    ],
    [
      0.5456206339999881,
      "end",
      "seed"
    ],
    [
      0.5456274240000312,
      "begin",
      "steady"
    ],
    [
      0.645697071000086,
      "end",
      "steady"
    ],
    [
      0.6457007270000759,
      "begin",
      "left"
    ],
    [
      0.6457677680000415,
      "end",
      "left"
    ],
    [
      0.6457695099998091,
      "begin",
      "right"
    ],
    [
      0.6457721739998306,
      "end",
      "right"
    ],
    [
      0.6457737669998096,
      "begin",
      "join"
    ],
    [
      0.7180125979998593,
      "end",
      "join"
    ],
    [
      0.7180183259997648,
      "begin",
      "anti"
    ],
    [
      0.7359594750000724,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "create": 0.008811907000108476,
    "seed": 0.5259225609997884,
    "steady": 0.10006964700005483,
    "left": 6.704099996568402e-05,
    "right": 2.6640000214683823e-06,
    "join": 0.07223883100004969,
    "anti": 0.017941149000307632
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
      "read_bytes": 8192,
      "write_bytes": 0
    },
    "seed": {
      "VmHWM": 90400,
      "VmRSS": 90400,
      "RssAnon": 72404,
      "RssFile": 17996,
      "RssShmem": 0,
      "rchar": 10984,
      "wchar": 4523172,
      "read_bytes": 29556736,
      "write_bytes": 6586368,
      "Pss": 88386,
      "Pss_Anon": 71004,
      "Pss_File": 17382,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 91552,
      "VmRSS": 91552,
      "RssAnon": 73556,
      "RssFile": 17996,
      "RssShmem": 0,
      "rchar": 10984,
      "wchar": 4594912,
      "read_bytes": 29556736,
      "write_bytes": 6692864,
      "Pss": 90938,
      "Pss_Anon": 73556,
      "Pss_File": 17382,
      "Pss_Shmem": 0
    },
    "join": {
      "VmHWM": 98368,
      "VmRSS": 98368,
      "RssAnon": 79348,
      "RssFile": 19020,
      "RssShmem": 0,
      "rchar": 10984,
      "wchar": 4595045,
      "read_bytes": 29556736,
      "write_bytes": 6692864,
      "Pss": 97122,
      "Pss_Anon": 78716,
      "Pss_File": 18406,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 99080,
      "VmRSS": 99080,
      "RssAnon": 79932,
      "RssFile": 19148,
      "RssShmem": 0,
      "rchar": 10984,
      "wchar": 4595093,
      "read_bytes": 29556736,
      "write_bytes": 6692864
    },
    "between": {
      "VmHWM": 99176,
      "VmRSS": 99108,
      "RssAnon": 79832,
      "RssFile": 19276,
      "RssShmem": 0,
      "rchar": 10984,
      "wchar": 4595135,
      "read_bytes": 29556736,
      "write_bytes": 6692864,
      "Pss": 98494,
      "Pss_Anon": 79832,
      "Pss_File": 18662,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 90400,
      "VmRSS": 90400,
      "RssAnon": 72404,
      "RssFile": 17996,
      "RssShmem": 0,
      "rchar": 10984,
      "wchar": 4523172,
      "read_bytes": 29556736,
      "write_bytes": 6586368
    },
    "steady": {
      "VmHWM": 91552,
      "VmRSS": 91552,
      "RssAnon": 73556,
      "RssFile": 17996,
      "RssShmem": 0,
      "rchar": 10984,
      "wchar": 4594912,
      "read_bytes": 29556736,
      "write_bytes": 6692864,
      "Pss": 90938,
      "Pss_Anon": 73556,
      "Pss_File": 17382,
      "Pss_Shmem": 0
    },
    "left": {},
    "right": {},
    "join": {
      "VmHWM": 98368,
      "VmRSS": 98368,
      "RssAnon": 79348,
      "RssFile": 19020,
      "RssShmem": 0,
      "rchar": 10984,
      "wchar": 4595045,
      "read_bytes": 29556736,
      "write_bytes": 6692864
    },
    "anti": {
      "VmHWM": 99080,
      "VmRSS": 99080,
      "RssAnon": 79932,
      "RssFile": 19148,
      "RssShmem": 0,
      "rchar": 10984,
      "wchar": 4595093,
      "read_bytes": 29556736,
      "write_bytes": 6692864
    }
  },
  "final_sample": {
    "VmHWM": 99176,
    "VmRSS": 99108,
    "RssAnon": 79832,
    "RssFile": 19276,
    "RssShmem": 0,
    "rchar": 10984,
    "wchar": 4595135,
    "read_bytes": 29556736,
    "write_bytes": 6692864,
    "Pss": 98494,
    "Pss_Anon": 79832,
    "Pss_File": 18662,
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

<details><summary>gamma-1704-131072/reopen.json</summary>

```json
{
  "binary": "large-owner-c1704-gamma",
  "mode": "reopen",
  "n": 131072,
  "utc": "2026-12-03T18:40:42.778638+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 241364,
  "rss_accounting": "native_wait4",
  "cpu_user": 1.352122,
  "cpu_sys": 0.17468,
  "wall_s": 1.6796060249998845,
  "events": [
    [
      0.01709719500013307,
      "begin",
      "reopen"
    ],
    [
      1.0785023829998863,
      "end",
      "reopen"
    ],
    [
      1.0785062390000348,
      "begin",
      "steady"
    ],
    [
      1.1786252020001484,
      "end",
      "steady"
    ],
    [
      1.1786287370000537,
      "begin",
      "left"
    ],
    [
      1.178700053999819,
      "end",
      "left"
    ],
    [
      1.178701976999946,
      "begin",
      "right"
    ],
    [
      1.178704141000253,
      "end",
      "right"
    ],
    [
      1.1787061939999148,
      "begin",
      "join"
    ],
    [
      1.4929843039999469,
      "end",
      "join"
    ],
    [
      1.4929883200002223,
      "begin",
      "anti"
    ],
    [
      1.5807902110000214,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "reopen": 1.0614051879997533,
    "steady": 0.10011896300011358,
    "left": 7.131699976525852e-05,
    "right": 2.1640003069478553e-06,
    "join": 0.31427811000003203,
    "anti": 0.08780189099979907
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
      "VmHWM": 212628,
      "VmRSS": 212628,
      "RssAnon": 195436,
      "RssFile": 17192,
      "RssShmem": 0,
      "rchar": 18593299,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 207377,
      "Pss_Anon": 190796,
      "Pss_File": 16581,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 212884,
      "VmRSS": 212884,
      "RssAnon": 195624,
      "RssFile": 17260,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 55,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 212270,
      "Pss_Anon": 195624,
      "Pss_File": 16646,
      "Pss_Shmem": 0
    },
    "join": {
      "VmHWM": 237460,
      "VmRSS": 237460,
      "RssAnon": 218728,
      "RssFile": 18732,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 189,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 236746,
      "Pss_Anon": 218628,
      "Pss_File": 18118,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 241336,
      "VmRSS": 241336,
      "RssAnon": 222476,
      "RssFile": 18860,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 238,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 240298,
      "Pss_Anon": 222052,
      "Pss_File": 18246,
      "Pss_Shmem": 0
    },
    "between": {
      "VmHWM": 241364,
      "VmRSS": 239324,
      "RssAnon": 220336,
      "RssFile": 18988,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 282,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 238710,
      "Pss_Anon": 220336,
      "Pss_File": 18374,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 212628,
      "VmRSS": 212628,
      "RssAnon": 195436,
      "RssFile": 17192,
      "RssShmem": 0,
      "rchar": 18593299,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 212884,
      "VmRSS": 212884,
      "RssAnon": 195624,
      "RssFile": 17260,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 55,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 212270,
      "Pss_Anon": 195624,
      "Pss_File": 16646,
      "Pss_Shmem": 0
    },
    "left": {},
    "right": {},
    "join": {
      "VmHWM": 237460,
      "VmRSS": 237460,
      "RssAnon": 218728,
      "RssFile": 18732,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 189,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "anti": {
      "VmHWM": 241336,
      "VmRSS": 241336,
      "RssAnon": 222476,
      "RssFile": 18860,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 238,
      "read_bytes": 0,
      "write_bytes": 0
    }
  },
  "final_sample": {
    "VmHWM": 241364,
    "VmRSS": 239324,
    "RssAnon": 220336,
    "RssFile": 18988,
    "RssShmem": 0,
    "rchar": 18593555,
    "wchar": 282,
    "read_bytes": 0,
    "write_bytes": 0,
    "Pss": 238710,
    "Pss_Anon": 220336,
    "Pss_File": 18374,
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

<details><summary>gamma-1704-131072/seed.json</summary>

```json
{
  "binary": "large-owner-c1704-gamma",
  "mode": "seed",
  "n": 131072,
  "utc": "2026-12-03T18:40:39.117121+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 247456,
  "rss_accounting": "native_wait4",
  "cpu_user": 1.852948,
  "cpu_sys": 0.461231,
  "wall_s": 3.636470656000256,
  "events": [
    [
      0.0022735779998583894,
      "begin",
      "create"
    ],
    [
      0.005923044000155642,
      "end",
      "create"
    ],
    [
      0.005926138000177161,
      "begin",
      "seed"
    ],
    [
      2.7997143170000527,
      "end",
      "seed"
    ],
    [
      2.7997216479998315,
      "begin",
      "steady"
    ],
    [
      2.901656149000246,
      "end",
      "steady"
    ],
    [
      2.9016594839999925,
      "begin",
      "left"
    ],
    [
      2.9016614970000774,
      "end",
      "left"
    ],
    [
      2.901663120000194,
      "begin",
      "right"
    ],
    [
      2.9016651830002047,
      "end",
      "right"
    ],
    [
      2.9016670760001944,
      "begin",
      "join"
    ],
    [
      3.296724547999929,
      "end",
      "join"
    ],
    [
      3.2967298960002154,
      "begin",
      "anti"
    ],
    [
      3.4016969949998384,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "create": 0.0036494660002972523,
    "seed": 2.7937881789998755,
    "steady": 0.10193450100041446,
    "left": 2.013000084843952e-06,
    "right": 2.06300001082127e-06,
    "join": 0.39505747199973484,
    "anti": 0.10496709899962298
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
      "VmHWM": 218904,
      "VmRSS": 218904,
      "RssAnon": 200952,
      "RssFile": 17952,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18556028,
      "read_bytes": 0,
      "write_bytes": 26927104,
      "Pss": 216178,
      "Pss_Anon": 198840,
      "Pss_File": 17338,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 219296,
      "VmRSS": 219296,
      "RssAnon": 201344,
      "RssFile": 17952,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18592600,
      "read_bytes": 0,
      "write_bytes": 26980352,
      "Pss": 218686,
      "Pss_Anon": 201348,
      "Pss_File": 17338,
      "Pss_Shmem": 0
    },
    "join": {
      "VmHWM": 244048,
      "VmRSS": 244048,
      "RssAnon": 224944,
      "RssFile": 19104,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18592734,
      "read_bytes": 0,
      "write_bytes": 26980352,
      "Pss": 243434,
      "Pss_Anon": 224944,
      "Pss_File": 18490,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 247472,
      "VmRSS": 247472,
      "RssAnon": 228304,
      "RssFile": 19168,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18592783,
      "read_bytes": 0,
      "write_bytes": 26980352,
      "Pss": 245558,
      "Pss_Anon": 227004,
      "Pss_File": 18554,
      "Pss_Shmem": 0
    },
    "between": {
      "VmHWM": 247456,
      "VmRSS": 245464,
      "RssAnon": 226232,
      "RssFile": 19232,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18592827,
      "read_bytes": 0,
      "write_bytes": 26980352,
      "Pss": 244850,
      "Pss_Anon": 226232,
      "Pss_File": 18618,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 218904,
      "VmRSS": 218904,
      "RssAnon": 200952,
      "RssFile": 17952,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18556028,
      "read_bytes": 0,
      "write_bytes": 26927104
    },
    "steady": {
      "VmHWM": 219296,
      "VmRSS": 219296,
      "RssAnon": 201344,
      "RssFile": 17952,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18592600,
      "read_bytes": 0,
      "write_bytes": 26980352,
      "Pss": 218686,
      "Pss_Anon": 201348,
      "Pss_File": 17338,
      "Pss_Shmem": 0
    },
    "left": {},
    "right": {},
    "join": {
      "VmHWM": 244048,
      "VmRSS": 244048,
      "RssAnon": 224944,
      "RssFile": 19104,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18592734,
      "read_bytes": 0,
      "write_bytes": 26980352,
      "Pss": 243434,
      "Pss_Anon": 224944,
      "Pss_File": 18490,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 247456,
      "VmRSS": 246172,
      "RssAnon": 227004,
      "RssFile": 19168,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18592783,
      "read_bytes": 0,
      "write_bytes": 26980352,
      "Pss": 245558,
      "Pss_Anon": 227004,
      "Pss_File": 18554,
      "Pss_Shmem": 0
    }
  },
  "final_sample": {
    "VmHWM": 247456,
    "VmRSS": 245464,
    "RssAnon": 226232,
    "RssFile": 19232,
    "RssShmem": 0,
    "rchar": 10963,
    "wchar": 18592827,
    "read_bytes": 0,
    "write_bytes": 26980352,
    "Pss": 244850,
    "Pss_Anon": 226232,
    "Pss_File": 18618,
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

<details><summary>gamma-1704-32768/reopen.json</summary>

```json
{
  "binary": "large-owner-c1704-gamma",
  "mode": "reopen",
  "n": 32768,
  "utc": "2026-12-03T18:40:35.091486+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 74608,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.301502,
  "cpu_sys": 0.031138,
  "wall_s": 0.4384911400002238,
  "events": [
    [
      0.0031471410002268385,
      "begin",
      "reopen"
    ],
    [
      0.22167905300011626,
      "end",
      "reopen"
    ],
    [
      0.22168378000014854,
      "begin",
      "steady"
    ],
    [
      0.3217641630003527,
      "end",
      "steady"
    ],
    [
      0.3217678590003743,
      "begin",
      "left"
    ],
    [
      0.3218452150003941,
      "end",
      "left"
    ],
    [
      0.3218468770000982,
      "begin",
      "right"
    ],
    [
      0.3218489710002359,
      "end",
      "right"
    ],
    [
      0.32185053300008803,
      "begin",
      "join"
    ],
    [
      0.3878843760003292,
      "end",
      "join"
    ],
    [
      0.3878887130003932,
      "begin",
      "anti"
    ],
    [
      0.40467231299999185,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "reopen": 0.21853191199988942,
    "steady": 0.10008038300020417,
    "left": 7.735600001979037e-05,
    "right": 2.0940001377312e-06,
    "join": 0.06603384300024118,
    "anti": 0.016783599999598664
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
      "VmHWM": 65336,
      "VmRSS": 65336,
      "RssAnon": 48084,
      "RssFile": 17252,
      "RssShmem": 0,
      "rchar": 4595651,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 64773,
      "Pss_Anon": 48132,
      "Pss_File": 16641,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 66492,
      "VmRSS": 66492,
      "RssAnon": 49236,
      "RssFile": 17256,
      "RssShmem": 0,
      "rchar": 4595907,
      "wchar": 55,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 65878,
      "Pss_Anon": 49236,
      "Pss_File": 16642,
      "Pss_Shmem": 0
    },
    "join": {
      "VmHWM": 73668,
      "VmRSS": 73668,
      "RssAnon": 54876,
      "RssFile": 18792,
      "RssShmem": 0,
      "rchar": 4595907,
      "wchar": 188,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 72618,
      "Pss_Anon": 54440,
      "Pss_File": 18178,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 74480,
      "VmRSS": 74480,
      "RssAnon": 55560,
      "RssFile": 18920,
      "RssShmem": 0,
      "rchar": 4595907,
      "wchar": 236,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "between": {
      "VmHWM": 74608,
      "VmRSS": 74424,
      "RssAnon": 55440,
      "RssFile": 18984,
      "RssShmem": 0,
      "rchar": 4595907,
      "wchar": 278,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 73810,
      "Pss_Anon": 55440,
      "Pss_File": 18370,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 65336,
      "VmRSS": 65336,
      "RssAnon": 48084,
      "RssFile": 17252,
      "RssShmem": 0,
      "rchar": 4595651,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 64773,
      "Pss_Anon": 48132,
      "Pss_File": 16641,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 66492,
      "VmRSS": 66492,
      "RssAnon": 49236,
      "RssFile": 17256,
      "RssShmem": 0,
      "rchar": 4595907,
      "wchar": 55,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 65878,
      "Pss_Anon": 49236,
      "Pss_File": 16642,
      "Pss_Shmem": 0
    },
    "left": {},
    "right": {},
    "join": {
      "VmHWM": 73668,
      "VmRSS": 73668,
      "RssAnon": 54876,
      "RssFile": 18792,
      "RssShmem": 0,
      "rchar": 4595907,
      "wchar": 188,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "anti": {
      "VmHWM": 74480,
      "VmRSS": 74480,
      "RssAnon": 55560,
      "RssFile": 18920,
      "RssShmem": 0,
      "rchar": 4595907,
      "wchar": 236,
      "read_bytes": 0,
      "write_bytes": 0
    }
  },
  "final_sample": {
    "VmHWM": 74608,
    "VmRSS": 74424,
    "RssAnon": 55440,
    "RssFile": 18984,
    "RssShmem": 0,
    "rchar": 4595907,
    "wchar": 278,
    "read_bytes": 0,
    "write_bytes": 0,
    "Pss": 73810,
    "Pss_Anon": 55440,
    "Pss_File": 18370,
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

<details><summary>gamma-1704-32768/seed.json</summary>

```json
{
  "binary": "large-owner-c1704-gamma",
  "mode": "seed",
  "n": 32768,
  "utc": "2026-12-03T18:40:34.344876+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 76216,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.378539,
  "cpu_sys": 0.031202,
  "wall_s": 0.7462275969996881,
  "events": [
    [
      0.0031813619998501963,
      "begin",
      "create"
    ],
    [
      0.007142956999814487,
      "end",
      "create"
    ],
    [
      0.007146593000015855,
      "begin",
      "seed"
    ],
    [
      0.5363357920000453,
      "end",
      "seed"
    ],
    [
      0.5363413400000354,
      "begin",
      "steady"
    ],
    [
      0.6365576379998856,
      "end",
      "steady"
    ],
    [
      0.6365625250000448,
      "begin",
      "left"
    ],
    [
      0.6367183499996827,
      "end",
      "left"
    ],
    [
      0.6367204230000425,
      "begin",
      "right"
    ],
    [
      0.6367225359999793,
      "end",
      "right"
    ],
    [
      0.6367239779997362,
      "begin",
      "join"
    ],
    [
      0.7032621700000163,
      "end",
      "join"
    ],
    [
      0.7032671469996785,
      "begin",
      "anti"
    ],
    [
      0.719933349999792,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "create": 0.003961594999964291,
    "seed": 0.5291891990000295,
    "steady": 0.10021629799985021,
    "left": 0.00015582499963784358,
    "right": 2.1129999367985874e-06,
    "join": 0.0665381920002801,
    "anti": 0.016666203000113455
  },
  "phase_max": {
    "startup": {
      "VmHWM": 228,
      "VmRSS": 228,
      "RssAnon": 108,
      "RssFile": 120,
      "RssShmem": 0,
      "rchar": 956,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "seed": {
      "VmHWM": 68488,
      "VmRSS": 68488,
      "RssAnon": 50536,
      "RssFile": 17952,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4576965,
      "read_bytes": 0,
      "write_bytes": 6668288,
      "Pss": 67874,
      "Pss_Anon": 50536,
      "Pss_File": 17338,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 68680,
      "VmRSS": 68680,
      "RssAnon": 50728,
      "RssFile": 17952,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4594912,
      "read_bytes": 0,
      "write_bytes": 6692864,
      "Pss": 68066,
      "Pss_Anon": 50728,
      "Pss_File": 17338,
      "Pss_Shmem": 0
    },
    "left": {
      "VmHWM": 69192,
      "VmRSS": 69192,
      "RssAnon": 50728,
      "RssFile": 18464,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4595045,
      "read_bytes": 0,
      "write_bytes": 6692864
    },
    "join": {
      "VmHWM": 75552,
      "VmRSS": 75552,
      "RssAnon": 56448,
      "RssFile": 19104,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4595045,
      "read_bytes": 0,
      "write_bytes": 6692864,
      "Pss": 74190,
      "Pss_Anon": 55700,
      "Pss_File": 18490,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 76208,
      "VmRSS": 76208,
      "RssAnon": 57040,
      "RssFile": 19168,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4595093,
      "read_bytes": 0,
      "write_bytes": 6692864
    },
    "between": {
      "VmHWM": 76216,
      "VmRSS": 76148,
      "RssAnon": 56916,
      "RssFile": 19232,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4595135,
      "read_bytes": 0,
      "write_bytes": 6692864,
      "Pss": 75534,
      "Pss_Anon": 56916,
      "Pss_File": 18618,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 68488,
      "VmRSS": 68488,
      "RssAnon": 50536,
      "RssFile": 17952,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4576965,
      "read_bytes": 0,
      "write_bytes": 6668288,
      "Pss": 67874,
      "Pss_Anon": 50536,
      "Pss_File": 17338,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 68680,
      "VmRSS": 68680,
      "RssAnon": 50728,
      "RssFile": 17952,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4594912,
      "read_bytes": 0,
      "write_bytes": 6692864,
      "Pss": 68066,
      "Pss_Anon": 50728,
      "Pss_File": 17338,
      "Pss_Shmem": 0
    },
    "left": {
      "VmHWM": 69192,
      "VmRSS": 69192,
      "RssAnon": 50728,
      "RssFile": 18464,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4595045,
      "read_bytes": 0,
      "write_bytes": 6692864
    },
    "right": {},
    "join": {
      "VmHWM": 75552,
      "VmRSS": 75552,
      "RssAnon": 56448,
      "RssFile": 19104,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4595045,
      "read_bytes": 0,
      "write_bytes": 6692864
    },
    "anti": {
      "VmHWM": 76208,
      "VmRSS": 76208,
      "RssAnon": 57040,
      "RssFile": 19168,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4595093,
      "read_bytes": 0,
      "write_bytes": 6692864
    }
  },
  "final_sample": {
    "VmHWM": 76216,
    "VmRSS": 76148,
    "RssAnon": 56916,
    "RssFile": 19232,
    "RssShmem": 0,
    "rchar": 10963,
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
  "utc": "2026-12-03T18:40:38.822028+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 4096,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.117977,
  "cpu_sys": 0.06162,
  "wall_s": 0.2825816979998308,
  "events": [
    [
      0.004003236999778892,
      "begin",
      "reopen"
    ],
    [
      0.06525186799990479,
      "end",
      "reopen"
    ],
    [
      0.06525887799989505,
      "begin",
      "steady"
    ],
    [
      0.16536152500020762,
      "end",
      "steady"
    ],
    [
      0.1653672839997853,
      "begin",
      "left"
    ],
    [
      0.167646078999951,
      "end",
      "left"
    ],
    [
      0.16764895400001478,
      "begin",
      "right"
    ],
    [
      0.16811155899995356,
      "end",
      "right"
    ],
    [
      0.16811385199980577,
      "begin",
      "join"
    ],
    [
      0.2319031619999805,
      "end",
      "join"
    ],
    [
      0.23190711799998098,
      "begin",
      "anti"
    ],
    [
      0.281660267999996,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "reopen": 0.0612486310001259,
    "steady": 0.10010264700031257,
    "left": 0.002278795000165701,
    "right": 0.000462604999938776,
    "join": 0.06378931000017474,
    "anti": 0.04975315000001501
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
      "VmHWM": 1712,
      "VmRSS": 1712,
      "RssAnon": 272,
      "RssFile": 1440,
      "RssShmem": 0,
      "rchar": 77260064,
      "wchar": 59,
      "read_bytes": 0,
      "write_bytes": 159744,
      "Pss": 1049,
      "Pss_Anon": 272,
      "Pss_File": 777,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 2096,
      "VmRSS": 2096,
      "RssAnon": 328,
      "RssFile": 1768,
      "RssShmem": 0,
      "rchar": 100542088,
      "wchar": 103,
      "read_bytes": 0,
      "write_bytes": 192512,
      "Pss": 1433,
      "Pss_Anon": 328,
      "Pss_File": 1105,
      "Pss_Shmem": 0
    },
    "join": {
      "VmHWM": 4116,
      "VmRSS": 4116,
      "RssAnon": 2316,
      "RssFile": 1800,
      "RssShmem": 0,
      "rchar": 107873928,
      "wchar": 237,
      "read_bytes": 0,
      "write_bytes": 192512,
      "Pss": 3446,
      "Pss_Anon": 2316,
      "Pss_File": 1130,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 4116,
      "VmRSS": 4116,
      "RssAnon": 2316,
      "RssFile": 1800,
      "RssShmem": 0,
      "rchar": 111085192,
      "wchar": 286,
      "read_bytes": 0,
      "write_bytes": 192512,
      "Pss": 3446,
      "Pss_Anon": 2316,
      "Pss_File": 1130,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 1712,
      "VmRSS": 1712,
      "RssAnon": 272,
      "RssFile": 1440,
      "RssShmem": 0,
      "rchar": 77260064,
      "wchar": 59,
      "read_bytes": 0,
      "write_bytes": 159744,
      "Pss": 1049,
      "Pss_Anon": 272,
      "Pss_File": 777,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 2096,
      "VmRSS": 2096,
      "RssAnon": 328,
      "RssFile": 1768,
      "RssShmem": 0,
      "rchar": 100542088,
      "wchar": 103,
      "read_bytes": 0,
      "write_bytes": 192512,
      "Pss": 1433,
      "Pss_Anon": 328,
      "Pss_File": 1105,
      "Pss_Shmem": 0
    },
    "left": {},
    "right": {},
    "join": {
      "VmHWM": 4116,
      "VmRSS": 4116,
      "RssAnon": 2316,
      "RssFile": 1800,
      "RssShmem": 0,
      "rchar": 107873928,
      "wchar": 237,
      "read_bytes": 0,
      "write_bytes": 192512
    },
    "anti": {
      "VmHWM": 4116,
      "VmRSS": 4116,
      "RssAnon": 2316,
      "RssFile": 1800,
      "RssShmem": 0,
      "rchar": 111085192,
      "wchar": 286,
      "read_bytes": 0,
      "write_bytes": 192512
    }
  },
  "final_sample": {
    "VmHWM": 4116,
    "VmRSS": 4116,
    "RssAnon": 2316,
    "RssFile": 1800,
    "RssShmem": 0,
    "rchar": 111085192,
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
  "utc": "2026-12-03T18:40:36.320043+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 4480,
  "rss_accounting": "native_wait4",
  "cpu_user": 1.429971,
  "cpu_sys": 0.2711,
  "wall_s": 2.500055350999901,
  "events": [
    [
      0.019506015999922965,
      "begin",
      "create"
    ],
    [
      0.03516116399987368,
      "end",
      "create"
    ],
    [
      0.0351671130001705,
      "begin",
      "seed"
    ],
    [
      2.262163927000074,
      "end",
      "seed"
    ],
    [
      2.2621689739999056,
      "begin",
      "steady"
    ],
    [
      2.3620224209998923,
      "end",
      "steady"
    ],
    [
      2.3620260869997765,
      "begin",
      "left"
    ],
    [
      2.3820824559998073,
      "end",
      "left"
    ],
    [
      2.3820859409997865,
      "begin",
      "right"
    ],
    [
      2.38590252899985,
      "end",
      "right"
    ],
    [
      2.385905563000051,
      "begin",
      "join"
    ],
    [
      2.440908484999909,
      "end",
      "join"
    ],
    [
      2.440912431000015,
      "begin",
      "anti"
    ],
    [
      2.4964841269998033,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "create": 0.015655147999950714,
    "seed": 2.2269968139999037,
    "steady": 0.09985344699998677,
    "left": 0.020056369000030827,
    "right": 0.003816588000063348,
    "join": 0.05500292199985779,
    "anti": 0.05557169599978806
  },
  "phase_max": {
    "create": {
      "VmHWM": 2008,
      "VmRSS": 2008,
      "RssAnon": 332,
      "RssFile": 1676,
      "RssShmem": 0,
      "rchar": 9968,
      "wchar": 49999,
      "read_bytes": 0,
      "write_bytes": 114688
    },
    "seed": {
      "VmHWM": 4636,
      "VmRSS": 4636,
      "RssAnon": 2764,
      "RssFile": 1872,
      "RssShmem": 0,
      "rchar": 394992,
      "wchar": 100203177,
      "read_bytes": 0,
      "write_bytes": 104624128,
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
    "left": {
      "VmHWM": 4636,
      "VmRSS": 4636,
      "RssAnon": 2764,
      "RssFile": 1872,
      "RssShmem": 0,
      "rchar": 1214192,
      "wchar": 100524634,
      "read_bytes": 0,
      "write_bytes": 104955904
    },
    "join": {
      "VmHWM": 4644,
      "VmRSS": 4644,
      "RssAnon": 2764,
      "RssFile": 1880,
      "RssShmem": 0,
      "rchar": 7771888,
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
      "rchar": 10786544,
      "wchar": 100524783,
      "read_bytes": 0,
      "write_bytes": 104955904,
      "Pss": 3963,
      "Pss_Anon": 2764,
      "Pss_File": 1199,
      "Pss_Shmem": 0
    },
    "between": {
      "VmHWM": 4548,
      "VmRSS": 4548,
      "RssAnon": 2764,
      "RssFile": 1784,
      "RssShmem": 0,
      "rchar": 11589360,
      "wchar": 100524814,
      "read_bytes": 0,
      "write_bytes": 104955904
    }
  },
  "phase_end": {
    "create": {
      "VmHWM": 2008,
      "VmRSS": 2008,
      "RssAnon": 332,
      "RssFile": 1676,
      "RssShmem": 0,
      "rchar": 9968,
      "wchar": 49999,
      "read_bytes": 0,
      "write_bytes": 114688
    },
    "seed": {
      "VmHWM": 4636,
      "VmRSS": 4636,
      "RssAnon": 2764,
      "RssFile": 1872,
      "RssShmem": 0,
      "rchar": 394992,
      "wchar": 100203177,
      "read_bytes": 0,
      "write_bytes": 104624128,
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
    "left": {
      "VmHWM": 4636,
      "VmRSS": 4636,
      "RssAnon": 2764,
      "RssFile": 1872,
      "RssShmem": 0,
      "rchar": 1214192,
      "wchar": 100524634,
      "read_bytes": 0,
      "write_bytes": 104955904
    },
    "right": {},
    "join": {
      "VmHWM": 4644,
      "VmRSS": 4644,
      "RssAnon": 2764,
      "RssFile": 1880,
      "RssShmem": 0,
      "rchar": 7771888,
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
      "rchar": 10786544,
      "wchar": 100524783,
      "read_bytes": 0,
      "write_bytes": 104955904
    }
  },
  "final_sample": {
    "VmHWM": 4548,
    "VmRSS": 4548,
    "RssAnon": 2764,
    "RssFile": 1784,
    "RssShmem": 0,
    "rchar": 11589360,
    "wchar": 100524814,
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
  "utc": "2026-12-03T18:40:36.116967+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 2944,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.023475,
  "cpu_sys": 0.03534,
  "wall_s": 0.18798609499981467,
  "events": [
    [
      0.003715214999829186,
      "begin",
      "reopen"
    ],
    [
      0.010188486000060948,
      "end",
      "reopen"
    ],
    [
      0.010191759999997885,
      "begin",
      "steady"
    ],
    [
      0.13205262400015272,
      "end",
      "steady"
    ],
    [
      0.1320594839999103,
      "begin",
      "left"
    ],
    [
      0.1338606620001883,
      "end",
      "left"
    ],
    [
      0.13386903499986147,
      "begin",
      "right"
    ],
    [
      0.13800868699991042,
      "end",
      "right"
    ],
    [
      0.1381930249999641,
      "begin",
      "join"
    ],
    [
      0.15517040499980794,
      "end",
      "join"
    ],
    [
      0.15517449200024203,
      "begin",
      "anti"
    ],
    [
      0.17040996400010044,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "reopen": 0.006473271000231762,
    "steady": 0.12186086400015483,
    "left": 0.0018011780002780142,
    "right": 0.0041396520000489545,
    "join": 0.016977379999843834,
    "anti": 0.015235471999858419
  },
  "phase_max": {
    "startup": {
      "VmHWM": 164,
      "VmRSS": 164,
      "RssAnon": 100,
      "RssFile": 64,
      "RssShmem": 0,
      "rchar": 0,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 2132,
      "VmRSS": 2132,
      "RssAnon": 492,
      "RssFile": 1640,
      "RssShmem": 0,
      "rchar": 24547104,
      "wchar": 105,
      "read_bytes": 0,
      "write_bytes": 61440,
      "Pss": 1537,
      "Pss_Anon": 560,
      "Pss_File": 977,
      "Pss_Shmem": 0
    },
    "left": {
      "VmHWM": 2416,
      "VmRSS": 2416,
      "RssAnon": 776,
      "RssFile": 1640,
      "RssShmem": 0,
      "rchar": 24772384,
      "wchar": 105,
      "read_bytes": 0,
      "write_bytes": 61440
    },
    "join": {
      "VmHWM": 2972,
      "VmRSS": 2972,
      "RssAnon": 1300,
      "RssFile": 1672,
      "RssShmem": 0,
      "rchar": 25272096,
      "wchar": 204,
      "read_bytes": 0,
      "write_bytes": 61440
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
      "write_bytes": 61440,
      "Pss": 2302,
      "Pss_Anon": 1300,
      "Pss_File": 1002,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {},
    "steady": {
      "VmHWM": 2132,
      "VmRSS": 2132,
      "RssAnon": 492,
      "RssFile": 1640,
      "RssShmem": 0,
      "rchar": 24547104,
      "wchar": 105,
      "read_bytes": 0,
      "write_bytes": 61440,
      "Pss": 1537,
      "Pss_Anon": 560,
      "Pss_File": 977,
      "Pss_Shmem": 0
    },
    "left": {
      "VmHWM": 2416,
      "VmRSS": 2416,
      "RssAnon": 776,
      "RssFile": 1640,
      "RssShmem": 0,
      "rchar": 24772384,
      "wchar": 105,
      "read_bytes": 0,
      "write_bytes": 61440
    },
    "right": {},
    "join": {
      "VmHWM": 2972,
      "VmRSS": 2972,
      "RssAnon": 1300,
      "RssFile": 1672,
      "RssShmem": 0,
      "rchar": 25272096,
      "wchar": 204,
      "read_bytes": 0,
      "write_bytes": 61440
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
      "write_bytes": 61440,
      "Pss": 2302,
      "Pss_Anon": 1300,
      "Pss_File": 1002,
      "Pss_Shmem": 0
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
    "write_bytes": 61440,
    "Pss": 2302,
    "Pss_Anon": 1300,
    "Pss_File": 1002,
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

<details><summary>gamma-sqlite-32768/seed.json</summary>

```json
{
  "binary": "large-gamma-sqlite",
  "mode": "seed",
  "n": 32768,
  "utc": "2026-12-03T18:40:35.531020+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 4352,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.33142,
  "cpu_sys": 0.016403,
  "wall_s": 0.5855541490000178,
  "events": [
    [
      0.0028389379999680386,
      "begin",
      "create"
    ],
    [
      0.011383952999949543,
      "end",
      "create"
    ],
    [
      0.01138780900009806,
      "begin",
      "seed"
    ],
    [
      0.46255436199999167,
      "end",
      "seed"
    ],
    [
      0.4625599810001404,
      "begin",
      "steady"
    ],
    [
      0.5626628479999454,
      "end",
      "steady"
    ],
    [
      0.5626674449999882,
      "begin",
      "left"
    ],
    [
      0.5629712420000033,
      "end",
      "left"
    ],
    [
      0.5629734050003208,
      "begin",
      "right"
    ],
    [
      0.5630591340000137,
      "end",
      "right"
    ],
    [
      0.5630610670000351,
      "begin",
      "join"
    ],
    [
      0.5740609220001716,
      "end",
      "join"
    ],
    [
      0.57406374600032,
      "begin",
      "anti"
    ],
    [
      0.58482040600029,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "create": 0.008545014999981504,
    "seed": 0.4511665529998936,
    "steady": 0.10010286699980497,
    "left": 0.00030379700001503807,
    "right": 8.572899969294667e-05,
    "join": 0.01099985500013645,
    "anti": 0.010756659999969997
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
      "read_bytes": 32768,
      "write_bytes": 25427968,
      "Pss": 3814,
      "Pss_Anon": 2748,
      "Pss_File": 1066,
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
      "wchar": 24259389,
      "read_bytes": 32768,
      "write_bytes": 25427968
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
      "wchar": 23876001,
      "read_bytes": 32768,
      "write_bytes": 25026560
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
      "Pss": 3811,
      "Pss_Anon": 2748,
      "Pss_File": 1063,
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
      "wchar": 24259389,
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
    "wchar": 24259389,
    "read_bytes": 32768,
    "write_bytes": 25427968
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

<details><summary>scalar-1703-1000000/reopen.json</summary>

```json
{
  "binary": "large-next-scalar",
  "mode": "reopen",
  "n": 1000000,
  "utc": "2026-12-03T18:45:24.583330+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 2105744,
  "rss_accounting": "native_wait4",
  "cpu_user": 43.410695,
  "cpu_sys": 3.673723,
  "wall_s": 61.85764264000045,
  "events": [
    [
      0.02726557500045601,
      "begin",
      "reopen"
    ],
    [
      58.09104443000069,
      "end",
      "reopen"
    ],
    [
      58.09105133000048,
      "begin",
      "steady"
    ],
    [
      58.208204411000224,
      "end",
      "steady"
    ],
    [
      58.208210189000056,
      "begin",
      "verify"
    ],
    [
      58.96772753799996,
      "end",
      "verify"
    ],
    [
      58.9677330960003,
      "begin",
      "close"
    ],
    [
      61.780574926000554,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "reopen": 58.06377885500024,
    "steady": 0.11715308099974209,
    "verify": 0.759517348999907,
    "close": 2.8128418300002522
  },
  "phase_max": {
    "startup": {
      "VmHWM": 1048,
      "VmRSS": 1048,
      "RssAnon": 300,
      "RssFile": 748,
      "RssShmem": 0,
      "rchar": 4868,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "reopen": {
      "VmHWM": 1973516,
      "VmRSS": 1973516,
      "RssAnon": 1956264,
      "RssFile": 17252,
      "RssShmem": 0,
      "rchar": 293658611,
      "wchar": 19,
      "read_bytes": 393216,
      "write_bytes": 0,
      "Pss": 1972409,
      "Pss_Anon": 1955772,
      "Pss_File": 16638,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 1974504,
      "VmRSS": 1974504,
      "RssAnon": 1956264,
      "RssFile": 18240,
      "RssShmem": 0,
      "rchar": 293658867,
      "wchar": 129,
      "read_bytes": 466944,
      "write_bytes": 0,
      "Pss": 1973885,
      "Pss_Anon": 1956264,
      "Pss_File": 17621,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 2105752,
      "VmRSS": 2105752,
      "RssAnon": 2086812,
      "RssFile": 18940,
      "RssShmem": 0,
      "rchar": 293658867,
      "wchar": 239,
      "read_bytes": 466944,
      "write_bytes": 0,
      "Pss": 2105069,
      "Pss_Anon": 2086812,
      "Pss_File": 18257,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 2105744,
      "VmRSS": 2082312,
      "RssAnon": 2063372,
      "RssFile": 18940,
      "RssShmem": 0,
      "rchar": 293658867,
      "wchar": 288,
      "read_bytes": 466944,
      "write_bytes": 0,
      "Pss": 2081693,
      "Pss_Anon": 2063372,
      "Pss_File": 18321,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 1973516,
      "VmRSS": 1973516,
      "RssAnon": 1956264,
      "RssFile": 17252,
      "RssShmem": 0,
      "rchar": 293658611,
      "wchar": 19,
      "read_bytes": 393216,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 1974504,
      "VmRSS": 1974504,
      "RssAnon": 1956264,
      "RssFile": 18240,
      "RssShmem": 0,
      "rchar": 293658867,
      "wchar": 129,
      "read_bytes": 466944,
      "write_bytes": 0,
      "Pss": 1973885,
      "Pss_Anon": 1956264,
      "Pss_File": 17621,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 2105752,
      "VmRSS": 2105752,
      "RssAnon": 2086812,
      "RssFile": 18940,
      "RssShmem": 0,
      "rchar": 293658867,
      "wchar": 239,
      "read_bytes": 466944,
      "write_bytes": 0
    },
    "close": {
      "VmHWM": 2105744,
      "VmRSS": 1975280,
      "RssAnon": 1956356,
      "RssFile": 18924,
      "RssShmem": 0,
      "rchar": 293658867,
      "wchar": 288,
      "read_bytes": 466944,
      "write_bytes": 0
    }
  },
  "final_sample": {
    "VmHWM": 2105744,
    "VmRSS": 1975280,
    "RssAnon": 1956356,
    "RssFile": 18924,
    "RssShmem": 0,
    "rchar": 293658867,
    "wchar": 288,
    "read_bytes": 466944,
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
  "utc": "2026-12-03T18:43:34.758876+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 2655288,
  "rss_accounting": "native_wait4",
  "cpu_user": 65.834696,
  "cpu_sys": 8.07949,
  "wall_s": 109.74454488500032,
  "events": [
    [
      0.002699075999771594,
      "begin",
      "create"
    ],
    [
      0.007041261000267696,
      "end",
      "create"
    ],
    [
      0.00704519699957018,
      "begin",
      "seed"
    ],
    [
      105.79796856099983,
      "end",
      "seed"
    ],
    [
      105.79797466000036,
      "begin",
      "steady"
    ],
    [
      105.88487830400027,
      "end",
      "steady"
    ],
    [
      105.88488372200027,
      "begin",
      "verify"
    ],
    [
      106.76240552499985,
      "end",
      "verify"
    ],
    [
      106.76240935100031,
      "begin",
      "close"
    ]
  ],
  "phase_s": {
    "create": 0.0043421850004961016,
    "seed": 105.79092336400026,
    "steady": 0.08690364399990358,
    "verify": 0.8775218029995813
  },
  "phase_max": {
    "startup": {
      "VmHWM": 208,
      "VmRSS": 208,
      "RssAnon": 104,
      "RssFile": 104,
      "RssShmem": 0,
      "rchar": 956,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "seed": {
      "VmHWM": 2522808,
      "VmRSS": 2522808,
      "RssAnon": 2503828,
      "RssFile": 19004,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 293638917,
      "read_bytes": 57344,
      "write_bytes": 357617664,
      "Pss": 2522289,
      "Pss_Anon": 2503928,
      "Pss_File": 18387,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 2522968,
      "VmRSS": 2522968,
      "RssAnon": 2503928,
      "RssFile": 19040,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 293658349,
      "read_bytes": 57344,
      "write_bytes": 357646336,
      "Pss": 2522349,
      "Pss_Anon": 2503928,
      "Pss_File": 18421,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 2655440,
      "VmRSS": 2655440,
      "RssAnon": 2636272,
      "RssFile": 19168,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 293658459,
      "read_bytes": 57344,
      "write_bytes": 357646336,
      "Pss": 2654821,
      "Pss_Anon": 2636272,
      "Pss_File": 18549,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 2655288,
      "VmRSS": 2632064,
      "RssAnon": 2612832,
      "RssFile": 19232,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 293658508,
      "read_bytes": 57344,
      "write_bytes": 357646336,
      "Pss": 2631456,
      "Pss_Anon": 2612832,
      "Pss_File": 18624,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 2522808,
      "VmRSS": 2522808,
      "RssAnon": 2503828,
      "RssFile": 18980,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 293638917,
      "read_bytes": 57344,
      "write_bytes": 357617664,
      "Pss": 2522289,
      "Pss_Anon": 2503928,
      "Pss_File": 18361,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 2522968,
      "VmRSS": 2522968,
      "RssAnon": 2503928,
      "RssFile": 19040,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 293658349,
      "read_bytes": 57344,
      "write_bytes": 357646336,
      "Pss": 2522349,
      "Pss_Anon": 2503928,
      "Pss_File": 18421,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 2655288,
      "VmRSS": 2632000,
      "RssAnon": 2612832,
      "RssFile": 19168,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 293658459,
      "read_bytes": 57344,
      "write_bytes": 357646336
    }
  },
  "final_sample": {
    "VmHWM": 2655288,
    "VmRSS": 2632064,
    "RssAnon": 2612832,
    "RssFile": 19232,
    "RssShmem": 0,
    "rchar": 10847,
    "wchar": 293658508,
    "read_bytes": 57344,
    "write_bytes": 357646336,
    "Pss": 2631456,
    "Pss_Anon": 2612832,
    "Pss_File": 18624,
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
  "utc": "2026-12-03T18:39:54.796414+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 291052,
  "rss_accounting": "native_wait4",
  "cpu_user": 2.74018,
  "cpu_sys": 0.359233,
  "wall_s": 3.3389137780000055,
  "events": [
    [
      0.02786495999998806,
      "begin",
      "reopen"
    ],
    [
      2.8659079700000802,
      "end",
      "reopen"
    ],
    [
      2.8659124559999327,
      "begin",
      "steady"
    ],
    [
      2.966384264000226,
      "end",
      "steady"
    ],
    [
      2.9663904839999304,
      "begin",
      "verify"
    ],
    [
      3.0447545100000752,
      "end",
      "verify"
    ],
    [
      3.0447585160000017,
      "begin",
      "close"
    ],
    [
      3.326186685999801,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "reopen": 2.838043010000092,
    "steady": 0.1004718080002931,
    "verify": 0.0783640260001448,
    "close": 0.28142816999979914
  },
  "phase_max": {
    "startup": {
      "VmHWM": 1736,
      "VmRSS": 1736,
      "RssAnon": 360,
      "RssFile": 1376,
      "RssShmem": 0,
      "rchar": 7774,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "reopen": {
      "VmHWM": 272504,
      "VmRSS": 272504,
      "RssAnon": 255684,
      "RssFile": 16820,
      "RssShmem": 0,
      "rchar": 38512414,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 269697,
      "Pss_Anon": 253488,
      "Pss_File": 16209,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 273864,
      "VmRSS": 273864,
      "RssAnon": 255964,
      "RssFile": 17900,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 124,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 273250,
      "Pss_Anon": 255964,
      "Pss_File": 17286,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 291124,
      "VmRSS": 291124,
      "RssAnon": 272840,
      "RssFile": 18284,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 229,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 283926,
      "Pss_Anon": 266256,
      "Pss_File": 17670,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 291052,
      "VmRSS": 288048,
      "RssAnon": 269764,
      "RssFile": 18476,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 277,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 273886,
      "Pss_Anon": 256024,
      "Pss_File": 17862,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 272504,
      "VmRSS": 272504,
      "RssAnon": 255684,
      "RssFile": 16820,
      "RssShmem": 0,
      "rchar": 38512414,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 273864,
      "VmRSS": 273864,
      "RssAnon": 255964,
      "RssFile": 17900,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 124,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 273250,
      "Pss_Anon": 255964,
      "Pss_File": 17286,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 291124,
      "VmRSS": 291124,
      "RssAnon": 272840,
      "RssFile": 18284,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 229,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "close": {
      "VmHWM": 291052,
      "VmRSS": 274500,
      "RssAnon": 256024,
      "RssFile": 18476,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 277,
      "read_bytes": 0,
      "write_bytes": 0
    }
  },
  "final_sample": {
    "VmHWM": 291052,
    "VmRSS": 274500,
    "RssAnon": 256024,
    "RssFile": 18476,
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
  "utc": "2026-12-03T18:39:47.531028+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 364256,
  "rss_accounting": "native_wait4",
  "cpu_user": 4.478537,
  "cpu_sys": 1.089699,
  "wall_s": 7.2587846809997245,
  "events": [
    [
      0.0024413199998889468,
      "begin",
      "create"
    ],
    [
      0.005758977999903436,
      "end",
      "create"
    ],
    [
      0.005762422999850969,
      "begin",
      "seed"
    ],
    [
      6.795097035999788,
      "end",
      "seed"
    ],
    [
      6.795106390000001,
      "begin",
      "steady"
    ],
    [
      6.895822679999583,
      "end",
      "steady"
    ],
    [
      6.895826685999964,
      "begin",
      "verify"
    ],
    [
      6.971772877999683,
      "end",
      "verify"
    ],
    [
      6.971779598000012,
      "begin",
      "close"
    ],
    [
      7.239579128999594,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "create": 0.0033176580000144895,
    "seed": 6.789334612999937,
    "steady": 0.10071628999958193,
    "verify": 0.0759461919997193,
    "close": 0.2677995309995822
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
      "VmHWM": 347020,
      "VmRSS": 347020,
      "RssAnon": 327916,
      "RssFile": 19104,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38474058,
      "read_bytes": 0,
      "write_bytes": 46854144,
      "Pss": 346530,
      "Pss_Anon": 328040,
      "Pss_File": 18490,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 347504,
      "VmRSS": 347504,
      "RssAnon": 328400,
      "RssFile": 19104,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511874,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 346890,
      "Pss_Anon": 328400,
      "Pss_File": 18490,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 363632,
      "VmRSS": 363632,
      "RssAnon": 344528,
      "RssFile": 19104,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511979,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 360466,
      "Pss_Anon": 341976,
      "Pss_File": 18490,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 364256,
      "VmRSS": 361304,
      "RssAnon": 342200,
      "RssFile": 19104,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38512027,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 360690,
      "Pss_Anon": 342200,
      "Pss_File": 18490,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 347020,
      "VmRSS": 347020,
      "RssAnon": 327916,
      "RssFile": 19104,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38474058,
      "read_bytes": 0,
      "write_bytes": 46854144,
      "Pss": 346530,
      "Pss_Anon": 328040,
      "Pss_File": 18490,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 347504,
      "VmRSS": 347504,
      "RssAnon": 328400,
      "RssFile": 19104,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511874,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 346890,
      "Pss_Anon": 328400,
      "Pss_File": 18490,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 363632,
      "VmRSS": 363632,
      "RssAnon": 344528,
      "RssFile": 19104,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511979,
      "read_bytes": 0,
      "write_bytes": 46903296
    },
    "close": {
      "VmHWM": 364256,
      "VmRSS": 361304,
      "RssAnon": 342200,
      "RssFile": 19104,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38512027,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 360690,
      "Pss_Anon": 342200,
      "Pss_File": 18490,
      "Pss_Shmem": 0
    }
  },
  "final_sample": {
    "VmHWM": 364256,
    "VmRSS": 361304,
    "RssAnon": 342200,
    "RssFile": 19104,
    "RssShmem": 0,
    "rchar": 10847,
    "wchar": 38512027,
    "read_bytes": 0,
    "write_bytes": 46903296,
    "Pss": 360690,
    "Pss_Anon": 342200,
    "Pss_File": 18490,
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

<details><summary>scalar-1703-131072-repeat/reopen.json</summary>

```json
{
  "binary": "large-next-scalar",
  "mode": "reopen",
  "n": 131072,
  "utc": "2026-12-03T18:40:29.847786+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 291624,
  "rss_accounting": "native_wait4",
  "cpu_user": 2.835807,
  "cpu_sys": 0.140387,
  "wall_s": 3.1705629190000764,
  "events": [
    [
      0.0030104359998404107,
      "begin",
      "reopen"
    ],
    [
      2.7734652100002677,
      "end",
      "reopen"
    ],
    [
      2.7734694860000673,
      "begin",
      "steady"
    ],
    [
      2.87381789400024,
      "end",
      "steady"
    ],
    [
      2.8738217690001875,
      "begin",
      "verify"
    ],
    [
      2.8997126919998664,
      "end",
      "verify"
    ],
    [
      2.899717037999835,
      "begin",
      "close"
    ],
    [
      3.1581811239998387,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "reopen": 2.7704547740004273,
    "steady": 0.10034840800017264,
    "verify": 0.025890922999678878,
    "close": 0.2584640860000036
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
      "VmHWM": 272956,
      "VmRSS": 272956,
      "RssAnon": 255540,
      "RssFile": 17416,
      "RssShmem": 0,
      "rchar": 38512414,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 272461,
      "Pss_Anon": 255656,
      "Pss_File": 16805,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 274300,
      "VmRSS": 274300,
      "RssAnon": 255956,
      "RssFile": 18344,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 124,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 273686,
      "Pss_Anon": 255956,
      "Pss_File": 17730,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 291560,
      "VmRSS": 291560,
      "RssAnon": 272832,
      "RssFile": 18728,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 229,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "close": {
      "VmHWM": 291624,
      "VmRSS": 288612,
      "RssAnon": 269756,
      "RssFile": 18856,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 277,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 274270,
      "Pss_Anon": 256028,
      "Pss_File": 18242,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 272956,
      "VmRSS": 272956,
      "RssAnon": 255540,
      "RssFile": 17416,
      "RssShmem": 0,
      "rchar": 38512414,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 272461,
      "Pss_Anon": 255656,
      "Pss_File": 16805,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 274300,
      "VmRSS": 274300,
      "RssAnon": 255956,
      "RssFile": 18344,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 124,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 273686,
      "Pss_Anon": 255956,
      "Pss_File": 17730,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 291560,
      "VmRSS": 291560,
      "RssAnon": 272832,
      "RssFile": 18728,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 229,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "close": {
      "VmHWM": 291624,
      "VmRSS": 274884,
      "RssAnon": 256028,
      "RssFile": 18856,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 277,
      "read_bytes": 0,
      "write_bytes": 0
    }
  },
  "final_sample": {
    "VmHWM": 291624,
    "VmRSS": 274884,
    "RssAnon": 256028,
    "RssFile": 18856,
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

<details><summary>scalar-1703-131072-repeat/seed.json</summary>

```json
{
  "binary": "large-next-scalar",
  "mode": "seed",
  "n": 131072,
  "utc": "2026-12-03T18:40:22.913290+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 364388,
  "rss_accounting": "native_wait4",
  "cpu_user": 4.724696,
  "cpu_sys": 0.76487,
  "wall_s": 6.93373504200008,
  "events": [
    [
      0.0022791070000494074,
      "begin",
      "create"
    ],
    [
      0.0062768970001343405,
      "end",
      "create"
    ],
    [
      0.006279930999880889,
      "begin",
      "seed"
    ],
    [
      6.451809555000182,
      "end",
      "seed"
    ],
    [
      6.451816576000056,
      "begin",
      "steady"
    ],
    [
      6.552196895000179,
      "end",
      "steady"
    ],
    [
      6.552201382000021,
      "begin",
      "verify"
    ],
    [
      6.630634823000037,
      "end",
      "verify"
    ],
    [
      6.630638909000027,
      "begin",
      "close"
    ],
    [
      6.916568946000098,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "create": 0.003997790000084933,
    "seed": 6.445529624000301,
    "steady": 0.10038031900012356,
    "verify": 0.07843344100001559,
    "close": 0.285930037000071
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
      "VmHWM": 346816,
      "VmRSS": 346816,
      "RssAnon": 327772,
      "RssFile": 19044,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38436566,
      "read_bytes": 0,
      "write_bytes": 46809088,
      "Pss": 345606,
      "Pss_Anon": 327176,
      "Pss_File": 18430,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 347512,
      "VmRSS": 347512,
      "RssAnon": 328404,
      "RssFile": 19108,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511874,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 346898,
      "Pss_Anon": 328404,
      "Pss_File": 18494,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 364516,
      "VmRSS": 364516,
      "RssAnon": 345280,
      "RssFile": 19236,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511979,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 360122,
      "Pss_Anon": 341500,
      "Pss_File": 18622,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 364388,
      "VmRSS": 361504,
      "RssAnon": 342204,
      "RssFile": 19300,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38512027,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 360890,
      "Pss_Anon": 342204,
      "Pss_File": 18686,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 346816,
      "VmRSS": 346816,
      "RssAnon": 327772,
      "RssFile": 19044,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38436566,
      "read_bytes": 0,
      "write_bytes": 46809088
    },
    "steady": {
      "VmHWM": 347512,
      "VmRSS": 347512,
      "RssAnon": 328404,
      "RssFile": 19108,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511874,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 346898,
      "Pss_Anon": 328404,
      "Pss_File": 18494,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 364516,
      "VmRSS": 364516,
      "RssAnon": 345280,
      "RssFile": 19236,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511979,
      "read_bytes": 0,
      "write_bytes": 46903296
    },
    "close": {
      "VmHWM": 364388,
      "VmRSS": 361504,
      "RssAnon": 342204,
      "RssFile": 19300,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38512027,
      "read_bytes": 0,
      "write_bytes": 46903296
    }
  },
  "final_sample": {
    "VmHWM": 364388,
    "VmRSS": 361504,
    "RssAnon": 342204,
    "RssFile": 19300,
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

<details><summary>scalar-1703-32768/reopen.json</summary>

```json
{
  "binary": "large-next-scalar",
  "mode": "reopen",
  "n": 32768,
  "utc": "2026-12-03T18:39:47.006691+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 86700,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.381042,
  "cpu_sys": 0.037867,
  "wall_s": 0.5229652749999332,
  "events": [
    [
      0.002464414999849396,
      "begin",
      "reopen"
    ],
    [
      0.3686980490001588,
      "end",
      "reopen"
    ],
    [
      0.36870381800008545,
      "begin",
      "steady"
    ],
    [
      0.469013356999767,
      "end",
      "steady"
    ],
    [
      0.46901738299993667,
      "begin",
      "verify"
    ],
    [
      0.47721634900017307,
      "end",
      "verify"
    ],
    [
      0.4772255130001213,
      "begin",
      "close"
    ],
    [
      0.5204296430001705,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "reopen": 0.3662336340003094,
    "steady": 0.10030953899968154,
    "verify": 0.008198966000236396,
    "close": 0.04320413000004919
  },
  "phase_max": {
    "startup": {
      "VmHWM": 168,
      "VmRSS": 168,
      "RssAnon": 100,
      "RssFile": 68,
      "RssShmem": 0,
      "rchar": 0,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "reopen": {
      "VmHWM": 80936,
      "VmRSS": 80936,
      "RssAnon": 64120,
      "RssFile": 16816,
      "RssShmem": 0,
      "rchar": 9647134,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 76649,
      "Pss_Anon": 60444,
      "Pss_File": 16205,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 82464,
      "VmRSS": 82464,
      "RssAnon": 64564,
      "RssFile": 17900,
      "RssShmem": 0,
      "rchar": 9647390,
      "wchar": 121,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 81850,
      "Pss_Anon": 64564,
      "Pss_File": 17286,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 86700,
      "VmRSS": 86172,
      "RssAnon": 67824,
      "RssFile": 18476,
      "RssShmem": 0,
      "rchar": 9647390,
      "wchar": 270,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 82498,
      "Pss_Anon": 64636,
      "Pss_File": 17862,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 80936,
      "VmRSS": 80936,
      "RssAnon": 64120,
      "RssFile": 16816,
      "RssShmem": 0,
      "rchar": 9647134,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 82464,
      "VmRSS": 82464,
      "RssAnon": 64564,
      "RssFile": 17900,
      "RssShmem": 0,
      "rchar": 9647390,
      "wchar": 121,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 81850,
      "Pss_Anon": 64564,
      "Pss_File": 17286,
      "Pss_Shmem": 0
    },
    "verify": {},
    "close": {
      "VmHWM": 86700,
      "VmRSS": 83112,
      "RssAnon": 64636,
      "RssFile": 18476,
      "RssShmem": 0,
      "rchar": 9647390,
      "wchar": 270,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 82498,
      "Pss_Anon": 64636,
      "Pss_File": 17862,
      "Pss_Shmem": 0
    }
  },
  "final_sample": {
    "VmHWM": 86700,
    "VmRSS": 83112,
    "RssAnon": 64636,
    "RssFile": 18476,
    "RssShmem": 0,
    "rchar": 9647390,
    "wchar": 270,
    "read_bytes": 0,
    "write_bytes": 0,
    "Pss": 82498,
    "Pss_Anon": 64636,
    "Pss_File": 17862,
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

<details><summary>scalar-1703-32768/seed.json</summary>

```json
{
  "binary": "large-next-scalar",
  "mode": "seed",
  "n": 32768,
  "utc": "2026-12-03T18:39:45.677001+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 105832,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.819534,
  "cpu_sys": 0.109006,
  "wall_s": 1.3292537259999335,
  "events": [
    [
      0.0030087630002526566,
      "begin",
      "create"
    ],
    [
      0.007169278000219492,
      "end",
      "create"
    ],
    [
      0.0071731339999132615,
      "begin",
      "seed"
    ],
    [
      1.1427743389999705,
      "end",
      "seed"
    ],
    [
      1.142779346000225,
      "begin",
      "steady"
    ],
    [
      1.2430252350000046,
      "end",
      "steady"
    ],
    [
      1.2430302430002484,
      "begin",
      "verify"
    ],
    [
      1.2635912820001067,
      "end",
      "verify"
    ],
    [
      1.263594918000308,
      "begin",
      "close"
    ],
    [
      1.3229628190001677,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "create": 0.004160514999966836,
    "seed": 1.1356012050000572,
    "steady": 0.10024588899977971,
    "verify": 0.020561038999858283,
    "close": 0.05936790099985956
  },
  "phase_max": {
    "startup": {
      "VmHWM": 228,
      "VmRSS": 228,
      "RssAnon": 108,
      "RssFile": 120,
      "RssShmem": 0,
      "rchar": 1020,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "seed": {
      "VmHWM": 102108,
      "VmRSS": 102108,
      "RssAnon": 82740,
      "RssFile": 19368,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 9646521,
      "read_bytes": 0,
      "write_bytes": 11747328,
      "Pss": 99270,
      "Pss_Anon": 80516,
      "Pss_File": 18754,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 102108,
      "VmRSS": 102108,
      "RssAnon": 82740,
      "RssFile": 19368,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 9646550,
      "read_bytes": 0,
      "write_bytes": 11747328,
      "Pss": 101494,
      "Pss_Anon": 82740,
      "Pss_File": 18754,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 104336,
      "VmRSS": 104336,
      "RssAnon": 84968,
      "RssFile": 19368,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 9646652,
      "read_bytes": 0,
      "write_bytes": 11747328
    },
    "close": {
      "VmHWM": 105832,
      "VmRSS": 105148,
      "RssAnon": 85780,
      "RssFile": 19368,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 9646699,
      "read_bytes": 0,
      "write_bytes": 11747328,
      "Pss": 104534,
      "Pss_Anon": 85780,
      "Pss_File": 18754,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 102108,
      "VmRSS": 102108,
      "RssAnon": 82740,
      "RssFile": 19368,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 9646521,
      "read_bytes": 0,
      "write_bytes": 11747328
    },
    "steady": {
      "VmHWM": 102108,
      "VmRSS": 102108,
      "RssAnon": 82740,
      "RssFile": 19368,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 9646550,
      "read_bytes": 0,
      "write_bytes": 11747328,
      "Pss": 101494,
      "Pss_Anon": 82740,
      "Pss_File": 18754,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 104336,
      "VmRSS": 104336,
      "RssAnon": 84968,
      "RssFile": 19368,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 9646652,
      "read_bytes": 0,
      "write_bytes": 11747328
    },
    "close": {
      "VmHWM": 105832,
      "VmRSS": 105148,
      "RssAnon": 85780,
      "RssFile": 19368,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 9646699,
      "read_bytes": 0,
      "write_bytes": 11747328
    }
  },
  "final_sample": {
    "VmHWM": 105832,
    "VmRSS": 105148,
    "RssAnon": 85780,
    "RssFile": 19368,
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
  "utc": "2026-12-03T18:39:42.264605+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 27492,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.036426,
  "cpu_sys": 0.0,
  "wall_s": 0.13856635100000858,
  "events": [
    [
      0.0029629650002789276,
      "begin",
      "reopen"
    ],
    [
      0.03337469300004159,
      "end",
      "reopen"
    ],
    [
      0.03338014100017972,
      "begin",
      "steady"
    ],
    [
      0.13370497400001113,
      "end",
      "steady"
    ],
    [
      0.1337094700002126,
      "begin",
      "verify"
    ],
    [
      0.1347737099999904,
      "end",
      "verify"
    ],
    [
      0.13477652400024454,
      "begin",
      "close"
    ],
    [
      0.13745918700033144,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "reopen": 0.03041172799976266,
    "steady": 0.10032483299983141,
    "verify": 0.001064239999777783,
    "close": 0.0026826630000869045
  },
  "phase_max": {
    "startup": {
      "VmHWM": 180,
      "VmRSS": 180,
      "RssAnon": 100,
      "RssFile": 80,
      "RssShmem": 0,
      "rchar": 1524,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "reopen": {
      "VmHWM": 23908,
      "VmRSS": 23908,
      "RssAnon": 7080,
      "RssFile": 16828,
      "RssShmem": 0,
      "rchar": 1228094,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 26772,
      "VmRSS": 26772,
      "RssAnon": 8808,
      "RssFile": 17964,
      "RssShmem": 0,
      "rchar": 1228350,
      "wchar": 118,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 26158,
      "Pss_Anon": 8808,
      "Pss_File": 17350,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 23908,
      "VmRSS": 23908,
      "RssAnon": 7080,
      "RssFile": 16828,
      "RssShmem": 0,
      "rchar": 1228094,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 26772,
      "VmRSS": 26772,
      "RssAnon": 8808,
      "RssFile": 17964,
      "RssShmem": 0,
      "rchar": 1228350,
      "wchar": 118,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 26158,
      "Pss_Anon": 8808,
      "Pss_File": 17350,
      "Pss_Shmem": 0
    },
    "verify": {},
    "close": {}
  },
  "final_sample": {
    "VmHWM": 26772,
    "VmRSS": 26772,
    "RssAnon": 8808,
    "RssFile": 17964,
    "RssShmem": 0,
    "rchar": 1228350,
    "wchar": 118,
    "read_bytes": 0,
    "write_bytes": 0,
    "Pss": 26158,
    "Pss_Anon": 8808,
    "Pss_File": 17350,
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
  "utc": "2026-12-03T18:39:41.976775+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 30860,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.093438,
  "cpu_sys": 0.041493,
  "wall_s": 0.28686994600002436,
  "events": [
    [
      0.007249673999922379,
      "begin",
      "create"
    ],
    [
      0.028909436000049027,
      "end",
      "create"
    ],
    [
      0.02896596100026727,
      "begin",
      "seed"
    ],
    [
      0.17945988300016325,
      "end",
      "seed"
    ],
    [
      0.1794651000000158,
      "begin",
      "steady"
    ],
    [
      0.27974557600009575,
      "end",
      "steady"
    ],
    [
      0.27975037300029726,
      "begin",
      "verify"
    ],
    [
      0.28133893099993657,
      "end",
      "verify"
    ],
    [
      0.2813415350001378,
      "begin",
      "close"
    ],
    [
      0.2850137559998984,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "create": 0.021659762000126648,
    "seed": 0.15049392199989597,
    "steady": 0.10028047600007994,
    "verify": 0.0015885579996393062,
    "close": 0.0036722209997606114
  },
  "phase_max": {
    "startup": {
      "VmHWM": 96,
      "VmRSS": 96,
      "RssAnon": 40,
      "RssFile": 56,
      "RssShmem": 0,
      "rchar": 1524,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "create": {
      "VmHWM": 11392,
      "VmRSS": 11392,
      "RssAnon": 448,
      "RssFile": 10944,
      "RssShmem": 0,
      "rchar": 7774,
      "wchar": 4115,
      "read_bytes": 0,
      "write_bytes": 4096
    },
    "seed": {
      "VmHWM": 30604,
      "VmRSS": 30604,
      "RssAnon": 11328,
      "RssFile": 19276,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 1227397,
      "read_bytes": 0,
      "write_bytes": 1490944,
      "Pss": 29126,
      "Pss_Anon": 10464,
      "Pss_File": 18662,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 30716,
      "VmRSS": 30716,
      "RssAnon": 11328,
      "RssFile": 19388,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 1227506,
      "read_bytes": 0,
      "write_bytes": 1490944,
      "Pss": 30102,
      "Pss_Anon": 11328,
      "Pss_File": 18774,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {
      "VmHWM": 11392,
      "VmRSS": 11392,
      "RssAnon": 448,
      "RssFile": 10944,
      "RssShmem": 0,
      "rchar": 7774,
      "wchar": 4115,
      "read_bytes": 0,
      "write_bytes": 4096
    },
    "seed": {
      "VmHWM": 30604,
      "VmRSS": 30604,
      "RssAnon": 11328,
      "RssFile": 19276,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 1227397,
      "read_bytes": 0,
      "write_bytes": 1490944
    },
    "steady": {
      "VmHWM": 30716,
      "VmRSS": 30716,
      "RssAnon": 11328,
      "RssFile": 19388,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 1227506,
      "read_bytes": 0,
      "write_bytes": 1490944,
      "Pss": 30102,
      "Pss_Anon": 11328,
      "Pss_File": 18774,
      "Pss_Shmem": 0
    },
    "verify": {},
    "close": {}
  },
  "final_sample": {
    "VmHWM": 30716,
    "VmRSS": 30716,
    "RssAnon": 11328,
    "RssFile": 19388,
    "RssShmem": 0,
    "rchar": 10847,
    "wchar": 1227506,
    "read_bytes": 0,
    "write_bytes": 1490944,
    "Pss": 30102,
    "Pss_Anon": 11328,
    "Pss_File": 18774,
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

<details><summary>scalar-1704-1000000/reopen.json</summary>

```json
{
  "binary": "large-owner-c1704",
  "mode": "reopen",
  "n": 1000000,
  "utc": "2026-12-03T18:42:39.515653+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 2105396,
  "rss_accounting": "native_wait4",
  "cpu_user": 40.282486,
  "cpu_sys": 3.042338,
  "wall_s": 55.217600805000075,
  "events": [
    [
      0.002833479999935662,
      "begin",
      "reopen"
    ],
    [
      51.49782469299953,
      "end",
      "reopen"
    ],
    [
      51.49783014100012,
      "begin",
      "steady"
    ],
    [
      51.60711885599994,
      "end",
      "steady"
    ],
    [
      51.607122540999626,
      "begin",
      "verify"
    ],
    [
      52.34808187999988,
      "end",
      "verify"
    ],
    [
      52.348086877999776,
      "begin",
      "close"
    ]
  ],
  "phase_s": {
    "reopen": 51.494991212999594,
    "steady": 0.10928871499982051,
    "verify": 0.7409593390002556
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
      "VmHWM": 1973392,
      "VmRSS": 1973392,
      "RssAnon": 1956300,
      "RssFile": 17092,
      "RssShmem": 0,
      "rchar": 293658611,
      "wchar": 19,
      "read_bytes": 65536,
      "write_bytes": 0,
      "Pss": 1972569,
      "Pss_Anon": 1956092,
      "Pss_File": 16479,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 1974420,
      "VmRSS": 1974420,
      "RssAnon": 1956300,
      "RssFile": 18120,
      "RssShmem": 0,
      "rchar": 293658867,
      "wchar": 129,
      "read_bytes": 65536,
      "write_bytes": 0,
      "Pss": 1973801,
      "Pss_Anon": 1956300,
      "Pss_File": 17501,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 2105440,
      "VmRSS": 2105440,
      "RssAnon": 2086844,
      "RssFile": 18596,
      "RssShmem": 0,
      "rchar": 293658867,
      "wchar": 239,
      "read_bytes": 65536,
      "write_bytes": 0,
      "Pss": 2104821,
      "Pss_Anon": 2086844,
      "Pss_File": 17977,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 2105396,
      "VmRSS": 2082064,
      "RssAnon": 2063404,
      "RssFile": 18772,
      "RssShmem": 0,
      "rchar": 293658867,
      "wchar": 288,
      "read_bytes": 65536,
      "write_bytes": 0,
      "Pss": 2081445,
      "Pss_Anon": 2063404,
      "Pss_File": 18164,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 1973392,
      "VmRSS": 1973392,
      "RssAnon": 1956300,
      "RssFile": 17092,
      "RssShmem": 0,
      "rchar": 293658611,
      "wchar": 19,
      "read_bytes": 65536,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 1974420,
      "VmRSS": 1974420,
      "RssAnon": 1956300,
      "RssFile": 18120,
      "RssShmem": 0,
      "rchar": 293658867,
      "wchar": 129,
      "read_bytes": 65536,
      "write_bytes": 0,
      "Pss": 1973801,
      "Pss_Anon": 1956300,
      "Pss_File": 17501,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 2105440,
      "VmRSS": 2105440,
      "RssAnon": 2086844,
      "RssFile": 18596,
      "RssShmem": 0,
      "rchar": 293658867,
      "wchar": 239,
      "read_bytes": 65536,
      "write_bytes": 0,
      "Pss": 2104821,
      "Pss_Anon": 2086844,
      "Pss_File": 17977,
      "Pss_Shmem": 0
    }
  },
  "final_sample": {
    "VmHWM": 2105396,
    "VmRSS": 1975160,
    "RssAnon": 1956388,
    "RssFile": 18772,
    "RssShmem": 0,
    "rchar": 293658867,
    "wchar": 288,
    "read_bytes": 65536,
    "write_bytes": 0,
    "Pss": 1974552,
    "Pss_Anon": 1956388,
    "Pss_File": 18164,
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
  "utc": "2026-12-03T18:41:03.989616+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 2142672,
  "rss_accounting": "native_wait4",
  "cpu_user": 61.476656,
  "cpu_sys": 7.800578,
  "wall_s": 95.525493955,
  "events": [
    [
      0.0023534370002380456,
      "begin",
      "create"
    ],
    [
      0.007403016000353091,
      "end",
      "create"
    ],
    [
      0.007407363000311307,
      "begin",
      "seed"
    ],
    [
      92.30719756100052,
      "end",
      "seed"
    ],
    [
      92.30720502200029,
      "begin",
      "steady"
    ],
    [
      92.42190020299995,
      "end",
      "steady"
    ],
    [
      92.42190555099978,
      "begin",
      "verify"
    ],
    [
      93.14028971900052,
      "end",
      "verify"
    ],
    [
      93.1402956779998,
      "begin",
      "close"
    ],
    [
      95.44146816200055,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "create": 0.005049579000115045,
    "seed": 92.29979019800021,
    "steady": 0.1146951809996608,
    "verify": 0.718384168000739,
    "close": 2.3011724840007446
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
      "VmHWM": 2010360,
      "VmRSS": 2010360,
      "RssAnon": 1991148,
      "RssFile": 19216,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 293639010,
      "read_bytes": 0,
      "write_bytes": 357621760,
      "Pss": 2009301,
      "Pss_Anon": 1990708,
      "Pss_File": 18604,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 2010524,
      "VmRSS": 2010524,
      "RssAnon": 1991184,
      "RssFile": 19340,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 293658349,
      "read_bytes": 0,
      "write_bytes": 357646336,
      "Pss": 2009965,
      "Pss_Anon": 1991244,
      "Pss_File": 18721,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 2142792,
      "VmRSS": 2142792,
      "RssAnon": 2123452,
      "RssFile": 19340,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 293658459,
      "read_bytes": 0,
      "write_bytes": 357646336,
      "Pss": 2142173,
      "Pss_Anon": 2123452,
      "Pss_File": 18721,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 2142672,
      "VmRSS": 2119416,
      "RssAnon": 2100012,
      "RssFile": 19404,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 293658508,
      "read_bytes": 0,
      "write_bytes": 357646336,
      "Pss": 2118797,
      "Pss_Anon": 2100012,
      "Pss_File": 18785,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 2010360,
      "VmRSS": 2010360,
      "RssAnon": 1991148,
      "RssFile": 19212,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 293639010,
      "read_bytes": 0,
      "write_bytes": 357621760
    },
    "steady": {
      "VmHWM": 2010524,
      "VmRSS": 2010524,
      "RssAnon": 1991184,
      "RssFile": 19340,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 293658349,
      "read_bytes": 0,
      "write_bytes": 357646336,
      "Pss": 2009965,
      "Pss_Anon": 1991244,
      "Pss_File": 18721,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 2142792,
      "VmRSS": 2142792,
      "RssAnon": 2123452,
      "RssFile": 19340,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 293658459,
      "read_bytes": 0,
      "write_bytes": 357646336
    },
    "close": {
      "VmHWM": 2142672,
      "VmRSS": 2119416,
      "RssAnon": 2100012,
      "RssFile": 19404,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 293658508,
      "read_bytes": 0,
      "write_bytes": 357646336,
      "Pss": 2118797,
      "Pss_Anon": 2100012,
      "Pss_File": 18785,
      "Pss_Shmem": 0
    }
  },
  "final_sample": {
    "VmHWM": 2142672,
    "VmRSS": 2119416,
    "RssAnon": 2100012,
    "RssFile": 19404,
    "RssShmem": 0,
    "rchar": 10847,
    "wchar": 293658508,
    "read_bytes": 0,
    "write_bytes": 357646336,
    "Pss": 2118797,
    "Pss_Anon": 2100012,
    "Pss_File": 18785,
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

<details><summary>scalar-1704-131072/reopen.json</summary>

```json
{
  "binary": "large-owner-c1704",
  "mode": "reopen",
  "n": 131072,
  "utc": "2026-12-03T18:40:05.990061+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 291368,
  "rss_accounting": "native_wait4",
  "cpu_user": 2.722847,
  "cpu_sys": 0.197194,
  "wall_s": 3.137505010000041,
  "events": [
    [
      0.003067190000365372,
      "begin",
      "reopen"
    ],
    [
      2.697318400000313,
      "end",
      "reopen"
    ],
    [
      2.6973217950003345,
      "begin",
      "steady"
    ],
    [
      2.794455140000082,
      "end",
      "steady"
    ],
    [
      2.794458876000135,
      "begin",
      "verify"
    ],
    [
      2.871270714000275,
      "end",
      "verify"
    ],
    [
      2.8712738490003176,
      "begin",
      "close"
    ]
  ],
  "phase_s": {
    "reopen": 2.6942512099999476,
    "steady": 0.09713334499974735,
    "verify": 0.07681183800013969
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
      "VmHWM": 273096,
      "VmRSS": 273096,
      "RssAnon": 255944,
      "RssFile": 17152,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 272550,
      "Pss_Anon": 255944,
      "Pss_File": 16606,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 274032,
      "VmRSS": 274032,
      "RssAnon": 255944,
      "RssFile": 18088,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 124,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 273418,
      "Pss_Anon": 255944,
      "Pss_File": 17474,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 291488,
      "VmRSS": 291488,
      "RssAnon": 272824,
      "RssFile": 18664,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 229,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 287114,
      "Pss_Anon": 269128,
      "Pss_File": 17986,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 291368,
      "VmRSS": 288412,
      "RssAnon": 269748,
      "RssFile": 18792,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 277,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 274201,
      "Pss_Anon": 256012,
      "Pss_File": 18189,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 273096,
      "VmRSS": 273096,
      "RssAnon": 255944,
      "RssFile": 17152,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 272550,
      "Pss_Anon": 255944,
      "Pss_File": 16606,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 274032,
      "VmRSS": 274032,
      "RssAnon": 255944,
      "RssFile": 18088,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 124,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 273418,
      "Pss_Anon": 255944,
      "Pss_File": 17474,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 291488,
      "VmRSS": 291488,
      "RssAnon": 272824,
      "RssFile": 18664,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 229,
      "read_bytes": 0,
      "write_bytes": 0
    }
  },
  "final_sample": {
    "VmHWM": 291368,
    "VmRSS": 274804,
    "RssAnon": 256012,
    "RssFile": 18792,
    "RssShmem": 0,
    "rchar": 38512670,
    "wchar": 277,
    "read_bytes": 0,
    "write_bytes": 0,
    "Pss": 274201,
    "Pss_Anon": 256012,
    "Pss_File": 18189,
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
  "utc": "2026-12-03T18:39:58.140476+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 296544,
  "rss_accounting": "native_wait4",
  "cpu_user": 5.552662,
  "cpu_sys": 0.601147,
  "wall_s": 7.848384956000245,
  "events": [
    [
      0.002215049999904295,
      "begin",
      "create"
    ],
    [
      0.0060812920000898885,
      "end",
      "create"
    ],
    [
      0.006084356999963347,
      "begin",
      "seed"
    ],
    [
      7.276891464000073,
      "end",
      "seed"
    ],
    [
      7.27689607100001,
      "begin",
      "steady"
    ],
    [
      7.376989956000216,
      "end",
      "steady"
    ],
    [
      7.376995114000238,
      "begin",
      "verify"
    ],
    [
      7.443216573999962,
      "end",
      "verify"
    ],
    [
      7.443222602999867,
      "begin",
      "close"
    ],
    [
      7.8291005800001585,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "create": 0.0038662420001855935,
    "seed": 7.27080710700011,
    "steady": 0.10009388500020577,
    "verify": 0.06622145999972417,
    "close": 0.38587797700029114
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
      "VmHWM": 279816,
      "VmRSS": 279816,
      "RssAnon": 261096,
      "RssFile": 18720,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511829,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 277722,
      "Pss_Anon": 259616,
      "Pss_File": 18106,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 279816,
      "VmRSS": 279816,
      "RssAnon": 261096,
      "RssFile": 18720,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511874,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 279202,
      "Pss_Anon": 261096,
      "Pss_File": 18106,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 294888,
      "VmRSS": 294888,
      "RssAnon": 276168,
      "RssFile": 18720,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511979,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 288138,
      "Pss_Anon": 270032,
      "Pss_File": 18106,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 296544,
      "VmRSS": 293572,
      "RssAnon": 274852,
      "RssFile": 18720,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38512027,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 292958,
      "Pss_Anon": 274852,
      "Pss_File": 18106,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 279816,
      "VmRSS": 279816,
      "RssAnon": 261096,
      "RssFile": 18720,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511829,
      "read_bytes": 0,
      "write_bytes": 46903296
    },
    "steady": {
      "VmHWM": 279816,
      "VmRSS": 279816,
      "RssAnon": 261096,
      "RssFile": 18720,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511874,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 279202,
      "Pss_Anon": 261096,
      "Pss_File": 18106,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 294888,
      "VmRSS": 294888,
      "RssAnon": 276168,
      "RssFile": 18720,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511979,
      "read_bytes": 0,
      "write_bytes": 46903296
    },
    "close": {
      "VmHWM": 296544,
      "VmRSS": 293572,
      "RssAnon": 274852,
      "RssFile": 18720,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38512027,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 292958,
      "Pss_Anon": 274852,
      "Pss_File": 18106,
      "Pss_Shmem": 0
    }
  },
  "final_sample": {
    "VmHWM": 296544,
    "VmRSS": 293572,
    "RssAnon": 274852,
    "RssFile": 18720,
    "RssShmem": 0,
    "rchar": 10847,
    "wchar": 38512027,
    "read_bytes": 0,
    "write_bytes": 46903296,
    "Pss": 292958,
    "Pss_Anon": 274852,
    "Pss_File": 18106,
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

<details><summary>scalar-1704-131072-repeat/reopen.json</summary>

```json
{
  "binary": "large-owner-c1704",
  "mode": "reopen",
  "n": 131072,
  "utc": "2026-12-03T18:40:19.963020+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 291396,
  "rss_accounting": "native_wait4",
  "cpu_user": 2.541241,
  "cpu_sys": 0.219732,
  "wall_s": 2.9464295019997735,
  "events": [
    [
      0.0026671599998735473,
      "begin",
      "reopen"
    ],
    [
      2.5161150809999526,
      "end",
      "reopen"
    ],
    [
      2.5161196280000695,
      "begin",
      "steady"
    ],
    [
      2.6164221059998454,
      "end",
      "steady"
    ],
    [
      2.6164260319997084,
      "begin",
      "verify"
    ],
    [
      2.6881149739997454,
      "end",
      "verify"
    ],
    [
      2.6881188199999997,
      "begin",
      "close"
    ],
    [
      2.935545700000148,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "reopen": 2.513447921000079,
    "steady": 0.10030247799977587,
    "verify": 0.07168894200003706,
    "close": 0.24742688000014823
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
      "VmHWM": 273056,
      "VmRSS": 273056,
      "RssAnon": 255900,
      "RssFile": 17156,
      "RssShmem": 0,
      "rchar": 38512414,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 272057,
      "Pss_Anon": 255512,
      "Pss_File": 16545,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 274192,
      "VmRSS": 274192,
      "RssAnon": 255952,
      "RssFile": 18240,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 124,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 273578,
      "Pss_Anon": 255952,
      "Pss_File": 17626,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 291324,
      "VmRSS": 291324,
      "RssAnon": 272616,
      "RssFile": 18708,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 229,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 285302,
      "Pss_Anon": 267208,
      "Pss_File": 18094,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 291396,
      "VmRSS": 288460,
      "RssAnon": 269752,
      "RssFile": 18708,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 277,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 274110,
      "Pss_Anon": 256016,
      "Pss_File": 18094,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 273056,
      "VmRSS": 273056,
      "RssAnon": 255900,
      "RssFile": 17156,
      "RssShmem": 0,
      "rchar": 38512414,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 274192,
      "VmRSS": 274192,
      "RssAnon": 255952,
      "RssFile": 18240,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 124,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 273578,
      "Pss_Anon": 255952,
      "Pss_File": 17626,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 291324,
      "VmRSS": 291324,
      "RssAnon": 272616,
      "RssFile": 18708,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 229,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "close": {
      "VmHWM": 291396,
      "VmRSS": 274724,
      "RssAnon": 256016,
      "RssFile": 18708,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 277,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 274110,
      "Pss_Anon": 256016,
      "Pss_File": 18094,
      "Pss_Shmem": 0
    }
  },
  "final_sample": {
    "VmHWM": 291396,
    "VmRSS": 274724,
    "RssAnon": 256016,
    "RssFile": 18708,
    "RssShmem": 0,
    "rchar": 38512670,
    "wchar": 277,
    "read_bytes": 0,
    "write_bytes": 0,
    "Pss": 274110,
    "Pss_Anon": 256016,
    "Pss_File": 18094,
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

<details><summary>scalar-1704-131072-repeat/seed.json</summary>

```json
{
  "binary": "large-owner-c1704",
  "mode": "seed",
  "n": 131072,
  "utc": "2026-12-03T18:40:12.680931+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 297164,
  "rss_accounting": "native_wait4",
  "cpu_user": 4.978665,
  "cpu_sys": 0.771499,
  "wall_s": 7.28155469100011,
  "events": [
    [
      0.002211119000094186,
      "begin",
      "create"
    ],
    [
      0.006267887999911181,
      "end",
      "create"
    ],
    [
      0.006270631999996112,
      "begin",
      "seed"
    ],
    [
      6.8319904180002595,
      "end",
      "seed"
    ],
    [
      6.831997579000017,
      "begin",
      "steady"
    ],
    [
      6.932338656999946,
      "end",
      "steady"
    ],
    [
      6.9323429330002,
      "begin",
      "verify"
    ],
    [
      7.009394426000199,
      "end",
      "verify"
    ],
    [
      7.009398101999977,
      "begin",
      "close"
    ],
    [
      7.2688774670000385,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "create": 0.004056768999816995,
    "seed": 6.825719786000263,
    "steady": 0.10034107799992853,
    "verify": 0.07705149299999903,
    "close": 0.2594793650000611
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
      "VmHWM": 279884,
      "VmRSS": 279884,
      "RssAnon": 260608,
      "RssFile": 19276,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38436566,
      "read_bytes": 0,
      "write_bytes": 46809088,
      "Pss": 277634,
      "Pss_Anon": 258972,
      "Pss_File": 18662,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 280444,
      "VmRSS": 280444,
      "RssAnon": 261104,
      "RssFile": 19340,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511874,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 279830,
      "Pss_Anon": 261104,
      "Pss_File": 18726,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 297164,
      "VmRSS": 296436,
      "RssAnon": 277096,
      "RssFile": 19340,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511979,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 290210,
      "Pss_Anon": 271484,
      "Pss_File": 18726,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 297164,
      "VmRSS": 294260,
      "RssAnon": 274856,
      "RssFile": 19404,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38512027,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 293646,
      "Pss_Anon": 274856,
      "Pss_File": 18790,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 279884,
      "VmRSS": 279884,
      "RssAnon": 260608,
      "RssFile": 19276,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38436566,
      "read_bytes": 0,
      "write_bytes": 46809088
    },
    "steady": {
      "VmHWM": 280444,
      "VmRSS": 280444,
      "RssAnon": 261104,
      "RssFile": 19340,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511874,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 279830,
      "Pss_Anon": 261104,
      "Pss_File": 18726,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 297164,
      "VmRSS": 294196,
      "RssAnon": 274856,
      "RssFile": 19340,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511979,
      "read_bytes": 0,
      "write_bytes": 46903296
    },
    "close": {
      "VmHWM": 297164,
      "VmRSS": 294260,
      "RssAnon": 274856,
      "RssFile": 19404,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38512027,
      "read_bytes": 0,
      "write_bytes": 46903296
    }
  },
  "final_sample": {
    "VmHWM": 297164,
    "VmRSS": 294260,
    "RssAnon": 274856,
    "RssFile": 19404,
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
  "utc": "2026-12-03T18:39:45.117525+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 87080,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.424066,
  "cpu_sys": 0.028949,
  "wall_s": 0.5574720579998029,
  "events": [
    [
      0.0025595279998924525,
      "begin",
      "reopen"
    ],
    [
      0.4003264049997597,
      "end",
      "reopen"
    ],
    [
      0.40033217399968635,
      "begin",
      "steady"
    ],
    [
      0.5005623229999401,
      "end",
      "steady"
    ],
    [
      0.5005657879996761,
      "begin",
      "verify"
    ],
    [
      0.5073255309998785,
      "end",
      "verify"
    ],
    [
      0.5073289859997203,
      "begin",
      "close"
    ],
    [
      0.5538697929996488,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "reopen": 0.39776687699986724,
    "steady": 0.10023014900025373,
    "verify": 0.006759743000202434,
    "close": 0.046540806999928463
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
      "VmHWM": 81340,
      "VmRSS": 81340,
      "RssAnon": 64188,
      "RssFile": 17152,
      "RssShmem": 0,
      "rchar": 9647134,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 79405,
      "Pss_Anon": 62864,
      "Pss_File": 16541,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 82660,
      "VmRSS": 82660,
      "RssAnon": 64572,
      "RssFile": 18088,
      "RssShmem": 0,
      "rchar": 9647390,
      "wchar": 121,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 82046,
      "Pss_Anon": 64572,
      "Pss_File": 17474,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 87080,
      "VmRSS": 83432,
      "RssAnon": 64640,
      "RssFile": 18792,
      "RssShmem": 0,
      "rchar": 9647390,
      "wchar": 270,
      "read_bytes": 0,
      "write_bytes": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 81340,
      "VmRSS": 81340,
      "RssAnon": 64188,
      "RssFile": 17152,
      "RssShmem": 0,
      "rchar": 9647134,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 82660,
      "VmRSS": 82660,
      "RssAnon": 64572,
      "RssFile": 18088,
      "RssShmem": 0,
      "rchar": 9647390,
      "wchar": 121,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 82046,
      "Pss_Anon": 64572,
      "Pss_File": 17474,
      "Pss_Shmem": 0
    },
    "verify": {},
    "close": {
      "VmHWM": 87080,
      "VmRSS": 83432,
      "RssAnon": 64640,
      "RssFile": 18792,
      "RssShmem": 0,
      "rchar": 9647390,
      "wchar": 270,
      "read_bytes": 0,
      "write_bytes": 0
    }
  },
  "final_sample": {
    "VmHWM": 87080,
    "VmRSS": 83432,
    "RssAnon": 64640,
    "RssFile": 18792,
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

<details><summary>scalar-1704-32768/seed.json</summary>

```json
{
  "binary": "large-owner-c1704",
  "mode": "seed",
  "n": 32768,
  "utc": "2026-12-03T18:39:43.646036+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 89000,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.895554,
  "cpu_sys": 0.15436,
  "wall_s": 1.4710173979997307,
  "events": [
    [
      0.0024632419999761623,
      "begin",
      "create"
    ],
    [
      0.006434301999888703,
      "end",
      "create"
    ],
    [
      0.006438167999931466,
      "begin",
      "seed"
    ],
    [
      1.3053356839996013,
      "end",
      "seed"
    ],
    [
      1.3054620639995846,
      "begin",
      "steady"
    ],
    [
      1.4060110709997389,
      "end",
      "steady"
    ],
    [
      1.4060149669999191,
      "begin",
      "verify"
    ],
    [
      1.4249788169995554,
      "end",
      "verify"
    ],
    [
      1.4249821519997568,
      "begin",
      "close"
    ],
    [
      1.4671714159999283,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "create": 0.003971059999912541,
    "seed": 1.2988975159996698,
    "steady": 0.10054900700015423,
    "verify": 0.018963849999636295,
    "close": 0.042189264000171534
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
      "VmHWM": 84964,
      "VmRSS": 84964,
      "RssAnon": 65916,
      "RssFile": 19048,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 9646344,
      "read_bytes": 0,
      "write_bytes": 11743232,
      "Pss": 82974,
      "Pss_Anon": 64540,
      "Pss_File": 18434,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 85240,
      "VmRSS": 85240,
      "RssAnon": 66064,
      "RssFile": 19176,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 9646550,
      "read_bytes": 0,
      "write_bytes": 11747328,
      "Pss": 84626,
      "Pss_Anon": 66064,
      "Pss_File": 18562,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 87432,
      "VmRSS": 87432,
      "RssAnon": 68192,
      "RssFile": 19240,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 9646652,
      "read_bytes": 0,
      "write_bytes": 11747328
    },
    "close": {
      "VmHWM": 89000,
      "VmRSS": 88384,
      "RssAnon": 69032,
      "RssFile": 19352,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 9646699,
      "read_bytes": 0,
      "write_bytes": 11747328,
      "Pss": 87770,
      "Pss_Anon": 69032,
      "Pss_File": 18738,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 84964,
      "VmRSS": 84964,
      "RssAnon": 65916,
      "RssFile": 19048,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 9646344,
      "read_bytes": 0,
      "write_bytes": 11743232
    },
    "steady": {
      "VmHWM": 85240,
      "VmRSS": 85240,
      "RssAnon": 66064,
      "RssFile": 19176,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 9646550,
      "read_bytes": 0,
      "write_bytes": 11747328,
      "Pss": 84626,
      "Pss_Anon": 66064,
      "Pss_File": 18562,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 87432,
      "VmRSS": 87432,
      "RssAnon": 68192,
      "RssFile": 19240,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 9646652,
      "read_bytes": 0,
      "write_bytes": 11747328
    },
    "close": {
      "VmHWM": 89000,
      "VmRSS": 88384,
      "RssAnon": 69032,
      "RssFile": 19352,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 9646699,
      "read_bytes": 0,
      "write_bytes": 11747328,
      "Pss": 87770,
      "Pss_Anon": 69032,
      "Pss_File": 18738,
      "Pss_Shmem": 0
    }
  },
  "final_sample": {
    "VmHWM": 89000,
    "VmRSS": 88384,
    "RssAnon": 69032,
    "RssFile": 19352,
    "RssShmem": 0,
    "rchar": 10847,
    "wchar": 9646699,
    "read_bytes": 0,
    "write_bytes": 11747328,
    "Pss": 87770,
    "Pss_Anon": 69032,
    "Pss_File": 18738,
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
  "utc": "2026-12-03T18:39:42.633084+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 27956,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.039999,
  "cpu_sys": 0.0,
  "wall_s": 0.1418222750003224,
  "events": [
    [
      0.0029425930001707457,
      "begin",
      "reopen"
    ],
    [
      0.03466143700006796,
      "end",
      "reopen"
    ],
    [
      0.034665684000174224,
      "begin",
      "steady"
    ],
    [
      0.13499972399995386,
      "end",
      "steady"
    ],
    [
      0.13500399000031393,
      "begin",
      "verify"
    ],
    [
      0.1369133809998857,
      "end",
      "verify"
    ],
    [
      0.13691689600000245,
      "begin",
      "close"
    ],
    [
      0.14034036200018818,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "reopen": 0.03171884399989722,
    "steady": 0.10033403999977963,
    "verify": 0.0019093909995717695,
    "close": 0.0034234660001857264
  },
  "phase_max": {
    "startup": {
      "VmHWM": 180,
      "VmRSS": 180,
      "RssAnon": 100,
      "RssFile": 80,
      "RssShmem": 0,
      "rchar": 1524,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "reopen": {
      "VmHWM": 25948,
      "VmRSS": 25948,
      "RssAnon": 8732,
      "RssFile": 17216,
      "RssShmem": 0,
      "rchar": 1228094,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 27060,
      "VmRSS": 27060,
      "RssAnon": 8800,
      "RssFile": 18260,
      "RssShmem": 0,
      "rchar": 1228350,
      "wchar": 118,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 26446,
      "Pss_Anon": 8800,
      "Pss_File": 17646,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 25948,
      "VmRSS": 25948,
      "RssAnon": 8732,
      "RssFile": 17216,
      "RssShmem": 0,
      "rchar": 1228094,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 27060,
      "VmRSS": 27060,
      "RssAnon": 8800,
      "RssFile": 18260,
      "RssShmem": 0,
      "rchar": 1228350,
      "wchar": 118,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 26446,
      "Pss_Anon": 8800,
      "Pss_File": 17646,
      "Pss_Shmem": 0
    },
    "verify": {},
    "close": {}
  },
  "final_sample": {
    "VmHWM": 27060,
    "VmRSS": 27060,
    "RssAnon": 8800,
    "RssFile": 18260,
    "RssShmem": 0,
    "rchar": 1228350,
    "wchar": 118,
    "read_bytes": 0,
    "write_bytes": 0,
    "Pss": 26446,
    "Pss_Anon": 8800,
    "Pss_File": 17646,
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
  "utc": "2026-12-03T18:39:42.403820+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 28304,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.078595,
  "cpu_sys": 0.008441,
  "wall_s": 0.22879922199990688,
  "events": [
    [
      0.002629482999964239,
      "begin",
      "create"
    ],
    [
      0.008398996999858355,
      "end",
      "create"
    ],
    [
      0.00840320299994346,
      "begin",
      "seed"
    ],
    [
      0.12285750599994572,
      "end",
      "seed"
    ],
    [
      0.12286502699998891,
      "begin",
      "steady"
    ],
    [
      0.2231964889997471,
      "end",
      "steady"
    ],
    [
      0.2232014060000438,
      "begin",
      "verify"
    ],
    [
      0.22466683899983764,
      "end",
      "verify"
    ],
    [
      0.22466962399994372,
      "begin",
      "close"
    ],
    [
      0.22777598399989074,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "create": 0.005769513999894116,
    "seed": 0.11445430300000226,
    "steady": 0.10033146199975818,
    "verify": 0.0014654329997938476,
    "close": 0.003106359999947017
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
      "VmHWM": 27548,
      "VmRSS": 27548,
      "RssAnon": 8524,
      "RssFile": 19024,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 1114642,
      "read_bytes": 0,
      "write_bytes": 1355776,
      "Pss": 26934,
      "Pss_Anon": 8524,
      "Pss_File": 18410,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 28328,
      "VmRSS": 28328,
      "RssAnon": 9304,
      "RssFile": 19024,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 1227506,
      "read_bytes": 0,
      "write_bytes": 1490944,
      "Pss": 27714,
      "Pss_Anon": 9304,
      "Pss_File": 18410,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 27548,
      "VmRSS": 27548,
      "RssAnon": 8524,
      "RssFile": 19024,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 1114642,
      "read_bytes": 0,
      "write_bytes": 1355776,
      "Pss": 26934,
      "Pss_Anon": 8524,
      "Pss_File": 18410,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 28328,
      "VmRSS": 28328,
      "RssAnon": 9304,
      "RssFile": 19024,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 1227506,
      "read_bytes": 0,
      "write_bytes": 1490944,
      "Pss": 27714,
      "Pss_Anon": 9304,
      "Pss_File": 18410,
      "Pss_Shmem": 0
    },
    "verify": {},
    "close": {}
  },
  "final_sample": {
    "VmHWM": 28328,
    "VmRSS": 28328,
    "RssAnon": 9304,
    "RssFile": 19024,
    "RssShmem": 0,
    "rchar": 10847,
    "wchar": 1227506,
    "read_bytes": 0,
    "write_bytes": 1490944,
    "Pss": 27714,
    "Pss_Anon": 9304,
    "Pss_File": 18410,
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
  "utc": "2026-12-03T18:41:03.676224+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 4736,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.043709,
  "cpu_sys": 0.118467,
  "wall_s": 0.26452617499990083,
  "events": [
    [
      0.0029907949997323158,
      "begin",
      "reopen"
    ],
    [
      0.15475937199971668,
      "end",
      "reopen"
    ],
    [
      0.15476342800002385,
      "begin",
      "steady"
    ],
    [
      0.25507286699985343,
      "end",
      "steady"
    ],
    [
      0.25507745400000204,
      "begin",
      "verify"
    ],
    [
      0.2637051709998559,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "reopen": 0.15176857699998436,
    "steady": 0.10030943899982958,
    "verify": 0.008627716999853874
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
    "reopen": {
      "VmHWM": 2408,
      "VmRSS": 2408,
      "RssAnon": 268,
      "RssFile": 2140,
      "RssShmem": 0,
      "rchar": 448430864,
      "wchar": 235,
      "read_bytes": 0,
      "write_bytes": 880640,
      "Pss": 1521,
      "Pss_Anon": 268,
      "Pss_File": 1253,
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
      "VmRSS": 4316,
      "RssAnon": 2312,
      "RssFile": 2004,
      "RssShmem": 0,
      "rchar": 486824048,
      "wchar": 502,
      "read_bytes": 0,
      "write_bytes": 946176
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 2408,
      "VmRSS": 2408,
      "RssAnon": 268,
      "RssFile": 2140,
      "RssShmem": 0,
      "rchar": 448430864,
      "wchar": 235,
      "read_bytes": 0,
      "write_bytes": 880640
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
    "VmRSS": 4316,
    "RssAnon": 2312,
    "RssFile": 2004,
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
  "utc": "2026-12-03T18:40:49.783404+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 5248,
  "rss_accounting": "native_wait4",
  "cpu_user": 6.270639,
  "cpu_sys": 1.562649,
  "wall_s": 13.892246030000024,
  "events": [
    [
      0.0026660570001695305,
      "begin",
      "create"
    ],
    [
      0.00947578200020871,
      "end",
      "create"
    ],
    [
      0.009478977000071609,
      "begin",
      "seed"
    ],
    [
      13.772699961000399,
      "end",
      "seed"
    ],
    [
      13.772704027000145,
      "begin",
      "steady"
    ],
    [
      13.873056730000371,
      "end",
      "steady"
    ],
    [
      13.873060476000319,
      "begin",
      "verify"
    ],
    [
      13.891071645000011,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "create": 0.00680972500003918,
    "seed": 13.763220984000327,
    "steady": 0.10035270300022603,
    "verify": 0.018011168999692018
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
      "wchar": 644697837,
      "read_bytes": 0,
      "write_bytes": 509419520,
      "Pss": 4626,
      "Pss_Anon": 2704,
      "Pss_File": 1922,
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
      "Pss": 4626,
      "Pss_Anon": 2704,
      "Pss_File": 1922,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 5300,
      "VmRSS": 5300,
      "RssAnon": 2704,
      "RssFile": 2596,
      "RssShmem": 0,
      "rchar": 4105968,
      "wchar": 644986708,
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
      "wchar": 644697837,
      "read_bytes": 0,
      "write_bytes": 509419520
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
      "Pss": 4626,
      "Pss_Anon": 2704,
      "Pss_File": 1922,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 5300,
      "VmRSS": 5300,
      "RssAnon": 2704,
      "RssFile": 2596,
      "RssShmem": 0,
      "rchar": 4105968,
      "wchar": 644986708,
      "read_bytes": 0,
      "write_bytes": 509730816
    }
  },
  "final_sample": {
    "VmHWM": 5300,
    "VmRSS": 5300,
    "RssAnon": 2704,
    "RssFile": 2596,
    "RssShmem": 0,
    "rchar": 4105968,
    "wchar": 644986708,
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
  "utc": "2026-12-03T18:40:10.708174+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 3200,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.01677,
  "cpu_sys": 0.012908,
  "wall_s": 0.13132680700027777,
  "events": [
    [
      0.0022832469999229943,
      "begin",
      "reopen"
    ],
    [
      0.02917090500022823,
      "end",
      "reopen"
    ],
    [
      0.02917500100011239,
      "begin",
      "steady"
    ],
    [
      0.1294208859999344,
      "end",
      "steady"
    ],
    [
      0.12942513300004066,
      "begin",
      "verify"
    ],
    [
      0.13073890400028176,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "reopen": 0.026887658000305237,
    "steady": 0.10024588499982201,
    "verify": 0.001313771000241104
  },
  "phase_max": {
    "startup": {
      "VmHWM": 200,
      "VmRSS": 200,
      "RssAnon": 100,
      "RssFile": 100,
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
      "rchar": 43665584,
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
      "Pss": 1370,
      "Pss_Anon": 324,
      "Pss_File": 1046,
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
      "rchar": 43665584,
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
      "Pss": 1370,
      "Pss_Anon": 324,
      "Pss_File": 1046,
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
    "Pss": 1370,
    "Pss_Anon": 324,
    "Pss_File": 1046,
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
  "utc": "2026-12-03T18:40:09.134789+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 4480,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.775014,
  "cpu_sys": 0.12076,
  "wall_s": 1.572917815999972,
  "events": [
    [
      0.002425375999791868,
      "begin",
      "create"
    ],
    [
      0.00937674499982677,
      "end",
      "create"
    ],
    [
      0.00938001999975313,
      "begin",
      "seed"
    ],
    [
      1.4698770659997535,
      "end",
      "seed"
    ],
    [
      1.4698815030001242,
      "begin",
      "steady"
    ],
    [
      1.5701146589999553,
      "end",
      "steady"
    ],
    [
      1.5701181939998605,
      "begin",
      "verify"
    ],
    [
      1.5716104039997845,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "create": 0.0069513690000349015,
    "seed": 1.4604970460000004,
    "steady": 0.10023315599983107,
    "verify": 0.0014922099999239435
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
    "seed": {
      "VmHWM": 4484,
      "VmRSS": 4484,
      "RssAnon": 2688,
      "RssFile": 1796,
      "RssShmem": 0,
      "rchar": 9968,
      "wchar": 62236797,
      "read_bytes": 0,
      "write_bytes": 65634304,
      "Pss": 3810,
      "Pss_Anon": 2688,
      "Pss_File": 1122,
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
      "Pss": 3810,
      "Pss_Anon": 2688,
      "Pss_File": 1122,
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
      "wchar": 62236797,
      "read_bytes": 0,
      "write_bytes": 65634304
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
      "Pss": 3810,
      "Pss_Anon": 2688,
      "Pss_File": 1122,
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
    "Pss": 3810,
    "Pss_Anon": 2688,
    "Pss_File": 1122,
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
  "utc": "2026-12-03T18:40:12.513587+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 3200,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.00806,
  "cpu_sys": 0.047081,
  "wall_s": 0.15805171300007714,
  "events": [
    [
      0.003591850999782764,
      "begin",
      "reopen"
    ],
    [
      0.055704074000004766,
      "end",
      "reopen"
    ],
    [
      0.05570746900002632,
      "begin",
      "steady"
    ],
    [
      0.1555964680001125,
      "end",
      "steady"
    ],
    [
      0.15560105499980637,
      "begin",
      "verify"
    ],
    [
      0.15709412600017458,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "reopen": 0.052112223000222,
    "steady": 0.09988899900008619,
    "verify": 0.001493071000368218
  },
  "phase_max": {
    "startup": {
      "VmHWM": 16,
      "VmRSS": 16,
      "RssAnon": 16,
      "RssFile": 0,
      "RssShmem": 0,
      "rchar": 1636,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "reopen": {
      "VmHWM": 2036,
      "VmRSS": 2036,
      "RssAnon": 320,
      "RssFile": 1716,
      "RssShmem": 0,
      "rchar": 61364960,
      "wchar": 87,
      "read_bytes": 0,
      "write_bytes": 126976,
      "Pss": 1366,
      "Pss_Anon": 320,
      "Pss_File": 1046,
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
      "Pss": 1366,
      "Pss_Anon": 320,
      "Pss_File": 1046,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 2036,
      "VmRSS": 2036,
      "RssAnon": 320,
      "RssFile": 1716,
      "RssShmem": 0,
      "rchar": 61364960,
      "wchar": 87,
      "read_bytes": 0,
      "write_bytes": 126976,
      "Pss": 1366,
      "Pss_Anon": 320,
      "Pss_File": 1046,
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
      "Pss": 1366,
      "Pss_Anon": 320,
      "Pss_File": 1046,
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
    "Pss": 1366,
    "Pss_Anon": 320,
    "Pss_File": 1046,
    "Pss_Shmem": 0
  },
  "files": {
    "main.db-wal": {
      "bytes": 61334472,
      "blocks": 61337600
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
  "utc": "2026-12-03T18:40:10.846289+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 4480,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.81954,
  "cpu_sys": 0.112517,
  "wall_s": 1.6653368980000778,
  "events": [
    [
      0.0025503080000817135,
      "begin",
      "create"
    ],
    [
      0.009489233000294917,
      "end",
      "create"
    ],
    [
      0.00949698400017951,
      "begin",
      "seed"
    ],
    [
      1.5524804450001284,
      "end",
      "seed"
    ],
    [
      1.5524863440000445,
      "begin",
      "steady"
    ],
    [
      1.6529294750002919,
      "end",
      "steady"
    ],
    [
      1.6529336110002077,
      "begin",
      "verify"
    ],
    [
      1.663593131000198,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "create": 0.006938925000213203,
    "seed": 1.5429834609999489,
    "steady": 0.10044313100024738,
    "verify": 0.010659519999990152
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
    "seed": {
      "VmHWM": 4488,
      "VmRSS": 4488,
      "RssAnon": 2692,
      "RssFile": 1796,
      "RssShmem": 0,
      "rchar": 9968,
      "wchar": 61989597,
      "read_bytes": 0,
      "write_bytes": 65368064,
      "Pss": 3814,
      "Pss_Anon": 2692,
      "Pss_File": 1122,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 4488,
      "VmRSS": 4488,
      "RssAnon": 2692,
      "RssFile": 1796,
      "RssShmem": 0,
      "rchar": 22256,
      "wchar": 62294565,
      "read_bytes": 0,
      "write_bytes": 65695744,
      "Pss": 3814,
      "Pss_Anon": 2692,
      "Pss_File": 1122,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 4488,
      "VmRSS": 4488,
      "RssAnon": 2692,
      "RssFile": 1796,
      "RssShmem": 0,
      "rchar": 1087216,
      "wchar": 62294670,
      "read_bytes": 0,
      "write_bytes": 65695744
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 4488,
      "VmRSS": 4488,
      "RssAnon": 2692,
      "RssFile": 1796,
      "RssShmem": 0,
      "rchar": 9968,
      "wchar": 61989597,
      "read_bytes": 0,
      "write_bytes": 65368064
    },
    "steady": {
      "VmHWM": 4488,
      "VmRSS": 4488,
      "RssAnon": 2692,
      "RssFile": 1796,
      "RssShmem": 0,
      "rchar": 22256,
      "wchar": 62294565,
      "read_bytes": 0,
      "write_bytes": 65695744,
      "Pss": 3814,
      "Pss_Anon": 2692,
      "Pss_File": 1122,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 4488,
      "VmRSS": 4488,
      "RssAnon": 2692,
      "RssFile": 1796,
      "RssShmem": 0,
      "rchar": 1087216,
      "wchar": 62294670,
      "read_bytes": 0,
      "write_bytes": 65695744
    }
  },
  "final_sample": {
    "VmHWM": 4488,
    "VmRSS": 4488,
    "RssAnon": 2692,
    "RssFile": 1796,
    "RssShmem": 0,
    "rchar": 1087216,
    "wchar": 62294670,
    "read_bytes": 0,
    "write_bytes": 65695744
  },
  "files": {
    "main.db-wal": {
      "bytes": 61334472,
      "blocks": 61337600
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
  "utc": "2026-12-03T18:39:43.533887+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 2048,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.0,
  "cpu_sys": 0.007837,
  "wall_s": 0.1094925779998448,
  "events": [
    [
      0.002327748999960022,
      "begin",
      "reopen"
    ],
    [
      0.008251810000274418,
      "end",
      "reopen"
    ],
    [
      0.008258500000010827,
      "begin",
      "steady"
    ],
    [
      0.10843604000001505,
      "end",
      "steady"
    ],
    [
      0.10844009599986748,
      "begin",
      "verify"
    ],
    [
      0.10895796500017241,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "reopen": 0.005924061000314396,
    "steady": 0.10017754000000423,
    "verify": 0.0005178690003049269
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
      "Pss": 1270,
      "Pss_Anon": 320,
      "Pss_File": 950,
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
      "Pss": 1270,
      "Pss_Anon": 320,
      "Pss_File": 950,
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
    "Pss": 1270,
    "Pss_Anon": 320,
    "Pss_File": 950,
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
  "utc": "2026-12-03T18:39:43.040595+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 4096,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.187303,
  "cpu_sys": 0.036641,
  "wall_s": 0.4929572299997744,
  "events": [
    [
      0.0024025319999054773,
      "begin",
      "create"
    ],
    [
      0.011461461999715539,
      "end",
      "create"
    ],
    [
      0.0114652769998429,
      "begin",
      "seed"
    ],
    [
      0.3917386089997308,
      "end",
      "seed"
    ],
    [
      0.3917444279995834,
      "begin",
      "steady"
    ],
    [
      0.4919430349996219,
      "end",
      "steady"
    ],
    [
      0.4919488439995803,
      "begin",
      "verify"
    ],
    [
      0.49217265999959636,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "create": 0.009058929999810061,
    "seed": 0.3802733319998879,
    "steady": 0.10019860700003846,
    "verify": 0.00022381600001608604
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
    "seed": {
      "VmHWM": 4152,
      "VmRSS": 4152,
      "RssAnon": 2460,
      "RssFile": 1692,
      "RssShmem": 0,
      "rchar": 9968,
      "wchar": 14470033,
      "read_bytes": 0,
      "write_bytes": 15568896,
      "Pss": 3345,
      "Pss_Anon": 2320,
      "Pss_File": 1025,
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
      "Pss": 3522,
      "Pss_Anon": 2496,
      "Pss_File": 1026,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 4152,
      "VmRSS": 4152,
      "RssAnon": 2460,
      "RssFile": 1692,
      "RssShmem": 0,
      "rchar": 9968,
      "wchar": 14470033,
      "read_bytes": 0,
      "write_bytes": 15568896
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
      "Pss": 3522,
      "Pss_Anon": 2496,
      "Pss_File": 1026,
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
    "Pss": 3522,
    "Pss_Anon": 2496,
    "Pss_File": 1026,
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
  "utc": "2026-12-03T18:39:42.935235+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 1792,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.003017,
  "cpu_sys": 0.0,
  "wall_s": 0.10455546100001811,
  "events": [
    [
      0.0024605490002613806,
      "begin",
      "reopen"
    ],
    [
      0.0036290250000092783,
      "end",
      "reopen"
    ],
    [
      0.0036319400001048052,
      "begin",
      "steady"
    ],
    [
      0.10383651000029204,
      "end",
      "steady"
    ],
    [
      0.10384123699986958,
      "begin",
      "verify"
    ],
    [
      0.10394962999998825,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "reopen": 0.0011684759997478977,
    "steady": 0.10020457000018723,
    "verify": 0.00010839300011866726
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
      "VmHWM": 1936,
      "VmRSS": 1936,
      "RssAnon": 320,
      "RssFile": 1616,
      "RssShmem": 0,
      "rchar": 1748560,
      "wchar": 63,
      "read_bytes": 0,
      "write_bytes": 28672,
      "Pss": 1266,
      "Pss_Anon": 320,
      "Pss_File": 946,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {},
    "steady": {
      "VmHWM": 1936,
      "VmRSS": 1936,
      "RssAnon": 320,
      "RssFile": 1616,
      "RssShmem": 0,
      "rchar": 1748560,
      "wchar": 63,
      "read_bytes": 0,
      "write_bytes": 28672,
      "Pss": 1266,
      "Pss_Anon": 320,
      "Pss_File": 946,
      "Pss_Shmem": 0
    },
    "verify": {}
  },
  "final_sample": {
    "VmHWM": 1936,
    "VmRSS": 1936,
    "RssAnon": 320,
    "RssFile": 1616,
    "RssShmem": 0,
    "rchar": 1748560,
    "wchar": 63,
    "read_bytes": 0,
    "write_bytes": 28672,
    "Pss": 1266,
    "Pss_Anon": 320,
    "Pss_File": 946,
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
  "utc": "2026-12-03T18:39:42.775457+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 2176,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.027056,
  "cpu_sys": 0.003448,
  "wall_s": 0.15948906100038585,
  "events": [
    [
      0.0032828360003804846,
      "begin",
      "create"
    ],
    [
      0.012010182000267378,
      "end",
      "create"
    ],
    [
      0.012014738000289071,
      "begin",
      "seed"
    ],
    [
      0.058451017000152206,
      "end",
      "seed"
    ],
    [
      0.05845664600019518,
      "begin",
      "steady"
    ],
    [
      0.15863981400025295,
      "end",
      "steady"
    ],
    [
      0.1586434900000313,
      "begin",
      "verify"
    ],
    [
      0.15873558800012688,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "create": 0.008727345999886893,
    "seed": 0.046436278999863134,
    "steady": 0.10018316800005778,
    "verify": 9.209800009557512e-05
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
      "Pss": 1569,
      "Pss_Anon": 544,
      "Pss_File": 1025,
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
      "Pss": 1602,
      "Pss_Anon": 576,
      "Pss_File": 1026,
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
      "write_bytes": 1683456,
      "Pss": 1569,
      "Pss_Anon": 544,
      "Pss_File": 1025,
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
      "Pss": 1602,
      "Pss_Anon": 576,
      "Pss_File": 1026,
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
    "Pss": 1602,
    "Pss_Anon": 576,
    "Pss_File": 1026,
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
### c1704-previous/scalar
SHA256 0bf0a06391ceb002c7fcf8918bc8ed63f828dbc5c3f6eec0eaa2db3835815dd7
```csv
n,pair,order,engine,op,cycle,ns,included
4096,0,AB,A,delete,0,1115486,0
4096,0,AB,A,delete,1,1160975,0
4096,0,AB,A,delete,2,1332753,1
4096,0,AB,A,delete,3,1657241,1
4096,0,AB,A,delete,4,1140074,1
4096,0,AB,A,delete,5,1423869,1
4096,0,AB,A,delete,6,1316639,1
4096,0,AB,A,delete,7,1440446,1
4096,0,AB,A,delta,33,53981,0
4096,0,AB,A,delta,34,29794,0
4096,0,AB,A,delta,35,41302,0
4096,0,AB,A,delta,36,31498,0
4096,0,AB,A,delta,37,30175,0
4096,0,AB,A,delta,38,29835,0
4096,0,AB,A,delta,39,28173,0
4096,0,AB,A,delta,40,24066,0
4096,0,AB,A,delta,41,35182,0
4096,0,AB,A,delta,42,26410,0
4096,0,AB,A,delta,43,28502,0
4096,0,AB,A,delta,44,76825,0
4096,0,AB,A,delta,45,27722,1
4096,0,AB,A,delta,46,24417,1
4096,0,AB,A,delta,47,88964,1
4096,0,AB,A,delta,48,31096,1
4096,0,AB,A,delta,49,28302,1
4096,0,AB,A,delta,50,28082,1
4096,0,AB,A,delta,51,27871,1
4096,0,AB,A,delta,52,26620,1
4096,0,AB,A,delta,53,38858,1
4096,0,AB,A,delta,54,27552,1
4096,0,AB,A,delta,55,27481,1
4096,0,AB,A,delta,56,28764,1
4096,0,AB,A,delta,57,99970,1
4096,0,AB,A,delta,58,24447,1
4096,0,AB,A,delta,59,37406,1
4096,0,AB,A,delta,60,31167,1
4096,0,AB,A,delta,61,52408,1
4096,0,AB,A,delta,62,33961,1
4096,0,AB,A,delta,63,30877,1
4096,0,AB,A,delta,64,47181,1
4096,0,AB,A,delta,65,40281,1
4096,0,AB,A,delta,66,27652,1
4096,0,AB,A,delta,67,26650,1
4096,0,AB,A,delta,68,27141,1
4096,0,AB,A,delta,69,26830,1
4096,0,AB,A,delta,70,25318,1
4096,0,AB,A,delta,71,34162,1
4096,0,AB,A,delta,72,26289,1
4096,0,AB,A,delta,73,26179,1
4096,0,AB,A,delta,74,27040,1
4096,0,AB,A,delta,75,27581,1
4096,0,AB,A,delta,76,39680,1
4096,0,AB,A,delta,77,33881,1
4096,0,AB,A,delta,78,27672,1
4096,0,AB,A,delta,79,26860,1
4096,0,AB,A,delta,80,29685,1
4096,0,AB,A,filter,0,369906,0
4096,0,AB,A,filter,1,368594,0
4096,0,AB,A,filter,2,601714,1
4096,0,AB,A,filter,3,362225,1
4096,0,AB,A,filter,4,480172,1
4096,0,AB,A,filter,5,417407,1
4096,0,AB,A,filter,6,351649,1
4096,0,AB,A,filter,7,473281,1
4096,0,AB,A,history,0,986523,1
4096,0,AB,A,history_point,0,408424,1
4096,0,AB,A,insert,0,1540365,0
4096,0,AB,A,insert,1,1265281,0
4096,0,AB,A,insert,2,1434356,1
4096,0,AB,A,insert,3,1391261,1
4096,0,AB,A,insert,4,1380175,1
4096,0,AB,A,insert,5,1342077,1
4096,0,AB,A,insert,6,1233164,1
4096,0,AB,A,insert,7,2412256,1
4096,0,AB,A,inverse,0,1617892,0
4096,0,AB,A,inverse,1,1401958,0
4096,0,AB,A,inverse,2,1380414,1
4096,0,AB,A,inverse,3,1422108,1
4096,0,AB,A,inverse,4,1328037,1
4096,0,AB,A,inverse,5,1407455,1
4096,0,AB,A,inverse,6,1272913,1
4096,0,AB,A,inverse,7,1323008,1
4096,0,AB,A,mixed,0,1493265,0
4096,0,AB,A,mixed,1,1435388,0
4096,0,AB,A,mixed,2,1724492,1
4096,0,AB,A,mixed,3,2587605,1
4096,0,AB,A,mixed,4,2712998,1
4096,0,AB,A,mixed,5,1568308,1
4096,0,AB,A,mixed,6,1344801,1
4096,0,AB,A,mixed,7,1369699,1
4096,0,AB,A,point,0,40551,0
4096,0,AB,A,point,1,26090,0
4096,0,AB,A,point,2,25859,1
4096,0,AB,A,point,3,24086,1
4096,0,AB,A,point,4,27121,1
4096,0,AB,A,point,5,33620,1
4096,0,AB,A,point,6,27331,1
4096,0,AB,A,point,7,25769,1
4096,0,AB,A,redo,0,1477190,0
4096,0,AB,A,redo,1,1337741,0
4096,0,AB,A,redo,2,1485763,1
4096,0,AB,A,redo,3,1290105,1
4096,0,AB,A,redo,4,1288987,1
4096,0,AB,A,redo,5,1473825,1
4096,0,AB,A,redo,6,1313374,1
4096,0,AB,A,redo,7,1803431,1
4096,0,AB,A,reopen,0,34069980,1
4096,0,AB,A,retry,0,50235,0
4096,0,AB,A,retry,1,25097,0
4096,0,AB,A,retry,2,26089,1
4096,0,AB,A,retry,3,25278,1
4096,0,AB,A,retry,4,26890,1
4096,0,AB,A,retry,5,26850,1
4096,0,AB,A,retry,6,25228,1
4096,0,AB,A,retry,7,24828,1
4096,0,AB,A,seed,0,122565374,1
4096,0,AB,A,top,0,376165,0
4096,0,AB,A,top,1,320101,0
4096,0,AB,A,top,2,394944,1
4096,0,AB,A,top,3,330637,1
4096,0,AB,A,top,4,303846,1
4096,0,AB,A,top,5,346531,1
4096,0,AB,A,top,6,295254,1
4096,0,AB,A,top,7,377438,1
4096,0,AB,A,update,0,1312242,0
4096,0,AB,A,update,1,1175567,0
4096,0,AB,A,update,2,1432854,1
4096,0,AB,A,update,3,1501146,1
4096,0,AB,A,update,4,1662018,1
4096,0,AB,A,update,5,1186162,1
4096,0,AB,A,update,6,1258943,1
4096,0,AB,A,update,7,1185131,1
4096,0,AB,A,watch_init,0,2340779,1
4096,0,AB,B,delete,0,1239113,0
4096,0,AB,B,delete,1,1133754,0
4096,0,AB,B,delete,2,1194515,1
4096,0,AB,B,delete,3,1423550,1
4096,0,AB,B,delete,4,1094265,1
4096,0,AB,B,delete,5,1078081,1
4096,0,AB,B,delete,6,1226043,1
4096,0,AB,B,delete,7,1315096,1
4096,0,AB,B,delta,33,53220,0
4096,0,AB,B,delta,34,26900,0
4096,0,AB,B,delta,35,38638,0
4096,0,AB,B,delta,36,27231,0
4096,0,AB,B,delta,37,26580,0
4096,0,AB,B,delta,38,26140,0
4096,0,AB,B,delta,39,26119,0
4096,0,AB,B,delta,40,23165,0
4096,0,AB,B,delta,41,32829,0
4096,0,AB,B,delta,42,118168,0
4096,0,AB,B,delta,43,27591,0
4096,0,AB,B,delta,44,27751,0
4096,0,AB,B,delta,45,52709,1
4096,0,AB,B,delta,46,23525,1
4096,0,AB,B,delta,47,33841,1
4096,0,AB,B,delta,48,25839,1
4096,0,AB,B,delta,49,26580,1
4096,0,AB,B,delta,50,26409,1
4096,0,AB,B,delta,51,26300,1
4096,0,AB,B,delta,52,24928,1
4096,0,AB,B,delta,53,32890,1
4096,0,AB,B,delta,54,27892,1
4096,0,AB,B,delta,55,26630,1
4096,0,AB,B,delta,56,27712,1
4096,0,AB,B,delta,57,25328,1
4096,0,AB,B,delta,58,22704,1
4096,0,AB,B,delta,59,33711,1
4096,0,AB,B,delta,60,24748,1
4096,0,AB,B,delta,61,25739,1
4096,0,AB,B,delta,62,26210,1
4096,0,AB,B,delta,63,25859,1
4096,0,AB,B,delta,64,24076,1
4096,0,AB,B,delta,65,33320,1
4096,0,AB,B,delta,66,25158,1
4096,0,AB,B,delta,67,25188,1
4096,0,AB,B,delta,68,26240,1
4096,0,AB,B,delta,69,31277,1
4096,0,AB,B,delta,70,28974,1
4096,0,AB,B,delta,71,33691,1
4096,0,AB,B,delta,72,28784,1
4096,0,AB,B,delta,73,26760,1
4096,0,AB,B,delta,74,25619,1
4096,0,AB,B,delta,75,28743,1
4096,0,AB,B,delta,76,29795,1
4096,0,AB,B,delta,77,33650,1
4096,0,AB,B,delta,78,24957,1
4096,0,AB,B,delta,79,26480,1
4096,0,AB,B,delta,80,25959,1
4096,0,AB,B,filter,0,362585,0
4096,0,AB,B,filter,1,417077,0
4096,0,AB,B,filter,2,503637,1
4096,0,AB,B,filter,3,429306,1
4096,0,AB,B,filter,4,390166,1
4096,0,AB,B,filter,5,358289,1
4096,0,AB,B,filter,6,352490,1
4096,0,AB,B,filter,7,383988,1
4096,0,AB,B,history,0,757088,1
4096,0,AB,B,history_point,0,294383,1
4096,0,AB,B,insert,0,1243499,0
4096,0,AB,B,insert,1,1110690,0
4096,0,AB,B,insert,2,1349087,1
4096,0,AB,B,insert,3,1253855,1
4096,0,AB,B,insert,4,1026653,1
4096,0,AB,B,insert,5,1179363,1
4096,0,AB,B,insert,6,1299042,1
4096,0,AB,B,insert,7,1212683,1
4096,0,AB,B,inverse,0,1259353,0
4096,0,AB,B,inverse,1,1258552,0
4096,0,AB,B,inverse,2,1311591,1
4096,0,AB,B,inverse,3,1215967,1
4096,0,AB,B,inverse,4,1252743,1
4096,0,AB,B,inverse,5,1249098,1
4096,0,AB,B,inverse,6,1547737,1
4096,0,AB,B,inverse,7,1286985,1
4096,0,AB,B,mixed,0,1495277,0
4096,0,AB,B,mixed,1,1130118,0
4096,0,AB,B,mixed,2,1243780,1
4096,0,AB,B,mixed,3,1351732,1
4096,0,AB,B,mixed,4,1196999,1
4096,0,AB,B,mixed,5,1437931,1
4096,0,AB,B,mixed,6,1571422,1
4096,0,AB,B,mixed,7,1367055,1
4096,0,AB,B,point,0,22664,0
4096,0,AB,B,point,1,24046,0
4096,0,AB,B,point,2,26500,1
4096,0,AB,B,point,3,15072,1
4096,0,AB,B,point,4,27661,1
4096,0,AB,B,point,5,26680,1
4096,0,AB,B,point,6,79579,1
4096,0,AB,B,point,7,27041,1
4096,0,AB,B,redo,0,1035166,0
4096,0,AB,B,redo,1,1181566,0
4096,0,AB,B,redo,2,1211571,1
4096,0,AB,B,redo,3,1814317,1
4096,0,AB,B,redo,4,1329449,1
4096,0,AB,B,redo,5,1125262,1
4096,0,AB,B,redo,6,1250289,1
4096,0,AB,B,redo,7,1539614,1
4096,0,AB,B,reopen,0,35138197,1
4096,0,AB,B,retry,0,26780,0
4096,0,AB,B,retry,1,23646,0
4096,0,AB,B,retry,2,24166,1
4096,0,AB,B,retry,3,24848,1
4096,0,AB,B,retry,4,24908,1
4096,0,AB,B,retry,5,24577,1
4096,0,AB,B,retry,6,27562,1
4096,0,AB,B,retry,7,212119,1
4096,0,AB,B,seed,0,112972979,1
4096,0,AB,B,top,0,293581,0
4096,0,AB,B,top,1,317106,0
4096,0,AB,B,top,2,302204,1
4096,0,AB,B,top,3,302985,1
4096,0,AB,B,top,4,296626,1
4096,0,AB,B,top,5,386812,1
4096,0,AB,B,top,6,912242,1
4096,0,AB,B,top,7,305049,1
4096,0,AB,B,update,0,1177711,0
4096,0,AB,B,update,1,1058211,0
4096,0,AB,B,update,2,1251261,1
4096,0,AB,B,update,3,1148676,1
4096,0,AB,B,update,4,1317951,1
4096,0,AB,B,update,5,1441908,1
4096,0,AB,B,update,6,1208236,1
4096,0,AB,B,update,7,1415788,1
4096,0,AB,B,watch_init,0,2087739,1
4096,1,BA,B,delete,0,1553064,0
4096,1,BA,B,delete,1,1234686,0
4096,1,BA,B,delete,2,1332863,1
4096,1,BA,B,delete,3,5309441,1
4096,1,BA,B,delete,4,4047814,1
4096,1,BA,B,delete,5,1249899,1
4096,1,BA,B,delete,6,1997623,1
4096,1,BA,B,delete,7,1437090,1
4096,1,BA,B,delta,33,138609,0
4096,1,BA,B,delta,34,28603,0
4096,1,BA,B,delta,35,58948,0
4096,1,BA,B,delta,36,30235,0
4096,1,BA,B,delta,37,31317,0
4096,1,BA,B,delta,38,33330,0
4096,1,BA,B,delta,39,30305,0
4096,1,BA,B,delta,40,25409,0
4096,1,BA,B,delta,41,91197,0
4096,1,BA,B,delta,42,27231,0
4096,1,BA,B,delta,43,30746,0
4096,1,BA,B,delta,44,28764,0
4096,1,BA,B,delta,45,28022,1
4096,1,BA,B,delta,46,26089,1
4096,1,BA,B,delta,47,36074,1
4096,1,BA,B,delta,48,27171,1
4096,1,BA,B,delta,49,28593,1
4096,1,BA,B,delta,50,28022,1
4096,1,BA,B,delta,51,26981,1
4096,1,BA,B,delta,52,26700,1
4096,1,BA,B,delta,53,44777,1
4096,1,BA,B,delta,54,39990,1
4096,1,BA,B,delta,55,32649,1
4096,1,BA,B,delta,56,33710,1
4096,1,BA,B,delta,57,28673,1
4096,1,BA,B,delta,58,27181,1
4096,1,BA,B,delta,59,36745,1
4096,1,BA,B,delta,60,44587,1
4096,1,BA,B,delta,61,28803,1
4096,1,BA,B,delta,62,87431,1
4096,1,BA,B,delta,63,28532,1
4096,1,BA,B,delta,64,25398,1
4096,1,BA,B,delta,65,38598,1
4096,1,BA,B,delta,66,26670,1
4096,1,BA,B,delta,67,26670,1
4096,1,BA,B,delta,68,26781,1
4096,1,BA,B,delta,69,28823,1
4096,1,BA,B,delta,70,25588,1
4096,1,BA,B,delta,71,35364,1
4096,1,BA,B,delta,72,28162,1
4096,1,BA,B,delta,73,26630,1
4096,1,BA,B,delta,74,30386,1
4096,1,BA,B,delta,75,27822,1
4096,1,BA,B,delta,76,25128,1
4096,1,BA,B,delta,77,34252,1
4096,1,BA,B,delta,78,26089,1
4096,1,BA,B,delta,79,50406,1
4096,1,BA,B,delta,80,27040,1
4096,1,BA,B,filter,0,626351,0
4096,1,BA,B,filter,1,535686,0
4096,1,BA,B,filter,2,462756,1
4096,1,BA,B,filter,3,408745,1
4096,1,BA,B,filter,4,657869,1
4096,1,BA,B,filter,5,740312,1
4096,1,BA,B,filter,6,453822,1
4096,1,BA,B,filter,7,435305,1
4096,1,BA,B,history,0,1854428,1
4096,1,BA,B,history_point,0,813303,1
4096,1,BA,B,insert,0,1930021,0
4096,1,BA,B,insert,1,1309539,0
4096,1,BA,B,insert,2,1331491,1
4096,1,BA,B,insert,3,1278332,1
4096,1,BA,B,insert,4,1381918,1
4096,1,BA,B,insert,5,1441647,1
4096,1,BA,B,insert,6,1737893,1
4096,1,BA,B,insert,7,1390009,1
4096,1,BA,B,inverse,0,2091293,0
4096,1,BA,B,inverse,1,1474816,0
4096,1,BA,B,inverse,2,1509048,1
4096,1,BA,B,inverse,3,2674630,1
4096,1,BA,B,inverse,4,1756641,1
4096,1,BA,B,inverse,5,1404401,1
4096,1,BA,B,inverse,6,1389860,1
4096,1,BA,B,inverse,7,1539725,1
4096,1,BA,B,mixed,0,1967542,0
4096,1,BA,B,mixed,1,1760746,0
4096,1,BA,B,mixed,2,1811904,1
4096,1,BA,B,mixed,3,1798538,1
4096,1,BA,B,mixed,4,1829149,1
4096,1,BA,B,mixed,5,2898807,1
4096,1,BA,B,mixed,6,1815820,1
4096,1,BA,B,mixed,7,1755689,1
4096,1,BA,B,point,0,256826,0
4096,1,BA,B,point,1,29314,0
4096,1,BA,B,point,2,64507,1
4096,1,BA,B,point,3,26891,1
4096,1,BA,B,point,4,35353,1
4096,1,BA,B,point,5,34622,1
4096,1,BA,B,point,6,44958,1
4096,1,BA,B,point,7,29054,1
4096,1,BA,B,redo,0,1621237,0
4096,1,BA,B,redo,1,1330239,0
4096,1,BA,B,redo,2,1370009,1
4096,1,BA,B,redo,3,1472774,1
4096,1,BA,B,redo,4,1461597,1
4096,1,BA,B,redo,5,1997462,1
4096,1,BA,B,redo,6,1376379,1
4096,1,BA,B,redo,7,1388907,1
4096,1,BA,B,reopen,0,47681470,1
4096,1,BA,B,retry,0,26149,0
4096,1,BA,B,retry,1,29986,0
4096,1,BA,B,retry,2,29123,1
4096,1,BA,B,retry,3,29104,1
4096,1,BA,B,retry,4,30276,1
4096,1,BA,B,retry,5,29624,1
4096,1,BA,B,retry,6,27451,1
4096,1,BA,B,retry,7,27982,1
4096,1,BA,B,seed,0,451924801,1
4096,1,BA,B,top,0,649476,0
4096,1,BA,B,top,1,371849,0
4096,1,BA,B,top,2,308914,1
4096,1,BA,B,top,3,318779,1
4096,1,BA,B,top,4,334773,1
4096,1,BA,B,top,5,407222,1
4096,1,BA,B,top,6,563587,1
4096,1,BA,B,top,7,338389,1
4096,1,BA,B,update,0,1451221,0
4096,1,BA,B,update,1,1389764,0
4096,1,BA,B,update,2,1536900,1
4096,1,BA,B,update,3,1370635,1
4096,1,BA,B,update,4,1982960,1
4096,1,BA,B,update,5,1548718,1
4096,1,BA,B,update,6,1541687,1
4096,1,BA,B,update,7,1281156,1
4096,1,BA,B,watch_init,0,5498605,1
4096,1,BA,A,delete,0,1238332,0
4096,1,BA,A,delete,1,1090229,0
4096,1,BA,A,delete,2,1136128,1
4096,1,BA,A,delete,3,1154275,1
4096,1,BA,A,delete,4,1476981,1
4096,1,BA,A,delete,5,1156018,1
4096,1,BA,A,delete,6,1295688,1
4096,1,BA,A,delete,7,1331331,1
4096,1,BA,A,delta,33,148012,0
4096,1,BA,A,delta,34,27131,0
4096,1,BA,A,delta,35,35263,0
4096,1,BA,A,delta,36,26961,0
4096,1,BA,A,delta,37,28233,0
4096,1,BA,A,delta,38,27601,0
4096,1,BA,A,delta,39,29765,0
4096,1,BA,A,delta,40,39750,0
4096,1,BA,A,delta,41,35283,0
4096,1,BA,A,delta,42,26329,0
4096,1,BA,A,delta,43,26149,0
4096,1,BA,A,delta,44,27772,0
4096,1,BA,A,delta,45,94031,1
4096,1,BA,A,delta,46,25939,1
4096,1,BA,A,delta,47,34652,1
4096,1,BA,A,delta,48,26449,1
4096,1,BA,A,delta,49,25949,1
4096,1,BA,A,delta,50,25839,1
4096,1,BA,A,delta,51,27251,1
4096,1,BA,A,delta,52,116425,1
4096,1,BA,A,delta,53,34742,1
4096,1,BA,A,delta,54,26409,1
4096,1,BA,A,delta,55,25969,1
4096,1,BA,A,delta,56,27892,1
4096,1,BA,A,delta,57,27041,1
4096,1,BA,A,delta,58,24797,1
4096,1,BA,A,delta,59,34672,1
4096,1,BA,A,delta,60,26590,1
4096,1,BA,A,delta,61,27411,1
4096,1,BA,A,delta,62,27461,1
4096,1,BA,A,delta,63,27492,1
4096,1,BA,A,delta,64,26460,1
4096,1,BA,A,delta,65,33400,1
4096,1,BA,A,delta,66,26340,1
4096,1,BA,A,delta,67,29765,1
4096,1,BA,A,delta,68,26540,1
4096,1,BA,A,delta,69,32639,1
4096,1,BA,A,delta,70,25278,1
4096,1,BA,A,delta,71,35093,1
4096,1,BA,A,delta,72,26981,1
4096,1,BA,A,delta,73,76485,1
4096,1,BA,A,delta,74,26880,1
4096,1,BA,A,delta,75,26249,1
4096,1,BA,A,delta,76,25658,1
4096,1,BA,A,delta,77,34652,1
4096,1,BA,A,delta,78,25738,1
4096,1,BA,A,delta,79,26280,1
4096,1,BA,A,delta,80,26910,1
4096,1,BA,A,filter,0,547703,0
4096,1,BA,A,filter,1,470016,0
4096,1,BA,A,filter,2,348805,1
4096,1,BA,A,filter,3,357317,1
4096,1,BA,A,filter,4,485370,1
4096,1,BA,A,filter,5,473842,1
4096,1,BA,A,filter,6,401253,1
4096,1,BA,A,filter,7,377628,1
4096,1,BA,A,history,0,846157,1
4096,1,BA,A,history_point,0,353191,1
4096,1,BA,A,insert,0,1799625,0
4096,1,BA,A,insert,1,1165682,0
4096,1,BA,A,insert,2,1634908,1
4096,1,BA,A,insert,3,1238271,1
4096,1,BA,A,insert,4,1376048,1
4096,1,BA,A,insert,5,1325022,1
4096,1,BA,A,insert,6,3650417,1
4096,1,BA,A,insert,7,1396449,1
4096,1,BA,A,inverse,0,1614737,0
4096,1,BA,A,inverse,1,1184360,0
4096,1,BA,A,inverse,2,1236179,1
4096,1,BA,A,inverse,3,1194225,1
4096,1,BA,A,inverse,4,1291521,1
4096,1,BA,A,inverse,5,1272432,1
4096,1,BA,A,inverse,6,1589259,1
4096,1,BA,A,inverse,7,1269147,1
4096,1,BA,A,mixed,0,1403730,0
4096,1,BA,A,mixed,1,1284441,0
4096,1,BA,A,mixed,2,1251361,1
4096,1,BA,A,mixed,3,1374265,1
4096,1,BA,A,mixed,4,1922520,1
4096,1,BA,A,mixed,5,1236689,1
4096,1,BA,A,mixed,6,1687246,1
4096,1,BA,A,mixed,7,1309378,1
4096,1,BA,A,point,0,45508,0
4096,1,BA,A,point,1,85048,0
4096,1,BA,A,point,2,25559,1
4096,1,BA,A,point,3,23826,1
4096,1,BA,A,point,4,28523,1
4096,1,BA,A,point,5,61733,1
4096,1,BA,A,point,6,26920,1
4096,1,BA,A,point,7,28043,1
4096,1,BA,A,redo,0,1134225,0
4096,1,BA,A,redo,1,1410600,0
4096,1,BA,A,redo,2,1143188,1
4096,1,BA,A,redo,3,1228887,1
4096,1,BA,A,redo,4,1299414,1
4096,1,BA,A,redo,5,1268256,1
4096,1,BA,A,redo,6,1508667,1
4096,1,BA,A,redo,7,1279974,1
4096,1,BA,A,reopen,0,32650072,1
4096,1,BA,A,retry,0,30365,0
4096,1,BA,A,retry,1,24367,0
4096,1,BA,A,retry,2,25318,1
4096,1,BA,A,retry,3,52810,1
4096,1,BA,A,retry,4,25889,1
4096,1,BA,A,retry,5,28843,1
4096,1,BA,A,retry,6,27541,1
4096,1,BA,A,retry,7,25919,1
4096,1,BA,A,seed,0,114993697,1
4096,1,BA,A,top,0,515635,0
4096,1,BA,A,top,1,304377,0
4096,1,BA,A,top,2,445810,1
4096,1,BA,A,top,3,321393,1
4096,1,BA,A,top,4,375574,1
4096,1,BA,A,top,5,298869,1
4096,1,BA,A,top,6,310347,1
4096,1,BA,A,top,7,298149,1
4096,1,BA,A,update,0,1395418,0
4096,1,BA,A,update,1,1033293,0
4096,1,BA,A,update,2,1394686,1
4096,1,BA,A,update,3,1316298,1
4096,1,BA,A,update,4,1151301,1
4096,1,BA,A,update,5,1143188,1
4096,1,BA,A,update,6,1382227,1
4096,1,BA,A,update,7,1279473,1
4096,1,BA,A,watch_init,0,2658496,1
4096,2,AB,A,delete,0,1252980,0
4096,2,AB,A,delete,1,1291078,0
4096,2,AB,A,delete,2,1318460,1
4096,2,AB,A,delete,3,1277017,1
4096,2,AB,A,delete,4,1181022,1
4096,2,AB,A,delete,5,1056634,1
4096,2,AB,A,delete,6,1253692,1
4096,2,AB,A,delete,7,1105348,1
4096,2,AB,A,delta,33,52680,0
4096,2,AB,A,delta,34,30836,0
4096,2,AB,A,delta,35,41873,0
4096,2,AB,A,delta,36,32068,0
4096,2,AB,A,delta,37,39329,0
4096,2,AB,A,delta,38,32940,0
4096,2,AB,A,delta,39,33030,0
4096,2,AB,A,delta,40,27371,0
4096,2,AB,A,delta,41,42304,0
4096,2,AB,A,delta,42,33000,0
4096,2,AB,A,delta,43,33730,0
4096,2,AB,A,delta,44,52950,0
4096,2,AB,A,delta,45,33971,1
4096,2,AB,A,delta,46,32670,1
4096,2,AB,A,delta,47,44066,1
4096,2,AB,A,delta,48,29294,1
4096,2,AB,A,delta,49,27752,1
4096,2,AB,A,delta,50,29245,1
4096,2,AB,A,delta,51,29885,1
4096,2,AB,A,delta,52,25118,1
4096,2,AB,A,delta,53,34942,1
4096,2,AB,A,delta,54,26350,1
4096,2,AB,A,delta,55,26309,1
4096,2,AB,A,delta,56,27372,1
4096,2,AB,A,delta,57,26901,1
4096,2,AB,A,delta,58,25318,1
4096,2,AB,A,delta,59,33741,1
4096,2,AB,A,delta,60,26270,1
4096,2,AB,A,delta,61,26750,1
4096,2,AB,A,delta,62,30686,1
4096,2,AB,A,delta,63,32178,1
4096,2,AB,A,delta,64,29204,1
4096,2,AB,A,delta,65,40251,1
4096,2,AB,A,delta,66,49645,1
4096,2,AB,A,delta,67,32990,1
4096,2,AB,A,delta,68,33230,1
4096,2,AB,A,delta,69,31618,1
4096,2,AB,A,delta,70,69085,1
4096,2,AB,A,delta,71,39019,1
4096,2,AB,A,delta,72,30646,1
4096,2,AB,A,delta,73,53471,1
4096,2,AB,A,delta,74,32930,1
4096,2,AB,A,delta,75,32980,1
4096,2,AB,A,delta,76,31417,1
4096,2,AB,A,delta,77,38829,1
4096,2,AB,A,delta,78,30556,1
4096,2,AB,A,delta,79,34361,1
4096,2,AB,A,delta,80,32909,1
4096,2,AB,A,filter,0,385221,0
4096,2,AB,A,filter,1,397039,0
4096,2,AB,A,filter,2,369207,1
4096,2,AB,A,filter,3,633826,1
4096,2,AB,A,filter,4,394475,1
4096,2,AB,A,filter,5,418121,1
4096,2,AB,A,filter,6,402047,1
4096,2,AB,A,filter,7,402017,1
4096,2,AB,A,history,0,821980,1
4096,2,AB,A,history_point,0,275176,1
4096,2,AB,A,insert,0,1303387,0
4096,2,AB,A,insert,1,1109334,0
4096,2,AB,A,insert,2,1397589,1
4096,2,AB,A,insert,3,2471049,1
4096,2,AB,A,insert,4,1174282,1
4096,2,AB,A,insert,5,1346061,1
4096,2,AB,A,insert,6,1307202,1
4096,2,AB,A,insert,7,1372420,1
4096,2,AB,A,inverse,0,1243566,0
4096,2,AB,A,inverse,1,1211829,0
4096,2,AB,A,inverse,2,1401925,1
4096,2,AB,A,inverse,3,1113830,1
4096,2,AB,A,inverse,4,1224668,1
4096,2,AB,A,inverse,5,1193571,1
4096,2,AB,A,inverse,6,1225499,1
4096,2,AB,A,inverse,7,1185259,1
4096,2,AB,A,mixed,0,1248244,0
4096,2,AB,A,mixed,1,1387864,0
4096,2,AB,A,mixed,2,1519843,1
4096,2,AB,A,mixed,3,1255785,1
4096,2,AB,A,mixed,4,1400273,1
4096,2,AB,A,mixed,5,1246952,1
4096,2,AB,A,mixed,6,1297878,1
4096,2,AB,A,mixed,7,1258509,1
4096,2,AB,A,point,0,38058,0
4096,2,AB,A,point,1,46300,0
4096,2,AB,A,point,2,24157,1
4096,2,AB,A,point,3,26380,1
4096,2,AB,A,point,4,25849,1
4096,2,AB,A,point,5,27221,1
4096,2,AB,A,point,6,33140,1
4096,2,AB,A,point,7,33331,1
4096,2,AB,A,redo,0,1209725,0
4096,2,AB,A,redo,1,1342505,0
4096,2,AB,A,redo,2,1177988,1
4096,2,AB,A,redo,3,1375546,1
4096,2,AB,A,redo,4,1555287,1
4096,2,AB,A,redo,5,1166661,1
4096,2,AB,A,redo,6,1339391,1
4096,2,AB,A,redo,7,1479262,1
4096,2,AB,A,reopen,0,30807627,1
4096,2,AB,A,retry,0,31247,0
4096,2,AB,A,retry,1,28363,0
4096,2,AB,A,retry,2,32169,1
4096,2,AB,A,retry,3,26360,1
4096,2,AB,A,retry,4,25459,1
4096,2,AB,A,retry,5,29355,1
4096,2,AB,A,retry,6,28543,1
4096,2,AB,A,retry,7,29104,1
4096,2,AB,A,seed,0,106894504,1
4096,2,AB,A,top,0,309788,0
4096,2,AB,A,top,1,335487,0
4096,2,AB,A,top,2,533515,1
4096,2,AB,A,top,3,354775,1
4096,2,AB,A,top,4,297729,1
4096,2,AB,A,top,5,333744,1
4096,2,AB,A,top,6,332121,1
4096,2,AB,A,top,7,349478,1
4096,2,AB,A,update,0,1693365,0
4096,2,AB,A,update,1,1300002,0
4096,2,AB,A,update,2,1390679,1
4096,2,AB,A,update,3,1146600,1
4096,2,AB,A,update,4,1214082,1
4096,2,AB,A,update,5,1368945,1
4096,2,AB,A,update,6,1062333,1
4096,2,AB,A,update,7,1150425,1
4096,2,AB,A,watch_init,0,2148052,1
4096,2,AB,B,delete,0,1346491,0
4096,2,AB,B,delete,1,1246541,0
4096,2,AB,B,delete,2,1179229,1
4096,2,AB,B,delete,3,1117927,1
4096,2,AB,B,delete,4,1263106,1
4096,2,AB,B,delete,5,1043695,1
4096,2,AB,B,delete,6,1037927,1
4096,2,AB,B,delete,7,1202965,1
4096,2,AB,B,delta,33,40641,0
4096,2,AB,B,delta,34,23866,0
4096,2,AB,B,delta,35,34222,0
4096,2,AB,B,delta,36,26019,0
4096,2,AB,B,delta,37,25398,0
4096,2,AB,B,delta,38,26540,0
4096,2,AB,B,delta,39,26981,0
4096,2,AB,B,delta,40,22624,0
4096,2,AB,B,delta,41,35743,0
4096,2,AB,B,delta,42,26319,0
4096,2,AB,B,delta,43,25398,0
4096,2,AB,B,delta,44,26901,0
4096,2,AB,B,delta,45,26290,1
4096,2,AB,B,delta,46,23556,1
4096,2,AB,B,delta,47,33251,1
4096,2,AB,B,delta,48,25368,1
4096,2,AB,B,delta,49,24767,1
4096,2,AB,B,delta,50,40811,1
4096,2,AB,B,delta,51,26630,1
4096,2,AB,B,delta,52,23616,1
4096,2,AB,B,delta,53,32599,1
4096,2,AB,B,delta,54,24937,1
4096,2,AB,B,delta,55,26110,1
4096,2,AB,B,delta,56,25799,1
4096,2,AB,B,delta,57,48973,1
4096,2,AB,B,delta,58,23666,1
4096,2,AB,B,delta,59,32169,1
4096,2,AB,B,delta,60,26089,1
4096,2,AB,B,delta,61,27482,1
4096,2,AB,B,delta,62,26009,1
4096,2,AB,B,delta,63,25759,1
4096,2,AB,B,delta,64,23496,1
4096,2,AB,B,delta,65,32689,1
4096,2,AB,B,delta,66,24427,1
4096,2,AB,B,delta,67,24287,1
4096,2,AB,B,delta,68,25579,1
4096,2,AB,B,delta,69,26560,1
4096,2,AB,B,delta,70,24197,1
4096,2,AB,B,delta,71,32039,1
4096,2,AB,B,delta,72,25288,1
4096,2,AB,B,delta,73,26319,1
4096,2,AB,B,delta,74,25128,1
4096,2,AB,B,delta,75,254303,1
4096,2,AB,B,delta,76,23866,1
4096,2,AB,B,delta,77,33040,1
4096,2,AB,B,delta,78,25679,1
4096,2,AB,B,delta,79,25148,1
4096,2,AB,B,delta,80,26450,1
4096,2,AB,B,filter,0,494887,0
4096,2,AB,B,filter,1,449839,0
4096,2,AB,B,filter,2,478983,1
4096,2,AB,B,filter,3,437690,1
4096,2,AB,B,filter,4,481386,1
4096,2,AB,B,filter,5,417940,1
4096,2,AB,B,filter,6,408556,1
4096,2,AB,B,filter,7,435136,1
4096,2,AB,B,history,0,865746,1
4096,2,AB,B,history_point,0,245280,1
4096,2,AB,B,insert,0,1328264,0
4096,2,AB,B,insert,1,1182745,0
4096,2,AB,B,insert,2,1151958,1
4096,2,AB,B,insert,3,1240102,1
4096,2,AB,B,insert,4,1458541,1
4096,2,AB,B,insert,5,1295075,1
4096,2,AB,B,insert,6,1077195,1
4096,2,AB,B,insert,7,1232580,1
4096,2,AB,B,inverse,0,1266752,0
4096,2,AB,B,inverse,1,1240582,0
4096,2,AB,B,inverse,2,1155303,1
4096,2,AB,B,inverse,3,1170766,1
4096,2,AB,B,inverse,4,1779866,1
4096,2,AB,B,inverse,5,1023414,1
4096,2,AB,B,inverse,6,1159499,1
4096,2,AB,B,inverse,7,1416527,1
4096,2,AB,B,mixed,0,1395716,0
4096,2,AB,B,mixed,1,1723962,0
4096,2,AB,B,mixed,2,1542437,1
4096,2,AB,B,mixed,3,1397128,1
4096,2,AB,B,mixed,4,1200812,1
4096,2,AB,B,mixed,5,1439772,1
4096,2,AB,B,mixed,6,1394133,1
4096,2,AB,B,mixed,7,1486373,1
4096,2,AB,B,point,0,24547,0
4096,2,AB,B,point,1,46921,0
4096,2,AB,B,point,2,24968,1
4096,2,AB,B,point,3,22343,1
4096,2,AB,B,point,4,26069,1
4096,2,AB,B,point,5,24667,1
4096,2,AB,B,point,6,24577,1
4096,2,AB,B,point,7,25138,1
4096,2,AB,B,redo,0,1290968,0
4096,2,AB,B,redo,1,1489528,0
4096,2,AB,B,redo,2,1192369,1
4096,2,AB,B,redo,3,1241753,1
4096,2,AB,B,redo,4,1487976,1
4096,2,AB,B,redo,5,1131667,1
4096,2,AB,B,redo,6,1277468,1
4096,2,AB,B,redo,7,1370979,1
4096,2,AB,B,reopen,0,34923729,1
4096,2,AB,B,retry,0,26320,0
4096,2,AB,B,retry,1,25859,0
4096,2,AB,B,retry,2,23906,1
4096,2,AB,B,retry,3,23555,1
4096,2,AB,B,retry,4,24036,1
4096,2,AB,B,retry,5,24107,1
4096,2,AB,B,retry,6,23866,1
4096,2,AB,B,retry,7,24126,1
4096,2,AB,B,seed,0,104385152,1
4096,2,AB,B,top,0,297489,0
4096,2,AB,B,top,1,308475,0
4096,2,AB,B,top,2,301435,1
4096,2,AB,B,top,3,297008,1
4096,2,AB,B,top,4,300433,1
4096,2,AB,B,top,5,331671,1
4096,2,AB,B,top,6,356227,1
4096,2,AB,B,top,7,298490,1
4096,2,AB,B,update,0,1387964,0
4096,2,AB,B,update,1,1401665,0
4096,2,AB,B,update,2,1063264,1
4096,2,AB,B,update,3,1256847,1
4096,2,AB,B,update,4,1215595,1
4096,2,AB,B,update,5,1160070,1
4096,2,AB,B,update,6,1226681,1
4096,2,AB,B,update,7,1302525,1
4096,2,AB,B,watch_init,0,3404227,1
4096,3,BA,B,delete,0,1591932,0
4096,3,BA,B,delete,1,1506759,0
4096,3,BA,B,delete,2,1321784,1
4096,3,BA,B,delete,3,1210797,1
4096,3,BA,B,delete,4,1187241,1
4096,3,BA,B,delete,5,1179960,1
4096,3,BA,B,delete,6,1177857,1
4096,3,BA,B,delete,7,1217548,1
4096,3,BA,B,delta,33,47231,0
4096,3,BA,B,delta,34,24096,0
4096,3,BA,B,delta,35,36566,0
4096,3,BA,B,delta,36,30476,0
4096,3,BA,B,delta,37,29614,0
4096,3,BA,B,delta,38,29385,0
4096,3,BA,B,delta,39,28393,0
4096,3,BA,B,delta,40,24768,0
4096,3,BA,B,delta,41,34262,0
4096,3,BA,B,delta,42,28293,0
4096,3,BA,B,delta,43,41162,0
4096,3,BA,B,delta,44,27411,0
4096,3,BA,B,delta,45,27812,1
4096,3,BA,B,delta,46,50386,1
4096,3,BA,B,delta,47,37567,1
4096,3,BA,B,delta,48,26730,1
4096,3,BA,B,delta,49,31407,1
4096,3,BA,B,delta,50,38729,1
4096,3,BA,B,delta,51,36354,1
4096,3,BA,B,delta,52,27741,1
4096,3,BA,B,delta,53,35463,1
4096,3,BA,B,delta,54,25859,1
4096,3,BA,B,delta,55,25198,1
4096,3,BA,B,delta,56,25578,1
4096,3,BA,B,delta,57,28844,1
4096,3,BA,B,delta,58,24056,1
4096,3,BA,B,delta,59,55344,1
4096,3,BA,B,delta,60,26350,1
4096,3,BA,B,delta,61,26390,1
4096,3,BA,B,delta,62,25208,1
4096,3,BA,B,delta,63,28273,1
4096,3,BA,B,delta,64,51077,1
4096,3,BA,B,delta,65,33831,1
4096,3,BA,B,delta,66,26159,1
4096,3,BA,B,delta,67,26760,1
4096,3,BA,B,delta,68,26840,1
4096,3,BA,B,delta,69,25899,1
4096,3,BA,B,delta,70,29224,1
4096,3,BA,B,delta,71,33460,1
4096,3,BA,B,delta,72,25729,1
4096,3,BA,B,delta,73,28002,1
4096,3,BA,B,delta,74,26090,1
4096,3,BA,B,delta,75,26570,1
4096,3,BA,B,delta,76,24236,1
4096,3,BA,B,delta,77,32128,1
4096,3,BA,B,delta,78,25028,1
4096,3,BA,B,delta,79,25328,1
4096,3,BA,B,delta,80,25358,1
4096,3,BA,B,filter,0,422707,0
4096,3,BA,B,filter,1,607887,0
4096,3,BA,B,filter,2,367455,1
4096,3,BA,B,filter,3,451341,1
4096,3,BA,B,filter,4,390339,1
4096,3,BA,B,filter,5,434776,1
4096,3,BA,B,filter,6,466043,1
4096,3,BA,B,filter,7,413714,1
4096,3,BA,B,history,0,784774,1
4096,3,BA,B,history_point,0,234985,1
4096,3,BA,B,insert,0,1874789,0
4096,3,BA,B,insert,1,1505412,0
4096,3,BA,B,insert,2,1479248,1
4096,3,BA,B,insert,3,1781078,1
4096,3,BA,B,insert,4,1252460,1
4096,3,BA,B,insert,5,1710941,1
4096,3,BA,B,insert,6,1251749,1
4096,3,BA,B,insert,7,1448345,1
4096,3,BA,B,inverse,0,2022262,0
4096,3,BA,B,inverse,1,1383929,0
4096,3,BA,B,inverse,2,3729858,1
4096,3,BA,B,inverse,3,1107141,1
4096,3,BA,B,inverse,4,1329476,1
4096,3,BA,B,inverse,5,1288904,1
4096,3,BA,B,inverse,6,1408145,1
4096,3,BA,B,inverse,7,1120140,1
4096,3,BA,B,mixed,0,1606974,0
4096,3,BA,B,mixed,1,1282916,0
4096,3,BA,B,mixed,2,1586034,1
4096,3,BA,B,mixed,3,1390979,1
4096,3,BA,B,mixed,4,1287693,1
4096,3,BA,B,mixed,5,1539193,1
4096,3,BA,B,mixed,6,1513253,1
4096,3,BA,B,mixed,7,1314243,1
4096,3,BA,B,point,0,37386,0
4096,3,BA,B,point,1,30827,0
4096,3,BA,B,point,2,27382,1
4096,3,BA,B,point,3,36765,1
4096,3,BA,B,point,4,26870,1
4096,3,BA,B,point,5,27362,1
4096,3,BA,B,point,6,27202,1
4096,3,BA,B,point,7,27351,1
4096,3,BA,B,redo,0,1620676,0
4096,3,BA,B,redo,1,1413563,0
4096,3,BA,B,redo,2,1894318,1
4096,3,BA,B,redo,3,1194453,1
4096,3,BA,B,redo,4,1095013,1
4096,3,BA,B,redo,5,1378119,1
4096,3,BA,B,redo,6,1251298,1
4096,3,BA,B,redo,7,1171277,1
4096,3,BA,B,reopen,0,33487541,1
4096,3,BA,B,retry,0,28092,0
4096,3,BA,B,retry,1,25329,0
4096,3,BA,B,retry,2,26710,1
4096,3,BA,B,retry,3,29054,1
4096,3,BA,B,retry,4,25228,1
4096,3,BA,B,retry,5,30155,1
4096,3,BA,B,retry,6,25910,1
4096,3,BA,B,retry,7,24347,1
4096,3,BA,B,seed,0,123269888,1
4096,3,BA,B,top,0,347385,0
4096,3,BA,B,top,1,598253,0
4096,3,BA,B,top,2,319181,1
4096,3,BA,B,top,3,323909,1
4096,3,BA,B,top,4,341164,1
4096,3,BA,B,top,5,301546,1
4096,3,BA,B,top,6,299732,1
4096,3,BA,B,top,7,295425,1
4096,3,BA,B,update,0,1553975,0
4096,3,BA,B,update,1,1235734,0
4096,3,BA,B,update,2,1236856,1
4096,3,BA,B,update,3,1394715,1
4096,3,BA,B,update,4,1201062,1
4096,3,BA,B,update,5,1392131,1
4096,3,BA,B,update,6,1331739,1
4096,3,BA,B,update,7,1120190,1
4096,3,BA,B,watch_init,0,8959599,1
4096,3,BA,A,delete,0,1288564,0
4096,3,BA,A,delete,1,1387994,0
4096,3,BA,A,delete,2,1297518,1
4096,3,BA,A,delete,3,1408996,1
4096,3,BA,A,delete,4,1196095,1
4096,3,BA,A,delete,5,1109003,1
4096,3,BA,A,delete,6,1159780,1
4096,3,BA,A,delete,7,1130416,1
4096,3,BA,A,delta,33,49695,0
4096,3,BA,A,delta,34,24107,0
4096,3,BA,A,delta,35,36776,0
4096,3,BA,A,delta,36,28523,0
4096,3,BA,A,delta,37,27832,0
4096,3,BA,A,delta,38,29235,0
4096,3,BA,A,delta,39,29595,0
4096,3,BA,A,delta,40,25969,0
4096,3,BA,A,delta,41,37466,0
4096,3,BA,A,delta,42,27071,0
4096,3,BA,A,delta,43,28103,0
4096,3,BA,A,delta,44,28023,0
4096,3,BA,A,delta,45,52729,1
4096,3,BA,A,delta,46,26250,1
4096,3,BA,A,delta,47,50987,1
4096,3,BA,A,delta,48,27241,1
4096,3,BA,A,delta,49,27231,1
4096,3,BA,A,delta,50,46450,1
4096,3,BA,A,delta,51,26350,1
4096,3,BA,A,delta,52,24807,1
4096,3,BA,A,delta,53,35003,1
4096,3,BA,A,delta,54,27601,1
4096,3,BA,A,delta,55,26711,1
4096,3,BA,A,delta,56,29164,1
4096,3,BA,A,delta,57,27151,1
4096,3,BA,A,delta,58,25157,1
4096,3,BA,A,delta,59,32900,1
4096,3,BA,A,delta,60,26459,1
4096,3,BA,A,delta,61,43276,1
4096,3,BA,A,delta,62,35444,1
4096,3,BA,A,delta,63,31567,1
4096,3,BA,A,delta,64,28523,1
4096,3,BA,A,delta,65,39339,1
4096,3,BA,A,delta,66,30586,1
4096,3,BA,A,delta,67,33059,1
4096,3,BA,A,delta,68,32328,1
4096,3,BA,A,delta,69,30656,1
4096,3,BA,A,delta,70,29504,1
4096,3,BA,A,delta,71,39580,1
4096,3,BA,A,delta,72,30095,1
4096,3,BA,A,delta,73,32980,1
4096,3,BA,A,delta,74,31798,1
4096,3,BA,A,delta,75,50246,1
4096,3,BA,A,delta,76,29285,1
4096,3,BA,A,delta,77,35864,1
4096,3,BA,A,delta,78,25929,1
4096,3,BA,A,delta,79,26490,1
4096,3,BA,A,delta,80,26700,1
4096,3,BA,A,filter,0,358321,0
4096,3,BA,A,filter,1,385361,0
4096,3,BA,A,filter,2,394805,1
4096,3,BA,A,filter,3,349357,1
4096,3,BA,A,filter,4,404350,1
4096,3,BA,A,filter,5,407985,1
4096,3,BA,A,filter,6,400504,1
4096,3,BA,A,filter,7,415006,1
4096,3,BA,A,history,0,731964,1
4096,3,BA,A,history_point,0,236487,1
4096,3,BA,A,insert,0,1754177,0
4096,3,BA,A,insert,1,1322926,0
4096,3,BA,A,insert,2,1289296,1
4096,3,BA,A,insert,3,1429928,1
4096,3,BA,A,insert,4,1470019,1
4096,3,BA,A,insert,5,1116484,1
4096,3,BA,A,insert,6,1161983,1
4096,3,BA,A,insert,7,1180120,1
4096,3,BA,A,inverse,0,1288485,0
4096,3,BA,A,inverse,1,1523549,0
4096,3,BA,A,inverse,2,1253862,1
4096,3,BA,A,inverse,3,1252760,1
4096,3,BA,A,inverse,4,1313462,1
4096,3,BA,A,inverse,5,1192639,1
4096,3,BA,A,inverse,6,1148553,1
4096,3,BA,A,inverse,7,1131427,1
4096,3,BA,A,mixed,0,1564952,0
4096,3,BA,A,mixed,1,1413403,0
4096,3,BA,A,mixed,2,1305450,1
4096,3,BA,A,mixed,3,1304389,1
4096,3,BA,A,mixed,4,1284228,1
4096,3,BA,A,mixed,5,1234423,1
4096,3,BA,A,mixed,6,1326822,1
4096,3,BA,A,mixed,7,1316787,1
4096,3,BA,A,point,0,40011,0
4096,3,BA,A,point,1,26740,0
4096,3,BA,A,point,2,27131,1
4096,3,BA,A,point,3,20571,1
4096,3,BA,A,point,4,25288,1
4096,3,BA,A,point,5,57267,1
4096,3,BA,A,point,6,34352,1
4096,3,BA,A,point,7,31638,1
4096,3,BA,A,redo,0,1275805,0
4096,3,BA,A,redo,1,1311659,0
4096,3,BA,A,redo,2,1277929,1
4096,3,BA,A,redo,3,1075703,1
4096,3,BA,A,redo,4,1205234,1
4096,3,BA,A,redo,5,1237297,1
4096,3,BA,A,redo,6,1121532,1
4096,3,BA,A,redo,7,1039138,1
4096,3,BA,A,reopen,0,30970333,1
4096,3,BA,A,retry,0,27652,0
4096,3,BA,A,retry,1,26741,0
4096,3,BA,A,retry,2,24997,1
4096,3,BA,A,retry,3,25839,1
4096,3,BA,A,retry,4,27191,1
4096,3,BA,A,retry,5,32579,1
4096,3,BA,A,retry,6,30486,1
4096,3,BA,A,retry,7,29144,1
4096,3,BA,A,seed,0,104262927,1
4096,3,BA,A,top,0,330388,0
4096,3,BA,A,top,1,335607,0
4096,3,BA,A,top,2,305340,1
4096,3,BA,A,top,3,336377,1
4096,3,BA,A,top,4,302015,1
4096,3,BA,A,top,5,330759,1
4096,3,BA,A,top,6,337069,1
4096,3,BA,A,top,7,330799,1
4096,3,BA,A,update,0,1590780,0
4096,3,BA,A,update,1,1227692,0
4096,3,BA,A,update,2,1544291,1
4096,3,BA,A,update,3,1208473,1
4096,3,BA,A,update,4,1275425,1
4096,3,BA,A,update,5,1189234,1
4096,3,BA,A,update,6,1109234,1
4096,3,BA,A,update,7,1216216,1
4096,3,BA,A,watch_init,0,2180640,1
```
### c1704-previous/gamma
```csv
run,op,cycle,ns
n4096-p0-cfmd,seed,-1,63228734
n4096-p0-cfmd,join,0,3860936
n4096-p0-cfmd,anti,0,5253547
n4096-p0-cfmd,mixed,0,1742880
n4096-p0-cfmd,join,1,3655025
n4096-p0-cfmd,anti,1,1743040
n4096-p0-cfmd,mixed,1,1734998
n4096-p0-cfmd,join,2,3797169
n4096-p0-cfmd,anti,2,1829040
n4096-p0-cfmd,mixed,2,1342696
n4096-p0-cfmd,join,3,3464938
n4096-p0-cfmd,anti,3,1825174
n4096-p0-cfmd,mixed,3,1622719
n4096-p0-cfmd,join,4,3722537
n4096-p0-cfmd,anti,4,1665353
n4096-p0-cfmd,mixed,4,1409267
n4096-p0-cfmd,join,5,3695957
n4096-p0-cfmd,anti,5,1674196
n4096-p0-cfmd,mixed,5,2210575
n4096-p0-cfmd,join,6,3692451
n4096-p0-cfmd,anti,6,1532894
n4096-p0-cfmd,mixed,6,1415716
n4096-p0-cfmd,join,7,3366820
n4096-p0-cfmd,anti,7,1527745
n4096-p0-cfmd,mixed,7,1267572
n4096-p0-cfmd,reopen,-1,22300821
n4096-p0-cfmd,left,-1,640447
n4096-p0-cfmd,right,-1,229446
n4096-p0-cfmd,final_join,-1,3699943
n4096-p0-cfmd,final_anti,-1,1756430
n4096-p0-cfmd,history_admit,-1,120292
n4096-p0-cfmd,history_left,-1,812075
n4096-p0-cfmd,history_right,-1,315886
n4096-p0-cfmd,history_join,-1,3571599
n4096-p0-cfmd,history_anti,-1,1885134
n4096-p0-cfmd,receipts,-1,37647
n4096-p0-sqlite,seed,-1,440947788
n4096-p0-sqlite,join,0,13476095
n4096-p0-sqlite,anti,0,2298378
n4096-p0-sqlite,mixed,0,3390386
n4096-p0-sqlite,join,1,3740173
n4096-p0-sqlite,anti,1,1985706
n4096-p0-sqlite,mixed,1,1676019
n4096-p0-sqlite,join,2,3858242
n4096-p0-sqlite,anti,2,1690751
n4096-p0-sqlite,mixed,2,1526453
n4096-p0-sqlite,join,3,3535274
n4096-p0-sqlite,anti,3,1625382
n4096-p0-sqlite,mixed,3,1670360
n4096-p0-sqlite,join,4,3719462
n4096-p0-sqlite,anti,4,1516799
n4096-p0-sqlite,mixed,4,1680606
n4096-p0-sqlite,join,5,3685321
n4096-p0-sqlite,anti,5,1524761
n4096-p0-sqlite,mixed,5,1603210
n4096-p0-sqlite,join,6,3764791
n4096-p0-sqlite,anti,6,1685553
n4096-p0-sqlite,mixed,6,1708898
n4096-p0-sqlite,join,7,3470597
n4096-p0-sqlite,anti,7,1642018
n4096-p0-sqlite,mixed,7,1770972
n4096-p0-sqlite,reopen,-1,28499124
n4096-p0-sqlite,left,-1,1466203
n4096-p0-sqlite,right,-1,267694
n4096-p0-sqlite,final_join,-1,3107519
n4096-p0-sqlite,final_anti,-1,1519002
n4096-p0-sqlite,history_admit,-1,666326
n4096-p0-sqlite,history_left,-1,816722
n4096-p0-sqlite,history_right,-1,277789
n4096-p0-sqlite,history_join,-1,3091965
n4096-p0-sqlite,history_anti,-1,2927748
n4096-p0-sqlite,receipts,-1,158679
n4096-p1-cfmd,seed,-1,72879652
n4096-p1-cfmd,join,0,3870510
n4096-p1-cfmd,anti,0,1594877
n4096-p1-cfmd,mixed,0,1565863
n4096-p1-cfmd,join,1,3533161
n4096-p1-cfmd,anti,1,1640385
n4096-p1-cfmd,mixed,1,1801419
n4096-p1-cfmd,join,2,3359400
n4096-p1-cfmd,anti,2,1651111
n4096-p1-cfmd,mixed,2,2564500
n4096-p1-cfmd,join,3,3557759
n4096-p1-cfmd,anti,3,1601176
n4096-p1-cfmd,mixed,3,1998826
n4096-p1-cfmd,join,4,4094999
n4096-p1-cfmd,anti,4,1634677
n4096-p1-cfmd,mixed,4,1243226
n4096-p1-cfmd,join,5,3428804
n4096-p1-cfmd,anti,5,1538091
n4096-p1-cfmd,mixed,5,1349396
n4096-p1-cfmd,join,6,3328583
n4096-p1-cfmd,anti,6,1571001
n4096-p1-cfmd,mixed,6,1647862
n4096-p1-cfmd,join,7,3464538
n4096-p1-cfmd,anti,7,1571832
n4096-p1-cfmd,mixed,7,1529538
n4096-p1-cfmd,reopen,-1,22521935
n4096-p1-cfmd,left,-1,693747
n4096-p1-cfmd,right,-1,215445
n4096-p1-cfmd,final_join,-1,3754325
n4096-p1-cfmd,final_anti,-1,1576830
n4096-p1-cfmd,history_admit,-1,167483
n4096-p1-cfmd,history_left,-1,791174
n4096-p1-cfmd,history_right,-1,269286
n4096-p1-cfmd,history_join,-1,4031263
n4096-p1-cfmd,history_anti,-1,1910432
n4096-p1-cfmd,receipts,-1,43005
n4096-p1-sqlite,seed,-1,65683393
n4096-p1-sqlite,join,0,5788044
n4096-p1-sqlite,anti,0,1860998
n4096-p1-sqlite,mixed,0,1624502
n4096-p1-sqlite,join,1,3603227
n4096-p1-sqlite,anti,1,1604772
n4096-p1-sqlite,mixed,1,1409768
n4096-p1-sqlite,join,2,3965233
n4096-p1-sqlite,anti,2,1611282
n4096-p1-sqlite,mixed,2,1363728
n4096-p1-sqlite,join,3,3731190
n4096-p1-sqlite,anti,3,1548267
n4096-p1-sqlite,mixed,3,1355465
n4096-p1-sqlite,join,4,3512631
n4096-p1-sqlite,anti,4,1561747
n4096-p1-sqlite,mixed,4,1496794
n4096-p1-sqlite,join,5,3597869
n4096-p1-sqlite,anti,5,1609048
n4096-p1-sqlite,mixed,5,1339091
n4096-p1-sqlite,join,6,3538740
n4096-p1-sqlite,anti,6,2594395
n4096-p1-sqlite,mixed,6,1374234
n4096-p1-sqlite,join,7,3615456
n4096-p1-sqlite,anti,7,1631021
n4096-p1-sqlite,mixed,7,1393012
n4096-p1-sqlite,reopen,-1,26679768
n4096-p1-sqlite,left,-1,939628
n4096-p1-sqlite,right,-1,228064
n4096-p1-sqlite,final_join,-1,3926294
n4096-p1-sqlite,final_anti,-1,1534896
n4096-p1-sqlite,history_admit,-1,120712
n4096-p1-sqlite,history_left,-1,758285
n4096-p1-sqlite,history_right,-1,260453
n4096-p1-sqlite,history_join,-1,3296033
n4096-p1-sqlite,history_anti,-1,1649670
n4096-p1-sqlite,receipts,-1,60592
n4096-p2-cfmd,seed,-1,73505862
n4096-p2-cfmd,join,0,4686712
n4096-p2-cfmd,anti,0,1767588
n4096-p2-cfmd,mixed,0,1751313
n4096-p2-cfmd,join,1,3435544
n4096-p2-cfmd,anti,1,1680565
n4096-p2-cfmd,mixed,1,1544531
n4096-p2-cfmd,join,2,3852032
n4096-p2-cfmd,anti,2,1545752
n4096-p2-cfmd,mixed,2,2862830
n4096-p2-cfmd,join,3,4955247
n4096-p2-cfmd,anti,3,1710371
n4096-p2-cfmd,mixed,3,2045076
n4096-p2-cfmd,join,4,3822328
n4096-p2-cfmd,anti,4,1821208
n4096-p2-cfmd,mixed,4,1803812
n4096-p2-cfmd,join,5,3608985
n4096-p2-cfmd,anti,5,1683410
n4096-p2-cfmd,mixed,5,1627055
n4096-p2-cfmd,join,6,4074298
n4096-p2-cfmd,anti,6,1616139
n4096-p2-cfmd,mixed,6,1649469
n4096-p2-cfmd,join,7,4139536
n4096-p2-cfmd,anti,7,1666776
n4096-p2-cfmd,mixed,7,4027683
n4096-p2-cfmd,reopen,-1,23068359
n4096-p2-cfmd,left,-1,612294
n4096-p2-cfmd,right,-1,313072
n4096-p2-cfmd,final_join,-1,3655936
n4096-p2-cfmd,final_anti,-1,1548257
n4096-p2-cfmd,history_admit,-1,131208
n4096-p2-cfmd,history_left,-1,730482
n4096-p2-cfmd,history_right,-1,266231
n4096-p2-cfmd,history_join,-1,3999665
n4096-p2-cfmd,history_anti,-1,1696811
n4096-p2-cfmd,receipts,-1,34782
n4096-p2-sqlite,seed,-1,71963108
n4096-p2-sqlite,join,0,4232216
n4096-p2-sqlite,anti,0,1618482
n4096-p2-sqlite,mixed,0,1683165
n4096-p2-sqlite,join,1,3503827
n4096-p2-sqlite,anti,1,1565252
n4096-p2-sqlite,mixed,1,1514725
n4096-p2-sqlite,join,2,3475684
n4096-p2-sqlite,anti,2,1807317
n4096-p2-sqlite,mixed,2,1742094
n4096-p2-sqlite,join,3,3476877
n4096-p2-sqlite,anti,3,1624652
n4096-p2-sqlite,mixed,3,1567570
n4096-p2-sqlite,join,4,3296805
n4096-p2-sqlite,anti,4,1589659
n4096-p2-sqlite,mixed,4,1503588
n4096-p2-sqlite,join,5,3492289
n4096-p2-sqlite,anti,5,1551852
n4096-p2-sqlite,mixed,5,1685994
n4096-p2-sqlite,join,6,4064403
n4096-p2-sqlite,anti,6,1652403
n4096-p2-sqlite,mixed,6,1829801
n4096-p2-sqlite,join,7,3619171
n4096-p2-sqlite,anti,7,1539983
n4096-p2-sqlite,mixed,7,1632964
n4096-p2-sqlite,reopen,-1,20829711
n4096-p2-sqlite,left,-1,615779
n4096-p2-sqlite,right,-1,227082
n4096-p2-sqlite,final_join,-1,3104464
n4096-p2-sqlite,final_anti,-1,1628077
n4096-p2-sqlite,history_admit,-1,117247
n4096-p2-sqlite,history_left,-1,726706
n4096-p2-sqlite,history_right,-1,262466
n4096-p2-sqlite,history_join,-1,3105275
n4096-p2-sqlite,history_anti,-1,1675298
n4096-p2-sqlite,receipts,-1,72940
n4096-p3-cfmd,seed,-1,117396887
n4096-p3-cfmd,join,0,4177011
n4096-p3-cfmd,anti,0,1660077
n4096-p3-cfmd,mixed,0,1884504
n4096-p3-cfmd,join,1,3694987
n4096-p3-cfmd,anti,1,1611924
n4096-p3-cfmd,mixed,1,1914645
n4096-p3-cfmd,join,2,4596999
n4096-p3-cfmd,anti,2,1577272
n4096-p3-cfmd,mixed,2,1758870
n4096-p3-cfmd,join,3,11781388
n4096-p3-cfmd,anti,3,1645745
n4096-p3-cfmd,mixed,3,3194614
n4096-p3-cfmd,join,4,7728964
n4096-p3-cfmd,anti,4,3692913
n4096-p3-cfmd,mixed,4,2476268
n4096-p3-cfmd,join,5,3728337
n4096-p3-cfmd,anti,5,1663352
n4096-p3-cfmd,mixed,5,1991134
n4096-p3-cfmd,join,6,3697341
n4096-p3-cfmd,anti,6,1620578
n4096-p3-cfmd,mixed,6,2138416
n4096-p3-cfmd,join,7,3515527
n4096-p3-cfmd,anti,7,1575139
n4096-p3-cfmd,mixed,7,1598078
n4096-p3-cfmd,reopen,-1,21941147
n4096-p3-cfmd,left,-1,598690
n4096-p3-cfmd,right,-1,215143
n4096-p3-cfmd,final_join,-1,3401295
n4096-p3-cfmd,final_anti,-1,1615970
n4096-p3-cfmd,history_admit,-1,172420
n4096-p3-cfmd,history_left,-1,784390
n4096-p3-cfmd,history_right,-1,260171
n4096-p3-cfmd,history_join,-1,3845513
n4096-p3-cfmd,history_anti,-1,2008311
n4096-p3-cfmd,receipts,-1,55043
n4096-p3-sqlite,seed,-1,79598420
n4096-p3-sqlite,join,0,5214739
n4096-p3-sqlite,anti,0,1955892
n4096-p3-sqlite,mixed,0,1747617
n4096-p3-sqlite,join,1,4278115
n4096-p3-sqlite,anti,1,1598873
n4096-p3-sqlite,mixed,1,1538121
n4096-p3-sqlite,join,2,4355462
n4096-p3-sqlite,anti,2,1659925
n4096-p3-sqlite,mixed,2,1539042
n4096-p3-sqlite,join,3,3795026
n4096-p3-sqlite,anti,3,1769790
n4096-p3-sqlite,mixed,3,1648918
n4096-p3-sqlite,join,4,3866484
n4096-p3-sqlite,anti,4,1688708
n4096-p3-sqlite,mixed,4,1783241
n4096-p3-sqlite,join,5,4101259
n4096-p3-sqlite,anti,5,2026037
n4096-p3-sqlite,mixed,5,1734297
n4096-p3-sqlite,join,6,3844712
n4096-p3-sqlite,anti,6,2055182
n4096-p3-sqlite,mixed,6,1988922
n4096-p3-sqlite,join,7,4023742
n4096-p3-sqlite,anti,7,1766766
n4096-p3-sqlite,mixed,7,1698733
n4096-p3-sqlite,reopen,-1,38337020
n4096-p3-sqlite,left,-1,621598
n4096-p3-sqlite,right,-1,227774
n4096-p3-sqlite,final_join,-1,4503175
n4096-p3-sqlite,final_anti,-1,50699905
n4096-p3-sqlite,history_admit,-1,5681213
n4096-p3-sqlite,history_left,-1,2259989
n4096-p3-sqlite,history_right,-1,406311
n4096-p3-sqlite,history_join,-1,6568528
n4096-p3-sqlite,history_anti,-1,1697343
n4096-p3-sqlite,receipts,-1,306341
```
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
