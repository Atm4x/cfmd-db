# CONT1258 A — replay/debt retained allocation lifetime recertification

Input experimental CONT1257 B, all input bytes verified. UTC start observed 2026-12-03T02:18:43Z, evidence cutoff 2026-12-03T02:37:28.368225+00:00, elapsed 0:18:45.368225. ZDM 15/17, PASS653 6/7, I strict 2/10, H scoped 5/10. CONT1258 A is the canonical continuation of the scoped replay/debt lifetime cut; no gate promotion.

## Production changes and scope

- Fix CONT1257 premature return of loan escrow while donor roster was live. First donor lends before fund/roster allocation; checked metadata and capacity, subsequent donors must belong to same pool; reserve roster backing while live; cancellation/unwind repays. Commit marks transfer only; off-turn Drop transitions fund to resident, settles later donors, frees roster, then repays first donor. Already-retired donors settle via original pool. Stale candidate must drop private map and allocator handles before loan cancellation. No extra pool or raised cap, no duplicate persistent map.
- Physical debt outer shared Arc header is explicitly layout-charged; private edit clone does not duplicate header charge. Empty debt is None, so full retirement needs no new heap owner. Exact predecessor match uses original Arc identity or both absent. Existing refund/crash boundaries, record credits and original physical debt owner preserved.
- Correct old failing graph/refund test by independently calculating the reachable backing/outer and inner map allocations, outer debt header and fund metadata, assert sole old debt pin owns 984 B; explicitly release that pin and verify zero. No weakening of later exact-cap refund assertions. Prior A 904 B was before this explicit header charge; not an unexplained leak.
- Independent synthetic loan oracle: exact 16 MiB pool, 256 donors x8192 B escrow, 4096 B roster, 184 B resident, competing same-donor 1/4/16 threads, foreign fund, short roster/late unwind, stale donors committed/cancelled, final release zero. Existing independent backing oracle: 10808 B pinned, 9160 B resident, 64 B metadata. Exact-cap graph refund: escrow 127600 B, requested 19000 B, retained 1536 B, stale loan and writer rejected, independent debt and last release pass. 256 record split 128+128: total 5589080 B, prefix 2682136 B, retained 1376 B. These are selected requested layouts, not RSS or complete resident/peak bounds.

## Certification

Rust 1.100.0 stable, offline locked; 4 GiB cgroup; CARGO_INCREMENTAL=0, CARGO_PROFILE_TEST_DEBUG=0, CARGO_PROFILE_TEST_CODEGEN_UNITS=256. Full original harness type check -j2 (kernel-plan --tests, cfmd-runtime, kernel-query, kernel-persistent, kernel-plan/allocation-probe) exit 0. Scoped physical harness -j1 build exit 0, 537 registered; 1314 nonselected registration attributes temporarily removed and restored byte-for-byte. Full kernel-query 417 unit + 4 integration PASS, 21 ignored; kernel-persistent 76 PASS; zero failures. Both independent Query oracles executed separately. No whole-workspace suite.

Physical filters: 47 complete PASS, 0 nonpassing exits (none), 0 missing exits (none). Both original integrated crash matrices 30+42 PASS; 18 small writer cohorts PASS. N4096 all three modes PASS, bootstrap 14107888 B / work 352899; signed work/credit and exact original semantic assertions unchanged. Bootstrap physical revoke/restart, park, recursive/live-reference, compound Rank/Anti/Project and nonidentical forest pass. Heavy exact physical revoke: 3/3 printed profiles; full filter exit 0. No timing comparison claim; concurrent test processes alter scheduling. See actual exits and selected logs below. No gate promotion; #16 must rerun on later final production candidate.

## Remaining closure / limitations

- The selected stable Allocator-aware replay/debt backing is covered, not whole-query resident graph/count/output/source payload. Global Arc header charge is a requested layout and releases during destructor before actual Global free, not literal RSS. Underlying allocator failure is not fault-injected, though cancellation/unwind and admission failures tested. Competing loan oracle is synthetic; original physical exact-cut/stale/recovery tests separately passed. Full overlapping source-dependent resident and scratch bound, actual repeated compare/validation work and independent cold recovery bound compatible with hot acceptance remain open. No artificial fixed 16 MiB cold cap. No cap raise.
- Next concrete cut: existing NonlinearAdmission1107.counts / FiniteQueryPreviewPin1107.counts1255 / PreparedFiniteQueryPreview1107.counts_pin1255 / PreparedSourceCounts1255.next / NonlinearCharge1107.counts and prepare_source_counts1255 in admission1090.rs; use the existing allocator-aware persistent algorithm, current preview reservation owner and insert_replay_map1257 for edited paths, retain exact predecessor and aliases. Initial baseline is source-dependent; account it separately rather than force all resident state into fixed incremental scratch. No duplicate count owner. Production initial_ordered_query1105 uses capture_initial_rows1241 + forest bootstrap; workspace search shows OrderedOccurrenceGraph1105::build and OrderedOccurrenceForest1232::add_initial_rows are only test callsites; do not make test-only generic clone admission a new production gate. Actual canonical comparison/validation work unbounded by structural estimates alone; need source/plan/output-aware finite independent cold resource bound preserving huge factorized mass and the 31x300KiB payload acceptance. No speculative grammar.
- #17 remains: initial/final turn, count/predecessor destruction, epoch archive read/transport, residual pack/encrypt, native append/sync conditional service, exact retry/authority, hostile 1/4/16 Q/I/H writer progress; scoped off-turn loan commit/settlement is not a universal pause/progress proof. No fallback/compatibility, raised caps, unrelated I/H.

## Changed files

All 5292 input manifest entries verified before work; 3 changed, all other entries unchanged, including restored registration files.
- `crates/kernel-plan/src/direct_relation_root.rs`
- `crates/kernel-plan/src/direct_relation_root/physical_debt1114.rs`
- `crates/kernel-query/src/differential_program/ordered_occurrence1105.rs`

## Exact logs (A)

### final-check
```
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 50.25s
	Command being timed: "cargo check --offline --locked -j2 -p kernel-plan --tests -p cfmd-runtime -p kernel-query -p kernel-persistent --features kernel-plan/allocation-probe"
	Maximum resident set size (kbytes): 2281916
EXIT=0
```

