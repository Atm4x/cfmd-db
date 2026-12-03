# R — Recovery 2/2: dependency-closed selective retirement

**Current operational status: 2/2 (CONT1049; fixed R2 8/8, bounded).** See [current task register](RECOVERY_R2_TASKS.md).

**Historical CONT741 status: 1/2.** WHOLE-CHAIN process-kill **7/7 already exists**. A further selective 7/7 is **scenario adaptation**, not a new SIGKILL subsystem. This is the highest-priority remaining global gate.

## Mandatory reuse / existing evidence

| Working owner | Existing API or tests | What this guarantees / does not guarantee |
|---|---|---|
| `kernel-durability/src/store/retention_cut734.rs`, `retention_cut735.rs` | `release_isolated_migration_retention734`, `release_complete_migration_chain_retention735`, matching 7-point process kill tests in `store/tests.rs` | Genuine atomic *whole isolated/whole-chain* retirement, checkpoint and crash. **Not a mixed `expired→Forever` cut**. |
| `store/migration_history.rs` | `release_due_migration_complements`, `release_historical_epoch_authority_with_exact_physical189` | Releases current metadata complement or physical anchor selectively, but *does not erase all stored copies* of old intent. |
| `store/causal_ledger.rs` | `release_causal_history_with_exact_physical193`, `validate_revision_effect_state` | Existing causal release / consistency but root expects blank frontier; first live successor after erased predecessor currently conflicts. |
| `store/checkpoint_publication.rs`, `publication_model.rs`, `checkpoint_storage.rs`, `single_file_backend.rs` | `rotate_checkpoint_current_specs_with_hook`, `publish_checkpoint_generation457`, generation/manifest/compaction | Ready publication infrastructure; use **head checkpoint** instead of rewriting WAL format. |
| `store/retention_partition736.rs`, `kernel-durability/src/runtime/recovery.rs`, `kernel-plan/src/recovery.rs` | `SelectivePredecessorReceipt739` (SPC1), `SelectiveBoundaryCheckpointCandidate740`, `audit_selective_retained_lineage741` | Source-issued **read-only** identity, semantic, physical and causal/retry suffix proofs. Not trusted new persisted authority. |
| `kernel-plan/src/direct_relation_root.rs`, `runtime_impl/durable/runtime_open.rs`, `rowless_runtime371.rs` | `checkpoint_physical_bytes177`, `recover_physical_bytes177`, `recover_verified_checkpoint_native378` etc. | Existing Physical/B1 cold-recovery oracles, not old-payload erasure. |
| `store/portable_history.rs`, historical 660–699 | CPH1/GHG1/`early_source687`, source capsules | Historical reference can reintroduce old payload if not sanitized together. |
| `store/persistence_image.rs` | `canonical_persistence_image`, `stage_single_file_from_persistence_image`, `verify_staged_persistence_image` | Stage/verify independent cold file. Not atomic switch of *current* database owner. |

## Fixed acceptance obligations

- **R00 — DONE (audit scope):** distinguish isolated, whole-chain, mixed. Whole-chain 7/7 and earlier 417/459/681/685/689/693/701/721–732 tests remain counted; do not reimplement.
- **R01 — OPEN: dependency-closed delete admission.** Trace live `Forever` Plan/Forest/ownership/Γ/history/inverse, B1 handles, aliases, replication/follower/adoption, pins, retry. If any live semantic consumer needs old raw, **deny before publication**. Evidence: exact admitted/rejected matrix including retained value aliases, overlapping roots, noninjective Γ, dependent inverse, competing epoch.
- **R02 — OPEN: trusted SPC1 authority.** Extend the **same canonical checkpoint metadata**, versioned, to hold a source-issued identity-only predecessor bridge and validated retained causal frontier. Protect against forged/self-checksummed foreign SPC1; validate at open, append, retry and recovery. Do not promote an unkeyed SHA to a signature/MAC.
- **R03 — OPEN: retry partial-epoch rewrite.** Current `expire_retry_history_before` is epoch-granular; expired and retained effects may share one epoch. First slice can reject overlapping epoch/retry-key classes *if normative acceptance allows*. Otherwise exact per-transaction identity retirement and deterministic tombstone law required. Verify both expired retry denial and retained idempotency after two cold opens.
- **R04 — OPEN: historical raw-source closure.** Sanitize/retire every copy in canonical causal intent, PREPARE/COMMIT retry, WAL, CPH1, GHG1, `early_source687`, physical/revision archives, old generation pins. No marker-only proof. For every live history, preserved semantics/Physical/B1/Γ must reissue independently. Deny dependency collisions.
- **R05 — OPEN: native/semantic snapshot oracle.** Exact pre/post live state, provenance, stable handles/frontiers, query/Plan/Forest/ownership Γ comparison on *published* checkpoint with independent cold opens. CONT737–741 transient oracles may be reused, not substituted for postpublication proof.
- **R06 — OPEN: single atomic selective publisher.** Prepare candidate in memory from pinned original; validate R01–R05; publish **current-head checkpoint** using existing generation/manifest protocol, preserve living effects, empty WAL in new generation, no alternate catalog/owner/rollback mode. Fail-stop if publication uncertain.
- **R07 — OPEN: true compaction and no resurrection.** After manifest-ack, compact obsolete directory/single-file generations, ensure no live pins to raw, open twice, retry and append. Physically inaccessible through all supported APIs and remaining artifacts. Include encrypted single-file profile.
- **R08 — OPEN: first vertical slice** `expired A → Forever B`, directory. Must be one real published cut, not source-only receipt. Atomic head/source/retry consistent; negative aliases rejected.
- **R09 — OPEN: full selective 7/7 process-kill** via existing hooks, *new* mixed cut worker; old-or-new complete authority only; never half metadata/half WAL. Directory and encrypted single-file, compaction & double reopen.
- **R10 — OPEN: expanded admitted history** `A1→A2 expired, B1→B2 Forever`, fork/branch, Set/Bag, epoch overlap, migration, ownership/Plan/Forest and remote pins. Each case either exact publication or documented, preflight fail-closed **within official accepted scope**.
- **R11 — OPEN: integration regression** existing 8 commands plus affected standalone tests; no invalidation of whole-chain 7/7, backwards-supported checkpoints, historical source and inverse.
- **R12 — OPEN: final Recovery closure certificate** durable baseline/sanitized artifact hashes, before/after logical+physical+Γ oracle, directory/encrypted single-file, 7/7 selective SIGKILL, compaction, 2× cold open, live append, unsupported cases and scope, no remaining unreviewed raw source.

