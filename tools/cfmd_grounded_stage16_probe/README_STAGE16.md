# Stage 16 offline differential and retention probe

Stage 15 is independently compiled under `tools/cfmd_grounded_stage15_baseline` with its five sources copied unchanged from the Stage 15 ZIP. The production `kernel-grounded-closure` in `crates/` is Stage 16. The old Stage 14 baseline from the prior stage is retained separately. No network access is necessary.

```sh
cargo test --offline --locked -p kernel-grounded-closure --lib
cargo test --release --offline --locked -p kernel-grounded-closure --lib
cargo run --release --offline --locked --manifest-path tools/cfmd_grounded_stage16_probe/Cargo.toml -- verify
cargo run --release --offline --locked --manifest-path tools/cfmd_grounded_stage16_probe/Cargo.toml -- large
cargo run --release --offline --locked --manifest-path tools/cfmd_grounded_stage16_probe/Cargo.toml -- retention
cargo run --release --offline --locked --manifest-path tools/cfmd_grounded_stage16_probe/Cargo.toml -- coldwarm
cargo run --release --offline --locked --features raw --manifest-path tools/cfmd_grounded_stage16_probe/Cargo.toml -- coldwarm
```

Use a separate `CARGO_TARGET_DIR` outside the unpacked source-only archive. `verify` performs 66,000 exact differential states including 8,400 structural mutations and 66,000 COW snapshots. `large` verifies 32,768 atoms and 90 distant regions, including invalid updates. `retention` tests a giant cone of 8,192 atoms followed by five tiny cone invalidations. `coldwarm` measures 80 removals and 80 additions per fixture. The global allocation observer is thread-local for requested bytes and uses a total live byte delta to measure retained scratch after an explicit `release_recompute_cache()`. `--features raw` disables global allocation observation for CPU timings.

The non-`raw` allocator observer does not measure RSS. The retention policy is not an OOM guarantee. Raw series may have variable p95/p99.