### build
```
    Finished `test` profile [unoptimized] target(s) in 2m 11s
	Command being timed: "cargo test --offline --locked -j1 -p kernel-plan --lib --no-run --features allocation-probe"
	Maximum resident set size (kbytes): 3302816
EXIT=0
```

### query-persistent
```
    Finished `test` profile [unoptimized] target(s) in 1m 12s
test result: ok. 76 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 8.03s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 417 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 51.56s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
	Command being timed: "cargo test --offline --locked -j1 -p kernel-query -p kernel-persistent"
	Maximum resident set size (kbytes): 1220720
EXIT=0
```

### loan-oracle
```
CONT1258_LOAN cap=16777216 donors=256 escrow=8192 roster=4096 resident=184 competitors=1/4/16 foreign=true unwind=true stale_commit=true stale_cancel=true released=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 437 filtered out; finished in 0.01s
```

### backing-oracle
```
test differential_program::ordered_occurrence1105::cont1257_replay_backing_lifetime_and_escrow ... CONT1257_BACKING pinned=10808 resident=9160 fund_metadata=64 exact_cap=true stale_repay=true last_pin=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 437 filtered out; finished in 0.00s
```

### c1258-batch-compound (A)
```
START cont1231_compound_rank_one_survivor_query 2026-12-03T02:32:57Z
cont1231_compound_rank_one_survivor_query exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 33.43s 2026-12-03T02:33:30Z
START cont1232_compound_anti_one_survivor_query 2026-12-03T02:33:30Z
cont1232_compound_anti_one_survivor_query exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 34.66s 2026-12-03T02:34:05Z
START cont1229_bilateral_saturated 2026-12-03T02:34:05Z
cont1229_bilateral_saturated exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 0.01s 2026-12-03T02:34:05Z
DONE
```

### c1258-batch-heavy (A)
```
START cont1251_building_exact_physical_revoke 2026-12-03T02:29:52Z
cont1251_building_exact_physical_revoke exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 438.60s 2026-12-03T02:37:11Z
DONE
```

### c1258-batch-large (A)
```
START cont1242_unordered_tree_rolling_n4096 2026-12-03T02:29:52Z
cont1242_unordered_tree_rolling_n4096 exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 134.26s 2026-12-03T02:32:07Z
START cont1115_bootstrap_physical_budget_revokes 2026-12-03T02:32:07Z
cont1115_bootstrap_physical_budget_revokes exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 49.73s 2026-12-03T02:32:56Z
START cont1114_physical_only_budget_parks 2026-12-03T02:32:56Z
cont1114_physical_only_budget_parks exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 51.61s 2026-12-03T02:33:48Z
START cont1233_compound_project_one_survivor_query 2026-12-03T02:33:48Z
cont1233_compound_project_one_survivor_query exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 37.23s 2026-12-03T02:34:25Z
START cont1232_nonidentical_query_forest_rolling 2026-12-03T02:34:25Z
cont1232_nonidentical_query_forest_rolling exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 35.18s 2026-12-03T02:35:00Z
DONE
```

### c1258-batch-original (A)
```
START cont1111_text_query_bootstrap_and_exact_payload 2026-12-03T02:30:46Z
cont1111_text_query_bootstrap_and_exact_payload exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 2.44s 2026-12-03T02:30:49Z
START cont1126_join_crash_matrix 2026-12-03T02:30:49Z
cont1126_join_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 1.41s 2026-12-03T02:30:50Z
START cont1126_join_passthrough_migration 2026-12-03T02:30:50Z
cont1126_join_passthrough_migration exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 1.88s 2026-12-03T02:30:52Z
START cont1126_join_transformed_migration 2026-12-03T02:30:52Z
cont1126_join_transformed_migration exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 1.86s 2026-12-03T02:30:54Z
START cont1127_product_crash_matrix 2026-12-03T02:30:54Z
cont1127_product_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 1.76s 2026-12-03T02:30:56Z
START cont1127_product_passthrough_migration 2026-12-03T02:30:56Z
cont1127_product_passthrough_migration exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 2.19s 2026-12-03T02:30:58Z
START cont1127_product_transformed_migration 2026-12-03T02:30:58Z
cont1127_product_transformed_migration exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 2.34s 2026-12-03T02:31:00Z
START cont1231_aggregate_query_forest_budget 2026-12-03T02:31:00Z
cont1231_aggregate_query_forest_budget exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 2.07s 2026-12-03T02:31:02Z
START cont1234_payload_lease_history 2026-12-03T02:31:02Z
cont1234_payload_lease_history exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 3.12s 2026-12-03T02:31:05Z
DONE
```

