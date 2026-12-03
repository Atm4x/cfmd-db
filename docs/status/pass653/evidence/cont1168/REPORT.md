# CONT1168 — Native relation group COMMIT, I-group / ZDM #15

Canonical V6; input CONT1167 V3 SHA256 manifest verified. Rust 1.100.0 offline locked jobs 2, test debug=0/codegen units=256/incremental=0. Recorded edit start UTC 2026-11-30T02:01:35+00:00, pre-packaging UTC 2026-11-30T02:16:32.041625+00:00, elapsed since recorded edit start 0:14:57.041625; investigation preceded edit start. PASS653 6/7; ZDM 13/17; I 11/13 local, 2/10 strict; H 5/10; H06 5/6; H09 7/8; H10 11/14. No broad gate promotion.

## Active producer and ownership

I-group / ZDM #15 partial: active native rowless `commit_relation_group1168` uses private sequential B1 candidates and the existing single native CFNA group COMMIT record. Every member is unguarded, current-schema incremental relation-only, no object-field mutations, guards, observations, explicit retention, or remote adoption; up to 256 members, unique txids, increasing revision targets, exact previous receipt, violation state and Physical/B1 publication admission. A private sequential lease prefix consumes exact record/graph/debt charges; only the final runtime root/births and acknowledged charges become visible after one durable group append. Uses existing WAL format, no SQL fallback, no legacy edits, no second persistent owner. Supported during active native successor stream. Reject partial retry, conflicting intent, exhausted credit and bad private prefix without publishing any member. Fail-stop for uncertain WAL or external freshness after local commit. No broad I-group or ZDM promotion.

Lower store privately issues bound receipts via CausalCommitOverlay and existing descriptor binder, then reuses the exact receipt Arcs in PreparedCommitAuthority. Runtime advances its private B1 root by binding each prior receipt to its matching prepared publication, including exact history, P16 physical admission, violation check and next births; checks the initial root identity before WAL and full ACK chain before publication. The source and target of every private prefix are exact; intermediate insert/delete is tested. All final ACKs contiguous, no visible partial root. Existing lower-level group API remains; native runtime now directly exercises the existing atomic WAL group path. Existing store group encoding/preflight rejection distinguished from actual failed append/poison; new runtime path fail-stops if external freshness fails after local ACK (not separately fault-injected, strict authority runtime not admitted). No disk-format change. Active native successor streaming shares its existing WAL shadow barrier; final compaction/reopen tested on all three profiles. No claim of unlimited streaming group size or per-member externally visible intermediate root.

## Verification and measurements

Storage matrix 3/3, HEAD exact ordered StableRowHandles and physical rows, active factorized Join, old snapshot unchanged, second member rejection no partial publish, exact all-applied retry and conflicting retry; cold reopen and three exact retained effect records. Rolling lease 6/6 (Directory, plain and encrypted SingleFile, Building and Staged) with two accepted three-member groups each and rejection/retry, exact credit consumption, graph/debt unchanged on rejection, target migration and cold recovery. Native group SIGKILL 12/12 (before write, torn body, torn root, after sync), 3/3 post-sync ACK loss/uncertain cases; reopen resolves entire group, exact retry. This is process crash, not power-loss testing. Streaming checkpoint 3/3: three-member native group during active staged successor, invalid prefix rejected; finalized stream retains exactly three records, exact stable handles, native materialization mass, retry, cold reopen. Cumulative positive-credit exhaustion remains OPEN: V4 (2300 inserts/member) and V5 (1100/member) confirmed rejection and unchanged initial head, credit, graph and debt in the first Directory/Building case, but each first member alone also failed admission. No cumulative-only rejection proven. The experimental test is explicitly ignored in packaged V6, with its failure evidence retained; do not count it as a pass. Next calibrate individually admissible members or exhaust the record budget using small edits. No guard or capacity weakening.

N4096: 4096 rows per each of three input relations; active binary Join initially 8,388,608 logical occurrences, final 8,390,656; no output-product enumeration. Measure one three-member group, not a controlled ABBA benchmark, includes private preparation, durable publication, excludes rejected prefix and cold open. Metadata/persistent allocation requests are deltas of domain census, not RSS/peak. See actual V5 case evidence.

## Remaining direct ZDM obligations and limitations

