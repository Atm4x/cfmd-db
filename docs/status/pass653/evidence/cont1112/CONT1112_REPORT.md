# CONT1112 — rolling exact credit retirement and native placement windows / PASS653

## R01 — FOLLOW PLANS
Input CONT1111 SHA256 f1b13fcd0951875402917bb85a39e3245e2f83ab6da898a2c932685160e11f7f, 4728 manifest entries/CRC verified. Supplied Rust 1.100.0 offline locked. Read previous handoff, R01–R12, original gate map. Priority zero downtime and arbitrary Query, direct active path, no legacy compatibility mandate. No normative promotion.
## R02 — PLAN
Reduce actual Physical/B1/Merkle residual work, retire exact debt only after durable staging, stop cloning source replay log on each writer preview; verify stable ordering, identity and recovery independently. Extend variable-size source-derived payload contract without another authority. Measure full lease closure separately from lock-holder and writer time.
## R03 — IMPLEMENTED
- `AdmissionLeaseState1098`: allocator-aware ledger of per-COMMIT exact source/target/id/cost and reserved graph work. Watch page must match ledger identity and HEAD. No repeated canonical wire serialization/count for accepted positive-lease suffix; ordinary nonlease budget remains unchanged. Refund records/coordinate/wire/work and reserved graph work only after successful synced private prefix and advanced live head; retire exact graph steps and drop them after releasing lane/store/birth locks. Closed lease never reopens; parked writer keeps ticket. Bootstrap pessimistic vs exact graph work accounted separately. Fixed capacities remain 256 records, 4096 coordinates, 8 MiB logical bytes, 1,048,576 work units, 65,536 graph units; capacities limit outstanding suffix, not whole migration. Finite retry count remains.
- `OrderedQueryLeaseGraph1112`: Arc immutable cursor/semantic/current target graphs separate from replay log. Ordinary writer preview pins current roots only (O(1) in suffix length). Commit uses Arc::make_mut for current graph snapshot; migration still pins exact replay history. Reuse immutable verified migration transport on retry, compare both contexts. No second durable authority; initial class verification remains.
- `PrivatePlacementWindow1112`: fold certified deltas by stable handle with exact intermediate before/after equality. Compose surviving updates, independent creations/deletions and order edits, cancel only net-identical surviving edits. Flush before deletion of a birth in same window or reappearance of removed derivation: preserve stable/physical birth frontier, generations, chronological free-stack order. Same active advance_private_graph1106 placement primitive, no fallback; structural conflicts require additional windows. Existing historical raw record log is not coalesced. Scratch net edits and deletion sequence use MetadataAllocation; pending BTreeMap still ordinary allocation. Sequential oracle tested 210 transitions across seven query families; intermediate build 74 physical windows incl 39 barriers, exact raw order, handles, cold B1, free-stack pages and old snapshots. No universal 65% reduction claimed.
- Hot Count/Join scenario 4×90 exact commits per profile, rolling debt returns 180 staged credits and retains 180 outstanding at final close. 90 occurrence deltas -> 1 placement per prefix; stable output handle, exact independent cold evaluation, checkpoint/compaction. Intermediate variants b and d pass three storage profiles. See final test statuses; no extra normative promotion. 
- Optional instrumentation logs full close-to-lease-removal interval, holder samples/max/p99, actual pack unique dirty chunk/free page coordinates, changed/removed fragments, Merkle node records, sealed bytes and causal frontier size. These are not actual dirty-link-write admission or a proven upper wall-time bound. Samples exclude ordinary writer queue wait; hot test writer times measure sequential full exact commit calls. First classification and final WAL/fsync remain. Profiling env introduces measurement overhead.
- Shared type classification for source-derived historical IDs and nonrecursive compound values (no LiveEntityRef, Mu/Var). Query operators copy source values or produce fixed numeric aggregate values; exact non-fixed before/after canonical encoded bytes counted in existing source-bound preview, including nested payload. Before graph bootstrap use cached source physical checkpoint length plus monotone max source canonical wire. Restricted to existing nonlinear relation-only path; no variable RowLocal, specialized unary, materialization, objects or fields. Intermediate typed test e failed because initial ordered graph still had separate scalar guard; unified guard in final source. Only actual tested scope certified; untested compound operators and nested key cost remain.
- Final typed fixture PASS: HistoricalEntityId and Seq<HistoricalEntityId> Union, bootstrap record, exact insert/update byte credits, duplicate txid, nonmonotone handles, same typed scalar ID with multiple rows, deletion, ordered historical filter/scan and cold compaction on all three profiles.
## R04 — TESTS / HOSTILE VERIFICATION
| Campaign | Exit | Result |
|---|---:|---|
| check1112 | 101 | no complete test summary |
| build1112 | 0 | no complete test summary |
| early1112 | 0 | 4/0/0 PASS/FAIL/ignored |
| build1112b | 0 | no complete test summary |
| rolling1112b | 0 | 1/0/0 PASS/FAIL/ignored |
| build1112c | 0 | no complete test summary |
| oracle1112c | 0 | 1/0/0 PASS/FAIL/ignored |
| reg1112c-cont1107 | 0 | 6/0/0 PASS/FAIL/ignored |
| build1112d | 0 | no complete test summary |
| rolling1112d | 0 | 1/0/0 PASS/FAIL/ignored |
| build1112e | 0 | no complete test summary |
| typed1112e | 101 | 0/1/0 PASS/FAIL/ignored |
| build1112f | 0 | no complete test summary |
| build1112g | 0 | no complete test summary |
| typed1112g | 0 | 1/0/0 PASS/FAIL/ignored |
| public1112 | 0 | 9/0/0 PASS/FAIL/ignored |
| alltargets1112 | 0 | no complete test summary |
| profile1112g | 0 | 1/0/0 PASS/FAIL/ignored |
| reg1112g-checkpoint_compaction | 0 | 7/0/0 PASS/FAIL/ignored |
| reg1112g-cont1098 | 0 | 2/0/0 PASS/FAIL/ignored |
| reg1112g-cont1106_private_graph_stable_placement_and_cold_fifo | 0 | 1/0/0 PASS/FAIL/ignored |
| reg1112g-cont1107 | 0 | 6/0/0 PASS/FAIL/ignored |
| reg1112g-cont1108 | 0 | 4/0/0 PASS/FAIL/ignored |
| reg1112g-cont1109 | 0 | 1/0/0 PASS/FAIL/ignored |
| reg1112g-cont1110 | 0 | 1/0/0 PASS/FAIL/ignored |
| reg1112g-cont1111 | 0 | 3/0/0 PASS/FAIL/ignored |
| reg1112g-cont1112_rolling_credit_hot_group | 0 | 1/0/0 PASS/FAIL/ignored |
| reg1112g-gamma | 0 | 86/0/9 PASS/FAIL/ignored |
| reg1112g-inverse | 0 | 36/0/0 PASS/FAIL/ignored |
| reg1112g-migration | 0 | 25/0/0 PASS/FAIL/ignored |
| reg1112g-rowlocal | 0 | 15/0/0 PASS/FAIL/ignored |

