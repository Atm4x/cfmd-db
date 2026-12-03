# CONT1108 — exact source ingress, rolling certified staging, factorized Count/Join / PASS653
## R01 — СЛЕДОВАТЬ ПЛАНАМ / FOLLOW PLANS
Input CONT1107 SHA256 61fbfe5b4a278713a250f6654f47fb661241a547febe4bef3dad17d7784eb8d6; 4688 manifest hashes, CRC verified. Rust 1.100.0 supplied, offline locked. Roadmap top version CONT1052, seven gate documents and WORK_ITEMS.tsv unchanged. User prioritizes arbitrary Query and zero downtime; no Legacy/Obsolete, fallback or new publication authority. Plan deviation NONE; no new normative tasks. D08 CLOSED-EVIDENCED bounded current D, S05 CLOSED-EVIDENCED S-side, R10 PARTIAL-IMPLEMENTED before and after.
## R02 — ТЕКУЩИЙ ПЛАН / CURRENT PLAN
D08/S05/R10 coupled improvement: move exact source formation off FIFO, let target stage catch up while source lease open, reduce non-output intermediate expansion. Actual public path `Database::commit_exact_source_native466` -> mixed observed -> `commit_mixed_revision_source_issued465` -> `commit_current_schema_intent_with_adoption569` -> existing `prepare_native_durable_publication1102` and `publish_native_durable1102`. `migrate_schema_native1086` reuses same lane and staged owner. `OrderedOccurrenceGraph1105` performs typed factorization in existing graph. Acceptance: no new WAL path, stale source/lease cannot PREPARE, accepted exact edits can stage while lease remains open, exact output/identity under independent cold evaluator. Scope extension, not gate closure.
## R03 — ПРОГРЕСС / REAL PROGRESS
### LEDGER — GOAL / SELECTED IMPLEMENTATION / IMPLEMENTED
- Exact relation/mixed/object source formation: immutable root and birth lineage pinned under a short FIFO turn, existing source receipt and transport/guard/frame witnesses derived outside FIFO, `prepare_combined_from_root1108`, native Physical/B1 and descriptor off FIFO. Exact relation-only query preview uses pinned unique lease plan Arc and graph cursor. Final check of txid (including same-head race), durable HEAD, root pointer, birth authority and exact preview, single existing publisher, charge only accepted COMMIT. Missing preview cannot fall back inside a nonlinear graph lease. Unsupported mixed/object/cascade/guard/remote candidates form off FIFO but fence at final, not positive credit; inverse/group/admin/replication/retention inventory not closed. Other direct callers of commit_prepared_source_native650 retain their existing contract. Recovery-required snapshot/head cases fail closed; no new recovery certificate.
- Rolling certified staging: while positive lease open and attempts remain, pin exact admitted replay at durable HEAD, apply certified sub-suffix `steps_for_suffix1108` to the previously staged target and stage extents outside final reservation. Close only at same-head stage, parked/exhausted/unsupported writer, or last retry. Two-attempt behavior unchanged. Exact ordered replay verifies canonical IDs, effect and revision, no re-evaluation under fence and no extra persistent raw row owner. Final reserved suffix may still contain all credited work, no real bound on dirty chunks, WAL/history/fsync or total pause.
- Factorization: `CountJoinState1108` in the existing typed graph lowers global Count directly over a sole-consumer JoinEq. Remove explicit Join node, use two persistent canonical equality-key cardinality maps and `ExactCount` sum_k L_k*R_k. Exact child deltas update touched fibers; subtract old product and add new product, remove before insert; no pair rows. Stable single global result identity, empty zero, exact aggregate overflow handling. Bootstrap O(input occurrences times map/key cost), changes proportional to touched child occurrences/keys with map/key cost; not a universal runtime bound. Keyed Count and general transformed joins not claimed. Independent explicit evaluator unchanged. Admission topology no longer multiplies left/right mass for this class.
- New kernel fixtures on directory/plain/AES: exact fanout -> 1025 rows parks before PREPARE with graph/credits/head unchanged, original ticket preserved; rolling Union N4096/3 with three successive source prefixes, stale competing candidate, idempotent and conflicting txid, active lease activation race rejection and retirement race commit, caught intentional cancellation unwind, old snapshot, exact cold/compaction oracle. Count/Join 768 per side -> 590592 pairs after exact insert, six graph work units, stable handle and cold compaction. Private 4096 per side -> 16777216 logical pairs, bootstrap 32771 units, two-sided edits 11 units, conservative bound 14; empty and stable identity tested. Explicit evaluator used for smaller equivalence and durable cases, not the 16M-pair scale fixture.
- Selective SIGKILL: actual residual attempt1, 300 accepted source births -> 600 new nonmonotone Union outputs; another exact writer parks (300 births), queue depth and graph/credit unchanged, six actual extent/WAL boundaries x 3 profiles. Cold expected HEAD/schema/rows exclude parked uncommitted writer; 18/18. Existing unparked 18/18 separate. Source uncertain COMMIT, concurrent migrations crash cross-product, whole-chain and physical deletion not recertified.
CLOSED THIS CONT: no normative task closure; concrete exact-source off-FIFO preparation, rolling prefixes and global Count/Join intermediate removal as scoped above. EXISTING REUSED: immutable source issuer, exact graph lease/replay, native durable publisher, persistent Physical/B1 and extents, existing independent evaluator. BLOCKED/OPEN: arbitrary types, keyed/other huge intermediate operators, nonmonotone unary/RowLocal preimage, mixed positive lease, actual bounded residual work and broader recovery. NEXT: CONT1109 source-order preimage cutover and factorization, public chained migration oracle.
## R04 — TESTS / HOSTILE VERIFICATION / PERF
| Campaign | Revision | Exit | Registered result |
|---|---|---:|---|
| check1108base | input | 0 | compile/check, no test summary |
| check1108 | intermediate | 0 | compile/check, no test summary |
| check1108b | intermediate | 0 | compile/check, no test summary |
| test1108kernel | intermediate | 0 | 6 PASS / 0 FAIL / 0 ignored |
| test1108new | intermediate | 0 | 1 PASS / 0 FAIL / 0 ignored |
| final1108 | intermediate | 0 | 2 PASS / 0 FAIL / 0 ignored |
| reg1108-cont1107 | intermediate | 0 | 6 PASS / 0 FAIL / 0 ignored |
| public1108 | intermediate | 0 | 9 PASS / 0 FAIL / 0 ignored |
| query1108 | intermediate | 0 | 3 PASS / 0 FAIL / 0 ignored |
| final1108b | final production, earlier fixture | 0 | 3 PASS / 0 FAIL / 0 ignored |
| query1108final | final | 0 | 372 PASS / 0 FAIL / 21 ignored |
| alltargets1108 | final | 0 | compile/check, no test summary |
| runtime1108 | final | 0 | 45 PASS / 0 FAIL / 3 ignored |
| final1108c | final | 0 | 4 PASS / 0 FAIL / 0 ignored |
| public1108final | final | 0 | 9 PASS / 0 FAIL / 0 ignored |
| profile1108 | final | 0 | 1 PASS / 0 FAIL / 0 ignored |
| reg1108final-cont1107 | final | 0 | 6 PASS / 0 FAIL / 0 ignored |
| reg1108final-cont1102 | final | 0 | 5 PASS / 0 FAIL / 1 ignored |
| reg1108final-migration | final | 0 | 25 PASS / 0 FAIL / 0 ignored |
| reg1108final-inverse | final | 0 | 36 PASS / 0 FAIL / 0 ignored |
| reg1108final-checkpoint_compaction | final | 0 | 7 PASS / 0 FAIL / 0 ignored |

