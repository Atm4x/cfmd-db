# CONT1230 — exact projected FIFO suffix / direct Query rewrite

Canonical input CONT1229 B; output B. First observed UTC 2026-12-01T21:54:23+00:00, evidence cutoff 2026-12-01T22:14:10.364820+00:00, elapsed 0:19:47.364820. Packaging excluded. All 5236 input SHA256 entries checked before editing. Rust 1.100.0 offline locked check -j2 test -j1 under 4 GiB; CARGO_PROFILE_TEST_DEBUG=0, CARGO_PROFILE_TEST_CODEGEN_UNITS=256, CARGO_INCREMENTAL=0. PASS653 6/7; ZDM 14/17; I strict 2/10; H scoped 5/10. No broad gate promotion.

## Prior physical failure localization

Candidate A reproduced Runtime(PhysicalTypeMismatch) during finite-effect issuance, not COMMIT. Backtrace locates it in issue_source_issued_finite_effect_observed1101 → prepare_source_issued_mixed_from_root1101. The fixture supplied an empty RowStore with inferred column_count=0 despite a unary schema. B specifies explicit arity using existing row_store_with_arity, and removes all diagnostics from production. The products are x²=60571013235989232964 and (x-1)(x+1)=60571013235989232963, x=7782738158; extra right occurrence toggles one→zero→one. No cap or type guard changes. Native acceptance: True; direct physical Query acceptance: True. See exact exits below.

## Exact suffix construction

For each canonical output key k, the Bag Difference consumes precisely the first R(k) ordered left derivations, leaving positions [min(L(k),R(k)), L(k)). L,R are exact natural masses in the existing projected separator tree/debt graph, not saturated u64. To select a surviving position r, condition prior leaves to their exact chosen local occurrence; binary search the next leaf's inclusive upper ordinal by exact conditioned census. Subtract the count of earlier prefixes and continue. Induction on the role sequence proves selection of precisely the requested lexicographic derivation. No joined tuple stream is built; the final raw row is reconstructed from the selected local entries, and the original Pair node identities and local order are retained. The final index only owns finite surviving rows. For signed changes, propagate touched rank keys even when mass and first witness coincide, because later derivations can change; recompute exact desired survivors for those keys and difference their derivation identities. Debt-only compound consumers still discard order and common exact mass owners. Cold evaluator independently reads source rows and rebuilds conditioned messages, then applies the same exact selection lemma without reading any incremental state or target image. This is a shared selection algorithm, not a second persistent owner. Finite oracle explicitly enumerates left/right pairs, case-folded equality keys and FIFO survivors, 384 bootstrap/signed comparisons. Full raw output parity of hot and independent cold is checked, physical tests as recorded below.

## Limits and next mandatory cut

Rank probes currently recontract classes and materialize temporary restricted messages. Work is charged under the existing occurrence budget; not a universal output-sensitive guarantee. Aggregate scratch, including Global allocations and exact-natural limb growth, is not fully reserved. The conservative Building cardinality-only estimator saturates on affected Rank (may revoke rather than falsely promise boundedness); exact Staged preview is the intended checked path. No new caps, SQL, fallback, second durable owner, generalized arbitrary shared forest, or #15 scope extension. Cold rank caches finite leaf rows and repeats independent contractions; no universal bounded cold scratch claim. Mandatory remaining original #14 scope: actual shared/compound forest (including left-side compound and Anti/Rank boundaries if required) and aggregate scratch/affected-work admission. #16 integrated Q/I/H and #17 bounded pause/progress unchanged. Full workspace not tested.

## Current ZDM closure map — original gates

Urgent user directive: close original working mandatory scenarios, not speculative generalized subsystems. Carry this granular remaining map forward. 14/17 ZDM, 6/7 PASS653, I strict 2/10, H scoped 5/10. Original 13 baseline diagnostics remain as inherited.