### c1258-batch-quick (A)
```
START cont1255_source_counts_sparse_alias_admission 2026-12-03T02:29:52Z
cont1255_source_counts_sparse_alias_admission exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 0.02s 2026-12-03T02:29:52Z
START cont1255_charge_ring_wrap_and_refund 2026-12-03T02:29:52Z
cont1255_charge_ring_wrap_and_refund exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 0.00s 2026-12-03T02:29:52Z
START cont1255_park_releases_preview_before_wait 2026-12-03T02:29:52Z
cont1255_park_releases_preview_before_wait exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 0.00s 2026-12-03T02:29:52Z
START cont1117_live_reference_query_order_and_cold_recovery 2026-12-03T02:29:52Z
cont1117_live_reference_query_order_and_cold_recovery exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 10.32s 2026-12-03T02:30:03Z
START cont1117_live_reference_migration_crash 2026-12-03T02:30:03Z
cont1117_live_reference_migration_crash exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 2.66s 2026-12-03T02:30:05Z
START cont1115_guarded_recursive_query_lease 2026-12-03T02:30:05Z
cont1115_guarded_recursive_query_lease exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 0.73s 2026-12-03T02:30:06Z
START cont1107_nonlinear_multi_query_concurrent_writers 2026-12-03T02:30:06Z
cont1107_nonlinear_multi_query_concurrent_writers exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 2.11s 2026-12-03T02:30:08Z
START cont1108_exact_ingress_rolling_certified_prefixes 2026-12-03T02:30:08Z
cont1108_exact_ingress_rolling_certified_prefixes exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 20.26s 2026-12-03T02:30:28Z
START cont1237_group_off_turn_retry_matrix 2026-12-03T02:30:28Z
cont1237_group_off_turn_retry_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 0.35s 2026-12-03T02:30:29Z
START cont1216_group_building_revocation_matrix 2026-12-03T02:30:29Z
cont1216_group_building_revocation_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 1.09s 2026-12-03T02:30:30Z
START cont1251_building_group_first 2026-12-03T02:30:30Z
cont1251_building_group_first exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 8.24s 2026-12-03T02:30:38Z
START cont1115_bootstrap_revocation_at_actual_boundaries 2026-12-03T02:30:38Z
cont1115_bootstrap_revocation_at_actual_boundaries exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 71.38s 2026-12-03T02:31:50Z
START cont1106_private_graph_stable_placement_and_cold_fifo 2026-12-03T02:31:50Z
cont1106_private_graph_stable_placement_and_cold_fifo exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 1.09s 2026-12-03T02:31:51Z
START cont1241_migration_query_workspace_uses_physical_byte_ceiling 2026-12-03T02:31:51Z
cont1241_migration_query_workspace_uses_physical_byte_ceiling exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 0.00s 2026-12-03T02:31:51Z
START cont1243_building_capture_layout_matches_replay 2026-12-03T02:31:51Z
cont1243_building_capture_layout_matches_replay exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 0.00s 2026-12-03T02:31:51Z
START cont1090_durable_admission_fifo_poison_and_no_barge 2026-12-03T02:31:51Z
cont1090_durable_admission_fifo_poison_and_no_barge exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 0.02s 2026-12-03T02:31:51Z
START cont1091_admission_reservation_cancels_and_bucket_collisions_are_fifo 2026-12-03T02:31:51Z
cont1091_admission_reservation_cancels_and_bucket_collisions_are_fifo exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 0.02s 2026-12-03T02:31:51Z
START cont1115_revoked_lease_cannot_capture_replacement 2026-12-03T02:31:51Z
cont1115_revoked_lease_cannot_capture_replacement exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 0.00s 2026-12-03T02:31:51Z
START cont1098_lease_handoff_cancellation_preserves_ticket_and_one_lane 2026-12-03T02:31:51Z
cont1098_lease_handoff_cancellation_preserves_ticket_and_one_lane exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 0.00s 2026-12-03T02:31:51Z
DONE
```

### c1258-batch-urgent (A)
```
START cont1253_graph_successor_exact_admission 2026-12-03T02:29:52Z
cont1253_graph_successor_exact_admission exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 0.00s 2026-12-03T02:29:52Z
START cont1254_replay_page_boundaries_and_retirement 2026-12-03T02:29:52Z
cont1254_replay_page_boundaries_and_retirement exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 0.01s 2026-12-03T02:29:52Z
START cont1254_stale_replay_after_refund_matrix 2026-12-03T02:29:52Z
cont1254_stale_replay_after_refund_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 8.30s 2026-12-03T02:30:01Z
START cont1236_integrated_source_crash_matrix 2026-12-03T02:30:01Z
cont1236_integrated_source_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 7.83s 2026-12-03T02:30:08Z
START cont1236_integrated_migration_crash_matrix 2026-12-03T02:30:08Z
cont1236_integrated_migration_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 12.74s 2026-12-03T02:30:21Z
START cont1237_group_rolling_writers_matrix 2026-12-03T02:30:21Z
cont1237_group_rolling_writers_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 9.64s 2026-12-03T02:30:31Z
START cont1251_building_exact_single_flight_matrix 2026-12-03T02:30:31Z
cont1251_building_exact_single_flight_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 8.84s 2026-12-03T02:30:40Z
START cont1252_shared_preview_pressure_matrix 2026-12-03T02:30:40Z
cont1252_shared_preview_pressure_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 8.16s 2026-12-03T02:30:48Z
START cont1249_covered_suffix_debt_retires_exact_prefix 2026-12-03T02:30:48Z
cont1249_covered_suffix_debt_retires_exact_prefix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 0.00s 2026-12-03T02:30:48Z
START cont1114_native_page_debt_is_unique_and_refundable 2026-12-03T02:30:48Z
cont1114_native_page_debt_is_unique_and_refundable exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 0.00s 2026-12-03T02:30:48Z
DONE
```

## Selected physical evidence (A)

### cont1231_compound_rank_one_survivor_query
```
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=false mode=0 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=false mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=false mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 33.43s
```

### cont1232_compound_anti_one_survivor_query
```
CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=false projection=false mode=0 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=false projection=false mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=false projection=false mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 34.66s
```

### cont1229_bilateral_saturated
```
CONT1229_BILATERAL_SATURATED unaligned=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 0.01s
```

### cont1251_building_exact_physical_revoke
```
CONT1251_EXACT_REVOKE mode=0 acknowledged_source=true pre_admission_revoke=true same_tx_restart=true cold_compact=true PASS
CONT1251_EXACT_REVOKE mode=1 acknowledged_source=true pre_admission_revoke=true same_tx_restart=true cold_compact=true PASS
CONT1251_EXACT_REVOKE mode=2 acknowledged_source=true pre_admission_revoke=true same_tx_restart=true cold_compact=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 438.60s
```

### cont1242_unordered_tree_rolling_n4096
```
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=0 n=4096 mass=17167292415 groups=4 attempts=3 ms=54902.835 PASS
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=1 n=4096 mass=17167292415 groups=4 attempts=3 ms=32243.766 PASS
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=2 n=4096 mass=17167292415 groups=4 attempts=3 ms=38734.642 PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 134.26s
```

### cont1115_bootstrap_physical_budget_revokes
```
CONT1115_BOOTSTRAP_PHYSICAL mode=0 chunk_bytes=9524874 exact=false writer_completed_before_stage ns=128851536 PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=0 cold_source_and_same_txid_restart PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=1 chunk_bytes=9524874 exact=true writer_completed_before_stage ns=151076757 PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=1 cold_source_and_same_txid_restart PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=2 chunk_bytes=9524874 exact=false writer_completed_before_stage ns=135345383 PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=2 cold_source_and_same_txid_restart PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 49.73s
```

