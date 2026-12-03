# CONT1135 — Query Rewrite checklist

PASS653 6/7; zero downtime diagnostic 13/17. Structural negative operators.

### A. Target Physical/B1 relation rewrite (verified scope, not all possible composition)
- [x] Passthrough and RowLocal, including variable width and chained nonmonotone scope (CONT1116 and prior).
- [x] Bag Filter/Project, exact stable handle reappearance/order and variable-width admission (CONT1116–1117).
- [x] Union, JoinEq, AntiJoin, Distinct, TopKWithTies — bounded native ordered graph, verified scalar and Seq live-reference scopes (CONT1117–1119).
- [x] Global/keyed Count and Group Count on supported factorized/finite shapes; verified large Join Count without expanding intermediate product (CONT1107–1121).
- [x] Live-reference stable handles, nested Seq, flat create/delete, identity fields and exact graph delta under lease (CONT1117–1119).
- [ ] General legal compositions, Difference and PromoteToBag/ExactF64Sum coverage across all admitted type and lease profiles (finite/query support alone is not durable closure).
- [ ] Broader compound/guarded recursive types and arbitrary semantic equivalence/ordering combinations; source-derived bounded scope is not universal.

### B. Registered materialization producer migration
- [x] Stateless Linear with transformed dependencies via signed B1 delta (CONT1119).
- [x] Native shared Γ I64 AntiJoin/Count and Join/self-Join Count, including transformed dependencies (CONT1119).
- [x] Factor global Count and AntiJoin Count, large intermediate products without expansion (CONT1120).
- [x] Factor canonical Set keyed Count, Distinct, TopK/ties with exact canonical section and compact certificate (CONT1121).
- [x] Direct AntiJoin Bag I64Exact (right one column, transformed dependencies): lazy B1 initial order and state-only retry derivative (CONT1122).
- [x] Direct Difference Bag and direct Union Bag (including self-Union), I64Exact, transformed dependencies; lazy B1 initial order, weighted FIFO, exact Union Carrier births, Building/Staged on three profiles (CONT1123).
- [ ] General Direct Difference/Union/AntiJoin Bag for non-I64 equivalence aliases, exact historical representative provenance, mixed typed compositions and full ABA coverage.
- [x] Published chronology across same-relation passthrough for Direct I64Exact AntiJoin, Difference, Union, self-Union (CONT1124, three profiles × Building/Staged, hidden retries and WAL recovery).
- [x] Exact RowLocal historical transport checks independently recovered source B1 logical order (CONT1125: cont873/875/876/877/879); reordered target rejected, legitimate nonmonotone source order accepted.
- [ ] General chronology across transformed/renamed dependencies and nonexact aliases; scoped RowLocal historical proof is not arbitrary materialization transport.
- [x] Alias-local pinned B1 class slice and Cartesian birth-coordinate rank/select primitive: disjoint all-survivor subtraction, checked u64 mass, FIFO range retirement, exhaustive 512 birth masks and N4096^3 (CONT1125 library).
- [x] Direct JoinEq Bag of two one-column I64Exact inputs (including self-Join, transformed dependencies): active producer, global left-major net suffix, weighted publication, FIFO and typed recovery (CONT1126, recertified with CFJP1127 in CONT1127).
- [x] Single I64Exact connected-key multiway Bag JoinEq/Project: multi-column source payload discarded by projection; nested projections, 3/4 alias roles, both associations, repeated self roles; active producer with global left-major mixed-radix ranges, coordinate oracle and weighted publication (CONT1127).
- [x] N-ary exact I64 key product with independent payload projected from first alias, including keyless output and quotient cancellation across distinct join keys; 12 online migration configurations x two materializations (CONT1128).
- [x] Binary exact I64 independent projected payload on both roles with visible join key, raw Join and self-Join/project, packed threshold rank/select and active factorized coordinate publication; 12 online migration configurations x two materializations, N4096 distinct-output runtime (CONT1128).
- [x] Binary I64Exact independent payload with hidden key (CONT1129): exact cross-key quotient, input-sized shared packed rank indexes, ordered signed range publication, FIFO coordinates, 12 migration configurations x 2 materializations, N4096 colliding runtime.
- [x] N-ary independent I64Exact payload on multiple roles, connected single-key Join/Project, visible and hidden key, 3/4 alias roles, repeated self roles and both associations (CONT1130): 24 migration configurations x 2 materializations, 19,200 signed FIFO oracle transitions, N4096 active 17,179,869,184 logical occurrences.
- [x] Multiple exact I64 join keys in JoinEq/Project trees, including independent columns on the same role, hidden keys, 3/4-role paths and branches (CONT1131); 3240 FIFO oracle transitions, 24 migration configs, N4096 runtime 68,719,476,736 occurrences.
- [x] Scoped cyclic I64Exact equality graph and FilterEqColumns / FilterEqConst / FilterOrderConst inside Join/Project (CONT1132): 7 tests, 3240 FIFO transitions, 6480 signed sections, 24 migration configurations and 15 SIGKILL scenarios.
- [x] Ordered nested Bag Union of Scan/Project/Filter branches as factorized Join axes, including self-Union, branch-local hidden predicates, cyclic graph and branch-qualified coordinates (CONT1133): 12 migration configurations x 2 materializations, 15 SIGKILL, N4096 67,108,864 occurrences.
- [x] Structural Union of exact I64 Bag product subexpressions, variable-arity branch provenance, non-distributive global order and shared quotient/FIFO (CONT1134; target migration and large runtime verified).
- [x] Structural nested AntiJoin of exact I64 Bag Scan/Filter/Project/Union/Join/AntiJoin subexpressions: retained-key existential elimination, neutral right probes, exact B1 receipt coordinates, 12 migration configurations x two materializations, N4096 16,777,216 births/deaths and 15 SIGKILL cases (CONT1135).
- [x] Scoped structural Bag Difference: left single Scan with filters/projection, right factorized structural expression, exact left-class FIFO-prefix cancellation and native selected B1 axis; nested in Union/Join, 12 migration configurations x two materializations, N4096 16,777,216 births/deaths (CONT1135).
- [ ] Difference with product/Union left operands; arbitrary compositions including aggregate/Set/typed semantics. Graph elimination intermediate support and signature interaction may be Cartesian.
- [ ] General CarrierSelected and remaining Blocker/Factor compositions; no eager result owner, no fallback.