### #14 Arbitrary Query rewrite — OPEN, immediate priority
- [x] Scoped factorized global/keyed Count/Sum, Distinct/Set projection, Filter/Bag projection over projected separator tree; exact signed incremental change and independent cold replay (CONT1213–1218).
- [x] Scoped compound Anti/Bag Difference, Union/Project exact FIFO natural debt, shared private debt owners (CONT1219–1221). N4096 physical and independent oracle scope only.
- [x] Typed inter-role equality crossing in existing conditioned tree, nested Seq<Option<Text>> finite oracle and N4096 three-profile rolling/cold evidence (CONT1228). This does not claim arbitrary typed composition or all Rank.
- [x] Exact saturated FIFO Rank in native full/persistent/bilateral owner; exact mass comparison and prefix selection, verified scoped tests (CONT1229).
- [x] Local typed EqConst/OrderConst admission in existing conditioned tree, independent finite/signed oracle and physical nested typed filter regression as recorded (CONT1229).
- [x] Native one-survivor signed toggle: fixture arity corrected, exact adjacent products, signed 1→0→1 with pinned coordinate, staged rolling and cold/compaction across three profiles (CONT1230).
- [x] Scoped direct Query rewrite of two large factorized Bag operands: projected separator mass, exact FIFO survivor rank, independently recomputed cold result; 1→0→1 on adjacent masses above 2^64, three profiles (CONT1230). Compound left/Anti boundaries and general shared forest remain.
- [ ] General required structural/shared/compound forest composition: one native occurrence owner across actual required shared roots and combinations; compare independent finite/physical/cold results. No repeated huge intermediate expansion.
- [ ] Aggregate scratch incl Global and affected-work admission for the above, not only individual per-node caps. No cap raise.

### #15 Mixed/object/inverse/group under rolling positive-credit lease — CLOSED original functional diagnostic
- [x] Native atomic group publisher; mixed/model, object annotations, cascade; private predecessor, shared WAL, all three profiles and Building/Staged tested.
- [x] Exact whole-group retry, no prefix/suffix masquerade, cumulative credit and FIFO park/revoke/refund/rollback.
- [x] Same-epoch relation/mixed historical inverse, scoped adjacent identity/field permutation epoch inverse; 18/18 strict epoch checkpoint scenarios.
- [x] Guarded scalar/private literal and typed reference/owned prefixes; intermediate double ownership rejected.
- [x] Retained stale relational formation (group initial and explicit earlier committed snapshot), contiguous committed/private suffix, participant ABA and exact query class preservation; 36/36 prior matrix rechecked.
- [x] Whole-member object/annotation prefix at certified atomic lifecycle boundary.
- [x] Strict migrated checkpoint, compaction, cold reopen, retry for guarded mixed lifecycle and scalar+relational group. CONT1228 archive replay and exact group header proof.
- [x] Original selected #15 acceptance matrix all 39 filters green on B. No further speculative inverse/prefix classes required by original map. No universal I/H promotion; revisit only if a required integrated regression actually fails.

### #16 Complete crash recertification — OPEN
- [x] Scoped isolated relation/mixed/cascade/object/inverse/epoch/reduction crash matrices and earlier 18/18 rolling-refund.
- [ ] Integrated current Q/I/H rolling lease: whole-chain source COMMIT/uncertainty, Building/Staged, atomic group/migration publish and exact receipt/credit/rollback/retry, all three profiles, cold recovery; candidate-specific final matrix (not sum of earlier independent tests).

### #17 Proven bounded writer pause — OPEN
- [x] Scoped positive credit, FIFO ticket preservation, debt/refund/placement accounting, previous 1/4/16-writer measurements; not a universal bound.
- [ ] Move unbounded group prefix/history and replay/encoding/pack preparation off final writer turn (pin immutable root and stamp, validate on reacquire). No duplicate owner, no guard weakening; verify exact aggregate scratch and work, reserve/debt/placement and residual pack/encoder ceiling.
- [ ] Actual hostile rolling 1/4/16 writers with all required Q/I/H mechanisms, bounded holder time and progress, no ticket loss, no starvation; measure and prove actual hot critical-section bound including encrypted profile. No promotion from off-lock exact replay alone.

### Closure order
#14 remaining actual Bag Rank/typed and structural/shared forest blockers and aggregate admission, then #16 integrated crash, then #17 bounded writer pause/progress. Do not continue #15 unless a real required scenario fails. I/H broader backlog preserved but not a parallel priority except when blocking these gates.

