# CONT1159 — native shared PFC3 and multi-axis Uniform FIFO erasure

Canonical V6, Rust 1.100.0 (0ef1bc386 2026-11-09), offline locked jobs 2, test debug=0, codegen units=256, incremental=0. Initial investigation UTC approximately 2026-11-29T21:54:22+00:00; pre-packaging UTC 2026-11-29T22:14:00.665724+00:00; elapsed from recorded investigation start approximately 0:19:38.665724. No gate promotion. PASS653 6/7; ZDM 13/17; I local 11/13, strict 2/10; H 5/10; H06 5/6 scoped, H06e 9/9 scoped, H09 7/8, H10 11/14.

## I-observations: actual PFC3 issuer and replay cutover

`issue_source_native_mixed1159` builds one strict factor-only Forest from pinned physical/B1 A(I64,I64,F64), B(I64,I64), C(I64,I64) Bag scans, A[1]=B[0], B[1]=C[0]. Exactly ordered grouped COUNT and ExactF64Sum(A[2]), grouping by either participating join key (joined column 1 or 4). I64Exact/F64Bitwise only. Independent weighted oracle folds C tail mass, A head count/exact sum, and B class edges, with checked u64 counts and i64 output and exact integer-limb multiplication. No dense product enumeration. Grouping on nonjoin A[0] rejected (V2 test failure; V3 corrected shape to both actual join keys). Native pair admits neither incomplete root order nor unrelated proof owners. Exact same live B1 seal, shared Arc and independently rebuilt complete continuation; foreign unmatched row with identical outputs, split owners, corrupt chain and incomplete pair rejected. Native issue is epoch1/no-prefix. Initial chain certified by exact B1 bag masses compared to pinned physical source, no second factor build (V5). Replay for exact native shape replays authenticated canonical images and deltas through strict factor topology, independent weighted oracle and original PFC3 chain, not dense Plan; existing old explicit Plan API/other old receipt shapes remain supported with their old replay, never used as a fallback on native builder failure. Existing durable PFC3 receipt format unchanged; full physical B1 seal is live-only, not encoded as a full durable roster. Cold reconstruction shares owner across roots. Old PFC3 later-epoch regression retained, but native issuance later-epoch and arbitrary prefix not implemented. Initial cold replay reifies input rows under pre-existing one-million-occurrence cap; not output tuples.

V6 rolling lease: 12/12, three profiles × Building/Staged × two keys. Head 241641 bytes / 231951 work; stale 579051 bytes / 706868 work, each one ticket, unchanged retry/conflict credit, exact final source/target rows and cold retry. V4 failed with Building lease revocation. V6 charges common owner once, both roots' base structural/receipt costs separately, fixed scalar key traversals rather than full query encoding per cell; exact sum limb budget includes cubic mass bound. Existing 1,048,576 work and 8 MiB limits unchanged. These are conservative engineering units, not a proven absolute wall-clock bound or complete measurement of all allocation. Stale process-loss still open. 18/18 same-head SIGKILL/retry across three profiles, two keys, three publication points. N4096 per relation (12,288 input rows), 17,179,869,184 logical occurrences, two exact groups of 8,589,934,592 each. No universal cohort closure.

## H06f: multi-axis historical UniformProduct FIFO coordinate erasure

