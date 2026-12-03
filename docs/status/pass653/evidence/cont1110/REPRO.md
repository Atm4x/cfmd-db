# Reproduce CONT1110
Rust 1.100.0 supplied offline tar; cargo --offline --locked. CARGO_BUILD_JOBS=3 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0.
```
cargo test --offline --locked -p kernel-query --lib
cargo test --offline --locked -p kernel-durability --lib carrier -- --test-threads=1
cargo test --offline --locked -p kernel-plan --lib cont1110_nonmonotone_historical -- --nocapture
CFMD_ALLOC_PHASES=1 CFMD_HISTORY1055_AUDIT=1 cargo test --offline --locked -p kernel-plan --lib cont1110_nonmonotone_historical -- --nocapture
cargo test --offline --locked -p cfmd --test cont1086_online_migration -- --test-threads=1
cargo check --workspace --all-targets --offline --locked
```
Other regression filters in COMMANDS.json are direct final production kernel-plan test binary invocations, sequential within the regression campaign. Gamma used a byte-identical copy of the binary to avoid concurrent rebuild replacement. Public finite and reference campaigns use cargo test -p cfmd --test cont1042_finite_ingress and --test cont532_reference_composition respectively, offline locked, test-threads=1. Worker no-env test entry is not an extra crash scenario. Intermediate failures/terminated tests recorded separately. Full suite not claimed.
