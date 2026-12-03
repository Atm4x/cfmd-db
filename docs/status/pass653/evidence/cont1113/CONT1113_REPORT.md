# CONT1113 — synchronized residual native stage, hard encoder ceilings and external profiling / PASS653

## R01 — FOLLOW PLANS
Input CONT1112 SHA256 b72a989c988c3afd77d5479fb1d5541dccfc5007d2445cef7892c9026d7f926c, 4738 manifest entries/CRC verified. Supplied Rust 1.100.0 offline locked. User explicitly requested retrieval and actual use of rust-huge-profiler.zip from Library; exact 51,963,409-byte archive retrieved, SHA256 74ce93964ce3830164f2fad0c3eb8e6d7b0703df753684922361ade209de4e4f, 44 internal checks OK. Debian13 packages extracted privately (no host replacement). Primary task remains zero downtime migration.
## R02 — PLAN
Prevent failed staging from advancing a private prefix, cap selected final native encoder work and eliminate full fallback, crash-test rolling credit refund, profile real baseline and new code, remove measured COW history duplication. Do not promote gate without actual end-to-end proof.
## R03 — IMPLEMENTED
- `migrate_schema_native1086`: after publication ticket acquisition preserve committed-txid winner/conflict and recovery checks, then propagate unsuccessful `staged` before private prefix or debt advance. No stale retry after stage error; committed source changes remain authoritative. A subsequent explicit new migration can start from current source. This is a behavior change: recoverable staging failures now end this invocation instead of optimistic continuation from an unsynced candidate.
- Final fenced residual sealer requires same owner/generation synced prior native extent; no full pack fallback. `ResidualNativeLimits1113` caps 4096 object fragments, 16 MiB combined old+new inspected page span (conservative), 16 MiB pack incl AEAD overhead, 65,536 directory node records, 262,144 arena read calls and 256 predecessor chain entries; causal prerequisite count <=4096. `TypedGraph1096` charges replacement before fragment hashing/copy, limits metadata buffer; `WriteArena1094` guards append/read/node memory; no wire or WAL format change. Selected encoder work only: metadata encoder may still traverse after sink overflow, page/preimage materialization before charge and Physical/B1 placement/transport/binding/fsync remain outside complete bound. Fail closed on over-limit rather than guarantee arbitrary migration success. Thresholds chosen conservatively, not derived from exact physical preadmission. Bounded vs unrestricted bytes identical for n4096/n32768 fixtures; five independent negative limit configurations + missing prefix rejection tested. Arena-read cap not separately exhausted by fixture.
- Profile-guided COW ownership cutover: `RuntimeIndexedRelationTransition::Pinned.result_type` becomes existing allocator-aware `cfmd_allocator::PayloadBox<RelType>`. Immutable type shared when history map page clones; each newly indexed entry owns one domain-charged allocation; materialization clones value only when requested. No new type authority, no persisted format change, no extra dependency. Custom allocator Arc was rejected by stable toolchain due allocator_ext/AllocatorClone; corrected to existing PayloadBox (ValueAllocation domain).
- Rolling-refund actual SIGKILL matrix: 3 storage profiles ×6 boundaries (extent staged, before/after credit refund, before/after PREPARE and after COMMIT), 4 committed source prefixes possible, exact independent row oracle and schema epoch. Actual marker counts in COMMANDS.json. Before/after refund tested on attempt1 while lease open; final publication on attempt4 after close. Previous parked/normal residual crash matrices retained. New stage-failure test injects PayloadTooLarge before encoding on attempt1 after source advanced and earlier prefix staged; checks abort at exactly two captures, no active lease, cold source rows/revision, same txid fresh retry, cold target. Not a real storage failure or true over-limit public API workload.
## R04 — TESTS / HOSTILE VERIFICATION
| Campaign | Exit | Result |
|---|---:|---|
| build1113 | NOT RECORDED | no complete test summary |
| dur1113 | 0 | no complete test summary |
| durtests1113 | 0 | 8/0/0 PASS/FAIL/ignored |
| plan1113-arc | 101 | no complete test summary |
| plan1113 | 0 | no complete test summary |
| plan1113b | 0 | no complete test summary |
| plan1113c | 0 | no complete test summary |
| alltargets1113 | 0 | no complete test summary |
| public1113 | 0 | 9/0/0 PASS/FAIL/ignored |
| native1113 | 0 | 1/0/0 PASS/FAIL/ignored |
| reg1113-checkpoint_compaction | 0 | 7/0/0 PASS/FAIL/ignored |
| reg1113-cont1107 | 0 | 6/0/0 PASS/FAIL/ignored |
| reg1113-cont1108 | 0 | 4/0/0 PASS/FAIL/ignored |
| reg1113-cont1109 | 0 | 1/0/0 PASS/FAIL/ignored |
| reg1113-cont1110 | 0 | 1/0/0 PASS/FAIL/ignored |
| reg1113-cont1111 | 0 | 3/0/0 PASS/FAIL/ignored |
| reg1113-cont1112 | 0 | 2/0/0 PASS/FAIL/ignored |
| reg1113-cont1113 | 0 | 1/0/0 PASS/FAIL/ignored |
| reg1113-extra-cont1098 | 0 | 2/0/0 PASS/FAIL/ignored |
| reg1113-extra-cont1106_private_graph_stable_placement_and_cold_fifo | 0 | 1/0/0 PASS/FAIL/ignored |
| reg1113-extra-retention | 0 | 15/0/2 PASS/FAIL/ignored |
| reg1113-extra-row_local | 0 | 6/0/0 PASS/FAIL/ignored |
| reg1113-gamma | 0 | 86/0/9 PASS/FAIL/ignored |
| reg1113-inverse | 0 | 36/0/0 PASS/FAIL/ignored |
| reg1113-migration | 0 | 25/0/0 PASS/FAIL/ignored |
| reg1113b-cont1113 | 101 | 1/1/0 PASS/FAIL/ignored |
| reg1113c-cont1113 | 0 | 2/0/0 PASS/FAIL/ignored |
| after-typed.callgrind | 0 | 1/0/0 PASS/FAIL/ignored |
| after.flame | 0 | no complete test summary |
| after.heap | 0 | 1/0/0 PASS/FAIL/ignored |
| after.stat | 0 | 1/0/0 PASS/FAIL/ignored |
| after.strace | 0 | 1/0/0 PASS/FAIL/ignored |
| before-user.perf | 255 | no complete test summary |
| before.flame | 0 | no complete test summary |
| before.heap | 0 | 1/0/0 PASS/FAIL/ignored |
| before.perf | 255 | no complete test summary |
| before.stat | 0 | 1/0/0 PASS/FAIL/ignored |
| before.strace | 0 | 1/0/0 PASS/FAIL/ignored |
| runner | NOT RECORDED | no complete test summary |
| typed.callgrind | 0 | 1/0/0 PASS/FAIL/ignored |

