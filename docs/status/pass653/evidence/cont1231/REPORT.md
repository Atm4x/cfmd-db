# CONT1231 — compound exact FIFO Rank and shared Query roots

Canonical input CONT1230 B; output E (D production; E only adds a test if promoted). First observed UTC 2026-12-01T22:17:46+00:00, evidence cutoff 2026-12-01T22:37:33.091485+00:00, elapsed 0:19:47.091485. Packaging excluded. All 5238 input SHA256 entries checked before editing. Rust 1.100.0 offline locked check -j2 test -j1 under 4 GiB; CARGO_PROFILE_TEST_DEBUG=0, CARGO_PROFILE_TEST_CODEGEN_UNITS=256, CARGO_INCREMENTAL=0. PASS653 6/7; ZDM 14/17; I strict 2/10; H scoped 5/10. No broad gate promotion.

## Compound exact rank

The existing coefficient graph now handles a full-row Bag Union or Difference as the left rank operand of Difference, with nested combinations and finite ordinary leaf branches. For each canonical row key, ordered occurrences of Union(A,B) concatenate the respective ordered streams, with distinct Branch identities. Thus rank r < mass(A) descends into A; otherwise descend into B at r-mass(A). For Difference(A,B), with exact masses a and b, the stream is the suffix of A of length max(a-b,0); select rank r by selecting A at b+r (only if r<max(a-b,0)). Induction over the compound graph gives the exact raw row, rank order and derivation identity. Leaf projected Rank uses existing exact conditioned prefix census. No full product or compound left stream is constructed. State only owns the existing coefficient trees, finite branches and output occurrences. Propagation includes keys whose rank witnesses change with unchanged mass, not just coefficients. The independently rebuilt cold evaluator contracts each leaf from source rows, splits incoming FIFO debt d across union branches as d and max(d-a,0), and adds b across an inner difference. Final output is checked against an independent explicit finite oracle, including signed changes and old pinned graphs. Raw order and branch/pair derivation identities are retained; equal coefficient owners are commoned only when the consumer needs mass, never when the consumer requires distinct occurrence identities.

Candidate A new 1920 oracle comparisons passed but existing CONT1221 owner-count test failed (regression: coefficient-only tree demands were retained as Rank). C restores recursive rank-to-debt demotion, allowing later mass-only references to an earlier identical Rank owner and eliminating unused private paths. Both original owner-count oracle and new owner-count assertions pass. D production adds root-level sharing and aggregate work accounting. Final D full kernel-query tests pass 398 unit + 4 integration, 21 previously ignored. Full workspace not tested.

## Shared root and aggregate admission cut

Initial ordered Query graphs with exactly equal source AST and the same transport/source context reuse the same compiled program and immutable persistent roots. Every target still validates its own physical row image, B1 coordinates, and placement. During staged preview reuse is allowed only with matching dependency set and exact shared compilation/program/state/placement roots and frontier; otherwise advance independently. A later mass-only read of an earlier rank owner inside one expression similarly preserves the separate rank branch identities. Cold replay remains independent; no second durable physical owner, no new disk format or SQL route. The new compound rolling fixture uses adjacent exact products 60571013235989232964 and 60571013235989232963, 8341 physical rows and two distinct identical-AST target relations. Each profile logs roots=2 unique_initial=1 initial_work=51414, tests both outputs at each staged attempt (1→0→1), pinned native observation, checkpoint, compaction, cold reopen.

One existing 1,048,576 bootstrap work ledger now spans all ordered query roots of a migration candidate, and one 65,536 ledger covers uncached residual replay across roots; source capture checks remaining row allowance before allocating capture vectors, and materialized output copying is charged. Shared staged graph delta copies are charged separately. No raised caps. These are charged-work units, NOT a global heap byte reservation. The graph AST compilation, recursive payload clone/key allocations, ExactNatural limbs and temporary restricted message allocations are not universally byte-metered. Exact Rank census can rescan affected classes and Building static estimates remain conservative (may revoke). Nonidentical AST cross-root sharing, general left Anti/Project and remaining original typed/hidden-key composition are not established. Do not equate exact scoped sharing or aggregate charged work with complete #14. #16 integrated and #17 bounded pause/progress remain open. No #15 expansion.

