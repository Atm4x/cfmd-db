## Zero-downtime diagnostic — 13/17, no normative gate promotion
| Scenario | Status |
|---|---|
| [x] Old pinned snapshot readable | Prior scope; Filter oracle |
| [x] Concurrent source writes during preparation | Supported scope; Filter exact callback |
| [x] RowLocal causal catch-up | Regression |
| [x] Atomic Physical/B1 publication | Single publisher |
| [x] Positive-credit admission | Fixed-width scalar/rules/I64 Γ + total Bag and partial scalar Bag without materializations |
| [x] Exhaustion preserves FIFO | Prior scope, no new universal claim |
| [x] 1/4/16 competing writers | Prior validated scope; not fresh arbitrary Filter threads |
| [x] Two competing migrations | Prior scope |
| [x] Idempotent txid | Prior finite candidate oracle |
| [x] Stable handle lineage/ABA | Private Filter source provenance, physical generational reentry, public cutover birth and frontier |
| [x] Cold reopen three profiles | Filter integration |
| [x] Incremental model rule witnesses | relation-only |
| [x] Incremental Γ I64 AntiJoin/Count | Existing supported scope |
| [ ] Arbitrary Query rewrite | Unary Bag Scan/Project/Filter (non-ref scalar); nonlinear dependency-disjoint optimistic reuse; changed Join/Union/Difference/Distinct/Group/TopK OPEN |
| [ ] Mixed/object/inverse/group under positive-credit lease | OPEN |
| [ ] Full lease crash recertification | Partial; Filter-specific 18 boundaries, full chain OPEN |
| [ ] Proven bounded writer pause | Input budget insufficient for arbitrary output fanout; remaining history/WAL/retirement/fsync OPEN |
