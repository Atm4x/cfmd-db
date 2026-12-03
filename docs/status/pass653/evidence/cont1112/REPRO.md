# Reproduce CONT1112
Supplied Rust 1.100.0; cargo --offline --locked; CARGO_BUILD_JOBS=4 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0.
```
cargo test --offline --locked -p kernel-plan --lib cont1112 -- --nocapture --test-threads=1
cargo test --offline --locked -p kernel-plan --lib cont1106_private_graph_stable_placement_and_cold_fifo -- --nocapture --test-threads=1
CFMD_MIGRATION_TIMING1112=1 CFMD_ALLOC_PHASES=1 cargo test --offline --locked -p kernel-plan --lib cont1112_rolling_credit_hot_group -- --nocapture --test-threads=1
cargo test --offline --locked -p cfmd --test cont1086_online_migration -- --test-threads=1
cargo check --offline --locked --workspace --all-targets
```
Other final regression filters and actual intermediate status in COMMANDS.json. Binary copies isolate test subprocesses from parallel Cargo rebuilds. Full workspace test suite not run. Test timings are debug and profiling may perturb timings.