### cont1114_physical_only_budget_parks
```
CONT1114_PHYSICAL_ONLY_PARK mode=0 chunk_bytes=9524874 exact=false staged PASS
CONT1114_PHYSICAL_ONLY_PARK mode=1 chunk_bytes=9524874 exact=true staged PASS
CONT1114_PHYSICAL_ONLY_PARK mode=2 chunk_bytes=9524874 exact=false staged PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 51.61s
```

### cont1233_compound_project_one_survivor_query
```
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=true mode=0 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=true mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=true mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 37.23s
```

### cont1232_nonidentical_query_forest_rolling
```
CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=true projection=false mode=0 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=true projection=false mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=true projection=false mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 35.18s
```

### cont1111_text_query_bootstrap_and_exact_payload
```
CONT1111_TEXT_BOOTSTRAP,0,boot_bytes=6605,exact_bytes=25021,update_delete_bytes=19328,cold_compact,PASS
CONT1111_TEXT_BOOTSTRAP,1,boot_bytes=6605,exact_bytes=25021,update_delete_bytes=19328,cold_compact,PASS
CONT1111_TEXT_BOOTSTRAP,2,boot_bytes=6605,exact_bytes=25021,update_delete_bytes=19328,cold_compact,PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 2.44s
```

### cont1126_join_crash_matrix
```
CONT1126_JOIN_CRASH mode=0 point=extent_reserved PASS
CONT1126_JOIN_CRASH mode=0 point=extent_staged PASS
CONT1126_JOIN_CRASH mode=0 point=before_prepare PASS
CONT1126_JOIN_CRASH mode=0 point=after_prepare PASS
CONT1126_JOIN_CRASH mode=0 point=after_commit PASS
CONT1126_JOIN_CRASH mode=1 point=extent_reserved PASS
CONT1126_JOIN_CRASH mode=1 point=extent_staged PASS
CONT1126_JOIN_CRASH mode=1 point=before_prepare PASS
CONT1126_JOIN_CRASH mode=1 point=after_prepare PASS
CONT1126_JOIN_CRASH mode=1 point=after_commit PASS
CONT1126_JOIN_CRASH mode=2 point=extent_reserved PASS
CONT1126_JOIN_CRASH mode=2 point=extent_staged PASS
CONT1126_JOIN_CRASH mode=2 point=before_prepare PASS
CONT1126_JOIN_CRASH mode=2 point=after_prepare PASS
CONT1126_JOIN_CRASH mode=2 point=after_commit PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 1.41s
```

### cont1126_join_passthrough_migration
```
CONT1126_DIRECT_JOIN mode=0 staged=false passthrough=true two_queries retry=2 cold=2 PASS
CONT1126_DIRECT_JOIN mode=0 staged=true passthrough=true two_queries retry=2 cold=2 PASS
CONT1126_DIRECT_JOIN mode=1 staged=false passthrough=true two_queries retry=2 cold=2 PASS
CONT1126_DIRECT_JOIN mode=1 staged=true passthrough=true two_queries retry=2 cold=2 PASS
CONT1126_DIRECT_JOIN mode=2 staged=false passthrough=true two_queries retry=2 cold=2 PASS
CONT1126_DIRECT_JOIN mode=2 staged=true passthrough=true two_queries retry=2 cold=2 PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 1.88s
```

### cont1126_join_transformed_migration
```
CONT1126_DIRECT_JOIN mode=0 staged=false passthrough=false two_queries retry=2 cold=2 PASS
CONT1126_DIRECT_JOIN mode=0 staged=true passthrough=false two_queries retry=2 cold=2 PASS
CONT1126_DIRECT_JOIN mode=1 staged=false passthrough=false two_queries retry=2 cold=2 PASS
CONT1126_DIRECT_JOIN mode=1 staged=true passthrough=false two_queries retry=2 cold=2 PASS
CONT1126_DIRECT_JOIN mode=2 staged=false passthrough=false two_queries retry=2 cold=2 PASS
CONT1126_DIRECT_JOIN mode=2 staged=true passthrough=false two_queries retry=2 cold=2 PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 1.86s
```

### cont1127_product_crash_matrix
```
CONT1127_PRODUCT_CRASH mode=0 point=extent_reserved binary=false nary=false multi=false cyclic=false PASS
CONT1127_PRODUCT_CRASH mode=0 point=extent_staged binary=false nary=false multi=false cyclic=false PASS
CONT1127_PRODUCT_CRASH mode=0 point=before_prepare binary=false nary=false multi=false cyclic=false PASS
CONT1127_PRODUCT_CRASH mode=0 point=after_prepare binary=false nary=false multi=false cyclic=false PASS
CONT1127_PRODUCT_CRASH mode=0 point=after_commit binary=false nary=false multi=false cyclic=false PASS
CONT1127_PRODUCT_CRASH mode=1 point=extent_reserved binary=false nary=false multi=false cyclic=false PASS
CONT1127_PRODUCT_CRASH mode=1 point=extent_staged binary=false nary=false multi=false cyclic=false PASS
CONT1127_PRODUCT_CRASH mode=1 point=before_prepare binary=false nary=false multi=false cyclic=false PASS
CONT1127_PRODUCT_CRASH mode=1 point=after_prepare binary=false nary=false multi=false cyclic=false PASS
CONT1127_PRODUCT_CRASH mode=1 point=after_commit binary=false nary=false multi=false cyclic=false PASS
CONT1127_PRODUCT_CRASH mode=2 point=extent_reserved binary=false nary=false multi=false cyclic=false PASS
CONT1127_PRODUCT_CRASH mode=2 point=extent_staged binary=false nary=false multi=false cyclic=false PASS
CONT1127_PRODUCT_CRASH mode=2 point=before_prepare binary=false nary=false multi=false cyclic=false PASS
CONT1127_PRODUCT_CRASH mode=2 point=after_prepare binary=false nary=false multi=false cyclic=false PASS
CONT1127_PRODUCT_CRASH mode=2 point=after_commit binary=false nary=false multi=false cyclic=false PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 1.76s
```

