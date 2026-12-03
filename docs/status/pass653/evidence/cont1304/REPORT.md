# CONT1304 exact history-owner and WAL-fence research
Start 2026-12-03T19:40:01+00:00, cut 2026-12-03T20:00:02.179804+00:00, factual wall 1201s; selected c1707.
SQLite gate OPEN, original PASS653 6/7; original c1700 ZDM exactly 17/17; carry or scoped original tests only. Never transfer candidate results to a carried source.

## History ownership and exact verification
Fixed-coordinate scopes are distinct semantics. Only backing pages alias when they start with the same immutable owner and get the same complete ordered exact edit roster. No digest proof or equality between scopes, no query routing. Revisions preserve old pin, and a differing action/coordinate or owner uses an independent patch.
c1707 statuses {'check': '0', 'release': '0', 'scope-tests': '0', 'scalar-sqlite': '0', 'gamma-sqlite': '0', 'scalar-previous': '0', 'gamma-previous': '0', 'large': '0', 'all-oracle': '0'}. Public integration 28/28. Exact c1707 old BTreeMap/pinned geometry test statuses {'c1707-oracle-cont1703_partition_': '0', 'c1707-oracle-cont1707_owner_sharing_exact_actions_and_old_pin': '0'}; original selected gate scopes {'c1707-zdm-cont1236_integrated_': '0', 'c1707-zdm-cont1548_sparse_lineage_rechecks': '0', 'c1707-zdm-cont1685_real_writers_queue': '0', 'c1707-zdm-cont1696_archived_query': '0', 'c1707-zdm-cont1697_nonrelation_proof': '0', 'c1707-zdm-cont1703_partition_': '0'}.
Forwards WAL c1708 scoped state {'c1708-deferred-fence': '0', 'c1708-original-deferred': '0'}; no source promoted on that basis.

## N4096 exact original 31-operation matrix
Same fresh paired AB/BA CPU0 release windows; SQLite 3.46.1 C -O3, Rust 1.100.0 offline --locked. WAL/FULL with no close checkpoint. Reopen fresh process/runtime (cold OS page cache not asserted). Ratios are per-operation paired medians with independent bounds. Missing forward results remain pending.
| Operation | c1706 ms | SQLite, c1706 window ms | c1706/SQLite | c1707 ms | SQLite, c1707 window ms | c1707/SQLite | c1707/c1706 |
|---|---:|---:|---:|---:|---:|---:|---:|
| Γ/Bag historical admission | 0.1417 | 3.8272 | 0.038× [0.018–0.042] | 0.1453 | 3.6523 | 0.040× [0.032–0.824] | 0.831× [0.192–1.058] |
| Γ/Bag historical right | 0.2685 | 0.3626 | 0.732× [0.399–0.803] | 0.3669 | 0.3080 | 1.204× [1.030–15.367] | 0.887× [0.413–0.994] |
| Γ/Bag historical left | 0.7241 | 1.1501 | 0.650× [0.195–0.760] | 0.7922 | 1.0285 | 0.808× [0.669–4.639] | 1.063× [0.915–1.134] |
| Γ/Bag receipts | 0.0354 | 0.0323 | 1.139× [0.160–2.106] | 0.0632 | 0.0211 | 3.262× [1.315–95.807] | 0.763× [0.689–0.878] |
| Delta | 0.0284 | 0.0254 | 1.084× [1.001–1.167] | 0.0254 | 0.0249 | 1.056× [0.932–1.085] | 0.997× [0.883–1.134] |
| Γ/Bag final antijoin | 1.5714 | 1.2014 | 1.305× [0.928–1.331] | 1.6484 | 1.2263 | 1.404× [1.263–5.411] | 0.949× [0.843–1.015] |
| Γ/Bag seed | 98.6006 | 65.7271 | 1.464× [1.209–6.092] | 65.0375 | 65.3235 | 1.015× [0.870–1.311] | 1.035× [0.983–1.079] |
| Γ/Bag historical join | 3.6933 | 2.1956 | 1.623× [1.288–1.725] | 4.1014 | 2.1117 | 1.944× [1.694–9.741] | 0.850× [0.680–1.082] |
| Γ/Bag left scan | 0.6240 | 0.5552 | 1.093× [0.573–1.127] | 0.6236 | 0.5875 | 1.172× [0.797–4.024] | 0.996× [0.504–1.018] |
| Γ/Bag final join | 3.7992 | 2.2200 | 1.597× [1.248–1.953] | 3.5138 | 2.2960 | 1.594× [0.919–5.686] | 0.911× [0.737–1.037] |
| History | 0.7933 | 0.8905 | 0.919× [0.772–1.080] | 0.6548 | 0.7951 | 0.792× [0.774–0.874] | 0.962× [0.903–1.393] |
| Γ/Bag right scan | 0.2422 | 0.2176 | 1.042× [0.740–1.414] | 0.2300 | 0.1847 | 1.215× [1.002–4.741] | 0.951× [0.881–0.996] |
| Γ/Bag historical antijoin | 1.8002 | 1.2616 | 1.382× [0.997–1.648] | 2.0218 | 1.1993 | 1.683× [1.209–32.762] | 0.976× [0.907–0.992] |
| Γ/Bag join | 3.8994 | 2.2022 | 1.619× [1.275–1.902] | 3.5556 | 2.2461 | 1.596× [1.466–1.638] | 1.025× [0.576–1.071] |
| Retry | 0.0268 | 0.0192 | 1.386× [1.307–1.551] | 0.0253 | 0.0180 | 1.449× [1.288–1.509] | 1.067× [1.001–1.148] |
| Γ/Bag antijoin | 1.7510 | 1.2431 | 1.294× [1.047–1.495] | 1.6618 | 1.2368 | 1.350× [1.293–1.395] | 1.009× [0.261–1.058] |
| Delete | 1.4077 | 0.7114 | 2.080× [1.851–2.109] | 1.1906 | 0.5089 | 2.245× [1.938–2.411] | 0.953× [0.896–1.091] |
| Γ/Bag mixed transaction | 1.9584 | 0.9545 | 1.914× [1.152–2.408] | 1.4622 | 0.8462 | 1.730× [1.592–1.959] | 0.998× [0.174–1.154] |
| Insert | 1.5087 | 0.7117 | 2.202× [1.733–2.342] | 1.2966 | 0.6117 | 2.146× [1.905–2.391] | 1.049× [0.896–1.053] |
| Update | 1.3657 | 0.6591 | 2.210× [1.711–2.264] | 1.2437 | 0.5461 | 2.188× [1.897–2.670] | 1.024× [0.938–1.108] |
| Scalar mixed transaction | 1.5466 | 0.6238 | 2.445× [2.100–2.849] | 1.4044 | 0.5819 | 2.468× [2.100–2.750] | 0.942× [0.773–1.067] |
| Redo | 1.4812 | 0.6186 | 2.449× [2.009–2.494] | 1.2264 | 0.5712 | 2.168× [2.042–2.459] | 0.958× [0.917–1.102] |
| Inverse | 1.4856 | 0.6382 | 2.218× [1.968–2.572] | 1.2732 | 0.5900 | 2.171× [1.945–2.313] | 0.975× [0.903–1.174] |
| Ordered top with ties | 0.3117 | 0.3607 | 0.821× [0.783–0.966] | 0.3098 | 0.3421 | 0.893× [0.876–0.927] | 0.975× [0.936–0.989] |
| Filter | 0.3879 | 0.1482 | 2.645× [2.540–3.121] | 0.3827 | 0.1384 | 2.758× [2.047–2.853] | 0.959× [0.873–1.301] |
| Scalar seed | 111.8451 | 47.8146 | 2.318× [2.220–2.536] | 99.8364 | 43.1090 | 2.374× [2.187–7.763] | 0.972× [0.794–4.278] |
| Point | 0.0298 | 0.0054 | 5.866× [4.696–5.910] | 0.0240 | 0.0053 | 4.513× [3.880–5.313] | 0.914× [0.781–0.997] |
| Watch init | 2.4207 | 0.4802 | 4.979× [4.531–6.026] | 2.7511 | 0.4307 | 5.958× [4.940–14.641] | 0.805× [0.414–0.986] |
| Γ/Bag reopen | 24.8111 | 1.4835 | 16.951× [1.157–18.259] | 22.4544 | 1.4811 | 16.850× [14.751–24.767] | 0.982× [0.620–1.043] |
| Historical point | 0.3523 | 0.0145 | 25.328× [18.194–33.848] | 0.2691 | 0.0148 | 20.323× [15.865–53.151] | 1.011× [0.687–4.410] |
| Scalar reopen | 30.8805 | 1.2455 | 25.885× [23.476–29.361] | 29.4817 | 1.0814 | 27.812× [26.014–28.600] | 1.042× [0.837–1.234] |
- selected reference c1706 ≤1.5×: medians 14/31, all four pairs 10/31.
- selected reference c1706 ≤3×: medians 26/31, all four pairs 24/31.
- selected reference c1706 Scalar seed: absolute excess to 1.5× 40.1232 ms.
- selected reference c1706 Scalar reopen: absolute excess to 1.5× 29.0122 ms.
- selected reference c1706 Γ/Bag reopen: absolute excess to 1.5× 22.5858 ms.
- selected reference c1706 Watch init: absolute excess to 1.5× 1.7004 ms.
- selected reference c1706 Scalar mixed transaction: absolute excess to 1.5× 0.6108 ms.
- forward c1707 ≤1.5×: medians 12/31, all four pairs 6/31.
- forward c1707 ≤3×: medians 25/31, all four pairs 16/31.
- forward c1707 Scalar seed: absolute excess to 1.5× 35.1728 ms.
- forward c1707 Scalar reopen: absolute excess to 1.5× 27.8596 ms.
- forward c1707 Γ/Bag reopen: absolute excess to 1.5× 20.2328 ms.
- forward c1707 Watch init: absolute excess to 1.5× 2.1052 ms.
- forward c1707 Γ/Bag historical join: absolute excess to 1.5× 0.9338 ms.

## Independently reversed Γ c1706 control
- Γ/Bag seed c1706/c1705: 0.731× [0.528–1.212] (reciprocal of reversed labels).
- Γ/Bag join c1706/c1705: 0.846× [0.785–0.938] (reciprocal of reversed labels).
- Γ/Bag antijoin c1706/c1705: 0.893× [0.842–1.002] (reciprocal of reversed labels).
- Γ/Bag mixed transaction c1706/c1705: 1.025× [0.883–1.377] (reciprocal of reversed labels).
- Γ/Bag reopen c1706/c1705: 0.939× [0.911–0.972] (reciprocal of reversed labels).
- Γ/Bag left scan c1706/c1705: 0.850× [0.632–1.112] (reciprocal of reversed labels).
- Γ/Bag right scan c1706/c1705: 1.103× [0.506–2.155] (reciprocal of reversed labels).
- Γ/Bag final join c1706/c1705: 0.803× [0.686–1.106] (reciprocal of reversed labels).
- Γ/Bag final antijoin c1706/c1705: 0.949× [0.845–1.212] (reciprocal of reversed labels).
- Γ/Bag historical admission c1706/c1705: 1.010× [0.814–1.104] (reciprocal of reversed labels).
- Γ/Bag historical left c1706/c1705: 0.781× [0.318–1.639] (reciprocal of reversed labels).
- Γ/Bag historical right c1706/c1705: 0.941× [0.905–0.988] (reciprocal of reversed labels).
- Γ/Bag historical join c1706/c1705: 0.857× [0.781–1.105] (reciprocal of reversed labels).
- Γ/Bag historical antijoin c1706/c1705: 1.090× [0.633–1.703] (reciprocal of reversed labels).
- Γ/Bag receipts c1706/c1705: 0.721× [0.223–0.949] (reciprocal of reversed labels).

## Large native memory / CPU / IO
Scalar N4096/32768/131072/1M, 128 rows per transaction, exact known independent arithmetic point contents, COUNT, receipt count, separate fresh reopen; Γ/Bag N32768/131072 focused exact masses. All-row 1M audit is a separately labelled process, never feeds accepted sample RSS. Native wait4 target only; /proc samples split anon/file/shm, smaps PSS split. Abort policy target RSS 4 GiB, AS6GiB, available memory 1.5GiB, free disk 3GiB. Physical file bytes and logical IO differ. No cgroup certification or device-level block I/O inference.
| Engine/fixture | phase | exit/oracle | sec | peak target KiB | Anon/File/Shm KiB | PSS anon/file/shm KiB | steady RSS KiB |
|---|---|---|---:|---:|---|---|---:|
| c1706 verified window: gamma-1705-131072 | reopen | 0/True | 1.217 | 240892 | 194044/17208/0 | 194168/16588/0 | 212220 |
| c1706 verified window: gamma-1705-131072 | seed | 0/True | 2.991 | 246484 | 199940/17428/0 | 197396/16805/0 | 218152 |
| c1706 verified window: gamma-1705-32768 | reopen | 0/True | 0.414 | 73824 | 48796/16744/0 | 47804/16124/0 | 65900 |
| c1706 verified window: gamma-1705-32768 | seed | 0/True | 0.585 | 75492 | 49780/17400/0 | 47840/16777/0 | 67956 |
| c1706 verified window: gamma-1706-131072 | reopen | 0/True | 1.121 | 240396 | 194336/16712/0 | 192224/16092/0 | 211856 |
| c1706 verified window: gamma-1706-131072 | seed | 0/True | 2.788 | 246556 | 199940/17500/0 | 199956/16877/0 | 218232 |
| c1706 verified window: gamma-1706-32768 | reopen | 0/True | 0.228 | 74160 | 48412/16892/0 | 47416/16272/0 | 66112 |
| c1706 verified window: gamma-1706-32768 | seed | 0/True | 0.546 | 75688 | 50168/17500/0 | 47068/16877/0 | 68064 |
| c1706 verified window: gamma-sqlite-131072 | reopen | 0/True | 0.043 | 4096 | 268/1472/0 | —/—/— | 2092 |
| c1706 verified window: gamma-sqlite-131072 | seed | 0/True | 2.369 | 4480 | 2764/1872/0 | 2764/1181/0 | 4636 |
| c1706 verified window: gamma-sqlite-32768 | reopen | 0/True | 0.021 | 2944 | 284/1376/0 | —/—/— | 1968 |
| c1706 verified window: gamma-sqlite-32768 | seed | 0/True | 0.528 | 4352 | 2748/1744/0 | 2748/1053/0 | 4492 |
| c1706 verified window: scalar-1705-1000000 | reopen | 0/True | 50.346 | 1959220 | 1810268/16652/0 | 1810068/16024/0 | 1828144 |
| c1706 verified window: scalar-1705-1000000 | seed | 0/True | 90.051 | 1945696 | 1794552/18912/0 | 1794432/18286/0 | 1813528 |
| c1706 verified window: scalar-1705-131072 | reopen | 0/True | 2.608 | 272044 | 236600/16820/0 | 235204/16200/0 | 254684 |
| c1706 verified window: scalar-1705-131072 | seed | 0/True | 6.772 | 270860 | 234920/18572/0 | 233376/17950/0 | 254008 |
| c1706 verified window: scalar-1705-131072-repeat | reopen | 0/True | 2.664 | 272588 | 236552/17236/0 | 235672/16616/0 | 255100 |
| c1706 verified window: scalar-1705-131072-repeat | seed | 0/True | 6.990 | 271472 | 234956/19376/0 | 234692/18750/0 | 254752 |
| c1706 verified window: scalar-1705-32768 | reopen | 0/True | 0.375 | 82044 | 59140/16852/0 | 59208/16232/0 | 77588 |
| c1706 verified window: scalar-1705-32768 | seed | 0/True | 1.399 | 82116 | 59420/18756/0 | 58840/18133/0 | 78468 |
| c1706 verified window: scalar-1705-4096 | reopen | 0/True | 0.030 | 27240 | 6568/17364/0 | —/—/— | 26560 |
| c1706 verified window: scalar-1705-4096 | seed | 0/True | 0.135 | 27760 | 8096/19312/0 | 6540/18689/0 | 27844 |
| c1706 verified window: scalar-1706-1000000 | reopen | 0/True | 43.083 | 1968412 | 1819088/17184/0 | 1818216/16562/0 | 1837472 |
| c1706 verified window: scalar-1706-1000000 | seed | 0/True | 87.833 | 1945584 | 1794496/18800/0 | 1794504/18177/0 | 1813280 |
| c1706 verified window: scalar-1706-131072 | reopen | 0/True | 2.613 | 272180 | 236556/16828/0 | 236644/16206/0 | 254784 |
| c1706 verified window: scalar-1706-131072 | seed | 0/True | 6.470 | 270960 | 234944/18800/0 | 233680/18174/0 | 254196 |
| c1706 verified window: scalar-1706-131072-repeat | reopen | 0/True | 2.276 | 272168 | 236552/16820/0 | 236640/16198/0 | 254768 |
| c1706 verified window: scalar-1706-131072-repeat | seed | 0/True | 7.428 | 271044 | 234952/18820/0 | 233836/18194/0 | 254284 |
| c1706 verified window: scalar-1706-32768 | reopen | 0/True | 0.424 | 82244 | 58964/16896/0 | 55268/16276/0 | 77672 |
| c1706 verified window: scalar-1706-32768 | seed | 0/True | 1.413 | 82508 | 59472/19020/0 | 58732/18397/0 | 78816 |
| c1706 verified window: scalar-1706-4096 | reopen | 0/True | 0.029 | 27112 | 6828/17140/0 | —/—/— | 26392 |
| c1706 verified window: scalar-1706-4096 | seed | 0/True | 0.118 | 27500 | 8248/18924/0 | 7616/18301/0 | 27404 |
| c1706 verified window: scalar-sqlite-1000000 | reopen | 0/True | 0.132 | 4736 | 268/2172/0 | 268/1307/0 | 2872 |
| c1706 verified window: scalar-sqlite-1000000 | seed | 0/True | 14.047 | 5248 | 2708/2596/0 | 2708/1912/0 | 5304 |
| c1706 verified window: scalar-sqlite-131072 | reopen | 0/True | 0.022 | 3200 | 272/1404/0 | —/—/— | 2356 |
| c1706 verified window: scalar-sqlite-131072 | seed | 0/True | 1.352 | 4480 | 2688/1796/0 | 2688/1109/0 | 4484 |
| c1706 verified window: scalar-sqlite-131072-repeat | reopen | 0/True | 0.022 | 3200 | 268/1404/0 | —/—/— | 2036 |
| c1706 verified window: scalar-sqlite-131072-repeat | seed | 0/True | 1.366 | 4480 | 2688/1796/0 | 2688/1109/0 | 4484 |
| c1706 verified window: scalar-sqlite-32768 | reopen | 0/True | 0.006 | 2048 | —/—/— | —/—/— | 1940 |
| c1706 verified window: scalar-sqlite-32768 | seed | 0/True | 0.394 | 4096 | 2496/1692/0 | 2240/1016/0 | 4196 |
| c1706 verified window: scalar-sqlite-4096 | reopen | 0/True | 0.001 | 1792 | —/—/— | —/—/— | 1940 |
| c1706 verified window: scalar-sqlite-4096 | seed | 0/True | 0.061 | 2176 | 544/1692/0 | 508/1016/0 | 2276 |
| c1707 matched forward window: gamma-1706-131072 | reopen | 0/True | 1.006 | 241032 | 194916/17428/0 | 192512/16804/0 | 212552 |
| c1707 matched forward window: gamma-1706-131072 | seed | 0/True | 2.704 | 247080 | 200732/18104/0 | 200732/17475/0 | 218836 |
| c1707 matched forward window: gamma-1706-32768 | reopen | 0/True | 0.212 | 74488 | 48608/17364/0 | 48656/16739/0 | 66456 |
| c1707 matched forward window: gamma-1706-32768 | seed | 0/True | 0.523 | 75996 | 50552/17852/0 | 48996/17223/0 | 68416 |
| c1707 matched forward window: gamma-1707-131072 | reopen | 0/True | 0.977 | 240688 | 194332/17004/0 | 194448/16379/0 | 212080 |
| c1707 matched forward window: gamma-1707-131072 | seed | 0/True | 2.716 | 246620 | 200548/17628/0 | 200068/16999/0 | 218364 |
| c1707 matched forward window: gamma-1707-32768 | reopen | 0/True | 0.434 | 74128 | 48796/16924/0 | 48852/16299/0 | 66144 |
| c1707 matched forward window: gamma-1707-32768 | seed | 0/True | 0.559 | 75916 | 49788/17820/0 | 48036/17191/0 | 68384 |
| c1707 matched forward window: gamma-sqlite-131072 | reopen | 0/True | 0.034 | 4096 | 268/1472/0 | —/—/— | 2092 |
| c1707 matched forward window: gamma-sqlite-131072 | seed | 0/True | 2.237 | 4480 | 2764/1872/0 | 2760/1175/0 | 4636 |
| c1707 matched forward window: gamma-sqlite-32768 | reopen | 0/True | 0.008 | 2944 | —/—/— | —/—/— | 1964 |
| c1707 matched forward window: gamma-sqlite-32768 | seed | 0/True | 0.456 | 4352 | 2748/1744/0 | 2748/1047/0 | 4492 |
| c1707 matched forward window: scalar-1706-1000000 | reopen | 0/True | 41.693 | 1968152 | 1819152/17052/0 | 1818640/16424/0 | 1837192 |
| c1707 matched forward window: scalar-1706-1000000 | seed | 0/True | 80.172 | 1945932 | 1794400/19048/0 | 1794500/18419/0 | 1813684 |
| c1707 matched forward window: scalar-1706-131072 | reopen | 0/True | 2.729 | 272760 | 236712/17400/0 | 236780/16776/0 | 255428 |
| c1707 matched forward window: scalar-1706-131072 | seed | 0/True | 6.143 | 271400 | 234948/19240/0 | 234956/18611/0 | 254704 |
| c1707 matched forward window: scalar-1706-131072-repeat | reopen | 0/True | 2.548 | 272444 | 236988/17176/0 | 236504/16551/0 | 255184 |
| c1707 matched forward window: scalar-1706-131072-repeat | seed | 0/True | 6.432 | 271460 | 235164/19236/0 | 234168/18607/0 | 254700 |
| c1707 matched forward window: scalar-1706-32768 | reopen | 0/True | 0.340 | 82788 | 59168/17496/0 | 57188/16871/0 | 78280 |
| c1707 matched forward window: scalar-1706-32768 | seed | 0/True | 1.156 | 82324 | 59168/18900/0 | 59180/18271/0 | 78632 |
| c1707 matched forward window: scalar-1706-4096 | reopen | 0/True | 0.030 | 27380 | 6544/17392/0 | —/—/— | 26656 |
| c1707 matched forward window: scalar-1706-4096 | seed | 0/True | 0.117 | 27676 | 8472/19184/0 | 7284/18555/0 | 27656 |
| c1707 matched forward window: scalar-1707-1000000 | reopen | 0/True | 36.128 | 1898596 | 1749712/16908/0 | 1748828/16219/0 | 1767592 |
| c1707 matched forward window: scalar-1707-1000000 | seed | 0/True | 64.228 | 1881892 | 1730780/18852/0 | 1730264/18224/0 | 1749680 |
| c1707 matched forward window: scalar-1707-131072 | reopen | 0/True | 2.176 | 263212 | 227688/16976/0 | 227796/16351/0 | 246380 |
| c1707 matched forward window: scalar-1707-131072 | seed | 0/True | 5.519 | 261696 | 225792/18688/0 | 224592/18059/0 | 244872 |
| c1707 matched forward window: scalar-1707-131072-repeat | reopen | 0/True | 2.069 | 263212 | 227536/16976/0 | 225376/16351/0 | 245984 |
| c1707 matched forward window: scalar-1707-131072-repeat | seed | 0/True | 5.916 | 261796 | 225876/18852/0 | 225472/18223/0 | 244960 |
| c1707 matched forward window: scalar-1707-32768 | reopen | 0/True | 0.298 | 79720 | 57060/16784/0 | 53828/16159/0 | 75228 |
| c1707 matched forward window: scalar-1707-32768 | seed | 0/True | 1.417 | 79688 | 56956/18824/0 | 56956/18195/0 | 75960 |
| c1707 matched forward window: scalar-1707-4096 | reopen | 0/True | 0.029 | 26828 | 6412/17168/0 | —/—/— | 26020 |
| c1707 matched forward window: scalar-1707-4096 | seed | 0/True | 0.113 | 27028 | 7516/18772/0 | 7604/18143/0 | 26928 |
| c1707 matched forward window: scalar-sqlite-1000000 | reopen | 0/True | 0.134 | 4736 | 272/2140/0 | 272/1302/0 | 2876 |
| c1707 matched forward window: scalar-sqlite-1000000 | seed | 0/True | 13.160 | 5248 | 2704/2596/0 | 2704/1906/0 | 5300 |
| c1707 matched forward window: scalar-sqlite-131072 | reopen | 0/True | 0.019 | 3200 | 268/1372/0 | —/—/— | 2036 |
| c1707 matched forward window: scalar-sqlite-131072 | seed | 0/True | 1.560 | 4480 | 2688/1796/0 | 2688/1106/0 | 4484 |
| c1707 matched forward window: scalar-sqlite-131072-repeat | reopen | 0/True | 0.020 | 3200 | 268/1340/0 | —/—/— | 2036 |
| c1707 matched forward window: scalar-sqlite-131072-repeat | seed | 0/True | 1.576 | 4480 | 2688/1796/0 | 2688/1106/0 | 4484 |
| c1707 matched forward window: scalar-sqlite-32768 | reopen | 0/True | 0.006 | 2048 | —/—/— | —/—/— | 1944 |
| c1707 matched forward window: scalar-sqlite-32768 | seed | 0/True | 0.409 | 4096 | 2476/1692/0 | 2196/1010/0 | 4196 |
| c1707 matched forward window: scalar-sqlite-4096 | reopen | 0/True | 0.001 | 1792 | —/—/— | —/—/— | 1940 |
| c1707 matched forward window: scalar-sqlite-4096 | seed | 0/True | 0.049 | 2176 | 536/1692/0 | 540/1010/0 | 2276 |

Exact c1706 large 42/42; c1707 forward 42/42 available of 42.
Independently exhaustive 1M public all-row control 0; do not claim absent output: CFMD EXHAUSTIVE_EXACT_PUBLIC_SCALAR,1000000, SQLite EXHAUSTIVE_EXACT_PUBLIC_SCALAR,1000000.
c1706 measured remaining ~1.9 GiB on 1M, with native SQLite ~5 MiB for these operations; c1706 fixes temporary allocator demand, not steady memory. Extracted fresh Heaptrack below is a separate instrumented diagnostic, not release timings.

Initial standalone exact SQLite audit link exit 1: no unversioned libsqlite3 development linker entry. Corrected to the actual existing libsqlite3.so.0 (same 3.46.1 as released control); preserved initial failure. This was not a runtime or result-oracle failure.
First SQLite full-audit run issued an additional sqlite3_step after the already expressly verified SQLITE_DONE. SQLite auto-restarted the statement; the original exit/stderr retained. Fixed to finalize the already-complete cursor, kept exact every-ID/value checks and explicit terminal SQLITE_DONE. No change to measured release oracles; the corrected complete-row audit passed.
- Direct c1707 vs c1706 matched Scalar 131,072 seed: peak 271,400 → 261,696 KiB (+9.5 MiB lower); native SQLite 4,480 KiB; paired wall only descriptive for one large repetition.
- Direct c1707 vs c1706 matched Scalar 131,072 reopen: peak 272,760 → 263,212 KiB (+9.3 MiB lower); native SQLite 3,200 KiB; paired wall only descriptive for one large repetition.
- Direct c1707 vs c1706 matched Scalar 1,000,000 seed: peak 1,945,932 → 1,881,892 KiB (+62.5 MiB lower); native SQLite 5,248 KiB; paired wall only descriptive for one large repetition.
- Direct c1707 vs c1706 matched Scalar 1,000,000 reopen: peak 1,968,152 → 1,898,596 KiB (+67.9 MiB lower); native SQLite 4,736 KiB; paired wall only descriptive for one large repetition.
### 1706, separate N131072 seed
```csv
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
```
### 1706, separate N131072 reopen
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
```
### 1707, separate N131072 seed
```csv
ALLOC_TOTAL,seed,global,12556453,289747,11108294,2783222044,204849887,205530103
ALLOC_TOTAL,seed,persistent,2312800,149442,2142905,613015952,62590184,62962632
ALLOC_TOTAL,seed,native,23549,13311,7163,27334544,17039464,17044112
ALLOC_TOTAL,seed,physical,5267,1026,4991,1805488,35163,36924
ALLOC_TOTAL,seed,metadata,580014,46090,580014,160750128,0,20480
ALLOC_TOTAL,seed,history,131079,6,7,7604448,7602176,7602176
ALLOC_TOTAL,seed,history_scratch,8193,20480,8193,100696352,0,74016
ALLOC_TOTAL,seed,journal,2048,10240,2048,134217728,0,65536
ALLOC_TOTAL,seed,codec,1029,3072,1029,320513,0,65536
ALLOC_TOTAL,seed,value,270336,0,135168,34881536,17383424,17384128
```
### 1707, separate N131072 reopen
```csv
ALLOC_TOTAL,reopen,global,4151982,396043,2828790,1027256469,209325033,209913168
ALLOC_TOTAL,reopen,persistent,940959,296686,771064,374921032,62588280,62769992
ALLOC_TOTAL,reopen,native,23549,13311,7163,27332592,17039464,17044112
ALLOC_TOTAL,reopen,physical,5267,1026,4991,1805488,35163,36924
ALLOC_TOTAL,reopen,metadata,57774,46090,57774,111516208,0,21552
ALLOC_TOTAL,reopen,history,131073,2,1,7602624,7602176,7602176
ALLOC_TOTAL,reopen,history_scratch,8193,20480,8193,100696352,0,74016
ALLOC_TOTAL,reopen,journal,1,0,1,37456,0,37456
ALLOC_TOTAL,reopen,codec,1027,3072,1027,124560,0,655
ALLOC_TOTAL,reopen,value,136192,0,0,17580032,17580032,17580032
```

## Real c1706 Heaptrack, post scoped regression
Preloaded package control target Heaptrack 0, heaptrack_print 0.
```text
13.69M peak memory consumed over 211017 calls from
_RNvXsg_CsiVN6moZrfXf_14cfmd_allocatorNtB5_20PersistentAllocationNtNtCs8uuN1nrGffB_4core5alloc9Allocator8allocate
2.62M consumed over 5632 calls from:
    _RNvMs8_NtCs3BN1jqgSbDf_5alloc7raw_vecINtB5_11RawVecInnerINtCsiVN6moZrfXf_14cfmd_allocator32ObservedPersistentAllocation1257NtNtNtCse8CKXT5NTsP_12kernel_query20differential_program22ordered_occurrence110525ReplayBackingObserver1257EE15try_allocate_inB23_
1.53M consumed over 14922 calls from:
    _RINvNtCs7AQW2ue31IQ_17kernel_persistent7ordered21upsert_owned_page1706oNtNtCsJrlCiK8d72_11kernel_plan12runtime_impl29RuntimeIndexedHistoryTimelineNtCsiVN6moZrfXf_14cfmd_allocator20PersistentAllocationNtNtNtCsajcQZHIfsSD_13kernel_change7rewrite4laws16RewriteActionLawNCINvB19_20apply_write_lane1703oE0EB1b_
1.31M consumed over 2816 calls from:
    _RNvMs8_NtCs3BN1jqgSbDf_5alloc7raw_vecINtB5_11RawVecInnerINtCsiVN6moZrfXf_14cfmd_allocator32ObservedPersistentAllocation1257NtNtNtCse8CKXT5NTsP_12kernel_query20differential_program22ordered_occurrence110525ReplayBackingObserver1257EE15try_allocate_inB23_
5.17M peak memory consumed over 67090 calls from
_RNvNtCs3BN1jqgSbDf_5alloc5boxed14box_new_uninit
3.67M consumed over 32768 calls from:
    _RINvNtNtCs9pfFrl2rsny_17kernel_durability8metadata21revision_change_codec14decode_carrierNtNtB6_12binary_codec6CursorEB6_
1.31M consumed over 32768 calls from:
    _RINvNtNtCs9pfFrl2rsny_17kernel_durability8metadata21revision_change_codec14decode_carrierNtNtB6_12binary_codec6CursorEB6_
122.88K consumed over 256 calls from:
    _RNvMs6_NtCs9pfFrl2rsny_17kernel_durability21native_causal_journalNtB5_24NativeCausalJournalState9preflight.llvm.8034855267223746999
4.72M peak memory consumed over 2304 calls from
_RINvNtNtCs9pfFrl2rsny_17kernel_durability8metadata17model_delta_codec15decode_entitiesNtNtB6_12binary_codec6CursorEB6_
524.29K consumed over 256 calls from:
    _RINvNtNtCs9pfFrl2rsny_17kernel_durability8metadata17model_delta_codec18decode_model_deltaNtNtB6_12binary_codec6CursorEB6_
524.29K consumed over 256 calls from:
    _RINvNtNtCs9pfFrl2rsny_17kernel_durability8metadata17model_delta_codec18decode_model_deltaNtNtB6_12binary_codec6CursorEB6_
524.29K consumed over 256 calls from:
    _RINvNtNtCs9pfFrl2rsny_17kernel_durability8metadata17model_delta_codec18decode_model_deltaNtNtB6_12binary_codec6CursorEB6_
4.40M peak memory consumed over 34048 calls from
_RNvXs1O_CsiVN6moZrfXf_14cfmd_allocatorNtB6_15ValueAllocationNtNtCs8uuN1nrGffB_4core5alloc9Allocator8allocate
4.19M consumed over 32768 calls from:
    _RINvXs9_NtCsiVN6moZrfXf_14cfmd_allocator7payloadINtB6_10PayloadVecNtNtCs7ttHy10N5UU_16kernel_semantics13canonical_key14CanonicalEqKeyEINtNtNtNtCs8uuN1nrGffB_4core4iter6traits7collect12FromIteratorB12_E9from_iterINtNtNtB2f_8adapters3map3MapINtNtNtB2h_5slice4iter7IterMutB12_ENCNvMNtCse8CKXT5NTsP_12kernel_query8quotientNtB4t_19CanonicalKeyScratch8take_key0EEB4v_
49.15K consumed over 256 calls from:
    _RINvXs9_NtCsiVN6moZrfXf_14cfmd_allocator7payloadINtB6_10PayloadVecNtNtNtCs9pfFrl2rsny_17kernel_durability6domain11transaction23DurableModelDeltaFieldsEINtNtNtNtCs8uuN1nrGffB_4core4iter6traits7collect12FromIteratorB12_E9from_iterINtNtNtB2y_5array4iter8IntoIterB12_Kj1_EEB18_
49.15K consumed over 256 calls from:
    _RINvXs9_NtCsiVN6moZrfXf_14cfmd_allocator7payloadINtB6_10PayloadVecNtNtNtCs9pfFrl2rsny_17kernel_durability6domain11transaction23DurableModelDeltaFieldsEINtNtNtNtCs8uuN1nrGffB_4core4iter6traits7collect12FromIteratorB12_E9from_iterINtNtNtB2y_5array4iter8IntoIterB12_Kj1_EEB18_
3.93M peak memory consumed over 33024 calls from
_RNvYNtNtCs9pfFrl2rsny_17kernel_durability12binary_codec6CursorNtB4_12BinarySource4rowsB6_
3.15M consumed over 32768 calls from:
    _RINvNtNtCs9pfFrl2rsny_17kernel_durability8metadata12intent_codec25decode_mutations_into1080INtNtCsiVN6moZrfXf_14cfmd_allocator7payload10PayloadVecNtNtNtB6_6domain11transaction23DurableRelationMutationENtNtB6_12binary_codec6CursorNvMs4_B1u_B1r_13with_capacityNvMs6_B1u_B1r_4pushEB6_
786.43K consumed over 256 calls from:
    _RINvNtNtCs9pfFrl2rsny_17kernel_durability8metadata12intent_codec25decode_mutations_into1080INtNtCsiVN6moZrfXf_14cfmd_allocator7payload10PayloadVecNtNtNtB6_6domain11transaction23DurableRelationMutationENtNtB6_12binary_codec6CursorNvMs4_B1u_B1r_13with_capacityNvMs6_B1u_B1r_4pushEB6_
3.53M peak memory consumed over 104817 calls from
_RNvXsg_CsiVN6moZrfXf_14cfmd_allocatorNtB5_20PersistentAllocationNtNtCs8uuN1nrGffB_4core5alloc9Allocator4grow
3.19M consumed over 43449 calls from:
    _RNvMs8_NtCs3BN1jqgSbDf_5alloc7raw_vecINtB5_11RawVecInnerNtCsiVN6moZrfXf_14cfmd_allocator20PersistentAllocationE11finish_growCsJrlCiK8d72_11kernel_plan.llvm.2275839580296819929
93.29K consumed over 7461 calls from:
    _RNvMs8_NtCs3BN1jqgSbDf_5alloc7raw_vecINtB5_11RawVecInnerNtCsiVN6moZrfXf_14cfmd_allocator20PersistentAllocationE11finish_growCsJrlCiK8d72_11kernel_plan.llvm.2275839580296819929
58.88K consumed over 219 calls from:
    _RNvMs8_NtCs3BN1jqgSbDf_5alloc7raw_vecINtB5_11RawVecInnerNtCsiVN6moZrfXf_14cfmd_allocator20PersistentAllocationE11finish_growCsJrlCiK8d72_11kernel_plan.llvm.2275839580296819929
3.18M peak memory consumed over 33041 calls from
_RNvMs8_NtCs3BN1jqgSbDf_5alloc7raw_vecNtB5_11RawVecInner15try_allocate_inCs9pfFrl2rsny_17kernel_durability
3.15M consumed over 32768 calls from:
    _RINvNtNtCs9pfFrl2rsny_17kernel_durability8metadata21revision_change_codec14decode_carrierNtNtB6_12binary_codec6CursorEB6_
32.77K consumed over 256 calls from:
    _RNvNtCs9pfFrl2rsny_17kernel_durability11wal_payload22decode_prepare_payload
3.15M peak memory consumed over 512 calls from
_RINvNtNtCs9pfFrl2rsny_17kernel_durability8metadata21revision_change_codec21decode_carrier_effectNtNtB6_12binary_codec6CursorEB6_
3.15M consumed over 256 calls from:
    _RINvNtNtCs9pfFrl2rsny_17kernel_durability8metadata21revision_change_codec22decode_revision_changeNtNtB6_12binary_codec6CursorEB6_
3.15M peak memory consumed over 32768 calls from
_RNCNvMNtCse8CKXT5NTsP_12kernel_query8rel_evalNtNtB6_9rel_model7RelExpr9eval_scans0_0B6_
3.15M consumed over 32768 calls from:
    _RNCNvMsa_NtCsJrlCiK8d72_11kernel_plan20direct_relation_rootNtB7_18DirectRelationRoot18visit_logical_rows0B9_
3.08M peak memory consumed over 5886 calls from
_RNvXs1e_CsiVN6moZrfXf_14cfmd_allocatorNtB6_16NativeAllocationNtNtCs8uuN1nrGffB_4core5alloc9Allocator8allocate
1.57M consumed over 1024 calls from:
    _RNvMs4_NtCsJrlCiK8d72_11kernel_plan26rnd_cont62_chunk_authorityNtB5_15PhysicalChunk6215empty_sized1646
522.24K consumed over 255 calls from:
    _RNvXs3_NtCsJrlCiK8d72_11kernel_plan26rnd_cont62_chunk_authorityNtB5_15PhysicalChunk62NtNtCs8uuN1nrGffB_4core5clone5Clone5clone
393.73K consumed over 1024 calls from:
    _RNvMs1_NtCsJrlCiK8d72_11kernel_plan26rnd_cont62_chunk_authorityNtB5_19TypedNativeColumn6221specialized_sized1646
```

## Actual fsync question, apart from timing
Linux libc sync interposition measures separately on the public typed seed/reopen and exact C controls. Caller effects and return preserved, no ptrace. c1708 changes only internally deferred PREPARE if the existing path truly syncs twice per transaction; explicit durable PREPARE and reprepare/freshness/encryption/generation guards unchanged. No disk sync is inferred from wall alone.
census finished 2026-12-03T19:44:14Z; c1708 exact torn prefix/unit no candidate wall claim.
- c1706-32768/reopen: SYNC_OBS,fsync,0,0,0; SYNC_OBS,fdatasync,0,0,0; SYNC_OBS,fsync,0,0,0; SYNC_OBS,fdatasync,0,0,0
- c1706-32768/seed: SYNC_OBS,fsync,5,5,2837434; SYNC_OBS,fdatasync,512,512,330950955; SYNC_OBS,fsync,0,0,0; SYNC_OBS,fdatasync,0,0,0
- c1706-4096/reopen: SYNC_OBS,fsync,0,0,0; SYNC_OBS,fdatasync,0,0,0; SYNC_OBS,fsync,0,0,0; SYNC_OBS,fdatasync,0,0,0
- c1706-4096/seed: SYNC_OBS,fsync,5,5,3498796; SYNC_OBS,fdatasync,64,64,39879580; SYNC_OBS,fsync,0,0,0; SYNC_OBS,fdatasync,0,0,0
- sqlite-32768/reopen: SYNC_OBS,fsync,0,0,0; SYNC_OBS,fdatasync,0,0,0; SYNC_OBS,fsync,0,0,0; SYNC_OBS,fdatasync,0,0,0
- sqlite-32768/seed: SYNC_OBS,fsync,0,0,0; SYNC_OBS,fdatasync,269,269,193776080; SYNC_OBS,fsync,0,0,0; SYNC_OBS,fdatasync,0,0,0
- sqlite-4096/reopen: SYNC_OBS,fsync,0,0,0; SYNC_OBS,fdatasync,0,0,0; SYNC_OBS,fsync,0,0,0; SYNC_OBS,fdatasync,0,0,0
- sqlite-4096/seed: SYNC_OBS,fsync,0,0,0; SYNC_OBS,fdatasync,45,45,30488212; SYNC_OBS,fsync,0,0,0; SYNC_OBS,fdatasync,0,0,0

## Public COUNT found at the target-memory verification peak
Fresh c1706 extracted Heaptrack at 32,768 rows traced 32,768 × 96 B directly to DirectRelationRoot::visit_logical_rows → rel_eval::eval_scan → SourceScopedRead488::count_objects530. The typed COUNT materializes a complete raw row vector then returns len(). This is a real public-path allocation, but it does not explain the majority of durable retained residency.
Exact c1706 N1M phase VmRSS: seed 1,813,236 KiB, verify 1,945,624 KiB; fresh reopen 1,836,272 KiB, verify 1,968,412 KiB. At 1M the public COUNT after reopen contributes ~129 MiB of sampled peak increment above the reopen phase, not a pure per-call allocator total. Current RSS benchmark reports both actual phases and full process peak. A separate exhaustive public oracle compares every literal ID/value after the memory windows.
c1709 sliced experiment status {'c1709-check': '0'}: project exact count of the same prepared raw Scan. Preserve original full-field read footprint and schema/type admission (the existing relational count-expression footprint can demand fewer fields), exact B1/pinned owner, and the certified staged source plus additions minus removals. Standalone permission-denied and old-pin tests are required before promotion. It is not selected in this cut.

## Next independently identified retained roster owner
Fresh c1706 Heaptrack cold Scalar N32768 allocates 4.72 MB of fixed-width EntityId arrays in 2,304 decoded rosters (nine per 128-row transaction here). Equal exact arrays can share their immutable typed buffer without merging carrier/type/role or insertion/deletion semantics. c1711 explores direct decode into allocator-owned rosters and exact lookup of equal buffers within only one delta. Old wire and strict sorted/same-ID/disjoint-source checks retained. No RSS savings from this experiment are claimed pending independent owner and real 1M runs.
c1711 draft proof state {'c1711-check': '101', 'c1711-check.initial': '0', 'c1711-test-check.initial': '124'}; production check is not sufficient.
c1712 R&D prototype captures logical-LSN to adjacent already-admitted physical prefix-fence offsets; bounded pinned inode reread authenticates exact one envelope including atomic groups/AEAD. It neither replaces full semantic opening checks nor demonstrates a page-backed owner or memory result; archived formats and public gates untouched.

## Remaining native page-backed architecture
# Native replay R&D: what would actually move the SQLite tail
Evidence baseline c1704: single-file N32768 exact replay phases Scalar runtime 544.51ms, including exact B1 48.01, Prepare 237.57, history 170.15; Γ runtime 296.47ms, B1 90.27, Prepare 120.46, history 38.40. Phase log is instrumented/non-additive, not the matched N4096 ratio. Callgrind masks SHA-NI that native target has; do not pivot to high Ir SHA alone. Existing physical chunks are only 32 slots and the canonical hash prefixes include mutable counts: no incorrect constant-time prefix-reuse claim from an append. c1706 attacks dense history allocated traffic with one ownership-aware sorted merge, not a proof of eliminating the entire reopen tail.

## Model: durable native page owner, ordinary writer and fresh reopen
Let P_r be a sealed immutable catalog of native Physical, B1/order, nonrelation, and required historical roots at relation revision r. WAL normal entries already validate exact source-issued handles/payload/provenance and publish an exact semantic successor; today ordinary incremental WAL transition images omit most physical pages, and cold recreates expanded per-revision runtime objects even when no historical formation needs a broad root. Begin research with an exact stream receipt over touched slots and changed page-directory spans, expressed over the same original raw input owner, rather than a second decoded row roster. Separate first admissible payload from derived cached index geometry.

**Candidate direct reading:** Store typed immutable witness pages incrementally alongside the same committed native entry. A fingerprint alone is not write/recovery proof: each changed page must either be the same admitted immutable prior owner or independently match the exact guarded affected-slot transition, canonical raw storage digest, B1 birth/order/count and semantic root. An old generation remains accessible while any exact historical pin or checkpoint wants it. Snapshot page reads use the original native operator/identity algebra, not generic SQL fallback. Recover ordinary source using a verified committed page directory and check only exact touched proofs; migration/group prep and archive semantics must retain their current independent chain and source proof.
 
**Avoid false comparison:** Do not call writing a full checkpoint before only CFMD's timed reopen a fair fix. Compare same WAL/FULL and no automatic close checkpoint; any extra normal durable work/temp disk/page IO must be part of the paired seed/write costs (old data ~294MB versus SQLite ~477MB WAL in matched 1M Scalar fixture). Prefer storing rows once and dependency metadata once, not duplicating exact Carrier raw payload as a whole image. Plain analytical minimum raw cells for a million pairs of fixed word-typed coordinates already exceeds a nominal couple-MiB RAM target if all expanded in heap. Near SQLite process RSS needs file-backed bounded page pins/cache and an explicit retained-history read authority, not merely smaller vectors.
 
**Reversible proof staging:** First disk-backed borrowed page reader on selected exact relation scope, verify original old/new page content/order oracle, forged wrong generation / equal quotient different raw / changed slot / same-HEAD rotation and crash recovery all pre-existing modes. Then show runtime page faults/bounded per-process scratch, actual disk sizes and native wall both before and after the writer path, W/F/L history pins exact. Where format changes are needed use published new native authority (no legacy branch necessary per user), and recertify original covered storage/ZDM scopes rather than quietly substituting digest equality for their independent raw checks. This is a roadmap, not a benchmark result or selected diff.

## Parallel proof staging without concurrent timing: exact fixed-history owner coalescence
The c1704 extracted Scalar measurements put dense history at 72.14 instrumented ms and 72,146,104 B requested at N32768. c1706 addresses temporary COW in a privately owned lane, not duplicated independent scope trees. Identical immutable predecessor trees paired with the exact same ordered action roster define a congruence: each output timeline value and all ordering ranks are equal by determinism of per-key history insertion; the scopes remain separate and may diverge on their next independent update. On authoritative scalar insert the lifecycle entity/root histories both apply EnsurePresent; some field/object-field or carrier scopes may have exact Opaque rosters as well, but that is a measurement hypothesis. A private c1707 prototype groups by live root identity and exact roster (no digest authority), processes the group once, and splits when an action, key, or predecessor differs. It never gives canonical equality or authorization to scopes with shared physical pages. Test planned: old independent timeline map, same-cardinality different action, divergent later batch then equal update over different predecessor, earlier frozen pins, independent union-of-real-pages geometry. No c1707 build, production promotion or RSS/wall evidence at this cut; Heaptrack c1706 is queued behind the true release/timing/large/recovery jobs. This may cut persistent duplication without changing WAL, but does not implement a file-backed recovery architecture or replace it when seeking SQLite-class RSS.

## Recovery ownership cut that is actually testable
`scan_reader_seeded` already verifies each bounded region prefix, physical record length, chained digest, authenticated plaintext and extent geometry before publishing a causal operation; direct verified record regions could issue lazy page/receipt locators only after those checks. Existing `NativeReplayRangeH0006` / `ReplayGenerationPinH0006` provide exact file identity and root/cut retention, not external durable retention. Prefer reusing this machinery: captured immutable range, generation, creation LSN + root, verified offset and checksum, AEAD context, current and archived interval separation, same-HEAD rotation and prunable generation handling. Runtime leaf, B1 and historical transitions can then share one locator/pin. No generic SQL or legacy alternate read path. Do not retain both a complete expanded decoded ledger and a second shadow locator history indefinitely. A lazy read must reload/validate exact known frame only when asked; don't move validation of admitted durable operations or exposure of corruption outside the promised open boundary. First validate offset/cut issuance and lifecycle on original physical replay tests, then integrate authority end-to-end before making any RSS claim.

### Updated measured memory components
The fresh c1706 Heaptrack (N32768 cold) showed exact 32,768 temporary Vec row allocations (~3.15 MB) from public EntitySet COUNT -> visit_logical_rows. At N1M /proc VmRSS climbed from 1,836,272 KiB at reopen to 1,968,412 KiB in verify. The phase gain available to a true cardinality projection is different from the >1.7 GiB already present after reopen. c1709 preserves the same old raw Scan footprint and exact semantic epoch; changing directly to User Query::count() would demand fewer fields under current permission algebra. This is a real public API change, not a harness adjustment. c1711 works on another independently measured retained category (4.72 MB of N32768 exact model ID rosters; 2,304 decoded owners). Role multiplicity is not authority multiplicity when immutable full exact membership slices are equal; compare and share within a record without weakening sign/presence/source/stable identity. c1707 fixed history root sharing and the input roster owner are distinct physical layers.


## Raw outcomes and samples, separate diagnostic scopes
<details><summary>c1706 verified window: gamma-1705-131072/reopen.json</summary>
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

<details><summary>c1706 verified window: gamma-1705-131072/seed.json</summary>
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

<details><summary>c1706 verified window: gamma-1705-32768/reopen.json</summary>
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

<details><summary>c1706 verified window: gamma-1705-32768/seed.json</summary>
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

<details><summary>c1706 verified window: gamma-1706-131072/reopen.json</summary>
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

<details><summary>c1706 verified window: gamma-1706-131072/seed.json</summary>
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

<details><summary>c1706 verified window: gamma-1706-32768/reopen.json</summary>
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

<details><summary>c1706 verified window: gamma-1706-32768/seed.json</summary>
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

<details><summary>c1706 verified window: gamma-sqlite-131072/reopen.json</summary>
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

<details><summary>c1706 verified window: gamma-sqlite-131072/seed.json</summary>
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

<details><summary>c1706 verified window: gamma-sqlite-32768/reopen.json</summary>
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

<details><summary>c1706 verified window: gamma-sqlite-32768/seed.json</summary>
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

<details><summary>c1706 verified window: scalar-1705-1000000/reopen.json</summary>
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

<details><summary>c1706 verified window: scalar-1705-1000000/seed.json</summary>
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

<details><summary>c1706 verified window: scalar-1705-131072/reopen.json</summary>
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

<details><summary>c1706 verified window: scalar-1705-131072/seed.json</summary>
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

<details><summary>c1706 verified window: scalar-1705-131072-repeat/reopen.json</summary>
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

<details><summary>c1706 verified window: scalar-1705-131072-repeat/seed.json</summary>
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

<details><summary>c1706 verified window: scalar-1705-32768/reopen.json</summary>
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

<details><summary>c1706 verified window: scalar-1705-32768/seed.json</summary>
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

<details><summary>c1706 verified window: scalar-1705-4096/reopen.json</summary>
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

<details><summary>c1706 verified window: scalar-1705-4096/seed.json</summary>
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

<details><summary>c1706 verified window: scalar-1706-1000000/reopen.json</summary>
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

<details><summary>c1706 verified window: scalar-1706-1000000/seed.json</summary>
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

<details><summary>c1706 verified window: scalar-1706-131072/reopen.json</summary>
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

<details><summary>c1706 verified window: scalar-1706-131072/seed.json</summary>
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

<details><summary>c1706 verified window: scalar-1706-131072-repeat/reopen.json</summary>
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

<details><summary>c1706 verified window: scalar-1706-131072-repeat/seed.json</summary>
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

<details><summary>c1706 verified window: scalar-1706-32768/reopen.json</summary>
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

<details><summary>c1706 verified window: scalar-1706-32768/seed.json</summary>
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

<details><summary>c1706 verified window: scalar-1706-4096/reopen.json</summary>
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

<details><summary>c1706 verified window: scalar-1706-4096/seed.json</summary>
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

<details><summary>c1706 verified window: scalar-sqlite-1000000/reopen.json</summary>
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

<details><summary>c1706 verified window: scalar-sqlite-1000000/seed.json</summary>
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

<details><summary>c1706 verified window: scalar-sqlite-131072/reopen.json</summary>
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

<details><summary>c1706 verified window: scalar-sqlite-131072/seed.json</summary>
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

<details><summary>c1706 verified window: scalar-sqlite-131072-repeat/reopen.json</summary>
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

<details><summary>c1706 verified window: scalar-sqlite-131072-repeat/seed.json</summary>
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

<details><summary>c1706 verified window: scalar-sqlite-32768/reopen.json</summary>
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

<details><summary>c1706 verified window: scalar-sqlite-32768/seed.json</summary>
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

<details><summary>c1706 verified window: scalar-sqlite-4096/reopen.json</summary>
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

<details><summary>c1706 verified window: scalar-sqlite-4096/seed.json</summary>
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

<details><summary>c1707 matched forward window: gamma-1706-131072/reopen.json</summary>
```json
{
  "binary": "large-owner-c1706-gamma",
  "mode": "reopen",
  "n": 131072,
  "utc": "2026-12-03T19:53:28.196687+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 241032,
  "rss_accounting": "native_wait4",
  "cpu_user": 1.469444,
  "cpu_sys": 0.155947,
  "wall_s": 1.7611429539992969,
  "events": [
    [
      0.0029431959992507473,
      "begin",
      "reopen"
    ],
    [
      1.0091658269993786,
      "end",
      "reopen"
    ],
    [
      1.009169621998808,
      "begin",
      "steady"
    ],
    [
      1.1092939529989962,
      "end",
      "steady"
    ],
    [
      1.109299010999166,
      "begin",
      "left"
    ],
    [
      1.109386172000086,
      "end",
      "left"
    ],
    [
      1.109389025999917,
      "begin",
      "right"
    ],
    [
      1.1093923110001924,
      "end",
      "right"
    ],
    [
      1.109394433999114,
      "begin",
      "join"
    ],
    [
      1.518948905999423,
      "end",
      "join"
    ],
    [
      1.5189537339992967,
      "begin",
      "anti"
    ],
    [
      1.6294279519988777,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "reopen": 1.0062226310001279,
    "steady": 0.10012433100018825,
    "left": 8.716100091987755e-05,
    "right": 3.2850002753548324e-06,
    "join": 0.40955447200030903,
    "anti": 0.11047421799958101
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
      "VmHWM": 212344,
      "VmRSS": 212344,
      "RssAnon": 194916,
      "RssFile": 17428,
      "RssShmem": 0,
      "rchar": 18593299,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 209315,
      "Pss_Anon": 192512,
      "Pss_File": 16804,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 212552,
      "VmRSS": 212552,
      "RssAnon": 195008,
      "RssFile": 17544,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 55,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 211923,
      "Pss_Anon": 195008,
      "Pss_File": 16915,
      "Pss_Shmem": 0
    },
    "join": {
      "VmHWM": 237136,
      "VmRSS": 237136,
      "RssAnon": 218120,
      "RssFile": 19016,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 189,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 236507,
      "Pss_Anon": 218120,
      "Pss_File": 18387,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 241164,
      "VmRSS": 241164,
      "RssAnon": 222020,
      "RssFile": 19144,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 238,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 240315,
      "Pss_Anon": 221800,
      "Pss_File": 18515,
      "Pss_Shmem": 0
    },
    "between": {
      "VmHWM": 241032,
      "VmRSS": 238916,
      "RssAnon": 219724,
      "RssFile": 19192,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 282,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 238287,
      "Pss_Anon": 219724,
      "Pss_File": 18563,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 212344,
      "VmRSS": 212344,
      "RssAnon": 194916,
      "RssFile": 17428,
      "RssShmem": 0,
      "rchar": 18593299,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 212552,
      "VmRSS": 212552,
      "RssAnon": 195008,
      "RssFile": 17544,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 55,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 211923,
      "Pss_Anon": 195008,
      "Pss_File": 16915,
      "Pss_Shmem": 0
    },
    "left": {},
    "right": {},
    "join": {
      "VmHWM": 237136,
      "VmRSS": 237136,
      "RssAnon": 218120,
      "RssFile": 19016,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 189,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "anti": {
      "VmHWM": 241164,
      "VmRSS": 241164,
      "RssAnon": 222020,
      "RssFile": 19144,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 238,
      "read_bytes": 0,
      "write_bytes": 0
    }
  },
  "final_sample": {
    "VmHWM": 241032,
    "VmRSS": 238916,
    "RssAnon": 219724,
    "RssFile": 19192,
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

<details><summary>c1707 matched forward window: gamma-1706-131072/seed.json</summary>
```json
{
  "binary": "large-owner-c1706-gamma",
  "mode": "seed",
  "n": 131072,
  "utc": "2026-12-03T19:53:24.702487+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 247080,
  "rss_accounting": "native_wait4",
  "cpu_user": 1.83614,
  "cpu_sys": 0.44543,
  "wall_s": 3.493107364000025,
  "events": [
    [
      0.0023564630009786924,
      "begin",
      "create"
    ],
    [
      0.0052602190007746685,
      "end",
      "create"
    ],
    [
      0.0052637850003520725,
      "begin",
      "seed"
    ],
    [
      2.7089905600005295,
      "end",
      "seed"
    ],
    [
      2.708996990000742,
      "begin",
      "steady"
    ],
    [
      2.8049094020007033,
      "end",
      "steady"
    ],
    [
      2.804913908999879,
      "begin",
      "left"
    ],
    [
      2.8068188130000635,
      "end",
      "left"
    ],
    [
      2.806821617999958,
      "begin",
      "right"
    ],
    [
      2.8068251430013333,
      "end",
      "right"
    ],
    [
      2.8068531050012098,
      "begin",
      "join"
    ],
    [
      3.2619357960011257,
      "end",
      "join"
    ],
    [
      3.2619414440014225,
      "begin",
      "anti"
    ],
    [
      3.3528974190012377,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "create": 0.002903755999795976,
    "seed": 2.7037267750001774,
    "steady": 0.09591241199996148,
    "left": 0.0019049040001846151,
    "right": 3.52500137523748e-06,
    "join": 0.45508269099991594,
    "anti": 0.09095597499981523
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
      "VmHWM": 218836,
      "VmRSS": 218836,
      "RssAnon": 200732,
      "RssFile": 18104,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18592552,
      "read_bytes": 0,
      "write_bytes": 26980352,
      "Pss": 218207,
      "Pss_Anon": 200732,
      "Pss_File": 17475,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 218836,
      "VmRSS": 218836,
      "RssAnon": 200732,
      "RssFile": 18104,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18592600,
      "read_bytes": 0,
      "write_bytes": 26980352,
      "Pss": 218207,
      "Pss_Anon": 200732,
      "Pss_File": 17475,
      "Pss_Shmem": 0
    },
    "join": {
      "VmHWM": 243512,
      "VmRSS": 243512,
      "RssAnon": 224336,
      "RssFile": 19176,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18592734,
      "read_bytes": 0,
      "write_bytes": 26980352,
      "Pss": 242883,
      "Pss_Anon": 224336,
      "Pss_File": 18547,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 247080,
      "VmRSS": 246880,
      "RssAnon": 227640,
      "RssFile": 19240,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18592783,
      "read_bytes": 0,
      "write_bytes": 26980352,
      "Pss": 244583,
      "Pss_Anon": 225972,
      "Pss_File": 18611,
      "Pss_Shmem": 0
    },
    "between": {
      "VmHWM": 247080,
      "VmRSS": 244928,
      "RssAnon": 225624,
      "RssFile": 19304,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18592827,
      "read_bytes": 0,
      "write_bytes": 26980352,
      "Pss": 244308,
      "Pss_Anon": 225624,
      "Pss_File": 18684,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 218836,
      "VmRSS": 218836,
      "RssAnon": 200732,
      "RssFile": 18104,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18592552,
      "read_bytes": 0,
      "write_bytes": 26980352,
      "Pss": 218207,
      "Pss_Anon": 200732,
      "Pss_File": 17475,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 218836,
      "VmRSS": 218836,
      "RssAnon": 200732,
      "RssFile": 18104,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18592600,
      "read_bytes": 0,
      "write_bytes": 26980352,
      "Pss": 218207,
      "Pss_Anon": 200732,
      "Pss_File": 17475,
      "Pss_Shmem": 0
    },
    "left": {},
    "right": {},
    "join": {
      "VmHWM": 243512,
      "VmRSS": 243512,
      "RssAnon": 224336,
      "RssFile": 19176,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18592734,
      "read_bytes": 0,
      "write_bytes": 26980352
    },
    "anti": {
      "VmHWM": 247080,
      "VmRSS": 245636,
      "RssAnon": 226396,
      "RssFile": 19240,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18592783,
      "read_bytes": 0,
      "write_bytes": 26980352
    }
  },
  "final_sample": {
    "VmHWM": 247080,
    "VmRSS": 244928,
    "RssAnon": 225624,
    "RssFile": 19304,
    "RssShmem": 0,
    "rchar": 10963,
    "wchar": 18592827,
    "read_bytes": 0,
    "write_bytes": 26980352,
    "Pss": 244308,
    "Pss_Anon": 225624,
    "Pss_File": 18684,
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

<details><summary>c1707 matched forward window: gamma-1706-32768/reopen.json</summary>
```json
{
  "binary": "large-owner-c1706-gamma",
  "mode": "reopen",
  "n": 32768,
  "utc": "2026-12-03T19:53:14.372596+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 74488,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.290487,
  "cpu_sys": 0.024034,
  "wall_s": 0.4192559299990535,
  "events": [
    [
      0.0024854669991327683,
      "begin",
      "reopen"
    ],
    [
      0.21442903799834312,
      "end",
      "reopen"
    ],
    [
      0.21443278299921076,
      "begin",
      "steady"
    ],
    [
      0.3145017779988848,
      "end",
      "steady"
    ],
    [
      0.3145064349992026,
      "begin",
      "left"
    ],
    [
      0.3145608069989976,
      "end",
      "left"
    ],
    [
      0.3145627099984267,
      "begin",
      "right"
    ],
    [
      0.314564842999971,
      "end",
      "right"
    ],
    [
      0.3145664659987233,
      "begin",
      "join"
    ],
    [
      0.3824011939996126,
      "end",
      "join"
    ],
    [
      0.38240551999842864,
      "begin",
      "anti"
    ],
    [
      0.39827973899991775,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "reopen": 0.21194357099921035,
    "steady": 0.10006899499967403,
    "left": 5.437199979496654e-05,
    "right": 2.1330015442799777e-06,
    "join": 0.0678347280008893,
    "anti": 0.01587421900148911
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
      "VmHWM": 65972,
      "VmRSS": 65972,
      "RssAnon": 48608,
      "RssFile": 17364,
      "RssShmem": 0,
      "rchar": 4595651,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 65395,
      "Pss_Anon": 48656,
      "Pss_File": 16739,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 66456,
      "VmRSS": 66456,
      "RssAnon": 49088,
      "RssFile": 17368,
      "RssShmem": 0,
      "rchar": 4595907,
      "wchar": 55,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 65827,
      "Pss_Anon": 49088,
      "Pss_File": 16739,
      "Pss_Shmem": 0
    },
    "join": {
      "VmHWM": 73544,
      "VmRSS": 73544,
      "RssAnon": 54720,
      "RssFile": 18824,
      "RssShmem": 0,
      "rchar": 4595907,
      "wchar": 188,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 72355,
      "Pss_Anon": 54160,
      "Pss_File": 18195,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 74388,
      "VmRSS": 74388,
      "RssAnon": 55436,
      "RssFile": 18952,
      "RssShmem": 0,
      "rchar": 4595907,
      "wchar": 236,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "between": {
      "VmHWM": 74488,
      "VmRSS": 74356,
      "RssAnon": 55292,
      "RssFile": 19064,
      "RssShmem": 0,
      "rchar": 4595907,
      "wchar": 278,
      "read_bytes": 0,
      "write_bytes": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 65972,
      "VmRSS": 65972,
      "RssAnon": 48608,
      "RssFile": 17364,
      "RssShmem": 0,
      "rchar": 4595651,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 65395,
      "Pss_Anon": 48656,
      "Pss_File": 16739,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 66456,
      "VmRSS": 66456,
      "RssAnon": 49088,
      "RssFile": 17368,
      "RssShmem": 0,
      "rchar": 4595907,
      "wchar": 55,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 65827,
      "Pss_Anon": 49088,
      "Pss_File": 16739,
      "Pss_Shmem": 0
    },
    "left": {},
    "right": {},
    "join": {
      "VmHWM": 73544,
      "VmRSS": 73544,
      "RssAnon": 54720,
      "RssFile": 18824,
      "RssShmem": 0,
      "rchar": 4595907,
      "wchar": 188,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "anti": {
      "VmHWM": 74388,
      "VmRSS": 74388,
      "RssAnon": 55436,
      "RssFile": 18952,
      "RssShmem": 0,
      "rchar": 4595907,
      "wchar": 236,
      "read_bytes": 0,
      "write_bytes": 0
    }
  },
  "final_sample": {
    "VmHWM": 74488,
    "VmRSS": 74356,
    "RssAnon": 55292,
    "RssFile": 19064,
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

<details><summary>c1707 matched forward window: gamma-1706-32768/seed.json</summary>
```json
{
  "binary": "large-owner-c1706-gamma",
  "mode": "seed",
  "n": 32768,
  "utc": "2026-12-03T19:53:13.615337+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 75996,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.3832,
  "cpu_sys": 0.024833,
  "wall_s": 0.7569195720006974,
  "events": [
    [
      0.011243471000852878,
      "begin",
      "create"
    ],
    [
      0.021679047000361606,
      "end",
      "create"
    ],
    [
      0.021681791000446538,
      "begin",
      "seed"
    ],
    [
      0.5444620680009393,
      "end",
      "seed"
    ],
    [
      0.5444667650008341,
      "begin",
      "steady"
    ],
    [
      0.6445795359995827,
      "end",
      "steady"
    ],
    [
      0.64458346200081,
      "begin",
      "left"
    ],
    [
      0.6446556009996129,
      "end",
      "left"
    ],
    [
      0.6446574540004804,
      "begin",
      "right"
    ],
    [
      0.6446604980010306,
      "end",
      "right"
    ],
    [
      0.6446622109997406,
      "begin",
      "join"
    ],
    [
      0.7102326730000641,
      "end",
      "join"
    ],
    [
      0.7102367190000223,
      "begin",
      "anti"
    ],
    [
      0.7284052970007906,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "create": 0.010435575999508728,
    "seed": 0.5227802770004928,
    "steady": 0.1001127709987486,
    "left": 7.213899880298413e-05,
    "right": 3.0440005502896383e-06,
    "join": 0.06557046200032346,
    "anti": 0.01816857800076832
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
    "create": {
      "VmHWM": 14540,
      "VmRSS": 14540,
      "RssAnon": 500,
      "RssFile": 14040,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 24693,
      "read_bytes": 32677888,
      "write_bytes": 28672
    },
    "seed": {
      "VmHWM": 68404,
      "VmRSS": 68404,
      "RssAnon": 50552,
      "RssFile": 17852,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4594772,
      "read_bytes": 32677888,
      "write_bytes": 6688768,
      "Pss": 66219,
      "Pss_Anon": 48996,
      "Pss_File": 17223,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 68416,
      "VmRSS": 68416,
      "RssAnon": 50564,
      "RssFile": 17852,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4594912,
      "read_bytes": 32677888,
      "write_bytes": 6692864,
      "Pss": 67787,
      "Pss_Anon": 50564,
      "Pss_File": 17223,
      "Pss_Shmem": 0
    },
    "join": {
      "VmHWM": 75268,
      "VmRSS": 75268,
      "RssAnon": 56280,
      "RssFile": 18988,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4595045,
      "read_bytes": 32677888,
      "write_bytes": 6692864,
      "Pss": 74299,
      "Pss_Anon": 55940,
      "Pss_File": 18359,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 75972,
      "VmRSS": 75972,
      "RssAnon": 56856,
      "RssFile": 19116,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4595093,
      "read_bytes": 32677888,
      "write_bytes": 6692864
    },
    "between": {
      "VmHWM": 75996,
      "VmRSS": 75864,
      "RssAnon": 56748,
      "RssFile": 19116,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4595135,
      "read_bytes": 32677888,
      "write_bytes": 6692864,
      "Pss": 75235,
      "Pss_Anon": 56748,
      "Pss_File": 18487,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {
      "VmHWM": 14540,
      "VmRSS": 14540,
      "RssAnon": 500,
      "RssFile": 14040,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 24693,
      "read_bytes": 32677888,
      "write_bytes": 28672
    },
    "seed": {
      "VmHWM": 68404,
      "VmRSS": 68404,
      "RssAnon": 50552,
      "RssFile": 17852,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4594772,
      "read_bytes": 32677888,
      "write_bytes": 6688768
    },
    "steady": {
      "VmHWM": 68416,
      "VmRSS": 68416,
      "RssAnon": 50564,
      "RssFile": 17852,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4594912,
      "read_bytes": 32677888,
      "write_bytes": 6692864,
      "Pss": 67787,
      "Pss_Anon": 50564,
      "Pss_File": 17223,
      "Pss_Shmem": 0
    },
    "left": {},
    "right": {},
    "join": {
      "VmHWM": 75268,
      "VmRSS": 75268,
      "RssAnon": 56280,
      "RssFile": 18988,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4595045,
      "read_bytes": 32677888,
      "write_bytes": 6692864
    },
    "anti": {
      "VmHWM": 75972,
      "VmRSS": 75972,
      "RssAnon": 56856,
      "RssFile": 19116,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4595093,
      "read_bytes": 32677888,
      "write_bytes": 6692864
    }
  },
  "final_sample": {
    "VmHWM": 75996,
    "VmRSS": 75864,
    "RssAnon": 56748,
    "RssFile": 19116,
    "RssShmem": 0,
    "rchar": 10963,
    "wchar": 4595135,
    "read_bytes": 32677888,
    "write_bytes": 6692864,
    "Pss": 75235,
    "Pss_Anon": 56748,
    "Pss_File": 18487,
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

<details><summary>c1707 matched forward window: gamma-1707-131072/reopen.json</summary>
```json
{
  "binary": "large-owner-c1707-gamma",
  "mode": "reopen",
  "n": 131072,
  "utc": "2026-12-03T19:53:23.094405+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 240688,
  "rss_accounting": "native_wait4",
  "cpu_user": 1.36761,
  "cpu_sys": 0.101665,
  "wall_s": 1.604947883000932,
  "events": [
    [
      0.003246801999921445,
      "begin",
      "reopen"
    ],
    [
      0.9797500710010354,
      "end",
      "reopen"
    ],
    [
      0.9797549880004226,
      "begin",
      "steady"
    ],
    [
      1.0798532250009885,
      "end",
      "steady"
    ],
    [
      1.0798582829993393,
      "begin",
      "left"
    ],
    [
      1.0800249130006705,
      "end",
      "left"
    ],
    [
      1.080026726000142,
      "begin",
      "right"
    ],
    [
      1.0800289689996134,
      "end",
      "right"
    ],
    [
      1.0800302309999097,
      "begin",
      "join"
    ],
    [
      1.4070341019996704,
      "end",
      "join"
    ],
    [
      1.4070374769999034,
      "begin",
      "anti"
    ],
    [
      1.497076764000667,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "reopen": 0.976503269001114,
    "steady": 0.10009823700056586,
    "left": 0.00016663000133121386,
    "right": 2.2429994714912027e-06,
    "join": 0.3270038709997607,
    "anti": 0.09003928700076358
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
      "VmHWM": 211336,
      "VmRSS": 211336,
      "RssAnon": 194332,
      "RssFile": 17004,
      "RssShmem": 0,
      "rchar": 18593299,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 210827,
      "Pss_Anon": 194448,
      "Pss_File": 16379,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 212080,
      "VmRSS": 212080,
      "RssAnon": 195008,
      "RssFile": 17072,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 55,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 211451,
      "Pss_Anon": 195008,
      "Pss_File": 16443,
      "Pss_Shmem": 0
    },
    "left": {
      "VmHWM": 213104,
      "VmRSS": 213104,
      "RssAnon": 195008,
      "RssFile": 18096,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 189,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "join": {
      "VmHWM": 236792,
      "VmRSS": 236792,
      "RssAnon": 218120,
      "RssFile": 18672,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 189,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 236163,
      "Pss_Anon": 218120,
      "Pss_File": 18043,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 240820,
      "VmRSS": 240820,
      "RssAnon": 222020,
      "RssFile": 18800,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 238,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 237847,
      "Pss_Anon": 219676,
      "Pss_File": 18171,
      "Pss_Shmem": 0
    },
    "between": {
      "VmHWM": 240688,
      "VmRSS": 238588,
      "RssAnon": 219724,
      "RssFile": 18864,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 282,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 237959,
      "Pss_Anon": 219724,
      "Pss_File": 18235,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 211336,
      "VmRSS": 211336,
      "RssAnon": 194332,
      "RssFile": 17004,
      "RssShmem": 0,
      "rchar": 18593299,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 210827,
      "Pss_Anon": 194448,
      "Pss_File": 16379,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 212080,
      "VmRSS": 212080,
      "RssAnon": 195008,
      "RssFile": 17072,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 55,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 211451,
      "Pss_Anon": 195008,
      "Pss_File": 16443,
      "Pss_Shmem": 0
    },
    "left": {
      "VmHWM": 213104,
      "VmRSS": 213104,
      "RssAnon": 195008,
      "RssFile": 18096,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 189,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "right": {},
    "join": {
      "VmHWM": 236792,
      "VmRSS": 236792,
      "RssAnon": 218120,
      "RssFile": 18672,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 189,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "anti": {
      "VmHWM": 240820,
      "VmRSS": 240820,
      "RssAnon": 222020,
      "RssFile": 18800,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 238,
      "read_bytes": 0,
      "write_bytes": 0
    }
  },
  "final_sample": {
    "VmHWM": 240688,
    "VmRSS": 238588,
    "RssAnon": 219724,
    "RssFile": 18864,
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

<details><summary>c1707 matched forward window: gamma-1707-131072/seed.json</summary>
```json
{
  "binary": "large-owner-c1707-gamma",
  "mode": "seed",
  "n": 131072,
  "utc": "2026-12-03T19:53:19.666801+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 246620,
  "rss_accounting": "native_wait4",
  "cpu_user": 1.822703,
  "cpu_sys": 0.454703,
  "wall_s": 3.4268219619989395,
  "events": [
    [
      0.0024839549987518694,
      "begin",
      "create"
    ],
    [
      0.006003807999150013,
      "end",
      "create"
    ],
    [
      0.006006632000207901,
      "begin",
      "seed"
    ],
    [
      2.7222814059987286,
      "end",
      "seed"
    ],
    [
      2.722287103999406,
      "begin",
      "steady"
    ],
    [
      2.8223946839989367,
      "end",
      "steady"
    ],
    [
      2.8223989899997832,
      "begin",
      "left"
    ],
    [
      2.822908235999421,
      "end",
      "left"
    ],
    [
      2.8229102589994,
      "begin",
      "right"
    ],
    [
      2.8229324419990007,
      "end",
      "right"
    ],
    [
      2.822934895999424,
      "begin",
      "join"
    ],
    [
      3.214031100998909,
      "end",
      "join"
    ],
    [
      3.2140370599991,
      "begin",
      "anti"
    ],
    [
      3.295636516999366,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "create": 0.003519853000398143,
    "seed": 2.7162747739985207,
    "steady": 0.10010757999953057,
    "left": 0.0005092459996376419,
    "right": 2.2182999600772746e-05,
    "join": 0.39109620499948505,
    "anti": 0.08159945700026583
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
      "VmHWM": 218176,
      "VmRSS": 218176,
      "RssAnon": 200548,
      "RssFile": 17628,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18574300,
      "read_bytes": 0,
      "write_bytes": 26951680,
      "Pss": 217067,
      "Pss_Anon": 200068,
      "Pss_File": 16999,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 218364,
      "VmRSS": 218364,
      "RssAnon": 200736,
      "RssFile": 17628,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18592600,
      "read_bytes": 0,
      "write_bytes": 26980352,
      "Pss": 217735,
      "Pss_Anon": 200736,
      "Pss_File": 16999,
      "Pss_Shmem": 0
    },
    "join": {
      "VmHWM": 243056,
      "VmRSS": 243056,
      "RssAnon": 224340,
      "RssFile": 18716,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18592734,
      "read_bytes": 0,
      "write_bytes": 26980352,
      "Pss": 242427,
      "Pss_Anon": 224340,
      "Pss_File": 18087,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 246676,
      "VmRSS": 246676,
      "RssAnon": 227832,
      "RssFile": 18844,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18592783,
      "read_bytes": 0,
      "write_bytes": 26980352,
      "Pss": 244983,
      "Pss_Anon": 226768,
      "Pss_File": 18215,
      "Pss_Shmem": 0
    },
    "between": {
      "VmHWM": 246620,
      "VmRSS": 244472,
      "RssAnon": 225628,
      "RssFile": 18844,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18592827,
      "read_bytes": 0,
      "write_bytes": 26980352,
      "Pss": 243843,
      "Pss_Anon": 225628,
      "Pss_File": 18215,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 218176,
      "VmRSS": 218176,
      "RssAnon": 200548,
      "RssFile": 17628,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18574300,
      "read_bytes": 0,
      "write_bytes": 26951680
    },
    "steady": {
      "VmHWM": 218364,
      "VmRSS": 218364,
      "RssAnon": 200736,
      "RssFile": 17628,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18592600,
      "read_bytes": 0,
      "write_bytes": 26980352,
      "Pss": 217735,
      "Pss_Anon": 200736,
      "Pss_File": 16999,
      "Pss_Shmem": 0
    },
    "left": {},
    "right": {},
    "join": {
      "VmHWM": 243056,
      "VmRSS": 243056,
      "RssAnon": 224340,
      "RssFile": 18716,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18592734,
      "read_bytes": 0,
      "write_bytes": 26980352,
      "Pss": 242427,
      "Pss_Anon": 224340,
      "Pss_File": 18087,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 246676,
      "VmRSS": 246676,
      "RssAnon": 227832,
      "RssFile": 18844,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18592783,
      "read_bytes": 0,
      "write_bytes": 26980352
    }
  },
  "final_sample": {
    "VmHWM": 246620,
    "VmRSS": 244472,
    "RssAnon": 225628,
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

<details><summary>c1707 matched forward window: gamma-1707-32768/reopen.json</summary>
```json
{
  "binary": "large-owner-c1707-gamma",
  "mode": "reopen",
  "n": 32768,
  "utc": "2026-12-03T19:53:15.574361+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 74128,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.462705,
  "cpu_sys": 0.065506,
  "wall_s": 0.653258497999559,
  "events": [
    [
      0.0022382150000339607,
      "begin",
      "reopen"
    ],
    [
      0.43657118099872605,
      "end",
      "reopen"
    ],
    [
      0.4365762889992766,
      "begin",
      "steady"
    ],
    [
      0.5367118149988528,
      "end",
      "steady"
    ],
    [
      0.5369768539985671,
      "begin",
      "left"
    ],
    [
      0.5374361340000178,
      "end",
      "left"
    ],
    [
      0.5374391789991932,
      "begin",
      "right"
    ],
    [
      0.5374420729986014,
      "end",
      "right"
    ],
    [
      0.5374440059986227,
      "begin",
      "join"
    ],
    [
      0.6112463619992923,
      "end",
      "join"
    ],
    [
      0.6112501779989543,
      "begin",
      "anti"
    ],
    [
      0.6282117569990078,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "reopen": 0.4343329659986921,
    "steady": 0.1001355259995762,
    "left": 0.00045928000145067926,
    "right": 2.893999408115633e-06,
    "join": 0.07380235600066953,
    "anti": 0.01696157900005346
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
      "VmHWM": 65720,
      "VmRSS": 65720,
      "RssAnon": 48796,
      "RssFile": 16924,
      "RssShmem": 0,
      "rchar": 4595651,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 65151,
      "Pss_Anon": 48852,
      "Pss_File": 16299,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 66144,
      "VmRSS": 66144,
      "RssAnon": 49088,
      "RssFile": 17056,
      "RssShmem": 0,
      "rchar": 4595907,
      "wchar": 55,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 65515,
      "Pss_Anon": 49088,
      "Pss_File": 16427,
      "Pss_Shmem": 0
    },
    "between": {
      "VmHWM": 74128,
      "VmRSS": 73884,
      "RssAnon": 55292,
      "RssFile": 18592,
      "RssShmem": 0,
      "rchar": 4595907,
      "wchar": 278,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 73255,
      "Pss_Anon": 55292,
      "Pss_File": 17963,
      "Pss_Shmem": 0
    },
    "join": {
      "VmHWM": 73248,
      "VmRSS": 73248,
      "RssAnon": 54720,
      "RssFile": 18528,
      "RssShmem": 0,
      "rchar": 4595907,
      "wchar": 188,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 71879,
      "Pss_Anon": 53980,
      "Pss_File": 17899,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 74004,
      "VmRSS": 74004,
      "RssAnon": 55412,
      "RssFile": 18592,
      "RssShmem": 0,
      "rchar": 4595907,
      "wchar": 236,
      "read_bytes": 0,
      "write_bytes": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 65720,
      "VmRSS": 65720,
      "RssAnon": 48796,
      "RssFile": 16924,
      "RssShmem": 0,
      "rchar": 4595651,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 65151,
      "Pss_Anon": 48852,
      "Pss_File": 16299,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 66144,
      "VmRSS": 66144,
      "RssAnon": 49088,
      "RssFile": 17056,
      "RssShmem": 0,
      "rchar": 4595907,
      "wchar": 55,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 65515,
      "Pss_Anon": 49088,
      "Pss_File": 16427,
      "Pss_Shmem": 0
    },
    "left": {},
    "right": {},
    "join": {
      "VmHWM": 73248,
      "VmRSS": 73248,
      "RssAnon": 54720,
      "RssFile": 18528,
      "RssShmem": 0,
      "rchar": 4595907,
      "wchar": 188,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "anti": {
      "VmHWM": 74004,
      "VmRSS": 74004,
      "RssAnon": 55412,
      "RssFile": 18592,
      "RssShmem": 0,
      "rchar": 4595907,
      "wchar": 236,
      "read_bytes": 0,
      "write_bytes": 0
    }
  },
  "final_sample": {
    "VmHWM": 74128,
    "VmRSS": 73884,
    "RssAnon": 55292,
    "RssFile": 18592,
    "RssShmem": 0,
    "rchar": 4595907,
    "wchar": 278,
    "read_bytes": 0,
    "write_bytes": 0,
    "Pss": 73255,
    "Pss_Anon": 55292,
    "Pss_File": 17963,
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

<details><summary>c1707 matched forward window: gamma-1707-32768/seed.json</summary>
```json
{
  "binary": "large-owner-c1707-gamma",
  "mode": "seed",
  "n": 32768,
  "utc": "2026-12-03T19:53:14.792983+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 75916,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.364898,
  "cpu_sys": 0.044873,
  "wall_s": 0.7810029379998014,
  "events": [
    [
      0.002577965999080334,
      "begin",
      "create"
    ],
    [
      0.0061138170003687264,
      "end",
      "create"
    ],
    [
      0.006117001999882632,
      "begin",
      "seed"
    ],
    [
      0.5651958039998135,
      "end",
      "seed"
    ],
    [
      0.5652033660007874,
      "begin",
      "steady"
    ],
    [
      0.6653278260000661,
      "end",
      "steady"
    ],
    [
      0.6653335139999399,
      "begin",
      "left"
    ],
    [
      0.6655401049993088,
      "end",
      "left"
    ],
    [
      0.6655421479990764,
      "begin",
      "right"
    ],
    [
      0.6655446919994574,
      "end",
      "right"
    ],
    [
      0.6655466850006633,
      "begin",
      "join"
    ],
    [
      0.7313672039999801,
      "end",
      "join"
    ],
    [
      0.7313716509997903,
      "begin",
      "anti"
    ],
    [
      0.7518166930003645,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "create": 0.0035358510012883926,
    "seed": 0.5590788019999309,
    "steady": 0.10012445999927877,
    "left": 0.00020659099936892744,
    "right": 2.5440003810217604e-06,
    "join": 0.06582051899931685,
    "anti": 0.020445042000574176
  },
  "phase_max": {
    "startup": {
      "VmHWM": 224,
      "VmRSS": 224,
      "RssAnon": 104,
      "RssFile": 120,
      "RssShmem": 0,
      "rchar": 956,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "seed": {
      "VmHWM": 67608,
      "VmRSS": 67608,
      "RssAnon": 49788,
      "RssFile": 17820,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4523265,
      "read_bytes": 0,
      "write_bytes": 6590464,
      "Pss": 65227,
      "Pss_Anon": 48036,
      "Pss_File": 17191,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 68384,
      "VmRSS": 68384,
      "RssAnon": 50564,
      "RssFile": 17820,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4594912,
      "read_bytes": 0,
      "write_bytes": 6692864,
      "Pss": 67755,
      "Pss_Anon": 50564,
      "Pss_File": 17191,
      "Pss_Shmem": 0
    },
    "left": {
      "VmHWM": 69088,
      "VmRSS": 69088,
      "RssAnon": 50564,
      "RssFile": 18524,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4595045,
      "read_bytes": 0,
      "write_bytes": 6692864
    },
    "join": {
      "VmHWM": 75188,
      "VmRSS": 75188,
      "RssAnon": 56280,
      "RssFile": 18908,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4595045,
      "read_bytes": 0,
      "write_bytes": 6692864,
      "Pss": 73811,
      "Pss_Anon": 55532,
      "Pss_File": 18279,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 75672,
      "VmRSS": 75672,
      "RssAnon": 56700,
      "RssFile": 18972,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4595093,
      "read_bytes": 0,
      "write_bytes": 6692864
    },
    "between": {
      "VmHWM": 75916,
      "VmRSS": 75784,
      "RssAnon": 56748,
      "RssFile": 19036,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4595135,
      "read_bytes": 0,
      "write_bytes": 6692864,
      "Pss": 75155,
      "Pss_Anon": 56748,
      "Pss_File": 18407,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 67608,
      "VmRSS": 67608,
      "RssAnon": 49788,
      "RssFile": 17820,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4523265,
      "read_bytes": 0,
      "write_bytes": 6590464
    },
    "steady": {
      "VmHWM": 68384,
      "VmRSS": 68384,
      "RssAnon": 50564,
      "RssFile": 17820,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4594912,
      "read_bytes": 0,
      "write_bytes": 6692864,
      "Pss": 67755,
      "Pss_Anon": 50564,
      "Pss_File": 17191,
      "Pss_Shmem": 0
    },
    "left": {
      "VmHWM": 69088,
      "VmRSS": 69088,
      "RssAnon": 50564,
      "RssFile": 18524,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4595045,
      "read_bytes": 0,
      "write_bytes": 6692864
    },
    "right": {},
    "join": {
      "VmHWM": 75188,
      "VmRSS": 75188,
      "RssAnon": 56280,
      "RssFile": 18908,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4595045,
      "read_bytes": 0,
      "write_bytes": 6692864
    },
    "anti": {
      "VmHWM": 75672,
      "VmRSS": 75672,
      "RssAnon": 56700,
      "RssFile": 18972,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4595093,
      "read_bytes": 0,
      "write_bytes": 6692864
    }
  },
  "final_sample": {
    "VmHWM": 75916,
    "VmRSS": 75784,
    "RssAnon": 56748,
    "RssFile": 19036,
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

<details><summary>c1707 matched forward window: gamma-sqlite-131072/reopen.json</summary>
```json
{
  "binary": "large-gamma-sqlite",
  "mode": "reopen",
  "n": 131072,
  "utc": "2026-12-03T19:53:19.419227+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 4096,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.104099,
  "cpu_sys": 0.031741,
  "wall_s": 0.23814679899987823,
  "events": [
    [
      0.0030183380004018545,
      "begin",
      "reopen"
    ],
    [
      0.03662848500061955,
      "end",
      "reopen"
    ],
    [
      0.036631880999266286,
      "begin",
      "steady"
    ],
    [
      0.1368069470008777,
      "end",
      "steady"
    ],
    [
      0.1368112830004975,
      "begin",
      "left"
    ],
    [
      0.13923541300027864,
      "end",
      "left"
    ],
    [
      0.13923884799987718,
      "begin",
      "right"
    ],
    [
      0.13977461400099855,
      "end",
      "right"
    ],
    [
      0.1397770870007662,
      "begin",
      "join"
    ],
    [
      0.18852049899942358,
      "end",
      "join"
    ],
    [
      0.18852403399978357,
      "begin",
      "anti"
    ],
    [
      0.23724311499972828,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "reopen": 0.033610147000217694,
    "steady": 0.10017506600161141,
    "left": 0.002424129999781144,
    "right": 0.0005357660011213738,
    "join": 0.04874341199865739,
    "anti": 0.04871908099994471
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
      "rchar": 92953144,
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
      "Pss": 1414,
      "Pss_Anon": 324,
      "Pss_File": 1090,
      "Pss_Shmem": 0
    },
    "join": {
      "VmHWM": 4112,
      "VmRSS": 4112,
      "RssAnon": 2312,
      "RssFile": 1800,
      "RssShmem": 0,
      "rchar": 107382408,
      "wchar": 237,
      "read_bytes": 0,
      "write_bytes": 192512,
      "Pss": 3426,
      "Pss_Anon": 2312,
      "Pss_File": 1114,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 4112,
      "VmRSS": 4112,
      "RssAnon": 2312,
      "RssFile": 1800,
      "RssShmem": 0,
      "rchar": 111191688,
      "wchar": 286,
      "read_bytes": 0,
      "write_bytes": 192512
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 1740,
      "VmRSS": 1740,
      "RssAnon": 268,
      "RssFile": 1472,
      "RssShmem": 0,
      "rchar": 92953144,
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
      "Pss": 1414,
      "Pss_Anon": 324,
      "Pss_File": 1090,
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
      "rchar": 107382408,
      "wchar": 237,
      "read_bytes": 0,
      "write_bytes": 192512,
      "Pss": 3426,
      "Pss_Anon": 2312,
      "Pss_File": 1114,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 4112,
      "VmRSS": 4112,
      "RssAnon": 2312,
      "RssFile": 1800,
      "RssShmem": 0,
      "rchar": 111191688,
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
    "rchar": 111191688,
    "wchar": 286,
    "read_bytes": 0,
    "write_bytes": 192512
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

<details><summary>c1707 matched forward window: gamma-sqlite-131072/seed.json</summary>
```json
{
  "binary": "large-gamma-sqlite",
  "mode": "seed",
  "n": 131072,
  "utc": "2026-12-03T19:53:16.962185+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 4480,
  "rss_accounting": "native_wait4",
  "cpu_user": 1.387371,
  "cpu_sys": 0.308011,
  "wall_s": 2.4564330339999287,
  "events": [
    [
      0.0024254069994640304,
      "begin",
      "create"
    ],
    [
      0.011460912999609718,
      "end",
      "create"
    ],
    [
      0.011464809000244713,
      "begin",
      "seed"
    ],
    [
      2.248815658998865,
      "end",
      "seed"
    ],
    [
      2.248819705000642,
      "begin",
      "steady"
    ],
    [
      2.348947651000344,
      "end",
      "steady"
    ],
    [
      2.34895246799897,
      "begin",
      "left"
    ],
    [
      2.3514619510006014,
      "end",
      "left"
    ],
    [
      2.3514654869995866,
      "begin",
      "right"
    ],
    [
      2.352340968000135,
      "end",
      "right"
    ],
    [
      2.352595690999806,
      "begin",
      "join"
    ],
    [
      2.404779511000015,
      "end",
      "join"
    ],
    [
      2.4047829060000367,
      "begin",
      "anti"
    ],
    [
      2.455337856999904,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "create": 0.009035506000145688,
    "seed": 2.23735084999862,
    "steady": 0.1001279459997022,
    "left": 0.0025094830016314518,
    "right": 0.0008754810005484615,
    "join": 0.05218382000020938,
    "anti": 0.05055495099986729
  },
  "phase_max": {
    "startup": {
      "VmHWM": 88,
      "VmRSS": 88,
      "RssAnon": 36,
      "RssFile": 52,
      "RssShmem": 0,
      "rchar": 1636,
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
      "wchar": 100207273,
      "read_bytes": 0,
      "write_bytes": 104628224,
      "Pss": 3935,
      "Pss_Anon": 2760,
      "Pss_File": 1175,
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
      "Pss": 3939,
      "Pss_Anon": 2764,
      "Pss_File": 1175,
      "Pss_Shmem": 0
    },
    "join": {
      "VmHWM": 4644,
      "VmRSS": 4644,
      "RssAnon": 2764,
      "RssFile": 1880,
      "RssShmem": 0,
      "rchar": 7837424,
      "wchar": 100524734,
      "read_bytes": 0,
      "write_bytes": 104955904,
      "Pss": 3947,
      "Pss_Anon": 2764,
      "Pss_File": 1183,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 4644,
      "VmRSS": 4644,
      "RssAnon": 2764,
      "RssFile": 1880,
      "RssShmem": 0,
      "rchar": 10893040,
      "wchar": 100524783,
      "read_bytes": 0,
      "write_bytes": 104955904,
      "Pss": 3947,
      "Pss_Anon": 2764,
      "Pss_File": 1183,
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
      "wchar": 100207273,
      "read_bytes": 0,
      "write_bytes": 104628224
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
      "Pss": 3939,
      "Pss_Anon": 2764,
      "Pss_File": 1175,
      "Pss_Shmem": 0
    },
    "left": {},
    "right": {},
    "join": {
      "VmHWM": 4644,
      "VmRSS": 4644,
      "RssAnon": 2764,
      "RssFile": 1880,
      "RssShmem": 0,
      "rchar": 7837424,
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
      "rchar": 10893040,
      "wchar": 100524783,
      "read_bytes": 0,
      "write_bytes": 104955904,
      "Pss": 3947,
      "Pss_Anon": 2764,
      "Pss_File": 1183,
      "Pss_Shmem": 0
    }
  },
  "final_sample": {
    "VmHWM": 4644,
    "VmRSS": 4644,
    "RssAnon": 2764,
    "RssFile": 1880,
    "RssShmem": 0,
    "rchar": 10893040,
    "wchar": 100524783,
    "read_bytes": 0,
    "write_bytes": 104955904,
    "Pss": 3947,
    "Pss_Anon": 2764,
    "Pss_File": 1183,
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

<details><summary>c1707 matched forward window: gamma-sqlite-32768/reopen.json</summary>
```json
{
  "binary": "large-gamma-sqlite",
  "mode": "reopen",
  "n": 32768,
  "utc": "2026-12-03T19:53:16.823147+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 2944,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.02172,
  "cpu_sys": 0.011837,
  "wall_s": 0.1353957100000116,
  "events": [
    [
      0.002744246001384454,
      "begin",
      "reopen"
    ],
    [
      0.01063322800109745,
      "end",
      "reopen"
    ],
    [
      0.010637234001478646,
      "begin",
      "steady"
    ],
    [
      0.11079027699997823,
      "end",
      "steady"
    ],
    [
      0.11079593600152293,
      "begin",
      "left"
    ],
    [
      0.11172441200142202,
      "end",
      "left"
    ],
    [
      0.11172777700085135,
      "begin",
      "right"
    ],
    [
      0.11200623600052495,
      "end",
      "right"
    ],
    [
      0.11200885900143476,
      "begin",
      "join"
    ],
    [
      0.12344692800070334,
      "end",
      "join"
    ],
    [
      0.12345111500144412,
      "begin",
      "anti"
    ],
    [
      0.13478149600086908,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "reopen": 0.007888981999712996,
    "steady": 0.10015304299849959,
    "left": 0.0009284759998990921,
    "right": 0.0002784589996736031,
    "join": 0.01143806899926858,
    "anti": 0.01133038099942496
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
      "Pss": 1286,
      "Pss_Anon": 324,
      "Pss_File": 962,
      "Pss_Shmem": 0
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
      "Pss": 1286,
      "Pss_Anon": 324,
      "Pss_File": 962,
      "Pss_Shmem": 0
    },
    "left": {},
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

<details><summary>c1707 matched forward window: gamma-sqlite-32768/seed.json</summary>
```json
{
  "binary": "large-gamma-sqlite",
  "mode": "seed",
  "n": 32768,
  "utc": "2026-12-03T19:53:16.231861+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 4352,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.313675,
  "cpu_sys": 0.037088,
  "wall_s": 0.5909323229989241,
  "events": [
    [
      0.003369696998561267,
      "begin",
      "create"
    ],
    [
      0.013493989999915357,
      "end",
      "create"
    ],
    [
      0.013498055999662029,
      "begin",
      "seed"
    ],
    [
      0.46947009899849945,
      "end",
      "seed"
    ],
    [
      0.4694753869989654,
      "begin",
      "steady"
    ],
    [
      0.5696332069983328,
      "end",
      "steady"
    ],
    [
      0.5696379339988198,
      "begin",
      "left"
    ],
    [
      0.5701018709987693,
      "end",
      "left"
    ],
    [
      0.5701038739989599,
      "begin",
      "right"
    ],
    [
      0.5702511759991467,
      "end",
      "right"
    ],
    [
      0.5702537799988932,
      "begin",
      "join"
    ],
    [
      0.5803030099996249,
      "end",
      "join"
    ],
    [
      0.5803068859986524,
      "begin",
      "anti"
    ],
    [
      0.5899468409988913,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "create": 0.01012429300135409,
    "seed": 0.4559720429988374,
    "steady": 0.10015781999936735,
    "left": 0.0004639369999495102,
    "right": 0.00014730200018675532,
    "join": 0.010049230000731768,
    "anti": 0.009639955000238842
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
      "wchar": 24073761,
      "read_bytes": 32768,
      "write_bytes": 25235456,
      "Pss": 3795,
      "Pss_Anon": 2748,
      "Pss_File": 1047,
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
      "Pss": 3795,
      "Pss_Anon": 2748,
      "Pss_File": 1047,
      "Pss_Shmem": 0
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
      "wchar": 24073761,
      "read_bytes": 32768,
      "write_bytes": 25235456,
      "Pss": 3795,
      "Pss_Anon": 2748,
      "Pss_File": 1047,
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
      "Pss": 3795,
      "Pss_Anon": 2748,
      "Pss_File": 1047,
      "Pss_Shmem": 0
    },
    "left": {},
    "right": {},
    "join": {},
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

<details><summary>c1707 matched forward window: scalar-1706-1000000/reopen.json</summary>
```json
{
  "binary": "large-owner-c1706",
  "mode": "reopen",
  "n": 1000000,
  "utc": "2026-12-03T19:56:52.728539+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 1968152,
  "rss_accounting": "native_wait4",
  "cpu_user": 32.512189,
  "cpu_sys": 3.429639,
  "wall_s": 44.374916267001026,
  "events": [
    [
      0.0030329160017572576,
      "begin",
      "reopen"
    ],
    [
      41.69558397700166,
      "end",
      "reopen"
    ],
    [
      41.69558885400147,
      "begin",
      "steady"
    ],
    [
      41.808556308000334,
      "end",
      "steady"
    ],
    [
      41.80856027400114,
      "begin",
      "verify"
    ],
    [
      42.86642406700048,
      "end",
      "verify"
    ],
    [
      42.86643114800063,
      "begin",
      "close"
    ],
    [
      44.313240319001125,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "reopen": 41.692551060999904,
    "steady": 0.11296745399886277,
    "verify": 1.057863792999342,
    "close": 1.4468091710004956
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
      "VmHWM": 1836204,
      "VmRSS": 1836204,
      "RssAnon": 1819152,
      "RssFile": 17052,
      "RssShmem": 0,
      "rchar": 293658611,
      "wchar": 19,
      "read_bytes": 196608,
      "write_bytes": 0,
      "Pss": 1835064,
      "Pss_Anon": 1818640,
      "Pss_File": 16424,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 1837192,
      "VmRSS": 1837192,
      "RssAnon": 1819152,
      "RssFile": 18040,
      "RssShmem": 0,
      "rchar": 293658867,
      "wchar": 129,
      "read_bytes": 196608,
      "write_bytes": 0,
      "Pss": 1836560,
      "Pss_Anon": 1819152,
      "Pss_File": 17408,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 1968280,
      "VmRSS": 1968280,
      "RssAnon": 1949664,
      "RssFile": 18616,
      "RssShmem": 0,
      "rchar": 293658867,
      "wchar": 239,
      "read_bytes": 196608,
      "write_bytes": 0,
      "Pss": 1967648,
      "Pss_Anon": 1949664,
      "Pss_File": 17984,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 1968152,
      "VmRSS": 1944968,
      "RssAnon": 1926224,
      "RssFile": 18744,
      "RssShmem": 0,
      "rchar": 293658867,
      "wchar": 288,
      "read_bytes": 196608,
      "write_bytes": 0,
      "Pss": 1944336,
      "Pss_Anon": 1926224,
      "Pss_File": 18112,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 1836204,
      "VmRSS": 1836204,
      "RssAnon": 1819152,
      "RssFile": 17052,
      "RssShmem": 0,
      "rchar": 293658611,
      "wchar": 19,
      "read_bytes": 196608,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 1837192,
      "VmRSS": 1837192,
      "RssAnon": 1819152,
      "RssFile": 18040,
      "RssShmem": 0,
      "rchar": 293658867,
      "wchar": 129,
      "read_bytes": 196608,
      "write_bytes": 0,
      "Pss": 1836560,
      "Pss_Anon": 1819152,
      "Pss_File": 17408,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 1968280,
      "VmRSS": 1968280,
      "RssAnon": 1949664,
      "RssFile": 18616,
      "RssShmem": 0,
      "rchar": 293658867,
      "wchar": 239,
      "read_bytes": 196608,
      "write_bytes": 0,
      "Pss": 1967648,
      "Pss_Anon": 1949664,
      "Pss_File": 17984,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 1968152,
      "VmRSS": 1944968,
      "RssAnon": 1926224,
      "RssFile": 18744,
      "RssShmem": 0,
      "rchar": 293658867,
      "wchar": 288,
      "read_bytes": 196608,
      "write_bytes": 0,
      "Pss": 1944336,
      "Pss_Anon": 1926224,
      "Pss_File": 18112,
      "Pss_Shmem": 0
    }
  },
  "final_sample": {
    "VmHWM": 1968152,
    "VmRSS": 1944968,
    "RssAnon": 1926224,
    "RssFile": 18744,
    "RssShmem": 0,
    "rchar": 293658867,
    "wchar": 288,
    "read_bytes": 196608,
    "write_bytes": 0,
    "Pss": 1944336,
    "Pss_Anon": 1926224,
    "Pss_File": 18112,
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

<details><summary>c1707 matched forward window: scalar-1706-1000000/seed.json</summary>
```json
{
  "binary": "large-owner-c1706",
  "mode": "seed",
  "n": 1000000,
  "utc": "2026-12-03T19:55:29.139808+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 1945932,
  "rss_accounting": "native_wait4",
  "cpu_user": 57.499804,
  "cpu_sys": 5.990255,
  "wall_s": 83.58828566400007,
  "events": [
    [
      0.003995872999439598,
      "begin",
      "create"
    ],
    [
      0.009528844999294961,
      "end",
      "create"
    ],
    [
      0.009533301999908872,
      "begin",
      "seed"
    ],
    [
      80.18171676199927,
      "end",
      "seed"
    ],
    [
      80.18172391299959,
      "begin",
      "steady"
    ],
    [
      80.29261323100036,
      "end",
      "steady"
    ],
    [
      80.29261747700002,
      "begin",
      "verify"
    ],
    [
      81.10184009300065,
      "end",
      "verify"
    ],
    [
      81.1018454010009,
      "begin",
      "close"
    ],
    [
      83.51941791600075,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "create": 0.005532971999855363,
    "seed": 80.17218345999936,
    "steady": 0.11088931800077262,
    "verify": 0.8092226160006248,
    "close": 2.417572514999847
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
      "VmHWM": 1813448,
      "VmRSS": 1813448,
      "RssAnon": 1794400,
      "RssFile": 19048,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 293638917,
      "read_bytes": 1118208,
      "write_bytes": 357617664,
      "Pss": 1812916,
      "Pss_Anon": 1794500,
      "Pss_File": 18419,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 1813684,
      "VmRSS": 1813684,
      "RssAnon": 1794536,
      "RssFile": 19148,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 293658349,
      "read_bytes": 1118208,
      "write_bytes": 357646336,
      "Pss": 1813112,
      "Pss_Anon": 1794596,
      "Pss_File": 18516,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 1945964,
      "VmRSS": 1945964,
      "RssAnon": 1926816,
      "RssFile": 19148,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 293658459,
      "read_bytes": 1118208,
      "write_bytes": 357646336,
      "Pss": 1945332,
      "Pss_Anon": 1926816,
      "Pss_File": 18516,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 1945932,
      "VmRSS": 1922588,
      "RssAnon": 1903376,
      "RssFile": 19212,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 293658508,
      "read_bytes": 1118208,
      "write_bytes": 357646336,
      "Pss": 1921956,
      "Pss_Anon": 1903376,
      "Pss_File": 18580,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 1813448,
      "VmRSS": 1813448,
      "RssAnon": 1794400,
      "RssFile": 19048,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 293638917,
      "read_bytes": 1118208,
      "write_bytes": 357617664,
      "Pss": 1812916,
      "Pss_Anon": 1794500,
      "Pss_File": 18416,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 1813684,
      "VmRSS": 1813684,
      "RssAnon": 1794536,
      "RssFile": 19148,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 293658349,
      "read_bytes": 1118208,
      "write_bytes": 357646336,
      "Pss": 1813112,
      "Pss_Anon": 1794596,
      "Pss_File": 18516,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 1945964,
      "VmRSS": 1945964,
      "RssAnon": 1926816,
      "RssFile": 19148,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 293658459,
      "read_bytes": 1118208,
      "write_bytes": 357646336
    },
    "close": {
      "VmHWM": 1945932,
      "VmRSS": 1922588,
      "RssAnon": 1903376,
      "RssFile": 19212,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 293658508,
      "read_bytes": 1118208,
      "write_bytes": 357646336
    }
  },
  "final_sample": {
    "VmHWM": 1945932,
    "VmRSS": 1922588,
    "RssAnon": 1903376,
    "RssFile": 19212,
    "RssShmem": 0,
    "rchar": 10847,
    "wchar": 293658508,
    "read_bytes": 1118208,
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

<details><summary>c1707 matched forward window: scalar-1706-131072/reopen.json</summary>
```json
{
  "binary": "large-owner-c1706",
  "mode": "reopen",
  "n": 131072,
  "utc": "2026-12-03T19:52:40.017485+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 272760,
  "rss_accounting": "native_wait4",
  "cpu_user": 2.570254,
  "cpu_sys": 0.306975,
  "wall_s": 3.080031292000058,
  "events": [
    [
      0.0025460730012127897,
      "begin",
      "reopen"
    ],
    [
      2.7315973460008536,
      "end",
      "reopen"
    ],
    [
      2.7316025540003466,
      "begin",
      "steady"
    ],
    [
      2.831956600999547,
      "end",
      "steady"
    ],
    [
      2.8319615590007743,
      "begin",
      "verify"
    ],
    [
      2.9028447790005885,
      "end",
      "verify"
    ],
    [
      2.9028503879999334,
      "begin",
      "close"
    ],
    [
      3.067205028000899,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "reopen": 2.729051272999641,
    "steady": 0.10035404699920036,
    "verify": 0.07088321999981417,
    "close": 0.16435464000096545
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
      "VmHWM": 254112,
      "VmRSS": 254112,
      "RssAnon": 236712,
      "RssFile": 17400,
      "RssShmem": 0,
      "rchar": 38512414,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 253556,
      "Pss_Anon": 236780,
      "Pss_File": 16776,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 255428,
      "VmRSS": 255428,
      "RssAnon": 236992,
      "RssFile": 18436,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 124,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 254799,
      "Pss_Anon": 236992,
      "Pss_File": 17807,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 272720,
      "VmRSS": 272720,
      "RssAnon": 253836,
      "RssFile": 18884,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 229,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 267047,
      "Pss_Anon": 248856,
      "Pss_File": 18191,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 272760,
      "VmRSS": 269836,
      "RssAnon": 250760,
      "RssFile": 19076,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 277,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 269207,
      "Pss_Anon": 250760,
      "Pss_File": 18447,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 254112,
      "VmRSS": 254112,
      "RssAnon": 236712,
      "RssFile": 17400,
      "RssShmem": 0,
      "rchar": 38512414,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 253556,
      "Pss_Anon": 236780,
      "Pss_File": 16776,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 255428,
      "VmRSS": 255428,
      "RssAnon": 236992,
      "RssFile": 18436,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 124,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 254799,
      "Pss_Anon": 236992,
      "Pss_File": 17807,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 272720,
      "VmRSS": 272720,
      "RssAnon": 253836,
      "RssFile": 18884,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 229,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "close": {
      "VmHWM": 272760,
      "VmRSS": 269836,
      "RssAnon": 250760,
      "RssFile": 19076,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 277,
      "read_bytes": 0,
      "write_bytes": 0
    }
  },
  "final_sample": {
    "VmHWM": 272760,
    "VmRSS": 269836,
    "RssAnon": 250760,
    "RssFile": 19076,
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

<details><summary>c1707 matched forward window: scalar-1706-131072/seed.json</summary>
```json
{
  "binary": "large-owner-c1706",
  "mode": "seed",
  "n": 131072,
  "utc": "2026-12-03T19:52:33.437069+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 271400,
  "rss_accounting": "native_wait4",
  "cpu_user": 4.32981,
  "cpu_sys": 0.760589,
  "wall_s": 6.579803025999354,
  "events": [
    [
      0.0022055860008549644,
      "begin",
      "create"
    ],
    [
      0.005617124999844236,
      "end",
      "create"
    ],
    [
      0.005620120000457973,
      "begin",
      "seed"
    ],
    [
      6.148404682999171,
      "end",
      "seed"
    ],
    [
      6.148411592999764,
      "begin",
      "steady"
    ],
    [
      6.248819806000029,
      "end",
      "steady"
    ],
    [
      6.248825585000304,
      "begin",
      "verify"
    ],
    [
      6.330897998999717,
      "end",
      "verify"
    ],
    [
      6.330902906000119,
      "begin",
      "close"
    ],
    [
      6.5650805450004555,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "create": 0.003411538998989272,
    "seed": 6.142784562998713,
    "steady": 0.10040821300026437,
    "verify": 0.08207241399941267,
    "close": 0.23417763900033606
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
      "VmHWM": 254188,
      "VmRSS": 254188,
      "RssAnon": 234948,
      "RssFile": 19240,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38436566,
      "read_bytes": 0,
      "write_bytes": 46809088,
      "Pss": 253567,
      "Pss_Anon": 234956,
      "Pss_File": 18611,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 254704,
      "VmRSS": 254704,
      "RssAnon": 235400,
      "RssFile": 19304,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511874,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 254075,
      "Pss_Anon": 235400,
      "Pss_File": 18675,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 271560,
      "VmRSS": 271560,
      "RssAnon": 252256,
      "RssFile": 19304,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511979,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 263327,
      "Pss_Anon": 244652,
      "Pss_File": 18675,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 271400,
      "VmRSS": 268484,
      "RssAnon": 249180,
      "RssFile": 19304,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38512027,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 267855,
      "Pss_Anon": 249180,
      "Pss_File": 18675,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 254188,
      "VmRSS": 254188,
      "RssAnon": 234948,
      "RssFile": 19240,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38436566,
      "read_bytes": 0,
      "write_bytes": 46809088,
      "Pss": 253567,
      "Pss_Anon": 234956,
      "Pss_File": 18611,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 254704,
      "VmRSS": 254704,
      "RssAnon": 235400,
      "RssFile": 19304,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511874,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 254075,
      "Pss_Anon": 235400,
      "Pss_File": 18675,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 271560,
      "VmRSS": 271560,
      "RssAnon": 252256,
      "RssFile": 19304,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511979,
      "read_bytes": 0,
      "write_bytes": 46903296
    },
    "close": {
      "VmHWM": 271400,
      "VmRSS": 268484,
      "RssAnon": 249180,
      "RssFile": 19304,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38512027,
      "read_bytes": 0,
      "write_bytes": 46903296
    }
  },
  "final_sample": {
    "VmHWM": 271400,
    "VmRSS": 268484,
    "RssAnon": 249180,
    "RssFile": 19304,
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

<details><summary>c1707 matched forward window: scalar-1706-131072-repeat/reopen.json</summary>
```json
{
  "binary": "large-owner-c1706",
  "mode": "reopen",
  "n": 131072,
  "utc": "2026-12-03T19:53:10.714824+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 272444,
  "rss_accounting": "native_wait4",
  "cpu_user": 2.457207,
  "cpu_sys": 0.254116,
  "wall_s": 2.8934509139999136,
  "events": [
    [
      0.00406657500025176,
      "begin",
      "reopen"
    ],
    [
      2.5518032380005025,
      "end",
      "reopen"
    ],
    [
      2.5518073849998473,
      "begin",
      "steady"
    ],
    [
      2.6524052750010014,
      "end",
      "steady"
    ],
    [
      2.6524925160010753,
      "begin",
      "verify"
    ],
    [
      2.7245972330001678,
      "end",
      "verify"
    ],
    [
      2.7246021000009932,
      "begin",
      "close"
    ],
    [
      2.8816079260013794,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "reopen": 2.5477366630002507,
    "steady": 0.10059789000115416,
    "verify": 0.07210471699909249,
    "close": 0.15700582600038615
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
      "VmHWM": 254164,
      "VmRSS": 254164,
      "RssAnon": 236988,
      "RssFile": 17176,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 253055,
      "Pss_Anon": 236504,
      "Pss_File": 16551,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 255184,
      "VmRSS": 255184,
      "RssAnon": 236988,
      "RssFile": 18196,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 124,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 254555,
      "Pss_Anon": 236988,
      "Pss_File": 17567,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 272292,
      "VmRSS": 272292,
      "RssAnon": 253728,
      "RssFile": 18564,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 229,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 265991,
      "Pss_Anon": 248056,
      "Pss_File": 17935,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 272444,
      "VmRSS": 269452,
      "RssAnon": 250760,
      "RssFile": 18692,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 277,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 268823,
      "Pss_Anon": 250760,
      "Pss_File": 18063,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 254164,
      "VmRSS": 254164,
      "RssAnon": 236988,
      "RssFile": 17176,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 255184,
      "VmRSS": 255184,
      "RssAnon": 236988,
      "RssFile": 18196,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 124,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 254555,
      "Pss_Anon": 236988,
      "Pss_File": 17567,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 272292,
      "VmRSS": 272292,
      "RssAnon": 253728,
      "RssFile": 18564,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 229,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "close": {
      "VmHWM": 272444,
      "VmRSS": 269452,
      "RssAnon": 250760,
      "RssFile": 18692,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 277,
      "read_bytes": 0,
      "write_bytes": 0
    }
  },
  "final_sample": {
    "VmHWM": 272444,
    "VmRSS": 269452,
    "RssAnon": 250760,
    "RssFile": 18692,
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

<details><summary>c1707 matched forward window: scalar-1706-131072-repeat/seed.json</summary>
```json
{
  "binary": "large-owner-c1706",
  "mode": "seed",
  "n": 131072,
  "utc": "2026-12-03T19:53:03.845588+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 271460,
  "rss_accounting": "native_wait4",
  "cpu_user": 4.644026,
  "cpu_sys": 0.549453,
  "wall_s": 6.868474455000978,
  "events": [
    [
      0.002306047001184197,
      "begin",
      "create"
    ],
    [
      0.005851339001310407,
      "end",
      "create"
    ],
    [
      0.005855765000887914,
      "begin",
      "seed"
    ],
    [
      6.438206811000782,
      "end",
      "seed"
    ],
    [
      6.438214843001333,
      "begin",
      "steady"
    ],
    [
      6.538573568001084,
      "end",
      "steady"
    ],
    [
      6.538578015000894,
      "begin",
      "verify"
    ],
    [
      6.615350356001727,
      "end",
      "verify"
    ],
    [
      6.615357046001009,
      "begin",
      "close"
    ],
    [
      6.854755878001015,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "create": 0.00354529200012621,
    "seed": 6.432351045999894,
    "steady": 0.10035872499975085,
    "verify": 0.07677234100083297,
    "close": 0.23939883200000622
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
      "VmHWM": 254400,
      "VmRSS": 254400,
      "RssAnon": 235164,
      "RssFile": 19236,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38474172,
      "read_bytes": 0,
      "write_bytes": 46858240,
      "Pss": 252775,
      "Pss_Anon": 234168,
      "Pss_File": 18607,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 254700,
      "VmRSS": 254700,
      "RssAnon": 235400,
      "RssFile": 19300,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511874,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 254071,
      "Pss_Anon": 235400,
      "Pss_File": 18671,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 271096,
      "VmRSS": 271096,
      "RssAnon": 251796,
      "RssFile": 19300,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511979,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 264747,
      "Pss_Anon": 246076,
      "Pss_File": 18671,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 271460,
      "VmRSS": 268548,
      "RssAnon": 249184,
      "RssFile": 19364,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38512027,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 267919,
      "Pss_Anon": 249184,
      "Pss_File": 18735,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 254400,
      "VmRSS": 254400,
      "RssAnon": 235164,
      "RssFile": 19236,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38474172,
      "read_bytes": 0,
      "write_bytes": 46858240
    },
    "steady": {
      "VmHWM": 254700,
      "VmRSS": 254700,
      "RssAnon": 235400,
      "RssFile": 19300,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511874,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 254071,
      "Pss_Anon": 235400,
      "Pss_File": 18671,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 271096,
      "VmRSS": 271096,
      "RssAnon": 251796,
      "RssFile": 19300,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511979,
      "read_bytes": 0,
      "write_bytes": 46903296
    },
    "close": {
      "VmHWM": 271460,
      "VmRSS": 268548,
      "RssAnon": 249184,
      "RssFile": 19364,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38512027,
      "read_bytes": 0,
      "write_bytes": 46903296
    }
  },
  "final_sample": {
    "VmHWM": 271460,
    "VmRSS": 268548,
    "RssAnon": 249184,
    "RssFile": 19364,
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

<details><summary>c1707 matched forward window: scalar-1706-32768/reopen.json</summary>
```json
{
  "binary": "large-owner-c1706",
  "mode": "reopen",
  "n": 32768,
  "utc": "2026-12-03T19:52:32.950878+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 82788,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.365984,
  "cpu_sys": 0.014486,
  "wall_s": 0.48454195100021025,
  "events": [
    [
      0.0023550099995190976,
      "begin",
      "reopen"
    ],
    [
      0.3424038859993743,
      "end",
      "reopen"
    ],
    [
      0.34240745100032655,
      "begin",
      "steady"
    ],
    [
      0.44272174399884534,
      "end",
      "steady"
    ],
    [
      0.44272543899933225,
      "begin",
      "verify"
    ],
    [
      0.4496744169991871,
      "end",
      "verify"
    ],
    [
      0.4496782930000336,
      "begin",
      "close"
    ],
    [
      0.481114467000225,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "reopen": 0.3400488759998552,
    "steady": 0.1003142929985188,
    "verify": 0.006948977999854833,
    "close": 0.031436174000191386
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
      "VmHWM": 76664,
      "VmRSS": 76664,
      "RssAnon": 59168,
      "RssFile": 17496,
      "RssShmem": 0,
      "rchar": 9647134,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 74059,
      "Pss_Anon": 57188,
      "Pss_File": 16871,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 78280,
      "VmRSS": 78280,
      "RssAnon": 59748,
      "RssFile": 18532,
      "RssShmem": 0,
      "rchar": 9647390,
      "wchar": 121,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 77651,
      "Pss_Anon": 59748,
      "Pss_File": 17903,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 82788,
      "VmRSS": 82080,
      "RssAnon": 62972,
      "RssFile": 19108,
      "RssShmem": 0,
      "rchar": 9647390,
      "wchar": 270,
      "read_bytes": 0,
      "write_bytes": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 76664,
      "VmRSS": 76664,
      "RssAnon": 59168,
      "RssFile": 17496,
      "RssShmem": 0,
      "rchar": 9647134,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 78280,
      "VmRSS": 78280,
      "RssAnon": 59748,
      "RssFile": 18532,
      "RssShmem": 0,
      "rchar": 9647390,
      "wchar": 121,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 77651,
      "Pss_Anon": 59748,
      "Pss_File": 17903,
      "Pss_Shmem": 0
    },
    "verify": {},
    "close": {
      "VmHWM": 82788,
      "VmRSS": 82080,
      "RssAnon": 62972,
      "RssFile": 19108,
      "RssShmem": 0,
      "rchar": 9647390,
      "wchar": 270,
      "read_bytes": 0,
      "write_bytes": 0
    }
  },
  "final_sample": {
    "VmHWM": 82788,
    "VmRSS": 82080,
    "RssAnon": 62972,
    "RssFile": 19108,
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

<details><summary>c1707 matched forward window: scalar-1706-32768/seed.json</summary>
```json
{
  "binary": "large-owner-c1706",
  "mode": "seed",
  "n": 32768,
  "utc": "2026-12-03T19:52:31.622088+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 82324,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.79945,
  "cpu_sys": 0.128643,
  "wall_s": 1.3282170059992495,
  "events": [
    [
      0.002539047998652677,
      "begin",
      "create"
    ],
    [
      0.00709681999978784,
      "end",
      "create"
    ],
    [
      0.007101125998815405,
      "begin",
      "seed"
    ],
    [
      1.1630020049997256,
      "end",
      "seed"
    ],
    [
      1.1630073629985418,
      "begin",
      "steady"
    ],
    [
      1.2632920399992145,
      "end",
      "steady"
    ],
    [
      1.2632965669999976,
      "begin",
      "verify"
    ],
    [
      1.2801467319986841,
      "end",
      "verify"
    ],
    [
      1.2801503969985788,
      "begin",
      "close"
    ],
    [
      1.3247152509993612,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "create": 0.004557772001135163,
    "seed": 1.1559008790009102,
    "steady": 0.10028467700067267,
    "verify": 0.016850164998686523,
    "close": 0.04456485400078236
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
      "VmHWM": 78068,
      "VmRSS": 78068,
      "RssAnon": 59168,
      "RssFile": 18900,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 9571267,
      "read_bytes": 0,
      "write_bytes": 11653120,
      "Pss": 77451,
      "Pss_Anon": 59180,
      "Pss_File": 18271,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 78632,
      "VmRSS": 78632,
      "RssAnon": 59668,
      "RssFile": 18964,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 9646550,
      "read_bytes": 0,
      "write_bytes": 11747328,
      "Pss": 78003,
      "Pss_Anon": 59668,
      "Pss_File": 18335,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 81092,
      "VmRSS": 81092,
      "RssAnon": 62128,
      "RssFile": 18964,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 9646652,
      "read_bytes": 0,
      "write_bytes": 11747328
    },
    "close": {
      "VmHWM": 82324,
      "VmRSS": 81700,
      "RssAnon": 62672,
      "RssFile": 19028,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 9646699,
      "read_bytes": 0,
      "write_bytes": 11747328,
      "Pss": 81071,
      "Pss_Anon": 62672,
      "Pss_File": 18399,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 78068,
      "VmRSS": 78068,
      "RssAnon": 59168,
      "RssFile": 18900,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 9571267,
      "read_bytes": 0,
      "write_bytes": 11653120,
      "Pss": 77451,
      "Pss_Anon": 59180,
      "Pss_File": 18271,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 78632,
      "VmRSS": 78632,
      "RssAnon": 59668,
      "RssFile": 18964,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 9646550,
      "read_bytes": 0,
      "write_bytes": 11747328,
      "Pss": 78003,
      "Pss_Anon": 59668,
      "Pss_File": 18335,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 81092,
      "VmRSS": 81092,
      "RssAnon": 62128,
      "RssFile": 18964,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 9646652,
      "read_bytes": 0,
      "write_bytes": 11747328
    },
    "close": {
      "VmHWM": 82324,
      "VmRSS": 81700,
      "RssAnon": 62672,
      "RssFile": 19028,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 9646699,
      "read_bytes": 0,
      "write_bytes": 11747328
    }
  },
  "final_sample": {
    "VmHWM": 82324,
    "VmRSS": 81700,
    "RssAnon": 62672,
    "RssFile": 19028,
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

<details><summary>c1707 matched forward window: scalar-1706-4096/reopen.json</summary>
```json
{
  "binary": "large-owner-c1706",
  "mode": "reopen",
  "n": 4096,
  "utc": "2026-12-03T19:52:28.193450+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 27380,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.033409,
  "cpu_sys": 0.004187,
  "wall_s": 0.13921755800038227,
  "events": [
    [
      0.0023205460001918254,
      "begin",
      "reopen"
    ],
    [
      0.032004983000661014,
      "end",
      "reopen"
    ],
    [
      0.032012454999858164,
      "begin",
      "steady"
    ],
    [
      0.13219548699998995,
      "end",
      "steady"
    ],
    [
      0.13219949300037115,
      "begin",
      "verify"
    ],
    [
      0.13495280999995884,
      "end",
      "verify"
    ],
    [
      0.13495519400021294,
      "begin",
      "close"
    ],
    [
      0.13729078300093533,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "reopen": 0.029684437000469188,
    "steady": 0.10018303200013179,
    "verify": 0.002753316999587696,
    "close": 0.0023355890007223934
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
      "VmHWM": 23936,
      "VmRSS": 23936,
      "RssAnon": 6544,
      "RssFile": 17392,
      "RssShmem": 0,
      "rchar": 1228094,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 26656,
      "VmRSS": 26656,
      "RssAnon": 8172,
      "RssFile": 18484,
      "RssShmem": 0,
      "rchar": 1228350,
      "wchar": 118,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 26027,
      "Pss_Anon": 8172,
      "Pss_File": 17855,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 23936,
      "VmRSS": 23936,
      "RssAnon": 6544,
      "RssFile": 17392,
      "RssShmem": 0,
      "rchar": 1228094,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 26656,
      "VmRSS": 26656,
      "RssAnon": 8172,
      "RssFile": 18484,
      "RssShmem": 0,
      "rchar": 1228350,
      "wchar": 118,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 26027,
      "Pss_Anon": 8172,
      "Pss_File": 17855,
      "Pss_Shmem": 0
    },
    "verify": {},
    "close": {}
  },
  "final_sample": {
    "VmHWM": 26656,
    "VmRSS": 26656,
    "RssAnon": 8172,
    "RssFile": 18484,
    "RssShmem": 0,
    "rchar": 1228350,
    "wchar": 118,
    "read_bytes": 0,
    "write_bytes": 0,
    "Pss": 26027,
    "Pss_Anon": 8172,
    "Pss_File": 17855,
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

<details><summary>c1707 matched forward window: scalar-1706-4096/seed.json</summary>
```json
{
  "binary": "large-owner-c1706",
  "mode": "seed",
  "n": 4096,
  "utc": "2026-12-03T19:52:27.960292+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 27676,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.079263,
  "cpu_sys": 0.004252,
  "wall_s": 0.23258809400067548,
  "events": [
    [
      0.002982992000397644,
      "begin",
      "create"
    ],
    [
      0.00825362100113125,
      "end",
      "create"
    ],
    [
      0.008277777000330389,
      "begin",
      "seed"
    ],
    [
      0.12539711200042802,
      "end",
      "seed"
    ],
    [
      0.12540281099973072,
      "begin",
      "steady"
    ],
    [
      0.22576204800134292,
      "end",
      "steady"
    ],
    [
      0.22576606400070887,
      "begin",
      "verify"
    ],
    [
      0.22715242699996452,
      "end",
      "verify"
    ],
    [
      0.22715440000138187,
      "begin",
      "close"
    ],
    [
      0.2299959990014031,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "create": 0.0052706290007336065,
    "seed": 0.11711933500009764,
    "steady": 0.1003592370016122,
    "verify": 0.0013863629992556525,
    "close": 0.0028415990000212332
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
      "VmHWM": 27656,
      "VmRSS": 27656,
      "RssAnon": 8472,
      "RssFile": 19184,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 1227397,
      "read_bytes": 196608,
      "write_bytes": 1490944,
      "Pss": 25839,
      "Pss_Anon": 7284,
      "Pss_File": 18555,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 27656,
      "VmRSS": 27656,
      "RssAnon": 8472,
      "RssFile": 19184,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 1227506,
      "read_bytes": 196608,
      "write_bytes": 1490944,
      "Pss": 27027,
      "Pss_Anon": 8472,
      "Pss_File": 18555,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 27656,
      "VmRSS": 27656,
      "RssAnon": 8472,
      "RssFile": 19184,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 1227397,
      "read_bytes": 196608,
      "write_bytes": 1490944
    },
    "steady": {
      "VmHWM": 27656,
      "VmRSS": 27656,
      "RssAnon": 8472,
      "RssFile": 19184,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 1227506,
      "read_bytes": 196608,
      "write_bytes": 1490944,
      "Pss": 27027,
      "Pss_Anon": 8472,
      "Pss_File": 18555,
      "Pss_Shmem": 0
    },
    "verify": {},
    "close": {}
  },
  "final_sample": {
    "VmHWM": 27656,
    "VmRSS": 27656,
    "RssAnon": 8472,
    "RssFile": 19184,
    "RssShmem": 0,
    "rchar": 10847,
    "wchar": 1227506,
    "read_bytes": 196608,
    "write_bytes": 1490944,
    "Pss": 27027,
    "Pss_Anon": 8472,
    "Pss_File": 18555,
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

<details><summary>c1707 matched forward window: scalar-1707-1000000/reopen.json</summary>
```json
{
  "binary": "large-owner-c1707",
  "mode": "reopen",
  "n": 1000000,
  "utc": "2026-12-03T19:54:50.629031+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 1898596,
  "rss_accounting": "native_wait4",
  "cpu_user": 28.760985,
  "cpu_sys": 2.389095,
  "wall_s": 38.510276089999024,
  "events": [
    [
      0.002764173999821651,
      "begin",
      "reopen"
    ],
    [
      36.13115715999993,
      "end",
      "reopen"
    ],
    [
      36.1311643909994,
      "begin",
      "steady"
    ],
    [
      36.23505763999856,
      "end",
      "steady"
    ],
    [
      36.235062737998305,
      "begin",
      "verify"
    ],
    [
      36.97745655699873,
      "end",
      "verify"
    ],
    [
      36.9774623659996,
      "begin",
      "close"
    ]
  ],
  "phase_s": {
    "reopen": 36.12839298600011,
    "steady": 0.10389324899915664,
    "verify": 0.7423938190004264
  },
  "phase_max": {
    "startup": {
      "VmHWM": 224,
      "VmRSS": 224,
      "RssAnon": 104,
      "RssFile": 120,
      "RssShmem": 0,
      "rchar": 956,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "reopen": {
      "VmHWM": 1766620,
      "VmRSS": 1766620,
      "RssAnon": 1749712,
      "RssFile": 16908,
      "RssShmem": 0,
      "rchar": 293658916,
      "wchar": 19,
      "read_bytes": 270336,
      "write_bytes": 0,
      "Pss": 1765047,
      "Pss_Anon": 1748828,
      "Pss_File": 16219,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 1767592,
      "VmRSS": 1767592,
      "RssAnon": 1749712,
      "RssFile": 17880,
      "RssShmem": 0,
      "rchar": 293658916,
      "wchar": 129,
      "read_bytes": 303104,
      "write_bytes": 0,
      "Pss": 1766963,
      "Pss_Anon": 1749712,
      "Pss_File": 17251,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 1898712,
      "VmRSS": 1898712,
      "RssAnon": 1880212,
      "RssFile": 18500,
      "RssShmem": 0,
      "rchar": 293658916,
      "wchar": 239,
      "read_bytes": 303104,
      "write_bytes": 0,
      "Pss": 1898083,
      "Pss_Anon": 1880212,
      "Pss_File": 17871,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 1898596,
      "VmRSS": 1875400,
      "RssAnon": 1856772,
      "RssFile": 18628,
      "RssShmem": 0,
      "rchar": 293658916,
      "wchar": 288,
      "read_bytes": 303104,
      "write_bytes": 0,
      "Pss": 1874781,
      "Pss_Anon": 1856772,
      "Pss_File": 18009,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 1766620,
      "VmRSS": 1766620,
      "RssAnon": 1749712,
      "RssFile": 16908,
      "RssShmem": 0,
      "rchar": 293658916,
      "wchar": 19,
      "read_bytes": 270336,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 1767592,
      "VmRSS": 1767592,
      "RssAnon": 1749712,
      "RssFile": 17880,
      "RssShmem": 0,
      "rchar": 293658916,
      "wchar": 129,
      "read_bytes": 303104,
      "write_bytes": 0,
      "Pss": 1766963,
      "Pss_Anon": 1749712,
      "Pss_File": 17251,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 1898712,
      "VmRSS": 1898712,
      "RssAnon": 1880212,
      "RssFile": 18500,
      "RssShmem": 0,
      "rchar": 293658916,
      "wchar": 239,
      "read_bytes": 303104,
      "write_bytes": 0,
      "Pss": 1898083,
      "Pss_Anon": 1880212,
      "Pss_File": 17871,
      "Pss_Shmem": 0
    }
  },
  "final_sample": {
    "VmHWM": 1898596,
    "VmRSS": 1875400,
    "RssAnon": 1856772,
    "RssFile": 18628,
    "RssShmem": 0,
    "rchar": 293658916,
    "wchar": 288,
    "read_bytes": 303104,
    "write_bytes": 0,
    "Pss": 1874781,
    "Pss_Anon": 1856772,
    "Pss_File": 18009,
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

<details><summary>c1707 matched forward window: scalar-1707-1000000/seed.json</summary>
```json
{
  "binary": "large-owner-c1707",
  "mode": "seed",
  "n": 1000000,
  "utc": "2026-12-03T19:53:43.486622+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 1881892,
  "rss_accounting": "native_wait4",
  "cpu_user": 43.658819,
  "cpu_sys": 7.112463,
  "wall_s": 67.14189223999892,
  "events": [
    [
      0.0023488009992433945,
      "begin",
      "create"
    ],
    [
      0.00604296500023338,
      "end",
      "create"
    ],
    [
      0.006045709000318311,
      "begin",
      "seed"
    ],
    [
      64.23410995300037,
      "end",
      "seed"
    ],
    [
      64.23411686399959,
      "begin",
      "steady"
    ],
    [
      64.33451935499943,
      "end",
      "steady"
    ],
    [
      64.3345375329991,
      "begin",
      "verify"
    ],
    [
      64.98286658899997,
      "end",
      "verify"
    ],
    [
      64.98287055499895,
      "begin",
      "close"
    ]
  ],
  "phase_s": {
    "create": 0.0036941640009899857,
    "seed": 64.22806424400005,
    "steady": 0.10040249099984067,
    "verify": 0.6483290560008754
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
      "VmHWM": 1749632,
      "VmRSS": 1749632,
      "RssAnon": 1730780,
      "RssFile": 18852,
      "RssShmem": 0,
      "rchar": 10896,
      "wchar": 293639010,
      "read_bytes": 12288,
      "write_bytes": 357621760,
      "Pss": 1748487,
      "Pss_Anon": 1730264,
      "Pss_File": 18224,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 1749680,
      "VmRSS": 1749680,
      "RssAnon": 1730828,
      "RssFile": 18852,
      "RssShmem": 0,
      "rchar": 10896,
      "wchar": 293658349,
      "read_bytes": 12288,
      "write_bytes": 357646336,
      "Pss": 1749051,
      "Pss_Anon": 1730828,
      "Pss_File": 18223,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 1882016,
      "VmRSS": 1882016,
      "RssAnon": 1863164,
      "RssFile": 18852,
      "RssShmem": 0,
      "rchar": 10896,
      "wchar": 293658459,
      "read_bytes": 12288,
      "write_bytes": 357646336,
      "Pss": 1881387,
      "Pss_Anon": 1863164,
      "Pss_File": 18223,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 1881892,
      "VmRSS": 1858576,
      "RssAnon": 1839724,
      "RssFile": 18852,
      "RssShmem": 0,
      "rchar": 10896,
      "wchar": 293658508,
      "read_bytes": 12288,
      "write_bytes": 357646336,
      "Pss": 1857957,
      "Pss_Anon": 1839724,
      "Pss_File": 18233,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 1749632,
      "VmRSS": 1749632,
      "RssAnon": 1730780,
      "RssFile": 18852,
      "RssShmem": 0,
      "rchar": 10896,
      "wchar": 293639010,
      "read_bytes": 12288,
      "write_bytes": 357621760
    },
    "steady": {
      "VmHWM": 1749680,
      "VmRSS": 1749680,
      "RssAnon": 1730828,
      "RssFile": 18852,
      "RssShmem": 0,
      "rchar": 10896,
      "wchar": 293658349,
      "read_bytes": 12288,
      "write_bytes": 357646336,
      "Pss": 1749051,
      "Pss_Anon": 1730828,
      "Pss_File": 18223,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 1882016,
      "VmRSS": 1882016,
      "RssAnon": 1863164,
      "RssFile": 18852,
      "RssShmem": 0,
      "rchar": 10896,
      "wchar": 293658459,
      "read_bytes": 12288,
      "write_bytes": 357646336,
      "Pss": 1881387,
      "Pss_Anon": 1863164,
      "Pss_File": 18223,
      "Pss_Shmem": 0
    }
  },
  "final_sample": {
    "VmHWM": 1881892,
    "VmRSS": 1858576,
    "RssAnon": 1839724,
    "RssFile": 18852,
    "RssShmem": 0,
    "rchar": 10896,
    "wchar": 293658508,
    "read_bytes": 12288,
    "write_bytes": 357646336,
    "Pss": 1857957,
    "Pss_Anon": 1839724,
    "Pss_File": 18233,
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

<details><summary>c1707 matched forward window: scalar-1707-131072/reopen.json</summary>
```json
{
  "binary": "large-owner-c1707",
  "mode": "reopen",
  "n": 131072,
  "utc": "2026-12-03T19:52:48.995188+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 263212,
  "rss_accounting": "native_wait4",
  "cpu_user": 2.092744,
  "cpu_sys": 0.268249,
  "wall_s": 2.531863398000496,
  "events": [
    [
      0.0022769530005462,
      "begin",
      "reopen"
    ],
    [
      2.17801978100033,
      "end",
      "reopen"
    ],
    [
      2.1780238680003094,
      "begin",
      "steady"
    ],
    [
      2.2916070070004935,
      "end",
      "steady"
    ],
    [
      2.291610772999775,
      "begin",
      "verify"
    ],
    [
      2.371162514000389,
      "end",
      "verify"
    ],
    [
      2.371166450000601,
      "begin",
      "close"
    ],
    [
      2.5204695270003867,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "reopen": 2.175742827999784,
    "steady": 0.11358313900018402,
    "verify": 0.07955174100061413,
    "close": 0.14930307699978584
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
      "VmHWM": 244664,
      "VmRSS": 244664,
      "RssAnon": 227688,
      "RssFile": 16976,
      "RssShmem": 0,
      "rchar": 38512463,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 244147,
      "Pss_Anon": 227796,
      "Pss_File": 16351,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 246380,
      "VmRSS": 246380,
      "RssAnon": 227956,
      "RssFile": 18424,
      "RssShmem": 0,
      "rchar": 38512719,
      "wchar": 229,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 245751,
      "Pss_Anon": 227956,
      "Pss_File": 17795,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 263272,
      "VmRSS": 263272,
      "RssAnon": 244784,
      "RssFile": 18488,
      "RssShmem": 0,
      "rchar": 38512719,
      "wchar": 229,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 257439,
      "Pss_Anon": 239644,
      "Pss_File": 17795,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 263212,
      "VmRSS": 260388,
      "RssAnon": 241708,
      "RssFile": 18680,
      "RssShmem": 0,
      "rchar": 38512719,
      "wchar": 277,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 259759,
      "Pss_Anon": 241708,
      "Pss_File": 18051,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 244664,
      "VmRSS": 244664,
      "RssAnon": 227688,
      "RssFile": 16976,
      "RssShmem": 0,
      "rchar": 38512463,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 244147,
      "Pss_Anon": 227796,
      "Pss_File": 16351,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 246380,
      "VmRSS": 246380,
      "RssAnon": 227956,
      "RssFile": 18424,
      "RssShmem": 0,
      "rchar": 38512719,
      "wchar": 229,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 245751,
      "Pss_Anon": 227956,
      "Pss_File": 17795,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 263272,
      "VmRSS": 263272,
      "RssAnon": 244784,
      "RssFile": 18488,
      "RssShmem": 0,
      "rchar": 38512719,
      "wchar": 229,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "close": {
      "VmHWM": 263212,
      "VmRSS": 260388,
      "RssAnon": 241708,
      "RssFile": 18680,
      "RssShmem": 0,
      "rchar": 38512719,
      "wchar": 277,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 259759,
      "Pss_Anon": 241708,
      "Pss_File": 18051,
      "Pss_Shmem": 0
    }
  },
  "final_sample": {
    "VmHWM": 263212,
    "VmRSS": 260388,
    "RssAnon": 241708,
    "RssFile": 18680,
    "RssShmem": 0,
    "rchar": 38512719,
    "wchar": 277,
    "read_bytes": 0,
    "write_bytes": 0,
    "Pss": 259759,
    "Pss_Anon": 241708,
    "Pss_File": 18051,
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

<details><summary>c1707 matched forward window: scalar-1707-131072/seed.json</summary>
```json
{
  "binary": "large-owner-c1707",
  "mode": "seed",
  "n": 131072,
  "utc": "2026-12-03T19:52:43.103569+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 261696,
  "rss_accounting": "native_wait4",
  "cpu_user": 4.052924,
  "cpu_sys": 0.364384,
  "wall_s": 5.891038689000197,
  "events": [
    [
      0.0026506449994485592,
      "begin",
      "create"
    ],
    [
      0.006852922999314615,
      "end",
      "create"
    ],
    [
      0.006856517999040079,
      "begin",
      "seed"
    ],
    [
      5.525633102999564,
      "end",
      "seed"
    ],
    [
      5.525638851000622,
      "begin",
      "steady"
    ],
    [
      5.62597383100001,
      "end",
      "steady"
    ],
    [
      5.625978357998974,
      "begin",
      "verify"
    ],
    [
      5.656440345999727,
      "end",
      "verify"
    ],
    [
      5.656445184000404,
      "begin",
      "close"
    ],
    [
      5.8786336640005175,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "create": 0.004202277999866055,
    "seed": 5.5187765850005235,
    "steady": 0.10033497999938845,
    "verify": 0.03046198800075217,
    "close": 0.2221884800001135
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
      "VmHWM": 244480,
      "VmRSS": 244480,
      "RssAnon": 225792,
      "RssFile": 18688,
      "RssShmem": 0,
      "rchar": 10896,
      "wchar": 38474058,
      "read_bytes": 0,
      "write_bytes": 46854144,
      "Pss": 242651,
      "Pss_Anon": 224592,
      "Pss_File": 18059,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 244872,
      "VmRSS": 244872,
      "RssAnon": 226120,
      "RssFile": 18752,
      "RssShmem": 0,
      "rchar": 10896,
      "wchar": 38511874,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 244243,
      "Pss_Anon": 226120,
      "Pss_File": 18123,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 259096,
      "VmRSS": 259096,
      "RssAnon": 240344,
      "RssFile": 18752,
      "RssShmem": 0,
      "rchar": 10896,
      "wchar": 38511979,
      "read_bytes": 0,
      "write_bytes": 46903296
    },
    "close": {
      "VmHWM": 261696,
      "VmRSS": 258700,
      "RssAnon": 239948,
      "RssFile": 18752,
      "RssShmem": 0,
      "rchar": 10896,
      "wchar": 38512027,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 258071,
      "Pss_Anon": 239948,
      "Pss_File": 18123,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 244480,
      "VmRSS": 244480,
      "RssAnon": 225792,
      "RssFile": 18688,
      "RssShmem": 0,
      "rchar": 10896,
      "wchar": 38474058,
      "read_bytes": 0,
      "write_bytes": 46854144
    },
    "steady": {
      "VmHWM": 244872,
      "VmRSS": 244872,
      "RssAnon": 226120,
      "RssFile": 18752,
      "RssShmem": 0,
      "rchar": 10896,
      "wchar": 38511874,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 244243,
      "Pss_Anon": 226120,
      "Pss_File": 18123,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 259096,
      "VmRSS": 259096,
      "RssAnon": 240344,
      "RssFile": 18752,
      "RssShmem": 0,
      "rchar": 10896,
      "wchar": 38511979,
      "read_bytes": 0,
      "write_bytes": 46903296
    },
    "close": {
      "VmHWM": 261696,
      "VmRSS": 258700,
      "RssAnon": 239948,
      "RssFile": 18752,
      "RssShmem": 0,
      "rchar": 10896,
      "wchar": 38512027,
      "read_bytes": 0,
      "write_bytes": 46903296
    }
  },
  "final_sample": {
    "VmHWM": 261696,
    "VmRSS": 258700,
    "RssAnon": 239948,
    "RssFile": 18752,
    "RssShmem": 0,
    "rchar": 10896,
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

<details><summary>c1707 matched forward window: scalar-1707-131072-repeat/reopen.json</summary>
```json
{
  "binary": "large-owner-c1707",
  "mode": "reopen",
  "n": 131072,
  "utc": "2026-12-03T19:53:01.449170+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 263212,
  "rss_accounting": "native_wait4",
  "cpu_user": 2.048618,
  "cpu_sys": 0.170458,
  "wall_s": 2.3900166919993353,
  "events": [
    [
      0.0021035879999544704,
      "begin",
      "reopen"
    ],
    [
      2.0715268089988967,
      "end",
      "reopen"
    ],
    [
      2.071533358999659,
      "begin",
      "steady"
    ],
    [
      2.17199560500012,
      "end",
      "steady"
    ],
    [
      2.1720000709992746,
      "begin",
      "verify"
    ],
    [
      2.240362701999402,
      "end",
      "verify"
    ],
    [
      2.240367308999339,
      "begin",
      "close"
    ],
    [
      2.3791388859990548,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "reopen": 2.0694232209989423,
    "steady": 0.10046224600046116,
    "verify": 0.0683626310001273,
    "close": 0.13877157699971576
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
      "VmHWM": 244512,
      "VmRSS": 244512,
      "RssAnon": 227536,
      "RssFile": 16976,
      "RssShmem": 0,
      "rchar": 38512463,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 241727,
      "Pss_Anon": 225376,
      "Pss_File": 16351,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 245984,
      "VmRSS": 245984,
      "RssAnon": 227944,
      "RssFile": 18040,
      "RssShmem": 0,
      "rchar": 38512719,
      "wchar": 124,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 245355,
      "Pss_Anon": 227944,
      "Pss_File": 17411,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 263264,
      "VmRSS": 263264,
      "RssAnon": 244776,
      "RssFile": 18488,
      "RssShmem": 0,
      "rchar": 38512719,
      "wchar": 229,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 260315,
      "Pss_Anon": 242520,
      "Pss_File": 17795,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 263212,
      "VmRSS": 260380,
      "RssAnon": 241700,
      "RssFile": 18680,
      "RssShmem": 0,
      "rchar": 38512719,
      "wchar": 277,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 259751,
      "Pss_Anon": 241700,
      "Pss_File": 18051,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 244512,
      "VmRSS": 244512,
      "RssAnon": 227536,
      "RssFile": 16976,
      "RssShmem": 0,
      "rchar": 38512463,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 245984,
      "VmRSS": 245984,
      "RssAnon": 227944,
      "RssFile": 18040,
      "RssShmem": 0,
      "rchar": 38512719,
      "wchar": 124,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 245355,
      "Pss_Anon": 227944,
      "Pss_File": 17411,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 263264,
      "VmRSS": 263264,
      "RssAnon": 244776,
      "RssFile": 18488,
      "RssShmem": 0,
      "rchar": 38512719,
      "wchar": 229,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "close": {
      "VmHWM": 263212,
      "VmRSS": 260380,
      "RssAnon": 241700,
      "RssFile": 18680,
      "RssShmem": 0,
      "rchar": 38512719,
      "wchar": 277,
      "read_bytes": 0,
      "write_bytes": 0
    }
  },
  "final_sample": {
    "VmHWM": 263212,
    "VmRSS": 260380,
    "RssAnon": 241700,
    "RssFile": 18680,
    "RssShmem": 0,
    "rchar": 38512719,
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

<details><summary>c1707 matched forward window: scalar-1707-131072-repeat/seed.json</summary>
```json
{
  "binary": "large-owner-c1707",
  "mode": "seed",
  "n": 131072,
  "utc": "2026-12-03T19:52:55.150957+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 261796,
  "rss_accounting": "native_wait4",
  "cpu_user": 4.19887,
  "cpu_sys": 0.668639,
  "wall_s": 6.2976572749994375,
  "events": [
    [
      0.0025033840011019493,
      "begin",
      "create"
    ],
    [
      0.007014095999693382,
      "end",
      "create"
    ],
    [
      0.007017941999947652,
      "begin",
      "seed"
    ],
    [
      5.922797053000977,
      "end",
      "seed"
    ],
    [
      5.922804734000238,
      "begin",
      "steady"
    ],
    [
      6.02317986900016,
      "end",
      "steady"
    ],
    [
      6.023184756000774,
      "begin",
      "verify"
    ],
    [
      6.095040559001063,
      "end",
      "verify"
    ],
    [
      6.095046227999774,
      "begin",
      "close"
    ],
    [
      6.2870217180006875,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "create": 0.004510711998591432,
    "seed": 5.915779111001029,
    "steady": 0.10037513499992201,
    "verify": 0.0718558030002896,
    "close": 0.19197549000091385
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
      "VmHWM": 244728,
      "VmRSS": 244728,
      "RssAnon": 225876,
      "RssFile": 18852,
      "RssShmem": 0,
      "rchar": 10896,
      "wchar": 38474172,
      "read_bytes": 0,
      "write_bytes": 46858240,
      "Pss": 243695,
      "Pss_Anon": 225472,
      "Pss_File": 18223,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 244960,
      "VmRSS": 244960,
      "RssAnon": 226108,
      "RssFile": 18852,
      "RssShmem": 0,
      "rchar": 10896,
      "wchar": 38511874,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 244331,
      "Pss_Anon": 226108,
      "Pss_File": 18223,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 261864,
      "VmRSS": 261864,
      "RssAnon": 243012,
      "RssFile": 18852,
      "RssShmem": 0,
      "rchar": 10896,
      "wchar": 38511979,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 258339,
      "Pss_Anon": 240116,
      "Pss_File": 18223,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 261796,
      "VmRSS": 258788,
      "RssAnon": 239936,
      "RssFile": 18852,
      "RssShmem": 0,
      "rchar": 10896,
      "wchar": 38512027,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 258159,
      "Pss_Anon": 239936,
      "Pss_File": 18223,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 244728,
      "VmRSS": 244728,
      "RssAnon": 225876,
      "RssFile": 18852,
      "RssShmem": 0,
      "rchar": 10896,
      "wchar": 38474172,
      "read_bytes": 0,
      "write_bytes": 46858240
    },
    "steady": {
      "VmHWM": 244960,
      "VmRSS": 244960,
      "RssAnon": 226108,
      "RssFile": 18852,
      "RssShmem": 0,
      "rchar": 10896,
      "wchar": 38511874,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 244331,
      "Pss_Anon": 226108,
      "Pss_File": 18223,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 261864,
      "VmRSS": 261864,
      "RssAnon": 243012,
      "RssFile": 18852,
      "RssShmem": 0,
      "rchar": 10896,
      "wchar": 38511979,
      "read_bytes": 0,
      "write_bytes": 46903296
    },
    "close": {
      "VmHWM": 261796,
      "VmRSS": 258788,
      "RssAnon": 239936,
      "RssFile": 18852,
      "RssShmem": 0,
      "rchar": 10896,
      "wchar": 38512027,
      "read_bytes": 0,
      "write_bytes": 46903296
    }
  },
  "final_sample": {
    "VmHWM": 261796,
    "VmRSS": 258788,
    "RssAnon": 239936,
    "RssFile": 18852,
    "RssShmem": 0,
    "rchar": 10896,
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

<details><summary>c1707 matched forward window: scalar-1707-32768/reopen.json</summary>
```json
{
  "binary": "large-owner-c1707",
  "mode": "reopen",
  "n": 32768,
  "utc": "2026-12-03T19:52:31.173673+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 79720,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.308151,
  "cpu_sys": 0.033895,
  "wall_s": 0.44572928100024,
  "events": [
    [
      0.00242065000020375,
      "begin",
      "reopen"
    ],
    [
      0.30026876000010816,
      "end",
      "reopen"
    ],
    [
      0.3002736879989243,
      "begin",
      "steady"
    ],
    [
      0.4005866289990081,
      "end",
      "steady"
    ],
    [
      0.4005907049995585,
      "begin",
      "verify"
    ],
    [
      0.41190146099870617,
      "end",
      "verify"
    ],
    [
      0.4119041350004409,
      "begin",
      "close"
    ],
    [
      0.44186310899931414,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "reopen": 0.2978481099999044,
    "steady": 0.10031294100008381,
    "verify": 0.01131075599914766,
    "close": 0.029958973998873262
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
      "VmHWM": 73844,
      "VmRSS": 73844,
      "RssAnon": 57060,
      "RssFile": 16784,
      "RssShmem": 0,
      "rchar": 9647183,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 69987,
      "Pss_Anon": 53828,
      "Pss_File": 16159,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 75228,
      "VmRSS": 75228,
      "RssAnon": 57460,
      "RssFile": 17768,
      "RssShmem": 0,
      "rchar": 9647439,
      "wchar": 121,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 74599,
      "Pss_Anon": 57460,
      "Pss_File": 17139,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 79792,
      "VmRSS": 79792,
      "RssAnon": 61448,
      "RssFile": 18344,
      "RssShmem": 0,
      "rchar": 9647439,
      "wchar": 223,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "close": {
      "VmHWM": 79720,
      "VmRSS": 79084,
      "RssAnon": 60676,
      "RssFile": 18408,
      "RssShmem": 0,
      "rchar": 9647439,
      "wchar": 270,
      "read_bytes": 0,
      "write_bytes": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 73844,
      "VmRSS": 73844,
      "RssAnon": 57060,
      "RssFile": 16784,
      "RssShmem": 0,
      "rchar": 9647183,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 75228,
      "VmRSS": 75228,
      "RssAnon": 57460,
      "RssFile": 17768,
      "RssShmem": 0,
      "rchar": 9647439,
      "wchar": 121,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 74599,
      "Pss_Anon": 57460,
      "Pss_File": 17139,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 79792,
      "VmRSS": 79792,
      "RssAnon": 61448,
      "RssFile": 18344,
      "RssShmem": 0,
      "rchar": 9647439,
      "wchar": 223,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "close": {
      "VmHWM": 79720,
      "VmRSS": 79084,
      "RssAnon": 60676,
      "RssFile": 18408,
      "RssShmem": 0,
      "rchar": 9647439,
      "wchar": 270,
      "read_bytes": 0,
      "write_bytes": 0
    }
  },
  "final_sample": {
    "VmHWM": 79720,
    "VmRSS": 79084,
    "RssAnon": 60676,
    "RssFile": 18408,
    "RssShmem": 0,
    "rchar": 9647439,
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

<details><summary>c1707 matched forward window: scalar-1707-32768/seed.json</summary>
```json
{
  "binary": "large-owner-c1707",
  "mode": "seed",
  "n": 32768,
  "utc": "2026-12-03T19:52:29.591353+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 79688,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.841289,
  "cpu_sys": 0.187081,
  "wall_s": 1.5816730250007822,
  "events": [
    [
      0.0022985129999142373,
      "begin",
      "create"
    ],
    [
      0.006087096000555903,
      "end",
      "create"
    ],
    [
      0.006090851000408293,
      "begin",
      "seed"
    ],
    [
      1.423537758000748,
      "end",
      "seed"
    ],
    [
      1.423543005999818,
      "begin",
      "steady"
    ],
    [
      1.5238716160001786,
      "end",
      "steady"
    ],
    [
      1.523876563000158,
      "begin",
      "verify"
    ],
    [
      1.539824770999985,
      "end",
      "verify"
    ],
    [
      1.5398289679997106,
      "begin",
      "close"
    ],
    [
      1.5785521329999028,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "create": 0.0037885830006416654,
    "seed": 1.4174469070003397,
    "steady": 0.10032861000036064,
    "verify": 0.01594820799982699,
    "close": 0.03872316500019224
  },
  "phase_max": {
    "startup": {
      "VmHWM": 192,
      "VmRSS": 192,
      "RssAnon": 100,
      "RssFile": 92,
      "RssShmem": 0,
      "rchar": 956,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "seed": {
      "VmHWM": 75780,
      "VmRSS": 75780,
      "RssAnon": 56956,
      "RssFile": 18824,
      "RssShmem": 0,
      "rchar": 10896,
      "wchar": 9646344,
      "read_bytes": 0,
      "write_bytes": 11743232,
      "Pss": 75151,
      "Pss_Anon": 56956,
      "Pss_File": 18195,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 75960,
      "VmRSS": 75960,
      "RssAnon": 57072,
      "RssFile": 18888,
      "RssShmem": 0,
      "rchar": 10896,
      "wchar": 9646550,
      "read_bytes": 0,
      "write_bytes": 11747328,
      "Pss": 75331,
      "Pss_Anon": 57072,
      "Pss_File": 18259,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 79008,
      "VmRSS": 79008,
      "RssAnon": 60056,
      "RssFile": 18952,
      "RssShmem": 0,
      "rchar": 10896,
      "wchar": 9646652,
      "read_bytes": 0,
      "write_bytes": 11747328
    },
    "close": {
      "VmHWM": 79688,
      "VmRSS": 79160,
      "RssAnon": 60144,
      "RssFile": 19016,
      "RssShmem": 0,
      "rchar": 10896,
      "wchar": 9646699,
      "read_bytes": 0,
      "write_bytes": 11747328,
      "Pss": 78531,
      "Pss_Anon": 60144,
      "Pss_File": 18387,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 75780,
      "VmRSS": 75780,
      "RssAnon": 56956,
      "RssFile": 18824,
      "RssShmem": 0,
      "rchar": 10896,
      "wchar": 9646344,
      "read_bytes": 0,
      "write_bytes": 11743232
    },
    "steady": {
      "VmHWM": 75960,
      "VmRSS": 75960,
      "RssAnon": 57072,
      "RssFile": 18888,
      "RssShmem": 0,
      "rchar": 10896,
      "wchar": 9646550,
      "read_bytes": 0,
      "write_bytes": 11747328,
      "Pss": 75331,
      "Pss_Anon": 57072,
      "Pss_File": 18259,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 79008,
      "VmRSS": 79008,
      "RssAnon": 60056,
      "RssFile": 18952,
      "RssShmem": 0,
      "rchar": 10896,
      "wchar": 9646652,
      "read_bytes": 0,
      "write_bytes": 11747328
    },
    "close": {
      "VmHWM": 79688,
      "VmRSS": 79160,
      "RssAnon": 60144,
      "RssFile": 19016,
      "RssShmem": 0,
      "rchar": 10896,
      "wchar": 9646699,
      "read_bytes": 0,
      "write_bytes": 11747328,
      "Pss": 78531,
      "Pss_Anon": 60144,
      "Pss_File": 18387,
      "Pss_Shmem": 0
    }
  },
  "final_sample": {
    "VmHWM": 79688,
    "VmRSS": 79160,
    "RssAnon": 60144,
    "RssFile": 19016,
    "RssShmem": 0,
    "rchar": 10896,
    "wchar": 9646699,
    "read_bytes": 0,
    "write_bytes": 11747328,
    "Pss": 78531,
    "Pss_Anon": 60144,
    "Pss_File": 18387,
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

<details><summary>c1707 matched forward window: scalar-1707-4096/reopen.json</summary>
```json
{
  "binary": "large-owner-c1707",
  "mode": "reopen",
  "n": 4096,
  "utc": "2026-12-03T19:52:28.559081+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 26828,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.030977,
  "cpu_sys": 0.003839,
  "wall_s": 0.13655512800141878,
  "events": [
    [
      0.0024631660016893875,
      "begin",
      "reopen"
    ],
    [
      0.0311609110012796,
      "end",
      "reopen"
    ],
    [
      0.031166549000772648,
      "begin",
      "steady"
    ],
    [
      0.13142125400008808,
      "end",
      "steady"
    ],
    [
      0.13142496000000392,
      "begin",
      "verify"
    ],
    [
      0.13244607400156383,
      "end",
      "verify"
    ],
    [
      0.13244847800160642,
      "begin",
      "close"
    ],
    [
      0.13523870000062743,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "reopen": 0.028697744999590213,
    "steady": 0.10025470499931544,
    "verify": 0.0010211140015599085,
    "close": 0.002790221999021014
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
      "VmHWM": 23580,
      "VmRSS": 23580,
      "RssAnon": 6412,
      "RssFile": 17168,
      "RssShmem": 0,
      "rchar": 1228143,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 26020,
      "VmRSS": 26020,
      "RssAnon": 7896,
      "RssFile": 18124,
      "RssShmem": 0,
      "rchar": 1228399,
      "wchar": 118,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 25391,
      "Pss_Anon": 7896,
      "Pss_File": 17495,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 23580,
      "VmRSS": 23580,
      "RssAnon": 6412,
      "RssFile": 17168,
      "RssShmem": 0,
      "rchar": 1228143,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 26020,
      "VmRSS": 26020,
      "RssAnon": 7896,
      "RssFile": 18124,
      "RssShmem": 0,
      "rchar": 1228399,
      "wchar": 118,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 25391,
      "Pss_Anon": 7896,
      "Pss_File": 17495,
      "Pss_Shmem": 0
    },
    "verify": {},
    "close": {}
  },
  "final_sample": {
    "VmHWM": 26020,
    "VmRSS": 26020,
    "RssAnon": 7896,
    "RssFile": 18124,
    "RssShmem": 0,
    "rchar": 1228399,
    "wchar": 118,
    "read_bytes": 0,
    "write_bytes": 0,
    "Pss": 25391,
    "Pss_Anon": 7896,
    "Pss_File": 17495,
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

<details><summary>c1707 matched forward window: scalar-1707-4096/seed.json</summary>
```json
{
  "binary": "large-owner-c1707",
  "mode": "seed",
  "n": 4096,
  "utc": "2026-12-03T19:52:28.333345+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 27028,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.062033,
  "cpu_sys": 0.018253,
  "wall_s": 0.2253471050007647,
  "events": [
    [
      0.002345544000490918,
      "begin",
      "create"
    ],
    [
      0.006303530999502982,
      "end",
      "create"
    ],
    [
      0.006306416000370518,
      "begin",
      "seed"
    ],
    [
      0.1194324450007116,
      "end",
      "seed"
    ],
    [
      0.11944029699952807,
      "begin",
      "steady"
    ],
    [
      0.21974400600083754,
      "end",
      "steady"
    ],
    [
      0.21974902399961138,
      "begin",
      "verify"
    ],
    [
      0.22106636299940874,
      "end",
      "verify"
    ],
    [
      0.22106990800057247,
      "begin",
      "close"
    ],
    [
      0.22371726600067632,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "create": 0.003957986999012064,
    "seed": 0.11312602900034108,
    "steady": 0.10030370900130947,
    "verify": 0.0013173389997973572,
    "close": 0.00264735800010385
  },
  "phase_max": {
    "startup": {
      "VmHWM": 116,
      "VmRSS": 116,
      "RssAnon": 100,
      "RssFile": 16,
      "RssShmem": 0,
      "rchar": 0,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "seed": {
      "VmHWM": 26288,
      "VmRSS": 26288,
      "RssAnon": 7516,
      "RssFile": 18772,
      "RssShmem": 0,
      "rchar": 10896,
      "wchar": 1152134,
      "read_bytes": 0,
      "write_bytes": 1396736,
      "Pss": 25747,
      "Pss_Anon": 7604,
      "Pss_File": 18143,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 26928,
      "VmRSS": 26928,
      "RssAnon": 8092,
      "RssFile": 18836,
      "RssShmem": 0,
      "rchar": 10896,
      "wchar": 1227506,
      "read_bytes": 0,
      "write_bytes": 1490944,
      "Pss": 26299,
      "Pss_Anon": 8092,
      "Pss_File": 18207,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 26288,
      "VmRSS": 26288,
      "RssAnon": 7516,
      "RssFile": 18772,
      "RssShmem": 0,
      "rchar": 10896,
      "wchar": 1152134,
      "read_bytes": 0,
      "write_bytes": 1396736,
      "Pss": 25747,
      "Pss_Anon": 7604,
      "Pss_File": 18143,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 26928,
      "VmRSS": 26928,
      "RssAnon": 8092,
      "RssFile": 18836,
      "RssShmem": 0,
      "rchar": 10896,
      "wchar": 1227506,
      "read_bytes": 0,
      "write_bytes": 1490944,
      "Pss": 26299,
      "Pss_Anon": 8092,
      "Pss_File": 18207,
      "Pss_Shmem": 0
    },
    "verify": {},
    "close": {}
  },
  "final_sample": {
    "VmHWM": 26928,
    "VmRSS": 26928,
    "RssAnon": 8092,
    "RssFile": 18836,
    "RssShmem": 0,
    "rchar": 10896,
    "wchar": 1227506,
    "read_bytes": 0,
    "write_bytes": 1490944,
    "Pss": 26299,
    "Pss_Anon": 8092,
    "Pss_File": 18207,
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

<details><summary>c1707 matched forward window: scalar-sqlite-1000000/reopen.json</summary>
```json
{
  "binary": "large-sqlite",
  "mode": "reopen",
  "n": 1000000,
  "utc": "2026-12-03T19:53:43.241233+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 4736,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.063966,
  "cpu_sys": 0.079613,
  "wall_s": 0.24501391800004058,
  "events": [
    [
      0.0020915799996146234,
      "begin",
      "reopen"
    ],
    [
      0.13570156399873667,
      "end",
      "reopen"
    ],
    [
      0.13570670199987944,
      "begin",
      "steady"
    ],
    [
      0.23591462799959118,
      "end",
      "steady"
    ],
    [
      0.23591903499982436,
      "begin",
      "verify"
    ],
    [
      0.24428368999906525,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "reopen": 0.13360998399912205,
    "steady": 0.10020792599971173,
    "verify": 0.008364654999240884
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
    "reopen": {
      "VmHWM": 2412,
      "VmRSS": 2412,
      "RssAnon": 272,
      "RssFile": 2140,
      "RssShmem": 0,
      "rchar": 439189704,
      "wchar": 235,
      "read_bytes": 0,
      "write_bytes": 880640,
      "Pss": 1574,
      "Pss_Anon": 272,
      "Pss_File": 1302,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 2876,
      "VmRSS": 2876,
      "RssAnon": 360,
      "RssFile": 2516,
      "RssShmem": 0,
      "rchar": 476833904,
      "wchar": 287,
      "read_bytes": 0,
      "write_bytes": 946176,
      "Pss": 2190,
      "Pss_Anon": 360,
      "Pss_File": 1830,
      "Pss_Shmem": 0
    },
    "between": {
      "VmHWM": 4736,
      "VmRSS": 4032,
      "RssAnon": 2316,
      "RssFile": 1716,
      "RssShmem": 0,
      "rchar": 486824048,
      "wchar": 502,
      "read_bytes": 0,
      "write_bytes": 946176
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 2412,
      "VmRSS": 2412,
      "RssAnon": 272,
      "RssFile": 2140,
      "RssShmem": 0,
      "rchar": 439189704,
      "wchar": 235,
      "read_bytes": 0,
      "write_bytes": 880640
    },
    "steady": {
      "VmHWM": 2876,
      "VmRSS": 2876,
      "RssAnon": 360,
      "RssFile": 2516,
      "RssShmem": 0,
      "rchar": 476833904,
      "wchar": 287,
      "read_bytes": 0,
      "write_bytes": 946176,
      "Pss": 2190,
      "Pss_Anon": 360,
      "Pss_File": 1830,
      "Pss_Shmem": 0
    },
    "verify": {}
  },
  "final_sample": {
    "VmHWM": 4736,
    "VmRSS": 4032,
    "RssAnon": 2316,
    "RssFile": 1716,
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

<details><summary>c1707 matched forward window: scalar-sqlite-1000000/seed.json</summary>
```json
{
  "binary": "large-sqlite",
  "mode": "seed",
  "n": 1000000,
  "utc": "2026-12-03T19:53:29.962183+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 5248,
  "rss_accounting": "native_wait4",
  "cpu_user": 6.007065,
  "cpu_sys": 1.557091,
  "wall_s": 13.278590828000233,
  "events": [
    [
      0.002894442000979325,
      "begin",
      "create"
    ],
    [
      0.009603715001503588,
      "end",
      "create"
    ],
    [
      0.009607470001355978,
      "begin",
      "seed"
    ],
    [
      13.170044796001093,
      "end",
      "seed"
    ],
    [
      13.170049293001284,
      "begin",
      "steady"
    ],
    [
      13.270264680000764,
      "end",
      "steady"
    ],
    [
      13.270268405000024,
      "begin",
      "verify"
    ],
    [
      13.277686518000337,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "create": 0.006709273000524263,
    "seed": 13.160437325999737,
    "steady": 0.10021538699947996,
    "verify": 0.007418113000312587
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
      "VmHWM": 5300,
      "VmRSS": 5300,
      "RssAnon": 2704,
      "RssFile": 2596,
      "RssShmem": 0,
      "rchar": 145136,
      "wchar": 644780261,
      "read_bytes": 0,
      "write_bytes": 509509632,
      "Pss": 4610,
      "Pss_Anon": 2704,
      "Pss_File": 1906,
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
      "Pss": 4610,
      "Pss_Anon": 2704,
      "Pss_File": 1906,
      "Pss_Shmem": 0
    },
    "between": {
      "VmHWM": 5248,
      "VmRSS": 4724,
      "RssAnon": 2704,
      "RssFile": 2020,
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
      "wchar": 644780261,
      "read_bytes": 0,
      "write_bytes": 509509632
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
      "Pss": 4610,
      "Pss_Anon": 2704,
      "Pss_File": 1906,
      "Pss_Shmem": 0
    },
    "verify": {}
  },
  "final_sample": {
    "VmHWM": 5248,
    "VmRSS": 4724,
    "RssAnon": 2704,
    "RssFile": 2020,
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

<details><summary>c1707 matched forward window: scalar-sqlite-131072/reopen.json</summary>
```json
{
  "binary": "large-sqlite",
  "mode": "reopen",
  "n": 131072,
  "utc": "2026-12-03T19:52:53.202487+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 3200,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.007152,
  "cpu_sys": 0.014354,
  "wall_s": 0.12303672900088714,
  "events": [
    [
      0.0024101489998429315,
      "begin",
      "reopen"
    ],
    [
      0.020969549001165433,
      "end",
      "reopen"
    ],
    [
      0.020974016000764095,
      "begin",
      "steady"
    ],
    [
      0.1211571180010651,
      "end",
      "steady"
    ],
    [
      0.12116157499986002,
      "begin",
      "verify"
    ],
    [
      0.1224599320012203,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "reopen": 0.0185594000013225,
    "steady": 0.100183102000301,
    "verify": 0.001298357001360273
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
    "reopen": {
      "VmHWM": 1640,
      "VmRSS": 1640,
      "RssAnon": 268,
      "RssFile": 1372,
      "RssShmem": 0,
      "rchar": 33991824,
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
      "Pss": 1350,
      "Pss_Anon": 320,
      "Pss_File": 1030,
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
      "rchar": 33991824,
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
      "Pss": 1350,
      "Pss_Anon": 320,
      "Pss_File": 1030,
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
    "Pss": 1350,
    "Pss_Anon": 320,
    "Pss_File": 1030,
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

<details><summary>c1707 matched forward window: scalar-sqlite-131072/seed.json</summary>
```json
{
  "binary": "large-sqlite",
  "mode": "seed",
  "n": 131072,
  "utc": "2026-12-03T19:52:51.531375+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 4480,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.776872,
  "cpu_sys": 0.074145,
  "wall_s": 1.6707933790003153,
  "events": [
    [
      0.0023252060000231722,
      "begin",
      "create"
    ],
    [
      0.009420194000995252,
      "end",
      "create"
    ],
    [
      0.009423618999790051,
      "begin",
      "seed"
    ],
    [
      1.568941834000725,
      "end",
      "seed"
    ],
    [
      1.568946371000493,
      "begin",
      "steady"
    ],
    [
      1.6691568690002896,
      "end",
      "steady"
    ],
    [
      1.6691610750003747,
      "begin",
      "verify"
    ],
    [
      1.6700900320010987,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "create": 0.00709498800097208,
    "seed": 1.559518215000935,
    "steady": 0.10021049799979664,
    "verify": 0.00092895700072404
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
      "wchar": 62179117,
      "read_bytes": 0,
      "write_bytes": 65572864,
      "Pss": 3794,
      "Pss_Anon": 2688,
      "Pss_File": 1106,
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
      "Pss": 3794,
      "Pss_Anon": 2688,
      "Pss_File": 1106,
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
      "wchar": 62179117,
      "read_bytes": 0,
      "write_bytes": 65572864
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
      "Pss": 3794,
      "Pss_Anon": 2688,
      "Pss_File": 1106,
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
    "Pss": 3794,
    "Pss_Anon": 2688,
    "Pss_File": 1106,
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

<details><summary>c1707 matched forward window: scalar-sqlite-131072-repeat/reopen.json</summary>
```json
{
  "binary": "large-sqlite",
  "mode": "reopen",
  "n": 131072,
  "utc": "2026-12-03T19:52:55.018886+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 3200,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.011464,
  "cpu_sys": 0.011628,
  "wall_s": 0.12474016399937682,
  "events": [
    [
      0.002316162001079647,
      "begin",
      "reopen"
    ],
    [
      0.022457946000940865,
      "end",
      "reopen"
    ],
    [
      0.02246354499948211,
      "begin",
      "steady"
    ],
    [
      0.12262534399997094,
      "end",
      "steady"
    ],
    [
      0.12262991100033105,
      "begin",
      "verify"
    ],
    [
      0.12416621100055636,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "reopen": 0.020141783999861218,
    "steady": 0.10016179900048883,
    "verify": 0.0015363000002253102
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
      "VmHWM": 1608,
      "VmRSS": 1608,
      "RssAnon": 268,
      "RssFile": 1340,
      "RssShmem": 0,
      "rchar": 32232584,
      "wchar": 35,
      "read_bytes": 0,
      "write_bytes": 61440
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
      "Pss": 1350,
      "Pss_Anon": 320,
      "Pss_File": 1030,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 1608,
      "VmRSS": 1608,
      "RssAnon": 268,
      "RssFile": 1340,
      "RssShmem": 0,
      "rchar": 32232584,
      "wchar": 35,
      "read_bytes": 0,
      "write_bytes": 61440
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
      "Pss": 1350,
      "Pss_Anon": 320,
      "Pss_File": 1030,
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
    "Pss": 1350,
    "Pss_Anon": 320,
    "Pss_File": 1030,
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

<details><summary>c1707 matched forward window: scalar-sqlite-131072-repeat/seed.json</summary>
```json
{
  "binary": "large-sqlite",
  "mode": "seed",
  "n": 131072,
  "utc": "2026-12-03T19:52:53.331806+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 4480,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.76547,
  "cpu_sys": 0.180393,
  "wall_s": 1.686712089998764,
  "events": [
    [
      0.0020952609993400984,
      "begin",
      "create"
    ],
    [
      0.008500631000060821,
      "end",
      "create"
    ],
    [
      0.008504336999976658,
      "begin",
      "seed"
    ],
    [
      1.5849704739994195,
      "end",
      "seed"
    ],
    [
      1.5849749909993989,
      "begin",
      "steady"
    ],
    [
      1.685156781999467,
      "end",
      "steady"
    ],
    [
      1.685160276998431,
      "begin",
      "verify"
    ],
    [
      1.686014040998998,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "create": 0.006405370000720723,
    "seed": 1.5764661369994428,
    "steady": 0.10018179100006819,
    "verify": 0.0008537640005670255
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
      "wchar": 62055517,
      "read_bytes": 0,
      "write_bytes": 65437696,
      "Pss": 3794,
      "Pss_Anon": 2688,
      "Pss_File": 1106,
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
      "Pss": 3794,
      "Pss_Anon": 2688,
      "Pss_File": 1106,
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
      "read_bytes": 0,
      "write_bytes": 65437696,
      "Pss": 3794,
      "Pss_Anon": 2688,
      "Pss_File": 1106,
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
      "Pss": 3794,
      "Pss_Anon": 2688,
      "Pss_File": 1106,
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
    "Pss": 3794,
    "Pss_Anon": 2688,
    "Pss_File": 1106,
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

<details><summary>c1707 matched forward window: scalar-sqlite-32768/reopen.json</summary>
```json
{
  "binary": "large-sqlite",
  "mode": "reopen",
  "n": 32768,
  "utc": "2026-12-03T19:52:29.480804+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 2048,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.003686,
  "cpu_sys": 0.003686,
  "wall_s": 0.10876413099867932,
  "events": [
    [
      0.002042578998953104,
      "begin",
      "reopen"
    ],
    [
      0.007596333998662885,
      "end",
      "reopen"
    ],
    [
      0.007600019998790231,
      "begin",
      "steady"
    ],
    [
      0.10778176500025438,
      "end",
      "steady"
    ],
    [
      0.10778663199926086,
      "begin",
      "verify"
    ],
    [
      0.10826127600012114,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "reopen": 0.005553754999709781,
    "steady": 0.10018174500146415,
    "verify": 0.00047464400086028036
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
      "VmHWM": 1944,
      "VmRSS": 1944,
      "RssAnon": 324,
      "RssFile": 1620,
      "RssShmem": 0,
      "rchar": 14792480,
      "wchar": 63,
      "read_bytes": 0,
      "write_bytes": 28672,
      "Pss": 1258,
      "Pss_Anon": 324,
      "Pss_File": 934,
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
      "Pss": 1258,
      "Pss_Anon": 324,
      "Pss_File": 934,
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
    "Pss": 1258,
    "Pss_Anon": 324,
    "Pss_File": 934,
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

<details><summary>c1707 matched forward window: scalar-sqlite-32768/seed.json</summary>
```json
{
  "binary": "large-sqlite",
  "mode": "seed",
  "n": 32768,
  "utc": "2026-12-03T19:52:28.961141+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 4096,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.200529,
  "cpu_sys": 0.020206,
  "wall_s": 0.5193266000005679,
  "events": [
    [
      0.0019903100001101848,
      "begin",
      "create"
    ],
    [
      0.00871999100127141,
      "end",
      "create"
    ],
    [
      0.008723036000446882,
      "begin",
      "seed"
    ],
    [
      0.4182219880003686,
      "end",
      "seed"
    ],
    [
      0.41822705600134213,
      "begin",
      "steady"
    ],
    [
      0.5184252660001221,
      "end",
      "steady"
    ],
    [
      0.5184290209999745,
      "begin",
      "verify"
    ],
    [
      0.5185473390010884,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "create": 0.006729681001161225,
    "seed": 0.4094989519999217,
    "steady": 0.10019820999877993,
    "verify": 0.00011831800111394841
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
      "VmHWM": 4168,
      "VmRSS": 4168,
      "RssAnon": 2476,
      "RssFile": 1692,
      "RssShmem": 0,
      "rchar": 9968,
      "wchar": 14527713,
      "read_bytes": 0,
      "write_bytes": 15630336,
      "Pss": 3206,
      "Pss_Anon": 2196,
      "Pss_File": 1010,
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
      "Pss": 3506,
      "Pss_Anon": 2496,
      "Pss_File": 1010,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 4168,
      "VmRSS": 4168,
      "RssAnon": 2476,
      "RssFile": 1692,
      "RssShmem": 0,
      "rchar": 9968,
      "wchar": 14527713,
      "read_bytes": 0,
      "write_bytes": 15630336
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
      "Pss": 3506,
      "Pss_Anon": 2496,
      "Pss_File": 1010,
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
    "Pss": 3506,
    "Pss_Anon": 2496,
    "Pss_File": 1010,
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

<details><summary>c1707 matched forward window: scalar-sqlite-4096/reopen.json</summary>
```json
{
  "binary": "large-sqlite",
  "mode": "reopen",
  "n": 4096,
  "utc": "2026-12-03T19:52:28.856372+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 1792,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.002717,
  "cpu_sys": 0.0,
  "wall_s": 0.10411981400102377,
  "events": [
    [
      0.0021346680005081,
      "begin",
      "reopen"
    ],
    [
      0.0032435140001325635,
      "end",
      "reopen"
    ],
    [
      0.003246338001190452,
      "begin",
      "steady"
    ],
    [
      0.10346732300058648,
      "end",
      "steady"
    ],
    [
      0.1034723610009678,
      "begin",
      "verify"
    ],
    [
      0.10358261700093863,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "reopen": 0.0011088459996244637,
    "steady": 0.10022098499939602,
    "verify": 0.00011025599997083191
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
      "Pss": 1254,
      "Pss_Anon": 320,
      "Pss_File": 934,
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
      "Pss": 1254,
      "Pss_Anon": 320,
      "Pss_File": 934,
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
    "Pss": 1254,
    "Pss_Anon": 320,
    "Pss_File": 934,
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

<details><summary>c1707 matched forward window: scalar-sqlite-4096/seed.json</summary>
```json
{
  "binary": "large-sqlite",
  "mode": "seed",
  "n": 4096,
  "utc": "2026-12-03T19:52:28.696283+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 2176,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.030201,
  "cpu_sys": 0.0,
  "wall_s": 0.15977394499896036,
  "events": [
    [
      0.002393336999375606,
      "begin",
      "create"
    ],
    [
      0.010100997998961248,
      "end",
      "create"
    ],
    [
      0.010107256999617675,
      "begin",
      "seed"
    ],
    [
      0.05881255799977225,
      "end",
      "seed"
    ],
    [
      0.05881930800023838,
      "begin",
      "steady"
    ],
    [
      0.1590408629999729,
      "end",
      "steady"
    ],
    [
      0.15904590099853522,
      "begin",
      "verify"
    ],
    [
      0.1590761859988561,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "create": 0.0077076609995856415,
    "seed": 0.04870530100015458,
    "steady": 0.10022155499973451,
    "verify": 3.0285000320873223e-05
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
      "VmHWM": 2228,
      "VmRSS": 2228,
      "RssAnon": 536,
      "RssFile": 1692,
      "RssShmem": 0,
      "rchar": 9968,
      "wchar": 1430233,
      "read_bytes": 0,
      "write_bytes": 1613824,
      "Pss": 1550,
      "Pss_Anon": 540,
      "Pss_File": 1010,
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
      "Pss": 1586,
      "Pss_Anon": 576,
      "Pss_File": 1010,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 2228,
      "VmRSS": 2228,
      "RssAnon": 536,
      "RssFile": 1692,
      "RssShmem": 0,
      "rchar": 9968,
      "wchar": 1430233,
      "read_bytes": 0,
      "write_bytes": 1613824,
      "Pss": 1550,
      "Pss_Anon": 540,
      "Pss_File": 1010,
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
      "Pss": 1586,
      "Pss_Anon": 576,
      "Pss_File": 1010,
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
    "Pss": 1586,
    "Pss_Anon": 576,
    "Pss_File": 1010,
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

### c1706-sqlite/scalar, SHA256 db261c4aacc0d233f68c4de78266a17541405f9a6dc7d30fe6759cbca64aa611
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
### c1706-previous/scalar, SHA256 9e78d8b3526603b8e41fbd01a1f7670cda286bb81228d9d99b206fbc04c5abae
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
### c1707-sqlite/scalar, SHA256 f5c58f6f95664e845ea3e7f0d0d5416a10bc1b7765a5c51ae25674e282522e14
```csv
n,pair,order,engine,op,cycle,ns,included
4096,0,AB,A,delete,0,1319012,0
4096,0,AB,A,delete,1,1229968,0
4096,0,AB,A,delete,2,1183548,1
4096,0,AB,A,delete,3,1534676,1
4096,0,AB,A,delete,4,1104821,1
4096,0,AB,A,delete,5,1287674,1
4096,0,AB,A,delete,6,1132192,1
4096,0,AB,A,delete,7,1099952,1
4096,0,AB,A,delta,33,43385,0
4096,0,AB,A,delta,34,23095,0
4096,0,AB,A,delta,35,32869,0
4096,0,AB,A,delta,36,24337,0
4096,0,AB,A,delta,37,25418,0
4096,0,AB,A,delta,38,25038,0
4096,0,AB,A,delta,39,25548,0
4096,0,AB,A,delta,40,23856,0
4096,0,AB,A,delta,41,32669,0
4096,0,AB,A,delta,42,25308,0
4096,0,AB,A,delta,43,27491,0
4096,0,AB,A,delta,44,25148,0
4096,0,AB,A,delta,45,25168,1
4096,0,AB,A,delta,46,25378,1
4096,0,AB,A,delta,47,33440,1
4096,0,AB,A,delta,48,24266,1
4096,0,AB,A,delta,49,24476,1
4096,0,AB,A,delta,50,25799,1
4096,0,AB,A,delta,51,26530,1
4096,0,AB,A,delta,52,23886,1
4096,0,AB,A,delta,53,51137,1
4096,0,AB,A,delta,54,25789,1
4096,0,AB,A,delta,55,25798,1
4096,0,AB,A,delta,56,28744,1
4096,0,AB,A,delta,57,25438,1
4096,0,AB,A,delta,58,23395,1
4096,0,AB,A,delta,59,32499,1
4096,0,AB,A,delta,60,24667,1
4096,0,AB,A,delta,61,24988,1
4096,0,AB,A,delta,62,41522,1
4096,0,AB,A,delta,63,24988,1
4096,0,AB,A,delta,64,24937,1
4096,0,AB,A,delta,65,33320,1
4096,0,AB,A,delta,66,23996,1
4096,0,AB,A,delta,67,24897,1
4096,0,AB,A,delta,68,25008,1
4096,0,AB,A,delta,69,25038,1
4096,0,AB,A,delta,70,24367,1
4096,0,AB,A,delta,71,32699,1
4096,0,AB,A,delta,72,27382,1
4096,0,AB,A,delta,73,24066,1
4096,0,AB,A,delta,74,23936,1
4096,0,AB,A,delta,75,89915,1
4096,0,AB,A,delta,76,25077,1
4096,0,AB,A,delta,77,33640,1
4096,0,AB,A,delta,78,23986,1
4096,0,AB,A,delta,79,24106,1
4096,0,AB,A,delta,80,25589,1
4096,0,AB,A,filter,0,531539,0
4096,0,AB,A,filter,1,352309,0
4096,0,AB,A,filter,2,401884,1
4096,0,AB,A,filter,3,406240,1
4096,0,AB,A,filter,4,511699,1
4096,0,AB,A,filter,5,360582,1
4096,0,AB,A,filter,6,377828,1
4096,0,AB,A,filter,7,381183,1
4096,0,AB,A,history,0,588915,1
4096,0,AB,A,history_point,0,260502,1
4096,0,AB,A,insert,0,1437139,0
4096,0,AB,A,insert,1,1503019,0
4096,0,AB,A,insert,2,1223028,1
4096,0,AB,A,insert,3,1303038,1
4096,0,AB,A,insert,4,1436208,1
4096,0,AB,A,insert,5,1308266,1
4096,0,AB,A,insert,6,1119162,1
4096,0,AB,A,insert,7,1325937,1
4096,0,AB,A,inverse,0,1350109,0
4096,0,AB,A,inverse,1,1605818,0
4096,0,AB,A,inverse,2,1416809,1
4096,0,AB,A,inverse,3,1561356,1
4096,0,AB,A,inverse,4,1281806,1
4096,0,AB,A,inverse,5,1302296,1
4096,0,AB,A,inverse,6,1127054,1
4096,0,AB,A,inverse,7,1090448,1
4096,0,AB,A,mixed,0,1292682,0
4096,0,AB,A,mixed,1,1571311,0
4096,0,AB,A,mixed,2,1564316,1
4096,0,AB,A,mixed,3,1404280,1
4096,0,AB,A,mixed,4,1428006,1
4096,0,AB,A,mixed,5,1786545,1
4096,0,AB,A,mixed,6,1242658,1
4096,0,AB,A,mixed,7,1470069,1
4096,0,AB,A,point,0,22835,0
4096,0,AB,A,point,1,26910,0
4096,0,AB,A,point,2,26330,1
4096,0,AB,A,point,3,19780,1
4096,0,AB,A,point,4,28132,1
4096,0,AB,A,point,5,26400,1
4096,0,AB,A,point,6,20971,1
4096,0,AB,A,point,7,27532,1
4096,0,AB,A,redo,0,1358891,0
4096,0,AB,A,redo,1,1262507,0
4096,0,AB,A,redo,2,1210519,1
4096,0,AB,A,redo,3,1565157,1
4096,0,AB,A,redo,4,1358591,1
4096,0,AB,A,redo,5,1153534,1
4096,0,AB,A,redo,6,1173684,1
4096,0,AB,A,redo,7,1234715,1
4096,0,AB,A,reopen,0,29145947,1
4096,0,AB,A,retry,0,25648,0
4096,0,AB,A,retry,1,25588,0
4096,0,AB,A,retry,2,25288,1
4096,0,AB,A,retry,3,24456,1
4096,0,AB,A,retry,4,25408,1
4096,0,AB,A,retry,5,28272,1
4096,0,AB,A,retry,6,24267,1
4096,0,AB,A,retry,7,26310,1
4096,0,AB,A,seed,0,96903196,1
4096,0,AB,A,top,0,300702,0
4096,0,AB,A,top,1,343606,0
4096,0,AB,A,top,2,294192,1
4096,0,AB,A,top,3,294562,1
4096,0,AB,A,top,4,444889,1
4096,0,AB,A,top,5,296315,1
4096,0,AB,A,top,6,343085,1
4096,0,AB,A,top,7,312831,1
4096,0,AB,A,update,0,1378582,0
4096,0,AB,A,update,1,1289127,0
4096,0,AB,A,update,2,1310068,1
4096,0,AB,A,update,3,1394366,1
4096,0,AB,A,update,4,1168566,1
4096,0,AB,A,update,5,1329673,1
4096,0,AB,A,update,6,1089597,1
4096,0,AB,A,update,7,2261959,1
4096,0,AB,A,watch_init,0,2158343,1
4096,0,AB,B,delete,0,617710,0
4096,0,AB,B,delete,1,562657,0
4096,0,AB,B,delete,2,497169,1
4096,0,AB,B,delete,3,428085,1
4096,0,AB,B,delete,4,467864,1
4096,0,AB,B,delete,5,486352,1
4096,0,AB,B,delete,6,485190,1
4096,0,AB,B,delete,7,498280,1
4096,0,AB,B,delta,33,27201,0
4096,0,AB,B,delta,34,14392,0
4096,0,AB,B,delta,35,25588,0
4096,0,AB,B,delta,36,23696,0
4096,0,AB,B,delta,37,23896,0
4096,0,AB,B,delta,38,25007,0
4096,0,AB,B,delta,39,23846,0
4096,0,AB,B,delta,40,13220,0
4096,0,AB,B,delta,41,25258,0
4096,0,AB,B,delta,42,23566,0
4096,0,AB,B,delta,43,24487,0
4096,0,AB,B,delta,44,25308,0
4096,0,AB,B,delta,45,24356,1
4096,0,AB,B,delta,46,13260,1
4096,0,AB,B,delta,47,24917,1
4096,0,AB,B,delta,48,28853,1
4096,0,AB,B,delta,49,24547,1
4096,0,AB,B,delta,50,23375,1
4096,0,AB,B,delta,51,23155,1
4096,0,AB,B,delta,52,12869,1
4096,0,AB,B,delta,53,26279,1
4096,0,AB,B,delta,54,22213,1
4096,0,AB,B,delta,55,23235,1
4096,0,AB,B,delta,56,27722,1
4096,0,AB,B,delta,57,27241,1
4096,0,AB,B,delta,58,14772,1
4096,0,AB,B,delta,59,25979,1
4096,0,AB,B,delta,60,23956,1
4096,0,AB,B,delta,61,23475,1
4096,0,AB,B,delta,62,21973,1
4096,0,AB,B,delta,63,22995,1
4096,0,AB,B,delta,64,12849,1
4096,0,AB,B,delta,65,25218,1
4096,0,AB,B,delta,66,23996,1
4096,0,AB,B,delta,67,22934,1
4096,0,AB,B,delta,68,21192,1
4096,0,AB,B,delta,69,22143,1
4096,0,AB,B,delta,70,13120,1
4096,0,AB,B,delta,71,40871,1
4096,0,AB,B,delta,72,21312,1
4096,0,AB,B,delta,73,35323,1
4096,0,AB,B,delta,74,21011,1
4096,0,AB,B,delta,75,22564,1
4096,0,AB,B,delta,76,13140,1
4096,0,AB,B,delta,77,24968,1
4096,0,AB,B,delta,78,23175,1
4096,0,AB,B,delta,79,21372,1
4096,0,AB,B,delta,80,22584,1
4096,0,AB,B,filter,0,137177,0
4096,0,AB,B,filter,1,151198,0
4096,0,AB,B,filter,2,135164,1
4096,0,AB,B,filter,3,133731,1
4096,0,AB,B,filter,4,135935,1
4096,0,AB,B,filter,5,158649,1
4096,0,AB,B,filter,6,138989,1
4096,0,AB,B,filter,7,138519,1
4096,0,AB,B,history,0,761226,1
4096,0,AB,B,history_point,0,12959,1
4096,0,AB,B,insert,0,660304,0
4096,0,AB,B,insert,1,570188,0
4096,0,AB,B,insert,2,721155,1
4096,0,AB,B,insert,3,538480,1
4096,0,AB,B,insert,4,618942,1
4096,0,AB,B,insert,5,551370,1
4096,0,AB,B,insert,6,532281,1
4096,0,AB,B,insert,7,540774,1
4096,0,AB,B,inverse,0,539662,0
4096,0,AB,B,inverse,1,658672,0
4096,0,AB,B,inverse,2,582136,1
4096,0,AB,B,inverse,3,606042,1
4096,0,AB,B,inverse,4,535305,1
4096,0,AB,B,inverse,5,669097,1
4096,0,AB,B,inverse,6,439161,1
4096,0,AB,B,inverse,7,477288,1
4096,0,AB,B,mixed,0,549247,0
4096,0,AB,B,mixed,1,573983,0
4096,0,AB,B,mixed,2,587444,1
4096,0,AB,B,mixed,3,558260,1
4096,0,AB,B,mixed,4,606893,1
4096,0,AB,B,mixed,5,498851,1
4096,0,AB,B,mixed,6,513103,1
4096,0,AB,B,mixed,7,514254,1
4096,0,AB,B,point,0,11237,0
4096,0,AB,B,point,1,5108,0
4096,0,AB,B,point,2,5398,1
4096,0,AB,B,point,3,5067,1
4096,0,AB,B,point,4,6040,1
4096,0,AB,B,point,5,4637,1
4096,0,AB,B,point,6,4857,1
4096,0,AB,B,point,7,4467,1
4096,0,AB,B,redo,0,597289,0
4096,0,AB,B,redo,1,798632,0
4096,0,AB,B,redo,2,574405,1
4096,0,AB,B,redo,3,494394,1
4096,0,AB,B,redo,4,486562,1
4096,0,AB,B,redo,5,433352,1
4096,0,AB,B,redo,6,500062,1
4096,0,AB,B,redo,7,567965,1
4096,0,AB,B,reopen,0,1029590,1
4096,0,AB,B,retry,0,17927,0
4096,0,AB,B,retry,1,17367,0
4096,0,AB,B,retry,2,17396,1
4096,0,AB,B,retry,3,16846,1
4096,0,AB,B,retry,4,18068,1
4096,0,AB,B,retry,5,16064,1
4096,0,AB,B,retry,6,16756,1
4096,0,AB,B,retry,7,15684,1
4096,0,AB,B,seed,0,41351033,1
4096,0,AB,B,top,0,418009,0
4096,0,AB,B,top,1,342265,0
4096,0,AB,B,top,2,326341,1
4096,0,AB,B,top,3,326071,1
4096,0,AB,B,top,4,343547,1
4096,0,AB,B,top,5,333422,1
4096,0,AB,B,top,6,354523,1
4096,0,AB,B,top,7,346221,1
4096,0,AB,B,update,0,715657,0
4096,0,AB,B,update,1,582436,0
4096,0,AB,B,update,2,444880,1
4096,0,AB,B,update,3,523558,1
4096,0,AB,B,update,4,479001,1
4096,0,AB,B,update,5,509637,1
4096,0,AB,B,update,6,557689,1
4096,0,AB,B,update,7,426161,1
4096,0,AB,B,watch_init,0,436938,1
4096,1,BA,B,delete,0,662938,0
4096,1,BA,B,delete,1,495305,0
4096,1,BA,B,delete,2,526242,1
4096,1,BA,B,delete,3,623508,1
4096,1,BA,B,delete,4,616789,1
4096,1,BA,B,delete,5,591049,1
4096,1,BA,B,delete,6,466111,1
4096,1,BA,B,delete,7,591280,1
4096,1,BA,B,delta,33,27181,0
4096,1,BA,B,delta,34,14552,0
4096,1,BA,B,delta,35,25468,0
4096,1,BA,B,delta,36,24897,0
4096,1,BA,B,delta,37,22714,0
4096,1,BA,B,delta,38,31097,0
4096,1,BA,B,delta,39,26900,0
4096,1,BA,B,delta,40,14742,0
4096,1,BA,B,delta,41,27411,0
4096,1,BA,B,delta,42,26700,0
4096,1,BA,B,delta,43,25418,0
4096,1,BA,B,delta,44,23786,0
4096,1,BA,B,delta,45,23655,1
4096,1,BA,B,delta,46,13430,1
4096,1,BA,B,delta,47,26109,1
4096,1,BA,B,delta,48,23345,1
4096,1,BA,B,delta,49,23656,1
4096,1,BA,B,delta,50,24566,1
4096,1,BA,B,delta,51,24858,1
4096,1,BA,B,delta,52,14201,1
4096,1,BA,B,delta,53,49925,1
4096,1,BA,B,delta,54,25349,1
4096,1,BA,B,delta,55,25028,1
4096,1,BA,B,delta,56,24437,1
4096,1,BA,B,delta,57,26600,1
4096,1,BA,B,delta,58,13511,1
4096,1,BA,B,delta,59,25929,1
4096,1,BA,B,delta,60,25979,1
4096,1,BA,B,delta,61,24988,1
4096,1,BA,B,delta,62,24267,1
4096,1,BA,B,delta,63,25288,1
4096,1,BA,B,delta,64,13681,1
4096,1,BA,B,delta,65,24647,1
4096,1,BA,B,delta,66,22754,1
4096,1,BA,B,delta,67,26169,1
4096,1,BA,B,delta,68,31578,1
4096,1,BA,B,delta,69,27502,1
4096,1,BA,B,delta,70,14962,1
4096,1,BA,B,delta,71,27671,1
4096,1,BA,B,delta,72,23795,1
4096,1,BA,B,delta,73,26119,1
4096,1,BA,B,delta,74,25648,1
4096,1,BA,B,delta,75,25458,1
4096,1,BA,B,delta,76,14732,1
4096,1,BA,B,delta,77,26219,1
4096,1,BA,B,delta,78,27492,1
4096,1,BA,B,delta,79,25509,1
4096,1,BA,B,delta,80,22875,1
4096,1,BA,B,filter,0,136516,0
4096,1,BA,B,filter,1,140551,0
4096,1,BA,B,filter,2,134943,1
4096,1,BA,B,filter,3,134041,1
4096,1,BA,B,filter,4,135174,1
4096,1,BA,B,filter,5,134332,1
4096,1,BA,B,filter,6,401354,1
4096,1,BA,B,filter,7,135954,1
4096,1,BA,B,history,0,825593,1
4096,1,BA,B,history_point,0,13520,1
4096,1,BA,B,insert,0,598311,0
4096,1,BA,B,insert,1,678651,0
4096,1,BA,B,insert,2,605972,1
4096,1,BA,B,insert,3,657439,1
4096,1,BA,B,insert,4,698211,1
4096,1,BA,B,insert,5,642627,1
4096,1,BA,B,insert,6,764616,1
4096,1,BA,B,insert,7,633363,1
4096,1,BA,B,inverse,0,476707,0
4096,1,BA,B,inverse,1,678741,0
4096,1,BA,B,inverse,2,600363,1
4096,1,BA,B,inverse,3,750730,1
4096,1,BA,B,inverse,4,525441,1
4096,1,BA,B,inverse,5,725012,1
4096,1,BA,B,inverse,6,675697,1
4096,1,BA,B,inverse,7,552362,1
4096,1,BA,B,mixed,0,593293,0
4096,1,BA,B,mixed,1,778000,0
4096,1,BA,B,mixed,2,627043,1
4096,1,BA,B,mixed,3,576337,1
4096,1,BA,B,mixed,4,701146,1
4096,1,BA,B,mixed,5,594104,1
4096,1,BA,B,mixed,6,633644,1
4096,1,BA,B,mixed,7,622897,1
4096,1,BA,B,point,0,11087,0
4096,1,BA,B,point,1,8152,0
4096,1,BA,B,point,2,4978,1
4096,1,BA,B,point,3,5318,1
4096,1,BA,B,point,4,5368,1
4096,1,BA,B,point,5,4977,1
4096,1,BA,B,point,6,6650,1
4096,1,BA,B,point,7,5648,1
4096,1,BA,B,redo,0,725551,0
4096,1,BA,B,redo,1,498981,0
4096,1,BA,B,redo,2,817590,1
4096,1,BA,B,redo,3,615396,1
4096,1,BA,B,redo,4,648816,1
4096,1,BA,B,redo,5,3424233,1
4096,1,BA,B,redo,6,655075,1
4096,1,BA,B,redo,7,525671,1
4096,1,BA,B,reopen,0,1127868,1
4096,1,BA,B,retry,0,17276,0
4096,1,BA,B,retry,1,17156,0
4096,1,BA,B,retry,2,15984,1
4096,1,BA,B,retry,3,18217,1
4096,1,BA,B,retry,4,16104,1
4096,1,BA,B,retry,5,17196,1
4096,1,BA,B,retry,6,40941,1
4096,1,BA,B,retry,7,18017,1
4096,1,BA,B,seed,0,44046283,1
4096,1,BA,B,top,0,341383,0
4096,1,BA,B,top,1,377338,0
4096,1,BA,B,top,2,320412,1
4096,1,BA,B,top,3,340653,1
4096,1,BA,B,top,4,410017,1
4096,1,BA,B,top,5,387162,1
4096,1,BA,B,top,6,703433,1
4096,1,BA,B,top,7,323857,1
4096,1,BA,B,update,0,550428,0
4096,1,BA,B,update,1,740374,0
4096,1,BA,B,update,2,442646,1
4096,1,BA,B,update,3,715606,1
4096,1,BA,B,update,4,514794,1
4096,1,BA,B,update,5,651481,1
4096,1,BA,B,update,6,658031,1
4096,1,BA,B,update,7,791551,1
4096,1,BA,B,watch_init,0,424378,1
4096,1,BA,A,delete,0,1449432,0
4096,1,BA,A,delete,1,1224683,0
4096,1,BA,A,delete,2,1212194,1
4096,1,BA,A,delete,3,1465391,1
4096,1,BA,A,delete,4,1133165,1
4096,1,BA,A,delete,5,1090841,1
4096,1,BA,A,delete,6,1158564,1
4096,1,BA,A,delete,7,1065113,1
4096,1,BA,A,delta,33,41453,0
4096,1,BA,A,delta,34,23145,0
4096,1,BA,A,delta,35,63195,0
4096,1,BA,A,delta,36,25348,0
4096,1,BA,A,delta,37,25769,0
4096,1,BA,A,delta,38,25940,0
4096,1,BA,A,delta,39,52769,0
4096,1,BA,A,delta,40,23826,0
4096,1,BA,A,delta,41,33049,0
4096,1,BA,A,delta,42,25168,0
4096,1,BA,A,delta,43,24286,0
4096,1,BA,A,delta,44,25678,0
4096,1,BA,A,delta,45,27381,1
4096,1,BA,A,delta,46,25208,1
4096,1,BA,A,delta,47,33230,1
4096,1,BA,A,delta,48,26870,1
4096,1,BA,A,delta,49,30235,1
4096,1,BA,A,delta,50,25508,1
4096,1,BA,A,delta,51,25088,1
4096,1,BA,A,delta,52,23736,1
4096,1,BA,A,delta,53,50305,1
4096,1,BA,A,delta,54,219250,1
4096,1,BA,A,delta,55,28944,1
4096,1,BA,A,delta,56,25679,1
4096,1,BA,A,delta,57,30626,1
4096,1,BA,A,delta,58,24026,1
4096,1,BA,A,delta,59,91367,1
4096,1,BA,A,delta,60,24897,1
4096,1,BA,A,delta,61,24848,1
4096,1,BA,A,delta,62,26039,1
4096,1,BA,A,delta,63,25058,1
4096,1,BA,A,delta,64,24287,1
4096,1,BA,A,delta,65,40431,1
4096,1,BA,A,delta,66,29595,1
4096,1,BA,A,delta,67,48393,1
4096,1,BA,A,delta,68,25359,1
4096,1,BA,A,delta,69,37156,1
4096,1,BA,A,delta,70,52809,1
4096,1,BA,A,delta,71,34251,1
4096,1,BA,A,delta,72,24207,1
4096,1,BA,A,delta,73,25288,1
4096,1,BA,A,delta,74,25068,1
4096,1,BA,A,delta,75,24757,1
4096,1,BA,A,delta,76,24077,1
4096,1,BA,A,delta,77,39360,1
4096,1,BA,A,delta,78,29654,1
4096,1,BA,A,delta,79,29545,1
4096,1,BA,A,delta,80,30065,1
4096,1,BA,A,filter,0,348885,0
4096,1,BA,A,filter,1,484589,0
4096,1,BA,A,filter,2,467173,1
4096,1,BA,A,filter,3,377739,1
4096,1,BA,A,filter,4,359941,1
4096,1,BA,A,filter,5,404268,1
4096,1,BA,A,filter,6,352681,1
4096,1,BA,A,filter,7,370137,1
4096,1,BA,A,history,0,653293,1
4096,1,BA,A,history_point,0,277768,1
4096,1,BA,A,insert,0,1233957,0
4096,1,BA,A,insert,1,1079555,0
4096,1,BA,A,insert,2,1399581,1
4096,1,BA,A,insert,3,1162349,1
4096,1,BA,A,insert,4,1314408,1
4096,1,BA,A,insert,5,1154357,1
4096,1,BA,A,insert,6,3250562,1
4096,1,BA,A,insert,7,1132965,1
4096,1,BA,A,inverse,0,1207377,0
4096,1,BA,A,inverse,1,1183521,0
4096,1,BA,A,inverse,2,1261729,1
4096,1,BA,A,inverse,3,1264558,1
4096,1,BA,A,inverse,4,1220277,1
4096,1,BA,A,inverse,5,1155959,1
4096,1,BA,A,inverse,6,1315990,1
4096,1,BA,A,inverse,7,1133887,1
4096,1,BA,A,mixed,0,1296311,0
4096,1,BA,A,mixed,1,1244493,0
4096,1,BA,A,mixed,2,1342720,1
4096,1,BA,A,mixed,3,1280763,1
4096,1,BA,A,mixed,4,1281699,1
4096,1,BA,A,mixed,5,1627138,1
4096,1,BA,A,mixed,6,1404434,1
4096,1,BA,A,mixed,7,1128508,1
4096,1,BA,A,point,0,34802,0
4096,1,BA,A,point,1,26369,0
4096,1,BA,A,point,2,37747,1
4096,1,BA,A,point,3,19059,1
4096,1,BA,A,point,4,23044,1
4096,1,BA,A,point,5,21943,1
4096,1,BA,A,point,6,24818,1
4096,1,BA,A,point,7,27872,1
4096,1,BA,A,redo,0,1073926,0
4096,1,BA,A,redo,1,1185504,0
4096,1,BA,A,redo,2,1185614,1
4096,1,BA,A,redo,3,1352876,1
4096,1,BA,A,redo,4,1402380,1
4096,1,BA,A,redo,5,1461659,1
4096,1,BA,A,redo,6,1138142,1
4096,1,BA,A,redo,7,1310321,1
4096,1,BA,A,reopen,0,29339814,1
4096,1,BA,A,retry,0,25108,0
4096,1,BA,A,retry,1,27842,0
4096,1,BA,A,retry,2,26470,1
4096,1,BA,A,retry,3,27922,1
4096,1,BA,A,retry,4,28333,1
4096,1,BA,A,retry,5,23886,1
4096,1,BA,A,retry,6,25929,1
4096,1,BA,A,retry,7,24527,1
4096,1,BA,A,seed,0,96343124,1
4096,1,BA,A,top,0,295865,0
4096,1,BA,A,top,1,407734,0
4096,1,BA,A,top,2,335766,1
4096,1,BA,A,top,3,308885,1
4096,1,BA,A,top,4,361925,1
4096,1,BA,A,top,5,378890,1
4096,1,BA,A,top,6,317017,1
4096,1,BA,A,top,7,338850,1
4096,1,BA,A,update,0,1313447,0
4096,1,BA,A,update,1,1159510,0
4096,1,BA,A,update,2,1683944,1
4096,1,BA,A,update,3,1731716,1
4096,1,BA,A,update,4,1249225,1
4096,1,BA,A,update,5,1078202,1
4096,1,BA,A,update,6,1234427,1
4096,1,BA,A,update,7,1082839,1
4096,1,BA,A,watch_init,0,2165789,1
4096,2,AB,A,delete,0,1121548,0
4096,2,AB,A,delete,1,1206856,0
4096,2,AB,A,delete,2,1409812,1
4096,2,AB,A,delete,3,1212745,1
4096,2,AB,A,delete,4,1136741,1
4096,2,AB,A,delete,5,1197713,1
4096,2,AB,A,delete,6,1285054,1
4096,2,AB,A,delete,7,1078382,1
4096,2,AB,A,delta,33,239180,0
4096,2,AB,A,delta,34,100962,0
4096,2,AB,A,delta,35,34232,0
4096,2,AB,A,delta,36,25889,0
4096,2,AB,A,delta,37,26991,0
4096,2,AB,A,delta,38,25739,0
4096,2,AB,A,delta,39,29505,0
4096,2,AB,A,delta,40,27231,0
4096,2,AB,A,delta,41,38168,0
4096,2,AB,A,delta,42,28182,0
4096,2,AB,A,delta,43,29014,0
4096,2,AB,A,delta,44,29345,0
4096,2,AB,A,delta,45,30156,1
4096,2,AB,A,delta,46,26851,1
4096,2,AB,A,delta,47,39509,1
4096,2,AB,A,delta,48,25388,1
4096,2,AB,A,delta,49,25779,1
4096,2,AB,A,delta,50,25028,1
4096,2,AB,A,delta,51,26270,1
4096,2,AB,A,delta,52,23445,1
4096,2,AB,A,delta,53,34422,1
4096,2,AB,A,delta,54,25138,1
4096,2,AB,A,delta,55,24897,1
4096,2,AB,A,delta,56,24327,1
4096,2,AB,A,delta,57,25338,1
4096,2,AB,A,delta,58,25578,1
4096,2,AB,A,delta,59,30937,1
4096,2,AB,A,delta,60,24166,1
4096,2,AB,A,delta,61,26320,1
4096,2,AB,A,delta,62,25458,1
4096,2,AB,A,delta,63,25258,1
4096,2,AB,A,delta,64,23855,1
4096,2,AB,A,delta,65,34332,1
4096,2,AB,A,delta,66,24597,1
4096,2,AB,A,delta,67,24317,1
4096,2,AB,A,delta,68,24797,1
4096,2,AB,A,delta,69,28353,1
4096,2,AB,A,delta,70,24377,1
4096,2,AB,A,delta,71,31638,1
4096,2,AB,A,delta,72,23115,1
4096,2,AB,A,delta,73,23956,1
4096,2,AB,A,delta,74,24637,1
4096,2,AB,A,delta,75,25498,1
4096,2,AB,A,delta,76,40882,1
4096,2,AB,A,delta,77,30886,1
4096,2,AB,A,delta,78,23976,1
4096,2,AB,A,delta,79,24267,1
4096,2,AB,A,delta,80,24968,1
4096,2,AB,A,filter,0,739943,0
4096,2,AB,A,filter,1,622186,0
4096,2,AB,A,filter,2,500623,1
4096,2,AB,A,filter,3,408906,1
4096,2,AB,A,filter,4,369416,1
4096,2,AB,A,filter,5,365310,1
4096,2,AB,A,filter,6,434704,1
4096,2,AB,A,filter,7,391079,1
4096,2,AB,A,history,0,656398,1
4096,2,AB,A,history_point,0,892142,1
4096,2,AB,A,insert,0,1691796,0
4096,2,AB,A,insert,1,1237367,0
4096,2,AB,A,insert,2,1262119,1
4096,2,AB,A,insert,3,1249010,1
4096,2,AB,A,insert,4,1314949,1
4096,2,AB,A,insert,5,1306426,1
4096,2,AB,A,insert,6,1501289,1
4096,2,AB,A,insert,7,1414608,1
4096,2,AB,A,inverse,0,2157006,0
4096,2,AB,A,inverse,1,1334959,0
4096,2,AB,A,inverse,2,1406006,1
4096,2,AB,A,inverse,3,1063881,1
4096,2,AB,A,inverse,4,1653789,1
4096,2,AB,A,inverse,5,1310432,1
4096,2,AB,A,inverse,6,1344774,1
4096,2,AB,A,inverse,7,1319385,1
4096,2,AB,A,mixed,0,1677820,0
4096,2,AB,A,mixed,1,1353667,0
4096,2,AB,A,mixed,2,1586027,1
4096,2,AB,A,mixed,3,1366897,1
4096,2,AB,A,mixed,4,1271263,1
4096,2,AB,A,mixed,5,1633553,1
4096,2,AB,A,mixed,6,1634779,1
4096,2,AB,A,mixed,7,1495931,1
4096,2,AB,A,point,0,173391,0
4096,2,AB,A,point,1,25108,0
4096,2,AB,A,point,2,18107,1
4096,2,AB,A,point,3,34001,1
4096,2,AB,A,point,4,20731,1
4096,2,AB,A,point,5,24577,1
4096,2,AB,A,point,6,23356,1
4096,2,AB,A,point,7,22644,1
4096,2,AB,A,redo,0,1203752,0
4096,2,AB,A,redo,1,1235529,0
4096,2,AB,A,redo,2,1188218,1
4096,2,AB,A,redo,3,1171363,1
4096,2,AB,A,redo,4,1638296,1
4096,2,AB,A,redo,5,1372996,1
4096,2,AB,A,redo,6,1165223,1
4096,2,AB,A,redo,7,1218023,1
4096,2,AB,A,reopen,0,30838909,1
4096,2,AB,A,retry,0,30095,0
4096,2,AB,A,retry,1,28353,0
4096,2,AB,A,retry,2,29855,1
4096,2,AB,A,retry,3,24897,1
4096,2,AB,A,retry,4,81492,1
4096,2,AB,A,retry,5,24427,1
4096,2,AB,A,retry,6,25899,1
4096,2,AB,A,retry,7,24567,1
4096,2,AB,A,seed,0,337407463,1
4096,2,AB,A,top,0,493632,0
4096,2,AB,A,top,1,313542,0
4096,2,AB,A,top,2,299871,1
4096,2,AB,A,top,3,334192,1
4096,2,AB,A,top,4,293862,1
4096,2,AB,A,top,5,310637,1
4096,2,AB,A,top,6,296797,1
4096,2,AB,A,top,7,312780,1
4096,2,AB,A,update,0,1472646,0
4096,2,AB,A,update,1,1227157,0
4096,2,AB,A,update,2,1402761,1
4096,2,AB,A,update,3,1190933,1
4096,2,AB,A,update,4,1591995,1
4096,2,AB,A,update,5,1238183,1
4096,2,AB,A,update,6,1647619,1
4096,2,AB,A,update,7,1191613,1
4096,2,AB,A,watch_init,0,5835352,1
4096,2,AB,B,delete,0,530829,0
4096,2,AB,B,delete,1,605712,0
4096,2,AB,B,delete,2,811661,1
4096,2,AB,B,delete,3,588326,1
4096,2,AB,B,delete,4,561155,1
4096,2,AB,B,delete,5,582707,1
4096,2,AB,B,delete,6,463377,1
4096,2,AB,B,delete,7,499461,1
4096,2,AB,B,delta,33,28894,0
4096,2,AB,B,delta,34,15153,0
4096,2,AB,B,delta,35,25788,0
4096,2,AB,B,delta,36,23656,0
4096,2,AB,B,delta,37,23886,0
4096,2,AB,B,delta,38,45358,0
4096,2,AB,B,delta,39,25268,0
4096,2,AB,B,delta,40,18829,0
4096,2,AB,B,delta,41,27672,0
4096,2,AB,B,delta,42,28213,0
4096,2,AB,B,delta,43,24136,0
4096,2,AB,B,delta,44,23425,0
4096,2,AB,B,delta,45,25108,1
4096,2,AB,B,delta,46,13971,1
4096,2,AB,B,delta,47,23315,1
4096,2,AB,B,delta,48,25789,1
4096,2,AB,B,delta,49,25999,1
4096,2,AB,B,delta,50,22725,1
4096,2,AB,B,delta,51,29654,1
4096,2,AB,B,delta,52,16344,1
4096,2,AB,B,delta,53,28774,1
4096,2,AB,B,delta,54,27341,1
4096,2,AB,B,delta,55,26380,1
4096,2,AB,B,delta,56,27732,1
4096,2,AB,B,delta,57,30085,1
4096,2,AB,B,delta,58,17176,1
4096,2,AB,B,delta,59,47701,1
4096,2,AB,B,delta,60,27422,1
4096,2,AB,B,delta,61,27391,1
4096,2,AB,B,delta,62,26119,1
4096,2,AB,B,delta,63,27141,1
4096,2,AB,B,delta,64,15994,1
4096,2,AB,B,delta,65,28042,1
4096,2,AB,B,delta,66,27962,1
4096,2,AB,B,delta,67,27502,1
4096,2,AB,B,delta,68,26110,1
4096,2,AB,B,delta,69,27131,1
4096,2,AB,B,delta,70,16255,1
4096,2,AB,B,delta,71,29704,1
4096,2,AB,B,delta,72,26219,1
4096,2,AB,B,delta,73,27472,1
4096,2,AB,B,delta,74,25679,1
4096,2,AB,B,delta,75,28102,1
4096,2,AB,B,delta,76,16324,1
4096,2,AB,B,delta,77,29203,1
4096,2,AB,B,delta,78,26720,1
4096,2,AB,B,delta,79,27551,1
4096,2,AB,B,delta,80,44707,1
4096,2,AB,B,filter,0,139130,0
4096,2,AB,B,filter,1,139350,0
4096,2,AB,B,filter,2,224227,1
4096,2,AB,B,filter,3,230928,1
4096,2,AB,B,filter,4,199781,1
4096,2,AB,B,filter,5,159009,1
4096,2,AB,B,filter,6,159330,1
4096,2,AB,B,filter,7,191048,1
4096,2,AB,B,history,0,828477,1
4096,2,AB,B,history_point,0,16785,1
4096,2,AB,B,insert,0,592587,0
4096,2,AB,B,insert,1,709498,0
4096,2,AB,B,insert,2,617520,1
4096,2,AB,B,insert,3,838111,1
4096,2,AB,B,insert,4,671059,1
4096,2,AB,B,insert,5,598331,1
4096,2,AB,B,insert,6,561625,1
4096,2,AB,B,insert,7,567794,1
4096,2,AB,B,inverse,0,580634,0
4096,2,AB,B,inverse,1,732603,0
4096,2,AB,B,inverse,2,693664,1
4096,2,AB,B,inverse,3,499952,1
4096,2,AB,B,inverse,4,501766,1
4096,2,AB,B,inverse,5,597830,1
4096,2,AB,B,inverse,6,617730,1
4096,2,AB,B,inverse,7,578741,1
4096,2,AB,B,mixed,0,637990,0
4096,2,AB,B,mixed,1,589146,0
4096,2,AB,B,mixed,2,551099,1
4096,2,AB,B,mixed,3,569698,1
4096,2,AB,B,mixed,4,544009,1
4096,2,AB,B,mixed,5,483388,1
4096,2,AB,B,mixed,6,678621,1
4096,2,AB,B,mixed,7,611541,1
4096,2,AB,B,point,0,9385,0
4096,2,AB,B,point,1,6169,0
4096,2,AB,B,point,2,5318,1
4096,2,AB,B,point,3,4858,1
4096,2,AB,B,point,4,6499,1
4096,2,AB,B,point,5,5949,1
4096,2,AB,B,point,6,5908,1
4096,2,AB,B,point,7,6680,1
4096,2,AB,B,redo,0,517349,0
4096,2,AB,B,redo,1,606573,0
4096,2,AB,B,redo,2,684300,1
4096,2,AB,B,redo,3,641885,1
4096,2,AB,B,redo,4,533303,1
4096,2,AB,B,redo,5,522527,1
4096,2,AB,B,redo,6,477057,1
4096,2,AB,B,redo,7,485701,1
4096,2,AB,B,reopen,0,1078282,1
4096,2,AB,B,retry,0,18668,0
4096,2,AB,B,retry,1,22214,0
4096,2,AB,B,retry,2,18137,1
4096,2,AB,B,retry,3,19349,1
4096,2,AB,B,retry,4,20441,1
4096,2,AB,B,retry,5,18888,1
4096,2,AB,B,retry,6,20091,1
4096,2,AB,B,retry,7,20120,1
4096,2,AB,B,seed,0,43461784,1
4096,2,AB,B,top,0,369927,0
4096,2,AB,B,top,1,568365,0
4096,2,AB,B,top,2,339701,1
4096,2,AB,B,top,3,348514,1
4096,2,AB,B,top,4,330578,1
4096,2,AB,B,top,5,364579,1
4096,2,AB,B,top,6,369075,1
4096,2,AB,B,top,7,337959,1
4096,2,AB,B,update,0,628591,0
4096,2,AB,B,update,1,721206,0
4096,2,AB,B,update,2,839724,1
4096,2,AB,B,update,3,544519,1
4096,2,AB,B,update,4,698411,1
4096,2,AB,B,update,5,533523,1
4096,2,AB,B,update,6,610539,1
4096,2,AB,B,update,7,569096,1
4096,2,AB,B,watch_init,0,398550,1
4096,3,BA,B,delete,0,481054,0
4096,3,BA,B,delete,1,630519,0
4096,3,BA,B,delete,2,493913,1
4096,3,BA,B,delete,3,526242,1
4096,3,BA,B,delete,4,554264,1
4096,3,BA,B,delete,5,516077,1
4096,3,BA,B,delete,6,501695,1
4096,3,BA,B,delete,7,445550,1
4096,3,BA,B,delta,33,32248,0
4096,3,BA,B,delta,34,17847,0
4096,3,BA,B,delta,35,29575,0
4096,3,BA,B,delta,36,26850,0
4096,3,BA,B,delta,37,25999,0
4096,3,BA,B,delta,38,25318,0
4096,3,BA,B,delta,39,24016,0
4096,3,BA,B,delta,40,13550,0
4096,3,BA,B,delta,41,24026,0
4096,3,BA,B,delta,42,28082,0
4096,3,BA,B,delta,43,26891,0
4096,3,BA,B,delta,44,25758,0
4096,3,BA,B,delta,45,25939,1
4096,3,BA,B,delta,46,13991,1
4096,3,BA,B,delta,47,26771,1
4096,3,BA,B,delta,48,24307,1
4096,3,BA,B,delta,49,24797,1
4096,3,BA,B,delta,50,24246,1
4096,3,BA,B,delta,51,25088,1
4096,3,BA,B,delta,52,13811,1
4096,3,BA,B,delta,53,26339,1
4096,3,BA,B,delta,54,24958,1
4096,3,BA,B,delta,55,25348,1
4096,3,BA,B,delta,56,23766,1
4096,3,BA,B,delta,57,23495,1
4096,3,BA,B,delta,58,13019,1
4096,3,BA,B,delta,59,23876,1
4096,3,BA,B,delta,60,23455,1
4096,3,BA,B,delta,61,22995,1
4096,3,BA,B,delta,62,22724,1
4096,3,BA,B,delta,63,22894,1
4096,3,BA,B,delta,64,12740,1
4096,3,BA,B,delta,65,24697,1
4096,3,BA,B,delta,66,22764,1
4096,3,BA,B,delta,67,24787,1
4096,3,BA,B,delta,68,24827,1
4096,3,BA,B,delta,69,25768,1
4096,3,BA,B,delta,70,18337,1
4096,3,BA,B,delta,71,29064,1
4096,3,BA,B,delta,72,27051,1
4096,3,BA,B,delta,73,30326,1
4096,3,BA,B,delta,74,43385,1
4096,3,BA,B,delta,75,28814,1
4096,3,BA,B,delta,76,15603,1
4096,3,BA,B,delta,77,29023,1
4096,3,BA,B,delta,78,26409,1
4096,3,BA,B,delta,79,28403,1
4096,3,BA,B,delta,80,28533,1
4096,3,BA,B,filter,0,139199,0
4096,3,BA,B,filter,1,141493,0
4096,3,BA,B,filter,2,134683,1
4096,3,BA,B,filter,3,183827,1
4096,3,BA,B,filter,4,138108,1
4096,3,BA,B,filter,5,138359,1
4096,3,BA,B,filter,6,134583,1
4096,3,BA,B,filter,7,140201,1
4096,3,BA,B,history,0,764541,1
4096,3,BA,B,history_point,0,16054,1
4096,3,BA,B,insert,0,641335,0
4096,3,BA,B,insert,1,703759,0
4096,3,BA,B,insert,2,554936,1
4096,3,BA,B,insert,3,678441,1
4096,3,BA,B,insert,4,523608,1
4096,3,BA,B,insert,5,552672,1
4096,3,BA,B,insert,6,579532,1
4096,3,BA,B,insert,7,693674,1
4096,3,BA,B,inverse,0,549567,0
4096,3,BA,B,inverse,1,613113,0
4096,3,BA,B,inverse,2,604309,1
4096,3,BA,B,inverse,3,558280,1
4096,3,BA,B,inverse,4,434604,1
4096,3,BA,B,inverse,5,488756,1
4096,3,BA,B,inverse,6,795307,1
4096,3,BA,B,inverse,7,602387,1
4096,3,BA,B,mixed,0,563428,0
4096,3,BA,B,mixed,1,483117,0
4096,3,BA,B,mixed,2,639572,1
4096,3,BA,B,mixed,3,602426,1
4096,3,BA,B,mixed,4,434674,1
4096,3,BA,B,mixed,5,447624,1
4096,3,BA,B,mixed,6,514404,1
4096,3,BA,B,mixed,7,640574,1
4096,3,BA,B,point,0,11938,0
4096,3,BA,B,point,1,5458,0
4096,3,BA,B,point,2,5238,1
4096,3,BA,B,point,3,5038,1
4096,3,BA,B,point,4,4777,1
4096,3,BA,B,point,5,4867,1
4096,3,BA,B,point,6,5318,1
4096,3,BA,B,point,7,6991,1
4096,3,BA,B,redo,0,630138,0
4096,3,BA,B,redo,1,608916,0
4096,3,BA,B,redo,2,468865,1
4096,3,BA,B,redo,3,553824,1
4096,3,BA,B,redo,4,632512,1
4096,3,BA,B,redo,5,581695,1
4096,3,BA,B,redo,6,574385,1
4096,3,BA,B,redo,7,575566,1
4096,3,BA,B,reopen,0,1084452,1
4096,3,BA,B,retry,0,21122,0
4096,3,BA,B,retry,1,15995,0
4096,3,BA,B,retry,2,18038,1
4096,3,BA,B,retry,3,17557,1
4096,3,BA,B,retry,4,15603,1
4096,3,BA,B,retry,5,15914,1
4096,3,BA,B,retry,6,21302,1
4096,3,BA,B,retry,7,17947,1
4096,3,BA,B,seed,0,42756303,1
4096,3,BA,B,top,0,344318,0
4096,3,BA,B,top,1,385741,0
4096,3,BA,B,top,2,438159,1
4096,3,BA,B,top,3,330037,1
4096,3,BA,B,top,4,330086,1
4096,3,BA,B,top,5,343917,1
4096,3,BA,B,top,6,380252,1
4096,3,BA,B,top,7,332340,1
4096,3,BA,B,update,0,523768,0
4096,3,BA,B,update,1,500503,0
4096,3,BA,B,update,2,589397,1
4096,3,BA,B,update,3,547644,1
4096,3,BA,B,update,4,454994,1
4096,3,BA,B,update,5,515606,1
4096,3,BA,B,update,6,722447,1
4096,3,BA,B,update,7,450108,1
4096,3,BA,B,watch_init,0,489797,1
4096,3,BA,A,delete,0,1056720,0
4096,3,BA,A,delete,1,1198393,0
4096,3,BA,A,delete,2,1226346,1
4096,3,BA,A,delete,3,1298665,1
4096,3,BA,A,delete,4,1180466,1
4096,3,BA,A,delete,5,1227678,1
4096,3,BA,A,delete,6,1359857,1
4096,3,BA,A,delete,7,1017181,1
4096,3,BA,A,delta,33,70456,0
4096,3,BA,A,delta,34,23115,0
4096,3,BA,A,delta,35,33430,0
4096,3,BA,A,delta,36,24988,0
4096,3,BA,A,delta,37,26019,0
4096,3,BA,A,delta,38,25949,0
4096,3,BA,A,delta,39,25738,0
4096,3,BA,A,delta,40,23866,0
4096,3,BA,A,delta,41,32518,0
4096,3,BA,A,delta,42,25458,0
4096,3,BA,A,delta,43,25188,0
4096,3,BA,A,delta,44,25618,0
4096,3,BA,A,delta,45,25128,1
4096,3,BA,A,delta,46,23906,1
4096,3,BA,A,delta,47,31157,1
4096,3,BA,A,delta,48,26139,1
4096,3,BA,A,delta,49,25398,1
4096,3,BA,A,delta,50,26350,1
4096,3,BA,A,delta,51,24567,1
4096,3,BA,A,delta,52,49424,1
4096,3,BA,A,delta,53,32028,1
4096,3,BA,A,delta,54,24367,1
4096,3,BA,A,delta,55,24187,1
4096,3,BA,A,delta,56,25798,1
4096,3,BA,A,delta,57,25438,1
4096,3,BA,A,delta,58,24827,1
4096,3,BA,A,delta,59,32669,1
4096,3,BA,A,delta,60,23686,1
4096,3,BA,A,delta,61,25188,1
4096,3,BA,A,delta,62,25769,1
4096,3,BA,A,delta,63,26730,1
4096,3,BA,A,delta,64,27301,1
4096,3,BA,A,delta,65,35864,1
4096,3,BA,A,delta,66,27412,1
4096,3,BA,A,delta,67,27010,1
4096,3,BA,A,delta,68,25969,1
4096,3,BA,A,delta,69,25489,1
4096,3,BA,A,delta,70,24116,1
4096,3,BA,A,delta,71,49124,1
4096,3,BA,A,delta,72,24436,1
4096,3,BA,A,delta,73,24297,1
4096,3,BA,A,delta,74,25318,1
4096,3,BA,A,delta,75,27251,1
4096,3,BA,A,delta,76,23766,1
4096,3,BA,A,delta,77,31417,1
4096,3,BA,A,delta,78,24447,1
4096,3,BA,A,delta,79,24317,1
4096,3,BA,A,delta,80,23936,1
4096,3,BA,A,filter,0,431960,0
4096,3,BA,A,filter,1,488154,0
4096,3,BA,A,filter,2,385069,1
4096,3,BA,A,filter,3,384279,1
4096,3,BA,A,filter,4,419751,1
4096,3,BA,A,filter,5,375334,1
4096,3,BA,A,filter,6,349676,1
4096,3,BA,A,filter,7,366792,1
4096,3,BA,A,history,0,668055,1
4096,3,BA,A,history_point,0,254693,1
4096,3,BA,A,insert,0,1182810,0
4096,3,BA,A,insert,1,1171483,0
4096,3,BA,A,insert,2,1074718,1
4096,3,BA,A,insert,3,1152995,1
4096,3,BA,A,insert,4,1124552,1
4096,3,BA,A,insert,5,1290062,1
4096,3,BA,A,insert,6,1270953,1
4096,3,BA,A,insert,7,1335269,1
4096,3,BA,A,inverse,0,1375049,0
4096,3,BA,A,inverse,1,1252224,0
4096,3,BA,A,inverse,2,1211594,1
4096,3,BA,A,inverse,3,1117842,1
4096,3,BA,A,inverse,4,1424604,1
4096,3,BA,A,inverse,5,1312294,1
4096,3,BA,A,inverse,6,1200717,1
4096,3,BA,A,inverse,7,1022749,1
4096,3,BA,A,mixed,0,1212404,0
4096,3,BA,A,mixed,1,1241819,0
4096,3,BA,A,mixed,2,1136050,1
4096,3,BA,A,mixed,3,1688191,1
4096,3,BA,A,mixed,4,1430303,1
4096,3,BA,A,mixed,5,1240827,1
4096,3,BA,A,mixed,6,1138694,1
4096,3,BA,A,mixed,7,1254148,1
4096,3,BA,A,point,0,37456,0
4096,3,BA,A,point,1,17166,0
4096,3,BA,A,point,2,20921,1
4096,3,BA,A,point,3,20060,1
4096,3,BA,A,point,4,28232,1
4096,3,BA,A,point,5,29134,1
4096,3,BA,A,point,6,25589,1
4096,3,BA,A,point,7,21132,1
4096,3,BA,A,redo,0,1151002,0
4096,3,BA,A,redo,1,1162980,0
4096,3,BA,A,redo,2,1120516,1
4096,3,BA,A,redo,3,1341679,1
4096,3,BA,A,redo,4,1240497,1
4096,3,BA,A,redo,5,1236551,1
4096,3,BA,A,redo,6,1129049,1
4096,3,BA,A,redo,7,1012073,1
4096,3,BA,A,reopen,0,29623490,1
4096,3,BA,A,retry,0,27682,0
4096,3,BA,A,retry,1,25669,0
4096,3,BA,A,retry,2,24887,1
4096,3,BA,A,retry,3,24797,1
4096,3,BA,A,retry,4,27722,1
4096,3,BA,A,retry,5,27852,1
4096,3,BA,A,retry,6,25148,1
4096,3,BA,A,retry,7,23986,1
4096,3,BA,A,seed,0,102769604,1
4096,3,BA,A,top,0,297929,0
4096,3,BA,A,top,1,309175,0
4096,3,BA,A,top,2,295324,1
4096,3,BA,A,top,3,294193,1
4096,3,BA,A,top,4,299531,1
4096,3,BA,A,top,5,297307,1
4096,3,BA,A,top,6,334684,1
4096,3,BA,A,top,7,293992,1
4096,3,BA,A,update,0,1408840,0
4096,3,BA,A,update,1,1053375,0
4096,3,BA,A,update,2,1024642,1
4096,3,BA,A,update,3,1149200,1
4096,3,BA,A,update,4,1404904,1
4096,3,BA,A,update,5,1373907,1
4096,3,BA,A,update,6,1123340,1
4096,3,BA,A,update,7,1012053,1
4096,3,BA,A,watch_init,0,3336502,1
```
### c1707-sqlite/gamma
```csv
run,op,cycle,ns
n4096-p0-cfmd,seed,-1,63189271
n4096-p0-cfmd,join,0,4120201
n4096-p0-cfmd,anti,0,1636964
n4096-p0-cfmd,mixed,0,1412456
n4096-p0-cfmd,join,1,3706758
n4096-p0-cfmd,anti,1,1589662
n4096-p0-cfmd,mixed,1,1214618
n4096-p0-cfmd,join,2,3580929
n4096-p0-cfmd,anti,2,1617454
n4096-p0-cfmd,mixed,2,1263672
n4096-p0-cfmd,join,3,3486416
n4096-p0-cfmd,anti,3,1539456
n4096-p0-cfmd,mixed,3,1262510
n4096-p0-cfmd,join,4,3485354
n4096-p0-cfmd,anti,4,1705477
n4096-p0-cfmd,mixed,4,1271874
n4096-p0-cfmd,join,5,3820980
n4096-p0-cfmd,anti,5,1584194
n4096-p0-cfmd,mixed,5,1159445
n4096-p0-cfmd,join,6,3605656
n4096-p0-cfmd,anti,6,1617555
n4096-p0-cfmd,mixed,6,1238654
n4096-p0-cfmd,join,7,3340958
n4096-p0-cfmd,anti,7,1848502
n4096-p0-cfmd,mixed,7,1328298
n4096-p0-cfmd,reopen,-1,22653862
n4096-p0-cfmd,left,-1,634635
n4096-p0-cfmd,right,-1,217697
n4096-p0-cfmd,final_join,-1,3435950
n4096-p0-cfmd,final_anti,-1,1700940
n4096-p0-cfmd,history_admit,-1,114592
n4096-p0-cfmd,history_left,-1,845352
n4096-p0-cfmd,history_right,-1,327282
n4096-p0-cfmd,history_join,-1,4029133
n4096-p0-cfmd,history_anti,-1,1735411
n4096-p0-cfmd,receipts,-1,31668
n4096-p0-sqlite,seed,-1,64084228
n4096-p0-sqlite,join,0,2550407
n4096-p0-sqlite,anti,0,1204052
n4096-p0-sqlite,mixed,0,901988
n4096-p0-sqlite,join,1,2214102
n4096-p0-sqlite,anti,1,1252415
n4096-p0-sqlite,mixed,1,837170
n4096-p0-sqlite,join,2,2263446
n4096-p0-sqlite,anti,2,1320697
n4096-p0-sqlite,mixed,2,756749
n4096-p0-sqlite,join,3,2112769
n4096-p0-sqlite,anti,3,5399646
n4096-p0-sqlite,mixed,3,892583
n4096-p0-sqlite,join,4,2159299
n4096-p0-sqlite,anti,4,1215319
n4096-p0-sqlite,mixed,4,735217
n4096-p0-sqlite,join,5,2156085
n4096-p0-sqlite,anti,5,1178163
n4096-p0-sqlite,mixed,5,784911
n4096-p0-sqlite,join,6,2157637
n4096-p0-sqlite,anti,6,1286296
n4096-p0-sqlite,mixed,6,776018
n4096-p0-sqlite,join,7,2078658
n4096-p0-sqlite,anti,7,1177542
n4096-p0-sqlite,mixed,7,822548
n4096-p0-sqlite,reopen,-1,1208718
n4096-p0-sqlite,left,-1,507333
n4096-p0-sqlite,right,-1,174863
n4096-p0-sqlite,final_join,-1,2122685
n4096-p0-sqlite,final_anti,-1,1188979
n4096-p0-sqlite,history_admit,-1,3552867
n4096-p0-sqlite,history_left,-1,1008388
n4096-p0-sqlite,history_right,-1,292149
n4096-p0-sqlite,history_join,-1,2064998
n4096-p0-sqlite,history_anti,-1,1435901
n4096-p0-sqlite,receipts,-1,24086
n4096-p1-cfmd,seed,-1,64595662
n4096-p1-cfmd,join,0,4310567
n4096-p1-cfmd,anti,0,1756634
n4096-p1-cfmd,mixed,0,1564264
n4096-p1-cfmd,join,1,3453477
n4096-p1-cfmd,anti,1,1616323
n4096-p1-cfmd,mixed,1,1372205
n4096-p1-cfmd,join,2,3587328
n4096-p1-cfmd,anti,2,2322956
n4096-p1-cfmd,mixed,2,1508319
n4096-p1-cfmd,join,3,3707219
n4096-p1-cfmd,anti,3,1626648
n4096-p1-cfmd,mixed,3,1440969
n4096-p1-cfmd,join,4,3385144
n4096-p1-cfmd,anti,4,1678255
n4096-p1-cfmd,mixed,4,1534970
n4096-p1-cfmd,join,5,3567770
n4096-p1-cfmd,anti,5,1636011
n4096-p1-cfmd,mixed,5,1251223
n4096-p1-cfmd,join,6,3435119
n4096-p1-cfmd,anti,6,1734050
n4096-p1-cfmd,mixed,6,1279736
n4096-p1-cfmd,join,7,3712027
n4096-p1-cfmd,anti,7,1808742
n4096-p1-cfmd,mixed,7,1634569
n4096-p1-cfmd,reopen,-1,22254980
n4096-p1-cfmd,left,-1,601655
n4096-p1-cfmd,right,-1,242015
n4096-p1-cfmd,final_join,-1,3434609
n4096-p1-cfmd,final_anti,-1,1595772
n4096-p1-cfmd,history_admit,-1,142675
n4096-p1-cfmd,history_left,-1,739052
n4096-p1-cfmd,history_right,-1,406432
n4096-p1-cfmd,history_join,-1,4173722
n4096-p1-cfmd,history_anti,-1,2292870
n4096-p1-cfmd,receipts,-1,85458
n4096-p1-sqlite,seed,-1,61882585
n4096-p1-sqlite,join,0,2620504
n4096-p1-sqlite,anti,0,1193666
n4096-p1-sqlite,mixed,0,718181
n4096-p1-sqlite,join,1,2377147
n4096-p1-sqlite,anti,1,1254708
n4096-p1-sqlite,mixed,1,780344
n4096-p1-sqlite,join,2,2340322
n4096-p1-sqlite,anti,2,1384023
n4096-p1-sqlite,mixed,2,760004
n4096-p1-sqlite,join,3,2183135
n4096-p1-sqlite,anti,3,1185384
n4096-p1-sqlite,mixed,3,682768
n4096-p1-sqlite,join,4,2202715
n4096-p1-sqlite,anti,4,1197612
n4096-p1-sqlite,mixed,4,794085
n4096-p1-sqlite,join,5,2044327
n4096-p1-sqlite,anti,5,1206345
n4096-p1-sqlite,mixed,5,807595
n4096-p1-sqlite,join,6,2363326
n4096-p1-sqlite,anti,6,1255910
n4096-p1-sqlite,mixed,6,995418
n4096-p1-sqlite,join,7,2128663
n4096-p1-sqlite,anti,7,1239415
n4096-p1-sqlite,mixed,7,811942
n4096-p1-sqlite,reopen,-1,1508711
n4096-p1-sqlite,left,-1,755357
n4096-p1-sqlite,right,-1,241573
n4096-p1-sqlite,final_join,-1,2189655
n4096-p1-sqlite,final_anti,-1,1263711
n4096-p1-sqlite,history_admit,-1,3751676
n4096-p1-sqlite,history_left,-1,949930
n4096-p1-sqlite,history_right,-1,315695
n4096-p1-sqlite,history_join,-1,2155524
n4096-p1-sqlite,history_anti,-1,1216651
n4096-p1-sqlite,receipts,-1,20310
n4096-p2-cfmd,seed,-1,65479304
n4096-p2-cfmd,join,0,3841270
n4096-p2-cfmd,anti,0,1776614
n4096-p2-cfmd,mixed,0,1641391
n4096-p2-cfmd,join,1,3714830
n4096-p2-cfmd,anti,1,1624685
n4096-p2-cfmd,mixed,1,1228850
n4096-p2-cfmd,join,2,3625206
n4096-p2-cfmd,anti,2,1617174
n4096-p2-cfmd,mixed,2,1253576
n4096-p2-cfmd,join,3,3323832
n4096-p2-cfmd,anti,3,1788732
n4096-p2-cfmd,mixed,3,1428730
n4096-p2-cfmd,join,4,3665425
n4096-p2-cfmd,anti,4,1628541
n4096-p2-cfmd,mixed,4,1470974
n4096-p2-cfmd,join,5,3321588
n4096-p2-cfmd,anti,5,1645046
n4096-p2-cfmd,mixed,5,1406116
n4096-p2-cfmd,join,6,3551194
n4096-p2-cfmd,anti,6,1962784
n4096-p2-cfmd,mixed,6,1716363
n4096-p2-cfmd,join,7,3810885
n4096-p2-cfmd,anti,7,1806148
n4096-p2-cfmd,mixed,7,1514288
n4096-p2-cfmd,reopen,-1,40401078
n4096-p2-cfmd,left,-1,2472220
n4096-p2-cfmd,right,-1,879153
n4096-p2-cfmd,final_join,-1,13658944
n4096-p2-cfmd,final_anti,-1,7701369
n4096-p2-cfmd,history_admit,-1,3258764
n4096-p2-cfmd,history_left,-1,4992654
n4096-p2-cfmd,history_right,-1,11035386
n4096-p2-cfmd,history_join,-1,31801678
n4096-p2-cfmd,history_anti,-1,38696924
n4096-p2-cfmd,receipts,-1,2103256
n4096-p2-sqlite,seed,-1,75241390
n4096-p2-sqlite,join,0,2437313
n4096-p2-sqlite,anti,0,1254014
n4096-p2-sqlite,mixed,0,796256
n4096-p2-sqlite,join,1,2646397
n4096-p2-sqlite,anti,1,1291321
n4096-p2-sqlite,mixed,1,852451
n4096-p2-sqlite,join,2,2426637
n4096-p2-sqlite,anti,2,1240124
n4096-p2-sqlite,mixed,2,836251
n4096-p2-sqlite,join,3,2107146
n4096-p2-sqlite,anti,3,1204070
n4096-p2-sqlite,mixed,3,869983
n4096-p2-sqlite,join,4,3314671
n4096-p2-sqlite,anti,4,1329208
n4096-p2-sqlite,mixed,4,1027985
n4096-p2-sqlite,join,5,2341609
n4096-p2-sqlite,anti,5,1298501
n4096-p2-sqlite,mixed,5,989137
n4096-p2-sqlite,join,6,2257062
n4096-p2-sqlite,anti,6,1292283
n4096-p2-sqlite,mixed,6,870708
n4096-p2-sqlite,join,7,2138234
n4096-p2-sqlite,anti,7,1442118
n4096-p2-sqlite,mixed,7,950178
n4096-p2-sqlite,reopen,-1,1631242
n4096-p2-sqlite,left,-1,614374
n4096-p2-sqlite,right,-1,185448
n4096-p2-sqlite,final_join,-1,2402290
n4096-p2-sqlite,final_anti,-1,1423259
n4096-p2-sqlite,history_admit,-1,3954654
n4096-p2-sqlite,history_left,-1,1076218
n4096-p2-sqlite,history_right,-1,718130
n4096-p2-sqlite,history_join,-1,3264647
n4096-p2-sqlite,history_anti,-1,1181156
n4096-p2-sqlite,receipts,-1,21953
n4096-p3-cfmd,seed,-1,87272496
n4096-p3-cfmd,join,0,8222378
n4096-p3-cfmd,anti,0,1723100
n4096-p3-cfmd,mixed,0,2043842
n4096-p3-cfmd,join,1,3376836
n4096-p3-cfmd,anti,1,1684702
n4096-p3-cfmd,mixed,1,2110457
n4096-p3-cfmd,join,2,3720021
n4096-p3-cfmd,anti,2,1740586
n4096-p3-cfmd,mixed,2,2247794
n4096-p3-cfmd,join,3,3612990
n4096-p3-cfmd,anti,3,1669239
n4096-p3-cfmd,mixed,3,1818738
n4096-p3-cfmd,join,4,3518798
n4096-p3-cfmd,anti,4,1572965
n4096-p3-cfmd,mixed,4,1673600
n4096-p3-cfmd,join,5,3537738
n4096-p3-cfmd,anti,5,1586134
n4096-p3-cfmd,mixed,5,1642950
n4096-p3-cfmd,join,6,3350546
n4096-p3-cfmd,anti,6,1523530
n4096-p3-cfmd,mixed,6,1915284
n4096-p3-cfmd,join,7,3291648
n4096-p3-cfmd,anti,7,1582328
n4096-p3-cfmd,mixed,7,1503520
n4096-p3-cfmd,reopen,-1,21739905
n4096-p3-cfmd,left,-1,612601
n4096-p3-cfmd,right,-1,218018
n4096-p3-cfmd,final_join,-1,3591638
n4096-p3-cfmd,final_anti,-1,1563390
n4096-p3-cfmd,history_admit,-1,148013
n4096-p3-cfmd,history_left,-1,702025
n4096-p3-cfmd,history_right,-1,309285
n4096-p3-cfmd,history_join,-1,3503045
n4096-p3-cfmd,history_anti,-1,1750811
n4096-p3-cfmd,receipts,-1,40851
n4096-p3-sqlite,seed,-1,66562759
n4096-p3-sqlite,join,0,2563563
n4096-p3-sqlite,anti,0,1174865
n4096-p3-sqlite,mixed,0,1166413
n4096-p3-sqlite,join,1,2197243
n4096-p3-sqlite,anti,1,1420815
n4096-p3-sqlite,mixed,1,2035385
n4096-p3-sqlite,join,2,2409492
n4096-p3-sqlite,anti,2,1148146
n4096-p3-sqlite,mixed,2,830548
n4096-p3-sqlite,join,3,2050432
n4096-p3-sqlite,anti,3,1151721
n4096-p3-sqlite,mixed,3,942797
n4096-p3-sqlite,join,4,2404815
n4096-p3-sqlite,anti,4,1163249
n4096-p3-sqlite,mixed,4,840323
n4096-p3-sqlite,join,5,2265325
n4096-p3-sqlite,anti,5,1143369
n4096-p3-sqlite,mixed,5,1029687
n4096-p3-sqlite,join,6,2533348
n4096-p3-sqlite,anti,6,1152692
n4096-p3-sqlite,mixed,6,1253394
n4096-p3-sqlite,join,7,2635612
n4096-p3-sqlite,anti,7,1201556
n4096-p3-sqlite,mixed,7,798450
n4096-p3-sqlite,reopen,-1,1453484
n4096-p3-sqlite,left,-1,560703
n4096-p3-sqlite,right,-1,183926
n4096-p3-sqlite,final_join,-1,3909596
n4096-p3-sqlite,final_anti,-1,1135247
n4096-p3-sqlite,history_admit,-1,3536836
n4096-p3-sqlite,history_left,-1,1048606
n4096-p3-sqlite,history_right,-1,300391
n4096-p3-sqlite,history_join,-1,2067919
n4096-p3-sqlite,history_anti,-1,1182036
n4096-p3-sqlite,receipts,-1,17636
```
### c1707-previous/scalar, SHA256 d52d4538f984fb7de4e0911e97f960ac0323ad31c1c147f91ec47244985c18cf
```csv
n,pair,order,engine,op,cycle,ns,included
4096,0,AB,A,delete,0,1122738,0
4096,0,AB,A,delete,1,1431892,0
4096,0,AB,A,delete,2,1142667,1
4096,0,AB,A,delete,3,1321607,1
4096,0,AB,A,delete,4,1198662,1
4096,0,AB,A,delete,5,1131691,1
4096,0,AB,A,delete,6,1267435,1
4096,0,AB,A,delete,7,1263930,1
4096,0,AB,A,delta,33,50436,0
4096,0,AB,A,delta,34,27512,0
4096,0,AB,A,delta,35,37737,0
4096,0,AB,A,delta,36,29214,0
4096,0,AB,A,delta,37,29505,0
4096,0,AB,A,delta,38,26841,0
4096,0,AB,A,delta,39,25799,0
4096,0,AB,A,delta,40,24747,0
4096,0,AB,A,delta,41,48743,0
4096,0,AB,A,delta,42,25879,0
4096,0,AB,A,delta,43,26900,0
4096,0,AB,A,delta,44,27371,0
4096,0,AB,A,delta,45,25919,1
4096,0,AB,A,delta,46,24948,1
4096,0,AB,A,delta,47,33070,1
4096,0,AB,A,delta,48,25398,1
4096,0,AB,A,delta,49,26740,1
4096,0,AB,A,delta,50,25398,1
4096,0,AB,A,delta,51,25669,1
4096,0,AB,A,delta,52,27821,1
4096,0,AB,A,delta,53,49094,1
4096,0,AB,A,delta,54,28533,1
4096,0,AB,A,delta,55,26389,1
4096,0,AB,A,delta,56,25509,1
4096,0,AB,A,delta,57,27101,1
4096,0,AB,A,delta,58,23576,1
4096,0,AB,A,delta,59,32449,1
4096,0,AB,A,delta,60,25107,1
4096,0,AB,A,delta,61,26089,1
4096,0,AB,A,delta,62,25588,1
4096,0,AB,A,delta,63,51678,1
4096,0,AB,A,delta,64,26499,1
4096,0,AB,A,delta,65,31928,1
4096,0,AB,A,delta,66,24036,1
4096,0,AB,A,delta,67,24808,1
4096,0,AB,A,delta,68,25188,1
4096,0,AB,A,delta,69,25318,1
4096,0,AB,A,delta,70,23205,1
4096,0,AB,A,delta,71,32078,1
4096,0,AB,A,delta,72,24476,1
4096,0,AB,A,delta,73,25198,1
4096,0,AB,A,delta,74,24737,1
4096,0,AB,A,delta,75,25408,1
4096,0,AB,A,delta,76,24076,1
4096,0,AB,A,delta,77,32309,1
4096,0,AB,A,delta,78,23625,1
4096,0,AB,A,delta,79,25729,1
4096,0,AB,A,delta,80,26610,1
4096,0,AB,A,filter,0,379781,0
4096,0,AB,A,filter,1,429265,0
4096,0,AB,A,filter,2,356957,1
4096,0,AB,A,filter,3,359600,1
4096,0,AB,A,filter,4,382055,1
4096,0,AB,A,filter,5,396757,1
4096,0,AB,A,filter,6,402976,1
4096,0,AB,A,filter,7,342875,1
4096,0,AB,A,history,0,714684,1
4096,0,AB,A,history_point,0,279520,1
4096,0,AB,A,insert,0,1344982,0
4096,0,AB,A,insert,1,1217690,0
4096,0,AB,A,insert,2,1194135,1
4096,0,AB,A,insert,3,1326895,1
4096,0,AB,A,insert,4,1445021,1
4096,0,AB,A,insert,5,1324100,1
4096,0,AB,A,insert,6,1086893,1
4096,0,AB,A,insert,7,1475087,1
4096,0,AB,A,inverse,0,1343980,0
4096,0,AB,A,inverse,1,1392563,0
4096,0,AB,A,inverse,2,1558032,1
4096,0,AB,A,inverse,3,1391651,1
4096,0,AB,A,inverse,4,1311571,1
4096,0,AB,A,inverse,5,1294886,1
4096,0,AB,A,inverse,6,1175547,1
4096,0,AB,A,inverse,7,1334305,1
4096,0,AB,A,mixed,0,1308156,0
4096,0,AB,A,mixed,1,1295598,0
4096,0,AB,A,mixed,2,1661588,1
4096,0,AB,A,mixed,3,1434035,1
4096,0,AB,A,mixed,4,1208216,1
4096,0,AB,A,mixed,5,1342437,1
4096,0,AB,A,mixed,6,1352182,1
4096,0,AB,A,mixed,7,1404361,1
4096,0,AB,A,point,0,31978,0
4096,0,AB,A,point,1,24277,0
4096,0,AB,A,point,2,25639,1
4096,0,AB,A,point,3,20541,1
4096,0,AB,A,point,4,22554,1
4096,0,AB,A,point,5,26740,1
4096,0,AB,A,point,6,18017,1
4096,0,AB,A,point,7,25609,1
4096,0,AB,A,redo,0,1292823,0
4096,0,AB,A,redo,1,1422558,0
4096,0,AB,A,redo,2,1541006,1
4096,0,AB,A,redo,3,1243298,1
4096,0,AB,A,redo,4,1332944,1
4096,0,AB,A,redo,5,1276188,1
4096,0,AB,A,redo,6,1178211,1
4096,0,AB,A,redo,7,1294856,1
4096,0,AB,A,reopen,0,36438726,1
4096,0,AB,A,retry,0,29103,0
4096,0,AB,A,retry,1,25899,0
4096,0,AB,A,retry,2,25048,1
4096,0,AB,A,retry,3,28923,1
4096,0,AB,A,retry,4,28683,1
4096,0,AB,A,retry,5,218038,1
4096,0,AB,A,retry,6,25719,1
4096,0,AB,A,retry,7,25708,1
4096,0,AB,A,seed,0,121761002,1
4096,0,AB,A,top,0,339900,0
4096,0,AB,A,top,1,307082,0
4096,0,AB,A,top,2,307161,1
4096,0,AB,A,top,3,326130,1
4096,0,AB,A,top,4,295424,1
4096,0,AB,A,top,5,296215,1
4096,0,AB,A,top,6,309405,1
4096,0,AB,A,top,7,313522,1
4096,0,AB,A,update,0,1316018,0
4096,0,AB,A,update,1,1284921,0
4096,0,AB,A,update,2,1194285,1
4096,0,AB,A,update,3,1331531,1
4096,0,AB,A,update,4,1339734,1
4096,0,AB,A,update,5,1252823,1
4096,0,AB,A,update,6,1320415,1
4096,0,AB,A,update,7,1250200,1
4096,0,AB,A,watch_init,0,2217473,1
4096,0,AB,B,delete,0,1062277,0
4096,0,AB,B,delete,1,1273544,0
4096,0,AB,B,delete,2,1647827,1
4096,0,AB,B,delete,3,1231712,1
4096,0,AB,B,delete,4,1381797,1
4096,0,AB,B,delete,5,1365483,1
4096,0,AB,B,delete,6,1305502,1
4096,0,AB,B,delete,7,1409769,1
4096,0,AB,B,delta,33,84697,0
4096,0,AB,B,delta,34,60311,0
4096,0,AB,B,delta,35,54873,0
4096,0,AB,B,delta,36,25388,0
4096,0,AB,B,delta,37,26109,0
4096,0,AB,B,delta,38,28253,0
4096,0,AB,B,delta,39,29254,0
4096,0,AB,B,delta,40,26740,0
4096,0,AB,B,delta,41,59159,0
4096,0,AB,B,delta,42,26080,0
4096,0,AB,B,delta,43,26490,0
4096,0,AB,B,delta,44,28253,0
4096,0,AB,B,delta,45,27582,1
4096,0,AB,B,delta,46,28663,1
4096,0,AB,B,delta,47,35203,1
4096,0,AB,B,delta,48,26510,1
4096,0,AB,B,delta,49,29895,1
4096,0,AB,B,delta,50,65068,1
4096,0,AB,B,delta,51,32379,1
4096,0,AB,B,delta,52,26009,1
4096,0,AB,B,delta,53,34932,1
4096,0,AB,B,delta,54,26450,1
4096,0,AB,B,delta,55,26130,1
4096,0,AB,B,delta,56,27131,1
4096,0,AB,B,delta,57,25658,1
4096,0,AB,B,delta,58,23345,1
4096,0,AB,B,delta,59,40972,1
4096,0,AB,B,delta,60,26771,1
4096,0,AB,B,delta,61,87862,1
4096,0,AB,B,delta,62,28553,1
4096,0,AB,B,delta,63,26690,1
4096,0,AB,B,delta,64,25128,1
4096,0,AB,B,delta,65,34162,1
4096,0,AB,B,delta,66,25128,1
4096,0,AB,B,delta,67,41212,1
4096,0,AB,B,delta,68,25459,1
4096,0,AB,B,delta,69,25499,1
4096,0,AB,B,delta,70,26980,1
4096,0,AB,B,delta,71,33841,1
4096,0,AB,B,delta,72,47722,1
4096,0,AB,B,delta,73,24838,1
4096,0,AB,B,delta,74,41322,1
4096,0,AB,B,delta,75,25108,1
4096,0,AB,B,delta,76,24256,1
4096,0,AB,B,delta,77,33981,1
4096,0,AB,B,delta,78,24987,1
4096,0,AB,B,delta,79,33280,1
4096,0,AB,B,delta,80,24987,1
4096,0,AB,B,filter,0,430807,0
4096,0,AB,B,filter,1,427302,0
4096,0,AB,B,filter,2,396465,1
4096,0,AB,B,filter,3,496316,1
4096,0,AB,B,filter,4,366851,1
4096,0,AB,B,filter,5,449666,1
4096,0,AB,B,filter,6,375905,1
4096,0,AB,B,filter,7,362595,1
4096,0,AB,B,history,0,791209,1
4096,0,AB,B,history_point,0,317026,1
4096,0,AB,B,insert,0,3048972,0
4096,0,AB,B,insert,1,1412633,0
4096,0,AB,B,insert,2,1230735,1
4096,0,AB,B,insert,3,2291965,1
4096,0,AB,B,insert,4,1219984,1
4096,0,AB,B,insert,5,1301787,1
4096,0,AB,B,insert,6,1176268,1
4096,0,AB,B,insert,7,1454136,1
4096,0,AB,B,inverse,0,1461777,0
4096,0,AB,B,inverse,1,1273584,0
4096,0,AB,B,inverse,2,2019746,1
4096,0,AB,B,inverse,3,1306173,1
4096,0,AB,B,inverse,4,1345782,1
4096,0,AB,B,inverse,5,1439764,1
4096,0,AB,B,inverse,6,1490561,1
4096,0,AB,B,inverse,7,1491427,1
4096,0,AB,B,mixed,0,1571302,0
4096,0,AB,B,mixed,1,1616770,0
4096,0,AB,B,mixed,2,1454821,1
4096,0,AB,B,mixed,3,1357921,1
4096,0,AB,B,mixed,4,3685349,1
4096,0,AB,B,mixed,5,2053787,1
4096,0,AB,B,mixed,6,1846355,1
4096,0,AB,B,mixed,7,1720146,1
4096,0,AB,B,point,0,42223,0
4096,0,AB,B,point,1,26941,0
4096,0,AB,B,point,2,32629,1
4096,0,AB,B,point,3,233361,1
4096,0,AB,B,point,4,27772,1
4096,0,AB,B,point,5,29865,1
4096,0,AB,B,point,6,26550,1
4096,0,AB,B,point,7,31807,1
4096,0,AB,B,redo,0,1261251,0
4096,0,AB,B,redo,1,1299202,0
4096,0,AB,B,redo,2,5088208,1
4096,0,AB,B,redo,3,1240495,1
4096,0,AB,B,redo,4,1350459,1
4096,0,AB,B,redo,5,1248316,1
4096,0,AB,B,redo,6,1454015,1
4096,0,AB,B,redo,7,1514181,1
4096,0,AB,B,reopen,0,31595028,1
4096,0,AB,B,retry,0,26089,0
4096,0,AB,B,retry,1,28092,0
4096,0,AB,B,retry,2,33190,1
4096,0,AB,B,retry,3,24777,1
4096,0,AB,B,retry,4,23795,1
4096,0,AB,B,retry,5,24677,1
4096,0,AB,B,retry,6,29655,1
4096,0,AB,B,retry,7,26060,1
4096,0,AB,B,seed,0,153279735,1
4096,0,AB,B,top,0,337848,0
4096,0,AB,B,top,1,361964,0
4096,0,AB,B,top,2,293351,1
4096,0,AB,B,top,3,760083,1
4096,0,AB,B,top,4,365690,1
4096,0,AB,B,top,5,312710,1
4096,0,AB,B,top,6,328143,1
4096,0,AB,B,top,7,309915,1
4096,0,AB,B,update,0,1338392,0
4096,0,AB,B,update,1,1476499,0
4096,0,AB,B,update,2,3328508,1
4096,0,AB,B,update,3,1258171,1
4096,0,AB,B,update,4,1177399,1
4096,0,AB,B,update,5,1118902,1
4096,0,AB,B,update,6,3245949,1
4096,0,AB,B,update,7,1483880,1
4096,0,AB,B,watch_init,0,3071546,1
4096,1,BA,B,delete,0,1206924,0
4096,1,BA,B,delete,1,1664377,0
4096,1,BA,B,delete,2,1340925,1
4096,1,BA,B,delete,3,1126273,1
4096,1,BA,B,delete,4,1141205,1
4096,1,BA,B,delete,5,1188231,1
4096,1,BA,B,delete,6,1237840,1
4096,1,BA,B,delete,7,1219233,1
4096,1,BA,B,delta,33,59620,0
4096,1,BA,B,delta,34,33250,0
4096,1,BA,B,delta,35,43626,0
4096,1,BA,B,delta,36,27862,0
4096,1,BA,B,delta,37,27882,0
4096,1,BA,B,delta,38,28683,0
4096,1,BA,B,delta,39,33180,0
4096,1,BA,B,delta,40,31207,0
4096,1,BA,B,delta,41,39710,0
4096,1,BA,B,delta,42,29374,0
4096,1,BA,B,delta,43,25759,0
4096,1,BA,B,delta,44,50706,0
4096,1,BA,B,delta,45,26731,1
4096,1,BA,B,delta,46,25819,1
4096,1,BA,B,delta,47,33340,1
4096,1,BA,B,delta,48,25338,1
4096,1,BA,B,delta,49,25459,1
4096,1,BA,B,delta,50,25909,1
4096,1,BA,B,delta,51,25639,1
4096,1,BA,B,delta,52,25278,1
4096,1,BA,B,delta,53,33951,1
4096,1,BA,B,delta,54,23896,1
4096,1,BA,B,delta,55,24366,1
4096,1,BA,B,delta,56,26380,1
4096,1,BA,B,delta,57,26620,1
4096,1,BA,B,delta,58,24217,1
4096,1,BA,B,delta,59,34952,1
4096,1,BA,B,delta,60,24477,1
4096,1,BA,B,delta,61,25107,1
4096,1,BA,B,delta,62,93471,1
4096,1,BA,B,delta,63,24727,1
4096,1,BA,B,delta,64,42974,1
4096,1,BA,B,delta,65,33951,1
4096,1,BA,B,delta,66,25068,1
4096,1,BA,B,delta,67,25007,1
4096,1,BA,B,delta,68,24537,1
4096,1,BA,B,delta,69,26560,1
4096,1,BA,B,delta,70,25478,1
4096,1,BA,B,delta,71,132278,1
4096,1,BA,B,delta,72,24717,1
4096,1,BA,B,delta,73,27031,1
4096,1,BA,B,delta,74,25208,1
4096,1,BA,B,delta,75,25088,1
4096,1,BA,B,delta,76,24076,1
4096,1,BA,B,delta,77,32219,1
4096,1,BA,B,delta,78,24116,1
4096,1,BA,B,delta,79,23665,1
4096,1,BA,B,delta,80,29114,1
4096,1,BA,B,filter,0,548114,0
4096,1,BA,B,filter,1,426832,0
4096,1,BA,B,filter,2,450707,1
4096,1,BA,B,filter,3,370497,1
4096,1,BA,B,filter,4,358099,1
4096,1,BA,B,filter,5,387622,1
4096,1,BA,B,filter,6,360963,1
4096,1,BA,B,filter,7,357988,1
4096,1,BA,B,history,0,808315,1
4096,1,BA,B,history_point,0,268724,1
4096,1,BA,B,insert,0,2925272,0
4096,1,BA,B,insert,1,1809110,0
4096,1,BA,B,insert,2,1599424,1
4096,1,BA,B,insert,3,1241165,1
4096,1,BA,B,insert,4,1465092,1
4096,1,BA,B,insert,5,1266454,1
4096,1,BA,B,insert,6,1226559,1
4096,1,BA,B,insert,7,1251296,1
4096,1,BA,B,inverse,0,1269969,0
4096,1,BA,B,inverse,1,1494736,0
4096,1,BA,B,inverse,2,1343604,1
4096,1,BA,B,inverse,3,1208036,1
4096,1,BA,B,inverse,4,1332693,1
4096,1,BA,B,inverse,5,1190635,1
4096,1,BA,B,inverse,6,1260545,1
4096,1,BA,B,inverse,7,1415166,1
4096,1,BA,B,mixed,0,1745218,0
4096,1,BA,B,mixed,1,1764112,0
4096,1,BA,B,mixed,2,1605583,1
4096,1,BA,B,mixed,3,1283229,1
4096,1,BA,B,mixed,4,1414396,1
4096,1,BA,B,mixed,5,1383520,1
4096,1,BA,B,mixed,6,1317220,1
4096,1,BA,B,mixed,7,1213113,1
4096,1,BA,B,point,0,144848,0
4096,1,BA,B,point,1,32579,0
4096,1,BA,B,point,2,32359,1
4096,1,BA,B,point,3,44347,1
4096,1,BA,B,point,4,22784,1
4096,1,BA,B,point,5,28242,1
4096,1,BA,B,point,6,25769,1
4096,1,BA,B,point,7,27841,1
4096,1,BA,B,redo,0,1390140,0
4096,1,BA,B,redo,1,1731442,0
4096,1,BA,B,redo,2,1569609,1
4096,1,BA,B,redo,3,1296859,1
4096,1,BA,B,redo,4,1260314,1
4096,1,BA,B,redo,5,1147595,1
4096,1,BA,B,redo,6,1316860,1
4096,1,BA,B,redo,7,1302938,1
4096,1,BA,B,reopen,0,38517252,1
4096,1,BA,B,retry,0,46149,0
4096,1,BA,B,retry,1,35984,0
4096,1,BA,B,retry,2,25168,1
4096,1,BA,B,retry,3,25438,1
4096,1,BA,B,retry,4,26740,1
4096,1,BA,B,retry,5,26420,1
4096,1,BA,B,retry,6,25227,1
4096,1,BA,B,retry,7,25368,1
4096,1,BA,B,seed,0,108579359,1
4096,1,BA,B,top,0,383136,0
4096,1,BA,B,top,1,380171,0
4096,1,BA,B,top,2,380141,1
4096,1,BA,B,top,3,297316,1
4096,1,BA,B,top,4,342094,1
4096,1,BA,B,top,5,298037,1
4096,1,BA,B,top,6,293531,1
4096,1,BA,B,top,7,306721,1
4096,1,BA,B,update,0,2057373,0
4096,1,BA,B,update,1,2635442,0
4096,1,BA,B,update,2,1385663,1
4096,1,BA,B,update,3,1157220,1
4096,1,BA,B,update,4,1342588,1
4096,1,BA,B,update,5,1107264,1
4096,1,BA,B,update,6,1297931,1
4096,1,BA,B,update,7,1142847,1
4096,1,BA,B,watch_init,0,16586899,1
4096,1,BA,A,delete,0,1250379,0
4096,1,BA,A,delete,1,1364902,0
4096,1,BA,A,delete,2,1183970,1
4096,1,BA,A,delete,3,1286444,1
4096,1,BA,A,delete,4,1124620,1
4096,1,BA,A,delete,5,1339113,1
4096,1,BA,A,delete,6,1353134,1
4096,1,BA,A,delete,7,1388497,1
4096,1,BA,A,delta,33,99279,0
4096,1,BA,A,delta,34,228233,0
4096,1,BA,A,delta,35,80541,0
4096,1,BA,A,delta,36,30165,0
4096,1,BA,A,delta,37,30355,0
4096,1,BA,A,delta,38,49164,0
4096,1,BA,A,delta,39,29905,0
4096,1,BA,A,delta,40,28033,0
4096,1,BA,A,delta,41,39890,0
4096,1,BA,A,delta,42,28533,0
4096,1,BA,A,delta,43,28974,0
4096,1,BA,A,delta,44,29214,0
4096,1,BA,A,delta,45,29384,1
4096,1,BA,A,delta,46,27301,1
4096,1,BA,A,delta,47,37827,1
4096,1,BA,A,delta,48,28823,1
4096,1,BA,A,delta,49,28963,1
4096,1,BA,A,delta,50,29815,1
4096,1,BA,A,delta,51,51658,1
4096,1,BA,A,delta,52,27712,1
4096,1,BA,A,delta,53,40130,1
4096,1,BA,A,delta,54,29584,1
4096,1,BA,A,delta,55,29804,1
4096,1,BA,A,delta,56,29745,1
4096,1,BA,A,delta,57,28413,1
4096,1,BA,A,delta,58,28022,1
4096,1,BA,A,delta,59,36605,1
4096,1,BA,A,delta,60,27482,1
4096,1,BA,A,delta,61,29495,1
4096,1,BA,A,delta,62,28823,1
4096,1,BA,A,delta,63,29214,1
4096,1,BA,A,delta,64,27180,1
4096,1,BA,A,delta,65,34091,1
4096,1,BA,A,delta,66,28432,1
4096,1,BA,A,delta,67,28152,1
4096,1,BA,A,delta,68,28362,1
4096,1,BA,A,delta,69,82413,1
4096,1,BA,A,delta,70,28402,1
4096,1,BA,A,delta,71,38558,1
4096,1,BA,A,delta,72,28543,1
4096,1,BA,A,delta,73,29544,1
4096,1,BA,A,delta,74,29544,1
4096,1,BA,A,delta,75,25708,1
4096,1,BA,A,delta,76,25128,1
4096,1,BA,A,delta,77,35133,1
4096,1,BA,A,delta,78,24688,1
4096,1,BA,A,delta,79,25859,1
4096,1,BA,A,delta,80,26329,1
4096,1,BA,A,filter,0,788055,0
4096,1,BA,A,filter,1,412079,0
4096,1,BA,A,filter,2,507763,1
4096,1,BA,A,filter,3,519731,1
4096,1,BA,A,filter,4,444038,1
4096,1,BA,A,filter,5,429566,1
4096,1,BA,A,filter,6,579961,1
4096,1,BA,A,filter,7,427132,1
4096,1,BA,A,history,0,796597,1
4096,1,BA,A,history_point,0,1184972,1
4096,1,BA,A,insert,0,1930511,0
4096,1,BA,A,insert,1,1137009,0
4096,1,BA,A,insert,2,1188797,1
4096,1,BA,A,insert,3,1363440,1
4096,1,BA,A,insert,4,1181746,1
4096,1,BA,A,insert,5,1287555,1
4096,1,BA,A,insert,6,1575688,1
4096,1,BA,A,insert,7,1377661,1
4096,1,BA,A,inverse,0,1999305,0
4096,1,BA,A,inverse,1,1444040,0
4096,1,BA,A,inverse,2,1341656,1
4096,1,BA,A,inverse,3,1226814,1
4096,1,BA,A,inverse,4,1381737,1
4096,1,BA,A,inverse,5,1158901,1
4096,1,BA,A,inverse,6,1424672,1
4096,1,BA,A,inverse,7,1330610,1
4096,1,BA,A,mixed,0,1771092,0
4096,1,BA,A,mixed,1,1785243,0
4096,1,BA,A,mixed,2,1288577,1
4096,1,BA,A,mixed,3,1393254,1
4096,1,BA,A,mixed,4,1253324,1
4096,1,BA,A,mixed,5,1769720,1
4096,1,BA,A,mixed,6,1745284,1
4096,1,BA,A,mixed,7,1487145,1
4096,1,BA,A,point,0,408434,0
4096,1,BA,A,point,1,21593,0
4096,1,BA,A,point,2,24226,1
4096,1,BA,A,point,3,17537,1
4096,1,BA,A,point,4,28143,1
4096,1,BA,A,point,5,106200,1
4096,1,BA,A,point,6,27772,1
4096,1,BA,A,point,7,30245,1
4096,1,BA,A,redo,0,1521617,0
4096,1,BA,A,redo,1,1300464,0
4096,1,BA,A,redo,2,1267836,1
4096,1,BA,A,redo,3,1157209,1
4096,1,BA,A,redo,4,1205472,1
4096,1,BA,A,redo,5,1267275,1
4096,1,BA,A,redo,6,1680897,1
4096,1,BA,A,redo,7,1664172,1
4096,1,BA,A,reopen,0,32252315,1
4096,1,BA,A,retry,0,27502,0
4096,1,BA,A,retry,1,29524,0
4096,1,BA,A,retry,2,28283,1
4096,1,BA,A,retry,3,28533,1
4096,1,BA,A,retry,4,29785,1
4096,1,BA,A,retry,5,45669,1
4096,1,BA,A,retry,6,30405,1
4096,1,BA,A,retry,7,25979,1
4096,1,BA,A,seed,0,464496594,1
4096,1,BA,A,top,0,380001,0
4096,1,BA,A,top,1,348554,0
4096,1,BA,A,top,2,300602,1
4096,1,BA,A,top,3,297037,1
4096,1,BA,A,top,4,294573,1
4096,1,BA,A,top,5,295344,1
4096,1,BA,A,top,6,421443,1
4096,1,BA,A,top,7,310367,1
4096,1,BA,A,update,0,1817201,0
4096,1,BA,A,update,1,1408487,0
4096,1,BA,A,update,2,1290059,1
4096,1,BA,A,update,3,1268757,1
4096,1,BA,A,update,4,1429338,1
4096,1,BA,A,update,5,1173243,1
4096,1,BA,A,update,6,1473104,1
4096,1,BA,A,update,7,1497010,1
4096,1,BA,A,watch_init,0,6869485,1
4096,2,AB,A,delete,0,1376409,0
4096,2,AB,A,delete,1,1266614,0
4096,2,AB,A,delete,2,1197861,1
4096,2,AB,A,delete,3,1261826,1
4096,2,AB,A,delete,4,1215537,1
4096,2,AB,A,delete,5,1147044,1
4096,2,AB,A,delete,6,1135166,1
4096,2,AB,A,delete,7,1232863,1
4096,2,AB,A,delta,33,41613,0
4096,2,AB,A,delta,34,22865,0
4096,2,AB,A,delta,35,32990,0
4096,2,AB,A,delta,36,24516,0
4096,2,AB,A,delta,37,26390,0
4096,2,AB,A,delta,38,25038,0
4096,2,AB,A,delta,39,25879,0
4096,2,AB,A,delta,40,24677,0
4096,2,AB,A,delta,41,33030,0
4096,2,AB,A,delta,42,27040,0
4096,2,AB,A,delta,43,24877,0
4096,2,AB,A,delta,44,24847,0
4096,2,AB,A,delta,45,26029,1
4096,2,AB,A,delta,46,24887,1
4096,2,AB,A,delta,47,33290,1
4096,2,AB,A,delta,48,25408,1
4096,2,AB,A,delta,49,24908,1
4096,2,AB,A,delta,50,25158,1
4096,2,AB,A,delta,51,26800,1
4096,2,AB,A,delta,52,23415,1
4096,2,AB,A,delta,53,32008,1
4096,2,AB,A,delta,54,25138,1
4096,2,AB,A,delta,55,25659,1
4096,2,AB,A,delta,56,25077,1
4096,2,AB,A,delta,57,24467,1
4096,2,AB,A,delta,58,22934,1
4096,2,AB,A,delta,59,58849,1
4096,2,AB,A,delta,60,25829,1
4096,2,AB,A,delta,61,24356,1
4096,2,AB,A,delta,62,25188,1
4096,2,AB,A,delta,63,24688,1
4096,2,AB,A,delta,64,24847,1
4096,2,AB,A,delta,65,31307,1
4096,2,AB,A,delta,66,23926,1
4096,2,AB,A,delta,67,24587,1
4096,2,AB,A,delta,68,25829,1
4096,2,AB,A,delta,69,25599,1
4096,2,AB,A,delta,70,24437,1
4096,2,AB,A,delta,71,32699,1
4096,2,AB,A,delta,72,23695,1
4096,2,AB,A,delta,73,25659,1
4096,2,AB,A,delta,74,24567,1
4096,2,AB,A,delta,75,26600,1
4096,2,AB,A,delta,76,24286,1
4096,2,AB,A,delta,77,33661,1
4096,2,AB,A,delta,78,23466,1
4096,2,AB,A,delta,79,24316,1
4096,2,AB,A,delta,80,25468,1
4096,2,AB,A,filter,0,360843,0
4096,2,AB,A,filter,1,353482,0
4096,2,AB,A,filter,2,348094,1
4096,2,AB,A,filter,3,378529,1
4096,2,AB,A,filter,4,425930,1
4096,2,AB,A,filter,5,375224,1
4096,2,AB,A,filter,6,417137,1
4096,2,AB,A,filter,7,344979,1
4096,2,AB,A,history,0,607363,1
4096,2,AB,A,history_point,0,250596,1
4096,2,AB,A,insert,0,1361206,0
4096,2,AB,A,insert,1,1276348,0
4096,2,AB,A,insert,2,1128306,1
4096,2,AB,A,insert,3,1202077,1
4096,2,AB,A,insert,4,1197159,1
4096,2,AB,A,insert,5,1271101,1
4096,2,AB,A,insert,6,1255467,1
4096,2,AB,A,insert,7,1165952,1
4096,2,AB,A,inverse,0,1306704,0
4096,2,AB,A,inverse,1,1274936,0
4096,2,AB,A,inverse,2,1252042,1
4096,2,AB,A,inverse,3,1233964,1
4096,2,AB,A,inverse,4,1256829,1
4096,2,AB,A,inverse,5,1188036,1
4096,2,AB,A,inverse,6,1187225,1
4096,2,AB,A,inverse,7,1059442,1
4096,2,AB,A,mixed,0,1248686,0
4096,2,AB,A,mixed,1,1437010,0
4096,2,AB,A,mixed,2,1364511,1
4096,2,AB,A,mixed,3,1276027,1
4096,2,AB,A,mixed,4,1196999,1
4096,2,AB,A,mixed,5,1279934,1
4096,2,AB,A,mixed,6,1437281,1
4096,2,AB,A,mixed,7,1894487,1
4096,2,AB,A,point,0,30135,0
4096,2,AB,A,point,1,22123,0
4096,2,AB,A,point,2,25729,1
4096,2,AB,A,point,3,19289,1
4096,2,AB,A,point,4,23576,1
4096,2,AB,A,point,5,27692,1
4096,2,AB,A,point,6,21012,1
4096,2,AB,A,point,7,28914,1
4096,2,AB,A,redo,0,1304290,0
4096,2,AB,A,redo,1,1336219,0
4096,2,AB,A,redo,2,1216117,1
4096,2,AB,A,redo,3,1279343,1
4096,2,AB,A,redo,4,1209958,1
4096,2,AB,A,redo,5,1388236,1
4096,2,AB,A,redo,6,1175787,1
4096,2,AB,A,redo,7,1297400,1
4096,2,AB,A,reopen,0,28726827,1
4096,2,AB,A,retry,0,25919,0
4096,2,AB,A,retry,1,26660,0
4096,2,AB,A,retry,2,25829,1
4096,2,AB,A,retry,3,27091,1
4096,2,AB,A,retry,4,25858,1
4096,2,AB,A,retry,5,25398,1
4096,2,AB,A,retry,6,26070,1
4096,2,AB,A,retry,7,24977,1
4096,2,AB,A,seed,0,103076583,1
4096,2,AB,A,top,0,298669,0
4096,2,AB,A,top,1,297938,0
4096,2,AB,A,top,2,295044,1
4096,2,AB,A,top,3,294422,1
4096,2,AB,A,top,4,312009,1
4096,2,AB,A,top,5,295193,1
4096,2,AB,A,top,6,296325,1
4096,2,AB,A,top,7,311328,1
4096,2,AB,A,update,0,1349358,0
4096,2,AB,A,update,1,1271951,0
4096,2,AB,A,update,2,1204591,1
4096,2,AB,A,update,3,1133394,1
4096,2,AB,A,update,4,1205683,1
4096,2,AB,A,update,5,1325502,1
4096,2,AB,A,update,6,1308577,1
4096,2,AB,A,update,7,1093814,1
4096,2,AB,A,watch_init,0,2062631,1
4096,2,AB,B,delete,0,1179503,0
4096,2,AB,B,delete,1,1188356,0
4096,2,AB,B,delete,2,1092843,1
4096,2,AB,B,delete,3,1186463,1
4096,2,AB,B,delete,4,1085661,1
4096,2,AB,B,delete,5,1440455,1
4096,2,AB,B,delete,6,1347545,1
4096,2,AB,B,delete,7,1331471,1
4096,2,AB,B,delta,33,43295,0
4096,2,AB,B,delta,34,42364,0
4096,2,AB,B,delta,35,33551,0
4096,2,AB,B,delta,36,24336,0
4096,2,AB,B,delta,37,25438,0
4096,2,AB,B,delta,38,25518,0
4096,2,AB,B,delta,39,26600,0
4096,2,AB,B,delta,40,24798,0
4096,2,AB,B,delta,41,32700,0
4096,2,AB,B,delta,42,27071,0
4096,2,AB,B,delta,43,27581,0
4096,2,AB,B,delta,44,25808,0
4096,2,AB,B,delta,45,25248,1
4096,2,AB,B,delta,46,25268,1
4096,2,AB,B,delta,47,33511,1
4096,2,AB,B,delta,48,23435,1
4096,2,AB,B,delta,49,24177,1
4096,2,AB,B,delta,50,25578,1
4096,2,AB,B,delta,51,25328,1
4096,2,AB,B,delta,52,23986,1
4096,2,AB,B,delta,53,32689,1
4096,2,AB,B,delta,54,28984,1
4096,2,AB,B,delta,55,28804,1
4096,2,AB,B,delta,56,26680,1
4096,2,AB,B,delta,57,24807,1
4096,2,AB,B,delta,58,23244,1
4096,2,AB,B,delta,59,31708,1
4096,2,AB,B,delta,60,24087,1
4096,2,AB,B,delta,61,23956,1
4096,2,AB,B,delta,62,29064,1
4096,2,AB,B,delta,63,30166,1
4096,2,AB,B,delta,64,27501,1
4096,2,AB,B,delta,65,37376,1
4096,2,AB,B,delta,66,24587,1
4096,2,AB,B,delta,67,28983,1
4096,2,AB,B,delta,68,29454,1
4096,2,AB,B,delta,69,28853,1
4096,2,AB,B,delta,70,25889,1
4096,2,AB,B,delta,71,33260,1
4096,2,AB,B,delta,72,25118,1
4096,2,AB,B,delta,73,39349,1
4096,2,AB,B,delta,74,29584,1
4096,2,AB,B,delta,75,47241,1
4096,2,AB,B,delta,76,27632,1
4096,2,AB,B,delta,77,40831,1
4096,2,AB,B,delta,78,28172,1
4096,2,AB,B,delta,79,29174,1
4096,2,AB,B,delta,80,29013,1
4096,2,AB,B,filter,0,408364,0
4096,2,AB,B,filter,1,360231,0
4096,2,AB,B,filter,2,406220,1
4096,2,AB,B,filter,3,673893,1
4096,2,AB,B,filter,4,499651,1
4096,2,AB,B,filter,5,382125,1
4096,2,AB,B,filter,6,456967,1
4096,2,AB,B,filter,7,394373,1
4096,2,AB,B,history,0,646872,1
4096,2,AB,B,history_point,0,364698,1
4096,2,AB,B,insert,0,1288616,0
4096,2,AB,B,insert,1,1233965,0
4096,2,AB,B,insert,2,1252563,1
4096,2,AB,B,insert,3,1399583,1
4096,2,AB,B,insert,4,1082838,1
4096,2,AB,B,insert,5,1278341,1
4096,2,AB,B,insert,6,1491862,1
4096,2,AB,B,insert,7,1599604,1
4096,2,AB,B,inverse,0,1450170,0
4096,2,AB,B,inverse,1,1184920,0
4096,2,AB,B,inverse,2,1215887,1
4096,2,AB,B,inverse,3,1317550,1
4096,2,AB,B,inverse,4,1314756,1
4096,2,AB,B,inverse,5,1305783,1
4096,2,AB,B,inverse,6,1405633,1
4096,2,AB,B,inverse,7,1566014,1
4096,2,AB,B,mixed,0,1111180,0
4096,2,AB,B,mixed,1,1177100,0
4096,2,AB,B,mixed,2,1555557,1
4096,2,AB,B,mixed,3,1372253,1
4096,2,AB,B,mixed,4,1302297,1
4096,2,AB,B,mixed,5,1444390,1
4096,2,AB,B,mixed,6,1493866,1
4096,2,AB,B,mixed,7,1785303,1
4096,2,AB,B,point,0,43976,0
4096,2,AB,B,point,1,20410,0
4096,2,AB,B,point,2,25638,1
4096,2,AB,B,point,3,26370,1
4096,2,AB,B,point,4,26630,1
4096,2,AB,B,point,5,29494,1
4096,2,AB,B,point,6,31007,1
4096,2,AB,B,point,7,32910,1
4096,2,AB,B,redo,0,1102397,0
4096,2,AB,B,redo,1,1251611,0
4096,2,AB,B,redo,2,1257780,1
4096,2,AB,B,redo,3,1507947,1
4096,2,AB,B,redo,4,1326113,1
4096,2,AB,B,redo,5,1332413,1
4096,2,AB,B,redo,6,1326829,1
4096,2,AB,B,redo,7,1268707,1
4096,2,AB,B,reopen,0,30873002,1
4096,2,AB,B,retry,0,26851,0
4096,2,AB,B,retry,1,26300,0
4096,2,AB,B,retry,2,23856,1
4096,2,AB,B,retry,3,25939,1
4096,2,AB,B,retry,4,25439,1
4096,2,AB,B,retry,5,26720,1
4096,2,AB,B,retry,6,25679,1
4096,2,AB,B,retry,7,28272,1
4096,2,AB,B,seed,0,102669703,1
4096,2,AB,B,top,0,320231,0
4096,2,AB,B,top,1,298889,0
4096,2,AB,B,top,2,299661,1
4096,2,AB,B,top,3,302114,1
4096,2,AB,B,top,4,295494,1
4096,2,AB,B,top,5,348423,1
4096,2,AB,B,top,6,329896,1
4096,2,AB,B,top,7,340171,1
4096,2,AB,B,update,0,1227184,0
4096,2,AB,B,update,1,1327295,0
4096,2,AB,B,update,2,1255667,1
4096,2,AB,B,update,3,1116218,1
4096,2,AB,B,update,4,1241696,1
4096,2,AB,B,update,5,1220625,1
4096,2,AB,B,update,6,1450250,1
4096,2,AB,B,update,7,1491231,1
4096,2,AB,B,watch_init,0,2091773,1
4096,3,BA,B,delete,0,1033884,0
4096,3,BA,B,delete,1,1133253,0
4096,3,BA,B,delete,2,1175286,1
4096,3,BA,B,delete,3,1315647,1
4096,3,BA,B,delete,4,1181626,1
4096,3,BA,B,delete,5,1503600,1
4096,3,BA,B,delete,6,1023538,1
4096,3,BA,B,delete,7,997840,1
4096,3,BA,B,delta,33,41132,0
4096,3,BA,B,delta,34,22363,0
4096,3,BA,B,delta,35,39599,0
4096,3,BA,B,delta,36,31227,0
4096,3,BA,B,delta,37,26090,0
4096,3,BA,B,delta,38,24967,0
4096,3,BA,B,delta,39,24978,0
4096,3,BA,B,delta,40,23415,0
4096,3,BA,B,delta,41,32589,0
4096,3,BA,B,delta,42,24416,0
4096,3,BA,B,delta,43,25508,0
4096,3,BA,B,delta,44,25007,0
4096,3,BA,B,delta,45,24637,1
4096,3,BA,B,delta,46,24086,1
4096,3,BA,B,delta,47,32018,1
4096,3,BA,B,delta,48,24477,1
4096,3,BA,B,delta,49,24657,1
4096,3,BA,B,delta,50,25959,1
4096,3,BA,B,delta,51,24427,1
4096,3,BA,B,delta,52,23195,1
4096,3,BA,B,delta,53,32089,1
4096,3,BA,B,delta,54,24187,1
4096,3,BA,B,delta,55,23916,1
4096,3,BA,B,delta,56,24316,1
4096,3,BA,B,delta,57,23776,1
4096,3,BA,B,delta,58,22844,1
4096,3,BA,B,delta,59,34432,1
4096,3,BA,B,delta,60,51117,1
4096,3,BA,B,delta,61,25107,1
4096,3,BA,B,delta,62,25248,1
4096,3,BA,B,delta,63,27361,1
4096,3,BA,B,delta,64,22474,1
4096,3,BA,B,delta,65,30826,1
4096,3,BA,B,delta,66,24807,1
4096,3,BA,B,delta,67,24878,1
4096,3,BA,B,delta,68,24537,1
4096,3,BA,B,delta,69,349195,1
4096,3,BA,B,delta,70,24237,1
4096,3,BA,B,delta,71,31607,1
4096,3,BA,B,delta,72,23515,1
4096,3,BA,B,delta,73,23816,1
4096,3,BA,B,delta,74,23946,1
4096,3,BA,B,delta,75,25208,1
4096,3,BA,B,delta,76,23235,1
4096,3,BA,B,delta,77,31938,1
4096,3,BA,B,delta,78,30155,1
4096,3,BA,B,delta,79,47251,1
4096,3,BA,B,delta,80,24066,1
4096,3,BA,B,filter,0,354443,0
4096,3,BA,B,filter,1,426932,0
4096,3,BA,B,filter,2,529806,1
4096,3,BA,B,filter,3,351007,1
4096,3,BA,B,filter,4,399700,1
4096,3,BA,B,filter,5,429966,1
4096,3,BA,B,filter,6,384257,1
4096,3,BA,B,filter,7,345079,1
4096,3,BA,B,history,0,619851,1
4096,3,BA,B,history_point,0,235444,1
4096,3,BA,B,insert,0,1260084,0
4096,3,BA,B,insert,1,1236829,0
4096,3,BA,B,insert,2,1440896,1
4096,3,BA,B,insert,3,1223459,1
4096,3,BA,B,insert,4,1040133,1
4096,3,BA,B,insert,5,2449052,1
4096,3,BA,B,insert,6,1137440,1
4096,3,BA,B,insert,7,1170629,1
4096,3,BA,B,inverse,0,1099152,0
4096,3,BA,B,inverse,1,1371061,0
4096,3,BA,B,inverse,2,1243329,1
4096,3,BA,B,inverse,3,1135697,1
4096,3,BA,B,inverse,4,1252082,1
4096,3,BA,B,inverse,5,1124210,1
4096,3,BA,B,inverse,6,1154605,1
4096,3,BA,B,inverse,7,1216188,1
4096,3,BA,B,mixed,0,1248056,0
4096,3,BA,B,mixed,1,1286053,0
4096,3,BA,B,mixed,2,1210941,1
4096,3,BA,B,mixed,3,1434956,1
4096,3,BA,B,mixed,4,1420835,1
4096,3,BA,B,mixed,5,1402458,1
4096,3,BA,B,mixed,6,1111871,1
4096,3,BA,B,mixed,7,1223169,1
4096,3,BA,B,point,0,26580,0
4096,3,BA,B,point,1,16554,0
4096,3,BA,B,point,2,20981,1
4096,3,BA,B,point,3,24617,1
4096,3,BA,B,point,4,21512,1
4096,3,BA,B,point,5,25137,1
4096,3,BA,B,point,6,24657,1
4096,3,BA,B,point,7,27611,1
4096,3,BA,B,redo,0,1134625,0
4096,3,BA,B,redo,1,1252713,0
4096,3,BA,B,redo,2,1157129,1
4096,3,BA,B,redo,3,1225262,1
4096,3,BA,B,redo,4,1248246,1
4096,3,BA,B,redo,5,1117069,1
4096,3,BA,B,redo,6,1302067,1
4096,3,BA,B,redo,7,1151250,1
4096,3,BA,B,reopen,0,30820132,1
4096,3,BA,B,retry,0,25187,0
4096,3,BA,B,retry,1,25789,0
4096,3,BA,B,retry,2,24246,1
4096,3,BA,B,retry,3,24187,1
4096,3,BA,B,retry,4,49775,1
4096,3,BA,B,retry,5,24837,1
4096,3,BA,B,retry,6,25508,1
4096,3,BA,B,retry,7,23876,1
4096,3,BA,B,seed,0,107590179,1
4096,3,BA,B,top,0,392310,0
4096,3,BA,B,top,1,302605,0
4096,3,BA,B,top,2,298309,1
4096,3,BA,B,top,3,311138,1
4096,3,BA,B,top,4,293481,1
4096,3,BA,B,top,5,376907,1
4096,3,BA,B,top,6,293762,1
4096,3,BA,B,top,7,294442,1
4096,3,BA,B,update,0,1074065,0
4096,3,BA,B,update,1,1266894,0
4096,3,BA,B,update,2,1336949,1
4096,3,BA,B,update,3,1060894,1
4096,3,BA,B,update,4,1189568,1
4096,3,BA,B,update,5,1318221,1
4096,3,BA,B,update,6,1121025,1
4096,3,BA,B,update,7,1124010,1
4096,3,BA,B,watch_init,0,2560729,1
4096,3,BA,A,delete,0,1217941,0
4096,3,BA,A,delete,1,1229979,0
4096,3,BA,A,delete,2,1075065,1
4096,3,BA,A,delete,3,1088166,1
4096,3,BA,A,delete,4,1055887,1
4096,3,BA,A,delete,5,1146643,1
4096,3,BA,A,delete,6,1805984,1
4096,3,BA,A,delete,7,1424110,1
4096,3,BA,A,delta,33,46660,0
4096,3,BA,A,delta,34,26270,0
4096,3,BA,A,delta,35,37756,0
4096,3,BA,A,delta,36,27080,0
4096,3,BA,A,delta,37,27451,0
4096,3,BA,A,delta,38,27721,0
4096,3,BA,A,delta,39,27331,0
4096,3,BA,A,delta,40,26139,0
4096,3,BA,A,delta,41,33491,0
4096,3,BA,A,delta,42,25649,0
4096,3,BA,A,delta,43,25748,0
4096,3,BA,A,delta,44,24777,0
4096,3,BA,A,delta,45,25848,1
4096,3,BA,A,delta,46,25138,1
4096,3,BA,A,delta,47,32659,1
4096,3,BA,A,delta,48,24136,1
4096,3,BA,A,delta,49,25999,1
4096,3,BA,A,delta,50,26530,1
4096,3,BA,A,delta,51,26650,1
4096,3,BA,A,delta,52,52639,1
4096,3,BA,A,delta,53,33671,1
4096,3,BA,A,delta,54,24717,1
4096,3,BA,A,delta,55,24808,1
4096,3,BA,A,delta,56,24517,1
4096,3,BA,A,delta,57,25338,1
4096,3,BA,A,delta,58,28102,1
4096,3,BA,A,delta,59,31488,1
4096,3,BA,A,delta,60,23455,1
4096,3,BA,A,delta,61,26020,1
4096,3,BA,A,delta,62,26169,1
4096,3,BA,A,delta,63,24516,1
4096,3,BA,A,delta,64,24457,1
4096,3,BA,A,delta,65,33020,1
4096,3,BA,A,delta,66,24707,1
4096,3,BA,A,delta,67,25779,1
4096,3,BA,A,delta,68,25579,1
4096,3,BA,A,delta,69,26590,1
4096,3,BA,A,delta,70,25378,1
4096,3,BA,A,delta,71,33200,1
4096,3,BA,A,delta,72,25769,1
4096,3,BA,A,delta,73,25959,1
4096,3,BA,A,delta,74,26159,1
4096,3,BA,A,delta,75,25248,1
4096,3,BA,A,delta,76,25108,1
4096,3,BA,A,delta,77,33931,1
4096,3,BA,A,delta,78,24727,1
4096,3,BA,A,delta,79,82134,1
4096,3,BA,A,delta,80,24988,1
4096,3,BA,A,filter,0,372179,0
4096,3,BA,A,filter,1,607182,0
4096,3,BA,A,filter,2,390377,1
4096,3,BA,A,filter,3,359200,1
4096,3,BA,A,filter,4,368845,1
4096,3,BA,A,filter,5,347172,1
4096,3,BA,A,filter,6,430377,1
4096,3,BA,A,filter,7,381683,1
4096,3,BA,A,history,0,863388,1
4096,3,BA,A,history_point,0,268283,1
4096,3,BA,A,insert,0,1728648,0
4096,3,BA,A,insert,1,1317074,0
4096,3,BA,A,insert,2,1239593,1
4096,3,BA,A,insert,3,1262378,1
4096,3,BA,A,insert,4,1170539,1
4096,3,BA,A,insert,5,1253795,1
4096,3,BA,A,insert,6,1312292,1
4096,3,BA,A,insert,7,1335828,1
4096,3,BA,A,inverse,0,1260209,0
4096,3,BA,A,inverse,1,1680115,0
4096,3,BA,A,inverse,2,1414541,1
4096,3,BA,A,inverse,3,1094435,1
4096,3,BA,A,inverse,4,1180229,1
4096,3,BA,A,inverse,5,1407225,1
4096,3,BA,A,inverse,6,1539785,1
4096,3,BA,A,inverse,7,1376459,1
4096,3,BA,A,mixed,0,1731418,0
4096,3,BA,A,mixed,1,1245813,0
4096,3,BA,A,mixed,2,1283068,1
4096,3,BA,A,mixed,3,1234346,1
4096,3,BA,A,mixed,4,1219433,1
4096,3,BA,A,mixed,5,1309919,1
4096,3,BA,A,mixed,6,1302818,1
4096,3,BA,A,mixed,7,1720435,1
4096,3,BA,A,point,0,32979,0
4096,3,BA,A,point,1,25688,0
4096,3,BA,A,point,2,22434,1
4096,3,BA,A,point,3,24386,1
4096,3,BA,A,point,4,21162,1
4096,3,BA,A,point,5,22133,1
4096,3,BA,A,point,6,26039,1
4096,3,BA,A,point,7,28312,1
4096,3,BA,A,redo,0,1510425,0
4096,3,BA,A,redo,1,1155697,0
4096,3,BA,A,redo,2,1308497,1
4096,3,BA,A,redo,3,1156629,1
4096,3,BA,A,redo,4,1333194,1
4096,3,BA,A,redo,5,1315737,1
4096,3,BA,A,redo,6,1452818,1
4096,3,BA,A,redo,7,1266383,1
4096,3,BA,A,reopen,0,38040925,1
4096,3,BA,A,retry,0,32158,0
4096,3,BA,A,retry,1,27731,0
4096,3,BA,A,retry,2,24968,1
4096,3,BA,A,retry,3,27501,1
4096,3,BA,A,retry,4,40952,1
4096,3,BA,A,retry,5,25278,1
4096,3,BA,A,retry,6,26931,1
4096,3,BA,A,retry,7,24427,1
4096,3,BA,A,seed,0,101231532,1
4096,3,BA,A,top,0,295575,0
4096,3,BA,A,top,1,310637,0
4096,3,BA,A,top,2,308564,1
4096,3,BA,A,top,3,299760,1
4096,3,BA,A,top,4,291468,1
4096,3,BA,A,top,5,292249,1
4096,3,BA,A,top,6,293240,1
4096,3,BA,A,top,7,292950,1
4096,3,BA,A,update,0,1649199,0
4096,3,BA,A,update,1,1445978,0
4096,3,BA,A,update,2,1178862,1
4096,3,BA,A,update,3,1248611,1
4096,3,BA,A,update,4,1154525,1
4096,3,BA,A,update,5,1311661,1
4096,3,BA,A,update,6,1257730,1
4096,3,BA,A,update,7,1412032,1
4096,3,BA,A,watch_init,0,2274388,1
```
### c1707-previous/gamma
```csv
run,op,cycle,ns
n4096-p0-cfmd,seed,-1,67341234
n4096-p0-cfmd,join,0,4041604
n4096-p0-cfmd,anti,0,1642358
n4096-p0-cfmd,mixed,0,1566645
n4096-p0-cfmd,join,1,3519170
n4096-p0-cfmd,anti,1,1627797
n4096-p0-cfmd,mixed,1,1363169
n4096-p0-cfmd,join,2,3443265
n4096-p0-cfmd,anti,2,1592764
n4096-p0-cfmd,mixed,2,1735638
n4096-p0-cfmd,join,3,3391447
n4096-p0-cfmd,anti,3,1787637
n4096-p0-cfmd,mixed,3,1432473
n4096-p0-cfmd,join,4,3379310
n4096-p0-cfmd,anti,4,1646515
n4096-p0-cfmd,mixed,4,1696459
n4096-p0-cfmd,join,5,3554252
n4096-p0-cfmd,anti,5,1572884
n4096-p0-cfmd,mixed,5,1557151
n4096-p0-cfmd,join,6,3362805
n4096-p0-cfmd,anti,6,1681868
n4096-p0-cfmd,mixed,6,1791162
n4096-p0-cfmd,join,7,5780498
n4096-p0-cfmd,anti,7,1693966
n4096-p0-cfmd,mixed,7,1835289
n4096-p0-cfmd,reopen,-1,21709529
n4096-p0-cfmd,left,-1,603737
n4096-p0-cfmd,right,-1,216606
n4096-p0-cfmd,final_join,-1,3445268
n4096-p0-cfmd,final_anti,-1,1610501
n4096-p0-cfmd,history_admit,-1,120211
n4096-p0-cfmd,history_left,-1,761745
n4096-p0-cfmd,history_right,-1,261994
n4096-p0-cfmd,history_join,-1,3440211
n4096-p0-cfmd,history_anti,-1,1722659
n4096-p0-cfmd,receipts,-1,33290
n4096-p0-sqlite,seed,-1,68518939
n4096-p0-sqlite,join,0,4511490
n4096-p0-sqlite,anti,0,1678663
n4096-p0-sqlite,mixed,0,1802058
n4096-p0-sqlite,join,1,3586481
n4096-p0-sqlite,anti,1,1576349
n4096-p0-sqlite,mixed,1,1425743
n4096-p0-sqlite,join,2,3502314
n4096-p0-sqlite,anti,2,1630731
n4096-p0-sqlite,mixed,2,1352103
n4096-p0-sqlite,join,3,3266780
n4096-p0-sqlite,anti,3,1665743
n4096-p0-sqlite,mixed,3,1626804
n4096-p0-sqlite,join,4,3464597
n4096-p0-sqlite,anti,4,1773926
n4096-p0-sqlite,mixed,4,1399804
n4096-p0-sqlite,join,5,3350326
n4096-p0-sqlite,anti,5,1656670
n4096-p0-sqlite,mixed,5,1545162
n4096-p0-sqlite,join,6,3366731
n4096-p0-sqlite,anti,6,1571242
n4096-p0-sqlite,mixed,6,1718392
n4096-p0-sqlite,join,7,3321802
n4096-p0-sqlite,anti,7,1583620
n4096-p0-sqlite,mixed,7,1429098
n4096-p0-sqlite,reopen,-1,22636232
n4096-p0-sqlite,left,-1,593282
n4096-p0-sqlite,right,-1,229926
n4096-p0-sqlite,final_join,-1,3367061
n4096-p0-sqlite,final_anti,-1,1586564
n4096-p0-sqlite,history_admit,-1,144217
n4096-p0-sqlite,history_left,-1,680212
n4096-p0-sqlite,history_right,-1,275324
n4096-p0-sqlite,history_join,-1,3867923
n4096-p0-sqlite,history_anti,-1,1754577
n4096-p0-sqlite,receipts,-1,47832
n4096-p1-cfmd,seed,-1,65712933
n4096-p1-cfmd,join,0,3844916
n4096-p1-cfmd,anti,0,1593142
n4096-p1-cfmd,mixed,0,1687199
n4096-p1-cfmd,join,1,3470261
n4096-p1-cfmd,anti,1,1649016
n4096-p1-cfmd,mixed,1,1670348
n4096-p1-cfmd,join,2,3337241
n4096-p1-cfmd,anti,2,1956879
n4096-p1-cfmd,mixed,2,2545197
n4096-p1-cfmd,join,3,3486596
n4096-p1-cfmd,anti,3,1578119
n4096-p1-cfmd,mixed,3,2085925
n4096-p1-cfmd,join,4,3414848
n4096-p1-cfmd,anti,4,1585470
n4096-p1-cfmd,mixed,4,1561974
n4096-p1-cfmd,join,5,5659071
n4096-p1-cfmd,anti,5,1568855
n4096-p1-cfmd,mixed,5,1424167
n4096-p1-cfmd,join,6,3209658
n4096-p1-cfmd,anti,6,1599861
n4096-p1-cfmd,mixed,6,1527322
n4096-p1-cfmd,join,7,3318322
n4096-p1-cfmd,anti,7,1523887
n4096-p1-cfmd,mixed,7,1349233
n4096-p1-cfmd,reopen,-1,21381701
n4096-p1-cfmd,left,-1,612804
n4096-p1-cfmd,right,-1,210728
n4096-p1-cfmd,final_join,-1,3433285
n4096-p1-cfmd,final_anti,-1,1810800
n4096-p1-cfmd,history_admit,-1,110827
n4096-p1-cfmd,history_left,-1,678272
n4096-p1-cfmd,history_right,-1,248074
n4096-p1-cfmd,history_join,-1,3519395
n4096-p1-cfmd,history_anti,-1,1695937
n4096-p1-cfmd,receipts,-1,34402
n4096-p1-sqlite,seed,-1,63454302
n4096-p1-sqlite,join,0,4044720
n4096-p1-sqlite,anti,0,1694847
n4096-p1-sqlite,mixed,0,1604321
n4096-p1-sqlite,join,1,3425509
n4096-p1-sqlite,anti,1,1657572
n4096-p1-sqlite,mixed,1,1846836
n4096-p1-sqlite,join,2,3420410
n4096-p1-sqlite,anti,2,1542098
n4096-p1-sqlite,mixed,2,1262848
n4096-p1-sqlite,join,3,3320591
n4096-p1-sqlite,anti,3,1580675
n4096-p1-sqlite,mixed,3,2886878
n4096-p1-sqlite,join,4,4619542
n4096-p1-sqlite,anti,4,6305638
n4096-p1-sqlite,mixed,4,7459491
n4096-p1-sqlite,join,5,7983579
n4096-p1-sqlite,anti,5,5808820
n4096-p1-sqlite,mixed,5,10323847
n4096-p1-sqlite,join,6,7095585
n4096-p1-sqlite,anti,6,19861021
n4096-p1-sqlite,mixed,6,57492652
n4096-p1-sqlite,join,7,33258707
n4096-p1-sqlite,anti,7,7511189
n4096-p1-sqlite,mixed,7,16369233
n4096-p1-sqlite,reopen,-1,34511731
n4096-p1-sqlite,left,-1,1216779
n4096-p1-sqlite,right,-1,239159
n4096-p1-sqlite,final_join,-1,4659393
n4096-p1-sqlite,final_anti,-1,1884482
n4096-p1-sqlite,history_admit,-1,577738
n4096-p1-sqlite,history_left,-1,741264
n4096-p1-sqlite,history_right,-1,301904
n4096-p1-sqlite,history_join,-1,4346413
n4096-p1-sqlite,history_anti,-1,1708938
n4096-p1-sqlite,receipts,-1,41413
n4096-p2-cfmd,seed,-1,67605149
n4096-p2-cfmd,join,0,4106160
n4096-p2-cfmd,anti,0,1647985
n4096-p2-cfmd,mixed,0,1496166
n4096-p2-cfmd,join,1,3398884
n4096-p2-cfmd,anti,1,1645361
n4096-p2-cfmd,mixed,1,1343155
n4096-p2-cfmd,join,2,3978527
n4096-p2-cfmd,anti,2,1635866
n4096-p2-cfmd,mixed,2,1648199
n4096-p2-cfmd,join,3,5437397
n4096-p2-cfmd,anti,3,3722942
n4096-p2-cfmd,mixed,3,1585701
n4096-p2-cfmd,join,4,3361807
n4096-p2-cfmd,anti,4,1610127
n4096-p2-cfmd,mixed,4,1388183
n4096-p2-cfmd,join,5,3503651
n4096-p2-cfmd,anti,5,1766222
n4096-p2-cfmd,mixed,5,1555550
n4096-p2-cfmd,join,6,3470581
n4096-p2-cfmd,anti,6,1715216
n4096-p2-cfmd,mixed,6,1258618
n4096-p2-cfmd,join,7,3271352
n4096-p2-cfmd,anti,7,1527031
n4096-p2-cfmd,mixed,7,1497477
n4096-p2-cfmd,reopen,-1,22702012
n4096-p2-cfmd,left,-1,623600
n4096-p2-cfmd,right,-1,211218
n4096-p2-cfmd,final_join,-1,3599085
n4096-p2-cfmd,final_anti,-1,1648615
n4096-p2-cfmd,history_admit,-1,115183
n4096-p2-cfmd,history_left,-1,704162
n4096-p2-cfmd,history_right,-1,265179
n4096-p2-cfmd,history_join,-1,3818667
n4096-p2-cfmd,history_anti,-1,1720494
n4096-p2-cfmd,receipts,-1,28412
n4096-p2-sqlite,seed,-1,62641170
n4096-p2-sqlite,join,0,3710593
n4096-p2-sqlite,anti,0,1809808
n4096-p2-sqlite,mixed,0,1309694
n4096-p2-sqlite,join,1,3416100
n4096-p2-sqlite,anti,1,1584318
n4096-p2-sqlite,mixed,1,1357557
n4096-p2-sqlite,join,2,3367116
n4096-p2-sqlite,anti,2,1580623
n4096-p2-sqlite,mixed,2,1296465
n4096-p2-sqlite,join,3,3572275
n4096-p2-sqlite,anti,3,1596025
n4096-p2-sqlite,mixed,3,1540012
n4096-p2-sqlite,join,4,3348838
n4096-p2-sqlite,anti,4,1585790
n4096-p2-sqlite,mixed,4,1808196
n4096-p2-sqlite,join,5,3912668
n4096-p2-sqlite,anti,5,1631790
n4096-p2-sqlite,mixed,5,1365879
n4096-p2-sqlite,join,6,3390040
n4096-p2-sqlite,anti,6,1552630
n4096-p2-sqlite,mixed,6,1569606
n4096-p2-sqlite,join,7,3328707
n4096-p2-sqlite,anti,7,1528033
n4096-p2-sqlite,mixed,7,1398378
n4096-p2-sqlite,reopen,-1,21772230
n4096-p2-sqlite,left,-1,615177
n4096-p2-sqlite,right,-1,220242
n4096-p2-sqlite,final_join,-1,3469219
n4096-p2-sqlite,final_anti,-1,1760915
n4096-p2-sqlite,history_admit,-1,108854
n4096-p2-sqlite,history_left,-1,700476
n4096-p2-sqlite,history_right,-1,266832
n4096-p2-sqlite,history_join,-1,3530352
n4096-p2-sqlite,history_anti,-1,1774735
n4096-p2-sqlite,receipts,-1,32369
n4096-p3-cfmd,seed,-1,67073593
n4096-p3-cfmd,join,0,4549548
n4096-p3-cfmd,anti,0,1705531
n4096-p3-cfmd,mixed,0,1527032
n4096-p3-cfmd,join,1,3317611
n4096-p3-cfmd,anti,1,1955598
n4096-p3-cfmd,mixed,1,1399589
n4096-p3-cfmd,join,2,4114112
n4096-p3-cfmd,anti,2,1578980
n4096-p3-cfmd,mixed,2,1284737
n4096-p3-cfmd,join,3,3675351
n4096-p3-cfmd,anti,3,1615776
n4096-p3-cfmd,mixed,3,1635425
n4096-p3-cfmd,join,4,3624333
n4096-p3-cfmd,anti,4,1843930
n4096-p3-cfmd,mixed,4,1305137
n4096-p3-cfmd,join,5,3533747
n4096-p3-cfmd,anti,5,1748736
n4096-p3-cfmd,mixed,5,1702005
n4096-p3-cfmd,join,6,3646787
n4096-p3-cfmd,anti,6,1560883
n4096-p3-cfmd,mixed,6,1327982
n4096-p3-cfmd,join,7,3660478
n4096-p3-cfmd,anti,7,1736007
n4096-p3-cfmd,mixed,7,1478429
n4096-p3-cfmd,reopen,-1,22699727
n4096-p3-cfmd,left,-1,598072
n4096-p3-cfmd,right,-1,221263
n4096-p3-cfmd,final_join,-1,3958347
n4096-p3-cfmd,final_anti,-1,1656347
n4096-p3-cfmd,history_admit,-1,104016
n4096-p3-cfmd,history_left,-1,828048
n4096-p3-cfmd,history_right,-1,261013
n4096-p3-cfmd,history_join,-1,4087842
n4096-p3-cfmd,history_anti,-1,1821606
n4096-p3-cfmd,receipts,-1,33831
n4096-p3-sqlite,seed,-1,64858397
n4096-p3-sqlite,join,0,3881751
n4096-p3-sqlite,anti,0,1658981
n4096-p3-sqlite,mixed,0,1398188
n4096-p3-sqlite,join,1,3336689
n4096-p3-sqlite,anti,1,1600613
n4096-p3-sqlite,mixed,1,1256975
n4096-p3-sqlite,join,2,4781558
n4096-p3-sqlite,anti,2,2004882
n4096-p3-sqlite,mixed,2,1372269
n4096-p3-sqlite,join,3,3309789
n4096-p3-sqlite,anti,3,1616176
n4096-p3-sqlite,mixed,3,1695926
n4096-p3-sqlite,join,4,3337741
n4096-p3-sqlite,anti,4,1571930
n4096-p3-sqlite,mixed,4,1372298
n4096-p3-sqlite,join,5,3344382
n4096-p3-sqlite,anti,5,1699913
n4096-p3-sqlite,mixed,5,1487312
n4096-p3-sqlite,join,6,3855492
n4096-p3-sqlite,anti,6,1754194
n4096-p3-sqlite,mixed,6,1834585
n4096-p3-sqlite,join,7,3481007
n4096-p3-sqlite,anti,7,1631800
n4096-p3-sqlite,mixed,7,1447672
n4096-p3-sqlite,reopen,-1,22598125
n4096-p3-sqlite,left,-1,611632
n4096-p3-sqlite,right,-1,222115
n4096-p3-sqlite,final_join,-1,4957874
n4096-p3-sqlite,final_anti,-1,1963670
n4096-p3-sqlite,history_admit,-1,125690
n4096-p3-sqlite,history_left,-1,730501
n4096-p3-sqlite,history_right,-1,632444
n4096-p3-sqlite,history_join,-1,6008347
n4096-p3-sqlite,history_anti,-1,2007907
n4096-p3-sqlite,receipts,-1,49084
```
### c1706-gamma-reverse/gamma
```csv
run,op,cycle,ns
n4096-p0-cfmd,seed,-1,156765293
n4096-p0-cfmd,join,0,16478897
n4096-p0-cfmd,anti,0,2230637
n4096-p0-cfmd,mixed,0,10092193
n4096-p0-cfmd,join,1,4371870
n4096-p0-cfmd,anti,1,1712320
n4096-p0-cfmd,mixed,1,2778018
n4096-p0-cfmd,join,2,4092140
n4096-p0-cfmd,anti,2,1964358
n4096-p0-cfmd,mixed,2,5010478
n4096-p0-cfmd,join,3,4383236
n4096-p0-cfmd,anti,3,2239931
n4096-p0-cfmd,mixed,3,3270908
n4096-p0-cfmd,join,4,3956757
n4096-p0-cfmd,anti,4,1932800
n4096-p0-cfmd,mixed,4,2862185
n4096-p0-cfmd,join,5,10350921
n4096-p0-cfmd,anti,5,1963246
n4096-p0-cfmd,mixed,5,2722505
n4096-p0-cfmd,join,6,4340543
n4096-p0-cfmd,anti,6,5912692
n4096-p0-cfmd,mixed,6,2868243
n4096-p0-cfmd,join,7,5881666
n4096-p0-cfmd,anti,7,3783157
n4096-p0-cfmd,mixed,7,2496586
n4096-p0-cfmd,reopen,-1,31330642
n4096-p0-cfmd,left,-1,626910
n4096-p0-cfmd,right,-1,229365
n4096-p0-cfmd,final_join,-1,5756738
n4096-p0-cfmd,final_anti,-1,1680732
n4096-p0-cfmd,history_admit,-1,455013
n4096-p0-cfmd,history_left,-1,821232
n4096-p0-cfmd,history_right,-1,308253
n4096-p0-cfmd,history_join,-1,3571509
n4096-p0-cfmd,history_anti,-1,1919601
n4096-p0-cfmd,receipts,-1,126760
n4096-p0-sqlite,seed,-1,82725309
n4096-p0-sqlite,join,0,4253222
n4096-p0-sqlite,anti,0,1856816
n4096-p0-sqlite,mixed,0,2503226
n4096-p0-sqlite,join,1,3484198
n4096-p0-sqlite,anti,1,1640622
n4096-p0-sqlite,mixed,1,2200591
n4096-p0-sqlite,join,2,3517718
n4096-p0-sqlite,anti,2,1757758
n4096-p0-sqlite,mixed,2,2498689
n4096-p0-sqlite,join,3,3620943
n4096-p0-sqlite,anti,3,1753171
n4096-p0-sqlite,mixed,3,2374863
n4096-p0-sqlite,join,4,3650878
n4096-p0-sqlite,anti,4,1773771
n4096-p0-sqlite,mixed,4,4637689
n4096-p0-sqlite,join,5,4020913
n4096-p0-sqlite,anti,5,2312050
n4096-p0-sqlite,mixed,5,4396257
n4096-p0-sqlite,join,6,5159982
n4096-p0-sqlite,anti,6,2497848
n4096-p0-sqlite,mixed,6,3495154
n4096-p0-sqlite,join,7,3640843
n4096-p0-sqlite,anti,7,1768304
n4096-p0-sqlite,mixed,7,4456097
n4096-p0-sqlite,reopen,-1,30450761
n4096-p0-sqlite,left,-1,697036
n4096-p0-sqlite,right,-1,494171
n4096-p0-sqlite,final_join,-1,3949296
n4096-p0-sqlite,final_anti,-1,2036316
n4096-p0-sqlite,history_admit,-1,452680
n4096-p0-sqlite,history_left,-1,1345819
n4096-p0-sqlite,history_right,-1,294242
n4096-p0-sqlite,history_join,-1,3945811
n4096-p0-sqlite,history_anti,-1,2294623
n4096-p0-sqlite,receipts,-1,99459
n4096-p1-cfmd,seed,-1,142634701
n4096-p1-cfmd,join,0,4272632
n4096-p1-cfmd,anti,0,1878038
n4096-p1-cfmd,mixed,0,2122931
n4096-p1-cfmd,join,1,9328397
n4096-p1-cfmd,anti,1,1931798
n4096-p1-cfmd,mixed,1,1922145
n4096-p1-cfmd,join,2,3892030
n4096-p1-cfmd,anti,2,1706200
n4096-p1-cfmd,mixed,2,2349626
n4096-p1-cfmd,join,3,4363528
n4096-p1-cfmd,anti,3,1757807
n4096-p1-cfmd,mixed,3,2636947
n4096-p1-cfmd,join,4,4420623
n4096-p1-cfmd,anti,4,2548564
n4096-p1-cfmd,mixed,4,1802985
n4096-p1-cfmd,join,5,4039681
n4096-p1-cfmd,anti,5,1839751
n4096-p1-cfmd,mixed,5,2109476
n4096-p1-cfmd,join,6,4502997
n4096-p1-cfmd,anti,6,2014112
n4096-p1-cfmd,mixed,6,2712219
n4096-p1-cfmd,join,7,4661595
n4096-p1-cfmd,anti,7,2003757
n4096-p1-cfmd,mixed,7,3005089
n4096-p1-cfmd,reopen,-1,25224589
n4096-p1-cfmd,left,-1,864187
n4096-p1-cfmd,right,-1,380030
n4096-p1-cfmd,final_join,-1,4920032
n4096-p1-cfmd,final_anti,-1,2048504
n4096-p1-cfmd,history_admit,-1,182414
n4096-p1-cfmd,history_left,-1,958198
n4096-p1-cfmd,history_right,-1,328764
n4096-p1-cfmd,history_join,-1,4746653
n4096-p1-cfmd,history_anti,-1,2148594
n4096-p1-cfmd,receipts,-1,58798
n4096-p1-sqlite,seed,-1,78501080
n4096-p1-sqlite,join,0,4116246
n4096-p1-sqlite,anti,0,1992219
n4096-p1-sqlite,mixed,0,2250497
n4096-p1-sqlite,join,1,3629176
n4096-p1-sqlite,anti,1,1673682
n4096-p1-sqlite,mixed,1,1628373
n4096-p1-sqlite,join,2,3515886
n4096-p1-sqlite,anti,2,1796516
n4096-p1-sqlite,mixed,2,2682304
n4096-p1-sqlite,join,3,3672129
n4096-p1-sqlite,anti,3,1731348
n4096-p1-sqlite,mixed,3,2705179
n4096-p1-sqlite,join,4,3590607
n4096-p1-sqlite,anti,4,1728323
n4096-p1-sqlite,mixed,4,4109406
n4096-p1-sqlite,join,5,4308695
n4096-p1-sqlite,anti,5,1806821
n4096-p1-sqlite,mixed,5,2022154
n4096-p1-sqlite,join,6,3849736
n4096-p1-sqlite,anti,6,1883216
n4096-p1-sqlite,mixed,6,2616326
n4096-p1-sqlite,join,7,4217338
n4096-p1-sqlite,anti,7,1845490
n4096-p1-sqlite,mixed,7,4876457
n4096-p1-sqlite,reopen,-1,23701573
n4096-p1-sqlite,left,-1,679350
n4096-p1-sqlite,right,-1,487742
n4096-p1-sqlite,final_join,-1,3932060
n4096-p1-sqlite,final_anti,-1,1811979
n4096-p1-sqlite,history_admit,-1,187141
n4096-p1-sqlite,history_left,-1,885018
n4096-p1-sqlite,history_right,-1,304988
n4096-p1-sqlite,history_join,-1,3705440
n4096-p1-sqlite,history_anti,-1,3658449
n4096-p1-sqlite,receipts,-1,55824
n4096-p2-cfmd,seed,-1,72657301
n4096-p2-cfmd,join,0,4718711
n4096-p2-cfmd,anti,0,2222315
n4096-p2-cfmd,mixed,0,2241164
n4096-p2-cfmd,join,1,3867784
n4096-p2-cfmd,anti,1,2100482
n4096-p2-cfmd,mixed,1,1851258
n4096-p2-cfmd,join,2,3999180
n4096-p2-cfmd,anti,2,1988143
n4096-p2-cfmd,mixed,2,1983496
n4096-p2-cfmd,join,3,4246182
n4096-p2-cfmd,anti,3,1768944
n4096-p2-cfmd,mixed,3,2478209
n4096-p2-cfmd,join,4,4186532
n4096-p2-cfmd,anti,4,1697808
n4096-p2-cfmd,mixed,4,1714753
n4096-p2-cfmd,join,5,3821404
n4096-p2-cfmd,anti,5,1693050
n4096-p2-cfmd,mixed,5,12927137
n4096-p2-cfmd,join,6,4501585
n4096-p2-cfmd,anti,6,1956476
n4096-p2-cfmd,mixed,6,2139029
n4096-p2-cfmd,join,7,4341704
n4096-p2-cfmd,anti,7,1955424
n4096-p2-cfmd,mixed,7,1797097
n4096-p2-cfmd,reopen,-1,23089556
n4096-p2-cfmd,left,-1,988323
n4096-p2-cfmd,right,-1,431397
n4096-p2-cfmd,final_join,-1,4264449
n4096-p2-cfmd,final_anti,-1,2008173
n4096-p2-cfmd,history_admit,-1,181622
n4096-p2-cfmd,history_left,-1,1026590
n4096-p2-cfmd,history_right,-1,315503
n4096-p2-cfmd,history_join,-1,4123837
n4096-p2-cfmd,history_anti,-1,2641364
n4096-p2-cfmd,receipts,-1,56474
n4096-p2-sqlite,seed,-1,88027539
n4096-p2-sqlite,join,0,4869206
n4096-p2-sqlite,anti,0,2200242
n4096-p2-sqlite,mixed,0,2026231
n4096-p2-sqlite,join,1,4219852
n4096-p2-sqlite,anti,1,1740131
n4096-p2-sqlite,mixed,1,1942354
n4096-p2-sqlite,join,2,3456687
n4096-p2-sqlite,anti,2,1586871
n4096-p2-sqlite,mixed,2,1984368
n4096-p2-sqlite,join,3,3300062
n4096-p2-sqlite,anti,3,1594412
n4096-p2-sqlite,mixed,3,1656786
n4096-p2-sqlite,join,4,3350998
n4096-p2-sqlite,anti,4,1558108
n4096-p2-sqlite,mixed,4,1454813
n4096-p2-sqlite,join,5,3305110
n4096-p2-sqlite,anti,5,1585389
n4096-p2-sqlite,mixed,5,3372971
n4096-p2-sqlite,join,6,3315835
n4096-p2-sqlite,anti,6,1578388
n4096-p2-sqlite,mixed,6,1640672
n4096-p2-sqlite,join,7,3260912
n4096-p2-sqlite,anti,7,1642574
n4096-p2-sqlite,mixed,7,1986130
n4096-p2-sqlite,reopen,-1,21044136
n4096-p2-sqlite,left,-1,624988
n4096-p2-sqlite,right,-1,218218
n4096-p2-sqlite,final_join,-1,3439030
n4096-p2-sqlite,final_anti,-1,1696966
n4096-p2-sqlite,history_admit,-1,147761
n4096-p2-sqlite,history_left,-1,694221
n4096-p2-sqlite,history_right,-1,311677
n4096-p2-sqlite,history_join,-1,3365711
n4096-p2-sqlite,history_anti,-1,1672549
n4096-p2-sqlite,receipts,-1,37697
n4096-p3-cfmd,seed,-1,63943917
n4096-p3-cfmd,join,0,4064559
n4096-p3-cfmd,anti,0,1627152
n4096-p3-cfmd,mixed,0,1445890
n4096-p3-cfmd,join,1,3412491
n4096-p3-cfmd,anti,1,1611087
n4096-p3-cfmd,mixed,1,1194933
n4096-p3-cfmd,join,2,3509345
n4096-p3-cfmd,anti,2,1612359
n4096-p3-cfmd,mixed,2,1261223
n4096-p3-cfmd,join,3,3561143
n4096-p3-cfmd,anti,3,1850667
n4096-p3-cfmd,mixed,3,1643836
n4096-p3-cfmd,join,4,3559401
n4096-p3-cfmd,anti,4,1614042
n4096-p3-cfmd,mixed,4,1314663
n4096-p3-cfmd,join,5,3605419
n4096-p3-cfmd,anti,5,1613070
n4096-p3-cfmd,mixed,5,1583897
n4096-p3-cfmd,join,6,3428204
n4096-p3-cfmd,anti,6,1621523
n4096-p3-cfmd,mixed,6,1269565
n4096-p3-cfmd,join,7,3422325
n4096-p3-cfmd,anti,7,1554202
n4096-p3-cfmd,mixed,7,1297446
n4096-p3-cfmd,reopen,-1,22513691
n4096-p3-cfmd,left,-1,624177
n4096-p3-cfmd,right,-1,219419
n4096-p3-cfmd,final_join,-1,3516517
n4096-p3-cfmd,final_anti,-1,1616445
n4096-p3-cfmd,history_admit,-1,135173
n4096-p3-cfmd,history_left,-1,2340802
n4096-p3-cfmd,history_right,-1,294201
n4096-p3-cfmd,history_join,-1,3825721
n4096-p3-cfmd,history_anti,-1,1712920
n4096-p3-cfmd,receipts,-1,155303
n4096-p3-sqlite,seed,-1,69484811
n4096-p3-sqlite,join,0,3657698
n4096-p3-sqlite,anti,0,1594142
n4096-p3-sqlite,mixed,0,1186140
n4096-p3-sqlite,join,1,3386822
n4096-p3-sqlite,anti,1,1706751
n4096-p3-sqlite,mixed,1,1335504
n4096-p3-sqlite,join,2,3319731
n4096-p3-sqlite,anti,2,1574903
n4096-p3-sqlite,mixed,2,1084627
n4096-p3-sqlite,join,3,3225760
n4096-p3-sqlite,anti,3,1521804
n4096-p3-sqlite,mixed,3,1271087
n4096-p3-sqlite,join,4,3527543
n4096-p3-sqlite,anti,4,1883006
n4096-p3-sqlite,mixed,4,1277146
n4096-p3-sqlite,join,5,3483337
n4096-p3-sqlite,anti,5,1608123
n4096-p3-sqlite,mixed,5,1605799
n4096-p3-sqlite,join,6,3313472
n4096-p3-sqlite,anti,6,1628714
n4096-p3-sqlite,mixed,6,1363005
n4096-p3-sqlite,join,7,3198189
n4096-p3-sqlite,anti,7,1624747
n4096-p3-sqlite,mixed,7,1231698
n4096-p3-sqlite,reopen,-1,21109595
n4096-p3-sqlite,left,-1,576836
n4096-p3-sqlite,right,-1,212208
n4096-p3-sqlite,final_join,-1,3887724
n4096-p3-sqlite,final_anti,-1,1654212
n4096-p3-sqlite,history_admit,-1,149174
n4096-p3-sqlite,history_left,-1,744728
n4096-p3-sqlite,history_right,-1,266270
n4096-p3-sqlite,history_join,-1,3450017
n4096-p3-sqlite,history_anti,-1,1716536
n4096-p3-sqlite,receipts,-1,34602
```
