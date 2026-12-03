# CONT1219 — exact guarded group authority

Canonical input CONT1218 B; candidate B. First observed UTC 2026-12-01T16:54:13+00:00, evidence cutoff 2026-12-01T17:13:33.539312+00:00, elapsed 0:19:20.539312. Packaging excluded. All 5213 input manifest entries verified before editing. Rust 1.100.0 offline locked, check -j2, test -j1, CARGO_PROFILE_TEST_DEBUG=0, CARGO_PROFILE_TEST_CODEGEN_UNITS=256, CARGO_INCREMENTAL=0; 4 GiB cgroup. PASS653 6/7; ZDM 13/17; I strict 2/10; H scoped 5/10. No broad gate promotion.

## Required #15 cutover

Common native revision group publisher now binds exact canonical scalar, joint and relational observation descriptors to each private predecessor through the existing SourceIssuedCausalAuthority432. It rejects guard source mismatches, unsupported scalar encoding, false exact field observations and predicates, and independently reconstructs supported relational observations. For plain row-local capsules it compares the asserted output with the reconstructed exact result, not a digest or a continuation-substitution proof. The persisted authority is always the independently rebuilt capsule. Existing native factor proof checks are reused; the new tests exercise row-local reads, not all native proof shapes. The reserved guarded markers identify grammar, never authorize writes. Exact typed canonical observation identity (source, coordinates/values/rules, query/prefix/epoch/proof) persists in committed retry metadata after causal retirement; format tag C46D replaces C46C directly. No old reader. Non-group use of the reserved marker is rejected. A live or retired retry binds the canonical descriptor, not the transient caller capsule output; supplying a different transient assertion under an otherwise identical canonical descriptor does not create another effect.

B restricts nonempty internal virtual prefixes to exact ordered initial segments of the same member’s canonical writes on scanned, scalar/non-object/non-ownership relations, with equal authorization and no annotations. This is intentionally a scoped minimal closure, not general stale/multi-object prefix admission. Rechecks in replay. Private prefixes, rebuilt capsules and cumulative credit are staged before one group WAL publication. Existing PreparedRelationalObservationChargeI0012 binds exact record identity; invalid later member destroys all unpublished state. Scalar coordinates and wire traversal enter existing cost model. No second physical owner, SQL route, guard weakening or increased caps.

Remaining #15: general stale/source-issued prefix forms (including object/reference-rich or unscanned prefixes), broader guard shape and native proof coverage, mixed/model/epoch historical inverse. Aggregate scratch and writer lock proof remain open. No #14 production change in this cycle.

## Source files

- `crates/kernel-durability/src/domain.rs`
- `crates/kernel-durability/src/domain/causal.rs`
- `crates/kernel-durability/src/domain/transaction.rs`
- `crates/kernel-durability/src/lib.rs`
- `crates/kernel-durability/src/metadata/aggregate.rs`
- `crates/kernel-durability/src/metadata/intent_codec.rs`
- `crates/kernel-durability/src/store/transition.rs`
- `crates/kernel-plan/src/runtime_impl/bundle/rowless_durable370.rs`
- `crates/kernel-plan/src/runtime_impl/durable/admission1090.rs`
- `crates/kernel-plan/src/runtime_impl/durable/rowless_runtime371.rs`
- `crates/kernel-plan/src/runtime_impl/types.rs`
- `crates/kernel-plan/src/test_parts/cont1168_relation_group.rs`
- `crates/kernel-plan/src/test_parts/parallel_ingress_i0018.rs`

## Build and verification scope

Full kernel-plan --tests check of A (before new tests appended) and B (includes all new tests). Scoped lib test builds preserve helpers and all selected acceptance assertions; only unrelated #[test] registrations temporarily removed. Original complete test_parts restored and compared byte-for-byte. No full workspace suite.
- A check: exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 54.40s
- A build: exit 0 — Finished `test` profile [unoptimized] target(s) in 2m 22s; Elapsed (wall clock) time (h:mm:ss or m:ss): 2:22.28; Maximum resident set size (kbytes): 3006700
- A harness restore: byte-identical (empty diff)
- B check: exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 36.23s
- B build: exit 0 — Finished `test` profile [unoptimized] target(s) in 1m 21s; Elapsed (wall clock) time (h:mm:ss or m:ss): 1:21.30; Maximum resident set size (kbytes): 2996340
- B harness restore: byte-identical (empty diff)

## Exact test ledger

