# Stage24 bounded fallible COW page arena (Rust 1.100.0)

Experimental, source-only, fully safe page arena for paired `I64`/`Text` columns. It depends only on the unchanged Stage23 quota allocator crate. It does not replace `kernel-plan` or the production persistent vector.

## Mechanism

- `PageArena::try_new` quota-reserves fixed page/revision slot directories; every stored page uses quota-backed `Vec<i64>`, `Vec<TextSpan>`, and `Vec<u8>`.
- A revision owns one quota-backed vector of stable page slot IDs. A historical pin increments an existing revision's pin count; pinning does not allocate or copy row payloads.
- `prepare_swap_remove` builds a fallible candidate page-directory vector plus at most two modified pages. Original versions and page refcounts do not change until commit; invalid row, missing slots, quota denial or cancellation leave the published revision intact.
- `PreparedDelete::commit` transfers the staged pages and directory into preallocated slots, publishes the new version ID, and reclaims the old unpinned version. It requests no new quota allocation. Stale revision IDs are rejected via generation tags.
- Text buffers are compacted **within touched pages only**, so the semantics match positional swap-delete but allocation and reclamation behavior differ from Stage23's non-compacting deep-copy baseline.

## Constraints

The arena is bounded: `max_pages` and `max_revisions` are quota-reserved at construction. Holding historical snapshots retains replaced pages; exhaustion returns `ArenaError::Capacity` before publication. For `h` historical versions with at most `P` pages each, provisioning `(h+1)*P+2` page slots and `h+2` revision slots is a conservative upper bound for one in-flight delete. The present implementation linearly scans the page-slot directory for free slots and copies the O(P)-sized page-ID vector during prepare. Neither operation is yet an asymptotically ideal persistent directory.

No `unsafe` is used by this new crate. Its Stage23 quota allocator has a narrow `unsafe impl Allocator` over `System`. Quota refusal and injected `AllocError` are not an OS-OOM recovery guarantee. Concurrent writers, process-wide allocations, third-party destructors, production `Arc`/`BTree` structures, and multiple independent typed columns are outside the demonstrated contract.

## Reproduce

```sh
export PATH=/path/to/rust-1.100.0/bin:$PATH
export CARGO_TARGET_DIR=/tmp/cfmd-stage24-target
cargo test --offline --locked --manifest-path tools/cfmd_memory_stage24_arena/Cargo.toml
cargo test --offline --locked --release --manifest-path tools/cfmd_memory_stage24_arena/Cargo.toml
cargo run --offline --locked --release --manifest-path tools/cfmd_memory_stage24_arena/Cargo.toml --bin bench
cargo run --offline --locked --release --manifest-path tools/cfmd_memory_stage24_arena/Cargo.toml --bin bench_churn
```

Run from the workspace root to activate vendored Cargo sources. `taskset -c 0` was used for independent benchmark processes on the measured host. Reports and raw CSVs reside in `docs/status/pass653/memory-rnd-stage24/evidence`.
