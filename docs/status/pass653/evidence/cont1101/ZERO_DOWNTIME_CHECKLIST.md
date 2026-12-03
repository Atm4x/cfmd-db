## Zero-downtime — diagnostic scope, 13/17 (not an official gate)

| Scenario | CONT1100 | CONT1101 |
|---|---|---|
| [x] Old pinned snapshot readable | PASS | retained, new interleaving oracle |
| [x] Source writes during target preparation | PASS | retained, finite issuance outside FIFO |
| [x] RowLocal causal catch-up | PASS | rank/select on one cardinality tree |
| [x] Atomic Physical/B1 publication | PASS | retained |
| [x] Positive-credit admission | scalar/rules/I64 Γ | exact record charge unchanged; lower-bound early rejection |
| [x] Exhaustion preserves FIFO ticket | PASS | oversized early park, 3 profiles |
| [x] 1/4/16 competing writers | PASS | retained (check final campaigns) |
| [x] Two competing migrations | PASS | retained; see actual public test status |
| [x] Idempotent txid | PASS | stale/duplicate interleaving oracle |
| [x] Stable-handle lineage and ABA | PASS | B1 order/generation regression |
| [x] Cold reopen, 3 profiles | PASS | oversized oracle and targeted regressions |
| [x] Incremental ModelRuleWitnessState | relation-only | retained, no broadened class |
| [x] Incremental Γ | I64 AntiJoin/Count lease | retained, rank/select no prefix |
| [ ] Arbitrary Query rewrite catch-up | OPEN | OPEN, native identity/order still ordinal |
| [ ] Mixed/object/inverse/group under lease | OPEN | OPEN |
| [ ] Full lease crash recertification | partial | still partial; targeted previous matrix regression |
| [ ] Proven bounded writer pause | OPEN | specific B1/issuer/retirement/oversize blockers removed; final candidate formation and fsync still unbounded |