## Implementation strategy and dependencies

Recommended: **current-head checkpoint** using existing publisher. The retained causal ledger and identity-only root live in the canonical metadata, already sufficient for current state; **do not** create a boundary-WAL writer until demonstrated necessary. Independent suffix replay from 737–741 remains an oracle. Do not simply filter `revision_effects`: check `causal_coverage_root` frontier, per-epoch retry, CPH1/GHG1 and live Γ first. Exact dependency chain:

`R01 + R03 → R02 + R04 → R05 + R06 + R08 → R07 + R09 → R10 + R11 → R12`.

Failure exit: if no lawful mixed cut can preserve required historical inverse and Γ, publish no sanitization and record exact counterexample plus normative conflict; do not claim R 2/2 from a read-only test. Source audit: `CFMD_PASS653_RECOVERY_GLOBAL_AUDIT_CONT741_2026-11-04.md` (historical external attachment, not bundled in current repo until separately imported).

## CONT743 active implementation delta

`R02` is **PARTIAL-IMPLEMENTED** (not closed): root-anchored relative causal ideals are now supported by the single existing causal ledger, its WAL appender/recovery, `CausalCommitOverlay`, and relative projection. The same durable metadata fields encode the seed; no parallel journal and no fallback. Source-issued/trusted checkpoint/SPC1 authentication and all physical/source sanitation remain missing. Details: [`CONT743_RELATIVE_CAUSAL_IDEAL_RD.md`](CONT743_RELATIVE_CAUSAL_IDEAL_RD.md). `R01`, `R03` and `R04` block real selective cut. Never claim this is a published erasure.

## CONT744 — R03 exact same-epoch retry identity milestone

`R03` **PARTIAL-IMPLEMENTED**. Same canonical checkpoint metadata now persists an exact disjoint tombstone-key set alongside retained full committed intents, without a new WAL, routing fallback or alternate durable catalog. Production PREPARE, satisfied-intent seal, retry lookup, metadata codec, WAL cold recovery, staged canonical persistence and single-file backup paths handle it. A real bounded **no-revision satisfied-intent** atomic cut uses the existing checkpoint publisher, including prepublication rollback, compaction, directory/single/encrypted and 2× cold open; shared-epoch `expired→Forever` retry candidate is source-audited but not published. Historical raw-source erasure `R04` and mixed publisher `R06/R08` remain OPEN. See [R&D proof scope](CONT744_RETRY_PARTIAL_EPOCH_RD.md) and [segment tracker](SEGMENTED_PROGRESS.md).

## CONT745 — R04 publisher-integrated historical source closure preflight

`R04 PARTIAL-IMPLEMENTED`. The existing publisher now rejects any relative causal coverage-root checkpoint while it still retains old historical effects/anchors, non-released prefix complements, committed retry effects missing from the retained ledger, old CPH1 scans/checkpoints, GHG1-derived portable closures or `early_source687` older than the new root. Validates exact relative causal ledger at the same point. Both directory and single-file publishers call the *same* admission function before writing the new manifest/sections. Negatives include the correct relative causal root but stale old owners, and after manual removal of old retry/anchor plus complement release the retained historical source remains unnormalized; all three backend profiles reject. Test uses two independent cold opens? No: one cold open per fixture, double cold open remains OPEN. No selective publish, no erasure, no SIGKILL, no official gate change. See [CONT745 R&D](CONT745_HISTORICAL_SOURCE_CLOSURE_RD.md) and [segments](SEGMENTED_PROGRESS.md).

## CONT746 — R04.b canonical normalized CPH1 candidate (partial)

