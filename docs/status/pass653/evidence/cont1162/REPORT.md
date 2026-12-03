# CONT1162 — Original stale native Forest cohort and exact retry identity

Canonical V4; input CONT1161 V6. Rust 1.100.0 offline locked, jobs 2; test debug=0, codegen units=256, incremental=0. Investigation started approximately 2026-11-29T23:05:06+00:00, pre-packaging UTC 2026-11-29T23:26:20.837451+00:00, elapsed ~0:21:14.837451. PASS653 6/7, ZDM 13/17, I local 11/13, strict 2/10, H 5/10, H06 5/6 scoped, H09 7/8, H10 11/14. No gate promotion.

## I-historical, I-credit, I-crash

CONT1162 original stale source-native cohort in a single retained active WAL generation, ordinary relation-only same-schema writes, exact live pinned formation; all-native PFC cohort epoch1/no prefix. Independent original B1 reconstruction, one factor-owner transition per relevant epoch, exact effect ID suffix and ABA rejection. Active cold replay and archived CPH1 reconstruction after migration, 3/3 profiles, 12/12 rolling lease, N4096, 9/9 SIGKILL state recovery (3 post-COMMIT exact retry, 6 pre-COMMIT fail closed). No arbitrary cross-schema live stale admission, lost process original PREPARE recovery, deep prefixes, later observation epochs, mixed/cascade/object/signed/group or universal topology.

Active cutover: `prepare_native_durable_publication1102` independently reconstructs factor-only Forest from the exact pinned historical B1 witness after source identity and lineage validation. `certify_native_cohort_suffix1162` checks each exact intervening effect, bounded to the existing 256-record policy. It advances the complete ordered cohort once per relevant owner/epoch, preserving original capsules in the committed history; any root delta rejects, even if later cancelled (ABA). Unrelated effects do not rebuild the factor owner; all exact effect IDs are checked. Original formation must be within current retained WAL/checkpoint and causal coverage floors, same semantic context. No HEAD substitution. The independently rebuilt original forest is compared with issued owner topology and continuation. Admission charges original owner once and conservative full-owner/oracle/roster/projected costs per relevant suffix epoch with row delta work; no credit limit changes. Cost is policy estimate, not measured allocated bytes, CPU or bounded pause; transient maps/vectors not all separately allocator-metered. No dense fallback.

Cold native replay pre-indexes future stale formation routes, independently reconstructs original capsules at the exact original revision, verifies published future descriptor receipt and every exact suffix effect before indexing the original shared capsule. The retained historical epoch builder similarly reconstructs from original archive Physical/B1 and verifies same-schema suffix before indexing. No second persistent serving owner. Temporary pending cohort capsules across replay may consume memory proportional to outstanding observations, not universal bounded work. The archive builder uses existing transient historical logical anchors. V1 active WAL tests passed but archive CPH1 failed because the retained lineage floor was set only after suffix verification. V2 fixes floor initialization, tests ABA with disjoint write class and checks three crash boundaries. V3 adds finite retry manifest identity below. V4 applies it to common DurableCommittedTransaction::same_client_intent as well, so lower store and recovery cannot ignore the cohort receipt.

Compact canonical SHA-256 digest of ordered full durable native relational observation list is stored in committed retry ledger, including sealed/retired Carrier records (metadata intent tags 11–15); original identity is checked against causal effect when rebound. Active retry also checks exact ordered receipts. This is finite retry identity only, not original source authority, and depends on collision resistance. Codec sealed/retired roundtrip, omission, altered query, self-consistent foreign seal and truncation fixture PASS. Actual destructive retirement of a native observation is not exercised end-to-end.

## H shared boundary

H06f unchanged from CONT1161: managed dead-pin retirement scoped 3/3 and 21/21 crash cases; CONT1162 adds shared I/H retention guard: refuse partial replay cut if a surviving native cohort depends on a formation below the proposed boundary. No live-pin replacement, older-origin acquisition, PayloadChronology/tree or physical archive erasure implemented this cycle.

