# CONT1257 — replay/debt retained allocation owners (experimental B)

Input CONT1256 A. UTC start observed 2026-12-03T01:52:42Z, evidence cutoff 2026-12-03T02:13:45Z; packaging after cutoff (2026-12-03T02:15:02.746594+00:00). ZDM 15/17, PASS653 6/7, I strict 2/10, H scoped 5/10. **Not a canonical promotion**. Candidate B is a source-only continuation experiment; canonical verified input remains CONT1256 A. A failed one preexisting direct refund assertion, B has only a targeted executed Query test, not a fully rebuilt physical harness. Do not silently reinterpret the failed assertion as a pass.

## Production changes

- One existing persistent ordered map algorithm parameterized by allocation owner; default PersistentOrdMap remains the same algorithm with default allocator and zero-size header charge. Replay/debt uses actual allocator owner in buffers and explicit RAII header charge for Global Arc page/route allocations. Owner mismatch copies touched page to current edit owner even if the old page is unique; shared pages keep original owner. Stable Rust 1.100 allocator-aware Arc is unavailable without unstable allocator_ext; no RUSTC_BOOTSTRAP.
- Preview reservation high-water is still charged while step token is live. Once the token drops, only excess is returned; live page/route buffer layouts and fund metadata remain charged through actual owner lifetimes, including old pinned roots. Same existing atomic 16 MiB pool. No separate physical index, no increased cap. Retirement borrows already-reserved escrow, trims to actual retained page backing, commits its resident owner on publication or returns loan on stale drop after private successor destruction. Loan donor roster and fund metadata admitted by existing retirement envelope. Full refund can form empty maps without fresh pool capacity. Existing exact cuts and original ring/physical semantics unchanged.
- B hardens allocate/grow/shrink observer precharge before allocator operations, with rollback on allocation failure, and validates live addition before updating the accounting state. This avoids unwinding after buffer relocation. A physical binary predates this hardening; A results are not B results.

## Evidence and blockers

B independent Query oracle passed: 256-entry map; exact full pool, stale escrow return, pinned 10808 B, resident 9160 B, fund metadata 64 B, last owner releases to zero. This is a requested layout bound for selected map backing, not heap RSS or whole-query resident accounting. A complete harness type check exit 0 twice; scoped A physical build exit 0, 537 registered, max RSS 3278656 KiB. 1314 temporary nonselected registrations restored. B targeted Query build/test exit 0. No full B typecheck or full Query/Persistent suite rerun.

A physical filters 20 pass, 1 fail: cont1253_graph_successor_exact_admission. Both original integrated crash matrices 30+42 and 18 small writer cohorts pass on A only, plus N4096 3/3, stale replay three profiles, 256-step split/refund. A direct cont1253_graph_successor_exact_admission fails at direct_relation_root.rs:8612:92: actual 904 vs expected 0 after retiring/dropping stale and pinned replay; local `debt` Arc is still alive. This is consistent with newly charged old debt backing but not yet isolated: explicitly measure that owner's requested layout, drop that exact pin, prove zero after last owner, then repeat remaining assertions including later full-cap refund. Do NOT weaken tests to accept arbitrary nonzero or update expected values without an independent ledger. A heavy exact revoke and bootstrap physical revoke interrupted at cutoff, no full PASS. No remaining physical-only park, compound/forest or other full regression claim. No gate promotion.

Remaining correctness/resource blockers: verify full candidate B; check escrow loan concurrency (same prefix competitors, append/refund/close), lifetime of donor roster and outer debt Arc header through trimming, cancel/error rollback including allocator failure and panic, stale donor pin after token retirement; exact accounting of all live owners even when no steps remain. The explicit Global Arc charge is a layout estimate and released during destructor before actual Global free, not literal whole-heap lifetime. The loan roster's transient backing is pre-admitted but trim currently refunds to donor before roster drops; ensure overlapping lifetime is accounted across commit/cancel and no free capacity advertised prematurely. Resident Graph/Count/output/source row backing, generic constructors, actual comparison/validation work and source-size-aware independent cold recovery contract remain open. No artificial fixed cold cap. #17 archive/pack/encrypt, native append/sync conditional service, initial/final turn, actual hostile 1/4/16 Q/I/H and progress proof remain. Do not call #14 or #17 closed. No unrelated grammar/Legacy/vendor changes.

