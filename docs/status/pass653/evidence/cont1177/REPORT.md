# CONT1177 — physical Set, general Set promotion and typed durable admission (ZDM #14)

Canonical input CONT1176, manifest verified. Rust 1.100.0 (0ef1bc386 2026-11-09); offline locked jobs 2, test debug 0, codegen units 256, incremental disabled. PASS653 6/7; ZDM 13/17; I strict 2/10; H scoped 5/10. No broad gate promotion. First observed UTC 2026-11-30T16:50:04+00:00; pre-packaging UTC 2026-11-30T17:09:27.967595+00:00; elapsed 0:19:23.967595. Excludes final packaging.

## Active cutover

- `structural_product1134.rs`: schema Set leaves now use the same physical B1 scan factor as Bag; Set Project/Union quotient and full tuple Set Difference remain at the typed operator boundary. Generic Set→Bag compiles through the native graph; explicit Distinct FirstWitness accepts a singleton physical Scan, and existing tree geometry is used for one role with no fake peer. The graph accepts scoped zero-width Set/Bag projections (one empty tuple iff input support is present). `carrier_observation.rs` uses the common context-derived multiplicity predicate and excludes direct HEAD-owned Set Scan/filter from NativeSet; mixed Set/Bag joins select structural native owner. The predicate is multiplicity inference, not full typechecking.
- `causal_payload_product1130.rs` and `causal_tree_rank1131.rs`: singleton structural graph admitted by existing tree owner; history role decoder now matches structural capture's non-keyless geometry even with no join edges. No new persistent owner, no wire change. `owner_types.rs` picks terminal Set reduction for zero-width output and calls pinned-context validation. CFSF issuer and typed required coverage/import/publication/cold prefix share the semantic multiplicity and HEAD exclusion; context-free `validate416` checks encoding/physical-domain/hash only. Independent runtime reconstruction of exact Set representatives/digest remains binding. Durable key-product syntactic shape admits singleton promotion. No fallback or raised factor budget.
- Physical Set fixture: 22 roots (2 HEAD direct, 10 composed Set, 10 Bag), 3 profiles, exact finite representative/order and signed delta, rolling concurrent commits (3 attempts), pinned old snapshots, exact physical B1 coordinate oracle for 6 non-quotiented promotion/join roots at initial and target/cold snapshots; synthetic extensional classes have no B1 coords. 24 forged Set digests rejected by independent import and 3 schema-multiplicity substitutions rejected despite structural validity; five invalid CFSF issuer kinds per profile rejected. 15 actual SIGKILL tests compare exact recovered rows and old/new revision, zero violations. This does not certify every historical coordinate across all commits or every possible Set/Bag composition.

## Failed intermediate checks and residuals

Initial candidate built and all 18 initial native output/route checks passed; checkpoint issuance returned InvalidRevisionTransition. Corrected singleton structural history decode's keyless flag; subsequent 18-root migration passed. Next 22-root candidate added exact physical coordinate/typed context oracle, zero-width and singleton FirstWitness; migration and crash passed. Atom churn test initially completed all 128 commits, asserted exact values/deltas and observed rebases, but failed at first cold replay with 48 atoms vs an incorrect expectation of 4. Replay may legitimately reproduce bounded vocabulary; compacted checkpoint must rebuild the current vocabulary. Corrected the test contract only: bounded pre-checkpoint replay and exact compacted vocabulary. No change to production code after the 22-root candidate. Final churn PASS: 128 edits, 2 rebases, initial 4 / max 108 / final live 48 atoms; pre-checkpoint replay bounded, compacted cold vocabulary 4, pinned old value and vocabulary exact. Single run elapsed 442.718 ms for 128 commits, native requested bytes 726480 (cumulative, not RSS). No new N4096 physical-Set-specific benchmark; N4096 regressions cover previously measured workload shapes. No SQLite comparison, full workspace test suite or universal incremental/writer-pause complexity proof. TopK, general crossing/rank and unsupported order/type/grammar, already-Bag identity promotion, arbitrary zero-width Bag and explicit zero-width FirstWitness remain. No unrelated legacy/vendor edits, compatibility shim, or weakened guards.