Campaigns overlap. First default debug build hit 4GiB RAM limit, rebuilt debug=0/jobs2. Intermediate allocator-Arc build failed, then stable PayloadBox corrected. Intermediate stage-failure fixture imposed nonmonotonic handles on a new bootstrap; corrected to only assert it on incremental cutover, added cold source check. Final stage-failure campaign status explicitly below. Some final production campaigns precede cfg(test)-only fixture additions; production code is identical. No full workspace test suite.
Final strengthened CONT1113 fixture PASS.
## R05 — Allocator-aware external profiling
Same hot-group workload (1080 source commits across 3 profiles incl cold compaction), single heaptrack run per production revision, debug0: allocation calls 3,316,985 -> 3,282,227; analyzer temporary calls 214,219 -> 215,854; peak heap 10.75M -> 10.73M; profiled RSS 97.08M -> 100.23M. Global allocs -1.05%, RSS worse; no wall-clock speedup claim. Stack-specific deep RelType clone beneath RuntimeIndexedRelationTransition::clone: 30,048 -> 0; all allocations under this clone 44,613 ->13,089; index_pinned_relation_delta inclusive 77,526 ->42,768. Remaining CompactHistoricalGammaSupport deep RelType clone 60,216 ->60,216. Counts overlap. Strace fdatasync 2198/2198, fsync 115/115, total syscall count 22,226/22,147. Callgrind separate typed-history workload instruction refs 5,440,129,789 ->5,440,129,777; SHA256 software compress 19.78%, rotate 8.45%, unknown libc offset 32.13%; no CPU gain. Perf record sampling denied (cpu-clock and cpu-clock:u), software counter stat allowed; full hot-group counter values in PROFILE.txt. No timing comparison under varying host load. Debug under instrumentation/emulation; no release latency or production CPU inference. Before/after binary hashes, exact commands, raw traces and analyzer output in separate profiler ZIP. Heaptrack unfreed 964B both not proven leak.

