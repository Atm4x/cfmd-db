# CONT1156 — native source-issued B1 historical pins

Canonical V5. Rust 1.100.0 offline locked. UTC source-edit cycle start 2026-11-29T20:52:55+00:00, pre-packaging 2026-11-29T21:11:02.469515+00:00, elapsed 0:18:07.469515. Initial analysis preceded the recorded edit start. Input CONT1155 V4. PASS653 6/7; ZDM 13/17; I local 11/13, strict 2/10; H 5/10; H06 5/6 in the scoped direct/archived relation-only audit (H06e 9/9 scoped); H09 7/8; H10 11/14. No broad gate promotion.

## Criterion H06e — native partial boundary and reference lifecycle
- Active owner cutover: `issue_native_boundary_pins1156` matches a caller's relation/StableRowHandle selection against the original retention-policy roster, then the independently replayed boundary's borrowed physical rows and lineage (birth, raw values, canonical semantic coordinates). The caller supplies no Carrier bytes. The existing `HistoricalCarrierPinH0018` registry is atomically included in native partial publication, preserving the original published generation and its exact identity; it is not a second persistent payload or compatibility format. The existing general destructive-cut guard stays active while references remain.
- `NativeCarrierPinEdit1156` Copy/Transfer/Release uses exact reference identity, same original authority, fresh independent nonce for copy/transfer, and one existing native checkpoint publication. Reject stale references, duplicate edits, absent/mismatched handle, active migration history reservation and incompatible authority. No new pin wire format. Consumer/role is declared metadata, not proof of Q liveness. Crash caller can enumerate exact published references; automatic idempotency of an edit's client intent is not implemented.
- SingleFile correction: first iteration published metadata pins without physical outgoing archive retention (compaction rejected; V1 failure retained below). Native partial publisher and ordinary native rotation now pass the retained historical generation set and outgoing generation archive descriptor through existing authenticated container publication. Directory uses existing generation GC. Prepared staged destructive path still rejects pins. Existing retained-archive generation sections are preserved until last reference release and compaction.
- Archived cold verification uses the pinned generation's own original checkpoint/CFNA segment chain, validates archive origin, exact recovered causal ledger against published seam, then exact owner/birth/digest. No substitution of live HEAD or equal row. Source verification still decodes a transient independently verified historical full Revision using the existing source reader; native publication/serving remain rowless. No second persistent owner. V5 groups pin validation by generation/checkpoint/boundary; one borrowed owner table, one checkpoint relation traversal and original WAL-prefix traversal per group, not one traversal per consumer; dedup selected identities and compute one digest per unique owner. This is an algorithmic reduction of repeated scans, not a measured latency bound. HistoryScratch allocator for selected keys/claims/commitments; result vec/API and existing archive containers still have their normal allocations. Cold archive decode/verification, capture and publication are not certified bounded under writer lock (H10k/m/n).

## Verification (V5)
- Test build kernel-plan and kernel-durability offline locked; workspace check all targets PASS. Lifecycle 6/6: direct + archived original source, all 3 profiles. Two raw selected owners (checkpoint-born crossing inverse preimage and prefix-born survivor), exact original source generation and B1, invalid generation/duplicate edit rejection, two references, Transfer+Copy, ordinary legal writer with 3 references, cold rotation, common GC, final Release and reclamation; exact materialization chronology via independent coordinate oracle throughout. Archived fixture independently rotates/colds after each of three commits. No arbitrary mixed-epoch or other-owner claim.
- Real SIGKILL: 42 acquisition (3 profiles × direct/archived × 7 publication boundaries); 42 transfer/copy + 42 final release, total 126. Root before/after state and registry atomicity, original coverage, exact references and cold B1/FIFO, retry of unpublished operation, legitimate next writer, maintenance, final reclaim. Directory may skip orphan generation IDs after a failed stage; V3 acquisition fixture incorrectly assumed the next allocation contiguous (test-only correction V4). No power-loss claim.
- Kernel-plan historical regressions: test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 1468 filtered out; finished in 14.59s. H0018 lower historical suite: test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 706 filtered out; finished in 0.90s. H0018 lower pin crash lines: 42. Prior I0019: test result: ok. 8 passed; 0 failed; 2 ignored; 0 measured; 1486 filtered out; finished in 13.62s. All executed final filters have exit 0. No full workspace or full durability test suite. No new comparative SQLite N4096 or external profiler measurements.

