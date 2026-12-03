# CONT1120 — complete generalized retained producer and lifecycle transport
Input CONT1119 exact status in report/COMMANDS.json. Final transformed 6/6 exit 0; paired 6/6 exit 0; large 1/1 exit 0; field 48/48 exit 0; graph 48/48 exit 0; crash 66/66 exit 0. Do not infer PASS from incomplete/failed campaigns.

1. Finish any failing final tests first. Reuse exact target signed B1 delta to implement Factor/Blocker/CarrierSelected producer derivatives and causal-order support, not full output rebuild under FIFO. Distinguish actual producer complexity from mere admission credits. Existing direct global Join Count + Linear and compiled I64 Γ pair now use transformed dependencies; retain one B1/Physical owner. Cover huge intermediate aggregate classes, self-joins on different columns, keyed Count/Join, Distinct, TopK, and composition, with differential independent oracle. No fallback/SQL routing. Concrete entry points: `DirectBlockerProducer.observe` in carrier_observation.rs currently builds ExactDelta and calls `plan_exact_delta_views`, then materializes effect; separate signed-row planning/state patch from consumer expansion, preserve FIFO chronology via actual occurrence lineage, not current-order recomputation. `CarrierFactorBridge.apply_carrier_commit` in factor_program/persistent_state.rs builds canonical ingress atoms and then `project_update`; generalize `extend_carrier_atoms` to borrowed relation rows and use `plan_ingress_effect` / `commit_patch` or `apply_ingress_effect` with native FactorRootEffect; do not manufacture Carrier identities or flatten huge output. `WorkloadSelectedObservationPlan.certifies_deferred_output_order413` is the independent causal-order guard. Keep this guard until durable history/reopen equality has been proved.
2. Complete object/owned/capability/entity-rule lifecycle and field rewrite transport. Current admitted source graph/identity field derivative updates target dense coordinates; source graph full validation outside FIFO remains. Actual automatic cascade generation, subtype membership changes, field-only/inverse/group commit and RowLocal live-ref synthesis remain. Use existing source authority, not second graph runtime. Preserve exact source revision/plan/lease and COMMIT-only debit. Group Query is not group commit. No new diagnostic gate.
3. Native pointwise physical debt: authoritative target placement and free-list, unique dirty pages/merkle/header/link debt and rolling refunds. No handle.slot=physical slot. Bound work outside FIFO; actual IO wall latency conditional, not unconditional. Complete whole-chain uncertain COMMIT crash and race matrix.
4. Rust 1.100.0 offline locked, profiler package `rust-huge-profiler.zip` SHA256 74ce93964ce3830164f2fad0c3eb8e6d7b0703df753684922361ade209de4e4f. Same hot-group workload and exact hashes; allocator-aware from start. No Legacy/Obsolete. Source ZIP <20 MB, raw profiles separate. PASS653 6/7, diagnostic 13/17, SQLite N4096 last complete CONT1102 16/31 median, 12/31 all pairs.

## Diagnostic scenarios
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
[ ] Arbitrary Query rewrite (transformed Linear/global Join Count and Γ pair, graph/identity fields extended; Factor/Blocker/CarrierSelected, chronology, object schema, broader aggregate and huge intermediate classes remain)
[ ] Mixed/object/inverse/group commit under rolling positive-credit lease (source-issued mixed graph/fields extended, field-only/inverse/group ingress and object/capability/subtype lifecycle remain)
[ ] Complete crash recertification (selective source and cutover mixed graph campaigns; uncertain COMMIT and complete cross-product remain)
[ ] Proven bounded writer pause (actual pointwise placement/page debt, post-staging wait, producer per-key/page work and graph source validation open)

| Операция, 4096 строк | CONT1118 | CONT1119 |
|---|---|---|
| [ ] Γ/Bag historical admission | NOT RUN | NOT RUN |
| [ ] Γ/Bag historical right | NOT RUN | NOT RUN |
| [ ] Γ/Bag historical left | NOT RUN | NOT RUN |
| [ ] Γ/Bag receipts | NOT RUN | NOT RUN |
| [ ] Delta | NOT RUN | NOT RUN |
| [ ] Γ/Bag final antijoin | NOT RUN | NOT RUN |
| [ ] Γ/Bag seed | NOT RUN | NOT RUN |
| [ ] Γ/Bag historical join | NOT RUN | NOT RUN |
| [ ] Γ/Bag left scan | NOT RUN | NOT RUN |
| [ ] Γ/Bag final join | NOT RUN | NOT RUN |
| [ ] History | NOT RUN | NOT RUN |
| [ ] Γ/Bag right scan | NOT RUN | NOT RUN |
| [ ] Γ/Bag historical antijoin | NOT RUN | NOT RUN |
| [ ] Γ/Bag join | NOT RUN | NOT RUN |
| [ ] Retry | NOT RUN | NOT RUN |
| [ ] Γ/Bag antijoin | NOT RUN | NOT RUN |
| [ ] Delete | NOT RUN | NOT RUN |
| [ ] Γ/Bag mixed transaction | NOT RUN | NOT RUN |
| [ ] Insert | NOT RUN | NOT RUN |
| [ ] Update | NOT RUN | NOT RUN |
| [ ] Scalar mixed transaction | NOT RUN | NOT RUN |
| [ ] Redo | NOT RUN | NOT RUN |
| [ ] Inverse | NOT RUN | NOT RUN |
| [ ] Ordered top with ties | NOT RUN | NOT RUN |
| [ ] Filter | NOT RUN | NOT RUN |
| [ ] Scalar seed | NOT RUN | NOT RUN |
| [ ] Point | NOT RUN | NOT RUN |
| [ ] Watch init | NOT RUN | NOT RUN |
| [ ] Γ/Bag reopen | NOT RUN | NOT RUN |
| [ ] Historical point | NOT RUN | NOT RUN |
| [ ] Scalar reopen | NOT RUN | NOT RUN |