### cont1127_product_passthrough_migration
```
CONT1128_KEY_PRODUCT mode=0 staged=false passthrough=true payload=false binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=0 staged=true passthrough=true payload=false binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=1 staged=false passthrough=true payload=false binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=1 staged=true passthrough=true payload=false binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=2 staged=false passthrough=true payload=false binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=2 staged=true passthrough=true payload=false binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 2.19s
```

### cont1127_product_transformed_migration
```
CONT1128_KEY_PRODUCT mode=0 staged=false passthrough=false payload=false binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=0 staged=true passthrough=false payload=false binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=1 staged=false passthrough=false payload=false binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=1 staged=true passthrough=false payload=false binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=2 staged=false passthrough=false payload=false binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=2 staged=true passthrough=false payload=false binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 2.34s
```

### cont1231_aggregate_query_forest_budget
```
CONT1231_AGGREGATE_FOREST distinct_roots=65 duplicate_roots=1 aggregate_rejected=true source_unchanged=true cold=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 2.07s
```

### cont1234_payload_lease_history
```
CONT1234_PAYLOAD_LEASE mode=0 exact_bytes=51306 cold_historical=PASS
CONT1234_PAYLOAD_LEASE mode=1 exact_bytes=51306 cold_historical=PASS
CONT1234_PAYLOAD_LEASE mode=2 exact_bytes=51306 cold_historical=PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 3.12s
```

### cont1255_source_counts_sparse_alias_admission
```
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 0.02s
```

### cont1255_charge_ring_wrap_and_refund
```
CONT1255_CHARGE_RING records=384 refunded=128+256 wrapped=true integer_wrap=true stale_append=true stale_refund=true no_growth=true credit_exact=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 0.00s
```

### cont1255_park_releases_preview_before_wait
```
CONT1255_PARK_RELEASE reserved_before=4096 reserved_parked=0 ticket_preserved=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 0.00s
```

### cont1117_live_reference_query_order_and_cold_recovery
```
CONT1117_POST_CUTOVER_LIFECYCLE mode=0 create/delete/reject/cold PASS
CONT1117_LIVE_QUERY mode=0 kind=0 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=0 kind=1 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=0 kind=2 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=0 kind=3 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=0 kind=4 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=0 kind=5 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=0 kind=6 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=0 kind=7 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=0 kind=8 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=0 kind=9 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=0 kind=10 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=0 kind=11 stable_postings cold PASS
CONT1117_POST_CUTOVER_LIFECYCLE mode=1 create/delete/reject/cold PASS
CONT1117_LIVE_QUERY mode=1 kind=0 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=1 kind=1 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=1 kind=2 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=1 kind=3 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=1 kind=4 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=1 kind=5 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=1 kind=6 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=1 kind=7 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=1 kind=8 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=1 kind=9 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=1 kind=10 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=1 kind=11 stable_postings cold PASS
CONT1117_POST_CUTOVER_LIFECYCLE mode=2 create/delete/reject/cold PASS
CONT1117_LIVE_QUERY mode=2 kind=0 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=2 kind=1 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=2 kind=2 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=2 kind=3 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=2 kind=4 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=2 kind=5 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=2 kind=6 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=2 kind=7 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=2 kind=8 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=2 kind=9 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=2 kind=10 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=2 kind=11 stable_postings cold PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 10.32s
```

### cont1117_live_reference_migration_crash
```
CONT1117_LIVE_CRASH mode=0 kind=0 point=extent_reserved PASS
CONT1117_LIVE_CRASH mode=0 kind=0 point=extent_staged PASS
CONT1117_LIVE_CRASH mode=0 kind=0 point=before_prepare PASS
CONT1117_LIVE_CRASH mode=0 kind=0 point=after_prepare PASS
CONT1117_LIVE_CRASH mode=0 kind=0 point=after_commit PASS
CONT1117_LIVE_CRASH mode=0 kind=9 point=extent_reserved PASS
CONT1117_LIVE_CRASH mode=0 kind=9 point=extent_staged PASS
CONT1117_LIVE_CRASH mode=0 kind=9 point=before_prepare PASS
CONT1117_LIVE_CRASH mode=0 kind=9 point=after_prepare PASS
CONT1117_LIVE_CRASH mode=0 kind=9 point=after_commit PASS
CONT1117_LIVE_CRASH mode=1 kind=0 point=extent_reserved PASS
CONT1117_LIVE_CRASH mode=1 kind=0 point=extent_staged PASS
CONT1117_LIVE_CRASH mode=1 kind=0 point=before_prepare PASS
CONT1117_LIVE_CRASH mode=1 kind=0 point=after_prepare PASS
CONT1117_LIVE_CRASH mode=1 kind=0 point=after_commit PASS
CONT1117_LIVE_CRASH mode=1 kind=9 point=extent_reserved PASS
CONT1117_LIVE_CRASH mode=1 kind=9 point=extent_staged PASS
CONT1117_LIVE_CRASH mode=1 kind=9 point=before_prepare PASS
CONT1117_LIVE_CRASH mode=1 kind=9 point=after_prepare PASS
CONT1117_LIVE_CRASH mode=1 kind=9 point=after_commit PASS
CONT1117_LIVE_CRASH mode=2 kind=0 point=extent_reserved PASS
CONT1117_LIVE_CRASH mode=2 kind=0 point=extent_staged PASS
CONT1117_LIVE_CRASH mode=2 kind=0 point=before_prepare PASS
CONT1117_LIVE_CRASH mode=2 kind=0 point=after_prepare PASS
CONT1117_LIVE_CRASH mode=2 kind=0 point=after_commit PASS
CONT1117_LIVE_CRASH mode=2 kind=9 point=extent_reserved PASS
CONT1117_LIVE_CRASH mode=2 kind=9 point=extent_staged PASS
CONT1117_LIVE_CRASH mode=2 kind=9 point=before_prepare PASS
CONT1117_LIVE_CRASH mode=2 kind=9 point=after_prepare PASS
CONT1117_LIVE_CRASH mode=2 kind=9 point=after_commit PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 2.66s
```