`kernel-durability/store/portable_history.rs` now issues source-normalized CPH1 using the original retained suffix/anchor/retry authority plus the proven boundary Revision and native Physical/B1 image. `kernel-plan/recovery.rs` orchestrates independent native 740 + semantic/Physical/B1 replay from each newly decoded CPH1. `certify_boundary_normalized_closure746` is called by the real CONT745 directory and single-file publisher guard, so a fake revision coordinate with nested old causal/retry/complement/anchor metadata is denied before publication. Directed CPH1 and 740 integration tests are the new evidence; full command-level results appear in CONT746 report. **R04 still partial; R04.b is only partially completed**: normalizing GHG1/`early_source687`, trusted SPC1, generation anchor rewrite, real mixed publisher, erasure, SIGKILL and universal Γ remain OPEN. Statuses elsewhere unchanged. See [CONT746 R&D](CONT746_NORMALIZED_HISTORICAL_SOURCE_RD.md) and [segmented progress](SEGMENTED_PROGRESS.md).

## CONT747 — normalized generation capsule + actual publisher argument closure (R04.b partial)

The existing source-issued normalized CPH1 map (CONT746) can now be grouped into canonical **GHG1** with `issue_boundary_normalized_generation_capsule747` and verified by exact pinned-source reissue, even for two `Forever` migrations in the same source generation. `publish_checkpoint_generation457` now validates its **final** GHG1/C687 arguments under a relative causal root, rather than trusting only a prior in-memory preflight. `issue_early_source687` cannot create a fresh old-WAL C687 after the relative-root check; it uses already normalized staged material or fails closed. Directory publication with a relative root requires exact GHG1 equal to stored normalized CPH1 if migration anchors survive.

This is preparation/protection, not a published mixed cut. **R04.b PARTIAL**, early-chain replacement for general histories, trusted SPC1, R01 Γ aliases, R03 mixed retry, R06/R08 writer, compaction, selective SIGKILL and full Recovery 2/2 remain OPEN. See [CONT747 R&D](CONT747_GENERATION_CAPSULE_PUBLICATION_RD.md), [task tracker](SEGMENTED_PROGRESS.md).

## CONT748 status override — first actual mixed cut

R08 **DONE, bounded first directory slice only**: source-native schema-only migration with nonincremental Physical/B1 and no foreign Plan/Forest/replication/early owners; one or two expired prefix effects with one `Forever` suffix; same-epoch retired keys, source-issued normalized GHG1, existing 457 publisher, compaction, 2× cold open, retained CPH1 replay and legal new append. This is not universal mixed retention. R01/R02/R03/R04/R05/R06/R07 now have partial integrated evidence but remain open for the broader acceptance domain; R09 selective process-kill remains 0/7 and must **reuse** whole-chain harness. R10–R12 open. Official Recovery stays 1/2. Refer to `CONT748_FIRST_PUBLISHED_MIXED_CUT_RD.md` and `WORK_ITEMS.tsv` for exact tests/limits. The original OPEN text above is historical framing, not a claim the bounded directory R08 is still missing.

## CONT749 acceptance update — actual selective directory SIGKILL

The existing 457 manifest barriers have been reused for the **actual** CONT748 mixed selective cut, with a shared feature-gated `TestCrashBarrier697` used by the prior 697 and new 749 crash path. Integration `cont749_selective_mixed_directory_sigkill_all_seven_manifest_boundaries` spawns and kills a real child process at each of 7 points for each of the 1-expired and 2-expired schema-only migration cases. Expected old authority at checkpoints 0–4, new at 5–6, with exact same-epoch retired/live retry, causal coverage frontier, live history, compaction and 2× cold open.

**R09 PARTIAL**, not CLOSED: directory 7/7 PASS, encrypted single-file 0/7 because the mixed writer does not yet support it. R10 general Γ/Plan/ownership, R11 complete acceptance matrix and R12 closure remain OPEN. **Official Recovery stays 1/2.** Full details: [`CONT749_SELECTIVE_SIGKILL_RD.md`](CONT749_SELECTIVE_SIGKILL_RD.md) and source-local regression report.

## CONT750 — published single-file selective cut and crash topology

The CONT748 source-certified `expired → Forever` head checkpoint now reaches the **existing** single-file generation publisher rather than rejecting `is_single_file()`. New canonical portable CPH1 are issued from pinned sources and passed directly as authoritative single-file historical sections. During generation preparation, an old portable section is not carried for an effect replaced by a newly issued CPH1. On cold compaction, the authoritative sections are discovered/validated from the current generation before concluding that an old archive remains pinned. A real crash at `AfterRootWritten` exposed this missing piece; a renewed run checks it directly.

SIGKILL is done using the same existing single-file checkpoint fault callback with seven meaningful stops: after WAL seal, after replication authority, after historical source preparation, after generation payload write, after generation sync, after root write, after root sync. **28 distinct SIGKILLs** span `[1,2]` expired effects and plaintext/encrypted storage. Recovery accepts only full previous or full newly published authority; checks retry, causal root, compaction, CPH1 replay and two cold opens. Old whole-chain and directory selective crash proofs remain separate and untouched.

Scoped R06/R07/R09 progress is real; all three remain **PARTIAL** because universal semantic/Γ/ownership, FS physical erasure and R10–R12 final certificate are not supplied. `R09` task is not marked fully closed merely because seven checkpoint barriers pass in the admitted subset. Official Recovery **1/2**.

## CONT751 — R10 noninjective retained row-local migration (PARTIAL)

