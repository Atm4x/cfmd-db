# CONT1221 — compositional exact FIFO debt and shared coefficient owners

Canonical input CONT1220 D; final candidate C. First observed UTC 2026-12-01T17:54:21+00:00, evidence cutoff 2026-12-01T18:13:30.323191+00:00, elapsed 0:19:09.323191. Packaging excluded. All 5217 input manifest entries verified before editing. Rust 1.100.0 offline locked, check -j2, test -j1, CARGO_PROFILE_TEST_DEBUG=0, CARGO_PROFILE_TEST_CODEGEN_UNITS=256, CARGO_INCREMENTAL=0; 4 GiB cgroup. PASS653 6/7; ZDM 13/17; I strict 2/10; H scoped 5/10. No broad gate promotion.

## Required #14 cutover

A right-side Bag Difference previously needed to materialize the ordinary occurrence sequence for Union/Difference/Project even when the underlying join trees were contractible. The right side of FIFO cancellation needs only its exact canonical full-row coefficient function. For a fixed pinned semantic context, let m_T(k) count occurrences of canonical key k in Bag T. Then m_(A union B)(k)=m_A(k)+m_B(k); m_(A difference B)(k)=max(0,m_A(k)-m_B(k)); for a Bag projection p, m_(p A)(u)=sum_{p(k)=u} m_A(k). The Difference identity follows from FIFO removing exactly min(m_A,m_B) occurrences per class; raw survivor order matters on the left but not when the entire subtree is consumed only as right debt. The order of operations is essential: perform truncated subtraction at the full canonical key before projection. Projection before difference is not equivalent in general. Ordinary left order/identity remains unchanged. ExactNatural is retained through the whole expression; narrowing/saturation occurs only at the terminal finite left cutoff. Thus two counts exceeding u64 may cancel to a small exact residue.

The existing projected tree debt owner now composes with persistent DebtBinary and DebtProject messages, through eligible Bag Union, Difference and Bag Project/pass, including zero columns. Ordinary nonprojected children are counted into exact coefficient maps. Signed changes touch only changed child keys, use pinned old/new values and preserve old roots. Independent cold evaluation reconstructs the exact expression from the source, including full-row equivalences and projection. It does not depend on any hot coefficient root. No alternate SQL executor, cap increase, compatibility shim or guard relaxation.

Candidate C further commons exact coefficient-producing subexpressions within one physical ordered occurrence graph. Full structural equality of RelDifferentialNode in the same pinned semantic context is required; the hash is an indexing accelerator, not proof of equality. Earliest postorder owner is selected, only debt edges are redirected, and unreachable private input paths removed. Repeated consumers remain repeated algebraic operands: Union(T,T) contributes 2*m_T, not m_T. Ordinary raw identity/order owners are never commoned by this pass. This is not arbitrary cross-query/native carrier shared forest. Independent cold evaluation may still recompute equal subexpressions.

## Independent finite and N4096 evidence

- A: 2016 finite/signed comparisons; three queries, canonical folded key, reordered/zero-column projection, exact independent u128 reference for six-way join masses, pinned root unchanged. A physical acceptance 3/3 modes, see separate ledger.
- C: 3360 finite/signed comparisons; five queries with distinct gate subtrees and shared/repeated subtrees. Six N4096 inputs give 2^72=4722366482869645213696 logical combinations in each full gated branch. Tested both positive and negative residuals and tiny residue after large cancellation. Exact old root retained. New shared queries have 1 tree debt owner versus 2 for distinct gates, repeated three equal tree occurrences also reduce to 1 owner. Bootstrap logical work [221447,221463,221457,114859,114843]; these compare different expression topologies, not controlled latency ABBA. Edits per query 0..111, with zero when shared branch updates cancel; exact marker below.
- Physical acceptance composes Difference(left, Difference(Union(T,extra), T)), plus original Anti case. T has main mass 4095^6=4715453174592516890625. Three rolling attempts per mode, pinned original source, exact independent expected target, cold reopen, checkpoint, compaction and second cold reopen. All production and test results are candidate-specific. Logical work counters are not instruction count, wall time or memory bounds.

## Remaining mandatory acceptance

