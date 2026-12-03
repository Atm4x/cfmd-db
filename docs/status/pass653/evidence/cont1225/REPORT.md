# CONT1225 — source-bound mixed archive and exact field permutation cuts

Canonical input CONT1224 C; output C. First observed UTC 2026-12-01T20:05:17+00:00, evidence cutoff 2026-12-01T20:24:12.495983+00:00, elapsed 0:18:55.495983. Packaging excluded. All 5226 input SHA256 entries checked before editing. Rust 1.100.0 offline locked check -j2 test -j1 under 4 GiB; CARGO_PROFILE_TEST_DEBUG=0, CARGO_PROFILE_TEST_CODEGEN_UNITS=256, CARGO_INCREMENTAL=0. PASS653 6/7; ZDM 13/17; I strict 2/10; H scoped 5/10. No broad gate promotion.

## Required #15 archival closure

The pre-migration native SingleFile ordinary checkpoint used to discard the original mixed-effect WAL before a migration anchor could bind it. The canonical early source owner now also supports initial-root, data-only mixed history when no external historical dependency or other migration/portable checkpoint owner is active. It reads pinned published checkpoint and committed WAL, uses the existing first-frame and exact append-only archive tail representation, and verifies complete contiguous causal receipt equality including atomic group identity, exact physical baseline and applicable causal/replay evidence. The same archive is validated on reopen. No parallel publisher, second physical owner, legacy reader, SQL/fallback or guard weakening. The initial candidate A repaired all three strict storage/passthrough/suffix acceptance filters (12 scenarios), but failed an existing mixed inverse crash regression during explicit causal-history retirement. C retains the original early archive only while its causal ledger needs it: the existing retirement transaction takes the unencumbered mixed root together with the effect ledger, restores both on a known failed publication, and protects replay origins and Carrier pins. No removal of historical migration anchors.

## Exact field permutation lemma and endpoint proof

Let F_s,F_t be the admitted field domains. The verified transport accepts this certificate only when the passthrough coordinates and unary ProductField(Input,source) rewrites define a bijection F_s→F_t, preserving owner, value type and rewritten field rules, unchanged relation definitions/column IDs and pinned semantic modules, no owned relationships, same capability definitions. Therefore each extant owner coordinate (f,e,v) maps to precisely (p(f),e,v), with unique inverse; no field is synthesized or lost. This is a coordinate certificate, not a proof of arbitrary schema equivalence. Membership equivalence and typed transform admission remain existing transport checks. An exact causal migration receipt, permanent preimage contract, matching archived native descriptor and complete prefix are required. The durable gate admits this additional proven cut class, not arbitrary field transforms. Runtime checks the same single-cut archive used for the durable gate: independent semantic endpoint replay, exact nonrelation permutation, full source/target Physical replay and equality of logical handles, raw rows, relation domains and allocation frontiers. Graph observations continue using the existing certified archive seam. No inverse marker is required for a standalone *certified* permutation cut; unrelated field rewrite guards unchanged. Negative oracle rejects duplicate source mapping and computed AddI64 transform.

B passed all four formerly ignored strict positive acceptance filters. C fixes the A retirement regression and re-enables all four without modifying their assertions. C completes 18/18 strict positive checkpoint scenarios (3 storage, 6 passthrough lease, 3 suffix, 6 second field rename lease), each including compaction and cold reopen; see exact ledger. This proves checkpoint of the tested single-cut inverse followed by a second rename, not arbitrary inverse transported across multiple prior cuts.

## Mandatory remainder

#15: general stale/owned incidence and local birth/retire prefixes remain; arbitrary cross-epoch inverse transport across RowLocal, rewritten relations, multiple earlier cuts and model-only/finite-only cases not generalized. Do not extend historical subsystems beyond original acceptance; inspect precise required scope before expanding. No new prefix production work this iteration. Archive source proofs and endpoint replay have unbounded aggregate work/scratch at present. #14 unchanged: original arbitrary typed crossing/Bag Rank, structural/shared forest and aggregate scratch including Global/work remain. #16 integrated Q/I/H and #17 bounded writer pause/progress (1/4/16 writers) remain. No whole-workspace suite.

## Changed source files

- `crates/kernel-durability/src/store/causal_ledger.rs`
- `crates/kernel-durability/src/store/migration_history.rs`
- `crates/kernel-durability/src/store/portable_history.rs`
- `crates/kernel-durability/src/store/recovery.rs`
- `crates/kernel-durability/src/store/retention_partition736.rs`
- `crates/kernel-durability/src/store/single_file_backend.rs`
- `crates/kernel-plan/src/runtime_impl/durable/runtime_open.rs`
- `crates/kernel-plan/src/test_parts/parallel_ingress_i0006.rs`
- `crates/kernel-transport/src/typed.rs`

## Build and verification scope

Full kernel-plan --tests check of final C. Scoped integration registration for selected tests, complete original harness restored byte-for-byte; only the four formerly ignored tests and new certificate test are intentional changes. Exact exit codes below.
- A check: exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 47.05s
- A build: exit 0 — Finished `test` profile [unoptimized] target(s) in 1m 40s; Elapsed (wall clock) time (h:mm:ss or m:ss): 1:40.27; Maximum resident set size (kbytes): 3046824
- B check: exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 48.19s
- B build: exit 0 — Finished `test` profile [unoptimized] target(s) in 1m 41s; Elapsed (wall clock) time (h:mm:ss or m:ss): 1:41.54; Maximum resident set size (kbytes): 3048420
- C check: exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 42.28s
- C build: exit 0 — Finished `test` profile [unoptimized] target(s) in 1m 36s; Elapsed (wall clock) time (h:mm:ss or m:ss): 1:36.89; Maximum resident set size (kbytes): 3014576

## Exact integration test ledger — BASELINE

- cont1224_epoch_group_field_lease_acceptance exit 101 — thread 'tests::cont1224_epoch_group_field_lease_acceptance' (106137) panicked at crates/kernel-plan/src/test_parts/parallel_ingress_i0006.rs:406:23:; unexpected epoch group checkpoint Durability(Protocol { offset: 0, reason: "historical checkpoint requires exact occurrence Γ beyond migration-only history" }); test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 474 filtered out; finished in 0.12s
  - test tests::cont1224_epoch_group_field_lease_acceptance ... CONT1224_EPOCH_GROUP_CREDIT mode=0 lease=Some(false) before=(256, 4096, 8388608, 1048576) after=(254, 4083, 8387023, 1048236)