## Changed files

All 5290 input manifest entries verified before work; 8 changed, all other entries unchanged including restored registration files.
- `crates/cfmd-allocator/src/lib.rs`
- `crates/kernel-persistent/src/lib.rs`
- `crates/kernel-persistent/src/ordered.rs`
- `crates/kernel-plan/src/direct_relation_root.rs`
- `crates/kernel-plan/src/direct_relation_root/physical_debt1114.rs`
- `crates/kernel-plan/src/test_parts/segment_07.rs`
- `crates/kernel-query/src/differential_program/ordered_occurrence1105.rs`
- `crates/kernel-query/src/lib.rs`

## Exact logs (candidate-specific)

### full-check
```
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 47.40s
EXIT=0
```

### final-check
```
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 48.23s
EXIT=0
```

### build
```
    Finished `test` profile [unoptimized] target(s) in 2m 10s
	Command being timed: "cargo test --offline --locked -j1 -p kernel-plan --lib --no-run --features allocation-probe"
	Maximum resident set size (kbytes): 3278656
EXIT=0
```

### query
```
    Finished `test` profile [unoptimized] target(s) in 46.07s
CONT1257_BACKING pinned=10808 resident=9160 fund_metadata=64 exact_cap=true stale_repay=true last_pin=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 436 filtered out; finished in 0.00s
	Command being timed: "cargo test --offline --locked -j1 -p kernel-query --lib cont1257_replay_backing_lifetime_and_escrow -- --nocapture"
	Maximum resident set size (kbytes): 1220628
EXIT=0
```

### c1257-batch-heavy (A)
```
START cont1251_building_exact_physical_revoke 2026-12-03T02:11:14Z
```

### c1257-batch-large (A)
```
START cont1242_unordered_tree_rolling_n4096 2026-12-03T02:11:14Z
cont1242_unordered_tree_rolling_n4096 exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 113.70s 2026-12-03T02:13:08Z
START cont1115_bootstrap_physical_budget_revokes 2026-12-03T02:13:08Z
```

### c1257-batch-quick (A)
```
START cont1255_source_counts_sparse_alias_admission 2026-12-03T02:11:14Z
cont1255_source_counts_sparse_alias_admission exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 0.03s 2026-12-03T02:11:14Z
START cont1255_charge_ring_wrap_and_refund 2026-12-03T02:11:14Z
cont1255_charge_ring_wrap_and_refund exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 0.00s 2026-12-03T02:11:14Z
START cont1255_park_releases_preview_before_wait 2026-12-03T02:11:14Z
cont1255_park_releases_preview_before_wait exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 0.00s 2026-12-03T02:11:14Z
START cont1117_live_reference_query_order_and_cold_recovery 2026-12-03T02:11:14Z
cont1117_live_reference_query_order_and_cold_recovery exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 10.61s 2026-12-03T02:11:25Z
START cont1117_live_reference_migration_crash 2026-12-03T02:11:25Z
cont1117_live_reference_migration_crash exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 2.83s 2026-12-03T02:11:28Z
START cont1115_guarded_recursive_query_lease 2026-12-03T02:11:28Z
cont1115_guarded_recursive_query_lease exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 0.66s 2026-12-03T02:11:28Z
START cont1107_nonlinear_multi_query_concurrent_writers 2026-12-03T02:11:28Z
cont1107_nonlinear_multi_query_concurrent_writers exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 2.11s 2026-12-03T02:11:30Z
START cont1108_exact_ingress_rolling_certified_prefixes 2026-12-03T02:11:30Z
cont1108_exact_ingress_rolling_certified_prefixes exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 20.07s 2026-12-03T02:11:51Z
START cont1237_group_off_turn_retry_matrix 2026-12-03T02:11:51Z
cont1237_group_off_turn_retry_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 0.17s 2026-12-03T02:11:51Z
START cont1216_group_building_revocation_matrix 2026-12-03T02:11:51Z
cont1216_group_building_revocation_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 1.07s 2026-12-03T02:11:52Z
DONE
```

