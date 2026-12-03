# CONT1045 — Replication causal continuity

**Operational status: 4/4 CLOSED under the same reconstructed bounded contract.** CONT1044's P4.3/P4.5 acceptance missed a legal multi-effect causal chain, exact redelivery after adoption, the general single-file recovery validator, and release of still-required local causal coverage/receipts. Chain/recovery/release failures were reproduced before correction; exact-redelivery collision ordering was identified in the same active ingress path and regression-tested. Existing replicated frontier now takes precedence over the local adoption receipt for remote causal prerequisite validation. Exact duplicate classification precedes new-effect admission; general single-file recovery runs the common replicated authority validator. Explicit causal-history release validates the proposed cut and retained adoption receipts before publication. No new format, authority, dependency or legacy path. P4.3/P4.5 reaccepted with three direct tests across nine profile/scenario combinations and an extended production signed TCP native chain, independent persisted sender, directory/plain/AES receiver, two cold reopens and exact source physical image. See execution logs for bounded regression and actual test counts. P4.1–P4.6 remain 6/6; original archival itemization still missing. No R/D/B promotion. A coordinated destructive retirement of independently retained remote history is not claimed or added as a new P requirement.

[CONT1045 evidence](evidence/cont1045/CONT1045_REPLICATION_CAUSAL_CONTINUITY_REPORT_2026-11-26.md).

---

# CONT1044 — operational Replication closure

**Operational status: 4/4 CLOSED under reconstructed functional contract.** Original fourth-item ledger missing since CONT741; P00 is archival, not a recovered exact denominator. Historical P01–P10 and A11–A12 retained below; current evidence supersedes bounded P-side status only. Normative boundary: the original repository SPEC.md (blob 65c1ea3280e8f971340bc1944c94cfc49ae45b2c, recorded CONT1043/RND134), explicit trusted hosting, signed evidence, logical freshness, one authority. No requirement to preserve old wire/WAL formats, add mandatory network listeners to embedded create/open, implement an autonomous general consensus service or defend against arbitrary privileged physical rollback on unspecified platforms. Independent external erasure and universal physical anti-rollback are not proved here and are not promoted under R. Active replicated pins and lawful remote adoption remain mandatory. Direct incremental adoption is the currently supported native relation-data route; mixed schema/Γ/history is transferred through existing authenticated native source generation, not a new general arbitrary fork/merge mode. No local-only silent fallback for the authenticated independent lane.

| Fixed P4 segment | Acceptance | Evidence | Status |
|---|---|---|---|
| P4.1 | Authenticate membership, epoch and exact canonical effect envelope; no votes for a different payload with the same effect ID | cont1044_exact_payload_votes_across_independent_stores; cont1044_transport_v3; authenticated_replication_evidence; signed trust tests | PASS (bounded) |
| P4.2 | Durable quorum, term/leader fencing, membership rotation/joint quorum, non-equivocation and exact lock recovery | replication quorum/leader/decision/membership tests; quorum_loss_fences; carrier digest checks | PASS (bounded) |
| P4.3 | Causal prefix, branch retirement, one native remote adoption, repeat delivery idempotent and non-quorum denial | cont566/567/569; replicated causal-prefix and branch tests | PASS (bounded) |
| P4.4 | Real authenticated sessions against independent stores, local process-death and transport repair; reject replay/tamper/stale epoch | cont1014/1015/1018/1025; cont1044_exact_payload; execution matrix | PASS (bounded) |
| P4.5 | Exact replicated authority and logical data survive checkpoint, GC and two cold opens across directory/plain/AES | cont569, cont562/563/564, cont835, encrypted carrier/replication tests | PASS (bounded) |
| P4.6 | Mixed source-native history preserves Γ/Bag and typed effects; signed inverse/ACK and active remote pins prevent invalid selective retirement | cont901/902, cont853/923/970, cont826, cont868/1041/1042; R-side physical extinction stays open | PASS (bounded) |