## Exact candidate-specific ledger

- A build: exit 0 — Finished `test` profile [unoptimized] target(s) in 2m 21s; Elapsed (wall clock) time (h:mm:ss or m:ss): 2:21.94; Maximum resident set size (kbytes): 3191636; Exit status: 0
- A diag: exit 101 — called `Result::unwrap()` on an `Err` value: Runtime(PhysicalTypeMismatch); FAILED; test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 602 filtered out; finished in 1.06s; WALL=1.06 CPU=0.94 RSS=92776
- B check: exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 53.08s
- B query: exit 0 — Finished `test` profile [unoptimized] target(s) in 52.02s; test relational_tests::cont1230_rank_suffix_oracle ... ok; test result: ok. 397 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 34.53s; test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s; test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s; test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
- B build: exit 0 — Finished `test` profile [unoptimized] target(s) in 2m 00s; Elapsed (wall clock) time (h:mm:ss or m:ss): 2:00.33; Maximum resident set size (kbytes): 3172260; Exit status: 0
- B cont1172_compound_rank_n4096: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 605 filtered out; finished in 17.16s; WALL=17.17 CPU=17.06 RSS=105812
  - test tests::cont1172_compound_rank_n4096 ... CONT1172_RANK_N4096 left_mass=8192 cancelled=4096 survivors=4096 groups=32 build_ms=818.151 commit_ms=2955.902 native_requested=19072144 PASS
- B cont1179_shared_rank_runtime_n4096: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 605 filtered out; finished in 9.34s; WALL=9.35 CPU=9.22 RSS=107720
  - CONT1179_SHARED_RANK_N4096 input_mass=68719476736 projected_classes=4096 intersection=16 selected=68585259008->68585324544 build_ms=817.743 commit_ms=1197.261 native_requested=25346488 before=(35781, 68585259008, 1442968, 68585259008) after=(71561, 68585324544, 1443152, 68585324544) PASS
