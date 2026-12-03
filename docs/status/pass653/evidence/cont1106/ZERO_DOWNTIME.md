[x] Old immutable snapshot reads
[x] Concurrent source writes during target preparation
[x] Exact RowLocal causal catch-up
[x] Atomic Physical/B1 publication
[x] Positive-credit admission (previous fixed-width supported scope)
[x] Exhausted credit parks FIFO writer without losing ticket
[x] 1/4/16 writers (previous supported scope)
[x] Concurrent migrations
[x] Idempotent txid
[x] Stable-handle lineage / ABA
[x] Cold reopen three storage profiles
[x] Relation-only incremental model rules
[x] Incremental Γ I64 AntiJoin/Count
[ ] Arbitrary Query rewrite (scalar ordered graph + native optimistic publication of arbitrary placement; general types/work/lease not accepted)
[ ] Mixed/object/inverse/group commit under positive-credit lease
[ ] Complete crash recertification of new lease
[ ] Proven bounded writer pause
13/17 diagnostic, not normative gate. PASS653 6/7, B00–B12 0/13, B07 FAIL B10 OPEN unchanged.
