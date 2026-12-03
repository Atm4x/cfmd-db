# CONT1111 — factorized grouped Query / Text byte admission / PASS653

## R01 — FOLLOW PLANS
Input CONT1110 SHA256 e1794746eda2b2496dab364340aee0c69b86a5f73576416bc33d5329f83100ff, 4718 manifest entries and CRC verified. Rust 1.100.0 offline locked. Read previous R01–R12 and handoff, PASS653_START_HERE, original gate map. Focus arbitrary Query rewrite and zero downtime; direct active path, no fallback, no compatibility constraint. Diagnostic 13/17, normative 6/7 unchanged.
## R02 — PLAN
Eliminate pair expansion of keyed Count/Join and Bag projection; keep exact representative/order and stable handles, independent cold semantics. Extend existing lease to source-derived Text with canonical byte accounting, not a parallel publication owner. Verify hostile fanout and durable recovery.
## R03 — IMPLEMENTED
- `GroupJoinSpec1111` in active ordered occurrence graph lowers Count over JoinEq with arbitrary grouping columns on either or both sides, including original column order and repetition. Absorbs single-consumer Bag Project and cardinality-preserving PromoteToBag only; Set quotient and Distinct remain barriers. Persistent per-join-key subgroup members; each matched pair of classes contributes product mass and earliest-pair order; different join keys sum into same output class. Uses ExactCount, projected witnesses and stable class identity; old snapshots immutable. Updates only changed class pairs; skips nonrepresentative payload changes where count/order/key witness unchanged. Existing graph/B1/Physical durable authority unchanged. Scratch touched class vectors use MetadataAllocation, persistent map uses existing allocator-aware nodes. No raw intermediate pair rows. The state invariant for each canonical group (a,b) is the exact natural mass sum_k |L(k,a)|*|R(k,b)| and the least (left order,right order) among contributing class pairs. A touched class replaces only its old/new contribution; multiplicity and least witness suffice even when a noncanonical first representative changes. For one Join, graph unit work is controlled by source occurrences and visited class pairs, not the raw row-pair mass; tree search, key lengths and semantic comparisons carry their own cost. Distinct class-pair output can still be quadratic.
- Conservative bootstrap/cardinality/work plan updated; one-sided grouping tightens mass to grouped-side rows. Two-sided class-pair worst case quadratic. 4096×4096 dense 16,777,216 pairs: 16 output groups 32,880 bootstrap units, 120 edit units for two-side edits; projected two-sided 256 groups 34,560 bootstrap, 115 edit units for one edit. Exact counts, order, unchanged graph and stable handle assertions. 28 expressions ×70 two-source transitions compare against cold evaluator, plus explicit raw input enumeration and group_relation_value for Group roots. Distinct and downstream Top preserved.
- Independent unseeded `RelExpr::eval_group_join1111` cold evaluator uses ephemeral equality buckets of source row ordinals, per-side classes and exact counts. Does not use persistent graph, does not construct joined rows. Earliest raw representative sorted by left-major pair ordinal; zero count for empty global result. Does not remove Set Project/Distinct; existing fast direct global Count retained. It materializes child inputs, not pair output; seeded canonical evaluator and other materialization/validator paths not fully recertified. Dense explicit oracle test evaluates 16.8M logical pairs without enumerating pairs; explicit enumeration cross-check only on small inputs.
- Restricted Text nonlinear positive lease extends scalar relation-only source-derived graph plus unchanged passthrough. No RowLocal, specialized unary Bag path, materializations, fields, objects, compound/reference types for this extension. Initial upper bound from existing cached exact physical checkpoint length across Text source relations; monotone max with committed canonical record wire size (same uncompressed Value encoding). Before bootstrap reserve 2*text_columns*output_bound*max_cell_bytes in addition to fixed row envelope. Exact immutable graph preview counts canonical Text bytes in every before/after output cell including duplicate projected cells outside FIFO; bound to exact canonical Carrier effect/semantic revision/record id at PREPARE. Charge only COMMIT. 8 MiB record+logical output bytes, not physical dirty-page, allocator, canonical-key comparison or time bound. Initial coarse bound may park more writers than necessary. No additional source scan under FIFO.
- New test-only receipt read initially used unsupported admission lock, which closes the lease and deadlocked the test thread. Terminated intermediate campaign after 9/9 grouped durable scenario markers; corrected test-only read to existing supported read lock. No production admission bypass. Final execution below.
- CONT1111 production fixture 3/3 tests (plancold1111, with later strengthened Text-only fixture separately), nine grouped Count durable scenarios (one/both sides × directory/plain/encrypted) and six Text cases: bootstrap record, exact writer, duplicate txid, precise logical byte charging, cold reopen/compaction; projected Text fanout parks without changing HEAD/credits/graph. Independent semantic oracle. Group scenarios use 590,592 logical pairs, graph edit 10 units.
- Strengthened Text fixture additionally checks exact combined finite update/delete payload charge, duplicate retry, latest cold-compacted rows and retained source-order certificate. Intermediate test compile typo Row corrected to &[Value]; later fixture selected the latest committed source root instead of original migration candidate for the newly born handle.
- Public online migration campaign passed with added projected two-sided grouped Count alongside Join/Union at 1/4/16 writers × three profiles, comparing exact pre-cutover receipts, cold reopen and historical Union order.
## R04 — TESTS / HOSTILE VERIFICATION
| Campaign | Exit | Result |
|---|---:|---|
| query1111 | 0 | 1/0/0 PASS/FAIL/ignored |
| queryall1111 | 0 | 374/0/21 PASS/FAIL/ignored |
| durable1111 | 0 | 1/0/0 PASS/FAIL/ignored |
| querygeneral1111 | 0 | 375/0/21 PASS/FAIL/ignored |
| planfinal1111 | 101 | no complete test summary |
| querycold1111 | 0 | 375/0/21 PASS/FAIL/ignored |
| profilequery1111 | 0 | 2/0/0 PASS/FAIL/ignored |
| plancold1111 | 0 | 3/0/0 PASS/FAIL/ignored |
| planextra_compile1111 | 101 | no complete test summary |
| planextra_fixture1111 | 101 | 2/1/0 PASS/FAIL/ignored |
| planverified1111 | 0 | 1/0/0 PASS/FAIL/ignored |
| profileplan1111 | 0 | 1/0/0 PASS/FAIL/ignored |
| alltargets1111 | 0 | no complete test summary |
| public1111 | 0 | 9/0/0 PASS/FAIL/ignored |
| reg1111-cont1107 | 0 | 6/0/0 PASS/FAIL/ignored |
| reg1111-cont1108 | 0 | 4/0/0 PASS/FAIL/ignored |
| reg1111-cont1109 | 0 | 1/0/0 PASS/FAIL/ignored |
| reg1111-cont1110 | 0 | 1/0/0 PASS/FAIL/ignored |
| reg1111-inverse | 0 | 36/0/0 PASS/FAIL/ignored |
| reg1111-migration | 0 | 25/0/0 PASS/FAIL/ignored |
| reg1111-checkpoint_compaction | 0 | 7/0/0 PASS/FAIL/ignored |
| reg1111-gamma | 0 | 86/0/9 PASS/FAIL/ignored |
| reg1111-rowlocal | 0 | 15/0/0 PASS/FAIL/ignored |