## Aggregate negative fixture

E test-only adds a Directory rejection with 33 distinct compound roots plus one identical alias; unchanged source and cold revision checked after the candidate rejects. Public API maps budget and unsupported-order failures to the same SchemaAwareTransitionUnavailable, so this test establishes fail-closed public behavior but does not independently isolate the precise internal budget error. The common ledger implementation and positive per-root fixture support the budget interpretation; retain this limitation. Production is byte-identical to D; full kernel-plan type-check passed both D and E; physical positive suite is D, E scoped build and negative test results below. No broader negative matrix claim. If a stricter negative acceptance is needed, assert internal OccurrenceWorkBudgetExceeded1105 at the physical issuer; do not broaden the public error or weaken the guard.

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
- [x] Scoped full-row Bag compound-left Rank, including Union/Difference nesting, exact FIFO survivor selection and signed/cold parity; same coefficient graph, 1920 finite/signed oracle comparisons, huge compound 1→0→1 with two target relations, three profiles (CONT1231).
- [x] Scoped sharing: mass-only consumer of an earlier structurally equal Rank owner, identical target Query AST roots share compilation and persistent graph states; both physical identities and placement separately validated. Actual 2 roots / 1 initial graph owner, 51,414 charged work in each profile (CONT1231).
- [x] Scoped aggregate bootstrap and uncached residual work ledgers across ordered Query roots; original 1,048,576 / 65,536 caps unchanged. Staged preview already shares its work ledger. Directory many-root fail-closed public rejection passed; internal error code not isolated (CONT1231).
- [ ] Remaining general structural/shared/compound forest: nonidentical target roots sharing subexpressions, compound left Anti/Project and required typed crossings/hidden-key shapes outside the tested tree/debt grammar; use actual original acceptance failures rather than optional new Rank specializations. No repeated huge intermediate expansion.
- [ ] Aggregate scratch incl Global, variable-size payloads, exact-natural limbs and actual affected-work admission for the above. Existing work units not a byte ceiling; conservative Building admission may revoke. No cap raise.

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
#14 remaining actual nonidentical shared/compound forest, required typed/Anti/Project boundaries and aggregate scratch/affected-work admission, then #16 integrated crash, then #17 bounded writer pause/progress. Do not continue #15 unless a real required scenario fails. I/H broader backlog preserved but not a parallel priority except when blocking these gates.

## Exact candidate-specific ledger

- A querycheck: exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 11.05s
- A query: exit 101 — Finished `test` profile [unoptimized] target(s) in 51.83s; test relational_tests::cont1221_composed_debt_oracle ... FAILED; test relational_tests::cont1231_compound_left_fifo_oracle ... ok; thread 'relational_tests::cont1221_composed_debt_oracle' (37882) panicked at crates/kernel-query/src/parts/relational_tests.rs:7820:92:; assertion `left == right` failed; test result: FAILED. 397 passed; 1 failed; 21 ignored; 0 measured; 0 filtered out; finished in 70.67s
- B check: exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 49.43s
- C query: exit 0 — Finished `test` profile [unoptimized] target(s) in 43.90s; test relational_tests::cont1231_compound_left_fifo_oracle ... ok; test result: ok. 398 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 72.51s; test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s; test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s; test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
- D check: exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 49.03s
- D query: exit 0 — Finished `test` profile [unoptimized] target(s) in 47.67s; test relational_tests::cont1231_compound_left_fifo_oracle ... ok; test result: ok. 398 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 74.61s; test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s; test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s; test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s; Elapsed (wall clock) time (h:mm:ss or m:ss): 2:03.01; Maximum resident set size (kbytes): 1112320; Exit status: 0
- D build: exit 0 — Finished `test` profile [unoptimized] target(s) in 2m 21s; Elapsed (wall clock) time (h:mm:ss or m:ss): 2:21.86; Maximum resident set size (kbytes): 3165560; Exit status: 0
- D cont1172_compound_rank_n4096: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 609 filtered out; finished in 18.27s; WALL=18.28 CPU=18.03 RSS=107084
  - test tests::cont1172_compound_rank_n4096 ... CONT1172_RANK_N4096 left_mass=8192 cancelled=4096 survivors=4096 groups=32 build_ms=771.347 commit_ms=3524.797 native_requested=19072144 PASS
