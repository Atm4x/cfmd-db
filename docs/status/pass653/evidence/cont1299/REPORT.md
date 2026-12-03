# CONT1299 — eager exact admission, lazy immutable view

UTC начала 2026-12-03T17:56:38+00:00, cut 2026-12-03T18:16:38.186569+00:00, wall clock 1200s. Exact release candidate c1702 ; comparator c1701; exact ZDM c1700 retained as verified original. Candidate targeted regression green; full original ZDM rerun reported separately if completed. PASS653 SQLite gate OPEN (6/7 on original reference).

## Сопоставимость и полный N4096
Rust 1.100.0 offline --locked release -j2 (test release -j1), SQLite 3.46.1 C -O3, 4 AB/BA CPU0, 8 cycles of which 2 warm-ups, original exact scalar effect/ρ and Γ/Bag output oracles. Same page-cache conditions; reopen measured warm OS cache, new runtime. WAL/FULL, no autocheckpoint close. Separate runtime windows without compilation or instrumentation. None of the SQLite diagnostics replaces CFMD causal/typed custody guarantees.

c1702 pair window 2026-12-03T18:03:22Z → 2026-12-03T18:03:32Z. Exact process statuses {'release': '0', 'scalar-sqlite': '0', 'gamma-sqlite': '0', 'scalar-previous': '0', 'gamma-previous': '0', 'scope-tests': '0'}; six scope integration targets 28/28, exit 0. c1701/c1700 direct 31 operations also valid with independent 4-pair matching. CONT1125 historical only, not a substitute for this comparison.

| Operation | SQLite ms | c1702 ms | c1702/SQLite paired min–max | c1701 paired ms | c1702/c1701 paired | previous CONT c1700 direct paired | c1700/SQLite fresh baseline |
|---|---:|---:|---:|---:|---:|---:|---:|
| Γ/Bag historical admission | 3.9029 | 0.1055 | 0.027× [0.026–0.031] | 0.1556 | 0.877× [0.099–2.703] | 1.117× [0.745–5.661] | 0.029× [0.027–0.046] |
| Γ/Bag historical right | 0.3020 | 0.2787 | 0.921× [0.691–0.976] | 0.3263 | 0.927× [0.632–1.056] | 1.024× [0.845–1.086] | 0.870× [0.534–0.889] |
| Γ/Bag historical left | 1.0210 | 0.7250 | 0.739× [0.638–0.790] | 0.7078 | 1.154× [0.876–1.482] | 1.003× [0.948–1.277] | 0.773× [0.481–0.808] |
| Γ/Bag receipts | 0.0226 | 0.0333 | 1.356× [1.118–1.669] | 0.0428 | 1.069× [0.622–2.451] | 0.617× [0.194–1.062] | 1.612× [1.233–3.131] |
| Delta | 0.0242 | 0.0309 | 1.245× [0.961–1.454] | 0.0268 | 1.121× [0.997–1.252] | 1.094× [0.907–1.137] | 1.157× [1.149–1.174] |
| Γ/Bag final antijoin | 1.1467 | 1.5226 | 1.328× [1.126–1.440] | 1.7534 | 0.979× [0.931–1.004] | 1.003× [0.942–1.153] | 1.300× [1.235–1.353] |
| Γ/Bag seed | 59.3040 | 63.6847 | 1.082× [1.047–1.157] | 66.6872 | 1.053× [1.031–1.107] | 0.955× [0.927–1.017] | 1.113× [0.975–1.335] |
| Γ/Bag historical join | 2.0915 | 3.1550 | 1.494× [1.391–1.758] | 3.4267 | 1.011× [0.985–1.068] | 1.102× [0.995–1.173] | 1.503× [1.458–1.536] |
| Γ/Bag left scan | 0.4985 | 0.6116 | 1.227× [1.110–1.593] | 0.5828 | 1.128× [0.176–1.167] | 1.058× [0.878–1.209] | 1.185× [1.091–1.237] |
| Γ/Bag final join | 2.2053 | 3.0451 | 1.393× [1.311–1.561] | 3.1016 | 1.017× [0.421–1.062] | 1.032× [0.840–1.085] | 1.416× [1.332–1.487] |
| History | 0.8179 | 1.0165 | 1.248× [1.151–1.379] | 0.9248 | 0.981× [0.843–1.034] | 1.099× [0.920–1.686] | 1.021× [0.934–1.107] |
| Γ/Bag right scan | 0.1860 | 0.2191 | 1.175× [0.975–1.234] | 0.2994 | 0.773× [0.493–1.267] | 1.010× [0.955–1.039] | 1.218× [1.183–1.258] |
| Γ/Bag historical antijoin | 1.1758 | 1.7334 | 1.468× [1.386–1.756] | 1.9071 | 1.072× [0.787–1.212] | 1.020× [0.948–1.116] | 1.447× [1.327–1.528] |
| Γ/Bag join | 2.0978 | 3.4202 | 1.631× [1.523–1.711] | 3.6256 | 1.012× [0.951–1.154] | 1.047× [0.974–1.343] | 1.676× [1.542–1.730] |
| Retry | 0.0174 | 0.0290 | 1.676× [1.237–2.026] | 0.0242 | 1.154× [1.024–1.320] | 1.085× [0.986–1.176] | 1.500× [1.490–1.520] |
| Γ/Bag antijoin | 1.1851 | 1.5738 | 1.341× [1.255–1.382] | 1.6883 | 1.003× [0.971–1.331] | 1.028× [0.898–2.321] | 1.338× [1.288–1.376] |
| Delete | 0.5720 | 1.4001 | 2.517× [1.263–2.889] | 1.1022 | 1.033× [0.937–1.078] | 0.970× [0.936–1.122] | 1.860× [1.780–2.302] |
| Γ/Bag mixed transaction | 0.6990 | 1.3274 | 1.924× [1.608–1.975] | 1.5356 | 1.111× [0.749–1.376] | 1.081× [0.854–3.858] | 1.732× [1.470–2.262] |
| Insert | 0.6463 | 1.3798 | 2.226× [1.250–2.583] | 1.2633 | 0.986× [0.923–1.133] | 1.082× [0.892–1.193] | 2.047× [1.852–2.185] |
| Update | 0.5724 | 1.3151 | 2.072× [1.073–2.704] | 1.1131 | 1.087× [0.779–1.269] | 1.028× [0.943–1.192] | 2.058× [1.788–2.332] |
| Scalar mixed transaction | 0.5764 | 1.5223 | 2.416× [1.320–3.496] | 1.3469 | 1.021× [0.844–1.223] | 1.035× [0.979–1.168] | 2.260× [2.081–2.409] |
| Redo | 0.5393 | 1.4105 | 2.474× [1.258–3.433] | 1.2826 | 0.949× [0.789–1.148] | 1.069× [0.933–1.149] | 1.963× [1.678–2.756] |
| Inverse | 0.5424 | 1.4068 | 2.723× [1.189–2.945] | 1.1711 | 1.083× [0.873–1.153] | 1.100× [0.953–1.291] | 2.025× [1.881–2.505] |
| Ordered top with ties | 0.3752 | 0.3273 | 0.889× [0.626–1.116] | 0.3058 | 0.999× [0.943–1.019] | 1.032× [0.926–1.204] | 0.866× [0.826–0.934] |
| Filter | 0.1469 | 0.4126 | 2.800× [1.489–3.272] | 0.4046 | 0.947× [0.789–1.052] | 1.023× [0.962–1.040] | 2.809× [2.547–3.162] |
| Scalar seed | 50.3983 | 128.5948 | 2.448× [2.303–3.034] | 149.0470 | 0.764× [0.349–0.858] | 0.523× [0.383–1.812] | 4.515× [4.202–4.698] |
| Point | 0.0052 | 0.0299 | 5.900× [3.039–7.080] | 0.0278 | 1.026× [0.718–1.396] | 1.056× [0.902–1.181] | 5.270× [4.540–5.814] |
| Watch init | 0.4833 | 2.8499 | 5.193× [1.682–6.687] | 2.2511 | 0.940× [0.394–1.020] | 0.976× [0.607–1.558] | 5.378× [4.323–12.890] |
| Γ/Bag reopen | 1.2665 | 22.2800 | 17.074× [15.556–18.556] | 22.4828 | 1.052× [0.226–1.239] | 1.092× [0.920–1.291] | 17.443× [12.469–19.305] |
| Historical point | 0.0141 | 0.4990 | 30.397× [5.212–37.098] | 0.2625 | 0.991× [0.899–1.099] | 1.066× [0.220–2.713] | 25.948× [19.814–41.979] |
| Scalar reopen | 1.3349 | 39.5274 | 29.232× [2.397–35.619] | 38.7007 | 0.898× [0.714–1.009] | 1.037× [0.811–1.270] | 30.533× [28.420–32.662] |
Порог 1.5×: медианы 15/31; все четыре пары на операцию 10/31.
Порог 3×: медианы 26/31; все четыре пары на операцию 22/31.

### N4096 process resource evidence, plain release
- c1702-sqlite/scalar/A peak process RSS KiB samples [35816, 35896, 35816, 35936]; (CPU user,sys) s [(0.14, 0.03), (0.15, 0.06), (0.15, 0.03), (0.13, 0.02)].
- c1702-sqlite/scalar/B peak process RSS KiB samples [2304, 2304, 2304, 2304]; (CPU user,sys) s [(0.04, 0.0), (0.04, 0.05), (0.02, 0.01), (0.03, 0.0)].
- c1702-sqlite/gamma/cfmd peak process RSS KiB samples [31180, 31744, 31432, 31584]; (CPU user,sys) s not recorded in Γ timing harness.
- c1702-sqlite/gamma/sqlite peak process RSS KiB samples [3100, 3132, 3136, 3132]; (CPU user,sys) s not recorded in Γ timing harness.
- c1702-previous/scalar/A peak process RSS KiB samples [35832, 36144, 35664, 35816]; (CPU user,sys) s [(0.12, 0.02), (0.16, 0.02), (0.14, 0.01), (0.13, 0.02)].
- c1702-previous/scalar/B peak process RSS KiB samples [36704, 37128, 37040, 37168]; (CPU user,sys) s [(0.3, 0.03), (0.2, 0.01), (0.19, 0.0), (0.17, 0.02)].
- c1702-previous/gamma/cfmd peak process RSS KiB samples [31588, 31848, 31436, 31648]; (CPU user,sys) s not recorded in Γ timing harness.
- c1702-previous/gamma/sqlite peak process RSS KiB samples [31748, 31588, 31480, 31432]; (CPU user,sys) s not recorded in Γ timing harness.
- c1701-previous/scalar/A peak process RSS KiB samples [35640, 35868, 35800, 35788]; (CPU user,sys) s [(0.21, 0.02), (0.19, 0.01), (0.25, 0.03), (0.18, 0.01)].
- c1701-previous/scalar/B peak process RSS KiB samples [35752, 35560, 35780, 35704]; (CPU user,sys) s [(0.23, 0.03), (0.25, 0.01), (0.21, 0.04), (0.24, 0.01)].
- c1701-previous/gamma/cfmd peak process RSS KiB samples [31696, 31432, 31484, 31476]; (CPU user,sys) s not recorded in Γ timing harness.
- c1701-previous/gamma/sqlite peak process RSS KiB samples [31536, 31132, 31536, 31544]; (CPU user,sys) s not recorded in Γ timing harness.
- results/scalar/A peak process RSS KiB samples [35928, 35924, 35524, 35760]; (CPU user,sys) s [(0.24, 0.02), (0.23, 0.01), (0.23, 0.01), (0.24, 0.05)].
- results/scalar/B peak process RSS KiB samples [2304, 2304, 2304, 2304]; (CPU user,sys) s [(0.03, 0.01), (0.02, 0.01), (0.03, 0.0), (0.03, 0.0)].
- results/gamma/cfmd peak process RSS KiB samples [31608, 31712, 31556, 31712]; (CPU user,sys) s not recorded in Γ timing harness.
- results/gamma/sqlite peak process RSS KiB samples [3128, 3132, 3132, 3140]; (CPU user,sys) s not recorded in Γ timing harness.
- c1702-c1700/scalar/A peak process RSS KiB samples [35648, 35620, 35840, 35552]; (CPU user,sys) s [(0.41, 0.05), (0.14, 0.01), (0.14, 0.01), (0.16, 0.01)].
- c1702-c1700/scalar/B peak process RSS KiB samples [35640, 35780, 35868, 35820]; (CPU user,sys) s [(0.24, 0.04), (0.23, 0.02), (0.22, 0.02), (0.4, 0.04)].
- c1702-c1700/gamma/cfmd peak process RSS KiB samples [31628, 31560, 31476, 31388]; (CPU user,sys) s not recorded in Γ timing harness.
- c1702-c1700/gamma/sqlite peak process RSS KiB samples [31468, 31492, 31628, 31496]; (CPU user,sys) s not recorded in Γ timing harness.

## Изменение и проверка
Eager checked admission derives relation lifecycle cardinalities from persistent counts and verifies raw authority/removals/duplicate rules. Copies instead of full scalar prefix clones are persistent ordered map ancestry, and valid empty geometry is still refused. Candidate query materialization is lazy and binds an immutable stage root once; existing exact commit/WAL route still reconciles on the original complete plan; causal prefix only serialized when receipt demand exists. Distinct from skipping validation or changing file formats. For single same-relation birth batches K, incremental admission no longer traverses cumulative staged row payloads; other raw edge/death coordinate validation remains exact and is not claimed bounded by O(K log K) universally. No new fallback/SQL routing.
Independent integration cont1702_lazy_stage_view_preserves_captured_prefix_and_exact_death: 32 births, rejected partial/duplicate stage, immutable previously captured causal prefix and subsequent exact view, original mixed birth/death and cold reopen. Added to full suite for source-causal, rowless reissue, speculative query, newborn scalar, derive graph and cascade. Prior original ZDM exact c1700 certification remains unchanged; renewed 72-crash/original ZDM suite for c1702 is not implied by 28 targeted tests.
CPU allocator source diagnosis from CONT1298: 1.088B instructions on stage inclusive among 2.195B (49.58%); 264,192 raw cloned rows and 260,096 unused causal prefix cloned rows in exact fixture, verified triangular sums. Baseline RSS measured separately from rustc (~2.17 GiB) and Heaptrack overhead. Changed numerical allocation count/run and isolated large heap attribution pending if not separately demonstrated below.

## Large RSS / public entry point
Separate Scalar authoritative typed seed, steady 5 point values and count, cold runtime replay via fresh process. Batch128, value=id%64, same exact relational fixture/index/effects with WAL/FULL and no checkpoint-on-close on SQLite. OS file cache warm across matched seed→reopen, not flushed. Phase sampling 10ms RSS/io, 50ms smaps PSS (10ms steady), OS wait4 Linux HWM (rather than sample peak only), 4 GiB RSS abort, 6 GiB RLIMIT_AS, host 1.5 GiB MemAvailable, disk 3 GiB free, 600s/process. Not cgroup certification. Phase maxima for different fields are separate, not additive. Steady is last proc sample before phase ends; count is separate. Files list logical sizes; no large ΓB or large allocator trace conclusion before actual completed sample/attribution.

| Engine | N | Phase | exit/oracle | abort | wall seconds | RSS HWM KiB | phase RSS anon/file/shm KiB | phase PSS anon/file/shm KiB | steady RSS KiB | persisted size bytes |
|---|---:|---|---|---|---:|---:|---:|---:|---:|---|
| large-base | 1000000 | reopen | 0/True | — | 64.087 | 2427892 | 2279280/16844/0 | 2279072/16238/0 | 2297108 | main.db:293661957 |
| large-base | 1000000 | seed | 0/True | — | 136.867 | 2968736 | 2817872/18528/0 | 2816928/17930/0 | 2836284 | main.db:293661957 |
| large-base | 131072 | reopen | 0/True | — | 3.462 | 333520 | 298228/17028/0 | 296424/16434/0 | 316424 | main.db:38515760 |
| large-base | 131072 | seed | 0/True | — | 11.280 | 406132 | 370032/19072/0 | 369108/18474/0 | 389312 | main.db:38515760 |
| large-base | 32768 | reopen | 0/True | — | 0.590 | 97860 | 75168/17024/0 | 75344/16430/0 | 93728 | main.db:9650480 |
| large-base | 32768 | seed | 0/True | — | 2.307 | 116272 | 93476/18736/0 | 91620/18138/0 | 112616 | main.db:9650480 |
| large-base | 4096 | reopen | 0/True | — | 0.146 | 28672 | 9408/16716/0 | —/—/— | 28048 | main.db:1231440 |
| large-base | 4096 | seed | 0/True | — | 0.362 | 31936 | 12524/18896/0 | 10560/18298/0 | 31768 | main.db:1231440 |
| large-current | 1000000 | reopen | 0/True | — | 64.467 | 2428016 | 2279128/16856/0 | 2278352/16262/0 | 2297056 | main.db:293661957 |
| large-current | 1000000 | seed | 0/True | — | 106.752 | 2968744 | 2818100/18920/0 | 2817468/18322/0 | 2836372 | main.db:293661957 |
| large-current | 131072 | reopen | 0/True | — | 3.327 | 333596 | 297924/17048/0 | 297936/16454/0 | 316436 | main.db:38515760 |
| large-current | 131072 | seed | 0/True | — | 7.151 | 405912 | 370252/18968/0 | 369684/18370/0 | 389284 | main.db:38515760 |
| large-current | 32768 | reopen | 0/True | — | 0.626 | 97864 | 75060/16856/0 | 71376/16262/0 | 93612 | main.db:9650480 |
| large-current | 32768 | seed | 0/True | — | 1.677 | 116512 | 93324/18912/0 | 90956/18314/0 | 112808 | main.db:9650480 |
| large-current | 4096 | reopen | 0/True | — | 0.142 | 29228 | 9968/17112/0 | —/—/— | 28416 | main.db:1231440 |
| large-current | 4096 | seed | 0/True | — | 0.246 | 31676 | 12512/18940/0 | 9900/18342/0 | 31752 | main.db:1231440 |
| large-sqlite | 1000000 | reopen | 0/True | — | 0.242 | 7396 | 272/2172/0 | 272/1431/0 | 2876 | main.db-wal:476787032, main.db-shm:950272, main.db:4096 |
| large-sqlite | 1000000 | seed | 0/True | — | 13.082 | 7392 | 2708/2596/0 | 2708/1941/0 | 5304 | main.db-wal:476787032, main.db-shm:950272, main.db:4096 |
| large-sqlite | 131072 | reopen | 0/True | — | 0.134 | 7392 | 268/1372/0 | —/—/— | 2036 | main.db-wal:61334472, main.db-shm:131072, main.db:4096 |
| large-sqlite | 131072 | seed | 0/True | — | 1.683 | 7388 | 2688/1796/0 | 2688/1141/0 | 4484 | main.db-wal:61334472, main.db-shm:131072, main.db:4096 |
| large-sqlite | 32768 | reopen | 0/True | — | 0.111 | 7304 | 180/1124/0 | —/—/— | 1944 | main.db-wal:14761992, main.db-shm:32768, main.db:4096 |
| large-sqlite | 32768 | seed | 0/True | — | 0.517 | 7096 | 2440/1692/0 | 2164/1044/0 | 4200 | main.db-wal:14761992, main.db-shm:32768, main.db:4096 |
| large-sqlite | 4096 | reopen | 0/True | — | 0.112 | 7092 | 164/1016/0 | —/—/— | 1940 | main.db-wal:1718072, main.db-shm:32768, main.db:4096 |
| large-sqlite | 4096 | seed | 0/True | — | 0.159 | 7084 | 576/1692/0 | 576/1044/0 | 2280 | main.db-wal:1718072, main.db-shm:32768, main.db:4096 |

Unlisted 4096/32768/131072/1000000 cells are pending, not extrapolated. Recorded /proc per process IO bytes and user/sys seconds (fixture creation not included in seed phase; runtime HWM remains whole process). Raw finished measurement summaries:

<details><summary>base-1000000/reopen.json</summary>

```json
{
  "binary": "large-base",
  "mode": "reopen",
  "n": 1000000,
  "utc": "2026-12-03T18:11:06.030337+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 2427892,
  "cpu_user": 47.893291,
  "cpu_sys": 3.723764,
  "wall_s": 64.08709437700008,
  "events": [
    [
      0.0022750480002287077,
      "begin",
      "reopen"
    ],
    [
      59.47988545199996,
      "end",
      "reopen"
    ],
    [
      59.47989103000009,
      "begin",
      "steady"
    ],
    [
      59.59528894699997,
      "end",
      "steady"
    ],
    [
      59.59529491600006,
      "begin",
      "verify"
    ],
    [
      60.3371539740001,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "reopen": 59.47761040399973,
    "steady": 0.115397916999882,
    "verify": 0.7418590580000455
  },
  "phase_max": {
    "reopen": {
      "VmHWM": 2296124,
      "VmRSS": 2296124,
      "RssAnon": 2279280,
      "RssFile": 16844,
      "RssShmem": 0,
      "rchar": 293658583,
      "wchar": 19,
      "read_bytes": 1814528,
      "write_bytes": 0,
      "Pss": 2295308,
      "Pss_Anon": 2279072,
      "Pss_File": 16238,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 2297108,
      "VmRSS": 2297108,
      "RssAnon": 2279280,
      "RssFile": 17828,
      "RssShmem": 0,
      "rchar": 293658839,
      "wchar": 129,
      "read_bytes": 1843200,
      "write_bytes": 0,
      "Pss": 2296496,
      "Pss_Anon": 2279280,
      "Pss_File": 17216,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 2428056,
      "VmRSS": 2428056,
      "RssAnon": 2409656,
      "RssFile": 18400,
      "RssShmem": 0,
      "rchar": 293658839,
      "wchar": 239,
      "read_bytes": 1843200,
      "write_bytes": 0,
      "Pss": 2427444,
      "Pss_Anon": 2409656,
      "Pss_File": 17788,
      "Pss_Shmem": 0
    },
    "between": {
      "VmHWM": 2427892,
      "VmRSS": 2404616,
      "RssAnon": 2386216,
      "RssFile": 18400,
      "RssShmem": 0,
      "rchar": 293658839,
      "wchar": 270,
      "read_bytes": 1843200,
      "write_bytes": 0,
      "Pss": 2404004,
      "Pss_Anon": 2386216,
      "Pss_File": 17797,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 2296124,
      "VmRSS": 2296124,
      "RssAnon": 2279280,
      "RssFile": 16844,
      "RssShmem": 0,
      "rchar": 293658583,
      "wchar": 19,
      "read_bytes": 1814528,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 2297108,
      "VmRSS": 2297108,
      "RssAnon": 2279280,
      "RssFile": 17828,
      "RssShmem": 0,
      "rchar": 293658839,
      "wchar": 129,
      "read_bytes": 1843200,
      "write_bytes": 0,
      "Pss": 2296496,
      "Pss_Anon": 2279280,
      "Pss_File": 17216,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 2428056,
      "VmRSS": 2428056,
      "RssAnon": 2409656,
      "RssFile": 18400,
      "RssShmem": 0,
      "rchar": 293658839,
      "wchar": 239,
      "read_bytes": 1843200,
      "write_bytes": 0,
      "Pss": 2427444,
      "Pss_Anon": 2409656,
      "Pss_File": 17788,
      "Pss_Shmem": 0
    }
  },
  "final_sample": {
    "VmHWM": 2427892,
    "VmRSS": 2297816,
    "RssAnon": 2279416,
    "RssFile": 18400,
    "RssShmem": 0,
    "rchar": 293658839,
    "wchar": 270,
    "read_bytes": 1843200,
    "write_bytes": 0,
    "Pss": 2297213,
    "Pss_Anon": 2279416,
    "Pss_File": 17797,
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

<details><summary>base-1000000/seed.json</summary>

```json
{
  "binary": "large-base",
  "mode": "seed",
  "n": 1000000,
  "utc": "2026-12-03T18:08:49.163344+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 2968736,
  "cpu_user": 98.173424,
  "cpu_sys": 8.802714,
  "wall_s": 136.86654060499995,
  "events": [
    [
      0.0033568660001037642,
      "begin",
      "create"
    ],
    [
      0.010605600999952003,
      "end",
      "create"
    ],
    [
      0.010612641000079748,
      "begin",
      "seed"
    ],
    [
      133.41829786000017,
      "end",
      "seed"
    ],
    [
      133.41830402899996,
      "begin",
      "steady"
    ],
    [
      133.52291580600013,
      "end",
      "steady"
    ],
    [
      133.52292027300018,
      "begin",
      "verify"
    ],
    [
      133.8140027899999,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "create": 0.007248734999848239,
    "seed": 133.4076852190001,
    "steady": 0.10461177700017288,
    "verify": 0.29108251699972243
  },
  "phase_max": {
    "create": {
      "VmHWM": 3492,
      "VmRSS": 3492,
      "RssAnon": 380,
      "RssFile": 3112,
      "RssShmem": 0,
      "rchar": 7746,
      "wchar": 19,
      "read_bytes": 491520,
      "write_bytes": 0
    },
    "seed": {
      "VmHWM": 2836284,
      "VmRSS": 2836284,
      "RssAnon": 2817872,
      "RssFile": 18528,
      "RssShmem": 0,
      "rchar": 10819,
      "wchar": 293639010,
      "read_bytes": 1880064,
      "write_bytes": 357621760,
      "Pss": 2834728,
      "Pss_Anon": 2816928,
      "Pss_File": 17930,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 2836284,
      "VmRSS": 2836284,
      "RssAnon": 2817872,
      "RssFile": 18412,
      "RssShmem": 0,
      "rchar": 10819,
      "wchar": 293658349,
      "read_bytes": 1880064,
      "write_bytes": 357646336,
      "Pss": 2835768,
      "Pss_Anon": 2817968,
      "Pss_File": 17800,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 2968648,
      "VmRSS": 2968648,
      "RssAnon": 2950168,
      "RssFile": 18480,
      "RssShmem": 0,
      "rchar": 10819,
      "wchar": 293658459,
      "read_bytes": 1880064,
      "write_bytes": 357646336,
      "Pss": 2968036,
      "Pss_Anon": 2950168,
      "Pss_File": 17868,
      "Pss_Shmem": 0
    },
    "between": {
      "VmHWM": 2968736,
      "VmRSS": 2945340,
      "RssAnon": 2926728,
      "RssFile": 18612,
      "RssShmem": 0,
      "rchar": 10819,
      "wchar": 293658490,
      "read_bytes": 2027520,
      "write_bytes": 357646336,
      "Pss": 2944728,
      "Pss_Anon": 2926728,
      "Pss_File": 18000,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {
      "VmHWM": 3492,
      "VmRSS": 3492,
      "RssAnon": 380,
      "RssFile": 3112,
      "RssShmem": 0,
      "rchar": 7746,
      "wchar": 19,
      "read_bytes": 491520,
      "write_bytes": 0
    },
    "seed": {
      "VmHWM": 2836284,
      "VmRSS": 2836284,
      "RssAnon": 2817872,
      "RssFile": 18412,
      "RssShmem": 0,
      "rchar": 10819,
      "wchar": 293639010,
      "read_bytes": 1880064,
      "write_bytes": 357621760
    },
    "steady": {
      "VmHWM": 2836284,
      "VmRSS": 2836284,
      "RssAnon": 2817872,
      "RssFile": 18412,
      "RssShmem": 0,
      "rchar": 10819,
      "wchar": 293658349,
      "read_bytes": 1880064,
      "write_bytes": 357646336,
      "Pss": 2835768,
      "Pss_Anon": 2817968,
      "Pss_File": 17800,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 2968648,
      "VmRSS": 2968648,
      "RssAnon": 2950168,
      "RssFile": 18480,
      "RssShmem": 0,
      "rchar": 10819,
      "wchar": 293658459,
      "read_bytes": 1880064,
      "write_bytes": 357646336,
      "Pss": 2968036,
      "Pss_Anon": 2950168,
      "Pss_File": 17868,
      "Pss_Shmem": 0
    }
  },
  "final_sample": {
    "VmHWM": 2968736,
    "VmRSS": 2945340,
    "RssAnon": 2926728,
    "RssFile": 18612,
    "RssShmem": 0,
    "rchar": 10819,
    "wchar": 293658490,
    "read_bytes": 2027520,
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

<details><summary>base-131072/reopen.json</summary>

```json
{
  "binary": "large-base",
  "mode": "reopen",
  "n": 131072,
  "utc": "2026-12-03T18:05:28.792605+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 333520,
  "cpu_user": 3.104906,
  "cpu_sys": 0.151776,
  "wall_s": 3.4621816179999314,
  "events": [
    [
      0.002883657999973366,
      "begin",
      "reopen"
    ],
    [
      3.1246613490000072,
      "end",
      "reopen"
    ],
    [
      3.124667068000008,
      "begin",
      "steady"
    ],
    [
      3.2261261419998846,
      "end",
      "steady"
    ],
    [
      3.2261305689999062,
      "begin",
      "verify"
    ],
    [
      3.2595924320000904,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "reopen": 3.121777691000034,
    "steady": 0.10145907399987664,
    "verify": 0.03346186300018417
  },
  "phase_max": {
    "reopen": {
      "VmHWM": 315256,
      "VmRSS": 315256,
      "RssAnon": 298228,
      "RssFile": 17028,
      "RssShmem": 0,
      "rchar": 38512386,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 312858,
      "Pss_Anon": 296424,
      "Pss_File": 16434,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 316424,
      "VmRSS": 316424,
      "RssAnon": 298424,
      "RssFile": 18000,
      "RssShmem": 0,
      "rchar": 38512642,
      "wchar": 124,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 315826,
      "Pss_Anon": 298424,
      "Pss_File": 17402,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 333520,
      "VmRSS": 333520,
      "RssAnon": 315136,
      "RssFile": 18384,
      "RssShmem": 0,
      "rchar": 38512642,
      "wchar": 229,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "between": {
      "VmHWM": 333520,
      "VmRSS": 330444,
      "RssAnon": 312060,
      "RssFile": 18384,
      "RssShmem": 0,
      "rchar": 38512642,
      "wchar": 259,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 329846,
      "Pss_Anon": 312060,
      "Pss_File": 17786,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 315256,
      "VmRSS": 315256,
      "RssAnon": 298228,
      "RssFile": 17028,
      "RssShmem": 0,
      "rchar": 38512386,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 316424,
      "VmRSS": 316424,
      "RssAnon": 298424,
      "RssFile": 18000,
      "RssShmem": 0,
      "rchar": 38512642,
      "wchar": 124,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 315826,
      "Pss_Anon": 298424,
      "Pss_File": 17402,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 333520,
      "VmRSS": 333520,
      "RssAnon": 315136,
      "RssFile": 18384,
      "RssShmem": 0,
      "rchar": 38512642,
      "wchar": 229,
      "read_bytes": 0,
      "write_bytes": 0
    }
  },
  "final_sample": {
    "VmHWM": 333520,
    "VmRSS": 330444,
    "RssAnon": 312060,
    "RssFile": 18384,
    "RssShmem": 0,
    "rchar": 38512642,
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

<details><summary>base-131072/seed.json</summary>

```json
{
  "binary": "large-base",
  "mode": "seed",
  "n": 131072,
  "utc": "2026-12-03T18:05:17.512494+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 406132,
  "cpu_user": 8.371821,
  "cpu_sys": 1.116855,
  "wall_s": 11.279658759000085,
  "events": [
    [
      0.0026380940000763076,
      "begin",
      "create"
    ],
    [
      0.006299366000121154,
      "end",
      "create"
    ],
    [
      0.006303462000005311,
      "begin",
      "seed"
    ],
    [
      10.755429476000018,
      "end",
      "seed"
    ],
    [
      10.755435576000082,
      "begin",
      "steady"
    ],
    [
      10.855890588000193,
      "end",
      "steady"
    ],
    [
      10.855894143000114,
      "begin",
      "verify"
    ],
    [
      10.93858845700015,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "create": 0.003661272000044846,
    "seed": 10.749126014000012,
    "steady": 0.10045501200011131,
    "verify": 0.08269431400003668
  },
  "phase_max": {
    "create": {
      "VmHWM": 4380,
      "VmRSS": 4380,
      "RssAnon": 388,
      "RssFile": 3992,
      "RssShmem": 0,
      "rchar": 7746,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "seed": {
      "VmHWM": 389104,
      "VmRSS": 389104,
      "RssAnon": 370032,
      "RssFile": 19072,
      "RssShmem": 0,
      "rchar": 10819,
      "wchar": 38511664,
      "read_bytes": 0,
      "write_bytes": 46899200,
      "Pss": 387582,
      "Pss_Anon": 369108,
      "Pss_File": 18474,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 389312,
      "VmRSS": 389312,
      "RssAnon": 370188,
      "RssFile": 19124,
      "RssShmem": 0,
      "rchar": 10819,
      "wchar": 38511874,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 388714,
      "Pss_Anon": 370188,
      "Pss_File": 18526,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 406152,
      "VmRSS": 406152,
      "RssAnon": 386964,
      "RssFile": 19188,
      "RssShmem": 0,
      "rchar": 10819,
      "wchar": 38511979,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 400890,
      "Pss_Anon": 382300,
      "Pss_File": 18590,
      "Pss_Shmem": 0
    },
    "between": {
      "VmHWM": 406132,
      "VmRSS": 403140,
      "RssAnon": 383888,
      "RssFile": 19252,
      "RssShmem": 0,
      "rchar": 10819,
      "wchar": 38512009,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 402542,
      "Pss_Anon": 383888,
      "Pss_File": 18654,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {
      "VmHWM": 4380,
      "VmRSS": 4380,
      "RssAnon": 388,
      "RssFile": 3992,
      "RssShmem": 0,
      "rchar": 7746,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "seed": {
      "VmHWM": 389104,
      "VmRSS": 389104,
      "RssAnon": 370032,
      "RssFile": 19072,
      "RssShmem": 0,
      "rchar": 10819,
      "wchar": 38511664,
      "read_bytes": 0,
      "write_bytes": 46899200
    },
    "steady": {
      "VmHWM": 389312,
      "VmRSS": 389312,
      "RssAnon": 370188,
      "RssFile": 19124,
      "RssShmem": 0,
      "rchar": 10819,
      "wchar": 38511874,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 388714,
      "Pss_Anon": 370188,
      "Pss_File": 18526,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 406152,
      "VmRSS": 406152,
      "RssAnon": 386964,
      "RssFile": 19188,
      "RssShmem": 0,
      "rchar": 10819,
      "wchar": 38511979,
      "read_bytes": 0,
      "write_bytes": 46903296
    }
  },
  "final_sample": {
    "VmHWM": 406132,
    "VmRSS": 403140,
    "RssAnon": 383888,
    "RssFile": 19252,
    "RssShmem": 0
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

<details><summary>base-32768/reopen.json</summary>

```json
{
  "binary": "large-base",
  "mode": "reopen",
  "n": 32768,
  "utc": "2026-12-03T18:05:16.921131+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 97860,
  "cpu_user": 0.458148,
  "cpu_sys": 0.027916999999999997,
  "wall_s": 0.5900498579999294,
  "events": [
    [
      0.0027741169999444537,
      "begin",
      "reopen"
    ],
    [
      0.43145995200006837,
      "end",
      "reopen"
    ],
    [
      0.4314689660000113,
      "begin",
      "steady"
    ],
    [
      0.5318890480000391,
      "end",
      "steady"
    ],
    [
      0.5318955580000875,
      "begin",
      "verify"
    ],
    [
      0.5399267469999813,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "reopen": 0.4286858350001239,
    "steady": 0.10042008200002783,
    "verify": 0.008031188999893857
  },
  "phase_max": {
    "reopen": {
      "VmHWM": 92192,
      "VmRSS": 92192,
      "RssAnon": 75168,
      "RssFile": 17024,
      "RssShmem": 0,
      "rchar": 9647106,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 91774,
      "Pss_Anon": 75344,
      "Pss_File": 16430,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 93728,
      "VmRSS": 93728,
      "RssAnon": 75740,
      "RssFile": 17988,
      "RssShmem": 0,
      "rchar": 9647362,
      "wchar": 121,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 93130,
      "Pss_Anon": 75740,
      "Pss_File": 17390,
      "Pss_Shmem": 0
    },
    "between": {
      "VmHWM": 97860,
      "VmRSS": 97196,
      "RssAnon": 78824,
      "RssFile": 18372,
      "RssShmem": 0,
      "rchar": 9647362,
      "wchar": 252,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 96598,
      "Pss_Anon": 78824,
      "Pss_File": 17774,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 92192,
      "VmRSS": 92192,
      "RssAnon": 75168,
      "RssFile": 17024,
      "RssShmem": 0,
      "rchar": 9647106,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 91774,
      "Pss_Anon": 75344,
      "Pss_File": 16430,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 93728,
      "VmRSS": 93728,
      "RssAnon": 75740,
      "RssFile": 17988,
      "RssShmem": 0,
      "rchar": 9647362,
      "wchar": 121,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 93130,
      "Pss_Anon": 75740,
      "Pss_File": 17390,
      "Pss_Shmem": 0
    },
    "verify": {}
  },
  "final_sample": {
    "VmHWM": 97860,
    "VmRSS": 97196,
    "RssAnon": 78824,
    "RssFile": 18372,
    "RssShmem": 0,
    "rchar": 9647362,
    "wchar": 252,
    "read_bytes": 0,
    "write_bytes": 0,
    "Pss": 96598,
    "Pss_Anon": 78824,
    "Pss_File": 17774,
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

<details><summary>base-32768/seed.json</summary>

```json
{
  "binary": "large-base",
  "mode": "seed",
  "n": 32768,
  "utc": "2026-12-03T18:05:14.613960+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 116272,
  "cpu_user": 1.7767680000000001,
  "cpu_sys": 0.10799299999999999,
  "wall_s": 2.3067690750001475,
  "events": [
    [
      0.0032651349999923696,
      "begin",
      "create"
    ],
    [
      0.007297904000097333,
      "end",
      "create"
    ],
    [
      0.0073020510001242656,
      "begin",
      "seed"
    ],
    [
      2.1244635840000683,
      "end",
      "seed"
    ],
    [
      2.1244711250001274,
      "begin",
      "steady"
    ],
    [
      2.224778297000057,
      "end",
      "steady"
    ],
    [
      2.2247827129999678,
      "begin",
      "verify"
    ],
    [
      2.2341055710001,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "create": 0.004032769000104963,
    "seed": 2.117161532999944,
    "steady": 0.10030717199992978,
    "verify": 0.009322858000132328
  },
  "phase_max": {
    "create": {
      "VmHWM": 3816,
      "VmRSS": 3816,
      "RssAnon": 384,
      "RssFile": 3432,
      "RssShmem": 0,
      "rchar": 7746,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "seed": {
      "VmHWM": 112212,
      "VmRSS": 112212,
      "RssAnon": 93476,
      "RssFile": 18736,
      "RssShmem": 0,
      "rchar": 10819,
      "wchar": 9608852,
      "read_bytes": 0,
      "write_bytes": 11698176,
      "Pss": 109758,
      "Pss_Anon": 91620,
      "Pss_File": 18138,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 112616,
      "VmRSS": 112616,
      "RssAnon": 93832,
      "RssFile": 18784,
      "RssShmem": 0,
      "rchar": 10819,
      "wchar": 9646550,
      "read_bytes": 0,
      "write_bytes": 11747328,
      "Pss": 112018,
      "Pss_Anon": 93832,
      "Pss_File": 18186,
      "Pss_Shmem": 0
    },
    "between": {
      "VmHWM": 116272,
      "VmRSS": 115624,
      "RssAnon": 96776,
      "RssFile": 18848,
      "RssShmem": 0,
      "rchar": 10819,
      "wchar": 9646681,
      "read_bytes": 0,
      "write_bytes": 11747328,
      "Pss": 115026,
      "Pss_Anon": 96776,
      "Pss_File": 18250,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {
      "VmHWM": 3816,
      "VmRSS": 3816,
      "RssAnon": 384,
      "RssFile": 3432,
      "RssShmem": 0,
      "rchar": 7746,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "seed": {
      "VmHWM": 112212,
      "VmRSS": 112212,
      "RssAnon": 93476,
      "RssFile": 18736,
      "RssShmem": 0,
      "rchar": 10819,
      "wchar": 9608852,
      "read_bytes": 0,
      "write_bytes": 11698176
    },
    "steady": {
      "VmHWM": 112616,
      "VmRSS": 112616,
      "RssAnon": 93832,
      "RssFile": 18784,
      "RssShmem": 0,
      "rchar": 10819,
      "wchar": 9646550,
      "read_bytes": 0,
      "write_bytes": 11747328,
      "Pss": 112018,
      "Pss_Anon": 93832,
      "Pss_File": 18186,
      "Pss_Shmem": 0
    },
    "verify": {}
  },
  "final_sample": {
    "VmHWM": 116272,
    "VmRSS": 115624,
    "RssAnon": 96776,
    "RssFile": 18848,
    "RssShmem": 0,
    "rchar": 10819,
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

<details><summary>base-4096/reopen.json</summary>

```json
{
  "binary": "large-base",
  "mode": "reopen",
  "n": 4096,
  "utc": "2026-12-03T18:05:10.867620+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 28672,
  "cpu_user": 0.03718,
  "cpu_sys": 0.007509,
  "wall_s": 0.14556941799992273,
  "events": [
    [
      0.002996960000018589,
      "begin",
      "reopen"
    ],
    [
      0.03832091999993281,
      "end",
      "reopen"
    ],
    [
      0.03832522599986987,
      "begin",
      "steady"
    ],
    [
      0.13857571399989865,
      "end",
      "steady"
    ],
    [
      0.1385797799998727,
      "begin",
      "verify"
    ],
    [
      0.14007933199991385,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "reopen": 0.03532395999991422,
    "steady": 0.10025048800002878,
    "verify": 0.0014995520000411489
  },
  "phase_max": {
    "reopen": {
      "VmHWM": 26124,
      "VmRSS": 26124,
      "RssAnon": 9408,
      "RssFile": 16716,
      "RssShmem": 0,
      "rchar": 1228066,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 28048,
      "VmRSS": 28048,
      "RssAnon": 10384,
      "RssFile": 17664,
      "RssShmem": 0,
      "rchar": 1228322,
      "wchar": 118,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 27450,
      "Pss_Anon": 10384,
      "Pss_File": 17066,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 26124,
      "VmRSS": 26124,
      "RssAnon": 9408,
      "RssFile": 16716,
      "RssShmem": 0,
      "rchar": 1228066,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 28048,
      "VmRSS": 28048,
      "RssAnon": 10384,
      "RssFile": 17664,
      "RssShmem": 0,
      "rchar": 1228322,
      "wchar": 118,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 27450,
      "Pss_Anon": 10384,
      "Pss_File": 17066,
      "Pss_Shmem": 0
    },
    "verify": {}
  },
  "final_sample": {
    "VmHWM": 28048,
    "VmRSS": 28048,
    "RssAnon": 10384,
    "RssFile": 17664,
    "RssShmem": 0,
    "rchar": 1228322,
    "wchar": 118,
    "read_bytes": 0,
    "write_bytes": 0,
    "Pss": 27450,
    "Pss_Anon": 10384,
    "Pss_File": 17066,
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

<details><summary>base-4096/seed.json</summary>

```json
{
  "binary": "large-base",
  "mode": "seed",
  "n": 4096,
  "utc": "2026-12-03T18:05:10.505384+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 31936,
  "cpu_user": 0.195044,
  "cpu_sys": 0.028659999999999998,
  "wall_s": 0.3618402249999235,
  "events": [
    [
      0.004001582000000781,
      "begin",
      "create"
    ],
    [
      0.011912666999933208,
      "end",
      "create"
    ],
    [
      0.011918244999833405,
      "begin",
      "seed"
    ],
    [
      0.2519541039998785,
      "end",
      "seed"
    ],
    [
      0.25196444999983214,
      "begin",
      "steady"
    ],
    [
      0.3523184119999314,
      "end",
      "steady"
    ],
    [
      0.3523227890000271,
      "begin",
      "verify"
    ],
    [
      0.35421149199987667,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "create": 0.007911084999932427,
    "seed": 0.2400358590000451,
    "steady": 0.10035396200009927,
    "verify": 0.0018887029998495564
  },
  "phase_max": {
    "create": {
      "VmHWM": 2468,
      "VmRSS": 2468,
      "RssAnon": 364,
      "RssFile": 2104,
      "RssShmem": 0,
      "rchar": 7746,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "seed": {
      "VmHWM": 31420,
      "VmRSS": 31420,
      "RssAnon": 12524,
      "RssFile": 18896,
      "RssShmem": 0,
      "rchar": 10819,
      "wchar": 1227304,
      "read_bytes": 0,
      "write_bytes": 1486848,
      "Pss": 28858,
      "Pss_Anon": 10560,
      "Pss_File": 18298,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 31768,
      "VmRSS": 31768,
      "RssAnon": 12824,
      "RssFile": 18944,
      "RssShmem": 0,
      "rchar": 10819,
      "wchar": 1227506,
      "read_bytes": 0,
      "write_bytes": 1490944,
      "Pss": 31170,
      "Pss_Anon": 12824,
      "Pss_File": 18346,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {
      "VmHWM": 2468,
      "VmRSS": 2468,
      "RssAnon": 364,
      "RssFile": 2104,
      "RssShmem": 0,
      "rchar": 7746,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "seed": {
      "VmHWM": 31420,
      "VmRSS": 31420,
      "RssAnon": 12524,
      "RssFile": 18896,
      "RssShmem": 0,
      "rchar": 10819,
      "wchar": 1227304,
      "read_bytes": 0,
      "write_bytes": 1486848
    },
    "steady": {
      "VmHWM": 31768,
      "VmRSS": 31768,
      "RssAnon": 12824,
      "RssFile": 18944,
      "RssShmem": 0,
      "rchar": 10819,
      "wchar": 1227506,
      "read_bytes": 0,
      "write_bytes": 1490944,
      "Pss": 31170,
      "Pss_Anon": 12824,
      "Pss_File": 18346,
      "Pss_Shmem": 0
    },
    "verify": {}
  },
  "final_sample": {
    "VmHWM": 31768,
    "VmRSS": 31768,
    "RssAnon": 12824,
    "RssFile": 18944,
    "RssShmem": 0,
    "rchar": 10819,
    "wchar": 1227506,
    "read_bytes": 0,
    "write_bytes": 1490944,
    "Pss": 31170,
    "Pss_Anon": 12824,
    "Pss_File": 18346,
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

<details><summary>current-1000000/reopen.json</summary>

```json
{
  "binary": "large-current",
  "mode": "reopen",
  "n": 1000000,
  "utc": "2026-12-03T18:07:44.679031+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 2428016,
  "cpu_user": 47.963011,
  "cpu_sys": 3.793076,
  "wall_s": 64.46697521199985,
  "events": [
    [
      0.003564630000028046,
      "begin",
      "reopen"
    ],
    [
      60.27717013199981,
      "end",
      "reopen"
    ],
    [
      60.277177793999726,
      "begin",
      "steady"
    ],
    [
      60.38489426599972,
      "end",
      "steady"
    ],
    [
      60.3848996239999,
      "begin",
      "verify"
    ],
    [
      61.08611089099986,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "reopen": 60.27360550199978,
    "steady": 0.10771647199999279,
    "verify": 0.7012112669999624
  },
  "phase_max": {
    "reopen": {
      "VmHWM": 2295936,
      "VmRSS": 2295936,
      "RssAnon": 2279128,
      "RssFile": 16856,
      "RssShmem": 0,
      "rchar": 293658595,
      "wchar": 19,
      "read_bytes": 6320128,
      "write_bytes": 0,
      "Pss": 2294566,
      "Pss_Anon": 2278352,
      "Pss_File": 16262,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 2297056,
      "VmRSS": 2297056,
      "RssAnon": 2279280,
      "RssFile": 17776,
      "RssShmem": 0,
      "rchar": 293658851,
      "wchar": 129,
      "read_bytes": 6438912,
      "write_bytes": 0,
      "Pss": 2296458,
      "Pss_Anon": 2279280,
      "Pss_File": 17178,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 2428060,
      "VmRSS": 2428060,
      "RssAnon": 2409656,
      "RssFile": 18404,
      "RssShmem": 0,
      "rchar": 293658851,
      "wchar": 239,
      "read_bytes": 6438912,
      "write_bytes": 0,
      "Pss": 2427462,
      "Pss_Anon": 2409656,
      "Pss_File": 17806,
      "Pss_Shmem": 0
    },
    "between": {
      "VmHWM": 2428016,
      "VmRSS": 2404632,
      "RssAnon": 2386216,
      "RssFile": 18480,
      "RssShmem": 0,
      "rchar": 293658851,
      "wchar": 270,
      "read_bytes": 6451200,
      "write_bytes": 0,
      "Pss": 2404034,
      "Pss_Anon": 2386216,
      "Pss_File": 17882,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 2295936,
      "VmRSS": 2295936,
      "RssAnon": 2279128,
      "RssFile": 16808,
      "RssShmem": 0,
      "rchar": 293658595,
      "wchar": 19,
      "read_bytes": 6320128,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 2297056,
      "VmRSS": 2297056,
      "RssAnon": 2279280,
      "RssFile": 17776,
      "RssShmem": 0,
      "rchar": 293658851,
      "wchar": 129,
      "read_bytes": 6438912,
      "write_bytes": 0,
      "Pss": 2296458,
      "Pss_Anon": 2279280,
      "Pss_File": 17178,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 2428060,
      "VmRSS": 2428060,
      "RssAnon": 2409656,
      "RssFile": 18404,
      "RssShmem": 0,
      "rchar": 293658851,
      "wchar": 239,
      "read_bytes": 6438912,
      "write_bytes": 0,
      "Pss": 2427462,
      "Pss_Anon": 2409656,
      "Pss_File": 17806,
      "Pss_Shmem": 0
    }
  },
  "final_sample": {
    "VmHWM": 2428016,
    "VmRSS": 2297896,
    "RssAnon": 2279416,
    "RssFile": 18480,
    "RssShmem": 0,
    "rchar": 293658851,
    "wchar": 270,
    "read_bytes": 6451200,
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

<details><summary>current-1000000/seed.json</summary>

```json
{
  "binary": "large-current",
  "mode": "seed",
  "n": 1000000,
  "utc": "2026-12-03T18:05:57.926748+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 2968744,
  "cpu_user": 71.207583,
  "cpu_sys": 8.220449,
  "wall_s": 106.75178899399998,
  "events": [
    [
      0.003867987999910838,
      "begin",
      "create"
    ],
    [
      0.006827784000051906,
      "end",
      "create"
    ],
    [
      0.006850939000059952,
      "begin",
      "seed"
    ],
    [
      102.898470976,
      "end",
      "seed"
    ],
    [
      102.89847959899998,
      "begin",
      "steady"
    ],
    [
      103.00746498300009,
      "end",
      "steady"
    ],
    [
      103.00746982999999,
      "begin",
      "verify"
    ],
    [
      103.35551483299992,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "create": 0.0029597960001410684,
    "seed": 102.89162003699994,
    "steady": 0.10898538400010693,
    "verify": 0.3480450029999247
  },
  "phase_max": {
    "create": {
      "VmHWM": 11656,
      "VmRSS": 11656,
      "RssAnon": 444,
      "RssFile": 11212,
      "RssShmem": 0,
      "rchar": 7758,
      "wchar": 4115,
      "read_bytes": 0,
      "write_bytes": 4096
    },
    "seed": {
      "VmHWM": 2836032,
      "VmRSS": 2836032,
      "RssAnon": 2818100,
      "RssFile": 18920,
      "RssShmem": 0,
      "rchar": 10831,
      "wchar": 293638917,
      "read_bytes": 0,
      "write_bytes": 357617664,
      "Pss": 2834802,
      "Pss_Anon": 2817468,
      "Pss_File": 18322,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 2836372,
      "VmRSS": 2836372,
      "RssAnon": 2818372,
      "RssFile": 18000,
      "RssShmem": 0,
      "rchar": 10831,
      "wchar": 293658349,
      "read_bytes": 638976,
      "write_bytes": 357646336,
      "Pss": 2835774,
      "Pss_Anon": 2818372,
      "Pss_File": 17402,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 2968748,
      "VmRSS": 2968748,
      "RssAnon": 2950672,
      "RssFile": 18076,
      "RssShmem": 0,
      "rchar": 10831,
      "wchar": 293658459,
      "read_bytes": 872448,
      "write_bytes": 357646336,
      "Pss": 2968150,
      "Pss_Anon": 2950672,
      "Pss_File": 17478,
      "Pss_Shmem": 0
    },
    "between": {
      "VmHWM": 2968744,
      "VmRSS": 2945340,
      "RssAnon": 2927232,
      "RssFile": 18108,
      "RssShmem": 0,
      "rchar": 10831,
      "wchar": 293658490,
      "read_bytes": 872448,
      "write_bytes": 357646336,
      "Pss": 2944742,
      "Pss_Anon": 2927232,
      "Pss_File": 17510,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {
      "VmHWM": 11656,
      "VmRSS": 11656,
      "RssAnon": 444,
      "RssFile": 11212,
      "RssShmem": 0,
      "rchar": 7758,
      "wchar": 4115,
      "read_bytes": 0,
      "write_bytes": 4096
    },
    "seed": {
      "VmHWM": 2836032,
      "VmRSS": 2836032,
      "RssAnon": 2818100,
      "RssFile": 17932,
      "RssShmem": 0,
      "rchar": 10831,
      "wchar": 293638917,
      "read_bytes": 0,
      "write_bytes": 357617664
    },
    "steady": {
      "VmHWM": 2836372,
      "VmRSS": 2836372,
      "RssAnon": 2818372,
      "RssFile": 18000,
      "RssShmem": 0,
      "rchar": 10831,
      "wchar": 293658349,
      "read_bytes": 638976,
      "write_bytes": 357646336,
      "Pss": 2835774,
      "Pss_Anon": 2818372,
      "Pss_File": 17402,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 2968748,
      "VmRSS": 2968748,
      "RssAnon": 2950672,
      "RssFile": 18076,
      "RssShmem": 0,
      "rchar": 10831,
      "wchar": 293658459,
      "read_bytes": 872448,
      "write_bytes": 357646336,
      "Pss": 2968150,
      "Pss_Anon": 2950672,
      "Pss_File": 17478,
      "Pss_Shmem": 0
    }
  },
  "final_sample": {
    "VmHWM": 2968744,
    "VmRSS": 2945340,
    "RssAnon": 2927232,
    "RssFile": 18108,
    "RssShmem": 0,
    "rchar": 10831,
    "wchar": 293658490,
    "read_bytes": 872448,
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

<details><summary>current-131072/reopen.json</summary>

```json
{
  "binary": "large-current",
  "mode": "reopen",
  "n": 131072,
  "utc": "2026-12-03T18:05:39.413115+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 333596,
  "cpu_user": 3.011094,
  "cpu_sys": 0.121446,
  "wall_s": 3.326986252000097,
  "events": [
    [
      0.003418087000000014,
      "begin",
      "reopen"
    ],
    [
      2.980699360000017,
      "end",
      "reopen"
    ],
    [
      2.9807061599999543,
      "begin",
      "steady"
    ],
    [
      3.0809819349999543,
      "end",
      "steady"
    ],
    [
      3.080985791000103,
      "begin",
      "verify"
    ],
    [
      3.1064590579999276,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "reopen": 2.977281273000017,
    "steady": 0.10027577500000007,
    "verify": 0.025473266999824773
  },
  "phase_max": {
    "reopen": {
      "VmHWM": 314972,
      "VmRSS": 314972,
      "RssAnon": 297924,
      "RssFile": 17048,
      "RssShmem": 0,
      "rchar": 38512398,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 314390,
      "Pss_Anon": 297936,
      "Pss_File": 16454,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 316436,
      "VmRSS": 316436,
      "RssAnon": 298424,
      "RssFile": 18012,
      "RssShmem": 0,
      "rchar": 38512654,
      "wchar": 124,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 315838,
      "Pss_Anon": 298424,
      "Pss_File": 17414,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 333596,
      "VmRSS": 333596,
      "RssAnon": 315136,
      "RssFile": 18460,
      "RssShmem": 0,
      "rchar": 38512654,
      "wchar": 229,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "between": {
      "VmHWM": 333596,
      "VmRSS": 330776,
      "RssAnon": 312060,
      "RssFile": 18716,
      "RssShmem": 0,
      "rchar": 38512654,
      "wchar": 259,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 330178,
      "Pss_Anon": 312060,
      "Pss_File": 18118,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 314972,
      "VmRSS": 314972,
      "RssAnon": 297924,
      "RssFile": 17048,
      "RssShmem": 0,
      "rchar": 38512398,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 314390,
      "Pss_Anon": 297936,
      "Pss_File": 16454,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 316436,
      "VmRSS": 316436,
      "RssAnon": 298424,
      "RssFile": 18012,
      "RssShmem": 0,
      "rchar": 38512654,
      "wchar": 124,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 315838,
      "Pss_Anon": 298424,
      "Pss_File": 17414,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 333596,
      "VmRSS": 333596,
      "RssAnon": 315136,
      "RssFile": 18460,
      "RssShmem": 0,
      "rchar": 38512654,
      "wchar": 229,
      "read_bytes": 0,
      "write_bytes": 0
    }
  },
  "final_sample": {
    "VmHWM": 333596,
    "VmRSS": 330776,
    "RssAnon": 312060,
    "RssFile": 18716,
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

<details><summary>current-131072/seed.json</summary>

```json
{
  "binary": "large-current",
  "mode": "seed",
  "n": 131072,
  "utc": "2026-12-03T18:05:32.261805+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 405912,
  "cpu_user": 5.119183,
  "cpu_sys": 0.603201,
  "wall_s": 7.150662839000006,
  "events": [
    [
      0.0027590559998316166,
      "begin",
      "create"
    ],
    [
      0.007421672999953444,
      "end",
      "create"
    ],
    [
      0.007427521999943565,
      "begin",
      "seed"
    ],
    [
      6.644464098999833,
      "end",
      "seed"
    ],
    [
      6.644468836999977,
      "begin",
      "steady"
    ],
    [
      6.745051669999839,
      "end",
      "steady"
    ],
    [
      6.745057308000014,
      "begin",
      "verify"
    ],
    [
      6.821675052000046,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "create": 0.004662617000121827,
    "seed": 6.63703657699989,
    "steady": 0.10058283299986215,
    "verify": 0.07661774400003196
  },
  "phase_max": {
    "create": {
      "VmHWM": 3132,
      "VmRSS": 3132,
      "RssAnon": 372,
      "RssFile": 2760,
      "RssShmem": 0,
      "rchar": 7758,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "seed": {
      "VmHWM": 389220,
      "VmRSS": 389220,
      "RssAnon": 370252,
      "RssFile": 18968,
      "RssShmem": 0,
      "rchar": 10831,
      "wchar": 38511757,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 388054,
      "Pss_Anon": 369684,
      "Pss_File": 18370,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 389284,
      "VmRSS": 389284,
      "RssAnon": 370252,
      "RssFile": 19032,
      "RssShmem": 0,
      "rchar": 10831,
      "wchar": 38511874,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 388686,
      "Pss_Anon": 370252,
      "Pss_File": 18434,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 405288,
      "VmRSS": 405288,
      "RssAnon": 386256,
      "RssFile": 19032,
      "RssShmem": 0,
      "rchar": 10831,
      "wchar": 38511979,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 399034,
      "Pss_Anon": 380600,
      "Pss_File": 18434,
      "Pss_Shmem": 0
    },
    "between": {
      "VmHWM": 405912,
      "VmRSS": 403052,
      "RssAnon": 383956,
      "RssFile": 19096,
      "RssShmem": 0,
      "rchar": 10831,
      "wchar": 38512009,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 402454,
      "Pss_Anon": 383956,
      "Pss_File": 18498,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {
      "VmHWM": 3132,
      "VmRSS": 3132,
      "RssAnon": 372,
      "RssFile": 2760,
      "RssShmem": 0,
      "rchar": 7758,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "seed": {
      "VmHWM": 389220,
      "VmRSS": 389220,
      "RssAnon": 370252,
      "RssFile": 18968,
      "RssShmem": 0,
      "rchar": 10831,
      "wchar": 38511757,
      "read_bytes": 0,
      "write_bytes": 46903296
    },
    "steady": {
      "VmHWM": 389284,
      "VmRSS": 389284,
      "RssAnon": 370252,
      "RssFile": 19032,
      "RssShmem": 0,
      "rchar": 10831,
      "wchar": 38511874,
      "read_bytes": 0,
      "write_bytes": 46903296,
      "Pss": 388686,
      "Pss_Anon": 370252,
      "Pss_File": 18434,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 405288,
      "VmRSS": 405288,
      "RssAnon": 386256,
      "RssFile": 19032,
      "RssShmem": 0,
      "rchar": 10831,
      "wchar": 38511979,
      "read_bytes": 0,
      "write_bytes": 46903296
    }
  },
  "final_sample": {
    "VmHWM": 405912,
    "VmRSS": 403052,
    "RssAnon": 383956,
    "RssFile": 19096,
    "RssShmem": 0,
    "rchar": 10831,
    "wchar": 38512009,
    "read_bytes": 0,
    "write_bytes": 46903296,
    "Pss": 402454,
    "Pss_Anon": 383956,
    "Pss_File": 18498,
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

<details><summary>current-32768/reopen.json</summary>

```json
{
  "binary": "large-current",
  "mode": "reopen",
  "n": 32768,
  "utc": "2026-12-03T18:05:13.986380+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 97864,
  "cpu_user": 0.495706,
  "cpu_sys": 0.023551,
  "wall_s": 0.6256759129998954,
  "events": [
    [
      0.0028489999999692373,
      "begin",
      "reopen"
    ],
    [
      0.4747891909998998,
      "end",
      "reopen"
    ],
    [
      0.47479463900003793,
      "begin",
      "steady"
    ],
    [
      0.575080989000071,
      "end",
      "steady"
    ],
    [
      0.5750860769999235,
      "begin",
      "verify"
    ],
    [
      0.582529508999869,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "reopen": 0.47194019099993056,
    "steady": 0.10028635000003305,
    "verify": 0.00744343199994546
  },
  "phase_max": {
    "reopen": {
      "VmHWM": 91916,
      "VmRSS": 91916,
      "RssAnon": 75060,
      "RssFile": 16856,
      "RssShmem": 0,
      "rchar": 9647118,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 87638,
      "Pss_Anon": 71376,
      "Pss_File": 16262,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 93612,
      "VmRSS": 93612,
      "RssAnon": 75748,
      "RssFile": 17864,
      "RssShmem": 0,
      "rchar": 9647374,
      "wchar": 121,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 93014,
      "Pss_Anon": 75748,
      "Pss_File": 17266,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 93612,
      "VmRSS": 93612,
      "RssAnon": 75748,
      "RssFile": 17864,
      "RssShmem": 0,
      "rchar": 9647374,
      "wchar": 223,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "between": {
      "VmHWM": 97864,
      "VmRSS": 97272,
      "RssAnon": 78832,
      "RssFile": 18440,
      "RssShmem": 0,
      "rchar": 9647374,
      "wchar": 252,
      "read_bytes": 0,
      "write_bytes": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 91916,
      "VmRSS": 91916,
      "RssAnon": 75060,
      "RssFile": 16856,
      "RssShmem": 0,
      "rchar": 9647118,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 93612,
      "VmRSS": 93612,
      "RssAnon": 75748,
      "RssFile": 17864,
      "RssShmem": 0,
      "rchar": 9647374,
      "wchar": 121,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 93014,
      "Pss_Anon": 75748,
      "Pss_File": 17266,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 93612,
      "VmRSS": 93612,
      "RssAnon": 75748,
      "RssFile": 17864,
      "RssShmem": 0,
      "rchar": 9647374,
      "wchar": 223,
      "read_bytes": 0,
      "write_bytes": 0
    }
  },
  "final_sample": {
    "VmHWM": 97864,
    "VmRSS": 97272,
    "RssAnon": 78832,
    "RssFile": 18440,
    "RssShmem": 0,
    "rchar": 9647374,
    "wchar": 252,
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

<details><summary>current-32768/seed.json</summary>

```json
{
  "binary": "large-current",
  "mode": "seed",
  "n": 32768,
  "utc": "2026-12-03T18:05:12.308775+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 116512,
  "cpu_user": 0.8896339999999999,
  "cpu_sys": 0.33026,
  "wall_s": 1.6772459869998784,
  "events": [
    [
      0.003183091999972021,
      "begin",
      "create"
    ],
    [
      0.008344591999957629,
      "end",
      "create"
    ],
    [
      0.008348587999989832,
      "begin",
      "seed"
    ],
    [
      1.48932766300004,
      "end",
      "seed"
    ],
    [
      1.4893339420000302,
      "begin",
      "steady"
    ],
    [
      1.5896417899998596,
      "end",
      "steady"
    ],
    [
      1.5896468169999025,
      "begin",
      "verify"
    ],
    [
      1.606956337999918,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "create": 0.005161499999985608,
    "seed": 1.4809790750000502,
    "steady": 0.10030784799982939,
    "verify": 0.017309521000015593
  },
  "phase_max": {
    "create": {
      "VmHWM": 3332,
      "VmRSS": 3332,
      "RssAnon": 376,
      "RssFile": 2956,
      "RssShmem": 0,
      "rchar": 7758,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "seed": {
      "VmHWM": 112236,
      "VmRSS": 112236,
      "RssAnon": 93324,
      "RssFile": 18912,
      "RssShmem": 0,
      "rchar": 10831,
      "wchar": 9608759,
      "read_bytes": 0,
      "write_bytes": 11694080,
      "Pss": 109270,
      "Pss_Anon": 90956,
      "Pss_File": 18314,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 112808,
      "VmRSS": 112808,
      "RssAnon": 93832,
      "RssFile": 18976,
      "RssShmem": 0,
      "rchar": 10831,
      "wchar": 9646550,
      "read_bytes": 0,
      "write_bytes": 11747328,
      "Pss": 112210,
      "Pss_Anon": 93832,
      "Pss_File": 18378,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 115304,
      "VmRSS": 115304,
      "RssAnon": 96328,
      "RssFile": 18976,
      "RssShmem": 0,
      "rchar": 10831,
      "wchar": 9646652,
      "read_bytes": 0,
      "write_bytes": 11747328
    },
    "between": {
      "VmHWM": 116512,
      "VmRSS": 115760,
      "RssAnon": 96784,
      "RssFile": 18976,
      "RssShmem": 0,
      "rchar": 10831,
      "wchar": 9646681,
      "read_bytes": 0,
      "write_bytes": 11747328,
      "Pss": 115162,
      "Pss_Anon": 96784,
      "Pss_File": 18378,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {
      "VmHWM": 3332,
      "VmRSS": 3332,
      "RssAnon": 376,
      "RssFile": 2956,
      "RssShmem": 0,
      "rchar": 7758,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "seed": {
      "VmHWM": 112236,
      "VmRSS": 112236,
      "RssAnon": 93324,
      "RssFile": 18912,
      "RssShmem": 0,
      "rchar": 10831,
      "wchar": 9608759,
      "read_bytes": 0,
      "write_bytes": 11694080
    },
    "steady": {
      "VmHWM": 112808,
      "VmRSS": 112808,
      "RssAnon": 93832,
      "RssFile": 18976,
      "RssShmem": 0,
      "rchar": 10831,
      "wchar": 9646550,
      "read_bytes": 0,
      "write_bytes": 11747328,
      "Pss": 112210,
      "Pss_Anon": 93832,
      "Pss_File": 18378,
      "Pss_Shmem": 0
    },
    "verify": {
      "VmHWM": 115304,
      "VmRSS": 115304,
      "RssAnon": 96328,
      "RssFile": 18976,
      "RssShmem": 0,
      "rchar": 10831,
      "wchar": 9646652,
      "read_bytes": 0,
      "write_bytes": 11747328
    }
  },
  "final_sample": {
    "VmHWM": 116512,
    "VmRSS": 115760,
    "RssAnon": 96784,
    "RssFile": 18976,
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

<details><summary>current-4096/reopen.json</summary>

```json
{
  "binary": "large-current",
  "mode": "reopen",
  "n": 4096,
  "utc": "2026-12-03T18:05:11.260612+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 29228,
  "cpu_user": 0.037174,
  "cpu_sys": 0.004157,
  "wall_s": 0.1423417179998978,
  "events": [
    [
      0.0039020829999572015,
      "begin",
      "reopen"
    ],
    [
      0.03665783399992506,
      "end",
      "reopen"
    ],
    [
      0.03666183999985151,
      "begin",
      "steady"
    ],
    [
      0.1369308490000094,
      "end",
      "steady"
    ],
    [
      0.13693538600000466,
      "begin",
      "verify"
    ],
    [
      0.13805503799994767,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "reopen": 0.03275575099996786,
    "steady": 0.1002690090001579,
    "verify": 0.0011196519999430166
  },
  "phase_max": {
    "reopen": {
      "VmHWM": 27080,
      "VmRSS": 27080,
      "RssAnon": 9968,
      "RssFile": 17112,
      "RssShmem": 0,
      "rchar": 1228078,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 28416,
      "VmRSS": 28416,
      "RssAnon": 10388,
      "RssFile": 18028,
      "RssShmem": 0,
      "rchar": 1228334,
      "wchar": 118,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 27818,
      "Pss_Anon": 10388,
      "Pss_File": 17430,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 27080,
      "VmRSS": 27080,
      "RssAnon": 9968,
      "RssFile": 17112,
      "RssShmem": 0,
      "rchar": 1228078,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "steady": {
      "VmHWM": 28416,
      "VmRSS": 28416,
      "RssAnon": 10388,
      "RssFile": 18028,
      "RssShmem": 0,
      "rchar": 1228334,
      "wchar": 118,
      "read_bytes": 0,
      "write_bytes": 0,
      "Pss": 27818,
      "Pss_Anon": 10388,
      "Pss_File": 17430,
      "Pss_Shmem": 0
    },
    "verify": {}
  },
  "final_sample": {
    "VmHWM": 28416,
    "VmRSS": 28416,
    "RssAnon": 10388,
    "RssFile": 18028,
    "RssShmem": 0,
    "rchar": 1228334,
    "wchar": 118,
    "read_bytes": 0,
    "write_bytes": 0,
    "Pss": 27818,
    "Pss_Anon": 10388,
    "Pss_File": 17430,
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

<details><summary>current-4096/seed.json</summary>

```json
{
  "binary": "large-current",
  "mode": "seed",
  "n": 4096,
  "utc": "2026-12-03T18:05:11.013895+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 31676,
  "cpu_user": 0.079636,
  "cpu_sys": 0.018968,
  "wall_s": 0.24639668700001494,
  "events": [
    [
      0.0027682079999067355,
      "begin",
      "create"
    ],
    [
      0.011065789999975095,
      "end",
      "create"
    ],
    [
      0.011070026999959737,
      "begin",
      "seed"
    ],
    [
      0.1383032359999561,
      "end",
      "seed"
    ],
    [
      0.13831591500002105,
      "begin",
      "steady"
    ],
    [
      0.23853577699992456,
      "end",
      "steady"
    ],
    [
      0.23854062400005205,
      "begin",
      "verify"
    ],
    [
      0.24024664400008078,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "create": 0.00829758200006836,
    "seed": 0.12723320899999635,
    "steady": 0.10021986199990351,
    "verify": 0.0017060200000287296
  },
  "phase_max": {
    "create": {
      "VmHWM": 3200,
      "VmRSS": 3200,
      "RssAnon": 376,
      "RssFile": 2824,
      "RssShmem": 0,
      "rchar": 7758,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "seed": {
      "VmHWM": 31452,
      "VmRSS": 31452,
      "RssAnon": 12512,
      "RssFile": 18940,
      "RssShmem": 0,
      "rchar": 10831,
      "wchar": 1227304,
      "read_bytes": 0,
      "write_bytes": 1486848,
      "Pss": 28242,
      "Pss_Anon": 9900,
      "Pss_File": 18342,
      "Pss_Shmem": 0
    },
    "steady": {
      "VmHWM": 31752,
      "VmRSS": 31752,
      "RssAnon": 12812,
      "RssFile": 18940,
      "RssShmem": 0,
      "rchar": 10831,
      "wchar": 1227506,
      "read_bytes": 0,
      "write_bytes": 1490944,
      "Pss": 31154,
      "Pss_Anon": 12812,
      "Pss_File": 18342,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {
      "VmHWM": 3200,
      "VmRSS": 3200,
      "RssAnon": 376,
      "RssFile": 2824,
      "RssShmem": 0,
      "rchar": 7758,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "seed": {
      "VmHWM": 31452,
      "VmRSS": 31452,
      "RssAnon": 12512,
      "RssFile": 18940,
      "RssShmem": 0,
      "rchar": 10831,
      "wchar": 1227304,
      "read_bytes": 0,
      "write_bytes": 1486848
    },
    "steady": {
      "VmHWM": 31752,
      "VmRSS": 31752,
      "RssAnon": 12812,
      "RssFile": 18940,
      "RssShmem": 0,
      "rchar": 10831,
      "wchar": 1227506,
      "read_bytes": 0,
      "write_bytes": 1490944,
      "Pss": 31154,
      "Pss_Anon": 12812,
      "Pss_File": 18342,
      "Pss_Shmem": 0
    },
    "verify": {}
  },
  "final_sample": {
    "VmHWM": 31752,
    "VmRSS": 31752,
    "RssAnon": 12812,
    "RssFile": 18940,
    "RssShmem": 0,
    "rchar": 10831,
    "wchar": 1227506,
    "read_bytes": 0,
    "write_bytes": 1490944,
    "Pss": 31154,
    "Pss_Anon": 12812,
    "Pss_File": 18342,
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

<details><summary>sqlite-1000000/reopen.json</summary>

```json
{
  "binary": "large-sqlite",
  "mode": "reopen",
  "n": 1000000,
  "utc": "2026-12-03T18:05:57.653968+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 7396,
  "cpu_user": 0.048124,
  "cpu_sys": 0.092623,
  "wall_s": 0.24178686899995228,
  "events": [
    [
      0.00289759099996445,
      "begin",
      "reopen"
    ],
    [
      0.1318076039999596,
      "end",
      "reopen"
    ],
    [
      0.1318171190000612,
      "begin",
      "steady"
    ],
    [
      0.23500378300013836,
      "end",
      "steady"
    ],
    [
      0.23500901000011254,
      "begin",
      "verify"
    ],
    [
      0.2413751560000037,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "reopen": 0.12891001299999516,
    "steady": 0.10318666400007714,
    "verify": 0.00636614599989116
  },
  "phase_max": {
    "reopen": {
      "VmHWM": 2444,
      "VmRSS": 2444,
      "RssAnon": 272,
      "RssFile": 2172,
      "RssShmem": 0,
      "rchar": 469904304,
      "wchar": 243,
      "read_bytes": 0,
      "write_bytes": 913408,
      "Pss": 1703,
      "Pss_Anon": 272,
      "Pss_File": 1431,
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
      "Pss": 2224,
      "Pss_Anon": 360,
      "Pss_File": 1864,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 2444,
      "VmRSS": 2444,
      "RssAnon": 272,
      "RssFile": 2172,
      "RssShmem": 0,
      "rchar": 469904304,
      "wchar": 243,
      "read_bytes": 0,
      "write_bytes": 913408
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
      "Pss": 2224,
      "Pss_Anon": 360,
      "Pss_File": 1864,
      "Pss_Shmem": 0
    },
    "verify": {}
  },
  "final_sample": {
    "VmHWM": 2876,
    "VmRSS": 2876,
    "RssAnon": 360,
    "RssFile": 2516,
    "RssShmem": 0,
    "rchar": 476833904,
    "wchar": 287,
    "read_bytes": 0,
    "write_bytes": 946176,
    "Pss": 2224,
    "Pss_Anon": 360,
    "Pss_File": 1864,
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

<details><summary>sqlite-1000000/seed.json</summary>

```json
{
  "binary": "large-sqlite",
  "mode": "seed",
  "n": 1000000,
  "utc": "2026-12-03T18:05:44.571250+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 7392,
  "cpu_user": 6.219158,
  "cpu_sys": 1.271834,
  "wall_s": 13.082110603000046,
  "events": [
    [
      0.0037789320001593296,
      "begin",
      "create"
    ],
    [
      0.011849818999962736,
      "end",
      "create"
    ],
    [
      0.01185697000005348,
      "begin",
      "seed"
    ],
    [
      12.961532748000081,
      "end",
      "seed"
    ],
    [
      12.961539278000146,
      "begin",
      "steady"
    ],
    [
      13.06552997200015,
      "end",
      "steady"
    ],
    [
      13.065535631000103,
      "begin",
      "verify"
    ],
    [
      13.07043078200013,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "create": 0.008070886999803406,
    "seed": 12.949675778000028,
    "steady": 0.10399069400000371,
    "verify": 0.004895151000027909
  },
  "phase_max": {
    "create": {
      "VmHWM": 1224,
      "VmRSS": 1224,
      "RssAnon": 176,
      "RssFile": 1048,
      "RssShmem": 0,
      "rchar": 5812,
      "wchar": 19,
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
      "wchar": 644763757,
      "read_bytes": 0,
      "write_bytes": 509489152,
      "Pss": 4649,
      "Pss_Anon": 2708,
      "Pss_File": 1941,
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
      "Pss": 4649,
      "Pss_Anon": 2708,
      "Pss_File": 1941,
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
    "create": {
      "VmHWM": 1224,
      "VmRSS": 1224,
      "RssAnon": 176,
      "RssFile": 1048,
      "RssShmem": 0,
      "rchar": 5812,
      "wchar": 19,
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
      "wchar": 644763757,
      "read_bytes": 0,
      "write_bytes": 509489152,
      "Pss": 4649,
      "Pss_Anon": 2708,
      "Pss_File": 1941,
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
      "Pss": 4649,
      "Pss_Anon": 2708,
      "Pss_File": 1941,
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

<details><summary>sqlite-131072/reopen.json</summary>

```json
{
  "binary": "large-sqlite",
  "mode": "reopen",
  "n": 131072,
  "utc": "2026-12-03T18:05:44.430636+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 7392,
  "cpu_user": 0.008286,
  "cpu_sys": 0.023977,
  "wall_s": 0.1339899949998653,
  "events": [
    [
      0.005297215999917171,
      "begin",
      "reopen"
    ],
    [
      0.032218090000014854,
      "end",
      "reopen"
    ],
    [
      0.03222516000005271,
      "begin",
      "steady"
    ],
    [
      0.13240324899993539,
      "end",
      "steady"
    ],
    [
      0.13240782499997295,
      "begin",
      "verify"
    ],
    [
      0.13358676799998648,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "reopen": 0.026920874000097683,
    "steady": 0.10017808899988268,
    "verify": 0.0011789430000135326
  },
  "phase_max": {
    "reopen": {
      "VmHWM": 1640,
      "VmRSS": 1640,
      "RssAnon": 268,
      "RssFile": 1372,
      "RssShmem": 0,
      "rchar": 40184184,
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
      "Pss": 1384,
      "Pss_Anon": 320,
      "Pss_File": 1064,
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
      "rchar": 40184184,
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
      "Pss": 1384,
      "Pss_Anon": 320,
      "Pss_File": 1064,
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
    "Pss": 1384,
    "Pss_Anon": 320,
    "Pss_File": 1064,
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

<details><summary>sqlite-131072/seed.json</summary>

```json
{
  "binary": "large-sqlite",
  "mode": "seed",
  "n": 131072,
  "utc": "2026-12-03T18:05:42.745675+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 7388,
  "cpu_user": 0.825341,
  "cpu_sys": 0.087907,
  "wall_s": 1.6832972959998642,
  "events": [
    [
      0.002850611999974717,
      "begin",
      "create"
    ],
    [
      0.011124844999812922,
      "end",
      "create"
    ],
    [
      0.011129110999945624,
      "begin",
      "seed"
    ],
    [
      1.5760870439999053,
      "end",
      "seed"
    ],
    [
      1.576091760999816,
      "begin",
      "steady"
    ],
    [
      1.676290359999939,
      "end",
      "steady"
    ],
    [
      1.6762940859998707,
      "begin",
      "verify"
    ],
    [
      1.6818643019998945,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "create": 0.008274232999838205,
    "seed": 1.5649579329999597,
    "steady": 0.10019859900012307,
    "verify": 0.00557021600002372
  },
  "phase_max": {
    "create": {
      "VmHWM": 1220,
      "VmRSS": 1220,
      "RssAnon": 172,
      "RssFile": 1048,
      "RssShmem": 0,
      "rchar": 5812,
      "wchar": 19,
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
      "Pss": 3829,
      "Pss_Anon": 2688,
      "Pss_File": 1141,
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
      "Pss": 3829,
      "Pss_Anon": 2688,
      "Pss_File": 1141,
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
      "VmHWM": 1220,
      "VmRSS": 1220,
      "RssAnon": 172,
      "RssFile": 1048,
      "RssShmem": 0,
      "rchar": 5812,
      "wchar": 19,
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
      "Pss": 3829,
      "Pss_Anon": 2688,
      "Pss_File": 1141,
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
      "Pss": 3829,
      "Pss_Anon": 2688,
      "Pss_File": 1141,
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

<details><summary>sqlite-32768/reopen.json</summary>

```json
{
  "binary": "large-sqlite",
  "mode": "reopen",
  "n": 32768,
  "utc": "2026-12-03T18:05:12.195939+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 7304,
  "cpu_user": 0.0032159999999999997,
  "cpu_sys": 0.006744,
  "wall_s": 0.11095107899996037,
  "events": [
    [
      0.002975599999899714,
      "begin",
      "reopen"
    ],
    [
      0.009855947999994896,
      "end",
      "reopen"
    ],
    [
      0.00986308899996402,
      "begin",
      "steady"
    ],
    [
      0.11009280899997975,
      "end",
      "steady"
    ],
    [
      0.11009730599994327,
      "begin",
      "verify"
    ],
    [
      0.11052477799989902,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "reopen": 0.006880348000095182,
    "steady": 0.10022972000001573,
    "verify": 0.0004274719999557419
  },
  "phase_max": {
    "reopen": {
      "VmHWM": 1304,
      "VmRSS": 1304,
      "RssAnon": 180,
      "RssFile": 1124,
      "RssShmem": 0,
      "rchar": 5912,
      "wchar": 19,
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
      "Pss": 1292,
      "Pss_Anon": 324,
      "Pss_File": 968,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 1304,
      "VmRSS": 1304,
      "RssAnon": 180,
      "RssFile": 1124,
      "RssShmem": 0,
      "rchar": 5912,
      "wchar": 19,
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
      "Pss": 1292,
      "Pss_Anon": 324,
      "Pss_File": 968,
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
    "Pss": 1292,
    "Pss_Anon": 324,
    "Pss_File": 968,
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

<details><summary>sqlite-32768/seed.json</summary>

```json
{
  "binary": "large-sqlite",
  "mode": "seed",
  "n": 32768,
  "utc": "2026-12-03T18:05:11.678325+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 7096,
  "cpu_user": 0.20008499999999999,
  "cpu_sys": 0.04625,
  "wall_s": 0.5172629129999677,
  "events": [
    [
      0.003189612000142006,
      "begin",
      "create"
    ],
    [
      0.011553698999932749,
      "end",
      "create"
    ],
    [
      0.011559717999944041,
      "begin",
      "seed"
    ],
    [
      0.41633048200014855,
      "end",
      "seed"
    ],
    [
      0.41633644100011225,
      "begin",
      "steady"
    ],
    [
      0.5165407580000192,
      "end",
      "steady"
    ],
    [
      0.5165449940000144,
      "begin",
      "verify"
    ],
    [
      0.5166709929999342,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "create": 0.008364086999790743,
    "seed": 0.4047707640002045,
    "steady": 0.10020431699990695,
    "verify": 0.00012599899991982966
  },
  "phase_max": {
    "create": {
      "VmHWM": 1200,
      "VmRSS": 1200,
      "RssAnon": 172,
      "RssFile": 1028,
      "RssShmem": 0,
      "rchar": 5812,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "seed": {
      "VmHWM": 4132,
      "VmRSS": 4132,
      "RssAnon": 2440,
      "RssFile": 1692,
      "RssShmem": 0,
      "rchar": 9968,
      "wchar": 14346433,
      "read_bytes": 0,
      "write_bytes": 15437824,
      "Pss": 3208,
      "Pss_Anon": 2164,
      "Pss_File": 1044,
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
      "Pss": 3545,
      "Pss_Anon": 2500,
      "Pss_File": 1045,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "create": {
      "VmHWM": 1200,
      "VmRSS": 1200,
      "RssAnon": 172,
      "RssFile": 1028,
      "RssShmem": 0,
      "rchar": 5812,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "seed": {
      "VmHWM": 4132,
      "VmRSS": 4132,
      "RssAnon": 2440,
      "RssFile": 1692,
      "RssShmem": 0,
      "rchar": 9968,
      "wchar": 14346433,
      "read_bytes": 0,
      "write_bytes": 15437824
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
      "Pss": 3545,
      "Pss_Anon": 2500,
      "Pss_File": 1045,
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
    "Pss": 3545,
    "Pss_Anon": 2500,
    "Pss_File": 1045,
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

<details><summary>sqlite-4096/reopen.json</summary>

```json
{
  "binary": "large-sqlite",
  "mode": "reopen",
  "n": 4096,
  "utc": "2026-12-03T18:05:11.565241+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 7092,
  "cpu_user": 0.0,
  "cpu_sys": 0.010443,
  "wall_s": 0.11208556199994746,
  "events": [
    [
      0.005899032000115767,
      "begin",
      "reopen"
    ],
    [
      0.011338805000150387,
      "end",
      "reopen"
    ],
    [
      0.01134249999995518,
      "begin",
      "steady"
    ],
    [
      0.11159586600001603,
      "end",
      "steady"
    ],
    [
      0.11160010300000067,
      "begin",
      "verify"
    ],
    [
      0.1117245800001001,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "reopen": 0.00543977300003462,
    "steady": 0.10025336600006085,
    "verify": 0.0001244770000994322
  },
  "phase_max": {
    "reopen": {
      "VmHWM": 1180,
      "VmRSS": 1180,
      "RssAnon": 164,
      "RssFile": 1016,
      "RssShmem": 0,
      "rchar": 5912,
      "wchar": 19,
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
      "Pss": 1288,
      "Pss_Anon": 320,
      "Pss_File": 968,
      "Pss_Shmem": 0
    }
  },
  "phase_end": {
    "reopen": {
      "VmHWM": 1180,
      "VmRSS": 1180,
      "RssAnon": 164,
      "RssFile": 1016,
      "RssShmem": 0,
      "rchar": 5912,
      "wchar": 19,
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
      "Pss": 1288,
      "Pss_Anon": 320,
      "Pss_File": 968,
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
    "Pss": 1288,
    "Pss_Anon": 320,
    "Pss_File": 968,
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

<details><summary>sqlite-4096/seed.json</summary>

```json
{
  "binary": "large-sqlite",
  "mode": "seed",
  "n": 4096,
  "utc": "2026-12-03T18:05:11.403689+00:00",
  "exit": 0,
  "abort": null,
  "oracle": true,
  "rss_hwm_kiB": 7084,
  "cpu_user": 0.022569,
  "cpu_sys": 0.011543,
  "wall_s": 0.15944460100013202,
  "events": [
    [
      0.0028043940001225565,
      "begin",
      "create"
    ],
    [
      0.011001179000004413,
      "end",
      "create"
    ],
    [
      0.011005946000068434,
      "begin",
      "seed"
    ],
    [
      0.05448810899997625,
      "end",
      "seed"
    ],
    [
      0.05449522000003526,
      "begin",
      "steady"
    ],
    [
      0.15537379000011242,
      "end",
      "steady"
    ],
    [
      0.15537878700001784,
      "begin",
      "verify"
    ],
    [
      0.15682963700010077,
      "end",
      "verify"
    ]
  ],
  "phase_s": {
    "create": 0.008196784999881856,
    "seed": 0.043482162999907814,
    "steady": 0.10087857000007716,
    "verify": 0.0014508500000829372
  },
  "phase_max": {
    "create": {
      "VmHWM": 1208,
      "VmRSS": 1208,
      "RssAnon": 176,
      "RssFile": 1032,
      "RssShmem": 0,
      "rchar": 5812,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "seed": {
      "VmHWM": 2268,
      "VmRSS": 2268,
      "RssAnon": 576,
      "RssFile": 1692,
      "RssShmem": 0,
      "rchar": 9968,
      "wchar": 1619753,
      "read_bytes": 0,
      "write_bytes": 1814528,
      "Pss": 1620,
      "Pss_Anon": 576,
      "Pss_File": 1044,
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
      "Pss": 1625,
      "Pss_Anon": 580,
      "Pss_File": 1045,
      "Pss_Shmem": 0
    },
    "between": {
      "VmHWM": 2280,
      "VmRSS": 2280,
      "RssAnon": 580,
      "RssFile": 1700,
      "RssShmem": 0,
      "rchar": 9968,
      "wchar": 1722989,
      "read_bytes": 0,
      "write_bytes": 1925120
    }
  },
  "phase_end": {
    "create": {
      "VmHWM": 1208,
      "VmRSS": 1208,
      "RssAnon": 176,
      "RssFile": 1032,
      "RssShmem": 0,
      "rchar": 5812,
      "wchar": 19,
      "read_bytes": 0,
      "write_bytes": 0
    },
    "seed": {
      "VmHWM": 2268,
      "VmRSS": 2268,
      "RssAnon": 576,
      "RssFile": 1692,
      "RssShmem": 0,
      "rchar": 9968,
      "wchar": 1619753,
      "read_bytes": 0,
      "write_bytes": 1814528,
      "Pss": 1620,
      "Pss_Anon": 576,
      "Pss_File": 1044,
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
      "Pss": 1625,
      "Pss_Anon": 580,
      "Pss_File": 1045,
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
    "wchar": 1722989,
    "read_bytes": 0,
    "write_bytes": 1925120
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

## Additional allocator-domain observations (not release timings)
Large profile exit codes: {'compile': '0', 'reopen-heapprint': '0', 'reopen-heaptrack': '0', 'seed-heaptrack': '0', 'seed-heapprint': '0'}. Original integrated ZDM #16 rerun on candidate: pending. Full registration attempt exit 101: under RLIMIT_DATA 4 GiB rustc LLVM OOM (production compile and independent six-target 28/28 remain green); targeted exact unchanged test/worker bodies are retried with only unrelated test registrations removed. A successful integrated run covers only its original 72 SIGKILL cases; not a new whole ZDM proof.

### census131072/reopen.stdout
Fields: phase,domain,allocation calls,grows,frees,cumulative requested bytes,live bytes,peak absolute live bytes. Nested domains overlap Global; do not sum.
```csv
ALLOC_TOTAL,reopen,global,6580261,226404,5049027,1360072981,278165321,279085296
ALLOC_TOTAL,reopen,persistent,2119114,147523,1849806,635511232,104337512,104734616
ALLOC_TOTAL,reopen,native,23549,13311,7163,27332592,17039464,17044112
ALLOC_TOTAL,reopen,physical,5267,1026,4991,1805488,35163,36924
ALLOC_TOTAL,reopen,metadata,132972,46090,132972,112850632,0,21552
ALLOC_TOTAL,reopen,history,131079,6,7,7604448,7602176,7602176
ALLOC_TOTAL,reopen,history_scratch,1025,0,1025,50430240,0,49536
ALLOC_TOTAL,reopen,journal,1,0,1,37456,0,37456
ALLOC_TOTAL,reopen,codec,1027,3072,1027,124560,0,655
ALLOC_TOTAL,reopen,value,133120,0,0,16990208,16990208,16990208
ALLOC_TOTAL,steady,global,6580345,226404,5049078,1360090861,278172593,279085296
ALLOC_TOTAL,steady,persistent,2119114,147523,1849806,635511232,104337512,104734616
ALLOC_TOTAL,steady,native,23549,13311,7163,27332592,17039464,17044112
ALLOC_TOTAL,steady,physical,5267,1026,4991,1805488,35163,36924
ALLOC_TOTAL,steady,metadata,132973,46090,132973,112850728,0,21552
ALLOC_TOTAL,steady,history,131079,6,7,7604448,7602176,7602176
ALLOC_TOTAL,steady,history_scratch,1025,0,1025,50430240,0,49536
ALLOC_TOTAL,steady,journal,1,0,1,37456,0,37456
ALLOC_TOTAL,steady,codec,1027,3072,1027,124560,0,655
ALLOC_TOTAL,steady,value,133120,0,0,16990208,16990208,16990208
ALLOC_TOTAL,verify,global,6711447,226419,5180180,1378970069,278172593,293903401
ALLOC_TOTAL,verify,persistent,2119114,147523,1849806,635511232,104337512,104734616
ALLOC_TOTAL,verify,native,23550,13311,7164,27332688,17039464,17044112
ALLOC_TOTAL,verify,physical,5267,1026,4991,1805488,35163,36924
ALLOC_TOTAL,verify,metadata,132975,46090,132975,112850920,0,21552
ALLOC_TOTAL,verify,history,131079,6,7,7604448,7602176,7602176
ALLOC_TOTAL,verify,history_scratch,1025,0,1025,50430240,0,49536
ALLOC_TOTAL,verify,journal,1,0,1,37456,0,37456
ALLOC_TOTAL,verify,codec,1027,3072,1027,124560,0,655
ALLOC_TOTAL,verify,value,133120,0,0,16990208,16990208,16990208
ALLOC_TOTAL,allocator_trim_diagnostic,global,6711448,226419,5180181,1378970070,278172593,293903401
ALLOC_TOTAL,allocator_trim_diagnostic,persistent,2119114,147523,1849806,635511232,104337512,104734616
ALLOC_TOTAL,allocator_trim_diagnostic,native,23550,13311,7164,27332688,17039464,17044112
ALLOC_TOTAL,allocator_trim_diagnostic,physical,5267,1026,4991,1805488,35163,36924
ALLOC_TOTAL,allocator_trim_diagnostic,metadata,132975,46090,132975,112850920,0,21552
ALLOC_TOTAL,allocator_trim_diagnostic,history,131079,6,7,7604448,7602176,7602176
ALLOC_TOTAL,allocator_trim_diagnostic,history_scratch,1025,0,1025,50430240,0,49536
ALLOC_TOTAL,allocator_trim_diagnostic,journal,1,0,1,37456,0,37456
ALLOC_TOTAL,allocator_trim_diagnostic,codec,1027,3072,1027,124560,0,655
ALLOC_TOTAL,allocator_trim_diagnostic,value,133120,0,0,16990208,16990208,16990208
ALLOC_TOTAL,close,global,6711448,226419,6711440,1378970070,1849,293903401
ALLOC_TOTAL,close,persistent,2119114,147523,2119114,635511232,0,104734616
ALLOC_TOTAL,close,native,23550,13311,23550,27332688,0,17044112
ALLOC_TOTAL,close,physical,5267,1026,5267,1805488,0,36924
ALLOC_TOTAL,close,metadata,132975,46090,132975,112850920,0,21552
ALLOC_TOTAL,close,history,131079,6,131079,7604448,0,7602176
ALLOC_TOTAL,close,history_scratch,1025,0,1025,50430240,0,49536
ALLOC_TOTAL,close,journal,1,0,1,37456,0,37456
ALLOC_TOTAL,close,codec,1027,3072,1027,124560,0,655
ALLOC_TOTAL,close,value,133120,0,133120,16990208,0,16990208
```
### census131072/seed.stdout
Fields: phase,domain,allocation calls,grows,frees,cumulative requested bytes,live bytes,peak absolute live bytes. Nested domains overlap Global; do not sum.
```csv
ALLOC_TOTAL,create,global,391,2,217,274356,35495,83264
ALLOC_TOTAL,create,persistent,21,0,5,3840,3008,3040
ALLOC_TOTAL,create,native,2,0,2,2112,0,2112
ALLOC_TOTAL,create,physical,5,2,3,432,203,251
ALLOC_TOTAL,create,metadata,1,0,1,4096,0,4096
ALLOC_TOTAL,create,history,0,0,0,0,0,0
ALLOC_TOTAL,create,history_scratch,0,0,0,0,0,0
ALLOC_TOTAL,create,journal,0,0,0,0,0,0
ALLOC_TOTAL,create,codec,5,0,5,197633,0,65536
ALLOC_TOTAL,create,value,0,0,0,0,0,0
ALLOC_TOTAL,seed,global,13822756,343124,11633051,3074706468,341239503,342143023
ALLOC_TOTAL,seed,persistent,2900447,223299,2631139,832436864,104337512,104879112
ALLOC_TOTAL,seed,native,23549,13311,7163,27334544,17039464,17044112
ALLOC_TOTAL,seed,physical,5267,1026,4991,1805488,35163,36924
ALLOC_TOTAL,seed,metadata,655212,46090,655212,162084552,0,20480
ALLOC_TOTAL,seed,history,131079,6,7,7604448,7602176,7602176
ALLOC_TOTAL,seed,history_scratch,1025,0,1025,50430240,0,49536
ALLOC_TOTAL,seed,journal,2048,10240,2048,134217728,0,65536
ALLOC_TOTAL,seed,codec,1029,3072,1029,320513,0,65536
ALLOC_TOTAL,seed,value,265216,0,131072,33898496,17121280,17121280
ALLOC_TOTAL,steady,global,13822771,343124,11633066,3074709380,341239503,342143023
ALLOC_TOTAL,steady,persistent,2900447,223299,2631139,832436864,104337512,104879112
ALLOC_TOTAL,steady,native,23549,13311,7163,27334544,17039464,17044112
ALLOC_TOTAL,steady,physical,5267,1026,4991,1805488,35163,36924
ALLOC_TOTAL,steady,metadata,655213,46090,655213,162084648,0,20480
ALLOC_TOTAL,steady,history,131079,6,7,7604448,7602176,7602176
ALLOC_TOTAL,steady,history_scratch,1025,0,1025,50430240,0,49536
ALLOC_TOTAL,steady,journal,2048,10240,2048,134217728,0,65536
ALLOC_TOTAL,steady,codec,1029,3072,1029,320513,0,65536
ALLOC_TOTAL,steady,value,265216,0,131072,33898496,17121280,17121280
ALLOC_TOTAL,verify,global,13953873,343139,11764168,3093588588,341239503,356970311
ALLOC_TOTAL,verify,persistent,2900447,223299,2631139,832436864,104337512,104879112
ALLOC_TOTAL,verify,native,23550,13311,7164,27334640,17039464,17044112
ALLOC_TOTAL,verify,physical,5267,1026,4991,1805488,35163,36924
ALLOC_TOTAL,verify,metadata,655215,46090,655215,162084840,0,20480
ALLOC_TOTAL,verify,history,131079,6,7,7604448,7602176,7602176
ALLOC_TOTAL,verify,history_scratch,1025,0,1025,50430240,0,49536
ALLOC_TOTAL,verify,journal,2048,10240,2048,134217728,0,65536
ALLOC_TOTAL,verify,codec,1029,3072,1029,320513,0,65536
ALLOC_TOTAL,verify,value,265216,0,131072,33898496,17121280,17121280
ALLOC_TOTAL,allocator_trim_diagnostic,global,13953874,343139,11764169,3093588589,341239503,356970311
ALLOC_TOTAL,allocator_trim_diagnostic,persistent,2900447,223299,2631139,832436864,104337512,104879112
ALLOC_TOTAL,allocator_trim_diagnostic,native,23550,13311,7164,27334640,17039464,17044112
ALLOC_TOTAL,allocator_trim_diagnostic,physical,5267,1026,4991,1805488,35163,36924
ALLOC_TOTAL,allocator_trim_diagnostic,metadata,655215,46090,655215,162084840,0,20480
ALLOC_TOTAL,allocator_trim_diagnostic,history,131079,6,7,7604448,7602176,7602176
ALLOC_TOTAL,allocator_trim_diagnostic,history_scratch,1025,0,1025,50430240,0,49536
ALLOC_TOTAL,allocator_trim_diagnostic,journal,2048,10240,2048,134217728,0,65536
ALLOC_TOTAL,allocator_trim_diagnostic,codec,1029,3072,1029,320513,0,65536
ALLOC_TOTAL,allocator_trim_diagnostic,value,265216,0,131072,33898496,17121280,17121280
ALLOC_TOTAL,close,global,13953874,343139,13953866,3093588589,1847,356970311
ALLOC_TOTAL,close,persistent,2900447,223299,2900447,832436864,0,104879112
ALLOC_TOTAL,close,native,23550,13311,23550,27334640,0,17044112
ALLOC_TOTAL,close,physical,5267,1026,5267,1805488,0,36924
ALLOC_TOTAL,close,metadata,655215,46090,655215,162084840,0,20480
ALLOC_TOTAL,close,history,131079,6,131079,7604448,0,7602176
ALLOC_TOTAL,close,history_scratch,1025,0,1025,50430240,0,49536
ALLOC_TOTAL,close,journal,2048,10240,2048,134217728,0,65536
ALLOC_TOTAL,close,codec,1029,3072,1029,320513,0,65536
ALLOC_TOTAL,close,value,265216,0,265216,33898496,0,17121280
```
### census32768/reopen.stdout
Fields: phase,domain,allocation calls,grows,frees,cumulative requested bytes,live bytes,peak absolute live bytes. Nested domains overlap Global; do not sum.
```csv
ALLOC_TOTAL,reopen,global,1467110,57233,1081622,322288191,69669364,70353738
ALLOC_TOTAL,reopen,persistent,439996,37492,371387,148231808,26096664,26474776
ALLOC_TOTAL,reopen,native,5885,3327,1787,6830064,4259944,4264592
ALLOC_TOTAL,reopen,physical,1271,258,1199,438832,8955,10620
ALLOC_TOTAL,reopen,metadata,35077,11530,35077,28254296,0,21552
ALLOC_TOTAL,reopen,history,32775,6,7,1902816,1900544,1900544
ALLOC_TOTAL,reopen,history_scratch,257,0,257,12607776,0,49536
ALLOC_TOTAL,reopen,journal,1,0,1,37456,0,37456
ALLOC_TOTAL,reopen,codec,259,768,259,32400,0,655
ALLOC_TOTAL,reopen,value,33280,0,0,4247552,4247552,4247552
ALLOC_TOTAL,steady,global,1467194,57233,1081673,322306071,69676636,70353738
ALLOC_TOTAL,steady,persistent,439996,37492,371387,148231808,26096664,26474776
ALLOC_TOTAL,steady,native,5885,3327,1787,6830064,4259944,4264592
ALLOC_TOTAL,steady,physical,1271,258,1199,438832,8955,10620
ALLOC_TOTAL,steady,metadata,35078,11530,35078,28254392,0,21552
ALLOC_TOTAL,steady,history,32775,6,7,1902816,1900544,1900544
ALLOC_TOTAL,steady,history_scratch,257,0,257,12607776,0,49536
ALLOC_TOTAL,steady,journal,1,0,1,37456,0,37456
ALLOC_TOTAL,steady,codec,259,768,259,32400,0,655
ALLOC_TOTAL,steady,value,33280,0,0,4247552,4247552,4247552
ALLOC_TOTAL,verify,global,1499992,57246,1114471,327029503,69676636,73610964
ALLOC_TOTAL,verify,persistent,439996,37492,371387,148231808,26096664,26474776
ALLOC_TOTAL,verify,native,5886,3327,1788,6830160,4259944,4264592
ALLOC_TOTAL,verify,physical,1271,258,1199,438832,8955,10620
ALLOC_TOTAL,verify,metadata,35080,11530,35080,28254584,0,21552
ALLOC_TOTAL,verify,history,32775,6,7,1902816,1900544,1900544
ALLOC_TOTAL,verify,history_scratch,257,0,257,12607776,0,49536
ALLOC_TOTAL,verify,journal,1,0,1,37456,0,37456
ALLOC_TOTAL,verify,codec,259,768,259,32400,0,655
ALLOC_TOTAL,verify,value,33280,0,0,4247552,4247552,4247552
ALLOC_TOTAL,allocator_trim_diagnostic,global,1499993,57246,1114472,327029504,69676636,73610964
ALLOC_TOTAL,allocator_trim_diagnostic,persistent,439996,37492,371387,148231808,26096664,26474776
ALLOC_TOTAL,allocator_trim_diagnostic,native,5886,3327,1788,6830160,4259944,4264592
ALLOC_TOTAL,allocator_trim_diagnostic,physical,1271,258,1199,438832,8955,10620
ALLOC_TOTAL,allocator_trim_diagnostic,metadata,35080,11530,35080,28254584,0,21552
ALLOC_TOTAL,allocator_trim_diagnostic,history,32775,6,7,1902816,1900544,1900544
ALLOC_TOTAL,allocator_trim_diagnostic,history_scratch,257,0,257,12607776,0,49536
ALLOC_TOTAL,allocator_trim_diagnostic,journal,1,0,1,37456,0,37456
ALLOC_TOTAL,allocator_trim_diagnostic,codec,259,768,259,32400,0,655
ALLOC_TOTAL,allocator_trim_diagnostic,value,33280,0,0,4247552,4247552,4247552
ALLOC_TOTAL,close,global,1499993,57246,1499985,327029504,1847,73610964
ALLOC_TOTAL,close,persistent,439996,37492,439996,148231808,0,26474776
ALLOC_TOTAL,close,native,5886,3327,5886,6830160,0,4264592
ALLOC_TOTAL,close,physical,1271,258,1271,438832,0,10620
ALLOC_TOTAL,close,metadata,35080,11530,35080,28254584,0,21552
ALLOC_TOTAL,close,history,32775,6,32775,1902816,0,1900544
ALLOC_TOTAL,close,history_scratch,257,0,257,12607776,0,49536
ALLOC_TOTAL,close,journal,1,0,1,37456,0,37456
ALLOC_TOTAL,close,codec,259,768,259,32400,0,655
ALLOC_TOTAL,close,value,33280,0,33280,4247552,0,4247552
```
### census32768/seed.stdout
Fields: phase,domain,allocation calls,grows,frees,cumulative requested bytes,live bytes,peak absolute live bytes. Nested domains overlap Global; do not sum.
```csv
ALLOC_TOTAL,create,global,391,2,217,274350,35490,83260
ALLOC_TOTAL,create,persistent,21,0,5,3840,3008,3040
ALLOC_TOTAL,create,native,2,0,2,2112,0,2112
ALLOC_TOTAL,create,physical,5,2,3,432,203,251
ALLOC_TOTAL,create,metadata,1,0,1,4096,0,4096
ALLOC_TOTAL,create,history,0,0,0,0,0,0
ALLOC_TOTAL,create,history_scratch,0,0,0,0,0,0
ALLOC_TOTAL,create,journal,0,0,0,0,0,0
ALLOC_TOTAL,create,codec,5,0,5,197633,0,65536
ALLOC_TOTAL,create,value,0,0,0,0,0,0
ALLOC_TOTAL,seed,global,3277869,86405,2727734,751089390,85447034,86303450
ALLOC_TOTAL,seed,persistent,635345,56436,566736,197467968,26096664,26610648
ALLOC_TOTAL,seed,native,5885,3327,1787,6832016,4259944,4264592
ALLOC_TOTAL,seed,physical,1271,258,1199,438832,8955,10620
ALLOC_TOTAL,seed,metadata,165637,11530,165637,40562776,0,20480
ALLOC_TOTAL,seed,history,32775,6,7,1902816,1900544,1900544
ALLOC_TOTAL,seed,history_scratch,257,0,257,12607776,0,49536
ALLOC_TOTAL,seed,journal,512,2560,512,33554432,0,65536
ALLOC_TOTAL,seed,codec,261,768,261,228353,0,65536
ALLOC_TOTAL,seed,value,66304,0,32768,8474624,4280320,4280320
ALLOC_TOTAL,steady,global,3277884,86405,2727749,751092302,85447034,86303450
ALLOC_TOTAL,steady,persistent,635345,56436,566736,197467968,26096664,26610648
ALLOC_TOTAL,steady,native,5885,3327,1787,6832016,4259944,4264592
ALLOC_TOTAL,steady,physical,1271,258,1199,438832,8955,10620
ALLOC_TOTAL,steady,metadata,165638,11530,165638,40562872,0,20480
ALLOC_TOTAL,steady,history,32775,6,7,1902816,1900544,1900544
ALLOC_TOTAL,steady,history_scratch,257,0,257,12607776,0,49536
ALLOC_TOTAL,steady,journal,512,2560,512,33554432,0,65536
ALLOC_TOTAL,steady,codec,261,768,261,228353,0,65536
ALLOC_TOTAL,steady,value,66304,0,32768,8474624,4280320,4280320
ALLOC_TOTAL,verify,global,3310682,86418,2760547,755815734,85447034,89381362
ALLOC_TOTAL,verify,persistent,635345,56436,566736,197467968,26096664,26610648
ALLOC_TOTAL,verify,native,5886,3327,1788,6832112,4259944,4264592
ALLOC_TOTAL,verify,physical,1271,258,1199,438832,8955,10620
ALLOC_TOTAL,verify,metadata,165640,11530,165640,40563064,0,20480
ALLOC_TOTAL,verify,history,32775,6,7,1902816,1900544,1900544
ALLOC_TOTAL,verify,history_scratch,257,0,257,12607776,0,49536
ALLOC_TOTAL,verify,journal,512,2560,512,33554432,0,65536
ALLOC_TOTAL,verify,codec,261,768,261,228353,0,65536
ALLOC_TOTAL,verify,value,66304,0,32768,8474624,4280320,4280320
ALLOC_TOTAL,allocator_trim_diagnostic,global,3310683,86418,2760548,755815735,85447034,89381362
ALLOC_TOTAL,allocator_trim_diagnostic,persistent,635345,56436,566736,197467968,26096664,26610648
ALLOC_TOTAL,allocator_trim_diagnostic,native,5886,3327,1788,6832112,4259944,4264592
ALLOC_TOTAL,allocator_trim_diagnostic,physical,1271,258,1199,438832,8955,10620
ALLOC_TOTAL,allocator_trim_diagnostic,metadata,165640,11530,165640,40563064,0,20480
ALLOC_TOTAL,allocator_trim_diagnostic,history,32775,6,7,1902816,1900544,1900544
ALLOC_TOTAL,allocator_trim_diagnostic,history_scratch,257,0,257,12607776,0,49536
ALLOC_TOTAL,allocator_trim_diagnostic,journal,512,2560,512,33554432,0,65536
ALLOC_TOTAL,allocator_trim_diagnostic,codec,261,768,261,228353,0,65536
ALLOC_TOTAL,allocator_trim_diagnostic,value,66304,0,32768,8474624,4280320,4280320
ALLOC_TOTAL,close,global,3310683,86418,3310675,755815735,1845,89381362
ALLOC_TOTAL,close,persistent,635345,56436,635345,197467968,0,26610648
ALLOC_TOTAL,close,native,5886,3327,5886,6832112,0,4264592
ALLOC_TOTAL,close,physical,1271,258,1271,438832,0,10620
ALLOC_TOTAL,close,metadata,165640,11530,165640,40563064,0,20480
ALLOC_TOTAL,close,history,32775,6,32775,1902816,0,1900544
ALLOC_TOTAL,close,history_scratch,257,0,257,12607776,0,49536
ALLOC_TOTAL,close,journal,512,2560,512,33554432,0,65536
ALLOC_TOTAL,close,codec,261,768,261,228353,0,65536
ALLOC_TOTAL,close,value,66304,0,66304,8474624,0,4280320
```
Confirmed all 24 scalar seed/reopen process cells. c1702 N1M: 2,968,744 KiB seed and 2,428,016 KiB fresh reopen. Baseline 2,968,736 / 2,427,892 KiB. SQLite 7,392 / 7,396 KiB whole HWM; constant-ish on this bounded cache workload. CFMD 1M seed steady anon 2,818,372 KiB, replay steady anon 2,279,280 KiB. It is not page-cache or compiler.
N131072 instrumented Global live seed 341,239,503 B, reopen 278,165,321 B. Independent Persistent census 104,337,512 B live both; do not add domain to Global. Dropping database releases domains to zero, Global close ≈1.8KiB. malloc_trim after point+count retained 370,188 KiB anonymous vs 370,244 KiB steady (seed), 298,184 vs 298,452 KiB (reopen); live ownership and in-use pages dominate, not allocator cache. Exact c1702 extracted Heaptrack seed N32768 89.46 MB peak requested heap; historical coordinate persistent upsert three distinct stack bins 4.36+3.79+3.62 MB plus 1.52 MB branch bounds (rounded byte bins, not cumulative requests). WAL decoded Carrier, row clones, B1 and ModelDelta separately visible; no claim that one owner dominates all memory.
Forward c1703 is isolated and not part of this archive. In-memory history coordinate factorization by shared native scope, narrow keys, exact independent full-coordinate oracle, no persistence schema change. Verification pending.
- reopen-heapprint.stdout: peak heap memory consumption: 73.68M; peak RSS (including heaptrack overhead): 104.76M
- seed-heapprint.stdout: peak heap memory consumption: 89.46M; peak RSS (including heaptrack overhead): 123.79M
## Durability, remaining costs
Scalar reopen and Γ/Bag reopen remain the largest absolute gaps after seed fix; the common replay path depends on full per-edge exact-B1 and prepare/history rebuild. Before editing identify duplicate owner lifetimes and byte copies at large N, not simply higher observed total RSS. Other open operations incl Watch init, historical point and mixed retained without relaxed guarantees. `CFMD_PASS653_PROFILE` and extracted Heaptrack/Callgrind diagnostics separate from paired timing.

## Raw timing ns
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
### c1702-previous/scalar
SHA256 ea7737d73f0a52e58dd66bc44b8569e7fb67b719b96fa52d355a8b33b8652eec
```csv
n,pair,order,engine,op,cycle,ns,included
4096,0,AB,A,delete,0,1252238,0
4096,0,AB,A,delete,1,975169,0
4096,0,AB,A,delete,2,996703,1
4096,0,AB,A,delete,3,987849,1
4096,0,AB,A,delete,4,1122137,1
4096,0,AB,A,delete,5,1141111,1
4096,0,AB,A,delete,6,1018156,1
4096,0,AB,A,delete,7,1009733,1
4096,0,AB,A,delta,33,118112,0
4096,0,AB,A,delta,34,23587,0
4096,0,AB,A,delta,35,33752,0
4096,0,AB,A,delta,36,28113,0
4096,0,AB,A,delta,37,29516,0
4096,0,AB,A,delta,38,27062,0
4096,0,AB,A,delta,39,28945,0
4096,0,AB,A,delta,40,45030,0
4096,0,AB,A,delta,41,33772,0
4096,0,AB,A,delta,42,26431,0
4096,0,AB,A,delta,43,26742,0
4096,0,AB,A,delta,44,27363,0
4096,0,AB,A,delta,45,28124,1
4096,0,AB,A,delta,46,24328,1
4096,0,AB,A,delta,47,35084,1
4096,0,AB,A,delta,48,26120,1
4096,0,AB,A,delta,49,26191,1
4096,0,AB,A,delta,50,27893,1
4096,0,AB,A,delta,51,29305,1
4096,0,AB,A,delta,52,24768,1
4096,0,AB,A,delta,53,34113,1
4096,0,AB,A,delta,54,26401,1
4096,0,AB,A,delta,55,27092,1
4096,0,AB,A,delta,56,27543,1
4096,0,AB,A,delta,57,27803,1
4096,0,AB,A,delta,58,24848,1
4096,0,AB,A,delta,59,35625,1
4096,0,AB,A,delta,60,27202,1
4096,0,AB,A,delta,61,27243,1
4096,0,AB,A,delta,62,29165,1
4096,0,AB,A,delta,63,28234,1
4096,0,AB,A,delta,64,53303,1
4096,0,AB,A,delta,65,35655,1
4096,0,AB,A,delta,66,27743,1
4096,0,AB,A,delta,67,26511,1
4096,0,AB,A,delta,68,27102,1
4096,0,AB,A,delta,69,26320,1
4096,0,AB,A,delta,70,25309,1
4096,0,AB,A,delta,71,33552,1
4096,0,AB,A,delta,72,24929,1
4096,0,AB,A,delta,73,25640,1
4096,0,AB,A,delta,74,25069,1
4096,0,AB,A,delta,75,28003,1
4096,0,AB,A,delta,76,24818,1
4096,0,AB,A,delta,77,32981,1
4096,0,AB,A,delta,78,25780,1
4096,0,AB,A,delta,79,27182,1
4096,0,AB,A,delta,80,26611,1
4096,0,AB,A,filter,0,381340,0
4096,0,AB,A,filter,1,446461,0
4096,0,AB,A,filter,2,351133,1
4096,0,AB,A,filter,3,398366,1
4096,0,AB,A,filter,4,374349,1
4096,0,AB,A,filter,5,378526,1
4096,0,AB,A,filter,6,376492,1
4096,0,AB,A,filter,7,344873,1
4096,0,AB,A,history,0,842083,1
4096,0,AB,A,history_point,0,237377,1
4096,0,AB,A,insert,0,1262494,0
4096,0,AB,A,insert,1,1162118,0
4096,0,AB,A,insert,2,1063246,1
4096,0,AB,A,insert,3,1313743,1
4096,0,AB,A,insert,4,1260661,1
4096,0,AB,A,insert,5,1134526,1
4096,0,AB,A,insert,6,1188700,1
4096,0,AB,A,insert,7,1254021,1
4096,0,AB,A,inverse,0,1273021,0
4096,0,AB,A,inverse,1,940917,0
4096,0,AB,A,inverse,2,983762,1
4096,0,AB,A,inverse,3,1150441,1
4096,0,AB,A,inverse,4,1188369,1
4096,0,AB,A,inverse,5,1108536,1
4096,0,AB,A,inverse,6,967648,1
4096,0,AB,A,inverse,7,1077012,1
4096,0,AB,A,mixed,0,1228892,0
4096,0,AB,A,mixed,1,1082916,0
4096,0,AB,A,mixed,2,1096447,1
4096,0,AB,A,mixed,3,1204544,1
4096,0,AB,A,mixed,4,1313132,1
4096,0,AB,A,mixed,5,1197784,1
4096,0,AB,A,mixed,6,1155849,1
4096,0,AB,A,mixed,7,1040039,1
4096,0,AB,A,point,0,30327,0
4096,0,AB,A,point,1,26161,0
4096,0,AB,A,point,2,24227,1
4096,0,AB,A,point,3,24408,1
4096,0,AB,A,point,4,25500,1
4096,0,AB,A,point,5,27212,1
4096,0,AB,A,point,6,25529,1
4096,0,AB,A,point,7,25991,1
4096,0,AB,A,redo,0,1117439,0
4096,0,AB,A,redo,1,1017194,0
4096,0,AB,A,redo,2,1013479,1
4096,0,AB,A,redo,3,1165273,1
4096,0,AB,A,redo,4,1272920,1
4096,0,AB,A,redo,5,1156240,1
4096,0,AB,A,redo,6,1019668,1
4096,0,AB,A,redo,7,1007910,1
4096,0,AB,A,reopen,0,34386195,1
4096,0,AB,A,retry,0,26350,0
4096,0,AB,A,retry,1,42816,0
4096,0,AB,A,retry,2,25770,1
4096,0,AB,A,retry,3,24378,1
4096,0,AB,A,retry,4,26090,1
4096,0,AB,A,retry,5,25169,1
4096,0,AB,A,retry,6,25940,1
4096,0,AB,A,retry,7,24157,1
4096,0,AB,A,seed,0,102511666,1
4096,0,AB,A,top,0,309679,0
4096,0,AB,A,top,1,311513,0
4096,0,AB,A,top,2,315408,1
4096,0,AB,A,top,3,298943,1
4096,0,AB,A,top,4,294345,1
4096,0,AB,A,top,5,318273,1
4096,0,AB,A,top,6,337222,1
4096,0,AB,A,top,7,342260,1
4096,0,AB,A,update,0,1258908,0
4096,0,AB,A,update,1,989462,0
4096,0,AB,A,update,2,955048,1
4096,0,AB,A,update,3,1015171,1
4096,0,AB,A,update,4,1125613,1
4096,0,AB,A,update,5,1133484,1
4096,0,AB,A,update,6,977884,1
4096,0,AB,A,update,7,1018777,1
4096,0,AB,A,watch_init,0,2258395,1
4096,0,AB,B,delete,0,1367557,0
4096,0,AB,B,delete,1,1301084,0
4096,0,AB,B,delete,2,1058118,1
4096,0,AB,B,delete,3,1473541,1
4096,0,AB,B,delete,4,1102657,1
4096,0,AB,B,delete,5,987879,1
4096,0,AB,B,delete,6,1061283,1
4096,0,AB,B,delete,7,1516868,1
4096,0,AB,B,delta,33,78672,0
4096,0,AB,B,delta,34,26732,0
4096,0,AB,B,delta,35,88367,0
4096,0,AB,B,delta,36,30037,0
4096,0,AB,B,delta,37,28885,0
4096,0,AB,B,delta,38,27623,0
4096,0,AB,B,delta,39,29385,0
4096,0,AB,B,delta,40,24207,0
4096,0,AB,B,delta,41,34824,0
4096,0,AB,B,delta,42,26181,0
4096,0,AB,B,delta,43,25950,0
4096,0,AB,B,delta,44,26000,0
4096,0,AB,B,delta,45,26952,1
4096,0,AB,B,delta,46,24789,1
4096,0,AB,B,delta,47,33532,1
4096,0,AB,B,delta,48,25259,1
4096,0,AB,B,delta,49,26181,1
4096,0,AB,B,delta,50,26181,1
4096,0,AB,B,delta,51,31870,1
4096,0,AB,B,delta,52,24909,1
4096,0,AB,B,delta,53,34112,1
4096,0,AB,B,delta,54,27052,1
4096,0,AB,B,delta,55,26782,1
4096,0,AB,B,delta,56,27803,1
4096,0,AB,B,delta,57,26632,1
4096,0,AB,B,delta,58,40573,1
4096,0,AB,B,delta,59,33602,1
4096,0,AB,B,delta,60,25610,1
4096,0,AB,B,delta,61,25971,1
4096,0,AB,B,delta,62,26120,1
4096,0,AB,B,delta,63,24838,1
4096,0,AB,B,delta,64,22986,1
4096,0,AB,B,delta,65,34553,1
4096,0,AB,B,delta,66,23847,1
4096,0,AB,B,delta,67,24097,1
4096,0,AB,B,delta,68,41524,1
4096,0,AB,B,delta,69,24177,1
4096,0,AB,B,delta,70,23627,1
4096,0,AB,B,delta,71,39701,1
4096,0,AB,B,delta,72,27473,1
4096,0,AB,B,delta,73,29796,1
4096,0,AB,B,delta,74,29747,1
4096,0,AB,B,delta,75,35806,1
4096,0,AB,B,delta,76,28333,1
4096,0,AB,B,delta,77,41584,1
4096,0,AB,B,delta,78,30918,1
4096,0,AB,B,delta,79,30637,1
4096,0,AB,B,delta,80,31108,1
4096,0,AB,B,filter,0,472882,0
4096,0,AB,B,filter,1,583924,0
4096,0,AB,B,filter,2,695697,1
4096,0,AB,B,filter,3,544333,1
4096,0,AB,B,filter,4,423285,1
4096,0,AB,B,filter,5,514396,1
4096,0,AB,B,filter,6,437337,1
4096,0,AB,B,filter,7,407932,1
4096,0,AB,B,history,0,998776,1
4096,0,AB,B,history_point,0,263918,1
4096,0,AB,B,insert,0,1512731,0
4096,0,AB,B,insert,1,1236403,0
4096,0,AB,B,insert,2,1284799,1
4096,0,AB,B,insert,3,1287423,1
4096,0,AB,B,insert,4,1416132,1
4096,0,AB,B,insert,5,1253049,1
4096,0,AB,B,insert,6,1031036,1
4096,0,AB,B,insert,7,1392575,1
4096,0,AB,B,inverse,0,1325351,0
4096,0,AB,B,inverse,1,1141206,0
4096,0,AB,B,inverse,2,1270597,1
4096,0,AB,B,inverse,3,1947234,1
4096,0,AB,B,inverse,4,1174969,1
4096,0,AB,B,inverse,5,1161017,1
4096,0,AB,B,inverse,6,1231777,1
4096,0,AB,B,inverse,7,1301525,1
4096,0,AB,B,mixed,0,1604985,0
4096,0,AB,B,mixed,1,1516757,0
4096,0,AB,B,mixed,2,1423062,1
4096,0,AB,B,mixed,3,1266260,1
4096,0,AB,B,mixed,4,1365143,1
4096,0,AB,B,mixed,5,1579455,1
4096,0,AB,B,mixed,6,1299526,1
4096,0,AB,B,mixed,7,1620759,1
4096,0,AB,B,point,0,383724,0
4096,0,AB,B,point,1,18619,0
4096,0,AB,B,point,2,98533,1
4096,0,AB,B,point,3,21644,1
4096,0,AB,B,point,4,98663,1
4096,0,AB,B,point,5,23496,1
4096,0,AB,B,point,6,40002,1
4096,0,AB,B,point,7,31118,1
4096,0,AB,B,redo,0,1210163,0
4096,0,AB,B,redo,1,1204174,0
4096,0,AB,B,redo,2,1235542,1
4096,0,AB,B,redo,3,1365208,1
4096,0,AB,B,redo,4,1392245,1
4096,0,AB,B,redo,5,1329748,1
4096,0,AB,B,redo,6,1418045,1
4096,0,AB,B,redo,7,1428472,1
4096,0,AB,B,reopen,0,38655884,1
4096,0,AB,B,retry,0,30908,0
4096,0,AB,B,retry,1,27092,0
4096,0,AB,B,retry,2,24518,1
4096,0,AB,B,retry,3,25249,1
4096,0,AB,B,retry,4,26912,1
4096,0,AB,B,retry,5,23056,1
4096,0,AB,B,retry,6,22745,1
4096,0,AB,B,retry,7,26982,1
4096,0,AB,B,seed,0,293371690,1
4096,0,AB,B,top,0,571064,0
4096,0,AB,B,top,1,313846,0
4096,0,AB,B,top,2,385407,1
4096,0,AB,B,top,3,331704,1
4096,0,AB,B,top,4,318252,1
4096,0,AB,B,top,5,319685,1
4096,0,AB,B,top,6,293104,1
4096,0,AB,B,top,7,293575,1
4096,0,AB,B,update,0,1866469,0
4096,0,AB,B,update,1,1561688,0
4096,0,AB,B,update,2,1340304,1
4096,0,AB,B,update,3,1226028,1
4096,0,AB,B,update,4,1425066,1
4096,0,AB,B,update,5,1102898,1
4096,0,AB,B,update,6,1323829,1
4096,0,AB,B,update,7,1287814,1
4096,0,AB,B,watch_init,0,5732473,1
4096,1,BA,B,delete,0,1451176,0
4096,1,BA,B,delete,1,1173616,0
4096,1,BA,B,delete,2,1024395,1
4096,1,BA,B,delete,3,1208140,1
4096,1,BA,B,delete,4,1156480,1
4096,1,BA,B,delete,5,946976,1
4096,1,BA,B,delete,6,1343399,1
4096,1,BA,B,delete,7,1254121,1
4096,1,BA,B,delta,33,42456,0
4096,1,BA,B,delta,34,23717,0
4096,1,BA,B,delta,35,35084,0
4096,1,BA,B,delta,36,27483,0
4096,1,BA,B,delta,37,26982,0
4096,1,BA,B,delta,38,28554,0
4096,1,BA,B,delta,39,43107,0
4096,1,BA,B,delta,40,24067,0
4096,1,BA,B,delta,41,33842,0
4096,1,BA,B,delta,42,25921,0
4096,1,BA,B,delta,43,27933,0
4096,1,BA,B,delta,44,27263,0
4096,1,BA,B,delta,45,26461,1
4096,1,BA,B,delta,46,24067,1
4096,1,BA,B,delta,47,33311,1
4096,1,BA,B,delta,48,25039,1
4096,1,BA,B,delta,49,25159,1
4096,1,BA,B,delta,50,25169,1
4096,1,BA,B,delta,51,25399,1
4096,1,BA,B,delta,52,23776,1
4096,1,BA,B,delta,53,61095,1
4096,1,BA,B,delta,54,25449,1
4096,1,BA,B,delta,55,31789,1
4096,1,BA,B,delta,56,26572,1
4096,1,BA,B,delta,57,26822,1
4096,1,BA,B,delta,58,24288,1
4096,1,BA,B,delta,59,34203,1
4096,1,BA,B,delta,60,26301,1
4096,1,BA,B,delta,61,28635,1
4096,1,BA,B,delta,62,66302,1
4096,1,BA,B,delta,63,26822,1
4096,1,BA,B,delta,64,23396,1
4096,1,BA,B,delta,65,33913,1
4096,1,BA,B,delta,66,24087,1
4096,1,BA,B,delta,67,24779,1
4096,1,BA,B,delta,68,30847,1
4096,1,BA,B,delta,69,29996,1
4096,1,BA,B,delta,70,27613,1
4096,1,BA,B,delta,71,56938,1
4096,1,BA,B,delta,72,27593,1
4096,1,BA,B,delta,73,29195,1
4096,1,BA,B,delta,74,29015,1
4096,1,BA,B,delta,75,26251,1
4096,1,BA,B,delta,76,22655,1
4096,1,BA,B,delta,77,33141,1
4096,1,BA,B,delta,78,69097,1
4096,1,BA,B,delta,79,25970,1
4096,1,BA,B,delta,80,29455,1
4096,1,BA,B,filter,0,347187,0
4096,1,BA,B,filter,1,451629,0
4096,1,BA,B,filter,2,381220,1
4096,1,BA,B,filter,3,354569,1
4096,1,BA,B,filter,4,591195,1
4096,1,BA,B,filter,5,370243,1
4096,1,BA,B,filter,6,360227,1
4096,1,BA,B,filter,7,760427,1
4096,1,BA,B,history,0,1003744,1
4096,1,BA,B,history_point,0,261024,1
4096,1,BA,B,insert,0,2309715,0
4096,1,BA,B,insert,1,1346404,0
4096,1,BA,B,insert,2,1320454,1
4096,1,BA,B,insert,3,987098,1
4096,1,BA,B,insert,4,1345823,1
4096,1,BA,B,insert,5,1296247,1
4096,1,BA,B,insert,6,1292811,1
4096,1,BA,B,insert,7,1728035,1
4096,1,BA,B,inverse,0,1412015,0
4096,1,BA,B,inverse,1,2029101,0
4096,1,BA,B,inverse,2,1159655,1
4096,1,BA,B,inverse,3,1085159,1
4096,1,BA,B,inverse,4,1139924,1
4096,1,BA,B,inverse,5,1012868,1
4096,1,BA,B,inverse,6,1213949,1
4096,1,BA,B,inverse,7,1242524,1
4096,1,BA,B,mixed,0,1474031,0
4096,1,BA,B,mixed,1,1453690,0
4096,1,BA,B,mixed,2,1183793,1
4096,1,BA,B,mixed,3,1623964,1
4096,1,BA,B,mixed,4,1576270,1
4096,1,BA,B,mixed,5,1459940,1
4096,1,BA,B,mixed,6,1378173,1
4096,1,BA,B,mixed,7,1472800,1
4096,1,BA,B,point,0,27332,0
4096,1,BA,B,point,1,35134,0
4096,1,BA,B,point,2,30076,1
4096,1,BA,B,point,3,23216,1
4096,1,BA,B,point,4,48405,1
4096,1,BA,B,point,5,22535,1
4096,1,BA,B,point,6,27943,1
4096,1,BA,B,point,7,29906,1
4096,1,BA,B,redo,0,2460699,0
4096,1,BA,B,redo,1,1541366,0
4096,1,BA,B,redo,2,1079491,1
4096,1,BA,B,redo,3,1126203,1
4096,1,BA,B,redo,4,1209372,1
4096,1,BA,B,redo,5,1503668,1
4096,1,BA,B,redo,6,1687953,1
4096,1,BA,B,redo,7,1975367,1
4096,1,BA,B,reopen,0,52455610,1
4096,1,BA,B,retry,0,25980,0
4096,1,BA,B,retry,1,23707,0
4096,1,BA,B,retry,2,23576,1
4096,1,BA,B,retry,3,23927,1
4096,1,BA,B,retry,4,29275,1
4096,1,BA,B,retry,5,23656,1
4096,1,BA,B,retry,6,26521,1
4096,1,BA,B,retry,7,22806,1
4096,1,BA,B,seed,0,150905127,1
4096,1,BA,B,top,0,870817,0
4096,1,BA,B,top,1,347498,0
4096,1,BA,B,top,2,327306,1
4096,1,BA,B,top,3,314717,1
4096,1,BA,B,top,4,325634,1
4096,1,BA,B,top,5,511772,1
4096,1,BA,B,top,6,365776,1
4096,1,BA,B,top,7,306235,1
4096,1,BA,B,update,0,1460821,0
4096,1,BA,B,update,1,1154436,0
4096,1,BA,B,update,2,988490,1
4096,1,BA,B,update,3,1120514,1
4096,1,BA,B,update,4,1641500,1
4096,1,BA,B,update,5,1275485,1
4096,1,BA,B,update,6,1189330,1
4096,1,BA,B,update,7,1087733,1
4096,1,BA,B,watch_init,0,2319420,1
4096,1,BA,A,delete,0,1116653,0
4096,1,BA,A,delete,1,1151616,0
4096,1,BA,A,delete,2,1172347,1
4096,1,BA,A,delete,3,1509271,1
4096,1,BA,A,delete,4,1238836,1
4096,1,BA,A,delete,5,1201741,1
4096,1,BA,A,delete,6,1105636,1
4096,1,BA,A,delete,7,1074881,1
4096,1,BA,A,delta,33,140180,0
4096,1,BA,A,delta,34,24286,0
4096,1,BA,A,delta,35,33871,0
4096,1,BA,A,delta,36,27652,0
4096,1,BA,A,delta,37,28593,0
4096,1,BA,A,delta,38,55393,0
4096,1,BA,A,delta,39,35513,0
4096,1,BA,A,delta,40,30846,0
4096,1,BA,A,delta,41,44396,0
4096,1,BA,A,delta,42,34833,0
4096,1,BA,A,delta,43,35583,0
4096,1,BA,A,delta,44,35914,0
4096,1,BA,A,delta,45,33891,1
4096,1,BA,A,delta,46,27862,1
4096,1,BA,A,delta,47,34261,1
4096,1,BA,A,delta,48,26790,1
4096,1,BA,A,delta,49,27892,1
4096,1,BA,A,delta,50,51847,1
4096,1,BA,A,delta,51,26911,1
4096,1,BA,A,delta,52,25689,1
4096,1,BA,A,delta,53,35623,1
4096,1,BA,A,delta,54,26971,1
4096,1,BA,A,delta,55,27712,1
4096,1,BA,A,delta,56,31147,1
4096,1,BA,A,delta,57,33440,1
4096,1,BA,A,delta,58,30065,1
4096,1,BA,A,delta,59,41061,1
4096,1,BA,A,delta,60,31648,1
4096,1,BA,A,delta,61,33420,1
4096,1,BA,A,delta,62,29795,1
4096,1,BA,A,delta,63,26830,1
4096,1,BA,A,delta,64,25138,1
4096,1,BA,A,delta,65,43074,1
4096,1,BA,A,delta,66,29324,1
4096,1,BA,A,delta,67,29414,1
4096,1,BA,A,delta,68,30266,1
4096,1,BA,A,delta,69,31076,1
4096,1,BA,A,delta,70,28513,1
4096,1,BA,A,delta,71,40300,1
4096,1,BA,A,delta,72,29654,1
4096,1,BA,A,delta,73,30245,1
4096,1,BA,A,delta,74,30936,1
4096,1,BA,A,delta,75,30896,1
4096,1,BA,A,delta,76,28653,1
4096,1,BA,A,delta,77,40251,1
4096,1,BA,A,delta,78,34492,1
4096,1,BA,A,delta,79,27631,1
4096,1,BA,A,delta,80,29454,1
4096,1,BA,A,filter,0,553449,0
4096,1,BA,A,filter,1,383945,0
4096,1,BA,A,filter,2,365888,1
4096,1,BA,A,filter,3,350085,1
4096,1,BA,A,filter,4,364426,1
4096,1,BA,A,filter,5,430215,1
4096,1,BA,A,filter,6,388041,1
4096,1,BA,A,filter,7,453750,1
4096,1,BA,A,history,0,938376,1
4096,1,BA,A,history_point,0,259158,1
4096,1,BA,A,insert,0,1598415,0
4096,1,BA,A,insert,1,1334099,0
4096,1,BA,A,insert,2,1148120,1
4096,1,BA,A,insert,3,1335410,1
4096,1,BA,A,insert,4,1199928,1
4096,1,BA,A,insert,5,1216072,1
4096,1,BA,A,insert,6,1275611,1
4096,1,BA,A,insert,7,1183894,1
4096,1,BA,A,inverse,0,1693928,0
4096,1,BA,A,inverse,1,1199006,0
4096,1,BA,A,inverse,2,1384795,1
4096,1,BA,A,inverse,3,1451816,1
4096,1,BA,A,inverse,4,1625686,1
4096,1,BA,A,inverse,5,1161490,1
4096,1,BA,A,inverse,6,1204775,1
4096,1,BA,A,inverse,7,1267069,1
4096,1,BA,A,mixed,0,1265216,0
4096,1,BA,A,mixed,1,1454069,0
4096,1,BA,A,mixed,2,1278846,1
4096,1,BA,A,mixed,3,1410594,1
4096,1,BA,A,mixed,4,1443924,1
4096,1,BA,A,mixed,5,1610408,1
4096,1,BA,A,mixed,6,1312867,1
4096,1,BA,A,mixed,7,1343232,1
4096,1,BA,A,point,0,167371,0
4096,1,BA,A,point,1,27331,0
4096,1,BA,A,point,2,33089,1
4096,1,BA,A,point,3,25529,1
4096,1,BA,A,point,4,30266,1
4096,1,BA,A,point,5,23485,1
4096,1,BA,A,point,6,33550,1
4096,1,BA,A,point,7,29033,1
4096,1,BA,A,redo,0,1267749,0
4096,1,BA,A,redo,1,1478725,0
4096,1,BA,A,redo,2,1390343,1
4096,1,BA,A,redo,3,1211155,1
4096,1,BA,A,redo,4,1277088,1
4096,1,BA,A,redo,5,1220619,1
4096,1,BA,A,redo,6,1222832,1
4096,1,BA,A,redo,7,1213368,1
4096,1,BA,A,reopen,0,37472254,1
4096,1,BA,A,retry,0,28593,0
4096,1,BA,A,retry,1,31838,0
4096,1,BA,A,retry,2,25238,1
4096,1,BA,A,retry,3,25128,1
4096,1,BA,A,retry,4,29705,1
4096,1,BA,A,retry,5,27862,1
4096,1,BA,A,retry,6,27882,1
4096,1,BA,A,retry,7,28673,1
4096,1,BA,A,seed,0,129533442,1
4096,1,BA,A,top,0,347070,0
4096,1,BA,A,top,1,328322,0
4096,1,BA,A,top,2,404086,1
4096,1,BA,A,top,3,295203,1
4096,1,BA,A,top,4,327971,1
4096,1,BA,A,top,5,317015,1
4096,1,BA,A,top,6,295773,1
4096,1,BA,A,top,7,298727,1
4096,1,BA,A,update,0,1404825,0
4096,1,BA,A,update,1,1184625,0
4096,1,BA,A,update,2,1079087,1
4096,1,BA,A,update,3,1333098,1
4096,1,BA,A,update,4,1265566,1
4096,1,BA,A,update,5,1531585,1
4096,1,BA,A,update,6,1177625,1
4096,1,BA,A,update,7,1354239,1
4096,1,BA,A,watch_init,0,2364854,1
4096,2,AB,A,delete,0,1233688,0
4096,2,AB,A,delete,1,1049342,0
4096,2,AB,A,delete,2,1215762,1
4096,2,AB,A,delete,3,1144935,1
4096,2,AB,A,delete,4,1148370,1
4096,2,AB,A,delete,5,1164936,1
4096,2,AB,A,delete,6,1348691,1
4096,2,AB,A,delete,7,1162602,1
4096,2,AB,A,delta,33,55393,0
4096,2,AB,A,delta,34,29644,0
4096,2,AB,A,delta,35,42474,0
4096,2,AB,A,delta,36,28573,0
4096,2,AB,A,delta,37,28012,0
4096,2,AB,A,delta,38,44577,0
4096,2,AB,A,delta,39,28082,0
4096,2,AB,A,delta,40,25398,0
4096,2,AB,A,delta,41,34842,0
4096,2,AB,A,delta,42,26650,0
4096,2,AB,A,delta,43,26570,0
4096,2,AB,A,delta,44,31998,0
4096,2,AB,A,delta,45,36946,1
4096,2,AB,A,delta,46,29975,1
4096,2,AB,A,delta,47,38908,1
4096,2,AB,A,delta,48,28133,1
4096,2,AB,A,delta,49,29233,1
4096,2,AB,A,delta,50,28893,1
4096,2,AB,A,delta,51,28813,1
4096,2,AB,A,delta,52,32859,1
4096,2,AB,A,delta,53,38368,1
4096,2,AB,A,delta,54,31217,1
4096,2,AB,A,delta,55,32539,1
4096,2,AB,A,delta,56,33510,1
4096,2,AB,A,delta,57,32048,1
4096,2,AB,A,delta,58,30265,1
4096,2,AB,A,delta,59,43615,1
4096,2,AB,A,delta,60,31567,1
4096,2,AB,A,delta,61,32750,1
4096,2,AB,A,delta,62,33480,1
4096,2,AB,A,delta,63,31477,1
4096,2,AB,A,delta,64,46700,1
4096,2,AB,A,delta,65,36414,1
4096,2,AB,A,delta,66,26230,1
4096,2,AB,A,delta,67,28583,1
4096,2,AB,A,delta,68,26489,1
4096,2,AB,A,delta,69,27721,1
4096,2,AB,A,delta,70,26910,1
4096,2,AB,A,delta,71,36905,1
4096,2,AB,A,delta,72,88433,1
4096,2,AB,A,delta,73,27261,1
4096,2,AB,A,delta,74,27251,1
4096,2,AB,A,delta,75,26640,1
4096,2,AB,A,delta,76,26389,1
4096,2,AB,A,delta,77,35483,1
4096,2,AB,A,delta,78,26490,1
4096,2,AB,A,delta,79,27821,1
4096,2,AB,A,delta,80,27111,1
4096,2,AB,A,filter,0,346840,0
4096,2,AB,A,filter,1,465467,0
4096,2,AB,A,filter,2,407250,1
4096,2,AB,A,filter,3,414101,1
4096,2,AB,A,filter,4,373479,1
4096,2,AB,A,filter,5,371366,1
4096,2,AB,A,filter,6,353770,1
4096,2,AB,A,filter,7,362803,1
4096,2,AB,A,history,0,879628,1
4096,2,AB,A,history_point,0,271677,1
4096,2,AB,A,insert,0,1632506,0
4096,2,AB,A,insert,1,1086007,0
4096,2,AB,A,insert,2,2116406,1
4096,2,AB,A,insert,3,1245356,1
4096,2,AB,A,insert,4,1188971,1
4096,2,AB,A,insert,5,1367499,1
4096,2,AB,A,insert,6,1324149,1
4096,2,AB,A,insert,7,1074519,1
4096,2,AB,A,inverse,0,1530833,0
4096,2,AB,A,inverse,1,1019378,0
4096,2,AB,A,inverse,2,1247424,1
4096,2,AB,A,inverse,3,1148881,1
4096,2,AB,A,inverse,4,1357334,1
4096,2,AB,A,inverse,5,1251720,1
4096,2,AB,A,inverse,6,1335651,1
4096,2,AB,A,inverse,7,1208741,1
4096,2,AB,A,mixed,0,1421590,0
4096,2,AB,A,mixed,1,1423603,0
4096,2,AB,A,mixed,2,1214730,1
4096,2,AB,A,mixed,3,1334024,1
4096,2,AB,A,mixed,4,1456363,1
4096,2,AB,A,mixed,5,1572976,1
4096,2,AB,A,mixed,6,1616693,1
4096,2,AB,A,mixed,7,1294800,1
4096,2,AB,A,point,0,22734,0
4096,2,AB,A,point,1,29985,0
4096,2,AB,A,point,2,30706,1
4096,2,AB,A,point,3,21893,1
4096,2,AB,A,point,4,30025,1
4096,2,AB,A,point,5,33340,1
4096,2,AB,A,point,6,26269,1
4096,2,AB,A,point,7,24106,1
4096,2,AB,A,redo,0,1257654,0
4096,2,AB,A,redo,1,1747839,0
4096,2,AB,A,redo,2,1186263,1
4096,2,AB,A,redo,3,1378796,1
4096,2,AB,A,redo,4,1340499,1
4096,2,AB,A,redo,5,1172847,1
4096,2,AB,A,redo,6,1305956,1
4096,2,AB,A,redo,7,1214850,1
4096,2,AB,A,reopen,0,35130055,1
4096,2,AB,A,retry,0,30315,0
4096,2,AB,A,retry,1,24367,0
4096,2,AB,A,retry,2,29664,1
4096,2,AB,A,retry,3,28843,1
4096,2,AB,A,retry,4,31487,1
4096,2,AB,A,retry,5,28252,1
4096,2,AB,A,retry,6,29284,1
4096,2,AB,A,retry,7,27692,1
4096,2,AB,A,seed,0,111485678,1
4096,2,AB,A,top,0,361131,0
4096,2,AB,A,top,1,314551,0
4096,2,AB,A,top,2,315913,1
4096,2,AB,A,top,3,301081,1
4096,2,AB,A,top,4,300531,1
4096,2,AB,A,top,5,340971,1
4096,2,AB,A,top,6,315443,1
4096,2,AB,A,top,7,295713,1
4096,2,AB,A,update,0,1287399,0
4096,2,AB,A,update,1,1080338,0
4096,2,AB,A,update,2,1474719,1
4096,2,AB,A,update,3,1224609,1
4096,2,AB,A,update,4,1185706,1
4096,2,AB,A,update,5,1178736,1
4096,2,AB,A,update,6,1516838,1
4096,2,AB,A,update,7,1125927,1
4096,2,AB,A,watch_init,0,2002861,1
4096,2,AB,B,delete,0,1196893,0
4096,2,AB,B,delete,1,1221901,0
4096,2,AB,B,delete,2,1101680,1
4096,2,AB,B,delete,3,1088471,1
4096,2,AB,B,delete,4,1252597,1
4096,2,AB,B,delete,5,1504946,1
4096,2,AB,B,delete,6,970774,1
4096,2,AB,B,delete,7,1050894,1
4096,2,AB,B,delta,33,228712,0
4096,2,AB,B,delta,34,24096,0
4096,2,AB,B,delta,35,33340,0
4096,2,AB,B,delta,36,26439,0
4096,2,AB,B,delta,37,26670,0
4096,2,AB,B,delta,38,26500,0
4096,2,AB,B,delta,39,26630,0
4096,2,AB,B,delta,40,22924,0
4096,2,AB,B,delta,41,44507,0
4096,2,AB,B,delta,42,32749,0
4096,2,AB,B,delta,43,33600,0
4096,2,AB,B,delta,44,54141,0
4096,2,AB,B,delta,45,33761,1
4096,2,AB,B,delta,46,29825,1
4096,2,AB,B,delta,47,40531,1
4096,2,AB,B,delta,48,29765,1
4096,2,AB,B,delta,49,29534,1
4096,2,AB,B,delta,50,28553,1
4096,2,AB,B,delta,51,32709,1
4096,2,AB,B,delta,52,27432,1
4096,2,AB,B,delta,53,40400,1
4096,2,AB,B,delta,54,28743,1
4096,2,AB,B,delta,55,26730,1
4096,2,AB,B,delta,56,26981,1
4096,2,AB,B,delta,57,29714,1
4096,2,AB,B,delta,58,27611,1
4096,2,AB,B,delta,59,38988,1
4096,2,AB,B,delta,60,30185,1
4096,2,AB,B,delta,61,31588,1
4096,2,AB,B,delta,62,41402,1
4096,2,AB,B,delta,63,25919,1
4096,2,AB,B,delta,64,24126,1
4096,2,AB,B,delta,65,37115,1
4096,2,AB,B,delta,66,27241,1
4096,2,AB,B,delta,67,27311,1
4096,2,AB,B,delta,68,26380,1
4096,2,AB,B,delta,69,26159,1
4096,2,AB,B,delta,70,24136,1
4096,2,AB,B,delta,71,32509,1
4096,2,AB,B,delta,72,23505,1
4096,2,AB,B,delta,73,24677,1
4096,2,AB,B,delta,74,24808,1
4096,2,AB,B,delta,75,27070,1
4096,2,AB,B,delta,76,22835,1
4096,2,AB,B,delta,77,31938,1
4096,2,AB,B,delta,78,24116,1
4096,2,AB,B,delta,79,25469,1
4096,2,AB,B,delta,80,24207,1
4096,2,AB,B,filter,0,491136,0
4096,2,AB,B,filter,1,398537,0
4096,2,AB,B,filter,2,384526,1
4096,2,AB,B,filter,3,372278,1
4096,2,AB,B,filter,4,467290,1
4096,2,AB,B,filter,5,479808,1
4096,2,AB,B,filter,6,451206,1
4096,2,AB,B,filter,7,381151,1
4096,2,AB,B,history,0,850765,1
4096,2,AB,B,history_point,0,247291,1
4096,2,AB,B,insert,0,1341990,0
4096,2,AB,B,insert,1,1315060,0
4096,2,AB,B,insert,2,1345235,1
4096,2,AB,B,insert,3,1273628,1
4096,2,AB,B,insert,4,1124004,1
4096,2,AB,B,insert,5,1162432,1
4096,2,AB,B,insert,6,1238241,1
4096,2,AB,B,insert,7,1597248,1
4096,2,AB,B,inverse,0,1293658,0
4096,2,AB,B,inverse,1,1607359,0
4096,2,AB,B,inverse,2,1240228,1
4096,2,AB,B,inverse,3,1208301,1
4096,2,AB,B,inverse,4,1421139,1
4096,2,AB,B,inverse,5,1548280,1
4096,2,AB,B,inverse,6,1104615,1
4096,2,AB,B,inverse,7,1153960,1
4096,2,AB,B,mixed,0,1127570,0
4096,2,AB,B,mixed,1,1515215,0
4096,2,AB,B,mixed,2,1401120,1
4096,2,AB,B,mixed,3,1228541,1
4096,2,AB,B,mixed,4,1282011,1
4096,2,AB,B,mixed,5,1743522,1
4096,2,AB,B,mixed,6,1248381,1
4096,2,AB,B,mixed,7,1104995,1
4096,2,AB,B,point,0,31467,0
4096,2,AB,B,point,1,21842,0
4096,2,AB,B,point,2,29945,1
4096,2,AB,B,point,3,28373,1
4096,2,AB,B,point,4,21052,1
4096,2,AB,B,point,5,23996,1
4096,2,AB,B,point,6,26810,1
4096,2,AB,B,point,7,27982,1
4096,2,AB,B,redo,0,1068992,0
4096,2,AB,B,redo,1,1154339,0
4096,2,AB,B,redo,2,1157745,1
4096,2,AB,B,redo,3,1430553,1
4096,2,AB,B,redo,4,1367739,1
4096,2,AB,B,redo,5,1460849,1
4096,2,AB,B,redo,6,1084635,1
4096,2,AB,B,redo,7,1100689,1
4096,2,AB,B,reopen,0,38745434,1
4096,2,AB,B,retry,0,24116,0
4096,2,AB,B,retry,1,23505,0
4096,2,AB,B,retry,2,29744,1
4096,2,AB,B,retry,3,26319,1
4096,2,AB,B,retry,4,29254,1
4096,2,AB,B,retry,5,24837,1
4096,2,AB,B,retry,6,23115,1
4096,2,AB,B,retry,7,24026,1
4096,2,AB,B,seed,0,144529927,1
4096,2,AB,B,top,0,479769,0
4096,2,AB,B,top,1,302183,0
4096,2,AB,B,top,2,305287,1
4096,2,AB,B,top,3,324086,1
4096,2,AB,B,top,4,296094,1
4096,2,AB,B,top,5,299729,1
4096,2,AB,B,top,6,312959,1
4096,2,AB,B,top,7,294502,1
4096,2,AB,B,update,0,1296242,0
4096,2,AB,B,update,1,1200198,0
4096,2,AB,B,update,2,1819826,1
4096,2,AB,B,update,3,1046097,1
4096,2,AB,B,update,4,1235301,1
4096,2,AB,B,update,5,1194199,1
4096,2,AB,B,update,6,1037024,1
4096,2,AB,B,update,7,1105736,1
4096,2,AB,B,watch_init,0,2161949,1
4096,3,BA,B,delete,0,1317274,0
4096,3,BA,B,delete,1,961471,0
4096,3,BA,B,delete,2,1049568,1
4096,3,BA,B,delete,3,1059868,1
4096,3,BA,B,delete,4,1230453,1
4096,3,BA,B,delete,5,1078236,1
4096,3,BA,B,delete,6,1262461,1
4096,3,BA,B,delete,7,1114290,1
4096,3,BA,B,delta,33,41071,0
4096,3,BA,B,delta,34,23245,0
4096,3,BA,B,delta,35,34581,0
4096,3,BA,B,delta,36,25979,0
4096,3,BA,B,delta,37,27371,0
4096,3,BA,B,delta,38,25838,0
4096,3,BA,B,delta,39,31237,0
4096,3,BA,B,delta,40,40621,0
4096,3,BA,B,delta,41,32839,0
4096,3,BA,B,delta,42,31758,0
4096,3,BA,B,delta,43,26169,0
4096,3,BA,B,delta,44,26159,0
4096,3,BA,B,delta,45,27141,1
4096,3,BA,B,delta,46,24417,1
4096,3,BA,B,delta,47,35413,1
4096,3,BA,B,delta,48,26289,1
4096,3,BA,B,delta,49,24827,1
4096,3,BA,B,delta,50,25968,1
4096,3,BA,B,delta,51,27241,1
4096,3,BA,B,delta,52,26880,1
4096,3,BA,B,delta,53,34542,1
4096,3,BA,B,delta,54,24988,1
4096,3,BA,B,delta,55,24848,1
4096,3,BA,B,delta,56,25769,1
4096,3,BA,B,delta,57,25318,1
4096,3,BA,B,delta,58,22844,1
4096,3,BA,B,delta,59,64967,1
4096,3,BA,B,delta,60,24997,1
4096,3,BA,B,delta,61,24396,1
4096,3,BA,B,delta,62,24346,1
4096,3,BA,B,delta,63,25888,1
4096,3,BA,B,delta,64,22233,1
4096,3,BA,B,delta,65,33070,1
4096,3,BA,B,delta,66,24147,1
4096,3,BA,B,delta,67,25839,1
4096,3,BA,B,delta,68,24998,1
4096,3,BA,B,delta,69,24336,1
4096,3,BA,B,delta,70,23785,1
4096,3,BA,B,delta,71,33440,1
4096,3,BA,B,delta,72,26099,1
4096,3,BA,B,delta,73,24998,1
4096,3,BA,B,delta,74,24797,1
4096,3,BA,B,delta,75,24617,1
4096,3,BA,B,delta,76,22915,1
4096,3,BA,B,delta,77,31156,1
4096,3,BA,B,delta,78,25318,1
4096,3,BA,B,delta,79,30506,1
4096,3,BA,B,delta,80,26039,1
4096,3,BA,B,filter,0,583855,0
4096,3,BA,B,filter,1,362213,0
4096,3,BA,B,filter,2,401241,1
4096,3,BA,B,filter,3,389063,1
4096,3,BA,B,filter,4,466489,1
4096,3,BA,B,filter,5,390876,1
4096,3,BA,B,filter,6,399299,1
4096,3,BA,B,filter,7,389794,1
4096,3,BA,B,history,0,850735,1
4096,3,BA,B,history_point,0,306199,1
4096,3,BA,B,insert,0,1237354,0
4096,3,BA,B,insert,1,1163494,0
4096,3,BA,B,insert,2,1232287,1
4096,3,BA,B,insert,3,1120905,1
4096,3,BA,B,insert,4,1071255,1
4096,3,BA,B,insert,5,1232907,1
4096,3,BA,B,insert,6,1073629,1
4096,3,BA,B,insert,7,1127800,1
4096,3,BA,B,inverse,0,1464454,0
4096,3,BA,B,inverse,1,1020589,0
4096,3,BA,B,inverse,2,1088130,1
4096,3,BA,B,inverse,3,989723,1
4096,3,BA,B,inverse,4,1160970,1
4096,3,BA,B,inverse,5,1096734,1
4096,3,BA,B,inverse,6,1316653,1
4096,3,BA,B,inverse,7,1167139,1
4096,3,BA,B,mixed,0,1116943,0
4096,3,BA,B,mixed,1,1203283,0
4096,3,BA,B,mixed,2,1563663,1
4096,3,BA,B,mixed,3,1328691,1
4096,3,BA,B,mixed,4,1138396,1
4096,3,BA,B,mixed,5,1183353,1
4096,3,BA,B,mixed,6,1102242,1
4096,3,BA,B,mixed,7,1146368,1
4096,3,BA,B,point,0,28823,0
4096,3,BA,B,point,1,21643,0
4096,3,BA,B,point,2,22364,1
4096,3,BA,B,point,3,23946,1
4096,3,BA,B,point,4,31387,1
4096,3,BA,B,point,5,27692,1
4096,3,BA,B,point,6,17706,1
4096,3,BA,B,point,7,21593,1
4096,3,BA,B,redo,0,1063193,0
4096,3,BA,B,redo,1,1260579,0
4096,3,BA,B,redo,2,1063444,1
4096,3,BA,B,redo,3,1062943,1
4096,3,BA,B,redo,4,1114810,1
4096,3,BA,B,redo,5,1144145,1
4096,3,BA,B,redo,6,1046708,1
4096,3,BA,B,redo,7,1386817,1
4096,3,BA,B,reopen,0,34994263,1
4096,3,BA,B,retry,0,22965,0
4096,3,BA,B,retry,1,23225,0
4096,3,BA,B,retry,2,24567,1
4096,3,BA,B,retry,3,22924,1
4096,3,BA,B,retry,4,24317,1
4096,3,BA,B,retry,5,23485,1
4096,3,BA,B,retry,6,24056,1
4096,3,BA,B,retry,7,22273,1
4096,3,BA,B,seed,0,147188891,1
4096,3,BA,B,top,0,292318,0
4096,3,BA,B,top,1,299139,0
4096,3,BA,B,top,2,300771,1
4096,3,BA,B,top,3,292218,1
4096,3,BA,B,top,4,298107,1
4096,3,BA,B,top,5,293740,1
4096,3,BA,B,top,6,296494,1
4096,3,BA,B,top,7,301502,1
4096,3,BA,B,update,0,1206758,0
4096,3,BA,B,update,1,1204735,0
4096,3,BA,B,update,2,1067930,1
4096,3,BA,B,update,3,1014841,1
4096,3,BA,B,update,4,1028020,1
4096,3,BA,B,update,5,1076063,1
4096,3,BA,B,update,6,1081431,1
4096,3,BA,B,update,7,1064135,1
4096,3,BA,B,watch_init,0,2182781,1
4096,3,BA,A,delete,0,1224855,0
4096,3,BA,A,delete,1,1159177,0
4096,3,BA,A,delete,2,1157003,1
4096,3,BA,A,delete,3,1474459,1
4096,3,BA,A,delete,4,1189623,1
4096,3,BA,A,delete,5,1284124,1
4096,3,BA,A,delete,6,1136834,1
4096,3,BA,A,delete,7,1173969,1
4096,3,BA,A,delta,33,46439,0
4096,3,BA,A,delta,34,29033,0
4096,3,BA,A,delta,35,43775,0
4096,3,BA,A,delta,36,35193,0
4096,3,BA,A,delta,37,34001,0
4096,3,BA,A,delta,38,32038,0
4096,3,BA,A,delta,39,33029,0
4096,3,BA,A,delta,40,29134,0
4096,3,BA,A,delta,41,41292,0
4096,3,BA,A,delta,42,32409,0
4096,3,BA,A,delta,43,32369,0
4096,3,BA,A,delta,44,31107,0
4096,3,BA,A,delta,45,33380,1
4096,3,BA,A,delta,46,29525,1
4096,3,BA,A,delta,47,43095,1
4096,3,BA,A,delta,48,31197,1
4096,3,BA,A,delta,49,32178,1
4096,3,BA,A,delta,50,31568,1
4096,3,BA,A,delta,51,34512,1
4096,3,BA,A,delta,52,31027,1
4096,3,BA,A,delta,53,47341,1
4096,3,BA,A,delta,54,33089,1
4096,3,BA,A,delta,55,31828,1
4096,3,BA,A,delta,56,36555,1
4096,3,BA,A,delta,57,32008,1
4096,3,BA,A,delta,58,28693,1
4096,3,BA,A,delta,59,38277,1
4096,3,BA,A,delta,60,32669,1
4096,3,BA,A,delta,61,30957,1
4096,3,BA,A,delta,62,31137,1
4096,3,BA,A,delta,63,49964,1
4096,3,BA,A,delta,64,28933,1
4096,3,BA,A,delta,65,40431,1
4096,3,BA,A,delta,66,30526,1
4096,3,BA,A,delta,67,30105,1
4096,3,BA,A,delta,68,30927,1
4096,3,BA,A,delta,69,31567,1
4096,3,BA,A,delta,70,28493,1
4096,3,BA,A,delta,71,40230,1
4096,3,BA,A,delta,72,48863,1
4096,3,BA,A,delta,73,31898,1
4096,3,BA,A,delta,74,32289,1
4096,3,BA,A,delta,75,30786,1
4096,3,BA,A,delta,76,29434,1
4096,3,BA,A,delta,77,40631,1
4096,3,BA,A,delta,78,30235,1
4096,3,BA,A,delta,79,29344,1
4096,3,BA,A,delta,80,31377,1
4096,3,BA,A,filter,0,446950,0
4096,3,BA,A,filter,1,422022,0
4096,3,BA,A,filter,2,420109,1
4096,3,BA,A,filter,3,419428,1
4096,3,BA,A,filter,4,411677,1
4096,3,BA,A,filter,5,383915,1
4096,3,BA,A,filter,6,449875,1
4096,3,BA,A,filter,7,403034,1
4096,3,BA,A,history,0,874220,1
4096,3,BA,A,history_point,0,303154,1
4096,3,BA,A,insert,0,1368320,0
4096,3,BA,A,insert,1,1127760,0
4096,3,BA,A,insert,2,1240248,1
4096,3,BA,A,insert,3,1328560,1
4096,3,BA,A,insert,4,1307269,1
4096,3,BA,A,insert,5,1155872,1
4096,3,BA,A,insert,6,1147259,1
4096,3,BA,A,insert,7,1339216,1
4096,3,BA,A,inverse,0,1391275,0
4096,3,BA,A,inverse,1,1257223,0
4096,3,BA,A,inverse,2,1300329,1
4096,3,BA,A,inverse,3,1394320,1
4096,3,BA,A,inverse,4,1275781,1
4096,3,BA,A,inverse,5,1181861,1
4096,3,BA,A,inverse,6,1293618,1
4096,3,BA,A,inverse,7,1294009,1
4096,3,BA,A,mixed,0,1344996,0
4096,3,BA,A,mixed,1,1327669,0
4096,3,BA,A,mixed,2,1539416,1
4096,3,BA,A,mixed,3,1503734,1
4096,3,BA,A,mixed,4,1360138,1
4096,3,BA,A,mixed,5,1476973,1
4096,3,BA,A,mixed,6,1344675,1
4096,3,BA,A,mixed,7,1372196,1
4096,3,BA,A,point,0,30626,0
4096,3,BA,A,point,1,29173,0
4096,3,BA,A,point,2,28833,1
4096,3,BA,A,point,3,29945,1
4096,3,BA,A,point,4,34882,1
4096,3,BA,A,point,5,46981,1
4096,3,BA,A,point,6,30616,1
4096,3,BA,A,point,7,34031,1
4096,3,BA,A,redo,0,1283453,0
4096,3,BA,A,redo,1,1319497,0
4096,3,BA,A,redo,2,1239798,1
4096,3,BA,A,redo,3,1833377,1
4096,3,BA,A,redo,4,1224876,1
4096,3,BA,A,redo,5,1260138,1
4096,3,BA,A,redo,6,1276984,1
4096,3,BA,A,redo,7,1204034,1
4096,3,BA,A,reopen,0,35316487,1
4096,3,BA,A,retry,0,31557,0
4096,3,BA,A,retry,1,28893,0
4096,3,BA,A,retry,2,48603,1
4096,3,BA,A,retry,3,30976,1
4096,3,BA,A,retry,4,32659,1
4096,3,BA,A,retry,5,29785,1
4096,3,BA,A,retry,6,30205,1
4096,3,BA,A,retry,7,31757,1
4096,3,BA,A,seed,0,111477312,1
4096,3,BA,A,top,0,324045,0
4096,3,BA,A,top,1,309393,0
4096,3,BA,A,top,2,296304,1
4096,3,BA,A,top,3,306499,1
4096,3,BA,A,top,4,557585,1
4096,3,BA,A,top,5,297746,1
4096,3,BA,A,top,6,297906,1
4096,3,BA,A,top,7,299098,1
4096,3,BA,A,update,0,1318837,0
4096,3,BA,A,update,1,1350994,0
4096,3,BA,A,update,2,2065485,1
4096,3,BA,A,update,3,1270744,1
4096,3,BA,A,update,4,1388530,1
4096,3,BA,A,update,5,1289312,1
4096,3,BA,A,update,6,1350944,1
4096,3,BA,A,update,7,1355270,1
4096,3,BA,A,watch_init,0,2079647,1
```
### c1702-previous/gamma
```csv
run,op,cycle,ns
n4096-p0-cfmd,seed,-1,73013415
n4096-p0-cfmd,join,0,8388509
n4096-p0-cfmd,anti,0,52491641
n4096-p0-cfmd,mixed,0,31260639
n4096-p0-cfmd,join,1,11563116
n4096-p0-cfmd,anti,1,1762701
n4096-p0-cfmd,mixed,1,2738623
n4096-p0-cfmd,join,2,3487445
n4096-p0-cfmd,anti,2,1607589
n4096-p0-cfmd,mixed,2,1587288
n4096-p0-cfmd,join,3,3680164
n4096-p0-cfmd,anti,3,1717383
n4096-p0-cfmd,mixed,3,1987028
n4096-p0-cfmd,join,4,3634576
n4096-p0-cfmd,anti,4,1613377
n4096-p0-cfmd,mixed,4,1975519
n4096-p0-cfmd,join,5,3758051
n4096-p0-cfmd,anti,5,1593077
n4096-p0-cfmd,mixed,5,1505055
n4096-p0-cfmd,join,6,3702208
n4096-p0-cfmd,anti,6,1561549
n4096-p0-cfmd,mixed,6,2097994
n4096-p0-cfmd,join,7,3635567
n4096-p0-cfmd,anti,7,1559096
n4096-p0-cfmd,mixed,7,1950603
n4096-p0-cfmd,reopen,-1,23709215
n4096-p0-cfmd,left,-1,625478
n4096-p0-cfmd,right,-1,228112
n4096-p0-cfmd,final_join,-1,2944171
n4096-p0-cfmd,final_anti,-1,1520578
n4096-p0-cfmd,history_admit,-1,288141
n4096-p0-cfmd,history_left,-1,686599
n4096-p0-cfmd,history_right,-1,273440
n4096-p0-cfmd,history_join,-1,3042088
n4096-p0-cfmd,history_anti,-1,1983011
n4096-p0-cfmd,receipts,-1,32248
n4096-p0-sqlite,seed,-1,65965220
n4096-p0-sqlite,join,0,14077423
n4096-p0-sqlite,anti,0,1791334
n4096-p0-sqlite,mixed,0,1981969
n4096-p0-sqlite,join,1,3847455
n4096-p0-sqlite,anti,1,1714369
n4096-p0-sqlite,mixed,1,1636692
n4096-p0-sqlite,join,2,6925086
n4096-p0-sqlite,anti,2,1671905
n4096-p0-sqlite,mixed,2,1567969
n4096-p0-sqlite,join,3,3528848
n4096-p0-sqlite,anti,3,1716943
n4096-p0-sqlite,mixed,3,1729992
n4096-p0-sqlite,join,4,3502678
n4096-p0-sqlite,anti,4,1646988
n4096-p0-sqlite,mixed,4,1515060
n4096-p0-sqlite,join,5,3405583
n4096-p0-sqlite,anti,5,1650123
n4096-p0-sqlite,mixed,5,1316132
n4096-p0-sqlite,join,6,3353375
n4096-p0-sqlite,anti,6,1595581
n4096-p0-sqlite,mixed,6,1375791
n4096-p0-sqlite,join,7,3395377
n4096-p0-sqlite,anti,7,1556292
n4096-p0-sqlite,mixed,7,1784679
n4096-p0-sqlite,reopen,-1,21553164
n4096-p0-sqlite,left,-1,566990
n4096-p0-sqlite,right,-1,256414
n4096-p0-sqlite,final_join,-1,3005673
n4096-p0-sqlite,final_anti,-1,1530563
n4096-p0-sqlite,history_admit,-1,106600
n4096-p0-sqlite,history_left,-1,684085
n4096-p0-sqlite,history_right,-1,259058
n4096-p0-sqlite,history_join,-1,2979114
n4096-p0-sqlite,history_anti,-1,1636152
n4096-p0-sqlite,receipts,-1,29944
n4096-p1-cfmd,seed,-1,69490917
n4096-p1-cfmd,join,0,4548195
n4096-p1-cfmd,anti,0,1682110
n4096-p1-cfmd,mixed,0,1785295
n4096-p1-cfmd,join,1,3504751
n4096-p1-cfmd,anti,1,1668289
n4096-p1-cfmd,mixed,1,1827729
n4096-p1-cfmd,join,2,3720816
n4096-p1-cfmd,anti,2,1705215
n4096-p1-cfmd,mixed,2,2369335
n4096-p1-cfmd,join,3,4552481
n4096-p1-cfmd,anti,3,2269806
n4096-p1-cfmd,mixed,3,2349325
n4096-p1-cfmd,join,4,5281984
n4096-p1-cfmd,anti,4,3249900
n4096-p1-cfmd,mixed,4,2320357
n4096-p1-cfmd,join,5,3998591
n4096-p1-cfmd,anti,5,2083172
n4096-p1-cfmd,mixed,5,1675080
n4096-p1-cfmd,join,6,4066874
n4096-p1-cfmd,anti,6,1833007
n4096-p1-cfmd,mixed,6,1888720
n4096-p1-cfmd,join,7,3809678
n4096-p1-cfmd,anti,7,2124543
n4096-p1-cfmd,mixed,7,1745835
n4096-p1-cfmd,reopen,-1,25853157
n4096-p1-cfmd,left,-1,687339
n4096-p1-cfmd,right,-1,224657
n4096-p1-cfmd,final_join,-1,3372833
n4096-p1-cfmd,final_anti,-1,1694800
n4096-p1-cfmd,history_admit,-1,165077
n4096-p1-cfmd,history_left,-1,951266
n4096-p1-cfmd,history_right,-1,282093
n4096-p1-cfmd,history_join,-1,3379634
n4096-p1-cfmd,history_anti,-1,2144673
n4096-p1-cfmd,receipts,-1,150996
n4096-p1-sqlite,seed,-1,67409113
n4096-p1-sqlite,join,0,4894573
n4096-p1-sqlite,anti,0,1743753
n4096-p1-sqlite,mixed,0,1609046
n4096-p1-sqlite,join,1,3400455
n4096-p1-sqlite,anti,1,1596812
n4096-p1-sqlite,mixed,1,1445917
n4096-p1-sqlite,join,2,3316530
n4096-p1-sqlite,anti,2,1576552
n4096-p1-sqlite,mixed,2,1390844
n4096-p1-sqlite,join,3,3271131
n4096-p1-sqlite,anti,3,1584304
n4096-p1-sqlite,mixed,3,1552706
n4096-p1-sqlite,join,4,3492193
n4096-p1-sqlite,anti,4,1869942
n4096-p1-sqlite,mixed,4,1423863
n4096-p1-sqlite,join,5,3628427
n4096-p1-sqlite,anti,5,1548410
n4096-p1-sqlite,mixed,5,1685234
n4096-p1-sqlite,join,6,3660174
n4096-p1-sqlite,anti,6,1993867
n4096-p1-sqlite,mixed,6,1525506
n4096-p1-sqlite,join,7,3495878
n4096-p1-sqlite,anti,7,1551965
n4096-p1-sqlite,mixed,7,1533818
n4096-p1-sqlite,reopen,-1,20869080
n4096-p1-sqlite,left,-1,596644
n4096-p1-sqlite,right,-1,342363
n4096-p1-sqlite,final_join,-1,3197611
n4096-p1-sqlite,final_anti,-1,1758145
n4096-p1-sqlite,history_admit,-1,188893
n4096-p1-sqlite,history_left,-1,729693
n4096-p1-sqlite,history_right,-1,446418
n4096-p1-sqlite,history_join,-1,3379183
n4096-p1-sqlite,history_anti,-1,1963822
n4096-p1-sqlite,receipts,-1,61612
n4096-p2-cfmd,seed,-1,69911151
n4096-p2-cfmd,join,0,4886092
n4096-p2-cfmd,anti,0,1770333
n4096-p2-cfmd,mixed,0,1983102
n4096-p2-cfmd,join,1,3737210
n4096-p2-cfmd,anti,1,1706577
n4096-p2-cfmd,mixed,1,1437163
n4096-p2-cfmd,join,2,3714396
n4096-p2-cfmd,anti,2,1896161
n4096-p2-cfmd,mixed,2,1218435
n4096-p2-cfmd,join,3,3684451
n4096-p2-cfmd,anti,3,1696121
n4096-p2-cfmd,mixed,3,1341530
n4096-p2-cfmd,join,4,3708417
n4096-p2-cfmd,anti,4,1719707
n4096-p2-cfmd,mixed,4,1262842
n4096-p2-cfmd,join,5,3383269
n4096-p2-cfmd,anti,5,1612045
n4096-p2-cfmd,mixed,5,1479837
n4096-p2-cfmd,join,6,3570360
n4096-p2-cfmd,anti,6,1636702
n4096-p2-cfmd,mixed,6,1301660
n4096-p2-cfmd,join,7,3494296
n4096-p2-cfmd,anti,7,1809010
n4096-p2-cfmd,mixed,7,1247429
n4096-p2-cfmd,reopen,-1,23959719
n4096-p2-cfmd,left,-1,715752
n4096-p2-cfmd,right,-1,225688
n4096-p2-cfmd,final_join,-1,3270941
n4096-p2-cfmd,final_anti,-1,1628060
n4096-p2-cfmd,history_admit,-1,101492
n4096-p2-cfmd,history_left,-1,1045056
n4096-p2-cfmd,history_right,-1,271827
n4096-p2-cfmd,history_join,-1,3711742
n4096-p2-cfmd,history_anti,-1,1947478
n4096-p2-cfmd,receipts,-1,30957
n4096-p2-sqlite,seed,-1,65775145
n4096-p2-sqlite,join,0,4189998
n4096-p2-sqlite,anti,0,1970723
n4096-p2-sqlite,mixed,0,1567278
n4096-p2-sqlite,join,1,3822237
n4096-p2-sqlite,anti,1,1741480
n4096-p2-sqlite,mixed,1,1725325
n4096-p2-sqlite,join,2,3704050
n4096-p2-sqlite,anti,2,1675501
n4096-p2-sqlite,mixed,2,1753026
n4096-p2-sqlite,join,3,3931371
n4096-p2-sqlite,anti,3,1949130
n4096-p2-sqlite,mixed,3,1791094
n4096-p2-sqlite,join,4,3650209
n4096-p2-sqlite,anti,4,1775801
n4096-p2-sqlite,mixed,4,1994789
n4096-p2-sqlite,join,5,3810329
n4096-p2-sqlite,anti,5,1976632
n4096-p2-sqlite,mixed,5,1470714
n4096-p2-sqlite,join,6,3902357
n4096-p2-sqlite,anti,6,1544815
n4096-p2-sqlite,mixed,6,1537373
n4096-p2-sqlite,join,7,3549508
n4096-p2-sqlite,anti,7,1686547
n4096-p2-sqlite,mixed,7,1669211
n4096-p2-sqlite,reopen,-1,105847808
n4096-p2-sqlite,left,-1,4056748
n4096-p2-sqlite,right,-1,457496
n4096-p2-sqlite,final_join,-1,7775911
n4096-p2-sqlite,final_anti,-1,1748670
n4096-p2-sqlite,history_admit,-1,1023183
n4096-p2-sqlite,history_left,-1,1193158
n4096-p2-sqlite,history_right,-1,335272
n4096-p2-sqlite,history_join,-1,3474185
n4096-p2-sqlite,history_anti,-1,1850313
n4096-p2-sqlite,receipts,-1,49745
n4096-p3-cfmd,seed,-1,71748995
n4096-p3-cfmd,join,0,7431815
n4096-p3-cfmd,anti,0,1705606
n4096-p3-cfmd,mixed,0,1713037
n4096-p3-cfmd,join,1,3951471
n4096-p3-cfmd,anti,1,1607629
n4096-p3-cfmd,mixed,1,1298506
n4096-p3-cfmd,join,2,3614505
n4096-p3-cfmd,anti,2,1894678
n4096-p3-cfmd,mixed,2,1411404
n4096-p3-cfmd,join,3,3571171
n4096-p3-cfmd,anti,3,1839556
n4096-p3-cfmd,mixed,3,1555290
n4096-p3-cfmd,join,4,7415922
n4096-p3-cfmd,anti,4,1654599
n4096-p3-cfmd,mixed,4,2308449
n4096-p3-cfmd,join,5,3793053
n4096-p3-cfmd,anti,5,1912166
n4096-p3-cfmd,mixed,5,1384585
n4096-p3-cfmd,join,6,3368337
n4096-p3-cfmd,anti,6,1683813
n4096-p3-cfmd,mixed,6,1451234
n4096-p3-cfmd,join,7,3655418
n4096-p3-cfmd,anti,7,1668150
n4096-p3-cfmd,mixed,7,1415901
n4096-p3-cfmd,reopen,-1,23495895
n4096-p3-cfmd,left,-1,663945
n4096-p3-cfmd,right,-1,274211
n4096-p3-cfmd,final_join,-1,3137041
n4096-p3-cfmd,final_anti,-1,1891554
n4096-p3-cfmd,history_admit,-1,107562
n4096-p3-cfmd,history_left,-1,1016473
n4096-p3-cfmd,history_right,-1,331316
n4096-p3-cfmd,history_join,-1,3583499
n4096-p3-cfmd,history_anti,-1,1683663
n4096-p3-cfmd,receipts,-1,38108
n4096-p3-sqlite,seed,-1,68821919
n4096-p3-sqlite,join,0,6196374
n4096-p3-sqlite,anti,0,1656672
n4096-p3-sqlite,mixed,0,1658225
n4096-p3-sqlite,join,1,3930820
n4096-p3-sqlite,anti,1,1568601
n4096-p3-sqlite,mixed,1,1506807
n4096-p3-sqlite,join,2,4003078
n4096-p3-sqlite,anti,2,1706116
n4096-p3-sqlite,mixed,2,1364815
n4096-p3-sqlite,join,3,4481505
n4096-p3-sqlite,anti,3,1768129
n4096-p3-sqlite,mixed,3,1868750
n4096-p3-sqlite,join,4,3642889
n4096-p3-sqlite,anti,4,1750112
n4096-p3-sqlite,mixed,4,1220789
n4096-p3-sqlite,join,5,3506284
n4096-p3-sqlite,anti,5,1622100
n4096-p3-sqlite,mixed,5,1409522
n4096-p3-sqlite,join,6,3503199
n4096-p3-sqlite,anti,6,1687499
n4096-p3-sqlite,mixed,6,1611746
n4096-p3-sqlite,join,7,4592331
n4096-p3-sqlite,anti,7,3239354
n4096-p3-sqlite,mixed,7,2512865
n4096-p3-sqlite,reopen,-1,23412520
n4096-p3-sqlite,left,-1,568902
n4096-p3-sqlite,right,-1,216405
n4096-p3-sqlite,final_join,-1,2952684
n4096-p3-sqlite,final_anti,-1,1883182
n4096-p3-sqlite,history_admit,-1,122213
n4096-p3-sqlite,history_left,-1,685918
n4096-p3-sqlite,history_right,-1,317386
n4096-p3-sqlite,history_join,-1,3639874
n4096-p3-sqlite,history_anti,-1,2139786
n4096-p3-sqlite,receipts,-1,35913
```
### c1701-previous/scalar
SHA256 096a523fec1e1dfb20ed9035b16b43462559117dc145cf58ce04671ab9ac50e1
```csv
n,pair,order,engine,op,cycle,ns,included
4096,0,AB,A,delete,0,1083315,0
4096,0,AB,A,delete,1,1311928,0
4096,0,AB,A,delete,2,1377086,1
4096,0,AB,A,delete,3,1175233,1
4096,0,AB,A,delete,4,1386079,1
4096,0,AB,A,delete,5,1279920,1
4096,0,AB,A,delete,6,2265954,1
4096,0,AB,A,delete,7,1453961,1
4096,0,AB,A,delta,33,44476,0
4096,0,AB,A,delta,34,25488,0
4096,0,AB,A,delta,35,37557,0
4096,0,AB,A,delta,36,27781,0
4096,0,AB,A,delta,37,30055,0
4096,0,AB,A,delta,38,28463,0
4096,0,AB,A,delta,39,29635,0
4096,0,AB,A,delta,40,24817,0
4096,0,AB,A,delta,41,35103,0
4096,0,AB,A,delta,42,27041,0
4096,0,AB,A,delta,43,28082,0
4096,0,AB,A,delta,44,28272,0
4096,0,AB,A,delta,45,29104,1
4096,0,AB,A,delta,46,25459,1
4096,0,AB,A,delta,47,43184,1
4096,0,AB,A,delta,48,34732,1
4096,0,AB,A,delta,49,32999,1
4096,0,AB,A,delta,50,37937,1
4096,0,AB,A,delta,51,37146,1
4096,0,AB,A,delta,52,32449,1
4096,0,AB,A,delta,53,61683,1
4096,0,AB,A,delta,54,32419,1
4096,0,AB,A,delta,55,32569,1
4096,0,AB,A,delta,56,32689,1
4096,0,AB,A,delta,57,33781,1
4096,0,AB,A,delta,58,26951,1
4096,0,AB,A,delta,59,38878,1
4096,0,AB,A,delta,60,31978,1
4096,0,AB,A,delta,61,31747,1
4096,0,AB,A,delta,62,31287,1
4096,0,AB,A,delta,63,29995,1
4096,0,AB,A,delta,64,49925,1
4096,0,AB,A,delta,65,42333,1
4096,0,AB,A,delta,66,29734,1
4096,0,AB,A,delta,67,26991,1
4096,0,AB,A,delta,68,28343,1
4096,0,AB,A,delta,69,28063,1
4096,0,AB,A,delta,70,28713,1
4096,0,AB,A,delta,71,44217,1
4096,0,AB,A,delta,72,30025,1
4096,0,AB,A,delta,73,27451,1
4096,0,AB,A,delta,74,26690,1
4096,0,AB,A,delta,75,28854,1
4096,0,AB,A,delta,76,68033,1
4096,0,AB,A,delta,77,44026,1
4096,0,AB,A,delta,78,33700,1
4096,0,AB,A,delta,79,33160,1
4096,0,AB,A,delta,80,32388,1
4096,0,AB,A,filter,0,358698,0
4096,0,AB,A,filter,1,480260,0
4096,0,AB,A,filter,2,507612,1
4096,0,AB,A,filter,3,569704,1
4096,0,AB,A,filter,4,463205,1
4096,0,AB,A,filter,5,487501,1
4096,0,AB,A,filter,6,425128,1
4096,0,AB,A,filter,7,521702,1
4096,0,AB,A,history,0,845348,1
4096,0,AB,A,history_point,0,297216,1
4096,0,AB,A,insert,0,1287381,0
4096,0,AB,A,insert,1,1181793,0
4096,0,AB,A,insert,2,1089234,1
4096,0,AB,A,insert,3,1364197,1
4096,0,AB,A,insert,4,1197306,1
4096,0,AB,A,insert,5,1445108,1
4096,0,AB,A,insert,6,1184898,1
4096,0,AB,A,insert,7,1682264,1
4096,0,AB,A,inverse,0,1382619,0
4096,0,AB,A,inverse,1,1240251,0
4096,0,AB,A,inverse,2,1288253,1
4096,0,AB,A,inverse,3,1182254,1
4096,0,AB,A,inverse,4,1306791,1
4096,0,AB,A,inverse,5,1198383,1
4096,0,AB,A,inverse,6,1481833,1
4096,0,AB,A,inverse,7,1437206,1
4096,0,AB,A,mixed,0,1484918,0
4096,0,AB,A,mixed,1,1609174,0
4096,0,AB,A,mixed,2,2353191,1
4096,0,AB,A,mixed,3,1454402,1
4096,0,AB,A,mixed,4,2096691,1
4096,0,AB,A,mixed,5,1388052,1
4096,0,AB,A,mixed,6,2373901,1
4096,0,AB,A,mixed,7,1630586,1
4096,0,AB,A,point,0,26680,0
4096,0,AB,A,point,1,26771,0
4096,0,AB,A,point,2,37396,1
4096,0,AB,A,point,3,43515,1
4096,0,AB,A,point,4,37166,1
4096,0,AB,A,point,5,34141,1
4096,0,AB,A,point,6,31427,1
4096,0,AB,A,point,7,28963,1
4096,0,AB,A,redo,0,1125198,0
4096,0,AB,A,redo,1,1357166,0
4096,0,AB,A,redo,2,1511518,1
4096,0,AB,A,redo,3,1258889,1
4096,0,AB,A,redo,4,1238668,1
4096,0,AB,A,redo,5,1678798,1
4096,0,AB,A,redo,6,1195864,1
4096,0,AB,A,redo,7,1355464,1
4096,0,AB,A,reopen,0,34839314,1
4096,0,AB,A,retry,0,27592,0
4096,0,AB,A,retry,1,25839,0
4096,0,AB,A,retry,2,27070,1
4096,0,AB,A,retry,3,30566,1
4096,0,AB,A,retry,4,52508,1
4096,0,AB,A,retry,5,27101,1
4096,0,AB,A,retry,6,52359,1
4096,0,AB,A,retry,7,36194,1
4096,0,AB,A,seed,0,204288133,1
4096,0,AB,A,top,0,308983,0
4096,0,AB,A,top,1,455653,0
4096,0,AB,A,top,2,298158,1
4096,0,AB,A,top,3,379890,1
4096,0,AB,A,top,4,296095,1
4096,0,AB,A,top,5,324898,1
4096,0,AB,A,top,6,359309,1
4096,0,AB,A,top,7,302123,1
4096,0,AB,A,update,0,1227551,0
4096,0,AB,A,update,1,1262935,0
4096,0,AB,A,update,2,1646731,1
4096,0,AB,A,update,3,1363976,1
4096,0,AB,A,update,4,1978283,1
4096,0,AB,A,update,5,1105859,1
4096,0,AB,A,update,6,2002334,1
4096,0,AB,A,update,7,1573956,1
4096,0,AB,A,watch_init,0,2642814,1
4096,0,AB,B,delete,0,1111548,0
4096,0,AB,B,delete,1,1149405,0
4096,0,AB,B,delete,2,1066440,1
4096,0,AB,B,delete,3,1333560,1
4096,0,AB,B,delete,4,1167612,1
4096,0,AB,B,delete,5,1037817,1
4096,0,AB,B,delete,6,1050216,1
4096,0,AB,B,delete,7,1402244,1
4096,0,AB,B,delta,33,46029,0
4096,0,AB,B,delta,34,36635,0
4096,0,AB,B,delta,35,42023,0
4096,0,AB,B,delta,36,31517,0
4096,0,AB,B,delta,37,31637,0
4096,0,AB,B,delta,38,30456,0
4096,0,AB,B,delta,39,32940,0
4096,0,AB,B,delta,40,27832,0
4096,0,AB,B,delta,41,40091,0
4096,0,AB,B,delta,42,31107,0
4096,0,AB,B,delta,43,30196,0
4096,0,AB,B,delta,44,32159,0
4096,0,AB,B,delta,45,31096,1
4096,0,AB,B,delta,46,29945,1
4096,0,AB,B,delta,47,41402,1
4096,0,AB,B,delta,48,30566,1
4096,0,AB,B,delta,49,33150,1
4096,0,AB,B,delta,50,34312,1
4096,0,AB,B,delta,51,34973,1
4096,0,AB,B,delta,52,51908,1
4096,0,AB,B,delta,53,39960,1
4096,0,AB,B,delta,54,34131,1
4096,0,AB,B,delta,55,33690,1
4096,0,AB,B,delta,56,33590,1
4096,0,AB,B,delta,57,57305,1
4096,0,AB,B,delta,58,28082,1
4096,0,AB,B,delta,59,42404,1
4096,0,AB,B,delta,60,30336,1
4096,0,AB,B,delta,61,31266,1
4096,0,AB,B,delta,62,30846,1
4096,0,AB,B,delta,63,59889,1
4096,0,AB,B,delta,64,27421,1
4096,0,AB,B,delta,65,37366,1
4096,0,AB,B,delta,66,29444,1
4096,0,AB,B,delta,67,29965,1
4096,0,AB,B,delta,68,30706,1
4096,0,AB,B,delta,69,30046,1
4096,0,AB,B,delta,70,28563,1
4096,0,AB,B,delta,71,35713,1
4096,0,AB,B,delta,72,29334,1
4096,0,AB,B,delta,73,29244,1
4096,0,AB,B,delta,74,33500,1
4096,0,AB,B,delta,75,30966,1
4096,0,AB,B,delta,76,30797,1
4096,0,AB,B,delta,77,40771,1
4096,0,AB,B,delta,78,30917,1
4096,0,AB,B,delta,79,30926,1
4096,0,AB,B,delta,80,32148,1
4096,0,AB,B,filter,0,527832,0
4096,0,AB,B,filter,1,473831,0
4096,0,AB,B,filter,2,454622,1
4096,0,AB,B,filter,3,523405,1
4096,0,AB,B,filter,4,517977,1
4096,0,AB,B,filter,5,474151,1
4096,0,AB,B,filter,6,458017,1
4096,0,AB,B,filter,7,424016,1
4096,0,AB,B,history,0,1004617,1
4096,0,AB,B,history_point,0,317326,1
4096,0,AB,B,insert,0,1449174,0
4096,0,AB,B,insert,1,1210626,0
4096,0,AB,B,insert,2,1129254,1
4096,0,AB,B,insert,3,1356625,1
4096,0,AB,B,insert,4,1531758,1
4096,0,AB,B,insert,5,1049986,1
4096,0,AB,B,insert,6,1088533,1
4096,0,AB,B,insert,7,1242394,1
4096,0,AB,B,inverse,0,1297587,0
4096,0,AB,B,inverse,1,1275163,0
4096,0,AB,B,inverse,2,1548463,1
4096,0,AB,B,inverse,3,1234903,1
4096,0,AB,B,inverse,4,1299399,1
4096,0,AB,B,inverse,5,1373471,1
4096,0,AB,B,inverse,6,1262874,1
4096,0,AB,B,inverse,7,1221592,1
4096,0,AB,B,mixed,0,1625518,0
4096,0,AB,B,mixed,1,1333581,0
4096,0,AB,B,mixed,2,1475303,1
4096,0,AB,B,mixed,3,1553441,1
4096,0,AB,B,mixed,4,1404697,1
4096,0,AB,B,mixed,5,1465889,1
4096,0,AB,B,mixed,6,1515574,1
4096,0,AB,B,mixed,7,1645259,1
4096,0,AB,B,point,0,45208,0
4096,0,AB,B,point,1,30526,0
4096,0,AB,B,point,2,44216,1
4096,0,AB,B,point,3,35823,1
4096,0,AB,B,point,4,31397,1
4096,0,AB,B,point,5,32399,1
4096,0,AB,B,point,6,31407,1
4096,0,AB,B,point,7,34852,1
4096,0,AB,B,redo,0,1204357,0
4096,0,AB,B,redo,1,1406069,0
4096,0,AB,B,redo,2,1911497,1
4096,0,AB,B,redo,3,1491968,1
4096,0,AB,B,redo,4,1305709,1
4096,0,AB,B,redo,5,1258568,1
4096,0,AB,B,redo,6,1617867,1
4096,0,AB,B,redo,7,1265529,1
4096,0,AB,B,reopen,0,33660365,1
4096,0,AB,B,retry,0,31387,0
4096,0,AB,B,retry,1,27532,0
4096,0,AB,B,retry,2,27692,1
4096,0,AB,B,retry,3,30576,1
4096,0,AB,B,retry,4,28362,1
4096,0,AB,B,retry,5,27551,1
4096,0,AB,B,retry,6,27261,1
4096,0,AB,B,retry,7,29204,1
4096,0,AB,B,seed,0,213681304,1
4096,0,AB,B,top,0,295002,0
4096,0,AB,B,top,1,337496,0
4096,0,AB,B,top,2,369805,1
4096,0,AB,B,top,3,296275,1
4096,0,AB,B,top,4,422323,1
4096,0,AB,B,top,5,294952,1
4096,0,AB,B,top,6,298027,1
4096,0,AB,B,top,7,324907,1
4096,0,AB,B,update,0,1474732,0
4096,0,AB,B,update,1,1051217,0
4096,0,AB,B,update,2,1198698,1
4096,0,AB,B,update,3,1221493,1
4096,0,AB,B,update,4,1420891,1
4096,0,AB,B,update,5,1086109,1
4096,0,AB,B,update,6,1015503,1
4096,0,AB,B,update,7,1458558,1
4096,0,AB,B,watch_init,0,6125059,1
4096,1,BA,B,delete,0,1126220,0
4096,1,BA,B,delete,1,1062414,0
4096,1,BA,B,delete,2,945649,1
4096,1,BA,B,delete,3,1851478,1
4096,1,BA,B,delete,4,1365318,1
4096,1,BA,B,delete,5,1681823,1
4096,1,BA,B,delete,6,1059304,1
4096,1,BA,B,delete,7,1715934,1
4096,1,BA,B,delta,33,55132,0
4096,1,BA,B,delta,34,28122,0
4096,1,BA,B,delta,35,40681,0
4096,1,BA,B,delta,36,31337,0
4096,1,BA,B,delta,37,34272,0
4096,1,BA,B,delta,38,30846,0
4096,1,BA,B,delta,39,28142,0
4096,1,BA,B,delta,40,24788,0
4096,1,BA,B,delta,41,35073,0
4096,1,BA,B,delta,42,26509,0
4096,1,BA,B,delta,43,26650,0
4096,1,BA,B,delta,44,27261,0
4096,1,BA,B,delta,45,28202,1
4096,1,BA,B,delta,46,26240,1
4096,1,BA,B,delta,47,35424,1
4096,1,BA,B,delta,48,25178,1
4096,1,BA,B,delta,49,26761,1
4096,1,BA,B,delta,50,28323,1
4096,1,BA,B,delta,51,26871,1
4096,1,BA,B,delta,52,24146,1
4096,1,BA,B,delta,53,35273,1
4096,1,BA,B,delta,54,26951,1
4096,1,BA,B,delta,55,52038,1
4096,1,BA,B,delta,56,26671,1
4096,1,BA,B,delta,57,27511,1
4096,1,BA,B,delta,58,25298,1
4096,1,BA,B,delta,59,33150,1
4096,1,BA,B,delta,60,28443,1
4096,1,BA,B,delta,61,26080,1
4096,1,BA,B,delta,62,28102,1
4096,1,BA,B,delta,63,27090,1
4096,1,BA,B,delta,64,24837,1
4096,1,BA,B,delta,65,36225,1
4096,1,BA,B,delta,66,25719,1
4096,1,BA,B,delta,67,63004,1
4096,1,BA,B,delta,68,26680,1
4096,1,BA,B,delta,69,27771,1
4096,1,BA,B,delta,70,25549,1
4096,1,BA,B,delta,71,32770,1
4096,1,BA,B,delta,72,28042,1
4096,1,BA,B,delta,73,26339,1
4096,1,BA,B,delta,74,27891,1
4096,1,BA,B,delta,75,67611,1
4096,1,BA,B,delta,76,24617,1
4096,1,BA,B,delta,77,34782,1
4096,1,BA,B,delta,78,28012,1
4096,1,BA,B,delta,79,26539,1
4096,1,BA,B,delta,80,27681,1
4096,1,BA,B,filter,0,353280,0
4096,1,BA,B,filter,1,378658,0
4096,1,BA,B,filter,2,379028,1
4096,1,BA,B,filter,3,583535,1
4096,1,BA,B,filter,4,433370,1
4096,1,BA,B,filter,5,414031,1
4096,1,BA,B,filter,6,353860,1
4096,1,BA,B,filter,7,392729,1
4096,1,BA,B,history,0,1183596,1
4096,1,BA,B,history_point,0,302644,1
4096,1,BA,B,insert,0,1483786,0
4096,1,BA,B,insert,1,1334112,0
4096,1,BA,B,insert,2,1812519,1
4096,1,BA,B,insert,3,1139399,1
4096,1,BA,B,insert,4,1254011,1
4096,1,BA,B,insert,5,1137496,1
4096,1,BA,B,insert,6,1332419,1
4096,1,BA,B,insert,7,1469044,1
4096,1,BA,B,inverse,0,1539580,0
4096,1,BA,B,inverse,1,1216024,0
4096,1,BA,B,inverse,2,991988,1
4096,1,BA,B,inverse,3,1166630,1
4096,1,BA,B,inverse,4,1269274,1
4096,1,BA,B,inverse,5,1042154,1
4096,1,BA,B,inverse,6,1188473,1
4096,1,BA,B,inverse,7,1235142,1
4096,1,BA,B,mixed,0,1285198,0
4096,1,BA,B,mixed,1,1319499,0
4096,1,BA,B,mixed,2,1209154,1
4096,1,BA,B,mixed,3,1174111,1
4096,1,BA,B,mixed,4,1110607,1
4096,1,BA,B,mixed,5,1224387,1
4096,1,BA,B,mixed,6,1139349,1
4096,1,BA,B,mixed,7,1315493,1
4096,1,BA,B,point,0,28603,0
4096,1,BA,B,point,1,26099,0
4096,1,BA,B,point,2,28422,1
4096,1,BA,B,point,3,26420,1
4096,1,BA,B,point,4,32920,1
4096,1,BA,B,point,5,26630,1
4096,1,BA,B,point,6,18248,1
4096,1,BA,B,point,7,26890,1
4096,1,BA,B,redo,0,1412889,0
4096,1,BA,B,redo,1,1139500,0
4096,1,BA,B,redo,2,1225328,1
4096,1,BA,B,redo,3,1442394,1
4096,1,BA,B,redo,4,1612869,1
4096,1,BA,B,redo,5,1239680,1
4096,1,BA,B,redo,6,1299800,1
4096,1,BA,B,redo,7,1270836,1
4096,1,BA,B,reopen,0,37902760,1
4096,1,BA,B,retry,0,29504,0
4096,1,BA,B,retry,1,25108,0
4096,1,BA,B,retry,2,27291,1
4096,1,BA,B,retry,3,24727,1
4096,1,BA,B,retry,4,27021,1
4096,1,BA,B,retry,5,85538,1
4096,1,BA,B,retry,6,25018,1
4096,1,BA,B,retry,7,27892,1
4096,1,BA,B,seed,0,216375576,1
4096,1,BA,B,top,0,298407,0
4096,1,BA,B,top,1,364197,0
4096,1,BA,B,top,2,291017,1
4096,1,BA,B,top,3,314682,1
4096,1,BA,B,top,4,300701,1
4096,1,BA,B,top,5,300090,1
4096,1,BA,B,top,6,386179,1
4096,1,BA,B,top,7,297687,1
4096,1,BA,B,update,0,1271627,0
4096,1,BA,B,update,1,1137747,0
4096,1,BA,B,update,2,1088863,1
4096,1,BA,B,update,3,1026740,1
4096,1,BA,B,update,4,1170366,1
4096,1,BA,B,update,5,1183596,1
4096,1,BA,B,update,6,1051607,1
4096,1,BA,B,update,7,1202464,1
4096,1,BA,B,watch_init,0,2298068,1
4096,1,BA,A,delete,0,1372309,0
4096,1,BA,A,delete,1,1173160,0
4096,1,BA,A,delete,2,1733671,1
4096,1,BA,A,delete,3,1258308,1
4096,1,BA,A,delete,4,1096825,1
4096,1,BA,A,delete,5,1192499,1
4096,1,BA,A,delete,6,1053139,1
4096,1,BA,A,delete,7,1295573,1
4096,1,BA,A,delta,33,44827,0
4096,1,BA,A,delta,34,27581,0
4096,1,BA,A,delta,35,40821,0
4096,1,BA,A,delta,36,32079,0
4096,1,BA,A,delta,37,32339,0
4096,1,BA,A,delta,38,35674,0
4096,1,BA,A,delta,39,36785,0
4096,1,BA,A,delta,40,30616,0
4096,1,BA,A,delta,41,44627,0
4096,1,BA,A,delta,42,34181,0
4096,1,BA,A,delta,43,34652,0
4096,1,BA,A,delta,44,33230,0
4096,1,BA,A,delta,45,31907,1
4096,1,BA,A,delta,46,27031,1
4096,1,BA,A,delta,47,42884,1
4096,1,BA,A,delta,48,36695,1
4096,1,BA,A,delta,49,35874,1
4096,1,BA,A,delta,50,38167,1
4096,1,BA,A,delta,51,28933,1
4096,1,BA,A,delta,52,29635,1
4096,1,BA,A,delta,53,104126,1
4096,1,BA,A,delta,54,34131,1
4096,1,BA,A,delta,55,27752,1
4096,1,BA,A,delta,56,30155,1
4096,1,BA,A,delta,57,34542,1
4096,1,BA,A,delta,58,29955,1
4096,1,BA,A,delta,59,43966,1
4096,1,BA,A,delta,60,33520,1
4096,1,BA,A,delta,61,35253,1
4096,1,BA,A,delta,62,30937,1
4096,1,BA,A,delta,63,27562,1
4096,1,BA,A,delta,64,24957,1
4096,1,BA,A,delta,65,36315,1
4096,1,BA,A,delta,66,27041,1
4096,1,BA,A,delta,67,26710,1
4096,1,BA,A,delta,68,28032,1
4096,1,BA,A,delta,69,26280,1
4096,1,BA,A,delta,70,24787,1
4096,1,BA,A,delta,71,41412,1
4096,1,BA,A,delta,72,30145,1
4096,1,BA,A,delta,73,59058,1
4096,1,BA,A,delta,74,28923,1
4096,1,BA,A,delta,75,26469,1
4096,1,BA,A,delta,76,24467,1
4096,1,BA,A,delta,77,39349,1
4096,1,BA,A,delta,78,28232,1
4096,1,BA,A,delta,79,30035,1
4096,1,BA,A,delta,80,29935,1
4096,1,BA,A,filter,0,436565,0
4096,1,BA,A,filter,1,467541,0
4096,1,BA,A,filter,2,477026,1
4096,1,BA,A,filter,3,542935,1
4096,1,BA,A,filter,4,447392,1
4096,1,BA,A,filter,5,358978,1
4096,1,BA,A,filter,6,375914,1
4096,1,BA,A,filter,7,364377,1
4096,1,BA,A,history,0,867251,1
4096,1,BA,A,history_point,0,273761,1
4096,1,BA,A,insert,0,1381342,0
4096,1,BA,A,insert,1,1386570,0
4096,1,BA,A,insert,2,1156535,1
4096,1,BA,A,insert,3,1409910,1
4096,1,BA,A,insert,4,1139619,1
4096,1,BA,A,insert,5,1166830,1
4096,1,BA,A,insert,6,1113740,1
4096,1,BA,A,insert,7,1163085,1
4096,1,BA,A,inverse,0,1238328,0
4096,1,BA,A,inverse,1,1293540,0
4096,1,BA,A,inverse,2,1231908,1
4096,1,BA,A,inverse,3,1219113,1
4096,1,BA,A,inverse,4,1385788,1
4096,1,BA,A,inverse,5,1263665,1
4096,1,BA,A,inverse,6,1258037,1
4096,1,BA,A,inverse,7,1187551,1
4096,1,BA,A,mixed,0,1231057,0
4096,1,BA,A,mixed,1,1217837,0
4096,1,BA,A,mixed,2,1544447,1
4096,1,BA,A,mixed,3,1478819,1
4096,1,BA,A,mixed,4,1445890,1
4096,1,BA,A,mixed,5,1289935,1
4096,1,BA,A,mixed,6,1604702,1
4096,1,BA,A,mixed,7,1154702,1
4096,1,BA,A,point,0,33831,0
4096,1,BA,A,point,1,33440,0
4096,1,BA,A,point,2,24707,1
4096,1,BA,A,point,3,34211,1
4096,1,BA,A,point,4,224236,1
4096,1,BA,A,point,5,26580,1
4096,1,BA,A,point,6,24347,1
4096,1,BA,A,point,7,30456,1
4096,1,BA,A,redo,0,1300711,0
4096,1,BA,A,redo,1,1221362,0
4096,1,BA,A,redo,2,1309364,1
4096,1,BA,A,redo,3,1665118,1
4096,1,BA,A,redo,4,1467402,1
4096,1,BA,A,redo,5,1102264,1
4096,1,BA,A,redo,6,1247802,1
4096,1,BA,A,redo,7,1238648,1
4096,1,BA,A,reopen,0,32195478,1
4096,1,BA,A,retry,0,31206,0
4096,1,BA,A,retry,1,31647,0
4096,1,BA,A,retry,2,27261,1
4096,1,BA,A,retry,3,34562,1
4096,1,BA,A,retry,4,31778,1
4096,1,BA,A,retry,5,25378,1
4096,1,BA,A,retry,6,25628,1
4096,1,BA,A,retry,7,27281,1
4096,1,BA,A,seed,0,150205191,1
4096,1,BA,A,top,0,336665,0
4096,1,BA,A,top,1,313921,0
4096,1,BA,A,top,2,299369,1
4096,1,BA,A,top,3,315153,1
4096,1,BA,A,top,4,319700,1
4096,1,BA,A,top,5,314292,1
4096,1,BA,A,top,6,306080,1
4096,1,BA,A,top,7,290746,1
4096,1,BA,A,update,0,1255178,0
4096,1,BA,A,update,1,1315674,0
4096,1,BA,A,update,2,1056605,1
4096,1,BA,A,update,3,1271212,1
4096,1,BA,A,update,4,1451557,1
4096,1,BA,A,update,5,1060220,1
4096,1,BA,A,update,6,974882,1
4096,1,BA,A,update,7,1175243,1
4096,1,BA,A,watch_init,0,2356785,1
4096,2,AB,A,delete,0,1151427,0
4096,2,AB,A,delete,1,1185538,0
4096,2,AB,A,delete,2,1198307,1
4096,2,AB,A,delete,3,1143014,1
4096,2,AB,A,delete,4,1084226,1
4096,2,AB,A,delete,5,954081,1
4096,2,AB,A,delete,6,976355,1
4096,2,AB,A,delete,7,1189885,1
4096,2,AB,A,delta,33,44076,0
4096,2,AB,A,delta,34,24086,0
4096,2,AB,A,delta,35,56094,0
4096,2,AB,A,delta,36,52068,0
4096,2,AB,A,delta,37,27271,0
4096,2,AB,A,delta,38,26349,0
4096,2,AB,A,delta,39,27491,0
4096,2,AB,A,delta,40,24317,0
4096,2,AB,A,delta,41,73160,0
4096,2,AB,A,delta,42,30456,0
4096,2,AB,A,delta,43,32359,0
4096,2,AB,A,delta,44,32418,0
4096,2,AB,A,delta,45,31677,1
4096,2,AB,A,delta,46,27581,1
4096,2,AB,A,delta,47,39179,1
4096,2,AB,A,delta,48,29884,1
4096,2,AB,A,delta,49,31347,1
4096,2,AB,A,delta,50,52198,1
4096,2,AB,A,delta,51,33431,1
4096,2,AB,A,delta,52,29784,1
4096,2,AB,A,delta,53,44807,1
4096,2,AB,A,delta,54,33760,1
4096,2,AB,A,delta,55,34952,1
4096,2,AB,A,delta,56,34041,1
4096,2,AB,A,delta,57,34091,1
4096,2,AB,A,delta,58,28313,1
4096,2,AB,A,delta,59,42905,1
4096,2,AB,A,delta,60,32198,1
4096,2,AB,A,delta,61,32629,1
4096,2,AB,A,delta,62,33380,1
4096,2,AB,A,delta,63,53109,1
4096,2,AB,A,delta,64,27702,1
4096,2,AB,A,delta,65,41192,1
4096,2,AB,A,delta,66,31076,1
4096,2,AB,A,delta,67,32368,1
4096,2,AB,A,delta,68,33280,1
4096,2,AB,A,delta,69,32809,1
4096,2,AB,A,delta,70,29173,1
4096,2,AB,A,delta,71,41121,1
4096,2,AB,A,delta,72,30936,1
4096,2,AB,A,delta,73,33130,1
4096,2,AB,A,delta,74,32939,1
4096,2,AB,A,delta,75,32459,1
4096,2,AB,A,delta,76,27542,1
4096,2,AB,A,delta,77,41753,1
4096,2,AB,A,delta,78,25348,1
4096,2,AB,A,delta,79,30486,1
4096,2,AB,A,delta,80,27662,1
4096,2,AB,A,filter,0,472088,0
4096,2,AB,A,filter,1,382454,0
4096,2,AB,A,filter,2,361422,1
4096,2,AB,A,filter,3,372038,1
4096,2,AB,A,filter,4,420631,1
4096,2,AB,A,filter,5,363716,1
4096,2,AB,A,filter,6,385808,1
4096,2,AB,A,filter,7,390516,1
4096,2,AB,A,history,0,1954071,1
4096,2,AB,A,history_point,0,252820,1
4096,2,AB,A,insert,0,1293961,0
4096,2,AB,A,insert,1,1031027,0
4096,2,AB,A,insert,2,1199730,1
4096,2,AB,A,insert,3,1422124,1
4096,2,AB,A,insert,4,1103235,1
4096,2,AB,A,insert,5,1075293,1
4096,2,AB,A,insert,6,1146681,1
4096,2,AB,A,insert,7,1101172,1
4096,2,AB,A,inverse,0,1233911,0
4096,2,AB,A,inverse,1,1341563,0
4096,2,AB,A,inverse,2,1194993,1
4096,2,AB,A,inverse,3,1115674,1
4096,2,AB,A,inverse,4,1255874,1
4096,2,AB,A,inverse,5,1149715,1
4096,2,AB,A,inverse,6,1122705,1
4096,2,AB,A,inverse,7,1297747,1
4096,2,AB,A,mixed,0,1284887,0
4096,2,AB,A,mixed,1,1328007,0
4096,2,AB,A,mixed,2,1596765,1
4096,2,AB,A,mixed,3,1292709,1
4096,2,AB,A,mixed,4,1291177,1
4096,2,AB,A,mixed,5,1190265,1
4096,2,AB,A,mixed,6,1263686,1
4096,2,AB,A,mixed,7,1236134,1
4096,2,AB,A,point,0,31017,0
4096,2,AB,A,point,1,19830,0
4096,2,AB,A,point,2,28332,1
4096,2,AB,A,point,3,18187,1
4096,2,AB,A,point,4,34061,1
4096,2,AB,A,point,5,60812,1
4096,2,AB,A,point,6,39179,1
4096,2,AB,A,point,7,39359,1
4096,2,AB,A,redo,0,1079740,0
4096,2,AB,A,redo,1,1576625,0
4096,2,AB,A,redo,2,1218668,1
4096,2,AB,A,redo,3,1148082,1
4096,2,AB,A,redo,4,1151097,1
4096,2,AB,A,redo,5,1127591,1
4096,2,AB,A,redo,6,1089755,1
4096,2,AB,A,redo,7,1289945,1
4096,2,AB,A,reopen,0,144202015,1
4096,2,AB,A,retry,0,26369,0
4096,2,AB,A,retry,1,26100,0
4096,2,AB,A,retry,2,27211,1
4096,2,AB,A,retry,3,33100,1
4096,2,AB,A,retry,4,31627,1
4096,2,AB,A,retry,5,29434,1
4096,2,AB,A,retry,6,28743,1
4096,2,AB,A,retry,7,29084,1
4096,2,AB,A,seed,0,139388619,1
4096,2,AB,A,top,0,307120,0
4096,2,AB,A,top,1,410326,0
4096,2,AB,A,top,2,334692,1
4096,2,AB,A,top,3,305438,1
4096,2,AB,A,top,4,307040,1
4096,2,AB,A,top,5,308293,1
4096,2,AB,A,top,6,311267,1
4096,2,AB,A,top,7,311026,1
4096,2,AB,A,update,0,1358238,0
4096,2,AB,A,update,1,1050345,0
4096,2,AB,A,update,2,1111097,1
4096,2,AB,A,update,3,1192940,1
4096,2,AB,A,update,4,1156875,1
4096,2,AB,A,update,5,1005699,1
4096,2,AB,A,update,6,1157726,1
4096,2,AB,A,update,7,1156925,1
4096,2,AB,A,watch_init,0,2455945,1
4096,2,AB,B,delete,0,1661172,0
4096,2,AB,B,delete,1,1078217,0
4096,2,AB,B,delete,2,1031267,1
4096,2,AB,B,delete,3,1133020,1
4096,2,AB,B,delete,4,1263194,1
4096,2,AB,B,delete,5,1103306,1
4096,2,AB,B,delete,6,1151447,1
4096,2,AB,B,delete,7,1172756,1
4096,2,AB,B,delta,33,51377,0
4096,2,AB,B,delta,34,29634,0
4096,2,AB,B,delta,35,40070,0
4096,2,AB,B,delta,36,33010,0
4096,2,AB,B,delta,37,33470,0
4096,2,AB,B,delta,38,28553,0
4096,2,AB,B,delta,39,32118,0
4096,2,AB,B,delta,40,27291,0
4096,2,AB,B,delta,41,40090,0
4096,2,AB,B,delta,42,31086,0
4096,2,AB,B,delta,43,31407,0
4096,2,AB,B,delta,44,31777,0
4096,2,AB,B,delta,45,31117,1
4096,2,AB,B,delta,46,28112,1
4096,2,AB,B,delta,47,41682,1
4096,2,AB,B,delta,48,30666,1
4096,2,AB,B,delta,49,30005,1
4096,2,AB,B,delta,50,30385,1
4096,2,AB,B,delta,51,34982,1
4096,2,AB,B,delta,52,30395,1
4096,2,AB,B,delta,53,41352,1
4096,2,AB,B,delta,54,30746,1
4096,2,AB,B,delta,55,31677,1
4096,2,AB,B,delta,56,30747,1
4096,2,AB,B,delta,57,32689,1
4096,2,AB,B,delta,58,28063,1
4096,2,AB,B,delta,59,38879,1
4096,2,AB,B,delta,60,30666,1
4096,2,AB,B,delta,61,29935,1
4096,2,AB,B,delta,62,28553,1
4096,2,AB,B,delta,63,27922,1
4096,2,AB,B,delta,64,24076,1
4096,2,AB,B,delta,65,52910,1
4096,2,AB,B,delta,66,27712,1
4096,2,AB,B,delta,67,27281,1
4096,2,AB,B,delta,68,31137,1
4096,2,AB,B,delta,69,31357,1
4096,2,AB,B,delta,70,29825,1
4096,2,AB,B,delta,71,38728,1
4096,2,AB,B,delta,72,29334,1
4096,2,AB,B,delta,73,29253,1
4096,2,AB,B,delta,74,29884,1
4096,2,AB,B,delta,75,30235,1
4096,2,AB,B,delta,76,29574,1
4096,2,AB,B,delta,77,39319,1
4096,2,AB,B,delta,78,28382,1
4096,2,AB,B,delta,79,27390,1
4096,2,AB,B,delta,80,26790,1
4096,2,AB,B,filter,0,386480,0
4096,2,AB,B,filter,1,421973,0
4096,2,AB,B,filter,2,398017,1
4096,2,AB,B,filter,3,394692,1
4096,2,AB,B,filter,4,366671,1
4096,2,AB,B,filter,5,360621,1
4096,2,AB,B,filter,6,381753,1
4096,2,AB,B,filter,7,399862,1
4096,2,AB,B,history,0,1347515,1
4096,2,AB,B,history_point,0,303008,1
4096,2,AB,B,insert,0,1326419,0
4096,2,AB,B,insert,1,1290536,0
4096,2,AB,B,insert,2,1170406,1
4096,2,AB,B,insert,3,2195263,1
4096,2,AB,B,insert,4,1354271,1
4096,2,AB,B,insert,5,1334963,1
4096,2,AB,B,insert,6,1221653,1
4096,2,AB,B,insert,7,1213497,1
4096,2,AB,B,inverse,0,1201062,0
4096,2,AB,B,inverse,1,1231478,0
4096,2,AB,B,inverse,2,1121964,1
4096,2,AB,B,inverse,3,1254912,1
4096,2,AB,B,inverse,4,1255884,1
4096,2,AB,B,inverse,5,1335123,1
4096,2,AB,B,inverse,6,1256305,1
4096,2,AB,B,inverse,7,1380058,1
4096,2,AB,B,mixed,0,1240050,0
4096,2,AB,B,mixed,1,1222153,0
4096,2,AB,B,mixed,2,1224537,1
4096,2,AB,B,mixed,3,1258078,1
4096,2,AB,B,mixed,4,1328513,1
4096,2,AB,B,mixed,5,1432009,1
4096,2,AB,B,mixed,6,1405518,1
4096,2,AB,B,mixed,7,1293364,1
4096,2,AB,B,point,0,50415,0
4096,2,AB,B,point,1,21172,0
4096,2,AB,B,point,2,28012,1
4096,2,AB,B,point,3,28683,1
4096,2,AB,B,point,4,35253,1
4096,2,AB,B,point,5,28603,1
4096,2,AB,B,point,6,27211,1
4096,2,AB,B,point,7,29384,1
4096,2,AB,B,redo,0,1216395,0
4096,2,AB,B,redo,1,1896585,0
4096,2,AB,B,redo,2,1161783,1
4096,2,AB,B,redo,3,1375773,1
4096,2,AB,B,redo,4,1335063,1
4096,2,AB,B,redo,5,1308844,1
4096,2,AB,B,redo,6,1337810,1
4096,2,AB,B,redo,7,1180417,1
4096,2,AB,B,reopen,0,36057187,1
4096,2,AB,B,retry,0,28623,0
4096,2,AB,B,retry,1,27341,0
4096,2,AB,B,retry,2,27442,1
4096,2,AB,B,retry,3,27992,1
4096,2,AB,B,retry,4,28673,1
4096,2,AB,B,retry,5,23896,1
4096,2,AB,B,retry,6,27442,1
4096,2,AB,B,retry,7,28352,1
4096,2,AB,B,seed,0,200656185,1
4096,2,AB,B,top,0,297496,0
4096,2,AB,B,top,1,355974,0
4096,2,AB,B,top,2,292039,1
4096,2,AB,B,top,3,292879,1
4096,2,AB,B,top,4,358838,1
4096,2,AB,B,top,5,322314,1
4096,2,AB,B,top,6,304517,1
4096,2,AB,B,top,7,294045,1
4096,2,AB,B,update,0,1331047,0
4096,2,AB,B,update,1,1083005,0
4096,2,AB,B,update,2,1072419,1
4096,2,AB,B,update,3,1070065,1
4096,2,AB,B,update,4,1116165,1
4096,2,AB,B,update,5,975583,1
4096,2,AB,B,update,6,1301212,1
4096,2,AB,B,update,7,1106317,1
4096,2,AB,B,watch_init,0,2403496,1
4096,3,BA,B,delete,0,1313489,0
4096,3,BA,B,delete,1,1073939,0
4096,3,BA,B,delete,2,1141645,1
4096,3,BA,B,delete,3,1333944,1
4096,3,BA,B,delete,4,1145696,1
4096,3,BA,B,delete,5,1119677,1
4096,3,BA,B,delete,6,1012209,1
4096,3,BA,B,delete,7,1003966,1
4096,3,BA,B,delta,33,47391,0
4096,3,BA,B,delta,34,27330,0
4096,3,BA,B,delta,35,37826,0
4096,3,BA,B,delta,36,39208,0
4096,3,BA,B,delta,37,37776,0
4096,3,BA,B,delta,38,50344,0
4096,3,BA,B,delta,39,30194,0
4096,3,BA,B,delta,40,24917,0
4096,3,BA,B,delta,41,36014,0
4096,3,BA,B,delta,42,27100,0
4096,3,BA,B,delta,43,36564,0
4096,3,BA,B,delta,44,52157,0
4096,3,BA,B,delta,45,36174,1
4096,3,BA,B,delta,46,32017,1
4096,3,BA,B,delta,47,44316,1
4096,3,BA,B,delta,48,32789,1
4096,3,BA,B,delta,49,36094,1
4096,3,BA,B,delta,50,34701,1
4096,3,BA,B,delta,51,29604,1
4096,3,BA,B,delta,52,25548,1
4096,3,BA,B,delta,53,46008,1
4096,3,BA,B,delta,54,28352,1
4096,3,BA,B,delta,55,48943,1
4096,3,BA,B,delta,56,27500,1
4096,3,BA,B,delta,57,27531,1
4096,3,BA,B,delta,58,23645,1
4096,3,BA,B,delta,59,34131,1
4096,3,BA,B,delta,60,26329,1
4096,3,BA,B,delta,61,27911,1
4096,3,BA,B,delta,62,29223,1
4096,3,BA,B,delta,63,27000,1
4096,3,BA,B,delta,64,23084,1
4096,3,BA,B,delta,65,33690,1
4096,3,BA,B,delta,66,26649,1
4096,3,BA,B,delta,67,26308,1
4096,3,BA,B,delta,68,25988,1
4096,3,BA,B,delta,69,26589,1
4096,3,BA,B,delta,70,24176,1
4096,3,BA,B,delta,71,34471,1
4096,3,BA,B,delta,72,25808,1
4096,3,BA,B,delta,73,26149,1
4096,3,BA,B,delta,74,46298,1
4096,3,BA,B,delta,75,26329,1
4096,3,BA,B,delta,76,25387,1
4096,3,BA,B,delta,77,33139,1
4096,3,BA,B,delta,78,26349,1
4096,3,BA,B,delta,79,26269,1
4096,3,BA,B,delta,80,27220,1
4096,3,BA,B,filter,0,403498,0
4096,3,BA,B,filter,1,384550,0
4096,3,BA,B,filter,2,410087,1
4096,3,BA,B,filter,3,474582,1
4096,3,BA,B,filter,4,489184,1
4096,3,BA,B,filter,5,408585,1
4096,3,BA,B,filter,6,384379,1
4096,3,BA,B,filter,7,365982,1
4096,3,BA,B,history,0,961884,1
4096,3,BA,B,history_point,0,268417,1
4096,3,BA,B,insert,0,1154599,0
4096,3,BA,B,insert,1,1129031,0
4096,3,BA,B,insert,2,1312393,1
4096,3,BA,B,insert,3,1211192,1
4096,3,BA,B,insert,4,1130022,1
4096,3,BA,B,insert,5,1195099,1
4096,3,BA,B,insert,6,1106498,1
4096,3,BA,B,insert,7,1435705,1
4096,3,BA,B,inverse,0,1349377,0
4096,3,BA,B,inverse,1,1214337,0
4096,3,BA,B,inverse,2,1382361,1
4096,3,BA,B,inverse,3,1086919,1
4096,3,BA,B,inverse,4,1295377,1
4096,3,BA,B,inverse,5,1068691,1
4096,3,BA,B,inverse,6,1080620,1
4096,3,BA,B,inverse,7,1009965,1
4096,3,BA,B,mixed,0,1253265,0
4096,3,BA,B,mixed,1,1157823,0
4096,3,BA,B,mixed,2,1313995,1
4096,3,BA,B,mixed,3,1458398,1
4096,3,BA,B,mixed,4,1078196,1
4096,3,BA,B,mixed,5,1273875,1
4096,3,BA,B,mixed,6,1374955,1
4096,3,BA,B,mixed,7,1133687,1
4096,3,BA,B,point,0,28752,0
4096,3,BA,B,point,1,33650,0
4096,3,BA,B,point,2,29694,1
4096,3,BA,B,point,3,35743,1
4096,3,BA,B,point,4,22954,1
4096,3,BA,B,point,5,28231,1
4096,3,BA,B,point,6,22553,1
4096,3,BA,B,point,7,21322,1
4096,3,BA,B,redo,0,1117173,0
4096,3,BA,B,redo,1,1391860,0
4096,3,BA,B,redo,2,1180036,1
4096,3,BA,B,redo,3,1467643,1
4096,3,BA,B,redo,4,1250221,1
4096,3,BA,B,redo,5,1030725,1
4096,3,BA,B,redo,6,1166607,1
4096,3,BA,B,redo,7,1333954,1
4096,3,BA,B,reopen,0,32895978,1
4096,3,BA,B,retry,0,46980,0
4096,3,BA,B,retry,1,25307,0
4096,3,BA,B,retry,2,30495,1
4096,3,BA,B,retry,3,25868,1
4096,3,BA,B,retry,4,25598,1
4096,3,BA,B,retry,5,24076,1
4096,3,BA,B,retry,6,25648,1
4096,3,BA,B,retry,7,46799,1
4096,3,BA,B,seed,0,213707338,1
4096,3,BA,B,top,0,326834,0
4096,3,BA,B,top,1,360794,0
4096,3,BA,B,top,2,312713,1
4096,3,BA,B,top,3,308216,1
4096,3,BA,B,top,4,301397,1
4096,3,BA,B,top,5,311921,1
4096,3,BA,B,top,6,294616,1
4096,3,BA,B,top,7,306724,1
4096,3,BA,B,update,0,1223210,0
4096,3,BA,B,update,1,1151104,0
4096,3,BA,B,update,2,1063825,1
4096,3,BA,B,update,3,1128610,1
4096,3,BA,B,update,4,1014381,1
4096,3,BA,B,update,5,996765,1
4096,3,BA,B,update,6,1334916,1
4096,3,BA,B,update,7,1656271,1
4096,3,BA,B,watch_init,0,2235288,1
4096,3,BA,A,delete,0,1045387,0
4096,3,BA,A,delete,1,1320344,0
4096,3,BA,A,delete,2,1230622,1
4096,3,BA,A,delete,3,1038537,1
4096,3,BA,A,delete,4,1035642,1
4096,3,BA,A,delete,5,1231132,1
4096,3,BA,A,delete,6,1344530,1
4096,3,BA,A,delete,7,1337069,1
4096,3,BA,A,delta,33,53429,0
4096,3,BA,A,delta,34,30265,0
4096,3,BA,A,delta,35,43344,0
4096,3,BA,A,delta,36,33139,0
4096,3,BA,A,delta,37,35333,0
4096,3,BA,A,delta,38,35983,0
4096,3,BA,A,delta,39,37886,0
4096,3,BA,A,delta,40,29063,0
4096,3,BA,A,delta,41,43264,0
4096,3,BA,A,delta,42,31546,0
4096,3,BA,A,delta,43,32338,0
4096,3,BA,A,delta,44,32207,0
4096,3,BA,A,delta,45,30425,1
4096,3,BA,A,delta,46,26369,1
4096,3,BA,A,delta,47,42723,1
4096,3,BA,A,delta,48,32738,1
4096,3,BA,A,delta,49,34211,1
4096,3,BA,A,delta,50,33490,1
4096,3,BA,A,delta,51,34280,1
4096,3,BA,A,delta,52,30996,1
4096,3,BA,A,delta,53,38067,1
4096,3,BA,A,delta,54,54821,1
4096,3,BA,A,delta,55,29945,1
4096,3,BA,A,delta,56,29704,1
4096,3,BA,A,delta,57,29303,1
4096,3,BA,A,delta,58,24526,1
4096,3,BA,A,delta,59,35723,1
4096,3,BA,A,delta,60,27070,1
4096,3,BA,A,delta,61,28442,1
4096,3,BA,A,delta,62,27511,1
4096,3,BA,A,delta,63,27681,1
4096,3,BA,A,delta,64,25227,1
4096,3,BA,A,delta,65,37916,1
4096,3,BA,A,delta,66,26909,1
4096,3,BA,A,delta,67,28762,1
4096,3,BA,A,delta,68,28603,1
4096,3,BA,A,delta,69,28843,1
4096,3,BA,A,delta,70,25178,1
4096,3,BA,A,delta,71,109603,1
4096,3,BA,A,delta,72,30154,1
4096,3,BA,A,delta,73,28772,1
4096,3,BA,A,delta,74,28092,1
4096,3,BA,A,delta,75,35293,1
4096,3,BA,A,delta,76,31116,1
4096,3,BA,A,delta,77,45487,1
4096,3,BA,A,delta,78,32699,1
4096,3,BA,A,delta,79,34971,1
4096,3,BA,A,delta,80,34080,1
4096,3,BA,A,filter,0,370689,0
4096,3,BA,A,filter,1,371479,0
4096,3,BA,A,filter,2,701818,1
4096,3,BA,A,filter,3,429505,1
4096,3,BA,A,filter,4,525739,1
4096,3,BA,A,filter,5,395646,1
4096,3,BA,A,filter,6,459030,1
4096,3,BA,A,filter,7,716050,1
4096,3,BA,A,history,0,938368,1
4096,3,BA,A,history_point,0,364880,1
4096,3,BA,A,insert,0,1316999,0
4096,3,BA,A,insert,1,1470166,0
4096,3,BA,A,insert,2,1897257,1
4096,3,BA,A,insert,3,1295448,1
4096,3,BA,A,insert,4,1193676,1
4096,3,BA,A,insert,5,1199015,1
4096,3,BA,A,insert,6,1447672,1
4096,3,BA,A,insert,7,1405229,1
4096,3,BA,A,inverse,0,1139196,0
4096,3,BA,A,inverse,1,1162351,0
4096,3,BA,A,inverse,2,1634299,1
4096,3,BA,A,inverse,3,1984297,1
4096,3,BA,A,inverse,4,1147208,1
4096,3,BA,A,inverse,5,1334004,1
4096,3,BA,A,inverse,6,1308396,1
4096,3,BA,A,inverse,7,1173357,1
4096,3,BA,A,mixed,0,1183722,0
4096,3,BA,A,mixed,1,1510972,0
4096,3,BA,A,mixed,2,1745444,1
4096,3,BA,A,mixed,3,1230852,1
4096,3,BA,A,mixed,4,1396317,1
4096,3,BA,A,mixed,5,1684223,1
4096,3,BA,A,mixed,6,1726635,1
4096,3,BA,A,mixed,7,1289529,1
4096,3,BA,A,point,0,30716,0
4096,3,BA,A,point,1,92987,0
4096,3,BA,A,point,2,31687,1
4096,3,BA,A,point,3,29854,1
4096,3,BA,A,point,4,29954,1
4096,3,BA,A,point,5,18657,1
4096,3,BA,A,point,6,25307,1
4096,3,BA,A,point,7,144494,1
4096,3,BA,A,redo,0,1112917,0
4096,3,BA,A,redo,1,1275828,0
4096,3,BA,A,redo,2,1160327,1
4096,3,BA,A,redo,3,1679576,1
4096,3,BA,A,redo,4,1084305,1
4096,3,BA,A,redo,5,1549453,1
4096,3,BA,A,redo,6,1329678,1
4096,3,BA,A,redo,7,1126768,1
4096,3,BA,A,reopen,0,34100190,1
4096,3,BA,A,retry,0,33560,0
4096,3,BA,A,retry,1,31106,0
4096,3,BA,A,retry,2,27251,1
4096,3,BA,A,retry,3,29324,1
4096,3,BA,A,retry,4,26399,1
4096,3,BA,A,retry,5,27991,1
4096,3,BA,A,retry,6,26569,1
4096,3,BA,A,retry,7,47400,1
4096,3,BA,A,seed,0,138797398,1
4096,3,BA,A,top,0,302067,0
4096,3,BA,A,top,1,308627,0
4096,3,BA,A,top,2,310350,1
4096,3,BA,A,top,3,300394,1
4096,3,BA,A,top,4,322478,1
4096,3,BA,A,top,5,298832,1
4096,3,BA,A,top,6,411469,1
4096,3,BA,A,top,7,348585,1
4096,3,BA,A,update,0,1207658,0
4096,3,BA,A,update,1,1204613,0
4096,3,BA,A,update,2,1176170,1
4096,3,BA,A,update,3,1378520,1
4096,3,BA,A,update,4,1087951,1
4096,3,BA,A,update,5,1141510,1
4096,3,BA,A,update,6,1476045,1
4096,3,BA,A,update,7,1221408,1
4096,3,BA,A,watch_init,0,2299284,1
```
### c1701-previous/gamma
```csv
run,op,cycle,ns
n4096-p0-cfmd,seed,-1,67680593
n4096-p0-cfmd,join,0,3947303
n4096-p0-cfmd,anti,0,1671233
n4096-p0-cfmd,mixed,0,2271137
n4096-p0-cfmd,join,1,3813734
n4096-p0-cfmd,anti,1,2277611
n4096-p0-cfmd,mixed,1,1789603
n4096-p0-cfmd,join,2,3583353
n4096-p0-cfmd,anti,2,1897308
n4096-p0-cfmd,mixed,2,2071952
n4096-p0-cfmd,join,3,3952480
n4096-p0-cfmd,anti,3,1830679
n4096-p0-cfmd,mixed,3,2005288
n4096-p0-cfmd,join,4,4938379
n4096-p0-cfmd,anti,4,2147628
n4096-p0-cfmd,mixed,4,4350599
n4096-p0-cfmd,join,5,3662230
n4096-p0-cfmd,anti,5,1712705
n4096-p0-cfmd,mixed,5,4254692
n4096-p0-cfmd,join,6,3935485
n4096-p0-cfmd,anti,6,1729880
n4096-p0-cfmd,mixed,6,1844800
n4096-p0-cfmd,join,7,3823399
n4096-p0-cfmd,anti,7,1686105
n4096-p0-cfmd,mixed,7,1675189
n4096-p0-cfmd,reopen,-1,20988406
n4096-p0-cfmd,left,-1,580529
n4096-p0-cfmd,right,-1,214768
n4096-p0-cfmd,final_join,-1,3007792
n4096-p0-cfmd,final_anti,-1,1536975
n4096-p0-cfmd,history_admit,-1,127789
n4096-p0-cfmd,history_left,-1,754917
n4096-p0-cfmd,history_right,-1,293784
n4096-p0-cfmd,history_join,-1,3071867
n4096-p0-cfmd,history_anti,-1,1715068
n4096-p0-cfmd,receipts,-1,42773
n4096-p0-sqlite,seed,-1,68493781
n4096-p0-sqlite,join,0,4490726
n4096-p0-sqlite,anti,0,1641260
n4096-p0-sqlite,mixed,0,1693696
n4096-p0-sqlite,join,1,3783009
n4096-p0-sqlite,anti,1,1725804
n4096-p0-sqlite,mixed,1,1732434
n4096-p0-sqlite,join,2,3534522
n4096-p0-sqlite,anti,2,1854535
n4096-p0-sqlite,mixed,2,1942982
n4096-p0-sqlite,join,3,3576604
n4096-p0-sqlite,anti,3,1819403
n4096-p0-sqlite,mixed,3,1427723
n4096-p0-sqlite,join,4,3495263
n4096-p0-sqlite,anti,4,1762178
n4096-p0-sqlite,mixed,4,1589763
n4096-p0-sqlite,join,5,4880865
n4096-p0-sqlite,anti,5,1679416
n4096-p0-sqlite,mixed,5,2101079
n4096-p0-sqlite,join,6,3730371
n4096-p0-sqlite,anti,6,1741368
n4096-p0-sqlite,mixed,6,1762779
n4096-p0-sqlite,join,7,3848406
n4096-p0-sqlite,anti,7,1576733
n4096-p0-sqlite,mixed,7,1550335
n4096-p0-sqlite,reopen,-1,24777001
n4096-p0-sqlite,left,-1,874024
n4096-p0-sqlite,right,-1,263170
n4096-p0-sqlite,final_join,-1,3076794
n4096-p0-sqlite,final_anti,-1,1647759
n4096-p0-sqlite,history_admit,-1,167588
n4096-p0-sqlite,history_left,-1,1022393
n4096-p0-sqlite,history_right,-1,266074
n4096-p0-sqlite,history_join,-1,3496445
n4096-p0-sqlite,history_anti,-1,1901655
n4096-p0-sqlite,receipts,-1,43043
n4096-p1-cfmd,seed,-1,63069964
n4096-p1-cfmd,join,0,4047480
n4096-p1-cfmd,anti,0,1633187
n4096-p1-cfmd,mixed,0,1441268
n4096-p1-cfmd,join,1,3496235
n4096-p1-cfmd,anti,1,1552578
n4096-p1-cfmd,mixed,1,1326774
n4096-p1-cfmd,join,2,3390819
n4096-p1-cfmd,anti,2,1531437
n4096-p1-cfmd,mixed,2,1492368
n4096-p1-cfmd,join,3,3447843
n4096-p1-cfmd,anti,3,1536374
n4096-p1-cfmd,mixed,3,1427793
n4096-p1-cfmd,join,4,3372562
n4096-p1-cfmd,anti,4,2237121
n4096-p1-cfmd,mixed,4,1477156
n4096-p1-cfmd,join,5,3402567
n4096-p1-cfmd,anti,5,1555883
n4096-p1-cfmd,mixed,5,1380954
n4096-p1-cfmd,join,6,3399802
n4096-p1-cfmd,anti,6,1547851
n4096-p1-cfmd,mixed,6,1424227
n4096-p1-cfmd,join,7,3325061
n4096-p1-cfmd,anti,7,1522053
n4096-p1-cfmd,mixed,7,1447933
n4096-p1-cfmd,reopen,-1,20742140
n4096-p1-cfmd,left,-1,599708
n4096-p1-cfmd,right,-1,298882
n4096-p1-cfmd,final_join,-1,2972519
n4096-p1-cfmd,final_anti,-1,1672045
n4096-p1-cfmd,history_admit,-1,112256
n4096-p1-cfmd,history_left,-1,1079317
n4096-p1-cfmd,history_right,-1,267937
n4096-p1-cfmd,history_join,-1,3218845
n4096-p1-cfmd,history_anti,-1,1691784
n4096-p1-cfmd,receipts,-1,35923
n4096-p1-sqlite,seed,-1,65824015
n4096-p1-sqlite,join,0,4030215
n4096-p1-sqlite,anti,0,1915405
n4096-p1-sqlite,mixed,0,1614579
n4096-p1-sqlite,join,1,3798301
n4096-p1-sqlite,anti,1,1715469
n4096-p1-sqlite,mixed,1,1547751
n4096-p1-sqlite,join,2,3553980
n4096-p1-sqlite,anti,2,1688119
n4096-p1-sqlite,mixed,2,1446491
n4096-p1-sqlite,join,3,3838131
n4096-p1-sqlite,anti,3,1656251
n4096-p1-sqlite,mixed,3,1493260
n4096-p1-sqlite,join,4,3612126
n4096-p1-sqlite,anti,4,1697433
n4096-p1-sqlite,mixed,4,1623458
n4096-p1-sqlite,join,5,4421704
n4096-p1-sqlite,anti,5,1959049
n4096-p1-sqlite,mixed,5,1644033
n4096-p1-sqlite,join,6,3556034
n4096-p1-sqlite,anti,6,1656171
n4096-p1-sqlite,mixed,6,1399982
n4096-p1-sqlite,join,7,3461913
n4096-p1-sqlite,anti,7,1773285
n4096-p1-sqlite,mixed,7,1538987
n4096-p1-sqlite,reopen,-1,105790129
n4096-p1-sqlite,left,-1,2937748
n4096-p1-sqlite,right,-1,274407
n4096-p1-sqlite,final_join,-1,6694139
n4096-p1-sqlite,final_anti,-1,1762138
n4096-p1-sqlite,history_admit,-1,1033840
n4096-p1-sqlite,history_left,-1,816118
n4096-p1-sqlite,history_right,-1,283470
n4096-p1-sqlite,history_join,-1,3188689
n4096-p1-sqlite,history_anti,-1,1959420
n4096-p1-sqlite,receipts,-1,230612
n4096-p2-cfmd,seed,-1,88437060
n4096-p2-cfmd,join,0,4254887
n4096-p2-cfmd,anti,0,1675170
n4096-p2-cfmd,mixed,0,3229890
n4096-p2-cfmd,join,1,4019619
n4096-p2-cfmd,anti,1,1611035
n4096-p2-cfmd,mixed,1,1634269
n4096-p2-cfmd,join,2,3584726
n4096-p2-cfmd,anti,2,1766785
n4096-p2-cfmd,mixed,2,1419040
n4096-p2-cfmd,join,3,3581030
n4096-p2-cfmd,anti,3,1793394
n4096-p2-cfmd,mixed,3,1408745
n4096-p2-cfmd,join,4,3366032
n4096-p2-cfmd,anti,4,1631184
n4096-p2-cfmd,mixed,4,1347234
n4096-p2-cfmd,join,5,3656943
n4096-p2-cfmd,anti,5,1897208
n4096-p2-cfmd,mixed,5,1704814
n4096-p2-cfmd,join,6,4043625
n4096-p2-cfmd,anti,6,1658515
n4096-p2-cfmd,mixed,6,1963456
n4096-p2-cfmd,join,7,3602602
n4096-p2-cfmd,anti,7,1772504
n4096-p2-cfmd,mixed,7,1526640
n4096-p2-cfmd,reopen,-1,22041925
n4096-p2-cfmd,left,-1,572297
n4096-p2-cfmd,right,-1,219806
n4096-p2-cfmd,final_join,-1,3278462
n4096-p2-cfmd,final_anti,-1,1660057
n4096-p2-cfmd,history_admit,-1,150453
n4096-p2-cfmd,history_left,-1,724662
n4096-p2-cfmd,history_right,-1,299494
n4096-p2-cfmd,history_join,-1,3240156
n4096-p2-cfmd,history_anti,-1,1727257
n4096-p2-cfmd,receipts,-1,36975
n4096-p2-sqlite,seed,-1,62302422
n4096-p2-sqlite,join,0,4260355
n4096-p2-sqlite,anti,0,1724402
n4096-p2-sqlite,mixed,0,1508503
n4096-p2-sqlite,join,1,3602051
n4096-p2-sqlite,anti,1,1725974
n4096-p2-sqlite,mixed,1,1514522
n4096-p2-sqlite,join,2,3543204
n4096-p2-sqlite,anti,2,1544607
n4096-p2-sqlite,mixed,2,1295568
n4096-p2-sqlite,join,3,3485789
n4096-p2-sqlite,anti,3,1706085
n4096-p2-sqlite,mixed,3,3228895
n4096-p2-sqlite,join,4,3762799
n4096-p2-sqlite,anti,4,1557655
n4096-p2-sqlite,mixed,4,1420682
n4096-p2-sqlite,join,5,3277902
n4096-p2-sqlite,anti,5,1530765
n4096-p2-sqlite,mixed,5,1277731
n4096-p2-sqlite,join,6,3315116
n4096-p2-sqlite,anti,6,1546659
n4096-p2-sqlite,mixed,6,1179596
n4096-p2-sqlite,join,7,3236360
n4096-p2-sqlite,anti,7,1541422
n4096-p2-sqlite,mixed,7,1347114
n4096-p2-sqlite,reopen,-1,20716782
n4096-p2-sqlite,left,-1,592467
n4096-p2-sqlite,right,-1,227967
n4096-p2-sqlite,final_join,-1,3121170
n4096-p2-sqlite,final_anti,-1,1530546
n4096-p2-sqlite,history_admit,-1,111995
n4096-p2-sqlite,history_left,-1,704112
n4096-p2-sqlite,history_right,-1,255848
n4096-p2-sqlite,history_join,-1,3150062
n4096-p2-sqlite,history_anti,-1,1620238
n4096-p2-sqlite,receipts,-1,30005
n4096-p3-cfmd,seed,-1,60920829
n4096-p3-cfmd,join,0,6383868
n4096-p3-cfmd,anti,0,1705465
n4096-p3-cfmd,mixed,0,1647769
n4096-p3-cfmd,join,1,3719054
n4096-p3-cfmd,anti,1,1625046
n4096-p3-cfmd,mixed,1,1356728
n4096-p3-cfmd,join,2,3755498
n4096-p3-cfmd,anti,2,1562372
n4096-p3-cfmd,mixed,2,1335312
n4096-p3-cfmd,join,3,4012429
n4096-p3-cfmd,anti,3,1530806
n4096-p3-cfmd,mixed,3,1471794
n4096-p3-cfmd,join,4,3416326
n4096-p3-cfmd,anti,4,1565968
n4096-p3-cfmd,mixed,4,1587945
n4096-p3-cfmd,join,5,3539909
n4096-p3-cfmd,anti,5,1914874
n4096-p3-cfmd,mixed,5,1257161
n4096-p3-cfmd,join,6,3442595
n4096-p3-cfmd,anti,6,1568321
n4096-p3-cfmd,mixed,6,1355957
n4096-p3-cfmd,join,7,3682971
n4096-p3-cfmd,anti,7,1573719
n4096-p3-cfmd,mixed,7,1318712
n4096-p3-cfmd,reopen,-1,20929208
n4096-p3-cfmd,left,-1,585797
n4096-p3-cfmd,right,-1,220246
n4096-p3-cfmd,final_join,-1,3366422
n4096-p3-cfmd,final_anti,-1,1554231
n4096-p3-cfmd,history_admit,-1,110404
n4096-p3-cfmd,history_left,-1,695489
n4096-p3-cfmd,history_right,-1,271832
n4096-p3-cfmd,history_join,-1,3285943
n4096-p3-cfmd,history_anti,-1,1849847
n4096-p3-cfmd,receipts,-1,31957
n4096-p3-sqlite,seed,-1,66977792
n4096-p3-sqlite,join,0,4157153
n4096-p3-sqlite,anti,0,5174999
n4096-p3-sqlite,mixed,0,1489545
n4096-p3-sqlite,join,1,3405971
n4096-p3-sqlite,anti,1,1537475
n4096-p3-sqlite,mixed,1,1251101
n4096-p3-sqlite,join,2,3207918
n4096-p3-sqlite,anti,2,1541592
n4096-p3-sqlite,mixed,2,1231372
n4096-p3-sqlite,join,3,3275899
n4096-p3-sqlite,anti,3,1786004
n4096-p3-sqlite,mixed,3,1505519
n4096-p3-sqlite,join,4,3393353
n4096-p3-sqlite,anti,4,1549023
n4096-p3-sqlite,mixed,4,1155150
n4096-p3-sqlite,join,5,3306864
n4096-p3-sqlite,anti,5,1705885
n4096-p3-sqlite,mixed,5,1459725
n4096-p3-sqlite,join,6,3282919
n4096-p3-sqlite,anti,6,1565577
n4096-p3-sqlite,mixed,6,1404178
n4096-p3-sqlite,join,7,3245674
n4096-p3-sqlite,anti,7,1508934
n4096-p3-sqlite,mixed,7,1511432
n4096-p3-sqlite,reopen,-1,22880985
n4096-p3-sqlite,left,-1,590854
n4096-p3-sqlite,right,-1,209079
n4096-p3-sqlite,final_join,-1,2890879
n4096-p3-sqlite,final_anti,-1,6275039
n4096-p3-sqlite,history_admit,-1,120789
n4096-p3-sqlite,history_left,-1,694918
n4096-p3-sqlite,history_right,-1,260245
n4096-p3-sqlite,history_join,-1,3125676
n4096-p3-sqlite,history_anti,-1,1642051
n4096-p3-sqlite,receipts,-1,32869
```
### results/scalar
SHA256 54b61781fd3935dd7bcb13be231895b165afbab7a8df9d667d63bf0028727d07
```csv
n,pair,order,engine,op,cycle,ns,included
4096,0,AB,A,delete,0,1878873,0
4096,0,AB,A,delete,1,2059395,0
4096,0,AB,A,delete,2,4138770,1
4096,0,AB,A,delete,3,2695862,1
4096,0,AB,A,delete,4,1912404,1
4096,0,AB,A,delete,5,1800446,1
4096,0,AB,A,delete,6,1646274,1
4096,0,AB,A,delete,7,2303682,1
4096,0,AB,A,delta,33,55904,0
4096,0,AB,A,delta,34,28483,0
4096,0,AB,A,delta,35,40661,0
4096,0,AB,A,delta,36,27902,0
4096,0,AB,A,delta,37,30977,0
4096,0,AB,A,delta,38,29755,0
4096,0,AB,A,delta,39,32379,0
4096,0,AB,A,delta,40,26680,0
4096,0,AB,A,delta,41,37907,0
4096,0,AB,A,delta,42,30105,0
4096,0,AB,A,delta,43,32329,0
4096,0,AB,A,delta,44,35573,0
4096,0,AB,A,delta,45,44417,1
4096,0,AB,A,delta,46,29795,1
4096,0,AB,A,delta,47,39990,1
4096,0,AB,A,delta,48,30195,1
4096,0,AB,A,delta,49,33300,1
4096,0,AB,A,delta,50,39179,1
4096,0,AB,A,delta,51,38257,1
4096,0,AB,A,delta,52,26019,1
4096,0,AB,A,delta,53,35964,1
4096,0,AB,A,delta,54,28002,1
4096,0,AB,A,delta,55,27501,1
4096,0,AB,A,delta,56,28203,1
4096,0,AB,A,delta,57,45839,1
4096,0,AB,A,delta,58,29384,1
4096,0,AB,A,delta,59,43966,1
4096,0,AB,A,delta,60,34702,1
4096,0,AB,A,delta,61,55694,1
4096,0,AB,A,delta,62,29104,1
4096,0,AB,A,delta,63,29154,1
4096,0,AB,A,delta,64,26000,1
4096,0,AB,A,delta,65,35624,1
4096,0,AB,A,delta,66,26129,1
4096,0,AB,A,delta,67,26730,1
4096,0,AB,A,delta,68,27101,1
4096,0,AB,A,delta,69,27511,1
4096,0,AB,A,delta,70,24536,1
4096,0,AB,A,delta,71,63375,1
4096,0,AB,A,delta,72,25839,1
4096,0,AB,A,delta,73,26931,1
4096,0,AB,A,delta,74,27411,1
4096,0,AB,A,delta,75,54592,1
4096,0,AB,A,delta,76,42334,1
4096,0,AB,A,delta,77,34021,1
4096,0,AB,A,delta,78,33360,1
4096,0,AB,A,delta,79,29384,1
4096,0,AB,A,delta,80,35944,1
4096,0,AB,A,filter,0,406240,0
4096,0,AB,A,filter,1,492640,0
4096,0,AB,A,filter,2,434453,1
4096,0,AB,A,filter,3,552471,1
4096,0,AB,A,filter,4,429685,1
4096,0,AB,A,filter,5,416796,1
4096,0,AB,A,filter,6,397537,1
4096,0,AB,A,filter,7,431969,1
4096,0,AB,A,history,0,976568,1
4096,0,AB,A,history_point,0,410717,1
4096,0,AB,A,insert,0,5502339,0
4096,0,AB,A,insert,1,2151383,0
4096,0,AB,A,insert,2,6715652,1
4096,0,AB,A,insert,3,2005544,1
4096,0,AB,A,insert,4,1956280,1
4096,0,AB,A,insert,5,2158113,1
4096,0,AB,A,insert,6,1794757,1
4096,0,AB,A,insert,7,2394398,1
4096,0,AB,A,inverse,0,2191673,0
4096,0,AB,A,inverse,1,2783128,0
4096,0,AB,A,inverse,2,2403342,1
4096,0,AB,A,inverse,3,1813155,1
4096,0,AB,A,inverse,4,2106015,1
4096,0,AB,A,inverse,5,1895529,1
4096,0,AB,A,inverse,6,1821808,1
4096,0,AB,A,inverse,7,4010507,1
4096,0,AB,A,mixed,0,2416882,0
4096,0,AB,A,mixed,1,2525145,0
4096,0,AB,A,mixed,2,2726698,1
4096,0,AB,A,mixed,3,2068919,1
4096,0,AB,A,mixed,4,1984242,1
4096,0,AB,A,mixed,5,2570293,1
4096,0,AB,A,mixed,6,2024823,1
4096,0,AB,A,mixed,7,2129751,1
4096,0,AB,A,point,0,35142,0
4096,0,AB,A,point,1,21993,0
4096,0,AB,A,point,2,35263,1
4096,0,AB,A,point,3,47892,1
4096,0,AB,A,point,4,31567,1
4096,0,AB,A,point,5,28402,1
4096,0,AB,A,point,6,27291,1
4096,0,AB,A,point,7,24757,1
4096,0,AB,A,redo,0,2183381,0
4096,0,AB,A,redo,1,4348680,0
4096,0,AB,A,redo,2,2050051,1
4096,0,AB,A,redo,3,1961919,1
4096,0,AB,A,redo,4,1703921,1
4096,0,AB,A,redo,5,2225675,1
4096,0,AB,A,redo,6,2118975,1
4096,0,AB,A,redo,7,2195279,1
4096,0,AB,A,reopen,0,34370903,1
4096,0,AB,A,retry,0,30345,0
4096,0,AB,A,retry,1,27942,0
4096,0,AB,A,retry,2,29614,1
4096,0,AB,A,retry,3,27071,1
4096,0,AB,A,retry,4,33420,1
4096,0,AB,A,retry,5,27531,1
4096,0,AB,A,retry,6,23596,1
4096,0,AB,A,retry,7,25668,1
4096,0,AB,A,seed,0,251682770,1
4096,0,AB,A,top,0,311418,0
4096,0,AB,A,top,1,311338,0
4096,0,AB,A,top,2,459901,1
4096,0,AB,A,top,3,403676,1
4096,0,AB,A,top,4,295814,1
4096,0,AB,A,top,5,296626,1
4096,0,AB,A,top,6,296716,1
4096,0,AB,A,top,7,299359,1
4096,0,AB,A,update,0,2599267,0
4096,0,AB,A,update,1,2097422,0
4096,0,AB,A,update,2,2291965,1
4096,0,AB,A,update,3,1732794,1
4096,0,AB,A,update,4,2097782,1
4096,0,AB,A,update,5,2010171,1
4096,0,AB,A,update,6,1504601,1
4096,0,AB,A,update,7,1895739,1
4096,0,AB,A,watch_init,0,2150953,1
4096,0,AB,B,delete,0,1017008,0
4096,0,AB,B,delete,1,990469,0
4096,0,AB,B,delete,2,1285743,1
4096,0,AB,B,delete,3,1067600,1
4096,0,AB,B,delete,4,763753,1
4096,0,AB,B,delete,5,626141,1
4096,0,AB,B,delete,6,1544221,1
4096,0,AB,B,delete,7,624419,1
4096,0,AB,B,delta,33,29775,0
4096,0,AB,B,delta,34,15954,0
4096,0,AB,B,delta,35,27481,0
4096,0,AB,B,delta,36,25839,0
4096,0,AB,B,delta,37,26420,0
4096,0,AB,B,delta,38,25639,0
4096,0,AB,B,delta,39,26901,0
4096,0,AB,B,delta,40,15974,0
4096,0,AB,B,delta,41,29284,0
4096,0,AB,B,delta,42,24998,0
4096,0,AB,B,delta,43,32318,0
4096,0,AB,B,delta,44,26810,0
4096,0,AB,B,delta,45,30105,1
4096,0,AB,B,delta,46,15463,1
4096,0,AB,B,delta,47,26079,1
4096,0,AB,B,delta,48,25769,1
4096,0,AB,B,delta,49,23996,1
4096,0,AB,B,delta,50,23145,1
4096,0,AB,B,delta,51,23815,1
4096,0,AB,B,delta,52,14252,1
4096,0,AB,B,delta,53,26790,1
4096,0,AB,B,delta,54,27922,1
4096,0,AB,B,delta,55,26680,1
4096,0,AB,B,delta,56,24848,1
4096,0,AB,B,delta,57,24798,1
4096,0,AB,B,delta,58,14612,1
4096,0,AB,B,delta,59,28333,1
4096,0,AB,B,delta,60,25628,1
4096,0,AB,B,delta,61,22103,1
4096,0,AB,B,delta,62,24456,1
4096,0,AB,B,delta,63,25399,1
4096,0,AB,B,delta,64,13941,1
4096,0,AB,B,delta,65,22845,1
4096,0,AB,B,delta,66,23225,1
4096,0,AB,B,delta,67,26630,1
4096,0,AB,B,delta,68,65849,1
4096,0,AB,B,delta,69,25529,1
4096,0,AB,B,delta,70,16334,1
4096,0,AB,B,delta,71,27832,1
4096,0,AB,B,delta,72,26911,1
4096,0,AB,B,delta,73,25108,1
4096,0,AB,B,delta,74,25558,1
4096,0,AB,B,delta,75,26770,1
4096,0,AB,B,delta,76,14332,1
4096,0,AB,B,delta,77,26661,1
4096,0,AB,B,delta,78,26660,1
4096,0,AB,B,delta,79,26340,1
4096,0,AB,B,delta,80,25679,1
4096,0,AB,B,filter,0,181242,0
4096,0,AB,B,filter,1,136585,0
4096,0,AB,B,filter,2,136075,1
4096,0,AB,B,filter,3,136405,1
4096,0,AB,B,filter,4,156535,1
4096,0,AB,B,filter,5,135444,1
4096,0,AB,B,filter,6,150586,1
4096,0,AB,B,filter,7,135173,1
4096,0,AB,B,history,0,881906,1
4096,0,AB,B,history_point,0,14352,1
4096,0,AB,B,insert,0,1823235,0
4096,0,AB,B,insert,1,1163769,0
4096,0,AB,B,insert,2,1169858,1
4096,0,AB,B,insert,3,1044399,1
4096,0,AB,B,insert,4,963788,1
4096,0,AB,B,insert,5,749236,1
4096,0,AB,B,insert,6,941736,1
4096,0,AB,B,insert,7,716497,1
4096,0,AB,B,inverse,0,1079082,0
4096,0,AB,B,inverse,1,1231330,0
4096,0,AB,B,inverse,2,1050980,1
4096,0,AB,B,inverse,3,1052086,1
4096,0,AB,B,inverse,4,723006,1
4096,0,AB,B,inverse,5,728540,1
4096,0,AB,B,inverse,6,869036,1
4096,0,AB,B,inverse,7,633392,1
4096,0,AB,B,mixed,0,1518522,0
4096,0,AB,B,mixed,1,1219583,0
4096,0,AB,B,mixed,2,1322918,1
4096,0,AB,B,mixed,3,1309298,1
4096,0,AB,B,mixed,4,1011034,1
4096,0,AB,B,mixed,5,731820,1
4096,0,AB,B,mixed,6,720423,1
4096,0,AB,B,mixed,7,697368,1
4096,0,AB,B,point,0,14662,0
4096,0,AB,B,point,1,5778,0
4096,0,AB,B,point,2,5388,1
4096,0,AB,B,point,3,5529,1
4096,0,AB,B,point,4,5459,1
4096,0,AB,B,point,5,5639,1
4096,0,AB,B,point,6,6080,1
4096,0,AB,B,point,7,5508,1
4096,0,AB,B,redo,0,976247,0
4096,0,AB,B,redo,1,1795979,0
4096,0,AB,B,redo,2,974735,1
4096,0,AB,B,redo,3,1159132,1
4096,0,AB,B,redo,4,743728,1
4096,0,AB,B,redo,5,688585,1
4096,0,AB,B,redo,6,768956,1
4096,0,AB,B,redo,7,629305,1
4096,0,AB,B,reopen,0,1209407,1
4096,0,AB,B,retry,0,19289,0
4096,0,AB,B,retry,1,19829,0
4096,0,AB,B,retry,2,18047,1
4096,0,AB,B,retry,3,19780,1
4096,0,AB,B,retry,4,17407,1
4096,0,AB,B,retry,5,18227,1
4096,0,AB,B,retry,6,19689,1
4096,0,AB,B,retry,7,17026,1
4096,0,AB,B,seed,0,59900774,1
4096,0,AB,B,top,0,347762,0
4096,0,AB,B,top,1,363225,0
4096,0,AB,B,top,2,397848,1
4096,0,AB,B,top,3,327483,1
4096,0,AB,B,top,4,346871,1
4096,0,AB,B,top,5,349896,1
4096,0,AB,B,top,6,329735,1
4096,0,AB,B,top,7,366992,1
4096,0,AB,B,update,0,1112311,0
4096,0,AB,B,update,1,1147930,0
4096,0,AB,B,update,2,1158511,1
4096,0,AB,B,update,3,952552,1
4096,0,AB,B,update,4,722446,1
4096,0,AB,B,update,5,640172,1
4096,0,AB,B,update,6,2070011,1
4096,0,AB,B,update,7,660352,1
4096,0,AB,B,watch_init,0,497528,1
4096,1,BA,B,delete,0,590097,0
4096,1,BA,B,delete,1,659431,0
4096,1,BA,B,delete,2,688605,1
4096,1,BA,B,delete,3,724509,1
4096,1,BA,B,delete,4,689616,1
4096,1,BA,B,delete,5,856637,1
4096,1,BA,B,delete,6,762556,1
4096,1,BA,B,delete,7,671049,1
4096,1,BA,B,delta,33,26560,0
4096,1,BA,B,delta,34,14331,0
4096,1,BA,B,delta,35,40501,0
4096,1,BA,B,delta,36,22534,0
4096,1,BA,B,delta,37,22885,0
4096,1,BA,B,delta,38,28583,0
4096,1,BA,B,delta,39,25368,0
4096,1,BA,B,delta,40,14492,0
4096,1,BA,B,delta,41,26430,0
4096,1,BA,B,delta,42,24897,0
4096,1,BA,B,delta,43,25158,0
4096,1,BA,B,delta,44,23666,0
4096,1,BA,B,delta,45,26510,1
4096,1,BA,B,delta,46,15073,1
4096,1,BA,B,delta,47,39900,1
4096,1,BA,B,delta,48,23605,1
4096,1,BA,B,delta,49,23625,1
4096,1,BA,B,delta,50,24817,1
4096,1,BA,B,delta,51,24056,1
4096,1,BA,B,delta,52,13740,1
4096,1,BA,B,delta,53,25008,1
4096,1,BA,B,delta,54,27711,1
4096,1,BA,B,delta,55,23074,1
4096,1,BA,B,delta,56,22744,1
4096,1,BA,B,delta,57,25559,1
4096,1,BA,B,delta,58,13531,1
4096,1,BA,B,delta,59,24527,1
4096,1,BA,B,delta,60,24196,1
4096,1,BA,B,delta,61,47191,1
4096,1,BA,B,delta,62,22123,1
4096,1,BA,B,delta,63,26520,1
4096,1,BA,B,delta,64,13570,1
4096,1,BA,B,delta,65,23716,1
4096,1,BA,B,delta,66,23225,1
4096,1,BA,B,delta,67,25238,1
4096,1,BA,B,delta,68,24146,1
4096,1,BA,B,delta,69,25178,1
4096,1,BA,B,delta,70,13591,1
4096,1,BA,B,delta,71,26620,1
4096,1,BA,B,delta,72,24727,1
4096,1,BA,B,delta,73,23255,1
4096,1,BA,B,delta,74,22494,1
4096,1,BA,B,delta,75,23465,1
4096,1,BA,B,delta,76,13220,1
4096,1,BA,B,delta,77,24397,1
4096,1,BA,B,delta,78,39760,1
4096,1,BA,B,delta,79,22364,1
4096,1,BA,B,delta,80,26019,1
4096,1,BA,B,filter,0,137807,0
4096,1,BA,B,filter,1,136606,0
4096,1,BA,B,filter,2,140051,1
4096,1,BA,B,filter,3,157948,1
4096,1,BA,B,filter,4,157276,1
4096,1,BA,B,filter,5,138829,1
4096,1,BA,B,filter,6,138438,1
4096,1,BA,B,filter,7,138879,1
4096,1,BA,B,history,0,783548,1
4096,1,BA,B,history_point,0,13350,1
4096,1,BA,B,insert,0,697078,0
4096,1,BA,B,insert,1,843367,0
4096,1,BA,B,insert,2,717818,1
4096,1,BA,B,insert,3,684859,1
4096,1,BA,B,insert,4,730408,1
4096,1,BA,B,insert,5,731379,1
4096,1,BA,B,insert,6,681985,1
4096,1,BA,B,insert,7,685690,1
4096,1,BA,B,inverse,0,728004,0
4096,1,BA,B,inverse,1,674394,0
4096,1,BA,B,inverse,2,689285,1
4096,1,BA,B,inverse,3,700232,1
4096,1,BA,B,inverse,4,610027,1
4096,1,BA,B,inverse,5,896718,1
4096,1,BA,B,inverse,6,649226,1
4096,1,BA,B,inverse,7,687904,1
4096,1,BA,B,mixed,0,605781,0
4096,1,BA,B,mixed,1,725811,0
4096,1,BA,B,mixed,2,629917,1
4096,1,BA,B,mixed,3,652721,1
4096,1,BA,B,mixed,4,683317,1
4096,1,BA,B,mixed,5,814915,1
4096,1,BA,B,mixed,6,802135,1
4096,1,BA,B,mixed,7,720572,1
4096,1,BA,B,point,0,9985,0
4096,1,BA,B,point,1,6500,0
4096,1,BA,B,point,2,4838,1
4096,1,BA,B,point,3,5038,1
4096,1,BA,B,point,4,4797,1
4096,1,BA,B,point,5,4667,1
4096,1,BA,B,point,6,5068,1
4096,1,BA,B,point,7,5509,1
4096,1,BA,B,redo,0,658039,0
4096,1,BA,B,redo,1,720333,0
4096,1,BA,B,redo,2,737919,1
4096,1,BA,B,redo,3,587533,1
4096,1,BA,B,redo,4,723497,1
4096,1,BA,B,redo,5,844840,1
4096,1,BA,B,redo,6,650137,1
4096,1,BA,B,redo,7,703468,1
4096,1,BA,B,reopen,0,1084489,1
4096,1,BA,B,retry,0,17466,0
4096,1,BA,B,retry,1,16745,0
4096,1,BA,B,retry,2,18418,1
4096,1,BA,B,retry,3,17486,1
4096,1,BA,B,retry,4,17416,1
4096,1,BA,B,retry,5,16524,1
4096,1,BA,B,retry,6,17566,1
4096,1,BA,B,retry,7,16946,1
4096,1,BA,B,seed,0,45588555,1
4096,1,BA,B,top,0,341984,0
4096,1,BA,B,top,1,345209,0
4096,1,BA,B,top,2,325059,1
4096,1,BA,B,top,3,328104,1
4096,1,BA,B,top,4,327963,1
4096,1,BA,B,top,5,542606,1
4096,1,BA,B,top,6,346931,1
4096,1,BA,B,top,7,348764,1
4096,1,BA,B,update,0,733192,0
4096,1,BA,B,update,1,848956,0
4096,1,BA,B,update,2,810237,1
4096,1,BA,B,update,3,669827,1
4096,1,BA,B,update,4,712400,1
4096,1,BA,B,update,5,652110,1
4096,1,BA,B,update,6,809166,1
4096,1,BA,B,update,7,653703,1
4096,1,BA,B,watch_init,0,417187,1
4096,1,BA,A,delete,0,1103588,0
4096,1,BA,A,delete,1,1215797,0
4096,1,BA,A,delete,2,1265171,1
4096,1,BA,A,delete,3,1491020,1
4096,1,BA,A,delete,4,1249769,1
4096,1,BA,A,delete,5,1306483,1
4096,1,BA,A,delete,6,1414055,1
4096,1,BA,A,delete,7,1289973,1
4096,1,BA,A,delta,33,43215,0
4096,1,BA,A,delta,34,26210,0
4096,1,BA,A,delta,35,35293,0
4096,1,BA,A,delta,36,28293,0
4096,1,BA,A,delta,37,27922,0
4096,1,BA,A,delta,38,27521,0
4096,1,BA,A,delta,39,30335,0
4096,1,BA,A,delta,40,26110,0
4096,1,BA,A,delta,41,34772,0
4096,1,BA,A,delta,42,26981,0
4096,1,BA,A,delta,43,26520,0
4096,1,BA,A,delta,44,27762,0
4096,1,BA,A,delta,45,26610,1
4096,1,BA,A,delta,46,95254,1
4096,1,BA,A,delta,47,35583,1
4096,1,BA,A,delta,48,28222,1
4096,1,BA,A,delta,49,27862,1
4096,1,BA,A,delta,50,26690,1
4096,1,BA,A,delta,51,27452,1
4096,1,BA,A,delta,52,24587,1
4096,1,BA,A,delta,53,64297,1
4096,1,BA,A,delta,54,26941,1
4096,1,BA,A,delta,55,27762,1
4096,1,BA,A,delta,56,27170,1
4096,1,BA,A,delta,57,27852,1
4096,1,BA,A,delta,58,23836,1
4096,1,BA,A,delta,59,33661,1
4096,1,BA,A,delta,60,26069,1
4096,1,BA,A,delta,61,26580,1
4096,1,BA,A,delta,62,27631,1
4096,1,BA,A,delta,63,26690,1
4096,1,BA,A,delta,64,23085,1
4096,1,BA,A,delta,65,40200,1
4096,1,BA,A,delta,66,29475,1
4096,1,BA,A,delta,67,26970,1
4096,1,BA,A,delta,68,26360,1
4096,1,BA,A,delta,69,25528,1
4096,1,BA,A,delta,70,29695,1
4096,1,BA,A,delta,71,59509,1
4096,1,BA,A,delta,72,29875,1
4096,1,BA,A,delta,73,30476,1
4096,1,BA,A,delta,74,27852,1
4096,1,BA,A,delta,75,42524,1
4096,1,BA,A,delta,76,24647,1
4096,1,BA,A,delta,77,34031,1
4096,1,BA,A,delta,78,26630,1
4096,1,BA,A,delta,79,26330,1
4096,1,BA,A,delta,80,27771,1
4096,1,BA,A,filter,0,368433,0
4096,1,BA,A,filter,1,368614,0
4096,1,BA,A,filter,2,394052,1
4096,1,BA,A,filter,3,359080,1
4096,1,BA,A,filter,4,409475,1
4096,1,BA,A,filter,5,353402,1
4096,1,BA,A,filter,6,372440,1
4096,1,BA,A,filter,7,405419,1
4096,1,BA,A,history,0,838580,1
4096,1,BA,A,history_point,0,264517,1
4096,1,BA,A,insert,0,1478092,0
4096,1,BA,A,insert,1,1955809,0
4096,1,BA,A,insert,2,1387555,1
4096,1,BA,A,insert,3,1540385,1
4096,1,BA,A,insert,4,1427675,1
4096,1,BA,A,insert,5,1254396,1
4096,1,BA,A,insert,6,1130870,1
4096,1,BA,A,insert,7,1528286,1
4096,1,BA,A,inverse,0,1310089,0
4096,1,BA,A,inverse,1,1497871,0
4096,1,BA,A,inverse,2,1387996,1
4096,1,BA,A,inverse,3,1745653,1
4096,1,BA,A,inverse,4,1459743,1
4096,1,BA,A,inverse,5,1306578,1
4096,1,BA,A,inverse,6,1940751,1
4096,1,BA,A,inverse,7,1174866,1
4096,1,BA,A,mixed,0,1354846,0
4096,1,BA,A,mixed,1,1415417,0
4096,1,BA,A,mixed,2,1527285,1
4096,1,BA,A,mixed,3,1328267,1
4096,1,BA,A,mixed,4,1295827,1
4096,1,BA,A,mixed,5,1568512,1
4096,1,BA,A,mixed,6,1394285,1
4096,1,BA,A,mixed,7,1637400,1
4096,1,BA,A,point,0,25939,0
4096,1,BA,A,point,1,26630,0
4096,1,BA,A,point,2,22093,1
4096,1,BA,A,point,3,25959,1
4096,1,BA,A,point,4,24006,1
4096,1,BA,A,point,5,28012,1
4096,1,BA,A,point,6,27061,1
4096,1,BA,A,point,7,24476,1
4096,1,BA,A,redo,0,1430149,0
4096,1,BA,A,redo,1,1368166,0
4096,1,BA,A,redo,2,1384260,1
4096,1,BA,A,redo,3,1349157,1
4096,1,BA,A,redo,4,1210640,1
4096,1,BA,A,redo,5,1246494,1
4096,1,BA,A,redo,6,1335346,1
4096,1,BA,A,redo,7,1420004,1
4096,1,BA,A,reopen,0,32463867,1
4096,1,BA,A,retry,0,27031,0
4096,1,BA,A,retry,1,83696,0
4096,1,BA,A,retry,2,101031,1
4096,1,BA,A,retry,3,25568,1
4096,1,BA,A,retry,4,25749,1
4096,1,BA,A,retry,5,24497,1
4096,1,BA,A,retry,6,29324,1
4096,1,BA,A,retry,7,26260,1
4096,1,BA,A,seed,0,212878270,1
4096,1,BA,A,top,0,295594,0
4096,1,BA,A,top,1,352910,0
4096,1,BA,A,top,2,295073,1
4096,1,BA,A,top,3,296005,1
4096,1,BA,A,top,4,302325,1
4096,1,BA,A,top,5,292870,1
4096,1,BA,A,top,6,292459,1
4096,1,BA,A,top,7,296726,1
4096,1,BA,A,update,0,1292382,0
4096,1,BA,A,update,1,1706244,0
4096,1,BA,A,update,2,1461256,1
4096,1,BA,A,update,3,1587356,1
4096,1,BA,A,update,4,1315417,1
4096,1,BA,A,update,5,1234966,1
4096,1,BA,A,update,6,1383564,1
4096,1,BA,A,update,7,1309137,1
4096,1,BA,A,watch_init,0,2221378,1
4096,2,AB,A,delete,0,1395938,0
4096,2,AB,A,delete,1,1263929,0
4096,2,AB,A,delete,2,1081345,1
4096,2,AB,A,delete,3,1219824,1
4096,2,AB,A,delete,4,1490690,1
4096,2,AB,A,delete,5,1104830,1
4096,2,AB,A,delete,6,1298636,1
4096,2,AB,A,delete,7,1371391,1
4096,2,AB,A,delta,33,68984,0
4096,2,AB,A,delta,34,23986,0
4096,2,AB,A,delta,35,35273,0
4096,2,AB,A,delta,36,27432,0
4096,2,AB,A,delta,37,57857,0
4096,2,AB,A,delta,38,29183,0
4096,2,AB,A,delta,39,27091,0
4096,2,AB,A,delta,40,24177,0
4096,2,AB,A,delta,41,36865,0
4096,2,AB,A,delta,42,26249,0
4096,2,AB,A,delta,43,26340,0
4096,2,AB,A,delta,44,26750,0
4096,2,AB,A,delta,45,26860,1
4096,2,AB,A,delta,46,24777,1
4096,2,AB,A,delta,47,34602,1
4096,2,AB,A,delta,48,26710,1
4096,2,AB,A,delta,49,26039,1
4096,2,AB,A,delta,50,41392,1
4096,2,AB,A,delta,51,26880,1
4096,2,AB,A,delta,52,24727,1
4096,2,AB,A,delta,53,34783,1
4096,2,AB,A,delta,54,25308,1
4096,2,AB,A,delta,55,25819,1
4096,2,AB,A,delta,56,25038,1
4096,2,AB,A,delta,57,26841,1
4096,2,AB,A,delta,58,24077,1
4096,2,AB,A,delta,59,95694,1
4096,2,AB,A,delta,60,37786,1
4096,2,AB,A,delta,61,31508,1
4096,2,AB,A,delta,62,28483,1
4096,2,AB,A,delta,63,28012,1
4096,2,AB,A,delta,64,24747,1
4096,2,AB,A,delta,65,34602,1
4096,2,AB,A,delta,66,25148,1
4096,2,AB,A,delta,67,26059,1
4096,2,AB,A,delta,68,28943,1
4096,2,AB,A,delta,69,28272,1
4096,2,AB,A,delta,70,38648,1
4096,2,AB,A,delta,71,41011,1
4096,2,AB,A,delta,72,28743,1
4096,2,AB,A,delta,73,27582,1
4096,2,AB,A,delta,74,27131,1
4096,2,AB,A,delta,75,55604,1
4096,2,AB,A,delta,76,25078,1
4096,2,AB,A,delta,77,47982,1
4096,2,AB,A,delta,78,26039,1
4096,2,AB,A,delta,79,26210,1
4096,2,AB,A,delta,80,26010,1
4096,2,AB,A,filter,0,364508,0
4096,2,AB,A,filter,1,447712,0
4096,2,AB,A,filter,2,359560,1
4096,2,AB,A,filter,3,355354,1
4096,2,AB,A,filter,4,350557,1
4096,2,AB,A,filter,5,465159,1
4096,2,AB,A,filter,6,385739,1
4096,2,AB,A,filter,7,413592,1
4096,2,AB,A,history,0,783498,1
4096,2,AB,A,history_point,0,323606,1
4096,2,AB,A,insert,0,1729299,0
4096,2,AB,A,insert,1,1251291,0
4096,2,AB,A,insert,2,1471331,1
4096,2,AB,A,insert,3,1286013,1
4096,2,AB,A,insert,4,1389448,1
4096,2,AB,A,insert,5,1313344,1
4096,2,AB,A,insert,6,1405061,1
4096,2,AB,A,insert,7,1353043,1
4096,2,AB,A,inverse,0,1408096,0
4096,2,AB,A,inverse,1,1143889,0
4096,2,AB,A,inverse,2,1200765,1
4096,2,AB,A,inverse,3,1329377,1
4096,2,AB,A,inverse,4,1567896,1
4096,2,AB,A,inverse,5,1174996,1
4096,2,AB,A,inverse,6,1559163,1
4096,2,AB,A,inverse,7,1408076,1
4096,2,AB,A,mixed,0,1468406,0
4096,2,AB,A,mixed,1,1483940,0
4096,2,AB,A,mixed,2,1778312,1
4096,2,AB,A,mixed,3,1189257,1
4096,2,AB,A,mixed,4,2222390,1
4096,2,AB,A,mixed,5,1333314,1
4096,2,AB,A,mixed,6,1750230,1
4096,2,AB,A,mixed,7,1347375,1
4096,2,AB,A,point,0,24718,0
4096,2,AB,A,point,1,30796,0
4096,2,AB,A,point,2,66791,1
4096,2,AB,A,point,3,16365,1
4096,2,AB,A,point,4,28303,1
4096,2,AB,A,point,5,24707,1
4096,2,AB,A,point,6,27881,1
4096,2,AB,A,point,7,31428,1
4096,2,AB,A,redo,0,1658873,0
4096,2,AB,A,redo,1,1372062,0
4096,2,AB,A,redo,2,1215117,1
4096,2,AB,A,redo,3,1225011,1
4096,2,AB,A,redo,4,1785904,1
4096,2,AB,A,redo,5,1514561,1
4096,2,AB,A,redo,6,1370009,1
4096,2,AB,A,redo,7,1367445,1
4096,2,AB,A,reopen,0,34484603,1
4096,2,AB,A,retry,0,25609,0
4096,2,AB,A,retry,1,24247,0
4096,2,AB,A,retry,2,25058,1
4096,2,AB,A,retry,3,24266,1
4096,2,AB,A,retry,4,24156,1
4096,2,AB,A,retry,5,24427,1
4096,2,AB,A,retry,6,58719,1
4096,2,AB,A,retry,7,24927,1
4096,2,AB,A,seed,0,200012896,1
4096,2,AB,A,top,0,319280,0
4096,2,AB,A,top,1,306351,0
4096,2,AB,A,top,2,294212,1
4096,2,AB,A,top,3,291968,1
4096,2,AB,A,top,4,293972,1
4096,2,AB,A,top,5,316465,1
4096,2,AB,A,top,6,342294,1
4096,2,AB,A,top,7,295294,1
4096,2,AB,A,update,0,1472052,0
4096,2,AB,A,update,1,1458371,0
4096,2,AB,A,update,2,1127223,1
4096,2,AB,A,update,3,1210660,1
4096,2,AB,A,update,4,1228887,1
4096,2,AB,A,update,5,1183428,1
4096,2,AB,A,update,6,1533945,1
4096,2,AB,A,update,7,1364671,1
4096,2,AB,A,watch_init,0,2152274,1
4096,2,AB,B,delete,0,765871,0
4096,2,AB,B,delete,1,731469,0
4096,2,AB,B,delete,2,770057,1
4096,2,AB,B,delete,3,635816,1
4096,2,AB,B,delete,4,701785,1
4096,2,AB,B,delete,5,634403,1
4096,2,AB,B,delete,6,713372,1
4096,2,AB,B,delete,7,759912,1
4096,2,AB,B,delta,33,43405,0
4096,2,AB,B,delta,34,15013,0
4096,2,AB,B,delta,35,26019,0
4096,2,AB,B,delta,36,23275,0
4096,2,AB,B,delta,37,22764,0
4096,2,AB,B,delta,38,20991,0
4096,2,AB,B,delta,39,23675,0
4096,2,AB,B,delta,40,12929,0
4096,2,AB,B,delta,41,23696,0
4096,2,AB,B,delta,42,22053,0
4096,2,AB,B,delta,43,21242,0
4096,2,AB,B,delta,44,22714,0
4096,2,AB,B,delta,45,22644,1
4096,2,AB,B,delta,46,13811,1
4096,2,AB,B,delta,47,27170,1
4096,2,AB,B,delta,48,23045,1
4096,2,AB,B,delta,49,27461,1
4096,2,AB,B,delta,50,24456,1
4096,2,AB,B,delta,51,26069,1
4096,2,AB,B,delta,52,13300,1
4096,2,AB,B,delta,53,24116,1
4096,2,AB,B,delta,54,23325,1
4096,2,AB,B,delta,55,22414,1
4096,2,AB,B,delta,56,21583,1
4096,2,AB,B,delta,57,23715,1
4096,2,AB,B,delta,58,28002,1
4096,2,AB,B,delta,59,22834,1
4096,2,AB,B,delta,60,22254,1
4096,2,AB,B,delta,61,23225,1
4096,2,AB,B,delta,62,21372,1
4096,2,AB,B,delta,63,25037,1
4096,2,AB,B,delta,64,51908,1
4096,2,AB,B,delta,65,24217,1
4096,2,AB,B,delta,66,22293,1
4096,2,AB,B,delta,67,22203,1
4096,2,AB,B,delta,68,21823,1
4096,2,AB,B,delta,69,24246,1
4096,2,AB,B,delta,70,13480,1
4096,2,AB,B,delta,71,24777,1
4096,2,AB,B,delta,72,22614,1
4096,2,AB,B,delta,73,23396,1
4096,2,AB,B,delta,74,23526,1
4096,2,AB,B,delta,75,38528,1
4096,2,AB,B,delta,76,12920,1
4096,2,AB,B,delta,77,25117,1
4096,2,AB,B,delta,78,23205,1
4096,2,AB,B,delta,79,21763,1
4096,2,AB,B,delta,80,21943,1
4096,2,AB,B,filter,0,138398,0
4096,2,AB,B,filter,1,136846,0
4096,2,AB,B,filter,2,135193,1
4096,2,AB,B,filter,3,153080,1
4096,2,AB,B,filter,4,161673,1
4096,2,AB,B,filter,5,157627,1
4096,2,AB,B,filter,6,139489,1
4096,2,AB,B,filter,7,136195,1
4096,2,AB,B,history,0,805801,1
4096,2,AB,B,history_point,0,13901,1
4096,2,AB,B,insert,0,682040,0
4096,2,AB,B,insert,1,698209,0
4096,2,AB,B,insert,2,683087,1
4096,2,AB,B,insert,3,806697,1
4096,2,AB,B,insert,4,822366,1
4096,2,AB,B,insert,5,772721,1
4096,2,AB,B,insert,6,693221,1
4096,2,AB,B,insert,7,708134,1
4096,2,AB,B,inverse,0,731780,0
4096,2,AB,B,inverse,1,674654,0
4096,2,AB,B,inverse,2,781629,1
4096,2,AB,B,inverse,3,689166,1
4096,2,AB,B,inverse,4,721835,1
4096,2,AB,B,inverse,5,627984,1
4096,2,AB,B,inverse,6,692511,1
4096,2,AB,B,inverse,7,637418,1
4096,2,AB,B,mixed,0,782786,0
4096,2,AB,B,mixed,1,706322,0
4096,2,AB,B,mixed,2,749346,1
4096,2,AB,B,mixed,3,667734,1
4096,2,AB,B,mixed,4,746001,1
4096,2,AB,B,mixed,5,699161,1
4096,2,AB,B,mixed,6,687323,1
4096,2,AB,B,mixed,7,677278,1
4096,2,AB,B,point,0,9465,0
4096,2,AB,B,point,1,5008,0
4096,2,AB,B,point,2,4867,1
4096,2,AB,B,point,3,5608,1
4096,2,AB,B,point,4,4797,1
4096,2,AB,B,point,5,4366,1
4096,2,AB,B,point,6,4777,1
4096,2,AB,B,point,7,4878,1
4096,2,AB,B,redo,0,765019,0
4096,2,AB,B,redo,1,641254,0
4096,2,AB,B,redo,2,738520,1
4096,2,AB,B,redo,3,650037,1
4096,2,AB,B,redo,4,627373,1
4096,2,AB,B,redo,5,658279,1
4096,2,AB,B,redo,6,734454,1
4096,2,AB,B,redo,7,680342,1
4096,2,AB,B,reopen,0,1055796,1
4096,2,AB,B,retry,0,28473,0
4096,2,AB,B,retry,1,15994,0
4096,2,AB,B,retry,2,29404,1
4096,2,AB,B,retry,3,15774,1
4096,2,AB,B,retry,4,16204,1
4096,2,AB,B,retry,5,21081,1
4096,2,AB,B,retry,6,16275,1
4096,2,AB,B,retry,7,15093,1
4096,2,AB,B,seed,0,45875477,1
4096,2,AB,B,top,0,361974,0
4096,2,AB,B,top,1,328534,0
4096,2,AB,B,top,2,371648,1
4096,2,AB,B,top,3,326861,1
4096,2,AB,B,top,4,336386,1
4096,2,AB,B,top,5,343016,1
4096,2,AB,B,top,6,449716,1
4096,2,AB,B,top,7,370687,1
4096,2,AB,B,update,0,711329,0
4096,2,AB,B,update,1,668955,0
4096,2,AB,B,update,2,815205,1
4096,2,AB,B,update,3,878961,1
4096,2,AB,B,update,4,670057,1
4096,2,AB,B,update,5,642365,1
4096,2,AB,B,update,6,690758,1
4096,2,AB,B,update,7,673913,1
4096,2,AB,B,watch_init,0,396316,1
4096,3,BA,B,delete,0,614063,0
4096,3,BA,B,delete,1,627453,0
4096,3,BA,B,delete,2,1095972,1
4096,3,BA,B,delete,3,698279,1
4096,3,BA,B,delete,4,698079,1
4096,3,BA,B,delete,5,707053,1
4096,3,BA,B,delete,6,698600,1
4096,3,BA,B,delete,7,745550,1
4096,3,BA,B,delta,33,25909,0
4096,3,BA,B,delta,34,15663,0
4096,3,BA,B,delta,35,24878,0
4096,3,BA,B,delta,36,22193,0
4096,3,BA,B,delta,37,23205,0
4096,3,BA,B,delta,38,23045,0
4096,3,BA,B,delta,39,23265,0
4096,3,BA,B,delta,40,13940,0
4096,3,BA,B,delta,41,23475,0
4096,3,BA,B,delta,42,21452,0
4096,3,BA,B,delta,43,28022,0
4096,3,BA,B,delta,44,26540,0
4096,3,BA,B,delta,45,23876,1
4096,3,BA,B,delta,46,14912,1
4096,3,BA,B,delta,47,25588,1
4096,3,BA,B,delta,48,28273,1
4096,3,BA,B,delta,49,24677,1
4096,3,BA,B,delta,50,23715,1
4096,3,BA,B,delta,51,24727,1
4096,3,BA,B,delta,52,14752,1
4096,3,BA,B,delta,53,25238,1
4096,3,BA,B,delta,54,22174,1
4096,3,BA,B,delta,55,23666,1
4096,3,BA,B,delta,56,25698,1
4096,3,BA,B,delta,57,26009,1
4096,3,BA,B,delta,58,14041,1
4096,3,BA,B,delta,59,26530,1
4096,3,BA,B,delta,60,23285,1
4096,3,BA,B,delta,61,24527,1
4096,3,BA,B,delta,62,23756,1
4096,3,BA,B,delta,63,26049,1
4096,3,BA,B,delta,64,13941,1
4096,3,BA,B,delta,65,24507,1
4096,3,BA,B,delta,66,24166,1
4096,3,BA,B,delta,67,23525,1
4096,3,BA,B,delta,68,24166,1
4096,3,BA,B,delta,69,23696,1
4096,3,BA,B,delta,70,16505,1
4096,3,BA,B,delta,71,27211,1
4096,3,BA,B,delta,72,24687,1
4096,3,BA,B,delta,73,22984,1
4096,3,BA,B,delta,74,21633,1
4096,3,BA,B,delta,75,25749,1
4096,3,BA,B,delta,76,14192,1
4096,3,BA,B,delta,77,25478,1
4096,3,BA,B,delta,78,24828,1
4096,3,BA,B,delta,79,22554,1
4096,3,BA,B,delta,80,31838,1
4096,3,BA,B,filter,0,181903,0
4096,3,BA,B,filter,1,137426,0
4096,3,BA,B,filter,2,197507,1
4096,3,BA,B,filter,3,137627,1
4096,3,BA,B,filter,4,136034,1
4096,3,BA,B,filter,5,141102,1
4096,3,BA,B,filter,6,142054,1
4096,3,BA,B,filter,7,164968,1
4096,3,BA,B,history,0,769957,1
4096,3,BA,B,history_point,0,17567,1
4096,3,BA,B,insert,0,935646,0
4096,3,BA,B,insert,1,685650,0
4096,3,BA,B,insert,2,730978,1
4096,3,BA,B,insert,3,730578,1
4096,3,BA,B,insert,4,649135,1
4096,3,BA,B,insert,5,629385,1
4096,3,BA,B,insert,6,710398,1
4096,3,BA,B,insert,7,758080,1
4096,3,BA,B,inverse,0,654203,0
4096,3,BA,B,inverse,1,777274,0
4096,3,BA,B,inverse,2,799331,1
4096,3,BA,B,inverse,3,715205,1
4096,3,BA,B,inverse,4,833954,1
4096,3,BA,B,inverse,5,704599,1
4096,3,BA,B,inverse,6,706773,1
4096,3,BA,B,inverse,7,638138,1
4096,3,BA,B,mixed,0,866763,0
4096,3,BA,B,mixed,1,651680,0
4096,3,BA,B,mixed,2,874264,1
4096,3,BA,B,mixed,3,799171,1
4096,3,BA,B,mixed,4,636332,1
4096,3,BA,B,mixed,5,670828,1
4096,3,BA,B,mixed,6,729531,1
4096,3,BA,B,mixed,7,641655,1
4096,3,BA,B,point,0,8854,0
4096,3,BA,B,point,1,5117,0
4096,3,BA,B,point,2,5438,1
4096,3,BA,B,point,3,5549,1
4096,3,BA,B,point,4,5909,1
4096,3,BA,B,point,5,5128,1
4096,3,BA,B,point,6,5358,1
4096,3,BA,B,point,7,4838,1
4096,3,BA,B,redo,0,732100,0
4096,3,BA,B,redo,1,1000344,0
4096,3,BA,B,redo,2,806301,1
4096,3,BA,B,redo,3,783222,1
4096,3,BA,B,redo,4,763428,1
4096,3,BA,B,redo,5,700643,1
4096,3,BA,B,redo,6,621444,1
4096,3,BA,B,redo,7,716196,1
4096,3,BA,B,reopen,0,1088786,1
4096,3,BA,B,retry,0,68463,0
4096,3,BA,B,retry,1,16124,0
4096,3,BA,B,retry,2,18138,1
4096,3,BA,B,retry,3,18788,1
4096,3,BA,B,retry,4,16785,1
4096,3,BA,B,retry,5,17476,1
4096,3,BA,B,retry,6,39159,1
4096,3,BA,B,retry,7,15734,1
4096,3,BA,B,seed,0,42440855,1
4096,3,BA,B,top,0,344417,0
4096,3,BA,B,top,1,322284,0
4096,3,BA,B,top,2,369285,1
4096,3,BA,B,top,3,324708,1
4096,3,BA,B,top,4,329235,1
4096,3,BA,B,top,5,329815,1
4096,3,BA,B,top,6,332389,1
4096,3,BA,B,top,7,326951,1
4096,3,BA,B,update,0,823137,0
4096,3,BA,B,update,1,751840,0
4096,3,BA,B,update,2,625400,1
4096,3,BA,B,update,3,738009,1
4096,3,BA,B,update,4,717709,1
4096,3,BA,B,update,5,666321,1
4096,3,BA,B,update,6,617188,1
4096,3,BA,B,update,7,679912,1
4096,3,BA,B,watch_init,0,390397,1
4096,3,BA,A,delete,0,1082417,0
4096,3,BA,A,delete,1,1237870,0
4096,3,BA,A,delete,2,1243369,1
4096,3,BA,A,delete,3,1555608,1
4096,3,BA,A,delete,4,1125261,1
4096,3,BA,A,delete,5,4752733,1
4096,3,BA,A,delete,6,1227815,1
4096,3,BA,A,delete,7,1403760,1
4096,3,BA,A,delta,33,43886,0
4096,3,BA,A,delta,34,25278,0
4096,3,BA,A,delta,35,33340,0
4096,3,BA,A,delta,36,51718,0
4096,3,BA,A,delta,37,27912,0
4096,3,BA,A,delta,38,26640,0
4096,3,BA,A,delta,39,52819,0
4096,3,BA,A,delta,40,22564,0
4096,3,BA,A,delta,41,34772,0
4096,3,BA,A,delta,42,27632,0
4096,3,BA,A,delta,43,26240,0
4096,3,BA,A,delta,44,27541,0
4096,3,BA,A,delta,45,26500,1
4096,3,BA,A,delta,46,49865,1
4096,3,BA,A,delta,47,34011,1
4096,3,BA,A,delta,48,25739,1
4096,3,BA,A,delta,49,27832,1
4096,3,BA,A,delta,50,25759,1
4096,3,BA,A,delta,51,27612,1
4096,3,BA,A,delta,52,23456,1
4096,3,BA,A,delta,53,34512,1
4096,3,BA,A,delta,54,25799,1
4096,3,BA,A,delta,55,25548,1
4096,3,BA,A,delta,56,26380,1
4096,3,BA,A,delta,57,25939,1
4096,3,BA,A,delta,58,24356,1
4096,3,BA,A,delta,59,32749,1
4096,3,BA,A,delta,60,26060,1
4096,3,BA,A,delta,61,25348,1
4096,3,BA,A,delta,62,50326,1
4096,3,BA,A,delta,63,49965,1
4096,3,BA,A,delta,64,99389,1
4096,3,BA,A,delta,65,462936,1
4096,3,BA,A,delta,66,378048,1
4096,3,BA,A,delta,67,2261879,1
4096,3,BA,A,delta,68,116284,1
4096,3,BA,A,delta,69,34242,1
4096,3,BA,A,delta,70,124227,1
4096,3,BA,A,delta,71,61813,1
4096,3,BA,A,delta,72,26580,1
4096,3,BA,A,delta,73,27772,1
4096,3,BA,A,delta,74,26490,1
4096,3,BA,A,delta,75,28082,1
4096,3,BA,A,delta,76,47762,1
4096,3,BA,A,delta,77,35834,1
4096,3,BA,A,delta,78,26891,1
4096,3,BA,A,delta,79,26170,1
4096,3,BA,A,delta,80,25849,1
4096,3,BA,A,filter,0,475074,0
4096,3,BA,A,filter,1,497197,0
4096,3,BA,A,filter,2,379300,1
4096,3,BA,A,filter,3,385410,1
4096,3,BA,A,filter,4,379871,1
4096,3,BA,A,filter,5,439260,1
4096,3,BA,A,filter,6,2318985,1
4096,3,BA,A,filter,7,427242,1
4096,3,BA,A,history,0,719341,1
4096,3,BA,A,history_point,0,737449,1
4096,3,BA,A,insert,0,1420595,0
4096,3,BA,A,insert,1,1265171,0
4096,3,BA,A,insert,2,1119683,1
4096,3,BA,A,insert,3,1718733,1
4096,3,BA,A,insert,4,1248597,1
4096,3,BA,A,insert,5,2381840,1
4096,3,BA,A,insert,6,2183612,1
4096,3,BA,A,insert,7,1289088,1
4096,3,BA,A,inverse,0,1420314,0
4096,3,BA,A,inverse,1,1096838,0
4096,3,BA,A,inverse,2,1370270,1
4096,3,BA,A,inverse,3,1303799,1
4096,3,BA,A,inverse,4,1267194,1
4096,3,BA,A,inverse,5,18680883,1
4096,3,BA,A,inverse,6,1420675,1
4096,3,BA,A,inverse,7,1122416,1
4096,3,BA,A,mixed,0,1261356,0
4096,3,BA,A,mixed,1,1560806,0
4096,3,BA,A,mixed,2,1664592,1
4096,3,BA,A,mixed,3,1433084,1
4096,3,BA,A,mixed,4,1282928,1
4096,3,BA,A,mixed,5,5919577,1
4096,3,BA,A,mixed,6,2266696,1
4096,3,BA,A,mixed,7,1535703,1
4096,3,BA,A,point,0,52159,0
4096,3,BA,A,point,1,25518,0
4096,3,BA,A,point,2,26971,1
4096,3,BA,A,point,3,19399,1
4096,3,BA,A,point,4,22043,1
4096,3,BA,A,point,5,21563,1
4096,3,BA,A,point,6,258148,1
4096,3,BA,A,point,7,42034,1
4096,3,BA,A,redo,0,1191771,0
4096,3,BA,A,redo,1,1302277,0
4096,3,BA,A,redo,2,1240274,1
4096,3,BA,A,redo,3,1396879,1
4096,3,BA,A,redo,4,1138190,1
4096,3,BA,A,redo,5,8465532,1
4096,3,BA,A,redo,6,1241946,1
4096,3,BA,A,redo,7,1195566,1
4096,3,BA,A,reopen,0,33894787,1
4096,3,BA,A,retry,0,26230,0
4096,3,BA,A,retry,1,25008,0
4096,3,BA,A,retry,2,24557,1
4096,3,BA,A,retry,3,24036,1
4096,3,BA,A,retry,4,24457,1
4096,3,BA,A,retry,5,96766,1
4096,3,BA,A,retry,6,28703,1
4096,3,BA,A,retry,7,28653,1
4096,3,BA,A,seed,0,199389408,1
4096,3,BA,A,top,0,297297,0
4096,3,BA,A,top,1,303176,0
4096,3,BA,A,top,2,290136,1
4096,3,BA,A,top,3,292500,1
4096,3,BA,A,top,4,294602,1
4096,3,BA,A,top,5,511669,1
4096,3,BA,A,top,6,433020,1
4096,3,BA,A,top,7,321213,1
4096,3,BA,A,update,0,1516889,0
4096,3,BA,A,update,1,1254285,0
4096,3,BA,A,update,2,1099272,1
4096,3,BA,A,update,3,1374235,1
4096,3,BA,A,update,4,1182757,1
4096,3,BA,A,update,5,5084151,1
4096,3,BA,A,update,6,1556039,1
4096,3,BA,A,update,7,1536904,1
4096,3,BA,A,watch_init,0,5032273,1
```
### results/gamma
```csv
run,op,cycle,ns
n4096-p0-cfmd,seed,-1,58552543
n4096-p0-cfmd,join,0,3826411
n4096-p0-cfmd,anti,0,1695318
n4096-p0-cfmd,mixed,0,1422988
n4096-p0-cfmd,join,1,3370044
n4096-p0-cfmd,anti,1,1604792
n4096-p0-cfmd,mixed,1,1836711
n4096-p0-cfmd,join,2,3376594
n4096-p0-cfmd,anti,2,1693726
n4096-p0-cfmd,mixed,2,1481546
n4096-p0-cfmd,join,3,3358237
n4096-p0-cfmd,anti,3,1804292
n4096-p0-cfmd,mixed,3,1510220
n4096-p0-cfmd,join,4,3355853
n4096-p0-cfmd,anti,4,1622779
n4096-p0-cfmd,mixed,4,1240354
n4096-p0-cfmd,join,5,3341792
n4096-p0-cfmd,anti,5,1520615
n4096-p0-cfmd,mixed,5,1119042
n4096-p0-cfmd,join,6,3688854
n4096-p0-cfmd,anti,6,1549048
n4096-p0-cfmd,mixed,6,1342308
n4096-p0-cfmd,join,7,3281291
n4096-p0-cfmd,anti,7,1493163
n4096-p0-cfmd,mixed,7,1277580
n4096-p0-cfmd,reopen,-1,20747160
n4096-p0-cfmd,left,-1,559762
n4096-p0-cfmd,right,-1,212660
n4096-p0-cfmd,final_join,-1,3015161
n4096-p0-cfmd,final_anti,-1,1508647
n4096-p0-cfmd,history_admit,-1,97746
n4096-p0-cfmd,history_left,-1,735075
n4096-p0-cfmd,history_right,-1,255474
n4096-p0-cfmd,history_join,-1,3169072
n4096-p0-cfmd,history_anti,-1,1657060
n4096-p0-cfmd,receipts,-1,30025
n4096-p0-sqlite,seed,-1,58525923
n4096-p0-sqlite,join,0,2447448
n4096-p0-sqlite,anti,0,1244771
n4096-p0-sqlite,mixed,0,858280
n4096-p0-sqlite,join,1,2301389
n4096-p0-sqlite,anti,1,1379283
n4096-p0-sqlite,mixed,1,948039
n4096-p0-sqlite,join,2,2170442
n4096-p0-sqlite,anti,2,1239833
n4096-p0-sqlite,mixed,2,2063972
n4096-p0-sqlite,join,3,2132405
n4096-p0-sqlite,anti,3,1247936
n4096-p0-sqlite,mixed,3,884299
n4096-p0-sqlite,join,4,2186646
n4096-p0-sqlite,anti,4,1222928
n4096-p0-sqlite,mixed,4,898130
n4096-p0-sqlite,join,5,2182630
n4096-p0-sqlite,anti,5,1220585
n4096-p0-sqlite,mixed,5,1189878
n4096-p0-sqlite,join,6,2113596
n4096-p0-sqlite,anti,6,1242277
n4096-p0-sqlite,mixed,6,873663
n4096-p0-sqlite,join,7,2200136
n4096-p0-sqlite,anti,7,1208436
n4096-p0-sqlite,mixed,7,842937
n4096-p0-sqlite,reopen,-1,1187234
n4096-p0-sqlite,left,-1,512901
n4096-p0-sqlite,right,-1,174682
n4096-p0-sqlite,final_join,-1,2195790
n4096-p0-sqlite,final_anti,-1,1221897
n4096-p0-sqlite,history_admit,-1,3583335
n4096-p0-sqlite,history_left,-1,912030
n4096-p0-sqlite,history_right,-1,298559
n4096-p0-sqlite,history_join,-1,2174137
n4096-p0-sqlite,history_anti,-1,1248496
n4096-p0-sqlite,receipts,-1,19459
n4096-p1-cfmd,seed,-1,75352159
n4096-p1-cfmd,join,0,4787935
n4096-p1-cfmd,anti,0,1568287
n4096-p1-cfmd,mixed,0,1503249
n4096-p1-cfmd,join,1,3526609
n4096-p1-cfmd,anti,1,1570681
n4096-p1-cfmd,mixed,1,1304179
n4096-p1-cfmd,join,2,3471337
n4096-p1-cfmd,anti,2,1639854
n4096-p1-cfmd,mixed,2,1411201
n4096-p1-cfmd,join,3,3416133
n4096-p1-cfmd,anti,3,1498592
n4096-p1-cfmd,mixed,3,1492873
n4096-p1-cfmd,join,4,3552709
n4096-p1-cfmd,anti,4,1536680
n4096-p1-cfmd,mixed,4,1307735
n4096-p1-cfmd,join,5,3403775
n4096-p1-cfmd,anti,5,1531622
n4096-p1-cfmd,mixed,5,1336348
n4096-p1-cfmd,join,6,3367230
n4096-p1-cfmd,anti,6,1503961
n4096-p1-cfmd,mixed,6,1349058
n4096-p1-cfmd,join,7,3372888
n4096-p1-cfmd,anti,7,1517591
n4096-p1-cfmd,mixed,7,1318952
n4096-p1-cfmd,reopen,-1,20866017
n4096-p1-cfmd,left,-1,607153
n4096-p1-cfmd,right,-1,225839
n4096-p1-cfmd,final_join,-1,3137125
n4096-p1-cfmd,final_anti,-1,1589088
n4096-p1-cfmd,history_admit,-1,162895
n4096-p1-cfmd,history_left,-1,745530
n4096-p1-cfmd,history_right,-1,278338
n4096-p1-cfmd,history_join,-1,3220089
n4096-p1-cfmd,history_anti,-1,1760496
n4096-p1-cfmd,receipts,-1,50386
n4096-p1-sqlite,seed,-1,56425597
n4096-p1-sqlite,join,0,2269941
n4096-p1-sqlite,anti,0,1229698
n4096-p1-sqlite,mixed,0,724969
n4096-p1-sqlite,join,1,2149981
n4096-p1-sqlite,anti,1,1146243
n4096-p1-sqlite,mixed,1,704599
n4096-p1-sqlite,join,2,2062861
n4096-p1-sqlite,anti,2,1148486
n4096-p1-sqlite,mixed,2,809416
n4096-p1-sqlite,join,3,2146947
n4096-p1-sqlite,anti,3,1255827
n4096-p1-sqlite,mixed,3,725581
n4096-p1-sqlite,join,4,2108108
n4096-p1-sqlite,anti,4,1158410
n4096-p1-sqlite,mixed,4,691940
n4096-p1-sqlite,join,5,2045194
n4096-p1-sqlite,anti,5,1148276
n4096-p1-sqlite,mixed,5,677929
n4096-p1-sqlite,join,6,2052584
n4096-p1-sqlite,anti,6,1154425
n4096-p1-sqlite,mixed,6,841755
n4096-p1-sqlite,join,7,2046185
n4096-p1-sqlite,anti,7,1207545
n4096-p1-sqlite,mixed,7,696661
n4096-p1-sqlite,reopen,-1,1080834
n4096-p1-sqlite,left,-1,491018
n4096-p1-sqlite,right,-1,179550
n4096-p1-sqlite,final_join,-1,2110101
n4096-p1-sqlite,final_anti,-1,1174405
n4096-p1-sqlite,history_admit,-1,3534242
n4096-p1-sqlite,history_left,-1,922747
n4096-p1-sqlite,history_right,-1,313050
n4096-p1-sqlite,history_join,-1,2096000
n4096-p1-sqlite,history_anti,-1,1151861
n4096-p1-sqlite,receipts,-1,16095
n4096-p2-cfmd,seed,-1,75242324
n4096-p2-cfmd,join,0,5565644
n4096-p2-cfmd,anti,0,1612133
n4096-p2-cfmd,mixed,0,1584696
n4096-p2-cfmd,join,1,3625748
n4096-p2-cfmd,anti,1,1581747
n4096-p2-cfmd,mixed,1,1888789
n4096-p2-cfmd,join,2,3529985
n4096-p2-cfmd,anti,2,1564371
n4096-p2-cfmd,mixed,2,2265775
n4096-p2-cfmd,join,3,3488693
n4096-p2-cfmd,anti,3,1604321
n4096-p2-cfmd,mixed,3,1935579
n4096-p2-cfmd,join,4,3535232
n4096-p2-cfmd,anti,4,1640575
n4096-p2-cfmd,mixed,4,1729249
n4096-p2-cfmd,join,5,3409614
n4096-p2-cfmd,anti,5,1565493
n4096-p2-cfmd,mixed,5,2398810
n4096-p2-cfmd,join,6,4256357
n4096-p2-cfmd,anti,6,1572633
n4096-p2-cfmd,mixed,6,2286751
n4096-p2-cfmd,join,7,3497326
n4096-p2-cfmd,anti,7,1538281
n4096-p2-cfmd,mixed,7,1653685
n4096-p2-cfmd,reopen,-1,20817294
n4096-p2-cfmd,left,-1,613783
n4096-p2-cfmd,right,-1,226220
n4096-p2-cfmd,final_join,-1,3065558
n4096-p2-cfmd,final_anti,-1,1509889
n4096-p2-cfmd,history_admit,-1,98719
n4096-p2-cfmd,history_left,-1,679291
n4096-p2-cfmd,history_right,-1,260712
n4096-p2-cfmd,history_join,-1,3147029
n4096-p2-cfmd,history_anti,-1,1715418
n4096-p2-cfmd,receipts,-1,32680
n4096-p2-sqlite,seed,-1,61377944
n4096-p2-sqlite,join,0,2285935
n4096-p2-sqlite,anti,0,1195917
n4096-p2-sqlite,mixed,0,951179
n4096-p2-sqlite,join,1,2230322
n4096-p2-sqlite,anti,1,1193424
n4096-p2-sqlite,mixed,1,898320
n4096-p2-sqlite,join,2,2186837
n4096-p2-sqlite,anti,2,1154936
n4096-p2-sqlite,mixed,2,884039
n4096-p2-sqlite,join,3,2064422
n4096-p2-sqlite,anti,3,1177700
n4096-p2-sqlite,mixed,3,839451
n4096-p2-sqlite,join,4,2073295
n4096-p2-sqlite,anti,4,1144150
n4096-p2-sqlite,mixed,4,1071560
n4096-p2-sqlite,join,5,2266336
n4096-p2-sqlite,anti,5,1157630
n4096-p2-sqlite,mixed,5,925712
n4096-p2-sqlite,join,6,2061989
n4096-p2-sqlite,anti,6,1153453
n4096-p2-sqlite,mixed,6,931970
n4096-p2-sqlite,join,7,2074277
n4096-p2-sqlite,anti,7,1222868
n4096-p2-sqlite,mixed,7,947494
n4096-p2-sqlite,reopen,-1,1195617
n4096-p2-sqlite,left,-1,518199
n4096-p2-sqlite,right,-1,191278
n4096-p2-sqlite,final_join,-1,2101428
n4096-p2-sqlite,final_anti,-1,1139172
n4096-p2-sqlite,history_admit,-1,3565048
n4096-p2-sqlite,history_left,-1,918090
n4096-p2-sqlite,history_right,-1,294593
n4096-p2-sqlite,history_join,-1,2067117
n4096-p2-sqlite,history_anti,-1,1170228
n4096-p2-sqlite,receipts,-1,19449
n4096-p3-cfmd,seed,-1,74888888
n4096-p3-cfmd,join,0,9385204
n4096-p3-cfmd,anti,0,1758252
n4096-p3-cfmd,mixed,0,1448977
n4096-p3-cfmd,join,1,3442463
n4096-p3-cfmd,anti,1,1540175
n4096-p3-cfmd,mixed,1,1370234
n4096-p3-cfmd,join,2,3528172
n4096-p3-cfmd,anti,2,1615047
n4096-p3-cfmd,mixed,2,1320555
n4096-p3-cfmd,join,3,3541382
n4096-p3-cfmd,anti,3,1531361
n4096-p3-cfmd,mixed,3,1336728
n4096-p3-cfmd,join,4,3617536
n4096-p3-cfmd,anti,4,1572643
n4096-p3-cfmd,mixed,4,1240143
n4096-p3-cfmd,join,5,3411957
n4096-p3-cfmd,anti,5,1535487
n4096-p3-cfmd,mixed,5,2015209
n4096-p3-cfmd,join,6,3504336
n4096-p3-cfmd,anti,6,1590791
n4096-p3-cfmd,mixed,6,1358812
n4096-p3-cfmd,join,7,3481972
n4096-p3-cfmd,anti,7,1608988
n4096-p3-cfmd,mixed,7,1258140
n4096-p3-cfmd,reopen,-1,20355170
n4096-p3-cfmd,left,-1,582275
n4096-p3-cfmd,right,-1,212770
n4096-p3-cfmd,final_join,-1,2966528
n4096-p3-cfmd,final_anti,-1,1492413
n4096-p3-cfmd,history_admit,-1,109875
n4096-p3-cfmd,history_left,-1,651129
n4096-p3-cfmd,history_right,-1,254863
n4096-p3-cfmd,history_join,-1,3061761
n4096-p3-cfmd,history_anti,-1,1645262
n4096-p3-cfmd,receipts,-1,25358
n4096-p3-sqlite,seed,-1,76815258
n4096-p3-sqlite,join,0,3171106
n4096-p3-sqlite,anti,0,1158952
n4096-p3-sqlite,mixed,0,978750
n4096-p3-sqlite,join,1,2112424
n4096-p3-sqlite,anti,1,1128436
n4096-p3-sqlite,mixed,1,903678
n4096-p3-sqlite,join,2,2027447
n4096-p3-sqlite,anti,2,1144069
n4096-p3-sqlite,mixed,2,761885
n4096-p3-sqlite,join,3,2003671
n4096-p3-sqlite,anti,3,1209418
n4096-p3-sqlite,mixed,3,834254
n4096-p3-sqlite,join,4,2084974
n4096-p3-sqlite,anti,4,1123208
n4096-p3-sqlite,mixed,4,894444
n4096-p3-sqlite,join,5,2010722
n4096-p3-sqlite,anti,5,1155236
n4096-p3-sqlite,mixed,5,851680
n4096-p3-sqlite,join,6,2097231
n4096-p3-sqlite,anti,6,1155977
n4096-p3-sqlite,mixed,6,1043859
n4096-p3-sqlite,join,7,2037843
n4096-p3-sqlite,anti,7,1125852
n4096-p3-sqlite,mixed,7,824028
n4096-p3-sqlite,reopen,-1,1632453
n4096-p3-sqlite,left,-1,491008
n4096-p3-sqlite,right,-1,174733
n4096-p3-sqlite,final_join,-1,2226627
n4096-p3-sqlite,final_anti,-1,1170119
n4096-p3-sqlite,history_admit,-1,3522494
n4096-p3-sqlite,history_left,-1,1352793
n4096-p3-sqlite,history_right,-1,477457
n4096-p3-sqlite,history_join,-1,2063431
n4096-p3-sqlite,history_anti,-1,1151481
n4096-p3-sqlite,receipts,-1,20571
```
### c1702-c1700/scalar
SHA256 e8c2030d1a51d43eb2ed2c110e2c1f1fc31512629c1358c1bc54e0527e81df1b
```csv
n,pair,order,engine,op,cycle,ns,included
4096,0,AB,A,delete,0,1397491,0
4096,0,AB,A,delete,1,1640065,0
4096,0,AB,A,delete,2,1370510,1
4096,0,AB,A,delete,3,1289909,1
4096,0,AB,A,delete,4,1385233,1
4096,0,AB,A,delete,5,1509855,1
4096,0,AB,A,delete,6,2033978,1
4096,0,AB,A,delete,7,1369329,1
4096,0,AB,A,delta,33,1104581,0
4096,0,AB,A,delta,34,159569,0
4096,0,AB,A,delta,35,37336,0
4096,0,AB,A,delta,36,32139,0
4096,0,AB,A,delta,37,30636,0
4096,0,AB,A,delta,38,27912,0
4096,0,AB,A,delta,39,28483,0
4096,0,AB,A,delta,40,24337,0
4096,0,AB,A,delta,41,34091,0
4096,0,AB,A,delta,42,27481,0
4096,0,AB,A,delta,43,28052,0
4096,0,AB,A,delta,44,27532,0
4096,0,AB,A,delta,45,27341,1
4096,0,AB,A,delta,46,23946,1
4096,0,AB,A,delta,47,33660,1
4096,0,AB,A,delta,48,26220,1
4096,0,AB,A,delta,49,27421,1
4096,0,AB,A,delta,50,28543,1
4096,0,AB,A,delta,51,27972,1
4096,0,AB,A,delta,52,24858,1
4096,0,AB,A,delta,53,32389,1
4096,0,AB,A,delta,54,26139,1
4096,0,AB,A,delta,55,54823,1
4096,0,AB,A,delta,56,27561,1
4096,0,AB,A,delta,57,27781,1
4096,0,AB,A,delta,58,23666,1
4096,0,AB,A,delta,59,38458,1
4096,0,AB,A,delta,60,26490,1
4096,0,AB,A,delta,61,39840,1
4096,0,AB,A,delta,62,27742,1
4096,0,AB,A,delta,63,39469,1
4096,0,AB,A,delta,64,27922,1
4096,0,AB,A,delta,65,43836,1
4096,0,AB,A,delta,66,30535,1
4096,0,AB,A,delta,67,30666,1
4096,0,AB,A,delta,68,32619,1
4096,0,AB,A,delta,69,31347,1
4096,0,AB,A,delta,70,31397,1
4096,0,AB,A,delta,71,37406,1
4096,0,AB,A,delta,72,29845,1
4096,0,AB,A,delta,73,29605,1
4096,0,AB,A,delta,74,28693,1
4096,0,AB,A,delta,75,29354,1
4096,0,AB,A,delta,76,27351,1
4096,0,AB,A,delta,77,34151,1
4096,0,AB,A,delta,78,28743,1
4096,0,AB,A,delta,79,27912,1
4096,0,AB,A,delta,80,30416,1
4096,0,AB,A,filter,0,1247636,0
4096,0,AB,A,filter,1,394373,0
4096,0,AB,A,filter,2,379381,1
4096,0,AB,A,filter,3,351428,1
4096,0,AB,A,filter,4,378489,1
4096,0,AB,A,filter,5,854535,1
4096,0,AB,A,filter,6,430307,1
4096,0,AB,A,filter,7,389266,1
4096,0,AB,A,history,0,1263409,1
4096,0,AB,A,history_point,0,1526074,1
4096,0,AB,A,insert,0,3122640,0
4096,0,AB,A,insert,1,1313966,0
4096,0,AB,A,insert,2,1295117,1
4096,0,AB,A,insert,3,1616971,1
4096,0,AB,A,insert,4,1529204,1
4096,0,AB,A,insert,5,1708649,1
4096,0,AB,A,insert,6,1343069,1
4096,0,AB,A,insert,7,1255367,1
4096,0,AB,A,inverse,0,3883879,0
4096,0,AB,A,inverse,1,1518624,0
4096,0,AB,A,inverse,2,1283129,1
4096,0,AB,A,inverse,3,1829089,1
4096,0,AB,A,inverse,4,1726656,1
4096,0,AB,A,inverse,5,1682890,1
4096,0,AB,A,inverse,6,1575208,1
4096,0,AB,A,inverse,7,1257140,1
4096,0,AB,A,mixed,0,1757968,0
4096,0,AB,A,mixed,1,1590501,0
4096,0,AB,A,mixed,2,1411552,1
4096,0,AB,A,mixed,3,1480195,1
4096,0,AB,A,mixed,4,1577682,1
4096,0,AB,A,mixed,5,1784438,1
4096,0,AB,A,mixed,6,1875981,1
4096,0,AB,A,mixed,7,1580166,1
4096,0,AB,A,point,0,662005,0
4096,0,AB,A,point,1,25979,0
4096,0,AB,A,point,2,28794,1
4096,0,AB,A,point,3,39689,1
4096,0,AB,A,point,4,29184,1
4096,0,AB,A,point,5,21122,1
4096,0,AB,A,point,6,41112,1
4096,0,AB,A,point,7,30906,1
4096,0,AB,A,redo,0,1360937,0
4096,0,AB,A,redo,1,1621218,0
4096,0,AB,A,redo,2,1195657,1
4096,0,AB,A,redo,3,1550972,1
4096,0,AB,A,redo,4,1276879,1
4096,0,AB,A,redo,5,1667998,1
4096,0,AB,A,redo,6,1318773,1
4096,0,AB,A,redo,7,1483200,1
4096,0,AB,A,reopen,0,43753192,1
4096,0,AB,A,retry,0,172139,0
4096,0,AB,A,retry,1,24797,0
4096,0,AB,A,retry,2,25548,1
4096,0,AB,A,retry,3,25257,1
4096,0,AB,A,retry,4,24577,1
4096,0,AB,A,retry,5,31938,1
4096,0,AB,A,retry,6,33580,1
4096,0,AB,A,retry,7,26350,1
4096,0,AB,A,seed,0,414078794,1
4096,0,AB,A,top,0,460141,0
4096,0,AB,A,top,1,482706,0
4096,0,AB,A,top,2,386441,1
4096,0,AB,A,top,3,308133,1
4096,0,AB,A,top,4,469606,1
4096,0,AB,A,top,5,447673,1
4096,0,AB,A,top,6,303666,1
4096,0,AB,A,top,7,322845,1
4096,0,AB,A,update,0,2601431,0
4096,0,AB,A,update,1,1219794,0
4096,0,AB,A,update,2,1341997,1
4096,0,AB,A,update,3,1418643,1
4096,0,AB,A,update,4,1269619,1
4096,0,AB,A,update,5,1509069,1
4096,0,AB,A,update,6,1914358,1
4096,0,AB,A,update,7,1060775,1
4096,0,AB,A,watch_init,0,3698230,1
4096,0,AB,B,delete,0,1227436,0
4096,0,AB,B,delete,1,1146794,0
4096,0,AB,B,delete,2,1292494,1
4096,0,AB,B,delete,3,1190209,1
4096,0,AB,B,delete,4,1034967,1
4096,0,AB,B,delete,5,1264881,1
4096,0,AB,B,delete,6,1106444,1
4096,0,AB,B,delete,7,1432895,1
4096,0,AB,B,delta,33,80151,0
4096,0,AB,B,delta,34,27581,0
4096,0,AB,B,delta,35,37767,0
4096,0,AB,B,delta,36,29634,0
4096,0,AB,B,delta,37,31267,0
4096,0,AB,B,delta,38,29434,0
4096,0,AB,B,delta,39,31898,0
4096,0,AB,B,delta,40,26320,0
4096,0,AB,B,delta,41,39119,0
4096,0,AB,B,delta,42,29314,0
4096,0,AB,B,delta,43,29334,0
4096,0,AB,B,delta,44,29365,0
4096,0,AB,B,delta,45,29885,1
4096,0,AB,B,delta,46,27060,1
4096,0,AB,B,delta,47,39249,1
4096,0,AB,B,delta,48,31067,1
4096,0,AB,B,delta,49,29885,1
4096,0,AB,B,delta,50,29043,1
4096,0,AB,B,delta,51,31227,1
4096,0,AB,B,delta,52,27902,1
4096,0,AB,B,delta,53,38518,1
4096,0,AB,B,delta,54,29003,1
4096,0,AB,B,delta,55,30346,1
4096,0,AB,B,delta,56,28914,1
4096,0,AB,B,delta,57,27381,1
4096,0,AB,B,delta,58,24738,1
4096,0,AB,B,delta,59,51117,1
4096,0,AB,B,delta,60,25818,1
4096,0,AB,B,delta,61,25308,1
4096,0,AB,B,delta,62,26890,1
4096,0,AB,B,delta,63,26139,1
4096,0,AB,B,delta,64,23616,1
4096,0,AB,B,delta,65,34452,1
4096,0,AB,B,delta,66,27020,1
4096,0,AB,B,delta,67,25338,1
4096,0,AB,B,delta,68,25258,1
4096,0,AB,B,delta,69,25047,1
4096,0,AB,B,delta,70,23886,1
4096,0,AB,B,delta,71,32369,1
4096,0,AB,B,delta,72,25138,1
4096,0,AB,B,delta,73,25849,1
4096,0,AB,B,delta,74,24938,1
4096,0,AB,B,delta,75,25759,1
4096,0,AB,B,delta,76,24397,1
4096,0,AB,B,delta,77,33941,1
4096,0,AB,B,delta,78,25509,1
4096,0,AB,B,delta,79,25178,1
4096,0,AB,B,delta,80,27742,1
4096,0,AB,B,filter,0,467272,0
4096,0,AB,B,filter,1,388964,0
4096,0,AB,B,filter,2,402615,1
4096,0,AB,B,filter,3,372190,1
4096,0,AB,B,filter,4,365810,1
4096,0,AB,B,filter,5,379941,1
4096,0,AB,B,filter,6,403046,1
4096,0,AB,B,filter,7,364758,1
4096,0,AB,B,history,0,749287,1
4096,0,AB,B,history_point,0,562565,1
4096,0,AB,B,insert,0,1724513,0
4096,0,AB,B,insert,1,1252143,0
4096,0,AB,B,insert,2,1177681,1
4096,0,AB,B,insert,3,1251591,1
4096,0,AB,B,insert,4,1229839,1
4096,0,AB,B,insert,5,1200946,1
4096,0,AB,B,insert,6,1198562,1
4096,0,AB,B,insert,7,1207326,1
4096,0,AB,B,inverse,0,1708198,0
4096,0,AB,B,inverse,1,1407125,0
4096,0,AB,B,inverse,2,1203099,1
4096,0,AB,B,inverse,3,1644412,1
4096,0,AB,B,inverse,4,1282748,1
4096,0,AB,B,inverse,5,1240905,1
4096,0,AB,B,inverse,6,1463450,1
4096,0,AB,B,inverse,7,1218261,1
4096,0,AB,B,mixed,0,1208878,0
4096,0,AB,B,mixed,1,1213154,0
4096,0,AB,B,mixed,2,1386345,1
4096,0,AB,B,mixed,3,1714337,1
4096,0,AB,B,mixed,4,1257160,1
4096,0,AB,B,mixed,5,1688278,1
4096,0,AB,B,mixed,6,1566636,1
4096,0,AB,B,mixed,7,1597291,1
4096,0,AB,B,point,0,154512,0
4096,0,AB,B,point,1,27572,0
4096,0,AB,B,point,2,23806,1
4096,0,AB,B,point,3,27551,1
4096,0,AB,B,point,4,27060,1
4096,0,AB,B,point,5,23635,1
4096,0,AB,B,point,6,28292,1
4096,0,AB,B,point,7,23756,1
4096,0,AB,B,redo,0,1206023,0
4096,0,AB,B,redo,1,1474848,0
4096,0,AB,B,redo,2,1181526,1
4096,0,AB,B,redo,3,1394627,1
4096,0,AB,B,redo,4,1308858,1
4096,0,AB,B,redo,5,1205382,1
4096,0,AB,B,redo,6,1294216,1
4096,0,AB,B,redo,7,1374476,1
4096,0,AB,B,reopen,0,34450916,1
4096,0,AB,B,retry,0,27592,0
4096,0,AB,B,retry,1,25589,0
4096,0,AB,B,retry,2,26289,1
4096,0,AB,B,retry,3,26169,1
4096,0,AB,B,retry,4,24287,1
4096,0,AB,B,retry,5,25068,1
4096,0,AB,B,retry,6,23776,1
4096,0,AB,B,retry,7,28132,1
4096,0,AB,B,seed,0,228470954,1
4096,0,AB,B,top,0,313801,0
4096,0,AB,B,top,1,301473,0
4096,0,AB,B,top,2,293591,1
4096,0,AB,B,top,3,294523,1
4096,0,AB,B,top,4,292109,1
4096,0,AB,B,top,5,294363,1
4096,0,AB,B,top,6,295104,1
4096,0,AB,B,top,7,294593,1
4096,0,AB,B,update,0,1275257,0
4096,0,AB,B,update,1,1205653,0
4096,0,AB,B,update,2,1234175,1
4096,0,AB,B,update,3,1140034,1
4096,0,AB,B,update,4,1386945,1
4096,0,AB,B,update,5,1205091,1
4096,0,AB,B,update,6,1376690,1
4096,0,AB,B,update,7,1655679,1
4096,0,AB,B,watch_init,0,2373629,1
4096,1,BA,B,delete,0,1253635,0
4096,1,BA,B,delete,1,1144611,0
4096,1,BA,B,delete,2,1542900,1
4096,1,BA,B,delete,3,1751473,1
4096,1,BA,B,delete,4,1298702,1
4096,1,BA,B,delete,5,1250530,1
4096,1,BA,B,delete,6,1122698,1
4096,1,BA,B,delete,7,1386144,1
4096,1,BA,B,delta,33,40721,0
4096,1,BA,B,delta,34,28492,0
4096,1,BA,B,delta,35,33300,0
4096,1,BA,B,delta,36,25448,0
4096,1,BA,B,delta,37,55634,0
4096,1,BA,B,delta,38,26410,0
4096,1,BA,B,delta,39,28263,0
4096,1,BA,B,delta,40,24787,0
4096,1,BA,B,delta,41,33480,0
4096,1,BA,B,delta,42,25828,0
4096,1,BA,B,delta,43,25849,0
4096,1,BA,B,delta,44,25999,0
4096,1,BA,B,delta,45,28683,1
4096,1,BA,B,delta,46,24196,1
4096,1,BA,B,delta,47,34492,1
4096,1,BA,B,delta,48,26340,1
4096,1,BA,B,delta,49,27451,1
4096,1,BA,B,delta,50,76465,1
4096,1,BA,B,delta,51,27110,1
4096,1,BA,B,delta,52,29254,1
4096,1,BA,B,delta,53,39600,1
4096,1,BA,B,delta,54,26490,1
4096,1,BA,B,delta,55,26420,1
4096,1,BA,B,delta,56,25728,1
4096,1,BA,B,delta,57,25519,1
4096,1,BA,B,delta,58,24097,1
4096,1,BA,B,delta,59,33440,1
4096,1,BA,B,delta,60,26731,1
4096,1,BA,B,delta,61,25868,1
4096,1,BA,B,delta,62,26330,1
4096,1,BA,B,delta,63,27561,1
4096,1,BA,B,delta,64,23706,1
4096,1,BA,B,delta,65,34532,1
4096,1,BA,B,delta,66,25308,1
4096,1,BA,B,delta,67,26931,1
4096,1,BA,B,delta,68,26990,1
4096,1,BA,B,delta,69,25328,1
4096,1,BA,B,delta,70,23445,1
4096,1,BA,B,delta,71,32779,1
4096,1,BA,B,delta,72,25068,1
4096,1,BA,B,delta,73,25859,1
4096,1,BA,B,delta,74,25568,1
4096,1,BA,B,delta,75,25018,1
4096,1,BA,B,delta,76,23084,1
4096,1,BA,B,delta,77,32659,1
4096,1,BA,B,delta,78,25319,1
4096,1,BA,B,delta,79,24967,1
4096,1,BA,B,delta,80,24907,1
4096,1,BA,B,filter,0,390637,0
4096,1,BA,B,filter,1,370416,0
4096,1,BA,B,filter,2,456676,1
4096,1,BA,B,filter,3,356926,1
4096,1,BA,B,filter,4,348494,1
4096,1,BA,B,filter,5,431739,1
4096,1,BA,B,filter,6,400271,1
4096,1,BA,B,filter,7,345279,1
4096,1,BA,B,history,0,843518,1
4096,1,BA,B,history_point,0,227411,1
4096,1,BA,B,insert,0,1472875,0
4096,1,BA,B,insert,1,1366354,0
4096,1,BA,B,insert,2,1249574,1
4096,1,BA,B,insert,3,1368377,1
4096,1,BA,B,insert,4,1065553,1
4096,1,BA,B,insert,5,1786967,1
4096,1,BA,B,insert,6,1504092,1
4096,1,BA,B,insert,7,1301837,1
4096,1,BA,B,inverse,0,2430134,0
4096,1,BA,B,inverse,1,1216739,0
4096,1,BA,B,inverse,2,1305197,1
4096,1,BA,B,inverse,3,1342708,1
4096,1,BA,B,inverse,4,1339054,1
4096,1,BA,B,inverse,5,1246835,1
4096,1,BA,B,inverse,6,1276550,1
4096,1,BA,B,inverse,7,1144321,1
4096,1,BA,B,mixed,0,1562589,0
4096,1,BA,B,mixed,1,1460796,0
4096,1,BA,B,mixed,2,1671253,1
4096,1,BA,B,mixed,3,1271581,1
4096,1,BA,B,mixed,4,1352994,1
4096,1,BA,B,mixed,5,1554067,1
4096,1,BA,B,mixed,6,1549530,1
4096,1,BA,B,mixed,7,1154495,1
4096,1,BA,B,point,0,25228,0
4096,1,BA,B,point,1,29504,0
4096,1,BA,B,point,2,24898,1
4096,1,BA,B,point,3,22274,1
4096,1,BA,B,point,4,27441,1
4096,1,BA,B,point,5,21312,1
4096,1,BA,B,point,6,26029,1
4096,1,BA,B,point,7,23996,1
4096,1,BA,B,redo,0,1428718,0
4096,1,BA,B,redo,1,1553175,0
4096,1,BA,B,redo,2,1545063,1
4096,1,BA,B,redo,3,1249068,1
4096,1,BA,B,redo,4,1207275,1
4096,1,BA,B,redo,5,1646885,1
4096,1,BA,B,redo,6,1146373,1
4096,1,BA,B,redo,7,1114335,1
4096,1,BA,B,reopen,0,34909686,1
4096,1,BA,B,retry,0,24858,0
4096,1,BA,B,retry,1,48473,0
4096,1,BA,B,retry,2,23595,1
4096,1,BA,B,retry,3,28343,1
4096,1,BA,B,retry,4,25709,1
4096,1,BA,B,retry,5,24237,1
4096,1,BA,B,retry,6,23866,1
4096,1,BA,B,retry,7,24266,1
4096,1,BA,B,seed,0,213909777,1
4096,1,BA,B,top,0,468735,0
4096,1,BA,B,top,1,312370,0
4096,1,BA,B,top,2,297046,1
4096,1,BA,B,top,3,411138,1
4096,1,BA,B,top,4,295344,1
4096,1,BA,B,top,5,294673,1
4096,1,BA,B,top,6,296516,1
4096,1,BA,B,top,7,290086,1
4096,1,BA,B,update,0,1650602,0
4096,1,BA,B,update,1,1154085,0
4096,1,BA,B,update,2,1261176,1
4096,1,BA,B,update,3,1315268,1
4096,1,BA,B,update,4,1683190,1
4096,1,BA,B,update,5,1321617,1
4096,1,BA,B,update,6,1214606,1
4096,1,BA,B,update,7,1404152,1
4096,1,BA,B,watch_init,0,2246918,1
4096,1,BA,A,delete,0,1204290,0
4096,1,BA,A,delete,1,1659415,0
4096,1,BA,A,delete,2,1215357,1
4096,1,BA,A,delete,3,1963302,1
4096,1,BA,A,delete,4,1449238,1
4096,1,BA,A,delete,5,1066573,1
4096,1,BA,A,delete,6,1156429,1
4096,1,BA,A,delete,7,1298332,1
4096,1,BA,A,delta,33,48773,0
4096,1,BA,A,delta,34,51077,0
4096,1,BA,A,delta,35,40151,0
4096,1,BA,A,delta,36,28142,0
4096,1,BA,A,delta,37,32098,0
4096,1,BA,A,delta,38,31607,0
4096,1,BA,A,delta,39,32930,0
4096,1,BA,A,delta,40,25108,0
4096,1,BA,A,delta,41,43515,0
4096,1,BA,A,delta,42,33811,0
4096,1,BA,A,delta,43,33250,0
4096,1,BA,A,delta,44,32919,0
4096,1,BA,A,delta,45,32749,1
4096,1,BA,A,delta,46,28433,1
4096,1,BA,A,delta,47,43986,1
4096,1,BA,A,delta,48,31898,1
4096,1,BA,A,delta,49,31738,1
4096,1,BA,A,delta,50,31597,1
4096,1,BA,A,delta,51,32269,1
4096,1,BA,A,delta,52,28313,1
4096,1,BA,A,delta,53,41492,1
4096,1,BA,A,delta,54,31247,1
4096,1,BA,A,delta,55,30285,1
4096,1,BA,A,delta,56,31117,1
4096,1,BA,A,delta,57,30707,1
4096,1,BA,A,delta,58,28613,1
4096,1,BA,A,delta,59,42033,1
4096,1,BA,A,delta,60,29575,1
4096,1,BA,A,delta,61,28493,1
4096,1,BA,A,delta,62,28232,1
4096,1,BA,A,delta,63,26980,1
4096,1,BA,A,delta,64,26990,1
4096,1,BA,A,delta,65,40011,1
4096,1,BA,A,delta,66,28553,1
4096,1,BA,A,delta,67,28853,1
4096,1,BA,A,delta,68,30937,1
4096,1,BA,A,delta,69,30576,1
4096,1,BA,A,delta,70,25959,1
4096,1,BA,A,delta,71,35403,1
4096,1,BA,A,delta,72,25658,1
4096,1,BA,A,delta,73,27200,1
4096,1,BA,A,delta,74,26550,1
4096,1,BA,A,delta,75,26210,1
4096,1,BA,A,delta,76,49144,1
4096,1,BA,A,delta,77,35544,1
4096,1,BA,A,delta,78,26600,1
4096,1,BA,A,delta,79,26820,1
4096,1,BA,A,delta,80,26910,1
4096,1,BA,A,filter,0,605591,0
4096,1,BA,A,filter,1,474213,0
4096,1,BA,A,filter,2,460222,1
4096,1,BA,A,filter,3,358328,1
4096,1,BA,A,filter,4,367483,1
4096,1,BA,A,filter,5,396896,1
4096,1,BA,A,filter,6,342725,1
4096,1,BA,A,filter,7,361203,1
4096,1,BA,A,history,0,775956,1
4096,1,BA,A,history_point,0,244578,1
4096,1,BA,A,insert,0,1690282,0
4096,1,BA,A,insert,1,1394827,0
4096,1,BA,A,insert,2,1351242,1
4096,1,BA,A,insert,3,1378683,1
4096,1,BA,A,insert,4,1162488,1
4096,1,BA,A,insert,5,1244682,1
4096,1,BA,A,insert,6,1235808,1
4096,1,BA,A,insert,7,1441147,1
4096,1,BA,A,inverse,0,1699385,0
4096,1,BA,A,inverse,1,1743051,0
4096,1,BA,A,inverse,2,1985324,1
4096,1,BA,A,inverse,3,1218141,1
4096,1,BA,A,inverse,4,1321788,1
4096,1,BA,A,inverse,5,1289869,1
4096,1,BA,A,inverse,6,1168697,1
4096,1,BA,A,inverse,7,1496910,1
4096,1,BA,A,mixed,0,1415908,0
4096,1,BA,A,mixed,1,2592583,0
4096,1,BA,A,mixed,2,1606154,1
4096,1,BA,A,mixed,3,1354667,1
4096,1,BA,A,mixed,4,1744483,1
4096,1,BA,A,mixed,5,1367035,1
4096,1,BA,A,mixed,6,1507787,1
4096,1,BA,A,mixed,7,2301571,1
4096,1,BA,A,point,0,21953,0
4096,1,BA,A,point,1,29525,0
4096,1,BA,A,point,2,36655,1
4096,1,BA,A,point,3,25939,1
4096,1,BA,A,point,4,30215,1
4096,1,BA,A,point,5,22314,1
4096,1,BA,A,point,6,25558,1
4096,1,BA,A,point,7,25008,1
4096,1,BA,A,redo,0,1664994,0
4096,1,BA,A,redo,1,1386836,0
4096,1,BA,A,redo,2,1703611,1
4096,1,BA,A,redo,3,1451012,1
4096,1,BA,A,redo,4,1150650,1
4096,1,BA,A,redo,5,1370961,1
4096,1,BA,A,redo,6,1352564,1
4096,1,BA,A,redo,7,1906126,1
4096,1,BA,A,reopen,0,35753174,1
4096,1,BA,A,retry,0,28563,0
4096,1,BA,A,retry,1,25389,0
4096,1,BA,A,retry,2,27652,1
4096,1,BA,A,retry,3,29824,1
4096,1,BA,A,retry,4,28452,1
4096,1,BA,A,retry,5,25808,1
4096,1,BA,A,retry,6,28713,1
4096,1,BA,A,retry,7,23546,1
4096,1,BA,A,seed,0,110795779,1
4096,1,BA,A,top,0,302926,0
4096,1,BA,A,top,1,515284,0
4096,1,BA,A,top,2,298429,1
4096,1,BA,A,top,3,328234,1
4096,1,BA,A,top,4,343817,1
4096,1,BA,A,top,5,295985,1
4096,1,BA,A,top,6,326651,1
4096,1,BA,A,top,7,324207,1
4096,1,BA,A,update,0,1217271,0
4096,1,BA,A,update,1,1251511,0
4096,1,BA,A,update,2,1455749,1
4096,1,BA,A,update,3,1377791,1
4096,1,BA,A,update,4,1257100,1
4096,1,BA,A,update,5,1163809,1
4096,1,BA,A,update,6,1559505,1
4096,1,BA,A,update,7,1119313,1
4096,1,BA,A,watch_init,0,1947678,1
4096,2,AB,A,delete,0,1142848,0
4096,2,AB,A,delete,1,1207426,0
4096,2,AB,A,delete,2,1168697,1
4096,2,AB,A,delete,3,1170019,1
4096,2,AB,A,delete,4,1177420,1
4096,2,AB,A,delete,5,1141732,1
4096,2,AB,A,delete,6,1181416,1
4096,2,AB,A,delete,7,1449509,1
4096,2,AB,A,delta,33,48573,0
4096,2,AB,A,delta,34,25519,0
4096,2,AB,A,delta,35,34803,0
4096,2,AB,A,delta,36,27321,0
4096,2,AB,A,delta,37,27562,0
4096,2,AB,A,delta,38,26680,0
4096,2,AB,A,delta,39,28583,0
4096,2,AB,A,delta,40,23756,0
4096,2,AB,A,delta,41,34612,0
4096,2,AB,A,delta,42,26209,0
4096,2,AB,A,delta,43,29745,0
4096,2,AB,A,delta,44,28192,0
4096,2,AB,A,delta,45,28433,1
4096,2,AB,A,delta,46,25849,1
4096,2,AB,A,delta,47,35904,1
4096,2,AB,A,delta,48,26210,1
4096,2,AB,A,delta,49,27592,1
4096,2,AB,A,delta,50,56144,1
4096,2,AB,A,delta,51,30035,1
4096,2,AB,A,delta,52,25559,1
4096,2,AB,A,delta,53,35934,1
4096,2,AB,A,delta,54,27511,1
4096,2,AB,A,delta,55,52839,1
4096,2,AB,A,delta,56,27962,1
4096,2,AB,A,delta,57,27932,1
4096,2,AB,A,delta,58,28352,1
4096,2,AB,A,delta,59,36946,1
4096,2,AB,A,delta,60,27591,1
4096,2,AB,A,delta,61,28272,1
4096,2,AB,A,delta,62,51648,1
4096,2,AB,A,delta,63,28433,1
4096,2,AB,A,delta,64,28553,1
4096,2,AB,A,delta,65,41592,1
4096,2,AB,A,delta,66,27561,1
4096,2,AB,A,delta,67,47862,1
4096,2,AB,A,delta,68,32279,1
4096,2,AB,A,delta,69,30846,1
4096,2,AB,A,delta,70,28763,1
4096,2,AB,A,delta,71,38438,1
4096,2,AB,A,delta,72,28423,1
4096,2,AB,A,delta,73,27742,1
4096,2,AB,A,delta,74,27681,1
4096,2,AB,A,delta,75,49615,1
4096,2,AB,A,delta,76,24777,1
4096,2,AB,A,delta,77,34222,1
4096,2,AB,A,delta,78,25788,1
4096,2,AB,A,delta,79,26110,1
4096,2,AB,A,delta,80,27341,1
4096,2,AB,A,filter,0,454374,0
4096,2,AB,A,filter,1,423577,0
4096,2,AB,A,filter,2,350577,1
4096,2,AB,A,filter,3,388514,1
4096,2,AB,A,filter,4,361794,1
4096,2,AB,A,filter,5,384077,1
4096,2,AB,A,filter,6,446661,1
4096,2,AB,A,filter,7,379451,1
4096,2,AB,A,history,0,921215,1
4096,2,AB,A,history_point,0,259990,1
4096,2,AB,A,insert,0,1874458,0
4096,2,AB,A,insert,1,1362047,0
4096,2,AB,A,insert,2,1737883,1
4096,2,AB,A,insert,3,1465283,1
4096,2,AB,A,insert,4,1422528,1
4096,2,AB,A,insert,5,1531372,1
4096,2,AB,A,insert,6,1326664,1
4096,2,AB,A,insert,7,1249399,1
4096,2,AB,A,inverse,0,1490872,0
4096,2,AB,A,inverse,1,1692755,0
4096,2,AB,A,inverse,2,1387316,1
4096,2,AB,A,inverse,3,1383850,1
4096,2,AB,A,inverse,4,1409469,1
4096,2,AB,A,inverse,5,1355773,1
4096,2,AB,A,inverse,6,1439249,1
4096,2,AB,A,inverse,7,1277691,1
4096,2,AB,A,mixed,0,1420907,0
4096,2,AB,A,mixed,1,1330700,0
4096,2,AB,A,mixed,2,1848158,1
4096,2,AB,A,mixed,3,1575509,1
4096,2,AB,A,mixed,4,1479594,1
4096,2,AB,A,mixed,5,1439915,1
4096,2,AB,A,mixed,6,1313625,1
4096,2,AB,A,mixed,7,1469800,1
4096,2,AB,A,point,0,38718,0
4096,2,AB,A,point,1,20761,0
4096,2,AB,A,point,2,26530,1
4096,2,AB,A,point,3,23906,1
4096,2,AB,A,point,4,29124,1
4096,2,AB,A,point,5,31637,1
4096,2,AB,A,point,6,35594,1
4096,2,AB,A,point,7,26701,1
4096,2,AB,A,redo,0,1330491,0
4096,2,AB,A,redo,1,1613275,0
4096,2,AB,A,redo,2,1604642,1
4096,2,AB,A,redo,3,1348267,1
4096,2,AB,A,redo,4,1335213,1
4096,2,AB,A,redo,5,1530441,1
4096,2,AB,A,redo,6,1395658,1
4096,2,AB,A,redo,7,1355177,1
4096,2,AB,A,reopen,0,34165166,1
4096,2,AB,A,retry,0,27382,0
4096,2,AB,A,retry,1,24147,0
4096,2,AB,A,retry,2,28072,1
4096,2,AB,A,retry,3,25228,1
4096,2,AB,A,retry,4,29565,1
4096,2,AB,A,retry,5,29724,1
4096,2,AB,A,retry,6,28153,1
4096,2,AB,A,retry,7,25138,1
4096,2,AB,A,seed,0,112058402,1
4096,2,AB,A,top,0,317037,0
4096,2,AB,A,top,1,299761,0
4096,2,AB,A,top,2,328614,1
4096,2,AB,A,top,3,305499,1
4096,2,AB,A,top,4,316045,1
4096,2,AB,A,top,5,296055,1
4096,2,AB,A,top,6,313111,1
4096,2,AB,A,top,7,293652,1
4096,2,AB,A,update,0,1371092,0
4096,2,AB,A,update,1,1434617,0
4096,2,AB,A,update,2,1608398,1
4096,2,AB,A,update,3,1240345,1
4096,2,AB,A,update,4,1566380,1
4096,2,AB,A,update,5,1351256,1
4096,2,AB,A,update,6,1368978,1
4096,2,AB,A,update,7,1302509,1
4096,2,AB,A,watch_init,0,2231965,1
4096,2,AB,B,delete,0,1267405,0
4096,2,AB,B,delete,1,1714678,0
4096,2,AB,B,delete,2,1268867,1
4096,2,AB,B,delete,3,1263039,1
4096,2,AB,B,delete,4,1181597,1
4096,2,AB,B,delete,5,1134616,1
4096,2,AB,B,delete,6,1169909,1
4096,2,AB,B,delete,7,1120034,1
4096,2,AB,B,delta,33,44216,0
4096,2,AB,B,delta,34,22494,0
4096,2,AB,B,delta,35,33821,0
4096,2,AB,B,delta,36,26470,0
4096,2,AB,B,delta,37,26740,0
4096,2,AB,B,delta,38,28032,0
4096,2,AB,B,delta,39,27952,0
4096,2,AB,B,delta,40,22844,0
4096,2,AB,B,delta,41,35404,0
4096,2,AB,B,delta,42,27381,0
4096,2,AB,B,delta,43,26049,0
4096,2,AB,B,delta,44,27041,0
4096,2,AB,B,delta,45,55343,1
4096,2,AB,B,delta,46,23695,1
4096,2,AB,B,delta,47,33851,1
4096,2,AB,B,delta,48,28473,1
4096,2,AB,B,delta,49,31688,1
4096,2,AB,B,delta,50,26239,1
4096,2,AB,B,delta,51,27832,1
4096,2,AB,B,delta,52,23425,1
4096,2,AB,B,delta,53,33410,1
4096,2,AB,B,delta,54,24617,1
4096,2,AB,B,delta,55,25508,1
4096,2,AB,B,delta,56,25388,1
4096,2,AB,B,delta,57,25508,1
4096,2,AB,B,delta,58,23536,1
4096,2,AB,B,delta,59,31928,1
4096,2,AB,B,delta,60,25619,1
4096,2,AB,B,delta,61,28172,1
4096,2,AB,B,delta,62,25699,1
4096,2,AB,B,delta,63,26791,1
4096,2,AB,B,delta,64,22064,1
4096,2,AB,B,delta,65,33430,1
4096,2,AB,B,delta,66,25318,1
4096,2,AB,B,delta,67,24617,1
4096,2,AB,B,delta,68,25358,1
4096,2,AB,B,delta,69,25288,1
4096,2,AB,B,delta,70,22735,1
4096,2,AB,B,delta,71,31308,1
4096,2,AB,B,delta,72,24717,1
4096,2,AB,B,delta,73,43335,1
4096,2,AB,B,delta,74,25599,1
4096,2,AB,B,delta,75,25348,1
4096,2,AB,B,delta,76,23205,1
4096,2,AB,B,delta,77,32689,1
4096,2,AB,B,delta,78,24397,1
4096,2,AB,B,delta,79,24617,1
4096,2,AB,B,delta,80,25379,1
4096,2,AB,B,filter,0,347292,0
4096,2,AB,B,filter,1,408133,0
4096,2,AB,B,filter,2,388444,1
4096,2,AB,B,filter,3,378850,1
4096,2,AB,B,filter,4,344708,1
4096,2,AB,B,filter,5,367433,1
4096,2,AB,B,filter,6,441284,1
4096,2,AB,B,filter,7,340402,1
4096,2,AB,B,history,0,788826,1
4096,2,AB,B,history_point,0,246240,1
4096,2,AB,B,insert,0,1468237,0
4096,2,AB,B,insert,1,1265833,0
4096,2,AB,B,insert,2,1216779,1
4096,2,AB,B,insert,3,1645925,1
4096,2,AB,B,insert,4,1257941,1
4096,2,AB,B,insert,5,1149192,1
4096,2,AB,B,insert,6,1178762,1
4096,2,AB,B,insert,7,1207835,1
4096,2,AB,B,inverse,0,1319995,0
4096,2,AB,B,inverse,1,1390420,0
4096,2,AB,B,inverse,2,4444582,1
4096,2,AB,B,inverse,3,1196909,1
4096,2,AB,B,inverse,4,1603881,1
4096,2,AB,B,inverse,5,1136499,1
4096,2,AB,B,inverse,6,1055297,1
4096,2,AB,B,inverse,7,1069318,1
4096,2,AB,B,mixed,0,1303870,0
4096,2,AB,B,mixed,1,1434467,0
4096,2,AB,B,mixed,2,1295618,1
4096,2,AB,B,mixed,3,1283570,1
4096,2,AB,B,mixed,4,1299574,1
4096,2,AB,B,mixed,5,1240585,1
4096,2,AB,B,mixed,6,1182028,1
4096,2,AB,B,mixed,7,1145212,1
4096,2,AB,B,point,0,64857,0
4096,2,AB,B,point,1,30626,0
4096,2,AB,B,point,2,31387,1
4096,2,AB,B,point,3,29625,1
4096,2,AB,B,point,4,26429,1
4096,2,AB,B,point,5,26320,1
4096,2,AB,B,point,6,21312,1
4096,2,AB,B,point,7,23966,1
4096,2,AB,B,redo,0,1335943,0
4096,2,AB,B,redo,1,1313555,0
4096,2,AB,B,redo,2,1453866,1
4096,2,AB,B,redo,3,1212513,1
4096,2,AB,B,redo,4,1406985,1
4096,2,AB,B,redo,5,1123860,1
4096,2,AB,B,redo,6,1232653,1
4096,2,AB,B,redo,7,1356950,1
4096,2,AB,B,reopen,0,32512751,1
4096,2,AB,B,retry,0,25518,0
4096,2,AB,B,retry,1,24006,0
4096,2,AB,B,retry,2,25549,1
4096,2,AB,B,retry,3,24246,1
4096,2,AB,B,retry,4,24487,1
4096,2,AB,B,retry,5,23556,1
4096,2,AB,B,retry,6,23456,1
4096,2,AB,B,retry,7,23345,1
4096,2,AB,B,seed,0,212060902,1
4096,2,AB,B,top,0,292570,0
4096,2,AB,B,top,1,354974,0
4096,2,AB,B,top,2,318569,1
4096,2,AB,B,top,3,294963,1
4096,2,AB,B,top,4,295775,1
4096,2,AB,B,top,5,322675,1
4096,2,AB,B,top,6,348334,1
4096,2,AB,B,top,7,329255,1
4096,2,AB,B,update,0,1418092,0
4096,2,AB,B,update,1,1239454,0
4096,2,AB,B,update,2,1409228,1
4096,2,AB,B,update,3,1191151,1
4096,2,AB,B,update,4,1213014,1
4096,2,AB,B,update,5,1090779,1
4096,2,AB,B,update,6,1064770,1
4096,2,AB,B,update,7,1013213,1
4096,2,AB,B,watch_init,0,2056652,1
4096,3,BA,B,delete,0,3161083,0
4096,3,BA,B,delete,1,63774403,0
4096,3,BA,B,delete,2,1356310,1
4096,3,BA,B,delete,3,1734047,1
4096,3,BA,B,delete,4,1358643,1
4096,3,BA,B,delete,5,1223960,1
4096,3,BA,B,delete,6,1180796,1
4096,3,BA,B,delete,7,1694397,1
4096,3,BA,B,delta,33,422485,0
4096,3,BA,B,delta,34,25959,0
4096,3,BA,B,delta,35,138328,0
4096,3,BA,B,delta,36,927324,0
4096,3,BA,B,delta,37,890108,0
4096,3,BA,B,delta,38,45838,0
4096,3,BA,B,delta,39,38748,0
4096,3,BA,B,delta,40,155704,0
4096,3,BA,B,delta,41,216054,0
4096,3,BA,B,delta,42,3236736,0
4096,3,BA,B,delta,43,203075,0
4096,3,BA,B,delta,44,125609,0
4096,3,BA,B,delta,45,33390,1
4096,3,BA,B,delta,46,114823,1
4096,3,BA,B,delta,47,42464,1
4096,3,BA,B,delta,48,29965,1
4096,3,BA,B,delta,49,31357,1
4096,3,BA,B,delta,50,30296,1
4096,3,BA,B,delta,51,31728,1
4096,3,BA,B,delta,52,28232,1
4096,3,BA,B,delta,53,39930,1
4096,3,BA,B,delta,54,32509,1
4096,3,BA,B,delta,55,30656,1
4096,3,BA,B,delta,56,28243,1
4096,3,BA,B,delta,57,26330,1
4096,3,BA,B,delta,58,23676,1
4096,3,BA,B,delta,59,34722,1
4096,3,BA,B,delta,60,27431,1
4096,3,BA,B,delta,61,26450,1
4096,3,BA,B,delta,62,26690,1
4096,3,BA,B,delta,63,26419,1
4096,3,BA,B,delta,64,25198,1
4096,3,BA,B,delta,65,35303,1
4096,3,BA,B,delta,66,25498,1
4096,3,BA,B,delta,67,47191,1
4096,3,BA,B,delta,68,30225,1
4096,3,BA,B,delta,69,29704,1
4096,3,BA,B,delta,70,27642,1
4096,3,BA,B,delta,71,36985,1
4096,3,BA,B,delta,72,51968,1
4096,3,BA,B,delta,73,29314,1
4096,3,BA,B,delta,74,28973,1
4096,3,BA,B,delta,75,30496,1
4096,3,BA,B,delta,76,29094,1
4096,3,BA,B,delta,77,33190,1
4096,3,BA,B,delta,78,25088,1
4096,3,BA,B,delta,79,25499,1
4096,3,BA,B,delta,80,26440,1
4096,3,BA,B,filter,0,744530,0
4096,3,BA,B,filter,1,667003,0
4096,3,BA,B,filter,2,1376629,1
4096,3,BA,B,filter,3,374383,1
4096,3,BA,B,filter,4,370778,1
4096,3,BA,B,filter,5,353442,1
4096,3,BA,B,filter,6,365069,1
4096,3,BA,B,filter,7,504078,1
4096,3,BA,B,history,0,1050009,1
4096,3,BA,B,history_point,0,1676561,1
4096,3,BA,B,insert,0,5029632,0
4096,3,BA,B,insert,1,3676087,0
4096,3,BA,B,insert,2,2966550,1
4096,3,BA,B,insert,3,1495828,1
4096,3,BA,B,insert,4,1398783,1
4096,3,BA,B,insert,5,1352423,1
4096,3,BA,B,insert,6,1461567,1
4096,3,BA,B,insert,7,1974569,1
4096,3,BA,B,inverse,0,6805242,0
4096,3,BA,B,inverse,1,7852335,0
4096,3,BA,B,inverse,2,1384321,1
4096,3,BA,B,inverse,3,1551101,1
4096,3,BA,B,inverse,4,1314256,1
4096,3,BA,B,inverse,5,1331843,1
4096,3,BA,B,inverse,6,1486255,1
4096,3,BA,B,inverse,7,1528007,1
4096,3,BA,B,mixed,0,2933430,0
4096,3,BA,B,mixed,1,2996025,0
4096,3,BA,B,mixed,2,1891935,1
4096,3,BA,B,mixed,3,1615729,1
4096,3,BA,B,mixed,4,1716530,1
4096,3,BA,B,mixed,5,1807207,1
4096,3,BA,B,mixed,6,1541658,1
4096,3,BA,B,mixed,7,2236602,1
4096,3,BA,B,point,0,430397,0
4096,3,BA,B,point,1,250827,0
4096,3,BA,B,point,2,422435,1
4096,3,BA,B,point,3,30255,1
4096,3,BA,B,point,4,28512,1
4096,3,BA,B,point,5,49905,1
4096,3,BA,B,point,6,28473,1
4096,3,BA,B,point,7,28192,1
4096,3,BA,B,redo,0,2954932,0
4096,3,BA,B,redo,1,2495872,0
4096,3,BA,B,redo,2,1608949,1
4096,3,BA,B,redo,3,1385302,1
4096,3,BA,B,redo,4,1376219,1
4096,3,BA,B,redo,5,1358292,1
4096,3,BA,B,redo,6,1361487,1
4096,3,BA,B,redo,7,2102981,1
4096,3,BA,B,reopen,0,41841067,1
4096,3,BA,B,retry,0,32789,0
4096,3,BA,B,retry,1,39870,0
4096,3,BA,B,retry,2,29004,1
4096,3,BA,B,retry,3,26620,1
4096,3,BA,B,retry,4,25418,1
4096,3,BA,B,retry,5,25839,1
4096,3,BA,B,retry,6,26751,1
4096,3,BA,B,retry,7,27481,1
4096,3,BA,B,seed,0,319401476,1
4096,3,BA,B,top,0,827655,0
4096,3,BA,B,top,1,533252,0
4096,3,BA,B,top,2,861996,1
4096,3,BA,B,top,3,351458,1
4096,3,BA,B,top,4,322335,1
4096,3,BA,B,top,5,356265,1
4096,3,BA,B,top,6,321984,1
4096,3,BA,B,top,7,292349,1
4096,3,BA,B,update,0,3457889,0
4096,3,BA,B,update,1,3404278,0
4096,3,BA,B,update,2,1796471,1
4096,3,BA,B,update,3,1289879,1
4096,3,BA,B,update,4,1371262,1
4096,3,BA,B,update,5,1967117,1
4096,3,BA,B,update,6,1243509,1
4096,3,BA,B,update,7,1720667,1
4096,3,BA,B,watch_init,0,3687635,1
4096,3,BA,A,delete,0,1187366,0
4096,3,BA,A,delete,1,1577371,0
4096,3,BA,A,delete,2,1546946,1
4096,3,BA,A,delete,3,1175687,1
4096,3,BA,A,delete,4,1346174,1
4096,3,BA,A,delete,5,1086513,1
4096,3,BA,A,delete,6,1302378,1
4096,3,BA,A,delete,7,1252072,1
4096,3,BA,A,delta,33,283837,0
4096,3,BA,A,delta,34,25509,0
4096,3,BA,A,delta,35,36395,0
4096,3,BA,A,delta,36,28002,0
4096,3,BA,A,delta,37,28313,0
4096,3,BA,A,delta,38,26990,0
4096,3,BA,A,delta,39,28483,0
4096,3,BA,A,delta,40,24217,0
4096,3,BA,A,delta,41,34411,0
4096,3,BA,A,delta,42,27191,0
4096,3,BA,A,delta,43,27952,0
4096,3,BA,A,delta,44,27632,0
4096,3,BA,A,delta,45,28183,1
4096,3,BA,A,delta,46,27351,1
4096,3,BA,A,delta,47,36125,1
4096,3,BA,A,delta,48,28583,1
4096,3,BA,A,delta,49,28854,1
4096,3,BA,A,delta,50,27341,1
4096,3,BA,A,delta,51,28503,1
4096,3,BA,A,delta,52,24958,1
4096,3,BA,A,delta,53,33771,1
4096,3,BA,A,delta,54,26270,1
4096,3,BA,A,delta,55,27101,1
4096,3,BA,A,delta,56,26860,1
4096,3,BA,A,delta,57,27221,1
4096,3,BA,A,delta,58,25629,1
4096,3,BA,A,delta,59,35143,1
4096,3,BA,A,delta,60,42614,1
4096,3,BA,A,delta,61,26991,1
4096,3,BA,A,delta,62,31528,1
4096,3,BA,A,delta,63,27321,1
4096,3,BA,A,delta,64,24427,1
4096,3,BA,A,delta,65,33510,1
4096,3,BA,A,delta,66,25479,1
4096,3,BA,A,delta,67,25738,1
4096,3,BA,A,delta,68,25878,1
4096,3,BA,A,delta,69,25418,1
4096,3,BA,A,delta,70,23645,1
4096,3,BA,A,delta,71,33300,1
4096,3,BA,A,delta,72,25288,1
4096,3,BA,A,delta,73,26821,1
4096,3,BA,A,delta,74,26170,1
4096,3,BA,A,delta,75,26419,1
4096,3,BA,A,delta,76,28863,1
4096,3,BA,A,delta,77,37095,1
4096,3,BA,A,delta,78,26621,1
4096,3,BA,A,delta,79,25889,1
4096,3,BA,A,delta,80,26049,1
4096,3,BA,A,filter,0,508835,0
4096,3,BA,A,filter,1,407923,0
4096,3,BA,A,filter,2,391990,1
4096,3,BA,A,filter,3,439041,1
4096,3,BA,A,filter,4,383186,1
4096,3,BA,A,filter,5,510527,1
4096,3,BA,A,filter,6,361954,1
4096,3,BA,A,filter,7,362976,1
4096,3,BA,A,history,0,1082507,1
4096,3,BA,A,history_point,0,368574,1
4096,3,BA,A,insert,0,1994730,0
4096,3,BA,A,insert,1,1137981,0
4096,3,BA,A,insert,2,1220655,1
4096,3,BA,A,insert,3,1536810,1
4096,3,BA,A,insert,4,1287135,1
4096,3,BA,A,insert,5,1403941,1
4096,3,BA,A,insert,6,1203249,1
4096,3,BA,A,insert,7,1350220,1
4096,3,BA,A,inverse,0,2033607,0
4096,3,BA,A,inverse,1,1180515,0
4096,3,BA,A,inverse,2,1386414,1
4096,3,BA,A,inverse,3,1483601,1
4096,3,BA,A,inverse,4,1357320,1
4096,3,BA,A,inverse,5,1379725,1
4096,3,BA,A,inverse,6,1193585,1
4096,3,BA,A,inverse,7,1274055,1
4096,3,BA,A,mixed,0,1478803,0
4096,3,BA,A,mixed,1,1332343,0
4096,3,BA,A,mixed,2,1442489,1
4096,3,BA,A,mixed,3,1257200,1
4096,3,BA,A,mixed,4,1876391,1
4096,3,BA,A,mixed,5,1755660,1
4096,3,BA,A,mixed,6,1692555,1
4096,3,BA,A,mixed,7,2731697,1
4096,3,BA,A,point,0,238458,0
4096,3,BA,A,point,1,47692,0
4096,3,BA,A,point,2,21062,1
4096,3,BA,A,point,3,26189,1
4096,3,BA,A,point,4,26831,1
4096,3,BA,A,point,5,31747,1
4096,3,BA,A,point,6,28182,1
4096,3,BA,A,point,7,25128,1
4096,3,BA,A,redo,0,1168447,0
4096,3,BA,A,redo,1,1238462,0
4096,3,BA,A,redo,2,1299684,1
4096,3,BA,A,redo,3,1407967,1
4096,3,BA,A,redo,4,1524111,1
4096,3,BA,A,redo,5,1170560,1
4096,3,BA,A,redo,6,1275438,1
4096,3,BA,A,redo,7,1259504,1
4096,3,BA,A,reopen,0,33952597,1
4096,3,BA,A,retry,0,26790,0
4096,3,BA,A,retry,1,24757,0
4096,3,BA,A,retry,2,29895,1
4096,3,BA,A,retry,3,24507,1
4096,3,BA,A,retry,4,26750,1
4096,3,BA,A,retry,5,25869,1
4096,3,BA,A,retry,6,23055,1
4096,3,BA,A,retry,7,30697,1
4096,3,BA,A,seed,0,122247113,1
4096,3,BA,A,top,0,410507,0
4096,3,BA,A,top,1,384958,0
4096,3,BA,A,top,2,414172,1
4096,3,BA,A,top,3,297788,1
4096,3,BA,A,top,4,293892,1
4096,3,BA,A,top,5,362375,1
4096,3,BA,A,top,6,311068,1
4096,3,BA,A,top,7,312850,1
4096,3,BA,A,update,0,1679625,0
4096,3,BA,A,update,1,1155488,0
4096,3,BA,A,update,2,2588151,1
4096,3,BA,A,update,3,1126954,1
4096,3,BA,A,update,4,1697773,1
4096,3,BA,A,update,5,1271091,1
4096,3,BA,A,update,6,1093173,1
4096,3,BA,A,update,7,1643120,1
4096,3,BA,A,watch_init,0,2240038,1
```
### c1702-c1700/gamma
```csv
run,op,cycle,ns
n4096-p0-cfmd,seed,-1,69318458
n4096-p0-cfmd,join,0,7494508
n4096-p0-cfmd,anti,0,1644743
n4096-p0-cfmd,mixed,0,2232487
n4096-p0-cfmd,join,1,3443668
n4096-p0-cfmd,anti,1,1560326
n4096-p0-cfmd,mixed,1,1544762
n4096-p0-cfmd,join,2,3280261
n4096-p0-cfmd,anti,2,1556650
n4096-p0-cfmd,mixed,2,1232884
n4096-p0-cfmd,join,3,3519521
n4096-p0-cfmd,anti,3,1523070
n4096-p0-cfmd,mixed,3,1412744
n4096-p0-cfmd,join,4,3307363
n4096-p0-cfmd,anti,4,1559354
n4096-p0-cfmd,mixed,4,1269729
n4096-p0-cfmd,join,5,3416647
n4096-p0-cfmd,anti,5,1552845
n4096-p0-cfmd,mixed,5,1384362
n4096-p0-cfmd,join,6,3303747
n4096-p0-cfmd,anti,6,1627517
n4096-p0-cfmd,mixed,6,1470831
n4096-p0-cfmd,join,7,3489817
n4096-p0-cfmd,anti,7,1569299
n4096-p0-cfmd,mixed,7,1670387
n4096-p0-cfmd,reopen,-1,22455521
n4096-p0-cfmd,left,-1,601264
n4096-p0-cfmd,right,-1,228323
n4096-p0-cfmd,final_join,-1,3379241
n4096-p0-cfmd,final_anti,-1,1654287
n4096-p0-cfmd,history_admit,-1,135413
n4096-p0-cfmd,history_left,-1,810880
n4096-p0-cfmd,history_right,-1,268223
n4096-p0-cfmd,history_join,-1,3194823
n4096-p0-cfmd,history_anti,-1,1698053
n4096-p0-cfmd,receipts,-1,38438
n4096-p0-sqlite,seed,-1,70922263
n4096-p0-sqlite,join,0,5285145
n4096-p0-sqlite,anti,0,1553787
n4096-p0-sqlite,mixed,0,1801439
n4096-p0-sqlite,join,1,3615476
n4096-p0-sqlite,anti,1,1593166
n4096-p0-sqlite,mixed,1,1391322
n4096-p0-sqlite,join,2,3406241
n4096-p0-sqlite,anti,2,1511363
n4096-p0-sqlite,mixed,2,1402138
n4096-p0-sqlite,join,3,3452640
n4096-p0-sqlite,anti,3,1765524
n4096-p0-sqlite,mixed,3,1657993
n4096-p0-sqlite,join,4,3452080
n4096-p0-sqlite,anti,4,1911584
n4096-p0-sqlite,mixed,4,1616500
n4096-p0-sqlite,join,5,3516777
n4096-p0-sqlite,anti,5,1702980
n4096-p0-sqlite,mixed,5,1838054
n4096-p0-sqlite,join,6,4083751
n4096-p0-sqlite,anti,6,1558683
n4096-p0-sqlite,mixed,6,1884023
n4096-p0-sqlite,join,7,3402905
n4096-p0-sqlite,anti,7,1774428
n4096-p0-sqlite,mixed,7,1593907
n4096-p0-sqlite,reopen,-1,24406204
n4096-p0-sqlite,left,-1,684619
n4096-p0-sqlite,right,-1,229816
n4096-p0-sqlite,final_join,-1,3113791
n4096-p0-sqlite,final_anti,-1,1605905
n4096-p0-sqlite,history_admit,-1,109235
n4096-p0-sqlite,history_left,-1,855005
n4096-p0-sqlite,history_right,-1,267222
n4096-p0-sqlite,history_join,-1,3210758
n4096-p0-sqlite,history_anti,-1,1791544
n4096-p0-sqlite,receipts,-1,164117
n4096-p1-cfmd,seed,-1,66564616
n4096-p1-cfmd,join,0,4660076
n4096-p1-cfmd,anti,0,1682630
n4096-p1-cfmd,mixed,0,1541428
n4096-p1-cfmd,join,1,3512831
n4096-p1-cfmd,anti,1,1725954
n4096-p1-cfmd,mixed,1,1292693
n4096-p1-cfmd,join,2,3874074
n4096-p1-cfmd,anti,2,1850862
n4096-p1-cfmd,mixed,2,1515068
n4096-p1-cfmd,join,3,3463698
n4096-p1-cfmd,anti,3,1687808
n4096-p1-cfmd,mixed,3,1847909
n4096-p1-cfmd,join,4,3356346
n4096-p1-cfmd,anti,4,1612424
n4096-p1-cfmd,mixed,4,1484281
n4096-p1-cfmd,join,5,3675577
n4096-p1-cfmd,anti,5,1634748
n4096-p1-cfmd,mixed,5,1344922
n4096-p1-cfmd,join,6,3660133
n4096-p1-cfmd,anti,6,1726425
n4096-p1-cfmd,mixed,6,1798254
n4096-p1-cfmd,join,7,3579803
n4096-p1-cfmd,anti,7,1903893
n4096-p1-cfmd,mixed,7,1596289
n4096-p1-cfmd,reopen,-1,22502121
n4096-p1-cfmd,left,-1,577538
n4096-p1-cfmd,right,-1,219009
n4096-p1-cfmd,final_join,-1,3231509
n4096-p1-cfmd,final_anti,-1,1803261
n4096-p1-cfmd,history_admit,-1,103937
n4096-p1-cfmd,history_left,-1,785801
n4096-p1-cfmd,history_right,-1,261293
n4096-p1-cfmd,history_join,-1,3593533
n4096-p1-cfmd,history_anti,-1,1661919
n4096-p1-cfmd,receipts,-1,29885
n4096-p1-sqlite,seed,-1,65424814
n4096-p1-sqlite,join,0,4443340
n4096-p1-sqlite,anti,0,1735840
n4096-p1-sqlite,mixed,0,1718954
n4096-p1-sqlite,join,1,3727404
n4096-p1-sqlite,anti,1,1751794
n4096-p1-sqlite,mixed,1,1624943
n4096-p1-sqlite,join,2,3517849
n4096-p1-sqlite,anti,2,2088570
n4096-p1-sqlite,mixed,2,2010082
n4096-p1-sqlite,join,3,3500493
n4096-p1-sqlite,anti,3,1576531
n4096-p1-sqlite,mixed,3,1530201
n4096-p1-sqlite,join,4,3493352
n4096-p1-sqlite,anti,4,1586495
n4096-p1-sqlite,mixed,4,1367716
n4096-p1-sqlite,join,5,3454384
n4096-p1-sqlite,anti,5,1914098
n4096-p1-sqlite,mixed,5,1340686
n4096-p1-sqlite,join,6,3148494
n4096-p1-sqlite,anti,6,1625574
n4096-p1-sqlite,mixed,6,1265152
n4096-p1-sqlite,join,7,3163556
n4096-p1-sqlite,anti,7,1621789
n4096-p1-sqlite,mixed,7,1222448
n4096-p1-sqlite,reopen,-1,22888782
n4096-p1-sqlite,left,-1,566542
n4096-p1-sqlite,right,-1,229355
n4096-p1-sqlite,final_join,-1,3078128
n4096-p1-sqlite,final_anti,-1,1564362
n4096-p1-sqlite,history_admit,-1,139570
n4096-p1-sqlite,history_left,-1,615145
n4096-p1-sqlite,history_right,-1,250156
n4096-p1-sqlite,history_join,-1,3062624
n4096-p1-sqlite,history_anti,-1,1721158
n4096-p1-sqlite,receipts,-1,28153
n4096-p2-cfmd,seed,-1,63161125
n4096-p2-cfmd,join,0,3868376
n4096-p2-cfmd,anti,0,1808859
n4096-p2-cfmd,mixed,0,1561433
n4096-p2-cfmd,join,1,3394413
n4096-p2-cfmd,anti,1,1553496
n4096-p2-cfmd,mixed,1,1455418
n4096-p2-cfmd,join,2,3328384
n4096-p2-cfmd,anti,2,1586846
n4096-p2-cfmd,mixed,2,1428167
n4096-p2-cfmd,join,3,3273071
n4096-p2-cfmd,anti,3,1721098
n4096-p2-cfmd,mixed,3,2267769
n4096-p2-cfmd,join,4,4248777
n4096-p2-cfmd,anti,4,5301621
n4096-p2-cfmd,mixed,4,8035351
n4096-p2-cfmd,join,5,5875294
n4096-p2-cfmd,anti,5,18966005
n4096-p2-cfmd,mixed,5,41526869
n4096-p2-cfmd,join,6,51758858
n4096-p2-cfmd,anti,6,8351697
n4096-p2-cfmd,mixed,6,73251751
n4096-p2-cfmd,join,7,9597279
n4096-p2-cfmd,anti,7,1985425
n4096-p2-cfmd,mixed,7,5995805
n4096-p2-cfmd,reopen,-1,30688769
n4096-p2-cfmd,left,-1,637378
n4096-p2-cfmd,right,-1,229936
n4096-p2-cfmd,final_join,-1,3161583
n4096-p2-cfmd,final_anti,-1,1546945
n4096-p2-cfmd,history_admit,-1,850308
n4096-p2-cfmd,history_left,-1,771540
n4096-p2-cfmd,history_right,-1,290056
n4096-p2-cfmd,history_join,-1,3517328
n4096-p2-cfmd,history_anti,-1,1810161
n4096-p2-cfmd,receipts,-1,30426
n4096-p2-sqlite,seed,-1,67778551
n4096-p2-sqlite,join,0,6599482
n4096-p2-sqlite,anti,0,2243643
n4096-p2-sqlite,mixed,0,2025846
n4096-p2-sqlite,join,1,4110539
n4096-p2-sqlite,anti,1,1698643
n4096-p2-sqlite,mixed,1,1642559
n4096-p2-sqlite,join,2,3821015
n4096-p2-sqlite,anti,2,1564402
n4096-p2-sqlite,mixed,2,2159697
n4096-p2-sqlite,join,3,4044000
n4096-p2-sqlite,anti,3,1915179
n4096-p2-sqlite,mixed,3,1954433
n4096-p2-sqlite,join,4,3801626
n4096-p2-sqlite,anti,4,1550381
n4096-p2-sqlite,mixed,4,1444281
n4096-p2-sqlite,join,5,3735426
n4096-p2-sqlite,anti,5,3133862
n4096-p2-sqlite,mixed,5,1631212
n4096-p2-sqlite,join,6,3584900
n4096-p2-sqlite,anti,6,1564773
n4096-p2-sqlite,mixed,6,2374891
n4096-p2-sqlite,join,7,3573673
n4096-p2-sqlite,anti,7,1574216
n4096-p2-sqlite,mixed,7,1682766
n4096-p2-sqlite,reopen,-1,23779000
n4096-p2-sqlite,left,-1,580733
n4096-p2-sqlite,right,-1,223947
n4096-p2-sqlite,final_join,-1,3765351
n4096-p2-sqlite,final_anti,-1,1641729
n4096-p2-sqlite,history_admit,-1,150196
n4096-p2-sqlite,history_left,-1,777809
n4096-p2-sqlite,history_right,-1,267162
n4096-p2-sqlite,history_join,-1,3087492
n4096-p2-sqlite,history_anti,-1,1621648
n4096-p2-sqlite,receipts,-1,156726
n4096-p3-cfmd,seed,-1,63419524
n4096-p3-cfmd,join,0,5974011
n4096-p3-cfmd,anti,0,1567617
n4096-p3-cfmd,mixed,0,1432834
n4096-p3-cfmd,join,1,3545551
n4096-p3-cfmd,anti,1,1552314
n4096-p3-cfmd,mixed,1,1224020
n4096-p3-cfmd,join,2,3414283
n4096-p3-cfmd,anti,2,1533606
n4096-p3-cfmd,mixed,2,1265512
n4096-p3-cfmd,join,3,3444048
n4096-p3-cfmd,anti,3,1623631
n4096-p3-cfmd,mixed,3,1559064
n4096-p3-cfmd,join,4,3566643
n4096-p3-cfmd,anti,4,1535338
n4096-p3-cfmd,mixed,4,1431453
n4096-p3-cfmd,join,5,3580904
n4096-p3-cfmd,anti,5,1876291
n4096-p3-cfmd,mixed,5,1465213
n4096-p3-cfmd,join,6,3681415
n4096-p3-cfmd,anti,6,1512284
n4096-p3-cfmd,mixed,6,1311792
n4096-p3-cfmd,join,7,3394985
n4096-p3-cfmd,anti,7,1570722
n4096-p3-cfmd,mixed,7,1310540
n4096-p3-cfmd,reopen,-1,26291067
n4096-p3-cfmd,left,-1,725310
n4096-p3-cfmd,right,-1,226581
n4096-p3-cfmd,final_join,-1,3083396
n4096-p3-cfmd,final_anti,-1,1531202
n4096-p3-cfmd,history_admit,-1,109204
n4096-p3-cfmd,history_left,-1,698480
n4096-p3-cfmd,history_right,-1,274222
n4096-p3-cfmd,history_join,-1,3176906
n4096-p3-cfmd,history_anti,-1,1750893
n4096-p3-cfmd,receipts,-1,28754
n4096-p3-sqlite,seed,-1,68390383
n4096-p3-sqlite,join,0,4425574
n4096-p3-sqlite,anti,0,1560677
n4096-p3-sqlite,mixed,0,1474307
n4096-p3-sqlite,join,1,3539150
n4096-p3-sqlite,anti,1,1579065
n4096-p3-sqlite,mixed,1,1306475
n4096-p3-sqlite,join,2,3243296
n4096-p3-sqlite,anti,2,1596841
n4096-p3-sqlite,mixed,2,1301838
n4096-p3-sqlite,join,3,3261674
n4096-p3-sqlite,anti,3,1553786
n4096-p3-sqlite,mixed,3,1351467
n4096-p3-sqlite,join,4,3441143
n4096-p3-sqlite,anti,4,1535558
n4096-p3-sqlite,mixed,4,1357541
n4096-p3-sqlite,join,5,3284088
n4096-p3-sqlite,anti,5,1542960
n4096-p3-sqlite,mixed,5,1290390
n4096-p3-sqlite,join,6,3377148
n4096-p3-sqlite,anti,6,1547377
n4096-p3-sqlite,mixed,6,1659260
n4096-p3-sqlite,join,7,3567002
n4096-p3-sqlite,anti,7,1520426
n4096-p3-sqlite,mixed,7,1540346
n4096-p3-sqlite,reopen,-1,21890852
n4096-p3-sqlite,left,-1,600142
n4096-p3-sqlite,right,-1,218047
n4096-p3-sqlite,final_join,-1,3041041
n4096-p3-sqlite,final_anti,-1,1568688
n4096-p3-sqlite,history_admit,-1,109795
n4096-p3-sqlite,history_left,-1,688566
n4096-p3-sqlite,history_right,-1,324548
n4096-p3-sqlite,history_join,-1,2984197
n4096-p3-sqlite,history_anti,-1,1628339
n4096-p3-sqlite,receipts,-1,28763
```
