# CONT1235 — bounded exact Rank merge workspace

Canonical input CONT1234 B; output B. First observed UTC 2026-12-02T00:05:16+00:00; evidence cutoff 2026-12-02T00:27:03.018867+00:00; elapsed 0:21:47.018867. Packaging excluded. Result delivery was interrupted; packaging resumed at 2026-12-02T00:38:57.565662+00:00 without rerunning tests. All 5246 input SHA256 entries checked before editing. Rust 1.100.0 offline locked check -j2 test -j1 under 4 GiB; CARGO_PROFILE_TEST_DEBUG=0, CARGO_PROFILE_TEST_CODEGEN_UNITS=256, CARGO_INCREMENTAL=0. PASS653 6/7; ZDM 14/17; I strict 2/10; H scoped 5/10. No broad gate promotion.

## Actual cut

A replaces repeatedly allocated cuts and copied natural masses in hidden-preimage FIFO merge. For k streams and maximum coefficient bit length b, L=max(1,ceil((b+ceil(log2(k)))/64)) limbs. Each range boundary and every merge-local intermediate is bounded by the total mass. Layout reservation k*sizeof(RankRange1235)+(3*k+10)*8*L, with checked size arithmetic and fallible exact reservation. NativeAllocation range descriptors and Global exact-natural limbs are included in requested layout. The endpoint path does not allocate range vectors. Existing recursive callback and result owners are excluded: this is a scoped requested-byte bound, not a hard aggregate byte cap, allocator-overhead measurement, or maximum actual RSS. Borrowed hot preimage keys/masses avoid copying all coefficients, two descriptor vectors checked separately. Nested with_rank_scratch1235 tracks live/peak/requested reservations in existing work owner, restores live on Result, preserves original cardinality ceiling and separate payload metrics. Group key generation no longer materializes a projected Global Row before canonicalization. Cold selection retains independent recomputation. ExactNatural clone_from retains Vec backing and fallibly reserves limbs. No change to prior wire/physical guards, no SQL or fallback, no new permanent owner.

B additionally replaces tree_rank_mass1230 full role clone and witness-producing temporary tree messages with fixed-output mass-only conditioned messages. Existing exact equality crossing constraints are merged, child frontiers released after use, counts derived from pinned class members; no materialized witness/order required for mass. Group canonical-key and arithmetic allocations inside these probes remain unbounded by the new scoped workspace reservation. B also removes an extra limb clone in multiplication and avoids redundant from_u128 construction. B test builds use opt-in allocation-probe for physical diagnostics only; Global phase counters are measurements, not hard ceilings, and lifetime peak is not phase-local.

**Canonical decision:** B accepted after candidate-specific full Query/exact, kernel-plan type-check, physical Compound Project and original payload/lease regressions.