I-group remains Partial rather than Open; only the relation-only current-schema head slice is implemented. No general mixed/object/cascade/inverse members, source-issued explicit coordinates, guarded/cohort prefixes, signed/replicated or epoch-crossing group. Existing per-member retry validates exact retained tx epoch/source/target/mutations/semantic revision and no guards/observations; all-applied chain retry is per-member, not durable certification of the original atomic group identity: an equivalent chain of separately applied intents may be returned already applied. No partial retry continuation or compacted-history group retry guarantee. Before any durable write, a rejected private prefix is not durable PREPARE authority; no original group PREPARE resurrection. Positive-credit exhaustion returns a rejection, does not park a group ticket, close/revoke the Building lease or implement later automatic retry. No group-specific concurrent 1/4/16 writers matrix or power-loss matrix. Graph preparation, B1 candidates and group admission still under FIFO/store turn; no bounded writer pause claim. Existing scope of H06/H09/H10 not promoted. Full workspace test suite and SQLite benchmark not run. First test build failed on fixture API, fixed. V3 cumulative test matched stale diagnostic string during compilation; V4 corrected exact reason, but 2300 inserts did not fit individually. V5 changes the fixture to 1100 inserts per member; the first member still fails. V6 only marks the unfinished test ignored, without a subsequent build; production is identical to tested V4/V5. V4 adds external-freshness fail-stop and stricter lower relation-data grammar after V3. V2 historical/ingress/old cohort regression counts refer to earlier production variant; final all-target check and V5 targeted tests recorded below.

## Original ZDM diagnostic map

## Diagnostic scenarios (not a new normative gate)
[x] Old immutable snapshot reads
[x] Concurrent source writes during target preparation
[x] Exact RowLocal causal catch-up (including chained nonmonotone scope, three profiles)
[x] Atomic Physical/B1 publication
[x] Positive-credit admission (scalar nonlinear incl fixed-width + Text Query, grouped Count/Join; no materializations)
[x] Exhausted credit parks FIFO writer without losing ticket (ordinary and exact coordinate fanout + Text byte fanout, nonlinear native chunk span)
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
[ ] Proven bounded writer pause (exact staged-prefix debt, net placement windows and measured closure/holder times, native residual pack/encoder ceilings plus pre-PREPARE unique nonlinear target page span; initial encrypted stage parks writer 4.845s in hostile debug fixture; not universal bound)
13/17 diagnostic; PASS653 6/7 unchanged.


ZDM-first priority override: work on original diagnostics #14–17 only until closure (full original acceptance remains recorded; no silent removal). Next: Q #14, general typed relational Set/Group/Aggregate, hidden-key/existential factors and crossing composition using native incremental query state and real rolling migration, not more unrelated H06f variants. Then #15 finish I-group mixed/object/inverse/cascade, exact group identity/receipt after retirement, supported prefix/epoch and FIFO park/refund contracts; #16 combined Q/I/H crash recertification, #17 H10k/m/n + I-credit writer-pause/progress. H05/H06/H08/H09 tasks remain in architecture backlog; prioritize only the parts blocking these four original ZDM criteria. Broader backup/restore/fork/external freshness and maximal CPH1 erasure are not by themselves new ZDM diagnostics. No invented gate counts or altered normative acceptance.

## Exact completed exits
- build1: exit 101 — error[E0599]: no method named `root_identity` found for struct `runtime_impl::RuntimeRevisionSnapshot<RowlessRevisionCandidate>` in the current scope
- build2: exit 0
- build3: exit 0
- build4: exit 0
- build5: exit 0
- check1: exit 0
- checkall: exit 0
- durability-group: exit 0 — test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 712 filtered out; finished in 0.03s
- v2-cont1162_: exit 0 — test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 1556 filtered out; finished in 2.32s
- v2-cont1163_: exit 0 — test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 1555 filtered out; finished in 5.42s
- v2-cont1168_group_crash_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1560 filtered out; finished in 0.65s
- v2-cont1168_group_lease_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1560 filtered out; finished in 0.71s
- v2-cont1168_group_n4096: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1560 filtered out; finished in 1.88s
- v2-cont1168_group_storage_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1560 filtered out; finished in 0.09s
- v2-ingress_i0019: exit 0 — test result: ok. 8 passed; 0 failed; 2 ignored; 0 measured; 1551 filtered out; finished in 17.57s
- v2-parallel_history_: exit 0 — test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 1533 filtered out; finished in 16.93s
- v3-cont1168_group_crash_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1562 filtered out; finished in 0.62s
- v3-cont1168_group_cumulative_credit_matrix: exit 101 — test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1562 filtered out; finished in 0.09s — thread 'tests::cont1168_group_cumulative_credit_matrix' (76589) panicked at crates/kernel-plan/src/test_parts/cont1168_relation_group.rs:153:13:
- v3-cont1168_group_lease_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1562 filtered out; finished in 0.40s
- v3-cont1168_group_n4096: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1562 filtered out; finished in 1.89s
- v3-cont1168_group_storage_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1562 filtered out; finished in 0.09s
- v3-cont1168_group_streaming_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1562 filtered out; finished in 0.31s
- v4-cont1168_group_crash_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1562 filtered out; finished in 0.89s
- v4-cont1168_group_cumulative_credit_matrix: exit 101 — test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1562 filtered out; finished in 0.12s — thread 'tests::cont1168_group_cumulative_credit_matrix' (77734) panicked at crates/kernel-plan/src/test_parts/cont1168_relation_group.rs:155:98:
- v4-cont1168_group_lease_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1562 filtered out; finished in 0.38s
- v4-cont1168_group_n4096: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1562 filtered out; finished in 1.77s
- v4-cont1168_group_storage_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1562 filtered out; finished in 0.08s
- v4-cont1168_group_streaming_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1562 filtered out; finished in 0.39s
- v5-cont1168_group_crash_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1562 filtered out; finished in 0.63s
- v5-cont1168_group_cumulative_credit_matrix: exit 101 — test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1562 filtered out; finished in 0.08s — thread 'tests::cont1168_group_cumulative_credit_matrix' (78532) panicked at crates/kernel-plan/src/test_parts/cont1168_relation_group.rs:155:98:
- v5-cont1168_group_lease_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1562 filtered out; finished in 0.35s
- v5-cont1168_group_n4096: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1562 filtered out; finished in 2.03s
- v5-cont1168_group_storage_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1562 filtered out; finished in 0.10s
- v5-cont1168_group_streaming_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1562 filtered out; finished in 0.25s

