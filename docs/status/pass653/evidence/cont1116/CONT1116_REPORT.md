# CONT1116 — variable-width pointwise Query and frozen live references

## R01 — FOLLOW PLANS
CONT1115 SHA256 fcec6136f38ab7ad5320422d7f0199fa764b88b664a5752e7b9ecf813fd8f768, 4767 manifest entries, CRC/hashes verified. Supplied Rust 1.100.0 offline locked. Profiler package reused.
## R02 — PLAN
Extend existing source-bound lease to variable-width specialized slices, test real payload fanout and revoke/park boundary, extend live ref types only under proven frozen lifecycle and total occurrence order, attempt independent Γ coexistence, finish prior Gamma crash recertification; external profiling.
## R03 — IMPLEMENTED
- PointwiseAdmission1116 derives cost from verified SchemaMigrationTransport slices, exact before/after canonical Value lengths and conservative row envelope; four logical coordinates and width-based work per affected target mutation. Skips hidden rows; counts duplicated projections/RowLocal constants and passthrough. Prepared pin can exist before exact graph activation; unique plan identity, revision, exact graph-ready phase and exact Carrier commit checked; advances only on accepted durable COMMIT. Existing finite and exact publishers, rolling refund and bootstrap revocation reused. No raw target row owner retained. The source wire bound for nonlinear boot is computed before pointwise surcharge. Fixed-only specialized path unchanged. Values are transformed again in existing Physical/B1 catch-up; no physical page proof for pointwise yet.
- Three storage profiles: Filter/Project + RowLocal + passthrough; boot extra 379 bytes, exact insert extra 12490, update/delete extra 767 (including envelope, in addition to source wire), idempotent txid, stable order, cold history and compaction. 16-column projection of 600 KiB Text = 9,830,400 raw projected bytes; 3 profiles × Building/Staged: 6/6 verified revoke/park before PREPARE, unchanged staged credits/head, exact cold data.
- Live refs admitted only for total pointwise transformations with unchanged nonrelation state, no fields/objects schema, RelationData source record; RowLocal I64→F64 retaining ref and total Project duplicating ref, exact reverse reference oracle each prefix, remove/replace/append, stable handles, duplicate txid, cold compaction 3/3. Partial live-reference reorder and nonlinear live-reference dependencies remain blocked; existing positional sensitivity cannot certify arbitrary ranks. Other ingress/lifecycle still unsupported. No durable format change.
- Existing compiled I64 Γ pair coexists with independent variable-width pointwise and nonlinear rewrites only with same-relation passthrough of both pair dependencies. Independent multi-relation source commit tests 3/3, factorized Γ output and cold oracle.
- Test-only Gamma fixture removes busy spinning, checks writer completion before park and increases diagnostic timeout. Baseline 34/36 then failed encrypted writer timeout; rerun 36/36 with exit 0. Not a production latency fix or full crash recertification.
## R04 — TESTS / HOSTILE VERIFICATION
| Campaign | Exit | Result |
|---|---:|---|
| alltargets1116 | 0 | no complete test summary |
| build1116 | 0 | no complete test summary |
| build1116b | 0 | no complete test summary |
| build1116c | 0 | no complete test summary |
| build1116d | 0 | no complete test summary |
| build1116e | 0 | no complete test summary |
| cont1116-b | 0 | 2/0/0 PASS/FAIL/ignored |
| cont1116-c | 0 | 3/0/0 PASS/FAIL/ignored |
| cont1116-d | 0 | 3/0/0 PASS/FAIL/ignored |
| cont1116-e | 0 | 4/0/0 PASS/FAIL/ignored |
| final1116-cont1100_gamma_competing_writers_under_positive_lease | 0 | 1/0/0 PASS/FAIL/ignored |
| final1116-cont1100_gamma_factorized_positive_lease_all_profiles | 0 | 1/0/0 PASS/FAIL/ignored |
| final1116-cont1107 | 0 | 6/0/0 PASS/FAIL/ignored |
| final1116-cont1111 | 0 | 3/0/0 PASS/FAIL/ignored |
| final1116-cont1112 | 0 | 2/0/0 PASS/FAIL/ignored |
| final1116-cont1115 | 124 | no complete test summary |
| final1116-migration | 0 | 25/0/0 PASS/FAIL/ignored |
| final1116-public | 0 | 9/0/0 PASS/FAIL/ignored |
| final1116-revoked-sigkill | 0 | 1/0/0 PASS/FAIL/ignored |
| gamma1116-baseline | 101 | 0/1/0 PASS/FAIL/ignored |
| gamma1116-final | 0 | 1/0/0 PASS/FAIL/ignored |
| final-typed.callgrind | 0 | 1/0/0 PASS/FAIL/ignored |
| final.flame | 0 | no complete test summary |
| final.heap | 0 | 1/0/0 PASS/FAIL/ignored |
| final.strace | 0 | 1/0/0 PASS/FAIL/ignored |
| independent.heap | 0 | 1/0/0 PASS/FAIL/ignored |
| pointwise.flame | 0 | no complete test summary |
| pointwise.heap | 0 | 1/0/0 PASS/FAIL/ignored |
| sealed-typed.callgrind | 0 | 1/0/0 PASS/FAIL/ignored |
| sealed.flame | 0 | no complete test summary |
| sealed.heap | 0 | 1/0/0 PASS/FAIL/ignored |
| sealed.strace | 0 | 1/0/0 PASS/FAIL/ignored |
| public1116 | 0 | 9/0/0 PASS/FAIL/ignored |
| query1116 | 0 | 380/0/21 PASS/FAIL/ignored |
| reg1116-checkpoint_compaction | 0 | 7/0/0 PASS/FAIL/ignored |
| reg1116-cont1102 | 0 | 5/0/1 PASS/FAIL/ignored |
| reg1116-cont1104 | 0 | 5/0/1 PASS/FAIL/ignored |
| reg1116-cont1107 | 0 | 6/0/0 PASS/FAIL/ignored |
| reg1116-cont1108 | 0 | 4/0/0 PASS/FAIL/ignored |
| reg1116-cont1109 | 0 | 1/0/0 PASS/FAIL/ignored |
| reg1116-cont1110 | 0 | 1/0/0 PASS/FAIL/ignored |
| reg1116-cont1111 | 0 | 3/0/0 PASS/FAIL/ignored |
| reg1116-cont1112 | 0 | 2/0/0 PASS/FAIL/ignored |
| reg1116-cont1113 | 0 | 2/0/0 PASS/FAIL/ignored |
| reg1116-cont1114 | 0 | 2/0/0 PASS/FAIL/ignored |
| reg1116-cont1115 | 124 | no complete test summary |
| reg1116-inverse | 0 | 36/0/0 PASS/FAIL/ignored |
| reg1116-retention | 0 | 15/0/2 PASS/FAIL/ignored |
| reg1116-rowlocal | 0 | 15/0/0 PASS/FAIL/ignored |

