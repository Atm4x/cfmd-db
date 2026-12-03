# I — Native Inverse 11/11

> **CONT1041 current operational acceptance:** Native Inverse I11 **6/6 PASS**, reconstructed product gate **11/11 CLOSED**. Historical CONT741 itemization is unrecovered: the old archival numerator remains 10/11 and is not relabeled as recovered original proof. The user directed a functional I11 decomposition instead of further optimization or indefinite provenance search. Current operational contract is the six fixed criteria below, not an assertion of arbitrary schema/fork/merge inversion. No change to other six gates. See [actual regression and scope](evidence/cont1041/CONT1041_RETAINED_NATIVE_INVERSE_REPORT_2026-11-26.md).


**Official status: 10/11 (CONT741)**. Do **not** translate this to "all inverse except one operation" without recovering the actual historical official acceptance contract. Many native inverse variants already exist.

## Implementations to reuse

| Class | Existing entrypoints and tests | Law to preserve |
|---|---|---|
| HEAD relation-only | `cfmd-runtime/src/runtime.rs::commit_head_create_inverse642`, `commit_head_delete_inverse643`, `commit_head_finite_inverse668`; `kernel-plan/src/runtime_impl/durable/source_head_finite_inverse668.rs`; `cfmd/tests/cont642_native_head_create_inverse.rs`, `cont643_native_head_delete_inverse.rs`, `cont668_native_finite_inverse.rs` | one committed compensating effect; fresh B1 identities for reinstates, no equal-value resurrection |
| Historical finite | `commit_historical_finite_inverse669`, `source_historical_finite_inverse669.rs`; `cfmd/tests/cont669_historical_finite_inverse.rs`; `cont670` tests | exact disjoint causal/ABA certification or fail-closed |
| Nonrelation / model | `commit_head_model_inverse671`; `cont671_*` | lifecycle/carrier/field complement exactness |
| HEAD mixed | `commit_head_mixed_inverse672`, `cont672_*`, `cont673_*`; public `cont673_public_native_mixed_inverse_restores_object_and_relation_atomically` | one WAL effect with identical semantic+Physical source/target |
| Owned/graph historical | `commit_historical_mixed_inverse676`, `cont674_*`, `cont675_*`, `cont676_*`, `cont677_*`, `cont678_*`, `cont679_*`; `cfmd/tests/cont476_owned_closure.rs` | owned closure, live aliases, parent/child, external refs and rollback correctness |
| Source authority | causal ledger, retry, `kernel-plan/recovery.rs`, native B1 checkpoints | undo/redo effect must be normal source-issued commit, not a second journal |

## Closure checklist

- **I00 — OPEN:** recover original 11 official acceptance obligations and exact remaining gap; map existing 10 to dated executed evidence.
- **I01 — EXISTING-TEST:** HEAD Create/Delete/Update seven finite subsets across Set/Bag/mixed, no conflict-avoiding hidden second mutation.
- **I02 — EXISTING-TEST:** historical disjoint/in-place-return cases with exact causal rebasing; ABA, stale pins and equal-value new occurrence rejected.
- **I03 — EXISTING-CODE:** model nonrelation complement and lifecycle/ref stable identities; grouped relation+model inverse is one publication.
- **I04 — EXISTING-TEST:** owned closure/cascade, siblings, shared parents and external reference policies, fail before publication.
- **I05 — OPEN verification:** history needs only retained canonical effect/complement, not old full Revision; migration, `Γ`, noninjective quotient and Plan/Forest observers remain valid.
- **I06 — OPEN verification:** exact retry, transaction ID conflict, already committed/satisfied, cold open ×2 and new writes after inverse; both backend profiles.
- **I07 — OPEN verification:** torn prepare/commit, pre-ack uncertainty and process death via *existing* publication hooks.
- **I08 — OPEN verification:** public object-first undo/redo and Plan/Candidate preview use same source-native law; explicit unsupported is not silent fallback.
- **I09 — OPEN integration:** coordinate with Recovery; selective erase cannot destroy the inverse complement of any retained legally available history.
- **I10 — OPEN verification:** general typed model/relationship/inverse acceptance outside directed tests; define bounded admitted scope, distinguish unproven vs impossible.
- **I11 — OPEN:** actual missing official item passes, proof/negative matrix and public API call path; regression and provenance certificate.

**Next:** I00 provenance then I05/I08/I09. Avoid new receipt families until exact missing witnessed case is identified. Full erasure and full historical undo have a **real semantic conflict** unless retention policy explicitly bounds inverse history.


## CONT1041 — current I11 acceptance (reconstructed, not historical itemization)

| ID | Contract | Evidence | Status |
|---|---|---|---|
| I11.1 | Retained effect selection: Public Database::commit_inverse(tx, effect_id) resolves unique local causal effect after cold open, no ticket. Unknown/retired effect rejected. | public5: retained_bag_and_set_inverse_from_cold_history_redo_retry_and_conflict; forgotten_or_unknown_history_cannot_publish_inverse | PASS |
| I11.2 | Finite inverse and redo: Set/Bag exact Carrier/Γ, fresh births, all seven finite/model subsets; disjoint and returning history admitted, ABA/conflicting retry denied. | public5: retained_bag_and_set_inverse_from_cold_history_redo_retry_and_conflict; targeted5: cont670, cont673 | PASS |
| I11.3 | Model and ownership: Model-only, mixed, typed graph/owned cascade and independent changes; one source-native effect. | public5: object_first_cascade_inverse_and_redo_from_history_after_gc; targeted5: cont1041, cont671, cont672, cont673, cont678, cont679 | PASS |
| I11.4 | Gamma and admitted SchemaBridge: Exact retained Gamma representative, supported single adjacent mixed SchemaBridge with original preimage, rename/numeric conversion, redo after checkpoint and cold retry. | public5: gamma_set_inverse_recovers_original_representative_and_rejects_rebirth_conflict; targeted5: cont626, cont866, cont868 | PASS |
| I11.5 | Idempotency and durability: Matching retry, conflicting transaction denial, checkpoint/GC, two reopens and subsequent writes on directory/plain/AES. | public5: retained_bag_and_set_inverse_from_cold_history_redo_retry_and_conflict; targeted5: cont1041, cont868 | PASS |
| I11.6 | Atomicity and retention: Old-or-new committed state; retry recovered matching PREPARE; complete corrupt frame rejected; live inverse retained across allowed selective publication and physical compaction. | public5: 20 torn-byte scenarios; selective5: cont821 (42 real SIGKILL cases); targeted5: cont673, cont802, cont803, cont816 | PASS |

The operation compensates a retained, uniquely identified local data/model effect on the existing native authority; redo is inversion of the inverse. Unsupported: lost/retired preimage, conflicting causal/ABA or nonunique ancestry, arbitrary fork/merge/signed remote histories, inverse of schema change itself, general multi-migration/nonadjacent mixed transport and arbitrary relation-only/model-only cross-schema transport. Existing supported adjacent mixed SchemaBridge is retained, not a claim that every possible migration is invertible. This is the explicitly bounded product acceptance, not a universal algebra theorem. The historical scan query API and unrestricted historical query algebra are separate serving features. Do not reopen I11 to optimize memory or manufacture internal receipt requirements. A real failure within the admitted contract is a regression.

I00: provenance MISSING, not a newly invented numerical item. I01–I10 preserve the inherited historical baseline, with the current targeted executed witnesses in the report. I11: operational CLOSED-EVIDENCED by this six-part product contract. A06's independent global erasure/retirement requirements remain Recovery work.