- B cont1207_rank_rolling: exit 124 — WALL=85.01 CPU=84.44 RSS=137888
  - test tests::cont1207_rank_rolling_n4096_directory ... CONT1207_RANK_EDIT local=false mode=0 tx=2607020 ms=2606.455 work=RankSupportWork1207 { builds: 0, patches: 2, source_events: 4, demand_visits: 4, recounts: 4, conditioned_classes: 12, rendered_classes: 0, local_slice_rows1208: 4, local_interval_labels1208: 4, local_postings1208: 4, local_map_changes1208: 0, fiber_groups1209: 12, fiber_slice_rows1209: 8, fiber_bin_rows1209: 0, fiber_guard_rows1209: 20 }
  - CONT1207_RANK_EDIT local=false mode=0 tx=2607031 ms=5099.037 work=RankSupportWork1207 { builds: 0, patches: 2, source_events: 2, demand_visits: 2, recounts: 2, conditioned_classes: 6, rendered_classes: 2, local_slice_rows1208: 2, local_interval_labels1208: 2, local_postings1208: 2, local_map_changes1208: 2, fiber_groups1209: 6, fiber_slice_rows1209: 4, fiber_bin_rows1209: 0, fiber_guard_rows1209: 6 }
  - CONT1207_RANK_EDIT local=false mode=0 tx=2607032 ms=3010.379 work=RankSupportWork1207 { builds: 0, patches: 2, source_events: 2, demand_visits: 2, recounts: 2, conditioned_classes: 4, rendered_classes: 0, local_slice_rows1208: 2, local_interval_labels1208: 2, local_postings1208: 2, local_map_changes1208: 0, fiber_groups1209: 6, fiber_slice_rows1209: 4, fiber_bin_rows1209: 0, fiber_guard_rows1209: 10 }
  - CONT1207_RANK_EDIT local=false mode=0 tx=2607033 ms=4443.583 work=RankSupportWork1207 { builds: 0, patches: 2, source_events: 2, demand_visits: 2, recounts: 2, conditioned_classes: 4, rendered_classes: 2, local_slice_rows1208: 0, local_interval_labels1208: 0, local_postings1208: 0, local_map_changes1208: 2, fiber_groups1209: 6, fiber_slice_rows1209: 2, fiber_bin_rows1209: 0, fiber_guard_rows1209: 4 }
  - CONT1207_RANK_ROLLING_N4096 local=false mode=0 n=4096 attempts=3 initial=RankSupportWork1207 { builds: 1, patches: 0, source_events: 0, demand_visits: 0, recounts: 4096, conditioned_classes: 10241, rendered_classes: 2052, local_slice_rows1208: 4097, local_interval_labels1208: 0, local_postings1208: 0, local_map_changes1208: 2052, fiber_groups1209: 0, fiber_slice_rows1209: 4105, fiber_bin_rows1209: 10, fiber_guard_rows1209: 4108 } PASS
  - test tests::cont1207_rank_rolling_n4096_encrypted ... CONT1207_RANK_EDIT local=false mode=2 tx=2609020 ms=2642.289 work=RankSupportWork1207 { builds: 0, patches: 2, source_events: 4, demand_visits: 4, recounts: 4, conditioned_classes: 12, rendered_classes: 0, local_slice_rows1208: 4, local_interval_labels1208: 4, local_postings1208: 4, local_map_changes1208: 0, fiber_groups1209: 12, fiber_slice_rows1209: 8, fiber_bin_rows1209: 0, fiber_guard_rows1209: 20 }
  - CONT1207_RANK_EDIT local=false mode=2 tx=2609031 ms=4847.163 work=RankSupportWork1207 { builds: 0, patches: 2, source_events: 2, demand_visits: 2, recounts: 2, conditioned_classes: 6, rendered_classes: 2, local_slice_rows1208: 2, local_interval_labels1208: 2, local_postings1208: 2, local_map_changes1208: 2, fiber_groups1209: 6, fiber_slice_rows1209: 4, fiber_bin_rows1209: 0, fiber_guard_rows1209: 6 }
  - CONT1207_RANK_EDIT local=false mode=2 tx=2609032 ms=2793.301 work=RankSupportWork1207 { builds: 0, patches: 2, source_events: 2, demand_visits: 2, recounts: 2, conditioned_classes: 4, rendered_classes: 0, local_slice_rows1208: 2, local_interval_labels1208: 2, local_postings1208: 2, local_map_changes1208: 0, fiber_groups1209: 6, fiber_slice_rows1209: 4, fiber_bin_rows1209: 0, fiber_guard_rows1209: 10 }