Still no general debt propagation through arbitrary Anti/Rank/structural compositions, universal shared native forest, arbitrary typed crossing/Bag Rank/TopK, or universal aggregate scratch/work bound. Current operation-local BTreeMap/HashMap and ExactNatural limb allocation includes Global and is not fully measured. Existing ordinary occurrence paths remain for unsupported shapes; no new fallback route introduced. This is a limited mandatory-path cut, not proof of universal coverage. No #15 production change. Mixed/model/epoch inverse and general stale/reference-rich source-issued prefixes still need common publisher and independently replayable exact authority, not relaxed guards. #16 integrated Q/I/H and #17 bounded writer pause remain.

## Changed source files

- `crates/kernel-plan/src/test_parts/cont1171_native_reduction.rs`
- `crates/kernel-query/src/differential_program/ordered_occurrence1105.rs`
- `crates/kernel-query/src/differential_program/tree_group1216.rs`
- `crates/kernel-query/src/parts/relational_tests.rs`
- `crates/kernel-query/src/rel_eval_group1216.rs`

## Build and verification scope

Full kernel-plan --tests check of final A and C; scoped final integration lib test build removes only unrelated #[test] registrations temporarily, retains helpers and selected acceptance assertions. Original complete test_parts restored and compared byte-for-byte (empty diff). Full kernel-query binary used. No full workspace suite.
- A initial check: exit 101 — error[E0614]: type `bool` cannot be dereferenced; error[E0308]: mismatched types; error: could not compile `kernel-query` (lib) due to 2 previous errors; 4 warnings emitted
- A corrected production check: exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 49.74s
- A oracle: exit 0 — Finished `test` profile [unoptimized] target(s) in 41.66s; CONT1221_COMPOSED_DEBT comparisons=2016 logical_mass=4722366482869645213696 bootstrap=[221447, 221463, 221457] edits=[[97, 99, 97], [97, 99, 97], [105, 111, 111], [105, 111, 111], [32, 26, 23]] PASS; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 414 filtered out; finished in 5.68s; test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s; test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
- A full kernel-query suite: exit 0 — test result: ok. 394 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 75.27s; WALL=75.27 CPU=74.27 RSS=113400
- A full harness check: exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 55.58s
- A scoped integration build: exit 0 — Finished `test` profile [unoptimized] target(s) in 2m 00s; Elapsed (wall clock) time (h:mm:ss or m:ss): 2:00.02; Maximum resident set size (kbytes): 3020264
- B intermediate shared oracle compile: exit 101 — error: expected `;`, found keyword `let`; error: expected `;`, found keyword `let`; error: could not compile `kernel-query` (lib test) due to 2 previous errors; 3 warnings emitted
- C final oracle: exit 0 — Finished `test` profile [unoptimized] target(s) in 26.99s; CONT1221_COMPOSED_DEBT comparisons=3360 logical_mass=4722366482869645213696 bootstrap=[221447, 221463, 221457, 114859, 114843] owners=[2, 2, 2, 1, 1] edits=[[97, 99, 97, 0, 0], [97, 99, 97, 0, 0], [105, 111, 111, 95, 101], [105, 111, 111, 95, 101], [32, 26, 23, 32, 0]] PASS; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 414 filtered out; finished in 10.21s
- C full kernel-query suite: exit 0 — test result: ok. 394 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 71.81s; WALL=71.81 CPU=70.97 RSS=141308
- C full harness check: exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 52.93s
- C scoped integration build: exit 0 — Finished `test` profile [unoptimized] target(s) in 2m 00s; Elapsed (wall clock) time (h:mm:ss or m:ss): 2:00.17; Maximum resident set size (kbytes): 2997504

Intermediate failures: initial A used an incorrect bool dereference and supplied a slice where the canonical key helper required Row (E0614/E0308); fixed by matching bool correctly and deriving the exact canonical key from the typed slice without copying raw Row. B shared compiler edit omitted two let-else semicolons; corrected before C. Final source uses the corrected paths.

## Exact integration test ledger — A