- cont1224_epoch_group_lease_acceptance exit 101 — thread 'tests::cont1224_epoch_group_lease_acceptance' (106135) panicked at crates/kernel-plan/src/test_parts/parallel_ingress_i0006.rs:406:23:; unexpected epoch group checkpoint Durability(Protocol { offset: 0, reason: "retained schema epoch lacks a contiguous certified archival source" }); test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 474 filtered out; finished in 0.43s
  - test tests::cont1224_epoch_group_lease_acceptance ... CONT1224_EPOCH_GROUP_CREDIT mode=0 lease=Some(false) before=(256, 4096, 8388608, 1048576) after=(254, 4087, 8387251, 1048524)
  - CONT1224_EPOCH_GROUP mode=0 lease=Some(false) next_rename=false exact_handle=true private_rollback=true checkpoint=true PASS
  - CONT1224_EPOCH_GROUP_CREDIT mode=0 lease=Some(true) before=(256, 4096, 8388608, 1048576) after=(254, 4087, 8387251, 1048524)
  - CONT1224_EPOCH_GROUP mode=0 lease=Some(true) next_rename=false exact_handle=true private_rollback=true checkpoint=true PASS
  - CONT1224_EPOCH_GROUP_CREDIT mode=1 lease=Some(false) before=(256, 4096, 8388608, 1048576) after=(254, 4087, 8387251, 1048524)
- cont1224_epoch_group_storage_acceptance exit 101 — thread 'tests::cont1224_epoch_group_storage_acceptance' (106133) panicked at crates/kernel-plan/src/test_parts/parallel_ingress_i0006.rs:406:23:; unexpected epoch group checkpoint Durability(Protocol { offset: 0, reason: "retained schema epoch lacks a contiguous certified archival source" }); test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 474 filtered out; finished in 0.30s
  - test tests::cont1224_epoch_group_storage_acceptance ... CONT1224_EPOCH_GROUP mode=0 lease=None next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS

## Exact integration test ledger — REG-A

- cont1224_epoch_group_field_lease_acceptance exit 101 — thread 'tests::cont1224_epoch_group_field_lease_acceptance' (107085) panicked at crates/kernel-plan/src/test_parts/parallel_ingress_i0006.rs:406:23:; unexpected epoch group checkpoint Durability(Protocol { offset: 0, reason: "historical checkpoint requires exact occurrence Γ beyond migration-only history" }); test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 474 filtered out; finished in 0.14s; WALL=0.14 CPU=0.10 RSS=79252
  - test tests::cont1224_epoch_group_field_lease_acceptance ... CONT1224_EPOCH_GROUP_CREDIT mode=0 lease=Some(false) before=(256, 4096, 8388608, 1048576) after=(254, 4083, 8387023, 1048236)
- cont1224_epoch_group_lease_acceptance exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 474 filtered out; finished in 1.02s; WALL=1.02 CPU=0.87 RSS=62868
  - test tests::cont1224_epoch_group_lease_acceptance ... CONT1224_EPOCH_GROUP_CREDIT mode=0 lease=Some(false) before=(256, 4096, 8388608, 1048576) after=(254, 4087, 8387251, 1048524)
  - CONT1224_EPOCH_GROUP mode=0 lease=Some(false) next_rename=false exact_handle=true private_rollback=true checkpoint=true PASS
  - CONT1224_EPOCH_GROUP_CREDIT mode=0 lease=Some(true) before=(256, 4096, 8388608, 1048576) after=(254, 4087, 8387251, 1048524)
  - CONT1224_EPOCH_GROUP mode=0 lease=Some(true) next_rename=false exact_handle=true private_rollback=true checkpoint=true PASS
  - CONT1224_EPOCH_GROUP_CREDIT mode=1 lease=Some(false) before=(256, 4096, 8388608, 1048576) after=(254, 4087, 8387251, 1048524)
  - CONT1224_EPOCH_GROUP mode=1 lease=Some(false) next_rename=false exact_handle=true private_rollback=true checkpoint=true PASS
  - CONT1224_EPOCH_GROUP_CREDIT mode=1 lease=Some(true) before=(256, 4096, 8388608, 1048576) after=(254, 4087, 8387251, 1048524)
  - CONT1224_EPOCH_GROUP mode=1 lease=Some(true) next_rename=false exact_handle=true private_rollback=true checkpoint=true PASS
  - CONT1224_EPOCH_GROUP_CREDIT mode=2 lease=Some(false) before=(256, 4096, 8388608, 1048576) after=(254, 4087, 8387251, 1048524)
  - CONT1224_EPOCH_GROUP mode=2 lease=Some(false) next_rename=false exact_handle=true private_rollback=true checkpoint=true PASS
  - CONT1224_EPOCH_GROUP_CREDIT mode=2 lease=Some(true) before=(256, 4096, 8388608, 1048576) after=(254, 4087, 8387251, 1048524)
  - CONT1224_EPOCH_GROUP mode=2 lease=Some(true) next_rename=false exact_handle=true private_rollback=true checkpoint=true PASS
- cont1224_epoch_group_storage_acceptance exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 474 filtered out; finished in 0.37s; WALL=0.40 CPU=0.29 RSS=62312
  - test tests::cont1224_epoch_group_storage_acceptance ... CONT1224_EPOCH_GROUP mode=0 lease=None next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
  - CONT1224_EPOCH_GROUP mode=1 lease=None next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
  - CONT1224_EPOCH_GROUP mode=2 lease=None next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
- cont1224_epoch_group_suffix_acceptance exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 474 filtered out; finished in 0.32s; WALL=0.32 CPU=0.26 RSS=61776
  - test tests::cont1224_epoch_group_suffix_acceptance ... CONT1224_EPOCH_SUFFIX mode=0 committed_suffix=true private_prefix=true conflict_rollback=true checkpoint=true PASS
  - CONT1224_EPOCH_SUFFIX mode=1 committed_suffix=true private_prefix=true conflict_rollback=true checkpoint=true PASS
  - CONT1224_EPOCH_SUFFIX mode=2 committed_suffix=true private_prefix=true conflict_rollback=true checkpoint=true PASS

## Exact integration test ledger — REG-A-EXTRA

