# PASS653 — mandatory per-CONT report and next-agent contract

**Binding to this source ZIP:** `docs/status/PASS653_GLOBAL_ROADMAP.md` and seven `GATE_*.md` files. The same paths must survive in **every new source-only archive**. Do not replace them with a standalone handoff or discard them during ZIP repackaging.

## Start-of-CONT checklist (mandatory)

1. Confirm the received source ZIP SHA-256 against previous handoff. Unpack; compare every original source file and inspect versioned roadmap files. No external repository is required.
2. Read `PASS653_START_HERE.md`, `docs/status/PASS653_GLOBAL_ROADMAP.md`, `WORK_ITEMS.tsv`, the active `GATE_*.md`, previous CONT report/handoff, evidence matrix, then available normative specs. When a normative doc is unavailable, mark `MISSING`, do **not** infer its contents.
3. Select **one or a tightly coupled group of existing task IDs**. Record both the official gate count and task-level status before modifications. Reuse old implementations from evidence, including 1xx–6xx, after inspecting actual symbol/callers.
4. Do not create a new 7xx/8xx helper by default. Show the production/public call-chain being changed, relevant test/oracle, expected gate impact and stop condition. Implement in active files only; do not touch unused Legacy/Obsolete.
5. Use tests only when actually run; carry ignored/failed/skipped counts and process-kill evidence separately. Rust-only as relevant; do not build dotnet in Unity.
6. Repack the **full source ZIP including these docs**, a reversible patch, report and next handoff. Re-run archive CRC/byte comparison and patch both directions. Explicitly record anything incomplete.

## Required report headings (verbatim)

### СЛЕДОВАТЬ ПЛАНАМ / FOLLOW PLANS
- `docs/status/PASS653_GLOBAL_ROADMAP.md` version and source ZIP SHA-256.
- Active `docs/status/pass653/GATE_*.md` and `WORK_ITEMS.tsv`.
- Plan deviation? If yes: failed case, affected task ID, changed acceptance and reason; otherwise `NONE`.

### ТЕКУЩИЙ ПЛАН / CURRENT PLAN
- Gate, exact task ID(s), owner source file(s), true public/production call-path, intended final observable effect.
- Previous task status → new task status; do not use fictional completion percentages.

### ПРОГРЕСС / REAL PROGRESS
- `CLOSED THIS CONT`: task ID, concrete implementation/test proof, not merely a read-only test.
- `EXISTING REUSED`: method and path, previous tests; do not count as newly developed.
- `BLOCKED/OPEN`: exact task and missing falsifiable proof.
- `NEXT`: exactly named task and pass/fail acceptance executable.

### OFFICIAL PASS653 MAP (MUST PRESERVE ALL SEVEN)

| Gate | Before | After | Evidence of change |
|---|---:|---:|---|
| Finite Ingress | 6/7 | 6/7 | none unless certified |
| Recovery | 1/2 | 1/2 | none unless certified |
| Native Serving | 2/3 | 2/3 | none unless certified |
| Native Inverse | 10/11 | 10/11 | none unless certified |
| Replication | 3/4 | 3/4 | none unless certified |
| Default Database | 0/1 | 0/1 | none unless certified |
| SQLite ≤1.5× | 0/1 | 0/1 | none unless certified |

These numbers are the CONT741 baseline: later reports must use the **last verified** official state. A gate changes only with a closure certificate pointing at exact original denominator/provenance and actually executed public tests. Never add task IDs into the numerator.

### LEDGER — GOAL / SELECTED IMPLEMENTATION / IMPLEMENTED
- The semantic contract, approved architecture, and exact shipped code; explain any missing features honestly.

### TESTS / HOSTILE VERIFICATION / PERF
- Each actual command, exit code, run timestamp, executed/ignored/failed, topology and backend. Separate prior baseline from current execution.
- `SIGKILL whole-chain` vs `SIGKILL selective` MUST be separate; physical deletion after compaction is an independent obligation.
- For SQLite: matched workload/SQLite flags/profiles, exact correctness and ABBA measurements. Never infer ≤1.5× from a microbenchmark.