## Changed source files
- `crates/kernel-exact/src/lib.rs`
- `crates/kernel-plan/src/direct_relation_root.rs`
- `crates/kernel-query/src/conditioned_projection1218.rs`
- `crates/kernel-query/src/differential_program/ordered_occurrence1105.rs`
- `crates/kernel-query/src/differential_program/tree_group1216.rs`
- `crates/kernel-query/src/parts/relational_tests.rs`
- `crates/kernel-query/src/rel_eval_group1216.rs`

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
- [x] Scoped compound AntiJoin in factored left/right Bag Difference, exact matching full-row canonical class anti-key, FIFO rank/identity and independent cold replay. 1920 finite/signed oracle comparisons; three-profile 1→0→1 rolling over adjacent masses above 2^64 (CONT1232).
- [x] Scoped nonidentical target root shared subexpressions: same local NodeId/lowered op, exact predecessor Arc and child transition identity within one source edit/context; physical outputs and placements remain separate. Bootstrap and hot graph memo, exact finite signed/placement oracle and three-profile rolling fixture (CONT1232 B).
- [x] Scoped compound Bag Project, including hidden-key projection over Union/Difference/Anti and nested zero-column projection, exact FIFO merge of disjoint ordered class streams with exact-natural rank probes. 1920 finite/signed comparisons, large rank oracle through 2^72, actual 8341-row adjacent-mass two-target 1→0→1 migration and all three cold/compaction profiles (CONT1233 A).
- [ ] Remaining required typed/structural/shared forest outside tested grammar: only reproduce an actual original acceptance failure before expanding. Shifted NodeId shared derivation spaces are not certified; do not make optional commoning or arbitrary AST variants a new gate. Existing live-ref/recursive type and general huge-intermediate requirements remain scoped.
- [x] Scoped aggregate logical Building bound for forest memo dependencies, candidate comparisons, exports and output placement; shared Arc transition/debt buffers instead of duplicate vector backing; separately measured input/output payload units (CONT1234 B). Full prior logical oracle retained and augmented with 1960 shared forest transitions. Payload is a measured structural metric, NOT heap bytes and NOT consumed from cardinality credit.
- [x] Scoped exact hidden-preimage merge workspace: checked layout from class count and coefficient bit length, reused range/binary-search buffers, borrowed hot mass/preimage descriptors; includes Global limb reservation and Native descriptors, nested live/peak/requested ledger. Tested five streams at 2^1024 and original adjacent huge masses physical regression (CONT1235). Reservation excludes recursive callback scratch, return objects, existing input rank, allocator overhead and resident owners; not an overall heap cap.
- [x] Scoped hot Rank mass probe uses only temporary exact coefficient messages with fixed output coordinates and original crossing checks; no full role clone or first-witness/Raw/Order construction. Retires consumed child frontiers. CONT1235 B; exact arithmetic and cold path remain independently checked.
- [ ] Aggregate scratch incl Global, variable-size payloads, exact-natural arithmetic and actual affected-work admission. Remaining: rank probe temporary maps/limb products/canonical keys, cold replay scratch, forest-wide live/peak accounting including Global and canonical key comparison work, source-aware ceiling before allocation, explicit Building/Staged bound for unchanged resident inputs and fanout. CONT1234 A combined cardinality/payload cap is rejected by original 31×300 KiB physical bootstrap; do not reapply. Use existing byte/physical ceiling contracts and source-sized pinned initial owner, distinct metrics, no global allocator abort-based budget, no cap raise. Scoped rank layout and allocator-probe measurements do NOT prove whole-query scratch bound or writer pause. Stop optional rank refinements: solve remaining aggregate contract in existing owners; pursue integrated #16 crash tests when independent. No new grammar unless original required acceptance fails.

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
#14 aggregate scratch/affected-work admission and only remaining actual original typed/compound acceptance failures, then #16 integrated crash, then #17 bounded writer pause/progress. Do not continue #15 unless a real required scenario fails. I/H broader backlog preserved but not a parallel priority except when blocking these gates.

## Actual candidate-specific test ledger
- A query: exit 0; Finished `test` profile [unoptimized] target(s) in 54.38s; test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s; test result: ok. 404 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 34.28s; test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s; test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s; test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s; test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s; Elapsed (wall clock) time (h:mm:ss or m:ss): 1:29.47; Maximum resident set size (kbytes): 1136180; Exit status: 0
- A check: exit 0; Finished `dev` profile [unoptimized + debuginfo] target(s) in 50.39s; Elapsed (wall clock) time (h:mm:ss or m:ss): 0:50.41; Maximum resident set size (kbytes): 2256624; Exit status: 0
- A build: exit 0; Finished `test` profile [unoptimized] target(s) in 2m 24s; Elapsed (wall clock) time (h:mm:ss or m:ss): 2:24.21; Maximum resident set size (kbytes): 3198856; Exit status: 0
- A `cont1107_nonlinear_multi_query_concurrent_writers`: exit 0
  - CONT1107_MULTI_QUERY,0,1,PASS
  - CONT1107_MULTI_QUERY,0,4,PASS
  - CONT1107_MULTI_QUERY,0,16,PASS
  - CONT1107_MULTI_QUERY,1,1,PASS
  - CONT1107_MULTI_QUERY,1,4,PASS
  - CONT1107_MULTI_QUERY,1,16,PASS
  - CONT1107_MULTI_QUERY,2,1,PASS
  - CONT1107_MULTI_QUERY,2,4,PASS
  - CONT1107_MULTI_QUERY,2,16,PASS
  - test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 627 filtered out; finished in 1.11s
- A `cont1111_text_query_bootstrap_and_exact_payload`: exit 0
  - CONT1111_TEXT_BOOTSTRAP,0,boot_bytes=13336,exact_bytes=25021,update_delete_bytes=19328,cold_compact,PASS
  - CONT1111_TEXT_BOOTSTRAP,1,boot_bytes=13336,exact_bytes=25021,update_delete_bytes=19328,cold_compact,PASS
  - CONT1111_TEXT_BOOTSTRAP,2,boot_bytes=13336,exact_bytes=25021,update_delete_bytes=19328,cold_compact,PASS
  - test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 627 filtered out; finished in 1.27s