### c1257-batch-urgent (A)
```
START cont1253_graph_successor_exact_admission 2026-12-03T02:11:14Z
cont1253_graph_successor_exact_admission exit=101 test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 536 filtered out; finished in 0.02s 2026-12-03T02:11:14Z
START cont1254_replay_page_boundaries_and_retirement 2026-12-03T02:11:14Z
cont1254_replay_page_boundaries_and_retirement exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 0.01s 2026-12-03T02:11:14Z
START cont1254_stale_replay_after_refund_matrix 2026-12-03T02:11:14Z
cont1254_stale_replay_after_refund_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 8.35s 2026-12-03T02:11:23Z
START cont1236_integrated_source_crash_matrix 2026-12-03T02:11:23Z
cont1236_integrated_source_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 8.32s 2026-12-03T02:11:31Z
START cont1236_integrated_migration_crash_matrix 2026-12-03T02:11:31Z
cont1236_integrated_migration_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 12.36s 2026-12-03T02:11:43Z
START cont1237_group_rolling_writers_matrix 2026-12-03T02:11:43Z
cont1237_group_rolling_writers_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 8.88s 2026-12-03T02:11:52Z
START cont1251_building_exact_single_flight_matrix 2026-12-03T02:11:52Z
cont1251_building_exact_single_flight_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 6.46s 2026-12-03T02:11:59Z
START cont1252_shared_preview_pressure_matrix 2026-12-03T02:11:59Z
cont1252_shared_preview_pressure_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 6.41s 2026-12-03T02:12:05Z
START cont1249_covered_suffix_debt_retires_exact_prefix 2026-12-03T02:12:05Z
cont1249_covered_suffix_debt_retires_exact_prefix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 0.00s 2026-12-03T02:12:05Z
START cont1114_native_page_debt_is_unique_and_refundable 2026-12-03T02:12:05Z
cont1114_native_page_debt_is_unique_and_refundable exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 0.00s 2026-12-03T02:12:05Z
DONE
```

Interrupted at cutoff (SIGTERM requested, no process exit captured by batch script): cont1251_building_exact_physical_revoke, cont1115_bootstrap_physical_budget_revokes

## Selected physical evidence (A only)

### cont1242_unordered_tree_rolling_n4096
```
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=0 n=4096 mass=17167292415 groups=4 attempts=3 ms=49978.893 PASS
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=1 n=4096 mass=17167292415 groups=4 attempts=3 ms=26179.490 PASS
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=2 n=4096 mass=17167292415 groups=4 attempts=3 ms=30666.442 PASS
```

### cont1255_charge_ring_wrap_and_refund
```
CONT1255_CHARGE_RING records=384 refunded=128+256 wrapped=true integer_wrap=true stale_append=true stale_refund=true no_growth=true credit_exact=true PASS
```

### cont1255_park_releases_preview_before_wait
```
CONT1255_PARK_RELEASE reserved_before=4096 reserved_parked=0 ticket_preserved=true PASS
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
```

### cont1115_guarded_recursive_query_lease
```
CONT1115_RECURSIVE_QUERY mode=0 guarded_list_distinct_union finite_exact cold_history PASS
CONT1115_RECURSIVE_QUERY mode=1 guarded_list_distinct_union finite_exact cold_history PASS
CONT1115_RECURSIVE_QUERY mode=2 guarded_list_distinct_union finite_exact cold_history PASS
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
```

### cont1108_exact_ingress_rolling_certified_prefixes
```
CONT1108_LEASE_LIFECYCLE,0,activation_stale,retirement_commit,cancelled_twice,PASS
CONT1108_PREFIX,0,0,writer_elapsed_ns=27077118,PASS
CONT1108_PREFIX,0,1,writer_elapsed_ns=4139664,PASS
CONT1108_PREFIX,0,2,writer_elapsed_ns=3584019,PASS
CONT1108_ROLLING,0,n=4096,three_exact_prefixes,cold_compact,PASS
CONT1108_LEASE_LIFECYCLE,1,activation_stale,retirement_commit,cancelled_twice,PASS
CONT1108_PREFIX,1,0,writer_elapsed_ns=22598247,PASS
CONT1108_PREFIX,1,1,writer_elapsed_ns=3734402,PASS
CONT1108_PREFIX,1,2,writer_elapsed_ns=2300725,PASS
CONT1108_ROLLING,1,n=4096,three_exact_prefixes,cold_compact,PASS
CONT1108_LEASE_LIFECYCLE,2,activation_stale,retirement_commit,cancelled_twice,PASS
CONT1108_PREFIX,2,0,writer_elapsed_ns=5460805,PASS
CONT1108_PREFIX,2,1,writer_elapsed_ns=5154541,PASS
CONT1108_PREFIX,2,2,writer_elapsed_ns=5177134,PASS
CONT1108_ROLLING,2,n=4096,three_exact_prefixes,cold_compact,PASS
```

