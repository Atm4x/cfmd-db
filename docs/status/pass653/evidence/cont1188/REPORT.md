# CONT1188 — sealed endpoint reuse and sparse structural scan

Canonical input CONT1187. Rust 1.100.0 (0ef1bc386 2026-11-09); offline locked, workspace all-targets jobs 2, test jobs 1 (4 GiB), test debug 0, codegen units 256, incremental disabled. Start UTC 2026-11-30T22:14:04+00:00, report cutoff UTC 2026-11-30T22:33:32.265905+00:00, elapsed 0:19:28.265905 before packaging. PASS653 6/7; ZDM 13/17; I strict 2/10; H scoped 5/10. No broad gate promotion.

## Active production cutover

- `KeyProductInput1127::capture_pair` reuses the latest complete immutable PayloadChronology endpoint rather than recapturing old physical roots. Previous current root is already admitted at seed/successor/cold reconstruction; only earlier historical epochs are support-pruned. Exact projection, revision, mass and pinned source bounds are checked. Cold `capture`/independent typed checkpoint reconstruction and semantic authority remain. Current revision shell may be rebound after unrelated commits. No new persistent owner, format change or weakened import guard.
- Common `structural_scan_class1188` for full scan and changed-row scan, preserving raw predicates, typed order, atom/class transforms. Ordinary source-issued Carrier edge is passed into structural Bag and NativeSet capture. `structural_touched1188`: exact persistent locator diff (shared-page skip) plus source occurrences of relation Carrier mutations (including same-locator raw updates); verify revision and old membership, sort/deduplicate. `visit_certified_handle1188` borrows the physical row at the B1 locator, independently checks Γ evidence. Cache touched handle list per relation per capture. `structural_patch_scan1188`: evaluate old/new on touched handles only, return exact old Arc if class/membership unchanged, otherwise merge surviving relative order with changed rows at exact new B1 rank, share unchanged class Arcs, finish flat indexes once. Optional branch sentinel preserved. Witness selection is not row-local, and private migration capture has no ordinary Carrier edge; those use the distinct complete capture producer. Nonstructural direct payload producer unchanged except old endpoint reuse and shared root proof. No SQL fallback or compatibility.
- Exact unchanged role roots permit tree/mass reuse and `PayloadRankIndex1130::Empty` with no runs, no rank census. Exact immutable proof (projection, mass, role pointer identity), not digest-only or guessed equality. Existing distinct full rank owners remain. Changed accepted roles still rebuild flat selected rows/rank indexes and may recalculate derived roles; no universal touched-key/output-sensitive, aggregate scratch, dense crossing, or bounded writer-pause proof. Set private atom compaction still rebuilds when budget exceeded; historical pruning and independent recovery may also scan full inputs. No work bound on Carrier issuance, physical locator difference, or full checkpoint is inferred from the scan instrumentation.

Changed Rust files (8):
- `crates/kernel-plan/src/direct_relation_root.rs`
- `crates/kernel-plan/src/runtime_impl/bundle/gamma_pair.rs`
- `crates/kernel-plan/src/runtime_impl/causal_key_product1127.rs`
- `crates/kernel-plan/src/runtime_impl/causal_payload_product1130.rs`
- `crates/kernel-plan/src/runtime_impl/causal_structural_product1134.rs`
- `crates/kernel-plan/src/runtime_impl/owner_types.rs`
- `crates/kernel-plan/src/test_parts/cont1171_native_reduction.rs`
- `crates/kernel-plan/src/test_parts/key_product1127.rs`

## New verification

N4096 sparse source c with 4096 rows, one initially selected, a/b singleton. Two materializations (Bag and native Set Group). Real Directory rowless commit and independent finite/signed B1 FIFO oracle; four edits (rejected Z→Y, admission Y→A, raw A→a with folded ordering but exact output equivalence, mixed retirement+two births). Thread-local test-only counter of calls to structural_scan_class1188; **not full system row visits or allocations**. For unchanged input both owners retain all roles and identical tree Arc. For changed roles check unchanged Arc share, exact positive signed coordinates, negative masses, historical FIFO current coordinates, pinned old snapshot, cold checkpoint/compaction/reopen. No raw owner copied for the unchanged role. Final exact output:
```text
test tests::cont1188_sparse_scan_n4096 ... CONT1188_SPARSE step=0 issue_rows=4 commit_rows=4 reuse=[(3, 3, true), (4, 4, true)] PASS
CONT1188_SPARSE step=1 issue_rows=4 commit_rows=4 reuse=[(2, 3, false), (2, 4, false)] PASS
CONT1188_SPARSE step=2 issue_rows=4 commit_rows=4 reuse=[(2, 3, false), (3, 4, false)] PASS
CONT1188_SPARSE step=3 issue_rows=6 commit_rows=6 reuse=[(2, 3, false), (3, 4, false)] PASS
```