The retained source floor guard is deliberate, not general pin replacement or physical reclamation. Existing historical mixed Γ guards remain. Prior H06f actual dead-reference retirement remains regression-tested. No H06f acceptance promotion.

## Tests and limits

N4096 is 4096 per input relation, 5 roots, logical mass 17,179,869,184, active WAL with one unmatched intervening insertion before stale commit. No large rolling lease proof (lease fixtures N4). ABA test makes a matching insertion then removal while the tested client mutation uses a disjoint value class; checks specifically GuardDependencyConflict. Before/after PREPARE crash: no new effect, live formation from dead process rejected; after COMMIT: original cohort exact cold state and AlreadyCommitted retry; omission rejected. Not an original stale REPREPARE proof. Workspace all-target check PASS. No full workspace suite or SQLite comparison. Exact completed exits below; distinguish V2/V3 regressions from V4; workspace check and initial codec test preceded final V4 comparison change. No vendor/legacy edits, no SQL fallback or compatibility shim.

## Completed exits
- build: exit 0
- build2: exit 0
- build3: exit 0
- build4: exit 0
- check: exit 0
- retry-codec-v4: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 717 filtered out; finished in 0.00s
- retry-codec: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 717 filtered out; finished in 0.00s
- v1-cont1162_stale_cohort_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1524 filtered out; finished in 0.16s
- v1-cont1162_stale_cohort_n4096: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1524 filtered out; finished in 2.03s
- v1-cont1162_stale_lease_matrix: exit 101 — test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1524 filtered out; finished in 0.12s — thread 'tests::cont1162_stale_lease_matrix' (34138) panicked at crates/kernel-plan/src/test_parts/cont1162_stale_cohort.rs:86:91:
- v2-cont1157_native_count: exit 0 — test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 1523 filtered out; finished in 1.45s
- v2-cont1158_native_pair: exit 0 — test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 1523 filtered out; finished in 1.35s
- v2-cont1159_native_mixed: exit 0 — test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 1522 filtered out; finished in 4.08s
- v2-cont1160_native_cohort: exit 0 — test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 1523 filtered out; finished in 2.55s
- v2-cont1161_cohort_head_lease_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1526 filtered out; finished in 1.32s
- v2-cont1161_uniform_query_pin_retirement_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1526 filtered out; finished in 0.55s
- v2-cont1162_stale_cohort_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1526 filtered out; finished in 0.16s
- v2-cont1162_stale_cohort_n4096: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1526 filtered out; finished in 2.52s
- v2-cont1162_stale_crash_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1526 filtered out; finished in 0.54s
- v2-cont1162_stale_lease_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1526 filtered out; finished in 1.07s
- v2-ingress_i0019: exit 0 — test result: ok. 8 passed; 0 failed; 2 ignored; 0 measured; 1517 filtered out; finished in 18.08s
- v2-parallel_history_: exit 0 — test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 1499 filtered out; finished in 17.28s
- v3-cont1157_native_count: exit 0 — test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 1523 filtered out; finished in 2.56s
- v3-cont1158_native_pair: exit 0 — test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 1523 filtered out; finished in 2.42s
- v3-cont1159_native_mixed: exit 0 — test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 1522 filtered out; finished in 5.62s
- v3-cont1160_native_cohort: exit 0 — test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 1523 filtered out; finished in 2.86s
- v3-cont1161_cohort_head_lease_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1526 filtered out; finished in 1.38s
- v3-cont1161_uniform_query_pin_retirement_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1526 filtered out; finished in 0.69s
- v3-cont1162_stale_cohort_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1526 filtered out; finished in 0.20s
- v3-cont1162_stale_cohort_n4096: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1526 filtered out; finished in 2.74s
- v3-cont1162_stale_crash_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1526 filtered out; finished in 0.67s
- v3-cont1162_stale_lease_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1526 filtered out; finished in 1.14s
- v3-ingress_i0019: exit 0 — test result: ok. 8 passed; 0 failed; 2 ignored; 0 measured; 1517 filtered out; finished in 18.28s
- v3-parallel_history_: exit 0 — test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 1499 filtered out; finished in 23.67s
- v4-cont1162_stale_cohort_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1526 filtered out; finished in 0.35s
- v4-cont1162_stale_cohort_n4096: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1526 filtered out; finished in 2.76s
- v4-cont1162_stale_crash_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1526 filtered out; finished in 0.75s
- v4-cont1162_stale_lease_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1526 filtered out; finished in 1.15s
- workspace-check: exit 0

