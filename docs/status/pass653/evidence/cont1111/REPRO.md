# Reproduce CONT1111
Supplied Rust 1.100.0; cargo --offline --locked; CARGO_BUILD_JOBS=3 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0.
```
cargo test --offline --locked -p kernel-query --lib -- --test-threads=3
cargo test --offline --locked -p kernel-plan --lib cont1111 -- --nocapture --test-threads=1
CFMD_ALLOC_PHASES=1 cargo test --offline --locked -p kernel-query --lib cont1111 -- --nocapture --test-threads=1
cargo check --offline --locked --workspace --all-targets
cargo test --offline --locked -p cfmd --test cont1086_online_migration -- --test-threads=1
```
Regression filters recorded in COMMANDS.json use final kernel-plan binary, sequentially on a byte-identical copy if concurrent rebuilds occur. Profile query binary and plan sample (if run) via `/usr/bin/time -v`, CFMD_ALLOC_PHASES=1. Intermediate builds and terminated tests are listed separately. Full workspace test suite not run.