[Executed evidence and limits](evidence/cont1044/CONT1044_EXACT_REPLICATION_REPORT_2026-11-26.md). P4.1–P4.6 6/6. P 4/4 reconstructed; F/S/I prior closures; R/D/B not promoted.

---

# P — Replication 4/4

**Official status: 3/4 (CONT741)**. Replication is **not unimplemented**. Existing work includes authenticated quorum, membership/term and durable effect order. The final 4th acceptance clause must be recovered under P00, not guessed to be networking or consensus.

## Existing reusable implementation

- `kernel-durability/src/store/replication_facade.rs`: `durably_record_replication_term_promise`, `durably_record_replication_leader_vote`, `durably_certify_replication_leader`, `durably_certify_replication_joint_membership`, `durably_record_replication_decision_vote`, `durably_lock_replication_decision`, `durably_certify_replicated_effect_quorum`, `durably_publish_replicated_effect`; single owner for durable quorum/journal decisions.
- `kernel-durability/src/store/causal_ledger.rs`: replicated prerequisites / branch effect ideal; `store/recovery.rs::validate_replicated_authority`.
- `kernel-plan/src/runtime_impl/durable/rowless_runtime371.rs`: `replication_membership562`, `install_replication_membership562`, `install_replication_peer_auth_policy563`, `record_authenticated_replication_peer_evidence563`, `replication_published_branch_head564`, `ingest_replicated_effect564`, `certify_replicated_effect_quorum564`, `publish_replicated_effect564`, `retire_replication_branch564`, `adopt_published_remote_relation_data569`.
- Evidence tests in `kernel-durability/src/store/tests.rs`: `authenticated_replication_evidence_is_cluster_key_and_epoch_bound_across_restart`, `quorum_loss_fences_authority_until_authenticated_lock_recovery_and_survives_restart`, `replication_vote_once_rejects_conflicting_effects_across_leaders_and_survives_restart`, `replicated_publication_cannot_outrun_quorum_durability_of_remote_causal_prefix`, `replication_journal_checksum_corruption_is_not_silently_truncated`, `cont566_unpublished_remote_adoption_fails_before_wal_prepare`, `cont567_published_remote_exact_adoption_is_one_linear_commit_and_recovers`. Source-native single-file tests in `kernel-plan/src/test_parts/segment_06.rs` for 563/564.

## Closure checklist

- **P00 — OPEN:** retrieve exact official fourth obligation and evidence for first three.
- **P01 — EXISTING-CODE:** authenticated peer/membership key+epoch binding, wrong key/trust root rejection, versioned trust transitions and fencing.
- **P02 — EXISTING-CODE:** quorum, term promises, single-vote/decision-lock anti-equivocation; joint membership old/new quorums and leader failure proof.
- **P03 — EXISTING-CODE:** ordered replicated causal prefix, quorum durability before visible publication; branch independence, retirement and WAL/torn-tail handling.
- **P04 — EXISTING-CODE:** published remote effect adoption via one local revision/WAL boundary; unpublished or stale remote rejects without partial local mutation.
- **P05 — OPEN verification:** multiple actual process / transport sessions, signed evidence exchange, reordering/duplication/partitions/crashes; distinguish local in-process proofs from production distributed deployment.
- **P06 — OPEN verification:** mixed schema/Γ/Plan/Forest/ownership, source-native cold replay, canonical historical effects and causal prerequisites.
- **P07 — OPEN verification:** directory and encrypted single-file snapshot/checkpoint/compaction, restart and stale leader/old key anti-rollback; no forged evidence.
- **P08 — OPEN integration:** remote retained pins, quorum and branch ownership must prevent invalid Recovery selective retirement; no expired raw resurrected by remote adoption.
- **P09 — OPEN verification:** public/default API contract and transport/pluggability boundary, one semantics and no silent local-only replication fallback.
- **P10 — OPEN:** closure certificate for actual fourth official item including documented supported topology, two cold opens, fault matrix, no cross-gate regressions.

**Hard distinction:** replicated order and signed local journal are not, by themselves, proof of an end-to-end deployed multi-node topology. Conversely, do not add a network transport as a guessed requirement without first recovering P00.