- D cont1179_shared_rank_runtime_n4096: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 609 filtered out; finished in 9.78s; WALL=9.79 CPU=9.57 RSS=110124
  - CONT1179_SHARED_RANK_N4096 input_mass=68719476736 projected_classes=4096 intersection=16 selected=68585259008->68585324544 build_ms=971.896 commit_ms=1266.671 native_requested=25346488 before=(35781, 68585259008, 1442968, 68585259008) after=(71561, 68585324544, 1443152, 68585324544) PASS
- D cont1185_order_predicate_migration_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 609 filtered out; finished in 89.48s; WALL=89.49 CPU=88.86 RSS=76456
  - CONT1231_QUERY_FOREST roots=3 unique_initial=3 initial_work=116 residual_work=0
  - CONT1231_QUERY_FOREST roots=3 unique_initial=0 initial_work=0 residual_work=0
  - CONT1231_QUERY_FOREST roots=3 unique_initial=0 initial_work=0 residual_work=0
  - CONT1178_TOP_K mode=0 extended_order=true roots=13 attempts=3 PASS
  - CONT1231_QUERY_FOREST roots=3 unique_initial=3 initial_work=116 residual_work=0
  - CONT1231_QUERY_FOREST roots=3 unique_initial=0 initial_work=0 residual_work=0
  - CONT1231_QUERY_FOREST roots=3 unique_initial=0 initial_work=0 residual_work=0
  - CONT1178_TOP_K mode=1 extended_order=true roots=13 attempts=3 PASS
  - CONT1231_QUERY_FOREST roots=3 unique_initial=3 initial_work=116 residual_work=0
  - CONT1231_QUERY_FOREST roots=3 unique_initial=0 initial_work=0 residual_work=0
  - CONT1231_QUERY_FOREST roots=3 unique_initial=0 initial_work=0 residual_work=0
  - CONT1178_TOP_K mode=2 extended_order=true roots=13 attempts=3 PASS
- D cont1187_zero_column_composed_migration: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 609 filtered out; finished in 2.47s; WALL=2.47 CPU=2.36 RSS=71344
  - test tests::cont1187_zero_column_composed_migration ... CONT1231_QUERY_FOREST roots=1 unique_initial=1 initial_work=52 residual_work=0
  - CONT1231_QUERY_FOREST roots=1 unique_initial=0 initial_work=0 residual_work=0
  - CONT1231_QUERY_FOREST roots=1 unique_initial=0 initial_work=0 residual_work=0
  - CONT1187_ZERO_COLUMN mode=0 roots=13 attempts=3 PASS
  - CONT1231_QUERY_FOREST roots=1 unique_initial=1 initial_work=52 residual_work=0
  - CONT1231_QUERY_FOREST roots=1 unique_initial=0 initial_work=0 residual_work=0
  - CONT1231_QUERY_FOREST roots=1 unique_initial=0 initial_work=0 residual_work=0
  - CONT1187_ZERO_COLUMN mode=1 roots=13 attempts=3 PASS
  - CONT1231_QUERY_FOREST roots=1 unique_initial=1 initial_work=52 residual_work=0
  - CONT1231_QUERY_FOREST roots=1 unique_initial=0 initial_work=0 residual_work=0
  - CONT1231_QUERY_FOREST roots=1 unique_initial=0 initial_work=0 residual_work=0
  - CONT1187_ZERO_COLUMN mode=2 roots=13 attempts=3 PASS
