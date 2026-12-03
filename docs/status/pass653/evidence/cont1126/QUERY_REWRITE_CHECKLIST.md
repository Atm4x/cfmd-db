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
- [x] Direct JoinEq Bag of two one-column I64Exact inputs (including self-Join, transformed dependencies): active producer, global left-major net suffix, weighted publication, FIFO and typed CFJP1126 recovery (CONT1126).
- [ ] General multirow Factor Join/Project, multiway products, mixed typed equivalences and arbitrary compositions; no cross-product enumeration or eager owner.
- [ ] General CarrierSelected and remaining Blocker/Factor compositions; no eager result owner, no fallback.

### C. Bag chronology and durability
- [x] Active weighted causal runs, exact sign and FIFO, historical B1 anchors, partial prefix removal; same causal owner (CONT1122).
- [x] Direct AntiJoin hidden retry versus published order separation, two retries, cold reopen and compaction on three profiles (CONT1122).
- [x] Weighted explicit causal range checkpoint CFCO1123, positive mass, checked frontier/non-overlap, I64 direct Bag independent class-mass proof, cold reopen/compaction; 8198 occurrences -> 5 records/473 bytes for large AntiJoin (CONT1123).
- [x] Pristine Direct I64Exact AntiJoin/Difference B1 baseline checkpoint CFBL1125 (136 bytes; 6 configurations, 12 materialization cases, 24 forged digest/frontier images rejected; cold reopen, transformed cutover, compaction and successor).
- [x] Scoped CFJP1126 direct Join historical coordinate capsules and weighted runs: cold recovery, compaction, successor, current-revision independent suffix/frontier checks, 15 SIGKILL cases.
- [ ] General durable B1 baseline/slice/product descriptors after published changes, including Union archival identity; authenticated historical generations, alias validation and reclamation of obsolete in-process baseline pins.
- [x] ExactDelta Blocker publication and ordered consumer update by multiplicity (CONT1124; explicit row enumeration only on demand, checked coefficient and cumulative output bounds).
- [ ] Universal weighted/streamed delivery: Linear/Factor/CarrierSelected birth-address descriptors, Gamma unit traversal, downstream order-sensitive consumers. Explicit full-row API still enumerates.
- [x] Direct exact Difference, Union, self-Union and AntiJoin cutover crash matrix, five killpoints x three profiles per law (CONT1123).
- [ ] General historical lineage and recovery proof (duplicate nonexact aliases, ABA, forged births/capsules, complete crash matrix across all compositions and uncertain COMMIT).

### D. Universal closure conditions
- [ ] Object/capability/subtype and transformed field schema, automatic cascade; field-only/inverse/group ingress under lease.
- [ ] Authoritative physical page and producer work debt, bounded post-staging writer pause; no unbounded work under fence. CONT1126 charges per-aliased input census for transformed direct Join, including both self-Join roles; not a general work or pause bound.
- [ ] End-to-end arbitrary typed Query rewrite with independently checked semantics for every admitted composition, crash/recovery, concurrent writers and no fallback.

`[x]` means the explicitly named tested class is verified, not that an entire operator or the arbitrary gate is universally complete. This diagnostic decomposition is not a new PASS653 normative gate and does not imply a percentage of total work.