- cont1219_guarded_group_lease_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 474 filtered out; finished in 0.61s; WALL=0.61 CPU=0.44 RSS=60508
  - test tests::cont1219_guarded_group_lease_matrix ... CONT1219_GUARDED_CREDIT 0 Some(false) prefixed=false (256, 4096, 8388608, 1048576) (253, 4075, 8385640, 1047594)
  - CONT1219_GUARDED_GROUP 0 Some(false) prefixed=false PASS
  - CONT1219_GUARDED_CREDIT 0 Some(false) prefixed=true (256, 4096, 8388608, 1048576) (253, 4073, 8385106, 1047440)
  - CONT1219_GUARDED_GROUP 0 Some(false) prefixed=true PASS
  - CONT1219_GUARDED_CREDIT 0 Some(true) prefixed=false (256, 4096, 8388608, 1048576) (253, 4075, 8385640, 1047594)
  - CONT1219_GUARDED_GROUP 0 Some(true) prefixed=false PASS
  - CONT1219_GUARDED_CREDIT 0 Some(true) prefixed=true (256, 4096, 8388608, 1048576) (253, 4073, 8385106, 1047440)
  - CONT1219_GUARDED_GROUP 0 Some(true) prefixed=true PASS
  - CONT1219_GUARDED_CREDIT 1 Some(false) prefixed=false (256, 4096, 8388608, 1048576) (253, 4075, 8385640, 1047594)
  - CONT1219_GUARDED_GROUP 1 Some(false) prefixed=false PASS
  - CONT1219_GUARDED_CREDIT 1 Some(false) prefixed=true (256, 4096, 8388608, 1048576) (253, 4073, 8385106, 1047440)
  - CONT1219_GUARDED_GROUP 1 Some(false) prefixed=true PASS
  - CONT1219_GUARDED_CREDIT 1 Some(true) prefixed=false (256, 4096, 8388608, 1048576) (253, 4075, 8385640, 1047594)
  - CONT1219_GUARDED_GROUP 1 Some(true) prefixed=false PASS
  - CONT1219_GUARDED_CREDIT 1 Some(true) prefixed=true (256, 4096, 8388608, 1048576) (253, 4073, 8385106, 1047440)
  - CONT1219_GUARDED_GROUP 1 Some(true) prefixed=true PASS
  - CONT1219_GUARDED_CREDIT 2 Some(false) prefixed=false (256, 4096, 8388608, 1048576) (253, 4075, 8385640, 1047594)
  - CONT1219_GUARDED_GROUP 2 Some(false) prefixed=false PASS
  - CONT1219_GUARDED_CREDIT 2 Some(false) prefixed=true (256, 4096, 8388608, 1048576) (253, 4073, 8385106, 1047440)
  - CONT1219_GUARDED_GROUP 2 Some(false) prefixed=true PASS
  - CONT1219_GUARDED_CREDIT 2 Some(true) prefixed=false (256, 4096, 8388608, 1048576) (253, 4075, 8385640, 1047594)
  - CONT1219_GUARDED_GROUP 2 Some(true) prefixed=false PASS
  - CONT1219_GUARDED_CREDIT 2 Some(true) prefixed=true (256, 4096, 8388608, 1048576) (253, 4073, 8385106, 1047440)
  - CONT1219_GUARDED_GROUP 2 Some(true) prefixed=true PASS
- cont1222_mixed_inverse_group_lease_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 474 filtered out; finished in 1.25s; WALL=1.25 CPU=1.12 RSS=60948
  - test tests::cont1222_mixed_inverse_group_lease_matrix ... CONT1222_MIXED_INVERSE_CREDIT mode=0 lease=Some(false) coordinates=18 bytes=2371 work=160
  - CONT1222_MIXED_INVERSE_GROUP mode=0 lease=Some(false) returning_field=true exact_duplicate_identity=true private_model_inverse=true cold_retry=true PASS
  - CONT1222_MIXED_INVERSE_CREDIT mode=0 lease=Some(true) coordinates=18 bytes=2371 work=160
  - CONT1222_MIXED_INVERSE_GROUP mode=0 lease=Some(true) returning_field=true exact_duplicate_identity=true private_model_inverse=true cold_retry=true PASS
  - CONT1222_MIXED_INVERSE_CREDIT mode=1 lease=Some(false) coordinates=18 bytes=2371 work=160
  - CONT1222_MIXED_INVERSE_GROUP mode=1 lease=Some(false) returning_field=true exact_duplicate_identity=true private_model_inverse=true cold_retry=true PASS
  - CONT1222_MIXED_INVERSE_CREDIT mode=1 lease=Some(true) coordinates=18 bytes=2371 work=160
  - CONT1222_MIXED_INVERSE_GROUP mode=1 lease=Some(true) returning_field=true exact_duplicate_identity=true private_model_inverse=true cold_retry=true PASS
  - CONT1222_MIXED_INVERSE_CREDIT mode=2 lease=Some(false) coordinates=18 bytes=2371 work=160
  - CONT1222_MIXED_INVERSE_GROUP mode=2 lease=Some(false) returning_field=true exact_duplicate_identity=true private_model_inverse=true cold_retry=true PASS
  - CONT1222_MIXED_INVERSE_CREDIT mode=2 lease=Some(true) coordinates=18 bytes=2371 work=160
  - CONT1222_MIXED_INVERSE_GROUP mode=2 lease=Some(true) returning_field=true exact_duplicate_identity=true private_model_inverse=true cold_retry=true PASS
- cont1223_mixed_inverse_crash_matrix exit 101 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 474 filtered out; finished in 0.02s; thread 'tests::cont1223_mixed_inverse_crash_matrix' (107592) panicked at crates/kernel-plan/src/test_parts/cont1168_relation_group.rs:841:54:; called `Result::unwrap()` on an `Err` value: Durability(Protocol { offset: 0, reason: "sanitized relation archive differs from retained causal lineage" }); test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 474 filtered out; finished in 0.61s; WALL=0.61 CPU=0.32 RSS=74848
  - CONT1223_MIXED_INVERSE_CRASH mode=0 point=before_write committed=false PASS
  - CONT1223_MIXED_INVERSE_CRASH mode=0 point=torn_body committed=false PASS
  - CONT1223_MIXED_INVERSE_CRASH mode=0 point=torn_root committed=false PASS
  - CONT1223_MIXED_INVERSE_CRASH mode=0 point=after_sync committed=true PASS
  - CONT1223_MIXED_INVERSE_CRASH mode=0 point=uncertain committed=true PASS
- cont1223_reference_prefix_lease_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 474 filtered out; finished in 1.60s; WALL=1.60 CPU=1.47 RSS=62376
  - test tests::cont1223_reference_prefix_lease_matrix ... CONT1223_REFERENCE_CREDIT 0 Some(false) coordinates=12 bytes=3929 work=1324
  - CONT1223_REFERENCE_PREFIX mode=0 lease=Some(false) PASS
  - CONT1223_REFERENCE_CREDIT 0 Some(true) coordinates=12 bytes=3929 work=1324
  - CONT1223_REFERENCE_PREFIX mode=0 lease=Some(true) PASS
  - CONT1223_REFERENCE_CREDIT 1 Some(false) coordinates=12 bytes=3929 work=1324
  - CONT1223_REFERENCE_PREFIX mode=1 lease=Some(false) PASS
  - CONT1223_REFERENCE_CREDIT 1 Some(true) coordinates=12 bytes=3929 work=1324
  - CONT1223_REFERENCE_PREFIX mode=1 lease=Some(true) PASS
  - CONT1223_REFERENCE_CREDIT 2 Some(false) coordinates=12 bytes=3929 work=1324
  - CONT1223_REFERENCE_PREFIX mode=2 lease=Some(false) PASS
  - CONT1223_REFERENCE_CREDIT 2 Some(true) coordinates=12 bytes=3929 work=1324
  - CONT1223_REFERENCE_PREFIX mode=2 lease=Some(true) PASS
