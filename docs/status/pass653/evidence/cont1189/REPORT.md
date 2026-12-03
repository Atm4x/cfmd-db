# CONT1189 — persistent order and projected postings cutover

Canonical input CONT1188. Rust 1.100.0; offline locked; jobs 2 workspace check / jobs 1 test; test debug 0, codegen units 256, incremental disabled, 4 GiB cgroup. Start observed UTC 2026-11-30T22:34:21+00:00, evidence cutoff UTC 2026-11-30T22:53:07.101851+00:00, elapsed 0:18:46.101851 before packaging. PASS653 6/7; ZDM 13/17; I strict 2/10; H scoped 5/10. No broad gate promotion.

## Active cutover — canonical B

- `PayloadRole1130`: flat row Vec, stored positional class ranks and key run-end index replaced with allocator-aware `PersistentOrdMap<PayloadOrder1189, PayloadOccurrence1130>` and persistent exact class/key postings (`One` inline, `Many` persistent ordered set). Local order labels use a 64-bit head and fractional suffix in a persistent-allocation Vec. Insertions between surviving labels never renumber survivors. Row identity remains branch + stable handle + raw class; local labels are not serialized, and role equality compares logical sequence (or shared immutable root). `entry_at_rank1189` directly exposes key and value from existing ordered map. No extra flat primary row owner.
- `structural_patch_scan1188`: ordinary certified Carrier/B1 path removes touched old members and inserts touched new members by binary search in the exact source occurrence order; sparse classification and optional branch sentinel preserved. No per-survivor B1 rank lookup or rebuild of primary rows/postings. This is path-local update, NOT proof of end-to-end touched-key complexity.
- `TreeRole1131`: replaces flat projected payload array, raw run-end vector and group position arrays with source Arc, persistent class→projected payload/key map, stable-label postings and per-group aggregate tables. Exact map diff applies only changed scan occurrences, updates touched projected groups; unchanged primary and group pages shared. Full aggregate `all` Vec still cloned; `TreeGroup::finish` may rebuild touched group key weights. Retired raw classes removed after processing all changed occurrences, not during deletion of first member. Other derived role producers still rebuild; old nonstructural keyless quotient has positional Vec and is NOT cut over. Projection validation and old full-role semantic validation remain. Local labels not part of durable encoding; independent cold decode reconstructs fresh labels.
- Updated rank_difference, reduction, tree rank, chronological encoding consumers. Existing distinct producer paths preserved, no SQL route, compatibility shim, factor limit change, legacy/vendor edit or durable format change. Six changed Rust files. Exact source manifest checked on input.

## New oracle and scoped work measurement

`cont1189_persistent_role_oracle_n4096`: 4096 rows, pinned old role, deletion + insertion, then 180 edits with repeated insertion at one gap forcing fractional suffix, 720 checks against independent Vec oracle (postings, prefix rank, key run end, row sequence). Encode/decode checks logical equality with fresh labels. Canonical B: 926/931 primary pages shared, 19 shared class pages, zero shared key map pages (small 7-key map fits a changed page), 7,920 PersistentAllocation requested bytes for initial pair of edits; cumulative requested, not RSS or all-system allocations. A used 128-bit labels, B uses compact 64-bit head. No universal bound on fractional tail growth or reclamation. Sparse Scan oracle four edits preserves exact B1 and cold recovery; issue/commit classification counts unchanged from CONT1188 (4/4, 4/4, 4/4, 6/6 across two materializations). This does not measure total row traversals.

## Performance — real regression, do not claim closure

B initial construction still inserts each row into persistent pages, rather than consuming a private sorted bulk builder. Rank/address consumers still use `PayloadPositionView1189::iter` and per-posting rank conversion into dense numeric positions. The complete typed ordering N4096 B took 71.25s wall, 70.91s CPU; build 1135.824ms, commit 19.102ms, RSS 103560 KiB. A without the projected postings cutover took 10.07s, commit 25.024ms. The B run overlapped other tests; CPU time nonetheless identifies a real problem. Direct ptrace instruction sampling 300 samples over 2.17s during B ordering, symbolized with ELF text bias +0x1000. Among the top 50 recorded instruction addresses (198 samples total), 168 in PayloadOrder1189 comparison, rank_position or child_index; 56% of all 300 samples at least. This is an instruction-level profile, not an unwound call-stack proof. Likely repeated translation of labels to dense positions inside histogram/census and raw run addressing; must eliminate per-posting repeated tree rank traversal, not restore flat persistent owner. Use ordered label/range cursors, direct posting intersection and transient scratch only when justified; measure actual calls, phase and allocator costs. Add consumed sorted bulk construction for initial/cold/derived-role owners. Full role validation remains linear; distinguish private source-issued incremental proof from independent import verification rather than weakening checks. Other open: derived role affected-support propagation; `all` vector, nonstructural keyless quotient, total scratch and universal output-sensitive work, label growth/rebalance. Retained old order is exact but no adversarial bound on labels has been proven. Canonical B chosen for coherent active owner cutover despite this measured regression. No full workspace tests or SQLite comparison.

## Exact tests and exits

