# Reproduce CONT1113
Use supplied Rust 1.100.0, offline locked. CARGO_BUILD_JOBS=2 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0, 4 GiB container.
```
cargo test --offline --locked -p kernel-durability --lib cont109 -- --nocapture --test-threads=1
cargo test --offline --locked -p kernel-plan --lib cont1113 -- --nocapture --test-threads=1
cargo test --offline --locked -p kernel-plan --lib cont1112 -- --nocapture --test-threads=1
CFMD_MIGRATION_TIMING1112=1 CFMD_ALLOC_PHASES=1 cargo test --offline --locked -p kernel-plan --lib cont1112_rolling_credit_hot_group -- --nocapture --test-threads=1
cargo check --offline --locked --workspace --all-targets
cargo test --offline --locked -p cfmd --test cont1086_online_migration -- --test-threads=1
```
Copy test executables before crash matrices to prevent ENOENT during rebuild. Existing test filters in COMMANDS.json. External profiler extraction and commands in separate evidence archive README.md. Full workspace test suite not run. Injected stage failure is cfg(test)-only and not a real disk fault. Profiles on exact same test per pair, single observation, not timing benchmark.
