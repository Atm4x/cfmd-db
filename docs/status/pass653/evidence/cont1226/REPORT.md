# CONT1226 — source-bound owned-incidence literal group prefixes

Canonical input CONT1225 C; output B. First observed UTC 2026-12-01T20:28:32+00:00; evidence cutoff 2026-12-01T20:48:25.547768+00:00; elapsed 0:19:53.547768. Packaging excluded. All 5228 input SHA256 entries checked before editing; original hashes of all files outside the three changed source files still match. Rust 1.100.0 offline locked check -j2 test -j1 under 4 GiB; CARGO_PROFILE_TEST_DEBUG=0, CARGO_PROFILE_TEST_CODEGEN_UNITS=256, CARGO_INCREMENTAL=0. PASS653 6/7; ZDM 13/17; I strict 2/10; H scoped 5/10. No broad gate promotion.

## Required #15 cut

The shared group issuer no longer rejects all owned relationship prefixes. It verifies literal ordered slices of the member's canonical signed relation edits against the exact private predecessor. For each cumulative owned-edge boundary it independently derives the typed B1/P08 receipt and invokes the existing source ownership fixed-point proof. Every target must exist and have at most one incoming owning occurrence; orphan policy remains enforced. Ordinary live-reference extents and actual requested-write identity checks remain. No second publisher, new durable format, legacy path or guard weakening. The same proof is reissued during authenticated WAL replay. Object rows, annotations and prefix-local model births/deaths remain excluded.

The first candidate A correctly rejected an intermediate double-owner but rejected the legitimate positive order as well: the reconstructed incrementally maintained Set reordered the new A ahead of surviving C; the independently formed source overlay observed C,A,B'. Diagnostic build reproduced that exact discrepancy. B uses a borrowed source-read overlay: consume exact FIFO removal multiplicity against original source, then emit the ordered cumulative inserts. The only persisted row owner remains Physical/B1; the overlay and per-read removal budget are temporary. The existing Forest is reconstructed from that admitted ordered view, with the original epoch and virtual revision label; live and cold reconstruction call the same group seam. Exact observed-value comparison was not relaxed.

B is the verified canonical candidate. C attempted common ordered overlay for all nonempty literal prefixes plus direct retained capsule assertions; C is not promoted, see actual ledger. The ordinary non-owned prefix path is unchanged in B.

### Prefix lemma and test scope

Let S be the exact source ordered occurrences, R_i and I_i the literal cumulative removal and insertion slices at boundary i. Each owned relation's P08 proof certifies existence/occurrence consumption; the ownership receipt computes source count minus removals plus inserts across all owning relations. For the tested annotation-free owned-edge class, this makes the intermediate incidence constraint independent of whether the net final transition happens to be valid. The borrowed view reconstructs FIFO(S minus R_i) concatenated with I_i, without changing the source. It is not a universal proof for staged insertion cancellation or local object/lifecycle effects. The new positive fixture adds a new owning edge then replaces an existing owning edge; the negative fixture uses exactly the same net writes and terminal observation but temporarily produces two incoming owners. Additional negatives: absent target, prefix not a literal slice, forged observation. Across three storage profiles and six Building/Staged cases, B passes rollback/no-credit-or-debt-leak, live/cold exact retry, different observation identity rejection, checkpoint/compaction/reopen, and nonlease retirement; see candidate-specific ledger. No claim for arbitrary stale formation, general cross-epoch inverse or arbitrary model/annotation prefix. Charge includes cumulative owned proof estimates; repeated P08 and scans, Global removal budget and aggregate work/scratch remain unbounded in general. No #17 promotion.

## Build and verification

Full harness type check for promoted candidate, selected test registration for integration executable only, restored all nonselected sources byte-for-byte. Existing test assertions unchanged except extending reference fixture to cover owned case. No full workspace suite. All build exits, candidate-specific test exits, actual PASS markers below.

