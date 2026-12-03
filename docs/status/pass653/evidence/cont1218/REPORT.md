# CONT1218 — Exact conditioned projected separator contraction

Canonical input CONT1217 D, output B (A production; B adds tests only, unless a subsequent correction is explicitly listed below). Recorded editing start UTC 2026-12-01T16:31:20+00:00, evidence cutoff 2026-12-01T16:47:36.797805+00:00, elapsed from editing start 0:16:16.797805; initial source inspection preceded this recorded start, final packaging excluded. All 5210 input SHA-256 verified. PASS653 6/7; ZDM 13/17; I strict 2/10; H scoped 5/10. No broad gate promotion.

## #14: Filter, projected coordinates and scalar crossing

The active ordered occurrence lowering absorbs exact scalar EqConst, OrderConst and same-role EqColumns through single-consumer equality trees and cardinality-preserving Bag projections/Pass. Column provenance is remapped through projections, original join tree order/identity remains the source of first witnesses. For EqColumns spanning different roles, assign each equality a coordinate ID with two endpoints, separate from output positions. Each subtree carries precisely those constraint coordinates with exactly one endpoint in that subtree. Combine disjoint subtrees by sorted merge: an overlapping condition ID is accepted exactly when the canonical typed keys match; then eliminate it. Other condition and output coordinates remain. This is a fixed open-coordinate schema per subtree, independent of data. By structural decomposition on the binary expression tree and contraction orientation, any accepted root term satisfies every original equality, and each original tuple belongs to exactly one term; class mass is the product of member counts, with Sum measured at its root and earliest witnesses in original order. No digest-only matching, no count overflow in quotient mode. Each condition coordinate disappears only when both endpoints have been compared. Prefix seek over the ordered child message map visits only the exact leading bound interval; residual nonleading conditions are compared exactly. Signed propagation retracts old terms before adding new ones, preserves pinned roots, and charges predicate/probe/merge work. A separate cold evaluator reconstructs fresh messages and witnesses; it shares the canonical key algebra, not persistent graph state.

Scalar and single-consumer scope: non-scalar/structural filters, true shared consumers and semantic quotient/compound boundaries are not universally absorbed. Child changes are still propagated by base separator postings; a large separator with nonleading crossing restrictions can reach many parent classes, and arbitrary product of open-coordinate messages can exceed admission. No universal scratch or output-sensitive work claim, no cap increase, no weakened guard, no SQL or generic executor added. Work numbers are logical ledger units, not machine instructions. The new mechanism covers extra equalities that create cycles in a join tree without enumerating the original joined tuples for the tested shape. It does not prove all cyclic graphs meet fixed resource bounds. Cold reconstruction still needs aggregate scratch accounting including Global. Existing materialization fallback/rejection for other classes is not claimed removed.

Independent finite/signed oracle: 3840 comparisons over both Join associations, local predicates, one/two cross-role conditions, interior/output Bag projection, repeated/reordered/empty group axes, Count, ExactF64Sum from each role and Distinct. Includes pinned old graph and exact explicit triple-loop oracle, separately fresh evaluation. N4096: 68,719,476,736 logical combinations before crossing, 16,777,216 accepted, bootstrap 180234 logical work; 30 on measured point insertion (budget 128). Candidate B adds a dormant nonfinite test: an excluded infinity is harmless; adding its crossing partner rejects exact Sum in both fresh and signed evaluation, without modifying pinned root. Full kernel-query suites A and B 391 PASS /21 ignored each, B enhanced oracle exit 0.

Physical N4096 rolling: three typed inputs, folded text crossing A↔C, two different join separator roles, local equality filter, grouped Count/Sum on A and C, Distinct and global Count, four output groups, 17,167,292,415 initial accepted combinations. Three migration attempts per profile, independently verified target outputs and pinned prior, cold reopen, checkpoint, compaction, reopen. A 3/3 profiles, exact exit 0; B repeated all three, exact exit 0. Two edit charges 29 coordinates/2204 bytes/349 work and 54 coordinates/4130 bytes/933 work in each profile. Shared/compound Rank N4096 regression passed if shown below; no universal Rank claim.