- A `cont1112_typed_compound_query_lease_history`: exit 0
  - CONT1112_TYPED_COMPOUND mode=0 exact_bytes=13290 cold_historical=PASS
  - CONT1112_TYPED_COMPOUND mode=1 exact_bytes=13290 cold_historical=PASS
  - CONT1112_TYPED_COMPOUND mode=2 exact_bytes=13290 cold_historical=PASS
  - test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 627 filtered out; finished in 1.50s
- A `cont1114_physical_only_budget_parks`: exit 0
  - CONT1114_PHYSICAL_ONLY_PARK mode=0 chunk_bytes=9524874 exact=false staged PASS
  - CONT1114_PHYSICAL_ONLY_PARK mode=1 chunk_bytes=9524874 exact=true staged PASS
  - CONT1114_PHYSICAL_ONLY_PARK mode=2 chunk_bytes=9524874 exact=false staged PASS
  - test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 627 filtered out; finished in 54.59s
- A `cont1115_bootstrap_physical_budget_revokes`: exit 0
  - CONT1115_BOOTSTRAP_PHYSICAL mode=0 chunk_bytes=9524874 exact=false writer_completed_before_stage ns=131067088 PASS
  - CONT1115_BOOTSTRAP_PHYSICAL mode=0 cold_source_and_same_txid_restart PASS
  - CONT1115_BOOTSTRAP_PHYSICAL mode=1 chunk_bytes=9524874 exact=true writer_completed_before_stage ns=142687352 PASS
  - CONT1115_BOOTSTRAP_PHYSICAL mode=1 cold_source_and_same_txid_restart PASS
  - CONT1115_BOOTSTRAP_PHYSICAL mode=2 chunk_bytes=9524874 exact=false writer_completed_before_stage ns=169990193 PASS
  - CONT1115_BOOTSTRAP_PHYSICAL mode=2 cold_source_and_same_txid_restart PASS
  - test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 627 filtered out; finished in 55.73s
- A `cont1230_`: exit 0
  - CONT1230_RANK_ONE direct=true compound=false anti=false nonidentical=false projection=false mode=0 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
  - CONT1230_RANK_ONE direct=true compound=false anti=false nonidentical=false projection=false mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
  - CONT1230_RANK_ONE direct=true compound=false anti=false nonidentical=false projection=false mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
  - test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 627 filtered out; finished in 31.59s
- A `cont1231_`: exit 0
  - CONT1231_AGGREGATE_FOREST distinct_roots=65 duplicate_roots=1 aggregate_rejected=true source_unchanged=true cold=true PASS
  - CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=false mode=0 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
  - CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=false mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
  - CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=false mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
  - test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 626 filtered out; finished in 36.73s
- A `cont1232_`: exit 0
  - CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=false projection=false mode=0 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
  - CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=false projection=false mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
  - CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=false projection=false mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
  - CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=true projection=false mode=0 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
  - CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=true projection=false mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
  - CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=true projection=false mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
  - test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 626 filtered out; finished in 70.39s
- A `cont1233_`: exit 0
  - test tests::cont1233_compound_project_one_survivor_query ... CONT1231_QUERY_FOREST roots=2 unique_initial=1 initial_work=107420 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=432 initial_rank_scratch_requested=432 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0
  - CONT1232_FOREST_PREVIEW shared_nodes=0 work=15054 payload=0 rank_scratch_peak=432 rank_scratch_requested=432
  - CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=true mode=0 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
  - CONT1231_QUERY_FOREST roots=2 unique_initial=1 initial_work=107420 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=432 initial_rank_scratch_requested=432 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0
  - CONT1232_FOREST_PREVIEW shared_nodes=0 work=15054 payload=0 rank_scratch_peak=432 rank_scratch_requested=432
  - CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=true mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
  - CONT1231_QUERY_FOREST roots=2 unique_initial=1 initial_work=107420 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=432 initial_rank_scratch_requested=432 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0
  - CONT1232_FOREST_PREVIEW shared_nodes=0 work=15054 payload=0 rank_scratch_peak=432 rank_scratch_requested=432
  - CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=true mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
  - test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 627 filtered out; finished in 35.92s
- A `cont1234_payload_lease_history`: exit 0
  - CONT1234_PAYLOAD_LEASE mode=0 exact_bytes=51306 cold_historical=PASS
  - CONT1234_PAYLOAD_LEASE mode=1 exact_bytes=51306 cold_historical=PASS
  - CONT1234_PAYLOAD_LEASE mode=2 exact_bytes=51306 cold_historical=PASS
  - test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 627 filtered out; finished in 2.52s