### cont1237_group_off_turn_retry_matrix
```
CONT1237_OFF_TURN_RETRY mode=0 same_intent=true PASS
CONT1237_OFF_TURN_RETRY mode=1 same_intent=false PASS
CONT1237_OFF_TURN_RETRY mode=1 same_intent=true PASS
CONT1237_OFF_TURN_RETRY mode=2 same_intent=false PASS
CONT1237_OFF_TURN_RETRY mode=2 same_intent=true PASS
```

### cont1216_group_building_revocation_matrix
```
CONT1216_BUILDING_REVOCATION mode=0 exact_prefix_refund=true reissue=true PASS
CONT1216_BUILDING_REVOCATION mode=1 exact_prefix_refund=true reissue=true PASS
CONT1216_BUILDING_REVOCATION mode=2 exact_prefix_refund=true reissue=true PASS
```

### cont1254_replay_page_boundaries_and_retirement
```
CONT1254_REPLAY_PAGES records=256 retired=128+128 total=5576792 prefix=2675992 retained=1296 private_binding=true pinned_refund=true released=true PASS
```

### cont1254_stale_replay_after_refund_matrix
```
CONT1254_REFUND_STALE mode=0 pinned_bytes=16777216 live_bytes=124968 retained_backing=1288 same_head=true exact_refund=true no_credit_loss=true retry=true PASS
CONT1254_REFUND_STALE_COLD mode=0 exact_rows=true cold_compact=true released=true PASS
CONT1254_REFUND_STALE mode=1 pinned_bytes=16777216 live_bytes=124968 retained_backing=1288 same_head=true exact_refund=true no_credit_loss=true retry=true PASS
CONT1254_REFUND_STALE_COLD mode=1 exact_rows=true cold_compact=true released=true PASS
CONT1254_REFUND_STALE mode=2 pinned_bytes=16777216 live_bytes=124968 retained_backing=1288 same_head=true exact_refund=true no_credit_loss=true retry=true PASS
CONT1254_REFUND_STALE_COLD mode=2 exact_rows=true cold_compact=true released=true PASS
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
```

### cont1237_group_rolling_writers_matrix
```
CONT1237_GROUP_WRITERS mode=0 staged=false writers=1 stale=0 elapsed_ms=6.381 credit=(254, 4086, 8387500, 1048362) PASS
CONT1237_GROUP_WRITERS mode=0 staged=false writers=4 stale=6 elapsed_ms=29.205 credit=(248, 4056, 8384128, 1047528) PASS
CONT1237_GROUP_WRITERS mode=0 staged=false writers=16 stale=117 elapsed_ms=423.475 credit=(224, 3936, 8370640, 1041312) PASS
CONT1237_GROUP_WRITERS mode=0 staged=true writers=1 stale=0 elapsed_ms=4.563 credit=(254, 4086, 8387500, 1048362) PASS
CONT1237_GROUP_WRITERS mode=0 staged=true writers=4 stale=5 elapsed_ms=46.323 credit=(248, 4056, 8384128, 1047528) PASS
CONT1237_GROUP_WRITERS mode=0 staged=true writers=16 stale=117 elapsed_ms=421.638 credit=(224, 3936, 8370640, 1041312) PASS
CONT1237_GROUP_WRITERS mode=1 staged=false writers=1 stale=0 elapsed_ms=9.598 credit=(254, 4086, 8387500, 1048362) PASS
CONT1237_GROUP_WRITERS mode=1 staged=false writers=4 stale=6 elapsed_ms=30.543 credit=(248, 4056, 8384128, 1047528) PASS
CONT1237_GROUP_WRITERS mode=1 staged=false writers=16 stale=116 elapsed_ms=316.910 credit=(224, 3936, 8370640, 1041312) PASS
CONT1237_GROUP_WRITERS mode=1 staged=true writers=1 stale=0 elapsed_ms=27.794 credit=(254, 4086, 8387500, 1048362) PASS
CONT1237_GROUP_WRITERS mode=1 staged=true writers=4 stale=6 elapsed_ms=30.228 credit=(248, 4056, 8384128, 1047528) PASS
CONT1237_GROUP_WRITERS mode=1 staged=true writers=16 stale=116 elapsed_ms=400.005 credit=(224, 3936, 8370640, 1041312) PASS
CONT1237_GROUP_WRITERS mode=2 staged=false writers=1 stale=0 elapsed_ms=4.148 credit=(254, 4086, 8387500, 1048362) PASS
CONT1237_GROUP_WRITERS mode=2 staged=false writers=4 stale=6 elapsed_ms=37.877 credit=(248, 4056, 8384128, 1047528) PASS
CONT1237_GROUP_WRITERS mode=2 staged=false writers=16 stale=91 elapsed_ms=298.544 credit=(224, 3936, 8370640, 1041312) PASS
CONT1237_GROUP_WRITERS mode=2 staged=true writers=1 stale=0 elapsed_ms=7.211 credit=(254, 4086, 8387500, 1048362) PASS
CONT1237_GROUP_WRITERS mode=2 staged=true writers=4 stale=6 elapsed_ms=30.548 credit=(248, 4056, 8384128, 1047528) PASS
CONT1237_GROUP_WRITERS mode=2 staged=true writers=16 stale=115 elapsed_ms=404.198 credit=(224, 3936, 8370640, 1041312) PASS
```

