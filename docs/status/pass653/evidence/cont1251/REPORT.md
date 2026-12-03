# CONT1251 — exact single-flight Building admission

Candidate A; input CONT1250 A. UTC start observed 2026-12-02T19:30:01+00:00, evidence cutoff 2026-12-02T19:49:44.244589+00:00, elapsed 19m 43s before packaging. PASS653 6/7; ZDM 15/17; I strict 2/10; H scoped 5/10. No gate promotion.

## Production change

- `admission1090.rs`: replace approximate nonlinear Building admission (including per-record shallow capture reservation and structural fanout-based provisional graph work) with one immutable source-pinned `MigrationGraphBootstrap1251`. Its `OnceLock<Result<...>>` makes initial physical/Query formation single-flight; one empty exact replay shares the same graph/placement as the single consumable initial migration image. The migration or the first source writer can initialize it, outside FIFO. Positive-credit ordinary and group previews use the exact graph root and remaining work/covered reservation. Revalidate exact lease identity, graph Arc, revision, record binding, physical debt and outstanding covered budget under the existing authority. ACK advances the existing replay once. Group private prefix shares the same initializer; stamp includes weak initializer identity to reject stale same-HEAD preparation. No new publisher, fallback or persistent format.
- `rowless_runtime371.rs`: existing positive progress classifier attaches the shared pinned physical seed, verified transport and artifact specs. Initial migration takes that one image. Activation checks exact live HEAD and initializer identity, transfers empty replay only if no source writes advanced it, otherwise retains the exact acknowledged successor. Retires initializer outside FIFO. Removed deferred Building replay/reconciliation and its history scan. Existing revoke/retired-owner path still handles failure before first private target staging; source commit remains authoritative and same-tx restart remains supported.
- `direct_relation_root.rs`: remove obsolete Building estimation helper, retain test diagnostic for shallow capture of admitted exact records; same shared covered ledger and physical page debt caps.
- `test_parts/segment_07.rs`: replace old delayed-replay oracle with exact two-racing-first-writers same-tx oracle plus rejected group and 4 admitted records before staging; add group-first oracle, retain heavy original physical-debt revoke/restart fixture with failure expected before admission rather than at activation. Update old nonlinear multiwriter assertion to require a ready exact graph after the first accepted write, and text payload charge assertion to require actual encoded exact output instead of the prior conservative estimate. Source data, revision identities, retry, credit, pinned roots and cold checks retained. Removed obsolete CONT1250 arithmetic exchange unit test along with deleted algorithm (CONT1249 suffix ledger retained).

## Exact scoped invariant and limitations

Let G be the shared initial graph, R the current acknowledged replay, P the sum of covered peak reservations for the outstanding committed suffix, C=16 MiB. Before any positive-credit record, prepare a transition from the exact G or R graph outside FIFO with covered limit C-P, and check exact current graph identity/revision at installation. The existing physical debt and covered ledger recheck the bound at admission, and ACK alone installs the successor and increments P; synchronization retires the exact prefix. A group uses its private prefix and existing atomic publisher with live stamp recheck. Initialization does not debit credits. Activation transfers empty G only when source HEAD is unchanged and no charges exist, otherwise checks R.cursor==HEAD and keeps it. This removes the prior exchange race and the possibility that a source write was admitted under a guessed shallow estimate only to exceed covered replay budget during initial activation. A real four-record fixture reports the same 4096 B capture versus 127504 B exact covered peak as CONT1250, but now exact reservation precedes ACK. Group-first 2496 B versus 92080 B. Two simultaneous first writers execute exactly one initialization; one commits, the other returns exact AlreadyCommitted. Tests do not establish all hostile interleavings.

The scope is the existing covered requested-layout/work and physical debt policies, not a proof of whole heap or wall-time. First writer can now perform the entire initial physical image/graph bootstrap; other writers can await the same OnceLock outside FIFO. Off-FIFO waiting is not zero latency or a hard writer completion bound, and multiple private previews may allocate concurrently. Old resident/output backing, comparison/validation work, remaining allocator overhead and independent cold replay still lack a general aggregate envelope. Recovery remains independent and measurement-only: no new hard cold cap until hot-to-cold implication is proved. Exact budget failure may still revoke the unstaged migration before source commit (not source rollback); no universal migration progress/starvation proof. No #14/#17 promotion. Initial classification and final authority/append/sync still have remaining work inside turns; this change removes initial deferred replay traversal, not all history work. No increased byte, work, fanout or coordinate caps, SQL route or additional physical owner.

