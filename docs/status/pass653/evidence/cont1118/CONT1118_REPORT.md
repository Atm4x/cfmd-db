# CONT1118 — lifecycle-aware Query and retained materializations

## R01 — Input
CONT1117 SHA256 e56ccb8a70178242ad69f4d5d7c8f95355e488c0f719e266180a9f783b9de38a, 4783 manifest entries verified; input CRC checked. Supplied Rust 1.100.0 offline locked. External profiler package verified.
## R02 — Plan
Replace mixed finite publisher with common prepared native publication, sparse lifecycle witness derivative, exact guarded debt. Rebind retained materialization producers only under provable unchanged dependencies; verify durable recovery.
## R03 — Implemented
- `prepare_finite_transition1118` and `publish_finite_transition1118` unify finite source publication. Exact forward/inverse model pair, head/lineage/txid/lease identity/phase/effect recheck and COMMIT-only credit; compute outside FIFO. Test SIGKILL after deferred PREPARE is not necessarily fsynced PREPARE.
- Flat root entity birth/death, no fields/objects/keepalive/capabilities/entity rules, constrained carrier membership edits. Existing source-bound Query graph and variable-width pointwise lease; passthrough and source-derived Query slices only, not RowLocal live synthesis. Charge model record bytes/coordinates/work, plus graph debt. Existing relation-rule witnesses updated incrementally from pinned source/target exact mutation; no second WAL owner. Old model builder remains independent oracle.
- Exact shared B1 content and Physical authority, relation layout/kind, immutable location root and source revision for independent same-relation passthrough materialization dependencies. Linear and direct global Join Count retained producer schema rebind; exact query/schema semantic checks. Typed global Count certificate CFGC1118 is 112 bytes, source-bound physical domain/query/count; importer independently recomputes retained count and compares certificate, not a chronological image. New durable image subtype; no backward-compatibility claim. Cold importer does not manufacture a chronology for independently compiled row-preserving Filter if the full image exactly equals the B1-issued image. F/G recovered first checkpoint but subsequent commit/checkpoint failed due to unnecessary witness pinning stale leaves; H corrected this and passed all three profiles. Large 4096×4096 Count unit test 16,777,216 -> 16,781,312; no Join enumeration in retained Count path.
## R04 — Verification
A and D lifecycle 84/84; E race 6/6, exit 0. E four crates 490 PASS, 25 ignored. B/C compile errors fixed. D independent materialization failure at checkpoint led to CFGC1118; D crash oracle incorrectly compared dense local IDs of deleted entities, changed to external memberships/consumer coordinates and semantic witness comparisons. Final F life 84/84, exit 0; final F mixed crash printed 66/66, exit 0; H independent retained observation 3/3, exit 0; I strengthened direct reopen and forged count 3/3, exit 0. Test worker invocation without env is not a case. Results overlap, no full workspace suite claim.

Final production H all-targets exit 0. F targeted regression filters CONT1117/1116/1112/1107/1114/1115 guarded recursive: 18 PASS; H causal regression filters CONT880/881/799/460: 4 PASS; cont573 filter matched zero, not a test pass. Public integration F: 9 PASS. H and I differ only in strengthening the independent observation test. F and H differ only in exact-image Filter cold import; no new mixed publication changes. H repeated hot profile identical in allocation counts to F; final hot workload baseline 3,171,230 -> 3,171,215 allocation calls, 219,100 -> 219,103 temporary; heap 10.27 MB both; RSS 105.33 -> 109.20 MB under heaptrack. Sync calls 2198 fdatasync / 115 fsync unchanged. Not a speed or memory optimization claim. No claim that graph/object lifecycle or all inverse/group ingestion is implemented. New model witness calculation is incremental for affected relation rows, not a universal constant-work bound. Workload selected Count uses retained statistic; no claim of general huge-intermediate closure.


| Campaign | Exit | PASS / FAIL / ignored |
|---|---:|---|
| build1118a | 0 | — |
| build1118b | 101 | — |
| build1118c | 101 | — |
| build1118d | 0 | — |
| build1118e | 0 | — |
| build1118f | 0 | — |
| build1118g | 0 | — |
| build1118h | 0 | — |
| build1118i | 0 | — |
| check1118 | 101 | — |
| check1118c | 101 | — |
| check1118f | 0 | — |
| check1118h | 0 | — |
| crates1118 | 0 | 38/0/1, 377/0/21, 39/0/3, 36/0/0 |
| diag1118-mat | 101 | 0/1/0 |
| package1118 | INCOMPLETE | — |
| public1118f | 0 | 9/0/0 |
| reg1118-cont1107 | 0 | 6/0/0 |
| reg1118-cont1112 | 0 | 2/0/0 |
| reg1118-cont1114 | 0 | 2/0/0 |
| reg1118-cont1115_guarded_recursive_query_lease | 0 | 1/0/0 |
| reg1118-cont1116 | 0 | 4/0/0 |
| reg1118-cont1117 | 0 | 3/0/0 |
| reg1118h-cont460 | 0 | 1/0/0 |
| reg1118h-cont573 | 0 | 0/0/0 |
| reg1118h-cont799 | 0 | 1/0/0 |
| reg1118h-cont880 | 0 | 1/0/0 |
| reg1118h-cont881 | 0 | 1/0/0 |
| test1118a | 0 | 1/0/0 |
| test1118d-crash | 101 | 0/1/0 |
| test1118d-life | 0 | 1/0/0 |
| test1118d-mat | 101 | 0/1/0 |
| test1118e-race | 0 | 1/0/0 |
| test1118f-crash | 0 | 1/0/0 |
| test1118f-life | 0 | 1/0/0 |
| test1118f-mat | 101 | 0/1/0 |
| test1118g-mat | 101 | 0/1/0 |
| test1118h-mat | 0 | 1/0/0 |
| test1118i-mat | 0 | 1/0/0 |
## R05 — External profiling
Same hot-group workload 1080 source commits / three profiles. Baseline actual CONT1117 binary, exact hashes and global heap counters; raw traces separate. No timing improvement claim. No inference from phase-local allocation counters to global heap.