A real data-changing retained `Forever` migration with a verified `Rows` expression now passes the same atomic mixed selective publisher in directory/plaintext/AES single-file. The old boundary-from-head-state assumption was replaced with forward exact replay of the original authenticated `SchemaMigrationTransport` chain in `retention_cut748.rs`. The input contains `2^53` and `2^53+1` (`i64`) becoming equal as `f64`, so exact original source binding is essential. The retained predecessor preimage stays accessible through retained CPH1; expired complement bytes are removed in the bounded fixture. General Query, field, Plan/Forest/ownership, forks and remote pins remain explicitly inadmissible. R10 is **PARTIAL-IMPLEMENTED**, and the official gate remains **1/2**. See [`CONT751_ROW_LOCAL_SELECTIVE_RD.md`](CONT751_ROW_LOCAL_SELECTIVE_RD.md).

## CONT752 — R09 row-local crash extension (bounded)

The CONT751 admitted noninjective `Bag<I64>→Bag<F64>` live `Forever` migration now passes the same real seven-barrier `test_publish_verified_mixed_retention_crash749` SIGKILL protocol as the earlier schema-only cut, for 1/2 expired-prefix lengths in directory, plaintext single-file and encrypted single-file. **42 new real SIGKILL outcomes**, all survived recovery, compaction, and two cold opens; retained original `i64` preimage is asserted after reopening. Reuse of existing hooks and `SchemaMigrationTransport`, no changes to production writer. R09/R10 still PARTIAL for other histories; R11/R12 and official Recovery 1/2 unchanged. See [`CONT752_ROW_LOCAL_SIGKILL_RD.md`](CONT752_ROW_LOCAL_SIGKILL_RD.md).

## CONT753 — R10 source-issued nonlocal Query migration

Actual selective publication extends beyond metadata-only and row-local to a **bounded source-issued Query**: original GHG1 `certify_query_source_archive722` and original `source_issued_query722` WAL image are mandatory, alongside CONT740 semantic/Physical/B1 and CONT746/747 normalized archive proof. `Query::Distinct` Bag→Set with duplicate collapse is published in directory/plain/AES profiles, retaining exact Bag boundary for Forever history through compaction and two cold opens. Forged `[1,1,2]` boundary producing the same Set as `[1,2,2]` fails before generation switch. **R10 PARTIAL, R09 Query SIGKILL OPEN, R12 OPEN, official Recovery 1/2.** No general Query without source issuer, field rewrite, ownership, Plan/Forest or remote pin admission.

## CONT754 — R09.Query real SIGKILL extension

The CONT753 source-issued `Query::Distinct` retained `Forever` migration is now crash-tested on the **existing** mixed publisher at seven real publication barriers × one/two expired prefix effects in directory, plaintext single-file and AES single-file. **42 new real SIGKILLs**: 14 per backend. After recovery, any prepublication incomplete cut is performed through the same existing publisher, then compaction and two cold opens prove the exact retained source Bag `[1,2,2]` (not inferred from its Set `[1,2]` head), retry/relative frontier consistency and no expired fixture complement marker in live files. Production code unchanged. R09/R10 still PARTIAL beyond source-issued Query; original seven-gate counts and Recovery **1/2** unchanged. [Evidence](CONT754_QUERY_SIGKILL_RD.md).

## CONT755 — R10.field exact noninjective field transport and R09.field actual SIGKILL

The existing production `retention_cut748.rs` now admits a **bounded retained field rewrite** under verified original `SchemaMigrationTransport` with unchanged live `lifecycle` and `carriers`; expired prefix must remain rewrite-free. `I64(2^53+1) → F64(2^53)` is deliberately non-injective. A forged same-head field boundary is rejected, and exact original source field survives in newly issued CPH1 after physical compaction and two independent cold opens. Actual publication tested on directory/plaintext/AES for one and two expired predecessors. Old writer and 457/697 crash protocol unchanged. The two new SIGKILL tests exercise 42 real deaths across all seven checkpoint barriers × two prefix lengths × three backends.

R09/R10 remain PARTIAL beyond this field class; R01/R05 generalized ownership/Plan/Forest/Γ, remote/branches and inverse remain OPEN. R11/R12 remain OPEN. **Official Recovery 1/2**. See [`CONT755_FIELD_SELECTIVE_RD.md`](CONT755_FIELD_SELECTIVE_RD.md) and `evidence/CONT755_REGRESS_STATUS.tsv`.

## CONT756 — exact live `KeepsAlive` owner graph (R01/R10 bounded)

The original source-certified mixed publisher now checks `lifecycle` and `model.carriers` invariance **on every replayed committed schema migration**, before checkpoint publication. The active CONT755 field fixture carries two entities, one root and one unrooted live child connected by `KeepsAlive`; both have noninjectively transformed values. Published directory/plain/AES cut with 1/2 expired effects, two cold opens, compaction and source-field checks provide a bounded positive case. A forged extra root in the boundary is rejected before changing the generation. Existing 42 field SIGKILL paths also validate the live edge and child preimage. General ownership births/deaths, Plan/Forest/Γ and remote history still OPEN; status R01/R09/R10 PARTIAL, official Recovery 1/2. [R&D scope](CONT756_LIVE_OWNER_CLOSURE_RD.md).

## CONT757 — R10.head-only `Scan(Set)`