- cont1224_epoch_group_crash_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 474 filtered out; finished in 0.02s; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 474 filtered out; finished in 0.02s; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 474 filtered out; finished in 0.03s; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 474 filtered out; finished in 1.95s; WALL=1.95 CPU=1.39 RSS=58968
  - CONT1224_EPOCH_GROUP_CRASH mode=0 point=before_write committed=false checkpoint=true PASS
  - CONT1224_EPOCH_GROUP_CRASH mode=0 point=torn_body committed=false checkpoint=true PASS
  - CONT1224_EPOCH_GROUP_CRASH mode=0 point=torn_root committed=false checkpoint=true PASS
  - CONT1224_EPOCH_GROUP_CRASH mode=0 point=after_sync committed=true checkpoint=true PASS
  - CONT1224_EPOCH_GROUP_CRASH mode=0 point=uncertain committed=true checkpoint=true PASS
  - CONT1224_EPOCH_GROUP_CRASH mode=1 point=before_write committed=false checkpoint=true PASS
  - CONT1224_EPOCH_GROUP_CRASH mode=1 point=torn_body committed=false checkpoint=true PASS
  - CONT1224_EPOCH_GROUP_CRASH mode=1 point=torn_root committed=false checkpoint=true PASS
  - CONT1224_EPOCH_GROUP_CRASH mode=1 point=after_sync committed=true checkpoint=true PASS
  - CONT1224_EPOCH_GROUP_CRASH mode=1 point=uncertain committed=true checkpoint=true PASS
  - CONT1224_EPOCH_GROUP_CRASH mode=2 point=before_write committed=false checkpoint=true PASS
  - CONT1224_EPOCH_GROUP_CRASH mode=2 point=torn_body committed=false checkpoint=true PASS
  - CONT1224_EPOCH_GROUP_CRASH mode=2 point=torn_root committed=false checkpoint=true PASS
  - CONT1224_EPOCH_GROUP_CRASH mode=2 point=after_sync committed=true checkpoint=true PASS
  - CONT1224_EPOCH_GROUP_CRASH mode=2 point=uncertain committed=true checkpoint=true PASS
- ingress_i0006_epoch_inverse_rolling_lease exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 474 filtered out; finished in 1.11s; WALL=1.11 CPU=0.95 RSS=59148
  - test tests::ingress_i0006_epoch_inverse_rolling_lease ... I0006 epoch checkpoint BLOCKED H mode=0 staged=false
  - I0006 epoch mode=0 staged=false baseline=false PASS
  - I0006 epoch checkpoint BLOCKED H mode=0 staged=true
  - I0006 epoch mode=0 staged=true baseline=false PASS
  - I0006 epoch checkpoint BLOCKED H mode=1 staged=false
  - I0006 epoch mode=1 staged=false baseline=false PASS
  - I0006 epoch checkpoint BLOCKED H mode=1 staged=true
  - I0006 epoch mode=1 staged=true baseline=false PASS
  - I0006 epoch checkpoint BLOCKED H mode=2 staged=false
  - I0006 epoch mode=2 staged=false baseline=false PASS
  - I0006 epoch checkpoint BLOCKED H mode=2 staged=true
  - I0006 epoch mode=2 staged=true baseline=false PASS
- ingress_i0017_reference_prefix_rolling_lease exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 474 filtered out; finished in 3.34s; WALL=3.34 CPU=3.00 RSS=62220

## Exact integration test ledger — REG-B

- cont1224_epoch_group_field_lease_acceptance exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 474 filtered out; finished in 1.67s; WALL=1.68 CPU=1.50 RSS=62700
  - test tests::cont1224_epoch_group_field_lease_acceptance ... CONT1224_EPOCH_GROUP_CREDIT mode=0 lease=Some(false) before=(256, 4096, 8388608, 1048576) after=(254, 4083, 8387023, 1048236)
  - CONT1224_EPOCH_GROUP mode=0 lease=Some(false) next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
  - CONT1224_EPOCH_GROUP_CREDIT mode=0 lease=Some(true) before=(256, 4096, 8388608, 1048576) after=(254, 4083, 8387023, 1048236)
  - CONT1224_EPOCH_GROUP mode=0 lease=Some(true) next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
  - CONT1224_EPOCH_GROUP_CREDIT mode=1 lease=Some(false) before=(256, 4096, 8388608, 1048576) after=(254, 4083, 8387023, 1048236)
  - CONT1224_EPOCH_GROUP mode=1 lease=Some(false) next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
  - CONT1224_EPOCH_GROUP_CREDIT mode=1 lease=Some(true) before=(256, 4096, 8388608, 1048576) after=(254, 4083, 8387023, 1048236)
  - CONT1224_EPOCH_GROUP mode=1 lease=Some(true) next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
  - CONT1224_EPOCH_GROUP_CREDIT mode=2 lease=Some(false) before=(256, 4096, 8388608, 1048576) after=(254, 4083, 8387023, 1048236)
  - CONT1224_EPOCH_GROUP mode=2 lease=Some(false) next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
  - CONT1224_EPOCH_GROUP_CREDIT mode=2 lease=Some(true) before=(256, 4096, 8388608, 1048576) after=(254, 4083, 8387023, 1048236)
  - CONT1224_EPOCH_GROUP mode=2 lease=Some(true) next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
- cont1224_epoch_group_lease_acceptance exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 474 filtered out; finished in 1.39s; WALL=1.39 CPU=1.21 RSS=62980
  - test tests::cont1224_epoch_group_lease_acceptance ... CONT1224_EPOCH_GROUP_CREDIT mode=0 lease=Some(false) before=(256, 4096, 8388608, 1048576) after=(254, 4087, 8387251, 1048524)
  - CONT1224_EPOCH_GROUP mode=0 lease=Some(false) next_rename=false exact_handle=true private_rollback=true checkpoint=true PASS
  - CONT1224_EPOCH_GROUP_CREDIT mode=0 lease=Some(true) before=(256, 4096, 8388608, 1048576) after=(254, 4087, 8387251, 1048524)
  - CONT1224_EPOCH_GROUP mode=0 lease=Some(true) next_rename=false exact_handle=true private_rollback=true checkpoint=true PASS
  - CONT1224_EPOCH_GROUP_CREDIT mode=1 lease=Some(false) before=(256, 4096, 8388608, 1048576) after=(254, 4087, 8387251, 1048524)
  - CONT1224_EPOCH_GROUP mode=1 lease=Some(false) next_rename=false exact_handle=true private_rollback=true checkpoint=true PASS
  - CONT1224_EPOCH_GROUP_CREDIT mode=1 lease=Some(true) before=(256, 4096, 8388608, 1048576) after=(254, 4087, 8387251, 1048524)
  - CONT1224_EPOCH_GROUP mode=1 lease=Some(true) next_rename=false exact_handle=true private_rollback=true checkpoint=true PASS
  - CONT1224_EPOCH_GROUP_CREDIT mode=2 lease=Some(false) before=(256, 4096, 8388608, 1048576) after=(254, 4087, 8387251, 1048524)
  - CONT1224_EPOCH_GROUP mode=2 lease=Some(false) next_rename=false exact_handle=true private_rollback=true checkpoint=true PASS
  - CONT1224_EPOCH_GROUP_CREDIT mode=2 lease=Some(true) before=(256, 4096, 8388608, 1048576) after=(254, 4087, 8387251, 1048524)
  - CONT1224_EPOCH_GROUP mode=2 lease=Some(true) next_rename=false exact_handle=true private_rollback=true checkpoint=true PASS