base-hot.report
total runtime: 15.81s.
calls to allocation functions: 3171230 (200558/s)
temporary memory allocations: 219100 (13856/s)
peak heap memory consumption: 10.27M
peak RSS (including heaptrack overhead): 105.33M
total memory leaked: 964B


final-hot.report
total runtime: 21.70s.
calls to allocation functions: 3171215 (146138/s)
temporary memory allocations: 219103 (10096/s)
peak heap memory consumption: 10.27M
peak RSS (including heaptrack overhead): 109.20M
total memory leaked: 964B


h-hot.report
total runtime: 17.82s.
calls to allocation functions: 3171215 (177938/s)
temporary memory allocations: 219103 (12293/s)
peak heap memory consumption: 10.27M
peak RSS (including heaptrack overhead): 109.20M
total memory leaked: 964B


base-hot.strace
  4.20    0.020080           9      2198           fdatasync
  0.42    0.002026          17       115           fsync

final-hot.strace
  5.84    0.016351           7      2198           fdatasync
  0.96    0.002700          23       115           fsync

h-hot.strace
  4.24    0.021486           9      2198           fdatasync
  0.26    0.001300          11       115           fsync

Profiler package SHA256 74ce93964ce3830164f2fad0c3eb8e6d7b0703df753684922361ade209de4e4f

Binary hashes:
0eb233dad41e777f439eede7e16666b1e0ef9aefa957c1238e989ad97a66adc2  /tmp/kp1117-e
8430c1084e805bb1cf9bd7c76fbf63036c3d49a27884927b03194614fdfadf10  /tmp/kp1118-a
2eaced9e0e9ab8ca9882286cbe5e4c1ea049519850740fadccffb22f8670c7ea  /tmp/kp1118-d
aceff8d9c5829dce08da0b2b4211e88998d82257342da57a9319c513594981d7  /tmp/kp1118-e
896a49f74fc229b238e72cd25cf3dc819d403f26d063235caf3713baebdabc0a  /tmp/kp1118-f
a4d9d18f0355e8df62a98fbd249a6da9c6032c4e8664761c95291d8fcad686f9  /tmp/kp1118-g
43313a04b4d35d764389c5101d3fee9c60fa6d2d68179d925de87844a64ac693  /tmp/kp1118-h
eb0c81dceb5eaecb376951460e1d1adddf06cd35e33413253764dd5c7865b757  /tmp/kp1118-i

base-hot-print.exit: 0

base-hot.exit: 0

base-strace.exit: 0

final-hot-print.exit: 0

final-hot.exit: 0

final-phases.exit: 0

final-strace.exit: 0

h-hot-print.exit: 0

h-hot.exit: 0

h-strace.exit: 0

## R06 — Performance
N4096 SQLite gate NOT RUN; last complete CONT1102 16/31 median, 12/31 all pairs.
## R07 — Official PASS653
Finite ingress 7/7; Recovery 2/2; Native serving 3/3; Native inverse 11/11; Replication 4/4; Default Database 1/1; SQLite 0/1. 6/7 unchanged. B00–B12 unchanged, B07 FAIL, B10 OPEN.
## R08 — Diagnostic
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
[x] Incremental Γ I64 AntiJoin/Count, independent Query coexistence
[ ] Arbitrary Query rewrite (partial flat lifecycle, independent retained observations; transformed dependencies, graph lifecycle, generalized materializations, huge intermediate shapes remain)
[ ] Mixed/object/inverse/group commit under rolling positive-credit lease (flat finite mixed verified, other ingress open)
[ ] Complete crash recertification (selective new mixed campaign only; uncertain COMMIT and complete cross-product remain)
[ ] Proven bounded writer pause (pointwise actual page debt and post-staging wait open)
13/17 unchanged.
## R09 — Evidence
COMMANDS.json, PROFILE.txt, REPRO.md, NEXT_DESIGN.md, reversible patch and exact source hashes. Raw profiler evidence separate: CONT1118_EXTERNAL_PROFILER_EVIDENCE_2026-11-28.zip, 10271626 bytes, SHA256 20b8d9579e8adbfba9eaa030c3675c1ef9ce7a08d158c38291047f8820fe2323.
## R10 — Integrity
15 original files changed including start page; no removals. Forward/reverse patch exact file hashes verified. Source-only original manifest plus new compact evidence, no binaries/target/raw traces. No Legacy/Obsolete edits.
## R11 — Next
See NEXT_DESIGN.md; prioritize remaining semantic architecture rather than performance-only iteration.
## R12 — Wall clock / SQLite
Started approximately 2026-11-28 11:09 UTC, sealed 2026-11-28T11:28:09.228095+00:00. N4096 NOT RUN in CONT1117/1118. Stable order:
| Операция, 4096 строк | CONT1117 | CONT1118 |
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
