# CONT1109 — nonmonotone Unary/RowLocal and retained epoch frontier / PASS653
## R01 — СЛЕДОВАТЬ ПЛАНАМ / FOLLOW PLANS
Input CONT1108 SHA256 401935843fb142e291ef4c4ccf9aa08f3ad46a3cbd8608b14d0071288227806a; 4698 entries and CRC verified; supplied Rust 1.100.0 locked offline. Read prior report/handoff, PASS653 roadmap and normative gates. No changes to denominators or normative acceptance. Prioritize zero downtime. No Legacy/Obsolete.
## R02 — ТЕКУЩИЙ ПЛАН / CURRENT PLAN
Directly replace monotone order restrictions on active `DirectRelationSetRoot::prepare_source_native_migration`/private unary suffix and RowLocal preimage issuer; certify logical and physical replay across multiple migrations/checkpoints. Coupled S05/D08/R10/I05 verification scope only; no gate promotion. Deviation: spend cycle on independently reproduced archive-seam and Carrier logical-order recovery defects rather than keyed factorization/residual work, because new live migration was not safe without cold recovery.
## R03 — ПРОГРЕСС / REAL PROGRESS
- Unary Bag and RowLocal inherit structural B1 order keys from source, including explicit empty/monotone-looking subsets. Stable handle identities remain unchanged. Hidden source births below initial source frontier recover original order keys; later births append by identity. Physical splice sorts only new insertions by actual logical rank and uses existing FIFO links; locator maps physical slot by stable identity separately. No second row owner, no alternate publication path, no format version change.
- RowLocal preimage archive stays identity-sorted. Independent cold certification maps old raw rows by stable identity, verifies target logical order and frontier with Physical/B1, and reconstructs source logical rows in certified order. Existing archive event lift now checks correspondence by identity instead of zipping archive identities with target rank.
- Logical `bind_relation_carrier_authority` compares exact logical sequence (removed erroneous sorting). Exact source mixed replay retains B1 witnesses through same-handle updates and uses exact identities for explicit/sparse-frontier epochs. Native full migration and exact archived checkpoints seed original B1 next slot, not max live slot. Reuse existing canonical replay, not second WAL.
- Existing historical archive material may begin after its epoch floor. `retained_epoch_source1109` finds a prior canonical archival generation ending at the exact seam, independently replays it, certifies schema/context/nonrelation, raw logical rows and exact B1 order/frontier against later checkpoint, then composes existing causal records. Missing or divergent seam rejects. Same helper used for cold retained Γ supports and cross-epoch historical reads.
- Same-epoch historical sparse overlay still lacks durable order of deleted explicit-order handles. It previously assumes numerical identity order. Deliberately reject explicit-order same-epoch overlay reads, rather than return a wrong order; this is a known limitation, no fallback. Cross-epoch historical read tested. General nonarchive logical callers without exact checkpoint frontier, public chained API concurrent writers, inverse/retention/admin/replication and arbitrary variable-width/huge intermediate cases require more coverage.
- Final chained test 1 registered / 3 actual storage profiles: Union with nonmonotone placement, two suffix edits with hidden reentry and new hidden birth above all visible slots, post-Filter checkpoint/compaction/reopen, RowLocal swapped columns with exact concurrent source edit, independent target physical oracle, cold reopen then compaction/reopen and archived read of prior Union source in exact original order. This is a kernel durable callback fixture, not new public 1/4/16 or whole-chain SIGKILL certification.
## R04 — TESTS / HOSTILE VERIFICATION
| Campaign | Revision | Exit | PASS / FAIL / ignored |
|---|---|---:|---|
| test1109g | intermediate | 0 | 1 / 0 / 0 |
| test1109h | intermediate | 0 | 1 / 0 / 0 |
| test1109i | final | 0 | 1 / 0 / 0 |
| all1109 | intermediate | 0 | no complete test summary |
| reg1109-checkpoint_compaction | intermediate h | 0 | 7 / 0 / 0 |
| reg1109-cont1102 | intermediate h | 0 | 5 / 0 / 1 |
| reg1109-cont1107 | intermediate h | 0 | 6 / 0 / 0 |
| reg1109-cont1108 | intermediate h | 0 | 4 / 0 / 0 |
| reg1109-gamma | intermediate h | 101 | 84 / 2 / 9 |
| reg1109-historical | intermediate h | 0 | 45 / 0 / 0 |
| reg1109-inverse | intermediate h | 0 | 36 / 0 / 0 |
| reg1109-migration | intermediate h | 0 | 25 / 0 / 0 |
| reg1109-row_local | intermediate h | 0 | 6 / 0 / 0 |
| final1109-all | final i | 0 | no complete test summary |
| final1109-checkpoint_compaction | final i | 0 | 7 / 0 / 0 |
| final1109-cont1102 | final i | INCOMPLETE | no complete test summary |
| final1109-cont1107 | final i | 0 | 6 / 0 / 0 |
| final1109-cont1108 | final i | 0 | 4 / 0 / 0 |
| final1109-gamma | final i | 0 | 86 / 0 / 9 |
| final1109-inverse | final i | 0 | 36 / 0 / 0 |
| final1109-migration | final i | 0 | 25 / 0 / 0 |
| final1109-profile | final i | 0 | 1 / 0 / 0 |
| final1109-public | final i | 0 | 9 / 0 / 0 |
| final1109-row_local | final i | 0 | 6 / 0 / 0 |
Earlier failed attempts recorded in COMMANDS.json; final `test1109i` passes 3/3 scenarios. Intermediate Γ suite had two ENOENT worker-launch failures while rebuilding the same executable; final Γ rerun without concurrent replacement passed 86/86, 9 ignored. Campaigns overlap; intermediate regressions not represented as final. Historical failures, if any, retained in command record. New whole-chain/crash matrix NOT RUN, prior selective scope not enlarged. Prior cont723 Forget baseline not claimed fixed.
## R05 — Memory / complexity
Existing allocator-aware persistent B1 owner; NativeAllocation for rank/locator scratch, HistoryScratchAllocation for identity-check scratch. Initial source order/locator construction visits live rows and explicit identity sort O(n log n) worst case; hidden suffix placement sorts only changed births by actual rank and uses persistent path copies. Cold archive composition can replay complete retained prefixes and is not bounded by residual lease; std allocations and cloned reordered row scratch remain; no universal heap, physical dirty-page or writer pause claim. PROFILE.txt records first sample per existing instrumented phase/domain and whole-harness RSS if completed; no new-order isolated benchmark or release comparison.
## R06 — Performance
SQLite N4096 NOT RUN; last complete CONT1102 16/31 median, 12/31 all paired. No speedup claim. Prioritize functional migration scope.
## R07 — OFFICIAL PASS653 MAP
Finite Ingress 7/7, Recovery 2/2, Native Serving 3/3, Native Inverse 11/11, Replication 4/4, Default Database 1/1, SQLite 0/1. Main 6/7 unchanged; B00–B12 0/13, B07 FAIL B10 OPEN. No closure certificate or new gate.
## R08 — Diagnostic progress
## Diagnostic scenarios (not a new normative gate)
[x] Old immutable snapshot reads
[x] Concurrent source writes during target preparation
[x] Exact RowLocal causal catch-up (including chained nonmonotone scope, three profiles)
[x] Atomic Physical/B1 publication
[x] Positive-credit admission (fixed-width scalar nonlinear incl global Count/Join, no materializations)
[x] Exhausted credit parks FIFO writer without losing ticket (ordinary and exact fanout)
[x] 1/4/16 writers (prior nonlinear + public integration)
[x] Concurrent migrations (prior verified scope; nonlinear-specific full race still open)
[x] Idempotent txid
[x] Stable-handle lineage / ABA
[x] Cold reopen three storage profiles
[x] Relation-only incremental model rules
[x] Incremental Γ I64 AntiJoin/Count
[ ] Arbitrary Query rewrite (factorized global Count/Join, chained nonmonotone unary/RowLocal verified; general types, arbitrary huge intermediates, same-epoch historical order remain)
[ ] Mixed/object/inverse/group commit under positive-credit lease
[ ] Complete crash recertification of new lease (selective parked matrix see CONT1108 actual report; whole-chain/uncertain source COMMIT remain)
[ ] Proven bounded writer pause
13/17 diagnostic; PASS653 6/7 unchanged.