Campaigns overlap; all-target check is not test execution. Earlier stages not final certifications. Worker without crash env is a no-op, not an extra crash scenario. See COMMANDS.json for actual counts, completion timestamps, markers and command lines. Debug, supplied Rust, offline locked. Full workspace test suite and full release not run. Prior cont723 Forget baseline not repaired.
## R05 — Memory / complexity
Final allocator-aware debug phase sample (directory, 768+768, 1 exact insert): factorized fiber update 31,587 ns, persistent 16 B + value 80 B requested; complete graph preflight 197,261 ns, persistent 2752 B + value 80 B = 2832 B; native exact candidate phase 1,093,336 ns, persistent 4232 B, native 5600 B, physical 2021 B, metadata 384 B, value 128 B = 12365 B. Ordered residual 359,541 ns, requested 1165 B across instrumented domains. Residual fence phase 6,192,226 ns including journal/placement/publication, journal requested 22438 B; not isolated FIFO hold. Three-profile test harness peak RSS 62356 KiB (includes independent oracle). Full domain alloc/grow/free/live/peak counters for measured phases in PROFILE.txt; nested phases overlap, std Arc/BTreeMap/Vec allocations outside domains, no total heap bound. Nine final rolling-prefix writer elapsed samples 2.385–5.505 ms, not p99, no matched comparison. No claim on universal tail latency or fsync bound. Existing logical credits unchanged, not dirty bytes.
## R06 — SQLite
N4096 NOT RUN this CONT, no release comparison. CONT1107 NOT RUN; last complete CONT1102 16/31 median, 12/31 all paired. User priority zero downtime; no invented ratios. 31-row diagnostic table in SQLITE_N4096.md and next handoff.
## R07 — OFFICIAL PASS653 MAP (MUST PRESERVE ALL SEVEN)
| Gate | Before | After | Evidence of change |
|---|---:|---:|---|
| Finite Ingress | 7/7 | 7/7 | none |
| Recovery | 2/2 | 2/2 | none |
| Native Serving | 3/3 | 3/3 | none |
| Native Inverse | 11/11 | 11/11 | none |
| Replication | 4/4 | 4/4 | none |
| Default Database | 1/1 | 1/1 | none |
| SQLite ≤1.5× | 0/1 | 0/1 | none |
PASS653 6/7; B00–B12 0/13, B07 FAIL B10 OPEN, 11 PARTIAL. No gate promotion.
## R08 — Diagnostic progress (not normative)
## Diagnostic scenarios (not a new normative gate)
[x] Old immutable snapshot reads
[x] Concurrent source writes during target preparation
[x] Exact RowLocal causal catch-up (monotone scope)
[x] Atomic Physical/B1 publication
[x] Positive-credit admission (fixed-width scalar nonlinear incl global Count/Join, no materializations)
[x] Exhausted credit parks FIFO writer without losing ticket (ordinary and exact fanout)
[x] 1/4/16 writers (prior nonlinear + public integration)
[x] Concurrent migrations (prior verified scope; nonlinear-specific full race still open)
[x] Idempotent txid
[x] Stable-handle lineage / ABA
[x] Cold reopen three storage profiles
[x] Relation-only incremental model rules
[x] Incremental Γ I64 AntiJoin/Count
[ ] Arbitrary Query rewrite (factorized global Count/Join, general types, nonmonotone unary/RowLocal, arbitrary huge intermediates remain)
[ ] Mixed/object/inverse/group commit under positive-credit lease
[ ] Complete crash recertification of new lease (selective parked matrix see CONT1108 actual report; whole-chain/uncertain source COMMIT remain)
[ ] Proven bounded writer pause
13/17 diagnostic; PASS653 6/7 unchanged.
## R09 — Evidence
`docs/status/pass653/evidence/cont1108/`: COMMANDS.json, PROFILE.txt, REPRO.md, NEXT_DESIGN.md, ZERO_DOWNTIME.md, SQLITE_N4096.md, SOURCE_STATUS.patch, CUTOVER_SOURCE_HASHES.json, INTEGRITY.json, compact report. Prior evidence preserved. No cumulative raw logs, no target or binary.
## R10 — FILES / BUNDLE INTEGRITY
Source-only archive verification and final exact SHA/size in external R10. INTEGRITY.json records original hashes, file changes and reversible patch before seal.
## R11 — CLOSED THIS PASS / OPEN IMMEDIATE / DEFERRED / SUPERSEDED / PERFORMANCE BASELINES / NEXT PASS
CLOSED THIS PASS (scoped implementation, no official gate): exact ingress formation outside FIFO, rolling certified prefixes, global Count/Join factorization, parked selective residual SIGKILL. OPEN IMMEDIATE: arbitrary nonmonotone unary/RowLocal source preimage; variable types and arbitrary intermediate expansion, positive mixed/object/inverse/group lease; actual final unique touched-page/WAL work and bounded pause. DEFERRED: consuming batch and whole-chain/retention/replication/physical-deletion recertification; no guarantee omitted. SUPERSEDED: active general exact candidate formation under FIFO; explicit global Count/Join intermediate in supported graph. PERFORMANCE BASELINES: prior CONT1102 SQLite; current debug profile only. NEXT PASS: CONT1109 handoff, exact public chained nonlinear→unary→RowLocal, all 3 profiles and concurrent writers, independent cold order/identity oracle. No unsupported claim of liveness on all workloads.
## R12 — Wall clock / SQLite
Task began approximately 01:56 UTC; actual seal time in external report. SQLite NOT RUN. No gate promotion.
