# Stage 15 offline probe

Stage 14 is independently compiled from `tools/cfmd_grounded_stage14_baseline`; Stage 15 is the active `crates/kernel-grounded-closure`. No network access or registry dependencies are required. The local package is excluded from the root workspace.

Run from ZIP root, with the provided Rust 1.100 toolchain on `PATH`:

```sh
cargo test --offline --locked -p kernel-grounded-closure --lib
cargo test --release --offline --locked -p kernel-grounded-closure --lib
cargo run --release --offline --locked --manifest-path tools/cfmd_grounded_stage15_probe/Cargo.toml -- verify
cargo run --release --offline --locked --manifest-path tools/cfmd_grounded_stage15_probe/Cargo.toml -- large
cargo run --release --offline --locked --manifest-path tools/cfmd_grounded_stage15_probe/Cargo.toml -- coldwarm
cargo run --release --offline --locked --features raw --manifest-path tools/cfmd_grounded_stage15_probe/Cargo.toml -- coldwarm
cargo check --offline --locked -p kernel-query -p kernel-plan -p kernel-durability -p kernel-integration
```

`--features raw` disables the global allocation counter for unbiased latency measurements. The `verify` probe checks 66,000 exact differential states, including 8400 structural patches, COW snapshots and a full solve live-set oracle. `large` exercises 32768 atoms and 90 remote regions. `coldwarm` measures 160 alternating removals/additions per fixture. Evidence includes seven independent pinned raw CPU process runs and three instrumented runs.

Observational equivalence includes *chosen witnesses*, *ranks* and *work statistics*, not just live atoms. Randomized `HashSet` iteration does not determine execution order: Stage 15 only uses hash membership and explicitly sorts affected atoms before processing rules.

The BTreeSet used for direct invalidation sources remains, and permanent persistent certificate and witness indices still allocate. Stage 15 does not claim universal zero-alloc or OOM atomicity.