- cont1224_epoch_group_storage_acceptance exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 474 filtered out; finished in 0.63s; WALL=0.63 CPU=0.51 RSS=61720
  - test tests::cont1224_epoch_group_storage_acceptance ... CONT1224_EPOCH_GROUP mode=0 lease=None next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
  - CONT1224_EPOCH_GROUP mode=1 lease=None next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
  - CONT1224_EPOCH_GROUP mode=2 lease=None next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
- cont1224_epoch_group_suffix_acceptance exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 474 filtered out; finished in 0.61s; WALL=0.61 CPU=0.52 RSS=61416
  - test tests::cont1224_epoch_group_suffix_acceptance ... CONT1224_EPOCH_SUFFIX mode=0 committed_suffix=true private_prefix=true conflict_rollback=true checkpoint=true PASS
  - CONT1224_EPOCH_SUFFIX mode=1 committed_suffix=true private_prefix=true conflict_rollback=true checkpoint=true PASS
  - CONT1224_EPOCH_SUFFIX mode=2 committed_suffix=true private_prefix=true conflict_rollback=true checkpoint=true PASS

## Exact integration test ledger — REG-C

- cont1172_compound_rank_n4096 exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 475 filtered out; finished in 17.39s; WALL=17.39 CPU=17.16 RSS=103988
  - test tests::cont1172_compound_rank_n4096 ... CONT1172_RANK_N4096 left_mass=8192 cancelled=4096 survivors=4096 groups=32 build_ms=976.914 commit_ms=3190.159 native_requested=19072144 PASS
- cont1179_shared_rank_runtime_n4096 exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 475 filtered out; finished in 10.89s; WALL=10.90 CPU=10.58 RSS=106180
  - test tests::cont1179_shared_rank_runtime_n4096 ... CONT1180_PHASE build 0.000s
  - CONT1180_PHASE initial_stats 0.977s
  - CONT1180_PHASE initial_group 0.984s
  - CONT1180_PHASE create 0.984s
  - CONT1180_PHASE checkpoint 1.200s
  - CONT1180_PHASE authority 1.697s
  - CONT1180_PHASE issue 1.754s
  - CONT1180_PHASE commit 3.184s
  - CONT1180_PHASE signed_mass 4.424s
  - CONT1180_PHASE range_address 4.424s
  - CONT1180_PHASE pinned_stats 4.452s
  - CONT1180_PHASE current_stats 4.459s
  - CONT1180_PHASE cold_open 4.476s
  - CONT1180_PHASE cold_verify 7.601s
  - CONT1180_PHASE cold_checkpoint 7.612s
  - CONT1180_PHASE compact 8.632s
  - CONT1180_PHASE reopen 8.640s
  - CONT1180_PHASE reopen_verify 10.833s
  - CONT1179_SHARED_RANK_N4096 input_mass=68719476736 projected_classes=4096 intersection=16 selected=68585259008->68585324544 build_ms=976.996 commit_ms=1239.253 native_requested=25346488 before=(35781, 68585259008, 1442968, 68585259008) after=(71561, 68585324544, 1443152, 68585324544) PASS
- cont1215_cascade_crash_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 475 filtered out; finished in 0.03s; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 475 filtered out; finished in 0.02s; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 475 filtered out; finished in 0.03s; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 475 filtered out; finished in 1.39s; WALL=1.39 CPU=0.99 RSS=61772
  - CONT1215_CASCADE_CRASH mode=0 point=before_write committed=false PASS
  - CONT1215_CASCADE_CRASH mode=0 point=torn_body committed=false PASS
  - CONT1215_CASCADE_CRASH mode=0 point=torn_root committed=false PASS
  - CONT1215_CASCADE_CRASH mode=0 point=after_sync committed=true PASS
  - CONT1215_CASCADE_CRASH mode=0 point=uncertain committed=true PASS
  - CONT1215_CASCADE_CRASH mode=1 point=before_write committed=false PASS
  - CONT1215_CASCADE_CRASH mode=1 point=torn_body committed=false PASS
  - CONT1215_CASCADE_CRASH mode=1 point=torn_root committed=false PASS
  - CONT1215_CASCADE_CRASH mode=1 point=after_sync committed=true PASS
  - CONT1215_CASCADE_CRASH mode=1 point=uncertain committed=true PASS
  - CONT1215_CASCADE_CRASH mode=2 point=before_write committed=false PASS
  - CONT1215_CASCADE_CRASH mode=2 point=torn_body committed=false PASS
  - CONT1215_CASCADE_CRASH mode=2 point=torn_root committed=false PASS
  - CONT1215_CASCADE_CRASH mode=2 point=after_sync committed=true PASS
  - CONT1215_CASCADE_CRASH mode=2 point=uncertain committed=true PASS
- cont1219_guarded_crash_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 475 filtered out; finished in 0.01s; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 475 filtered out; finished in 0.01s; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 475 filtered out; finished in 0.01s; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 475 filtered out; finished in 0.60s; WALL=0.59 CPU=0.35 RSS=60808
  - CONT1219_GUARDED_CRASH mode=0 point=before_write committed=false PASS
  - CONT1219_GUARDED_CRASH mode=0 point=torn_body committed=false PASS
  - CONT1219_GUARDED_CRASH mode=0 point=torn_root committed=false PASS
  - CONT1219_GUARDED_CRASH mode=0 point=after_sync committed=true PASS
  - CONT1219_GUARDED_CRASH mode=0 point=uncertain committed=true PASS
  - CONT1219_GUARDED_CRASH mode=1 point=before_write committed=false PASS
  - CONT1219_GUARDED_CRASH mode=1 point=torn_body committed=false PASS
  - CONT1219_GUARDED_CRASH mode=1 point=torn_root committed=false PASS
  - CONT1219_GUARDED_CRASH mode=1 point=after_sync committed=true PASS
  - CONT1219_GUARDED_CRASH mode=1 point=uncertain committed=true PASS
  - CONT1219_GUARDED_CRASH mode=2 point=before_write committed=false PASS
  - CONT1219_GUARDED_CRASH mode=2 point=torn_body committed=false PASS
  - CONT1219_GUARDED_CRASH mode=2 point=torn_root committed=false PASS
  - CONT1219_GUARDED_CRASH mode=2 point=after_sync committed=true PASS
  - CONT1219_GUARDED_CRASH mode=2 point=uncertain committed=true PASS