- A check: exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 39.66s; Elapsed (wall clock) time (h:mm:ss or m:ss): 0:39.68; Maximum resident set size (kbytes): 2234724; Exit status: 0
- A build: exit 0 — Finished `test` profile [unoptimized] target(s) in 2m 18s; Elapsed (wall clock) time (h:mm:ss or m:ss): 2:18.56; Maximum resident set size (kbytes): 2957228; Exit status: 0
- A diagnostic build: exit 0 — Finished `test` profile [unoptimized] target(s) in 1m 08s; Elapsed (wall clock) time (h:mm:ss or m:ss): 1:08.02; Maximum resident set size (kbytes): 2961600; Exit status: 0
- B check: exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 35.73s; Elapsed (wall clock) time (h:mm:ss or m:ss): 0:35.75; Maximum resident set size (kbytes): 2235268; Exit status: 0
- B build: exit 0 — Finished `test` profile [unoptimized] target(s) in 1m 15s; Elapsed (wall clock) time (h:mm:ss or m:ss): 1:15.42; Maximum resident set size (kbytes): 2976056; Exit status: 0
- C check: exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 36.24s; Elapsed (wall clock) time (h:mm:ss or m:ss): 0:36.26; Maximum resident set size (kbytes): 2235732; Exit status: 0
- C build: exit 0 — Finished `test` profile [unoptimized] target(s) in 1m 08s; Elapsed (wall clock) time (h:mm:ss or m:ss): 1:08.64; Maximum resident set size (kbytes): 2991780; Exit status: 0

### Diagnostic A

- diagnostic owned storage exit 101; exact mismatch and ownership negative:
```text
DIAG ownership InvalidRevisionTransition
DIAG value rebuilt=Ok(Set { rows: [[HistoricalEntityId { entity_type: SemanticId(2224401), id: EntityId(2224420) }, I64(2)], [HistoricalEntityId { entity_type: SemanticId(2224401), id: EntityId(2224422) }, I64(1)], [HistoricalEntityId { entity_type: SemanticId(2224401), id: EntityId(2224421) }, I64(2)]], column_equivalences: [SemanticId(2224405), SemanticId(202)] }) supplied=Ok(Set { rows: [[HistoricalEntityId { entity_type: SemanticId(2224401), id: EntityId(2224422) }, I64(1)], [HistoricalEntityId { entity_type: SemanticId(2224401), id: EntityId(2224420) }, I64(3)], [HistoricalEntityId { entity_type: SemanticId(2224401), id: EntityId(2224421) }, I64(2)]], column_equivalences: [SemanticId(2224405), SemanticId(202)] })
DIAG ownership InvalidRevisionTransition
DIAG value rebuilt=Ok(Set { rows: [[HistoricalEntityId { entity_type: SemanticId(2224401), id: EntityId(2224420) }, I64(2)], [HistoricalEntityId { entity_type: SemanticId(2224401), id: EntityId(2224422) }, I64(1)], [HistoricalEntityId { entity_type: SemanticId(2224401), id: EntityId(2224421) }, I64(2)]], column_equivalences: [SemanticId(2224405), SemanticId(202)] }) supplied=Ok(Set { rows: [[HistoricalEntityId { entity_type: SemanticId(2224401), id: EntityId(2224422) }, I64(1)], [HistoricalEntityId { entity_type: SemanticId(2224401), id: EntityId(2224420) }, I64(2)], [HistoricalEntityId { entity_type: SemanticId(2224401), id: EntityId(2224421) }, I64(2)]], column_equivalences: [SemanticId(2224405), SemanticId(202)] })
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 440 filtered out; finished in 0.04s
```

### Candidate A