- D cont1220_blocker_tree: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 608 filtered out; finished in 21.07s; WALL=21.07 CPU=20.89 RSS=106188
  - test tests::cont1220_blocker_tree_rolling_n4096 ... CONT1231_QUERY_FOREST roots=2 unique_initial=2 initial_work=229747 residual_work=0
  - CONT1231_QUERY_FOREST roots=2 unique_initial=0 initial_work=0 residual_work=0
  - CONT1231_QUERY_FOREST roots=2 unique_initial=0 initial_work=0 residual_work=0
  - CONT1220_BLOCKER_ROLLING composed=false mode=0 n=4096 mass=4715453174592516890625 attempts=3 ms=8385.503 PASS
  - CONT1231_QUERY_FOREST roots=2 unique_initial=2 initial_work=229747 residual_work=0
  - CONT1231_QUERY_FOREST roots=2 unique_initial=0 initial_work=0 residual_work=0
  - CONT1231_QUERY_FOREST roots=2 unique_initial=0 initial_work=0 residual_work=0
  - CONT1220_BLOCKER_ROLLING composed=false mode=1 n=4096 mass=4715453174592516890625 attempts=3 ms=4839.448 PASS
  - CONT1231_QUERY_FOREST roots=2 unique_initial=2 initial_work=229747 residual_work=0
  - CONT1231_QUERY_FOREST roots=2 unique_initial=0 initial_work=0 residual_work=0
  - CONT1231_QUERY_FOREST roots=2 unique_initial=0 initial_work=0 residual_work=0
  - CONT1220_BLOCKER_ROLLING composed=false mode=2 n=4096 mass=4715453174592516890625 attempts=3 ms=6208.566 PASS
- D cont1221_composed_debt_rolling_n4096: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 608 filtered out; finished in 22.18s; WALL=22.18 CPU=21.86 RSS=106896
  - test tests::cont1221_composed_debt_rolling_n4096 ... CONT1231_QUERY_FOREST roots=2 unique_initial=2 initial_work=229780 residual_work=0
  - CONT1231_QUERY_FOREST roots=2 unique_initial=0 initial_work=0 residual_work=0
  - CONT1231_QUERY_FOREST roots=2 unique_initial=0 initial_work=0 residual_work=0
  - CONT1220_BLOCKER_ROLLING composed=true mode=0 n=4096 mass=4715453174592516890625 attempts=3 ms=8860.363 PASS
  - CONT1231_QUERY_FOREST roots=2 unique_initial=2 initial_work=229780 residual_work=0
  - CONT1231_QUERY_FOREST roots=2 unique_initial=0 initial_work=0 residual_work=0
  - CONT1231_QUERY_FOREST roots=2 unique_initial=0 initial_work=0 residual_work=0
  - CONT1220_BLOCKER_ROLLING composed=true mode=1 n=4096 mass=4715453174592516890625 attempts=3 ms=4989.616 PASS
  - CONT1231_QUERY_FOREST roots=2 unique_initial=2 initial_work=229780 residual_work=0
  - CONT1231_QUERY_FOREST roots=2 unique_initial=0 initial_work=0 residual_work=0
  - CONT1231_QUERY_FOREST roots=2 unique_initial=0 initial_work=0 residual_work=0
  - CONT1220_BLOCKER_ROLLING composed=true mode=2 n=4096 mass=4715453174592516890625 attempts=3 ms=6630.597 PASS
- D cont1228_typed_crossing_tree_rolling_n4096: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 608 filtered out; finished in 48.21s; WALL=48.22 CPU=47.77 RSS=124024
  - test tests::cont1228_typed_crossing_tree_rolling_n4096 ... CONT1231_QUERY_FOREST roots=5 unique_initial=5 initial_work=438847 residual_work=0
  - CONT1231_QUERY_FOREST roots=5 unique_initial=0 initial_work=0 residual_work=0
  - CONT1231_QUERY_FOREST roots=5 unique_initial=0 initial_work=0 residual_work=0
  - CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false mode=0 n=4096 mass=17167292415 groups=4 attempts=3 ms=17556.025 PASS
  - CONT1231_QUERY_FOREST roots=5 unique_initial=5 initial_work=438847 residual_work=0
  - CONT1231_QUERY_FOREST roots=5 unique_initial=0 initial_work=0 residual_work=0
  - CONT1231_QUERY_FOREST roots=5 unique_initial=0 initial_work=0 residual_work=0
  - CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false mode=1 n=4096 mass=17167292415 groups=4 attempts=3 ms=12423.311 PASS
  - CONT1231_QUERY_FOREST roots=5 unique_initial=5 initial_work=438847 residual_work=0
  - CONT1231_QUERY_FOREST roots=5 unique_initial=0 initial_work=0 residual_work=0
  - CONT1231_QUERY_FOREST roots=5 unique_initial=0 initial_work=0 residual_work=0
  - CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false mode=2 n=4096 mass=17167292415 groups=4 attempts=3 ms=14941.505 PASS