Zero-column 13-root actual migration and SIGKILL across Directory, SingleFile and encrypted SingleFile (five points each). Parent compares independent exact source/target row and historical qualified-coordinate oracles, schema/revision/zero violations, checkpoint, compaction, second reopen. For after_prepare explicit exact recovered PREPARE retirement via existing `retire_recovered_prepare633`; verify same state after ABORT and repeat retirement rejected. Initial A Directory after_prepare cold verification succeeded but attempted checkpoint with unresolved PREPARE was correctly rejected (`historical source chain has noncanonical authority`), exit 101; B and final C verify explicit retirement, no guard change or automatic retirement asserted. A 13/15 unique cases, B 15/15, C 15/15. Old provenance test now accepts valid width-zero Bag product, preserves independent aliases, projection range rejection and native shape assertion. Full cont1127_ regression on final C.

## Controlled ABBA N4096

Sequential isolated runs (A=CONT1187 D binary, B=CONT1188 C binary), no concurrent tests or compilation during these runs. Medians of two observations per variant. Native requested is the original fixture's build allocator census, not cumulative commit bytes. Peak RSS whole test process.

| Workload | Full seconds A→B | Build ms A→B | Commit ms A→B | Native requested bytes A→B | Peak RSS MiB A→B |
|---|---:|---:|---:|---:|---:|
| cont1185_order_predicate_runtime_n4096 | 5.955 → 5.440 | 649.024 → 614.048 | 155.841 → 49.711 | 9728576 → 9728576 | 93.60 → 96.49 |
| cont1179_shared_rank_runtime_n4096 | 7.105 → 6.585 | 744.039 → 761.269 | 682.276 → 411.278 | 20130712 → 20130712 | 109.15 → 111.81 |

- `cont1185_order_predicate_runtime_n4096` ABBA run 1, CONT1187, exit 0: elapsed 5.97 s, build 673.721 ms, commit 164.712 ms, requested 9728576 bytes, peak RSS 93.32 MiB
- `cont1185_order_predicate_runtime_n4096` ABBA run 2, CONT1188, exit 0: elapsed 5.54 s, build 680.927 ms, commit 17.434 ms, requested 9728576 bytes, peak RSS 96.63 MiB
- `cont1185_order_predicate_runtime_n4096` ABBA run 3, CONT1188, exit 0: elapsed 5.34 s, build 547.170 ms, commit 81.988 ms, requested 9728576 bytes, peak RSS 96.35 MiB
- `cont1185_order_predicate_runtime_n4096` ABBA run 4, CONT1187, exit 0: elapsed 5.94 s, build 624.328 ms, commit 146.971 ms, requested 9728576 bytes, peak RSS 93.87 MiB
- `cont1179_shared_rank_runtime_n4096` ABBA run 1, CONT1187, exit 0: elapsed 7.06 s, build 773.162 ms, commit 635.825 ms, requested 20130712 bytes, peak RSS 109.13 MiB
- `cont1179_shared_rank_runtime_n4096` ABBA run 2, CONT1188, exit 0: elapsed 6.53 s, build 756.609 ms, commit 422.309 ms, requested 20130712 bytes, peak RSS 110.29 MiB
- `cont1179_shared_rank_runtime_n4096` ABBA run 3, CONT1188, exit 0: elapsed 6.64 s, build 765.928 ms, commit 400.246 ms, requested 20130712 bytes, peak RSS 113.34 MiB
- `cont1179_shared_rank_runtime_n4096` ABBA run 4, CONT1187, exit 0: elapsed 7.15 s, build 714.916 ms, commit 728.728 ms, requested 20130712 bytes, peak RSS 109.16 MiB

No SQLite comparison or full workspace test suite. New sparse test is not a controlled baseline runtime comparison.

## Actual completed exits

A = sealed old endpoint + initial crash fixture. B = touched scan + exact recovered ABORT test. C = unchanged tree/root/empty signed section + N4096 sparse oracle, canonical. Candidate A failure retained; no empty filter counted. Non-unique across candidates. C 34 nonempty successful target filters; 0 failed completed filters; crash order 15/15 confirmed at cutoff. Test worker processes without marker do not count as extra crash cases. ABBA exits above.