## R09 — Evidence
COMMANDS.json, PROFILE.txt, source hashes, reversible patch, REPRO, NEXT_DESIGN, ZERO_DOWNTIME and SQLite checklist. No accumulated raw logs. 
## R10 — Files / integrity
Modified 12 existing files including start doc; no removed files. Input manifest verified; patch forward and reverse byte comparison PASS. Archive CRC/source byte verification performed at seal.
- PASS653_START_HERE.md
- crates/kernel-durability/src/descriptor/row_local_preimages1095.rs
- crates/kernel-durability/src/store/recovery.rs
- crates/kernel-plan/src/direct_relation_root.rs
- crates/kernel-plan/src/recovery.rs
- crates/kernel-plan/src/runtime_impl/durable/historical_query1043.rs
- crates/kernel-plan/src/runtime_impl/durable/runtime_open.rs
- crates/kernel-plan/src/runtime_impl/owner_types.rs
- crates/kernel-plan/src/test_parts/segment_07.rs
- crates/kernel-query/src/relation_state.rs
- crates/kernel-query/src/relation_state/ordered_pages.rs
- crates/kernel-revision/src/lib.rs
## R11 — Next
1. Complete arbitrary Query: chained Union→Filter→RowLocal now passes on 3 storage profiles, with hidden reentry, sparse highest-slot frontier, checkpoint/compaction between migrations, archived historical read and exact cold oracle. Public chained API 1/4/16 writers, mixed rewrites and Γ/inverse still need explicit certification. Same-epoch sparse historical reads on explicitly ordered B1 deliberately reject: historical overlay formerly merged by identity, cannot resurrect a deleted nonmonotone occurrence at its exact logical position without retained order provenance. Extend original durable source-issued Carrier effect/order proof or epoch order owner to preserve deleted order keys (not handle renumbering, rank cache, or full evaluator fallback). General exact recovery consumers that lack archived checkpoint frontier remain to audit, as do retention/replication/Forget. Prior cont723 Forget baseline not claimed repaired.
2. Extend CONT1108 factorized global Count/Join existing graph to keyed Count and safe filter/projection pushdown, AntiJoin/Set/TopK if semantically equivalent; no second evaluator. For arbitrary variable-width/reference types derive payload/provenance and exact admission, retain overflow/tie/Bag order. No irreducible output-size claim below emitted cardinality.
3. Actual residual work: derive unique dirty chunks/FIFO links/Merkle pages and canonical WAL/causal receipt work, pre-stage admitted prefixes outside final reservation. Existing credits 256 records, 4096 coordinates, 8 MiB logical bytes, 1,048,576 work and 65,536 graph units are not physical/time bounds. Instrument allocator domains and FIFO hold/p99/RSS, conditional fsync limits. No fabricated bound.
4. Mixed/object/inverse/group positive credit: reuse exact source-bound formation and sole publisher, no source mutation bypass, verify concurrent migrations, cancellation, uncertain COMMIT, full crash/retention/replication physical deletion. Selective prior crash campaigns do not close whole-chain. No gate promotion without original acceptance proof.
5. Source-only ZIP <20 MB, actual R01–R12, reversible patch, verify CRC, SHA and input manifest. No cumulative raw logs, no target/binaries. N4096 SQLite CONT1108 and CONT1109 NOT RUN; last complete CONT1102 16/31 median, 12/31 all paired. Prioritize zero downtime.


## R12 — Wall clock / SQLite
Started approximately 03:42 UTC. No completed new SQLite N4096 benchmark. Sealed 2026-11-28T04:01:07.240399+00:00