Production `retention_cut748.rs` now admits a registered maintained `RelExpr::Scan(r)` iff **every** materialization has a Set relation definition stable on the complete source-issued lineage and all intermediate SemanticEnvironments remain equal. Old exclusions for separately owned causal images, Plan/Forest historical roots, artifact cores, remote source pins and unproven histories remain fail-closed. No new WAL/writer. One directed integration test covers six bounded published cuts across directory/plain/AES, compaction and two cold opens; see [`CONT757_HEAD_ONLY_SET_SCAN_RD.md`](CONT757_HEAD_ONLY_SET_SCAN_RD.md). General R10 and R01 remain PARTIAL, no new `R09.Scan(Set)` SIGKILL proof, official Recovery 1/2.

## CONT758 — R10 multi-root head-owned Set forest; explicit stateful Bag exclusion

The original `publish_verified_mixed_retention_with_hook748` now validates repeated `Scan(Set)` roots by distinct *source relation ID* rather than duplicating the same definition comparison for each maintained root. Every root remains registered separately; full per-revision Γ stability and original source certification are unchanged. This temporary quotient is not durable metadata. A directed test uses three maintained roots (two identical Scan(Set) queries + a distinct Set relation) in six real directory/plain/AES selective cuts with compaction, 2× cold open and post-compaction marker checks. A genuinely maintained `Scan(Bag)` requires causal output by CONT416 and is rejected prepublication with intact cold history. The test neither admits nor erases stateful output-image Plan/Forest. **R01/R10 PARTIAL, R11/R12 OPEN, Recovery 1/2**, no new SIGKILL claim. [Source/argument](CONT758_MULTI_ROOT_SET_FOREST_RD.md).

## CONT759 — R10 pure Set-selection extension; stateful output still open

The source-Γ-bound unary selection algebra `FilterEqConst`, `FilterEqColumns`, `FilterOrderConst` over `Scan(Set)` is now admitted by the original mixed publisher in three backends. This is a structural, typechecked exact Plan/Forest extension, not a general output-image certificate. Bag predicates and all chronological stateful operators remain denied before publication. Source-relation definitions are checked once per unique relation at each causal step; individual registered roots and exact query specs are not collapsed. See [mathematical proof and executed tests](CONT759_EXT_SET_PREDICATES_RD.md). **R01/R10 PARTIAL, R11/R12 OPEN, official Recovery 1/2.**

## CONT760 — source-issued chronological checkpoint preflight

The existing 415/416/461/571 issuer is hardened with source-epoch-lifted occurrence validation at issuance; rowless/source-native complete coverage is unchanged, while full-Revision keeps the existing partial-issuer contract (confirmed by tests). This is a prerequisite to R10 stateful selective admission, *not* admission itself. Old exact chronological output remains essential for Bag/Union/AntiJoin. See [CONT760 R&D](CONT760_CAUSAL_SOURCE_EPOCH_RD.md). R01/R10 PARTIAL, R11/R12 OPEN, official Recovery 1/2.


## CONT761 bounded B1 identity evidence

R10 PARTIAL: direct Bag Scan with unchanged source/head B1 occurrence-handle order and rows may use derived identity chronology after a real mixed selective publication; full source-issued 415 event digest is checked before dropping the old generation-bound 416 image. This is not an archival output-image preservation proof for general maintained Plan/Forest. See `docs/status/pass653/CONT761_RECOVERY_JOURNAL.md`. R11 and R12 stay OPEN; Recovery stays 1/2.


## CONT762 — R01/R10 B1 native admission at the publishing boundary

`publish_verified_mixed_retention748` now refuses an otherwise valid B1 `Scan(Bag)` without source-native readers. `publish_verified_mixed_retention_b1_source762` invokes the *same* atomic writer, checks each source/head reader's exact revision/Γ, original store-issued historical physical image (`HistoricalEpochMaterial::exact_physical_checkpoint721`), head native Physical image, every ordered B1 handle+row and the original 415 event sequence **at low-level admission**, before any in-place rollback-sensitive mutation. `kernel-plan::publish_selective_migration_retention748` builds and passes the immutable source-native readers and does not separately emulate this low-level certificate. The stale 416 image is still erased only for identity B1 scans.

Hostile low-level omission/forged physical/revision/B1 order/row comparison tests and independent cold publication are in `cont761_b1_identity_bag_scan_publishes_without_losing_occurrence_multiplicity`, with direct 6-case profiles. Optional `kernel-plan/test-crash697` reuses the existing seven barriers for actual native B1 selective publication and is tracked separately from standard regressions.

**Remaining:** The Rust `SourceIssuedCheckpointRows` trait is a caller-implemented issuer contract, not an unforgeable external credential: an arbitrary malicious implementer can lie about native ownership. This API boundary requires either a sealed, store-validated native owner/issuer or a principled restriction of public reachability before general publication can be called adversarial-safe. Union/AntiJoin/Bag predicates, source-issued rebinding of historical event outputs, Γ changes, foreign owners, replication, inverse, and R12 closure remain OPEN. **No official gate promotion**.

## CONT763 — R01/R10 B1 logical-source anti-collusion admission