Campaigns overlap; c/d/e binary distinctions in REPRO.md, incomplete exits not PASS. Full workspace test suite not run. Fresh kernel-query campaign: 376 unit tests plus two integration binaries (2+2), 21 ignored, doc tests 0; aggregate 380/0/21. Test-only worker invocation without env is not extra crash scenario.
## R05 — Allocator-aware external profiling
CONT1115 Heaptrack:
total runtime: 28.59s.
calls to allocation functions: 3183752 (111366/s)
temporary memory allocations: 217078 (7593/s)
peak heap memory consumption: 10.27M
peak RSS (including heaptrack overhead): 99.46M
total memory leaked: 964B

CONT1116-c Heaptrack:
total runtime: 32.62s.
calls to allocation functions: 3183752 (97613/s)
temporary memory allocations: 217078 (6655/s)
peak heap memory consumption: 10.27M
peak RSS (including heaptrack overhead): 99.85M
total memory leaked: 964B

CONT1116-final Heaptrack:
total runtime: 39.30s.
calls to allocation functions: 3183752 (81013/s)
temporary memory allocations: 217078 (5523/s)
peak heap memory consumption: 10.27M
peak RSS (including heaptrack overhead): 99.56M
total memory leaked: 964B

CONT1116-c pointwise Heaptrack:
total runtime: 4.97s.
calls to allocation functions: 125203 (25212/s)
temporary memory allocations: 18779 (3781/s)
peak heap memory consumption: 1.61M
peak RSS (including heaptrack overhead): 89.19M
total memory leaked: 964B