## Closure and remaining work
H06e two formerly open scoped items (native CFJP/B1 issuance+archive transfer, atomic integration with partial-cut publisher) verified, scoped detail 7/9 -> 9/9; H06 scoped 4/6 -> 5/6. H06f remains open: actual live FIFO-coordinate retention/erasure (pin consumer role is not its proof). Existing guard forbids another destructive cut with live pins; full carry across backup/restore, streaming, fork, freshness, mixed migration, other owners and arbitrary future boundary replacement still not certified. H06 package and general H remain partial. I product-proof owner work not implemented: `SourcePlanFactorCountWitness699` requires a full independent materialized Plan and a factorized Forest, potentially dense intermediate product. `migration_relational_observations_supported_i0012` rejects PFC/Forest, and source/publisher checks in `rowless_durable370` are tied to exact Plan-origin witness. Next CONT must prioritize actual factor-native independent issuer/transport/cost and guarded stale authority rather than merely removing admission guard. H06f is the next H criterion, plus historical mixed Γ and existing H05/H08/H09/H10 residuals. Full consolidated tracker is embedded in the single outgoing NEXT_AGENT.

## Changed source paths
- `crates/kernel-durability/src/lib.rs`
- `crates/kernel-durability/src/store.rs`
- `crates/kernel-durability/src/store/carrier_history_h0018.rs`
- `crates/kernel-durability/src/store/replay_cut_h0001.rs`
- `crates/kernel-durability/src/store/single_file_backend.rs`
- `crates/kernel-plan/src/runtime_impl/durable/rowless_runtime371.rs`
- `crates/kernel-plan/src/test_parts/parallel_history_h0016.rs`

## Reproducibility and recorded exits
`PATH=/tmp/rust100/bin:$PATH CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_TEST_CODEGEN_UNITS=256 CARGO_INCREMENTAL=0 cargo test -p kernel-plan --lib --offline --locked --no-run -j2` then exact filters below. Equivalent build of kernel-durability; `cargo check --workspace --all-targets --offline --locked -j2`. Exit 101 is not PASS. The exact final case lines are included below instead of a separate evidence artifact.
- check1: 0
- v1-build: 0
- v1-matrix: 101 — test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1492 filtered out; finished in 0.58s — called `Result::unwrap()` on an `Err` value: DurabilityUncertain(Protocol { offset: 0, reason: "single-file compaction is missing archived historical epoch authority" })
- v2-build: 0
- v2-matrix: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1492 filtered out; finished in 1.87s
- v3-build: 0
- v3-cont1156_native_carrier_pin_matrix: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1495 filtered out; finished in 1.97s
- v3-cont1156_native_pin_acquire_crash_matrix: 101 — test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1495 filtered out; finished in 0.13s — assertion `left == right` failed
- v3-cont1156_native_pin_edit_crash_matrix: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1495 filtered out; finished in 29.88s
- v3-ingress_i0019: 0 — test result: ok. 8 passed; 0 failed; 2 ignored; 0 measured; 1486 filtered out; finished in 12.72s
- v3-parallel_history_: 0 — test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 1468 filtered out; finished in 11.09s
- v4-build: 0
- v4-cont1156_native_carrier_pin_matrix: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1495 filtered out; finished in 1.54s
- v4-cont1156_native_pin_acquire_crash_matrix: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1495 filtered out; finished in 15.40s
- v4-cont1156_native_pin_edit_crash_matrix: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1495 filtered out; finished in 32.87s
- v4-ingress_i0019: 0 — test result: ok. 8 passed; 0 failed; 2 ignored; 0 measured; 1486 filtered out; finished in 11.22s
- v4-parallel_history_: 0 — test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 1468 filtered out; finished in 11.89s
- v5-build: 0
- v5-cont1156_native_carrier_pin_matrix: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1495 filtered out; finished in 1.98s
- v5-cont1156_native_pin_acquire_crash_matrix: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1495 filtered out; finished in 14.70s
- v5-cont1156_native_pin_edit_crash_matrix: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1495 filtered out; finished in 30.74s
- v5-durability-build: 0
- v5-durability-history: 0 — test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 706 filtered out; finished in 0.90s
- v5-ingress_i0019: 0 — test result: ok. 8 passed; 0 failed; 2 ignored; 0 measured; 1486 filtered out; finished in 13.62s
- v5-parallel_history_: 0 — test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 1468 filtered out; finished in 14.59s
- v5-workspace-check: 0