## Validation

Input SHA-256 verified all 5278 entries. Rust 1.100.0 offline locked, full check -j2 (kernel-plan + cfmd-runtime --tests, allocation-probe) exit 0, 38.12s. Earlier production check passed 41.52s; intermediate test check failed E0597 because the new test barrier lifetime was nested in thread scope; fixed before final check. Scoped test build -j1, CARGO_INCREMENTAL=0, CARGO_PROFILE_TEST_DEBUG=0, CARGO_PROFILE_TEST_CODEGEN_UNITS=256, exit 0, 1m19.24s, max RSS 3,085,364 KiB, 415 registered tests. Full original harness type-checked first; temporary registration restored byte-for-byte, both crash workers kept. Up to three simultaneous independent test streams with --test-threads=1 in shared 4 GiB cgroup. Four original changed files; all 5274 other original entries unchanged. Query/semantics/persistent/aggregate source unchanged; their full unit suites were NOT rerun. No claim of whole-workspace suite.

### Exact executed filters (15 completed passing)

```
START cont1251_building_exact_single_flight_matrix 2026-12-02T19:45:07Z
cont1251_building_exact_single_flight_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 414 filtered out; finished in 7.31s 2026-12-02T19:45:15Z
START cont1251_building_group_first 2026-12-02T19:45:15Z
cont1251_building_group_first exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 414 filtered out; finished in 7.46s 2026-12-02T19:45:22Z
START cont1236_integrated_source_crash_matrix 2026-12-02T19:45:22Z
cont1236_integrated_source_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 414 filtered out; finished in 7.86s 2026-12-02T19:45:30Z
START cont1236_integrated_migration_crash_matrix 2026-12-02T19:45:30Z
cont1236_integrated_migration_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 414 filtered out; finished in 11.51s 2026-12-02T19:45:41Z
START cont1111_text_query_bootstrap_and_exact_payload 2026-12-02T19:45:41Z
cont1111_text_query_bootstrap_and_exact_payload exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 414 filtered out; finished in 1.42s 2026-12-02T19:45:43Z
START cont1237_group_rolling_writers_matrix 2026-12-02T19:45:43Z
cont1237_group_rolling_writers_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 414 filtered out; finished in 7.22s 2026-12-02T19:45:50Z
START cont1107_nonlinear_multi_query_concurrent_writers 2026-12-02T19:45:50Z
cont1107_nonlinear_multi_query_concurrent_writers exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 414 filtered out; finished in 1.24s 2026-12-02T19:45:51Z
START cont1234_payload_lease_history 2026-12-02T19:45:51Z
cont1234_payload_lease_history exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 414 filtered out; finished in 2.85s 2026-12-02T19:45:54Z
START cont1216_group_building_revocation_matrix 2026-12-02T19:45:54Z
cont1216_group_building_revocation_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 414 filtered out; finished in 0.79s 2026-12-02T19:45:55Z
DONE

START cont1115_bootstrap_physical_budget_revokes 2026-12-02T19:45:07Z
cont1115_bootstrap_physical_budget_revokes exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 414 filtered out; finished in 58.94s 2026-12-02T19:46:06Z
START cont1242_unordered_tree_rolling_n4096 2026-12-02T19:46:06Z
cont1242_unordered_tree_rolling_n4096 exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 414 filtered out; finished in 129.93s 2026-12-02T19:48:16Z
START cont1114_physical_only_budget_parks 2026-12-02T19:48:16Z
cont1114_physical_only_budget_parks exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 414 filtered out; finished in 56.49s 2026-12-02T19:49:13Z
START cont1108_exact_ingress_rolling_certified_prefixes 2026-12-02T19:49:13Z
cont1108_exact_ingress_rolling_certified_prefixes exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 414 filtered out; finished in 16.18s 2026-12-02T19:49:29Z
DONE

START cont1251_building_exact_physical_revoke 2026-12-02T19:45:07Z
cont1251_building_exact_physical_revoke exit=143  2026-12-02T19:49:41Z
DONE

START cont1115_bootstrap_revocation_at_actual_boundaries 2026-12-02T19:47:06Z
cont1115_bootstrap_revocation_at_actual_boundaries exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 414 filtered out; finished in 61.51s 2026-12-02T19:48:07Z
START cont1233_compound_project_one_survivor_query 2026-12-02T19:48:07Z
cont1233_compound_project_one_survivor_query exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 414 filtered out; finished in 39.98s 2026-12-02T19:48:47Z
DONE
```

