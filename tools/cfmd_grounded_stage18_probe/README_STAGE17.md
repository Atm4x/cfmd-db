# Stage 17 independent differential and allocation probe

`cargo run --release --offline --locked --manifest-path tools/cfmd_grounded_stage17_probe/Cargo.toml -- verify` performs 66,000 exact Stage 16 direct-vs-Stage 17 prepared/committed comparisons (8,400 structural patches) including rank/witness/work-stat and full live-set oracle, plus 66,000 COW checks.

`... -- transactions` reports 19 observations each for original direct, Stage 17 direct, Stage 17 preparation, commit, and snapshot cloning, with instrumented GlobalAlloc. Use `--features raw` to remove allocator instrumentation for CPU-only measurements. `-- cow` isolates direct deletion with/without held COW snapshots. Thread-local allocation calls/bytes are not RSS.

Source of the frozen Stage 16 baseline is `../cfmd_grounded_stage16_baseline`.
