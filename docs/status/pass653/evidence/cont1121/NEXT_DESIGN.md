# CONT1122 — causal weighted-run owner for Bag

1. Continue arbitrary Query rewrite. CONT1121 established canonical Factor Set direct root projection and compact CFSF1121 certificate (keyed Count, Distinct, TopK). Keep the Set/Bag contract separate. For Bag, first prove migration initialization law: existing transformed dependency path rebuilds initial target output at cutover; hidden retries must not manufacture published FIFO history. Preserve any historical source observer that is semantically required to survive unchanged passthrough. Verify this against current finite/durable semantics before changing guards. The existing migration lease excludes `causal_order.is_some()` in `migration_progress_class1091` and `advance_migration1119`.
2. Direct Blocker is the first weighted-run cutover candidate: `DirectBlockerProducer.observe` already gets `PlannedDeltaEffect<FactorBlockerProjectionPatch, ExactDelta<Row>>` from `PersistentFactorBlockerProjection::plan_exact_delta_views` before `materialize_exact_delta_view`. Factor out shared signed B1/Carrier ingress into one planner. Retain exact signed mass and ordering of emitted runs. Replace `CausalOutputOrderWitness414` per-occurrence indexes with one persistent weighted run owner: ordered event runs with exact mass, class-indexed weighted prefix removal, immutable birth coordinates or historical representative capsule. Preserve chronological event order and Γ FIFO removals; split/truncate runs by weighted rank rather than enumerating repeats. Prove equivalent to `RelationDelta.apply_to_value` for duplicate aliases and zero crossings. A run may refer to pinned B1 or existing producer representative, not a second raw relation owner. Reject arbitrary compression claims for outputs that cannot be factored. Use a lazy initial birth plan pinned to the exact final B1 order where semantic law permits it; normal commits then update event runs. Recovery must reconstruct this exact initial plan and chronological increments, not current-order substitute. Verify compaction, native birth anchors, source handle ABA, crash before/after PREPARE and COMMIT, historical receipts and pinned output. Keep Bag guard until proof; no fallbacks or invented ordering contracts. Then generalize address algebra to Join products and CarrierSelected. User-facing full output still requires output-size work; remove only unnecessary expansion under fence and retry.
3. Continue object/owned/capability lifecycle, automatic cascade, inverse/group/field-only ingress with prepared publisher and exact debit. Native physical placement debt for pointwise and producer dirty-page work; no assumed handle.slot. Complete crash recertification. No fallback or SQL routing; no Legacy/Obsolete edits. Check whether repeated `domain416(physical)` per typed image scans the whole physical checkpoint; eliminate duplicate hashing only with identical authenticated binding. Profile recovery/historical point macros before tuning. Do not treat receipt timing noise as code regression without paired same-environment evidence.
4. Scalar ingress macro blocker: scalar N4096 release profile has 1,987,968 allocation calls and 1,555,136 inclusive stack weights through stage_source_plan943. Inspect SourceScopedContext488::stage (source_scope488.rs): computes cumulative causal_prefix489 before mutation, clones SourcePlan479, and recomputes draft.candidate() after each accepted stage. SourcePlan479::mutations reconstructs/clones accumulated mutations; runtime.rs canonical_source_relation_intent1042 re-encodes them. Replace repeated prefix work with an immutable source-bound prepared candidate plus incremental stage patches and shared canonical intent/prefix commitments. Preserve rejected-stage atomicity, read capture sealing, exact historical receipt prefixes, inverse and FIFO publication. Do not hide cost in a fresh full-plan clone or change causal semantics. Measure on identical scalar workload; inclusive allocation stacks overlap, not CPU measurements. This is a verified hotspot, not an implemented optimization.
5. Rust 1.100.0 offline locked, allocator-aware measurement, profiler SHA256 74ce93964ce3830164f2fad0c3eb8e6d7b0703df753684922361ade209de4e4f. Same exact hot-group workload; source-only ZIP <20MB, raw traces separate. PASS653 6/7, diagnostics 13/17. SQLite N4096 table below; no gate promotion.

[x] Old immutable snapshot reads
[x] Concurrent source writes during target preparation
[x] Exact RowLocal causal catch-up
[x] Atomic Physical/B1 publication
[x] Positive-credit admission
[x] Exhausted credit parks FIFO writer without losing ticket
[x] 1/4/16 writers
[x] Concurrent migrations (prior verified scope)
[x] Idempotent txid
[x] Stable-handle lineage / ABA
[x] Cold reopen three storage profiles
[x] Relation-only incremental model rules
[x] Incremental Γ I64 AntiJoin/Count and independent Query coexistence
[ ] Arbitrary Query rewrite (global and keyed Factor Set Count/Distinct/TopK with exact section; Bag/Blocker/CarrierSelected causal chronology, broader compositions, object schema and huge intermediate classes remain)
[ ] Mixed/object/inverse/group commit under rolling positive-credit lease (source-issued mixed graph/fields extended in CONT1119; field-only/inverse/group ingress, object/capability/subtype lifecycle remain)
[ ] Complete crash recertification (prior selective mixed graph campaigns; uncertain COMMIT and complete cross-product remain)
[ ] Proven bounded writer pause (actual pointwise placement/page debt, post-staging wait, producer per-key/page work and graph source validation open)

## Diagnostic checklist — N=4096

Median ratio ≤1.5: 15/31; all paired ratios ≤1.5: 12/31. Not official gate acceptance; incomplete B00 scope.

| Операция, 4096 строк | CONT1120 | CONT1121 |
|---|---:|---:|
| [x] Γ/Bag historical admission | 0,03× | 0,03× |
| [x] Γ/Bag historical right | 0,90× | 0,98× |
| [x] Γ/Bag historical left | 0,68× | 0,72× |
| [ ] Γ/Bag receipts | 2,86× | 2,26× |
| [x] Delta | 1,31× | 1,28× |
| [x] Γ/Bag final antijoin | 1,32× | 1,12× |
| [x] Γ/Bag seed | 1,07× | 1,00× |
| [x] Γ/Bag historical join | 1,22× | 1,22× |
| [x] Γ/Bag left scan | 1,17× | 1,33× |
| [x] Γ/Bag final join | 1,22× | 1,20× |
| [x] History | 1,03× | 1,04× |
| [x] Γ/Bag right scan | 1,37× | 1,13× |
| [x] Γ/Bag historical antijoin | 1,40× | 1,42× |
| [x] Γ/Bag join | 1,39× | 1,44× |
| [ ] Retry | 1,52× | 1,55× |
| [x] Γ/Bag antijoin | 1,40× | 1,41× |
| [ ] Delete | 2,69× | 2,53× |
| [ ] Γ/Bag mixed transaction | 1,84× | 1,51× |
| [ ] Insert | 2,39× | 2,34× |
| [ ] Update | 2,26× | 2,73× |
| [ ] Scalar mixed transaction | 2,91× | 2,63× |
| [ ] Redo | 2,66× | 2,28× |
| [ ] Inverse | 2,80× | 2,49× |
| [x] Ordered top with ties | 1,01× | 1,09× |
| [ ] Filter | 3,12× | 3,80× |
| [ ] Scalar seed | 6,07× | 5,58× |
| [ ] Point | 6,35× | 6,06× |
| [ ] Watch init | 7,19× | 7,85× |
| [ ] Γ/Bag reopen | 17,70× | 19,52× |
| [ ] Historical point | 17,67× | 16,13× |
| [ ] Scalar reopen | 34,87× | 33,08× |