### cont1251_building_exact_single_flight_matrix
```
CONT1252_PHYSICAL_OVERLAP mode=0 two_private=268208 committed=134104 discarded_loser=true PASS
CONT1251_BUILDING_EXACT mode=0 records=4 capture=4096 actual=638656 concurrent_bootstrap=1 pre_stage_exact=true no_second_charge=true exact_retry=true rejected_group=true cold_compact=true PASS
CONT1252_PHYSICAL_OVERLAP mode=1 two_private=268208 committed=134104 discarded_loser=true PASS
CONT1251_BUILDING_EXACT mode=1 records=4 capture=4096 actual=638656 concurrent_bootstrap=1 pre_stage_exact=true no_second_charge=true exact_retry=true rejected_group=true cold_compact=true PASS
CONT1252_PHYSICAL_OVERLAP mode=2 two_private=268208 committed=134104 discarded_loser=true PASS
CONT1251_BUILDING_EXACT mode=2 records=4 capture=4096 actual=638656 concurrent_bootstrap=1 pre_stage_exact=true no_second_charge=true exact_retry=true rejected_group=true cold_compact=true PASS
```

### cont1252_shared_preview_pressure_matrix
```
CONT1252_PRESSURE mode=0 cap=16777216 held=16777216 suffix=405992 ordinary_retry=true group_park_not_revoked=true unchanged_credit=true PASS
CONT1252_PRESSURE_COLD mode=0 pinned=true cold_compact=true released=true PASS
CONT1252_PRESSURE mode=1 cap=16777216 held=16777216 suffix=405992 ordinary_retry=true group_park_not_revoked=true unchanged_credit=true PASS
CONT1252_PRESSURE_COLD mode=1 pinned=true cold_compact=true released=true PASS
CONT1252_PRESSURE mode=2 cap=16777216 held=16777216 suffix=405992 ordinary_retry=true group_park_not_revoked=true unchanged_credit=true PASS
CONT1252_PRESSURE_COLD mode=2 pinned=true cold_compact=true released=true PASS
```

### cont1249_covered_suffix_debt_retires_exact_prefix
```
CONT1249_COVERED_SUFFIX cap=16777216 exact=true one_short=true pinned=true refund=true PASS
```

### cont1253_graph_successor_exact_admission
```
assertion `left == right` failed
  left: 904
 right: 0
```

### cont1115_bootstrap_physical_budget_revokes
```
CONT1115_BOOTSTRAP_PHYSICAL mode=0 chunk_bytes=9524874 exact=false writer_completed_before_stage ns=146695224 PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=0 cold_source_and_same_txid_restart PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=1 chunk_bytes=9524874 exact=true writer_completed_before_stage ns=128991462 PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=1 cold_source_and_same_txid_restart PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=2 chunk_bytes=9524874 exact=false writer_completed_before_stage ns=125352410 PASS
```
