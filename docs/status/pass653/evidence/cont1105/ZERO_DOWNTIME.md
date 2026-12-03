## Zero-downtime diagnostic — 13/17; no normative gate promotion
| Scenario | Status |
|---|---|
| [x] Old pinned snapshot readable | Prior scope; changed Join/Group retry also passes |
| [x] Concurrent source writes during preparation | Prior scope; deterministic concurrent commit in callback |
| [x] RowLocal causal catch-up | Prior scope; regression |
| [x] Atomic Physical/B1 publication | Existing single publisher |
| [x] Positive-credit admission | Previous scalar, unary Bag and supported Γ classes ONLY |
| [x] Exhaustion preserves FIFO | Prior supported lease scope |
| [x] 1/4/16 competing writers | Prior supported lease scope; no new nonlinear threaded claim |
| [x] Two competing migrations | Prior scope |
| [x] Idempotent txid | Prior scope |
| [x] Stable handle lineage/ABA | Prior scope; graph tests distinguish generations; durable order identity open |
| [x] Cold reopen three profiles | Join + Group optimistic rank-preserving retries |
| [x] Incremental model rules | relation-only |
| [x] Incremental Γ I64 AntiJoin/Count | existing supported scope |
| [ ] Arbitrary Query rewrite | General raw occurrence graph implements all current RelExpr operators; active native scope scalar, conservatively bounded initial mass, rank-stable updates and tail appends; middle changes/removals/reorders and large factorized output open |
| [ ] Mixed/object/inverse/group under positive-credit lease | OPEN |
| [ ] Full lease crash recertification | OPEN; new nonlinear path is NOT lease |
| [ ] Proven bounded writer pause | OPEN; output work counter is candidate budget, not lease or byte/time bound |