### cont1115_guarded_recursive_query_lease
```
CONT1115_RECURSIVE_QUERY mode=0 guarded_list_distinct_union finite_exact cold_history PASS
CONT1115_RECURSIVE_QUERY mode=1 guarded_list_distinct_union finite_exact cold_history PASS
CONT1115_RECURSIVE_QUERY mode=2 guarded_list_distinct_union finite_exact cold_history PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 0.73s
```

### cont1107_nonlinear_multi_query_concurrent_writers
```
CONT1107_MULTI_QUERY,0,1,PASS
CONT1107_MULTI_QUERY,0,4,PASS
CONT1107_MULTI_QUERY,0,16,PASS
CONT1107_MULTI_QUERY,1,1,PASS
CONT1107_MULTI_QUERY,1,4,PASS
CONT1107_MULTI_QUERY,1,16,PASS
CONT1107_MULTI_QUERY,2,1,PASS
CONT1107_MULTI_QUERY,2,4,PASS
CONT1107_MULTI_QUERY,2,16,PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 2.11s
```

### cont1108_exact_ingress_rolling_certified_prefixes
```
CONT1108_LEASE_LIFECYCLE,0,activation_stale,retirement_commit,cancelled_twice,PASS
CONT1108_PREFIX,0,0,writer_elapsed_ns=6313918,PASS
CONT1108_PREFIX,0,1,writer_elapsed_ns=4899949,PASS
CONT1108_PREFIX,0,2,writer_elapsed_ns=5920273,PASS
CONT1108_ROLLING,0,n=4096,three_exact_prefixes,cold_compact,PASS
CONT1108_LEASE_LIFECYCLE,1,activation_stale,retirement_commit,cancelled_twice,PASS
CONT1108_PREFIX,1,0,writer_elapsed_ns=6137956,PASS
CONT1108_PREFIX,1,1,writer_elapsed_ns=5542734,PASS
CONT1108_PREFIX,1,2,writer_elapsed_ns=2962735,PASS
CONT1108_ROLLING,1,n=4096,three_exact_prefixes,cold_compact,PASS
CONT1108_LEASE_LIFECYCLE,2,activation_stale,retirement_commit,cancelled_twice,PASS
CONT1108_PREFIX,2,0,writer_elapsed_ns=5647638,PASS
CONT1108_PREFIX,2,1,writer_elapsed_ns=4632983,PASS
CONT1108_PREFIX,2,2,writer_elapsed_ns=4190927,PASS
CONT1108_ROLLING,2,n=4096,three_exact_prefixes,cold_compact,PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 20.26s
```

### cont1237_group_off_turn_retry_matrix
```
CONT1237_OFF_TURN_RETRY mode=0 same_intent=true PASS
CONT1237_OFF_TURN_RETRY mode=1 same_intent=false PASS
CONT1237_OFF_TURN_RETRY mode=1 same_intent=true PASS
CONT1237_OFF_TURN_RETRY mode=2 same_intent=false PASS
CONT1237_OFF_TURN_RETRY mode=2 same_intent=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 0.35s
```

### cont1216_group_building_revocation_matrix
```
CONT1216_BUILDING_REVOCATION mode=0 exact_prefix_refund=true reissue=true PASS
CONT1216_BUILDING_REVOCATION mode=1 exact_prefix_refund=true reissue=true PASS
CONT1216_BUILDING_REVOCATION mode=2 exact_prefix_refund=true reissue=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 1.09s
```

### cont1251_building_group_first
```
CONT1251_GROUP_FIRST mode=0 builds=1 rejected_prefix=true exact_before_stage=true whole_retry=true cold_compact=true covered=(true, 504688, 2496) PASS
CONT1251_GROUP_FIRST mode=1 builds=1 rejected_prefix=true exact_before_stage=true whole_retry=true cold_compact=true covered=(true, 504688, 2496) PASS
CONT1251_GROUP_FIRST mode=2 builds=1 rejected_prefix=true exact_before_stage=true whole_retry=true cold_compact=true covered=(true, 504688, 2496) PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 8.24s
```

### cont1115_bootstrap_revocation_at_actual_boundaries
```
CONT1115_BOOTSTRAP_BOUNDARY mode=0 point=before_build source_committed_before_owner_resumed ns=251566801 PASS
CONT1115_BOOTSTRAP_RESTART mode=0 point=before_build cold_compact PASS
CONT1115_BOOTSTRAP_BOUNDARY mode=0 point=extent_reserved source_committed_before_owner_resumed ns=221237224 PASS
CONT1115_BOOTSTRAP_RESTART mode=0 point=extent_reserved cold_compact PASS
CONT1115_BOOTSTRAP_BOUNDARY mode=0 point=extent_partial source_committed_before_owner_resumed ns=179808303 PASS
CONT1115_BOOTSTRAP_RESTART mode=0 point=extent_partial cold_compact PASS
CONT1115_BOOTSTRAP_BOUNDARY mode=1 point=before_build source_committed_before_owner_resumed ns=270791862 PASS
CONT1115_BOOTSTRAP_RESTART mode=1 point=before_build cold_compact PASS
CONT1115_BOOTSTRAP_BOUNDARY mode=1 point=extent_reserved source_committed_before_owner_resumed ns=214873554 PASS
CONT1115_BOOTSTRAP_RESTART mode=1 point=extent_reserved cold_compact PASS
CONT1115_BOOTSTRAP_BOUNDARY mode=1 point=extent_partial source_committed_before_owner_resumed ns=391253431 PASS
CONT1115_BOOTSTRAP_RESTART mode=1 point=extent_partial cold_compact PASS
CONT1115_BOOTSTRAP_BOUNDARY mode=2 point=before_build source_committed_before_owner_resumed ns=547929779 PASS
CONT1115_BOOTSTRAP_RESTART mode=2 point=before_build cold_compact PASS
CONT1115_BOOTSTRAP_BOUNDARY mode=2 point=extent_reserved source_committed_before_owner_resumed ns=235841114 PASS
CONT1115_BOOTSTRAP_RESTART mode=2 point=extent_reserved cold_compact PASS
CONT1115_BOOTSTRAP_BOUNDARY mode=2 point=extent_partial source_committed_before_owner_resumed ns=246530268 PASS
CONT1115_BOOTSTRAP_RESTART mode=2 point=extent_partial cold_compact PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 71.38s
```

