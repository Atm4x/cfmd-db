# CONT1124 reproduction

Rust 1.100.0, offline locked vendor. Original archive SHA256 e51d5f37675e7ef4f24a48b53160e714cca33722894dfb6ec70c7b9468076f57.

From source root, set PATH to supplied toolchain; CARGO_BUILD_JOBS=2, CARGO_PROFILE_DEV_DEBUG=0, CARGO_PROFILE_TEST_DEBUG=0, external target dir.

```sh
cargo test --offline --locked -p kernel-query --lib -- --test-threads=2
cargo test --offline --locked -p kernel-plan --lib --features allocation-probe cont1124 -- --nocapture --test-threads=1
cargo test --offline --locked -p kernel-plan --lib --features allocation-probe cont1123 -- --nocapture --test-threads=1
cargo test --offline --locked -p kernel-plan --lib --features allocation-probe cont1122 -- --nocapture --test-threads=1
cargo check --offline --locked --workspace --all-targets
cargo test --offline --locked -p kernel-durability --lib -- --test-threads=1
cargo test --offline --locked -p cfmd --test cont1086_online_migration -- --test-threads=1
CARGO_INCREMENTAL=0 CARGO_PROFILE_RELEASE_DEBUG=0 cargo build --offline --locked --release -p cfmd --example cont1051_scalar_effect_probe --example cont1061_gamma_bag_probe
```

External profiler package SHA256 `74ce93964ce3830164f2fad0c3eb8e6d7b0703df753684922361ade209de4e4f`; Heaptrack/Strace same hot-group fixture `tests::cont1112_rolling_credit_hot_group`, previous weighted Bag fixture and new direct large fixture. Raw evidence separate. SQLite matrix `public_matrix1051.py` (effects) and `gamma_bag_matrix1061.py`, N4096, four pairs, eight cycles, two warmup, CPU0; isolate from compile/test/profile. Baseline historical CONT1123 compact JSON; no same-environment old binary remeasurement. Commands and exit files in raw evidence; absent exit means incomplete, not PASS.

CONT1124 retains CFCO1123. ExactDelta Blocker publication avoids repeated rows until explicit enumeration. Same-relation direct I64Exact Bag passthrough reuses causal chronology through validated physical image and shared B1 on replay. Broader product lineage remains open.
