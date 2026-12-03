## Zero-downtime — diagnostic scope 13/17 (not official acceptance)

| Scenario | Status |
|---|---|
| [x] Old pinned snapshot readable | retained; finite candidate stale oracle |
| [x] Source writes during target preparation | supported; finite formation outside FIFO |
| [x] RowLocal causal catch-up | supported, B1 duplicate-class owner now sparse |
| [x] Atomic Physical/B1 publication | single common publisher |
| [x] Positive-credit admission | scalar/rules/I64 Γ + total Bag Scan/Project without materializations |
| [x] Exhaustion preserves FIFO ticket | unchanged exact credit authority; recheck lower bound at capture/admission |
| [x] 1/4/16 competing writers | retained scope; see actual run evidence |
| [x] Two competing migrations | prior validated; no new claim |
| [x] Idempotent txid | prior concurrent duplicate/conflict test; see current regression status |
| [x] Stable-handle lineage and ABA | total Bag Query now preserves source stable identity |
| [x] Cold reopen — three profiles | total Query oracle; see current regression status |
| [x] Incremental ModelRuleWitnessState | relation-only |
| [x] Incremental Γ | existing I64 AntiJoin/Count |
| [ ] Arbitrary Query rewrite catch-up | total Bag Scan/Project supported, Filter/Join/Set open |
| [ ] Mixed/object/inverse/group under positive-credit lease | open |
| [ ] Full lease crash recertification | partial; exact campaigns only |
| [ ] Proven bounded writer pause | common finite formation moved, B1 hot-class scan eliminated; mixed/exact formation and final WAL/history/fsync remain |
