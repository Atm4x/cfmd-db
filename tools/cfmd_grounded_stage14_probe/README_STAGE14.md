# Stage 14 — reproducible local-slot CSR experiment

From ZIP root, with offline Rust 1.100 (or Rust 1.98.1 for the MSRV check):

```
cargo test --offline --locked -p kernel-grounded-closure --lib
cargo test --offline --locked --release -p kernel-grounded-closure --lib
cargo run --offline --release --manifest-path tools/cfmd_grounded_stage14_probe/Cargo.toml -- verify
cargo run --offline --release --manifest-path tools/cfmd_grounded_stage14_probe/Cargo.toml -- large
cargo run --offline --release --manifest-path tools/cfmd_grounded_stage14_probe/Cargo.toml -- sparse
cargo run --offline --release --features raw --manifest-path tools/cfmd_grounded_stage14_probe/Cargo.toml -- coldwarm
cargo check --offline --locked -p kernel-query -p kernel-plan -p kernel-durability -p kernel-integration
```

Recommended: `export CARGO_TARGET_DIR=/tmp/cfmd_stage14_target` so the unpacked source tree stays source-only. No external crates or network required.

* `verify`: 66,000 exact Stage 13 ↔ Stage 14 states, 8,400 structural patches, snapshots and full-solve live oracle.
* `large`: 32,768 atoms and 90 distant dependent regions, invalid atomic updates.
* `sparse`: per-thread GlobalAlloc counted on 120 toggles; requested bytes, not RSS.
* `coldwarm`: separates cold deletion from 80 warm deletion and 80 warm addition times; `--features raw` disables allocation instrumentation. Pin CPU for more comparable runs: `taskset -c 0 ...` if CPU 0 is available.

Prior Stage 13 implementation is copied to `tools/cfmd_grounded_stage13_baseline/src`, so it is not an alias to the modified production code. Original Stage 13 tools and historical code were not altered. Complete results: `docs/status/pass653/memory-rnd-stage14/evidence/`. Main report: `docs/status/pass653/memory-rnd-stage14/REPORT.md`. Only production source delta is `crates/kernel-grounded-closure/src/maintenance.rs`.
