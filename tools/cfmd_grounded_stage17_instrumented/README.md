# Isolated test-only allocation phase tracing

This independent copied crate is intentionally not the production `kernel-grounded-closure`: its separate test module installs a `GlobalAlloc` counting wrapper (uses unsafe solely in this diagnostic crate). Production CFMD's no-unsafe lint remains intact.

`cargo test --offline --locked --manifest-path tools/cfmd_grounded_stage17_instrumented/Cargo.toml --lib stage17_structural_preparation_allocation_phases -- --nocapture --test-threads=1`

`cargo test --offline --locked --manifest-path tools/cfmd_grounded_stage17_instrumented/Cargo.toml --lib stage17_deletion_allocation_phase_trace_cow_and_unique -- --nocapture --test-threads=1`

The source prefix of `src/maintenance.rs` exactly matches the Stage 17 production source; only an extra test-only diagnostic module is appended.