Existing original/source B1 identity Scan publication now additionally compares *each* B1 reader's rows against the corresponding independently recovered logical revision and the original canonical 415 occurrence event; the separate `visit_handles` pass must also match the exact original 415 handle order. Direct low-level colluding readers inventing the same tuples on both sides are rejected before mutation. The publisher no longer clones a full `Vec<(StableRowHandle, Vec<Value>)>` just for row comparison. Scope remains fixed Γ, identity `Scan(Bag)`, same handles and rows, existing atomic publication; the **public, arbitrary trait implementer is NOT store-sealed**. General stateful source output, ownership changes and Γ transitions are not admitted. R01/R09/R10 PARTIAL, R11/R12 OPEN, Recovery 1/2.

## CONT764 — R01/R10 archived Physical relation equality (bounded)

Original `Scan(Bag)` issuer reads are still compared against original/head logical revisions and chronological 415 events. The lower-level 748 publisher now additionally requires its own existing original physical checkpoint to equal `HistoricalEpochMaterial::exact_physical_checkpoint721()`, and all scanned Bag-relation physical image bytes in that historical archive to equal the authenticated head WAL terminal Physical image bytes. A lying public callback cannot substitute for these source/head byte comparisons. Physical reencoding, even if extensionally row-equivalent, is **denied** in this bounded class. This does not seal the publicly implementable reader trait or rebind a genuinely historical stateful 416 output. R01/R09/R10 PARTIAL; R11/R12 OPEN; **Recovery 1/2**. See `CONT764_NATIVE_PHYSICAL_BOUND_RD.md` and `reports/CONT764_REPORT.md`.


## CONT765 — first bounded *nonidentity historical* 415/416 causal output transfer

R01/R09/R10 remain PARTIAL. The existing 748 publisher now transports original source-issued causal 415 (row-free, globally ordered) for exactly two distinct unchanged Bag relation scans combined by Union. Source and head physical roots, each relation's B1 handles/rows, original 415 event membership, original row chronology and new 416 domain are proved at selective admission. Six real publication variants, exact runtime Bag `[1,2,2,11,12]`, compaction, two cold opens, and a **separate 42-case actual SIGKILL matrix** for this new class pass. No general issuer sealing, row-bearing images, AntiJoin/Bag predicate, Γ, inverse/remote/owner transition; R11/R12 OPEN and official Recovery **1/2**. [Proof](CONT765_NATIVE_UNION_415_RD.md).

## CONT766 — exact row-bearing historical output and remaining issuer boundary

`R01/R10 PARTIAL`, `R09 PARTIAL`, `R11/R12 OPEN`, official Recovery **1/2**. A genuine `kernel-plan` Bag Union mutation with Γ-equivalent values demonstrates that a historical output row may remain live even though a fresh evaluation on head returns a different representative. New read-only methods `audit_rowbearing_bag_union766` and `candidate_rebind_rowbearing_bag_union766` fully validate encoded historical 415 structure and preserve the complete historical event bytes while rebinding the current domain; no durable write path is touched. A test deliberately shows a canonical forged historical payload with recomputed SHA-256 passes format audit: **SHA-256 is not a source issuer proof**. Thus production 748 row-bearing admission and its own SIGKILL remain blocked until an independently grounded original 415 provenance certificate is implemented; see `CONT766_ROWBEARING_PROVENANCE_RD.md`.

## CONT767 — published generation membership vs genuine historical issuance

R01/R10 `PARTIAL`, R11/R12 `OPEN`, Recovery `1/2`. Read-only persisted-generation membership now grounds historic 415 source candidates to independently decoded directory/single-file metadata; a forged fully rehashed `historical_row` does not equal the stored original. The active 748 B1 publisher now compares its in-memory source 416/Physical/specs against the same manifest/root-bound persisted record. No public issuer trait sealing, first-issuer causal truth, row-bearing 748 admission, new-class SIGKILL or general Plan/Forest claimed. See `CONT767_PERSISTED_CAUSAL_RD.md`.

## CONT768 — previously persisted historical payload continuity

Existing 416 checkpoint rotation now refuses same-revision causal overwrites under unchanged Physical/materialization specs and checks old authenticated persisted 416 before subsequent publication. Matching historical event coordinates in original/rebound Γ-stable Bag Union cannot alter encoded row bytes. Original first-issuer integrity remains unproven, as does complete row-bearing mixed 748 and R11/R12. Recovery stays 1/2, R01/R10 partial. See `CONT768_PERSISTED_CAPSULE_CONTINUITY_RD.md`.


## CONT769 — R01/R10 full 415 continuity when both Bag sources are unchanged

The existing `rotate_checkpoint_with_causal_output416` now protects the **complete** chronological event sequence against deliberate rekey or omission for a previously persisted historical `Union(Scan(Bag a),Scan(Bag b))` whose two distinct native Physical source byte images, materialization specs and SemanticContext are unchanged across generations. Unlike CONT768, validation does not depend on the candidate continuing to contain a historical row. It checks both full checksums, event identities, counters and exact historical payload before the atomic writer. An otherwise valid rehashed historical handle is rejected where shared-identity-only checks would not compare it. This is a subsequent-publication proof conditional on the integrity of the old published generation; an arbitrary forged **initial** 415 remains possible. Row-bearing mixed 748 is still fail-closed. R01/R09/R10 PARTIAL, R11/R12 OPEN, official Recovery 1/2. See `CONT769_UNCHANGED_UNION_HISTORY_RD.md`.


## CONT770 — R01/R10 pinned-native historical source birth (bounded)