- B query: exit 0; Finished `test` profile [unoptimized] target(s) in 57.84s; test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s; test result: ok. 404 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 40.62s; test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s; test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s; test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s; test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s; Elapsed (wall clock) time (h:mm:ss or m:ss): 1:39.17; Maximum resident set size (kbytes): 1138940; Exit status: 0
- B check: exit 0; Finished `dev` profile [unoptimized + debuginfo] target(s) in 56.09s; Elapsed (wall clock) time (h:mm:ss or m:ss): 0:56.11; Maximum resident set size (kbytes): 2256904; Exit status: 0
- B build: exit 0; Finished `test` profile [unoptimized] target(s) in 2m 27s; Elapsed (wall clock) time (h:mm:ss or m:ss): 2:27.41; Maximum resident set size (kbytes): 3203252; Exit status: 0
- B `cont1107_nonlinear_multi_query_concurrent_writers`: exit 0
  - CONT1107_MULTI_QUERY,0,1,PASS
  - CONT1107_MULTI_QUERY,0,4,PASS
  - CONT1107_MULTI_QUERY,0,16,PASS
  - CONT1107_MULTI_QUERY,1,1,PASS
  - CONT1107_MULTI_QUERY,1,4,PASS
  - CONT1107_MULTI_QUERY,1,16,PASS
  - CONT1107_MULTI_QUERY,2,1,PASS
  - CONT1107_MULTI_QUERY,2,4,PASS
  - CONT1107_MULTI_QUERY,2,16,PASS
  - test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 627 filtered out; finished in 1.15s
- B `cont1111_text_query_bootstrap_and_exact_payload`: exit 0
  - CONT1111_TEXT_BOOTSTRAP,0,boot_bytes=13336,exact_bytes=25021,update_delete_bytes=19328,cold_compact,PASS
  - CONT1111_TEXT_BOOTSTRAP,1,boot_bytes=13336,exact_bytes=25021,update_delete_bytes=19328,cold_compact,PASS
  - CONT1111_TEXT_BOOTSTRAP,2,boot_bytes=13336,exact_bytes=25021,update_delete_bytes=19328,cold_compact,PASS
  - test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 627 filtered out; finished in 1.44s
- B `cont1112_typed_compound_query_lease_history`: exit 0
  - CONT1112_TYPED_COMPOUND mode=0 exact_bytes=13290 cold_historical=PASS
  - CONT1112_TYPED_COMPOUND mode=1 exact_bytes=13290 cold_historical=PASS
  - CONT1112_TYPED_COMPOUND mode=2 exact_bytes=13290 cold_historical=PASS
  - test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 627 filtered out; finished in 0.77s
- B `cont1114_physical_only_budget_parks`: exit 0
  - CONT1114_PHYSICAL_ONLY_PARK mode=0 chunk_bytes=9524874 exact=false staged PASS
  - CONT1114_PHYSICAL_ONLY_PARK mode=1 chunk_bytes=9524874 exact=true staged PASS
  - CONT1114_PHYSICAL_ONLY_PARK mode=2 chunk_bytes=9524874 exact=false staged PASS
  - test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 627 filtered out; finished in 53.07s
- B `cont1115_bootstrap_physical_budget_revokes`: exit 0
  - CONT1115_BOOTSTRAP_PHYSICAL mode=0 chunk_bytes=9524874 exact=false writer_completed_before_stage ns=148640944 PASS
  - CONT1115_BOOTSTRAP_PHYSICAL mode=0 cold_source_and_same_txid_restart PASS
  - CONT1115_BOOTSTRAP_PHYSICAL mode=1 chunk_bytes=9524874 exact=true writer_completed_before_stage ns=155982763 PASS
  - CONT1115_BOOTSTRAP_PHYSICAL mode=1 cold_source_and_same_txid_restart PASS
  - CONT1115_BOOTSTRAP_PHYSICAL mode=2 chunk_bytes=9524874 exact=false writer_completed_before_stage ns=127419314 PASS
  - CONT1115_BOOTSTRAP_PHYSICAL mode=2 cold_source_and_same_txid_restart PASS
  - test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 627 filtered out; finished in 50.00s