- B cont1208_local_rank_rolling: exit 124 — WALL=85.00 CPU=84.48 RSS=131768
  - test tests::cont1208_local_rank_rolling_n4096_directory ... CONT1207_RANK_EDIT local=true mode=0 tx=2617020 ms=2345.212 work=RankSupportWork1207 { builds: 0, patches: 2, source_events: 4, demand_visits: 4, recounts: 4, conditioned_classes: 12, rendered_classes: 0, local_slice_rows1208: 12, local_interval_labels1208: 12, local_postings1208: 10, local_map_changes1208: 0, fiber_groups1209: 0, fiber_slice_rows1209: 0, fiber_bin_rows1209: 0, fiber_guard_rows1209: 0 }
  - CONT1207_RANK_EDIT local=true mode=0 tx=2617031 ms=4118.782 work=RankSupportWork1207 { builds: 0, patches: 2, source_events: 2, demand_visits: 2, recounts: 2, conditioned_classes: 6, rendered_classes: 2, local_slice_rows1208: 6, local_interval_labels1208: 4, local_postings1208: 4, local_map_changes1208: 2, fiber_groups1209: 0, fiber_slice_rows1209: 0, fiber_bin_rows1209: 0, fiber_guard_rows1209: 0 }
  - CONT1207_RANK_EDIT local=true mode=0 tx=2617032 ms=2544.278 work=RankSupportWork1207 { builds: 0, patches: 2, source_events: 2, demand_visits: 2, recounts: 2, conditioned_classes: 4, rendered_classes: 0, local_slice_rows1208: 6, local_interval_labels1208: 6, local_postings1208: 4, local_map_changes1208: 0, fiber_groups1209: 0, fiber_slice_rows1209: 0, fiber_bin_rows1209: 0, fiber_guard_rows1209: 0 }
  - CONT1207_RANK_EDIT local=true mode=0 tx=2617033 ms=2201.766 work=RankSupportWork1207 { builds: 0, patches: 2, source_events: 2, demand_visits: 2, recounts: 2, conditioned_classes: 4, rendered_classes: 2, local_slice_rows1208: 0, local_interval_labels1208: 0, local_postings1208: 0, local_map_changes1208: 2, fiber_groups1209: 0, fiber_slice_rows1209: 0, fiber_bin_rows1209: 0, fiber_guard_rows1209: 0 }
  - CONT1207_RANK_ROLLING_N4096 local=true mode=0 n=4096 attempts=3 initial=RankSupportWork1207 { builds: 1, patches: 0, source_events: 0, demand_visits: 0, recounts: 4096, conditioned_classes: 10241, rendered_classes: 2052, local_slice_rows1208: 8202, local_interval_labels1208: 0, local_postings1208: 0, local_map_changes1208: 2052, fiber_groups1209: 0, fiber_slice_rows1209: 0, fiber_bin_rows1209: 0, fiber_guard_rows1209: 0 } PASS
  - test tests::cont1208_local_rank_rolling_n4096_encrypted ... CONT1207_RANK_EDIT local=true mode=2 tx=2619020 ms=2075.590 work=RankSupportWork1207 { builds: 0, patches: 2, source_events: 4, demand_visits: 4, recounts: 4, conditioned_classes: 12, rendered_classes: 0, local_slice_rows1208: 12, local_interval_labels1208: 12, local_postings1208: 10, local_map_changes1208: 0, fiber_groups1209: 0, fiber_slice_rows1209: 0, fiber_bin_rows1209: 0, fiber_guard_rows1209: 0 }
  - CONT1207_RANK_EDIT local=true mode=2 tx=2619031 ms=4189.641 work=RankSupportWork1207 { builds: 0, patches: 2, source_events: 2, demand_visits: 2, recounts: 2, conditioned_classes: 6, rendered_classes: 2, local_slice_rows1208: 6, local_interval_labels1208: 4, local_postings1208: 4, local_map_changes1208: 2, fiber_groups1209: 0, fiber_slice_rows1209: 0, fiber_bin_rows1209: 0, fiber_guard_rows1209: 0 }
  - CONT1207_RANK_EDIT local=true mode=2 tx=2619032 ms=2358.075 work=RankSupportWork1207 { builds: 0, patches: 2, source_events: 2, demand_visits: 2, recounts: 2, conditioned_classes: 4, rendered_classes: 0, local_slice_rows1208: 6, local_interval_labels1208: 6, local_postings1208: 4, local_map_changes1208: 0, fiber_groups1209: 0, fiber_slice_rows1209: 0, fiber_bin_rows1209: 0, fiber_guard_rows1209: 0 }
  - CONT1207_RANK_EDIT local=true mode=2 tx=2619033 ms=2101.305 work=RankSupportWork1207 { builds: 0, patches: 2, source_events: 2, demand_visits: 2, recounts: 2, conditioned_classes: 4, rendered_classes: 2, local_slice_rows1208: 0, local_interval_labels1208: 0, local_postings1208: 0, local_map_changes1208: 2, fiber_groups1209: 0, fiber_slice_rows1209: 0, fiber_bin_rows1209: 0, fiber_guard_rows1209: 0 }
  - CONT1207_RANK_ROLLING_N4096 local=true mode=2 n=4096 attempts=3 initial=RankSupportWork1207 { builds: 1, patches: 0, source_events: 0, demand_visits: 0, recounts: 4096, conditioned_classes: 10241, rendered_classes: 2052, local_slice_rows1208: 8202, local_interval_labels1208: 0, local_postings1208: 0, local_map_changes1208: 2052, fiber_groups1209: 0, fiber_slice_rows1209: 0, fiber_bin_rows1209: 0, fiber_guard_rows1209: 0 } PASS
  - test tests::cont1208_local_rank_rolling_n4096_single_file ... CONT1207_RANK_EDIT local=true mode=1 tx=2618020 ms=2145.866 work=RankSupportWork1207 { builds: 0, patches: 2, source_events: 4, demand_visits: 4, recounts: 4, conditioned_classes: 12, rendered_classes: 0, local_slice_rows1208: 12, local_interval_labels1208: 12, local_postings1208: 10, local_map_changes1208: 0, fiber_groups1209: 0, fiber_slice_rows1209: 0, fiber_bin_rows1209: 0, fiber_guard_rows1209: 0 }
