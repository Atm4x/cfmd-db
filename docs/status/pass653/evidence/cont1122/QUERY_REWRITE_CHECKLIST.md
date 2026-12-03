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
- [ ] Direct Difference Bag and general direct Union Bag migration, including exact representatives and alias provenance.
- [ ] Preservation of semantically required historical Bag chronology for unchanged passthrough dependencies; still fail-closed in admission.
- [ ] Multirow Factor Bag Join/Project products: compositional birth address algebra and exact rank/select without cross-product enumeration.
- [ ] General CarrierSelected and remaining Blocker/Factor compositions; no eager result owner, no fallback.

### C. Bag chronology and durability
- [x] Active weighted causal runs, exact sign and FIFO, historical B1 anchors, partial prefix removal; same causal owner (CONT1122).
- [x] Direct AntiJoin hidden retry versus published order separation, two retries, cold reopen and compaction on three profiles (CONT1122).
- [ ] Compressed durable causal checkpoint and import validation without per-occurrence wire expansion (CFCO4151 remains unit events).
- [ ] Native weighted/streamed incremental consumer delivery; public RelationDelta remains eager.
- [ ] General historical lineage and recovery proof (duplicate aliases, ABA, forged runs, complete crash matrix across all new shapes).

### D. Universal closure conditions
- [ ] Object/capability/subtype and transformed field schema, automatic cascade; field-only/inverse/group ingress under lease.
- [ ] Authoritative physical page and producer work debt, bounded post-staging writer pause; no unbounded work under fence.
- [ ] End-to-end arbitrary typed Query rewrite with independently checked semantics for every admitted composition, crash/recovery, concurrent writers and no fallback.

`[x]` means the explicitly named tested class is verified, not that an entire operator or the arbitrary gate is universally complete. This diagnostic decomposition is not a new PASS653 normative gate and does not imply a percentage of total work.
