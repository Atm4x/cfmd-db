# Reproduce
Rust 1.100.0 from attached tar; offline locked. PATH=/tmp/r1130/bin:$PATH; CARGO_TARGET_DIR=/tmp/target1132; CARGO_BUILD_JOBS=1; CARGO_PROFILE_DEV_DEBUG=0; CARGO_PROFILE_TEST_DEBUG=0.

`cargo check --offline --locked -p kernel-plan`
`cargo test --offline --locked -p kernel-plan --lib cont1132_ -- --test-threads=1`
`cargo check --offline --locked --workspace --all-targets`
See COMMANDS.json and raw logs for actual commands and completed runs. Apply OWNED.patch to original CONT1131 and verify SOURCE_HASHES.json.
