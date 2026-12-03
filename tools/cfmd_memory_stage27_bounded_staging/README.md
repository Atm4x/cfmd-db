# Stage 25 — bounded two-level COW page directory

Isolated Rust 1.100.0-only experiment. The existing Stage 24 and production CFMD code are unchanged.

The parent revision contains a quota-backed root vector of directory chunk IDs. Each directory chunk holds at most 64 page IDs. Both chunks and data pages have bounded preallocated slot arenas with O(1) freelists. A prepared delete clones the root vector and at most two affected directory chunks, and prepares up to two new payload pages. A `commit` installs the private allocations, updates refcounts, publishes the revision ID, and releases unpinned obsolete revisions, with zero new quota allocation requests. Historical snapshots pin a version ID in O(1). Every preparation failure rolls back without modifying the published root.

This is deliberately **not** a full logarithmic-depth persistent radix tree: directory changes copy O(P/64+64) IDs at worst for P data pages. It is also not a multicolumn general-purpose engine, not physical OOM recovery, not an OS RSS measurement, and not a substitute for bounded slot provisioning. All memory allocations in the transaction's owned page buffers, per-chunk buffers, root vector and slot arena construction are routed through `Quota`; this allocator is a logical admission limit, not a physical reservation guarantee.

## Reproduce

From the workspace root using Rust 1.100.0:

```sh
cargo test --offline --locked --manifest-path tools/cfmd_memory_stage25_radix_arena/Cargo.toml --lib
cargo test --offline --locked --release --manifest-path tools/cfmd_memory_stage25_radix_arena/Cargo.toml --lib
cargo run --offline --locked --release --manifest-path tools/cfmd_memory_stage25_radix_arena/Cargo.toml --bin bench_ab -- verify
cargo run --offline --locked --release --manifest-path tools/cfmd_memory_stage25_radix_arena/Cargo.toml --bin bench_ab -- bench
cargo run --offline --locked --release --manifest-path tools/cfmd_memory_stage25_radix_arena/Cargo.toml --bin bench_ab -- churn
```

5 pinned raw series and the measured A/B summary are in `docs/status/pass653/memory-rnd-stage25/evidence`.