Active `UniformProductChronology1128::erase_dead_historical_right_coordinates1159` replaces the single-axis method, compacts arbitrary right-axis arity. For each surviving mixed-radix rank interval, project onto each role via floor division by stride, at most two wrapping intervals or full radix. Merge intervals per shared historical axis/role, copy exactly the selected handles in original order and rebase each run's endpoints using interval ranks. Verify preserved mass; order/event frontier/class and original raw handles preserved. One replacement Arc per affected historical axis, allocator-aware Native and Metadata vectors; BTreeMap scratch follows existing untracked map convention. Old snapshots and separately retained signed deltas unchanged, current revision axes untouched. No product expansion. Work visits runs × arity, sorts projected intervals and copies retained coordinates; not bounded writer-pause proof. Exhaustive independent tuple oracle 18,693 pairs of intervals in four mixed-radix configurations, including shared owner, idempotence and current-axis preservation. Three actual runtime profiles: 8192→4096→1→0 mass; checkpoint payload including envelope 65,768→33,000→232→120 bytes, exact raw B1 tuples, signed negative masses, old snapshot, cold/checkpoint/compaction. Physical deletes deliberately target other handles than semantic FIFO victims. No archived B1 retention authority cutover or physical WAL/pin release. PayloadChronology/tree, selective-erasure SIGKILL matrix, historical cut/carry and replacement proof still open. H06f remains partial, no destructive guards removed.

## Remaining obligations

General Forest cohort native producer, original B1 historical/prefix and guarded/mixed/cascade stale process-loss, group commit, larger credit and work bounds; H06f actual Q-live roster to native archive/pin replacement, payload/tree and crash; H05/H08/H09/H10k/m/n and mixed historical Gamma. No SQLite comparison (not measured); no full workspace test suite. No legacy/vendor edits. No new durable format. The new proof shape deliberately excludes arbitrary grouping, self-joins, nonprimitive equivalences and arbitrary topology. Per-domain allocations below do not include all BTreeMap/Arc/global allocations; peak values are process lifetime domain peaks, not phase-local peaks or RSS.

## Changed source paths
- `crates/kernel-plan/src/runtime_impl/bundle/history_index.rs`
- `crates/kernel-plan/src/runtime_impl/bundle/rowless_durable370.rs`
- `crates/kernel-plan/src/runtime_impl/causal_key_product1127.rs`
- `crates/kernel-plan/src/runtime_impl/durable/admission1090.rs`
- `crates/kernel-plan/src/runtime_impl/durable/rowless_runtime371.rs`
- `crates/kernel-plan/src/runtime_impl/plan_factor_source700.rs`
- `crates/kernel-plan/src/tests.rs`
- `crates/kernel-query/src/maintained_plan.rs`
- `crates/kernel-query/src/maintained_plan/continuation_bridge705.rs`
- `crates/kernel-query/src/maintained_plan/source_native_mixed1159.rs`
- `crates/kernel-plan/src/test_parts/cont1159_native_mixed.rs`

