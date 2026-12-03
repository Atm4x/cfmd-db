# Repro — Rust 1.100.0, offline locked vendor

```sh
export CARGO_BUILD_JOBS=1 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
cargo test --offline --locked -p kernel-plan --lib --features allocation-probe cont1129 -- --nocapture --test-threads=1
cargo test --offline --locked -p kernel-plan --lib --features allocation-probe cont1128 -- --nocapture --test-threads=1
cargo check --offline --locked --workspace --all-targets
CARGO_PROFILE_RELEASE_DEBUG=0 cargo build --offline --locked --release -p cfmd --example cont1051_scalar_effect_probe --example cont1061_gamma_bag_probe
```
Direct test binary from Cargo output used for filtered regressions and profile. `CFMD_ALLOC_PHASES=1`, Heaptrack and strace from supplied rust-huge-profiler.zip SHA 74ce93964ce3830164f2fad0c3eb8e6d7b0703df753684922361ade209de4e4f, extracted rather than replacing system libc. Target fixture `tests::cont1129_large_keyless_payload_publication`, matched visible fixture `tests::cont1128_large_binary_payload_publication`. Release matrix only considered complete with both independent oracles and all four paired AB/BA runs. See COMMANDS.json and raw evidence for actual exits.
