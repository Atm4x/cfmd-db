# CONT1125 reproduction

Rust 1.100.0, offline locked vendor. Original archive SHA256 951cfc71e14e3ef838fd3fdbfd58bfd57678ab7d8213b139db8caf9884bfed9d.

From source root, set PATH to supplied toolchain; CARGO_BUILD_JOBS=2, CARGO_PROFILE_DEV_DEBUG=0, CARGO_PROFILE_TEST_DEBUG=0, external target dir.

```sh
cargo test --offline --locked -p kernel-query --lib -- --test-threads=2
cargo test --offline --locked -p kernel-plan --lib --features allocation-probe cont1125 -- --nocapture --test-threads=1
cargo test --offline --locked -p kernel-plan --lib --features allocation-probe cont1123 -- --nocapture --test-threads=1
cargo test --offline --locked -p kernel-plan --lib --features allocation-probe cont1122 -- --nocapture --test-threads=1
cargo check --offline --locked --workspace --all-targets
cargo test --offline --locked -p kernel-durability --lib -- --test-threads=1
cargo test --offline --locked -p cfmd --test cont1086_online_migration -- --test-threads=1
CARGO_INCREMENTAL=0 CARGO_PROFILE_RELEASE_DEBUG=0 cargo build --offline --locked --release -p cfmd --example cont1051_scalar_effect_probe --example cont1061_gamma_bag_probe
```

External profiler package SHA256 `74ce93964ce3830164f2fad0c3eb8e6d7b0703df753684922361ade209de4e4f`; Heaptrack/Strace same hot-group fixture `tests::cont1112_rolling_credit_hot_group`, previous weighted Bag fixture and new direct large fixture. Raw evidence separate. SQLite matrix `public_matrix1051.py` (effects) and `gamma_bag_matrix1061.py`, N4096, four pairs, eight cycles, two warmup, CPU0; isolate from compile/test/profile. Baseline historical CONT1124 compact JSON; no same-environment old binary remeasurement. Commands and exit files in raw evidence; absent exit means incomplete, not PASS.

CONT1125 adds CFBL1125 pristine exact Direct AntiJoin/Difference checkpoint and class-local B1 product birth rank/select. CFCO1123 remains the explicit weighted-history variant. RowLocal transport validates independent recovered B1 order. Full Factor Bag runtime and global order are open.