- `build1188c` exit 0: Finished `test` profile [unoptimized] target(s) in 1m 35s
- `check1188c` exit 0: Finished `dev` profile [unoptimized + debuginfo] target(s) in 33.56s
- `build1188b` exit 0: Finished `test` profile [unoptimized] target(s) in 1m 37s
- `check1188b` exit 0: Finished `dev` profile [unoptimized + debuginfo] target(s) in 31.28s
- `build1188a` exit 0: Finished `test` profile [unoptimized] target(s) in 1m 35s
- `check1188a` exit 0: Finished `dev` profile [unoptimized + debuginfo] target(s) in 30.61s
- `a-1188-cont1127_key_product_provenance_checks_independent_columns` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1623 filtered out; finished in 0.00s
- `a-1188-cont1177_physical_set_migration_matrix` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1623 filtered out; finished in 2.98s
- `a-1188-cont1179_shared_rank_runtime_n4096` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1623 filtered out; finished in 7.70s
- `a-1188-cont1185_order_predicate_runtime_n4096` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1623 filtered out; finished in 5.96s
- `a-1188-cont1187_zero_column_composed_migration` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1623 filtered out; finished in 2.38s
- `a-1188-cont1188_zero_column_crash_directory` exit 101: test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1623 filtered out; finished in 2.67s
- `a-1188-cont1188_zero_column_crash_encrypted` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1623 filtered out; finished in 3.42s
- `a-1188-cont1188_zero_column_crash_single_file` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1623 filtered out; finished in 3.56s
- `b-1188-cont1127_key_product_provenance_checks_independent_columns` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1623 filtered out; finished in 0.00s
- `b-1188-cont1171_reduction_migration_matrix` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1623 filtered out; finished in 23.54s
- `b-1188-cont1179_shared_rank_n4096` exit 0: test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 1624 filtered out; finished in 0.00s
- `b-1188-cont1179_shared_rank_runtime_n4096` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1623 filtered out; finished in 7.13s
- `b-1188-cont1185_order_predicate_runtime_n4096` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1623 filtered out; finished in 5.56s
- `b-1188-cont1185_recursive_order_predicate` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1623 filtered out; finished in 0.42s
- `b-1188-cont1187_zero_column_composed_migration` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1623 filtered out; finished in 2.36s
- `b-1188-cont1188_zero_column_crash_directory` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1623 filtered out; finished in 3.37s
- `b-1188-cont1188_zero_column_crash_encrypted` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1623 filtered out; finished in 2.95s
- `b-1188-cont1188_zero_column_crash_single` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1623 filtered out; finished in 2.97s
- `c-1188-cont1127_` exit 0: test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 1618 filtered out; finished in 10.70s
- `c-1188-cont1131_tree_signed_fifo_oracle` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1624 filtered out; finished in 3.29s
- `c-1188-cont1132_graph_signed_fifo_oracle` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1624 filtered out; finished in 1.84s
- `c-1188-cont1133_union_filtered_branch_graph` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1624 filtered out; finished in 0.11s
- `c-1188-cont1133_union_passthrough` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1624 filtered out; finished in 1.89s
- `c-1188-cont1144_folded_storage` exit 0: test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1623 filtered out; finished in 3.05s
- `c-1188-cont1163_recovered_lease_matrix` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1624 filtered out; finished in 0.88s
- `c-1188-cont1168_group_lease_matrix` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1624 filtered out; finished in 0.84s
- `c-1188-cont1170_hidden_witness_migration_matrix` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1624 filtered out; finished in 8.18s
- `c-1188-cont1170_hidden_witness_runtime_n4096` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1624 filtered out; finished in 4.12s
- `c-1188-cont1171_reduction_migration_matrix` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1624 filtered out; finished in 23.99s
- `c-1188-cont1177_physical_set_atom_churn` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1624 filtered out; finished in 0.75s
- `c-1188-cont1177_physical_set_migration_matrix` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1624 filtered out; finished in 2.76s
- `c-1188-cont1178_top_k_migration_matrix` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1624 filtered out; finished in 4.43s
- `c-1188-cont1179_shared_rank_migration_matrix` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1624 filtered out; finished in 66.10s
- `c-1188-cont1180_` exit 0: test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1623 filtered out; finished in 0.18s
- `c-1188-cont1181_` exit 0: test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1623 filtered out; finished in 0.24s
- `c-1188-cont1182_cohort_boundary_oracle` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1624 filtered out; finished in 0.04s
- `c-1188-cont1183_multikey_sparse_n4096` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1624 filtered out; finished in 3.39s
- `c-1188-cont1184_histogram_degenerate_oracle` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1624 filtered out; finished in 0.01s
- `c-1188-cont1185_order_predicate_migration_matrix` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1624 filtered out; finished in 96.09s
- `c-1188-cont1185_recursive_order_predicate` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1624 filtered out; finished in 0.46s
- `c-1188-cont1186_class_select_oracle` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1624 filtered out; finished in 0.28s
- `c-1188-cont1187_fixed_subset_projection_oracle` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1624 filtered out; finished in 0.08s
- `c-1188-cont1187_order_crash_directory` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1624 filtered out; finished in 142.12s
- `c-1188-cont1187_order_crash_encrypted` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1624 filtered out; finished in 142.77s
- `c-1188-cont1187_order_crash_single_file` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1624 filtered out; finished in 141.69s
- `c-1188-cont1187_zero_column_composed_migration` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1624 filtered out; finished in 2.39s
- `c-1188-cont1188_sparse_scan_n4096` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1624 filtered out; finished in 1.80s
- `c-1188-cont1188_zero_column_crash_directory` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1624 filtered out; finished in 4.70s
- `c-1188-cont1188_zero_column_crash_encrypted` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1624 filtered out; finished in 3.57s
- `c-1188-cont1188_zero_column_crash_single_file` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1624 filtered out; finished in 4.64s
- `c-1188-ingress_i0019` exit 0: test result: ok. 8 passed; 0 failed; 2 ignored; 0 measured; 1615 filtered out; finished in 28.77s
- `c-1188-parallel_history_` exit 0: test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 1597 filtered out; finished in 37.52s