## #15: group certification and actual guarded-prefix blocker

Existing same-epoch relation historical inverse A storage and lease regression filters retained. Candidate B adds real process crash acceptance for three-member group: ordinary before, historical inverse of Create/Delete/Update, ordinary after. Original effect becomes genuinely non-HEAD; duplicate equal postimage retained separately. Five boundaries x three storage modes, recovery checks exact source/final state (no partial group), exact replaced handle, restored birth rather than physical slot identity, surviving duplicate, new txid retry vs AlreadyCommitted, wrong original effect ID rejection, checkpoint/compaction/reopen. Markers 15/15; exit 0. This is scoped historical relation-only certification, not mixed/model/epoch inverse.

Guarded prefixes inspected, not implemented in this iteration. `DurableCausalEffect::supports_atomic_group1214` rejects arbitrary guards and scalar/group/relational causal observations; `DurableCommittedIntentRecord::validate_atomic_group_retry1213` rejects non-plain original member grammar and nonempty native cohort retry identity. The existing native cohort retry digest does not bind general scalar and relational observations; simply relaxing these checks would allow unauthenticated or mismatched prefix retries. Reuse `SourceIssuedCausalAuthority432` and private prefix preparation; design an exact canonical observation/formation authority plus retry binding and independent replay proof, not another special-case digest. No guard was weakened, no durability production edits in this cycle. Mixed/model/epoch original inverse remains open.

## #16/#17 and scope

No integrated Q/I/H recertification and no universal bounded writer pause/progress. Earlier Reduction crash result remains candidate-specific. Current regression ledger below. No full workspace suite, no controlled SQLite comparison, no universal allocator scratch claim. Actual affected-work worst case, nonleading intersections and cumulative scratch including Global remain blockers; do not promote #14 from local successful tests. Full original acceptance retained.

## Verification

Rust 1.100.0 offline locked, check -j2, test -j1, CARGO_PROFILE_TEST_DEBUG=0, CARGO_PROFILE_TEST_CODEGEN_UNITS=256, CARGO_INCREMENTAL=0, 4 GiB. Scoped kernel-plan registration removes unrelated #[test] attributes temporarily, helpers and selected acceptance unchanged; final original full registration restored byte-for-byte, full harness check recorded per candidate. Candidate A production and B test-only. OOM counters: low 0; high 0; max 56537; oom 0; oom_kill 0; oom_group_kill 0.

### Exact build/test exits
- `c1218-build` exit 0 — Finished `test` profile [unoptimized] target(s) in 1m 57s; Elapsed (wall clock) time (h:mm:ss or m:ss): 1:57.79; Maximum resident set size (kbytes): 2988400
- `c1218-cold-check` exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 4.22s
- `c1218-cross-check` exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 4.80s
- `c1218-cross-cold-check` exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 4.24s
- `c1218-full-check` exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 48.81s
- `c1218-local` exit 0 — Finished `test` profile [unoptimized] target(s) in 41.49s; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 411 filtered out; finished in 2.49s; test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s; test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s; Elapsed (wall clock) time (h:mm:ss or m:ss): 0:44.04; Maximum resident set size (kbytes): 1084388
  - CONT1218_CONDITIONED_TREE finite_signed=3840 prefilter_mass=68719476736 accepted_mass=16777216 bootstrap=180234 edit=30 PASS