The first-party `kernel-plan::durable_causal_checkpoint416` now checks every issuer event against its source-bound immutable Physical/B1 owner. A historical event with a still-pinned original leaf must match the exact source revision, relation, StableRowHandle and `Value` row, not merely a Γ-equivalent head value or rehashed 415 digest. Detached historical capsules are counted separately and **not** represented as new native-birth proofs. One genuine Γ-equivalent `model` event and a fully rehashed forged `MODEL` are distinguished at the runtime issuer. This does **not** authenticate arbitrary direct `kernel-durability::rotate_checkpoint_with_causal_output416` callers; row-bearing selective 748 remains denied. R01/R10 PARTIAL, R11/R12 OPEN, Recovery **1/2**. See `docs/status/pass653/CONT770_NATIVE_BIRTH_BOUND_RD.md`, `CONT770_PLAN_AUDIT.md` and `reports/CONT770_REPORT.md`.


## CONT771 — R10 retained Bag Union history across materialization registration drift

The production checkpoint writer now compares surviving `(MaterializationId, RelExpr)` identities **individually** when an unrelated materialization is added or removed. A preserved distinct-source `Union(Bag)` with unchanged source Physical bytes and Γ must retain its **entire** event chronology and original historical payload, even if the total materialization spec vectors differ. A mutated, rehashed historical value is rejected before the generation switch; pruning the unrelated view without altering retained history remains allowed. For changed Physical, the pre-existing shared historical capsule comparison is reused when both sides are row-bearing. No second WAL, source catalog or writer is added. The initial low-level arbitrary issuer remains untrusted, and this does not admit row-bearing selective 748. R01/R10 PARTIAL; R11/R12 OPEN; Recovery **1/2**. Evidence: `CONT771_PLAN_AUDIT.md`, `docs/status/pass653/CONT771_RETAINED_UNION_SPECS_RD.md`.


## CONT773 R10 identity-bound historical Union (scoped)

The native checkpoint publisher checks retained historical `Union(Bag)` against the previous published `(MaterializationId, RelExpr, SemanticContext)` identity. A query change or Γ transition that keeps the same ID cannot bypass chronological source protection; existing historical 415 is protected by a fail-closed preflight. No first-issuer/row-bearing 748 admission is claimed. R10 PARTIAL, R11/R12 OPEN; official Recovery 1/2. Detailed criteria: `CONT772_R01_R12_SEGMENT_AUDIT.md`; evidence: `CONT773_R10_IDENTITY_RD.md`.

## CONT799 typed GammaPair first-party publisher — bounded positive result

`GammaPrimary` exact-I64 `AntiJoin + Group(JoinEq, Count)` now issues a *non-Bag* typed `CFGP7991` pair inside existing causal416 metadata. The same `checkpoint_rowless458` / 457 atomic publisher genuinely rotates an empty new WAL after two Γ data commits; original C688 predecessor receipts survive compaction, two independent cold opens reproduce a shared physical Γ frame, and a later committed WAL step replays correctly. Even a checksum-recomputed false Γ count is denied by the independently compiled cold importer. This does not establish the detached original issuer's external honesty or general Plan/Forest/Γ ownership, and does not authorize row-bearing selective 748. R10.g.6.d OPEN→PARTIAL, R10 parent still PARTIAL; Recovery stays 1/2. See `CONT799_TYPED_GAMMA_PUBLISHER_RD.md`.

## CONT800 — typed Γ importer exact Physical-root binding (bounded)

The existing canonical `CFGP7991` checkpoint remains source-relative. The runtime importer now rejects a candidate whose supplied Physical/P16 bytes do not match the already admitted direct Physical root, even when the candidate has recomputed P16, 416-domain and typed Γ hashes. New peer/query/schema hostile checks and two post-cut committed WAL transitions pass. The selective 748 writer still explicitly refuses `CFGP7991` because it is neither B1 identity nor Bag Union source authority. No new selective proof or crash matrix; R10.g.6 `■◩◩◩`, Recovery 1/2, official gates unchanged. See `CONT800_GAMMA_IMPORT_SOURCE_BINDING_RD.md`.


## CONT801 — Γ-neutral WAL still changes Physical/B1 owner provenance

Read-only published and detached GammaPair chronology now records canonical Physical/B1 commitments before and after each original committed WAL receipt, reusing `physical_image_commitment740`. A nonmatching insertion leaves Γ=2 and Anti=1 unchanged yet changes Physical/B1; false same-count intermediate owner is rejected against original archived and portable CPH1. No selective 748 admission, inverse erasure certificate or new SIGKILL. g.6 `■◩◩◩`, R10 `■■■■■■◩□□`, Recovery 1/2, seven gates unchanged. See `CONT801_GAMMA_PHYSICAL_OWNER_CHRONOLOGY_RD.md`.


## CONT802 bounded inverse preimage audit (no gate change)

Read-only GammaPair replay verifies original relation handles, births, Carrier semantic coordinates and raw `Value` preimages against original WAL inverse requirements for every transition. Detached/portable CPH1 replay matches source. Selective 748 still rejects RelationData and CFGP7991; no old raw erasure, 42 new-class SIGKILL or R11/R12 certificate. Recovery **1/2**.

## CONT803 — original Γ retained inverse crossing (source-bound only)