- cont1219_guarded_group_lease_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 440 filtered out; finished in 0.53s; WALL=0.53 CPU=0.39 RSS=58272
  - CONT1219_GUARDED_CREDIT 0 Some(false) prefixed=false (256, 4096, 8388608, 1048576) (253, 4075, 8385640, 1047594)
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
- cont1223_mixed_inverse_crash_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 440 filtered out; finished in 0.02s; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 440 filtered out; finished in 0.01s; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 440 filtered out; finished in 0.01s; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 440 filtered out; finished in 1.21s; WALL=1.21 CPU=0.76 RSS=55208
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
- cont1223_reference_prefix_lease_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 440 filtered out; finished in 1.55s; WALL=1.55 CPU=1.39 RSS=59340
  - CONT1223_REFERENCE_CREDIT 0 Some(false) coordinates=12 bytes=3929 work=1324
  - CONT1223_REFERENCE_PREFIX mode=0 lease=Some(false) owned=false PASS
  - CONT1223_REFERENCE_CREDIT 0 Some(true) coordinates=12 bytes=3929 work=1324
  - CONT1223_REFERENCE_PREFIX mode=0 lease=Some(true) owned=false PASS
  - CONT1223_REFERENCE_CREDIT 1 Some(false) coordinates=12 bytes=3929 work=1324
  - CONT1223_REFERENCE_PREFIX mode=1 lease=Some(false) owned=false PASS
  - CONT1223_REFERENCE_CREDIT 1 Some(true) coordinates=12 bytes=3929 work=1324
  - CONT1223_REFERENCE_PREFIX mode=1 lease=Some(true) owned=false PASS
  - CONT1223_REFERENCE_CREDIT 2 Some(false) coordinates=12 bytes=3929 work=1324
  - CONT1223_REFERENCE_PREFIX mode=2 lease=Some(false) owned=false PASS
  - CONT1223_REFERENCE_CREDIT 2 Some(true) coordinates=12 bytes=3929 work=1324
  - CONT1223_REFERENCE_PREFIX mode=2 lease=Some(true) owned=false PASS
- cont1223_reference_prefix_storage_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 440 filtered out; finished in 0.24s; WALL=0.24 CPU=0.16 RSS=57088
  - CONT1223_REFERENCE_PREFIX mode=0 lease=None owned=false PASS
  - CONT1223_REFERENCE_PREFIX mode=1 lease=None owned=false PASS
  - CONT1223_REFERENCE_PREFIX mode=2 lease=None owned=false PASS
- cont1224_epoch_group_field_lease_acceptance: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 440 filtered out; finished in 1.53s; WALL=1.53 CPU=1.37 RSS=58024
  - CONT1224_EPOCH_GROUP_CREDIT mode=0 lease=Some(false) before=(256, 4096, 8388608, 1048576) after=(254, 4083, 8387023, 1048236)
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
- cont1224_epoch_group_lease_acceptance: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 440 filtered out; finished in 1.28s; WALL=1.28 CPU=1.12 RSS=57624
  - CONT1224_EPOCH_GROUP_CREDIT mode=0 lease=Some(false) before=(256, 4096, 8388608, 1048576) after=(254, 4087, 8387251, 1048524)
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
- cont1224_epoch_group_storage_acceptance: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 440 filtered out; finished in 0.43s; WALL=0.43 CPU=0.35 RSS=57060
  - CONT1224_EPOCH_GROUP mode=0 lease=None next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
  - CONT1224_EPOCH_GROUP mode=1 lease=None next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
  - CONT1224_EPOCH_GROUP mode=2 lease=None next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
- cont1224_epoch_group_suffix_acceptance: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 440 filtered out; finished in 0.38s; WALL=0.39 CPU=0.32 RSS=57252
  - CONT1224_EPOCH_SUFFIX mode=0 committed_suffix=true private_prefix=true conflict_rollback=true checkpoint=true PASS
  - CONT1224_EPOCH_SUFFIX mode=1 committed_suffix=true private_prefix=true conflict_rollback=true checkpoint=true PASS
  - CONT1224_EPOCH_SUFFIX mode=2 committed_suffix=true private_prefix=true conflict_rollback=true checkpoint=true PASS
- cont1226_owned_prefix_lease_matrix: exit 101 — thread 'tests::cont1226_owned_prefix_lease_matrix' (6466) panicked at crates/kernel-plan/src/test_parts/cont1168_relation_group.rs:951:38:; reference group: Err(Runtime(InvalidRevisionTransition)); test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 440 filtered out; finished in 0.06s; WALL=0.06 CPU=0.03 RSS=75376
- cont1226_owned_prefix_storage_matrix: exit 101 — thread 'tests::cont1226_owned_prefix_storage_matrix' (6462) panicked at crates/kernel-plan/src/test_parts/cont1168_relation_group.rs:951:38:; reference group: Err(Runtime(InvalidRevisionTransition)); test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 440 filtered out; finished in 0.07s; WALL=0.07 CPU=0.03 RSS=73808