- `c1218-query-all` exit 0 — test result: ok. 391 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 21.16s
- `c1218-query-check` exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 4.82s
- `c1218B-build` exit 0 — Finished `test` profile [unoptimized] target(s) in 1m 56s; Elapsed (wall clock) time (h:mm:ss or m:ss): 1:56.68; Maximum resident set size (kbytes): 3002160
- `c1218B-full-check` exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 48.53s
- `c1218B-historical-crash` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 452 filtered out; finished in 0.02s; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 452 filtered out; finished in 0.01s; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 452 filtered out; finished in 0.02s; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 452 filtered out; finished in 1.25s; Elapsed (wall clock) time (h:mm:ss or m:ss): 0:01.26; Maximum resident set size (kbytes): 61112
  - CONT1218_HISTORICAL_CRASH mode=0 point=before_write committed=false PASS
  - CONT1218_HISTORICAL_CRASH mode=0 point=torn_body committed=false PASS
  - CONT1218_HISTORICAL_CRASH mode=0 point=torn_root committed=false PASS
  - CONT1218_HISTORICAL_CRASH mode=0 point=after_sync committed=true PASS
  - CONT1218_HISTORICAL_CRASH mode=0 point=uncertain committed=true PASS
  - CONT1218_HISTORICAL_CRASH mode=1 point=before_write committed=false PASS
  - CONT1218_HISTORICAL_CRASH mode=1 point=torn_body committed=false PASS
  - CONT1218_HISTORICAL_CRASH mode=1 point=torn_root committed=false PASS
  - CONT1218_HISTORICAL_CRASH mode=1 point=after_sync committed=true PASS
  - CONT1218_HISTORICAL_CRASH mode=1 point=uncertain committed=true PASS
  - CONT1218_HISTORICAL_CRASH mode=2 point=before_write committed=false PASS
  - CONT1218_HISTORICAL_CRASH mode=2 point=torn_body committed=false PASS
  - CONT1218_HISTORICAL_CRASH mode=2 point=torn_root committed=false PASS
  - CONT1218_HISTORICAL_CRASH mode=2 point=after_sync committed=true PASS
  - CONT1218_HISTORICAL_CRASH mode=2 point=uncertain committed=true PASS
- `c1218B-local` exit 0 — Finished `test` profile [unoptimized] target(s) in 43.27s; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 411 filtered out; finished in 3.17s; test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s; test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s; Elapsed (wall clock) time (h:mm:ss or m:ss): 0:46.47; Maximum resident set size (kbytes): 1084848
  - CONT1218_DORMANT_NONFINITE exact_crossing_activation=true pinned=true PASS
  - CONT1218_CONDITIONED_TREE finite_signed=3840 prefilter_mass=68719476736 accepted_mass=16777216 bootstrap=180234 edit=30 PASS
- `c1218B-query-all` exit 0 — test result: ok. 391 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 19.67s; Elapsed (wall clock) time (h:mm:ss or m:ss): 0:19.69; Maximum resident set size (kbytes): 66892
- `c1218B-rolling` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 452 filtered out; finished in 34.62s; Elapsed (wall clock) time (h:mm:ss or m:ss): 0:34.63; Maximum resident set size (kbytes): 115372
  - test tests::cont1218_conditioned_tree_rolling_n4096 ... CONT1218_CONDITIONED_TREE_EDIT mode=0 attempt=0 coordinates=29 bytes=2204 work=349
  - CONT1218_CONDITIONED_TREE_EDIT mode=0 attempt=1 coordinates=54 bytes=4130 work=933
  - CONT1218_CONDITIONED_TREE_ROLLING mode=0 n=4096 mass=17167292415 groups=4 attempts=3 ms=13846.408 PASS
  - CONT1218_CONDITIONED_TREE_EDIT mode=1 attempt=0 coordinates=29 bytes=2204 work=349
  - CONT1218_CONDITIONED_TREE_EDIT mode=1 attempt=1 coordinates=54 bytes=4130 work=933
  - CONT1218_CONDITIONED_TREE_ROLLING mode=1 n=4096 mass=17167292415 groups=4 attempts=3 ms=7614.255 PASS
  - CONT1218_CONDITIONED_TREE_EDIT mode=2 attempt=0 coordinates=29 bytes=2204 work=349
  - CONT1218_CONDITIONED_TREE_EDIT mode=2 attempt=1 coordinates=54 bytes=4130 work=933
  - CONT1218_CONDITIONED_TREE_ROLLING mode=2 n=4096 mass=17167292415 groups=4 attempts=3 ms=10156.628 PASS

### Integration regression ledger (A)