### Selected actual oracle output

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
CONT1108_LEASE_LIFECYCLE,0,activation_stale,retirement_commit,cancelled_twice,PASS
CONT1108_PREFIX,0,0,writer_elapsed_ns=5171395,PASS
CONT1108_PREFIX,0,1,writer_elapsed_ns=4624560,PASS
CONT1108_PREFIX,0,2,writer_elapsed_ns=5085416,PASS
CONT1108_ROLLING,0,n=4096,three_exact_prefixes,cold_compact,PASS
CONT1108_LEASE_LIFECYCLE,1,activation_stale,retirement_commit,cancelled_twice,PASS
CONT1108_PREFIX,1,0,writer_elapsed_ns=4604360,PASS
CONT1108_PREFIX,1,1,writer_elapsed_ns=4142001,PASS
CONT1108_PREFIX,1,2,writer_elapsed_ns=2457750,PASS
CONT1108_ROLLING,1,n=4096,three_exact_prefixes,cold_compact,PASS
CONT1108_LEASE_LIFECYCLE,2,activation_stale,retirement_commit,cancelled_twice,PASS
CONT1108_PREFIX,2,0,writer_elapsed_ns=4862228,PASS
CONT1108_PREFIX,2,1,writer_elapsed_ns=5084894,PASS
CONT1108_PREFIX,2,2,writer_elapsed_ns=3957524,PASS
CONT1108_ROLLING,2,n=4096,three_exact_prefixes,cold_compact,PASS
CONT1111_TEXT_BOOTSTRAP,0,boot_bytes=6605,exact_bytes=25021,update_delete_bytes=19328,cold_compact,PASS
CONT1111_TEXT_BOOTSTRAP,1,boot_bytes=6605,exact_bytes=25021,update_delete_bytes=19328,cold_compact,PASS
CONT1111_TEXT_BOOTSTRAP,2,boot_bytes=6605,exact_bytes=25021,update_delete_bytes=19328,cold_compact,PASS
CONT1114_PHYSICAL_ONLY_PARK mode=0 chunk_bytes=9524874 exact=false staged PASS
CONT1114_PHYSICAL_ONLY_PARK mode=1 chunk_bytes=9524874 exact=true staged PASS
CONT1114_PHYSICAL_ONLY_PARK mode=2 chunk_bytes=9524874 exact=false staged PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=0 chunk_bytes=9524874 exact=false writer_completed_before_stage ns=147653554 PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=0 cold_source_and_same_txid_restart PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=1 chunk_bytes=9524874 exact=true writer_completed_before_stage ns=152299559 PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=1 cold_source_and_same_txid_restart PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=2 chunk_bytes=9524874 exact=false writer_completed_before_stage ns=159994175 PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=2 cold_source_and_same_txid_restart PASS
CONT1115_BOOTSTRAP_BOUNDARY mode=0 point=before_build source_committed_before_owner_resumed ns=254331564 PASS
CONT1115_BOOTSTRAP_BOUNDARY mode=0 point=extent_reserved source_committed_before_owner_resumed ns=142934773 PASS
CONT1115_BOOTSTRAP_BOUNDARY mode=0 point=extent_partial source_committed_before_owner_resumed ns=205725659 PASS
CONT1115_BOOTSTRAP_BOUNDARY mode=1 point=before_build source_committed_before_owner_resumed ns=231460822 PASS
CONT1115_BOOTSTRAP_BOUNDARY mode=1 point=extent_reserved source_committed_before_owner_resumed ns=313769028 PASS
CONT1115_BOOTSTRAP_BOUNDARY mode=1 point=extent_partial source_committed_before_owner_resumed ns=217456233 PASS
CONT1115_BOOTSTRAP_BOUNDARY mode=2 point=before_build source_committed_before_owner_resumed ns=314750327 PASS
CONT1115_BOOTSTRAP_BOUNDARY mode=2 point=extent_reserved source_committed_before_owner_resumed ns=202039189 PASS
CONT1115_BOOTSTRAP_BOUNDARY mode=2 point=extent_partial source_committed_before_owner_resumed ns=183414418 PASS
CONT1216_BUILDING_REVOCATION mode=0 exact_prefix_refund=true reissue=true PASS
CONT1216_BUILDING_REVOCATION mode=1 exact_prefix_refund=true reissue=true PASS
CONT1216_BUILDING_REVOCATION mode=2 exact_prefix_refund=true reissue=true PASS
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=true mode=0 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=true mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=true mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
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
CONT1237_GROUP_WRITERS mode=0 staged=false writers=1 stale=0 elapsed_ms=4.366 credit=(254, 4086, 8387500, 1048372) PASS
CONT1237_GROUP_WRITERS mode=0 staged=false writers=4 stale=6 elapsed_ms=16.948 credit=(248, 4056, 8384128, 1047568) PASS
CONT1237_GROUP_WRITERS mode=0 staged=false writers=16 stale=117 elapsed_ms=204.934 credit=(224, 3936, 8370640, 1041472) PASS
CONT1237_GROUP_WRITERS mode=0 staged=true writers=1 stale=0 elapsed_ms=4.540 credit=(254, 4086, 8387500, 1048372) PASS
CONT1237_GROUP_WRITERS mode=0 staged=true writers=4 stale=6 elapsed_ms=19.258 credit=(248, 4056, 8384128, 1047568) PASS
CONT1237_GROUP_WRITERS mode=0 staged=true writers=16 stale=110 elapsed_ms=241.595 credit=(224, 3936, 8370640, 1041472) PASS
CONT1237_GROUP_WRITERS mode=1 staged=false writers=1 stale=0 elapsed_ms=4.550 credit=(254, 4086, 8387500, 1048372) PASS
CONT1237_GROUP_WRITERS mode=1 staged=false writers=4 stale=6 elapsed_ms=24.537 credit=(248, 4056, 8384128, 1047568) PASS
CONT1237_GROUP_WRITERS mode=1 staged=false writers=16 stale=103 elapsed_ms=174.675 credit=(224, 3936, 8370640, 1041472) PASS
CONT1237_GROUP_WRITERS mode=1 staged=true writers=1 stale=0 elapsed_ms=5.475 credit=(254, 4086, 8387500, 1048372) PASS
CONT1237_GROUP_WRITERS mode=1 staged=true writers=4 stale=6 elapsed_ms=24.452 credit=(248, 4056, 8384128, 1047568) PASS
CONT1237_GROUP_WRITERS mode=1 staged=true writers=16 stale=115 elapsed_ms=213.433 credit=(224, 3936, 8370640, 1041472) PASS
CONT1237_GROUP_WRITERS mode=2 staged=false writers=1 stale=0 elapsed_ms=4.373 credit=(254, 4086, 8387500, 1048372) PASS
CONT1237_GROUP_WRITERS mode=2 staged=false writers=4 stale=6 elapsed_ms=20.746 credit=(248, 4056, 8384128, 1047568) PASS
CONT1237_GROUP_WRITERS mode=2 staged=false writers=16 stale=112 elapsed_ms=284.499 credit=(224, 3936, 8370640, 1041472) PASS
CONT1237_GROUP_WRITERS mode=2 staged=true writers=1 stale=0 elapsed_ms=5.213 credit=(254, 4086, 8387500, 1048372) PASS
CONT1237_GROUP_WRITERS mode=2 staged=true writers=4 stale=5 elapsed_ms=21.497 credit=(248, 4056, 8384128, 1047568) PASS
CONT1237_GROUP_WRITERS mode=2 staged=true writers=16 stale=116 elapsed_ms=256.798 credit=(224, 3936, 8370640, 1041472) PASS
test tests::cont1242_unordered_tree_rolling_n4096 ... CONT1231_QUERY_FOREST roots=5 unique_initial=5 initial_work=352899 residual_work=0 shared_nodes=12 initial_payload=418348 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=14107616 residual_covered_scratch_peak=0 initial_normalization_peak=288 residual_normalization_peak=0 initial_key_backing_reserved=51648 residual_key_backing_reserved=0 initial_message_peak=11500064 residual_message_peak=0
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=0 n=4096 mass=17167292415 groups=4 attempts=3 ms=52318.292 PASS
CONT1231_QUERY_FOREST roots=5 unique_initial=5 initial_work=352899 residual_work=0 shared_nodes=12 initial_payload=418348 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=14107616 residual_covered_scratch_peak=0 initial_normalization_peak=288 residual_normalization_peak=0 initial_key_backing_reserved=51648 residual_key_backing_reserved=0 initial_message_peak=11500064 residual_message_peak=0
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=1 n=4096 mass=17167292415 groups=4 attempts=3 ms=32457.614 PASS
CONT1231_QUERY_FOREST roots=5 unique_initial=5 initial_work=352899 residual_work=0 shared_nodes=12 initial_payload=418348 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=14107616 residual_covered_scratch_peak=0 initial_normalization_peak=288 residual_normalization_peak=0 initial_key_backing_reserved=51648 residual_key_backing_reserved=0 initial_message_peak=11500064 residual_message_peak=0
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=2 n=4096 mass=17167292415 groups=4 attempts=3 ms=36061.991 PASS
CONT1251_EXACT_REVOKE mode=0 acknowledged_source=true pre_admission_revoke=true same_tx_restart=true cold_compact=true PASS
CONT1251_BUILDING_EXACT mode=0 records=4 capture=4096 actual=127504 concurrent_bootstrap=1 pre_stage_exact=true no_second_charge=true exact_retry=true rejected_group=true cold_compact=true PASS
CONT1251_BUILDING_EXACT mode=1 records=4 capture=4096 actual=127504 concurrent_bootstrap=1 pre_stage_exact=true no_second_charge=true exact_retry=true rejected_group=true cold_compact=true PASS
CONT1251_BUILDING_EXACT mode=2 records=4 capture=4096 actual=127504 concurrent_bootstrap=1 pre_stage_exact=true no_second_charge=true exact_retry=true rejected_group=true cold_compact=true PASS
CONT1251_GROUP_FIRST mode=0 builds=1 rejected_prefix=true exact_before_stage=true whole_retry=true cold_compact=true covered=(true, 92080, 2496) PASS
CONT1251_GROUP_FIRST mode=1 builds=1 rejected_prefix=true exact_before_stage=true whole_retry=true cold_compact=true covered=(true, 92080, 2496) PASS
CONT1251_GROUP_FIRST mode=2 builds=1 rejected_prefix=true exact_before_stage=true whole_retry=true cold_compact=true covered=(true, 92080, 2496) PASS
```

Integrated crash matrix 30/30 source and 42/42 migration passed on final A. New exact physical-debt revoke/restart oracle stopped at the time budget; only printed individual profile evidence above may be claimed. Unfinished filters: cont1251_building_exact_physical_revoke. Other planned or whole-workspace tests not shown were not run.

## Remaining mandatory ZDM

#14: covered Building/Staged now use the same exact graph admission, not a guessed source-bound multiplier. Finish resource contract for all remaining resident/output/shared backing and validation/comparison/affected work, concurrent private previews, and independent cold general/recursive scratch; prove a finite hot-to-cold implication while preserving original large payload and N4096. No global allocator abort-based budget, no cap raise. #17: initial bootstrap readiness/writer waiting, epoch archive reads/drop pins off-turn, migration pack/live authority/retry/append/sync and final deallocation, hostile 1/4/16 writer pause and progress. Repeat #16 integrated matrix after final changes. Only original gate closure.