- D cont1229_rank_one_survivor_native: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 608 filtered out; finished in 31.91s; WALL=31.91 CPU=31.55 RSS=92716
  - test tests::cont1229_rank_one_survivor_native ... CONT1231_QUERY_FOREST roots=0 unique_initial=0 initial_work=0 residual_work=0
  - CONT1231_QUERY_FOREST roots=0 unique_initial=0 initial_work=0 residual_work=0
  - CONT1231_QUERY_FOREST roots=0 unique_initial=0 initial_work=0 residual_work=0
  - CONT1230_RANK_ONE direct=false compound=false mode=0 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
  - CONT1231_QUERY_FOREST roots=0 unique_initial=0 initial_work=0 residual_work=0
  - CONT1231_QUERY_FOREST roots=0 unique_initial=0 initial_work=0 residual_work=0
  - CONT1231_QUERY_FOREST roots=0 unique_initial=0 initial_work=0 residual_work=0
  - CONT1230_RANK_ONE direct=false compound=false mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
  - CONT1231_QUERY_FOREST roots=0 unique_initial=0 initial_work=0 residual_work=0
  - CONT1231_QUERY_FOREST roots=0 unique_initial=0 initial_work=0 residual_work=0
  - CONT1231_QUERY_FOREST roots=0 unique_initial=0 initial_work=0 residual_work=0
  - CONT1230_RANK_ONE direct=false compound=false mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
- D cont1229_typed_local: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 608 filtered out; finished in 43.92s; WALL=43.93 CPU=43.61 RSS=125784
  - test tests::cont1229_typed_local_tree_rolling_n4096 ... CONT1231_QUERY_FOREST roots=5 unique_initial=5 initial_work=420309 residual_work=0
  - CONT1231_QUERY_FOREST roots=5 unique_initial=0 initial_work=0 residual_work=0
  - CONT1231_QUERY_FOREST roots=5 unique_initial=0 initial_work=0 residual_work=0
  - CONT1228_CONDITIONED_TREE_ROLLING typed=true local=true mode=0 n=4096 mass=8589934592 groups=2 attempts=3 ms=17139.484 PASS
  - CONT1231_QUERY_FOREST roots=5 unique_initial=5 initial_work=420309 residual_work=0
  - CONT1231_QUERY_FOREST roots=5 unique_initial=0 initial_work=0 residual_work=0
  - CONT1231_QUERY_FOREST roots=5 unique_initial=0 initial_work=0 residual_work=0
  - CONT1228_CONDITIONED_TREE_ROLLING typed=true local=true mode=1 n=4096 mass=8589934592 groups=2 attempts=3 ms=10785.724 PASS
  - CONT1231_QUERY_FOREST roots=5 unique_initial=5 initial_work=420309 residual_work=0
  - CONT1231_QUERY_FOREST roots=5 unique_initial=0 initial_work=0 residual_work=0
  - CONT1231_QUERY_FOREST roots=5 unique_initial=0 initial_work=0 residual_work=0
  - CONT1228_CONDITIONED_TREE_ROLLING typed=true local=true mode=2 n=4096 mass=8589934592 groups=2 attempts=3 ms=12761.884 PASS