- `cont1218_conditioned_tree_rolling_n4096` exit 0 at 16:41:42 UTC — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 450 filtered out; finished in 34.03s; Elapsed (wall clock) time (h:mm:ss or m:ss): 0:34.04; Maximum resident set size (kbytes): 115776
  - test tests::cont1218_conditioned_tree_rolling_n4096 ... CONT1218_CONDITIONED_TREE_EDIT mode=0 attempt=0 coordinates=29 bytes=2204 work=349
  - CONT1218_CONDITIONED_TREE_EDIT mode=0 attempt=1 coordinates=54 bytes=4130 work=933
  - CONT1218_CONDITIONED_TREE_ROLLING mode=0 n=4096 mass=17167292415 groups=4 attempts=3 ms=13309.542 PASS
  - CONT1218_CONDITIONED_TREE_EDIT mode=1 attempt=0 coordinates=29 bytes=2204 work=349
  - CONT1218_CONDITIONED_TREE_EDIT mode=1 attempt=1 coordinates=54 bytes=4130 work=933
  - CONT1218_CONDITIONED_TREE_ROLLING mode=1 n=4096 mass=17167292415 groups=4 attempts=3 ms=8048.554 PASS
  - CONT1218_CONDITIONED_TREE_EDIT mode=2 attempt=0 coordinates=29 bytes=2204 work=349
  - CONT1218_CONDITIONED_TREE_EDIT mode=2 attempt=1 coordinates=54 bytes=4130 work=933
  - CONT1218_CONDITIONED_TREE_ROLLING mode=2 n=4096 mass=17167292415 groups=4 attempts=3 ms=10111.720 PASS
- `cont1217_tree_quotient_rolling_n4096` exit 0 at 16:42:21 UTC — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 450 filtered out; finished in 39.03s; Elapsed (wall clock) time (h:mm:ss or m:ss): 0:39.03; Maximum resident set size (kbytes): 114184
  - test tests::cont1217_tree_quotient_rolling_n4096 ... CONT1217_TREE_QUOTIENT_EDIT mode=0 attempt=0 coordinates=1 bytes=372 work=123
  - CONT1217_TREE_QUOTIENT_EDIT mode=0 attempt=1 coordinates=38 bytes=2922 work=248
  - CONT1217_TREE_QUOTIENT_ROLLING mode=0 n=4096 mass=34334580735 groups=8 attempts=3 ms=13985.742 PASS
  - CONT1217_TREE_QUOTIENT_EDIT mode=1 attempt=0 coordinates=1 bytes=372 work=123
  - CONT1217_TREE_QUOTIENT_EDIT mode=1 attempt=1 coordinates=38 bytes=2922 work=248
  - CONT1217_TREE_QUOTIENT_ROLLING mode=1 n=4096 mass=34334580735 groups=8 attempts=3 ms=9564.655 PASS
  - CONT1217_TREE_QUOTIENT_EDIT mode=2 attempt=0 coordinates=1 bytes=372 work=123
  - CONT1217_TREE_QUOTIENT_EDIT mode=2 attempt=1 coordinates=38 bytes=2922 work=248
  - CONT1217_TREE_QUOTIENT_ROLLING mode=2 n=4096 mass=34334580735 groups=8 attempts=3 ms=12501.108 PASS