- composed exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 460 filtered out; finished in 25.03s; WALL=25.04 CPU=24.54 RSS=120320
  - CONT1220_BLOCKER_EDIT composed=true mode=0 attempt=1 coordinates=14 bytes=1255 work=157
  - CONT1220_BLOCKER_ROLLING composed=true mode=0 n=4096 mass=4715453174592516890625 attempts=3 ms=9578.280 PASS
  - CONT1220_BLOCKER_EDIT composed=true mode=1 attempt=0 coordinates=1 bytes=413 work=123
  - CONT1220_BLOCKER_EDIT composed=true mode=1 attempt=1 coordinates=14 bytes=1255 work=157
  - CONT1220_BLOCKER_ROLLING composed=true mode=1 n=4096 mass=4715453174592516890625 attempts=3 ms=6133.761 PASS
  - CONT1220_BLOCKER_EDIT composed=true mode=2 attempt=0 coordinates=1 bytes=413 work=123
  - CONT1220_BLOCKER_EDIT composed=true mode=2 attempt=1 coordinates=14 bytes=1255 work=157
  - CONT1220_BLOCKER_ROLLING composed=true mode=2 n=4096 mass=4715453174592516890625 attempts=3 ms=7587.045 PASS
## Exact integration test ledger — C

- cont1136_rank_crash_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 460 filtered out; finished in 23.07s; WALL=23.07 CPU=20.59 RSS=66628
  - CONT1137_RANK_CRASH kind=0 mode=0 point=extent_reserved PASS
  - CONT1137_RANK_CRASH kind=0 mode=0 point=extent_staged PASS
  - CONT1137_RANK_CRASH kind=0 mode=0 point=before_prepare PASS
  - CONT1137_RANK_CRASH kind=0 mode=0 point=after_prepare PASS
  - CONT1137_RANK_CRASH kind=0 mode=0 point=after_commit PASS
  - CONT1137_RANK_CRASH kind=0 mode=1 point=extent_reserved PASS
  - CONT1137_RANK_CRASH kind=0 mode=1 point=extent_staged PASS
  - CONT1137_RANK_CRASH kind=0 mode=1 point=before_prepare PASS
  - CONT1137_RANK_CRASH kind=0 mode=1 point=after_prepare PASS
  - CONT1137_RANK_CRASH kind=0 mode=1 point=after_commit PASS
  - CONT1137_RANK_CRASH kind=0 mode=2 point=extent_reserved PASS
  - CONT1137_RANK_CRASH kind=0 mode=2 point=extent_staged PASS
  - CONT1137_RANK_CRASH kind=0 mode=2 point=before_prepare PASS
  - CONT1137_RANK_CRASH kind=0 mode=2 point=after_prepare PASS
  - CONT1137_RANK_CRASH kind=0 mode=2 point=after_commit PASS
- cont1168_group_cumulative_credit_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 460 filtered out; finished in 0.79s; WALL=0.79 CPU=0.72 RSS=64520
  - CONT1168_CUMULATIVE mode=0 staged=true coords=2250 remaining=1846 PASS
  - CONT1168_CUMULATIVE mode=1 staged=false coords=2250 remaining=1846 PASS
  - CONT1168_CUMULATIVE mode=1 staged=true coords=2250 remaining=1846 PASS
  - CONT1168_CUMULATIVE mode=2 staged=false coords=2250 remaining=1846 PASS
  - CONT1168_CUMULATIVE mode=2 staged=true coords=2250 remaining=1846 PASS
- cont1171_reduction_migration_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 460 filtered out; finished in 75.19s; WALL=75.19 CPU=74.55 RSS=79832
  - CONT1171_REDUCTION mode=1 roots=32 attempts=3 PASS
  - CONT1171_REDUCTION mode=2 roots=32 attempts=3 PASS
