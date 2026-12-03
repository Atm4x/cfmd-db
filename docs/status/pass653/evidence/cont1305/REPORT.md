# CONT1305 read cardinality and single acknowledged commit fence
Start 2026-12-03T20:00:02+00:00, cut 2026-12-03T20:20:02.890546+00:00, factual wall 1200s; selected c1710.
SQLite gate OPEN, original PASS653 6/7; original c1700 ZDM exactly 17/17; carry or scoped original tests only. Never transfer candidate results to a carried source.

## History ownership and exact verification
c1710 builds on the verified c1707 shared fixed-coordinate history. It replaces only a complete typed EntitySet Scan then len() with exact admitted B1 cardinality, with the old full-field read footprint, schema context and speculative exact source/removed/inserted checks. In native WAL publication it removes only the unwanted independent fsync of the documented internal deferred PREPARE. Exact bytes/admission/retry unchanged; COMMIT appends then successfully syncs the same fd. Explicit durable PREPARE, recovered retry, transport/cut/extents and external-freshness scope keep their own old fences. No routing workaround.
c1710 statuses {'release': '0', 'scope-tests': '0', 'scalar-sqlite': '0', 'gamma-sqlite': '0', 'scalar-previous': '0', 'gamma-previous': '0', 'large': '0', 'all-oracle': '0', 'sync-census': '0'}. Public integration 29/29 (new typed COUNT oracle plus original 28). Separate c1708 exact-fence original-unit statuses {'c1708-deferred-fence': '0', 'c1708-original-deferred': '0'}; c1710 exact selected gate scopes {'c1710-zdm-cont1236_integrated_': '0', 'c1710-zdm-cont1548_sparse_lineage_rechecks': '0', 'c1710-zdm-cont1685_real_writers_queue': '0', 'c1710-zdm-cont1696_archived_query': '0', 'c1710-zdm-cont1697_nonrelation_proof': '0', 'c1710-zdm-cont1703_partition_': '0'}.
Forwards WAL c1708 scoped state {'c1708-deferred-fence': '0', 'c1708-original-deferred': '0'}; no source promoted on that basis.

## N4096 exact original 31-operation matrix
Same fresh paired AB/BA CPU0 release windows; SQLite 3.46.1 C -O3, Rust 1.100.0 offline --locked. WAL/FULL with no close checkpoint. Reopen fresh process/runtime (cold OS page cache not asserted). Ratios are per-operation paired medians with independent bounds. Missing forward results remain pending.
| Operation | c1707 ms | SQLite, c1707 window ms | c1707/SQLite | c1710 ms | SQLite, c1710 window ms | c1710/SQLite | c1710/c1707 |
|---|---:|---:|---:|---:|---:|---:|---:|
| Γ/Bag historical admission | 0.1453 | 3.6523 | 0.040× [0.032–0.824] | 0.1365 | 3.6680 | 0.035× [0.033–0.070] | 0.948× [0.250–1.721] |
| Γ/Bag historical right | 0.3669 | 0.3080 | 1.204× [1.030–15.367] | 0.2603 | 0.3064 | 0.849× [0.817–0.950] | 1.056× [0.941–1.434] |
| Γ/Bag historical left | 0.7922 | 1.0285 | 0.808× [0.669–4.639] | 0.6834 | 1.0001 | 0.660× [0.153–0.715] | 0.873× [0.791–1.070] |
| Γ/Bag receipts | 0.0632 | 0.0211 | 3.262× [1.315–95.807] | 0.0411 | 0.0211 | 1.656× [1.282–2.310] | 0.872× [0.299–1.084] |
| Delta | 0.0254 | 0.0249 | 1.056× [0.932–1.085] | 0.0282 | 0.0246 | 1.131× [0.971–1.322] | 1.026× [0.082–1.084] |
| Γ/Bag final antijoin | 1.6484 | 1.2263 | 1.404× [1.263–5.411] | 1.6164 | 1.1776 | 1.341× [1.098–1.434] | 1.113× [0.910–1.165] |
| Γ/Bag seed | 65.0375 | 65.3235 | 1.015× [0.870–1.311] | 55.5425 | 61.0690 | 0.878× [0.373–1.137] | 0.752× [0.345–0.786] |
| Γ/Bag historical join | 4.1014 | 2.1117 | 1.944× [1.694–9.741] | 3.7489 | 2.2148 | 1.625× [1.493–1.834] | 0.899× [0.837–0.926] |
| Γ/Bag left scan | 0.6236 | 0.5875 | 1.172× [0.797–4.024] | 0.6139 | 0.5568 | 1.065× [0.917–1.283] | 0.922× [0.835–1.012] |
| Γ/Bag final join | 3.5138 | 2.2960 | 1.594× [0.919–5.686] | 3.4986 | 2.1368 | 1.580× [1.242–1.694] | 0.925× [0.877–0.945] |
| History | 0.6548 | 0.7951 | 0.792× [0.774–0.874] | 0.6912 | 0.8150 | 0.821× [0.704–1.173] | 0.868× [0.707–1.600] |
| Γ/Bag right scan | 0.2300 | 0.1847 | 1.215× [1.002–4.741] | 0.2358 | 0.1817 | 1.275× [1.014–2.902] | 0.978× [0.917–0.999] |
| Γ/Bag historical antijoin | 2.0218 | 1.1993 | 1.683× [1.209–32.762] | 1.8799 | 1.2117 | 1.474× [1.389–1.657] | 0.915× [0.818–1.236] |
| Γ/Bag join | 3.5556 | 2.2461 | 1.596× [1.466–1.638] | 3.4207 | 2.1105 | 1.608× [1.310–1.908] | 0.964× [0.895–1.055] |
| Retry | 0.0253 | 0.0180 | 1.449× [1.288–1.509] | 0.0265 | 0.0180 | 1.502× [1.303–1.868] | 1.006× [0.124–1.100] |
| Γ/Bag antijoin | 1.6618 | 1.2368 | 1.350× [1.293–1.395] | 1.5976 | 1.2231 | 1.350× [1.121–1.505] | 0.989× [0.937–1.018] |
| Delete | 1.1906 | 0.5089 | 2.245× [1.938–2.411] | 0.8928 | 0.6100 | 1.396× [1.119–1.685] | 0.636× [0.183–0.730] |
| Γ/Bag mixed transaction | 1.4622 | 0.8462 | 1.730× [1.592–1.959] | 1.1078 | 0.7816 | 1.367× [0.895–1.492] | 0.709× [0.600–0.836] |
| Insert | 1.2966 | 0.6117 | 2.146× [1.905–2.391] | 0.9945 | 0.6527 | 1.420× [1.265–2.214] | 0.645× [0.164–0.735] |
| Update | 1.2437 | 0.5461 | 2.188× [1.897–2.670] | 0.8822 | 0.5771 | 1.510× [1.343–2.380] | 0.605× [0.203–0.694] |
| Scalar mixed transaction | 1.4044 | 0.5819 | 2.468× [2.100–2.750] | 0.9822 | 0.6179 | 1.578× [1.506–2.479] | 0.674× [0.131–0.723] |
| Redo | 1.2264 | 0.5712 | 2.168× [2.042–2.459] | 0.9025 | 0.5929 | 1.529× [1.182–1.844] | 0.658× [0.196–0.756] |
| Inverse | 1.2732 | 0.5900 | 2.171× [1.945–2.313] | 0.9266 | 0.6095 | 1.496× [1.339–1.845] | 0.656× [0.157–0.702] |
| Ordered top with ties | 0.3098 | 0.3421 | 0.893× [0.876–0.927] | 0.3302 | 0.3464 | 0.933× [0.856–1.061] | 1.007× [0.403–1.164] |
| Filter | 0.3827 | 0.1384 | 2.758× [2.047–2.853] | 0.3932 | 0.1439 | 2.727× [2.470–3.602] | 0.943× [0.116–1.032] |
| Scalar seed | 99.8364 | 43.1090 | 2.374× [2.187–7.763] | 96.9826 | 47.0840 | 2.060× [1.956–4.993] | 0.758× [0.714–0.851] |
| Point | 0.0240 | 0.0053 | 4.513× [3.880–5.313] | 0.0271 | 0.0054 | 4.749× [4.142–29.007] | 1.003× [0.066–1.063] |
| Watch init | 2.7511 | 0.4307 | 5.958× [4.940–14.641] | 2.8585 | 0.4214 | 5.968× [4.985–44.547] | 1.017× [0.547–1.323] |
| Γ/Bag reopen | 22.4544 | 1.4811 | 16.850× [14.751–24.767] | 22.4296 | 1.2899 | 17.097× [0.830–17.798] | 0.932× [0.908–1.027] |
| Historical point | 0.2691 | 0.0148 | 20.323× [15.865–53.151] | 0.2514 | 0.0138 | 18.157× [17.339–129.771] | 1.078× [0.057–1.805] |
| Scalar reopen | 29.4817 | 1.0814 | 27.812× [26.014–28.600] | 30.0893 | 1.1778 | 24.736× [24.193–29.854] | 0.932× [0.839–1.016] |
- selected reference c1707 ≤1.5×: medians 12/31, all four pairs 6/31.
- selected reference c1707 ≤3×: medians 25/31, all four pairs 16/31.
- selected reference c1707 Scalar seed: absolute excess to 1.5× 35.1728 ms.
- selected reference c1707 Scalar reopen: absolute excess to 1.5× 27.8596 ms.
- selected reference c1707 Γ/Bag reopen: absolute excess to 1.5× 20.2328 ms.
- selected reference c1707 Watch init: absolute excess to 1.5× 2.1052 ms.
- selected reference c1707 Γ/Bag historical join: absolute excess to 1.5× 0.9338 ms.
- forward c1710 ≤1.5×: medians 16/31, all four pairs 10/31.
- forward c1710 ≤3×: medians 26/31, all four pairs 24/31.
- forward c1710 Scalar reopen: absolute excess to 1.5× 28.3226 ms.
- forward c1710 Scalar seed: absolute excess to 1.5× 26.3565 ms.
- forward c1710 Γ/Bag reopen: absolute excess to 1.5× 20.4948 ms.
- forward c1710 Watch init: absolute excess to 1.5× 2.2265 ms.
- forward c1710 Γ/Bag historical join: absolute excess to 1.5× 0.4268 ms.

## Independently reversed Γ c1706 control inherited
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
| c1707 verified window: gamma-1706-131072 | reopen | 0/True | 1.006 | 241032 | 194916/17428/0 | 192512/16804/0 | 212552 |
| c1707 verified window: gamma-1706-131072 | seed | 0/True | 2.704 | 247080 | 200732/18104/0 | 200732/17475/0 | 218836 |
| c1707 verified window: gamma-1706-32768 | reopen | 0/True | 0.212 | 74488 | 48608/17364/0 | 48656/16739/0 | 66456 |
| c1707 verified window: gamma-1706-32768 | seed | 0/True | 0.523 | 75996 | 50552/17852/0 | 48996/17223/0 | 68416 |
| c1707 verified window: gamma-1707-131072 | reopen | 0/True | 0.977 | 240688 | 194332/17004/0 | 194448/16379/0 | 212080 |
| c1707 verified window: gamma-1707-131072 | seed | 0/True | 2.716 | 246620 | 200548/17628/0 | 200068/16999/0 | 218364 |
| c1707 verified window: gamma-1707-32768 | reopen | 0/True | 0.434 | 74128 | 48796/16924/0 | 48852/16299/0 | 66144 |
| c1707 verified window: gamma-1707-32768 | seed | 0/True | 0.559 | 75916 | 49788/17820/0 | 48036/17191/0 | 68384 |
| c1707 verified window: gamma-sqlite-131072 | reopen | 0/True | 0.034 | 4096 | 268/1472/0 | —/—/— | 2092 |
| c1707 verified window: gamma-sqlite-131072 | seed | 0/True | 2.237 | 4480 | 2764/1872/0 | 2760/1175/0 | 4636 |
| c1707 verified window: gamma-sqlite-32768 | reopen | 0/True | 0.008 | 2944 | —/—/— | —/—/— | 1964 |
| c1707 verified window: gamma-sqlite-32768 | seed | 0/True | 0.456 | 4352 | 2748/1744/0 | 2748/1047/0 | 4492 |
| c1707 verified window: scalar-1706-1000000 | reopen | 0/True | 41.693 | 1968152 | 1819152/17052/0 | 1818640/16424/0 | 1837192 |
| c1707 verified window: scalar-1706-1000000 | seed | 0/True | 80.172 | 1945932 | 1794400/19048/0 | 1794500/18419/0 | 1813684 |
| c1707 verified window: scalar-1706-131072 | reopen | 0/True | 2.729 | 272760 | 236712/17400/0 | 236780/16776/0 | 255428 |
| c1707 verified window: scalar-1706-131072 | seed | 0/True | 6.143 | 271400 | 234948/19240/0 | 234956/18611/0 | 254704 |
| c1707 verified window: scalar-1706-131072-repeat | reopen | 0/True | 2.548 | 272444 | 236988/17176/0 | 236504/16551/0 | 255184 |
| c1707 verified window: scalar-1706-131072-repeat | seed | 0/True | 6.432 | 271460 | 235164/19236/0 | 234168/18607/0 | 254700 |
| c1707 verified window: scalar-1706-32768 | reopen | 0/True | 0.340 | 82788 | 59168/17496/0 | 57188/16871/0 | 78280 |
| c1707 verified window: scalar-1706-32768 | seed | 0/True | 1.156 | 82324 | 59168/18900/0 | 59180/18271/0 | 78632 |
| c1707 verified window: scalar-1706-4096 | reopen | 0/True | 0.030 | 27380 | 6544/17392/0 | —/—/— | 26656 |
| c1707 verified window: scalar-1706-4096 | seed | 0/True | 0.117 | 27676 | 8472/19184/0 | 7284/18555/0 | 27656 |
| c1707 verified window: scalar-1707-1000000 | reopen | 0/True | 36.128 | 1898596 | 1749712/16908/0 | 1748828/16219/0 | 1767592 |
| c1707 verified window: scalar-1707-1000000 | seed | 0/True | 64.228 | 1881892 | 1730780/18852/0 | 1730264/18224/0 | 1749680 |
| c1707 verified window: scalar-1707-131072 | reopen | 0/True | 2.176 | 263212 | 227688/16976/0 | 227796/16351/0 | 246380 |
| c1707 verified window: scalar-1707-131072 | seed | 0/True | 5.519 | 261696 | 225792/18688/0 | 224592/18059/0 | 244872 |
| c1707 verified window: scalar-1707-131072-repeat | reopen | 0/True | 2.069 | 263212 | 227536/16976/0 | 225376/16351/0 | 245984 |
| c1707 verified window: scalar-1707-131072-repeat | seed | 0/True | 5.916 | 261796 | 225876/18852/0 | 225472/18223/0 | 244960 |
| c1707 verified window: scalar-1707-32768 | reopen | 0/True | 0.298 | 79720 | 57060/16784/0 | 53828/16159/0 | 75228 |
| c1707 verified window: scalar-1707-32768 | seed | 0/True | 1.417 | 79688 | 56956/18824/0 | 56956/18195/0 | 75960 |
| c1707 verified window: scalar-1707-4096 | reopen | 0/True | 0.029 | 26828 | 6412/17168/0 | —/—/— | 26020 |
| c1707 verified window: scalar-1707-4096 | seed | 0/True | 0.113 | 27028 | 7516/18772/0 | 7604/18143/0 | 26928 |
| c1707 verified window: scalar-sqlite-1000000 | reopen | 0/True | 0.134 | 4736 | 272/2140/0 | 272/1302/0 | 2876 |
| c1707 verified window: scalar-sqlite-1000000 | seed | 0/True | 13.160 | 5248 | 2704/2596/0 | 2704/1906/0 | 5300 |
| c1707 verified window: scalar-sqlite-131072 | reopen | 0/True | 0.019 | 3200 | 268/1372/0 | —/—/— | 2036 |
| c1707 verified window: scalar-sqlite-131072 | seed | 0/True | 1.560 | 4480 | 2688/1796/0 | 2688/1106/0 | 4484 |
| c1707 verified window: scalar-sqlite-131072-repeat | reopen | 0/True | 0.020 | 3200 | 268/1340/0 | —/—/— | 2036 |
| c1707 verified window: scalar-sqlite-131072-repeat | seed | 0/True | 1.576 | 4480 | 2688/1796/0 | 2688/1106/0 | 4484 |
| c1707 verified window: scalar-sqlite-32768 | reopen | 0/True | 0.006 | 2048 | —/—/— | —/—/— | 1944 |
| c1707 verified window: scalar-sqlite-32768 | seed | 0/True | 0.409 | 4096 | 2476/1692/0 | 2196/1010/0 | 4196 |
| c1707 verified window: scalar-sqlite-4096 | reopen | 0/True | 0.001 | 1792 | —/—/— | —/—/— | 1940 |
| c1707 verified window: scalar-sqlite-4096 | seed | 0/True | 0.049 | 2176 | 536/1692/0 | 540/1010/0 | 2276 |
| c1710 matched forward window: gamma-1707-131072 | reopen | 0/True | 1.337 | 240196 | 195012/16576/0 | 194452/15963/0 | 211592 |
| c1710 matched forward window: gamma-1707-131072 | seed | 0/True | 3.094 | 246632 | 200540/17768/0 | 198200/17151/0 | 218504 |
| c1710 matched forward window: gamma-1707-32768 | reopen | 0/True | 0.223 | 74184 | 48896/17044/0 | 47708/16431/0 | 66264 |
| c1710 matched forward window: gamma-1707-32768 | seed | 0/True | 0.582 | 75716 | 50376/17552/0 | 50180/16935/0 | 68120 |
| c1710 matched forward window: gamma-1710-131072 | reopen | 0/True | 1.051 | 240692 | 194808/17072/0 | 192800/16459/0 | 212216 |
| c1710 matched forward window: gamma-1710-131072 | seed | 0/True | 2.123 | 246292 | 200352/17300/0 | 198640/16683/0 | 218040 |
| c1710 matched forward window: gamma-1710-32768 | reopen | 0/True | 0.248 | 73744 | 48704/16536/0 | 45024/15923/0 | 65760 |
| c1710 matched forward window: gamma-1710-32768 | seed | 0/True | 0.424 | 75872 | 50180/17708/0 | 50180/17091/0 | 68276 |
| c1710 matched forward window: gamma-sqlite-131072 | reopen | 0/True | 0.037 | 4096 | 268/1472/0 | —/—/— | 2092 |
| c1710 matched forward window: gamma-sqlite-131072 | seed | 0/True | 2.375 | 4480 | 2764/1872/0 | 2764/1189/0 | 4636 |
| c1710 matched forward window: gamma-sqlite-32768 | reopen | 0/True | 0.018 | 2944 | 268/1344/0 | —/—/— | 1964 |
| c1710 matched forward window: gamma-sqlite-32768 | seed | 0/True | 0.644 | 4352 | 2748/1744/0 | 2748/1061/0 | 4492 |
| c1710 matched forward window: scalar-1707-1000000 | reopen | 0/True | 36.588 | 1898332 | 1749612/16752/0 | 1749376/16125/0 | 1767452 |
| c1710 matched forward window: scalar-1707-1000000 | seed | 0/True | 83.516 | 1881756 | 1730816/18704/0 | 1730828/18073/0 | 1749592 |
| c1710 matched forward window: scalar-1707-131072 | reopen | 0/True | 2.186 | 263432 | 227800/17168/0 | 227892/16555/0 | 246216 |
| c1710 matched forward window: scalar-1707-131072 | seed | 0/True | 6.130 | 261696 | 225888/18688/0 | 225516/18071/0 | 244872 |
| c1710 matched forward window: scalar-1707-131072-repeat | reopen | 0/True | 2.118 | 263304 | 227536/17040/0 | 227660/16427/0 | 246140 |
| c1710 matched forward window: scalar-1707-131072-repeat | seed | 0/True | 6.087 | 262060 | 225776/19116/0 | 224568/18499/0 | 245224 |
| c1710 matched forward window: scalar-1707-32768 | reopen | 0/True | 0.326 | 79928 | 56648/16976/0 | 56664/16363/0 | 75496 |
| c1710 matched forward window: scalar-1707-32768 | seed | 0/True | 0.984 | 79516 | 56600/18780/0 | 55208/18163/0 | 75852 |
| c1710 matched forward window: scalar-1707-4096 | reopen | 0/True | 0.033 | 26564 | 7628/16912/0 | —/—/— | 25820 |
| c1710 matched forward window: scalar-1707-4096 | seed | 0/True | 0.343 | 26780 | 7924/18780/0 | 7424/18163/0 | 26868 |
| c1710 matched forward window: scalar-1710-1000000 | reopen | 0/True | 39.216 | 1768336 | 1749572/17048/0 | 1749648/16421/0 | 1767812 |
| c1710 matched forward window: scalar-1710-1000000 | seed | 0/True | 72.412 | 1749792 | 1730828/18912/0 | 1730644/18285/0 | 1749804 |
| c1710 matched forward window: scalar-1710-131072 | reopen | 0/True | 2.447 | 246328 | 227800/16796/0 | 226324/16183/0 | 245752 |
| c1710 matched forward window: scalar-1710-131072 | seed | 0/True | 5.384 | 245024 | 225684/18976/0 | 225012/18359/0 | 245160 |
| c1710 matched forward window: scalar-1710-131072-repeat | reopen | 0/True | 2.055 | 246436 | 227408/16924/0 | 225912/16311/0 | 245976 |
| c1710 matched forward window: scalar-1710-131072-repeat | seed | 0/True | 6.005 | 245024 | 225876/18848/0 | 224452/18231/0 | 245020 |
| c1710 matched forward window: scalar-1710-32768 | reopen | 0/True | 0.325 | 75832 | 56508/16988/0 | 56532/16375/0 | 75368 |
| c1710 matched forward window: scalar-1710-32768 | seed | 0/True | 1.165 | 75608 | 57068/18520/0 | 55076/17903/0 | 75652 |
| c1710 matched forward window: scalar-1710-4096 | reopen | 0/True | 0.034 | 26416 | 7628/16924/0 | —/—/— | 25928 |
| c1710 matched forward window: scalar-1710-4096 | seed | 0/True | 0.098 | 26800 | 7872/18544/0 | 7872/17927/0 | 26764 |
| c1710 matched forward window: scalar-sqlite-1000000 | reopen | 0/True | 0.148 | 4736 | 268/2172/0 | 268/1239/0 | 2872 |
| c1710 matched forward window: scalar-sqlite-1000000 | seed | 0/True | 14.159 | 5248 | 2704/2596/0 | 2704/1907/0 | 5300 |
| c1710 matched forward window: scalar-sqlite-131072 | reopen | 0/True | 0.020 | 3200 | 272/1340/0 | —/—/— | 2040 |
| c1710 matched forward window: scalar-sqlite-131072 | seed | 0/True | 1.388 | 4480 | 2692/1796/0 | 2692/1120/0 | 4488 |
| c1710 matched forward window: scalar-sqlite-131072-repeat | reopen | 0/True | 0.024 | 3200 | 272/1404/0 | —/—/— | 2040 |
| c1710 matched forward window: scalar-sqlite-131072-repeat | seed | 0/True | 1.609 | 4480 | 2688/1796/0 | 2688/1120/0 | 4484 |
| c1710 matched forward window: scalar-sqlite-32768 | reopen | 0/True | 0.006 | 2048 | —/—/— | —/—/— | 1940 |
| c1710 matched forward window: scalar-sqlite-32768 | seed | 0/True | 0.361 | 4096 | 2496/1692/0 | 2420/1023/0 | 4196 |
| c1710 matched forward window: scalar-sqlite-4096 | reopen | 0/True | 0.001 | 1792 | —/—/— | —/—/— | 1940 |
| c1710 matched forward window: scalar-sqlite-4096 | seed | 0/True | 0.049 | 2176 | 536/1692/0 | 544/1023/0 | 2276 |

Exact c1707 verified previous large 42/42; c1710 forward 42/42 available of 42.
Independently exhaustive 1M public all-row control 0; do not claim absent output: CFMD EXHAUSTIVE_EXACT_PUBLIC_SCALAR,1000000, SQLite EXHAUSTIVE_EXACT_PUBLIC_SCALAR,1000000.
Fresh c1707 measured retained history-owner improvement but remaining ~1.8 GiB on 1M; SQLite ~5 MiB on the matched public case. c1710 COUNT improvement is phase-specific and must not be conflated with removal of native retained sources. Extracted c1706 still describes original pre-COUNT bottlenecks, not c1710 allocator evidence.


## Actual COUNT phase envelope on the matched 1M case
- scalar-1707-1000000/seed: timed phase peak 1,749,520 KiB; later COUNT verification 1,881,928 KiB; difference +132,408 KiB. Native wait4 whole-image HWM 1,881,756 KiB.
- scalar-1707-1000000/reopen: timed phase peak 1,766,364 KiB; later COUNT verification 1,898,512 KiB; difference +132,148 KiB. Native wait4 whole-image HWM 1,898,332 KiB.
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
### 1710, separate N131072 seed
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
### 1710, separate N131072 reopen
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

## Real c1706 Heaptrack, original scoped, post scoped regression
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
census finished 2026-12-03T20:13:56Z; c1708 exact torn prefix/unit no candidate wall claim.
- 1707-32768/reopen: SYNC_OBS,fsync,0,0,0; SYNC_OBS,fdatasync,0,0,0; SYNC_OBS,fsync,0,0,0; SYNC_OBS,fdatasync,0,0,0
- 1707-32768/seed: SYNC_OBS,fsync,5,5,2086322; SYNC_OBS,fdatasync,512,512,334948857; SYNC_OBS,fsync,0,0,0; SYNC_OBS,fdatasync,0,0,0
- 1707-4096/reopen: SYNC_OBS,fsync,0,0,0; SYNC_OBS,fdatasync,0,0,0; SYNC_OBS,fsync,0,0,0; SYNC_OBS,fdatasync,0,0,0
- 1707-4096/seed: SYNC_OBS,fsync,5,5,4467393; SYNC_OBS,fdatasync,64,64,65329904; SYNC_OBS,fsync,0,0,0; SYNC_OBS,fdatasync,0,0,0
- 1710-32768/reopen: SYNC_OBS,fsync,0,0,0; SYNC_OBS,fdatasync,0,0,0; SYNC_OBS,fsync,0,0,0; SYNC_OBS,fdatasync,0,0,0
- 1710-32768/seed: SYNC_OBS,fsync,5,5,2684021; SYNC_OBS,fdatasync,256,256,218482399; SYNC_OBS,fsync,0,0,0; SYNC_OBS,fdatasync,0,0,0
- 1710-4096/reopen: SYNC_OBS,fsync,0,0,0; SYNC_OBS,fdatasync,0,0,0; SYNC_OBS,fsync,0,0,0; SYNC_OBS,fdatasync,0,0,0
- 1710-4096/seed: SYNC_OBS,fsync,5,5,2525455; SYNC_OBS,fdatasync,32,32,20461743; SYNC_OBS,fsync,0,0,0; SYNC_OBS,fdatasync,0,0,0
- sqlite-32768/reopen: SYNC_OBS,fsync,0,0,0; SYNC_OBS,fdatasync,0,0,0; SYNC_OBS,fsync,0,0,0; SYNC_OBS,fdatasync,0,0,0
- sqlite-32768/seed: SYNC_OBS,fsync,0,0,0; SYNC_OBS,fdatasync,269,269,199134782; SYNC_OBS,fsync,0,0,0; SYNC_OBS,fdatasync,0,0,0
- sqlite-4096/reopen: SYNC_OBS,fsync,0,0,0; SYNC_OBS,fdatasync,0,0,0; SYNC_OBS,fsync,0,0,0; SYNC_OBS,fdatasync,0,0,0
- sqlite-4096/seed: SYNC_OBS,fsync,0,0,0; SYNC_OBS,fdatasync,45,45,30628136; SYNC_OBS,fsync,0,0,0; SYNC_OBS,fdatasync,0,0,0

## Previous exact COUNT hotspot
Fresh c1706 extracted Heaptrack at 32,768 rows traced 32,768 × 96 B directly to DirectRelationRoot::visit_logical_rows → rel_eval::eval_scan → SourceScopedRead488::count_objects530. The typed COUNT materializes a complete raw row vector then returns len(). This is a real public-path allocation, but it does not explain the majority of durable retained residency.
Exact historical c1706 N1M phase VmRSS: seed 1,813,236 KiB, verify 1,945,624 KiB; fresh reopen 1,836,272 KiB, verify 1,968,412 KiB. At 1M the public COUNT after reopen contributes ~129 MiB of sampled peak increment above the reopen phase, not a pure per-call allocator total. Current RSS benchmark reports both actual phases and full process peak. A separate exhaustive public oracle compares every literal ID/value after the memory windows.
Isolated c1709 production/type check status {'c1709-check': '0'}: project exact count of the same prepared raw Scan. Preserve original full-field read footprint and schema/type admission (the existing relational count-expression footprint can demand fewer fields), exact B1/pinned owner, and the certified staged source plus additions minus removals. Standalone permission-denied and old-pin tests are required before promotion. The same change is selected only as a c1710 part if all release/scoped evidence succeeds.

## Next independently identified retained roster owner
Fresh c1706 Heaptrack cold Scalar N32768 allocates 4.72 MB of fixed-width EntityId arrays in 2,304 decoded rosters (nine per 128-row transaction here). Equal exact arrays can share their immutable typed buffer without merging carrier/type/role or insertion/deletion semantics. c1711 explores direct decode into allocator-owned rosters and exact lookup of equal buffers within only one delta. Old wire and strict sorted/same-ID/disjoint-source checks retained. No RSS savings from this experiment are claimed pending independent owner and real 1M runs.
c1711 draft proof state {'c1711-check': '0', 'c1711-check.initial': '0', 'c1711-check.roster-pool-first': '101', 'c1711-independent-wire': '0', 'c1711-roster-test': '0', 'c1711-roster-test.initial': '101', 'c1711-test-check.initial': '124'}; production check is not sufficient.
c1712 R&D prototype captures logical-LSN to adjacent already-admitted physical prefix-fence offsets; bounded pinned inode reread authenticates exact one envelope including atomic groups/AEAD. It neither replaces full semantic opening checks nor demonstrates a page-backed owner or memory result; archived formats and public gates untouched.
c1712 exact bounded authenticated envelope status {'c1712-bounded-read': '0', 'c1712-original-group': '0'}; c1713 detached generation lease {'c1713-generation-lease': '124'}.
Another measured N4096 gap remains Watch init. Source inspection found a rebuilt map of every canonical Set class even for untransformed raw Scan, where the admitted B1 owner already proves one occurrence per class and exact rank. An isolated c1714 experiment saves that map by reusing the pinned B1 and keeping sparse current visible replacements plus a compact retirement bitset. It must preserve semantic coalescing versus raw visible representative, original permissions and cursor rollback; no runtime numbers claimed.
c1714 exact status {'c1714-check': '0'}.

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

### c1716 reversible receipt prototype (not an RSS result)
Private receipt issuer maps exact EffectId to source/target, transaction identity, COMMIT/PREPARE LSN and CRC obtained only from previously admitted paired owners. Plain COMMIT admission projects the one verified ordinary PREPARE; group admission revalidates the one physical envelope and exact member boundaries but semantically decodes only one requested member. Offset and policy are not caller inputs. The projected durable receipt should equal independent eager original, with post-cut appends excluded, even after rotation/compaction; both physical frame proof and semantic identity guards are retained. Current prototype explicitly rejects extent, carried, and replacement PREPARE forms in this legacy prototype reader, does not route any production request or displace existing owners, and cannot be promoted until it handles all valid forms and owner eviction/issuance under the complete original cold admission. Same bytes mean the same parsing and projection by deterministic old functions, not a new identity law for equal digest.

### Live owner census requested after CONT1305
Former c1710 N131072 (isolated requested allocator) pre-query seed 204,849,887 Global live requested B including 104,650,411 exact explicitly tagged B, untagged remainder 100,199,476; cold before query 209,325,033 including tagged 104,845,115 and untagged 104,479,918. The cold split includes 62,588,280 tagged mixed-owner persistent COW pages, 17,039,464 Native, 7,602,176 explicit History, 17,580,032 Value, 35,163 Physical; Metadata, history scratch, Journal and codec counters zero at that boundary, not evidence that WAL retained through untagged owners is zero. After release of DB only 1,847/1,849 B Global live, so object lifetime ownership explains the large live total at 131k; old post-drop OS samples were not barrier-exact and trimmed before drop, and cannot establish allocator retention. The new synchronized census takes native anon/file RSS/PSS and Rust requested-live in order baseline, timed seed/reopen end before any read, after exact verify and after actual DB-drop; malloc_trim is opt-in and only after all meaningful surfaces. Inspect both sizes and determine true dominant owner before choosing next production change. Tagged bucket subtotal counted once inside Global; any finer stack geometry must not be added as extra.


## Raw outcomes and samples, separate diagnostic scopes
<details><summary>c1707 verified window: gamma-1706-131072/reopen.json</summary>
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

<details><summary>c1707 verified window: gamma-1706-131072/seed.json</summary>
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

<details><summary>c1707 verified window: gamma-1706-32768/reopen.json</summary>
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

<details><summary>c1707 verified window: gamma-1706-32768/seed.json</summary>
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

<details><summary>c1707 verified window: gamma-1707-131072/reopen.json</summary>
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

<details><summary>c1707 verified window: gamma-1707-131072/seed.json</summary>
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

<details><summary>c1707 verified window: gamma-1707-32768/reopen.json</summary>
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

<details><summary>c1707 verified window: gamma-1707-32768/seed.json</summary>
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

<details><summary>c1707 verified window: gamma-sqlite-131072/reopen.json</summary>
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

<details><summary>c1707 verified window: gamma-sqlite-131072/seed.json</summary>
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

<details><summary>c1707 verified window: gamma-sqlite-32768/reopen.json</summary>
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

<details><summary>c1707 verified window: gamma-sqlite-32768/seed.json</summary>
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

<details><summary>c1707 verified window: scalar-1706-1000000/reopen.json</summary>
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

<details><summary>c1707 verified window: scalar-1706-1000000/seed.json</summary>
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

<details><summary>c1707 verified window: scalar-1706-131072/reopen.json</summary>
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

<details><summary>c1707 verified window: scalar-1706-131072/seed.json</summary>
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

<details><summary>c1707 verified window: scalar-1706-131072-repeat/reopen.json</summary>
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

<details><summary>c1707 verified window: scalar-1706-131072-repeat/seed.json</summary>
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

<details><summary>c1707 verified window: scalar-1706-32768/reopen.json</summary>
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

<details><summary>c1707 verified window: scalar-1706-32768/seed.json</summary>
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

<details><summary>c1707 verified window: scalar-1706-4096/reopen.json</summary>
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

<details><summary>c1707 verified window: scalar-1706-4096/seed.json</summary>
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

<details><summary>c1707 verified window: scalar-1707-1000000/reopen.json</summary>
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

<details><summary>c1707 verified window: scalar-1707-1000000/seed.json</summary>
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

<details><summary>c1707 verified window: scalar-1707-131072/reopen.json</summary>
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

<details><summary>c1707 verified window: scalar-1707-131072/seed.json</summary>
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

<details><summary>c1707 verified window: scalar-1707-131072-repeat/reopen.json</summary>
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

<details><summary>c1707 verified window: scalar-1707-131072-repeat/seed.json</summary>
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

<details><summary>c1707 verified window: scalar-1707-32768/reopen.json</summary>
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

<details><summary>c1707 verified window: scalar-1707-32768/seed.json</summary>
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

<details><summary>c1707 verified window: scalar-1707-4096/reopen.json</summary>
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

<details><summary>c1707 verified window: scalar-1707-4096/seed.json</summary>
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

<details><summary>c1707 verified window: scalar-sqlite-1000000/reopen.json</summary>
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

<details><summary>c1707 verified window: scalar-sqlite-1000000/seed.json</summary>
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

<details><summary>c1707 verified window: scalar-sqlite-131072/reopen.json</summary>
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

<details><summary>c1707 verified window: scalar-sqlite-131072/seed.json</summary>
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

<details><summary>c1707 verified window: scalar-sqlite-131072-repeat/reopen.json</summary>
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

<details><summary>c1707 verified window: scalar-sqlite-131072-repeat/seed.json</summary>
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

<details><summary>c1707 verified window: scalar-sqlite-32768/reopen.json</summary>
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

<details><summary>c1707 verified window: scalar-sqlite-32768/seed.json</summary>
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

<details><summary>c1707 verified window: scalar-sqlite-4096/reopen.json</summary>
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

<details><summary>c1707 verified window: scalar-sqlite-4096/seed.json</summary>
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

