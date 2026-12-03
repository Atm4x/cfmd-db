# Repro
Rust 1.100.0, offline locked. Run builds sequentially on memory-limited machines:
```sh
export CARGO_BUILD_JOBS=1 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
cargo test --offline --locked -p kernel-plan --lib --features allocation-probe cont1127 -- --nocapture --test-threads=1
cargo test --offline --locked -p kernel-plan --lib --features allocation-probe cont1126 -- --nocapture --test-threads=1
cargo test --offline --locked -p kernel-query --lib
cargo check --offline --locked --workspace --all-targets
cargo test --offline --locked -p cfmd --test cont1086_online_migration
cargo build --offline --locked --release -p cfmd --example cont1051_scalar_effect_probe --example cont1061_gamma_bag_probe
```
Run old/new allocation-probe executables with `CFMD_ALLOC_PHASES=1` and `--exact tests::cont1126_large_active_join --nocapture --test-threads=1`; new triple fixture `tests::cont1127_large_active_product`. Heaptrack record and print, strace -f -c. N4096 SQLite matrix tools in `tools/cont100_sqlite_gate`: 4 pairs, 8 cycles, 2 warmups, CPU0, isolated. See actual logs/statuses; unfinished command not a PASS.