Campaigns overlap; intermediate candidates are distinct. Worker entries without environment are not extra crash points. Full workspace test suite not run; prior CONT723 Forget baseline not claimed repaired. No whole-chain or universal latency proof.
## R05 — Allocator-aware evidence
Campaign profilequery1111
CONT1055_ALLOC_DOMAIN phase=query1111_group_join_fibers domain=persistent elapsed_ns=98210455 alloc=42768 grow=1221 shrink=0 free=41466 requested=7443304 adopted=0 live_before=1101344 live_after=1643624 peak_absolute=1644120 failures=0
CONT1055_ALLOC_DOMAIN phase=query1111_group_join_fibers domain=metadata elapsed_ns=98210455 alloc=4 grow=25 shrink=0 free=4 requested=263680 adopted=0 live_before=0 live_after=0 peak_absolute=131456 failures=0
CONT1055_ALLOC_DOMAIN phase=query1111_group_join_fibers domain=value elapsed_ns=98210455 alloc=12304 grow=0 shrink=0 free=12270 requested=984320 adopted=0 live_before=0 live_after=2720 peak_absolute=655360 failures=0
CONT1055_ALLOC_DOMAIN phase=query1111_cold_group_join domain=value elapsed_ns=19171327 alloc=8448 grow=0 shrink=0 free=8448 requested=688128 adopted=0 live_before=35488 live_after=35488 peak_absolute=659200 failures=0
Two-sided 256-group phase samples (bootstrap, cold, one edit)
CONT1055_ALLOC_DOMAIN phase=query1111_group_join_fibers domain=persistent elapsed_ns=85093819 alloc=32361 grow=1301 shrink=0 free=30802 requested=6240824 adopted=0 live_before=1101344 live_after=1656184 peak_absolute=1656920 failures=0
CONT1055_ALLOC_DOMAIN phase=query1111_group_join_fibers domain=metadata elapsed_ns=85093819 alloc=4 grow=33 shrink=0 free=4 requested=290560 adopted=0 live_before=0 live_after=0 peak_absolute=137216 failures=0
CONT1055_ALLOC_DOMAIN phase=query1111_group_join_fibers domain=value elapsed_ns=85093819 alloc=16640 grow=0 shrink=0 free=16350 requested=1343488 adopted=0 live_before=0 live_after=35488 peak_absolute=659200 failures=0
CONT1055_ALLOC_DOMAIN phase=query1111_cold_group_join domain=value elapsed_ns=19171327 alloc=8448 grow=0 shrink=0 free=8448 requested=688128 adopted=0 live_before=35488 live_after=35488 peak_absolute=659200 failures=0
CONT1055_ALLOC_DOMAIN phase=query1111_group_join_fibers domain=persistent elapsed_ns=578003 alloc=103 grow=0 shrink=0 free=46 requested=18760 adopted=0 live_before=1693560 live_after=1706696 peak_absolute=1706696 failures=0
CONT1055_ALLOC_DOMAIN phase=query1111_group_join_fibers domain=metadata elapsed_ns=578003 alloc=3 grow=6 shrink=0 free=3 requested=1984 adopted=0 live_before=0 live_after=0 peak_absolute=137216 failures=0
CONT1055_ALLOC_DOMAIN phase=query1111_group_join_fibers domain=value elapsed_ns=578003 alloc=34 grow=0 shrink=0 free=2 requested=4256 adopted=0 live_before=35488 live_after=39584 peak_absolute=659200 failures=0
	Elapsed (wall clock) time (h:mm:ss or m:ss): 0:00.75
	Maximum resident set size (kbytes): 24160
	Exit status: 0
