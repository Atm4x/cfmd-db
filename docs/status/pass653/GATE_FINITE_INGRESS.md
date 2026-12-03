# F — Finite Ingress 7/7

> **CONT1042 operational acceptance:** reconstructed product F7 **6/6 PASS**, Finite Ingress **7/7 CLOSED**. Original CONT741 seven-item provenance is still missing (historical ledger remains 6/7; not claimed recovered). The prior F01–F07/F09 checklist and global acceptance matrix inform the fixed six-part functional contract below. F08 is a separate deferred performance/frontier task, not a reason to block functional ingress indefinitely. Other gates unchanged; no cross-gate promotion. See [executed regression and scope](evidence/cont1042/CONT1042_FINITE_INGRESS_REPORT_2026-11-26.md).


**Official status: 6/7 (CONT741).** The exact original items numbered 1–7 are **not present in the source-only archive**. This list is a **closure checklist**, not a claim that its first six correspond to the six official closed items. Resolve the denominator provenance under G00 before changing the bar.

## Reusable existing implementation and proof

- `kernel-semantics/src/carrier_effect.rs`, `fiber_carrier.rs`, `kernel-model`: source-certified Carrier semantics and finite identity/multiplicity.
- `kernel-plan/src/runtime_impl/durable/rowless_runtime371.rs`: `issue_source_issued_finite_effect657`, `issue_source_issued_finite_effect_with_model675`, `commit_source_issued_finite655`.
- `kernel-plan/src/runtime_impl/durable/source_finite_model673.rs`: `commit_source_issued_finite_model673`; same HEAD for Carrier+nonrelation model delta in one WAL transaction.
- `kernel-plan/src/runtime_impl/bundle/rowless_durable370.rs`: source finite rows/views/deltas; `kernel-durability/src/wal_payload.rs::validate_finite_source_issuer656`.
- Located proofs: `cont656_certified_finite_issuer_replays_all_seven_relation_only_operation_subsets`, `cont657_no_update_finite_wal_fault_matrix_respects_prepare_commit_cut`, `cont657_set_swap_uses_one_atomic_source_native_successor_and_fresh_handles`, `cont668_finite_head_inverse_all_seven_operation_subsets_restore_bag_occurrences`, `cont673_*` mixed integration. A test name is not sufficient to claim *all* real input paths are integrated.

## Finite checklist / acceptance

- **F00 — OPEN:** recover original official 7-item source/denominator; record evidence for existing 6, explicitly unknown seventh.
- **F01 — EXISTING-CODE:** single source-issued HEAD carrier issuer, no foreign schema/revision or forged retained source, no second physical owner. Verify exact production chain and adverse source races.
- **F02 — EXISTING-TEST:** all seven nonempty Create/Delete/Update subsets and Set/Bag, fresh B1 occurrence IDs, FIFO, Γ equivalence/ordering and no spurious ABA.
- **F03 — EXISTING-CODE:** mixed relation+model Carrier and lifecycle/field/ref changes in one revision and WAL. Identify unsupported admitted mix and evidence rather than adding a separate writer.
- **F04 — OPEN verification:** source-issued result after checkpoint, two cold opens, retries, wrong txid, stale HEAD, torn PREPARE/COMMIT; directory, single-file and declared encrypted profile where supported.
- **F05 — OPEN verification:** Plan/Candidate/public `cfmd` object/relationship write path lowers to the *same* finite issuer when semantically covered; no hidden legacy/full-Revision route for the declared default.
- **F06 — OPEN verification:** schema epoch rebase and formation-world seal; source-generated exact effect not reinterpreted under B Γ; delayed source effect admitted/rejected with causally exact observation.
- **F07 — OPEN verification:** native recovered Physical/B1/Γ and maintained Plan/Forest/ownership state reflect one committed edit, no fallback and zero uncommitted effects.
- **F08 — OPEN:** performance/memory complexity for core finite ingest; no O(all rows/history) compensation disguised as exact delta.
- **F09 — OPEN:** official seventh obligation closure certificate, with public API witness, hostile tests, reproducible commands and no cross-gate regression.

**Suggested next implemented work:** run F00 lookup (single scoped pass) and F05/F07 end-to-end public source-native tracing. Do not relabel any of 6/7 without original evidence.


## CONT1042 — current F7 acceptance (reconstructed, not historical itemization)

| ID | Contract | Evidence | Status |
|---|---|---|---|
| F7.1 | Source ownership: Local epoch belongs to its issuing live runtime; foreign/closed source cannot authorize a new write. Exact stored retry alone may be acknowledged. Internal Plan/ownership stays on its checked source identity. | public7: owner_bound_ingress_and_exact_retry_after_checkpoint_gc_and_two_reopens; target7: cont465, cont507 | PASS |
| F7.2 | All seven finite subsets and Gamma: Real native Set and Bag C/D/U seven nonempty masks, exact old handles/fresh births/FIFO, semantic equivalence, atomic mixed carrier. | target7: cont1042_all_seven_set_carrier_subsets, cont656 (mask 7 restored), cont657, cont673; public7: Set ASCII-folding + Bag duplicates | PASS |
| F7.3 | Public plans and ownership: Public typed Plan/Candidate preview and owned newborn graph, relation/object writes, failed competing owner, one native history, follow-up write and two reopens. | public7: typed_plan_candidate_ownership_and_mixed_commit_share_one_native_history; target7: cont512–516, cont673; public-regression7 | PASS |
| F7.4 | Formation and admitted schema transport: Exact formation coordinates and original canonical input, reject false same-HEAD world and future/overlapping stale writes, authorize mapped target footprint, admitted exact Rows bridge on all three profiles and Query forward checkpoint. Single-file cold admission reconstructs retained schema epochs. | host7: cont1042_hosted_formation_and_retry; public7: hosted_old_world_exact_schema_transport; target7: cont609, cont718, cont722, cont1042_forgotten_inverse_complement | PASS |
| F7.5 | Exact durable retry: Exact original raw epoch or hosted canonical request; conflicting transaction key rejected; stored receipt after subsequent effects, schema transition, checkpoint, GC and two reopens; AlreadySatisfied no second effect. | public7: owner_bound_ingress, hosted_old_world, transported_satisfied_set_receipt; target7: cont608, cont656, cont868 | PASS |
| F7.6 | Atomicity and recovery: Old or new exact multirelation state, no partial effect, fresh recovery authorization and explicit retirement of orphan prepare, native Physical/B1/Gamma and pinned snapshots preserved. | public7: 15 torn boundaries across directory/plain/AES; target7: cont657, cont673, cont722 7 real SIGKILL; plan7, storage4, selective7 | PASS |

Scope: admitted native finite relation/typed mixed effects, not arbitrary unsupported cross-schema transport, remote authorization, branch merge, arbitrary expired-history access or universal performance claims. Hosted guard is a tagged 192-bit SHA-256 prefix of the original canonical request plus semantic coordinates, not an issuer/MAC. Current authorization and exact Carrier admission remain necessary for publication; receipt-only lookup never writes. Raw epoch ownership is a random per-live-runtime 128-bit nonce (clones share it); reopening can acknowledge an existing receipt but cannot reuse an old token to publish a new effect. `Forget` discards the local inverse complement; it does not promise physical data erasure or invalidate required forward replay archives. Independent physical retirement is still Recovery. Non-Forever expiring Query policies remain fail-closed in the low-level kernel. F00 archival provenance missing; F08 performance deferred; F09 closed by this reconstructed contract. Do not reopen for standalone allocator optimization.