The read-only `audit_archived_gamma_retained_inverse_cut803` / `audit_portable_gamma_retained_inverse_cut803` projects original independently replayed Carrier rows across a hypothetical expired-prefix/retained-suffix split. In real typed Γ pair INSERT→REMOVE histories, the retained inverse requires the expired-issued original handle, birth and raw preimage, although terminal Γ/Anti and Physical/B1 are identical. Original retained WAL has the required `Reinstate` Carrier preimage, but the 736 SchemaMigration-only boundary and 748 B1/Bag gate cannot authorize a RelationData selective cut. No physical erasure, new 42 SIGKILL, post-erasure inverse or writer modification. R10.g.6 `■◩◩◩`, R11 `◩□□`, Recovery 1/2 unchanged. See `CONT803_CROSS_BOUNDARY_RETAINED_INVERSE_RD.md`.

## CONT804 — original retained RelationData and inverse reconstruction (read-only)

`audit_archived_gamma_relation_data_preflight804` and `audit_portable_gamma_relation_data_preflight804` reissue **only original retained RelationData WAL descriptors**, their verified Carrier inverse requirements, and exact crossing preimages from certified Γ/Anti native replay. `invert_retained_relation_data_rows804` reconstructs the native boundary owner set from retained original descriptor + terminal owners for two independently committed histories with the same terminal B1/Γ but different `I64(0)`/`I64(2)` inverse. Foreign receipt identity and duplicate restored handle are rejected. This is source-relative / ephemeral, not a retained publisher token; `RelationData` has no canonical expiry designation and 748 remains SchemaMigration/B1-Bag guarded. No actual erased source, new 42 SIGKILL, after-erasure command inverse or R12. R10.g.6 `■◩◩◩`, R11 `◩□□`, Recovery 1/2 and all seven gates unchanged. See `CONT804_RELATION_DATA_RETAINED_INVERSE_RD.md`.

## CONT1046 — continued native lifecycle after selective retention

Four real ordinary-checkpoint failures corrected without another publisher or a new format: relation C817 normalization to existing causal archive, historical CPH1 prefix versus live HEAD, Bag Union ordinary rotation versus first-cut admission, and issuance of a new historical source from an already sanitized mixed generation. Retained exact native inverse, Physical/B1, Γ, migration anchors, retry and cold recovery checked; new schema migration after cut and multiple further rotations work across the three mixed-migration storage profiles. The dedicated original RelationData selective publisher still rejects single-file/volatile, so this is not a universal profile closure. R2 remains open (1/2), main operational gates 4/7. Do not equate independent-copy destruction or administrator-level antirollback with local trusted retention. See `evidence/cont1046/CONT1046_RECOVERY_CAUSAL_CONTINUITY_REPORT_2026-11-26.md`.

## CONT1047 — operational Recovery R2 decomposition

The fixed operational denominator is **8 functional tasks**, see [`RECOVERY_R2_TASKS.md`](RECOVERY_R2_TASKS.md). Historical R01–R12 and nested ledgers above remain provenance, not additional gates. R2.1/R2.2 closed for the admitted linear selective-retention contract; R2.3 partial after the newly reproduced exact B1 allocation-frontier loss in the experimental Single-file current-head publication; R2.4–R2.8 not closed across profiles. Official Recovery remains 1/2. Accepted code unifies original durable generation/WAL reading and normalized source issuance on Directory, Plain Single-file and AES Single-file. The failed Single-file publisher is **not** active in the source tree. No format change, alternate writer or new certificate owner. Next task: preserve the monotone allocation frontier through the canonical checkpoint and independently verify the admitted B1 before attempting publication. See CONT1047 report/evidence.

## CONT1048 — exact B1 and native Recovery publication

Fixed R2 7/8 (R2.6 regression; all eight target scenarios passed); Recovery 1/2, main gates 4/7. Canonical B1 next-occurrence slot persisted and committed in checkpoint/WAL; no old reader. Pure relation retention on all three profiles, original source retained across ordinary checkpoint, repeat cut, subsequent migration with Γ lineage and composed CPH1, remote pins, real crash barriers. See `RECOVERY_R2_TASKS.md` and `evidence/cont1048/CONT1048_RECOVERY_B1_PUBLICATION_REPORT_2026-11-26.md`.

## CONT1049 — Recovery native backup authority

Fixed functional R2 **8/8**, operational Recovery **2/2**, main gates **5/7** (F7/7 R2/2 S3/3 I11/11 P4/4 D0/1 B0/1; F/I/S/P original itemization remains archivally missing). Restored the exact ordinary and selective relation archive through the existing native quiescent backup publisher, including immediate Directory post-cut normalization; imported CPH1/CFT5 extends over new independently pinned WAL, no physical-generation alias and no expired history resurrection. Directory/Plain/AES, Γ/Anti, subsequent cut, cold inverse/retry, public backup/restore after source deletion, final Plan and active public suites pass. Existing nonportable migration/replication/external-freshness backup remains fail-closed. No new historical proof-register denominator, no release A16 or unrelated hardware claim. Next D (default product integration) then B. See [`RECOVERY_R2_TASKS.md`](RECOVERY_R2_TASKS.md) and `evidence/cont1049/CONT1049_RECOVERY_NATIVE_BACKUP_REPORT_2026-11-26.md`.