## Completed exact exits

- `build1177d` exit 0 — Finished `test` profile [unoptimized] target(s) in 1m 26s
- `build1177e` exit 0 — Finished `test` profile [unoptimized] target(s) in 2m 11s
- `check1177final` exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 1m 15s
- `churn1177e` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1585 filtered out; finished in 0.73s
- `matrix1177e` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1585 filtered out; finished in 3.41s
- `final1177-cont1121_factor_set_migration_lease` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1585 filtered out; finished in 4.24s
- `final1177-cont1146_first_witness` exit 0 — test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 1580 filtered out; finished in 11.05s
- `final1177-cont1163` exit 0 — test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 1580 filtered out; finished in 13.81s
- `final1177-cont1168` exit 0 — test result: ok. 6 passed; 0 failed; 1 ignored; 0 measured; 1579 filtered out; finished in 4.76s
- `final1177-cont1170_hidden_witness_crash_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1585 filtered out; finished in 37.32s
- `final1177-cont1170_hidden_witness_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1585 filtered out; finished in 11.22s
- `final1177-cont1170_hidden_witness_tree_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1585 filtered out; finished in 0.52s
- `final1177-cont1171_reduction_crash_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1585 filtered out; finished in 123.61s
- `final1177-cont1171_reduction_exact_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1585 filtered out; finished in 2.62s
- `final1177-cont1171_reduction_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1585 filtered out; finished in 39.63s
- `final1177-cont1172_compound_rank_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1585 filtered out; finished in 9.10s
- `final1177-cont1174_quotient_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1585 filtered out; finished in 5.92s
- `final1177-cont1176_set_algebra_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1585 filtered out; finished in 5.16s
- `final1177-cont1177_physical_set_crash_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1585 filtered out; finished in 16.89s
- `final1177-cont1177_physical_set_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1585 filtered out; finished in 5.61s
- `final1177-ingress_i0019` exit 0 — test result: ok. 8 passed; 0 failed; 2 ignored; 0 measured; 1576 filtered out; finished in 42.73s
- `final1177-parallel_history_` exit 0 — test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 1558 filtered out; finished in 40.12s

Production source is identical between C (22-root), D (128 churn test addition) and E (only correction of the churn test replay expectation). Regression exits of D and E are listed separately, not conflated with earlier production candidates. Workspace all-target check passed with the original churn test; only the test assertion was modified subsequently.

## Intermediate exact exits

- `check1177a` exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 54.18s
- `build1177a` exit 0 — Finished `test` profile [unoptimized] target(s) in 1m 53s
- `matrix1177a` exit 101 — test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1582 filtered out; finished in 0.05s
- `build1177b` exit 0 — Finished `test` profile [unoptimized] target(s) in 2m 00s
- `matrix1177b` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1582 filtered out; finished in 3.94s
- `build1177c` exit 0 — Finished `test` profile [unoptimized] target(s) in 1m 51s
- `matrix1177c` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1584 filtered out; finished in 3.59s
- `churn1177d` exit 101 — test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1585 filtered out; finished in 0.73s
- `pre1177-cont1121_factor_set_migration_lease` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1582 filtered out; finished in 3.73s
- `pre1177-cont1146_first_witness` exit 0 — test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 1577 filtered out; finished in 10.74s
- `pre1177-cont1170_hidden_witness_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1582 filtered out; finished in 7.66s
- `pre1177-cont1171_reduction_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1582 filtered out; finished in 28.77s
- `pre1177-cont1176_set_algebra_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1582 filtered out; finished in 4.37s
- `prereg1177-cont1121_factor_set_migration_lease` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1584 filtered out; finished in 4.16s
- `prereg1177-cont1146_first_witness` exit 0 — test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 1579 filtered out; finished in 11.82s
- `prereg1177-cont1170_hidden_witness_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1584 filtered out; finished in 8.20s
- `prereg1177-cont1171_reduction_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1584 filtered out; finished in 28.82s
- `precrash1177-cont1177_physical_set_crash_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1584 filtered out; finished in 11.54s

## Selected completed canonical case evidence

```text
CONT1177_ATOM_CHURN commits=128 initial_atoms=4 max_atoms=108 final_atoms=48 rebases=2 elapsed_ms=442.718 native_requested=726480 PASS
CONT1177_PHYSICAL_SET mode=0 roots=22 attempts=3 PASS
CONT1177_PHYSICAL_SET mode=1 roots=22 attempts=3 PASS
CONT1177_PHYSICAL_SET mode=2 roots=22 attempts=3 PASS
CONT1120_FORGED_COUNT mode=0 staged=false factor_and_anti_rejected PASS
CONT1119_TRANSFORMED_OBSERVATIONS mode=0 n=32 staged=false paired=false factor=true canonical=true retries=2 cross_self_count cold PASS
CONT1120_FORGED_COUNT mode=0 staged=false factor_and_anti_rejected PASS
CONT1119_TRANSFORMED_OBSERVATIONS mode=0 n=3 staged=false paired=false factor=true canonical=true retries=2 cross_self_count cold PASS
CONT1120_FORGED_COUNT mode=0 staged=true factor_and_anti_rejected PASS
CONT1119_TRANSFORMED_OBSERVATIONS mode=0 n=32 staged=true paired=false factor=true canonical=true retries=2 cross_self_count cold PASS
CONT1120_FORGED_COUNT mode=0 staged=true factor_and_anti_rejected PASS
CONT1119_TRANSFORMED_OBSERVATIONS mode=0 n=3 staged=true paired=false factor=true canonical=true retries=2 cross_self_count cold PASS
CONT1120_FORGED_COUNT mode=1 staged=false factor_and_anti_rejected PASS
CONT1119_TRANSFORMED_OBSERVATIONS mode=1 n=32 staged=false paired=false factor=true canonical=true retries=2 cross_self_count cold PASS
CONT1120_FORGED_COUNT mode=1 staged=false factor_and_anti_rejected PASS
CONT1119_TRANSFORMED_OBSERVATIONS mode=1 n=3 staged=false paired=false factor=true canonical=true retries=2 cross_self_count cold PASS
CONT1120_FORGED_COUNT mode=1 staged=true factor_and_anti_rejected PASS
CONT1119_TRANSFORMED_OBSERVATIONS mode=1 n=32 staged=true paired=false factor=true canonical=true retries=2 cross_self_count cold PASS
CONT1120_FORGED_COUNT mode=1 staged=true factor_and_anti_rejected PASS
CONT1119_TRANSFORMED_OBSERVATIONS mode=1 n=3 staged=true paired=false factor=true canonical=true retries=2 cross_self_count cold PASS
CONT1120_FORGED_COUNT mode=2 staged=false factor_and_anti_rejected PASS
CONT1119_TRANSFORMED_OBSERVATIONS mode=2 n=32 staged=false paired=false factor=true canonical=true retries=2 cross_self_count cold PASS
CONT1120_FORGED_COUNT mode=2 staged=false factor_and_anti_rejected PASS
CONT1119_TRANSFORMED_OBSERVATIONS mode=2 n=3 staged=false paired=false factor=true canonical=true retries=2 cross_self_count cold PASS
CONT1120_FORGED_COUNT mode=2 staged=true factor_and_anti_rejected PASS
CONT1119_TRANSFORMED_OBSERVATIONS mode=2 n=32 staged=true paired=false factor=true canonical=true retries=2 cross_self_count cold PASS
CONT1120_FORGED_COUNT mode=2 staged=true factor_and_anti_rejected PASS
CONT1119_TRANSFORMED_OBSERVATIONS mode=2 n=3 staged=true paired=false factor=true canonical=true retries=2 cross_self_count cold PASS
CONT1146_SEMANTIC_CRASH recursive=true witness=true aligned=false mode=0 point=extent_reserved PASS
CONT1146_SEMANTIC_CRASH recursive=true witness=true aligned=false mode=0 point=extent_staged PASS
CONT1146_SEMANTIC_CRASH recursive=true witness=true aligned=false mode=0 point=before_prepare PASS
CONT1146_SEMANTIC_CRASH recursive=true witness=true aligned=false mode=0 point=after_prepare PASS
CONT1146_SEMANTIC_CRASH recursive=true witness=true aligned=false mode=0 point=after_commit PASS
CONT1146_SEMANTIC_CRASH recursive=true witness=true aligned=false mode=1 point=extent_reserved PASS
CONT1146_SEMANTIC_CRASH recursive=true witness=true aligned=false mode=1 point=extent_staged PASS
CONT1146_SEMANTIC_CRASH recursive=true witness=true aligned=false mode=1 point=before_prepare PASS
CONT1146_SEMANTIC_CRASH recursive=true witness=true aligned=false mode=1 point=after_prepare PASS
CONT1146_SEMANTIC_CRASH recursive=true witness=true aligned=false mode=1 point=after_commit PASS
CONT1146_SEMANTIC_CRASH recursive=true witness=true aligned=false mode=2 point=extent_reserved PASS
CONT1146_SEMANTIC_CRASH recursive=true witness=true aligned=false mode=2 point=extent_staged PASS
CONT1146_SEMANTIC_CRASH recursive=true witness=true aligned=false mode=2 point=before_prepare PASS
CONT1146_SEMANTIC_CRASH recursive=true witness=true aligned=false mode=2 point=after_prepare PASS
CONT1146_SEMANTIC_CRASH recursive=true witness=true aligned=false mode=2 point=after_commit PASS
CONT1146_WITNESS_CYCLIC rows=5 PASS
CONT1174_WITNESS_HIDDEN_KEY native reduction PASS
CONT1146_WITNESS_LARGE input_mass=16777216 before=(4096, 4194304, 346092, 4194304) after=(8193, 4196352, 346326, 4196352) births=2048 ranges=2048 PASS
CONT1163_REPREPARE mode=0 n=4 offset=0 suffix=1 materialized=false original=after_prepare replacement=Some(("disabled", Some("before_write"))) retry_ms=9.156 scratch_requested=224 native_requested=14828 physical_requested=4170 persistent_requested=38912 history_requested=34 codec_requested=120 native_live_before=10816 native_live_after=11016 PASS
CONT1163_REPREPARE mode=0 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=Some(("disabled", Some("torn_body"))) retry_ms=18.603 scratch_requested=320 native_requested=16748 physical_requested=4670 persistent_requested=41320 history_requested=68 codec_requested=240 native_live_before=11016 native_live_after=11208 PASS
CONT1163_REPREPARE mode=0 n=4 offset=0 suffix=1 materialized=false original=after_prepare replacement=Some(("disabled", Some("torn_root"))) retry_ms=92.621 scratch_requested=224 native_requested=14828 physical_requested=4170 persistent_requested=38912 history_requested=34 codec_requested=120 native_live_before=10816 native_live_after=11016 PASS
CONT1163_REPREPARE mode=0 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=Some(("disabled", Some("after_sync"))) retry_ms=13.675 scratch_requested=320 native_requested=16748 physical_requested=4670 persistent_requested=41320 history_requested=68 codec_requested=240 native_live_before=11016 native_live_after=11208 PASS
CONT1163_REPREPARE mode=0 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=Some(("after_prepare", None)) retry_ms=14.197 scratch_requested=320 native_requested=16748 physical_requested=4670 persistent_requested=41320 history_requested=68 codec_requested=240 native_live_before=11016 native_live_after=11208 PASS
CONT1163_REPREPARE mode=0 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=Some(("after_commit", None)) retry_ms=0.074 scratch_requested=0 native_requested=0 physical_requested=0 persistent_requested=0 history_requested=0 codec_requested=0 native_live_before=11208 native_live_after=11208 PASS
CONT1163_REPREPARE mode=1 n=4 offset=0 suffix=1 materialized=false original=after_prepare replacement=Some(("disabled", Some("before_write"))) retry_ms=11.095 scratch_requested=224 native_requested=14828 physical_requested=4170 persistent_requested=38912 history_requested=34 codec_requested=2933 native_live_before=10816 native_live_after=11016 PASS
CONT1163_REPREPARE mode=1 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=Some(("disabled", Some("torn_body"))) retry_ms=11.834 scratch_requested=320 native_requested=16748 physical_requested=4670 persistent_requested=41320 history_requested=68 codec_requested=3053 native_live_before=11016 native_live_after=11208 PASS
CONT1163_REPREPARE mode=1 n=4 offset=0 suffix=1 materialized=false original=after_prepare replacement=Some(("disabled", Some("torn_root"))) retry_ms=10.779 scratch_requested=224 native_requested=14828 physical_requested=4170 persistent_requested=38912 history_requested=34 codec_requested=2933 native_live_before=10816 native_live_after=11016 PASS
CONT1163_REPREPARE mode=1 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=Some(("disabled", Some("after_sync"))) retry_ms=12.479 scratch_requested=320 native_requested=16748 physical_requested=4670 persistent_requested=41320 history_requested=68 codec_requested=3053 native_live_before=11016 native_live_after=11208 PASS
CONT1163_REPREPARE mode=1 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=Some(("after_prepare", None)) retry_ms=11.745 scratch_requested=320 native_requested=16748 physical_requested=4670 persistent_requested=41320 history_requested=68 codec_requested=3053 native_live_before=11016 native_live_after=11208 PASS
CONT1163_REPREPARE mode=1 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=Some(("after_commit", None)) retry_ms=0.104 scratch_requested=0 native_requested=0 physical_requested=0 persistent_requested=0 history_requested=0 codec_requested=0 native_live_before=11208 native_live_after=11208 PASS
CONT1163_REPREPARE mode=2 n=4 offset=0 suffix=1 materialized=false original=after_prepare replacement=Some(("disabled", Some("before_write"))) retry_ms=14.282 scratch_requested=224 native_requested=14828 physical_requested=4170 persistent_requested=38912 history_requested=34 codec_requested=3035 native_live_before=10816 native_live_after=11016 PASS
CONT1163_REPREPARE mode=2 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=Some(("disabled", Some("torn_body"))) retry_ms=15.716 scratch_requested=320 native_requested=16748 physical_requested=4670 persistent_requested=41320 history_requested=68 codec_requested=3155 native_live_before=11016 native_live_after=11208 PASS
CONT1163_REPREPARE mode=2 n=4 offset=0 suffix=1 materialized=false original=after_prepare replacement=Some(("disabled", Some("torn_root"))) retry_ms=9.891 scratch_requested=224 native_requested=14828 physical_requested=4170 persistent_requested=38912 history_requested=34 codec_requested=3035 native_live_before=10816 native_live_after=11016 PASS
CONT1163_REPREPARE mode=2 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=Some(("disabled", Some("after_sync"))) retry_ms=15.521 scratch_requested=320 native_requested=16748 physical_requested=4670 persistent_requested=41320 history_requested=68 codec_requested=3155 native_live_before=11016 native_live_after=11208 PASS
CONT1163_REPREPARE mode=2 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=Some(("after_prepare", None)) retry_ms=21.105 scratch_requested=320 native_requested=16748 physical_requested=4670 persistent_requested=41320 history_requested=68 codec_requested=3155 native_live_before=11016 native_live_after=11208 PASS
CONT1163_REPREPARE mode=2 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=Some(("after_commit", None)) retry_ms=0.100 scratch_requested=0 native_requested=0 physical_requested=0 persistent_requested=0 history_requested=0 codec_requested=0 native_live_before=11208 native_live_after=11208 PASS
CONT1163_NO_PREPARE mode=0 offset=0 PASS
CONT1163_REPREPARE mode=0 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=None retry_ms=12.401 scratch_requested=320 native_requested=16748 physical_requested=4670 persistent_requested=41320 history_requested=68 codec_requested=240 native_live_before=11016 native_live_after=11208 PASS
CONT1163_REPREPARE mode=0 n=4 offset=0 suffix=1 materialized=false original=after_commit replacement=None retry_ms=0.073 scratch_requested=0 native_requested=0 physical_requested=0 persistent_requested=0 history_requested=0 codec_requested=0 native_live_before=11016 native_live_after=11016 PASS
CONT1163_NO_PREPARE mode=1 offset=0 PASS
CONT1163_REPREPARE mode=1 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=None retry_ms=12.187 scratch_requested=320 native_requested=16748 physical_requested=4670 persistent_requested=41320 history_requested=68 codec_requested=3053 native_live_before=11016 native_live_after=11208 PASS
CONT1163_REPREPARE mode=1 n=4 offset=0 suffix=1 materialized=false original=after_commit replacement=None retry_ms=0.110 scratch_requested=0 native_requested=0 physical_requested=0 persistent_requested=0 history_requested=0 codec_requested=0 native_live_before=11016 native_live_after=11016 PASS
CONT1163_NO_PREPARE mode=2 offset=0 PASS
CONT1163_REPREPARE mode=2 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=None retry_ms=37.712 scratch_requested=320 native_requested=16748 physical_requested=4670 persistent_requested=41320 history_requested=68 codec_requested=3155 native_live_before=11016 native_live_after=11208 PASS
CONT1163_REPREPARE mode=2 n=4 offset=0 suffix=1 materialized=false original=after_commit replacement=None retry_ms=0.109 scratch_requested=0 native_requested=0 physical_requested=0 persistent_requested=0 history_requested=0 codec_requested=0 native_live_before=11016 native_live_after=11016 PASS
CONT1163_REPREPARE mode=0 n=4 offset=4 suffix=5 materialized=true original=after_prepare replacement=Some(("after_prepare", None)) retry_ms=63.175 scratch_requested=672 native_requested=52883 physical_requested=7214 persistent_requested=72856 history_requested=170 codec_requested=600 native_live_before=14880 native_live_after=18288 PASS
CONT1163_REPREPARE mode=1 n=4 offset=4 suffix=5 materialized=true original=after_prepare replacement=Some(("after_prepare", None)) retry_ms=46.611 scratch_requested=672 native_requested=52883 physical_requested=7214 persistent_requested=72856 history_requested=170 codec_requested=3968 native_live_before=14880 native_live_after=18288 PASS
CONT1163_REPREPARE mode=2 n=4 offset=4 suffix=5 materialized=true original=after_prepare replacement=Some(("after_prepare", None)) retry_ms=25.603 scratch_requested=672 native_requested=52883 physical_requested=7214 persistent_requested=72856 history_requested=170 codec_requested=4070 native_live_before=14880 native_live_after=18288 PASS
CONT1163_RECOVERED_LEASE mode=0 staged=false charge=Some((139535, 168062)) PASS
CONT1163_RECOVERED_LEASE mode=0 staged=true charge=Some((149919, 180750)) PASS
CONT1163_RECOVERED_LEASE mode=1 staged=false charge=Some((139535, 168062)) PASS
CONT1163_RECOVERED_LEASE mode=1 staged=true charge=Some((149919, 180750)) PASS
CONT1163_RECOVERED_LEASE mode=2 staged=false charge=Some((139535, 168062)) PASS
CONT1163_RECOVERED_LEASE mode=2 staged=true charge=Some((149919, 180750)) PASS
CONT1163_REPREPARE mode=0 n=4096 offset=1 suffix=1 materialized=false original=after_prepare replacement=None retry_ms=925.084 scratch_requested=320 native_requested=1299880 physical_requested=904709 persistent_requested=16282664 history_requested=68 codec_requested=240 native_live_before=1277488 native_live_after=1277480 PASS
CONT1168_GROUP_CRASH mode=0 point=before_write committed=false PASS
CONT1168_GROUP_CRASH mode=0 point=torn_body committed=false PASS
CONT1168_GROUP_CRASH mode=0 point=torn_root committed=false PASS
CONT1168_GROUP_CRASH mode=0 point=after_sync committed=true PASS
CONT1168_GROUP_CRASH mode=0 point=uncertain committed=true PASS
CONT1168_GROUP_CRASH mode=1 point=before_write committed=false PASS
CONT1168_GROUP_CRASH mode=1 point=torn_body committed=false PASS
CONT1168_GROUP_CRASH mode=1 point=torn_root committed=false PASS
CONT1168_GROUP_CRASH mode=1 point=after_sync committed=true PASS
CONT1168_GROUP_CRASH mode=1 point=uncertain committed=true PASS
CONT1168_GROUP_CRASH mode=2 point=before_write committed=false PASS
CONT1168_GROUP_CRASH mode=2 point=torn_body committed=false PASS
CONT1168_GROUP_CRASH mode=2 point=torn_root committed=false PASS
CONT1168_GROUP_CRASH mode=2 point=after_sync committed=true PASS
CONT1168_GROUP_CRASH mode=2 point=uncertain committed=true PASS
CONT1168_GROUP_LEASE mode=0 staged=false charges=[(2140, 468), (2156, 516)] PASS
CONT1168_GROUP_LEASE mode=0 staged=true charges=[(2140, 468), (2156, 516)] PASS
CONT1168_GROUP_LEASE mode=1 staged=false charges=[(2140, 468), (2156, 516)] PASS
CONT1168_GROUP_LEASE mode=1 staged=true charges=[(2140, 468), (2156, 516)] PASS
CONT1168_GROUP_LEASE mode=2 staged=false charges=[(2140, 468), (2156, 516)] PASS
CONT1168_GROUP_LEASE mode=2 staged=true charges=[(2140, 468), (2156, 516)] PASS
CONT1168_GROUP mode=0 n=4096 group_ms=154.397 metadata_requested=2160 persistent_requested=22664 PASS
CONT1168_GROUP mode=0 n=4 group_ms=4.093 metadata_requested=2160 persistent_requested=11576 PASS
CONT1168_GROUP mode=1 n=4 group_ms=4.152 metadata_requested=2160 persistent_requested=11544 PASS
CONT1168_GROUP mode=2 n=4 group_ms=4.888 metadata_requested=2160 persistent_requested=11544 PASS
CONT1168_STREAM mode=0 PASS
CONT1168_STREAM mode=1 PASS
CONT1168_STREAM mode=2 PASS
CONT1170_WITNESS_CRASH mode=0 point=extent_reserved PASS
CONT1170_WITNESS_CRASH mode=0 point=extent_staged PASS
CONT1170_WITNESS_CRASH mode=0 point=before_prepare PASS
CONT1170_WITNESS_CRASH mode=0 point=after_prepare PASS
CONT1170_WITNESS_CRASH mode=0 point=after_commit PASS
CONT1170_WITNESS_CRASH mode=1 point=extent_reserved PASS
CONT1170_WITNESS_CRASH mode=1 point=extent_staged PASS
CONT1170_WITNESS_CRASH mode=1 point=before_prepare PASS
CONT1170_WITNESS_CRASH mode=1 point=after_prepare PASS
CONT1170_WITNESS_CRASH mode=1 point=after_commit PASS
CONT1170_WITNESS_CRASH mode=2 point=extent_reserved PASS
CONT1170_WITNESS_CRASH mode=2 point=extent_staged PASS
CONT1170_WITNESS_CRASH mode=2 point=before_prepare PASS
CONT1170_WITNESS_CRASH mode=2 point=after_prepare PASS
CONT1170_WITNESS_CRASH mode=2 point=after_commit PASS
CONT1170_WITNESS mode=0 attempts=3 PASS
CONT1170_WITNESS mode=1 attempts=3 PASS
CONT1170_WITNESS mode=2 attempts=3 PASS
CONT1170_WITNESS_ORACLE cases=111132 PASS
CONT1171_REDUCTION_CRASH mode=0 point=extent_reserved PASS
CONT1171_REDUCTION_CRASH mode=0 point=extent_staged PASS
CONT1171_REDUCTION_CRASH mode=0 point=before_prepare PASS
CONT1171_REDUCTION_CRASH mode=0 point=after_prepare PASS
CONT1171_REDUCTION_CRASH mode=0 point=after_commit PASS
CONT1171_REDUCTION_CRASH mode=1 point=extent_reserved PASS
CONT1171_REDUCTION_CRASH mode=1 point=extent_staged PASS
CONT1171_REDUCTION_CRASH mode=1 point=before_prepare PASS
CONT1171_REDUCTION_CRASH mode=1 point=after_prepare PASS
CONT1171_REDUCTION_CRASH mode=1 point=after_commit PASS
CONT1171_REDUCTION_CRASH mode=2 point=extent_reserved PASS
CONT1171_REDUCTION_CRASH mode=2 point=extent_staged PASS
CONT1171_REDUCTION_CRASH mode=2 point=before_prepare PASS
CONT1171_REDUCTION_CRASH mode=2 point=after_prepare PASS
CONT1171_REDUCTION_CRASH mode=2 point=after_commit PASS
CONT1171_REDUCTION_ORACLE cases=65536 PASS
CONT1171_REDUCTION mode=0 roots=32 attempts=3 PASS
CONT1171_REDUCTION mode=1 roots=32 attempts=3 PASS
CONT1171_REDUCTION mode=2 roots=32 attempts=3 PASS
CONT1172_RANK_N4096 left_mass=8192 cancelled=4096 survivors=4096 groups=32 build_ms=1136.740 commit_ms=847.482 native_requested=15804432 PASS
CONT1174_QUOTIENT_N4096 mass=68719476736 direct_set=64->66 historical_witness=64->66 build_ms=631.668 commit_ms=578.703 native_requested=14389792 PASS
CONT1176_SET_ALGEBRA_N4096 input_join_mass=68719476736 union=64->66 project=32->33 difference=32->33 group=32->33 build_ms=873.788 commit_ms=679.283 native_requested=28694744 native_live_delta=15141856 shared_scans=18/27 shared_derived=19 PASS
CONT1177_PHYSICAL_SET_CRASH mode=0 point=extent_reserved PASS
CONT1177_PHYSICAL_SET_CRASH mode=0 point=extent_staged PASS
CONT1177_PHYSICAL_SET_CRASH mode=0 point=before_prepare PASS
CONT1177_PHYSICAL_SET_CRASH mode=0 point=after_prepare PASS
CONT1177_PHYSICAL_SET_CRASH mode=0 point=after_commit PASS
CONT1177_PHYSICAL_SET_CRASH mode=1 point=extent_reserved PASS
CONT1177_PHYSICAL_SET_CRASH mode=1 point=extent_staged PASS
CONT1177_PHYSICAL_SET_CRASH mode=1 point=before_prepare PASS
CONT1177_PHYSICAL_SET_CRASH mode=1 point=after_prepare PASS
CONT1177_PHYSICAL_SET_CRASH mode=1 point=after_commit PASS
CONT1177_PHYSICAL_SET_CRASH mode=2 point=extent_reserved PASS
CONT1177_PHYSICAL_SET_CRASH mode=2 point=extent_staged PASS
CONT1177_PHYSICAL_SET_CRASH mode=2 point=before_prepare PASS
CONT1177_PHYSICAL_SET_CRASH mode=2 point=after_prepare PASS
CONT1177_PHYSICAL_SET_CRASH mode=2 point=after_commit PASS
CONT1177_PHYSICAL_SET mode=0 roots=22 attempts=3 PASS
CONT1177_PHYSICAL_SET mode=1 roots=22 attempts=3 PASS
CONT1177_PHYSICAL_SET mode=2 roots=22 attempts=3 PASS
```
