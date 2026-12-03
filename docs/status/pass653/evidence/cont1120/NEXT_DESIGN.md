# CONT1121 — causal native producer cutover

1. Continue arbitrary Query rewrite. Factor global Count and binary global AntiJoin Count now accept exact signed B1 stream; selected producer is seeded once. Remaining real blocker: multirow Factor/Blocker/CarrierSelected causal order. Build one native occurrence-lineage algebra for signed producer patches and exact output addressing. Do not materialize huge consumer delta under fence or use current-order recompute as chronology. Keep `certifies_deferred_output_order413` until durable differential proof. Extend beyond scan/JoinEq global Count to keyed Count, Distinct, TopK, compositions. Use existing physical/B1 and producer owners, not a second raw owner. Check `DirectBlockerProducer.observe`, `CarrierFactorBridge.apply_carrier_commit`, `plan_signed_rows1120`, `retained_count_output1118` and causal checkpoint416. 
2. Continue object/owned/capability lifecycle, automatic cascade, inverse/group/field-only ingress with prepared publisher and exact debit. Native physical placement debt for pointwise and producer dirty-page work; no assumed handle.slot. Complete crash recertification. No fallback or SQL routing; no Legacy/Obsolete edits.
3. Rust 1.100.0 offline locked, allocator-aware measurement, profiler SHA256 74ce93964ce3830164f2fad0c3eb8e6d7b0703df753684922361ade209de4e4f. Same exact hot group workload; source-only ZIP <20MB, raw traces separate. PASS653 6/7, diagnostics 13/17. SQLite N4096 table below; no gate promotion.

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
[ ] Arbitrary Query rewrite (global Factor and binary AntiJoin Count derivative; multirow Factor/Blocker/CarrierSelected causal chronology, object schema, broader aggregates and huge intermediate classes remain)
[ ] Mixed/object/inverse/group commit under rolling positive-credit lease (source-issued mixed graph/fields extended in CONT1119; field-only/inverse/group ingress, object/capability/subtype lifecycle remain)
[ ] Complete crash recertification (prior selective mixed graph campaigns; uncertain COMMIT and complete cross-product remain)
[ ] Proven bounded writer pause (actual pointwise placement/page debt, post-staging wait, producer per-key/page work and graph source validation open)

## Diagnostic checklist — N=4096

Median ratio ≤1.5: 15/31; all paired ratios ≤1.5: 12/31. Not official gate acceptance; incomplete B00 scope.

| Операция, 4096 строк | CONT1102 | CONT1120 |
|---|---:|---:|
| [x] Γ/Bag historical admission | 0,04× | 0,03× |
| [x] Γ/Bag historical right | 0,77× | 0,90× |
| [x] Γ/Bag historical left | 0,75× | 0,68× |
| [ ] Γ/Bag receipts | 1,25× | 2,86× |
| [x] Delta | 1,27× | 1,31× |
| [x] Γ/Bag final antijoin | 1,28× | 1,32× |
| [x] Γ/Bag seed | 1,11× | 1,07× |
| [x] Γ/Bag historical join | 1,24× | 1,22× |
| [x] Γ/Bag left scan | 1,26× | 1,17× |
| [x] Γ/Bag final join | 1,24× | 1,22× |
| [x] History | 0,88× | 1,03× |
| [x] Γ/Bag right scan | 1,10× | 1,37× |
| [x] Γ/Bag historical antijoin | 1,30× | 1,40× |
| [x] Γ/Bag join | 1,42× | 1,39× |
| [ ] Retry | 1,65× | 1,52× |
| [x] Γ/Bag antijoin | 1,36× | 1,40× |
| [ ] Delete | 2,69× | 2,69× |
| [ ] Γ/Bag mixed transaction | 1,88× | 1,84× |
| [ ] Insert | 2,27× | 2,39× |
| [ ] Update | 2,57× | 2,26× |
| [ ] Scalar mixed transaction | 2,66× | 2,91× |
| [ ] Redo | 2,98× | 2,66× |
| [ ] Inverse | 2,88× | 2,80× |
| [x] Ordered top with ties | 1,06× | 1,01× |
| [ ] Filter | 3,36× | 3,12× |
| [ ] Scalar seed | 5,99× | 6,07× |
| [ ] Point | 5,63× | 6,35× |
| [ ] Watch init | 10,26× | 7,19× |
| [ ] Γ/Bag reopen | 21,03× | 17,70× |
| [ ] Historical point | 16,24× | 17,67× |
| [ ] Scalar reopen | 38,25× | 34,87× |