- A cont1213_exact_group_identity_matrix exit 0 — test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 455 filtered out; finished in 0.00s; WALL=0.00 CPU=0.00 RSS=8420
- A cont1213_exact_group_retry_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 454 filtered out; finished in 0.37s; WALL=0.37 CPU=0.15 RSS=60480
- A cont1214_mixed_group_storage_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 454 filtered out; finished in 0.11s; WALL=0.11 CPU=0.07 RSS=59036
- A cont1217_group_historical_inverse_lease_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 454 filtered out; finished in 0.34s; WALL=0.34 CPU=0.24 RSS=61500
- A cont1217_group_historical_inverse_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 454 filtered out; finished in 0.18s; WALL=0.17 CPU=0.11 RSS=60812
- A cont1217_historical_group_storage_matrix exit 0 — test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 455 filtered out; finished in 0.00s; WALL=0.00 CPU=0.00 RSS=8388
- A cont1219_guarded_group_lease_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 454 filtered out; finished in 0.27s; WALL=0.27 CPU=0.18 RSS=61540
  - test tests::cont1219_guarded_group_lease_matrix ... CONT1219_GUARDED_CREDIT 0 Some(false) (256, 4096, 8388608, 1048576) (253, 4075, 8385640, 1047594)
  - CONT1219_GUARDED_GROUP 0 Some(false) PASS
  - CONT1219_GUARDED_CREDIT 0 Some(true) (256, 4096, 8388608, 1048576) (253, 4075, 8385640, 1047594)
  - CONT1219_GUARDED_GROUP 0 Some(true) PASS
  - CONT1219_GUARDED_CREDIT 1 Some(false) (256, 4096, 8388608, 1048576) (253, 4075, 8385640, 1047594)
  - CONT1219_GUARDED_GROUP 1 Some(false) PASS
  - CONT1219_GUARDED_CREDIT 1 Some(true) (256, 4096, 8388608, 1048576) (253, 4075, 8385640, 1047594)
  - CONT1219_GUARDED_GROUP 1 Some(true) PASS
  - CONT1219_GUARDED_CREDIT 2 Some(false) (256, 4096, 8388608, 1048576) (253, 4075, 8385640, 1047594)
  - CONT1219_GUARDED_GROUP 2 Some(false) PASS
  - CONT1219_GUARDED_CREDIT 2 Some(true) (256, 4096, 8388608, 1048576) (253, 4075, 8385640, 1047594)
  - CONT1219_GUARDED_GROUP 2 Some(true) PASS
- A cont1219_guarded_group_storage_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 454 filtered out; finished in 0.12s; WALL=0.12 CPU=0.06 RSS=60140
  - test tests::cont1219_guarded_group_storage_matrix ... CONT1219_GUARDED_GROUP 0 None PASS
  - CONT1219_GUARDED_GROUP 1 None PASS
  - CONT1219_GUARDED_GROUP 2 None PASS