### Final unique zero-column SIGKILL evidence
```text
CONT1188_ZERO_COLUMN_CRASH mode=0 point=after_commit PASS
CONT1188_ZERO_COLUMN_CRASH mode=0 point=after_prepare PASS
CONT1188_ZERO_COLUMN_CRASH mode=0 point=before_prepare PASS
CONT1188_ZERO_COLUMN_CRASH mode=0 point=extent_reserved PASS
CONT1188_ZERO_COLUMN_CRASH mode=0 point=extent_staged PASS
CONT1188_ZERO_COLUMN_CRASH mode=1 point=after_commit PASS
CONT1188_ZERO_COLUMN_CRASH mode=1 point=after_prepare PASS
CONT1188_ZERO_COLUMN_CRASH mode=1 point=before_prepare PASS
CONT1188_ZERO_COLUMN_CRASH mode=1 point=extent_reserved PASS
CONT1188_ZERO_COLUMN_CRASH mode=1 point=extent_staged PASS
CONT1188_ZERO_COLUMN_CRASH mode=2 point=after_commit PASS
CONT1188_ZERO_COLUMN_CRASH mode=2 point=after_prepare PASS
CONT1188_ZERO_COLUMN_CRASH mode=2 point=before_prepare PASS
CONT1188_ZERO_COLUMN_CRASH mode=2 point=extent_reserved PASS
CONT1188_ZERO_COLUMN_CRASH mode=2 point=extent_staged PASS
```

### Final unique typed-order SIGKILL evidence
```text
CONT1178_TOP_K_CRASH mode=0 extended_order=true point=after_commit PASS
CONT1178_TOP_K_CRASH mode=0 extended_order=true point=after_prepare PASS
CONT1178_TOP_K_CRASH mode=0 extended_order=true point=before_prepare PASS
CONT1178_TOP_K_CRASH mode=0 extended_order=true point=extent_reserved PASS
CONT1178_TOP_K_CRASH mode=0 extended_order=true point=extent_staged PASS
CONT1178_TOP_K_CRASH mode=1 extended_order=true point=after_commit PASS
CONT1178_TOP_K_CRASH mode=1 extended_order=true point=after_prepare PASS
CONT1178_TOP_K_CRASH mode=1 extended_order=true point=before_prepare PASS
CONT1178_TOP_K_CRASH mode=1 extended_order=true point=extent_reserved PASS
CONT1178_TOP_K_CRASH mode=1 extended_order=true point=extent_staged PASS
CONT1178_TOP_K_CRASH mode=2 extended_order=true point=after_commit PASS
CONT1178_TOP_K_CRASH mode=2 extended_order=true point=after_prepare PASS
CONT1178_TOP_K_CRASH mode=2 extended_order=true point=before_prepare PASS
CONT1178_TOP_K_CRASH mode=2 extended_order=true point=extent_reserved PASS
CONT1178_TOP_K_CRASH mode=2 extended_order=true point=extent_staged PASS
```

## Remaining closure

ZDM #14 remains open: replace flat `PayloadRole1130` rows, class postings and run boundaries with a single persistent ordered rank owner patched by stable B1 handles, with exact affected-key delta and independent cold reconstruction; incremental derived reductions, anti/mux/rank/witness maintenance and chronology must consume that same patch rather than recapturing complete affected factors; prove cumulative scratch/work and source/target dependency closure, including actual rolling migration. Do not equate exact unchanged roles with arbitrary output-sensitive updates, or scoped grammar/cases with universal crossing. Keep original #15–17 and strict I/H obligations. No full workspace suite, no SQLite, no Legacy/vendor changes, no fallback, no old format compatibility.