Only completed nonempty filters count. Worker tests without environment do not count as independent crash cases.

## Final V5 case evidence (V6 only adds ignored marker)
```text
CONT1168_GROUP_CRASH mode=0 point=before_write committed=false PASS
CONT1168_GROUP_CRASH mode=0 point=torn_body committed=false PASS
CONT1168_GROUP_CRASH mode=0 point=torn_root committed=false PASS
CONT1168_GROUP_CRASH mode=0 point=after_sync committed=true PASS
CONT1168_GROUP_CRASH mode=0 point=uncertain committed=true PASS
CONT1168_GROUP_CRASH mode=1 point=before_write committed=false PASS
CONT1168_GROUP_CRASH mode=1 point=torn_body committed=false PASS
CONT1168_GROUP_CRASH mode=1 point=torn_root committed=false PASS
CONT1168_GROUP_CRASH mode=1 point=after_sync committed=true PASS
CONT1168_GROUP_CRASH mode=1 point=uncertain committed=true PASS
CONT1168_GROUP_CRASH mode=2 point=before_write committed=false PASS
CONT1168_GROUP_CRASH mode=2 point=torn_body committed=false PASS
CONT1168_GROUP_CRASH mode=2 point=torn_root committed=false PASS
CONT1168_GROUP_CRASH mode=2 point=after_sync committed=true PASS
CONT1168_GROUP_CRASH mode=2 point=uncertain committed=true PASS
test tests::cont1168_group_lease_matrix ... CONT1168_GROUP_LEASE mode=0 staged=false charges=[(2140, 468), (2156, 516)] PASS
CONT1168_GROUP_LEASE mode=0 staged=true charges=[(2140, 468), (2156, 516)] PASS
CONT1168_GROUP_LEASE mode=1 staged=false charges=[(2140, 468), (2156, 516)] PASS
CONT1168_GROUP_LEASE mode=1 staged=true charges=[(2140, 468), (2156, 516)] PASS
CONT1168_GROUP_LEASE mode=2 staged=false charges=[(2140, 468), (2156, 516)] PASS
CONT1168_GROUP_LEASE mode=2 staged=true charges=[(2140, 468), (2156, 516)] PASS
test tests::cont1168_group_n4096 ... CONT1168_GROUP mode=0 n=4096 group_ms=127.191 metadata_requested=2160 persistent_requested=22664 PASS
test tests::cont1168_group_storage_matrix ... CONT1168_GROUP mode=0 n=4 group_ms=3.793 metadata_requested=2160 persistent_requested=11576 PASS
CONT1168_GROUP mode=1 n=4 group_ms=3.303 metadata_requested=2160 persistent_requested=11544 PASS
CONT1168_GROUP mode=2 n=4 group_ms=5.162 metadata_requested=2160 persistent_requested=11544 PASS
CONT1168_STREAM mode=0 PASS
CONT1168_STREAM mode=1 PASS
CONT1168_STREAM mode=2 PASS
```

## Changed source paths
- crates/kernel-durability/src/native_causal_journal.rs
- crates/kernel-durability/src/store/commit_authority.rs
- crates/kernel-durability/src/store/transition.rs
- crates/kernel-plan/src/runtime_impl/bundle/rowless_durable370.rs
- crates/kernel-plan/src/runtime_impl/durable/admission1090.rs
- crates/kernel-plan/src/test_parts/cont1168_relation_group.rs
- crates/kernel-plan/src/tests.rs