### Final native B1 case evidence
```text
CONT1156_NATIVE_PIN profile=0 archived=false crash=None exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=true crash=None exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=false crash=None exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=true crash=None exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=false crash=None exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=true crash=None exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=false crash=Some((0, 0)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=false crash=Some((0, 1)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=false crash=Some((0, 2)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=false crash=Some((0, 3)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=false crash=Some((0, 4)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=false crash=Some((0, 5)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=false crash=Some((0, 6)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=true crash=Some((0, 0)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=true crash=Some((0, 1)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=true crash=Some((0, 2)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=true crash=Some((0, 3)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=true crash=Some((0, 4)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=true crash=Some((0, 5)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=true crash=Some((0, 6)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=false crash=Some((0, 0)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=false crash=Some((0, 1)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=false crash=Some((0, 2)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=false crash=Some((0, 3)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=false crash=Some((0, 4)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=false crash=Some((0, 5)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=false crash=Some((0, 6)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=true crash=Some((0, 0)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=true crash=Some((0, 1)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=true crash=Some((0, 2)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=true crash=Some((0, 3)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=true crash=Some((0, 4)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=true crash=Some((0, 5)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=true crash=Some((0, 6)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=false crash=Some((0, 0)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=false crash=Some((0, 1)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=false crash=Some((0, 2)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=false crash=Some((0, 3)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=false crash=Some((0, 4)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=false crash=Some((0, 5)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=false crash=Some((0, 6)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=true crash=Some((0, 0)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=true crash=Some((0, 1)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=true crash=Some((0, 2)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=true crash=Some((0, 3)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=true crash=Some((0, 4)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=true crash=Some((0, 5)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=true crash=Some((0, 6)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=false crash=Some((1, 0)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=false crash=Some((1, 1)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=false crash=Some((1, 2)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=false crash=Some((1, 3)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=false crash=Some((1, 4)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=false crash=Some((1, 5)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=false crash=Some((1, 6)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=false crash=Some((2, 0)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=false crash=Some((2, 1)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=false crash=Some((2, 2)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=false crash=Some((2, 3)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=false crash=Some((2, 4)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=false crash=Some((2, 5)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=false crash=Some((2, 6)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=true crash=Some((1, 0)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=true crash=Some((1, 1)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=true crash=Some((1, 2)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=true crash=Some((1, 3)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=true crash=Some((1, 4)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=true crash=Some((1, 5)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=true crash=Some((1, 6)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=true crash=Some((2, 0)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=true crash=Some((2, 1)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=true crash=Some((2, 2)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=true crash=Some((2, 3)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=true crash=Some((2, 4)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=true crash=Some((2, 5)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=true crash=Some((2, 6)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=false crash=Some((1, 0)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=false crash=Some((1, 1)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=false crash=Some((1, 2)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=false crash=Some((1, 3)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=false crash=Some((1, 4)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=false crash=Some((1, 5)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=false crash=Some((1, 6)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=false crash=Some((2, 0)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=false crash=Some((2, 1)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=false crash=Some((2, 2)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=false crash=Some((2, 3)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=false crash=Some((2, 4)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=false crash=Some((2, 5)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=false crash=Some((2, 6)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=true crash=Some((1, 0)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=true crash=Some((1, 1)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=true crash=Some((1, 2)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=true crash=Some((1, 3)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=true crash=Some((1, 4)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=true crash=Some((1, 5)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=true crash=Some((1, 6)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=true crash=Some((2, 0)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=true crash=Some((2, 1)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=true crash=Some((2, 2)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=true crash=Some((2, 3)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=true crash=Some((2, 4)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=true crash=Some((2, 5)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=true crash=Some((2, 6)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=false crash=Some((1, 0)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=false crash=Some((1, 1)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=false crash=Some((1, 2)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=false crash=Some((1, 3)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=false crash=Some((1, 4)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=false crash=Some((1, 5)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=false crash=Some((1, 6)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=false crash=Some((2, 0)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=false crash=Some((2, 1)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=false crash=Some((2, 2)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=false crash=Some((2, 3)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=false crash=Some((2, 4)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=false crash=Some((2, 5)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=false crash=Some((2, 6)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=true crash=Some((1, 0)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=true crash=Some((1, 1)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=true crash=Some((1, 2)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=true crash=Some((1, 3)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=true crash=Some((1, 4)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=true crash=Some((1, 5)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=true crash=Some((1, 6)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=true crash=Some((2, 0)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=true crash=Some((2, 1)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=true crash=Some((2, 2)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=true crash=Some((2, 3)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=true crash=Some((2, 4)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=true crash=Some((2, 5)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=true crash=Some((2, 6)) exact_handles=2 transfer=1 copy=1 release=3 PASS
```