## Case evidence
```text
CONT1162_STALE mode=0 n=4 stale_commit_ms=9.768 retry=1 aba_rejected=1 cold=1 PASS
CONT1162_STALE mode=1 n=4 stale_commit_ms=4.351 retry=1 aba_rejected=1 cold=1 PASS
CONT1162_STALE mode=2 n=4 stale_commit_ms=5.529 retry=1 aba_rejected=1 cold=1 PASS
CONT1162_STALE mode=0 n=4096 stale_commit_ms=223.779 retry=1 aba_rejected=1 cold=1 PASS
CONT1162_STALE_CRASH mode=0 point=before_prepare published=false PASS
CONT1162_STALE_CRASH mode=0 point=after_prepare published=false PASS
CONT1162_STALE_CRASH mode=0 point=after_commit published=true PASS
CONT1162_STALE_CRASH mode=1 point=before_prepare published=false PASS
CONT1162_STALE_CRASH mode=1 point=after_prepare published=false PASS
CONT1162_STALE_CRASH mode=1 point=after_commit published=true PASS
CONT1162_STALE_CRASH mode=2 point=before_prepare published=false PASS
CONT1162_STALE_CRASH mode=2 point=after_prepare published=false PASS
CONT1162_STALE_CRASH mode=2 point=after_commit published=true PASS
CONT1162_STALE_LEASE mode=0 staged=false duplicate=false charges=[(134375, 162886)] PASS
CONT1162_STALE_LEASE mode=0 staged=false duplicate=true charges=[(139218, 167738)] PASS
CONT1162_STALE_LEASE mode=0 staged=true duplicate=false charges=[(134375, 162886)] PASS
CONT1162_STALE_LEASE mode=0 staged=true duplicate=true charges=[(139218, 167738)] PASS
CONT1162_STALE_LEASE mode=1 staged=false duplicate=false charges=[(134375, 162886)] PASS
CONT1162_STALE_LEASE mode=1 staged=false duplicate=true charges=[(139218, 167738)] PASS
CONT1162_STALE_LEASE mode=1 staged=true duplicate=false charges=[(134375, 162886)] PASS
CONT1162_STALE_LEASE mode=1 staged=true duplicate=true charges=[(139218, 167738)] PASS
CONT1162_STALE_LEASE mode=2 staged=false duplicate=false charges=[(134375, 162886)] PASS
CONT1162_STALE_LEASE mode=2 staged=false duplicate=true charges=[(139218, 167738)] PASS
CONT1162_STALE_LEASE mode=2 staged=true duplicate=false charges=[(134375, 162886)] PASS
CONT1162_STALE_LEASE mode=2 staged=true duplicate=true charges=[(139218, 167738)] PASS
```

## Changed source paths
- crates/kernel-durability/src/domain/transaction.rs
- crates/kernel-durability/src/metadata/intent_codec.rs
- crates/kernel-durability/src/metadata/tests.rs
- crates/kernel-durability/src/metadata.rs
- crates/kernel-durability/src/store/recovery.rs
- crates/kernel-durability/src/store/retention_partition736.rs
- crates/kernel-plan/src/runtime_impl/bundle/history_index.rs
- crates/kernel-plan/src/runtime_impl/bundle/rowless_durable370.rs
- crates/kernel-plan/src/runtime_impl/durable/admission1090.rs
- crates/kernel-plan/src/runtime_impl/durable/rowless_runtime371.rs
- crates/kernel-plan/src/runtime_impl/durable/runtime_open.rs
- crates/kernel-plan/src/test_parts/cont1162_stale_cohort.rs
- crates/kernel-plan/src/tests.rs
- crates/kernel-query/src/maintained_plan.rs