- B cont1220_blocker_tree_rolling_n4096: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 605 filtered out; finished in 20.82s; WALL=20.82 CPU=20.65 RSS=105980
  - test tests::cont1220_blocker_tree_rolling_n4096 ... CONT1220_BLOCKER_EDIT composed=false mode=0 attempt=0 coordinates=9 bytes=873 work=97
  - CONT1220_BLOCKER_EDIT composed=false mode=0 attempt=1 coordinates=14 bytes=1263 work=93
  - CONT1220_BLOCKER_ROLLING composed=false mode=0 n=4096 mass=4715453174592516890625 attempts=3 ms=7947.409 PASS
  - CONT1220_BLOCKER_EDIT composed=false mode=1 attempt=0 coordinates=9 bytes=873 work=97
  - CONT1220_BLOCKER_EDIT composed=false mode=1 attempt=1 coordinates=14 bytes=1263 work=93
  - CONT1220_BLOCKER_ROLLING composed=false mode=1 n=4096 mass=4715453174592516890625 attempts=3 ms=4717.072 PASS
  - CONT1220_BLOCKER_EDIT composed=false mode=2 attempt=0 coordinates=9 bytes=873 work=97
  - CONT1220_BLOCKER_EDIT composed=false mode=2 attempt=1 coordinates=14 bytes=1263 work=93
  - CONT1220_BLOCKER_ROLLING composed=false mode=2 n=4096 mass=4715453174592516890625 attempts=3 ms=6445.110 PASS
- B cont1221_composed_debt_rolling_n4096: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 605 filtered out; finished in 21.98s; WALL=21.98 CPU=21.65 RSS=105336
  - test tests::cont1221_composed_debt_rolling_n4096 ... CONT1220_BLOCKER_EDIT composed=true mode=0 attempt=0 coordinates=1 bytes=413 work=88
  - CONT1220_BLOCKER_EDIT composed=true mode=0 attempt=1 coordinates=14 bytes=1255 work=112
  - CONT1220_BLOCKER_ROLLING composed=true mode=0 n=4096 mass=4715453174592516890625 attempts=3 ms=8793.638 PASS
  - CONT1220_BLOCKER_EDIT composed=true mode=1 attempt=0 coordinates=1 bytes=413 work=88
  - CONT1220_BLOCKER_EDIT composed=true mode=1 attempt=1 coordinates=14 bytes=1255 work=112
  - CONT1220_BLOCKER_ROLLING composed=true mode=1 n=4096 mass=4715453174592516890625 attempts=3 ms=5125.416 PASS
  - CONT1220_BLOCKER_EDIT composed=true mode=2 attempt=0 coordinates=1 bytes=413 work=88
  - CONT1220_BLOCKER_EDIT composed=true mode=2 attempt=1 coordinates=14 bytes=1255 work=112
  - CONT1220_BLOCKER_ROLLING composed=true mode=2 n=4096 mass=4715453174592516890625 attempts=3 ms=6362.557 PASS