CONT1116-e independent Gamma + Query Heaptrack:
total runtime: 6.08s.
calls to allocation functions: 123760 (20341/s)
temporary memory allocations: 19771 (3249/s)
peak heap memory consumption: 1.36M
peak RSS (including heaptrack overhead): 87.25M
total memory leaked: 964B

CONT1115 Strace:
  8.47    0.114643          52      2198           fdatasync
  0.60    0.008152          70       115           fsync

CONT1116-c Strace:
  8.32    0.085189          38      2198           fdatasync
  0.49    0.005035          43       115           fsync

CONT1116-final Strace:
  7.81    0.074011          33      2198           fdatasync
  0.70    0.006681          58       115           fsync

CONT1115 Callgrind: summary: 5439719391

CONT1116-c Callgrind: summary: 5440011104

CONT1116-final Callgrind: summary: 5440110925

Pointwise allocation-phase samples (instrumented allocator domains only, not global heap):
CONT1037_PHASE phase=migration1116_pointwise_preflight alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=0 live_after=0 failures=0 elapsed_ns=29318 peak=0
CONT1037_PHASE phase=migration1116_pointwise_preflight alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=0 live_after=0 failures=0 elapsed_ns=28505 peak=0
CONT1037_PHASE phase=migration1116_pointwise_preflight alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=0 live_after=0 failures=0 elapsed_ns=29359 peak=0
CONT1037_PHASE phase=migration1116_pointwise_preflight alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=0 live_after=0 failures=0 elapsed_ns=41178 peak=0
CONT1037_PHASE phase=migration1116_pointwise_preflight alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=0 live_after=0 failures=0 elapsed_ns=29344 peak=0
CONT1037_PHASE phase=migration1116_pointwise_preflight alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=0 live_after=0 failures=0 elapsed_ns=42511 peak=0
CONT1037_PHASE phase=migration1116_pointwise_preflight alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=0 live_after=0 failures=0 elapsed_ns=40719 peak=0
CONT1037_PHASE phase=migration1116_pointwise_preflight alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=0 live_after=0 failures=0 elapsed_ns=30701 peak=0
CONT1037_PHASE phase=migration1116_pointwise_preflight alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=0 live_after=0 failures=0 elapsed_ns=37331 peak=0

Pointwise global allocation stack counts (overlapping):
{
  "total": 125203,
  "by_stack": {
    "PointwiseAdmission1116": 90,
    "bag_occurrence_query1104": 210,
    "transform_row_local_slice": 45,
    "checkpoint_value_encoded_len": 0,
    "RelationBaseWitness::clone": 0,
    "catch_up_occurrences1104": 696
  },
  "within_pointwise_preview": {
    "PointwiseAdmission1116": 90,
    "bag_occurrence_query1104": 60,
    "transform_row_local_slice": 9,
    "checkpoint_value_encoded_len": 0,
    "RelationBaseWitness::clone": 0,
    "catch_up_occurrences1104": 0
  }
}


Profiler package and test binary digests:
74ce93964ce3830164f2fad0c3eb8e6d7b0703df753684922361ade209de4e4f  /mnt/data/files/rust-huge-profiler.zip