### cont1106_private_graph_stable_placement_and_cold_fifo
```
CONT1112_PLACEMENT_ORACLE transitions=210 windows=74 barriers=39 PASS
CONT1106_PRIVATE_PLACEMENT,transitions=210,middle=74,moves=20,removals=132,PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 1.09s
```

### cont1241_migration_query_workspace_uses_physical_byte_ceiling
```
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 0.00s
```

### cont1243_building_capture_layout_matches_replay
```
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 0.00s
```

### cont1090_durable_admission_fifo_poison_and_no_barge
```
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 0.02s
```

### cont1091_admission_reservation_cancels_and_bucket_collisions_are_fifo
```
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 0.02s
```

### cont1115_revoked_lease_cannot_capture_replacement
```
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 0.00s
```

### cont1098_lease_handoff_cancellation_preserves_ticket_and_one_lane
```
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 0.00s
```

### cont1253_graph_successor_exact_admission
```
CONT1258_DEBT_PIN independently_counted=984 last_owner_released=true PASS
CONT1256_RETIRE_EXACT_CAP cap=16777216 escrow=127600 requested=19000 retained=1536 stale_loan_repaid=true stale_writer=true partial_debt=true independent_debt=true released=true PASS
CONT1254_REPLAY stale_prefix=true private_binding=true debt_pointer=true first_peak=139944 stale_peak=140136 fresh_peak=139944 released=true PASS
CONT1253_GRAPH_SUCCESSOR roots=3 changed=2 peak=139944 shared_delta=true unaffected=true exact=true one_short=true shared_short=true pointer_ack=true released=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 0.00s
```

### cont1254_replay_page_boundaries_and_retirement
```
CONT1254_REPLAY_PAGES records=256 retired=128+128 total=5589080 prefix=2682136 retained=1376 private_binding=true pinned_refund=true released=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 0.01s
```

### cont1254_stale_replay_after_refund_matrix
```
CONT1254_REFUND_STALE mode=0 pinned_bytes=16777216 live_bytes=124992 retained_backing=1368 same_head=true exact_refund=true no_credit_loss=true retry=true PASS
CONT1254_REFUND_STALE_COLD mode=0 exact_rows=true cold_compact=true released=true PASS
CONT1254_REFUND_STALE mode=1 pinned_bytes=16777216 live_bytes=124992 retained_backing=1368 same_head=true exact_refund=true no_credit_loss=true retry=true PASS
CONT1254_REFUND_STALE_COLD mode=1 exact_rows=true cold_compact=true released=true PASS
CONT1254_REFUND_STALE mode=2 pinned_bytes=16777216 live_bytes=124992 retained_backing=1368 same_head=true exact_refund=true no_credit_loss=true retry=true PASS
CONT1254_REFUND_STALE_COLD mode=2 exact_rows=true cold_compact=true released=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 8.30s
```

### cont1236_integrated_source_crash_matrix
```
CONT1236_INTEGRATED mode=0 staged=false source=true point=before_write committed=false migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=false source=true point=torn_body committed=false migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=false source=true point=torn_root committed=false migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=false source=true point=after_sync committed=true migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=false source=true point=uncertain committed=true migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=true source=true point=before_write committed=false migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=true source=true point=torn_body committed=false migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=true source=true point=torn_root committed=false migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=true source=true point=after_sync committed=true migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=true source=true point=uncertain committed=true migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=false source=true point=before_write committed=false migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=false source=true point=torn_body committed=false migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=false source=true point=torn_root committed=false migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=false source=true point=after_sync committed=true migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=false source=true point=uncertain committed=true migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=true source=true point=before_write committed=false migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=true source=true point=torn_body committed=false migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=true source=true point=torn_root committed=false migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=true source=true point=after_sync committed=true migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=true source=true point=uncertain committed=true migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=false source=true point=before_write committed=false migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=false source=true point=torn_body committed=false migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=false source=true point=torn_root committed=false migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=false source=true point=after_sync committed=true migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=false source=true point=uncertain committed=true migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=true source=true point=before_write committed=false migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=true source=true point=torn_body committed=false migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=true source=true point=torn_root committed=false migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=true source=true point=after_sync committed=true migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=true source=true point=uncertain committed=true migrated=false PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 7.83s
```

### cont1236_integrated_migration_crash_matrix
```
CONT1236_INTEGRATED mode=0 staged=false source=false point=extent_reserved committed=true migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=false source=false point=extent_staged committed=true migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=false source=false point=before_credit_refund committed=true migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=false source=false point=after_credit_refund committed=true migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=false source=false point=before_prepare committed=true migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=false source=false point=after_prepare committed=true migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=false source=false point=after_commit committed=true migrated=true PASS
CONT1236_INTEGRATED mode=0 staged=true source=false point=extent_reserved committed=true migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=true source=false point=extent_staged committed=true migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=true source=false point=before_credit_refund committed=true migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=true source=false point=after_credit_refund committed=true migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=true source=false point=before_prepare committed=true migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=true source=false point=after_prepare committed=true migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=true source=false point=after_commit committed=true migrated=true PASS
CONT1236_INTEGRATED mode=1 staged=false source=false point=extent_reserved committed=true migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=false source=false point=extent_staged committed=true migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=false source=false point=before_credit_refund committed=true migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=false source=false point=after_credit_refund committed=true migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=false source=false point=before_prepare committed=true migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=false source=false point=after_prepare committed=true migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=false source=false point=after_commit committed=true migrated=true PASS
CONT1236_INTEGRATED mode=1 staged=true source=false point=extent_reserved committed=true migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=true source=false point=extent_staged committed=true migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=true source=false point=before_credit_refund committed=true migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=true source=false point=after_credit_refund committed=true migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=true source=false point=before_prepare committed=true migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=true source=false point=after_prepare committed=true migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=true source=false point=after_commit committed=true migrated=true PASS
CONT1236_INTEGRATED mode=2 staged=false source=false point=extent_reserved committed=true migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=false source=false point=extent_staged committed=true migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=false source=false point=before_credit_refund committed=true migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=false source=false point=after_credit_refund committed=true migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=false source=false point=before_prepare committed=true migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=false source=false point=after_prepare committed=true migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=false source=false point=after_commit committed=true migrated=true PASS
CONT1236_INTEGRATED mode=2 staged=true source=false point=extent_reserved committed=true migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=true source=false point=extent_staged committed=true migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=true source=false point=before_credit_refund committed=true migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=true source=false point=after_credit_refund committed=true migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=true source=false point=before_prepare committed=true migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=true source=false point=after_prepare committed=true migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=true source=false point=after_commit committed=true migrated=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 12.74s
```

