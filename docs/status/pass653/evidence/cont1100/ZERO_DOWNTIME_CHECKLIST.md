## Zero-downtime migration — diagnostic checklist
| Scenario | CONT1099 | CONT1100 |
|---|---|---|
| [x] Old pinned snapshot remains readable | PASS | retained, hot-key receipt/old snapshot oracle |
| [x] Source writes during target preparation | PASS | Gamma accepted writes |
| [x] RowLocal causal catch-up | PASS | regression |
| [x] Atomic Physical/B1 publication | PASS | retained |
| [x] Positive-credit admission | scalar/model rules | adds compiled I64 Gamma pair |
| [x] Credit exhaustion preserves FIFO ticket | PASS | retained; crash campaign below |
| [x] 1/4/16 competing writers | scalar public PASS | Gamma: 9/9 exact scenarios, exit 0 |
| [x] Two competing migrations | PASS | public regression |
| [x] Idempotent txid retry | PASS | Gamma exact credit oracle |
| [x] Stable-handle lineage and ABA | PASS | retained |
| [x] Cold reopen on three storage profiles | PASS | Gamma three profiles |
| [x] Incremental ModelRuleWitnessState catch-up | relation-only | retained |
| [x] Incremental Gamma catch-up | optimistic I64 pair | factorized output + positive lease for certified I64 pair |
| [ ] Arbitrary Query rewrite catch-up | OPEN | OPEN |
| [ ] Mixed/object/inverse/group publication under positive-credit lease | OPEN | OPEN |
| [ ] Complete lease crash recertification | partial | integrated Gamma stage/WAL: 36/36 reached, killed, reopened and verified scenarios, exit 0; exact internal metadata/geometry and full chain remain open |
| [ ] Proven bounded writer pause | OPEN | OPEN |

13/17 stable diagnostic checks; scope expanded, no new numerator. Separate runtime stage hooks are not the entire journal internal crash matrix. Test-only subprocess verification is not production telemetry. No general zero downtime or wall-clock bound.
