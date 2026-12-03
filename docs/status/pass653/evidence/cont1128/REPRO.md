# Repro
Rust 1.100.0, offline locked; memory-limited compiler jobs=1.
```sh
export CARGO_BUILD_JOBS=1 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
cargo test --offline --locked -p kernel-plan --lib cont1128 -- --nocapture --test-threads=1
cargo test --offline --locked -p kernel-plan --lib cont1127 -- --nocapture --test-threads=1
cargo test --offline --locked -p kernel-plan --lib cont1126 -- --nocapture --test-threads=1
cargo test --offline --locked -p kernel-query --lib
cargo check --offline --locked --workspace --all-targets
```
See COMMANDS.json for completed actual exits. N4096 test: tests::cont1128_large_binary_payload_publication. Explicit coordinate and FIFO oracle: cont1128_binary_finite_history. Do not infer completed release matrix from this fixture.