- B cont1213_exact_group_retry_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 456 filtered out; finished in 0.15s; WALL=0.15 CPU=0.09 RSS=61272
- B cont1214_mixed_crash_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 456 filtered out; finished in 0.60s; WALL=0.61 CPU=0.29 RSS=59264
- B cont1214_mixed_group_lease_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 456 filtered out; finished in 0.49s; WALL=0.49 CPU=0.38 RSS=61608
- B cont1214_mixed_group_storage_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 456 filtered out; finished in 0.12s; WALL=0.12 CPU=0.08 RSS=58944
- B cont1215_cascade_crash_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 456 filtered out; finished in 1.44s; WALL=1.45 CPU=0.99 RSS=60680
- B cont1215_cascade_group_lease_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 456 filtered out; finished in 0.62s; WALL=0.62 CPU=0.50 RSS=62288
- B cont1215_cascade_group_storage_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 456 filtered out; finished in 0.28s; WALL=0.28 CPU=0.19 RSS=60732
- B cont1215_group_fifo_parking_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 456 filtered out; finished in 0.17s; WALL=0.17 CPU=0.16 RSS=66872
- B cont1215_object_group_lease_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 456 filtered out; finished in 0.30s; WALL=0.30 CPU=0.23 RSS=61340
- B cont1215_object_group_storage_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 456 filtered out; finished in 0.16s; WALL=0.16 CPU=0.09 RSS=59520
- B cont1217_group_historical_inverse_lease_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 456 filtered out; finished in 0.27s; WALL=0.27 CPU=0.17 RSS=61376
- B cont1217_group_historical_inverse_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 456 filtered out; finished in 0.17s; WALL=0.17 CPU=0.11 RSS=60520
- B cont1218_historical_crash_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 456 filtered out; finished in 1.39s; WALL=1.38 CPU=0.97 RSS=61060
- B cont1219_guarded_crash_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 456 filtered out; finished in 0.59s; WALL=0.59 CPU=0.36 RSS=59844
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
- B cont1219_guarded_group_lease_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 456 filtered out; finished in 0.56s; WALL=0.57 CPU=0.41 RSS=62096
  - test tests::cont1219_guarded_group_lease_matrix ... CONT1219_GUARDED_CREDIT 0 Some(false) prefixed=false (256, 4096, 8388608, 1048576) (253, 4075, 8385640, 1047594)
  - CONT1219_GUARDED_GROUP 0 Some(false) prefixed=false PASS
  - CONT1219_GUARDED_CREDIT 0 Some(false) prefixed=true (256, 4096, 8388608, 1048576) (253, 4073, 8385106, 1047441)
  - CONT1219_GUARDED_GROUP 0 Some(false) prefixed=true PASS
  - CONT1219_GUARDED_CREDIT 0 Some(true) prefixed=false (256, 4096, 8388608, 1048576) (253, 4075, 8385640, 1047594)
  - CONT1219_GUARDED_GROUP 0 Some(true) prefixed=false PASS
  - CONT1219_GUARDED_CREDIT 0 Some(true) prefixed=true (256, 4096, 8388608, 1048576) (253, 4073, 8385106, 1047441)
  - CONT1219_GUARDED_GROUP 0 Some(true) prefixed=true PASS
  - CONT1219_GUARDED_CREDIT 1 Some(false) prefixed=false (256, 4096, 8388608, 1048576) (253, 4075, 8385640, 1047594)
  - CONT1219_GUARDED_GROUP 1 Some(false) prefixed=false PASS
  - CONT1219_GUARDED_CREDIT 1 Some(false) prefixed=true (256, 4096, 8388608, 1048576) (253, 4073, 8385106, 1047441)
  - CONT1219_GUARDED_GROUP 1 Some(false) prefixed=true PASS
  - CONT1219_GUARDED_CREDIT 1 Some(true) prefixed=false (256, 4096, 8388608, 1048576) (253, 4075, 8385640, 1047594)
  - CONT1219_GUARDED_GROUP 1 Some(true) prefixed=false PASS
  - CONT1219_GUARDED_CREDIT 1 Some(true) prefixed=true (256, 4096, 8388608, 1048576) (253, 4073, 8385106, 1047441)
  - CONT1219_GUARDED_GROUP 1 Some(true) prefixed=true PASS
  - CONT1219_GUARDED_CREDIT 2 Some(false) prefixed=false (256, 4096, 8388608, 1048576) (253, 4075, 8385640, 1047594)
  - CONT1219_GUARDED_GROUP 2 Some(false) prefixed=false PASS
  - CONT1219_GUARDED_CREDIT 2 Some(false) prefixed=true (256, 4096, 8388608, 1048576) (253, 4073, 8385106, 1047441)
  - CONT1219_GUARDED_GROUP 2 Some(false) prefixed=true PASS
  - CONT1219_GUARDED_CREDIT 2 Some(true) prefixed=false (256, 4096, 8388608, 1048576) (253, 4075, 8385640, 1047594)
  - CONT1219_GUARDED_GROUP 2 Some(true) prefixed=false PASS
  - CONT1219_GUARDED_CREDIT 2 Some(true) prefixed=true (256, 4096, 8388608, 1048576) (253, 4073, 8385106, 1047441)
  - CONT1219_GUARDED_GROUP 2 Some(true) prefixed=true PASS
- B cont1219_guarded_group_storage_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 456 filtered out; finished in 0.27s; WALL=0.30 CPU=0.16 RSS=57280
  - test tests::cont1219_guarded_group_storage_matrix ... CONT1219_GUARDED_GROUP 0 None prefixed=false PASS
  - CONT1219_GUARDED_GROUP 0 None prefixed=true PASS
  - CONT1219_GUARDED_GROUP 1 None prefixed=false PASS
  - CONT1219_GUARDED_GROUP 1 None prefixed=true PASS
  - CONT1219_GUARDED_GROUP 2 None prefixed=false PASS
  - CONT1219_GUARDED_GROUP 2 None prefixed=true PASS

Cgroup memory.events at cutoff:
```
low 0
high 0
max 61201
oom 0
oom_kill 0
oom_group_kill 0
```