- cont1219_guarded_group_lease_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 475 filtered out; finished in 0.51s; WALL=0.51 CPU=0.38 RSS=63372
  - test tests::cont1219_guarded_group_lease_matrix ... CONT1219_GUARDED_CREDIT 0 Some(false) prefixed=false (256, 4096, 8388608, 1048576) (253, 4075, 8385640, 1047594)
  - CONT1219_GUARDED_GROUP 0 Some(false) prefixed=false PASS
  - CONT1219_GUARDED_CREDIT 0 Some(false) prefixed=true (256, 4096, 8388608, 1048576) (253, 4073, 8385106, 1047440)
  - CONT1219_GUARDED_GROUP 0 Some(false) prefixed=true PASS
  - CONT1219_GUARDED_CREDIT 0 Some(true) prefixed=false (256, 4096, 8388608, 1048576) (253, 4075, 8385640, 1047594)
  - CONT1219_GUARDED_GROUP 0 Some(true) prefixed=false PASS
  - CONT1219_GUARDED_CREDIT 0 Some(true) prefixed=true (256, 4096, 8388608, 1048576) (253, 4073, 8385106, 1047440)
  - CONT1219_GUARDED_GROUP 0 Some(true) prefixed=true PASS
  - CONT1219_GUARDED_CREDIT 1 Some(false) prefixed=false (256, 4096, 8388608, 1048576) (253, 4075, 8385640, 1047594)
  - CONT1219_GUARDED_GROUP 1 Some(false) prefixed=false PASS
  - CONT1219_GUARDED_CREDIT 1 Some(false) prefixed=true (256, 4096, 8388608, 1048576) (253, 4073, 8385106, 1047440)
  - CONT1219_GUARDED_GROUP 1 Some(false) prefixed=true PASS
  - CONT1219_GUARDED_CREDIT 1 Some(true) prefixed=false (256, 4096, 8388608, 1048576) (253, 4075, 8385640, 1047594)
  - CONT1219_GUARDED_GROUP 1 Some(true) prefixed=false PASS
  - CONT1219_GUARDED_CREDIT 1 Some(true) prefixed=true (256, 4096, 8388608, 1048576) (253, 4073, 8385106, 1047440)
  - CONT1219_GUARDED_GROUP 1 Some(true) prefixed=true PASS
  - CONT1219_GUARDED_CREDIT 2 Some(false) prefixed=false (256, 4096, 8388608, 1048576) (253, 4075, 8385640, 1047594)
  - CONT1219_GUARDED_GROUP 2 Some(false) prefixed=false PASS
  - CONT1219_GUARDED_CREDIT 2 Some(false) prefixed=true (256, 4096, 8388608, 1048576) (253, 4073, 8385106, 1047440)
  - CONT1219_GUARDED_GROUP 2 Some(false) prefixed=true PASS
  - CONT1219_GUARDED_CREDIT 2 Some(true) prefixed=false (256, 4096, 8388608, 1048576) (253, 4075, 8385640, 1047594)
  - CONT1219_GUARDED_GROUP 2 Some(true) prefixed=false PASS
  - CONT1219_GUARDED_CREDIT 2 Some(true) prefixed=true (256, 4096, 8388608, 1048576) (253, 4073, 8385106, 1047440)
  - CONT1219_GUARDED_GROUP 2 Some(true) prefixed=true PASS
- cont1219_guarded_group_storage_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 475 filtered out; finished in 0.22s; WALL=0.22 CPU=0.15 RSS=61236
  - test tests::cont1219_guarded_group_storage_matrix ... CONT1219_GUARDED_GROUP 0 None prefixed=false PASS
  - CONT1219_GUARDED_GROUP 0 None prefixed=true PASS
  - CONT1219_GUARDED_GROUP 1 None prefixed=false PASS
  - CONT1219_GUARDED_GROUP 1 None prefixed=true PASS
  - CONT1219_GUARDED_GROUP 2 None prefixed=false PASS
  - CONT1219_GUARDED_GROUP 2 None prefixed=true PASS
- cont1222_mixed_inverse_group_lease_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 475 filtered out; finished in 1.20s; WALL=1.20 CPU=1.07 RSS=63976
  - test tests::cont1222_mixed_inverse_group_lease_matrix ... CONT1222_MIXED_INVERSE_CREDIT mode=0 lease=Some(false) coordinates=18 bytes=2371 work=160
  - CONT1222_MIXED_INVERSE_GROUP mode=0 lease=Some(false) returning_field=true exact_duplicate_identity=true private_model_inverse=true cold_retry=true PASS
  - CONT1222_MIXED_INVERSE_CREDIT mode=0 lease=Some(true) coordinates=18 bytes=2371 work=160
  - CONT1222_MIXED_INVERSE_GROUP mode=0 lease=Some(true) returning_field=true exact_duplicate_identity=true private_model_inverse=true cold_retry=true PASS
  - CONT1222_MIXED_INVERSE_CREDIT mode=1 lease=Some(false) coordinates=18 bytes=2371 work=160
  - CONT1222_MIXED_INVERSE_GROUP mode=1 lease=Some(false) returning_field=true exact_duplicate_identity=true private_model_inverse=true cold_retry=true PASS
  - CONT1222_MIXED_INVERSE_CREDIT mode=1 lease=Some(true) coordinates=18 bytes=2371 work=160
  - CONT1222_MIXED_INVERSE_GROUP mode=1 lease=Some(true) returning_field=true exact_duplicate_identity=true private_model_inverse=true cold_retry=true PASS
  - CONT1222_MIXED_INVERSE_CREDIT mode=2 lease=Some(false) coordinates=18 bytes=2371 work=160
  - CONT1222_MIXED_INVERSE_GROUP mode=2 lease=Some(false) returning_field=true exact_duplicate_identity=true private_model_inverse=true cold_retry=true PASS
  - CONT1222_MIXED_INVERSE_CREDIT mode=2 lease=Some(true) coordinates=18 bytes=2371 work=160
  - CONT1222_MIXED_INVERSE_GROUP mode=2 lease=Some(true) returning_field=true exact_duplicate_identity=true private_model_inverse=true cold_retry=true PASS
- cont1222_mixed_inverse_group_storage_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 475 filtered out; finished in 0.31s; WALL=0.31 CPU=0.20 RSS=57172
  - test tests::cont1222_mixed_inverse_group_storage_matrix ... CONT1222_MIXED_INVERSE_GROUP mode=0 lease=None returning_field=true exact_duplicate_identity=true private_model_inverse=true cold_retry=true PASS
  - CONT1222_MIXED_INVERSE_GROUP mode=1 lease=None returning_field=true exact_duplicate_identity=true private_model_inverse=true cold_retry=true PASS
  - CONT1222_MIXED_INVERSE_GROUP mode=2 lease=None returning_field=true exact_duplicate_identity=true private_model_inverse=true cold_retry=true PASS
