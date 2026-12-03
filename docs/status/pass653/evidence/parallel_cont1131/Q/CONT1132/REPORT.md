# CONT1132 MAIN/Q — constraint graph

UTC start 2026-11-29T02:36:35+00:00; validation cutoff 2026-11-29T02:56:04.605335+00:00; elapsed 0:19:29.605335. Packaging follows cutoff. Shared baseline CONT1131 unchanged. PASS653 6/7, zero downtime 13/17.

## Changes
- Unified I64Exact equality graph with local exact constant/order predicates and sparse variable elimination; tree specialization retained inside same owner, no eager output or SQL fallback.
- CFJP1132 replaces CFJP1131; no backward compatibility. Immutable full/old frequencies share Arc. Prefix/fixed scratch remains.
- Seven existing Rust paths modified, one added; no I/H owned files or Legacy/Obsolete edited. CUTOVER and OWNED verified forward/reverse against exact baseline; GLUE empty.

## Actual checks
- Final target 7/7, 3240 independent FIFO transitions, 6480 signed sections, 24 migration configs x2, 15 SIGKILL; checked overflow, local self-role predicates, graph large. Current forged images 240 rejected in migration fixture.
- N4096 cycle: 68,719,476,736 occurrences, 34,359,738,368 births, 4096 ranges, checkpoint 491728 B; cold reopen and compaction.
- Workspace all-targets PASS; 10 completed regression filters, 70 passing test invocations (overlap with target tests), incomplete: reg-cont1121_.log; remaining filters not started. Full workspace/library tests not run.
- Heaptrack/strace complete; see PROFILE.md. No isolated latency A/B. No release or new SQLite matrix this iteration; last historical CONT1125 14/31 median <=1.5x.
- Union R&D only: 3750 scenarios, 58676 mass, 40126 prefix/fixed, 7500 signed checks.

## Open boundaries
Only scoped exact I64 equality graphs and local predicates, not arbitrary typed algebra. Sparse intermediate factor support and interaction of signatures may be Cartesian; no general sub-Cartesian computational bound or work-debt proof. Standard BTreeMap nodes still Global. Separate graph-specific independent historical WAL replay after pruning not verified. Nonzero-mass history reclamation open, H ownership. I/H patches not received. No gate promotion. See CONTRACT, INTEGRATION, NEXT_DESIGN and Q/NEXT_AGENT.md.