### C. Bag chronology and durability
- [x] Active weighted causal runs, exact sign and FIFO, historical B1 anchors, partial prefix removal; same causal owner (CONT1122).
- [x] Direct AntiJoin hidden retry versus published order separation, two retries, cold reopen and compaction on three profiles (CONT1122).
- [x] Weighted explicit causal range checkpoint CFCO1123, positive mass, checked frontier/non-overlap, I64 direct Bag independent class-mass proof, cold reopen/compaction; 8198 occurrences -> 5 records/473 bytes for large AntiJoin (CONT1123).
- [x] Pristine Direct I64Exact AntiJoin/Difference B1 baseline checkpoint CFBL1125 (136 bytes; 6 configurations, 12 materialization cases, 24 forged digest/frontier images rejected; cold reopen, transformed cutover, compaction and successor).
- [x] Scoped direct Join historical coordinate capsules and weighted runs (CONT1126, CFJP1127 replaces CFJP1126): cold recovery, compaction, successor, exact current-revision suffix/frontier, 15 SIGKILL cases.
- [x] CFJP1127 multiway key product: 12 migration configurations, 15 additional SIGKILL cases; exact independent alias-local handle/generation oracle, current-revision forgery rejection, bulk persistent reconstruction.
- [x] CFJP1128 binary factorized endpoint history (now CFJP1129), checked mass/frontier/current geometry, live FIFO reconstruction and zero-mass history reset; cold reopen, compaction and successor.
- [x] CFJP1129 (now CFJP1130) replaces CFJP1128: unchanged alias-role roots shared by Arc; changed roles encoded as exact contiguous old-coordinate copy ranges and literal records, including ABA and nonmonotone order. Canonical cold decode, N4096 checkpoint 458920 -> 262336 bytes on matched visible-key workload.
- [x] CFJP1130 N-ary payload chronology and exact root/projection census sharing for repeated self roles and unchanged B1 roots; N4096 typed checkpoint 393424 bytes, cold reopen and compaction.
- [x] CFJP1131 multi-key tree chronology, unchanged alias index sharing across historical epochs and cold decode, checkpoint 426192 bytes on large N4096.
- [x] CFJP1132 graph chronology: query-bound checkpoint, constant predicate validation, cold reopen/compaction and current forgery rejection in scoped graph migration.
- [x] CFJP1133 branch-qualified Union-axis chronology: current exact geometry and branch forgery rejection (36), cold recovery and compaction; historical branch identity after WAL pruning remains open.
- [ ] General durable B1 baseline/slice/product descriptors after published changes, including Union archival identity; authenticated historical generations, alias validation and reclamation of obsolete in-process baseline pins. Changed role index reconstruction and nonzero-mass history retention remain open.
- [x] ExactDelta Blocker publication and ordered consumer update by multiplicity (CONT1124; explicit row enumeration only on demand, checked coefficient and cumulative output bounds).
- [x] Signed product-coordinate receipts for certified uniform and N-ary payload product producers: source revision/role handles, mass, rank-select, optional uniform class, lazy row access; exact ordered net surplus. Negative receipt coordinates denote old endpoint surplus, not FIFO-retired historical identity.
- [ ] Universal weighted/streamed delivery: Linear/Factor/CarrierSelected birth-address descriptors, Gamma unit traversal, downstream order-sensitive consumers. Explicit full-row API still enumerates.
- [x] Direct exact Difference, Union, self-Union and AntiJoin cutover crash matrix, five killpoints x three profiles per law (CONT1123).
- [x] Independent native archival and cold replay of 3 committed WAL epochs for N-ary Key Product; SHA-valid historical handle generation forgery rejected (CONT1127).
- [x] CONT1128 binary archived/cold replay of 3 native WAL epochs rejects rehashed historical generation; 15 new migration SIGKILL cases.
- [x] CONT1130 N-ary hidden-key archived/cold replay of three WAL epochs rejects historical generation forgery; 15 new migration SIGKILL scenarios.
- [x] CONT1131 multi-key archived/cold replay rejects historical generation forgery; 15 new SIGKILL cases.
- [ ] General historical lineage and recovery proof (duplicate nonexact aliases, ABA, forged births/capsules, complete crash matrix across all compositions and uncertain COMMIT); independently authenticated capsule chain after history pruning remains open.

### D. Universal closure conditions
- [ ] Object/capability/subtype and transformed field schema, automatic cascade; field-only/inverse/group ingress under lease.
- [ ] Authoritative physical page and producer work debt, bounded post-staging writer pause; no unbounded work under fence. CONT1127 charges input census for every role in a certified transformed key product (including repeated aliases); not a general work or pause bound. N-ary threshold and hidden-key signature interactions, retained-history recovery and copy encoding need explicit dirty-page/CPU/byte accounting.
- [ ] End-to-end arbitrary typed Query rewrite with independently checked semantics for every admitted composition, crash/recovery, concurrent writers and no fallback.

`[x]` means the explicitly named tested class is verified, not that an entire operator or the arbitrary gate is universally complete. This diagnostic decomposition is not a new PASS653 normative gate and does not imply a percentage of total work.