Campaigns overlap; intermediate variants distinct. Worker no-op entries not counted as independent crash boundaries. Full workspace test suite not run. Prior CONT723 Forget baseline not recertified.
## R05 — Allocator-aware evidence
CONT1055_ALLOC_DOMAIN phase=migration1107_graph_preflight domain=persistent elapsed_ns=215154 alloc=14 grow=0 shrink=0 free=2 requested=1872 adopted=0 live_before=13744 live_after=15552 peak_absolute=17152 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1107_graph_preflight domain=value elapsed_ns=215154 alloc=1 grow=0 shrink=0 free=0 requested=80 adopted=0 live_before=528 live_after=608 peak_absolute=608 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1106_graph_placement domain=persistent elapsed_ns=641902 alloc=10 grow=0 shrink=0 free=3 requested=576 adopted=0 live_before=359408 live_after=359856 peak_absolute=366072 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1106_graph_placement domain=native elapsed_ns=641902 alloc=5 grow=0 shrink=0 free=1 requested=400 adopted=0 live_before=17064 live_after=17208 peak_absolute=23600 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1106_graph_placement domain=physical elapsed_ns=641902 alloc=2 grow=0 shrink=0 free=1 requested=61 adopted=0 live_before=2325 live_after=2341 peak_absolute=4109 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1106_graph_placement domain=metadata elapsed_ns=641902 alloc=1 grow=0 shrink=0 free=1 requested=48 adopted=0 live_before=22336 live_after=22336 peak_absolute=262144 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1106_graph_placement domain=value elapsed_ns=641902 alloc=1 grow=0 shrink=0 free=0 requested=80 adopted=0 live_before=30640 live_after=30720 peak_absolute=30720 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1105_ordered_query domain=persistent elapsed_ns=1480668 alloc=10 grow=0 shrink=0 free=3 requested=576 adopted=0 live_before=359408 live_after=359856 peak_absolute=366072 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1105_ordered_query domain=native elapsed_ns=1480668 alloc=5 grow=0 shrink=0 free=1 requested=400 adopted=0 live_before=17064 live_after=17208 peak_absolute=23600 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1105_ordered_query domain=physical elapsed_ns=1480668 alloc=2 grow=0 shrink=0 free=1 requested=61 adopted=0 live_before=2325 live_after=2341 peak_absolute=4109 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1105_ordered_query domain=metadata elapsed_ns=1480668 alloc=2 grow=0 shrink=0 free=2 requested=96 adopted=0 live_before=22288 live_after=22288 peak_absolute=262144 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1105_ordered_query domain=value elapsed_ns=1480668 alloc=1 grow=0 shrink=0 free=0 requested=80 adopted=0 live_before=30640 live_after=30720 peak_absolute=30720 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1090_publication_ticket domain=metadata elapsed_ns=118852 alloc=1 grow=0 shrink=0 free=1 requested=720 adopted=0 live_before=23312 live_after=23312 peak_absolute=262144 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1098_residual_fence domain=persistent elapsed_ns=6403028 alloc=16 grow=0 shrink=0 free=3 requested=1696 adopted=0 live_before=1341544 live_after=1343112 peak_absolute=1360152 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1098_residual_fence domain=native elapsed_ns=6403028 alloc=14 grow=5 shrink=0 free=9 requested=9632 adopted=0 live_before=42312 live_after=42464 peak_absolute=47312 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1098_residual_fence domain=physical elapsed_ns=6403028 alloc=5 grow=0 shrink=0 free=1 requested=260 adopted=0 live_before=2477 live_after=2692 peak_absolute=4612 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1098_residual_fence domain=metadata elapsed_ns=6403028 alloc=2 grow=1 shrink=0 free=5 requested=352 adopted=0 live_before=24096 live_after=1440 peak_absolute=262144 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1098_residual_fence domain=journal elapsed_ns=6403028 alloc=12 grow=22 shrink=0 free=9 requested=22526 adopted=0 live_before=25368 live_after=30712 peak_absolute=36986 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1098_residual_fence domain=value elapsed_ns=6403028 alloc=1 grow=0 shrink=0 free=0 requested=80 adopted=0 live_before=106880 live_after=106960 peak_absolute=107040 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1090_publication_ticket domain=persistent elapsed_ns=1363190 alloc=1 grow=0 shrink=0 free=19 requested=672 adopted=0 live_before=1342440 live_after=1340944 peak_absolute=1360152 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1090_publication_ticket domain=journal elapsed_ns=1363190 alloc=2 grow=0 shrink=0 free=15 requested=128 adopted=0 live_before=30776 live_after=4096 peak_absolute=36986 failures=0
CONT1112_CAUSAL_PREPARE prerequisites=0
CONT1112_NATIVE_PACK chunks=1 free_pages=0 changed_fragments=3 removed_fragments=0 merkle_records=53 pack_bytes=3944 prerequisites=0
CONT1112_SEALED_EXTENT stored_bytes=3944 dependencies=0
CONT1112_RESIDUAL records=90 placements=1 input_edits=90 output_edits=1
CONT1112_CAUSAL_PREPARE prerequisites=1
CONT1112_NATIVE_PACK chunks=1 free_pages=0 changed_fragments=3 removed_fragments=0 merkle_records=53 pack_bytes=3944 prerequisites=1
CONT1112_SEALED_EXTENT stored_bytes=3944 dependencies=1
CONT1112_RESIDUAL records=90 placements=1 input_edits=90 output_edits=1
CONT1112_CAUSAL_PREPARE prerequisites=1
CONT1112_NATIVE_PACK chunks=1 free_pages=0 changed_fragments=3 removed_fragments=0 merkle_records=53 pack_bytes=3944 prerequisites=2
CONT1112_SEALED_EXTENT stored_bytes=3944 dependencies=2
CONT1112_RESIDUAL records=90 placements=1 input_edits=90 output_edits=1
CONT1112_CAUSAL_PREPARE prerequisites=1
CONT1112_NATIVE_PACK chunks=1 free_pages=0 changed_fragments=3 removed_fragments=0 merkle_records=53 pack_bytes=3944 prerequisites=3
CONT1112_SEALED_EXTENT stored_bytes=3944 dependencies=3
Instrumented domain requested bytes and RSS only; std BTreeMap/Arc allocations not fully routed; no global heap census. Timings debug, not release, not comparable AB benchmark.
## R06 — Performance
SQLite N4096 NOT RUN. Last complete CONT1102 16/31 median, 12/31 all paired.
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
[ ] Complete crash recertification of new lease (selective parked matrix see CONT1108 actual report; whole-chain/uncertain source COMMIT remain)
[ ] Proven bounded writer pause (exact staged-prefix debt, net placement windows and measured closure/holder times, not universal bound)
13/17 diagnostic; PASS653 6/7 unchanged.
## R09 — Evidence
Compact COMMANDS.json, PROFILE.txt, REPRO.md, NEXT_DESIGN.md, ZERO_DOWNTIME.md, SQLITE_N4096.md, before/after hashes and reversible patch. No binaries or cumulative raw logs.
## R10 — Artifact integrity
Modified 8 original entries excluding manifest; all other original entries byte-identical; patch forward/reverse verified.
## R11 — Next
See NEXT_DESIGN.md. Actual residual dirty-link/work bound, general value types, mixed publication, full crash recertification and conditional pause remain open.
## R12 — Wall clock / SQLite
Sealed 2026-11-28T08:07:11.879776+00:00; task began approximately 07:46 UTC. No new SQLite campaign.

N4096 NOT RUN both CONT1111 and CONT1112. Last complete CONT1102 16/31 median, 12/31 all paired; no promotion. Stable order from scenario_checklist1068.py.

| Операция, 4096 строк | CONT1111 | CONT1112 |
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