- cont1223_mixed_inverse_crash_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 475 filtered out; finished in 0.02s; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 475 filtered out; finished in 0.01s; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 475 filtered out; finished in 0.02s; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 475 filtered out; finished in 1.44s; WALL=1.44 CPU=1.02 RSS=60872
  - CONT1223_MIXED_INVERSE_CRASH mode=0 point=before_write committed=false PASS
  - CONT1223_MIXED_INVERSE_CRASH mode=0 point=torn_body committed=false PASS
  - CONT1223_MIXED_INVERSE_CRASH mode=0 point=torn_root committed=false PASS
  - CONT1223_MIXED_INVERSE_CRASH mode=0 point=after_sync committed=true PASS
  - CONT1223_MIXED_INVERSE_CRASH mode=0 point=uncertain committed=true PASS
  - CONT1223_MIXED_INVERSE_CRASH mode=1 point=before_write committed=false PASS
  - CONT1223_MIXED_INVERSE_CRASH mode=1 point=torn_body committed=false PASS
  - CONT1223_MIXED_INVERSE_CRASH mode=1 point=torn_root committed=false PASS
  - CONT1223_MIXED_INVERSE_CRASH mode=1 point=after_sync committed=true PASS
  - CONT1223_MIXED_INVERSE_CRASH mode=1 point=uncertain committed=true PASS
  - CONT1223_MIXED_INVERSE_CRASH mode=2 point=before_write committed=false PASS
  - CONT1223_MIXED_INVERSE_CRASH mode=2 point=torn_body committed=false PASS
  - CONT1223_MIXED_INVERSE_CRASH mode=2 point=torn_root committed=false PASS
  - CONT1223_MIXED_INVERSE_CRASH mode=2 point=after_sync committed=true PASS
  - CONT1223_MIXED_INVERSE_CRASH mode=2 point=uncertain committed=true PASS
- cont1223_reference_prefix_lease_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 475 filtered out; finished in 1.46s; WALL=1.46 CPU=1.31 RSS=64084
  - test tests::cont1223_reference_prefix_lease_matrix ... CONT1223_REFERENCE_CREDIT 0 Some(false) coordinates=12 bytes=3929 work=1324
  - CONT1223_REFERENCE_PREFIX mode=0 lease=Some(false) PASS
  - CONT1223_REFERENCE_CREDIT 0 Some(true) coordinates=12 bytes=3929 work=1324
  - CONT1223_REFERENCE_PREFIX mode=0 lease=Some(true) PASS
  - CONT1223_REFERENCE_CREDIT 1 Some(false) coordinates=12 bytes=3929 work=1324
  - CONT1223_REFERENCE_PREFIX mode=1 lease=Some(false) PASS
  - CONT1223_REFERENCE_CREDIT 1 Some(true) coordinates=12 bytes=3929 work=1324
  - CONT1223_REFERENCE_PREFIX mode=1 lease=Some(true) PASS
  - CONT1223_REFERENCE_CREDIT 2 Some(false) coordinates=12 bytes=3929 work=1324
  - CONT1223_REFERENCE_PREFIX mode=2 lease=Some(false) PASS
  - CONT1223_REFERENCE_CREDIT 2 Some(true) coordinates=12 bytes=3929 work=1324
  - CONT1223_REFERENCE_PREFIX mode=2 lease=Some(true) PASS
- cont1223_reference_prefix_storage_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 475 filtered out; finished in 0.25s; WALL=0.24 CPU=0.17 RSS=61572
  - test tests::cont1223_reference_prefix_storage_matrix ... CONT1223_REFERENCE_PREFIX mode=0 lease=None PASS
  - CONT1223_REFERENCE_PREFIX mode=1 lease=None PASS
  - CONT1223_REFERENCE_PREFIX mode=2 lease=None PASS
- cont1224_epoch_group_crash_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 475 filtered out; finished in 0.02s; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 475 filtered out; finished in 0.02s; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 475 filtered out; finished in 0.02s; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 475 filtered out; finished in 2.21s; WALL=2.21 CPU=1.77 RSS=61844
  - CONT1224_EPOCH_GROUP_CRASH mode=0 point=before_write committed=false checkpoint=true PASS
  - CONT1224_EPOCH_GROUP_CRASH mode=0 point=torn_body committed=false checkpoint=true PASS
  - CONT1224_EPOCH_GROUP_CRASH mode=0 point=torn_root committed=false checkpoint=true PASS
  - CONT1224_EPOCH_GROUP_CRASH mode=0 point=after_sync committed=true checkpoint=true PASS
  - CONT1224_EPOCH_GROUP_CRASH mode=0 point=uncertain committed=true checkpoint=true PASS
  - CONT1224_EPOCH_GROUP_CRASH mode=1 point=before_write committed=false checkpoint=true PASS
  - CONT1224_EPOCH_GROUP_CRASH mode=1 point=torn_body committed=false checkpoint=true PASS
  - CONT1224_EPOCH_GROUP_CRASH mode=1 point=torn_root committed=false checkpoint=true PASS
  - CONT1224_EPOCH_GROUP_CRASH mode=1 point=after_sync committed=true checkpoint=true PASS
  - CONT1224_EPOCH_GROUP_CRASH mode=1 point=uncertain committed=true checkpoint=true PASS
  - CONT1224_EPOCH_GROUP_CRASH mode=2 point=before_write committed=false checkpoint=true PASS
  - CONT1224_EPOCH_GROUP_CRASH mode=2 point=torn_body committed=false checkpoint=true PASS
  - CONT1224_EPOCH_GROUP_CRASH mode=2 point=torn_root committed=false checkpoint=true PASS
  - CONT1224_EPOCH_GROUP_CRASH mode=2 point=after_sync committed=true checkpoint=true PASS
  - CONT1224_EPOCH_GROUP_CRASH mode=2 point=uncertain committed=true checkpoint=true PASS
- cont1224_epoch_group_field_lease_acceptance exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 475 filtered out; finished in 1.94s; WALL=1.95 CPU=1.76 RSS=62432
  - test tests::cont1224_epoch_group_field_lease_acceptance ... CONT1224_EPOCH_GROUP_CREDIT mode=0 lease=Some(false) before=(256, 4096, 8388608, 1048576) after=(254, 4083, 8387023, 1048236)
  - CONT1224_EPOCH_GROUP mode=0 lease=Some(false) next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
  - CONT1224_EPOCH_GROUP_CREDIT mode=0 lease=Some(true) before=(256, 4096, 8388608, 1048576) after=(254, 4083, 8387023, 1048236)
  - CONT1224_EPOCH_GROUP mode=0 lease=Some(true) next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
  - CONT1224_EPOCH_GROUP_CREDIT mode=1 lease=Some(false) before=(256, 4096, 8388608, 1048576) after=(254, 4083, 8387023, 1048236)
  - CONT1224_EPOCH_GROUP mode=1 lease=Some(false) next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
  - CONT1224_EPOCH_GROUP_CREDIT mode=1 lease=Some(true) before=(256, 4096, 8388608, 1048576) after=(254, 4083, 8387023, 1048236)
  - CONT1224_EPOCH_GROUP mode=1 lease=Some(true) next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
  - CONT1224_EPOCH_GROUP_CREDIT mode=2 lease=Some(false) before=(256, 4096, 8388608, 1048576) after=(254, 4083, 8387023, 1048236)
  - CONT1224_EPOCH_GROUP mode=2 lease=Some(false) next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
  - CONT1224_EPOCH_GROUP_CREDIT mode=2 lease=Some(true) before=(256, 4096, 8388608, 1048576) after=(254, 4083, 8387023, 1048236)
  - CONT1224_EPOCH_GROUP mode=2 lease=Some(true) next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