- cont1172_compound_rank_n4096 exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 460 filtered out; finished in 19.75s; WALL=19.75 CPU=18.84 RSS=101836
- cont1179_shared_rank_runtime_n4096 exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 460 filtered out; finished in 10.81s; WALL=10.83 CPU=10.59 RSS=105660
  - CONT1180_PHASE initial_stats 0.827s
  - CONT1180_PHASE initial_group 0.839s
  - CONT1180_PHASE create 0.839s
  - CONT1180_PHASE checkpoint 1.069s
  - CONT1180_PHASE authority 1.728s
  - CONT1180_PHASE issue 1.986s
  - CONT1180_PHASE commit 3.274s
  - CONT1180_PHASE signed_mass 4.678s
  - CONT1180_PHASE range_address 4.678s
  - CONT1180_PHASE pinned_stats 4.718s
  - CONT1180_PHASE current_stats 4.725s
  - CONT1180_PHASE cold_open 4.742s
  - CONT1180_PHASE cold_verify 7.474s
  - CONT1180_PHASE cold_checkpoint 7.485s
  - CONT1180_PHASE compact 8.536s
  - CONT1180_PHASE reopen 8.544s
  - CONT1180_PHASE reopen_verify 10.763s
  - CONT1179_SHARED_RANK_N4096 input_mass=68719476736 projected_classes=4096 intersection=16 selected=68585259008->68585324544 build_ms=827.289 commit_ms=1404.055 native_requested=25346488 before=(35781, 68585259008, 1442968, 68585259008) after=(71561, 68585324544, 1443152, 68585324544) PASS
- cont1216_tree_group_rolling_n4096 exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 460 filtered out; finished in 36.75s; WALL=36.75 CPU=34.46 RSS=104924
  - CONT1216_TREE_GROUP_EDIT mode=0 attempt=1 coordinates=54 bytes=4456 work=328
  - CONT1216_TREE_GROUP_ROLLING mode=0 n=4096 mass=34334580735 groups=8 attempts=3 ms=13526.827 PASS
  - CONT1216_TREE_GROUP_EDIT mode=1 attempt=0 coordinates=49 bytes=3828 work=281
  - CONT1216_TREE_GROUP_EDIT mode=1 attempt=1 coordinates=54 bytes=4456 work=328
  - CONT1216_TREE_GROUP_ROLLING mode=1 n=4096 mass=34334580735 groups=8 attempts=3 ms=7914.658 PASS
  - CONT1216_TREE_GROUP_EDIT mode=2 attempt=0 coordinates=49 bytes=3828 work=281
  - CONT1216_TREE_GROUP_EDIT mode=2 attempt=1 coordinates=54 bytes=4456 work=328
  - CONT1216_TREE_GROUP_ROLLING mode=2 n=4096 mass=34334580735 groups=8 attempts=3 ms=10981.536 PASS
- cont1217_tree_quotient_rolling_n4096 exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 460 filtered out; finished in 41.38s; WALL=41.38 CPU=40.92 RSS=117140
  - CONT1217_TREE_QUOTIENT_EDIT mode=0 attempt=1 coordinates=38 bytes=2922 work=248
  - CONT1217_TREE_QUOTIENT_ROLLING mode=0 n=4096 mass=34334580735 groups=8 attempts=3 ms=15679.120 PASS
  - CONT1217_TREE_QUOTIENT_EDIT mode=1 attempt=0 coordinates=1 bytes=372 work=123
  - CONT1217_TREE_QUOTIENT_EDIT mode=1 attempt=1 coordinates=38 bytes=2922 work=248
  - CONT1217_TREE_QUOTIENT_ROLLING mode=1 n=4096 mass=34334580735 groups=8 attempts=3 ms=10064.811 PASS
  - CONT1217_TREE_QUOTIENT_EDIT mode=2 attempt=0 coordinates=1 bytes=372 work=123
  - CONT1217_TREE_QUOTIENT_EDIT mode=2 attempt=1 coordinates=38 bytes=2922 work=248
  - CONT1217_TREE_QUOTIENT_ROLLING mode=2 n=4096 mass=34334580735 groups=8 attempts=3 ms=12420.340 PASS
