# Stage 13 — sorted page-directory experiment

This experiment compares the complete independent Stage 12 implementation (`tools/cfmd_grounded_stage12_baseline`) with the Stage 13 `kernel-grounded-closure` production source. Both retain the same `GroundedMaintenance` API. The only production change is `crates/kernel-grounded-closure/src/maintenance.rs`.

Run offline with Rust 1.100:

```bash
export PATH=/path/to/rust-1.100/bin:$PATH
export CARGO_TARGET_DIR=/tmp/cfmd-stage13-target
cargo test --offline --locked -p kernel-grounded-closure --lib
cargo test --offline --locked --release -p kernel-grounded-closure --lib
cargo run --offline --release --manifest-path tools/cfmd_grounded_stage13_probe/Cargo.toml -- verify
cargo run --offline --release --manifest-path tools/cfmd_grounded_stage13_probe/Cargo.toml -- large
cargo run --offline --release --manifest-path tools/cfmd_grounded_stage13_probe/Cargo.toml -- sparse
cargo run --offline --release --features raw --manifest-path tools/cfmd_grounded_stage13_probe/Cargo.toml -- bench
cargo check --offline --locked -p kernel-query -p kernel-plan -p kernel-durability -p kernel-integration
cargo test --offline --release --manifest-path tools/cfmd_memory_stage13_admission/Cargo.toml
rustc --edition 2024 -O tools/cfmd_grounded_stage13_probe/src/bin/page_directory_bench.rs -o /tmp/page_directory_bench
/tmp/page_directory_bench
```

`cargo ... --features raw` disables the instrumented global allocator for time-only runs. Do not compare instrumented timings to raw timings. The benchmark source intentionally prints historical Stage 11 column names for one matrix; the first/second numeric positions are **Stage 12 / Stage 13**. Source-only ZIP contains no compiled binaries. See the Stage 13 report for negative performance evidence and OOM boundaries.