- cont1224_epoch_group_lease_acceptance exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 475 filtered out; finished in 1.68s; WALL=1.67 CPU=1.47 RSS=62416
  - test tests::cont1224_epoch_group_lease_acceptance ... CONT1224_EPOCH_GROUP_CREDIT mode=0 lease=Some(false) before=(256, 4096, 8388608, 1048576) after=(254, 4087, 8387251, 1048524)
  - CONT1224_EPOCH_GROUP mode=0 lease=Some(false) next_rename=false exact_handle=true private_rollback=true checkpoint=true PASS
  - CONT1224_EPOCH_GROUP_CREDIT mode=0 lease=Some(true) before=(256, 4096, 8388608, 1048576) after=(254, 4087, 8387251, 1048524)
  - CONT1224_EPOCH_GROUP mode=0 lease=Some(true) next_rename=false exact_handle=true private_rollback=true checkpoint=true PASS
  - CONT1224_EPOCH_GROUP_CREDIT mode=1 lease=Some(false) before=(256, 4096, 8388608, 1048576) after=(254, 4087, 8387251, 1048524)
  - CONT1224_EPOCH_GROUP mode=1 lease=Some(false) next_rename=false exact_handle=true private_rollback=true checkpoint=true PASS
  - CONT1224_EPOCH_GROUP_CREDIT mode=1 lease=Some(true) before=(256, 4096, 8388608, 1048576) after=(254, 4087, 8387251, 1048524)
  - CONT1224_EPOCH_GROUP mode=1 lease=Some(true) next_rename=false exact_handle=true private_rollback=true checkpoint=true PASS
  - CONT1224_EPOCH_GROUP_CREDIT mode=2 lease=Some(false) before=(256, 4096, 8388608, 1048576) after=(254, 4087, 8387251, 1048524)
  - CONT1224_EPOCH_GROUP mode=2 lease=Some(false) next_rename=false exact_handle=true private_rollback=true checkpoint=true PASS
  - CONT1224_EPOCH_GROUP_CREDIT mode=2 lease=Some(true) before=(256, 4096, 8388608, 1048576) after=(254, 4087, 8387251, 1048524)
  - CONT1224_EPOCH_GROUP mode=2 lease=Some(true) next_rename=false exact_handle=true private_rollback=true checkpoint=true PASS
- cont1224_epoch_group_storage_acceptance exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 475 filtered out; finished in 0.47s; WALL=0.47 CPU=0.38 RSS=62072
  - test tests::cont1224_epoch_group_storage_acceptance ... CONT1224_EPOCH_GROUP mode=0 lease=None next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
  - CONT1224_EPOCH_GROUP mode=1 lease=None next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
  - CONT1224_EPOCH_GROUP mode=2 lease=None next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
- cont1224_epoch_group_suffix_acceptance exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 475 filtered out; finished in 0.46s; WALL=0.46 CPU=0.38 RSS=61628
  - test tests::cont1224_epoch_group_suffix_acceptance ... CONT1224_EPOCH_SUFFIX mode=0 committed_suffix=true private_prefix=true conflict_rollback=true checkpoint=true PASS
  - CONT1224_EPOCH_SUFFIX mode=1 committed_suffix=true private_prefix=true conflict_rollback=true checkpoint=true PASS
  - CONT1224_EPOCH_SUFFIX mode=2 committed_suffix=true private_prefix=true conflict_rollback=true checkpoint=true PASS
- cont1225_field_permutation_exact_domain exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 475 filtered out; finished in 0.00s; WALL=0.00 CPU=0.00 RSS=20436
- ingress_i0006_epoch_inverse_rolling_lease exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 475 filtered out; finished in 1.66s; WALL=1.65 CPU=1.49 RSS=62120
  - test tests::ingress_i0006_epoch_inverse_rolling_lease ... I0006 epoch checkpoint+compaction PASS mode=0 staged=false
  - I0006 epoch mode=0 staged=false baseline=false PASS
  - I0006 epoch checkpoint+compaction PASS mode=0 staged=true
  - I0006 epoch mode=0 staged=true baseline=false PASS
  - I0006 epoch checkpoint+compaction PASS mode=1 staged=false
  - I0006 epoch mode=1 staged=false baseline=false PASS
  - I0006 epoch checkpoint+compaction PASS mode=1 staged=true
  - I0006 epoch mode=1 staged=true baseline=false PASS
  - I0006 epoch checkpoint+compaction PASS mode=2 staged=false
  - I0006 epoch mode=2 staged=false baseline=false PASS
  - I0006 epoch checkpoint+compaction PASS mode=2 staged=true
  - I0006 epoch mode=2 staged=true baseline=false PASS
- ingress_i0017_reference_prefix_rolling_lease exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 475 filtered out; finished in 2.92s; WALL=2.92 CPU=2.65 RSS=64532

## Targeted low-level durability verification (C)

- Build: exit 0 — Finished `test` profile [unoptimized] target(s) in 40.69s; Elapsed (wall clock) time (h:mm:ss or m:ss): 0:40.71; Maximum resident set size (kbytes): 1579196
- cont690_wide_early_source exit 0 — test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 718 filtered out; finished in 0.69s; WALL=0.69 CPU=0.27 RSS=29820
- cont695_mixed_checkpoint exit 0 — test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 718 filtered out; finished in 0.00s; WALL=0.00 CPU=0.00 RSS=10092
- cont864_exact_mixed exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 719 filtered out; finished in 0.00s; WALL=0.00 CPU=0.00 RSS=6636
- metadata::tests exit 0 — test result: ok. 29 passed; 0 failed; 0 ignored; 0 measured; 691 filtered out; finished in 0.61s; WALL=0.61 CPU=0.46 RSS=88868
- store::migration_history::tests exit 0 — test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 720 filtered out; finished in 0.00s; WALL=0.01 CPU=0.00 RSS=5848

## Outstanding validation

No whole-workspace suite or universal resource bound. All four strict CONT1224 group checkpoint acceptance tests are now active. Original single I0006 rolling lease now also reports successful checkpoint+compaction at all six profile/phase markers; preserve all its other original assertions. Do not count unexecuted tests as passed.

Cgroup memory.events at cutoff:
```
low 0
high 0
max 93737
oom 0
oom_kill 0
oom_group_kill 0
```