### cont1237_group_rolling_writers_matrix
```
CONT1237_GROUP_WRITERS mode=0 staged=false writers=1 stale=0 elapsed_ms=4.130 credit=(254, 4086, 8387500, 1048362) PASS
CONT1237_GROUP_WRITERS mode=0 staged=false writers=4 stale=6 elapsed_ms=40.731 credit=(248, 4056, 8384128, 1047528) PASS
CONT1237_GROUP_WRITERS mode=0 staged=false writers=16 stale=104 elapsed_ms=391.638 credit=(224, 3936, 8370640, 1041312) PASS
CONT1237_GROUP_WRITERS mode=0 staged=true writers=1 stale=0 elapsed_ms=4.568 credit=(254, 4086, 8387500, 1048362) PASS
CONT1237_GROUP_WRITERS mode=0 staged=true writers=4 stale=6 elapsed_ms=56.911 credit=(248, 4056, 8384128, 1047528) PASS
CONT1237_GROUP_WRITERS mode=0 staged=true writers=16 stale=107 elapsed_ms=337.636 credit=(224, 3936, 8370640, 1041312) PASS
CONT1237_GROUP_WRITERS mode=1 staged=false writers=1 stale=0 elapsed_ms=12.170 credit=(254, 4086, 8387500, 1048362) PASS
CONT1237_GROUP_WRITERS mode=1 staged=false writers=4 stale=5 elapsed_ms=28.873 credit=(248, 4056, 8384128, 1047528) PASS
CONT1237_GROUP_WRITERS mode=1 staged=false writers=16 stale=118 elapsed_ms=409.300 credit=(224, 3936, 8370640, 1041312) PASS
CONT1237_GROUP_WRITERS mode=1 staged=true writers=1 stale=0 elapsed_ms=11.066 credit=(254, 4086, 8387500, 1048362) PASS
CONT1237_GROUP_WRITERS mode=1 staged=true writers=4 stale=6 elapsed_ms=48.526 credit=(248, 4056, 8384128, 1047528) PASS
CONT1237_GROUP_WRITERS mode=1 staged=true writers=16 stale=117 elapsed_ms=431.762 credit=(224, 3936, 8370640, 1041312) PASS
CONT1237_GROUP_WRITERS mode=2 staged=false writers=1 stale=0 elapsed_ms=11.320 credit=(254, 4086, 8387500, 1048362) PASS
CONT1237_GROUP_WRITERS mode=2 staged=false writers=4 stale=6 elapsed_ms=27.671 credit=(248, 4056, 8384128, 1047528) PASS
CONT1237_GROUP_WRITERS mode=2 staged=false writers=16 stale=115 elapsed_ms=397.873 credit=(224, 3936, 8370640, 1041312) PASS
CONT1237_GROUP_WRITERS mode=2 staged=true writers=1 stale=0 elapsed_ms=13.394 credit=(254, 4086, 8387500, 1048362) PASS
CONT1237_GROUP_WRITERS mode=2 staged=true writers=4 stale=6 elapsed_ms=58.750 credit=(248, 4056, 8384128, 1047528) PASS
CONT1237_GROUP_WRITERS mode=2 staged=true writers=16 stale=116 elapsed_ms=399.681 credit=(224, 3936, 8370640, 1041312) PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 9.64s
```

### cont1251_building_exact_single_flight_matrix
```
CONT1252_PHYSICAL_OVERLAP mode=0 two_private=268256 committed=134128 discarded_loser=true PASS
CONT1251_BUILDING_EXACT mode=0 records=4 capture=4096 actual=638752 concurrent_bootstrap=1 pre_stage_exact=true no_second_charge=true exact_retry=true rejected_group=true cold_compact=true PASS
CONT1252_PHYSICAL_OVERLAP mode=1 two_private=268256 committed=134128 discarded_loser=true PASS
CONT1251_BUILDING_EXACT mode=1 records=4 capture=4096 actual=638752 concurrent_bootstrap=1 pre_stage_exact=true no_second_charge=true exact_retry=true rejected_group=true cold_compact=true PASS
CONT1252_PHYSICAL_OVERLAP mode=2 two_private=268256 committed=134128 discarded_loser=true PASS
CONT1251_BUILDING_EXACT mode=2 records=4 capture=4096 actual=638752 concurrent_bootstrap=1 pre_stage_exact=true no_second_charge=true exact_retry=true rejected_group=true cold_compact=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 8.84s
```

### cont1252_shared_preview_pressure_matrix
```
CONT1252_PRESSURE mode=0 cap=16777216 held=16777216 suffix=406064 ordinary_retry=true group_park_not_revoked=true unchanged_credit=true PASS
CONT1252_PRESSURE_COLD mode=0 pinned=true cold_compact=true released=true PASS
CONT1252_PRESSURE mode=1 cap=16777216 held=16777216 suffix=406064 ordinary_retry=true group_park_not_revoked=true unchanged_credit=true PASS
CONT1252_PRESSURE_COLD mode=1 pinned=true cold_compact=true released=true PASS
CONT1252_PRESSURE mode=2 cap=16777216 held=16777216 suffix=406064 ordinary_retry=true group_park_not_revoked=true unchanged_credit=true PASS
CONT1252_PRESSURE_COLD mode=2 pinned=true cold_compact=true released=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 8.16s
```

### cont1249_covered_suffix_debt_retires_exact_prefix
```
CONT1249_COVERED_SUFFIX cap=16777216 exact=true one_short=true pinned=true refund=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 0.00s
```

### cont1114_native_page_debt_is_unique_and_refundable
```
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 0.00s
```
