# H0018 — Durable local historical Carrier references
Recorded work-tree start UTC 2026-11-29T17:17:32+00:00, evidence cutoff 2026-11-29T17:37:06.060456+00:00, elapsed 1174 s. H 5/10, H06 4/6 (H06e partial), H09 7/8, H10 10/14; PASS653 6/7, zero downtime 13/17 unchanged. H0018 implements a local durable storage reference lifecycle for exact known Carrier owners at a direct relation-data policy boundary, using existing full-head checkpoint publication and the original generation retention authority. Three profiles validated, independent reference identities, exact source revalidation on cold open, ABA/stale release, multiple references and final physical generation reclamation. 42 new SIGKILL cases (acquisition/release). Native CFJP/B1 rowless issuance and transfer, selective FIFO liveness and coordinated Q/I remain open; H06e is PARTIAL, not a closed H06 criterion.
Final H0018 storage tests: 3 harness tests including worker stub; 3 lifecycle profiles, 42 real acquisition/release SIGKILL scenarios. Forged payload rejected before publication on each profile; missing original CFNA causes actual directory cold-open rejection. Prior H-suite PASS (28 harness tests, prior 137 scenarios rerun). Workspace all-targets PASS. Initial compiler errors (unstable allocator map, missing initializers, mutable borrow), reserved keyword in test and wrong .cfmw path in first test fixed before final targeted test. No full workspace test-suite, physical power loss, native CFJP reference integration, or full FIFO coordinate erasure claimed. Existing trusted root assumption. Patch verification in PATCH_VERIFICATION.md. No push.

## Executions
- check: exit 101; no test summary
- check2: exit 0; no test summary
- final-boundary-regression: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 711 filtered out; finished in 0.04s
- final-historical-regressions: exit 0; test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 702 filtered out; finished in 0.42s
- final-pins: exit 0; test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 709 filtered out; finished in 1.18s
- final-pins2: exit 0; test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 709 filtered out; finished in 0.86s
- final-reg-cont1113_failed_stage_does_not_promote_private_prefix: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1243 filtered out; finished in 2.29s
- final-reg-cont1113_rolling_refund_crash: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1243 filtered out; finished in 10.20s
- final-reg-cont1118_mixed_crash_matrix: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1243 filtered out; finished in 4.17s
- final-reg-cont1119_graph_mixed_crash_matrix: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1243 filtered out; finished in 4.22s
- final-reg-cont1123_direct_bag_crash_matrix: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1243 filtered out; finished in 2.76s
- final-reg-cont1123_direct_difference_union_migration: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1243 filtered out; finished in 4.39s
- final-reg-cont1131_tree_archived_lineage: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1243 filtered out; finished in 0.07s
- final-reg-cont1131_tree_crash_matrix: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1243 filtered out; finished in 3.95s
- final-reg-cont1131_tree_passthrough_migration: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1243 filtered out; finished in 9.53s
- final-reg-cont1131_tree_transformed_migration: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1243 filtered out; finished in 20.88s
- final-reg-cont370_rowless_uncertain_durable_commit_fail_stops_serving: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1243 filtered out; finished in 0.01s
- final-reg-cont561_single_file_native_serving_pre_ack_wal_kill_recovers_uncertain_commit: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1243 filtered out; finished in 0.06s
- final-suite: exit 0; test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 1216 filtered out; finished in 37.11s
- final-workspace: exit 0; no test summary
- pins: exit 101; no test summary
- pins2: exit 101; test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 709 filtered out; finished in 0.02s
- pins3: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 709 filtered out; finished in 0.09s