- D cont1230_rank_one_survivor_query: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 608 filtered out; finished in 33.56s; WALL=33.57 CPU=33.09 RSS=94140
  - test tests::cont1230_rank_one_survivor_query ... CONT1231_QUERY_FOREST roots=1 unique_initial=1 initial_work=51401 residual_work=0
  - CONT1231_QUERY_FOREST roots=1 unique_initial=0 initial_work=0 residual_work=0
  - CONT1231_QUERY_FOREST roots=1 unique_initial=0 initial_work=0 residual_work=0
  - CONT1230_RANK_ONE direct=true compound=false mode=0 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
  - CONT1231_QUERY_FOREST roots=1 unique_initial=1 initial_work=51401 residual_work=0
  - CONT1231_QUERY_FOREST roots=1 unique_initial=0 initial_work=0 residual_work=0
  - CONT1231_QUERY_FOREST roots=1 unique_initial=0 initial_work=0 residual_work=0
  - CONT1230_RANK_ONE direct=true compound=false mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
  - CONT1231_QUERY_FOREST roots=1 unique_initial=1 initial_work=51401 residual_work=0
  - CONT1231_QUERY_FOREST roots=1 unique_initial=0 initial_work=0 residual_work=0
  - CONT1231_QUERY_FOREST roots=1 unique_initial=0 initial_work=0 residual_work=0
  - CONT1230_RANK_ONE direct=true compound=false mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
- D cont1231_compound_rank_one_survivor_query: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 608 filtered out; finished in 36.22s; WALL=36.22 CPU=35.66 RSS=93440
  - test tests::cont1231_compound_rank_one_survivor_query ... CONT1231_QUERY_FOREST roots=2 unique_initial=1 initial_work=51414 residual_work=0
  - CONT1231_QUERY_FOREST roots=2 unique_initial=0 initial_work=0 residual_work=0
  - CONT1231_QUERY_FOREST roots=2 unique_initial=0 initial_work=0 residual_work=0
  - CONT1230_RANK_ONE direct=true compound=true mode=0 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
  - CONT1231_QUERY_FOREST roots=2 unique_initial=1 initial_work=51414 residual_work=0
  - CONT1231_QUERY_FOREST roots=2 unique_initial=0 initial_work=0 residual_work=0
  - CONT1231_QUERY_FOREST roots=2 unique_initial=0 initial_work=0 residual_work=0
  - CONT1230_RANK_ONE direct=true compound=true mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
  - CONT1231_QUERY_FOREST roots=2 unique_initial=1 initial_work=51414 residual_work=0
  - CONT1231_QUERY_FOREST roots=2 unique_initial=0 initial_work=0 residual_work=0
  - CONT1231_QUERY_FOREST roots=2 unique_initial=0 initial_work=0 residual_work=0
  - CONT1230_RANK_ONE direct=true compound=true mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
- E check: exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 36.40s; Elapsed (wall clock) time (h:mm:ss or m:ss): 0:36.46; Maximum resident set size (kbytes): 2252240; Exit status: 0
- E build: exit 0 — Finished `test` profile [unoptimized] target(s) in 1m 22s; Elapsed (wall clock) time (h:mm:ss or m:ss): 1:22.83; Maximum resident set size (kbytes): 3150224; Exit status: 0
- E aggregate: exit 0 — CONT1231_AGGREGATE_FOREST distinct_roots=33 duplicate_roots=1 aggregate_rejected=true source_unchanged=true cold=true PASS; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 609 filtered out; finished in 4.91s; WALL=4.91 CPU=4.73 RSS=183996

Full kernel-plan --tests check of canonical production candidate D and final E; scoped executable test registration restored byte-for-byte, as checked against manifest. Nonselected integration tests not claimed. A failed candidate and E-only experiment if not promoted excluded.

## Changed source files

- `crates/kernel-plan/src/direct_relation_root.rs`
- `crates/kernel-plan/src/test_parts/rank_difference1136.rs`
- `crates/kernel-query/src/differential_program/ordered_occurrence1105.rs`
- `crates/kernel-query/src/differential_program/tree_group1216.rs`
- `crates/kernel-query/src/parts/relational_tests.rs`
- `crates/kernel-query/src/rel_eval_group1216.rs`