## Completed exits
- build base: exit 0
- build v1: exit 0
- build v2: exit 0
- build v3: exit 0
- build v4: exit 0
- build v5: exit 0
- build v6: exit 0
- v1 cont707_native_mixed: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1505 filtered out; finished in 0.86s
- v1 cont706: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1505 filtered out; finished in 0.15s
- v1 cont732: exit 0 — test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1504 filtered out; finished in 9.99s
- v1 cont1158_native_pair: exit 0 — test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 1502 filtered out; finished in 2.48s
- v1 cont1157_native_count: exit 0 — test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 1502 filtered out; finished in 2.30s
- v2 cont1159_native_mixed_storage: exit 101 — test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1507 filtered out; finished in 0.04s
- v2 cont1159_native_mixed_n4096: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1507 filtered out; finished in 2.15s
- v2 cont1158_fifo_erasure: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1507 filtered out; finished in 7.16s
- v2 cont1158_selective_fifo_axis: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1507 filtered out; finished in 0.00s
- v2 cont1126_finite_global_surplus_coordinates: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1507 filtered out; finished in 0.98s
- v2 cont1127_product_archived_lineage: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1507 filtered out; finished in 0.07s
- v3 cont1159_native_mixed_storage_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1510 filtered out; finished in 0.24s
- v3 cont1159_native_mixed_n4096: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1510 filtered out; finished in 2.15s
- v3 cont1159_uniform_marginal_interval_oracle: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1510 filtered out; finished in 0.41s
- v4 cont1159_native_mixed_rolling_lease_matrix: exit 101 — test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1512 filtered out; finished in 0.07s
- v4 cont1159_multi_axis_fifo_runtime_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1512 filtered out; finished in 7.47s
- v4 cont1159_native_mixed_crash_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1512 filtered out; finished in 1.18s
- v5 cont1159_native_mixed_n4096: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1512 filtered out; finished in 4.18s
- v5 cont1159_native_mixed_storage_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1512 filtered out; finished in 0.21s
- v5 cont1159_native_mixed_crash_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1512 filtered out; finished in 1.11s
- v6 cont1159_native_mixed_rolling_lease_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1512 filtered out; finished in 0.81s
- v6 cont1159_native_mixed_n4096: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1512 filtered out; finished in 4.53s
- v6 cont1159_native_mixed_storage_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1512 filtered out; finished in 0.21s
- v6 cont1159_native_mixed_crash_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1512 filtered out; finished in 1.17s
- v6 cont1159_uniform_marginal_interval_oracle: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1512 filtered out; finished in 0.42s
- v6 cont1159_multi_axis_fifo_runtime_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1512 filtered out; finished in 7.82s
- v6 cont1157_native_count: exit 0 — test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 1509 filtered out; finished in 2.15s
- v6 cont1158_native_pair: exit 0 — test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 1509 filtered out; finished in 2.43s
- v6 cont1158_fifo_erasure: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1512 filtered out; finished in 7.08s
- v6 cont1158_selective_fifo_axis: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1512 filtered out; finished in 0.00s
- v6 cont706: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1512 filtered out; finished in 0.16s
- v6 cont707_native_mixed: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1512 filtered out; finished in 0.62s
- v6 cont732: exit 0 — test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1511 filtered out; finished in 9.82s
- v6 cont1126_finite_global_surplus_coordinates: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1512 filtered out; finished in 0.91s
- v6 cont1127_product_archived_lineage: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1512 filtered out; finished in 0.06s
- v6 cont1156_native_carrier_pin_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1512 filtered out; finished in 1.55s
- v6 ingress_i0019: exit 0 — test result: ok. 8 passed; 0 failed; 2 ignored; 0 measured; 1503 filtered out; finished in 27.04s
- v6 parallel_history_: exit 0 — test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 1485 filtered out; finished in 35.14s
- workspace check V6: 0

