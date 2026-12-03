## Zero-downtime migration — diagnostic implementation checklist

| Scenario | CONT1098 | CONT1099 |
|---|---|---|
| [x] Old pinned snapshot remains readable | PASS | retained |
| [x] Source writes during target preparation | PASS | retained |
| [x] RowLocal causal catch-up | PASS | retained |
| [x] Atomic Physical/B1 publication | PASS | retained |
| [x] Positive-credit admission | narrow scalar | fixed-width scalar incl. exact model rules, no materializations |
| [x] Credit exhaustion preserves FIFO ticket | PASS | retained |
| [x] 1/4/16 competing writers | PASS (CONT1098) | fresh debug oracle 3/3 |
| [x] Two competing migrations | PASS | public regression |
| [x] Idempotent txid retry | PASS | retained incl. rule lease |
| [x] Stable-handle lineage and ABA | PASS | retained |
| [x] Cold reopen on three storage profiles | PASS | rule lease three profiles |
| [x] Incremental ModelRuleWitnessState catch-up | OPEN | relation-only exact rank/delta and persistent owners; scalar lease supported |
| [x] Incremental Gamma catch-up | OPEN | compiled I64 AntiJoin/Count pair, optimistic retry only |
| [ ] Arbitrary Query rewrite catch-up | OPEN | OPEN |
| [ ] Mixed/object/inverse/group publication under positive-credit lease | OPEN | OPEN |
| [ ] Complete lease crash recertification | OPEN | 18/18 combined WAL cut cases; full staging/lease and whole-chain still open |
| [ ] Proven bounded writer pause | OPEN | OPEN |

13/17 diagnostic checks in their stated supported scope, not general zero downtime. Prior certifications are not counted as new tests. No general availability or time bound. A Gamma support delta is small but projecting AntiJoin output across zero-crossing can enumerate a whole class; Query rewrites can have nonlocal output. Those classes are not added to the positive lease.
