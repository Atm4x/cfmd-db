# CONT1133 — Ordered Union axes

Rust 1.100.0; source baseline CFMD_PASS653_Q_CONT1132_CONSTRAINT_GRAPH_SOURCE_ONLY_RUST100_2026-11-29.zip.

Production: ordered branch provenance, independent projected source columns and branch-local predicates, global quotient/FIFO across branch identities. Same payload chronology owner; CFJP1133 only. Current checkpoint verifies exact B1 geometry and qualified branch identity. No eager output materialization.

N4096: 67,108,864 occurrences / 16,777,216 distinct classes, 33,554,432 births / 8192 ranges, checkpoint 655576 bytes. Heaptrack 1,009,863 allocations, 31,435 temporary; peak heap 17.86 MB, RSS 98.73 MB. Not isolated latency comparison.

Target: 6/6 PASS, 12 migration configs x two materializations, 15 SIGKILL, 36 forged checkpoints rejected.

## Actual campaign statuses
- all-targets.log: exit 0
- kernel-query.log: exit 0; test result: ok. 383 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 11.33s
- reg-cont1125_.log: not completed at archive creation
- reg-cont1126_.log: exit 0; test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 1222 filtered out; finished in 5.61s
- reg-cont1127_.log: exit 0; test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 1222 filtered out; finished in 5.78s
- reg-cont1128_.log: exit 0; test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 1213 filtered out; finished in 17.58s
- reg-cont1129_.log: exit 0; test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 1220 filtered out; finished in 8.61s
- reg-cont1130_.log: exit 0; test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 1222 filtered out; finished in 16.90s
- reg-cont1131_tree.log: exit 0; test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 1218 filtered out; finished in 61.04s
- reg-cont1132_graph.log: exit 0; test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 1222 filtered out; finished in 105.14s
- union-domains.log: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1228 filtered out; finished in 3.52s
- union-final.log: exit 0; test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 1223 filtered out; finished in 6.95s
- union-profile-print.log: exit 0
- union-profile-record.log: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1228 filtered out; finished in 5.68s
- union-strace.log: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1228 filtered out; finished in 3.72s

## Reproduction
`cargo check --offline --locked --workspace --all-targets`; `cargo test --offline --locked -p kernel-plan --lib --features allocation-probe cont1133_union -- --nocapture --test-threads=2`. Rust 1.100; dev/test debug=0, jobs=1.

Limits: Union of product branches is not implemented; only union of linear branch inputs. No arbitrary typed closure, universal work bound or post-pruning historical proof. History retains input coordinates. No fresh release SQLite matrix. PASS653 6/7 and diagnostic 13/17 unchanged.