- `cont1216_tree_group_rolling_n4096` exit 0 at 16:42:55 UTC — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 450 filtered out; finished in 33.13s; Elapsed (wall clock) time (h:mm:ss or m:ss): 0:33.14; Maximum resident set size (kbytes): 105368
  - test tests::cont1216_tree_group_rolling_n4096 ... CONT1216_TREE_GROUP_EDIT mode=0 attempt=0 coordinates=49 bytes=3828 work=281
  - CONT1216_TREE_GROUP_EDIT mode=0 attempt=1 coordinates=54 bytes=4456 work=328
  - CONT1216_TREE_GROUP_ROLLING mode=0 n=4096 mass=34334580735 groups=8 attempts=3 ms=12848.774 PASS
  - CONT1216_TREE_GROUP_EDIT mode=1 attempt=0 coordinates=49 bytes=3828 work=281
  - CONT1216_TREE_GROUP_EDIT mode=1 attempt=1 coordinates=54 bytes=4456 work=328
  - CONT1216_TREE_GROUP_ROLLING mode=1 n=4096 mass=34334580735 groups=8 attempts=3 ms=7297.105 PASS
  - CONT1216_TREE_GROUP_EDIT mode=2 attempt=0 coordinates=49 bytes=3828 work=281
  - CONT1216_TREE_GROUP_EDIT mode=2 attempt=1 coordinates=54 bytes=4456 work=328
  - CONT1216_TREE_GROUP_ROLLING mode=2 n=4096 mass=34334580735 groups=8 attempts=3 ms=10210.341 PASS
- `cont1214_tree_global_rolling_n4096` exit 0 at 16:43:26 UTC — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 450 filtered out; finished in 31.62s; Elapsed (wall clock) time (h:mm:ss or m:ss): 0:31.64; Maximum resident set size (kbytes): 99356
  - test tests::cont1214_tree_global_rolling_n4096 ... CONT1214_TREE_GLOBAL mode=0 n=4096 attempts=3 ms=12127.322 PASS
  - CONT1214_TREE_GLOBAL mode=1 n=4096 attempts=3 ms=7168.564 PASS
  - CONT1214_TREE_GLOBAL mode=2 n=4096 attempts=3 ms=9499.364 PASS
- `cont1213_multiway_global_rolling_n4096` exit 0 at 16:43:57 UTC — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 450 filtered out; finished in 31.15s; Elapsed (wall clock) time (h:mm:ss or m:ss): 0:31.15; Maximum resident set size (kbytes): 98584
  - test tests::cont1213_multiway_global_rolling_n4096 ... CONT1213_MULTIWAY_GLOBAL mode=0 n=4096 attempts=3 ms=12600.313 PASS
  - CONT1213_MULTIWAY_GLOBAL mode=1 n=4096 attempts=3 ms=6826.481 PASS
  - CONT1213_MULTIWAY_GLOBAL mode=2 n=4096 attempts=3 ms=9140.090 PASS
- `cont1172_compound_rank_n4096` exit 0 at 16:44:16 UTC — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 450 filtered out; finished in 18.62s; Elapsed (wall clock) time (h:mm:ss or m:ss): 0:18.62; Maximum resident set size (kbytes): 102392
  - test tests::cont1172_compound_rank_n4096 ... CONT1172_RANK_N4096 left_mass=8192 cancelled=4096 survivors=4096 groups=32 build_ms=896.001 commit_ms=3593.505 native_requested=19072144 PASS
- `cont1179_shared_rank_runtime_n4096` exit 0 at 16:44:26 UTC — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 450 filtered out; finished in 9.96s; Elapsed (wall clock) time (h:mm:ss or m:ss): 0:09.97; Maximum resident set size (kbytes): 106256
  - CONT1179_SHARED_RANK_N4096 input_mass=68719476736 projected_classes=4096 intersection=16 selected=68585259008->68585324544 build_ms=828.177 commit_ms=1229.062 native_requested=25346488 before=(35781, 68585259008, 1442968, 68585259008) after=(71561, 68585324544, 1443152, 68585324544) PASS
- `cont1217_group_historical_inverse_matrix` exit 0 at 16:44:26 UTC — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 450 filtered out; finished in 0.16s; Elapsed (wall clock) time (h:mm:ss or m:ss): 0:00.16; Maximum resident set size (kbytes): 60904
  - test tests::cont1217_group_historical_inverse_matrix ... CONT1217_GROUP_HISTORICAL mode=0 members=3 exact_handle=true conflict_atomic=true cold=true PASS
  - CONT1217_GROUP_HISTORICAL mode=1 members=3 exact_handle=true conflict_atomic=true cold=true PASS
  - CONT1217_GROUP_HISTORICAL mode=2 members=3 exact_handle=true conflict_atomic=true cold=true PASS