### Candidate B

- cont1219_guarded_group_lease_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 440 filtered out; finished in 0.60s; WALL=0.60 CPU=0.43 RSS=57544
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
- cont1223_mixed_inverse_crash_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 440 filtered out; finished in 0.01s; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 440 filtered out; finished in 0.01s; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 440 filtered out; finished in 0.03s; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 440 filtered out; finished in 1.34s; WALL=1.34 CPU=0.94 RSS=55280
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
- cont1223_reference_prefix_lease_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 440 filtered out; finished in 1.78s; WALL=1.78 CPU=1.65 RSS=59172
  - test tests::cont1223_reference_prefix_lease_matrix ... CONT1223_REFERENCE_CREDIT 0 Some(false) coordinates=12 bytes=3929 work=1324
  - CONT1223_REFERENCE_PREFIX mode=0 lease=Some(false) owned=false PASS
  - CONT1223_REFERENCE_CREDIT 0 Some(true) coordinates=12 bytes=3929 work=1324
  - CONT1223_REFERENCE_PREFIX mode=0 lease=Some(true) owned=false PASS
  - CONT1223_REFERENCE_CREDIT 1 Some(false) coordinates=12 bytes=3929 work=1324
  - CONT1223_REFERENCE_PREFIX mode=1 lease=Some(false) owned=false PASS
  - CONT1223_REFERENCE_CREDIT 1 Some(true) coordinates=12 bytes=3929 work=1324
  - CONT1223_REFERENCE_PREFIX mode=1 lease=Some(true) owned=false PASS
  - CONT1223_REFERENCE_CREDIT 2 Some(false) coordinates=12 bytes=3929 work=1324
  - CONT1223_REFERENCE_PREFIX mode=2 lease=Some(false) owned=false PASS
  - CONT1223_REFERENCE_CREDIT 2 Some(true) coordinates=12 bytes=3929 work=1324
  - CONT1223_REFERENCE_PREFIX mode=2 lease=Some(true) owned=false PASS
- cont1223_reference_prefix_storage_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 440 filtered out; finished in 0.22s; WALL=0.22 CPU=0.15 RSS=57192
  - test tests::cont1223_reference_prefix_storage_matrix ... CONT1223_REFERENCE_PREFIX mode=0 lease=None owned=false PASS
  - CONT1223_REFERENCE_PREFIX mode=1 lease=None owned=false PASS
  - CONT1223_REFERENCE_PREFIX mode=2 lease=None owned=false PASS
- cont1224_epoch_group_field_lease_acceptance: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 440 filtered out; finished in 1.93s; WALL=1.93 CPU=1.74 RSS=57592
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
- cont1224_epoch_group_lease_acceptance: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 440 filtered out; finished in 1.30s; WALL=1.30 CPU=1.17 RSS=56488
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
- cont1224_epoch_group_storage_acceptance: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 440 filtered out; finished in 0.39s; WALL=0.40 CPU=0.34 RSS=56108
  - test tests::cont1224_epoch_group_storage_acceptance ... CONT1224_EPOCH_GROUP mode=0 lease=None next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
  - CONT1224_EPOCH_GROUP mode=1 lease=None next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
  - CONT1224_EPOCH_GROUP mode=2 lease=None next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
- cont1224_epoch_group_suffix_acceptance: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 440 filtered out; finished in 0.39s; WALL=0.40 CPU=0.34 RSS=56292
  - test tests::cont1224_epoch_group_suffix_acceptance ... CONT1224_EPOCH_SUFFIX mode=0 committed_suffix=true private_prefix=true conflict_rollback=true checkpoint=true PASS
  - CONT1224_EPOCH_SUFFIX mode=1 committed_suffix=true private_prefix=true conflict_rollback=true checkpoint=true PASS
  - CONT1224_EPOCH_SUFFIX mode=2 committed_suffix=true private_prefix=true conflict_rollback=true checkpoint=true PASS