## V6 case evidence
```text
test tests::cont1159_native_mixed_rolling_lease_matrix ... CONT1159_CHARGE head bytes=241641 work=231951
CONT1159_CHARGE stale bytes=579051 work=706868
CONT1159_PFC3_LEASE mode=0 staged=false group=1 PASS
CONT1159_CHARGE head bytes=241641 work=231951
CONT1159_CHARGE stale bytes=579051 work=706868
CONT1159_PFC3_LEASE mode=0 staged=false group=4 PASS
CONT1159_CHARGE head bytes=241641 work=231951
CONT1159_CHARGE stale bytes=579051 work=706868
CONT1159_PFC3_LEASE mode=0 staged=true group=1 PASS
CONT1159_CHARGE head bytes=241641 work=231951
CONT1159_CHARGE stale bytes=579051 work=706868
CONT1159_PFC3_LEASE mode=0 staged=true group=4 PASS
CONT1159_CHARGE head bytes=241641 work=231951
CONT1159_CHARGE stale bytes=579051 work=706868
CONT1159_PFC3_LEASE mode=1 staged=false group=1 PASS
CONT1159_CHARGE head bytes=241641 work=231951
CONT1159_CHARGE stale bytes=579051 work=706868
CONT1159_PFC3_LEASE mode=1 staged=false group=4 PASS
CONT1159_CHARGE head bytes=241641 work=231951
CONT1159_CHARGE stale bytes=579051 work=706868
CONT1159_PFC3_LEASE mode=1 staged=true group=1 PASS
CONT1159_CHARGE head bytes=241641 work=231951
CONT1159_CHARGE stale bytes=579051 work=706868
CONT1159_PFC3_LEASE mode=1 staged=true group=4 PASS
CONT1159_CHARGE head bytes=241641 work=231951
CONT1159_CHARGE stale bytes=579051 work=706868
CONT1159_PFC3_LEASE mode=2 staged=false group=1 PASS
CONT1159_CHARGE head bytes=241641 work=231951
CONT1159_CHARGE stale bytes=579051 work=706868
CONT1159_PFC3_LEASE mode=2 staged=false group=4 PASS
CONT1159_CHARGE head bytes=241641 work=231951
CONT1159_CHARGE stale bytes=579051 work=706868
CONT1159_PFC3_LEASE mode=2 staged=true group=1 PASS
CONT1159_CHARGE head bytes=241641 work=231951
CONT1159_CHARGE stale bytes=579051 work=706868
CONT1159_PFC3_LEASE mode=2 staged=true group=4 PASS
test tests::cont1159_native_mixed_n4096 ... CONT1159_PFC3 mode=0 n=4096 group=1 mass=17179869184 issuance_ms=129.920 commit_ms=177.020 scratch_requested=0 scratch_live_before=0 scratch_live_after=0 PASS
CONT1159_ALLOC mode=0 n=4096 group=1 domain=persistent requested=10176 live_delta=4352 allocations=34 grows=24 peak_live_process=3447320
CONT1159_ALLOC mode=0 n=4096 group=1 domain=native requested=1344 live_delta=0 allocations=12 grows=0 peak_live_process=1680448
CONT1159_ALLOC mode=0 n=4096 group=1 domain=physical requested=0 live_delta=0 allocations=0 grows=0 peak_live_process=856392
CONT1159_ALLOC mode=0 n=4096 group=1 domain=metadata requested=0 live_delta=0 allocations=0 grows=0 peak_live_process=262144
CONT1159_ALLOC mode=0 n=4096 group=1 domain=value requested=3540672 live_delta=0 allocations=24588 grows=0 peak_live_process=5312
CONT1159_PFC3 mode=0 n=4096 group=4 mass=17179869184 issuance_ms=231.401 commit_ms=167.909 scratch_requested=0 scratch_live_before=0 scratch_live_after=0 PASS
CONT1159_ALLOC mode=0 n=4096 group=4 domain=persistent requested=10176 live_delta=4352 allocations=34 grows=24 peak_live_process=3447320
CONT1159_ALLOC mode=0 n=4096 group=4 domain=native requested=1344 live_delta=0 allocations=12 grows=0 peak_live_process=1680448
CONT1159_ALLOC mode=0 n=4096 group=4 domain=physical requested=0 live_delta=0 allocations=0 grows=0 peak_live_process=1706581
CONT1159_ALLOC mode=0 n=4096 group=4 domain=metadata requested=0 live_delta=0 allocations=0 grows=0 peak_live_process=262144
CONT1159_ALLOC mode=0 n=4096 group=4 domain=value requested=3540672 live_delta=0 allocations=24588 grows=0 peak_live_process=5568
test tests::cont1159_native_mixed_storage_matrix ... CONT1159_PFC3 mode=0 n=4 group=1 mass=16 issuance_ms=2.162 commit_ms=5.668 scratch_requested=0 scratch_live_before=0 scratch_live_after=0 PASS
CONT1159_ALLOC mode=0 n=4 group=1 domain=persistent requested=10176 live_delta=4352 allocations=34 grows=24 peak_live_process=20064
CONT1159_ALLOC mode=0 n=4 group=1 domain=native requested=1344 live_delta=0 allocations=12 grows=0 peak_live_process=13184
CONT1159_ALLOC mode=0 n=4 group=1 domain=physical requested=0 live_delta=0 allocations=0 grows=0 peak_live_process=1619
CONT1159_ALLOC mode=0 n=4 group=1 domain=metadata requested=0 live_delta=0 allocations=0 grows=0 peak_live_process=262144
CONT1159_ALLOC mode=0 n=4 group=1 domain=value requested=4928 live_delta=0 allocations=34 grows=0 peak_live_process=4416
CONT1159_PFC3 mode=0 n=4 group=4 mass=16 issuance_ms=1.383 commit_ms=4.197 scratch_requested=0 scratch_live_before=0 scratch_live_after=0 PASS
CONT1159_ALLOC mode=0 n=4 group=4 domain=persistent requested=10176 live_delta=4352 allocations=34 grows=24 peak_live_process=27832
CONT1159_ALLOC mode=0 n=4 group=4 domain=native requested=1344 live_delta=0 allocations=12 grows=0 peak_live_process=13184
CONT1159_ALLOC mode=0 n=4 group=4 domain=physical requested=0 live_delta=0 allocations=0 grows=0 peak_live_process=3307
CONT1159_ALLOC mode=0 n=4 group=4 domain=metadata requested=0 live_delta=0 allocations=0 grows=0 peak_live_process=262144
CONT1159_ALLOC mode=0 n=4 group=4 domain=value requested=4928 live_delta=0 allocations=34 grows=0 peak_live_process=4672
CONT1159_PFC3 mode=1 n=4 group=1 mass=16 issuance_ms=1.210 commit_ms=4.281 scratch_requested=0 scratch_live_before=0 scratch_live_after=0 PASS
CONT1159_ALLOC mode=1 n=4 group=1 domain=persistent requested=10176 live_delta=4352 allocations=34 grows=24 peak_live_process=27832
CONT1159_ALLOC mode=1 n=4 group=1 domain=native requested=1344 live_delta=0 allocations=12 grows=0 peak_live_process=13184
CONT1159_ALLOC mode=1 n=4 group=1 domain=physical requested=0 live_delta=0 allocations=0 grows=0 peak_live_process=3307
CONT1159_ALLOC mode=1 n=4 group=1 domain=metadata requested=0 live_delta=0 allocations=0 grows=0 peak_live_process=262144
CONT1159_ALLOC mode=1 n=4 group=1 domain=value requested=4928 live_delta=0 allocations=34 grows=0 peak_live_process=4672
CONT1159_PFC3 mode=1 n=4 group=4 mass=16 issuance_ms=1.404 commit_ms=4.375 scratch_requested=0 scratch_live_before=0 scratch_live_after=0 PASS
CONT1159_ALLOC mode=1 n=4 group=4 domain=persistent requested=10176 live_delta=4352 allocations=34 grows=24 peak_live_process=27856
CONT1159_ALLOC mode=1 n=4 group=4 domain=native requested=1344 live_delta=0 allocations=12 grows=0 peak_live_process=13184
CONT1159_ALLOC mode=1 n=4 group=4 domain=physical requested=0 live_delta=0 allocations=0 grows=0 peak_live_process=3307
CONT1159_ALLOC mode=1 n=4 group=4 domain=metadata requested=0 live_delta=0 allocations=0 grows=0 peak_live_process=262144
CONT1159_ALLOC mode=1 n=4 group=4 domain=value requested=4928 live_delta=0 allocations=34 grows=0 peak_live_process=4672
CONT1159_PFC3 mode=2 n=4 group=1 mass=16 issuance_ms=1.339 commit_ms=4.737 scratch_requested=0 scratch_live_before=0 scratch_live_after=0 PASS
CONT1159_ALLOC mode=2 n=4 group=1 domain=persistent requested=10176 live_delta=4352 allocations=34 grows=24 peak_live_process=27856
CONT1159_ALLOC mode=2 n=4 group=1 domain=native requested=1344 live_delta=0 allocations=12 grows=0 peak_live_process=13184
CONT1159_ALLOC mode=2 n=4 group=1 domain=physical requested=0 live_delta=0 allocations=0 grows=0 peak_live_process=3307
CONT1159_ALLOC mode=2 n=4 group=1 domain=metadata requested=0 live_delta=0 allocations=0 grows=0 peak_live_process=262144
CONT1159_ALLOC mode=2 n=4 group=1 domain=value requested=4928 live_delta=0 allocations=34 grows=0 peak_live_process=4672
CONT1159_PFC3 mode=2 n=4 group=4 mass=16 issuance_ms=1.371 commit_ms=4.667 scratch_requested=0 scratch_live_before=0 scratch_live_after=0 PASS
CONT1159_ALLOC mode=2 n=4 group=4 domain=persistent requested=10176 live_delta=4352 allocations=34 grows=24 peak_live_process=27856
CONT1159_ALLOC mode=2 n=4 group=4 domain=native requested=1344 live_delta=0 allocations=12 grows=0 peak_live_process=13184
CONT1159_ALLOC mode=2 n=4 group=4 domain=physical requested=0 live_delta=0 allocations=0 grows=0 peak_live_process=3307
CONT1159_ALLOC mode=2 n=4 group=4 domain=metadata requested=0 live_delta=0 allocations=0 grows=0 peak_live_process=262144
CONT1159_ALLOC mode=2 n=4 group=4 domain=value requested=4928 live_delta=0 allocations=34 grows=0 peak_live_process=4672
CONT1159_PFC3_CRASH mode=0 group=1 point=before_prepare PASS
CONT1159_PFC3_CRASH mode=0 group=1 point=after_prepare PASS
CONT1159_PFC3_CRASH mode=0 group=1 point=after_commit PASS
CONT1159_PFC3_CRASH mode=0 group=4 point=before_prepare PASS
CONT1159_PFC3_CRASH mode=0 group=4 point=after_prepare PASS
CONT1159_PFC3_CRASH mode=0 group=4 point=after_commit PASS
CONT1159_PFC3_CRASH mode=1 group=1 point=before_prepare PASS
CONT1159_PFC3_CRASH mode=1 group=1 point=after_prepare PASS
CONT1159_PFC3_CRASH mode=1 group=1 point=after_commit PASS
CONT1159_PFC3_CRASH mode=1 group=4 point=before_prepare PASS
CONT1159_PFC3_CRASH mode=1 group=4 point=after_prepare PASS
CONT1159_PFC3_CRASH mode=1 group=4 point=after_commit PASS
CONT1159_PFC3_CRASH mode=2 group=1 point=before_prepare PASS
CONT1159_PFC3_CRASH mode=2 group=1 point=after_prepare PASS
CONT1159_PFC3_CRASH mode=2 group=1 point=after_commit PASS
CONT1159_PFC3_CRASH mode=2 group=4 point=before_prepare PASS
CONT1159_PFC3_CRASH mode=2 group=4 point=after_prepare PASS
CONT1159_PFC3_CRASH mode=2 group=4 point=after_commit PASS
test runtime_impl::cont1126_join_coordinate_tests::cont1159_uniform_marginal_interval_oracle ... CONT1159_MARGINAL_ORACLE cases=18693 PASS
test tests::cont1159_multi_axis_fifo_runtime_matrix ... CONT1159_MULTI_AXIS mode=0 bytes=65768/33000/232/120 mass=8192/4096/1/0 PASS
CONT1159_MULTI_AXIS mode=1 bytes=65768/33000/232/120 mass=8192/4096/1/0 PASS
CONT1159_MULTI_AXIS mode=2 bytes=65768/33000/232/120 mass=8192/4096/1/0 PASS
test tests::cont1158_fifo_erasure_runtime_matrix ... CONT1158_ERASURE_RUNTIME mode=0 initial=65728 retained=32960 empty=120 old_snapshot_exact=1 surviving=2048 PASS
CONT1158_ERASURE_RUNTIME mode=1 initial=65728 retained=32960 empty=120 old_snapshot_exact=1 surviving=2048 PASS
CONT1158_ERASURE_RUNTIME mode=2 initial=65728 retained=32960 empty=120 old_snapshot_exact=1 surviving=2048 PASS
test runtime_impl::cont1126_join_coordinate_tests::cont1126_finite_global_surplus_coordinates ... CONT1126_GLOBAL_SURPLUS_ORACLE transitions=19600
```