- `cont1217_group_historical_inverse_lease_matrix` exit 0 at 16:44:26 UTC — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 450 filtered out; finished in 0.35s; Elapsed (wall clock) time (h:mm:ss or m:ss): 0:00.35; Maximum resident set size (kbytes): 61096
  - test tests::cont1217_group_historical_inverse_lease_matrix ... CONT1217_HISTORICAL_LEASE mode=0 staged=false coordinates=20 bytes=2241 work=240 PASS
  - CONT1217_HISTORICAL_LEASE mode=0 staged=true coordinates=20 bytes=2241 work=240 PASS
  - CONT1217_HISTORICAL_LEASE mode=1 staged=false coordinates=20 bytes=2241 work=240 PASS
  - CONT1217_HISTORICAL_LEASE mode=1 staged=true coordinates=20 bytes=2241 work=240 PASS
  - CONT1217_HISTORICAL_LEASE mode=2 staged=false coordinates=20 bytes=2241 work=240 PASS
  - CONT1217_HISTORICAL_LEASE mode=2 staged=true coordinates=20 bytes=2241 work=240 PASS
- `cont1171_reduction_migration_matrix` exit 0 at 16:46:09 UTC — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 450 filtered out; finished in 73.58s; Elapsed (wall clock) time (h:mm:ss or m:ss): 1:13.58; Maximum resident set size (kbytes): 79316
  - test tests::cont1171_reduction_migration_matrix ... CONT1171_REDUCTION mode=0 roots=32 attempts=3 PASS
  - CONT1171_REDUCTION mode=1 roots=32 attempts=3 PASS
  - CONT1171_REDUCTION mode=2 roots=32 attempts=3 PASS
- `cont1171_reduction_runtime_n4096` exit 0 at 16:46:13 UTC — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 450 filtered out; finished in 4.05s; Elapsed (wall clock) time (h:mm:ss or m:ss): 0:04.06; Maximum resident set size (kbytes): 90704
  - test tests::cont1171_reduction_runtime_n4096 ... CONT1171_REDUCTION_N4096 mass=68719476736 groups=64 build_ms=568.784 commit_ms=10.563 native_requested=10201360 PASS
- `cont1171_reduction_exact_oracle` exit 0 at 16:46:16 UTC — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 450 filtered out; finished in 2.77s; Elapsed (wall clock) time (h:mm:ss or m:ss): 0:02.77; Maximum resident set size (kbytes): 36708
  - test runtime_impl::cont1171_reduction_exact_oracle ... CONT1171_REDUCTION_ORACLE cases=65536 PASS
- `cont1171_reduction_exact_wide_and_nonfinite` exit 0 at 16:46:16 UTC — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 450 filtered out; finished in 0.06s; Elapsed (wall clock) time (h:mm:ss or m:ss): 0:00.06; Maximum resident set size (kbytes): 35080
  - test runtime_impl::cont1171_reduction_exact_wide_and_nonfinite ... CONT1171_REDUCTION_WIDE mass=2^72 exact_sum=2^71 count_overflow=1 nonfinite_guard=1 PASS

## Source scope

- Changed `crates/kernel-plan/src/test_parts/cont1168_relation_group.rs`
- Changed `crates/kernel-plan/src/test_parts/cont1171_native_reduction.rs`
- Changed `crates/kernel-query/src/differential_program/ordered_occurrence1105.rs`
- Changed `crates/kernel-query/src/differential_program/tree_group1216.rs`
- Changed `crates/kernel-query/src/lib.rs`
- Changed `crates/kernel-query/src/linear_island.rs`
- Changed `crates/kernel-query/src/parts/relational_tests.rs`
- Changed `crates/kernel-query/src/rel_eval.rs`
- Changed `crates/kernel-query/src/rel_eval_group1216.rs`
- Added `crates/kernel-query/src/conditioned_projection1218.rs`

No removals. Packaging adds current REPORT/NEXT_AGENT and regenerates source manifest. No Legacy/vendor or format edits.