- cont1226_owned_prefix_lease_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 440 filtered out; finished in 1.84s; WALL=1.84 CPU=1.69 RSS=59908
  - test tests::cont1226_owned_prefix_lease_matrix ... CONT1223_REFERENCE_CREDIT 0 Some(false) coordinates=28 bytes=5987 work=2155
  - CONT1223_REFERENCE_PREFIX mode=0 lease=Some(false) owned=true PASS
  - CONT1223_REFERENCE_CREDIT 0 Some(true) coordinates=28 bytes=5987 work=2155
  - CONT1223_REFERENCE_PREFIX mode=0 lease=Some(true) owned=true PASS
  - CONT1223_REFERENCE_CREDIT 1 Some(false) coordinates=28 bytes=5987 work=2155
  - CONT1223_REFERENCE_PREFIX mode=1 lease=Some(false) owned=true PASS
  - CONT1223_REFERENCE_CREDIT 1 Some(true) coordinates=28 bytes=5987 work=2155
  - CONT1223_REFERENCE_PREFIX mode=1 lease=Some(true) owned=true PASS
  - CONT1223_REFERENCE_CREDIT 2 Some(false) coordinates=28 bytes=5987 work=2155
  - CONT1223_REFERENCE_PREFIX mode=2 lease=Some(false) owned=true PASS
  - CONT1223_REFERENCE_CREDIT 2 Some(true) coordinates=28 bytes=5987 work=2155
  - CONT1223_REFERENCE_PREFIX mode=2 lease=Some(true) owned=true PASS
- cont1226_owned_prefix_storage_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 440 filtered out; finished in 0.27s; WALL=0.27 CPU=0.18 RSS=58028
  - test tests::cont1226_owned_prefix_storage_matrix ... CONT1223_REFERENCE_PREFIX mode=0 lease=None owned=true PASS
  - CONT1223_REFERENCE_PREFIX mode=1 lease=None owned=true PASS
  - CONT1223_REFERENCE_PREFIX mode=2 lease=None owned=true PASS

### Candidate C

- cont1219_guarded_group_lease_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 440 filtered out; finished in 1.05s; WALL=1.06 CPU=0.85 RSS=56892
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
- cont1223_mixed_inverse_crash_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 440 filtered out; finished in 0.02s; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 440 filtered out; finished in 0.01s; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 440 filtered out; finished in 0.02s; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 440 filtered out; finished in 1.28s; WALL=1.29 CPU=0.86 RSS=54828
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
- cont1223_reference_prefix_lease_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 440 filtered out; finished in 2.41s; WALL=2.41 CPU=2.08 RSS=59144
  - test tests::cont1223_reference_prefix_lease_matrix ... CONT1223_REFERENCE_CREDIT 0 Some(false) coordinates=12 bytes=3929 work=1324
  - CONT1223_REFERENCE_PREFIX mode=0 lease=Some(false) owned=false PASS
  - CONT1223_REFERENCE_CREDIT 0 Some(true) coordinates=12 bytes=3929 work=1324
  - CONT1223_REFERENCE_PREFIX mode=0 lease=Some(true) owned=false PASS
  - CONT1223_REFERENCE_CREDIT 1 Some(false) coordinates=12 bytes=3929 work=1324
  - CONT1223_REFERENCE_PREFIX mode=1 lease=Some(false) owned=false PASS
  - CONT1223_REFERENCE_CREDIT 1 Some(true) coordinates=12 bytes=3929 work=1324
  - CONT1223_REFERENCE_PREFIX mode=1 lease=Some(true) owned=false PASS
  - CONT1223_REFERENCE_CREDIT 2 Some(false) coordinates=12 bytes=3929 work=1324
  - CONT1223_REFERENCE_PREFIX mode=2 lease=Some(false) owned=false PASS
  - CONT1223_REFERENCE_CREDIT 2 Some(true) coordinates=12 bytes=3929 work=1324
  - CONT1223_REFERENCE_PREFIX mode=2 lease=Some(true) owned=false PASS
- cont1223_reference_prefix_storage_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 440 filtered out; finished in 0.26s; WALL=0.26 CPU=0.18 RSS=56380
  - test tests::cont1223_reference_prefix_storage_matrix ... CONT1223_REFERENCE_PREFIX mode=0 lease=None owned=false PASS
  - CONT1223_REFERENCE_PREFIX mode=1 lease=None owned=false PASS
  - CONT1223_REFERENCE_PREFIX mode=2 lease=None owned=false PASS