### FILES / BUNDLE INTEGRITY
- Source ZIP SHA-256, original-entry byte equality, exact modified+added+removed files, patch forward/reverse outcome, exclusions, size, no `target/`.

### CLOSED THIS PASS / OPEN IMMEDIATE / DEFERRED / SUPERSEDED / PERFORMANCE BASELINES / NEXT PASS
- One explicit item per category, even if `NONE`.

## Mandatory per-CONT SQLite operation checklist (user requirement)
For **every CONT**, put the complete 31-row N=4096 comparison table at the end of the final chat response. Do not show other sizes in chat; select internal measurement sizes as useful and retain any additional tables in the report/evidence. Use the exact previous/current CONT identifiers as headers, not generic "old/new"; 31 rows in each, same stable operation order below. Example `| Операция, 4096 строк | CONT1077 | CONT1078 |`, values `0,03×`, `2,18×`; mark the current status `[x]` if its **unrounded** median matched CFMD/SQLite ratio is ≤1.5, otherwise `[ ]`. Do not reorder or omit slow/failed scenarios. The current result must come from the actual completed frozen scalar/Γ AB/BA diagnostics, with the independent oracle, matched SQLite settings, exact size/pairs/cycles/warmup. If unavailable, `NOT RUN`/`FAIL` (never substitute a previous ratio, microbench or an invented value). Report count median ≤1.5 and all paired ratios ≤1.5 separately; a rounded display of 1,50× may fail. Keep raw precision and pair ranges/measurement identity in compact evidence; do not mistake diagnostic status for official B07 closure. Record regressions and favorable changes, retain outliers, separate previous campaign comparisons from same-run matched comparisons. Generate the table mechanically using `tools/cont100_sqlite_gate/scenario_checklist1068.py`; pass exact previous/current CONT labels and previous compact summary. Carry the current N=4096 31-row summary (and other measured sizes if available) forward in the next-agent prompt and compact evidence. Fixed order below (identical across sizes and future CONTs):

1. Γ/Bag historical admission
2. Γ/Bag historical right
3. Γ/Bag historical left
4. Γ/Bag receipts
5. Delta
6. Γ/Bag final antijoin
7. Γ/Bag seed
8. Γ/Bag historical join
9. Γ/Bag left scan
10. Γ/Bag final join
11. History
12. Γ/Bag right scan
13. Γ/Bag historical antijoin
14. Γ/Bag join
15. Retry
16. Γ/Bag antijoin
17. Delete
18. Γ/Bag mixed transaction
19. Insert
20. Update
21. Scalar mixed transaction
22. Redo
23. Inverse
24. Ordered top with ties
25. Filter
26. Scalar seed
27. Point
28. Watch init
29. Γ/Bag reopen
30. Historical point
31. Scalar reopen

## Stable task change protocol

- `EXISTING-CODE` → `INTEGRATED` only after inspecting *actual production/public callsite*.
- `OPEN` → `CLOSED-EVIDENCED` only after executing acceptance; optionally `BLOCKED` with a concrete counterexample.
- `OFFICIAL-ITEMIZATION-UNRECOVERED` stays visible until actual source provenance becomes available. It does **not** excuse endless read-only proofs.
- Adding a new task ID requires a reproducible failure of existing plan coverage, trace to normative requirement, ownership, dependency and a final test. Update this contract, main roadmap, gate doc and `WORK_ITEMS.tsv` **in the same CONT**. This is how to prevent surprise 100-CONT detours.

## Handoff invariant

Every successor must receive: full source-only ZIP (with roadmap + gate docs + evidence), patch, `CONTnnn_REPORT.md`, `CONTnnn_NEXT_AGENT_PROMPT.md`, checksums. Reading a separate chat history must not be necessary.