See PROFILE.txt for internal phase counters and native closure samples (if completed).
## R06 — Performance
SQLite N4096 NOT RUN. Last complete CONT1102 16/31 median, 12/31 all paired. No new release benchmark or queue wait bound.
## R07 — OFFICIAL PASS653 MAP
Finite ingress 7/7; Recovery 2/2; Native serving 3/3; Native inverse 11/11; Replication 4/4; Default Database 1/1; SQLite 0/1. 6/7 unchanged. B00–B12 0/13 B07 FAIL B10 OPEN.
## R08 — Diagnostic scenarios
## Diagnostic scenarios (not a new normative gate)
[x] Old immutable snapshot reads
[x] Concurrent source writes during target preparation
[x] Exact RowLocal causal catch-up (including chained nonmonotone scope, three profiles)
[x] Atomic Physical/B1 publication
[x] Positive-credit admission (scalar nonlinear incl fixed-width + Text Query, grouped Count/Join; no materializations)
[x] Exhausted credit parks FIFO writer without losing ticket (ordinary and exact coordinate fanout + Text byte fanout)
[x] 1/4/16 writers (prior nonlinear + public integration)
[x] Concurrent migrations (prior verified scope; nonlinear-specific full race still open)
[x] Idempotent txid
[x] Stable-handle lineage / ABA
[x] Cold reopen three storage profiles
[x] Relation-only incremental model rules
[x] Incremental Γ I64 AntiJoin/Count
[ ] Arbitrary Query rewrite (factorized global/keyed Count/Join, Bag Project absorption, restricted source-derived variable-value graph lease (Text, HistoricalEntityId, nested Seq verified), chained nonmonotone unary/RowLocal; live refs/recursive types, general compound and other huge intermediate classes remain; typed scalar historical postings checked on nested Seq Union)
[ ] Mixed/object/inverse/group commit under rolling positive-credit lease
[ ] Complete crash recertification of new lease (selective parked matrix see CONT1108 actual report; rolling-refund crash matrix 18/18 (new); whole-chain/uncertain source COMMIT remain)
[ ] Proven bounded writer pause (exact staged-prefix debt, net placement windows and measured closure/holder times, native residual pack/encoder ceilings, not universal bound)
13/17 diagnostic; PASS653 6/7 unchanged.
## R09 — Evidence
Compact COMMANDS.json, PROFILE.txt, REPRO.md, NEXT_DESIGN.md, ZERO_DOWNTIME.md, SQLITE_N4096.md, before/after hashes and reversible patch. Raw external profiles separate; no binaries/raw cumulative logs in source ZIP.
## R10 — Artifact integrity
Modified 8 original entries excluding manifest; all other original entries byte-identical; patch forward/reverse verified.
## R11 — Next
See NEXT_DESIGN.md. Real physical pre-admission and bounded pause remain open, as do arbitrary Query, mixed/object/inverse/group positive-credit commit and whole-chain crash certification. Profile next systemic history clone and canonical digest workload, not microoptimizations.
## R12 — Wall clock / SQLite
Sealed 2026-11-28T08:30:32.876922+00:00; task began approximately 08:10 UTC. No new SQLite campaign.

N4096 NOT RUN both CONT1112 and CONT1113. Last complete CONT1102 16/31 median, 12/31 all paired; no promotion. Stable order from scenario_checklist1068.py.

| Операция, 4096 строк | CONT1112 | CONT1113 |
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