- cont1218_conditioned_tree_rolling_n4096 exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 460 filtered out; finished in 36.73s; WALL=36.73 CPU=36.43 RSS=118656
  - CONT1218_CONDITIONED_TREE_EDIT mode=0 attempt=1 coordinates=54 bytes=4130 work=933
  - CONT1218_CONDITIONED_TREE_ROLLING mode=0 n=4096 mass=17167292415 groups=4 attempts=3 ms=14785.990 PASS
  - CONT1218_CONDITIONED_TREE_EDIT mode=1 attempt=0 coordinates=29 bytes=2204 work=349
  - CONT1218_CONDITIONED_TREE_EDIT mode=1 attempt=1 coordinates=54 bytes=4130 work=933
  - CONT1218_CONDITIONED_TREE_ROLLING mode=1 n=4096 mass=17167292415 groups=4 attempts=3 ms=8460.654 PASS
  - CONT1218_CONDITIONED_TREE_EDIT mode=2 attempt=0 coordinates=29 bytes=2204 work=349
  - CONT1218_CONDITIONED_TREE_EDIT mode=2 attempt=1 coordinates=54 bytes=4130 work=933
  - CONT1218_CONDITIONED_TREE_ROLLING mode=2 n=4096 mass=17167292415 groups=4 attempts=3 ms=10648.360 PASS
- cont1219_guarded_group_storage_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 460 filtered out; finished in 0.47s; WALL=0.47 CPU=0.37 RSS=60988
  - CONT1219_GUARDED_GROUP 0 None prefixed=true PASS
  - CONT1219_GUARDED_GROUP 1 None prefixed=false PASS
  - CONT1219_GUARDED_GROUP 1 None prefixed=true PASS
  - CONT1219_GUARDED_GROUP 2 None prefixed=false PASS
  - CONT1219_GUARDED_GROUP 2 None prefixed=true PASS
- cont1220_blocker_tree_rolling_n4096 exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 460 filtered out; finished in 23.79s; WALL=23.79 CPU=23.47 RSS=103676
  - CONT1220_BLOCKER_EDIT composed=false mode=0 attempt=1 coordinates=14 bytes=1263 work=93
  - CONT1220_BLOCKER_ROLLING composed=false mode=0 n=4096 mass=4715453174592516890625 attempts=3 ms=9560.358 PASS
  - CONT1220_BLOCKER_EDIT composed=false mode=1 attempt=0 coordinates=9 bytes=873 work=97
  - CONT1220_BLOCKER_EDIT composed=false mode=1 attempt=1 coordinates=14 bytes=1263 work=93
  - CONT1220_BLOCKER_ROLLING composed=false mode=1 n=4096 mass=4715453174592516890625 attempts=3 ms=5214.429 PASS
  - CONT1220_BLOCKER_EDIT composed=false mode=2 attempt=0 coordinates=9 bytes=873 work=97
  - CONT1220_BLOCKER_EDIT composed=false mode=2 attempt=1 coordinates=14 bytes=1263 work=93
  - CONT1220_BLOCKER_ROLLING composed=false mode=2 n=4096 mass=4715453174592516890625 attempts=3 ms=7101.432 PASS
- cont1221_composed_debt_rolling_n4096 exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 460 filtered out; finished in 24.69s; WALL=24.70 CPU=24.39 RSS=104104
  - CONT1220_BLOCKER_EDIT composed=true mode=0 attempt=1 coordinates=14 bytes=1255 work=112
  - CONT1220_BLOCKER_ROLLING composed=true mode=0 n=4096 mass=4715453174592516890625 attempts=3 ms=9564.185 PASS
  - CONT1220_BLOCKER_EDIT composed=true mode=1 attempt=0 coordinates=1 bytes=413 work=88
  - CONT1220_BLOCKER_EDIT composed=true mode=1 attempt=1 coordinates=14 bytes=1255 work=112
  - CONT1220_BLOCKER_ROLLING composed=true mode=1 n=4096 mass=4715453174592516890625 attempts=3 ms=5797.660 PASS
  - CONT1220_BLOCKER_EDIT composed=true mode=2 attempt=0 coordinates=1 bytes=413 work=88
  - CONT1220_BLOCKER_EDIT composed=true mode=2 attempt=1 coordinates=14 bytes=1255 work=112
  - CONT1220_BLOCKER_ROLLING composed=true mode=2 n=4096 mass=4715453174592516890625 attempts=3 ms=7480.757 PASS

Cgroup memory.events at cutoff:
```
low 0
high 0
max 68954
oom 0
oom_kill 0
oom_group_kill 0
```
