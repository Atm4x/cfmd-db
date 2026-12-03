# H stable detailed progress (introduced H0012)
Original H01–H10 acceptance is unchanged. 5 complete in stated scope, 5 partial. This is not a time/work percentage. No cross-branch gate promotion. The following finer-grain H10 replay-cut decomposition is a new audit scale; retain its IDs in future iterations. It does not cover every migration/lease writer-pause obligation.

| ID | Replay-cut subcriterion | Status | First satisfied |
|---|---|---|---|
| H10a | Independent single-pass replay off-lock | DONE | H0005 |
| H10b | Pinned source read/hash/decode off-lock | DONE | H0006 |
| H10c | Exact causal ledger comparison off-lock | DONE | H0007 |
| H10d | Prepared retry retirement off-lock | DONE | H0008 |
| H10e | Pinned causal/retry root drops after unlock | DONE | H0008 |
| H10f | Metadata plan/issuer and single-file size preflight off-lock | DONE | H0009 |
| H10g | Directory artifact/manifest staging off-lock | DONE | H0010 |
| H10h | Plain single-file staging off-lock | DONE | H0011 |
| H10i | Encrypted single-file staging off-lock | DONE | H0011 |
| H10j | Exact orphan scratch tail reuse and active debt census | DONE | H0012 |
| H10k | Bounded remaining stage validation, registry capture and reclamation | OPEN | — |
| H10l | Bound non-tail abandoned scratch via admission/maintenance | OPEN | — |
| H10m | Progress despite ongoing writer commits under legal lease | OPEN | — |
| H10n | End-to-end residual work proof (migration + IO/OS assumptions) | OPEN | — |

H0002 0/14; H0011 9/14; H0012 10/14. These are counts of verified scoped subcriteria, not weighted completion estimates. H08 storage kill matrix: H0002 21, H0004–H0011 67, H0012–H0014 95. H05: direct Union and hostile cold importer verified, archived CFCO and general producer blocked by Q. H06: H0015 source-bound owner/physical boundary contract; durable selective proof and pins still open. Q must supply live coordinate law. H09: backup/restore/same-cut streaming with suffix tested; native successor issuance verified in H0013; H0014 direct authenticated native fork and canonical freshness rebind verified. Archived native fork, native freshness serving and broader migration remain. H08 full recertification needs merged I/Q. Prioritize original acceptance (H09, H06 storage contract) rather than indefinitely extending H10 microoptimization.

## H09 fixed subcriteria (introduced H0013)
Scope counts, not estimated work. H0012 4/8, H0013 5/8, H0014 7/8 (scoped).

| ID | Subcriterion | Status | First satisfied |
|---|---|---|---|
| H09a | Native backup | DONE | H0003 |
| H09b | Canonical restore | DONE | H0003 |
| H09c | Same-cut streaming | DONE | H0003 |
| H09d | Concurrent finite WAL suffix carry | DONE | H0005 |
| H09e | Native successor issuance from retained proof lineage | DONE (relation-only) | H0013 |
| H09f | Authenticated fork | DONE (direct proof-bearing native source; archive/general composition pending) | H0014 |
| H09g | External freshness rebind | DONE (canonical storage rebind; native serving not certified) | H0014 |
| H09h | Broader migration composition | OPEN | — |

H0013 native begin still performs archive replay under runtime locks; H10 10/14 unchanged. New native stream specific crash matrix remains to test.

H0014 scoped counts do not certify archived native forks or native anchored serving. Canonical rebind tests cover archived proof retention with separate independent query replay verification; broader composition remains open. H10 unchanged.

## H06 fixed subcriteria (introduced H0015)
Existing H01–H10 unchanged. Counts are scoped, not weighted.

| ID | Subcriterion | Status |
|---|---|---|
| H06a | Exact policy boundary/suffix and original committed physical digest | DONE scoped (CONT1048 baseline + H0015 contract) |
| H06b | Known source-issued boundary Carrier roster; exact claims, inverse vs head-live | DONE scoped (H0015 three profiles) |
| H06c | Prevent destructive proof-bearing legacy projection | DONE scoped (directory proof-bearing test) |
| H06d | Independent durable proof issuance at partial FIFO boundary, exact cold import | DONE scoped (all 3 profiles; direct and archived relation-only CFJP, H0017) |
| H06e | Durable generation/B1 pin and release protocol | PARTIAL (H0018 local direct full-head storage lifecycle; rowless CFJP issuance/transfer open) |
| H06f | Q live FIFO retention law, actual partial nonzero/zero-mass erasure | OPEN |

H0015 3/6 scoped. Roster is transient and does not certify product coordinates, owner completeness for unowned legacy rows, pin membership, or release authorization. H09 7/8 and H10 10/14 unchanged.

H0016 H06 4/6 scoped. Two real direct directory CFJP1131 partial cuts: first expired 2/retained 1, second expired 1/retained 1. Exact boundary source and original retained descriptor, expired retry keys, cold FIFO and inverse requirements, old physical WAL deletion, rehashed capsule rejected by exact proof verifier. Historical FIFO image is retained in full; no Q-specific selective coordinate GC or pin release. H09 7/8; H10 10/14 unchanged.

H0017 H06 4/6 scoped. H06d expanded from direct directory to direct+archived on all 3 profiles. Partial publication matrix 21 direct + 21 archived SIGKILL cases; 95 prior cases rerun. H06e/f still open. H09 7/8, H10 10/14 unchanged. Partial source-native proof issuance and actual WAL-prefix pruning now validated in directory, plain and encrypted single-file, with direct and three-generation archived inputs, two successive cuts, retained descriptor and semantic receipt equality, retry expiry, inverse requirements, cold FIFO, physical compaction, successor archive rotation and complete certified release. Historical coordinate image remains complete, not selectively erased.

H0018 H06 4/6 scoped; H06e local source-issued storage references, existing atomic publication and common physical generation retention, partial/last release, ABA, cold source verification, 42 acquisition/release SIGKILL cases. Native CFJP issuance/transfer is not yet implemented, so H06e not counted complete. H09 7/8, H10 10/14 unchanged.
H06e scoped detail: 7/9 (exact identity, common GC, multiple refs, atomic individual release, last-ref reclamation, cold/ABA, crash acquisition/release); native CFJP/B1 issuance and archived transfer, and partial-cut publisher integration remain open.