f880d520b788bf127461a7eb1f3de56089d0df3469a7460c6d636641191f5ea3  /tmp/kp1116-c
b34554bc0a79d699634f38d3aacd25a7552c13e5fb1436c87e66c54baacb6514  /tmp/kp1116-e


Raw evidence: CONT1116_EXTERNAL_PROFILER_EVIDENCE_2026-11-28.zip, 11651190 bytes, SHA256 77828febaae5263ba92a10211b0dc718525c6e49b1f86b3088b54dd90ff29735; CRC PASS. Phase counters measure instrumented domains only; global Heaptrack is separate. No wall-time improvement claim.
## R06 — Performance
SQLite N4096 NOT RUN; last CONT1102 16/31 median, 12/31 all pairs.
## R07 — OFFICIAL PASS653 MAP
Finite ingress 7/7; Recovery 2/2; Native serving 3/3; Native inverse 11/11; Replication 4/4; Default Database 1/1; SQLite 0/1. 6/7 unchanged. B00–B12 0/13 B07 FAIL B10 OPEN.
## R08 — Diagnostic scenarios
[x] Old immutable snapshot reads
[x] Concurrent source writes during target preparation
[x] Exact RowLocal causal catch-up (including chained nonmonotone scope, three profiles)
[x] Atomic Physical/B1 publication
[x] Positive-credit admission (scalar nonlinear incl fixed-width + Text Query, grouped Count/Join; variable-width pointwise + frozen live refs)
[x] Exhausted credit parks FIFO writer without losing ticket (ordinary and exact coordinate fanout + Text byte fanout, nonlinear native chunk span)
[x] 1/4/16 writers (prior nonlinear + public integration)
[x] Concurrent migrations (prior verified scope; nonlinear-specific full race still open)
[x] Idempotent txid
[x] Stable-handle lineage / ABA
[x] Cold reopen three storage profiles
[x] Relation-only incremental model rules
[x] Incremental Γ I64 AntiJoin/Count; coexists with independent Text Query rewrites
[ ] Arbitrary Query rewrite (factorized global/keyed Count/Join, Bag Project absorption, restricted source-derived variable-value graph lease (Text, HistoricalEntityId, nested Seq verified), chained nonmonotone unary/RowLocal; guarded finite recursive list values verified on Distinct/Union; variable-width unary and RowLocal verified, total live-ref RowLocal and Project with frozen lifecycle verified; positional live-ref reorders, lifecycle changes, broader compound/recursive shapes and other huge intermediate classes remain; typed scalar historical postings checked on nested Seq Union)
[ ] Mixed/object/inverse/group commit under rolling positive-credit lease
[ ] Complete crash recertification of new lease (selective parked matrix see CONT1108 actual report; rolling-refund crash matrix 18/18 (new); Gamma parked/unparked matrix rerun 36/36, whole-chain/uncertain source COMMIT remain)
[ ] Proven bounded writer pause (exact staged-prefix debt, net placement windows and measured closure/holder times, native residual pack/encoder ceilings plus pre-PREPARE unique nonlinear target page span; bootstrap budget exhaustion revokes owner instead of parking; actual post-staging pause remains unbounded)
13/17 diagnostic; PASS653 6/7 unchanged.
## R09 — Evidence
COMMANDS.json, PROFILE.txt, REPRO.md, NEXT_DESIGN.md, source hashes and reversible patch. Raw profiles separate.
## R10 — Integrity
4 original files modified excluding manifest, no removals; reversible source patch verified.
## R11 — Next
See NEXT_DESIGN.md.
## R12 — Wall clock / SQLite
Sealed 2026-11-28T10:06:24.093324+00:00; began approximately 09:44 UTC.

N4096 NOT RUN both CONT1115 and CONT1116. Last complete CONT1102 16/31 median, 12/31 all paired; no promotion. Stable order from scenario_checklist1068.py.

| Операция, 4096 строк | CONT1115 | CONT1116 |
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


