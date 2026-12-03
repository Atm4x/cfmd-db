# Repro
Rust 1.100.0, offline locked. From source root, with toolchain in PATH:
```sh
export CARGO_BUILD_JOBS=2 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
cargo test --offline --locked -p kernel-plan --lib --features allocation-probe cont1126 -- --nocapture --test-threads=1
cargo test --offline --locked -p kernel-query --lib
cargo check --offline --locked --workspace --all-targets
cargo test --offline --locked -p cfmd --test cont1086_online_migration
cargo build --offline --locked --release -p cfmd --example cont1051_scalar_effect_probe --example cont1061_gamma_bag_probe
```
Run allocation-probe test executable with `CFMD_ALLOC_PHASES=1` and `--exact tests::cont1126_large_active_join --nocapture --test-threads=1`. Heaptrack record and print, strace -f -c on same fixture. Raw evidence contains actual statuses. SQLite matrix tools in `tools/cont100_sqlite_gate`: 4096, 4 pairs, 8 cycles, 2 warmups, CPU0, isolated.