<details><summary>c1710 matched forward window: gamma-1707-131072/reopen.json</summary>
```json
{
  "binary": "large-owner-c1707-gamma",
  "mode": "reopen",
  "n": 131072,
  "utc": "2026-12-03T20:08:40.842787+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 240196,
  "rss_accounting": "native_wait4",
  "cpu_user": 1.636445,
  "cpu_sys": 0.202556,
  "wall_s": 2.040374793999945,
  "events": [
    [
      0.003241022999645793,
      "begin",
      "reopen"
    ],
    [
      1.3402996950007946,
      "end",
      "reopen"
    ],
    [
      1.3403042419995472,
      "begin",
      "steady"
    ],
    [
      1.4427168910006003,
      "end",
      "steady"
    ],
    [
      1.4427203459999873,
      "begin",
      "left"
    ],
    [
      1.4427225090003049,
      "end",
      "left"
    ],
    [
      1.4427241419998609,
      "begin",
      "right"
    ],
    [
      1.4428043010011606,
      "end",
      "right"
    ],
    [
      1.442805523000061,
      "begin",
      "join"
    ],
    [
      1.820288848999553,
      "end",
      "join"
    ],
    [
      1.8202962499999558,
      "begin",
      "anti"
    ],
    [
      1.9132567340002424,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "reopen": 1.3370586720011488,
    "steady": 0.10241264900105307,
    "left": 2.163000317523256e-06,
    "right": 8.015900129976217e-05,
    "join": 0.3774833259994921,
    "anti": 0.09296048400028667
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
      "VmHWM": 211588,
      "VmRSS": 211588,
      "RssAnon": 195012,
      "RssFile": 16576,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 210415,
      "Pss_Anon": 194452,
      "Pss_File": 15963,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 211592,
      "VmRSS": 211592,
      "RssAnon": 195012,
      "RssFile": 16580,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 55,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 210975,
      "Pss_Anon": 195012,
      "Pss_File": 15963,
      "Pss_Shmem": 0
    },
    "join": {
      "VmHWM": 236176,
      "VmRSS": 236176,
      "RssAnon": 218124,
      "RssFile": 18052,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 189,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 235559,
      "Pss_Anon": 218124,
      "Pss_File": 17435,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 240196,
      "VmRSS": 240160,
      "RssAnon": 221916,
      "RssFile": 18244,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 238,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 239267,
      "Pss_Anon": 221640,
      "Pss_File": 17627,
      "Pss_Shmem": 0
    },
    "between": {
      "VmHWM": 240196,
      "VmRSS": 238036,
      "RssAnon": 219728,
      "RssFile": 18308,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 282,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 237419,
      "Pss_Anon": 219728,
      "Pss_File": 17691,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 211588,
      "VmRSS": 211588,
      "RssAnon": 195012,
      "RssFile": 16576,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 211592,
      "VmRSS": 211592,
      "RssAnon": 195012,
      "RssFile": 16580,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 55,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 210975,
      "Pss_Anon": 195012,
      "Pss_File": 15963,
      "Pss_Shmem": 0
    },
    "left": {},
    "right": {},
    "join": {
      "VmHWM": 236176,
      "VmRSS": 236176,
      "RssAnon": 218124,
      "RssFile": 18052,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 189,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "anti": {
      "VmHWM": 240196,
      "VmRSS": 238744,
      "RssAnon": 220500,
      "RssFile": 18244,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 238,
      "read_bytes": 0,
      "write_bytes": 0
    }
  },
  "final_sample": {
    "VmHWM": 240196,
    "VmRSS": 238036,
    "RssAnon": 219728,
    "RssFile": 18308,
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

<details><summary>c1710 matched forward window: gamma-1707-131072/seed.json</summary>
```json
{
  "binary": "large-owner-c1707-gamma",
  "mode": "seed",
  "n": 131072,
  "utc": "2026-12-03T20:08:36.971806+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 246632,
  "rss_accounting": "native_wait4",
  "cpu_user": 2.064547,
  "cpu_sys": 0.368759,
  "wall_s": 3.8702223930013133,
  "events": [
    [
      0.0027079270003014244,
      "begin",
      "create"
    ],
    [
      0.0068010840004717465,
      "end",
      "create"
    ],
    [
      0.006803587000831612,
      "begin",
      "seed"
    ],
    [
      3.1008831470007863,
      "end",
      "seed"
    ],
    [
      3.1008876340001734,
      "begin",
      "steady"
    ],
    [
      3.2028619880002225,
      "end",
      "steady"
    ],
    [
      3.2028650129996095,
      "begin",
      "left"
    ],
    [
      3.2028669960000116,
      "end",
      "left"
    ],
    [
      3.2028683879998425,
      "begin",
      "right"
    ],
    [
      3.2028708520010696,
      "end",
      "right"
    ],
    [
      3.202872154000943,
      "begin",
      "join"
    ],
    [
      3.6207411690011213,
      "end",
      "join"
    ],
    [
      3.6207517650000227,
      "begin",
      "anti"
    ],
    [
      3.720400703999985,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "create": 0.004093157000170322,
    "seed": 3.0940795599999547,
    "steady": 0.10197435400004906,
    "left": 1.983000402105972e-06,
    "right": 2.4640012270538136e-06,
    "join": 0.4178690150001785,
    "anti": 0.09964893899996241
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
      "VmHWM": 218308,
      "VmRSS": 218308,
      "RssAnon": 200540,
      "RssFile": 17768,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18574187,
      "read_bytes": 0,
      "write_bytes": 26947584,
      "Pss": 215351,
      "Pss_Anon": 198200,
      "Pss_File": 17151,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 218504,
      "VmRSS": 218504,
      "RssAnon": 200736,
      "RssFile": 17768,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18592600,
      "read_bytes": 0,
      "write_bytes": 26980352,
      "Pss": 218023,
      "Pss_Anon": 200744,
      "Pss_File": 17279,
      "Pss_Shmem": 0
    },
    "join": {
      "VmHWM": 243068,
      "VmRSS": 243068,
      "RssAnon": 224340,
      "RssFile": 18728,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18592734,
      "read_bytes": 0,
      "write_bytes": 26980352,
      "Pss": 242451,
      "Pss_Anon": 224340,
      "Pss_File": 18111,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 246716,
      "VmRSS": 246716,
      "RssAnon": 227860,
      "RssFile": 18856,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18592783,
      "read_bytes": 0,
      "write_bytes": 26980352,
      "Pss": 246099,
      "Pss_Anon": 227860,
      "Pss_File": 18239,
      "Pss_Shmem": 0
    },
    "between": {
      "VmHWM": 246632,
      "VmRSS": 244484,
      "RssAnon": 225628,
      "RssFile": 18856,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18592827,
      "read_bytes": 0,
      "write_bytes": 26980352,
      "Pss": 243867,
      "Pss_Anon": 225628,
      "Pss_File": 18239,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 218308,
      "VmRSS": 218308,
      "RssAnon": 200540,
      "RssFile": 17768,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18574187,
      "read_bytes": 0,
      "write_bytes": 26947584
    },
    "steady": {
      "VmHWM": 218504,
      "VmRSS": 218504,
      "RssAnon": 200736,
      "RssFile": 17768,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18592600,
      "read_bytes": 0,
      "write_bytes": 26980352,
      "Pss": 218023,
      "Pss_Anon": 200744,
      "Pss_File": 17279,
      "Pss_Shmem": 0
    },
    "left": {},
    "right": {},
    "join": {
      "VmHWM": 243068,
      "VmRSS": 243068,
      "RssAnon": 224340,
      "RssFile": 18728,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18592734,
      "read_bytes": 0,
      "write_bytes": 26980352
    },
    "anti": {
      "VmHWM": 246716,
      "VmRSS": 246716,
      "RssAnon": 227860,
      "RssFile": 18856,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18592783,
      "read_bytes": 0,
      "write_bytes": 26980352,
      "Pss": 246099,
      "Pss_Anon": 227860,
      "Pss_File": 18239,
      "Pss_Shmem": 0
    }
  },
  "final_sample": {
    "VmHWM": 246632,
    "VmRSS": 244484,
    "RssAnon": 225628,
    "RssFile": 18856,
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

<details><summary>c1710 matched forward window: gamma-1707-32768/reopen.json</summary>
```json
{
  "binary": "large-owner-c1707-gamma",
  "mode": "reopen",
  "n": 32768,
  "utc": "2026-12-03T20:08:27.070524+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 74184,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.316426,
  "cpu_sys": 0.028238,
  "wall_s": 0.45021065500077384,
  "events": [
    [
      0.003022459999556304,
      "begin",
      "reopen"
    ],
    [
      0.22602390500105685,
      "end",
      "reopen"
    ],
    [
      0.22602817100050743,
      "begin",
      "steady"
    ],
    [
      0.327017990000968,
      "end",
      "steady"
    ],
    [
      0.3270235380005033,
      "begin",
      "left"
    ],
    [
      0.3270267429998057,
      "end",
      "left"
    ],
    [
      0.327029236999806,
      "begin",
      "right"
    ],
    [
      0.3270321910003986,
      "end",
      "right"
    ],
    [
      0.32703458499963745,
      "begin",
      "join"
    ],
    [
      0.40077530100097647,
      "end",
      "join"
    ],
    [
      0.40078103900123097,
      "begin",
      "anti"
    ],
    [
      0.4220030550004594,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "reopen": 0.22300144500150054,
    "steady": 0.10098981900046056,
    "left": 3.204999302397482e-06,
    "right": 2.9540005925809965e-06,
    "join": 0.07374071600133902,
    "anti": 0.02122201599922846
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
      "VmHWM": 65940,
      "VmRSS": 65940,
      "RssAnon": 48896,
      "RssFile": 17044,
      "RssShmem": 0,
      "rchar": 4595651,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 64139,
      "Pss_Anon": 47708,
      "Pss_File": 16431,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 66264,
      "VmRSS": 66264,
      "RssAnon": 49088,
      "RssFile": 17176,
      "RssShmem": 0,
      "rchar": 4595907,
      "wchar": 55,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 65647,
      "Pss_Anon": 49088,
      "Pss_File": 16559,
      "Pss_Shmem": 0
    },
    "join": {
      "VmHWM": 73216,
      "VmRSS": 73216,
      "RssAnon": 54632,
      "RssFile": 18584,
      "RssShmem": 0,
      "rchar": 4595907,
      "wchar": 188,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 71947,
      "Pss_Anon": 53980,
      "Pss_File": 17967,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 74184,
      "VmRSS": 74040,
      "RssAnon": 55392,
      "RssFile": 18648,
      "RssShmem": 0,
      "rchar": 4595907,
      "wchar": 278,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "between": {
      "VmHWM": 74184,
      "VmRSS": 74068,
      "RssAnon": 55292,
      "RssFile": 18776,
      "RssShmem": 0,
      "rchar": 4595907,
      "wchar": 278,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 73387,
      "Pss_Anon": 55292,
      "Pss_File": 18095,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 65940,
      "VmRSS": 65940,
      "RssAnon": 48896,
      "RssFile": 17044,
      "RssShmem": 0,
      "rchar": 4595651,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 66264,
      "VmRSS": 66264,
      "RssAnon": 49088,
      "RssFile": 17176,
      "RssShmem": 0,
      "rchar": 4595907,
      "wchar": 55,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 65647,
      "Pss_Anon": 49088,
      "Pss_File": 16559,
      "Pss_Shmem": 0
    },
    "left": {},
    "right": {},
    "join": {
      "VmHWM": 73216,
      "VmRSS": 73216,
      "RssAnon": 54632,
      "RssFile": 18584,
      "RssShmem": 0,
      "rchar": 4595907,
      "wchar": 188,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "anti": {
      "VmHWM": 74184,
      "VmRSS": 73940,
      "RssAnon": 55292,
      "RssFile": 18648,
      "RssShmem": 0,
      "rchar": 4595907,
      "wchar": 278,
      "read_bytes": 0,
      "write_bytes": 0
    }
  },
  "final_sample": {
    "VmHWM": 74184,
    "VmRSS": 74068,
    "RssAnon": 55292,
    "RssFile": 18776,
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

<details><summary>c1710 matched forward window: gamma-1707-32768/seed.json</summary>
```json
{
  "binary": "large-owner-c1707-gamma",
  "mode": "seed",
  "n": 32768,
  "utc": "2026-12-03T20:08:26.138387+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 75716,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.450103,
  "cpu_sys": 0.083796,
  "wall_s": 0.9310596830000577,
  "events": [
    [
      0.010325140001441468,
      "begin",
      "create"
    ],
    [
      0.025450234001255012,
      "end",
      "create"
    ],
    [
      0.025455652001255658,
      "begin",
      "seed"
    ],
    [
      0.6074944300016796,
      "end",
      "seed"
    ],
    [
      0.607565827000144,
      "begin",
      "steady"
    ],
    [
      0.7097785260011733,
      "end",
      "steady"
    ],
    [
      0.7102886140000919,
      "begin",
      "left"
    ],
    [
      0.7215347800010932,
      "end",
      "left"
    ],
    [
      0.7215373540002474,
      "begin",
      "right"
    ],
    [
      0.7215692520003358,
      "end",
      "right"
    ],
    [
      0.7215709250012878,
      "begin",
      "join"
    ],
    [
      0.853351105000911,
      "end",
      "join"
    ],
    [
      0.8533556320016942,
      "begin",
      "anti"
    ],
    [
      0.8734255190011027,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "create": 0.015125093999813544,
    "seed": 0.5820387780004239,
    "steady": 0.10221269900102925,
    "left": 0.011246166001001257,
    "right": 3.189800008840393e-05,
    "join": 0.13178017999962321,
    "anti": 0.02006988699940848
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
    "create": {
      "VmHWM": 6752,
      "VmRSS": 6752,
      "RssAnon": 388,
      "RssFile": 6364,
      "RssShmem": 0,
      "rchar": 7798,
      "wchar": 19,
      "read_bytes": 21606400,
      "write_bytes": 0
    },
    "seed": {
      "VmHWM": 67928,
      "VmRSS": 67928,
      "RssAnon": 50376,
      "RssFile": 17552,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4576965,
      "read_bytes": 22491136,
      "write_bytes": 6668288,
      "Pss": 67115,
      "Pss_Anon": 50180,
      "Pss_File": 16935,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 68120,
      "VmRSS": 68120,
      "RssAnon": 50568,
      "RssFile": 17552,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4594912,
      "read_bytes": 22491136,
      "write_bytes": 6692864,
      "Pss": 67503,
      "Pss_Anon": 50568,
      "Pss_File": 16935,
      "Pss_Shmem": 0
    },
    "between": {
      "VmHWM": 75716,
      "VmRSS": 75520,
      "RssAnon": 56752,
      "RssFile": 18768,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4595135,
      "read_bytes": 22491136,
      "write_bytes": 6692864,
      "Pss": 74903,
      "Pss_Anon": 56752,
      "Pss_File": 18151,
      "Pss_Shmem": 0
    },
    "left": {
      "VmHWM": 68568,
      "VmRSS": 68568,
      "RssAnon": 50568,
      "RssFile": 18000,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4594946,
      "read_bytes": 22491136,
      "write_bytes": 6692864
    },
    "join": {
      "VmHWM": 74924,
      "VmRSS": 74924,
      "RssAnon": 56284,
      "RssFile": 18640,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4595045,
      "read_bytes": 22491136,
      "write_bytes": 6692864,
      "Pss": 73559,
      "Pss_Anon": 55536,
      "Pss_File": 18023,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 75504,
      "VmRSS": 75504,
      "RssAnon": 56736,
      "RssFile": 18768,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4595093,
      "read_bytes": 22491136,
      "write_bytes": 6692864,
      "Pss": 74963,
      "Pss_Anon": 56812,
      "Pss_File": 18151,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {
      "VmHWM": 6752,
      "VmRSS": 6752,
      "RssAnon": 388,
      "RssFile": 6364,
      "RssShmem": 0,
      "rchar": 7798,
      "wchar": 19,
      "read_bytes": 21606400,
      "write_bytes": 0
    },
    "seed": {
      "VmHWM": 67928,
      "VmRSS": 67928,
      "RssAnon": 50376,
      "RssFile": 17552,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4576965,
      "read_bytes": 22491136,
      "write_bytes": 6668288
    },
    "steady": {
      "VmHWM": 68120,
      "VmRSS": 68120,
      "RssAnon": 50568,
      "RssFile": 17552,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4594912,
      "read_bytes": 22491136,
      "write_bytes": 6692864,
      "Pss": 67503,
      "Pss_Anon": 50568,
      "Pss_File": 16935,
      "Pss_Shmem": 0
    },
    "left": {
      "VmHWM": 68568,
      "VmRSS": 68568,
      "RssAnon": 50568,
      "RssFile": 18000,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4594946,
      "read_bytes": 22491136,
      "write_bytes": 6692864
    },
    "right": {},
    "join": {
      "VmHWM": 74924,
      "VmRSS": 74924,
      "RssAnon": 56284,
      "RssFile": 18640,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4595045,
      "read_bytes": 22491136,
      "write_bytes": 6692864
    },
    "anti": {
      "VmHWM": 75504,
      "VmRSS": 75504,
      "RssAnon": 56736,
      "RssFile": 18768,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4595093,
      "read_bytes": 22491136,
      "write_bytes": 6692864,
      "Pss": 74963,
      "Pss_Anon": 56812,
      "Pss_File": 18151,
      "Pss_Shmem": 0
    }
  },
  "final_sample": {
    "VmHWM": 75716,
    "VmRSS": 75520,
    "RssAnon": 56752,
    "RssFile": 18768,
    "RssShmem": 0,
    "rchar": 10963,
    "wchar": 4595135,
    "read_bytes": 22491136,
    "write_bytes": 6692864,
    "Pss": 74903,
    "Pss_Anon": 56752,
    "Pss_File": 18151,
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

<details><summary>c1710 matched forward window: gamma-1710-131072/reopen.json</summary>
```json
{
  "binary": "large-owner-c1710-gamma",
  "mode": "reopen",
  "n": 131072,
  "utc": "2026-12-03T20:08:35.233810+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 240692,
  "rss_accounting": "native_wait4",
  "cpu_user": 1.41713,
  "cpu_sys": 0.157791,
  "wall_s": 1.7351078140000027,
  "events": [
    [
      0.0025365360015712213,
      "begin",
      "reopen"
    ],
    [
      1.05403015200136,
      "end",
      "reopen"
    ],
    [
      1.0540341579999222,
      "begin",
      "steady"
    ],
    [
      1.1549533670004166,
      "end",
      "steady"
    ],
    [
      1.1549573330012208,
      "begin",
      "left"
    ],
    [
      1.154959637000502,
      "end",
      "left"
    ],
    [
      1.1549613590013905,
      "begin",
      "right"
    ],
    [
      1.1549642240006506,
      "end",
      "right"
    ],
    [
      1.1549660060009046,
      "begin",
      "join"
    ],
    [
      1.5243134120009927,
      "end",
      "join"
    ],
    [
      1.5243178690016066,
      "begin",
      "anti"
    ],
    [
      1.623920062000252,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "reopen": 1.0514936159997887,
    "steady": 0.10091920900049445,
    "left": 2.303999281139113e-06,
    "right": 2.8649992600549012e-06,
    "join": 0.3693474060000881,
    "anti": 0.09960219299864548
  },
  "phase_max": {
    "startup": {
      "VmHWM": 212,
      "VmRSS": 212,
      "RssAnon": 104,
      "RssFile": 108,
      "RssShmem": 0,
      "rchar": 956,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "reopen": {
      "VmHWM": 211880,
      "VmRSS": 211880,
      "RssAnon": 194808,
      "RssFile": 17072,
      "RssShmem": 0,
      "rchar": 18593299,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 209259,
      "Pss_Anon": 192800,
      "Pss_File": 16459,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 212216,
      "VmRSS": 212216,
      "RssAnon": 195012,
      "RssFile": 17204,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 55,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 211599,
      "Pss_Anon": 195012,
      "Pss_File": 16587,
      "Pss_Shmem": 0
    },
    "join": {
      "VmHWM": 236736,
      "VmRSS": 236736,
      "RssAnon": 218124,
      "RssFile": 18612,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 189,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 236119,
      "Pss_Anon": 218124,
      "Pss_File": 17995,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 240692,
      "VmRSS": 240660,
      "RssAnon": 221920,
      "RssFile": 18740,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 238,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 239367,
      "Pss_Anon": 221244,
      "Pss_File": 18123,
      "Pss_Shmem": 0
    },
    "between": {
      "VmHWM": 240692,
      "VmRSS": 238532,
      "RssAnon": 219728,
      "RssFile": 18804,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 282,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 237915,
      "Pss_Anon": 219728,
      "Pss_File": 18187,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 211880,
      "VmRSS": 211880,
      "RssAnon": 194808,
      "RssFile": 17072,
      "RssShmem": 0,
      "rchar": 18593299,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 212216,
      "VmRSS": 212216,
      "RssAnon": 195012,
      "RssFile": 17204,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 55,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 211599,
      "Pss_Anon": 195012,
      "Pss_File": 16587,
      "Pss_Shmem": 0
    },
    "left": {},
    "right": {},
    "join": {
      "VmHWM": 236736,
      "VmRSS": 236736,
      "RssAnon": 218124,
      "RssFile": 18612,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 189,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "anti": {
      "VmHWM": 240692,
      "VmRSS": 239240,
      "RssAnon": 220500,
      "RssFile": 18740,
      "RssShmem": 0,
      "rchar": 18593555,
      "wchar": 238,
      "read_bytes": 0,
      "write_bytes": 0
    }
  },
  "final_sample": {
    "VmHWM": 240692,
    "VmRSS": 238532,
    "RssAnon": 219728,
    "RssFile": 18804,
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

<details><summary>c1710 matched forward window: gamma-1710-131072/seed.json</summary>
```json
{
  "binary": "large-owner-c1710-gamma",
  "mode": "seed",
  "n": 131072,
  "utc": "2026-12-03T20:08:32.442200+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 246292,
  "rss_accounting": "native_wait4",
  "cpu_user": 1.615497,
  "cpu_sys": 0.451507,
  "wall_s": 2.7912782010007504,
  "events": [
    [
      0.002576541999587789,
      "begin",
      "create"
    ],
    [
      0.006767120999938925,
      "end",
      "create"
    ],
    [
      0.006771598000341328,
      "begin",
      "seed"
    ],
    [
      2.1294248860012885,
      "end",
      "seed"
    ],
    [
      2.1294307250009297,
      "begin",
      "steady"
    ],
    [
      2.229538223000418,
      "end",
      "steady"
    ],
    [
      2.229542109000249,
      "begin",
      "left"
    ],
    [
      2.2296033710008487,
      "end",
      "left"
    ],
    [
      2.2296050929999183,
      "begin",
      "right"
    ],
    [
      2.2296072270000877,
      "end",
      "right"
    ],
    [
      2.2296088189996226,
      "begin",
      "join"
    ],
    [
      2.586886115001107,
      "end",
      "join"
    ],
    [
      2.5868925049999234,
      "begin",
      "anti"
    ],
    [
      2.670711882999967,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "create": 0.004190579000351136,
    "seed": 2.122653288000947,
    "steady": 0.10010749799948826,
    "left": 6.12620005995268e-05,
    "right": 2.1340001694625244e-06,
    "join": 0.3572772960014845,
    "anti": 0.0838193780000438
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
      "VmHWM": 217652,
      "VmRSS": 217652,
      "RssAnon": 200352,
      "RssFile": 17300,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18556028,
      "read_bytes": 0,
      "write_bytes": 22740992,
      "Pss": 215323,
      "Pss_Anon": 198640,
      "Pss_File": 16683,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 218040,
      "VmRSS": 218040,
      "RssAnon": 200740,
      "RssFile": 17300,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18592600,
      "read_bytes": 0,
      "write_bytes": 22786048,
      "Pss": 217423,
      "Pss_Anon": 200740,
      "Pss_File": 16683,
      "Pss_Shmem": 0
    },
    "join": {
      "VmHWM": 242668,
      "VmRSS": 242668,
      "RssAnon": 224344,
      "RssFile": 18324,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18592734,
      "read_bytes": 0,
      "write_bytes": 22786048,
      "Pss": 242051,
      "Pss_Anon": 224344,
      "Pss_File": 17707,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 246312,
      "VmRSS": 246312,
      "RssAnon": 227860,
      "RssFile": 18452,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18592783,
      "read_bytes": 0,
      "write_bytes": 22786048,
      "Pss": 245699,
      "Pss_Anon": 227864,
      "Pss_File": 17835,
      "Pss_Shmem": 0
    },
    "between": {
      "VmHWM": 246292,
      "VmRSS": 244084,
      "RssAnon": 225632,
      "RssFile": 18452,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18592827,
      "read_bytes": 0,
      "write_bytes": 22786048,
      "Pss": 243467,
      "Pss_Anon": 225632,
      "Pss_File": 17835,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 217652,
      "VmRSS": 217652,
      "RssAnon": 200352,
      "RssFile": 17300,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18556028,
      "read_bytes": 0,
      "write_bytes": 22740992
    },
    "steady": {
      "VmHWM": 218040,
      "VmRSS": 218040,
      "RssAnon": 200740,
      "RssFile": 17300,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18592600,
      "read_bytes": 0,
      "write_bytes": 22786048,
      "Pss": 217423,
      "Pss_Anon": 200740,
      "Pss_File": 16683,
      "Pss_Shmem": 0
    },
    "left": {},
    "right": {},
    "join": {
      "VmHWM": 242668,
      "VmRSS": 242668,
      "RssAnon": 224344,
      "RssFile": 18324,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18592734,
      "read_bytes": 0,
      "write_bytes": 22786048
    },
    "anti": {
      "VmHWM": 246312,
      "VmRSS": 246312,
      "RssAnon": 227860,
      "RssFile": 18452,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 18592783,
      "read_bytes": 0,
      "write_bytes": 22786048,
      "Pss": 245699,
      "Pss_Anon": 227864,
      "Pss_File": 17835,
      "Pss_Shmem": 0
    }
  },
  "final_sample": {
    "VmHWM": 246292,
    "VmRSS": 244084,
    "RssAnon": 225632,
    "RssFile": 18452,
    "RssShmem": 0,
    "rchar": 10963,
    "wchar": 18592827,
    "read_bytes": 0,
    "write_bytes": 22786048,
    "Pss": 243467,
    "Pss_Anon": 225632,
    "Pss_File": 17835,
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

<details><summary>c1710 matched forward window: gamma-1710-32768/reopen.json</summary>
```json
{
  "binary": "large-owner-c1710-gamma",
  "mode": "reopen",
  "n": 32768,
  "utc": "2026-12-03T20:08:28.189887+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 73744,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.326717,
  "cpu_sys": 0.037637,
  "wall_s": 0.46914718600055494,
  "events": [
    [
      0.0023915890014905017,
      "begin",
      "reopen"
    ],
    [
      0.25081639000018185,
      "end",
      "reopen"
    ],
    [
      0.2508204460009438,
      "begin",
      "steady"
    ],
    [
      0.35093356400102493,
      "end",
      "steady"
    ],
    [
      0.35093744000005245,
      "begin",
      "left"
    ],
    [
      0.35103029000129027,
      "end",
      "left"
    ],
    [
      0.3510323230002541,
      "begin",
      "right"
    ],
    [
      0.35103426600107923,
      "end",
      "right"
    ],
    [
      0.3510360380005295,
      "begin",
      "join"
    ],
    [
      0.4277187670013518,
      "end",
      "join"
    ],
    [
      0.42772323400095047,
      "begin",
      "anti"
    ],
    [
      0.4457591450009204,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "reopen": 0.24842480099869135,
    "steady": 0.10011311800008116,
    "left": 9.285000123782083e-05,
    "right": 1.9430008251219988e-06,
    "join": 0.07668272900082229,
    "anti": 0.01803591099996993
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
      "VmHWM": 65240,
      "VmRSS": 65240,
      "RssAnon": 48704,
      "RssFile": 16536,
      "RssShmem": 0,
      "rchar": 4595651,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 60947,
      "Pss_Anon": 45024,
      "Pss_File": 15923,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 65760,
      "VmRSS": 65760,
      "RssAnon": 49092,
      "RssFile": 16668,
      "RssShmem": 0,
      "rchar": 4595907,
      "wchar": 55,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 65143,
      "Pss_Anon": 49092,
      "Pss_File": 16051,
      "Pss_Shmem": 0
    },
    "join": {
      "VmHWM": 72864,
      "VmRSS": 72864,
      "RssAnon": 54724,
      "RssFile": 18140,
      "RssShmem": 0,
      "rchar": 4595907,
      "wchar": 188,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 71543,
      "Pss_Anon": 54020,
      "Pss_File": 17523,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 73600,
      "VmRSS": 73600,
      "RssAnon": 55396,
      "RssFile": 18204,
      "RssShmem": 0,
      "rchar": 4595907,
      "wchar": 236,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "between": {
      "VmHWM": 73744,
      "VmRSS": 73500,
      "RssAnon": 55296,
      "RssFile": 18204,
      "RssShmem": 0,
      "rchar": 4595907,
      "wchar": 278,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 72883,
      "Pss_Anon": 55296,
      "Pss_File": 17587,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 65240,
      "VmRSS": 65240,
      "RssAnon": 48704,
      "RssFile": 16536,
      "RssShmem": 0,
      "rchar": 4595651,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 65760,
      "VmRSS": 65760,
      "RssAnon": 49092,
      "RssFile": 16668,
      "RssShmem": 0,
      "rchar": 4595907,
      "wchar": 55,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 65143,
      "Pss_Anon": 49092,
      "Pss_File": 16051,
      "Pss_Shmem": 0
    },
    "left": {},
    "right": {},
    "join": {
      "VmHWM": 72864,
      "VmRSS": 72864,
      "RssAnon": 54724,
      "RssFile": 18140,
      "RssShmem": 0,
      "rchar": 4595907,
      "wchar": 188,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "anti": {
      "VmHWM": 73600,
      "VmRSS": 73600,
      "RssAnon": 55396,
      "RssFile": 18204,
      "RssShmem": 0,
      "rchar": 4595907,
      "wchar": 236,
      "read_bytes": 0,
      "write_bytes": 0
    }
  },
  "final_sample": {
    "VmHWM": 73744,
    "VmRSS": 73500,
    "RssAnon": 55296,
    "RssFile": 18204,
    "RssShmem": 0,
    "rchar": 4595907,
    "wchar": 278,
    "read_bytes": 0,
    "write_bytes": 0,
    "Pss": 72883,
    "Pss_Anon": 55296,
    "Pss_File": 17587,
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

<details><summary>c1710 matched forward window: gamma-1710-32768/seed.json</summary>
```json
{
  "binary": "large-owner-c1710-gamma",
  "mode": "seed",
  "n": 32768,
  "utc": "2026-12-03T20:08:27.523542+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 75872,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.377265,
  "cpu_sys": 0.045218,
  "wall_s": 0.6659504559993366,
  "events": [
    [
      0.0026595629988150904,
      "begin",
      "create"
    ],
    [
      0.007141258000046946,
      "end",
      "create"
    ],
    [
      0.007144262999645434,
      "begin",
      "seed"
    ],
    [
      0.43133257099907496,
      "end",
      "seed"
    ],
    [
      0.43133891099932953,
      "begin",
      "steady"
    ],
    [
      0.5328606139992189,
      "end",
      "steady"
    ],
    [
      0.5328663229993253,
      "begin",
      "left"
    ],
    [
      0.533096019000368,
      "end",
      "left"
    ],
    [
      0.5331508910003322,
      "begin",
      "right"
    ],
    [
      0.5331553679989156,
      "end",
      "right"
    ],
    [
      0.533173675999933,
      "begin",
      "join"
    ],
    [
      0.610819129000447,
      "end",
      "join"
    ],
    [
      0.6108250580000458,
      "begin",
      "anti"
    ],
    [
      0.633870403000401,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "create": 0.004481695001231856,
    "seed": 0.4241883079994295,
    "steady": 0.10152170299988938,
    "left": 0.0002296960010426119,
    "right": 4.4769985834136605e-06,
    "join": 0.07764545300051395,
    "anti": 0.023045345000355155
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
      "VmHWM": 67888,
      "VmRSS": 67888,
      "RssAnon": 50180,
      "RssFile": 17708,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4559065,
      "read_bytes": 0,
      "write_bytes": 5603328,
      "Pss": 67271,
      "Pss_Anon": 50180,
      "Pss_File": 17091,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 68276,
      "VmRSS": 68276,
      "RssAnon": 50568,
      "RssFile": 17708,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4594912,
      "read_bytes": 0,
      "write_bytes": 5644288,
      "Pss": 67659,
      "Pss_Anon": 50568,
      "Pss_File": 17091,
      "Pss_Shmem": 0
    },
    "left": {
      "VmHWM": 68788,
      "VmRSS": 68788,
      "RssAnon": 50568,
      "RssFile": 18220,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4595045,
      "read_bytes": 0,
      "write_bytes": 5644288
    },
    "join": {
      "VmHWM": 75144,
      "VmRSS": 75144,
      "RssAnon": 56284,
      "RssFile": 18860,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4595045,
      "read_bytes": 0,
      "write_bytes": 5644288,
      "Pss": 73779,
      "Pss_Anon": 55536,
      "Pss_File": 18243,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 75872,
      "VmRSS": 75676,
      "RssAnon": 56752,
      "RssFile": 18924,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4595093,
      "read_bytes": 0,
      "write_bytes": 5644288,
      "Pss": 75059,
      "Pss_Anon": 56752,
      "Pss_File": 18307,
      "Pss_Shmem": 0
    },
    "between": {
      "VmHWM": 75872,
      "VmRSS": 75676,
      "RssAnon": 56752,
      "RssFile": 18924,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4595135,
      "read_bytes": 0,
      "write_bytes": 5644288
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 67888,
      "VmRSS": 67888,
      "RssAnon": 50180,
      "RssFile": 17708,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4559065,
      "read_bytes": 0,
      "write_bytes": 5603328,
      "Pss": 67271,
      "Pss_Anon": 50180,
      "Pss_File": 17091,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 68276,
      "VmRSS": 68276,
      "RssAnon": 50568,
      "RssFile": 17708,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4594912,
      "read_bytes": 0,
      "write_bytes": 5644288,
      "Pss": 67659,
      "Pss_Anon": 50568,
      "Pss_File": 17091,
      "Pss_Shmem": 0
    },
    "left": {
      "VmHWM": 68788,
      "VmRSS": 68788,
      "RssAnon": 50568,
      "RssFile": 18220,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4595045,
      "read_bytes": 0,
      "write_bytes": 5644288
    },
    "right": {},
    "join": {
      "VmHWM": 75144,
      "VmRSS": 75144,
      "RssAnon": 56284,
      "RssFile": 18860,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4595045,
      "read_bytes": 0,
      "write_bytes": 5644288
    },
    "anti": {
      "VmHWM": 75872,
      "VmRSS": 75676,
      "RssAnon": 56752,
      "RssFile": 18924,
      "RssShmem": 0,
      "rchar": 10963,
      "wchar": 4595093,
      "read_bytes": 0,
      "write_bytes": 5644288,
      "Pss": 75059,
      "Pss_Anon": 56752,
      "Pss_File": 18307,
      "Pss_Shmem": 0
    }
  },
  "final_sample": {
    "VmHWM": 75872,
    "VmRSS": 75676,
    "RssAnon": 56752,
    "RssFile": 18924,
    "RssShmem": 0,
    "rchar": 10963,
    "wchar": 4595135,
    "read_bytes": 0,
    "write_bytes": 5644288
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

<details><summary>c1710 matched forward window: gamma-sqlite-131072/reopen.json</summary>
```json
{
  "binary": "large-gamma-sqlite",
  "mode": "reopen",
  "n": 131072,
  "utc": "2026-12-03T20:08:32.187357+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 4096,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.108463,
  "cpu_sys": 0.03144,
  "wall_s": 0.24192866299927118,
  "events": [
    [
      0.0028336529994703596,
      "begin",
      "reopen"
    ],
    [
      0.03984787400077039,
      "end",
      "reopen"
    ],
    [
      0.03985293199912121,
      "begin",
      "steady"
    ],
    [
      0.13996884299922385,
      "end",
      "steady"
    ],
    [
      0.13997425100023975,
      "begin",
      "left"
    ],
    [
      0.14221324900063337,
      "end",
      "left"
    ],
    [
      0.14221605400052795,
      "begin",
      "right"
    ],
    [
      0.1426946539995697,
      "end",
      "right"
    ],
    [
      0.14269664700077556,
      "begin",
      "join"
    ],
    [
      0.1921895619998395,
      "end",
      "join"
    ],
    [
      0.19219430900011503,
      "begin",
      "anti"
    ],
    [
      0.24098732700076653,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "reopen": 0.03701422100130003,
    "steady": 0.10011591100010264,
    "left": 0.0022389980003936216,
    "right": 0.0004785999990417622,
    "join": 0.04949291499906394,
    "anti": 0.0487930180006515
  },
  "phase_max": {
    "startup": {
      "VmHWM": 128,
      "VmRSS": 128,
      "RssAnon": 104,
      "RssFile": 24,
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
      "rchar": 84696664,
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
      "Pss": 1427,
      "Pss_Anon": 324,
      "Pss_File": 1103,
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
      "Pss": 3440,
      "Pss_Anon": 2312,
      "Pss_File": 1128,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 4112,
      "VmRSS": 4112,
      "RssAnon": 2312,
      "RssFile": 1800,
      "RssShmem": 0,
      "rchar": 111167112,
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
      "rchar": 84696664,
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
      "Pss": 1427,
      "Pss_Anon": 324,
      "Pss_File": 1103,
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
      "Pss": 3440,
      "Pss_Anon": 2312,
      "Pss_File": 1128,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 4112,
      "VmRSS": 4112,
      "RssAnon": 2312,
      "RssFile": 1800,
      "RssShmem": 0,
      "rchar": 111167112,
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
    "rchar": 111167112,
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

<details><summary>c1710 matched forward window: gamma-sqlite-131072/seed.json</summary>
```json
{
  "binary": "large-gamma-sqlite",
  "mode": "seed",
  "n": 131072,
  "utc": "2026-12-03T20:08:29.598014+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 4480,
  "rss_accounting": "native_wait4",
  "cpu_user": 1.47591,
  "cpu_sys": 0.220588,
  "wall_s": 2.5887334939998254,
  "events": [
    [
      0.002616896999825258,
      "begin",
      "create"
    ],
    [
      0.010915831999227521,
      "end",
      "create"
    ],
    [
      0.010919528000158607,
      "begin",
      "seed"
    ],
    [
      2.3857344089992694,
      "end",
      "seed"
    ],
    [
      2.385738195000158,
      "begin",
      "steady"
    ],
    [
      2.485821185999157,
      "end",
      "steady"
    ],
    [
      2.4858254629998555,
      "begin",
      "left"
    ],
    [
      2.4879973199986125,
      "end",
      "left"
    ],
    [
      2.4879992629994376,
      "begin",
      "right"
    ],
    [
      2.4886097719991085,
      "end",
      "right"
    ],
    [
      2.488611814998876,
      "begin",
      "join"
    ],
    [
      2.5388774479997664,
      "end",
      "join"
    ],
    [
      2.538882986000317,
      "begin",
      "anti"
    ],
    [
      2.587878517999343,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "create": 0.008298934999402263,
    "seed": 2.3748148809991108,
    "steady": 0.10008299099899887,
    "left": 0.0021718569987569936,
    "right": 0.0006105089996708557,
    "join": 0.050265633000890375,
    "anti": 0.04899553199902584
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
      "VmHWM": 4636,
      "VmRSS": 4636,
      "RssAnon": 2764,
      "RssFile": 1872,
      "RssShmem": 0,
      "rchar": 394992,
      "wchar": 100437993,
      "read_bytes": 0,
      "write_bytes": 104865792,
      "Pss": 3953,
      "Pss_Anon": 2764,
      "Pss_File": 1189,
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
      "Pss": 3953,
      "Pss_Anon": 2764,
      "Pss_File": 1189,
      "Pss_Shmem": 0
    },
    "join": {
      "VmHWM": 4644,
      "VmRSS": 4644,
      "RssAnon": 2764,
      "RssFile": 1880,
      "RssShmem": 0,
      "rchar": 7153392,
      "wchar": 100524734,
      "read_bytes": 0,
      "write_bytes": 104955904,
      "Pss": 3961,
      "Pss_Anon": 2764,
      "Pss_File": 1197,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 4644,
      "VmRSS": 4644,
      "RssAnon": 2764,
      "RssFile": 1880,
      "RssShmem": 0,
      "rchar": 10979056,
      "wchar": 100524783,
      "read_bytes": 0,
      "write_bytes": 104955904,
      "Pss": 3961,
      "Pss_Anon": 2764,
      "Pss_File": 1197,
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
      "Pss": 3953,
      "Pss_Anon": 2764,
      "Pss_File": 1189,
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
      "rchar": 7153392,
      "wchar": 100524734,
      "read_bytes": 0,
      "write_bytes": 104955904,
      "Pss": 3961,
      "Pss_Anon": 2764,
      "Pss_File": 1197,
      "Pss_Shmem": 0
    },
    "anti": {
      "VmHWM": 4644,
      "VmRSS": 4644,
      "RssAnon": 2764,
      "RssFile": 1880,
      "RssShmem": 0,
      "rchar": 10979056,
      "wchar": 100524783,
      "read_bytes": 0,
      "write_bytes": 104955904,
      "Pss": 3961,
      "Pss_Anon": 2764,
      "Pss_File": 1197,
      "Pss_Shmem": 0
    }
  },
  "final_sample": {
    "VmHWM": 4644,
    "VmRSS": 4644,
    "RssAnon": 2764,
    "RssFile": 1880,
    "RssShmem": 0,
    "rchar": 10979056,
    "wchar": 100524783,
    "read_bytes": 0,
    "write_bytes": 104955904,
    "Pss": 3961,
    "Pss_Anon": 2764,
    "Pss_File": 1197,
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

<details><summary>c1710 matched forward window: gamma-sqlite-32768/reopen.json</summary>
```json
{
  "binary": "large-gamma-sqlite",
  "mode": "reopen",
  "n": 32768,
  "utc": "2026-12-03T20:08:29.446692+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 2944,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.026395,
  "cpu_sys": 0.018098,
  "wall_s": 0.1473459319986432,
  "events": [
    [
      0.003835239998807083,
      "begin",
      "reopen"
    ],
    [
      0.022026467999239685,
      "end",
      "reopen"
    ],
    [
      0.02203258699955768,
      "begin",
      "steady"
    ],
    [
      0.12223794300007285,
      "end",
      "steady"
    ],
    [
      0.1222426499989524,
      "begin",
      "left"
    ],
    [
      0.12289361900002405,
      "end",
      "left"
    ],
    [
      0.12289565199898789,
      "begin",
      "right"
    ],
    [
      0.12309569299941359,
      "end",
      "right"
    ],
    [
      0.12309779599854664,
      "begin",
      "join"
    ],
    [
      0.13343493799948192,
      "end",
      "join"
    ],
    [
      0.13343839299886895,
      "begin",
      "anti"
    ],
    [
      0.1462257419989328,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "reopen": 0.018191228000432602,
    "steady": 0.10020535600051517,
    "left": 0.000650969001071644,
    "right": 0.00020004100042569917,
    "join": 0.010337142000935273,
    "anti": 0.012787349000063841
  },
  "phase_max": {
    "startup": {
      "VmHWM": 184,
      "VmRSS": 184,
      "RssAnon": 104,
      "RssFile": 80,
      "RssShmem": 0,
      "rchar": 1636,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "reopen": {
      "VmHWM": 1612,
      "VmRSS": 1612,
      "RssAnon": 268,
      "RssFile": 1344,
      "RssShmem": 0,
      "rchar": 9828024,
      "wchar": 27,
      "read_bytes": 0,
      "write_bytes": 28672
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
      "Pss": 1299,
      "Pss_Anon": 324,
      "Pss_File": 975,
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
    "reopen": {
      "VmHWM": 1612,
      "VmRSS": 1612,
      "RssAnon": 268,
      "RssFile": 1344,
      "RssShmem": 0,
      "rchar": 9828024,
      "wchar": 27,
      "read_bytes": 0,
      "write_bytes": 28672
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
      "Pss": 1299,
      "Pss_Anon": 324,
      "Pss_File": 975,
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

<details><summary>c1710 matched forward window: gamma-sqlite-32768/seed.json</summary>
```json
{
  "binary": "large-gamma-sqlite",
  "mode": "seed",
  "n": 32768,
  "utc": "2026-12-03T20:08:28.660153+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 4352,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.349447,
  "cpu_sys": 0.123055,
  "wall_s": 0.784928935001517,
  "events": [
    [
      0.00277677000121912,
      "begin",
      "create"
    ],
    [
      0.015135806001126184,
      "end",
      "create"
    ],
    [
      0.015139441000428633,
      "begin",
      "seed"
    ],
    [
      0.6595855400009896,
      "end",
      "seed"
    ],
    [
      0.6595903670004191,
      "begin",
      "steady"
    ],
    [
      0.7597571650003374,
      "end",
      "steady"
    ],
    [
      0.759763494001163,
      "begin",
      "left"
    ],
    [
      0.7609977110005275,
      "end",
      "left"
    ],
    [
      0.7610010759999568,
      "begin",
      "right"
    ],
    [
      0.7614963010000793,
      "end",
      "right"
    ],
    [
      0.7614992760009045,
      "begin",
      "join"
    ],
    [
      0.7728306230001181,
      "end",
      "join"
    ],
    [
      0.772835990999738,
      "begin",
      "anti"
    ],
    [
      0.7829766780014324,
      "end",
      "anti"
    ]
  ],
  "phase_s": {
    "create": 0.012359035999907064,
    "seed": 0.6444460990005609,
    "steady": 0.10016679799991834,
    "left": 0.0012342169993644347,
    "right": 0.0004952250001224456,
    "join": 0.011331346999213565,
    "anti": 0.01014068700169446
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
    "create": {
      "VmHWM": 2024,
      "VmRSS": 2024,
      "RssAnon": 340,
      "RssFile": 1684,
      "RssShmem": 0,
      "rchar": 9968,
      "wchar": 70599,
      "read_bytes": 16384,
      "write_bytes": 147456
    },
    "seed": {
      "VmHWM": 4492,
      "VmRSS": 4492,
      "RssAnon": 2748,
      "RssFile": 1744,
      "RssShmem": 0,
      "rchar": 46832,
      "wchar": 24164401,
      "read_bytes": 16384,
      "write_bytes": 25329664,
      "Pss": 3809,
      "Pss_Anon": 2748,
      "Pss_File": 1061,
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
      "read_bytes": 16384,
      "write_bytes": 25427968,
      "Pss": 3809,
      "Pss_Anon": 2748,
      "Pss_File": 1061,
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
      "read_bytes": 16384,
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
      "read_bytes": 16384,
      "write_bytes": 25427968
    }
  },
  "phase_end": {
    "create": {
      "VmHWM": 2024,
      "VmRSS": 2024,
      "RssAnon": 340,
      "RssFile": 1684,
      "RssShmem": 0,
      "rchar": 9968,
      "wchar": 70599,
      "read_bytes": 16384,
      "write_bytes": 147456
    },
    "seed": {
      "VmHWM": 4492,
      "VmRSS": 4492,
      "RssAnon": 2748,
      "RssFile": 1744,
      "RssShmem": 0,
      "rchar": 46832,
      "wchar": 24164401,
      "read_bytes": 16384,
      "write_bytes": 25329664
    },
    "steady": {
      "VmHWM": 4492,
      "VmRSS": 4492,
      "RssAnon": 2748,
      "RssFile": 1744,
      "RssShmem": 0,
      "rchar": 46832,
      "wchar": 24259208,
      "read_bytes": 16384,
      "write_bytes": 25427968,
      "Pss": 3809,
      "Pss_Anon": 2748,
      "Pss_File": 1061,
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
      "read_bytes": 16384,
      "write_bytes": 25427968
    },
    "anti": {}
  },
  "final_sample": {
    "VmHWM": 4436,
    "VmRSS": 4436,
    "RssAnon": 2748,
    "RssFile": 1688,
    "RssShmem": 0,
    "rchar": 599792,
    "wchar": 24259419,
    "read_bytes": 16384,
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

<details><summary>c1710 matched forward window: scalar-1707-1000000/reopen.json</summary>
```json
{
  "binary": "large-owner-c1707",
  "mode": "reopen",
  "n": 1000000,
  "utc": "2026-12-03T20:12:22.819692+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 1898332,
  "rss_accounting": "native_wait4",
  "cpu_user": 28.732468,
  "cpu_sys": 2.380657,
  "wall_s": 39.3127670549984,
  "events": [
    [
      0.0033827249990281416,
      "begin",
      "reopen"
    ],
    [
      36.59124812099981,
      "end",
      "reopen"
    ],
    [
      36.59125344899985,
      "begin",
      "steady"
    ],
    [
      36.69163871599994,
      "end",
      "steady"
    ],
    [
      36.69164504499895,
      "begin",
      "verify"
    ],
    [
      37.59267024699875,
      "end",
      "verify"
    ],
    [
      37.59267571499913,
      "begin",
      "close"
    ],
    [
      39.23045985399949,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "reopen": 36.58786539600078,
    "steady": 0.10038526700009243,
    "verify": 0.9010252019998006,
    "close": 1.6377841390003596
  },
  "phase_max": {
    "startup": {
      "VmHWM": 200,
      "VmRSS": 200,
      "RssAnon": 100,
      "RssFile": 100,
      "RssShmem": 0,
      "rchar": 1524,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "reopen": {
      "VmHWM": 1766364,
      "VmRSS": 1766364,
      "RssAnon": 1749612,
      "RssFile": 16752,
      "RssShmem": 0,
      "rchar": 293658660,
      "wchar": 19,
      "read_bytes": 614400,
      "write_bytes": 0,
      "Pss": 1765500,
      "Pss_Anon": 1749376,
      "Pss_File": 16125,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 1767452,
      "VmRSS": 1767452,
      "RssAnon": 1749716,
      "RssFile": 17736,
      "RssShmem": 0,
      "rchar": 293658916,
      "wchar": 129,
      "read_bytes": 614400,
      "write_bytes": 0,
      "Pss": 1766821,
      "Pss_Anon": 1749716,
      "Pss_File": 17105,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 1898512,
      "VmRSS": 1898512,
      "RssAnon": 1880216,
      "RssFile": 18296,
      "RssShmem": 0,
      "rchar": 293658916,
      "wchar": 239,
      "read_bytes": 614400,
      "write_bytes": 0,
      "Pss": 1897881,
      "Pss_Anon": 1880216,
      "Pss_File": 17665,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 1898332,
      "VmRSS": 1875136,
      "RssAnon": 1856776,
      "RssFile": 18360,
      "RssShmem": 0,
      "rchar": 293658916,
      "wchar": 288,
      "read_bytes": 614400,
      "write_bytes": 0,
      "Pss": 1874505,
      "Pss_Anon": 1856776,
      "Pss_File": 17729,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 1766364,
      "VmRSS": 1766364,
      "RssAnon": 1749612,
      "RssFile": 16752,
      "RssShmem": 0,
      "rchar": 293658660,
      "wchar": 19,
      "read_bytes": 614400,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 1767452,
      "VmRSS": 1767452,
      "RssAnon": 1749716,
      "RssFile": 17736,
      "RssShmem": 0,
      "rchar": 293658916,
      "wchar": 129,
      "read_bytes": 614400,
      "write_bytes": 0,
      "Pss": 1766821,
      "Pss_Anon": 1749716,
      "Pss_File": 17105,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 1898332,
      "VmRSS": 1897632,
      "RssAnon": 1879336,
      "RssFile": 18296,
      "RssShmem": 0,
      "rchar": 293658916,
      "wchar": 239,
      "read_bytes": 614400,
      "write_bytes": 0
    },
    "close": {
      "VmHWM": 1898332,
      "VmRSS": 1875136,
      "RssAnon": 1856776,
      "RssFile": 18360,
      "RssShmem": 0,
      "rchar": 293658916,
      "wchar": 288,
      "read_bytes": 614400,
      "write_bytes": 0
    }
  },
  "final_sample": {
    "VmHWM": 1898332,
    "VmRSS": 1875136,
    "RssAnon": 1856776,
    "RssFile": 18360,
    "RssShmem": 0,
    "rchar": 293658916,
    "wchar": 288,
    "read_bytes": 614400,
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

<details><summary>c1710 matched forward window: scalar-1707-1000000/seed.json</summary>
```json
{
  "binary": "large-owner-c1707",
  "mode": "seed",
  "n": 1000000,
  "utc": "2026-12-03T20:10:56.081144+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 1881756,
  "rss_accounting": "native_wait4",
  "cpu_user": 55.67699,
  "cpu_sys": 6.307516,
  "wall_s": 86.73814051099907,
  "events": [
    [
      0.008058601000811905,
      "begin",
      "create"
    ],
    [
      0.01633457699972496,
      "end",
      "create"
    ],
    [
      0.016339084000719595,
      "begin",
      "seed"
    ],
    [
      83.53186357400045,
      "end",
      "seed"
    ],
    [
      83.53186934299993,
      "begin",
      "steady"
    ],
    [
      83.64313898,
      "end",
      "steady"
    ],
    [
      83.64314295599979,
      "begin",
      "verify"
    ],
    [
      84.46259825400011,
      "end",
      "verify"
    ],
    [
      84.46260258999973,
      "begin",
      "close"
    ],
    [
      86.66695850399992,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "create": 0.008275975998913054,
    "seed": 83.51552448999973,
    "steady": 0.11126963700007764,
    "verify": 0.8194552980003209,
    "close": 2.204355914000189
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
      "VmHWM": 1749520,
      "VmRSS": 1749520,
      "RssAnon": 1730816,
      "RssFile": 18704,
      "RssShmem": 0,
      "rchar": 10896,
      "wchar": 293658134,
      "read_bytes": 1892352,
      "write_bytes": 357642240,
      "Pss": 1748901,
      "Pss_Anon": 1730828,
      "Pss_File": 18073,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 1749592,
      "VmRSS": 1749592,
      "RssAnon": 1730828,
      "RssFile": 18764,
      "RssShmem": 0,
      "rchar": 10896,
      "wchar": 293658349,
      "read_bytes": 1892352,
      "write_bytes": 357646336,
      "Pss": 1749025,
      "Pss_Anon": 1730892,
      "Pss_File": 18133,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 1881928,
      "VmRSS": 1881928,
      "RssAnon": 1863164,
      "RssFile": 18764,
      "RssShmem": 0,
      "rchar": 10896,
      "wchar": 293658459,
      "read_bytes": 1892352,
      "write_bytes": 357646336,
      "Pss": 1881297,
      "Pss_Anon": 1863164,
      "Pss_File": 18133,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 1881756,
      "VmRSS": 1858488,
      "RssAnon": 1839724,
      "RssFile": 18764,
      "RssShmem": 0,
      "rchar": 10896,
      "wchar": 293658508,
      "read_bytes": 1892352,
      "write_bytes": 357646336,
      "Pss": 1857857,
      "Pss_Anon": 1839724,
      "Pss_File": 18133,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 1749520,
      "VmRSS": 1749520,
      "RssAnon": 1730816,
      "RssFile": 18704,
      "RssShmem": 0,
      "rchar": 10896,
      "wchar": 293658134,
      "read_bytes": 1892352,
      "write_bytes": 357642240,
      "Pss": 1748901,
      "Pss_Anon": 1730828,
      "Pss_File": 18073,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 1749592,
      "VmRSS": 1749592,
      "RssAnon": 1730828,
      "RssFile": 18764,
      "RssShmem": 0,
      "rchar": 10896,
      "wchar": 293658349,
      "read_bytes": 1892352,
      "write_bytes": 357646336,
      "Pss": 1749025,
      "Pss_Anon": 1730892,
      "Pss_File": 18133,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 1881928,
      "VmRSS": 1881928,
      "RssAnon": 1863164,
      "RssFile": 18764,
      "RssShmem": 0,
      "rchar": 10896,
      "wchar": 293658459,
      "read_bytes": 1892352,
      "write_bytes": 357646336,
      "Pss": 1881297,
      "Pss_Anon": 1863164,
      "Pss_File": 18133,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 1881756,
      "VmRSS": 1858488,
      "RssAnon": 1839724,
      "RssFile": 18764,
      "RssShmem": 0,
      "rchar": 10896,
      "wchar": 293658508,
      "read_bytes": 1892352,
      "write_bytes": 357646336
    }
  },
  "final_sample": {
    "VmHWM": 1881756,
    "VmRSS": 1858488,
    "RssAnon": 1839724,
    "RssFile": 18764,
    "RssShmem": 0,
    "rchar": 10896,
    "wchar": 293658508,
    "read_bytes": 1892352,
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

<details><summary>c1710 matched forward window: scalar-1707-131072/reopen.json</summary>
```json
{
  "binary": "large-owner-c1707",
  "mode": "reopen",
  "n": 131072,
  "utc": "2026-12-03T20:07:53.682551+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 263432,
  "rss_accounting": "native_wait4",
  "cpu_user": 1.969085,
  "cpu_sys": 0.337554,
  "wall_s": 2.5168692560000636,
  "events": [
    [
      0.003075585998885799,
      "begin",
      "reopen"
    ],
    [
      2.1887365999991744,
      "end",
      "reopen"
    ],
    [
      2.188743059999979,
      "begin",
      "steady"
    ],
    [
      2.2914430769997125,
      "end",
      "steady"
    ],
    [
      2.2915176690003136,
      "begin",
      "verify"
    ],
    [
      2.3579334989990457,
      "end",
      "verify"
    ],
    [
      2.3579385970006115,
      "begin",
      "close"
    ],
    [
      2.503118070999335,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "reopen": 2.1856610140002886,
    "steady": 0.10270001699973363,
    "verify": 0.06641582999873208,
    "close": 0.14517947399872355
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
      "VmHWM": 244968,
      "VmRSS": 244968,
      "RssAnon": 227800,
      "RssFile": 17168,
      "RssShmem": 0,
      "rchar": 38512463,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 244447,
      "Pss_Anon": 227892,
      "Pss_File": 16555,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 246216,
      "VmRSS": 246216,
      "RssAnon": 227956,
      "RssFile": 18260,
      "RssShmem": 0,
      "rchar": 38512719,
      "wchar": 124,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 245599,
      "Pss_Anon": 227956,
      "Pss_File": 17643,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 259920,
      "VmRSS": 259920,
      "RssAnon": 241276,
      "RssFile": 18644,
      "RssShmem": 0,
      "rchar": 38512719,
      "wchar": 229,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 259435,
      "Pss_Anon": 241408,
      "Pss_File": 18027,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 263432,
      "VmRSS": 260416,
      "RssAnon": 241708,
      "RssFile": 18708,
      "RssShmem": 0,
      "rchar": 38512719,
      "wchar": 277,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 259799,
      "Pss_Anon": 241708,
      "Pss_File": 18091,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 244968,
      "VmRSS": 244968,
      "RssAnon": 227800,
      "RssFile": 17168,
      "RssShmem": 0,
      "rchar": 38512463,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 244447,
      "Pss_Anon": 227892,
      "Pss_File": 16555,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 246216,
      "VmRSS": 246216,
      "RssAnon": 227956,
      "RssFile": 18260,
      "RssShmem": 0,
      "rchar": 38512719,
      "wchar": 124,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 245599,
      "Pss_Anon": 227956,
      "Pss_File": 17643,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 259920,
      "VmRSS": 259920,
      "RssAnon": 241276,
      "RssFile": 18644,
      "RssShmem": 0,
      "rchar": 38512719,
      "wchar": 229,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 259435,
      "Pss_Anon": 241408,
      "Pss_File": 18027,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 263432,
      "VmRSS": 260416,
      "RssAnon": 241708,
      "RssFile": 18708,
      "RssShmem": 0,
      "rchar": 38512719,
      "wchar": 277,
      "read_bytes": 0,
      "write_bytes": 0
    }
  },
  "final_sample": {
    "VmHWM": 263432,
    "VmRSS": 260416,
    "RssAnon": 241708,
    "RssFile": 18708,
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

<details><summary>c1710 matched forward window: scalar-1707-131072/seed.json</summary>
```json
{
  "binary": "large-owner-c1707",
  "mode": "seed",
  "n": 131072,
  "utc": "2026-12-03T20:07:47.015586+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 261696,
  "rss_accounting": "native_wait4",
  "cpu_user": 4.415766,
  "cpu_sys": 0.741441,
  "wall_s": 6.6661920309998095,
  "events": [
    [
      0.003218674000891042,
      "begin",
      "create"
    ],
    [
      0.006124282999735442,
      "end",
      "create"
    ],
    [
      0.006206236001162324,
      "begin",
      "seed"
    ],
    [
      6.136140915999931,
      "end",
      "seed"
    ],
    [
      6.136147946001074,
      "begin",
      "steady"
    ],
    [
      6.236474551000356,
      "end",
      "steady"
    ],
    [
      6.236478487000568,
      "begin",
      "verify"
    ],
    [
      6.41636170899983,
      "end",
      "verify"
    ],
    [
      6.416367578000063,
      "begin",
      "close"
    ],
    [
      6.652426007000031,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "create": 0.0029056089988444,
    "seed": 6.129934679998769,
    "steady": 0.1003266049992817,
    "verify": 0.17988322199926188,
    "close": 0.23605842899996787
  },
  "phase_max": {
    "startup": {
      "VmHWM": 200,
      "VmRSS": 200,
      "RssAnon": 100,
      "RssFile": 100,
      "RssShmem": 0,
      "rchar": 256,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "seed": {
      "VmHWM": 244576,
      "VmRSS": 244576,
      "RssAnon": 225888,
      "RssFile": 18688,
      "RssShmem": 0,
      "rchar": 10896,
      "wchar": 38474172,
      "read_bytes": 0,
      "write_bytes": 46858240,
      "Pss": 243587,
      "Pss_Anon": 225516,
      "Pss_File": 18071,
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
      "Pss": 244255,
      "Pss_Anon": 226120,
      "Pss_File": 18135,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 261776,
      "VmRSS": 261776,
      "RssAnon": 243024,
      "RssFile": 18752,
      "RssShmem": 0,
      "rchar": 10896,
      "wchar": 38511979,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 259587,
      "Pss_Anon": 241452,
      "Pss_File": 18135,
      "Pss_Shmem": 0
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
      "Pss": 258083,
      "Pss_Anon": 239948,
      "Pss_File": 18135,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 244576,
      "VmRSS": 244576,
      "RssAnon": 225888,
      "RssFile": 18688,
      "RssShmem": 0,
      "rchar": 10896,
      "wchar": 38474172,
      "read_bytes": 0,
      "write_bytes": 46858240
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
      "Pss": 244255,
      "Pss_Anon": 226120,
      "Pss_File": 18135,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 261776,
      "VmRSS": 261776,
      "RssAnon": 243024,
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

<details><summary>c1710 matched forward window: scalar-1707-131072-repeat/reopen.json</summary>
```json
{
  "binary": "large-owner-c1707",
  "mode": "reopen",
  "n": 131072,
  "utc": "2026-12-03T20:08:23.700288+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 263304,
  "rss_accounting": "native_wait4",
  "cpu_user": 2.085385,
  "cpu_sys": 0.139063,
  "wall_s": 2.431461058000423,
  "events": [
    [
      0.0025695969998196233,
      "begin",
      "reopen"
    ],
    [
      2.1205363310000394,
      "end",
      "reopen"
    ],
    [
      2.1205426699998497,
      "begin",
      "steady"
    ],
    [
      2.2232187560002785,
      "end",
      "steady"
    ],
    [
      2.2232227619988407,
      "begin",
      "verify"
    ],
    [
      2.273175755999546,
      "end",
      "verify"
    ],
    [
      2.2731820049993985,
      "begin",
      "close"
    ],
    [
      2.418781313999716,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "reopen": 2.1179667340002197,
    "steady": 0.10267608600042877,
    "verify": 0.049952994000705075,
    "close": 0.1455993090003176
  },
  "phase_max": {
    "startup": {
      "VmHWM": 184,
      "VmRSS": 184,
      "RssAnon": 104,
      "RssFile": 80,
      "RssShmem": 0,
      "rchar": 1524,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "reopen": {
      "VmHWM": 244576,
      "VmRSS": 244576,
      "RssAnon": 227536,
      "RssFile": 17040,
      "RssShmem": 0,
      "rchar": 38512463,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 244087,
      "Pss_Anon": 227660,
      "Pss_File": 16427,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 246140,
      "VmRSS": 246140,
      "RssAnon": 227944,
      "RssFile": 18196,
      "RssShmem": 0,
      "rchar": 38512719,
      "wchar": 124,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 245523,
      "Pss_Anon": 227944,
      "Pss_File": 17579,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 262536,
      "VmRSS": 262536,
      "RssAnon": 243956,
      "RssFile": 18580,
      "RssShmem": 0,
      "rchar": 38512719,
      "wchar": 229,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "close": {
      "VmHWM": 263304,
      "VmRSS": 260344,
      "RssAnon": 241700,
      "RssFile": 18644,
      "RssShmem": 0,
      "rchar": 38512719,
      "wchar": 277,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 259727,
      "Pss_Anon": 241700,
      "Pss_File": 18027,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 244576,
      "VmRSS": 244576,
      "RssAnon": 227536,
      "RssFile": 17040,
      "RssShmem": 0,
      "rchar": 38512463,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 244087,
      "Pss_Anon": 227660,
      "Pss_File": 16427,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 246140,
      "VmRSS": 246140,
      "RssAnon": 227944,
      "RssFile": 18196,
      "RssShmem": 0,
      "rchar": 38512719,
      "wchar": 124,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 245523,
      "Pss_Anon": 227944,
      "Pss_File": 17579,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 262536,
      "VmRSS": 262536,
      "RssAnon": 243956,
      "RssFile": 18580,
      "RssShmem": 0,
      "rchar": 38512719,
      "wchar": 229,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "close": {
      "VmHWM": 263304,
      "VmRSS": 260344,
      "RssAnon": 241700,
      "RssFile": 18644,
      "RssShmem": 0,
      "rchar": 38512719,
      "wchar": 277,
      "read_bytes": 0,
      "write_bytes": 0
    }
  },
  "final_sample": {
    "VmHWM": 263304,
    "VmRSS": 260344,
    "RssAnon": 241700,
    "RssFile": 18644,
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

<details><summary>c1710 matched forward window: scalar-1707-131072-repeat/seed.json</summary>
```json
{
  "binary": "large-owner-c1707",
  "mode": "seed",
  "n": 131072,
  "utc": "2026-12-03T20:08:17.225609+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 262060,
  "rss_accounting": "native_wait4",
  "cpu_user": 4.524845,
  "cpu_sys": 0.431611,
  "wall_s": 6.473847360000946,
  "events": [
    [
      0.0029200990011304384,
      "begin",
      "create"
    ],
    [
      0.007289651000974118,
      "end",
      "create"
    ],
    [
      0.007293867000043974,
      "begin",
      "seed"
    ],
    [
      6.0943947920004575,
      "end",
      "seed"
    ],
    [
      6.094401512000331,
      "begin",
      "steady"
    ],
    [
      6.194749510001202,
      "end",
      "steady"
    ],
    [
      6.1947539360007795,
      "begin",
      "verify"
    ],
    [
      6.240553974001159,
      "end",
      "verify"
    ],
    [
      6.240557379000165,
      "begin",
      "close"
    ],
    [
      6.449819251000008,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "create": 0.004369551999843679,
    "seed": 6.0871009250004136,
    "steady": 0.10034799800087058,
    "verify": 0.04580003800037957,
    "close": 0.2092618719998427
  },
  "phase_max": {
    "startup": {
      "VmHWM": 184,
      "VmRSS": 184,
      "RssAnon": 104,
      "RssFile": 80,
      "RssShmem": 0,
      "rchar": 1020,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "seed": {
      "VmHWM": 244892,
      "VmRSS": 244892,
      "RssAnon": 225776,
      "RssFile": 19116,
      "RssShmem": 0,
      "rchar": 10896,
      "wchar": 38436570,
      "read_bytes": 0,
      "write_bytes": 46825472,
      "Pss": 243067,
      "Pss_Anon": 224568,
      "Pss_File": 18499,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 245224,
      "VmRSS": 245224,
      "RssAnon": 226108,
      "RssFile": 19116,
      "RssShmem": 0,
      "rchar": 10896,
      "wchar": 38511874,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 244607,
      "Pss_Anon": 226108,
      "Pss_File": 18499,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 262192,
      "VmRSS": 262192,
      "RssAnon": 243012,
      "RssFile": 19180,
      "RssShmem": 0,
      "rchar": 10896,
      "wchar": 38511979,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 261575,
      "Pss_Anon": 243012,
      "Pss_File": 18563,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 262060,
      "VmRSS": 259180,
      "RssAnon": 239936,
      "RssFile": 19244,
      "RssShmem": 0,
      "rchar": 10896,
      "wchar": 38512027,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 258563,
      "Pss_Anon": 239936,
      "Pss_File": 18627,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 244892,
      "VmRSS": 244892,
      "RssAnon": 225776,
      "RssFile": 19116,
      "RssShmem": 0,
      "rchar": 10896,
      "wchar": 38436570,
      "read_bytes": 0,
      "write_bytes": 46825472
    },
    "steady": {
      "VmHWM": 245224,
      "VmRSS": 245224,
      "RssAnon": 226108,
      "RssFile": 19116,
      "RssShmem": 0,
      "rchar": 10896,
      "wchar": 38511874,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 244607,
      "Pss_Anon": 226108,
      "Pss_File": 18499,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 262192,
      "VmRSS": 262192,
      "RssAnon": 243012,
      "RssFile": 19180,
      "RssShmem": 0,
      "rchar": 10896,
      "wchar": 38511979,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 261575,
      "Pss_Anon": 243012,
      "Pss_File": 18563,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 262060,
      "VmRSS": 259180,
      "RssAnon": 239936,
      "RssFile": 19244,
      "RssShmem": 0,
      "rchar": 10896,
      "wchar": 38512027,
      "read_bytes": 0,
      "write_bytes": 46903296
    }
  },
  "final_sample": {
    "VmHWM": 262060,
    "VmRSS": 259180,
    "RssAnon": 239936,
    "RssFile": 19244,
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

<details><summary>c1710 matched forward window: scalar-1707-32768/reopen.json</summary>
```json
{
  "binary": "large-owner-c1707",
  "mode": "reopen",
  "n": 32768,
  "utc": "2026-12-03T20:07:46.529050+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 79928,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.339725,
  "cpu_sys": 0.028666,
  "wall_s": 0.48504281399982574,
  "events": [
    [
      0.0025565479991200846,
      "begin",
      "reopen"
    ],
    [
      0.3285816600000544,
      "end",
      "reopen"
    ],
    [
      0.32858769899939944,
      "begin",
      "steady"
    ],
    [
      0.43177012799969816,
      "end",
      "steady"
    ],
    [
      0.43177471499984676,
      "begin",
      "verify"
    ],
    [
      0.44367123899974104,
      "end",
      "verify"
    ],
    [
      0.44367629699991085,
      "begin",
      "close"
    ],
    [
      0.47097052199933387,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "reopen": 0.3260251120009343,
    "steady": 0.10318242900029873,
    "verify": 0.01189652399989427,
    "close": 0.027294224999423022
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
      "VmHWM": 73624,
      "VmRSS": 73624,
      "RssAnon": 56648,
      "RssFile": 16976,
      "RssShmem": 0,
      "rchar": 9647183,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 73027,
      "Pss_Anon": 56664,
      "Pss_File": 16363,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 75496,
      "VmRSS": 75496,
      "RssAnon": 57456,
      "RssFile": 18040,
      "RssShmem": 0,
      "rchar": 9647439,
      "wchar": 121,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 74879,
      "Pss_Anon": 57456,
      "Pss_File": 17423,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 79928,
      "VmRSS": 79224,
      "RssAnon": 60672,
      "RssFile": 18552,
      "RssShmem": 0,
      "rchar": 9647439,
      "wchar": 235,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "close": {
      "VmHWM": 79928,
      "VmRSS": 79352,
      "RssAnon": 60672,
      "RssFile": 18680,
      "RssShmem": 0,
      "rchar": 9647439,
      "wchar": 270,
      "read_bytes": 0,
      "write_bytes": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 73624,
      "VmRSS": 73624,
      "RssAnon": 56648,
      "RssFile": 16976,
      "RssShmem": 0,
      "rchar": 9647183,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 73027,
      "Pss_Anon": 56664,
      "Pss_File": 16363,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 75496,
      "VmRSS": 75496,
      "RssAnon": 57456,
      "RssFile": 18040,
      "RssShmem": 0,
      "rchar": 9647439,
      "wchar": 121,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 74879,
      "Pss_Anon": 57456,
      "Pss_File": 17423,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 79928,
      "VmRSS": 79224,
      "RssAnon": 60672,
      "RssFile": 18552,
      "RssShmem": 0,
      "rchar": 9647439,
      "wchar": 235,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "close": {
      "VmHWM": 79928,
      "VmRSS": 79352,
      "RssAnon": 60672,
      "RssFile": 18680,
      "RssShmem": 0,
      "rchar": 9647439,
      "wchar": 270,
      "read_bytes": 0,
      "write_bytes": 0
    }
  },
  "final_sample": {
    "VmHWM": 79928,
    "VmRSS": 79352,
    "RssAnon": 60672,
    "RssFile": 18680,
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

<details><summary>c1710 matched forward window: scalar-1707-32768/seed.json</summary>
```json
{
  "binary": "large-owner-c1707",
  "mode": "seed",
  "n": 32768,
  "utc": "2026-12-03T20:07:45.383355+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 79516,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.704357,
  "cpu_sys": 0.077304,
  "wall_s": 1.1452161659999547,
  "events": [
    [
      0.002452237000397872,
      "begin",
      "create"
    ],
    [
      0.006190628000695142,
      "end",
      "create"
    ],
    [
      0.006194183000843623,
      "begin",
      "seed"
    ],
    [
      0.9905469860004814,
      "end",
      "seed"
    ],
    [
      0.9905551280007785,
      "begin",
      "steady"
    ],
    [
      1.090808172000834,
      "end",
      "steady"
    ],
    [
      1.0908129190011095,
      "begin",
      "verify"
    ],
    [
      1.1009740509998664,
      "end",
      "verify"
    ],
    [
      1.100978598000438,
      "begin",
      "close"
    ],
    [
      1.141455181999845,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "create": 0.00373839100029727,
    "seed": 0.9843528029996378,
    "steady": 0.10025304400005552,
    "verify": 0.0101611319987569,
    "close": 0.04047658399940701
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
      "VmHWM": 75380,
      "VmRSS": 75380,
      "RssAnon": 56600,
      "RssFile": 18780,
      "RssShmem": 0,
      "rchar": 10896,
      "wchar": 9571267,
      "read_bytes": 0,
      "write_bytes": 11653120,
      "Pss": 73371,
      "Pss_Anon": 55208,
      "Pss_File": 18163,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 75852,
      "VmRSS": 75852,
      "RssAnon": 57072,
      "RssFile": 18780,
      "RssShmem": 0,
      "rchar": 10896,
      "wchar": 9646550,
      "read_bytes": 0,
      "write_bytes": 11747328,
      "Pss": 75235,
      "Pss_Anon": 57072,
      "Pss_File": 18163,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 75852,
      "VmRSS": 75852,
      "RssAnon": 57072,
      "RssFile": 18780,
      "RssShmem": 0,
      "rchar": 10896,
      "wchar": 9646586,
      "read_bytes": 0,
      "write_bytes": 11747328
    },
    "close": {
      "VmHWM": 79516,
      "VmRSS": 78924,
      "RssAnon": 60144,
      "RssFile": 18780,
      "RssShmem": 0,
      "rchar": 10896,
      "wchar": 9646699,
      "read_bytes": 0,
      "write_bytes": 11747328,
      "Pss": 78307,
      "Pss_Anon": 60144,
      "Pss_File": 18163,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 75380,
      "VmRSS": 75380,
      "RssAnon": 56600,
      "RssFile": 18780,
      "RssShmem": 0,
      "rchar": 10896,
      "wchar": 9571267,
      "read_bytes": 0,
      "write_bytes": 11653120
    },
    "steady": {
      "VmHWM": 75852,
      "VmRSS": 75852,
      "RssAnon": 57072,
      "RssFile": 18780,
      "RssShmem": 0,
      "rchar": 10896,
      "wchar": 9646550,
      "read_bytes": 0,
      "write_bytes": 11747328,
      "Pss": 75235,
      "Pss_Anon": 57072,
      "Pss_File": 18163,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 75852,
      "VmRSS": 75852,
      "RssAnon": 57072,
      "RssFile": 18780,
      "RssShmem": 0,
      "rchar": 10896,
      "wchar": 9646586,
      "read_bytes": 0,
      "write_bytes": 11747328
    },
    "close": {
      "VmHWM": 79516,
      "VmRSS": 78924,
      "RssAnon": 60144,
      "RssFile": 18780,
      "RssShmem": 0,
      "rchar": 10896,
      "wchar": 9646699,
      "read_bytes": 0,
      "write_bytes": 11747328,
      "Pss": 78307,
      "Pss_Anon": 60144,
      "Pss_File": 18163,
      "Pss_Shmem": 0
    }
  },
  "final_sample": {
    "VmHWM": 79516,
    "VmRSS": 78924,
    "RssAnon": 60144,
    "RssFile": 18780,
    "RssShmem": 0,
    "rchar": 10896,
    "wchar": 9646699,
    "read_bytes": 0,
    "write_bytes": 11747328,
    "Pss": 78307,
    "Pss_Anon": 60144,
    "Pss_File": 18163,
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

<details><summary>c1710 matched forward window: scalar-1707-4096/reopen.json</summary>
```json
{
  "binary": "large-owner-c1707",
  "mode": "reopen",
  "n": 4096,
  "utc": "2026-12-03T20:07:42.215411+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 26564,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.037263,
  "cpu_sys": 0.004302,
  "wall_s": 0.14487979399928008,
  "events": [
    [
      0.005549907999011339,
      "begin",
      "reopen"
    ],
    [
      0.038223002999075106,
      "end",
      "reopen"
    ],
    [
      0.038227148999794736,
      "begin",
      "steady"
    ],
    [
      0.13871563099928608,
      "end",
      "steady"
    ],
    [
      0.1387201779998577,
      "begin",
      "verify"
    ],
    [
      0.14015818100051547,
      "end",
      "verify"
    ],
    [
      0.140161616000114,
      "begin",
      "close"
    ],
    [
      0.14357585700054187,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "reopen": 0.03267309500006377,
    "steady": 0.10048848199949134,
    "verify": 0.0014380030006577726,
    "close": 0.0034142410004278645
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
      "VmHWM": 24540,
      "VmRSS": 24540,
      "RssAnon": 7628,
      "RssFile": 16912,
      "RssShmem": 0,
      "rchar": 1228143,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 25820,
      "VmRSS": 25820,
      "RssAnon": 7896,
      "RssFile": 17924,
      "RssShmem": 0,
      "rchar": 1228399,
      "wchar": 118,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 25203,
      "Pss_Anon": 7896,
      "Pss_File": 17307,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 24540,
      "VmRSS": 24540,
      "RssAnon": 7628,
      "RssFile": 16912,
      "RssShmem": 0,
      "rchar": 1228143,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 25820,
      "VmRSS": 25820,
      "RssAnon": 7896,
      "RssFile": 17924,
      "RssShmem": 0,
      "rchar": 1228399,
      "wchar": 118,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 25203,
      "Pss_Anon": 7896,
      "Pss_File": 17307,
      "Pss_Shmem": 0
    },
    "verify": {},
    "close": {}
  },
  "final_sample": {
    "VmHWM": 25820,
    "VmRSS": 25820,
    "RssAnon": 7896,
    "RssFile": 17924,
    "RssShmem": 0,
    "rchar": 1228399,
    "wchar": 118,
    "read_bytes": 0,
    "write_bytes": 0,
    "Pss": 25203,
    "Pss_Anon": 7896,
    "Pss_File": 17307,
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

<details><summary>c1710 matched forward window: scalar-1707-4096/seed.json</summary>
```json
{
  "binary": "large-owner-c1707",
  "mode": "seed",
  "n": 4096,
  "utc": "2026-12-03T20:07:41.746923+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 26780,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.232918,
  "cpu_sys": 0.029472,
  "wall_s": 0.4652271180002572,
  "events": [
    [
      0.0033994739987974754,
      "begin",
      "create"
    ],
    [
      0.009989275999032543,
      "end",
      "create"
    ],
    [
      0.010014153000156512,
      "begin",
      "seed"
    ],
    [
      0.3525437520002015,
      "end",
      "seed"
    ],
    [
      0.3525684189989988,
      "begin",
      "steady"
    ],
    [
      0.4529999249989487,
      "end",
      "steady"
    ],
    [
      0.45300456199947803,
      "begin",
      "verify"
    ],
    [
      0.45567255599962664,
      "end",
      "verify"
    ],
    [
      0.45567468899935193,
      "begin",
      "close"
    ],
    [
      0.4606814199996734,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "create": 0.006589802000235068,
    "seed": 0.342529599000045,
    "steady": 0.10043150599994988,
    "verify": 0.00266799400014861,
    "close": 0.005006731000321452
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
      "VmHWM": 26704,
      "VmRSS": 26704,
      "RssAnon": 7924,
      "RssFile": 18780,
      "RssShmem": 0,
      "rchar": 10896,
      "wchar": 1189812,
      "read_bytes": 0,
      "write_bytes": 1445888,
      "Pss": 25587,
      "Pss_Anon": 7424,
      "Pss_File": 18163,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 26868,
      "VmRSS": 26868,
      "RssAnon": 8088,
      "RssFile": 18780,
      "RssShmem": 0,
      "rchar": 10896,
      "wchar": 1227506,
      "read_bytes": 0,
      "write_bytes": 1490944,
      "Pss": 26251,
      "Pss_Anon": 8088,
      "Pss_File": 18163,
      "Pss_Shmem": 0
    },
    "between": {
      "VmHWM": 26968,
      "VmRSS": 26968,
      "RssAnon": 8184,
      "RssFile": 18784,
      "RssShmem": 0,
      "rchar": 10896,
      "wchar": 1227691,
      "read_bytes": 0,
      "write_bytes": 1490944
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 26704,
      "VmRSS": 26704,
      "RssAnon": 7924,
      "RssFile": 18780,
      "RssShmem": 0,
      "rchar": 10896,
      "wchar": 1189812,
      "read_bytes": 0,
      "write_bytes": 1445888
    },
    "steady": {
      "VmHWM": 26868,
      "VmRSS": 26868,
      "RssAnon": 8088,
      "RssFile": 18780,
      "RssShmem": 0,
      "rchar": 10896,
      "wchar": 1227506,
      "read_bytes": 0,
      "write_bytes": 1490944,
      "Pss": 26251,
      "Pss_Anon": 8088,
      "Pss_File": 18163,
      "Pss_Shmem": 0
    },
    "verify": {},
    "close": {}
  },
  "final_sample": {
    "VmHWM": 26968,
    "VmRSS": 26968,
    "RssAnon": 8184,
    "RssFile": 18784,
    "RssShmem": 0,
    "rchar": 10896,
    "wchar": 1227691,
    "read_bytes": 0,
    "write_bytes": 1490944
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

<details><summary>c1710 matched forward window: scalar-1710-1000000/reopen.json</summary>
```json
{
  "binary": "large-owner-c1710",
  "mode": "reopen",
  "n": 1000000,
  "utc": "2026-12-03T20:10:13.990290+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 1768336,
  "rss_accounting": "native_wait4",
  "cpu_user": 31.614047,
  "cpu_sys": 2.159729,
  "wall_s": 42.08970434599905,
  "events": [
    [
      0.003938595998988603,
      "begin",
      "reopen"
    ],
    [
      39.21984827699998,
      "end",
      "reopen"
    ],
    [
      39.21985675999895,
      "begin",
      "steady"
    ],
    [
      39.33807378099846,
      "end",
      "steady"
    ],
    [
      39.338078748000044,
      "begin",
      "verify"
    ],
    [
      39.338086779998775,
      "end",
      "verify"
    ],
    [
      39.33808932399916,
      "begin",
      "close"
    ],
    [
      42.02127437699892,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "reopen": 39.215909681000994,
    "steady": 0.11821702099950926,
    "verify": 8.031998731894419e-06,
    "close": 2.683185052999761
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
      "VmHWM": 1766620,
      "VmRSS": 1766620,
      "RssAnon": 1749572,
      "RssFile": 17048,
      "RssShmem": 0,
      "rchar": 293658611,
      "wchar": 19,
      "read_bytes": 81920,
      "write_bytes": 0,
      "Pss": 1766067,
      "Pss_Anon": 1749648,
      "Pss_File": 16421,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 1767812,
      "VmRSS": 1767812,
      "RssAnon": 1749716,
      "RssFile": 18096,
      "RssShmem": 0,
      "rchar": 293658867,
      "wchar": 129,
      "read_bytes": 81920,
      "write_bytes": 0,
      "Pss": 1767181,
      "Pss_Anon": 1749716,
      "Pss_File": 17465,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 1768388,
      "VmRSS": 1768388,
      "RssAnon": 1749716,
      "RssFile": 18672,
      "RssShmem": 0,
      "rchar": 293658867,
      "wchar": 288,
      "read_bytes": 81920,
      "write_bytes": 0,
      "Pss": 1767757,
      "Pss_Anon": 1749716,
      "Pss_File": 18041,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 1766620,
      "VmRSS": 1766620,
      "RssAnon": 1749572,
      "RssFile": 17048,
      "RssShmem": 0,
      "rchar": 293658611,
      "wchar": 19,
      "read_bytes": 81920,
      "write_bytes": 0,
      "Pss": 1766067,
      "Pss_Anon": 1749648,
      "Pss_File": 16419,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 1767812,
      "VmRSS": 1767812,
      "RssAnon": 1749716,
      "RssFile": 18096,
      "RssShmem": 0,
      "rchar": 293658867,
      "wchar": 129,
      "read_bytes": 81920,
      "write_bytes": 0,
      "Pss": 1767181,
      "Pss_Anon": 1749716,
      "Pss_File": 17465,
      "Pss_Shmem": 0
    },
    "verify": {},
    "close": {
      "VmHWM": 1768388,
      "VmRSS": 1768388,
      "RssAnon": 1749716,
      "RssFile": 18672,
      "RssShmem": 0,
      "rchar": 293658867,
      "wchar": 288,
      "read_bytes": 81920,
      "write_bytes": 0
    }
  },
  "final_sample": {
    "VmHWM": 1768388,
    "VmRSS": 1768388,
    "RssAnon": 1749716,
    "RssFile": 18672,
    "RssShmem": 0,
    "rchar": 293658867,
    "wchar": 288,
    "read_bytes": 81920,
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

<details><summary>c1710 matched forward window: scalar-1710-1000000/seed.json</summary>
```json
{
  "binary": "large-owner-c1710",
  "mode": "seed",
  "n": 1000000,
  "utc": "2026-12-03T20:08:57.431530+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 1749792,
  "rss_accounting": "native_wait4",
  "cpu_user": 52.691933,
  "cpu_sys": 7.139069,
  "wall_s": 76.55836455499957,
  "events": [
    [
      0.002854497999578598,
      "begin",
      "create"
    ],
    [
      0.006811585999457748,
      "end",
      "create"
    ],
    [
      0.006815180999183212,
      "begin",
      "seed"
    ],
    [
      72.4189309229987,
      "end",
      "seed"
    ],
    [
      72.41893552999863,
      "begin",
      "steady"
    ],
    [
      72.52552648599885,
      "end",
      "steady"
    ],
    [
      72.52553125299892,
      "begin",
      "verify"
    ],
    [
      72.52553989599983,
      "end",
      "verify"
    ],
    [
      72.52554144799979,
      "begin",
      "close"
    ]
  ],
  "phase_s": {
    "create": 0.00395708799987915,
    "seed": 72.41211574199951,
    "steady": 0.10659095600021828,
    "verify": 8.643000910524279e-06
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
    "seed": {
      "VmHWM": 1749740,
      "VmRSS": 1749740,
      "RssAnon": 1730828,
      "RssFile": 18912,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 293658275,
      "read_bytes": 4096,
      "write_bytes": 325652480,
      "Pss": 1748925,
      "Pss_Anon": 1730644,
      "Pss_File": 18285,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 1749804,
      "VmRSS": 1749804,
      "RssAnon": 1730828,
      "RssFile": 18976,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 293658349,
      "read_bytes": 4096,
      "write_bytes": 325652480,
      "Pss": 1749173,
      "Pss_Anon": 1730828,
      "Pss_File": 18345,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 1749868,
      "VmRSS": 1749868,
      "RssAnon": 1730828,
      "RssFile": 19040,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 293658508,
      "read_bytes": 4096,
      "write_bytes": 325652480,
      "Pss": 1749237,
      "Pss_Anon": 1730828,
      "Pss_File": 18414,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 1749740,
      "VmRSS": 1749740,
      "RssAnon": 1730828,
      "RssFile": 18912,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 293658275,
      "read_bytes": 4096,
      "write_bytes": 325652480
    },
    "steady": {
      "VmHWM": 1749804,
      "VmRSS": 1749804,
      "RssAnon": 1730828,
      "RssFile": 18976,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 293658349,
      "read_bytes": 4096,
      "write_bytes": 325652480,
      "Pss": 1749173,
      "Pss_Anon": 1730828,
      "Pss_File": 18345,
      "Pss_Shmem": 0
    },
    "verify": {}
  },
  "final_sample": {
    "VmHWM": 1749824,
    "VmRSS": 1749824,
    "RssAnon": 1730788,
    "RssFile": 19036,
    "RssShmem": 0,
    "rchar": 10847,
    "wchar": 293658508,
    "read_bytes": 4096,
    "write_bytes": 325652480,
    "Pss": 1749202,
    "Pss_Anon": 1730788,
    "Pss_File": 18414,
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

<details><summary>c1710 matched forward window: scalar-1710-131072/reopen.json</summary>
```json
{
  "binary": "large-owner-c1710",
  "mode": "reopen",
  "n": 131072,
  "utc": "2026-12-03T20:08:01.952058+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 246328,
  "rss_accounting": "native_wait4",
  "cpu_user": 2.44056,
  "cpu_sys": 0.284951,
  "wall_s": 2.958215131999168,
  "events": [
    [
      0.002418916999886278,
      "begin",
      "reopen"
    ],
    [
      2.449861521999992,
      "end",
      "reopen"
    ],
    [
      2.449960721000025,
      "begin",
      "steady"
    ],
    [
      2.5502411760007817,
      "end",
      "steady"
    ],
    [
      2.550245301999894,
      "begin",
      "verify"
    ],
    [
      2.5505347569996957,
      "end",
      "verify"
    ],
    [
      2.5505370310002036,
      "begin",
      "close"
    ],
    [
      2.946316391000437,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "reopen": 2.4474426050001057,
    "steady": 0.10028045500075677,
    "verify": 0.0002894549998018192,
    "close": 0.3957793600002333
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
    "reopen": {
      "VmHWM": 244596,
      "VmRSS": 244596,
      "RssAnon": 227800,
      "RssFile": 16796,
      "RssShmem": 0,
      "rchar": 38512414,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 242507,
      "Pss_Anon": 226324,
      "Pss_File": 16183,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 245752,
      "VmRSS": 245752,
      "RssAnon": 227956,
      "RssFile": 17796,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 124,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 245135,
      "Pss_Anon": 227956,
      "Pss_File": 17179,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 246328,
      "VmRSS": 246328,
      "RssAnon": 227956,
      "RssFile": 18372,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 277,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 245711,
      "Pss_Anon": 227956,
      "Pss_File": 17755,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 244596,
      "VmRSS": 244596,
      "RssAnon": 227800,
      "RssFile": 16796,
      "RssShmem": 0,
      "rchar": 38512414,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 245752,
      "VmRSS": 245752,
      "RssAnon": 227956,
      "RssFile": 17796,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 124,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 245135,
      "Pss_Anon": 227956,
      "Pss_File": 17179,
      "Pss_Shmem": 0
    },
    "verify": {},
    "close": {
      "VmHWM": 246328,
      "VmRSS": 246328,
      "RssAnon": 227956,
      "RssFile": 18372,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 277,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 245711,
      "Pss_Anon": 227956,
      "Pss_File": 17755,
      "Pss_Shmem": 0
    }
  },
  "final_sample": {
    "VmHWM": 246328,
    "VmRSS": 246328,
    "RssAnon": 227956,
    "RssFile": 18372,
    "RssShmem": 0,
    "rchar": 38512670,
    "wchar": 277,
    "read_bytes": 0,
    "write_bytes": 0,
    "Pss": 245711,
    "Pss_Anon": 227956,
    "Pss_File": 17755,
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

<details><summary>c1710 matched forward window: scalar-1710-131072/seed.json</summary>
```json
{
  "binary": "large-owner-c1710",
  "mode": "seed",
  "n": 131072,
  "utc": "2026-12-03T20:07:56.204200+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 245024,
  "rss_accounting": "native_wait4",
  "cpu_user": 4.318137,
  "cpu_sys": 0.343255,
  "wall_s": 5.747281939999084,
  "events": [
    [
      0.0023988469984033145,
      "begin",
      "create"
    ],
    [
      0.0059598899988486664,
      "end",
      "create"
    ],
    [
      0.005962874998658663,
      "begin",
      "seed"
    ],
    [
      5.389744999998584,
      "end",
      "seed"
    ],
    [
      5.3898280749999685,
      "begin",
      "steady"
    ],
    [
      5.490100197999709,
      "end",
      "steady"
    ],
    [
      5.490105315999244,
      "begin",
      "verify"
    ],
    [
      5.490989084999455,
      "end",
      "verify"
    ],
    [
      5.490991267999561,
      "begin",
      "close"
    ],
    [
      5.733689913999115,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "create": 0.003561043000445352,
    "seed": 5.383782124999925,
    "steady": 0.10027212299974053,
    "verify": 0.0008837690002110321,
    "close": 0.24269864599955326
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
      "VmHWM": 244660,
      "VmRSS": 244660,
      "RssAnon": 225684,
      "RssFile": 18976,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38436566,
      "read_bytes": 0,
      "write_bytes": 42622976,
      "Pss": 243371,
      "Pss_Anon": 225012,
      "Pss_File": 18359,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 245160,
      "VmRSS": 245160,
      "RssAnon": 226120,
      "RssFile": 19040,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511874,
      "read_bytes": 0,
      "write_bytes": 42708992,
      "Pss": 244543,
      "Pss_Anon": 226120,
      "Pss_File": 18423,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 245160,
      "VmRSS": 245160,
      "RssAnon": 226120,
      "RssFile": 19040,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38512027,
      "read_bytes": 0,
      "write_bytes": 42708992,
      "Pss": 244543,
      "Pss_Anon": 226120,
      "Pss_File": 18423,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 244660,
      "VmRSS": 244660,
      "RssAnon": 225684,
      "RssFile": 18976,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38436566,
      "read_bytes": 0,
      "write_bytes": 42622976
    },
    "steady": {
      "VmHWM": 245160,
      "VmRSS": 245160,
      "RssAnon": 226120,
      "RssFile": 19040,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511874,
      "read_bytes": 0,
      "write_bytes": 42708992,
      "Pss": 244543,
      "Pss_Anon": 226120,
      "Pss_File": 18423,
      "Pss_Shmem": 0
    },
    "verify": {},
    "close": {
      "VmHWM": 245160,
      "VmRSS": 245160,
      "RssAnon": 226120,
      "RssFile": 19040,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38512027,
      "read_bytes": 0,
      "write_bytes": 42708992
    }
  },
  "final_sample": {
    "VmHWM": 245160,
    "VmRSS": 245160,
    "RssAnon": 226120,
    "RssFile": 19040,
    "RssShmem": 0,
    "rchar": 10847,
    "wchar": 38512027,
    "read_bytes": 0,
    "write_bytes": 42708992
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

<details><summary>c1710 matched forward window: scalar-1710-131072-repeat/reopen.json</summary>
```json
{
  "binary": "large-owner-c1710",
  "mode": "reopen",
  "n": 131072,
  "utc": "2026-12-03T20:08:14.801613+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 246436,
  "rss_accounting": "native_wait4",
  "cpu_user": 2.085507,
  "cpu_sys": 0.118156,
  "wall_s": 2.4172711609990074,
  "events": [
    [
      0.003236544998799218,
      "begin",
      "reopen"
    ],
    [
      2.058630428999095,
      "end",
      "reopen"
    ],
    [
      2.058635946999857,
      "begin",
      "steady"
    ],
    [
      2.1591125819995796,
      "end",
      "steady"
    ],
    [
      2.1591160070001933,
      "begin",
      "verify"
    ],
    [
      2.1593603549990803,
      "end",
      "verify"
    ],
    [
      2.159362839000096,
      "begin",
      "close"
    ],
    [
      2.395061146000444,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "reopen": 2.0553938840002957,
    "steady": 0.10047663499972259,
    "verify": 0.00024434799888695125,
    "close": 0.235698307000348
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
      "VmHWM": 244332,
      "VmRSS": 244332,
      "RssAnon": 227408,
      "RssFile": 16924,
      "RssShmem": 0,
      "rchar": 38512414,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 242223,
      "Pss_Anon": 225912,
      "Pss_File": 16311,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 245976,
      "VmRSS": 245976,
      "RssAnon": 227944,
      "RssFile": 18032,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 124,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 245359,
      "Pss_Anon": 227944,
      "Pss_File": 17415,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 246616,
      "VmRSS": 246616,
      "RssAnon": 227944,
      "RssFile": 18672,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 277,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 245999,
      "Pss_Anon": 227944,
      "Pss_File": 18055,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 244332,
      "VmRSS": 244332,
      "RssAnon": 227408,
      "RssFile": 16924,
      "RssShmem": 0,
      "rchar": 38512414,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 245976,
      "VmRSS": 245976,
      "RssAnon": 227944,
      "RssFile": 18032,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 124,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 245359,
      "Pss_Anon": 227944,
      "Pss_File": 17415,
      "Pss_Shmem": 0
    },
    "verify": {},
    "close": {
      "VmHWM": 246616,
      "VmRSS": 246616,
      "RssAnon": 227944,
      "RssFile": 18672,
      "RssShmem": 0,
      "rchar": 38512670,
      "wchar": 277,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 245999,
      "Pss_Anon": 227944,
      "Pss_File": 18055,
      "Pss_Shmem": 0
    }
  },
  "final_sample": {
    "VmHWM": 246616,
    "VmRSS": 246616,
    "RssAnon": 227944,
    "RssFile": 18672,
    "RssShmem": 0,
    "rchar": 38512670,
    "wchar": 277,
    "read_bytes": 0,
    "write_bytes": 0,
    "Pss": 245999,
    "Pss_Anon": 227944,
    "Pss_File": 18055,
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

<details><summary>c1710 matched forward window: scalar-1710-131072-repeat/seed.json</summary>
```json
{
  "binary": "large-owner-c1710",
  "mode": "seed",
  "n": 131072,
  "utc": "2026-12-03T20:08:08.410170+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 245024,
  "rss_accounting": "native_wait4",
  "cpu_user": 4.774106,
  "cpu_sys": 0.517825,
  "wall_s": 6.390894501999355,
  "events": [
    [
      0.002760961999229039,
      "begin",
      "create"
    ],
    [
      0.008145836000039708,
      "end",
      "create"
    ],
    [
      0.008149621999109513,
      "begin",
      "seed"
    ],
    [
      6.012985129998924,
      "end",
      "seed"
    ],
    [
      6.012990126999284,
      "begin",
      "steady"
    ],
    [
      6.11335403799967,
      "end",
      "steady"
    ],
    [
      6.113358414000686,
      "begin",
      "verify"
    ],
    [
      6.114446513000075,
      "end",
      "verify"
    ],
    [
      6.114448846999949,
      "begin",
      "close"
    ],
    [
      6.3642180989991175,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "create": 0.005384874000810669,
    "seed": 6.004835507999815,
    "steady": 0.100363911000386,
    "verify": 0.0010880989993893309,
    "close": 0.24976925199916877
  },
  "phase_max": {
    "startup": {
      "VmHWM": 112,
      "VmRSS": 112,
      "RssAnon": 104,
      "RssFile": 8,
      "RssShmem": 0,
      "rchar": 0,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "seed": {
      "VmHWM": 244724,
      "VmRSS": 244724,
      "RssAnon": 225876,
      "RssFile": 18848,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38474151,
      "read_bytes": 0,
      "write_bytes": 42668032,
      "Pss": 242683,
      "Pss_Anon": 224452,
      "Pss_File": 18231,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 245020,
      "VmRSS": 245020,
      "RssAnon": 226108,
      "RssFile": 18912,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511874,
      "read_bytes": 0,
      "write_bytes": 42708992,
      "Pss": 244403,
      "Pss_Anon": 226108,
      "Pss_File": 18295,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 245020,
      "VmRSS": 245020,
      "RssAnon": 226108,
      "RssFile": 18912,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38512027,
      "read_bytes": 0,
      "write_bytes": 42708992
    },
    "close": {
      "VmHWM": 245148,
      "VmRSS": 245148,
      "RssAnon": 226108,
      "RssFile": 19040,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38512027,
      "read_bytes": 0,
      "write_bytes": 42708992,
      "Pss": 244531,
      "Pss_Anon": 226108,
      "Pss_File": 18423,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 244724,
      "VmRSS": 244724,
      "RssAnon": 225876,
      "RssFile": 18848,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38474151,
      "read_bytes": 0,
      "write_bytes": 42668032
    },
    "steady": {
      "VmHWM": 245020,
      "VmRSS": 245020,
      "RssAnon": 226108,
      "RssFile": 18912,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38511874,
      "read_bytes": 0,
      "write_bytes": 42708992,
      "Pss": 244403,
      "Pss_Anon": 226108,
      "Pss_File": 18295,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 245020,
      "VmRSS": 245020,
      "RssAnon": 226108,
      "RssFile": 18912,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38512027,
      "read_bytes": 0,
      "write_bytes": 42708992
    },
    "close": {
      "VmHWM": 245148,
      "VmRSS": 245148,
      "RssAnon": 226108,
      "RssFile": 19040,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 38512027,
      "read_bytes": 0,
      "write_bytes": 42708992
    }
  },
  "final_sample": {
    "VmHWM": 245148,
    "VmRSS": 245148,
    "RssAnon": 226108,
    "RssFile": 19040,
    "RssShmem": 0,
    "rchar": 10847,
    "wchar": 38512027,
    "read_bytes": 0,
    "write_bytes": 42708992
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

<details><summary>c1710 matched forward window: scalar-1710-32768/reopen.json</summary>
```json
{
  "binary": "large-owner-c1710",
  "mode": "reopen",
  "n": 32768,
  "utc": "2026-12-03T20:07:44.903745+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 75832,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.355222,
  "cpu_sys": 0.016161,
  "wall_s": 0.47738705899973866,
  "events": [
    [
      0.003411517998756608,
      "begin",
      "reopen"
    ],
    [
      0.3287297930000932,
      "end",
      "reopen"
    ],
    [
      0.3287346399993112,
      "begin",
      "steady"
    ],
    [
      0.4289865920000011,
      "end",
      "steady"
    ],
    [
      0.4289904170000227,
      "begin",
      "verify"
    ],
    [
      0.42917272100021364,
      "end",
      "verify"
    ],
    [
      0.4291744540005311,
      "begin",
      "close"
    ],
    [
      0.4739204769994103,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "reopen": 0.3253182750013366,
    "steady": 0.10025195200068993,
    "verify": 0.00018230400019092485,
    "close": 0.0447460229988792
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
      "VmHWM": 73496,
      "VmRSS": 73496,
      "RssAnon": 56508,
      "RssFile": 16988,
      "RssShmem": 0,
      "rchar": 9647134,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 72907,
      "Pss_Anon": 56532,
      "Pss_File": 16375,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 75368,
      "VmRSS": 75368,
      "RssAnon": 57456,
      "RssFile": 17912,
      "RssShmem": 0,
      "rchar": 9647390,
      "wchar": 121,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 74751,
      "Pss_Anon": 57456,
      "Pss_File": 17295,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 76008,
      "VmRSS": 76008,
      "RssAnon": 57456,
      "RssFile": 18552,
      "RssShmem": 0,
      "rchar": 9647390,
      "wchar": 270,
      "read_bytes": 0,
      "write_bytes": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 73496,
      "VmRSS": 73496,
      "RssAnon": 56508,
      "RssFile": 16988,
      "RssShmem": 0,
      "rchar": 9647134,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 72907,
      "Pss_Anon": 56532,
      "Pss_File": 16375,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 75368,
      "VmRSS": 75368,
      "RssAnon": 57456,
      "RssFile": 17912,
      "RssShmem": 0,
      "rchar": 9647390,
      "wchar": 121,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 74751,
      "Pss_Anon": 57456,
      "Pss_File": 17295,
      "Pss_Shmem": 0
    },
    "verify": {},
    "close": {
      "VmHWM": 76008,
      "VmRSS": 76008,
      "RssAnon": 57456,
      "RssFile": 18552,
      "RssShmem": 0,
      "rchar": 9647390,
      "wchar": 270,
      "read_bytes": 0,
      "write_bytes": 0
    }
  },
  "final_sample": {
    "VmHWM": 76008,
    "VmRSS": 76008,
    "RssAnon": 57456,
    "RssFile": 18552,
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

<details><summary>c1710 matched forward window: scalar-1710-32768/seed.json</summary>
```json
{
  "binary": "large-owner-c1710",
  "mode": "seed",
  "n": 32768,
  "utc": "2026-12-03T20:07:43.575667+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 75608,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.824478,
  "cpu_sys": 0.156718,
  "wall_s": 1.3275425840001844,
  "events": [
    [
      0.0022900250005477574,
      "begin",
      "create"
    ],
    [
      0.005753154000558425,
      "end",
      "create"
    ],
    [
      0.005756069000199204,
      "begin",
      "seed"
    ],
    [
      1.1708742640003038,
      "end",
      "seed"
    ],
    [
      1.1708798720010236,
      "begin",
      "steady"
    ],
    [
      1.2715539400014677,
      "end",
      "steady"
    ],
    [
      1.2715574949997972,
      "begin",
      "verify"
    ],
    [
      1.2720779379997111,
      "end",
      "verify"
    ],
    [
      1.272084538000854,
      "begin",
      "close"
    ],
    [
      1.3236599170013505,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "create": 0.0034631290000106674,
    "seed": 1.1651181950001046,
    "steady": 0.1006740680004441,
    "verify": 0.0005204429999139393,
    "close": 0.05157537900049647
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
      "VmHWM": 75588,
      "VmRSS": 75588,
      "RssAnon": 57068,
      "RssFile": 18520,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 9646437,
      "read_bytes": 0,
      "write_bytes": 10698752,
      "Pss": 72979,
      "Pss_Anon": 55076,
      "Pss_File": 17903,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 75652,
      "VmRSS": 75652,
      "RssAnon": 57068,
      "RssFile": 18584,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 9646550,
      "read_bytes": 0,
      "write_bytes": 10698752,
      "Pss": 75035,
      "Pss_Anon": 57068,
      "Pss_File": 17967,
      "Pss_Shmem": 0
    },
    "close": {
      "VmHWM": 75716,
      "VmRSS": 75716,
      "RssAnon": 57068,
      "RssFile": 18648,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 9646699,
      "read_bytes": 0,
      "write_bytes": 10698752
    }
  },
  "phase_end": {
    "create": {},
    "seed": {
      "VmHWM": 75588,
      "VmRSS": 75588,
      "RssAnon": 57068,
      "RssFile": 18520,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 9646437,
      "read_bytes": 0,
      "write_bytes": 10698752
    },
    "steady": {
      "VmHWM": 75652,
      "VmRSS": 75652,
      "RssAnon": 57068,
      "RssFile": 18584,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 9646550,
      "read_bytes": 0,
      "write_bytes": 10698752,
      "Pss": 75035,
      "Pss_Anon": 57068,
      "Pss_File": 17967,
      "Pss_Shmem": 0
    },
    "verify": {},
    "close": {
      "VmHWM": 75716,
      "VmRSS": 75716,
      "RssAnon": 57068,
      "RssFile": 18648,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 9646699,
      "read_bytes": 0,
      "write_bytes": 10698752
    }
  },
  "final_sample": {
    "VmHWM": 75716,
    "VmRSS": 75716,
    "RssAnon": 57068,
    "RssFile": 18648,
    "RssShmem": 0,
    "rchar": 10847,
    "wchar": 9646699,
    "read_bytes": 0,
    "write_bytes": 10698752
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

<details><summary>c1710 matched forward window: scalar-1710-4096/reopen.json</summary>
```json
{
  "binary": "large-owner-c1710",
  "mode": "reopen",
  "n": 4096,
  "utc": "2026-12-03T20:07:42.581499+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 26416,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.040543,
  "cpu_sys": 0.0,
  "wall_s": 0.14211311700091755,
  "events": [
    [
      0.0026472720001038397,
      "begin",
      "reopen"
    ],
    [
      0.03675110400035919,
      "end",
      "reopen"
    ],
    [
      0.036755471001015394,
      "begin",
      "steady"
    ],
    [
      0.13701744200079702,
      "end",
      "steady"
    ],
    [
      0.13702151800134743,
      "begin",
      "verify"
    ],
    [
      0.1373692410015792,
      "end",
      "verify"
    ],
    [
      0.13737156500064884,
      "begin",
      "close"
    ],
    [
      0.14095115900090605,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "reopen": 0.03410383200025535,
    "steady": 0.10026197099978162,
    "verify": 0.00034772300023178104,
    "close": 0.0035795940002572024
  },
  "phase_max": {
    "startup": {
      "VmHWM": 136,
      "VmRSS": 136,
      "RssAnon": 104,
      "RssFile": 32,
      "RssShmem": 0,
      "rchar": 0,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "reopen": {
      "VmHWM": 24552,
      "VmRSS": 24552,
      "RssAnon": 7628,
      "RssFile": 16924,
      "RssShmem": 0,
      "rchar": 1228094,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 25928,
      "VmRSS": 25928,
      "RssAnon": 7896,
      "RssFile": 18032,
      "RssShmem": 0,
      "rchar": 1228350,
      "wchar": 118,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 25311,
      "Pss_Anon": 7896,
      "Pss_File": 17415,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 24552,
      "VmRSS": 24552,
      "RssAnon": 7628,
      "RssFile": 16924,
      "RssShmem": 0,
      "rchar": 1228094,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 25928,
      "VmRSS": 25928,
      "RssAnon": 7896,
      "RssFile": 18032,
      "RssShmem": 0,
      "rchar": 1228350,
      "wchar": 118,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 25311,
      "Pss_Anon": 7896,
      "Pss_File": 17415,
      "Pss_Shmem": 0
    },
    "verify": {},
    "close": {}
  },
  "final_sample": {
    "VmHWM": 25928,
    "VmRSS": 25928,
    "RssAnon": 7896,
    "RssFile": 18032,
    "RssShmem": 0,
    "rchar": 1228350,
    "wchar": 118,
    "read_bytes": 0,
    "write_bytes": 0,
    "Pss": 25311,
    "Pss_Anon": 7896,
    "Pss_File": 17415,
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

<details><summary>c1710 matched forward window: scalar-1710-4096/seed.json</summary>
```json
{
  "binary": "large-owner-c1710",
  "mode": "seed",
  "n": 4096,
  "utc": "2026-12-03T20:07:42.361754+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 26800,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.077221,
  "cpu_sys": 0.015351,
  "wall_s": 0.21940672199889377,
  "events": [
    [
      0.004168239998762147,
      "begin",
      "create"
    ],
    [
      0.015437130999998772,
      "end",
      "create"
    ],
    [
      0.0154420589988149,
      "begin",
      "seed"
    ],
    [
      0.11380223399828537,
      "end",
      "seed"
    ],
    [
      0.11382473799858417,
      "begin",
      "steady"
    ],
    [
      0.21407165699929465,
      "end",
      "steady"
    ],
    [
      0.21407588299916824,
      "begin",
      "verify"
    ],
    [
      0.21429426099894044,
      "end",
      "verify"
    ],
    [
      0.21429638499830617,
      "begin",
      "close"
    ],
    [
      0.21818395299851545,
      "end",
      "close"
    ]
  ],
  "phase_s": {
    "create": 0.011268891001236625,
    "seed": 0.09836017499947047,
    "steady": 0.10024691900071048,
    "verify": 0.0002183779997722013,
    "close": 0.003887568000209285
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
    "create": {
      "VmHWM": 13100,
      "VmRSS": 13100,
      "RssAnon": 472,
      "RssFile": 12628,
      "RssShmem": 0,
      "rchar": 10591,
      "wchar": 24595,
      "read_bytes": 0,
      "write_bytes": 24576
    },
    "seed": {
      "VmHWM": 26416,
      "VmRSS": 26416,
      "RssAnon": 7872,
      "RssFile": 18544,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 1189812,
      "read_bytes": 0,
      "write_bytes": 1318912,
      "Pss": 25799,
      "Pss_Anon": 7872,
      "Pss_File": 17927,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 26764,
      "VmRSS": 26764,
      "RssAnon": 8092,
      "RssFile": 18672,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 1227506,
      "read_bytes": 0,
      "write_bytes": 1359872,
      "Pss": 26147,
      "Pss_Anon": 8092,
      "Pss_File": 18055,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {
      "VmHWM": 13100,
      "VmRSS": 13100,
      "RssAnon": 472,
      "RssFile": 12628,
      "RssShmem": 0,
      "rchar": 10591,
      "wchar": 24595,
      "read_bytes": 0,
      "write_bytes": 24576
    },
    "seed": {
      "VmHWM": 26416,
      "VmRSS": 26416,
      "RssAnon": 7872,
      "RssFile": 18544,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 1189812,
      "read_bytes": 0,
      "write_bytes": 1318912,
      "Pss": 25799,
      "Pss_Anon": 7872,
      "Pss_File": 17927,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 26764,
      "VmRSS": 26764,
      "RssAnon": 8092,
      "RssFile": 18672,
      "RssShmem": 0,
      "rchar": 10847,
      "wchar": 1227506,
      "read_bytes": 0,
      "write_bytes": 1359872,
      "Pss": 26147,
      "Pss_Anon": 8092,
      "Pss_File": 18055,
      "Pss_Shmem": 0
    },
    "verify": {},
    "close": {}
  },
  "final_sample": {
    "VmHWM": 26764,
    "VmRSS": 26764,
    "RssAnon": 8092,
    "RssFile": 18672,
    "RssShmem": 0,
    "rchar": 10847,
    "wchar": 1227506,
    "read_bytes": 0,
    "write_bytes": 1359872,
    "Pss": 26147,
    "Pss_Anon": 8092,
    "Pss_File": 18055,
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

<details><summary>c1710 matched forward window: scalar-sqlite-1000000/reopen.json</summary>
```json
{
  "binary": "large-sqlite",
  "mode": "reopen",
  "n": 1000000,
  "utc": "2026-12-03T20:08:57.170080+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 4736,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.060238,
  "cpu_sys": 0.098765,
  "wall_s": 0.26097182000012253,
  "events": [
    [
      0.0026495810016058385,
      "begin",
      "reopen"
    ],
    [
      0.15050627300115593,
      "end",
      "reopen"
    ],
    [
      0.15051146100086044,
      "begin",
      "steady"
    ],
    [
      0.25076327600072545,
      "end",
      "steady"
    ],
    [
      0.2507674420012336,
      "begin",
      "verify"
    ],
    [
      0.26005955600157904,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "reopen": 0.1478566919995501,
    "steady": 0.10025181499986502,
    "verify": 0.009292114000345464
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
      "VmHWM": 2440,
      "VmRSS": 2440,
      "RssAnon": 268,
      "RssFile": 2172,
      "RssShmem": 0,
      "rchar": 462463584,
      "wchar": 243,
      "read_bytes": 0,
      "write_bytes": 913408,
      "Pss": 1507,
      "Pss_Anon": 268,
      "Pss_File": 1239,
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
      "Pss": 2187,
      "Pss_Anon": 356,
      "Pss_File": 1831,
      "Pss_Shmem": 0
    },
    "between": {
      "VmHWM": 4736,
      "VmRSS": 4252,
      "RssAnon": 2312,
      "RssFile": 1940,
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
      "rchar": 462463584,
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
      "Pss": 2187,
      "Pss_Anon": 356,
      "Pss_File": 1831,
      "Pss_Shmem": 0
    },
    "verify": {}
  },
  "final_sample": {
    "VmHWM": 4736,
    "VmRSS": 4252,
    "RssAnon": 2312,
    "RssFile": 1940,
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

<details><summary>c1710 matched forward window: scalar-sqlite-1000000/seed.json</summary>
```json
{
  "binary": "large-sqlite",
  "mode": "seed",
  "n": 1000000,
  "utc": "2026-12-03T20:08:42.890267+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 5248,
  "rss_accounting": "native_wait4",
  "cpu_user": 6.128941,
  "cpu_sys": 1.853264,
  "wall_s": 14.279324609000469,
  "events": [
    [
      0.003010849999554921,
      "begin",
      "create"
    ],
    [
      0.010437282999191666,
      "end",
      "create"
    ],
    [
      0.010441139000249677,
      "begin",
      "seed"
    ],
    [
      14.16933109799902,
      "end",
      "seed"
    ],
    [
      14.16933530499955,
      "begin",
      "steady"
    ],
    [
      14.269559037000363,
      "end",
      "steady"
    ],
    [
      14.269563664000088,
      "begin",
      "verify"
    ],
    [
      14.278363772999,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "create": 0.007426432999636745,
    "seed": 14.15888995899877,
    "steady": 0.10022373200081347,
    "verify": 0.008800108998912037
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
      "wchar": 644829677,
      "read_bytes": 0,
      "write_bytes": 509558784,
      "Pss": 4611,
      "Pss_Anon": 2704,
      "Pss_File": 1907,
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
      "Pss": 4611,
      "Pss_Anon": 2704,
      "Pss_File": 1907,
      "Pss_Shmem": 0
    },
    "between": {
      "VmHWM": 5248,
      "VmRSS": 4532,
      "RssAnon": 2704,
      "RssFile": 1828,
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
      "wchar": 644829677,
      "read_bytes": 0,
      "write_bytes": 509558784,
      "Pss": 4611,
      "Pss_Anon": 2704,
      "Pss_File": 1907,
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
      "Pss": 4611,
      "Pss_Anon": 2704,
      "Pss_File": 1907,
      "Pss_Shmem": 0
    },
    "verify": {}
  },
  "final_sample": {
    "VmHWM": 5248,
    "VmRSS": 4532,
    "RssAnon": 2704,
    "RssFile": 1828,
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

<details><summary>c1710 matched forward window: scalar-sqlite-131072/reopen.json</summary>
```json
{
  "binary": "large-sqlite",
  "mode": "reopen",
  "n": 131072,
  "utc": "2026-12-03T20:08:06.416462+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 3200,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.004056,
  "cpu_sys": 0.019413,
  "wall_s": 0.12573851800152624,
  "events": [
    [
      0.0029879330013500294,
      "begin",
      "reopen"
    ],
    [
      0.02336371599994891,
      "end",
      "reopen"
    ],
    [
      0.023369365000689868,
      "begin",
      "steady"
    ],
    [
      0.12364799100032542,
      "end",
      "steady"
    ],
    [
      0.12365211700125656,
      "begin",
      "verify"
    ],
    [
      0.1249897770012467,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "reopen": 0.02037578299859888,
    "steady": 0.10027862599963555,
    "verify": 0.0013376599999901373
  },
  "phase_max": {
    "startup": {
      "VmHWM": 224,
      "VmRSS": 224,
      "RssAnon": 104,
      "RssFile": 120,
      "RssShmem": 0,
      "rchar": 1068,
      "wchar": 0,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "reopen": {
      "VmHWM": 1612,
      "VmRSS": 1612,
      "RssAnon": 272,
      "RssFile": 1340,
      "RssShmem": 0,
      "rchar": 32805264,
      "wchar": 35,
      "read_bytes": 0,
      "write_bytes": 61440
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
      "Pss": 1368,
      "Pss_Anon": 324,
      "Pss_File": 1044,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 1612,
      "VmRSS": 1612,
      "RssAnon": 272,
      "RssFile": 1340,
      "RssShmem": 0,
      "rchar": 32805264,
      "wchar": 35,
      "read_bytes": 0,
      "write_bytes": 61440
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
      "Pss": 1368,
      "Pss_Anon": 324,
      "Pss_File": 1044,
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
    "Pss": 1368,
    "Pss_Anon": 324,
    "Pss_File": 1044,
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

<details><summary>c1710 matched forward window: scalar-sqlite-131072/seed.json</summary>
```json
{
  "binary": "large-sqlite",
  "mode": "seed",
  "n": 131072,
  "utc": "2026-12-03T20:08:04.917270+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 4480,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.738164,
  "cpu_sys": 0.068699,
  "wall_s": 1.4988229670016153,
  "events": [
    [
      0.0024017570012802025,
      "begin",
      "create"
    ],
    [
      0.009249980001186486,
      "end",
      "create"
    ],
    [
      0.009266675000617397,
      "begin",
      "seed"
    ],
    [
      1.3968330150000838,
      "end",
      "seed"
    ],
    [
      1.3968417690011847,
      "begin",
      "steady"
    ],
    [
      1.4969845800005714,
      "end",
      "steady"
    ],
    [
      1.4969887860006565,
      "begin",
      "verify"
    ],
    [
      1.497994325000036,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "create": 0.006848222999906284,
    "seed": 1.3875663399994664,
    "steady": 0.10014281099938671,
    "verify": 0.001005538999379496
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
      "VmHWM": 4488,
      "VmRSS": 4488,
      "RssAnon": 2692,
      "RssFile": 1796,
      "RssShmem": 0,
      "rchar": 9968,
      "wchar": 61931917,
      "read_bytes": 0,
      "write_bytes": 65306624,
      "Pss": 3812,
      "Pss_Anon": 2692,
      "Pss_File": 1120,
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
      "Pss": 3812,
      "Pss_Anon": 2692,
      "Pss_File": 1120,
      "Pss_Shmem": 0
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
      "wchar": 61931917,
      "read_bytes": 0,
      "write_bytes": 65306624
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
      "Pss": 3812,
      "Pss_Anon": 2692,
      "Pss_File": 1120,
      "Pss_Shmem": 0
    },
    "verify": {}
  },
  "final_sample": {
    "VmHWM": 4488,
    "VmRSS": 4488,
    "RssAnon": 2692,
    "RssFile": 1796,
    "RssShmem": 0,
    "rchar": 22256,
    "wchar": 62294565,
    "read_bytes": 0,
    "write_bytes": 65695744,
    "Pss": 3812,
    "Pss_Anon": 2692,
    "Pss_File": 1120,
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

<details><summary>c1710 matched forward window: scalar-sqlite-131072-repeat/reopen.json</summary>
```json
{
  "binary": "large-sqlite",
  "mode": "reopen",
  "n": 131072,
  "utc": "2026-12-03T20:08:08.271625+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 3200,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.022417,
  "cpu_sys": 0.004479,
  "wall_s": 0.1293109859998367,
  "events": [
    [
      0.003216196999346721,
      "begin",
      "reopen"
    ],
    [
      0.02677529699940351,
      "end",
      "reopen"
    ],
    [
      0.026782117000038852,
      "begin",
      "steady"
    ],
    [
      0.1269796859996859,
      "end",
      "steady"
    ],
    [
      0.12698832900059642,
      "begin",
      "verify"
    ],
    [
      0.1284292460004508,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "reopen": 0.023559100000056787,
    "steady": 0.10019756899964705,
    "verify": 0.0014409169998543803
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
      "VmHWM": 1676,
      "VmRSS": 1676,
      "RssAnon": 272,
      "RssFile": 1404,
      "RssShmem": 0,
      "rchar": 53903784,
      "wchar": 51,
      "read_bytes": 0,
      "write_bytes": 126976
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
      "Pss": 1368,
      "Pss_Anon": 324,
      "Pss_File": 1044,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 1676,
      "VmRSS": 1676,
      "RssAnon": 272,
      "RssFile": 1404,
      "RssShmem": 0,
      "rchar": 53903784,
      "wchar": 51,
      "read_bytes": 0,
      "write_bytes": 126976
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
      "Pss": 1368,
      "Pss_Anon": 324,
      "Pss_File": 1044,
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
    "Pss": 1368,
    "Pss_Anon": 324,
    "Pss_File": 1044,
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

<details><summary>c1710 matched forward window: scalar-sqlite-131072-repeat/seed.json</summary>
```json
{
  "binary": "large-sqlite",
  "mode": "seed",
  "n": 131072,
  "utc": "2026-12-03T20:08:06.549952+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 4480,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.736915,
  "cpu_sys": 0.184334,
  "wall_s": 1.7208854740001698,
  "events": [
    [
      0.002349287999095395,
      "begin",
      "create"
    ],
    [
      0.009497814000496874,
      "end",
      "create"
    ],
    [
      0.009501358999841614,
      "begin",
      "seed"
    ],
    [
      1.6181168450002588,
      "end",
      "seed"
    ],
    [
      1.6181218219990114,
      "begin",
      "steady"
    ],
    [
      1.7185275079991698,
      "end",
      "steady"
    ],
    [
      1.7185341580006934,
      "begin",
      "verify"
    ],
    [
      1.7197360150003078,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "create": 0.007148526001401478,
    "seed": 1.6086154860004171,
    "steady": 0.10040568600015831,
    "verify": 0.0012018569996143924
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
      "VmHWM": 4484,
      "VmRSS": 4484,
      "RssAnon": 2688,
      "RssFile": 1796,
      "RssShmem": 0,
      "rchar": 9968,
      "wchar": 62236797,
      "read_bytes": 0,
      "write_bytes": 65634304,
      "Pss": 3808,
      "Pss_Anon": 2688,
      "Pss_File": 1120,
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
      "Pss": 3808,
      "Pss_Anon": 2688,
      "Pss_File": 1120,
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
      "write_bytes": 65634304,
      "Pss": 3808,
      "Pss_Anon": 2688,
      "Pss_File": 1120,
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
      "Pss": 3808,
      "Pss_Anon": 2688,
      "Pss_File": 1120,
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
    "Pss": 3808,
    "Pss_Anon": 2688,
    "Pss_File": 1120,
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

<details><summary>c1710 matched forward window: scalar-sqlite-32768/reopen.json</summary>
```json
{
  "binary": "large-sqlite",
  "mode": "reopen",
  "n": 32768,
  "utc": "2026-12-03T20:07:43.463544+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 2048,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.0,
  "cpu_sys": 0.007626,
  "wall_s": 0.10901846399974602,
  "events": [
    [
      0.0022514060001412872,
      "begin",
      "reopen"
    ],
    [
      0.0078023559999564895,
      "end",
      "reopen"
    ],
    [
      0.0078053910001472104,
      "begin",
      "steady"
    ],
    [
      0.10800727199966786,
      "end",
      "steady"
    ],
    [
      0.10801131900007022,
      "begin",
      "verify"
    ],
    [
      0.10849352400146017,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "reopen": 0.005550949999815202,
    "steady": 0.10020188099952065,
    "verify": 0.00048220500138995703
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
      "Pss": 1268,
      "Pss_Anon": 320,
      "Pss_File": 948,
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
      "Pss": 1268,
      "Pss_Anon": 320,
      "Pss_File": 948,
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
    "Pss": 1268,
    "Pss_Anon": 320,
    "Pss_File": 948,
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

<details><summary>c1710 matched forward window: scalar-sqlite-32768/seed.json</summary>
```json
{
  "binary": "large-sqlite",
  "mode": "seed",
  "n": 32768,
  "utc": "2026-12-03T20:07:42.991194+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 4096,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.20104,
  "cpu_sys": 0.017245,
  "wall_s": 0.4720805990000372,
  "events": [
    [
      0.0028359360003378242,
      "begin",
      "create"
    ],
    [
      0.009964901000785176,
      "end",
      "create"
    ],
    [
      0.009968145999664557,
      "begin",
      "seed"
    ],
    [
      0.37098372200125596,
      "end",
      "seed"
    ],
    [
      0.3709879979996913,
      "begin",
      "steady"
    ],
    [
      0.47124875800000154,
      "end",
      "steady"
    ],
    [
      0.4712530240012711,
      "begin",
      "verify"
    ],
    [
      0.47131009999975504,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "create": 0.0071289650004473515,
    "seed": 0.3610155760015914,
    "steady": 0.10026076000031026,
    "verify": 5.7075998483924195e-05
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
      "wchar": 14766673,
      "read_bytes": 0,
      "write_bytes": 15888384,
      "Pss": 3443,
      "Pss_Anon": 2420,
      "Pss_File": 1023,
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
      "Pss": 3520,
      "Pss_Anon": 2496,
      "Pss_File": 1024,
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
      "wchar": 14766673,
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
      "Pss": 3520,
      "Pss_Anon": 2496,
      "Pss_File": 1024,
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
    "Pss": 3520,
    "Pss_Anon": 2496,
    "Pss_File": 1024,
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

<details><summary>c1710 matched forward window: scalar-sqlite-4096/reopen.json</summary>
```json
{
  "binary": "large-sqlite",
  "mode": "reopen",
  "n": 4096,
  "utc": "2026-12-03T20:07:42.885576+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 1792,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.0,
  "cpu_sys": 0.003349,
  "wall_s": 0.10495266200086917,
  "events": [
    [
      0.002817717999278102,
      "begin",
      "reopen"
    ],
    [
      0.004094608999366756,
      "end",
      "reopen"
    ],
    [
      0.004097693999938201,
      "begin",
      "steady"
    ],
    [
      0.10429884800032596,
      "end",
      "steady"
    ],
    [
      0.1043029939992266,
      "begin",
      "verify"
    ],
    [
      0.10441209800046636,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "reopen": 0.0012768910000886535,
    "steady": 0.10020115400038776,
    "verify": 0.00010910400123975705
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
      "Pss": 1268,
      "Pss_Anon": 320,
      "Pss_File": 948,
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
      "Pss": 1268,
      "Pss_Anon": 320,
      "Pss_File": 948,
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
    "Pss": 1268,
    "Pss_Anon": 320,
    "Pss_File": 948,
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

<details><summary>c1710 matched forward window: scalar-sqlite-4096/seed.json</summary>
```json
{
  "binary": "large-sqlite",
  "mode": "seed",
  "n": 4096,
  "utc": "2026-12-03T20:07:42.724176+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 2176,
  "rss_accounting": "native_wait4",
  "cpu_user": 0.025029,
  "cpu_sys": 0.004031,
  "wall_s": 0.161078171000554,
  "events": [
    [
      0.002441632999762078,
      "begin",
      "create"
    ],
    [
      0.011230374000660959,
      "end",
      "create"
    ],
    [
      0.011235011001190287,
      "begin",
      "seed"
    ],
    [
      0.05985572899953695,
      "end",
      "seed"
    ],
    [
      0.059861757999897236,
      "begin",
      "steady"
    ],
    [
      0.1600620320004964,
      "end",
      "steady"
    ],
    [
      0.1600678009999683,
      "begin",
      "verify"
    ],
    [
      0.1601422330004425,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "create": 0.008788741000898881,
    "seed": 0.04862071799834666,
    "steady": 0.10020027400059917,
    "verify": 7.443200047418941e-05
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
      "VmHWM": 2228,
      "VmRSS": 2228,
      "RssAnon": 536,
      "RssFile": 1692,
      "RssShmem": 0,
      "rchar": 9968,
      "wchar": 1430233,
      "read_bytes": 0,
      "write_bytes": 1613824,
      "Pss": 1567,
      "Pss_Anon": 544,
      "Pss_File": 1023,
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
      "Pss": 1600,
      "Pss_Anon": 576,
      "Pss_File": 1024,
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
      "Pss": 1567,
      "Pss_Anon": 544,
      "Pss_File": 1023,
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
      "Pss": 1600,
      "Pss_Anon": 576,
      "Pss_File": 1024,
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
    "Pss": 1600,
    "Pss_Anon": 576,
    "Pss_File": 1024,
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
### c1710-sqlite/scalar, SHA256 d8136f4246379b1ff732159b4b4e37208ffdd1b6d125205de4a0d401749d5d13
```csv
n,pair,order,engine,op,cycle,ns,included
4096,0,AB,A,delete,0,761195,0
4096,0,AB,A,delete,1,790068,0
4096,0,AB,A,delete,2,885412,1
4096,0,AB,A,delete,3,916529,1
4096,0,AB,A,delete,4,923779,1
4096,0,AB,A,delete,5,781616,1
4096,0,AB,A,delete,6,912372,1
4096,0,AB,A,delete,7,872723,1
4096,0,AB,A,delta,33,45178,0
4096,0,AB,A,delta,34,25908,0
4096,0,AB,A,delta,35,37156,0
4096,0,AB,A,delta,36,27792,0
4096,0,AB,A,delta,37,42914,0
4096,0,AB,A,delta,38,27431,0
4096,0,AB,A,delta,39,27011,0
4096,0,AB,A,delta,40,26970,0
4096,0,AB,A,delta,41,33430,0
4096,0,AB,A,delta,42,25318,0
4096,0,AB,A,delta,43,26099,0
4096,0,AB,A,delta,44,26661,0
4096,0,AB,A,delta,45,27341,1
4096,0,AB,A,delta,46,25138,1
4096,0,AB,A,delta,47,33540,1
4096,0,AB,A,delta,48,25619,1
4096,0,AB,A,delta,49,25869,1
4096,0,AB,A,delta,50,25589,1
4096,0,AB,A,delta,51,25138,1
4096,0,AB,A,delta,52,25608,1
4096,0,AB,A,delta,53,32990,1
4096,0,AB,A,delta,54,26199,1
4096,0,AB,A,delta,55,25859,1
4096,0,AB,A,delta,56,25969,1
4096,0,AB,A,delta,57,26009,1
4096,0,AB,A,delta,58,25949,1
4096,0,AB,A,delta,59,33701,1
4096,0,AB,A,delta,60,25609,1
4096,0,AB,A,delta,61,25598,1
4096,0,AB,A,delta,62,26439,1
4096,0,AB,A,delta,63,25518,1
4096,0,AB,A,delta,64,25878,1
4096,0,AB,A,delta,65,31968,1
4096,0,AB,A,delta,66,24327,1
4096,0,AB,A,delta,67,25548,1
4096,0,AB,A,delta,68,25429,1
4096,0,AB,A,delta,69,24957,1
4096,0,AB,A,delta,70,24847,1
4096,0,AB,A,delta,71,30896,1
4096,0,AB,A,delta,72,24937,1
4096,0,AB,A,delta,73,24908,1
4096,0,AB,A,delta,74,25158,1
4096,0,AB,A,delta,75,25929,1
4096,0,AB,A,delta,76,23726,1
4096,0,AB,A,delta,77,31467,1
4096,0,AB,A,delta,78,24787,1
4096,0,AB,A,delta,79,24086,1
4096,0,AB,A,delta,80,24487,1
4096,0,AB,A,filter,0,575686,0
4096,0,AB,A,filter,1,384999,0
4096,0,AB,A,filter,2,418219,1
4096,0,AB,A,filter,3,357438,1
4096,0,AB,A,filter,4,343426,1
4096,0,AB,A,filter,5,410508,1
4096,0,AB,A,filter,6,349936,1
4096,0,AB,A,filter,7,355185,1
4096,0,AB,A,history,0,684179,1
4096,0,AB,A,history_point,0,247282,1
4096,0,AB,A,insert,0,1275869,0
4096,0,AB,A,insert,1,923459,0
4096,0,AB,A,insert,2,1016749,1
4096,0,AB,A,insert,3,1112894,1
4096,0,AB,A,insert,4,843138,1
4096,0,AB,A,insert,5,812462,1
4096,0,AB,A,insert,6,809258,1
4096,0,AB,A,insert,7,1002788,1
4096,0,AB,A,inverse,0,918482,0
4096,0,AB,A,inverse,1,877890,0
4096,0,AB,A,inverse,2,934355,1
4096,0,AB,A,inverse,3,999724,1
4096,0,AB,A,inverse,4,1058822,1
4096,0,AB,A,inverse,5,1017029,1
4096,0,AB,A,inverse,6,865642,1
4096,0,AB,A,inverse,7,820504,1
4096,0,AB,A,mixed,0,1260336,0
4096,0,AB,A,mixed,1,962308,0
4096,0,AB,A,mixed,2,1004821,1
4096,0,AB,A,mixed,3,931711,1
4096,0,AB,A,mixed,4,1050780,1
4096,0,AB,A,mixed,5,876348,1
4096,0,AB,A,mixed,6,942088,1
4096,0,AB,A,mixed,7,1137511,1
4096,0,AB,A,point,0,36876,0
4096,0,AB,A,point,1,37496,0
4096,0,AB,A,point,2,24256,1
4096,0,AB,A,point,3,23105,1
4096,0,AB,A,point,4,27091,1
4096,0,AB,A,point,5,85037,1
4096,0,AB,A,point,6,23715,1
4096,0,AB,A,point,7,24567,1
4096,0,AB,A,redo,0,846192,0
4096,0,AB,A,redo,1,1019634,0
4096,0,AB,A,redo,2,884961,1
4096,0,AB,A,redo,3,868957,1
4096,0,AB,A,redo,4,1663692,1
4096,0,AB,A,redo,5,978521,1
4096,0,AB,A,redo,6,903759,1
4096,0,AB,A,redo,7,773633,1
4096,0,AB,A,reopen,0,27918102,1
4096,0,AB,A,retry,0,28483,0
4096,0,AB,A,retry,1,25088,0
4096,0,AB,A,retry,2,24968,1
4096,0,AB,A,retry,3,26580,1
4096,0,AB,A,retry,4,87421,1
4096,0,AB,A,retry,5,27902,1
4096,0,AB,A,retry,6,25228,1
4096,0,AB,A,retry,7,24457,1
4096,0,AB,A,seed,0,96513299,1
4096,0,AB,A,top,0,323386,0
4096,0,AB,A,top,1,307984,0
4096,0,AB,A,top,2,299040,1
4096,0,AB,A,top,3,292540,1
4096,0,AB,A,top,4,333031,1
4096,0,AB,A,top,5,345319,1
4096,0,AB,A,top,6,305800,1
4096,0,AB,A,top,7,293612,1
4096,0,AB,A,update,0,994045,0
4096,0,AB,A,update,1,930550,0
4096,0,AB,A,update,2,902367,1
4096,0,AB,A,update,3,853795,1
4096,0,AB,A,update,4,1146114,1
4096,0,AB,A,update,5,808015,1
4096,0,AB,A,update,6,946874,1
4096,0,AB,A,update,7,822938,1
4096,0,AB,A,watch_init,0,3178541,1
4096,0,AB,B,delete,0,484759,0
4096,0,AB,B,delete,1,552090,0
4096,0,AB,B,delete,2,774606,1
4096,0,AB,B,delete,3,948401,1
4096,0,AB,B,delete,4,670719,1
4096,0,AB,B,delete,5,565961,1
4096,0,AB,B,delete,6,776458,1
4096,0,AB,B,delete,7,482877,1
4096,0,AB,B,delta,33,34552,0
4096,0,AB,B,delta,34,15083,0
4096,0,AB,B,delta,35,27161,0
4096,0,AB,B,delta,36,23956,0
4096,0,AB,B,delta,37,24367,0
4096,0,AB,B,delta,38,23605,0
4096,0,AB,B,delta,39,25368,0
4096,0,AB,B,delta,40,14472,0
4096,0,AB,B,delta,41,25098,0
4096,0,AB,B,delta,42,28152,0
4096,0,AB,B,delta,43,23485,0
4096,0,AB,B,delta,44,22684,0
4096,0,AB,B,delta,45,86921,1
4096,0,AB,B,delta,46,14592,1
4096,0,AB,B,delta,47,56485,1
4096,0,AB,B,delta,48,26400,1
4096,0,AB,B,delta,49,28323,1
4096,0,AB,B,delta,50,26339,1
4096,0,AB,B,delta,51,31066,1
4096,0,AB,B,delta,52,17606,1
4096,0,AB,B,delta,53,29805,1
4096,0,AB,B,delta,54,27061,1
4096,0,AB,B,delta,55,34231,1
4096,0,AB,B,delta,56,29865,1
4096,0,AB,B,delta,57,30797,1
4096,0,AB,B,delta,58,16034,1
4096,0,AB,B,delta,59,31647,1
4096,0,AB,B,delta,60,30116,1
4096,0,AB,B,delta,61,27512,1
4096,0,AB,B,delta,62,28112,1
4096,0,AB,B,delta,63,26600,1
4096,0,AB,B,delta,64,16565,1
4096,0,AB,B,delta,65,25709,1
4096,0,AB,B,delta,66,24337,1
4096,0,AB,B,delta,67,21663,1
4096,0,AB,B,delta,68,27040,1
4096,0,AB,B,delta,69,23485,1
4096,0,AB,B,delta,70,14672,1
4096,0,AB,B,delta,71,28132,1
4096,0,AB,B,delta,72,25478,1
4096,0,AB,B,delta,73,24356,1
4096,0,AB,B,delta,74,22514,1
4096,0,AB,B,delta,75,24417,1
4096,0,AB,B,delta,76,13480,1
4096,0,AB,B,delta,77,41283,1
4096,0,AB,B,delta,78,24787,1
4096,0,AB,B,delta,79,22824,1
4096,0,AB,B,delta,80,25608,1
4096,0,AB,B,filter,0,144818,0
4096,0,AB,B,filter,1,141713,0
4096,0,AB,B,filter,2,141523,1
4096,0,AB,B,filter,3,144838,1
4096,0,AB,B,filter,4,198518,1
4096,0,AB,B,filter,5,143646,1
4096,0,AB,B,filter,6,142545,1
4096,0,AB,B,filter,7,179760,1
4096,0,AB,B,history,0,972453,1
4096,0,AB,B,history_point,0,14262,1
4096,0,AB,B,insert,0,740885,0
4096,0,AB,B,insert,1,746943,0
4096,0,AB,B,insert,2,570438,1
4096,0,AB,B,insert,3,652937,1
4096,0,AB,B,insert,4,652511,1
4096,0,AB,B,insert,5,704831,1
4096,0,AB,B,insert,6,587083,1
4096,0,AB,B,insert,7,658991,1
4096,0,AB,B,inverse,0,528815,0
4096,0,AB,B,inverse,1,525150,0
4096,0,AB,B,inverse,2,865787,1
4096,0,AB,B,inverse,3,642191,1
4096,0,AB,B,inverse,4,764636,1
4096,0,AB,B,inverse,5,469076,1
4096,0,AB,B,inverse,6,642336,1
4096,0,AB,B,inverse,7,602466,1
4096,0,AB,B,mixed,0,555445,0
4096,0,AB,B,mixed,1,522846,0
4096,0,AB,B,mixed,2,833584,1
4096,0,AB,B,mixed,3,591890,1
4096,0,AB,B,mixed,4,653889,1
4096,0,AB,B,mixed,5,646352,1
4096,0,AB,B,mixed,6,468504,1
4096,0,AB,B,mixed,7,646082,1
4096,0,AB,B,point,0,13610,0
4096,0,AB,B,point,1,5598,0
4096,0,AB,B,point,2,5028,1
4096,0,AB,B,point,3,5979,1
4096,0,AB,B,point,4,7421,1
4096,0,AB,B,point,5,6370,1
4096,0,AB,B,point,6,5809,1
4096,0,AB,B,point,7,4997,1
4096,0,AB,B,redo,0,657148,0
4096,0,AB,B,redo,1,513272,0
4096,0,AB,B,redo,2,649046,1
4096,0,AB,B,redo,3,687985,1
4096,0,AB,B,redo,4,535656,1
4096,0,AB,B,redo,5,590708,1
4096,0,AB,B,redo,6,544349,1
4096,0,AB,B,redo,7,640533,1
4096,0,AB,B,reopen,0,1146444,1
4096,0,AB,B,retry,0,16125,0
4096,0,AB,B,retry,1,17787,0
4096,0,AB,B,retry,2,21463,1
4096,0,AB,B,retry,3,19830,1
4096,0,AB,B,retry,4,19929,1
4096,0,AB,B,retry,5,42434,1
4096,0,AB,B,retry,6,19108,1
4096,0,AB,B,retry,7,15162,1
4096,0,AB,B,seed,0,46327084,1
4096,0,AB,B,top,0,342626,0
4096,0,AB,B,top,1,374764,0
4096,0,AB,B,top,2,322746,1
4096,0,AB,B,top,3,327492,1
4096,0,AB,B,top,4,326551,1
4096,0,AB,B,top,5,346772,1
4096,0,AB,B,top,6,530848,1
4096,0,AB,B,top,7,325530,1
4096,0,AB,B,update,0,582807,0
4096,0,AB,B,update,1,459371,0
4096,0,AB,B,update,2,586232,1
4096,0,AB,B,update,3,568015,1
4096,0,AB,B,update,4,805427,1
4096,0,AB,B,update,5,542947,1
4096,0,AB,B,update,6,641695,1
4096,0,AB,B,update,7,496386,1
4096,0,AB,B,watch_init,0,551629,1
4096,1,BA,B,delete,0,860705,0
4096,1,BA,B,delete,1,551289,0
4096,1,BA,B,delete,2,532021,1
4096,1,BA,B,delete,3,586161,1
4096,1,BA,B,delete,4,598801,1
4096,1,BA,B,delete,5,512742,1
4096,1,BA,B,delete,6,565531,1
4096,1,BA,B,delete,7,542381,1
4096,1,BA,B,delta,33,26560,0
4096,1,BA,B,delta,34,14512,0
4096,1,BA,B,delta,35,25609,0
4096,1,BA,B,delta,36,26139,0
4096,1,BA,B,delta,37,22925,0
4096,1,BA,B,delta,38,25008,0
4096,1,BA,B,delta,39,23916,0
4096,1,BA,B,delta,40,13260,0
4096,1,BA,B,delta,41,24147,0
4096,1,BA,B,delta,42,47972,0
4096,1,BA,B,delta,43,24457,0
4096,1,BA,B,delta,44,22724,0
4096,1,BA,B,delta,45,24447,1
4096,1,BA,B,delta,46,13851,1
4096,1,BA,B,delta,47,24917,1
4096,1,BA,B,delta,48,23265,1
4096,1,BA,B,delta,49,21663,1
4096,1,BA,B,delta,50,22985,1
4096,1,BA,B,delta,51,24387,1
4096,1,BA,B,delta,52,30215,1
4096,1,BA,B,delta,53,24607,1
4096,1,BA,B,delta,54,23475,1
4096,1,BA,B,delta,55,22223,1
4096,1,BA,B,delta,56,22985,1
4096,1,BA,B,delta,57,22754,1
4096,1,BA,B,delta,58,13100,1
4096,1,BA,B,delta,59,26019,1
4096,1,BA,B,delta,60,25739,1
4096,1,BA,B,delta,61,25499,1
4096,1,BA,B,delta,62,23635,1
4096,1,BA,B,delta,63,23375,1
4096,1,BA,B,delta,64,13490,1
4096,1,BA,B,delta,65,23565,1
4096,1,BA,B,delta,66,22835,1
4096,1,BA,B,delta,67,22805,1
4096,1,BA,B,delta,68,21663,1
4096,1,BA,B,delta,69,22303,1
4096,1,BA,B,delta,70,12920,1
4096,1,BA,B,delta,71,23766,1
4096,1,BA,B,delta,72,22995,1
4096,1,BA,B,delta,73,22984,1
4096,1,BA,B,delta,74,21552,1
4096,1,BA,B,delta,75,27962,1
4096,1,BA,B,delta,76,13470,1
4096,1,BA,B,delta,77,25198,1
4096,1,BA,B,delta,78,26319,1
4096,1,BA,B,delta,79,36575,1
4096,1,BA,B,delta,80,23666,1
4096,1,BA,B,filter,0,148533,0
4096,1,BA,B,filter,1,147833,0
4096,1,BA,B,filter,2,146059,1
4096,1,BA,B,filter,3,146671,1
4096,1,BA,B,filter,4,144056,1
4096,1,BA,B,filter,5,145950,1
4096,1,BA,B,filter,6,147813,1
4096,1,BA,B,filter,7,165249,1
4096,1,BA,B,history,0,818982,1
4096,1,BA,B,history_point,0,14061,1
4096,1,BA,B,insert,0,540573,0
4096,1,BA,B,insert,1,784179,0
4096,1,BA,B,insert,2,799953,1
4096,1,BA,B,insert,3,621145,1
4096,1,BA,B,insert,4,667644,1
4096,1,BA,B,insert,5,745421,1
4096,1,BA,B,insert,6,534554,1
4096,1,BA,B,insert,7,665546,1
4096,1,BA,B,inverse,0,695997,0
4096,1,BA,B,inverse,1,549597,0
4096,1,BA,B,inverse,2,450768,1
4096,1,BA,B,inverse,3,496456,1
4096,1,BA,B,inverse,4,941016,1
4096,1,BA,B,inverse,5,744450,1
4096,1,BA,B,inverse,6,605701,1
4096,1,BA,B,inverse,7,628375,1
4096,1,BA,B,mixed,0,725802,0
4096,1,BA,B,mixed,1,613082,0
4096,1,BA,B,mixed,2,575846,1
4096,1,BA,B,mixed,3,603989,1
4096,1,BA,B,mixed,4,927094,1
4096,1,BA,B,mixed,5,540122,1
4096,1,BA,B,mixed,6,511480,1
4096,1,BA,B,mixed,7,865132,1
4096,1,BA,B,point,0,9885,0
4096,1,BA,B,point,1,5118,0
4096,1,BA,B,point,2,5508,1
4096,1,BA,B,point,3,4917,1
4096,1,BA,B,point,4,6009,1
4096,1,BA,B,point,5,5008,1
4096,1,BA,B,point,6,4517,1
4096,1,BA,B,point,7,4527,1
4096,1,BA,B,redo,0,711631,0
4096,1,BA,B,redo,1,448785,0
4096,1,BA,B,redo,2,531850,1
4096,1,BA,B,redo,3,626843,1
4096,1,BA,B,redo,4,563908,1
4096,1,BA,B,redo,5,523518,1
4096,1,BA,B,redo,6,460563,1
4096,1,BA,B,redo,7,629987,1
4096,1,BA,B,reopen,0,1268878,1
4096,1,BA,B,retry,0,17607,0
4096,1,BA,B,retry,1,15644,0
4096,1,BA,B,retry,2,19610,1
4096,1,BA,B,retry,3,15474,1
4096,1,BA,B,retry,4,16194,1
4096,1,BA,B,retry,5,16695,1
4096,1,BA,B,retry,6,16124,1
4096,1,BA,B,retry,7,17416,1
4096,1,BA,B,seed,0,47841009,1
4096,1,BA,B,top,0,404899,0
4096,1,BA,B,top,1,404418,0
4096,1,BA,B,top,2,357658,1
4096,1,BA,B,top,3,376236,1
4096,1,BA,B,top,4,397769,1
4096,1,BA,B,top,5,361283,1
4096,1,BA,B,top,6,387523,1
4096,1,BA,B,top,7,386712,1
4096,1,BA,B,update,0,577318,0
4096,1,BA,B,update,1,657900,0
4096,1,BA,B,update,2,544819,1
4096,1,BA,B,update,3,460242,1
4096,1,BA,B,update,4,559682,1
4096,1,BA,B,update,5,540343,1
4096,1,BA,B,update,6,605270,1
4096,1,BA,B,update,7,556371,1
4096,1,BA,B,watch_init,0,411118,1
4096,1,BA,A,delete,0,906634,0
4096,1,BA,A,delete,1,731600,0
4096,1,BA,A,delete,2,934095,1
4096,1,BA,A,delete,3,791120,1
4096,1,BA,A,delete,4,814675,1
4096,1,BA,A,delete,5,900114,1
4096,1,BA,A,delete,6,1203069,1
4096,1,BA,A,delete,7,790078,1
4096,1,BA,A,delta,33,43456,0
4096,1,BA,A,delta,34,26520,0
4096,1,BA,A,delta,35,34301,0
4096,1,BA,A,delta,36,27241,0
4096,1,BA,A,delta,37,26941,0
4096,1,BA,A,delta,38,26450,0
4096,1,BA,A,delta,39,25739,0
4096,1,BA,A,delta,40,24577,0
4096,1,BA,A,delta,41,33570,0
4096,1,BA,A,delta,42,24987,0
4096,1,BA,A,delta,43,25438,0
4096,1,BA,A,delta,44,25809,0
4096,1,BA,A,delta,45,25719,1
4096,1,BA,A,delta,46,25378,1
4096,1,BA,A,delta,47,36515,1
4096,1,BA,A,delta,48,25889,1
4096,1,BA,A,delta,49,47081,1
4096,1,BA,A,delta,50,30095,1
4096,1,BA,A,delta,51,31147,1
4096,1,BA,A,delta,52,46730,1
4096,1,BA,A,delta,53,38218,1
4096,1,BA,A,delta,54,28483,1
4096,1,BA,A,delta,55,28854,1
4096,1,BA,A,delta,56,29404,1
4096,1,BA,A,delta,57,29184,1
4096,1,BA,A,delta,58,26991,1
4096,1,BA,A,delta,59,37156,1
4096,1,BA,A,delta,60,29034,1
4096,1,BA,A,delta,61,29294,1
4096,1,BA,A,delta,62,29604,1
4096,1,BA,A,delta,63,61072,1
4096,1,BA,A,delta,64,27001,1
4096,1,BA,A,delta,65,37636,1
4096,1,BA,A,delta,66,27291,1
4096,1,BA,A,delta,67,28122,1
4096,1,BA,A,delta,68,28643,1
4096,1,BA,A,delta,69,26369,1
4096,1,BA,A,delta,70,25378,1
4096,1,BA,A,delta,71,37486,1
4096,1,BA,A,delta,72,26049,1
4096,1,BA,A,delta,73,26830,1
4096,1,BA,A,delta,74,24937,1
4096,1,BA,A,delta,75,53140,1
4096,1,BA,A,delta,76,24367,1
4096,1,BA,A,delta,77,61913,1
4096,1,BA,A,delta,78,28503,1
4096,1,BA,A,delta,79,28192,1
4096,1,BA,A,delta,80,25648,1
4096,1,BA,A,filter,0,463087,0
4096,1,BA,A,filter,1,386802,0
4096,1,BA,A,filter,2,351389,1
4096,1,BA,A,filter,3,387032,1
4096,1,BA,A,filter,4,426141,1
4096,1,BA,A,filter,5,364018,1
4096,1,BA,A,filter,6,440783,1
4096,1,BA,A,filter,7,521435,1
4096,1,BA,A,history,0,640423,1
4096,1,BA,A,history_point,0,254432,1
4096,1,BA,A,insert,0,934145,0
4096,1,BA,A,insert,1,742577,0
4096,1,BA,A,insert,2,683568,1
4096,1,BA,A,insert,3,1103971,1
4096,1,BA,A,insert,4,986183,1
4096,1,BA,A,insert,5,764851,1
4096,1,BA,A,insert,6,914335,1
4096,1,BA,A,insert,7,1253495,1
4096,1,BA,A,inverse,0,968116,0
4096,1,BA,A,inverse,1,772462,0
4096,1,BA,A,inverse,2,1106234,1
4096,1,BA,A,inverse,3,962568,1
4096,1,BA,A,inverse,4,803879,1
4096,1,BA,A,inverse,5,831250,1
4096,1,BA,A,inverse,6,1000084,1
4096,1,BA,A,inverse,7,871511,1
4096,1,BA,A,mixed,0,975057,0
4096,1,BA,A,mixed,1,874875,0
4096,1,BA,A,mixed,2,1019755,1
4096,1,BA,A,mixed,3,844531,1
4096,1,BA,A,mixed,4,883289,1
4096,1,BA,A,mixed,5,911361,1
4096,1,BA,A,mixed,6,1051211,1
4096,1,BA,A,mixed,7,959513,1
4096,1,BA,A,point,0,37106,0
4096,1,BA,A,point,1,33160,0
4096,1,BA,A,point,2,21472,1
4096,1,BA,A,point,3,18798,1
4096,1,BA,A,point,4,28262,1
4096,1,BA,A,point,5,27101,1
4096,1,BA,A,point,6,31217,1
4096,1,BA,A,point,7,17456,1
4096,1,BA,A,redo,0,758932,0
4096,1,BA,A,redo,1,782137,0
4096,1,BA,A,redo,2,950460,1
4096,1,BA,A,redo,3,801385,1
4096,1,BA,A,redo,4,1067035,1
4096,1,BA,A,redo,5,932463,1
4096,1,BA,A,redo,6,790509,1
4096,1,BA,A,redo,7,825892,1
4096,1,BA,A,reopen,0,31873823,1
4096,1,BA,A,retry,0,27591,0
4096,1,BA,A,retry,1,25218,0
4096,1,BA,A,retry,2,25639,1
4096,1,BA,A,retry,3,27601,1
4096,1,BA,A,retry,4,27472,1
4096,1,BA,A,retry,5,28023,1
4096,1,BA,A,retry,6,25258,1
4096,1,BA,A,retry,7,26500,1
4096,1,BA,A,seed,0,97451886,1
4096,1,BA,A,top,0,334984,0
4096,1,BA,A,top,1,319320,0
4096,1,BA,A,top,2,323396,1
4096,1,BA,A,top,3,372891,1
4096,1,BA,A,top,4,299301,1
4096,1,BA,A,top,5,377408,1
4096,1,BA,A,top,6,329786,1
4096,1,BA,A,top,7,298278,1
4096,1,BA,A,update,0,986143,0
4096,1,BA,A,update,1,808446,0
4096,1,BA,A,update,2,871340,1
4096,1,BA,A,update,3,785692,1
4096,1,BA,A,update,4,826803,1
4096,1,BA,A,update,5,775206,1
4096,1,BA,A,update,6,892122,1
4096,1,BA,A,update,7,822397,1
4096,1,BA,A,watch_init,0,2538518,1
4096,2,AB,A,delete,0,1054766,0
4096,2,AB,A,delete,1,865192,0
4096,2,AB,A,delete,2,930289,1
4096,2,AB,A,delete,3,735777,1
4096,2,AB,A,delete,4,711971,1
4096,2,AB,A,delete,5,735537,1
4096,2,AB,A,delete,6,725742,1
4096,2,AB,A,delete,7,764159,1
4096,2,AB,A,delta,33,125879,0
4096,2,AB,A,delta,34,25628,0
4096,2,AB,A,delta,35,35914,0
4096,2,AB,A,delta,36,25589,0
4096,2,AB,A,delta,37,27531,0
4096,2,AB,A,delta,38,26620,0
4096,2,AB,A,delta,39,31537,0
4096,2,AB,A,delta,40,25999,0
4096,2,AB,A,delta,41,33240,0
4096,2,AB,A,delta,42,31277,0
4096,2,AB,A,delta,43,29184,0
4096,2,AB,A,delta,44,30045,0
4096,2,AB,A,delta,45,26881,1
4096,2,AB,A,delta,46,25128,1
4096,2,AB,A,delta,47,44577,1
4096,2,AB,A,delta,48,33451,1
4096,2,AB,A,delta,49,34692,1
4096,2,AB,A,delta,50,33831,1
4096,2,AB,A,delta,51,34482,1
4096,2,AB,A,delta,52,29434,1
4096,2,AB,A,delta,53,34893,1
4096,2,AB,A,delta,54,43856,1
4096,2,AB,A,delta,55,24307,1
4096,2,AB,A,delta,56,24757,1
4096,2,AB,A,delta,57,25439,1
4096,2,AB,A,delta,58,24867,1
4096,2,AB,A,delta,59,32900,1
4096,2,AB,A,delta,60,26120,1
4096,2,AB,A,delta,61,47842,1
4096,2,AB,A,delta,62,27020,1
4096,2,AB,A,delta,63,25198,1
4096,2,AB,A,delta,64,24147,1
4096,2,AB,A,delta,65,32929,1
4096,2,AB,A,delta,66,24858,1
4096,2,AB,A,delta,67,25168,1
4096,2,AB,A,delta,68,26399,1
4096,2,AB,A,delta,69,26089,1
4096,2,AB,A,delta,70,26620,1
4096,2,AB,A,delta,71,32349,1
4096,2,AB,A,delta,72,23565,1
4096,2,AB,A,delta,73,25088,1
4096,2,AB,A,delta,74,24747,1
4096,2,AB,A,delta,75,25999,1
4096,2,AB,A,delta,76,24046,1
4096,2,AB,A,delta,77,32659,1
4096,2,AB,A,delta,78,24797,1
4096,2,AB,A,delta,79,24617,1
4096,2,AB,A,delta,80,25018,1
4096,2,AB,A,filter,0,348734,0
4096,2,AB,A,filter,1,374964,0
4096,2,AB,A,filter,2,396917,1
4096,2,AB,A,filter,3,379782,1
4096,2,AB,A,filter,4,346772,1
4096,2,AB,A,filter,5,389556,1
4096,2,AB,A,filter,6,369146,1
4096,2,AB,A,filter,7,352130,1
4096,2,AB,A,history,0,698221,1
4096,2,AB,A,history_point,0,248334,1
4096,2,AB,A,insert,0,878692,0
4096,2,AB,A,insert,1,941516,0
4096,2,AB,A,insert,2,827134,1
4096,2,AB,A,insert,3,866954,1
4096,2,AB,A,insert,4,1007065,1
4096,2,AB,A,insert,5,764480,1
4096,2,AB,A,insert,6,973764,1
4096,2,AB,A,insert,7,851040,1
4096,2,AB,A,inverse,0,926413,0
4096,2,AB,A,inverse,1,792592,0
4096,2,AB,A,inverse,2,922257,1
4096,2,AB,A,inverse,3,716098,1
4096,2,AB,A,inverse,4,908286,1
4096,2,AB,A,inverse,5,879052,1
4096,2,AB,A,inverse,6,767624,1
4096,2,AB,A,inverse,7,737269,1
4096,2,AB,A,mixed,0,1120395,0
4096,2,AB,A,mixed,1,770499,0
4096,2,AB,A,mixed,2,1726762,1
4096,2,AB,A,mixed,3,947024,1
4096,2,AB,A,mixed,4,943189,1
4096,2,AB,A,mixed,5,958187,1
4096,2,AB,A,mixed,6,912512,1
4096,2,AB,A,mixed,7,873434,1
4096,2,AB,A,point,0,24927,0
4096,2,AB,A,point,1,22493,0
4096,2,AB,A,point,2,24757,1
4096,2,AB,A,point,3,41973,1
4096,2,AB,A,point,4,22955,1
4096,2,AB,A,point,5,26780,1
4096,2,AB,A,point,6,21723,1
4096,2,AB,A,point,7,30366,1
4096,2,AB,A,redo,0,868426,0
4096,2,AB,A,redo,1,912723,0
4096,2,AB,A,redo,2,901255,1
4096,2,AB,A,redo,3,762407,1
4096,2,AB,A,redo,4,841391,1
4096,2,AB,A,redo,5,854986,1
4096,2,AB,A,redo,6,770679,1
4096,2,AB,A,redo,7,724170,1
4096,2,AB,A,reopen,0,28304793,1
4096,2,AB,A,retry,0,28984,0
4096,2,AB,A,retry,1,25519,0
4096,2,AB,A,retry,2,25147,1
4096,2,AB,A,retry,3,31117,1
4096,2,AB,A,retry,4,24607,1
4096,2,AB,A,retry,5,25127,1
4096,2,AB,A,retry,6,24958,1
4096,2,AB,A,retry,7,24036,1
4096,2,AB,A,seed,0,89246589,1
4096,2,AB,A,top,0,326711,0
4096,2,AB,A,top,1,335175,0
4096,2,AB,A,top,2,295134,1
4096,2,AB,A,top,3,331649,1
4096,2,AB,A,top,4,292690,1
4096,2,AB,A,top,5,307973,1
4096,2,AB,A,top,6,334153,1
4096,2,AB,A,top,7,347342,1
4096,2,AB,A,update,0,1148347,0
4096,2,AB,A,update,1,823098,0
4096,2,AB,A,update,2,883449,1
4096,2,AB,A,update,3,880895,1
4096,2,AB,A,update,4,793604,1
4096,2,AB,A,update,5,825462,1
4096,2,AB,A,update,6,900785,1
4096,2,AB,A,update,7,735827,1
4096,2,AB,A,watch_init,0,2146268,1
4096,2,AB,B,delete,0,542025,0
4096,2,AB,B,delete,1,741616,0
4096,2,AB,B,delete,2,870229,1
4096,2,AB,B,delete,3,505520,1
4096,2,AB,B,delete,4,1085492,1
4096,2,AB,B,delete,5,635836,1
4096,2,AB,B,delete,6,678541,1
4096,2,AB,B,delete,7,621114,1
4096,2,AB,B,delta,33,27912,0
4096,2,AB,B,delta,34,16065,0
4096,2,AB,B,delta,35,26870,0
4096,2,AB,B,delta,36,24117,0
4096,2,AB,B,delta,37,26460,0
4096,2,AB,B,delta,38,23856,0
4096,2,AB,B,delta,39,24808,0
4096,2,AB,B,delta,40,16004,0
4096,2,AB,B,delta,41,29885,0
4096,2,AB,B,delta,42,24317,0
4096,2,AB,B,delta,43,22894,0
4096,2,AB,B,delta,44,22383,0
4096,2,AB,B,delta,45,23195,1
4096,2,AB,B,delta,46,16044,1
4096,2,AB,B,delta,47,25449,1
4096,2,AB,B,delta,48,26450,1
4096,2,AB,B,delta,49,25729,1
4096,2,AB,B,delta,50,26290,1
4096,2,AB,B,delta,51,26499,1
4096,2,AB,B,delta,52,14392,1
4096,2,AB,B,delta,53,29024,1
4096,2,AB,B,delta,54,24046,1
4096,2,AB,B,delta,55,23325,1
4096,2,AB,B,delta,56,55653,1
4096,2,AB,B,delta,57,25408,1
4096,2,AB,B,delta,58,13860,1
4096,2,AB,B,delta,59,23987,1
4096,2,AB,B,delta,60,41492,1
4096,2,AB,B,delta,61,22544,1
4096,2,AB,B,delta,62,26960,1
4096,2,AB,B,delta,63,25368,1
4096,2,AB,B,delta,64,13871,1
4096,2,AB,B,delta,65,30346,1
4096,2,AB,B,delta,66,26009,1
4096,2,AB,B,delta,67,27652,1
4096,2,AB,B,delta,68,26199,1
4096,2,AB,B,delta,69,26300,1
4096,2,AB,B,delta,70,14592,1
4096,2,AB,B,delta,71,27702,1
4096,2,AB,B,delta,72,26970,1
4096,2,AB,B,delta,73,21893,1
4096,2,AB,B,delta,74,23866,1
4096,2,AB,B,delta,75,26059,1
4096,2,AB,B,delta,76,25098,1
4096,2,AB,B,delta,77,23645,1
4096,2,AB,B,delta,78,23525,1
4096,2,AB,B,delta,79,23275,1
4096,2,AB,B,delta,80,23636,1
4096,2,AB,B,filter,0,141362,0
4096,2,AB,B,filter,1,133811,0
4096,2,AB,B,filter,2,138618,1
4096,2,AB,B,filter,3,136786,1
4096,2,AB,B,filter,4,142024,1
4096,2,AB,B,filter,5,137036,1
4096,2,AB,B,filter,6,141172,1
4096,2,AB,B,filter,7,141703,1
4096,2,AB,B,history,0,810950,1
4096,2,AB,B,history_point,0,13631,1
4096,2,AB,B,insert,0,685942,0
4096,2,AB,B,insert,1,550628,0
4096,2,AB,B,insert,2,520293,1
4096,2,AB,B,insert,3,1106224,1
4096,2,AB,B,insert,4,718911,1
4096,2,AB,B,insert,5,638691,1
4096,2,AB,B,insert,6,797720,1
4096,2,AB,B,insert,7,578690,1
4096,2,AB,B,inverse,0,546302,0
4096,2,AB,B,inverse,1,496536,0
4096,2,AB,B,inverse,2,610047,1
4096,2,AB,B,inverse,3,619953,1
4096,2,AB,B,inverse,4,732361,1
4096,2,AB,B,inverse,5,674765,1
4096,2,AB,B,inverse,6,499101,1
4096,2,AB,B,inverse,7,519020,1
4096,2,AB,B,mixed,0,579371,0
4096,2,AB,B,mixed,1,613508,0
4096,2,AB,B,mixed,2,518139,1
4096,2,AB,B,mixed,3,651305,1
4096,2,AB,B,mixed,4,555386,1
4096,2,AB,B,mixed,5,754050,1
4096,2,AB,B,mixed,6,648085,1
4096,2,AB,B,mixed,7,553182,1
4096,2,AB,B,point,0,12198,0
4096,2,AB,B,point,1,5198,0
4096,2,AB,B,point,2,5368,1
4096,2,AB,B,point,3,5438,1
4096,2,AB,B,point,4,6039,1
4096,2,AB,B,point,5,6319,1
4096,2,AB,B,point,6,5758,1
4096,2,AB,B,point,7,5338,1
4096,2,AB,B,redo,0,736658,0
4096,2,AB,B,redo,1,523667,0
4096,2,AB,B,redo,2,737990,1
4096,2,AB,B,redo,3,489035,1
4096,2,AB,B,redo,4,939138,1
4096,2,AB,B,redo,5,1293014,1
4096,2,AB,B,redo,6,625611,1
4096,2,AB,B,redo,7,511460,1
4096,2,AB,B,reopen,0,1169970,1
4096,2,AB,B,retry,0,21322,0
4096,2,AB,B,retry,1,33260,0
4096,2,AB,B,retry,2,20050,1
4096,2,AB,B,retry,3,19199,1
4096,2,AB,B,retry,4,17386,1
4096,2,AB,B,retry,5,17085,1
4096,2,AB,B,retry,6,17556,1
4096,2,AB,B,retry,7,30766,1
4096,2,AB,B,seed,0,45630694,1
4096,2,AB,B,top,0,347062,0
4096,2,AB,B,top,1,319411,0
4096,2,AB,B,top,2,345960,1
4096,2,AB,B,top,3,324919,1
4096,2,AB,B,top,4,329736,1
4096,2,AB,B,top,5,373722,1
4096,2,AB,B,top,6,333732,1
4096,2,AB,B,top,7,413332,1
4096,2,AB,B,update,0,503668,0
4096,2,AB,B,update,1,483187,0
4096,2,AB,B,update,2,666963,1
4096,2,AB,B,update,3,804911,1
4096,2,AB,B,update,4,967835,1
4096,2,AB,B,update,5,603488,1
4096,2,AB,B,update,6,514734,1
4096,2,AB,B,update,7,598760,1
4096,2,AB,B,watch_init,0,430588,1
4096,3,BA,B,delete,0,529326,0
4096,3,BA,B,delete,1,631760,0
4096,3,BA,B,delete,2,686463,1
4096,3,BA,B,delete,3,658300,1
4096,3,BA,B,delete,4,798792,1
4096,3,BA,B,delete,5,538450,1
4096,3,BA,B,delete,6,574674,1
4096,3,BA,B,delete,7,520312,1
4096,3,BA,B,delta,33,26800,0
4096,3,BA,B,delta,34,14452,0
4096,3,BA,B,delta,35,25008,0
4096,3,BA,B,delta,36,22564,0
4096,3,BA,B,delta,37,25178,0
4096,3,BA,B,delta,38,23084,0
4096,3,BA,B,delta,39,28282,0
4096,3,BA,B,delta,40,15173,0
4096,3,BA,B,delta,41,27982,0
4096,3,BA,B,delta,42,25138,0
4096,3,BA,B,delta,43,100150,0
4096,3,BA,B,delta,44,25889,0
4096,3,BA,B,delta,45,24727,1
4096,3,BA,B,delta,46,14001,1
4096,3,BA,B,delta,47,49124,1
4096,3,BA,B,delta,48,24797,1
4096,3,BA,B,delta,49,24737,1
4096,3,BA,B,delta,50,24627,1
4096,3,BA,B,delta,51,24888,1
4096,3,BA,B,delta,52,15423,1
4096,3,BA,B,delta,53,27151,1
4096,3,BA,B,delta,54,25228,1
4096,3,BA,B,delta,55,24246,1
4096,3,BA,B,delta,56,24497,1
4096,3,BA,B,delta,57,24607,1
4096,3,BA,B,delta,58,13891,1
4096,3,BA,B,delta,59,30806,1
4096,3,BA,B,delta,60,27101,1
4096,3,BA,B,delta,61,25148,1
4096,3,BA,B,delta,62,26309,1
4096,3,BA,B,delta,63,27461,1
4096,3,BA,B,delta,64,13640,1
4096,3,BA,B,delta,65,26590,1
4096,3,BA,B,delta,66,24567,1
4096,3,BA,B,delta,67,26500,1
4096,3,BA,B,delta,68,25228,1
4096,3,BA,B,delta,69,24166,1
4096,3,BA,B,delta,70,14051,1
4096,3,BA,B,delta,71,27140,1
4096,3,BA,B,delta,72,22974,1
4096,3,BA,B,delta,73,21652,1
4096,3,BA,B,delta,74,23034,1
4096,3,BA,B,delta,75,26129,1
4096,3,BA,B,delta,76,13591,1
4096,3,BA,B,delta,77,23175,1
4096,3,BA,B,delta,78,22034,1
4096,3,BA,B,delta,79,20871,1
4096,3,BA,B,delta,80,22955,1
4096,3,BA,B,filter,0,138137,0
4096,3,BA,B,filter,1,166781,0
4096,3,BA,B,filter,2,137387,1
4096,3,BA,B,filter,3,167783,1
4096,3,BA,B,filter,4,150136,1
4096,3,BA,B,filter,5,136715,1
4096,3,BA,B,filter,6,171679,1
4096,3,BA,B,filter,7,134552,1
4096,3,BA,B,history,0,782137,1
4096,3,BA,B,history_point,0,13471,1
4096,3,BA,B,insert,0,612672,0
4096,3,BA,B,insert,1,641110,0
4096,3,BA,B,insert,2,588915,1
4096,3,BA,B,insert,3,616327,1
4096,3,BA,B,insert,4,583628,1
4096,3,BA,B,insert,5,553883,1
4096,3,BA,B,insert,6,667163,1
4096,3,BA,B,insert,7,766383,1
4096,3,BA,B,inverse,0,692412,0
4096,3,BA,B,inverse,1,624589,0
4096,3,BA,B,inverse,2,609036,1
4096,3,BA,B,inverse,3,536317,1
4096,3,BA,B,inverse,4,506001,1
4096,3,BA,B,inverse,5,649638,1
4096,3,BA,B,inverse,6,572321,1
4096,3,BA,B,inverse,7,414924,1
4096,3,BA,B,mixed,0,479020,0
4096,3,BA,B,mixed,1,714294,0
4096,3,BA,B,mixed,2,563938,1
4096,3,BA,B,mixed,3,631801,1
4096,3,BA,B,mixed,4,691209,1
4096,3,BA,B,mixed,5,555345,1
4096,3,BA,B,mixed,6,823749,1
4096,3,BA,B,mixed,7,457568,1
4096,3,BA,B,point,0,9314,0
4096,3,BA,B,point,1,5308,0
4096,3,BA,B,point,2,5599,1
4096,3,BA,B,point,3,5008,1
4096,3,BA,B,point,4,5107,1
4096,3,BA,B,point,5,5488,1
4096,3,BA,B,point,6,5328,1
4096,3,BA,B,point,7,4917,1
4096,3,BA,B,redo,0,465710,0
4096,3,BA,B,redo,1,750880,0
4096,3,BA,B,redo,2,493422,1
4096,3,BA,B,redo,3,652081,1
4096,3,BA,B,redo,4,606062,1
4096,3,BA,B,redo,5,574354,1
4096,3,BA,B,redo,6,595175,1
4096,3,BA,B,redo,7,509276,1
4096,3,BA,B,reopen,0,1185603,1
4096,3,BA,B,retry,0,16785,0
4096,3,BA,B,retry,1,18117,0
4096,3,BA,B,retry,2,17676,1
4096,3,BA,B,retry,3,19019,1
4096,3,BA,B,retry,4,20451,1
4096,3,BA,B,retry,5,18387,1
4096,3,BA,B,retry,6,15964,1
4096,3,BA,B,retry,7,16485,1
4096,3,BA,B,seed,0,50615042,1
4096,3,BA,B,top,0,377037,0
4096,3,BA,B,top,1,329736,0
4096,3,BA,B,top,2,359230,1
4096,3,BA,B,top,3,328685,1
4096,3,BA,B,top,4,324538,1
4096,3,BA,B,top,5,363657,1
4096,3,BA,B,top,6,327001,1
4096,3,BA,B,top,7,340622,1
4096,3,BA,B,update,0,623117,0
4096,3,BA,B,update,1,585311,0
4096,3,BA,B,update,2,595806,1
4096,3,BA,B,update,3,661746,1
4096,3,BA,B,update,4,509446,1
4096,3,BA,B,update,5,629707,1
4096,3,BA,B,update,6,477638,1
4096,3,BA,B,update,7,525080,1
4096,3,BA,B,watch_init,0,412180,1
4096,3,BA,A,delete,0,5964211,0
4096,3,BA,A,delete,1,6381878,0
4096,3,BA,A,delete,2,1356831,1
4096,3,BA,A,delete,3,1017240,1
4096,3,BA,A,delete,4,1055658,1
4096,3,BA,A,delete,5,1021947,1
4096,3,BA,A,delete,6,824941,1
4096,3,BA,A,delete,7,1154396,1
4096,3,BA,A,delta,33,1981901,0
4096,3,BA,A,delta,34,383286,0
4096,3,BA,A,delta,35,821857,0
4096,3,BA,A,delta,36,538089,0
4096,3,BA,A,delta,37,449376,0
4096,3,BA,A,delta,38,545230,0
4096,3,BA,A,delta,39,845241,0
4096,3,BA,A,delta,40,1393456,0
4096,3,BA,A,delta,41,802237,0
4096,3,BA,A,delta,42,12864961,0
4096,3,BA,A,delta,43,6013145,0
4096,3,BA,A,delta,44,1324573,0
4096,3,BA,A,delta,45,20751062,1
4096,3,BA,A,delta,46,1285374,1
4096,3,BA,A,delta,47,271298,1
4096,3,BA,A,delta,48,38267,1
4096,3,BA,A,delta,49,39469,1
4096,3,BA,A,delta,50,36686,1
4096,3,BA,A,delta,51,38458,1
4096,3,BA,A,delta,52,123586,1
4096,3,BA,A,delta,53,46891,1
4096,3,BA,A,delta,54,31798,1
4096,3,BA,A,delta,55,32629,1
4096,3,BA,A,delta,56,34372,1
4096,3,BA,A,delta,57,33380,1
4096,3,BA,A,delta,58,58839,1
4096,3,BA,A,delta,59,44637,1
4096,3,BA,A,delta,60,31918,1
4096,3,BA,A,delta,61,32448,1
4096,3,BA,A,delta,62,32259,1
4096,3,BA,A,delta,63,32208,1
4096,3,BA,A,delta,64,228634,1
4096,3,BA,A,delta,65,41383,1
4096,3,BA,A,delta,66,29274,1
4096,3,BA,A,delta,67,29604,1
4096,3,BA,A,delta,68,31988,1
4096,3,BA,A,delta,69,31047,1
4096,3,BA,A,delta,70,322324,1
4096,3,BA,A,delta,71,40781,1
4096,3,BA,A,delta,72,29194,1
4096,3,BA,A,delta,73,31918,1
4096,3,BA,A,delta,74,31577,1
4096,3,BA,A,delta,75,25989,1
4096,3,BA,A,delta,76,25318,1
4096,3,BA,A,delta,77,31738,1
4096,3,BA,A,delta,78,25899,1
4096,3,BA,A,delta,79,24046,1
4096,3,BA,A,delta,80,25028,1
4096,3,BA,A,filter,0,3156538,0
4096,3,BA,A,filter,1,3727366,0
4096,3,BA,A,filter,2,7208333,1
4096,3,BA,A,filter,3,4097333,1
4096,3,BA,A,filter,4,523498,1
4096,3,BA,A,filter,5,512210,1
4096,3,BA,A,filter,6,504378,1
4096,3,BA,A,filter,7,416497,1
4096,3,BA,A,history,0,917270,1
4096,3,BA,A,history_point,0,1748140,1
4096,3,BA,A,insert,0,14174621,0
4096,3,BA,A,insert,1,9130865,0
4096,3,BA,A,insert,2,20128846,1
4096,3,BA,A,insert,3,1305063,1
4096,3,BA,A,insert,4,1089549,1
4096,3,BA,A,insert,5,1404853,1
4096,3,BA,A,insert,6,1230110,1
4096,3,BA,A,insert,7,1362800,1
4096,3,BA,A,inverse,0,8398452,0
4096,3,BA,A,inverse,1,131138995,0
4096,3,BA,A,inverse,2,3791193,1
4096,3,BA,A,inverse,3,912572,1
4096,3,BA,A,inverse,4,1073435,1
4096,3,BA,A,inverse,5,1003549,1
4096,3,BA,A,inverse,6,1042038,1
4096,3,BA,A,inverse,7,930850,1
4096,3,BA,A,mixed,0,9633200,0
4096,3,BA,A,mixed,1,9811678,0
4096,3,BA,A,mixed,2,12574174,1
4096,3,BA,A,mixed,3,1258022,1
4096,3,BA,A,mixed,4,2863888,1
4096,3,BA,A,mixed,5,1355960,1
4096,3,BA,A,mixed,6,1608399,1
4096,3,BA,A,mixed,7,1332253,1
4096,3,BA,A,point,0,998422,0
4096,3,BA,A,point,1,466451,0
4096,3,BA,A,point,2,1315428,1
4096,3,BA,A,point,3,322204,1
4096,3,BA,A,point,4,74883,1
4096,3,BA,A,point,5,227802,1
4096,3,BA,A,point,6,33881,1
4096,3,BA,A,point,7,32208,1
4096,3,BA,A,redo,0,4421390,0
4096,3,BA,A,redo,1,18493527,0
4096,3,BA,A,redo,2,1518614,1
4096,3,BA,A,redo,3,1011061,1
4096,3,BA,A,redo,4,1124782,1
4096,3,BA,A,redo,5,1057621,1
4096,3,BA,A,redo,6,983429,1
4096,3,BA,A,redo,7,1098913,1
4096,3,BA,A,reopen,0,35394788,1
4096,3,BA,A,retry,0,553953,0
4096,3,BA,A,retry,1,875637,0
4096,3,BA,A,retry,2,1162959,1
4096,3,BA,A,retry,3,33550,1
4096,3,BA,A,retry,4,34812,1
4096,3,BA,A,retry,5,33170,1
4096,3,BA,A,retry,6,33831,1
4096,3,BA,A,retry,7,26009,1
4096,3,BA,A,seed,0,252709058,1
4096,3,BA,A,top,0,1610632,0
4096,3,BA,A,top,1,866734,0
4096,3,BA,A,top,2,1897564,1
4096,3,BA,A,top,3,592030,1
4096,3,BA,A,top,4,354743,1
4096,3,BA,A,top,5,328735,1
4096,3,BA,A,top,6,355284,1
4096,3,BA,A,top,7,330617,1
4096,3,BA,A,update,0,8893398,0
4096,3,BA,A,update,1,9786991,0
4096,3,BA,A,update,2,75214854,1
4096,3,BA,A,update,3,1390261,1
4096,3,BA,A,update,4,1277822,1
4096,3,BA,A,update,5,1121226,1
4096,3,BA,A,update,6,2805680,1
4096,3,BA,A,update,7,1130300,1
4096,3,BA,A,watch_init,0,18361429,1
```
### c1710-sqlite/gamma
```csv
run,op,cycle,ns
n4096-p0-cfmd,seed,-1,68038314
n4096-p0-cfmd,join,0,4132066
n4096-p0-cfmd,anti,0,1628139
n4096-p0-cfmd,mixed,0,1130621
n4096-p0-cfmd,join,1,3352212
n4096-p0-cfmd,anti,1,1686838
n4096-p0-cfmd,mixed,1,1316361
n4096-p0-cfmd,join,2,3328907
n4096-p0-cfmd,anti,2,1537192
n4096-p0-cfmd,mixed,2,969298
n4096-p0-cfmd,join,3,3411541
n4096-p0-cfmd,anti,3,1625175
n4096-p0-cfmd,mixed,3,1024511
n4096-p0-cfmd,join,4,3336168
n4096-p0-cfmd,anti,4,1530252
n4096-p0-cfmd,mixed,4,1007526
n4096-p0-cfmd,join,5,3203278
n4096-p0-cfmd,anti,5,1532114
n4096-p0-cfmd,mixed,5,1250691
n4096-p0-cfmd,join,6,3325642
n4096-p0-cfmd,anti,6,1734369
n4096-p0-cfmd,mixed,6,1070054
n4096-p0-cfmd,join,7,3403419
n4096-p0-cfmd,anti,7,1567327
n4096-p0-cfmd,mixed,7,973524
n4096-p0-cfmd,reopen,-1,22256536
n4096-p0-cfmd,left,-1,584559
n4096-p0-cfmd,right,-1,542466
n4096-p0-cfmd,final_join,-1,3354065
n4096-p0-cfmd,final_anti,-1,1666827
n4096-p0-cfmd,history_admit,-1,250607
n4096-p0-cfmd,history_left,-1,668756
n4096-p0-cfmd,history_right,-1,261152
n4096-p0-cfmd,history_join,-1,3746856
n4096-p0-cfmd,history_anti,-1,1902852
n4096-p0-cfmd,receipts,-1,44838
n4096-p0-sqlite,seed,-1,59856423
n4096-p0-sqlite,join,0,2352167
n4096-p0-sqlite,anti,0,1386966
n4096-p0-sqlite,mixed,0,1013359
n4096-p0-sqlite,join,1,2214219
n4096-p0-sqlite,anti,1,1155638
n4096-p0-sqlite,mixed,1,715926
n4096-p0-sqlite,join,2,2048489
n4096-p0-sqlite,anti,2,1170840
n4096-p0-sqlite,mixed,2,696557
n4096-p0-sqlite,join,3,2126818
n4096-p0-sqlite,anti,3,1171922
n4096-p0-sqlite,mixed,3,726602
n4096-p0-sqlite,join,4,2186136
n4096-p0-sqlite,anti,4,1158892
n4096-p0-sqlite,mixed,4,1089738
n4096-p0-sqlite,join,5,2018465
n4096-p0-sqlite,anti,5,1152683
n4096-p0-sqlite,mixed,5,748104
n4096-p0-sqlite,join,6,2023101
n4096-p0-sqlite,anti,6,1159043
n4096-p0-sqlite,mixed,6,718400
n4096-p0-sqlite,join,7,2034589
n4096-p0-sqlite,anti,7,1130370
n4096-p0-sqlite,mixed,7,693733
n4096-p0-sqlite,reopen,-1,1309830
n4096-p0-sqlite,left,-1,599872
n4096-p0-sqlite,right,-1,186911
n4096-p0-sqlite,final_join,-1,2148610
n4096-p0-sqlite,final_anti,-1,1162227
n4096-p0-sqlite,history_admit,-1,3588475
n4096-p0-sqlite,history_left,-1,935897
n4096-p0-sqlite,history_right,-1,319681
n4096-p0-sqlite,history_join,-1,2042480
n4096-p0-sqlite,history_anti,-1,1148266
n4096-p0-sqlite,receipts,-1,19409
n4096-p1-cfmd,seed,-1,52589087
n4096-p1-cfmd,join,0,4182509
n4096-p1-cfmd,anti,0,1609800
n4096-p1-cfmd,mixed,0,1181987
n4096-p1-cfmd,join,1,3398910
n4096-p1-cfmd,anti,1,1720637
n4096-p1-cfmd,mixed,1,1249499
n4096-p1-cfmd,join,2,3339341
n4096-p1-cfmd,anti,2,1673696
n4096-p1-cfmd,mixed,2,957149
n4096-p1-cfmd,join,3,3311399
n4096-p1-cfmd,anti,3,1610371
n4096-p1-cfmd,mixed,3,1062638
n4096-p1-cfmd,join,4,3279480
n4096-p1-cfmd,anti,4,1599935
n4096-p1-cfmd,mixed,4,942136
n4096-p1-cfmd,join,5,3410698
n4096-p1-cfmd,anti,5,1551633
n4096-p1-cfmd,mixed,5,975627
n4096-p1-cfmd,join,6,3271879
n4096-p1-cfmd,anti,6,1561688
n4096-p1-cfmd,mixed,6,1039273
n4096-p1-cfmd,join,7,3370798
n4096-p1-cfmd,anti,7,1608608
n4096-p1-cfmd,mixed,7,1177360
n4096-p1-cfmd,reopen,-1,21706175
n4096-p1-cfmd,left,-1,593653
n4096-p1-cfmd,right,-1,227873
n4096-p1-cfmd,final_join,-1,3397388
n4096-p1-cfmd,final_anti,-1,1545243
n4096-p1-cfmd,history_admit,-1,120191
n4096-p1-cfmd,history_left,-1,622186
n4096-p1-cfmd,history_right,-1,259461
n4096-p1-cfmd,history_join,-1,3447794
n4096-p1-cfmd,history_anti,-1,1606606
n4096-p1-cfmd,receipts,-1,30346
n4096-p1-sqlite,seed,-1,59082104
n4096-p1-sqlite,join,0,2440168
n4096-p1-sqlite,anti,0,1181947
n4096-p1-sqlite,mixed,0,825682
n4096-p1-sqlite,join,1,2178455
n4096-p1-sqlite,anti,1,1252524
n4096-p1-sqlite,mixed,1,779502
n4096-p1-sqlite,join,2,2111344
n4096-p1-sqlite,anti,2,1173114
n4096-p1-sqlite,mixed,2,727534
n4096-p1-sqlite,join,3,2199527
n4096-p1-sqlite,anti,3,1200255
n4096-p1-sqlite,mixed,3,746132
n4096-p1-sqlite,join,4,2045606
n4096-p1-sqlite,anti,4,1177029
n4096-p1-sqlite,mixed,4,722226
n4096-p1-sqlite,join,5,2041960
n4096-p1-sqlite,anti,5,1169518
n4096-p1-sqlite,mixed,5,771780
n4096-p1-sqlite,join,6,2086216
n4096-p1-sqlite,anti,6,1180305
n4096-p1-sqlite,mixed,6,865571
n4096-p1-sqlite,join,7,2147088
n4096-p1-sqlite,anti,7,1184982
n4096-p1-sqlite,mixed,7,801776
n4096-p1-sqlite,reopen,-1,1261837
n4096-p1-sqlite,left,-1,513812
n4096-p1-sqlite,right,-1,175785
n4096-p1-sqlite,final_join,-1,2123974
n4096-p1-sqlite,final_anti,-1,1192983
n4096-p1-sqlite,history_admit,-1,3583177
n4096-p1-sqlite,history_left,-1,992162
n4096-p1-sqlite,history_right,-1,297266
n4096-p1-sqlite,history_join,-1,2178946
n4096-p1-sqlite,history_anti,-1,1156529
n4096-p1-sqlite,receipts,-1,18167
n4096-p2-cfmd,seed,-1,53936378
n4096-p2-cfmd,join,0,4653837
n4096-p2-cfmd,anti,0,2114449
n4096-p2-cfmd,mixed,0,1128137
n4096-p2-cfmd,join,1,3846733
n4096-p2-cfmd,anti,1,1833567
n4096-p2-cfmd,mixed,1,1129678
n4096-p2-cfmd,join,2,4613616
n4096-p2-cfmd,anti,2,3702266
n4096-p2-cfmd,mixed,2,1292954
n4096-p2-cfmd,join,3,3716057
n4096-p2-cfmd,anti,3,2023272
n4096-p2-cfmd,mixed,3,1205322
n4096-p2-cfmd,join,4,4132533
n4096-p2-cfmd,anti,4,1739205
n4096-p2-cfmd,mixed,4,1066603
n4096-p2-cfmd,join,5,3964231
n4096-p2-cfmd,anti,5,2119847
n4096-p2-cfmd,mixed,5,1193835
n4096-p2-cfmd,join,6,3830229
n4096-p2-cfmd,anti,6,1775780
n4096-p2-cfmd,mixed,6,1361868
n4096-p2-cfmd,join,7,5207890
n4096-p2-cfmd,anti,7,1792395
n4096-p2-cfmd,mixed,7,1112482
n4096-p2-cfmd,reopen,-1,22602653
n4096-p2-cfmd,left,-1,635245
n4096-p2-cfmd,right,-1,221232
n4096-p2-cfmd,final_join,-1,3599732
n4096-p2-cfmd,final_anti,-1,1565985
n4096-p2-cfmd,history_admit,-1,122414
n4096-p2-cfmd,history_left,-1,697990
n4096-p2-cfmd,history_right,-1,246361
n4096-p2-cfmd,history_join,-1,3750989
n4096-p2-cfmd,history_anti,-1,1901328
n4096-p2-cfmd,receipts,-1,37356
n4096-p2-sqlite,seed,-1,62281640
n4096-p2-sqlite,join,0,3570108
n4096-p2-sqlite,anti,0,1369850
n4096-p2-sqlite,mixed,0,873253
n4096-p2-sqlite,join,1,2620260
n4096-p2-sqlite,anti,1,1386475
n4096-p2-sqlite,mixed,1,699832
n4096-p2-sqlite,join,2,2132115
n4096-p2-sqlite,anti,2,1295628
n4096-p2-sqlite,mixed,2,888436
n4096-p2-sqlite,join,3,2112436
n4096-p2-sqlite,anti,3,1225593
n4096-p2-sqlite,mixed,3,706512
n4096-p2-sqlite,join,4,2178726
n4096-p2-sqlite,anti,4,1239463
n4096-p2-sqlite,mixed,4,905482
n4096-p2-sqlite,join,5,2042420
n4096-p2-sqlite,anti,5,1157580
n4096-p2-sqlite,mixed,5,784068
n4096-p2-sqlite,join,6,2014759
n4096-p2-sqlite,anti,6,1451272
n4096-p2-sqlite,mixed,6,748366
n4096-p2-sqlite,join,7,2452096
n4096-p2-sqlite,anti,7,1305093
n4096-p2-sqlite,mixed,7,824429
n4096-p2-sqlite,reopen,-1,1269929
n4096-p2-sqlite,left,-1,495134
n4096-p2-sqlite,right,-1,176555
n4096-p2-sqlite,final_join,-1,2125055
n4096-p2-sqlite,final_anti,-1,1128517
n4096-p2-sqlite,history_admit,-1,3747574
n4096-p2-sqlite,history_left,-1,1008136
n4096-p2-sqlite,history_right,-1,298799
n4096-p2-sqlite,history_join,-1,2250574
n4096-p2-sqlite,history_anti,-1,1284301
n4096-p2-sqlite,receipts,-1,22755
n4096-p3-cfmd,seed,-1,57148607
n4096-p3-cfmd,join,0,7462490
n4096-p3-cfmd,anti,0,1667917
n4096-p3-cfmd,mixed,0,1372714
n4096-p3-cfmd,join,1,3398740
n4096-p3-cfmd,anti,1,1669229
n4096-p3-cfmd,mixed,1,1033293
n4096-p3-cfmd,join,2,3311429
n4096-p3-cfmd,anti,2,1580156
n4096-p3-cfmd,mixed,2,1137560
n4096-p3-cfmd,join,3,3408364
n4096-p3-cfmd,anti,3,5827401
n4096-p3-cfmd,mixed,3,1388678
n4096-p3-cfmd,join,4,3416877
n4096-p3-cfmd,anti,4,1642760
n4096-p3-cfmd,mixed,4,1436489
n4096-p3-cfmd,join,5,3600955
n4096-p3-cfmd,anti,5,1588649
n4096-p3-cfmd,mixed,5,1342132
n4096-p3-cfmd,join,6,3705581
n4096-p3-cfmd,anti,6,1587417
n4096-p3-cfmd,mixed,6,1318152
n4096-p3-cfmd,join,7,4382660
n4096-p3-cfmd,anti,7,1593386
n4096-p3-cfmd,mixed,7,1376430
n4096-p3-cfmd,reopen,-1,23376636
n4096-p3-cfmd,left,-1,634054
n4096-p3-cfmd,right,-1,243747
n4096-p3-cfmd,final_join,-1,3793814
n4096-p3-cfmd,final_anti,-1,1677111
n4096-p3-cfmd,history_admit,-1,150617
n4096-p3-cfmd,history_left,-1,720914
n4096-p3-cfmd,history_right,-1,298239
n4096-p3-cfmd,history_join,-1,4140755
n4096-p3-cfmd,history_anti,-1,1858454
n4096-p3-cfmd,receipts,-1,45609
n4096-p3-sqlite,seed,-1,153220259
n4096-p3-sqlite,join,0,11117966
n4096-p3-sqlite,anti,0,1539295
n4096-p3-sqlite,mixed,0,1394537
n4096-p3-sqlite,join,1,2810566
n4096-p3-sqlite,anti,1,6381584
n4096-p3-sqlite,mixed,1,7443622
n4096-p3-sqlite,join,2,9586082
n4096-p3-sqlite,anti,2,5372228
n4096-p3-sqlite,mixed,2,5938318
n4096-p3-sqlite,join,3,8001750
n4096-p3-sqlite,anti,3,1336589
n4096-p3-sqlite,mixed,3,1891433
n4096-p3-sqlite,join,4,2345927
n4096-p3-sqlite,anti,4,1226595
n4096-p3-sqlite,mixed,4,1617462
n4096-p3-sqlite,join,5,2426818
n4096-p3-sqlite,anti,5,1443560
n4096-p3-sqlite,mixed,5,1420506
n4096-p3-sqlite,join,6,2707751
n4096-p3-sqlite,anti,6,1396159
n4096-p3-sqlite,mixed,6,1261447
n4096-p3-sqlite,join,7,2648863
n4096-p3-sqlite,anti,7,1451142
n4096-p3-sqlite,mixed,7,1239083
n4096-p3-sqlite,reopen,-1,28157105
n4096-p3-sqlite,left,-1,691620
n4096-p3-sqlite,right,-1,240371
n4096-p3-sqlite,final_join,-1,3054152
n4096-p3-sqlite,final_anti,-1,1527276
n4096-p3-sqlite,history_admit,-1,4087676
n4096-p3-sqlite,history_left,-1,4721238
n4096-p3-sqlite,history_right,-1,313912
n4096-p3-sqlite,history_join,-1,2774091
n4096-p3-sqlite,history_anti,-1,1266805
n4096-p3-sqlite,receipts,-1,35574
```
### c1710-previous/scalar, SHA256 a621948739a240825e8c48da4ba5da92068a1d13a8cdf16ce386262433a947d4
```csv
n,pair,order,engine,op,cycle,ns,included
4096,0,AB,A,delete,0,897580,0
4096,0,AB,A,delete,1,915117,0
4096,0,AB,A,delete,2,900565,1
4096,0,AB,A,delete,3,1357362,1
4096,0,AB,A,delete,4,1013691,1
4096,0,AB,A,delete,5,884221,1
4096,0,AB,A,delete,6,632652,1
4096,0,AB,A,delete,7,850640,1
4096,0,AB,A,delta,33,214112,0
4096,0,AB,A,delta,34,24457,0
4096,0,AB,A,delta,35,35123,0
4096,0,AB,A,delta,36,28243,0
4096,0,AB,A,delta,37,27151,0
4096,0,AB,A,delta,38,26891,0
4096,0,AB,A,delta,39,26600,0
4096,0,AB,A,delta,40,27692,0
4096,0,AB,A,delta,41,33771,0
4096,0,AB,A,delta,42,27071,0
4096,0,AB,A,delta,43,26119,0
4096,0,AB,A,delta,44,26139,0
4096,0,AB,A,delta,45,25879,1
4096,0,AB,A,delta,46,25398,1
4096,0,AB,A,delta,47,61473,1
4096,0,AB,A,delta,48,51247,1
4096,0,AB,A,delta,49,26410,1
4096,0,AB,A,delta,50,28002,1
4096,0,AB,A,delta,51,31718,1
4096,0,AB,A,delta,52,26310,1
4096,0,AB,A,delta,53,34392,1
4096,0,AB,A,delta,54,42093,1
4096,0,AB,A,delta,55,26069,1
4096,0,AB,A,delta,56,26880,1
4096,0,AB,A,delta,57,29454,1
4096,0,AB,A,delta,58,25468,1
4096,0,AB,A,delta,59,32980,1
4096,0,AB,A,delta,60,30776,1
4096,0,AB,A,delta,61,25999,1
4096,0,AB,A,delta,62,25608,1
4096,0,AB,A,delta,63,25238,1
4096,0,AB,A,delta,64,25508,1
4096,0,AB,A,delta,65,59029,1
4096,0,AB,A,delta,66,25909,1
4096,0,AB,A,delta,67,26069,1
4096,0,AB,A,delta,68,26340,1
4096,0,AB,A,delta,69,26270,1
4096,0,AB,A,delta,70,29164,1
4096,0,AB,A,delta,71,33030,1
4096,0,AB,A,delta,72,102794,1
4096,0,AB,A,delta,73,50176,1
4096,0,AB,A,delta,74,27392,1
4096,0,AB,A,delta,75,26620,1
4096,0,AB,A,delta,76,25398,1
4096,0,AB,A,delta,77,54862,1
4096,0,AB,A,delta,78,24687,1
4096,0,AB,A,delta,79,29214,1
4096,0,AB,A,delta,80,28743,1
4096,0,AB,A,filter,0,641435,0
4096,0,AB,A,filter,1,382386,0
4096,0,AB,A,filter,2,365600,1
4096,0,AB,A,filter,3,388014,1
4096,0,AB,A,filter,4,392951,1
4096,0,AB,A,filter,5,364989,1
4096,0,AB,A,filter,6,376126,1
4096,0,AB,A,filter,7,368385,1
4096,0,AB,A,history,0,809307,1
4096,0,AB,A,history_point,0,309986,1
4096,0,AB,A,insert,0,1305284,0
4096,0,AB,A,insert,1,872323,0
4096,0,AB,A,insert,2,853213,1
4096,0,AB,A,insert,3,911642,1
4096,0,AB,A,insert,4,1088147,1
4096,0,AB,A,insert,5,831351,1
4096,0,AB,A,insert,6,958121,1
4096,0,AB,A,insert,7,923750,1
4096,0,AB,A,inverse,0,969970,0
4096,0,AB,A,inverse,1,892754,0
4096,0,AB,A,inverse,2,888538,1
4096,0,AB,A,inverse,3,870249,1
4096,0,AB,A,inverse,4,1040656,1
4096,0,AB,A,inverse,5,1149951,1
4096,0,AB,A,inverse,6,880164,1
4096,0,AB,A,inverse,7,974862,1
4096,0,AB,A,mixed,0,1121748,0
4096,0,AB,A,mixed,1,910099,0
4096,0,AB,A,mixed,2,1016850,1
4096,0,AB,A,mixed,3,940495,1
4096,0,AB,A,mixed,4,1001076,1
4096,0,AB,A,mixed,5,1044262,1
4096,0,AB,A,mixed,6,1075027,1
4096,0,AB,A,mixed,7,1047146,1
4096,0,AB,A,point,0,27932,0
4096,0,AB,A,point,1,23175,0
4096,0,AB,A,point,2,26591,1
4096,0,AB,A,point,3,28463,1
4096,0,AB,A,point,4,33330,1
4096,0,AB,A,point,5,27751,1
4096,0,AB,A,point,6,27571,1
4096,0,AB,A,point,7,105028,1
4096,0,AB,A,redo,0,951442,0
4096,0,AB,A,redo,1,884551,0
4096,0,AB,A,redo,2,1386407,1
4096,0,AB,A,redo,3,931632,1
4096,0,AB,A,redo,4,898081,1
4096,0,AB,A,redo,5,1043460,1
4096,0,AB,A,redo,6,993695,1
4096,0,AB,A,redo,7,898352,1
4096,0,AB,A,reopen,0,29077360,1
4096,0,AB,A,retry,0,26911,0
4096,0,AB,A,retry,1,26991,0
4096,0,AB,A,retry,2,25498,1
4096,0,AB,A,retry,3,28193,1
4096,0,AB,A,retry,4,25679,1
4096,0,AB,A,retry,5,26530,1
4096,0,AB,A,retry,6,29274,1
4096,0,AB,A,retry,7,25338,1
4096,0,AB,A,seed,0,97979764,1
4096,0,AB,A,top,0,321764,0
4096,0,AB,A,top,1,335465,0
4096,0,AB,A,top,2,321624,1
4096,0,AB,A,top,3,405220,1
4096,0,AB,A,top,4,378820,1
4096,0,AB,A,top,5,310137,1
4096,0,AB,A,top,6,397518,1
4096,0,AB,A,top,7,291829,1
4096,0,AB,A,update,0,996048,0
4096,0,AB,A,update,1,1168828,0
4096,0,AB,A,update,2,785302,1
4096,0,AB,A,update,3,849944,1
4096,0,AB,A,update,4,968587,1
4096,0,AB,A,update,5,970691,1
4096,0,AB,A,update,6,897050,1
4096,0,AB,A,update,7,844200,1
4096,0,AB,A,watch_init,0,2465199,1
4096,0,AB,B,delete,0,1527559,0
4096,0,AB,B,delete,1,1098013,0
4096,0,AB,B,delete,2,1099274,1
4096,0,AB,B,delete,3,1160456,1
4096,0,AB,B,delete,4,1049169,1
4096,0,AB,B,delete,5,1285354,1
4096,0,AB,B,delete,6,1486257,1
4096,0,AB,B,delete,7,1305855,1
4096,0,AB,B,delta,33,111418,0
4096,0,AB,B,delta,34,26820,0
4096,0,AB,B,delta,35,38598,0
4096,0,AB,B,delta,36,29054,0
4096,0,AB,B,delta,37,29384,0
4096,0,AB,B,delta,38,26500,0
4096,0,AB,B,delta,39,25218,0
4096,0,AB,B,delta,40,53321,0
4096,0,AB,B,delta,41,31277,0
4096,0,AB,B,delta,42,23666,0
4096,0,AB,B,delta,43,23926,0
4096,0,AB,B,delta,44,24226,0
4096,0,AB,B,delta,45,24797,1
4096,0,AB,B,delta,46,23405,1
4096,0,AB,B,delta,47,32579,1
4096,0,AB,B,delta,48,24477,1
4096,0,AB,B,delta,49,23455,1
4096,0,AB,B,delta,50,24787,1
4096,0,AB,B,delta,51,24577,1
4096,0,AB,B,delta,52,23816,1
4096,0,AB,B,delta,53,32068,1
4096,0,AB,B,delta,54,23996,1
4096,0,AB,B,delta,55,29915,1
4096,0,AB,B,delta,56,27481,1
4096,0,AB,B,delta,57,26930,1
4096,0,AB,B,delta,58,27441,1
4096,0,AB,B,delta,59,38268,1
4096,0,AB,B,delta,60,27030,1
4096,0,AB,B,delta,61,29534,1
4096,0,AB,B,delta,62,25288,1
4096,0,AB,B,delta,63,25258,1
4096,0,AB,B,delta,64,24768,1
4096,0,AB,B,delta,65,32569,1
4096,0,AB,B,delta,66,23446,1
4096,0,AB,B,delta,67,23666,1
4096,0,AB,B,delta,68,24317,1
4096,0,AB,B,delta,69,24607,1
4096,0,AB,B,delta,70,24176,1
4096,0,AB,B,delta,71,33981,1
4096,0,AB,B,delta,72,25148,1
4096,0,AB,B,delta,73,24858,1
4096,0,AB,B,delta,74,51678,1
4096,0,AB,B,delta,75,26821,1
4096,0,AB,B,delta,76,24087,1
4096,0,AB,B,delta,77,32880,1
4096,0,AB,B,delta,78,24426,1
4096,0,AB,B,delta,79,25798,1
4096,0,AB,B,delta,80,25148,1
4096,0,AB,B,filter,0,680814,0
4096,0,AB,B,filter,1,360402,0
4096,0,AB,B,filter,2,376005,1
4096,0,AB,B,filter,3,349727,1
4096,0,AB,B,filter,4,365360,1
4096,0,AB,B,filter,5,509406,1
4096,0,AB,B,filter,6,451058,1
4096,0,AB,B,filter,7,441364,1
4096,0,AB,B,history,0,1144522,1
4096,0,AB,B,history_point,0,293742,1
4096,0,AB,B,insert,0,2140551,0
4096,0,AB,B,insert,1,1250111,0
4096,0,AB,B,insert,2,1210031,1
4096,0,AB,B,insert,3,1163701,1
4096,0,AB,B,insert,4,1341799,1
4096,0,AB,B,insert,5,1255418,1
4096,0,AB,B,insert,6,1243341,1
4096,0,AB,B,insert,7,1510393,1
4096,0,AB,B,inverse,0,1607589,0
4096,0,AB,B,inverse,1,1118343,0
4096,0,AB,B,inverse,2,1202519,1
4096,0,AB,B,inverse,3,1337152,1
4096,0,AB,B,inverse,4,1394188,1
4096,0,AB,B,inverse,5,1231753,1
4096,0,AB,B,inverse,6,1361268,1
4096,0,AB,B,inverse,7,1940249,1
4096,0,AB,B,mixed,0,1442921,0
4096,0,AB,B,mixed,1,1272885,0
4096,0,AB,B,mixed,2,1333727,1
4096,0,AB,B,mixed,3,1207607,1
4096,0,AB,B,mixed,4,1438544,1
4096,0,AB,B,mixed,5,1532185,1
4096,0,AB,B,mixed,6,1412535,1
4096,0,AB,B,mixed,7,1535280,1
4096,0,AB,B,point,0,80090,0
4096,0,AB,B,point,1,21863,0
4096,0,AB,B,point,2,28142,1
4096,0,AB,B,point,3,24567,1
4096,0,AB,B,point,4,29224,1
4096,0,AB,B,point,5,28563,1
4096,0,AB,B,point,6,24717,1
4096,0,AB,B,point,7,18308,1
4096,0,AB,B,redo,0,1529646,0
4096,0,AB,B,redo,1,1146325,0
4096,0,AB,B,redo,2,1234077,1
4096,0,AB,B,redo,3,1141177,1
4096,0,AB,B,redo,4,1343567,1
4096,0,AB,B,redo,5,1311503,1
4096,0,AB,B,redo,6,1225864,1
4096,0,AB,B,redo,7,1534128,1
4096,0,AB,B,reopen,0,34655584,1
4096,0,AB,B,retry,0,27601,0
4096,0,AB,B,retry,1,24497,0
4096,0,AB,B,retry,2,25078,1
4096,0,AB,B,retry,3,25278,1
4096,0,AB,B,retry,4,44678,1
4096,0,AB,B,retry,5,25828,1
4096,0,AB,B,retry,6,27662,1
4096,0,AB,B,retry,7,28142,1
4096,0,AB,B,seed,0,122728221,1
4096,0,AB,B,top,0,464289,0
4096,0,AB,B,top,1,315054,0
4096,0,AB,B,top,2,293181,1
4096,0,AB,B,top,3,292831,1
4096,0,AB,B,top,4,297288,1
4096,0,AB,B,top,5,424109,1
4096,0,AB,B,top,6,337268,1
4096,0,AB,B,top,7,304428,1
4096,0,AB,B,update,0,1432295,0
4096,0,AB,B,update,1,1266135,0
4096,0,AB,B,update,2,1169630,1
4096,0,AB,B,update,3,1266916,1
4096,0,AB,B,update,4,1191232,1
4096,0,AB,B,update,5,1736322,1
4096,0,AB,B,update,6,1744825,1
4096,0,AB,B,update,7,1249210,1
4096,0,AB,B,watch_init,0,4507372,1
4096,1,BA,B,delete,0,1173496,0
4096,1,BA,B,delete,1,1329250,0
4096,1,BA,B,delete,2,1129620,1
4096,1,BA,B,delete,3,1231432,1
4096,1,BA,B,delete,4,1296971,1
4096,1,BA,B,delete,5,1224903,1
4096,1,BA,B,delete,6,1099575,1
4096,1,BA,B,delete,7,1269760,1
4096,1,BA,B,delta,33,61382,0
4096,1,BA,B,delta,34,24176,0
4096,1,BA,B,delta,35,32970,0
4096,1,BA,B,delta,36,23946,0
4096,1,BA,B,delta,37,25689,0
4096,1,BA,B,delta,38,28032,0
4096,1,BA,B,delta,39,35304,0
4096,1,BA,B,delta,40,29124,0
4096,1,BA,B,delta,41,41373,0
4096,1,BA,B,delta,42,31778,0
4096,1,BA,B,delta,43,25779,0
4096,1,BA,B,delta,44,44386,0
4096,1,BA,B,delta,45,40491,1
4096,1,BA,B,delta,46,23525,1
4096,1,BA,B,delta,47,32249,1
4096,1,BA,B,delta,48,23536,1
4096,1,BA,B,delta,49,40301,1
4096,1,BA,B,delta,50,23805,1
4096,1,BA,B,delta,51,31567,1
4096,1,BA,B,delta,52,29314,1
4096,1,BA,B,delta,53,37907,1
4096,1,BA,B,delta,54,27201,1
4096,1,BA,B,delta,55,28262,1
4096,1,BA,B,delta,56,27331,1
4096,1,BA,B,delta,57,29064,1
4096,1,BA,B,delta,58,26440,1
4096,1,BA,B,delta,59,37126,1
4096,1,BA,B,delta,60,26960,1
4096,1,BA,B,delta,61,27511,1
4096,1,BA,B,delta,62,28223,1
4096,1,BA,B,delta,63,30707,1
4096,1,BA,B,delta,64,30847,1
4096,1,BA,B,delta,65,41442,1
4096,1,BA,B,delta,66,30766,1
4096,1,BA,B,delta,67,30446,1
4096,1,BA,B,delta,68,31657,1
4096,1,BA,B,delta,69,30867,1
4096,1,BA,B,delta,70,24286,1
4096,1,BA,B,delta,71,32779,1
4096,1,BA,B,delta,72,29615,1
4096,1,BA,B,delta,73,30906,1
4096,1,BA,B,delta,74,30306,1
4096,1,BA,B,delta,75,30196,1
4096,1,BA,B,delta,76,27442,1
4096,1,BA,B,delta,77,39680,1
4096,1,BA,B,delta,78,28954,1
4096,1,BA,B,delta,79,30766,1
4096,1,BA,B,delta,80,31026,1
4096,1,BA,B,filter,0,368925,0
4096,1,BA,B,filter,1,363276,0
4096,1,BA,B,filter,2,367343,1
4096,1,BA,B,filter,3,352049,1
4096,1,BA,B,filter,4,371079,1
4096,1,BA,B,filter,5,400052,1
4096,1,BA,B,filter,6,368344,1
4096,1,BA,B,filter,7,356376,1
4096,1,BA,B,history,0,731350,1
4096,1,BA,B,history_point,0,256586,1
4096,1,BA,B,insert,0,1442710,0
4096,1,BA,B,insert,1,1541194,0
4096,1,BA,B,insert,2,1152083,1
4096,1,BA,B,insert,3,1326526,1
4096,1,BA,B,insert,4,1489762,1
4096,1,BA,B,insert,5,1497102,1
4096,1,BA,B,insert,6,1232044,1
4096,1,BA,B,insert,7,1153746,1
4096,1,BA,B,inverse,0,2513402,0
4096,1,BA,B,inverse,1,1186641,0
4096,1,BA,B,inverse,2,1271123,1
4096,1,BA,B,inverse,3,1195749,1
4096,1,BA,B,inverse,4,1234457,1
4096,1,BA,B,inverse,5,1189419,1
4096,1,BA,B,inverse,6,1159315,1
4096,1,BA,B,inverse,7,1232525,1
4096,1,BA,B,mixed,0,1378514,0
4096,1,BA,B,mixed,1,1913710,0
4096,1,BA,B,mixed,2,1254548,1
4096,1,BA,B,mixed,3,1328589,1
4096,1,BA,B,mixed,4,1447878,1
4096,1,BA,B,mixed,5,1668110,1
4096,1,BA,B,mixed,6,1841430,1
4096,1,BA,B,mixed,7,1301659,1
4096,1,BA,B,point,0,36856,0
4096,1,BA,B,point,1,53841,0
4096,1,BA,B,point,2,21813,1
4096,1,BA,B,point,3,22774,1
4096,1,BA,B,point,4,30375,1
4096,1,BA,B,point,5,25378,1
4096,1,BA,B,point,6,31407,1
4096,1,BA,B,point,7,34121,1
4096,1,BA,B,redo,0,1502446,0
4096,1,BA,B,redo,1,1164642,0
4096,1,BA,B,redo,2,1352665,1
4096,1,BA,B,redo,3,1263001,1
4096,1,BA,B,redo,4,1256471,1
4096,1,BA,B,redo,5,1235509,1
4096,1,BA,B,redo,6,1199234,1
4096,1,BA,B,redo,7,1188579,1
4096,1,BA,B,reopen,0,28432241,1
4096,1,BA,B,retry,0,28253,0
4096,1,BA,B,retry,1,30726,0
4096,1,BA,B,retry,2,24778,1
4096,1,BA,B,retry,3,26770,1
4096,1,BA,B,retry,4,30035,1
4096,1,BA,B,retry,5,35804,1
4096,1,BA,B,retry,6,24768,1
4096,1,BA,B,retry,7,29895,1
4096,1,BA,B,seed,0,124312796,1
4096,1,BA,B,top,0,339561,0
4096,1,BA,B,top,1,348104,0
4096,1,BA,B,top,2,364688,1
4096,1,BA,B,top,3,491920,1
4096,1,BA,B,top,4,329996,1
4096,1,BA,B,top,5,307873,1
4096,1,BA,B,top,6,352881,1
4096,1,BA,B,top,7,337147,1
4096,1,BA,B,update,0,1423267,0
4096,1,BA,B,update,1,1497013,0
4096,1,BA,B,update,2,1108968,1
4096,1,BA,B,update,3,1305535,1
4096,1,BA,B,update,4,1517012,1
4096,1,BA,B,update,5,1318819,1
4096,1,BA,B,update,6,1343361,1
4096,1,BA,B,update,7,1174848,1
4096,1,BA,B,watch_init,0,2108322,1
4096,1,BA,A,delete,0,909649,0
4096,1,BA,A,delete,1,819568,0
4096,1,BA,A,delete,2,757370,1
4096,1,BA,A,delete,3,1042779,1
4096,1,BA,A,delete,4,822628,1
4096,1,BA,A,delete,5,885352,1
4096,1,BA,A,delete,6,747445,1
4096,1,BA,A,delete,7,818011,1
4096,1,BA,A,delta,33,49064,0
4096,1,BA,A,delta,34,31377,0
4096,1,BA,A,delta,35,39820,0
4096,1,BA,A,delta,36,31808,0
4096,1,BA,A,delta,37,29274,0
4096,1,BA,A,delta,38,91288,0
4096,1,BA,A,delta,39,32248,0
4096,1,BA,A,delta,40,26210,0
4096,1,BA,A,delta,41,37967,0
4096,1,BA,A,delta,42,26870,0
4096,1,BA,A,delta,43,27992,0
4096,1,BA,A,delta,44,32669,0
4096,1,BA,A,delta,45,32709,1
4096,1,BA,A,delta,46,31407,1
4096,1,BA,A,delta,47,42764,1
4096,1,BA,A,delta,48,29925,1
4096,1,BA,A,delta,49,28964,1
4096,1,BA,A,delta,50,29745,1
4096,1,BA,A,delta,51,31087,1
4096,1,BA,A,delta,52,25549,1
4096,1,BA,A,delta,53,41362,1
4096,1,BA,A,delta,54,31267,1
4096,1,BA,A,delta,55,30997,1
4096,1,BA,A,delta,56,28522,1
4096,1,BA,A,delta,57,26320,1
4096,1,BA,A,delta,58,29174,1
4096,1,BA,A,delta,59,40801,1
4096,1,BA,A,delta,60,47751,1
4096,1,BA,A,delta,61,29715,1
4096,1,BA,A,delta,62,29514,1
4096,1,BA,A,delta,63,29535,1
4096,1,BA,A,delta,64,27692,1
4096,1,BA,A,delta,65,38878,1
4096,1,BA,A,delta,66,27912,1
4096,1,BA,A,delta,67,28223,1
4096,1,BA,A,delta,68,30496,1
4096,1,BA,A,delta,69,28734,1
4096,1,BA,A,delta,70,26841,1
4096,1,BA,A,delta,71,36155,1
4096,1,BA,A,delta,72,27311,1
4096,1,BA,A,delta,73,28683,1
4096,1,BA,A,delta,74,28453,1
4096,1,BA,A,delta,75,30617,1
4096,1,BA,A,delta,76,29004,1
4096,1,BA,A,delta,77,36815,1
4096,1,BA,A,delta,78,24798,1
4096,1,BA,A,delta,79,28853,1
4096,1,BA,A,delta,80,28113,1
4096,1,BA,A,filter,0,540613,0
4096,1,BA,A,filter,1,454984,0
4096,1,BA,A,filter,2,384659,1
4096,1,BA,A,filter,3,373643,1
4096,1,BA,A,filter,4,374414,1
4096,1,BA,A,filter,5,503948,1
4096,1,BA,A,filter,6,442666,1
4096,1,BA,A,filter,7,359501,1
4096,1,BA,A,history,0,652712,1
4096,1,BA,A,history_point,0,282175,1
4096,1,BA,A,insert,0,1314958,0
4096,1,BA,A,insert,1,961651,0
4096,1,BA,A,insert,2,833955,1
4096,1,BA,A,insert,3,1122299,1
4096,1,BA,A,insert,4,825832,1
4096,1,BA,A,insert,5,871551,1
4096,1,BA,A,insert,6,762227,1
4096,1,BA,A,insert,7,1122529,1
4096,1,BA,A,inverse,0,1131623,0
4096,1,BA,A,inverse,1,1033840,0
4096,1,BA,A,inverse,2,929318,1
4096,1,BA,A,inverse,3,906734,1
4096,1,BA,A,inverse,4,816398,1
4096,1,BA,A,inverse,5,787154,1
4096,1,BA,A,inverse,6,889218,1
4096,1,BA,A,inverse,7,744901,1
4096,1,BA,A,mixed,0,1256971,0
4096,1,BA,A,mixed,1,1311568,0
4096,1,BA,A,mixed,2,1050571,1
4096,1,BA,A,mixed,3,894967,1
4096,1,BA,A,mixed,4,913174,1
4096,1,BA,A,mixed,5,902007,1
4096,1,BA,A,mixed,6,914797,1
4096,1,BA,A,mixed,7,957731,1
4096,1,BA,A,point,0,30206,0
4096,1,BA,A,point,1,24156,0
4096,1,BA,A,point,2,37647,1
4096,1,BA,A,point,3,27451,1
4096,1,BA,A,point,4,28733,1
4096,1,BA,A,point,5,26410,1
4096,1,BA,A,point,6,26951,1
4096,1,BA,A,point,7,27912,1
4096,1,BA,A,redo,0,930219,0
4096,1,BA,A,redo,1,1195463,0
4096,1,BA,A,redo,2,948096,1
4096,1,BA,A,redo,3,1212409,1
4096,1,BA,A,redo,4,795076,1
4096,1,BA,A,redo,5,710118,1
4096,1,BA,A,redo,6,863670,1
4096,1,BA,A,redo,7,799944,1
4096,1,BA,A,reopen,0,28756678,1
4096,1,BA,A,retry,0,32669,0
4096,1,BA,A,retry,1,28122,0
4096,1,BA,A,retry,2,30286,1
4096,1,BA,A,retry,3,46661,1
4096,1,BA,A,retry,4,31387,1
4096,1,BA,A,retry,5,27831,1
4096,1,BA,A,retry,6,27612,1
4096,1,BA,A,retry,7,28362,1
4096,1,BA,A,seed,0,89281476,1
4096,1,BA,A,top,0,399551,0
4096,1,BA,A,top,1,413082,0
4096,1,BA,A,top,2,359501,1
4096,1,BA,A,top,3,340172,1
4096,1,BA,A,top,4,333722,1
4096,1,BA,A,top,5,298730,1
4096,1,BA,A,top,6,418099,1
4096,1,BA,A,top,7,357949,1
4096,1,BA,A,update,0,1106505,0
4096,1,BA,A,update,1,849644,0
4096,1,BA,A,update,2,1009649,1
4096,1,BA,A,update,3,742277,1
4096,1,BA,A,update,4,922673,1
4096,1,BA,A,update,5,816238,1
4096,1,BA,A,update,6,770559,1
4096,1,BA,A,update,7,769118,1
4096,1,BA,A,watch_init,0,2788857,1
4096,2,AB,A,delete,0,691731,0
4096,2,AB,A,delete,1,1055629,0
4096,2,AB,A,delete,2,733644,1
4096,2,AB,A,delete,3,1298524,1
4096,2,AB,A,delete,4,734896,1
4096,2,AB,A,delete,5,793519,1
4096,2,AB,A,delete,6,838882,1
4096,2,AB,A,delete,7,646393,1
4096,2,AB,A,delta,33,42984,0
4096,2,AB,A,delta,34,122915,0
4096,2,AB,A,delta,35,33490,0
4096,2,AB,A,delta,36,24767,0
4096,2,AB,A,delta,37,27060,0
4096,2,AB,A,delta,38,26069,0
4096,2,AB,A,delta,39,27761,0
4096,2,AB,A,delta,40,23716,0
4096,2,AB,A,delta,41,83005,0
4096,2,AB,A,delta,42,25639,0
4096,2,AB,A,delta,43,25538,0
4096,2,AB,A,delta,44,26650,0
4096,2,AB,A,delta,45,26340,1
4096,2,AB,A,delta,46,25839,1
4096,2,AB,A,delta,47,32869,1
4096,2,AB,A,delta,48,24497,1
4096,2,AB,A,delta,49,24567,1
4096,2,AB,A,delta,50,27031,1
4096,2,AB,A,delta,51,26560,1
4096,2,AB,A,delta,52,24868,1
4096,2,AB,A,delta,53,32929,1
4096,2,AB,A,delta,54,26590,1
4096,2,AB,A,delta,55,25799,1
4096,2,AB,A,delta,56,30015,1
4096,2,AB,A,delta,57,29164,1
4096,2,AB,A,delta,58,24607,1
4096,2,AB,A,delta,59,37006,1
4096,2,AB,A,delta,60,27341,1
4096,2,AB,A,delta,61,28303,1
4096,2,AB,A,delta,62,29224,1
4096,2,AB,A,delta,63,27412,1
4096,2,AB,A,delta,64,28824,1
4096,2,AB,A,delta,65,36855,1
4096,2,AB,A,delta,66,25989,1
4096,2,AB,A,delta,67,29334,1
4096,2,AB,A,delta,68,28964,1
4096,2,AB,A,delta,69,26140,1
4096,2,AB,A,delta,70,24957,1
4096,2,AB,A,delta,71,32949,1
4096,2,AB,A,delta,72,24777,1
4096,2,AB,A,delta,73,24677,1
4096,2,AB,A,delta,74,26089,1
4096,2,AB,A,delta,75,26019,1
4096,2,AB,A,delta,76,23285,1
4096,2,AB,A,delta,77,31948,1
4096,2,AB,A,delta,78,25909,1
4096,2,AB,A,delta,79,24918,1
4096,2,AB,A,delta,80,25338,1
4096,2,AB,A,filter,0,361434,0
4096,2,AB,A,filter,1,388755,0
4096,2,AB,A,filter,2,351509,1
4096,2,AB,A,filter,3,359120,1
4096,2,AB,A,filter,4,364619,1
4096,2,AB,A,filter,5,391219,1
4096,2,AB,A,filter,6,401264,1
4096,2,AB,A,filter,7,348764,1
4096,2,AB,A,history,0,650169,1
4096,2,AB,A,history_point,0,306611,1
4096,2,AB,A,insert,0,1002569,0
4096,2,AB,A,insert,1,979233,0
4096,2,AB,A,insert,2,768747,1
4096,2,AB,A,insert,3,995588,1
4096,2,AB,A,insert,4,888437,1
4096,2,AB,A,insert,5,888172,1
4096,2,AB,A,insert,6,1331593,1
4096,2,AB,A,insert,7,703399,1
4096,2,AB,A,inverse,0,895467,0
4096,2,AB,A,inverse,1,920625,0
4096,2,AB,A,inverse,2,792963,1
4096,2,AB,A,inverse,3,920705,1
4096,2,AB,A,inverse,4,932624,1
4096,2,AB,A,inverse,5,804846,1
4096,2,AB,A,inverse,6,837069,1
4096,2,AB,A,inverse,7,709228,1
4096,2,AB,A,mixed,0,1046604,0
4096,2,AB,A,mixed,1,1027986,0
4096,2,AB,A,mixed,2,910961,1
4096,2,AB,A,mixed,3,866734,1
4096,2,AB,A,mixed,4,829468,1
4096,2,AB,A,mixed,5,1019404,1
4096,2,AB,A,mixed,6,890059,1
4096,2,AB,A,mixed,7,747495,1
4096,2,AB,A,point,0,36255,0
4096,2,AB,A,point,1,23826,0
4096,2,AB,A,point,2,21572,1
4096,2,AB,A,point,3,24126,1
4096,2,AB,A,point,4,32518,1
4096,2,AB,A,point,5,27752,1
4096,2,AB,A,point,6,37456,1
4096,2,AB,A,point,7,21382,1
4096,2,AB,A,redo,0,864832,0
4096,2,AB,A,redo,1,877631,0
4096,2,AB,A,redo,2,828336,1
4096,2,AB,A,redo,3,873715,1
4096,2,AB,A,redo,4,954557,1
4096,2,AB,A,redo,5,900385,1
4096,2,AB,A,redo,6,722217,1
4096,2,AB,A,redo,7,948778,1
4096,2,AB,A,reopen,0,28768555,1
4096,2,AB,A,retry,0,24778,0
4096,2,AB,A,retry,1,24096,0
4096,2,AB,A,retry,2,42474,1
4096,2,AB,A,retry,3,25519,1
4096,2,AB,A,retry,4,25679,1
4096,2,AB,A,retry,5,29304,1
4096,2,AB,A,retry,6,25728,1
4096,2,AB,A,retry,7,23826,1
4096,2,AB,A,seed,0,86363886,1
4096,2,AB,A,top,0,321043,0
4096,2,AB,A,top,1,298910,0
4096,2,AB,A,top,2,293621,1
4096,2,AB,A,top,3,304958,1
4096,2,AB,A,top,4,341183,1
4096,2,AB,A,top,5,550899,1
4096,2,AB,A,top,6,294112,1
4096,2,AB,A,top,7,306582,1
4096,2,AB,A,update,0,892483,0
4096,2,AB,A,update,1,764560,0
4096,2,AB,A,update,2,703268,1
4096,2,AB,A,update,3,686303,1
4096,2,AB,A,update,4,1031462,1
4096,2,AB,A,update,5,822843,1
4096,2,AB,A,update,6,786764,1
4096,2,AB,A,update,7,727164,1
4096,2,AB,A,watch_init,0,2340302,1
4096,2,AB,B,delete,0,1311513,0
4096,2,AB,B,delete,1,1250893,0
4096,2,AB,B,delete,2,4249794,1
4096,2,AB,B,delete,3,4119688,1
4096,2,AB,B,delete,4,19124886,1
4096,2,AB,B,delete,5,4098677,1
4096,2,AB,B,delete,6,3265133,1
4096,2,AB,B,delete,7,6604297,1
4096,2,AB,B,delta,33,42043,0
4096,2,AB,B,delta,34,24657,0
4096,2,AB,B,delta,35,34221,0
4096,2,AB,B,delta,36,25268,0
4096,2,AB,B,delta,37,26871,0
4096,2,AB,B,delta,38,26439,0
4096,2,AB,B,delta,39,25238,0
4096,2,AB,B,delta,40,24647,0
4096,2,AB,B,delta,41,40210,0
4096,2,AB,B,delta,42,24417,0
4096,2,AB,B,delta,43,25057,0
4096,2,AB,B,delta,44,25949,0
4096,2,AB,B,delta,45,343567,1
4096,2,AB,B,delta,46,337758,1
4096,2,AB,B,delta,47,174733,1
4096,2,AB,B,delta,48,351909,1
4096,2,AB,B,delta,49,280472,1
4096,2,AB,B,delta,50,527914,1
4096,2,AB,B,delta,51,349025,1
4096,2,AB,B,delta,52,376456,1
4096,2,AB,B,delta,53,716378,1
4096,2,AB,B,delta,54,237687,1
4096,2,AB,B,delta,55,193220,1
4096,2,AB,B,delta,56,69044,1
4096,2,AB,B,delta,57,37947,1
4096,2,AB,B,delta,58,32999,1
4096,2,AB,B,delta,59,419731,1
4096,2,AB,B,delta,60,25882754,1
4096,2,AB,B,delta,61,3730583,1
4096,2,AB,B,delta,62,526832,1
4096,2,AB,B,delta,63,207312,1
4096,2,AB,B,delta,64,399411,1
4096,2,AB,B,delta,65,420082,1
4096,2,AB,B,delta,66,88373,1
4096,2,AB,B,delta,67,27532,1
4096,2,AB,B,delta,68,108413,1
4096,2,AB,B,delta,69,206651,1
4096,2,AB,B,delta,70,670659,1
4096,2,AB,B,delta,71,324428,1
4096,2,AB,B,delta,72,151738,1
4096,2,AB,B,delta,73,4609816,1
4096,2,AB,B,delta,74,425820,1
4096,2,AB,B,delta,75,320352,1
4096,2,AB,B,delta,76,166480,1
4096,2,AB,B,delta,77,2043855,1
4096,2,AB,B,delta,78,75193,1
4096,2,AB,B,delta,79,32600,1
4096,2,AB,B,delta,80,29875,1
4096,2,AB,B,filter,0,502906,0
4096,2,AB,B,filter,1,463718,0
4096,2,AB,B,filter,2,406782,1
4096,2,AB,B,filter,3,3287286,1
4096,2,AB,B,filter,4,2439441,1
4096,2,AB,B,filter,5,7680647,1
4096,2,AB,B,filter,6,2927615,1
4096,2,AB,B,filter,7,8468371,1
4096,2,AB,B,history,0,770489,1
4096,2,AB,B,history_point,0,5352263,1
4096,2,AB,B,insert,0,1323261,0
4096,2,AB,B,insert,1,1067987,0
4096,2,AB,B,insert,2,2806723,1
4096,2,AB,B,insert,3,7898003,1
4096,2,AB,B,insert,4,1902102,1
4096,2,AB,B,insert,5,10419448,1
4096,2,AB,B,insert,6,4763507,1
4096,2,AB,B,insert,7,6067920,1
4096,2,AB,B,inverse,0,1194467,0
4096,2,AB,B,inverse,1,1324873,0
4096,2,AB,B,inverse,2,6025997,1
4096,2,AB,B,inverse,3,4400862,1
4096,2,AB,B,inverse,4,96404374,1
4096,2,AB,B,inverse,5,2749817,1
4096,2,AB,B,inverse,6,33542290,1
4096,2,AB,B,inverse,7,3700979,1
4096,2,AB,B,mixed,0,1430362,0
4096,2,AB,B,mixed,1,1992658,0
4096,2,AB,B,mixed,2,3920278,1
4096,2,AB,B,mixed,3,8819510,1
4096,2,AB,B,mixed,4,2757740,1
4096,2,AB,B,mixed,5,6768835,1
4096,2,AB,B,mixed,6,6611618,1
4096,2,AB,B,mixed,7,63540355,1
4096,2,AB,B,point,0,30035,0
4096,2,AB,B,point,1,18999,0
4096,2,AB,B,point,2,18027,1
4096,2,AB,B,point,3,356116,1
4096,2,AB,B,point,4,281303,1
4096,2,AB,B,point,5,1141408,1
4096,2,AB,B,point,6,431900,1
4096,2,AB,B,point,7,935087,1
4096,2,AB,B,redo,0,1088969,0
4096,2,AB,B,redo,1,1124272,0
4096,2,AB,B,redo,2,5812546,1
4096,2,AB,B,redo,3,2640072,1
4096,2,AB,B,redo,4,23593159,1
4096,2,AB,B,redo,5,3251192,1
4096,2,AB,B,redo,6,25076942,1
4096,2,AB,B,redo,7,2031266,1
4096,2,AB,B,reopen,0,33724193,1
4096,2,AB,B,retry,0,30496,0
4096,2,AB,B,retry,1,24527,0
4096,2,AB,B,retry,2,762227,1
4096,2,AB,B,retry,3,567845,1
4096,2,AB,B,retry,4,32790,1
4096,2,AB,B,retry,5,265239,1
4096,2,AB,B,retry,6,149495,1
4096,2,AB,B,retry,7,109886,1
4096,2,AB,B,seed,0,120972139,1
4096,2,AB,B,top,0,402436,0
4096,2,AB,B,top,1,437057,0
4096,2,AB,B,top,2,470939,1
4096,2,AB,B,top,3,1514149,1
4096,2,AB,B,top,4,463868,1
4096,2,AB,B,top,5,1353296,1
4096,2,AB,B,top,6,774816,1
4096,2,AB,B,top,7,742968,1
4096,2,AB,B,update,0,1581840,0
4096,2,AB,B,update,1,1082769,0
4096,2,AB,B,update,2,3579466,1
4096,2,AB,B,update,3,6952861,1
4096,2,AB,B,update,4,1790053,1
4096,2,AB,B,update,5,5899045,1
4096,2,AB,B,update,6,3844454,1
4096,2,AB,B,update,7,3605885,1
4096,2,AB,B,watch_init,0,2325088,1
4096,3,BA,B,delete,0,1103300,0
4096,3,BA,B,delete,1,1195279,0
4096,3,BA,B,delete,2,1022508,1
4096,3,BA,B,delete,3,1221648,1
4096,3,BA,B,delete,4,1013244,1
4096,3,BA,B,delete,5,1293146,1
4096,3,BA,B,delete,6,1971266,1
4096,3,BA,B,delete,7,1341459,1
4096,3,BA,B,delta,33,45808,0
4096,3,BA,B,delta,34,25338,0
4096,3,BA,B,delta,35,33130,0
4096,3,BA,B,delta,36,23846,0
4096,3,BA,B,delta,37,24197,0
4096,3,BA,B,delta,38,24066,0
4096,3,BA,B,delta,39,25809,0
4096,3,BA,B,delta,40,23435,0
4096,3,BA,B,delta,41,33250,0
4096,3,BA,B,delta,42,25008,0
4096,3,BA,B,delta,43,24477,0
4096,3,BA,B,delta,44,24978,0
4096,3,BA,B,delta,45,25719,1
4096,3,BA,B,delta,46,23746,1
4096,3,BA,B,delta,47,31457,1
4096,3,BA,B,delta,48,23435,1
4096,3,BA,B,delta,49,24136,1
4096,3,BA,B,delta,50,25879,1
4096,3,BA,B,delta,51,24577,1
4096,3,BA,B,delta,52,23395,1
4096,3,BA,B,delta,53,32088,1
4096,3,BA,B,delta,54,24657,1
4096,3,BA,B,delta,55,23836,1
4096,3,BA,B,delta,56,23926,1
4096,3,BA,B,delta,57,24476,1
4096,3,BA,B,delta,58,23296,1
4096,3,BA,B,delta,59,30686,1
4096,3,BA,B,delta,60,23014,1
4096,3,BA,B,delta,61,23595,1
4096,3,BA,B,delta,62,24607,1
4096,3,BA,B,delta,63,25719,1
4096,3,BA,B,delta,64,24396,1
4096,3,BA,B,delta,65,31177,1
4096,3,BA,B,delta,66,24838,1
4096,3,BA,B,delta,67,29845,1
4096,3,BA,B,delta,68,28312,1
4096,3,BA,B,delta,69,30276,1
4096,3,BA,B,delta,70,28834,1
4096,3,BA,B,delta,71,38018,1
4096,3,BA,B,delta,72,28002,1
4096,3,BA,B,delta,73,27922,1
4096,3,BA,B,delta,74,27531,1
4096,3,BA,B,delta,75,31157,1
4096,3,BA,B,delta,76,29004,1
4096,3,BA,B,delta,77,39679,1
4096,3,BA,B,delta,78,28352,1
4096,3,BA,B,delta,79,28022,1
4096,3,BA,B,delta,80,28142,1
4096,3,BA,B,filter,0,351839,0
4096,3,BA,B,filter,1,398029,0
4096,3,BA,B,filter,2,487944,1
4096,3,BA,B,filter,3,411289,1
4096,3,BA,B,filter,4,442325,1
4096,3,BA,B,filter,5,405230,1
4096,3,BA,B,filter,6,435896,1
4096,3,BA,B,filter,7,428475,1
4096,3,BA,B,history,0,626853,1
4096,3,BA,B,history_point,0,274253,1
4096,3,BA,B,insert,0,1390792,0
4096,3,BA,B,insert,1,1084391,0
4096,3,BA,B,insert,2,1190471,1
4096,3,BA,B,insert,3,1143531,1
4096,3,BA,B,insert,4,1308339,1
4096,3,BA,B,insert,5,1075368,1
4096,3,BA,B,insert,6,1718917,1
4096,3,BA,B,insert,7,1335740,1
4096,3,BA,B,inverse,0,1100526,0
4096,3,BA,B,inverse,1,1196219,0
4096,3,BA,B,inverse,2,1160817,1
4096,3,BA,B,inverse,3,1238243,1
4096,3,BA,B,inverse,4,1230511,1
4096,3,BA,B,inverse,5,1621856,1
4096,3,BA,B,inverse,6,1233666,1
4096,3,BA,B,inverse,7,1573618,1
4096,3,BA,B,mixed,0,1578074,0
4096,3,BA,B,mixed,1,1147797,0
4096,3,BA,B,mixed,2,1146305,1
4096,3,BA,B,mixed,3,1423802,1
4096,3,BA,B,mixed,4,1188849,1
4096,3,BA,B,mixed,5,1363922,1
4096,3,BA,B,mixed,6,2013349,1
4096,3,BA,B,mixed,7,1484363,1
4096,3,BA,B,point,0,24567,0
4096,3,BA,B,point,1,20211,0
4096,3,BA,B,point,2,26890,1
4096,3,BA,B,point,3,24807,1
4096,3,BA,B,point,4,28422,1
4096,3,BA,B,point,5,21492,1
4096,3,BA,B,point,6,31868,1
4096,3,BA,B,point,7,31387,1
4096,3,BA,B,redo,0,1027967,0
4096,3,BA,B,redo,1,1407538,0
4096,3,BA,B,redo,2,3010199,1
4096,3,BA,B,redo,3,1144943,1
4096,3,BA,B,redo,4,1171332,1
4096,3,BA,B,redo,5,1502631,1
4096,3,BA,B,redo,6,1439956,1
4096,3,BA,B,redo,7,1312926,1
4096,3,BA,B,reopen,0,28017876,1
4096,3,BA,B,retry,0,29415,0
4096,3,BA,B,retry,1,23866,0
4096,3,BA,B,retry,2,25178,1
4096,3,BA,B,retry,3,23595,1
4096,3,BA,B,retry,4,24758,1
4096,3,BA,B,retry,5,24286,1
4096,3,BA,B,retry,6,26890,1
4096,3,BA,B,retry,7,27592,1
4096,3,BA,B,seed,0,104009717,1
4096,3,BA,B,top,0,306131,0
4096,3,BA,B,top,1,304318,0
4096,3,BA,B,top,2,364067,1
4096,3,BA,B,top,3,366381,1
4096,3,BA,B,top,4,293572,1
4096,3,BA,B,top,5,303737,1
4096,3,BA,B,top,6,330377,1
4096,3,BA,B,top,7,309285,1
4096,3,BA,B,update,0,1439756,0
4096,3,BA,B,update,1,1140977,0
4096,3,BA,B,update,2,1155228,1
4096,3,BA,B,update,3,1085724,1
4096,3,BA,B,update,4,1308619,1
4096,3,BA,B,update,5,1170852,1
4096,3,BA,B,update,6,1371083,1
4096,3,BA,B,update,7,1256080,1
4096,3,BA,B,watch_init,0,2366941,1
4096,3,BA,A,delete,0,789327,0
4096,3,BA,A,delete,1,675276,0
4096,3,BA,A,delete,2,721826,1
4096,3,BA,A,delete,3,848607,1
4096,3,BA,A,delete,4,717379,1
4096,3,BA,A,delete,5,826583,1
4096,3,BA,A,delete,6,736788,1
4096,3,BA,A,delete,7,781526,1
4096,3,BA,A,delta,33,364949,0
4096,3,BA,A,delta,34,29084,0
4096,3,BA,A,delta,35,38057,0
4096,3,BA,A,delta,36,29775,0
4096,3,BA,A,delta,37,51337,0
4096,3,BA,A,delta,38,29475,0
4096,3,BA,A,delta,39,29674,0
4096,3,BA,A,delta,40,28613,0
4096,3,BA,A,delta,41,37967,0
4096,3,BA,A,delta,42,29213,0
4096,3,BA,A,delta,43,28062,0
4096,3,BA,A,delta,44,28834,0
4096,3,BA,A,delta,45,29535,1
4096,3,BA,A,delta,46,28253,1
4096,3,BA,A,delta,47,37707,1
4096,3,BA,A,delta,48,29745,1
4096,3,BA,A,delta,49,28523,1
4096,3,BA,A,delta,50,28162,1
4096,3,BA,A,delta,51,28212,1
4096,3,BA,A,delta,52,28563,1
4096,3,BA,A,delta,53,36074,1
4096,3,BA,A,delta,54,28162,1
4096,3,BA,A,delta,55,27602,1
4096,3,BA,A,delta,56,29545,1
4096,3,BA,A,delta,57,28973,1
4096,3,BA,A,delta,58,28743,1
4096,3,BA,A,delta,59,37146,1
4096,3,BA,A,delta,60,28463,1
4096,3,BA,A,delta,61,28663,1
4096,3,BA,A,delta,62,30215,1
4096,3,BA,A,delta,63,29485,1
4096,3,BA,A,delta,64,29194,1
4096,3,BA,A,delta,65,37847,1
4096,3,BA,A,delta,66,27451,1
4096,3,BA,A,delta,67,28573,1
4096,3,BA,A,delta,68,28683,1
4096,3,BA,A,delta,69,29535,1
4096,3,BA,A,delta,70,29074,1
4096,3,BA,A,delta,71,36415,1
4096,3,BA,A,delta,72,49194,1
4096,3,BA,A,delta,73,27682,1
4096,3,BA,A,delta,74,28433,1
4096,3,BA,A,delta,75,29795,1
4096,3,BA,A,delta,76,28943,1
4096,3,BA,A,delta,77,37947,1
4096,3,BA,A,delta,78,51207,1
4096,3,BA,A,delta,79,27001,1
4096,3,BA,A,delta,80,28072,1
4096,3,BA,A,filter,0,350357,0
4096,3,BA,A,filter,1,389666,0
4096,3,BA,A,filter,2,380593,1
4096,3,BA,A,filter,3,472331,1
4096,3,BA,A,filter,4,451970,1
4096,3,BA,A,filter,5,392340,1
4096,3,BA,A,filter,6,400733,1
4096,3,BA,A,filter,7,442366,1
4096,3,BA,A,history,0,1002889,1
4096,3,BA,A,history_point,0,494984,1
4096,3,BA,A,insert,0,1343672,0
4096,3,BA,A,insert,1,799333,0
4096,3,BA,A,insert,2,805752,1
4096,3,BA,A,insert,3,765943,1
4096,3,BA,A,insert,4,781936,1
4096,3,BA,A,insert,5,695596,1
4096,3,BA,A,insert,6,862548,1
4096,3,BA,A,insert,7,774325,1
4096,3,BA,A,inverse,0,1466286,0
4096,3,BA,A,inverse,1,736649,0
4096,3,BA,A,inverse,2,754635,1
4096,3,BA,A,inverse,3,735897,1
4096,3,BA,A,inverse,4,904121,1
4096,3,BA,A,inverse,5,793825,1
4096,3,BA,A,inverse,6,744310,1
4096,3,BA,A,inverse,7,779914,1
4096,3,BA,A,mixed,0,952362,0
4096,3,BA,A,mixed,1,834285,0
4096,3,BA,A,mixed,2,757289,1
4096,3,BA,A,mixed,3,952503,1
4096,3,BA,A,mixed,4,1018813,1
4096,3,BA,A,mixed,5,999284,1
4096,3,BA,A,mixed,6,970189,1
4096,3,BA,A,mixed,7,856659,1
4096,3,BA,A,point,0,191048,0
4096,3,BA,A,point,1,48683,0
4096,3,BA,A,point,2,28803,1
4096,3,BA,A,point,3,27271,1
4096,3,BA,A,point,4,25128,1
4096,3,BA,A,point,5,27381,1
4096,3,BA,A,point,6,28643,1
4096,3,BA,A,point,7,30165,1
4096,3,BA,A,redo,0,819633,0
4096,3,BA,A,redo,1,834095,0
4096,3,BA,A,redo,2,825402,1
4096,3,BA,A,redo,3,945593,1
4096,3,BA,A,redo,4,856820,1
4096,3,BA,A,redo,5,893344,1
4096,3,BA,A,redo,6,894245,1
4096,3,BA,A,redo,7,918773,1
4096,3,BA,A,reopen,0,28463416,1
4096,3,BA,A,retry,0,30616,0
4096,3,BA,A,retry,1,27622,0
4096,3,BA,A,retry,2,27602,1
4096,3,BA,A,retry,3,27321,1
4096,3,BA,A,retry,4,27842,1
4096,3,BA,A,retry,5,27732,1
4096,3,BA,A,retry,6,27011,1
4096,3,BA,A,retry,7,26900,1
4096,3,BA,A,seed,0,88527632,1
4096,3,BA,A,top,0,391138,0
4096,3,BA,A,top,1,303868,0
4096,3,BA,A,top,2,298669,1
4096,3,BA,A,top,3,319631,1
4096,3,BA,A,top,4,367613,1
4096,3,BA,A,top,5,386561,1
4096,3,BA,A,top,6,321543,1
4096,3,BA,A,top,7,294303,1
4096,3,BA,A,update,0,1256110,0
4096,3,BA,A,update,1,805021,0
4096,3,BA,A,update,2,784520,1
4096,3,BA,A,update,3,646844,1
4096,3,BA,A,update,4,828216,1
4096,3,BA,A,update,5,699513,1
4096,3,BA,A,update,6,714425,1
4096,3,BA,A,update,7,752442,1
4096,3,BA,A,watch_init,0,2431889,1
```
### c1710-previous/gamma
```csv
run,op,cycle,ns
n4096-p0-cfmd,seed,-1,49558933
n4096-p0-cfmd,join,0,4226189
n4096-p0-cfmd,anti,0,1619557
n4096-p0-cfmd,mixed,0,963470
n4096-p0-cfmd,join,1,3312303
n4096-p0-cfmd,anti,1,1604975
n4096-p0-cfmd,mixed,1,828497
n4096-p0-cfmd,join,2,3247406
n4096-p0-cfmd,anti,2,1573678
n4096-p0-cfmd,mixed,2,824000
n4096-p0-cfmd,join,3,3259505
n4096-p0-cfmd,anti,3,1534028
n4096-p0-cfmd,mixed,3,1094247
n4096-p0-cfmd,join,4,3315789
n4096-p0-cfmd,anti,4,1543302
n4096-p0-cfmd,mixed,4,1209260
n4096-p0-cfmd,join,5,3447207
n4096-p0-cfmd,anti,5,1662201
n4096-p0-cfmd,mixed,5,1180426
n4096-p0-cfmd,join,6,8058645
n4096-p0-cfmd,anti,6,1711145
n4096-p0-cfmd,mixed,6,1357533
n4096-p0-cfmd,join,7,3576141
n4096-p0-cfmd,anti,7,1619957
n4096-p0-cfmd,mixed,7,978412
n4096-p0-cfmd,reopen,-1,22859104
n4096-p0-cfmd,left,-1,606823
n4096-p0-cfmd,right,-1,236857
n4096-p0-cfmd,final_join,-1,3509931
n4096-p0-cfmd,final_anti,-1,1694390
n4096-p0-cfmd,history_admit,-1,108183
n4096-p0-cfmd,history_left,-1,616598
n4096-p0-cfmd,history_right,-1,371619
n4096-p0-cfmd,history_join,-1,4292899
n4096-p0-cfmd,history_anti,-1,1606328
n4096-p0-cfmd,receipts,-1,31007
n4096-p0-sqlite,seed,-1,143449620
n4096-p0-sqlite,join,0,20023758
n4096-p0-sqlite,anti,0,1800219
n4096-p0-sqlite,mixed,0,2581935
n4096-p0-sqlite,join,1,3808691
n4096-p0-sqlite,anti,1,1623052
n4096-p0-sqlite,mixed,1,1389321
n4096-p0-sqlite,join,2,3951636
n4096-p0-sqlite,anti,2,1561560
n4096-p0-sqlite,mixed,2,1396181
n4096-p0-sqlite,join,3,3432294
n4096-p0-sqlite,anti,3,1613718
n4096-p0-sqlite,mixed,3,1529201
n4096-p0-sqlite,join,4,3749031
n4096-p0-sqlite,anti,4,1532155
n4096-p0-sqlite,mixed,4,1258564
n4096-p0-sqlite,join,5,3809883
n4096-p0-sqlite,anti,5,1788191
n4096-p0-sqlite,mixed,5,1325704
n4096-p0-sqlite,join,6,3570182
n4096-p0-sqlite,anti,6,1560828
n4096-p0-sqlite,mixed,6,1226475
n4096-p0-sqlite,join,7,3813138
n4096-p0-sqlite,anti,7,1574689
n4096-p0-sqlite,mixed,7,1521089
n4096-p0-sqlite,reopen,-1,25172024
n4096-p0-sqlite,left,-1,678311
n4096-p0-sqlite,right,-1,237057
n4096-p0-sqlite,final_join,-1,3712466
n4096-p0-sqlite,final_anti,-1,1559997
n4096-p0-sqlite,history_admit,-1,433452
n4096-p0-sqlite,history_left,-1,697700
n4096-p0-sqlite,history_right,-1,259130
n4096-p0-sqlite,history_join,-1,4636877
n4096-p0-sqlite,history_anti,-1,1962744
n4096-p0-sqlite,receipts,-1,103856
n4096-p1-cfmd,seed,-1,49189443
n4096-p1-cfmd,join,0,4586376
n4096-p1-cfmd,anti,0,1847538
n4096-p1-cfmd,mixed,0,950740
n4096-p1-cfmd,join,1,3472271
n4096-p1-cfmd,anti,1,1592104
n4096-p1-cfmd,mixed,1,886774
n4096-p1-cfmd,join,2,3689698
n4096-p1-cfmd,anti,2,1794208
n4096-p1-cfmd,mixed,2,876638
n4096-p1-cfmd,join,3,3634214
n4096-p1-cfmd,anti,3,1621838
n4096-p1-cfmd,mixed,3,799522
n4096-p1-cfmd,join,4,3563848
n4096-p1-cfmd,anti,4,1919005
n4096-p1-cfmd,mixed,4,868977
n4096-p1-cfmd,join,5,3329467
n4096-p1-cfmd,anti,5,1629891
n4096-p1-cfmd,mixed,5,931250
n4096-p1-cfmd,join,6,3843429
n4096-p1-cfmd,anti,6,1629230
n4096-p1-cfmd,mixed,6,938391
n4096-p1-cfmd,join,7,3747265
n4096-p1-cfmd,anti,7,1581638
n4096-p1-cfmd,mixed,7,774073
n4096-p1-cfmd,reopen,-1,22947845
n4096-p1-cfmd,left,-1,571720
n4096-p1-cfmd,right,-1,213651
n4096-p1-cfmd,final_join,-1,3374544
n4096-p1-cfmd,final_anti,-1,1750242
n4096-p1-cfmd,history_admit,-1,207232
n4096-p1-cfmd,history_left,-1,726252
n4096-p1-cfmd,history_right,-1,239229
n4096-p1-cfmd,history_join,-1,4086915
n4096-p1-cfmd,history_anti,-1,2197925
n4096-p1-cfmd,receipts,-1,38388
n4096-p1-sqlite,seed,-1,64705358
n4096-p1-sqlite,join,0,4524347
n4096-p1-sqlite,anti,0,1784565
n4096-p1-sqlite,mixed,0,1826759
n4096-p1-sqlite,join,1,3711074
n4096-p1-sqlite,anti,1,1767810
n4096-p1-sqlite,mixed,1,1747329
n4096-p1-sqlite,join,2,3773447
n4096-p1-sqlite,anti,2,1666368
n4096-p1-sqlite,mixed,2,1224192
n4096-p1-sqlite,join,3,3472755
n4096-p1-sqlite,anti,3,1752617
n4096-p1-sqlite,mixed,3,1300007
n4096-p1-sqlite,join,4,3471183
n4096-p1-sqlite,anti,4,1610183
n4096-p1-sqlite,mixed,4,1296331
n4096-p1-sqlite,join,5,3523131
n4096-p1-sqlite,anti,5,1805696
n4096-p1-sqlite,mixed,5,1249981
n4096-p1-sqlite,join,6,3239685
n4096-p1-sqlite,anti,6,1665706
n4096-p1-sqlite,mixed,6,1421108
n4096-p1-sqlite,join,7,3421257
n4096-p1-sqlite,anti,7,1645806
n4096-p1-sqlite,mixed,7,1172925
n4096-p1-sqlite,reopen,-1,22346783
n4096-p1-sqlite,left,-1,564700
n4096-p1-sqlite,right,-1,218058
n4096-p1-sqlite,final_join,-1,3574789
n4096-p1-sqlite,final_anti,-1,1536252
n4096-p1-sqlite,history_admit,-1,120402
n4096-p1-sqlite,history_left,-1,679011
n4096-p1-sqlite,history_right,-1,254232
n4096-p1-sqlite,history_join,-1,4475714
n4096-p1-sqlite,history_anti,-1,1778476
n4096-p1-sqlite,receipts,-1,35403
n4096-p2-cfmd,seed,-1,52547913
n4096-p2-cfmd,join,0,5730576
n4096-p2-cfmd,anti,0,1631142
n4096-p2-cfmd,mixed,0,895486
n4096-p2-cfmd,join,1,3272480
n4096-p2-cfmd,anti,1,1567176
n4096-p2-cfmd,mixed,1,823388
n4096-p2-cfmd,join,2,3257217
n4096-p2-cfmd,anti,2,1557592
n4096-p2-cfmd,mixed,2,800724
n4096-p2-cfmd,join,3,3247273
n4096-p2-cfmd,anti,3,1528619
n4096-p2-cfmd,mixed,3,874225
n4096-p2-cfmd,join,4,3237918
n4096-p2-cfmd,anti,4,1639926
n4096-p2-cfmd,mixed,4,892502
n4096-p2-cfmd,join,5,12626545
n4096-p2-cfmd,anti,5,1583702
n4096-p2-cfmd,mixed,5,4120516
n4096-p2-cfmd,join,6,3473873
n4096-p2-cfmd,anti,6,1725324
n4096-p2-cfmd,mixed,6,1217962
n4096-p2-cfmd,join,7,3340944
n4096-p2-cfmd,anti,7,1672225
n4096-p2-cfmd,mixed,7,964320
n4096-p2-cfmd,reopen,-1,21371434
n4096-p2-cfmd,left,-1,591440
n4096-p2-cfmd,right,-1,214743
n4096-p2-cfmd,final_join,-1,3305250
n4096-p2-cfmd,final_anti,-1,1589670
n4096-p2-cfmd,history_admit,-1,119860
n4096-p2-cfmd,history_left,-1,624318
n4096-p2-cfmd,history_right,-1,261493
n4096-p2-cfmd,history_join,-1,3290348
n4096-p2-cfmd,history_anti,-1,1636250
n4096-p2-cfmd,receipts,-1,29634
n4096-p2-sqlite,seed,-1,66832081
n4096-p2-sqlite,join,0,4946037
n4096-p2-sqlite,anti,0,2216022
n4096-p2-sqlite,mixed,0,1392764
n4096-p2-sqlite,join,1,3741416
n4096-p2-sqlite,anti,1,1684793
n4096-p2-sqlite,mixed,1,1239474
n4096-p2-sqlite,join,2,3963990
n4096-p2-sqlite,anti,2,1679786
n4096-p2-sqlite,mixed,2,1196779
n4096-p2-sqlite,join,3,3612201
n4096-p2-sqlite,anti,3,1658905
n4096-p2-sqlite,mixed,3,1315518
n4096-p2-sqlite,join,4,3344229
n4096-p2-sqlite,anti,4,1652284
n4096-p2-sqlite,mixed,4,1159544
n4096-p2-sqlite,join,5,3518921
n4096-p2-sqlite,anti,5,1570091
n4096-p2-sqlite,mixed,5,1216279
n4096-p2-sqlite,join,6,3293172
n4096-p2-sqlite,anti,6,1546735
n4096-p2-sqlite,mixed,6,1369439
n4096-p2-sqlite,join,7,3849468
n4096-p2-sqlite,anti,7,1563771
n4096-p2-sqlite,mixed,7,1381958
n4096-p2-sqlite,reopen,-1,22870900
n4096-p2-sqlite,left,-1,708425
n4096-p2-sqlite,right,-1,234212
n4096-p2-sqlite,final_join,-1,3770580
n4096-p2-sqlite,final_anti,-1,1746957
n4096-p2-sqlite,history_admit,-1,111607
n4096-p2-sqlite,history_left,-1,789657
n4096-p2-sqlite,history_right,-1,252380
n4096-p2-sqlite,history_join,-1,3931762
n4096-p2-sqlite,history_anti,-1,1918054
n4096-p2-sqlite,receipts,-1,35112
n4096-p3-cfmd,seed,-1,48323010
n4096-p3-cfmd,join,0,3754275
n4096-p3-cfmd,anti,0,1722520
n4096-p3-cfmd,mixed,0,1060435
n4096-p3-cfmd,join,1,3964651
n4096-p3-cfmd,anti,1,1587277
n4096-p3-cfmd,mixed,1,1208417
n4096-p3-cfmd,join,2,3494465
n4096-p3-cfmd,anti,2,1673566
n4096-p3-cfmd,mixed,2,832482
n4096-p3-cfmd,join,3,3280453
n4096-p3-cfmd,anti,3,1816101
n4096-p3-cfmd,mixed,3,1166944
n4096-p3-cfmd,join,4,3450759
n4096-p3-cfmd,anti,4,1728820
n4096-p3-cfmd,mixed,4,847845
n4096-p3-cfmd,join,5,3941687
n4096-p3-cfmd,anti,5,1686145
n4096-p3-cfmd,mixed,5,1067445
n4096-p3-cfmd,join,6,3653574
n4096-p3-cfmd,anti,6,1550601
n4096-p3-cfmd,mixed,6,851260
n4096-p3-cfmd,join,7,3766274
n4096-p3-cfmd,anti,7,1558133
n4096-p3-cfmd,mixed,7,860404
n4096-p3-cfmd,reopen,-1,21706679
n4096-p3-cfmd,left,-1,558630
n4096-p3-cfmd,right,-1,214492
n4096-p3-cfmd,final_join,-1,3385982
n4096-p3-cfmd,final_anti,-1,1883162
n4096-p3-cfmd,history_admit,-1,102003
n4096-p3-cfmd,history_left,-1,637229
n4096-p3-cfmd,history_right,-1,294473
n4096-p3-cfmd,history_join,-1,3722137
n4096-p3-cfmd,history_anti,-1,1784583
n4096-p3-cfmd,receipts,-1,35623
n4096-p3-sqlite,seed,-1,64959675
n4096-p3-sqlite,join,0,4161909
n4096-p3-sqlite,anti,0,1846767
n4096-p3-sqlite,mixed,0,1716571
n4096-p3-sqlite,join,1,4248288
n4096-p3-sqlite,anti,1,1741568
n4096-p3-sqlite,mixed,1,1273164
n4096-p3-sqlite,join,2,3650549
n4096-p3-sqlite,anti,2,1719715
n4096-p3-sqlite,mixed,2,1433375
n4096-p3-sqlite,join,3,3442225
n4096-p3-sqlite,anti,3,1600156
n4096-p3-sqlite,mixed,3,1835049
n4096-p3-sqlite,join,4,3542737
n4096-p3-sqlite,anti,4,1735329
n4096-p3-sqlite,mixed,4,1432144
n4096-p3-sqlite,join,5,3591731
n4096-p3-sqlite,anti,5,1928210
n4096-p3-sqlite,mixed,5,1279263
n4096-p3-sqlite,join,6,3708346
n4096-p3-sqlite,anti,6,1851424
n4096-p3-sqlite,mixed,6,1421377
n4096-p3-sqlite,join,7,3400212
n4096-p3-sqlite,anti,7,1865645
n4096-p3-sqlite,mixed,7,1357421
n4096-p3-sqlite,reopen,-1,23352513
n4096-p3-sqlite,left,-1,588955
n4096-p3-sqlite,right,-1,219800
n4096-p3-sqlite,final_join,-1,3741136
n4096-p3-sqlite,final_anti,-1,1616951
n4096-p3-sqlite,history_admit,-1,124057
n4096-p3-sqlite,history_left,-1,738551
n4096-p3-sqlite,history_right,-1,273902
n4096-p3-sqlite,history_join,-1,4206034
n4096-p3-sqlite,history_anti,-1,1826105
n4096-p3-sqlite,receipts,-1,39570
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