- B cont1228_typed_crossing_tree_rolling_n4096: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 605 filtered out; finished in 44.63s; WALL=44.63 CPU=44.27 RSS=124600
  - test tests::cont1228_typed_crossing_tree_rolling_n4096 ... CONT1228_CONDITIONED_TREE_EDIT typed=true local=false mode=0 attempt=0 coordinates=29 bytes=2438 work=349
  - CONT1228_CONDITIONED_TREE_EDIT typed=true local=false mode=0 attempt=1 coordinates=54 bytes=4616 work=933
  - CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false mode=0 n=4096 mass=17167292415 groups=4 attempts=3 ms=17087.827 PASS
  - CONT1228_CONDITIONED_TREE_EDIT typed=true local=false mode=1 attempt=0 coordinates=29 bytes=2438 work=349
  - CONT1228_CONDITIONED_TREE_EDIT typed=true local=false mode=1 attempt=1 coordinates=54 bytes=4616 work=933
  - CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false mode=1 n=4096 mass=17167292415 groups=4 attempts=3 ms=11058.877 PASS
  - CONT1228_CONDITIONED_TREE_EDIT typed=true local=false mode=2 attempt=0 coordinates=29 bytes=2438 work=349
  - CONT1228_CONDITIONED_TREE_EDIT typed=true local=false mode=2 attempt=1 coordinates=54 bytes=4616 work=933
  - CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false mode=2 n=4096 mass=17167292415 groups=4 attempts=3 ms=13315.415 PASS
- B cont1229_rank_one_survivor_native: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 605 filtered out; finished in 32.67s; WALL=32.67 CPU=32.13 RSS=91912
  - test tests::cont1229_rank_one_survivor_native ... CONT1230_RANK_ONE direct=false mode=0 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
  - CONT1230_RANK_ONE direct=false mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
  - CONT1230_RANK_ONE direct=false mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
- B cont1229_typed_local: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 605 filtered out; finished in 43.72s; WALL=43.72 CPU=43.34 RSS=123392
  - test tests::cont1229_typed_local_tree_rolling_n4096 ... CONT1228_CONDITIONED_TREE_EDIT typed=true local=true mode=0 attempt=0 coordinates=29 bytes=2438 work=306
  - CONT1228_CONDITIONED_TREE_EDIT typed=true local=true mode=0 attempt=1 coordinates=38 bytes=3384 work=754
  - CONT1228_CONDITIONED_TREE_ROLLING typed=true local=true mode=0 n=4096 mass=8589934592 groups=2 attempts=3 ms=16927.769 PASS
  - CONT1228_CONDITIONED_TREE_EDIT typed=true local=true mode=1 attempt=0 coordinates=29 bytes=2438 work=306
  - CONT1228_CONDITIONED_TREE_EDIT typed=true local=true mode=1 attempt=1 coordinates=38 bytes=3384 work=754
  - CONT1228_CONDITIONED_TREE_ROLLING typed=true local=true mode=1 n=4096 mass=8589934592 groups=2 attempts=3 ms=10455.739 PASS
  - CONT1228_CONDITIONED_TREE_EDIT typed=true local=true mode=2 attempt=0 coordinates=29 bytes=2438 work=306
  - CONT1228_CONDITIONED_TREE_EDIT typed=true local=true mode=2 attempt=1 coordinates=38 bytes=3384 work=754
  - CONT1228_CONDITIONED_TREE_ROLLING typed=true local=true mode=2 n=4096 mass=8589934592 groups=2 attempts=3 ms=13067.910 PASS
- B cont1230_rank_one_survivor_query: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 605 filtered out; finished in 31.92s; WALL=31.96 CPU=31.46 RSS=92620
  - test tests::cont1230_rank_one_survivor_query ... CONT1230_RANK_ONE direct=true mode=0 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
  - CONT1230_RANK_ONE direct=true mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
  - CONT1230_RANK_ONE direct=true mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS

Full kernel-plan --tests check of canonical production candidate; scoped executable test registration restored byte-for-byte, as checked against manifest. Nonselected integration tests not claimed. A diagnostic instrumentation excluded.

## Changed source files

- `crates/kernel-plan/src/test_parts/rank_difference1136.rs`
- `crates/kernel-query/src/conditioned_projection1218.rs`
- `crates/kernel-query/src/differential_program/ordered_occurrence1105.rs`
- `crates/kernel-query/src/differential_program/tree_group1216.rs`
- `crates/kernel-query/src/parts/relational_tests.rs`
- `crates/kernel-query/src/rel_eval.rs`
- `crates/kernel-query/src/rel_eval_group1216.rs`