Campaign profileplan1111
CONT1055_ALLOC_DOMAIN phase=migration1107_graph_preflight domain=persistent elapsed_ns=149031 alloc=6 grow=2 shrink=0 free=0 requested=736 adopted=0 live_before=9128 live_after=9800 peak_absolute=13520 failures=0
CONT1055_ALLOC_DOMAIN phase=migration1107_graph_preflight domain=metadata elapsed_ns=149031 alloc=1 grow=0 shrink=0 free=1 requested=32 adopted=0 live_before=0 live_after=0 peak_absolute=262144 failures=0
	Elapsed (wall clock) time (h:mm:ss or m:ss): 0:02.83
	Maximum resident set size (kbytes): 59704
	Exit status: 0
Requested bytes measure instrumented domains only; global Arc/BTreeMap/Vec allocations not all routed. Cold evaluator ephemeral buckets use ordinary map allocations; not a complete heap census. Units are logical graph visit counts, not elapsed time or exact bytes. No release throughput claim.
## R06 — Performance
SQLite N4096 NOT RUN. Last complete CONT1102 16/31 median, 12/31 all paired. No substitute microbenchmark.
## R07 — OFFICIAL PASS653 MAP
| Gate | Before | After |
|---|---:|---:|
| Finite Ingress | 7/7 | 7/7 |
| Recovery | 2/2 | 2/2 |
| Native Serving | 3/3 | 3/3 |
| Native Inverse | 11/11 | 11/11 |
| Replication | 4/4 | 4/4 |
| Default Database | 1/1 | 1/1 |
| SQLite ≤1.5× | 0/1 | 0/1 |
PASS653 6/7 unchanged; B00–B12 0/13 B07 FAIL B10 OPEN. No new gates.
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
[ ] Arbitrary Query rewrite (factorized global/keyed Count/Join, Bag Project absorption, restricted Text graph lease, chained nonmonotone unary/RowLocal; general reference/compound types, other huge intermediate classes, typed postings remain)
[ ] Mixed/object/inverse/group commit under positive-credit lease
[ ] Complete crash recertification of new lease (selective parked matrix see CONT1108 actual report; whole-chain/uncertain source COMMIT remain)
[ ] Proven bounded writer pause
13/17 diagnostic; PASS653 6/7 unchanged.



## R09 — Evidence
Compact actual campaign status, profile, source before/after hashes, reversible patch, reproduction and handoff. No cumulative logs or binaries added.
## R10 — Artifact integrity
Modified 9 original entries excluding manifest; all other original entries byte-identical; reverse and forward patch PASS. External seal contains exact ZIP SHA256/CRC.
## R11 — Next
Close actual residual native dirty-page and causal publication work, expand safe algebraic factorization and types, typed historical posting certification, mixed commit lease, full recertification and conditional bounded pause. NEXT_DESIGN.md. No extra normative gate promotion.
## R12 — Wall clock / SQLite
Sealed 2026-11-28T07:38:42.765660+00:00; started ~07:20 UTC. No new SQLite campaign.

N4096 NOT RUN both CONT1110 and CONT1111. Last complete CONT1102 16/31 median, 12/31 all paired; no promotion. Stable order from scenario_checklist1068.py.

| Операция, 4096 строк | CONT1110 | CONT1111 |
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