Intermediate A cargo library check 0, all-targets 0, test build 0, 11 nonempty target filters all exit 0. First B check exit 101 (three integration compile errors: missing map first_key_value and missing group parameter twice); corrected, B all-targets check 0 and test build 0. No completed test failure on either successful binary. Final B 21 completed nonempty filters, including 15/15 zero-column SIGKILL, three-profile ordering/zero-column/physical Set/FirstWitness/Reduction/TopK migrations. Ordering SIGKILL not repeated in this cycle. Ingress 8 passed / 2 previously ignored; historical recovery 28 passed.
- `b1189-cont1127_` exit 0 — test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 1619 filtered out; finished in 6.80s; WALL=6.80 CPU=5.93 RSS=84008
- `b1189-cont1128_binary_finite_history` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1625 filtered out; finished in 1.31s; WALL=1.32 CPU=1.30 RSS=31828
- `b1189-cont1129_history_copy` exit 0 — test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1624 filtered out; finished in 1.01s; WALL=1.01 CPU=0.99 RSS=57268
- `b1189-cont1129_keyless_finite_history` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1625 filtered out; finished in 3.37s; WALL=3.37 CPU=3.32 RSS=39784
- `b1189-cont1131_tree_signed_fifo_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1625 filtered out; finished in 4.09s; WALL=4.09 CPU=4.07 RSS=46804
- `b1189-cont1132_graph_signed_fifo_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1625 filtered out; finished in 2.27s; WALL=2.27 CPU=2.26 RSS=41112
- `b1189-cont1170_hidden_witness_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1625 filtered out; finished in 9.35s; WALL=9.36 CPU=9.10 RSS=81984
- `b1189-cont1171_reduction_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1625 filtered out; finished in 23.86s; WALL=23.86 CPU=23.65 RSS=83688
- `b1189-cont1177_physical_set_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1625 filtered out; finished in 2.88s; WALL=2.88 CPU=2.72 RSS=78760
- `b1189-cont1178_top_k_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1625 filtered out; finished in 4.63s; WALL=4.63 CPU=4.45 RSS=80104
- `b1189-cont1179_shared_rank_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1625 filtered out; finished in 15.63s; WALL=15.67 CPU=15.43 RSS=131340
- `b1189-cont1185_order_predicate_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1625 filtered out; finished in 92.42s; WALL=92.42 CPU=91.75 RSS=83444
- `b1189-cont1185_order_predicate_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1625 filtered out; finished in 71.25s; WALL=71.25 CPU=70.91 RSS=103560
- `b1189-cont1187_zero_column_composed_migration` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1625 filtered out; finished in 2.53s; WALL=2.53 CPU=2.40 RSS=76932
- `b1189-cont1188_sparse_scan_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1625 filtered out; finished in 1.31s; WALL=1.31 CPU=1.26 RSS=81472
- `b1189-cont1188_zero_column_crash_directory` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1625 filtered out; finished in 3.81s; WALL=3.81 CPU=3.34 RSS=75240
- `b1189-cont1188_zero_column_crash_encrypted` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1625 filtered out; finished in 3.26s; WALL=3.26 CPU=3.09 RSS=75364
- `b1189-cont1188_zero_column_crash_single_file` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1625 filtered out; finished in 3.21s; WALL=3.22 CPU=3.02 RSS=74512
- `b1189-cont1189_persistent_role_oracle_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1625 filtered out; finished in 0.53s; WALL=0.52 CPU=0.52 RSS=34080
- `b1189-ingress_i0019` exit 0 — test result: ok. 8 passed; 0 failed; 2 ignored; 0 measured; 1616 filtered out; finished in 28.47s; WALL=28.47 CPU=24.51 RSS=79636
- `b1189-parallel_history_` exit 0 — test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 1598 filtered out; finished in 34.63s; WALL=34.63 CPU=26.82 RSS=73736

### ABBA on fixed binaries, no parallel tests or compilation

- `abba1189-A1-cont1179_shared_rank_runtime_n4096` exit 0 — WALL=6.81 CPU=6.47 RSS=112896; build_ms=777.704 commit_ms=430.169 native_requested=20130712
- `abba1189-B1-cont1179_shared_rank_runtime_n4096` exit 0 — WALL=13.75 CPU=13.58 RSS=130784; build_ms=1557.991 commit_ms=699.417 native_requested=4601800
- `abba1189-B2-cont1179_shared_rank_runtime_n4096` exit 0 — WALL=14.29 CPU=14.07 RSS=130692; build_ms=1725.809 commit_ms=706.759 native_requested=4601800
- `abba1189-A2-cont1179_shared_rank_runtime_n4096` exit 0 — WALL=6.66 CPU=6.53 RSS=112776; build_ms=679.793 commit_ms=424.948 native_requested=20130712
- `abba1189-control-cont1185_order_predicate_runtime_n4096` exit 0 — WALL=5.66 CPU=5.49 RSS=96104; build_ms=540.865 commit_ms=17.096 native_requested=9728576

| Metric | CONT1188 median | CONT1189 median |
|---|---:|---:|
| wall s | 6.735 | 14.020 |
| CPU s | 6.500 | 13.825 |
| RSS KiB | 112836.000 | 130738.000 |
| build ms | 728.748 | 1641.900 |
| commit ms | 427.558 | 703.088 |
| Native requested bytes at build | 20130712.000 | 4601800.000 |

Separate isolated CONT1188 ordering control: 5.66s wall, 17.096ms commit; B run above was not part of controlled ordering ABBA.

All unchanged PASS653/ZDM/I/H acceptance retained. No gate promoted.