- B `cont1230_`: exit 0
  - CONT1230_RANK_ONE direct=true compound=false anti=false nonidentical=false projection=false mode=0 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
  - CONT1230_RANK_ONE direct=true compound=false anti=false nonidentical=false projection=false mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
  - CONT1230_RANK_ONE direct=true compound=false anti=false nonidentical=false projection=false mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
  - test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 627 filtered out; finished in 32.11s
- B `cont1231_`: exit 0
  - CONT1231_AGGREGATE_FOREST distinct_roots=65 duplicate_roots=1 aggregate_rejected=true source_unchanged=true cold=true PASS
  - CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=false mode=0 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
  - CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=false mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
  - CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=false mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
  - test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 626 filtered out; finished in 38.42s
- B `cont1232_`: exit 0
  - CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=false projection=false mode=0 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
  - CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=false projection=false mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
  - CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=false projection=false mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
  - CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=true projection=false mode=0 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
  - CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=true projection=false mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
  - CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=true projection=false mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
  - test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 626 filtered out; finished in 67.69s
- B `cont1233_`: exit 0
  - CONT1231_QUERY_FOREST roots=2 unique_initial=1 initial_work=107420 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=432 initial_rank_scratch_requested=432 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0
  - CONT1037_PHASE phase=migration1107_graph_preflight alloc=318 grow=14 shrink=0 free=204 bytes=43689 live_before=14688779 live_after=14702555 failures=0 elapsed_ns=3326428 peak=15193489
  - CONT1232_FOREST_PREVIEW shared_nodes=0 work=15054 payload=0 rank_scratch_peak=432 rank_scratch_requested=432
  - CONT1037_PHASE phase=migration1107_graph_preflight alloc=15915 grow=17 shrink=0 free=15775 bytes=715665 live_before=15421479 live_after=15437047 failures=0 elapsed_ns=6861012 peak=15465185
  - CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=true mode=0 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
  - CONT1231_QUERY_FOREST roots=2 unique_initial=1 initial_work=107420 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=432 initial_rank_scratch_requested=432 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0
  - CONT1037_PHASE phase=migration1107_graph_preflight alloc=318 grow=14 shrink=0 free=204 bytes=43689 live_before=14316893 live_after=14330669 failures=0 elapsed_ns=882514 peak=23566443
  - CONT1232_FOREST_PREVIEW shared_nodes=0 work=15054 payload=0 rank_scratch_peak=432 rank_scratch_requested=432
  - CONT1037_PHASE phase=migration1107_graph_preflight alloc=15915 grow=17 shrink=0 free=15775 bytes=715665 live_before=15049481 live_after=15065049 failures=0 elapsed_ns=6414878 peak=23566443
  - CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=true mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
  - CONT1231_QUERY_FOREST roots=2 unique_initial=1 initial_work=107420 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=432 initial_rank_scratch_requested=432 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0
  - CONT1037_PHASE phase=migration1107_graph_preflight alloc=318 grow=14 shrink=0 free=204 bytes=43689 live_before=14317085 live_after=14330861 failures=0 elapsed_ns=830085 peak=23566443
  - CONT1232_FOREST_PREVIEW shared_nodes=0 work=15054 payload=0 rank_scratch_peak=432 rank_scratch_requested=432
  - CONT1037_PHASE phase=migration1107_graph_preflight alloc=15915 grow=17 shrink=0 free=15775 bytes=715665 live_before=15049673 live_after=15065241 failures=0 elapsed_ns=6848493 peak=23566443
  - CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=true mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
  - test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 627 filtered out; finished in 38.50s
- B `cont1234_payload_lease_history`: exit 0
  - CONT1234_PAYLOAD_LEASE mode=0 exact_bytes=51306 cold_historical=PASS
  - CONT1234_PAYLOAD_LEASE mode=1 exact_bytes=51306 cold_historical=PASS
  - CONT1234_PAYLOAD_LEASE mode=2 exact_bytes=51306 cold_historical=PASS
  - test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 627 filtered out; finished in 2.56s

Additional B repeated filters (exit codes):
cont1230_ 0
cont1231_ 0
cont1232_ 0
cont1107_nonlinear_multi_query_concurrent_writers 0

Standalone B workspace oracle:

running 1 test
CONT1235_RANK_SCRATCH streams=5 limb_capacity=17 workspace_bound=3760 PASS
test relational_tests::cont1235_rank_workspace_bound ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 424 filtered out; finished in 3.91s


Full kernel-plan harness type-check is recorded above; selected executable registration only, nonselected sources restored byte-for-byte. No full workspace execution, universal memory, or writer-pause proof. No broad gate promotion.