- cont1224_epoch_group_field_lease_acceptance: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 440 filtered out; finished in 2.13s; WALL=2.13 CPU=1.95 RSS=56824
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
- cont1224_epoch_group_lease_acceptance: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 440 filtered out; finished in 1.69s; WALL=1.70 CPU=1.35 RSS=56552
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
- cont1224_epoch_group_storage_acceptance: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 440 filtered out; finished in 0.76s; WALL=0.76 CPU=0.66 RSS=55884
  - test tests::cont1224_epoch_group_storage_acceptance ... CONT1224_EPOCH_GROUP mode=0 lease=None next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
  - CONT1224_EPOCH_GROUP mode=1 lease=None next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
  - CONT1224_EPOCH_GROUP mode=2 lease=None next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
- cont1224_epoch_group_suffix_acceptance: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 440 filtered out; finished in 0.42s; WALL=0.42 CPU=0.35 RSS=55568
  - test tests::cont1224_epoch_group_suffix_acceptance ... CONT1224_EPOCH_SUFFIX mode=0 committed_suffix=true private_prefix=true conflict_rollback=true checkpoint=true PASS
  - CONT1224_EPOCH_SUFFIX mode=1 committed_suffix=true private_prefix=true conflict_rollback=true checkpoint=true PASS
  - CONT1224_EPOCH_SUFFIX mode=2 committed_suffix=true private_prefix=true conflict_rollback=true checkpoint=true PASS
- cont1226_owned_prefix_lease_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 440 filtered out; finished in 1.99s; WALL=1.98 CPU=1.76 RSS=60168
  - test tests::cont1226_owned_prefix_lease_matrix ... CONT1223_REFERENCE_CREDIT 0 Some(false) coordinates=28 bytes=5987 work=2155
  - CONT1223_REFERENCE_PREFIX mode=0 lease=Some(false) owned=true PASS
  - CONT1223_REFERENCE_CREDIT 0 Some(true) coordinates=28 bytes=5987 work=2155
  - CONT1223_REFERENCE_PREFIX mode=0 lease=Some(true) owned=true PASS
  - CONT1223_REFERENCE_CREDIT 1 Some(false) coordinates=28 bytes=5987 work=2155
  - CONT1223_REFERENCE_PREFIX mode=1 lease=Some(false) owned=true PASS
  - CONT1223_REFERENCE_CREDIT 1 Some(true) coordinates=28 bytes=5987 work=2155
  - CONT1223_REFERENCE_PREFIX mode=1 lease=Some(true) owned=true PASS
  - CONT1223_REFERENCE_CREDIT 2 Some(false) coordinates=28 bytes=5987 work=2155
  - CONT1223_REFERENCE_PREFIX mode=2 lease=Some(false) owned=true PASS
  - CONT1223_REFERENCE_CREDIT 2 Some(true) coordinates=28 bytes=5987 work=2155
  - CONT1223_REFERENCE_PREFIX mode=2 lease=Some(true) owned=true PASS
- cont1226_owned_prefix_storage_matrix: exit 101 — thread 'tests::cont1226_owned_prefix_storage_matrix' (9000) panicked at crates/kernel-plan/src/test_parts/cont1168_relation_group.rs:955:76:; test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 440 filtered out; finished in 0.10s; WALL=0.10 CPU=0.05 RSS=57840

## Mandatory remainder

#15 general stale source-issued prefixes (exact retained formation and suffix, class and participant ABA, independent replay); local lifecycle/birth/retire and annotation prefixes; do not extend optional historic subsystems beyond actual original acceptance. #14 arbitrary typed crossing/Bag Rank, structural/shared forest and aggregate scratch including Global/work remain. #16 combined Q/I/H recertification and #17 bounded writer pause/progress (1/4/16 writers) remain.

Changed source files:
- `crates/kernel-plan/src/runtime_impl/bundle/rowless_durable370.rs`
- `crates/kernel-plan/src/runtime_impl/durable/rowless_runtime371.rs`
- `crates/kernel-plan/src/test_parts/cont1168_relation_group.rs`
