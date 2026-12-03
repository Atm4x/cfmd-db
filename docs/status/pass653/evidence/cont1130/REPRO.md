# Reproduction
Rust 1.100.0 offline locked toolchain supplied by user. From source root:

```sh
export CARGO_BUILD_JOBS=2 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
cargo test --offline --locked -p kernel-plan --lib --features allocation-probe cont1130 -- --nocapture --test-threads=1
cargo test --offline --locked -p kernel-plan --lib --features allocation-probe cont1129 -- --nocapture --test-threads=1
cargo check --offline --locked --workspace --all-targets
cargo test --offline --locked -p kernel-query --lib -- --test-threads=2
cargo build --offline --locked --release -p cfmd --example cont1051_scalar_effect_probe --example cont1061_gamma_bag_probe
```

Use test binary for Heaptrack and strace, `CFMD_ALLOC_PHASES=1` for domain measurements. Profile N4096 `tests::cont1130_large_nary_payload_publication` and matched historical `tests::cont1128_large_binary_payload_publication`. Profiler bundle SHA256 74ce93964ce3830164f2fad0c3eb8e6d7b0703df753684922361ade209de4e4f; extracted debs without changing system libc. Test/compile/profile overlap, no isolated latency comparisons. Raw logs, test exits and R&D prototype in separate evidence ZIP. SQLite scalar/Gamma only accepted if both release binaries and full isolated N4096 AB/BA matrices complete.
