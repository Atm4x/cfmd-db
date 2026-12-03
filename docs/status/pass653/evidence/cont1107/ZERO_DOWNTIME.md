# Diagnostic scenarios (not a new normative gate)
[x] Old immutable snapshot reads
[x] Concurrent source writes during target preparation
[x] Exact RowLocal causal catch-up
[x] Atomic Physical/B1 publication
[x] Positive-credit admission (fixed-width scalar nonlinear queries, no materializations, and prior certified classes)
[x] Exhausted credit parks FIFO writer without losing ticket (including single source edit -> 1025 Join outputs)
[x] 1/4/16 writers (including concurrent Join/Union/Group/TopK)
[x] Concurrent migrations (previously verified scope; nonlinear-specific full race still open)
[x] Idempotent txid
[x] Stable-handle lineage / ABA
[x] Cold reopen three storage profiles
[x] Relation-only incremental model rules
[x] Incremental Γ I64 AntiJoin/Count
[ ] Arbitrary Query rewrite (fixed-width scalar nonlinear positive lease implemented; general types, explicit intermediate limit, nonmonotone unary/RowLocal and general exact work remain)
[ ] Mixed/object/inverse/group commit under positive-credit lease
[ ] Complete crash recertification of new lease (18 new actual residual nonmonotone crash points passed; parked/uncertain COMMIT cross-product open)
[ ] Proven bounded writer pause
13/17 diagnostic; PASS653 6/7 unchanged.
