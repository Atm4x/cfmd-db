# CFMD real-contour allocation probe (Stage 3, Rust 1.100)

This is a **standalone, non-workspace** instrumented executable, not a production crate. Unsafe code is limited to the diagnostic GlobalAlloc delegating to System. Nothing changes the production workspace's `unsafe_code = "forbid"` invariant. The probe uses actual `kernel-fixpoint` and `kernel-types` APIs. The baseline crate holds byte-for-byte CONT880 `kernel-fixpoint` sources for differential correctness and A/B timing.

Run offline from the CFMD archive root with Rust 1.100 toolchain installed (set RUSTC to the exact offline rustc):

```
RUSTC=/path/to/rustc /path/to/cargo run --offline --release --manifest-path tools/cfmd_memory_probe/Cargo.toml --bin cfmd-memory-contour-probe
RUSTC=/path/to/rustc /path/to/cargo run --offline --release --manifest-path tools/cfmd_memory_probe/Cargo.toml --bin differential
RUSTC=/path/to/rustc /path/to/cargo run --offline --release --manifest-path tools/cfmd_memory_probe/Cargo.toml --bin perf_compare
```

WARNING: the allocation observer is **thread-local** and only tracks GlobalAlloc in the calling thread. It cannot see direct `System`, FFI malloc, mmap, OS allocators, or child-thread allocations. It does not provide precise peak-live ownership or call-site attribution. Values reported as `alloc_bytes` are *requested bytes*, not RSS or allocation overhead. All benchmarks are *isolated synthetic fixtures over genuine CFMD functions*. Baseline vs scratch timing should be rerun on target hardware with stable load; do not extrapolate to whole-CFMD speed.

Do not use this diagnostic GlobalAlloc in production. Do not hard-reject arbitrary allocations from GlobalAlloc: infallible standard containers can terminate the process on OOM. Use fallible interfaces or a preadmission protocol instead.

Memory-risk patch: `docs/status/pass653/memory-rnd-stage3/CFMD_CONT880_FIXPOINT_SCRATCH_REUSE.patch`. It reuses DFS stacks and component vector in `cyclic_live_atoms`, preserving algorithm, visible output and original upstream cargo MSRV. It does NOT introduce Allocator API in production. Other crates are unmodified.
