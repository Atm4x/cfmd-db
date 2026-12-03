# Query rewrite — CONT1143
- [x] I64Exact multi-key cyclic Join with independent payload (inherited verified scope).
- [x] Structural Union/Filter/AntiJoin (inherited scope + folded predicates).
- [x] Input-bounded/aligned and nested structural Difference (inherited CONT1141/1142 scoped matrices, not universal).
- [x] Exact Unit/Bool/I64/F64/Text typed coordinates (inherited scope).
- [x] ASCII case-insensitive comparison with preserved raw representatives and exact storage Bag.
- [x] Exact 128-bit typed live/historical IDs, scoped lifecycle.
- [x] Exact Product/Sum/Option/Seq with recursively injective equivalence, scoped runtime.
- [ ] Non-injective storage Bag representatives and general compound equivalence.
- [ ] Recursive/unordered collection types and nested relational Set/Aggregate.
- [ ] General quotient without Cartesian signature work; bounded writer pause.
- [ ] Integrated lineage/ingress, end-to-end arbitrary Query rewrite.

PASS653 6/7. Zero downtime diagnostic 13/17 unchanged: arbitrary Query, mixed/object/inverse/group under rolling lease, complete crash recertification, proven bounded writer pause remain open. No fresh SQLite N4096 measurement.
