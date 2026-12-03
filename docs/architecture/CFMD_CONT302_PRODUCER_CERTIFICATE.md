# CONT302 — source-bound physical producer, an incremental lemma

Status: ACTIVE P09 integration / local theorem, **not** a G07/X1–X4 semantic root proof.

## Domain and unique owner

Let `S` be a pinned `Arc<DirectRelationSetRoot>` and `r` a `RelationBaseDeltaAdvance` obtained from its exact `RelationBaseWitness` with the pinned schema/Γ. Let `L: StableRowHandle ⇀ PhysicalRowId` denote the source locator function, with independently versioned physical generations. `r` provides ordered deleted semantic handles `D` and ordered inserted semantic handles `I`, as well as the Γ-certified successor occurrence authority. `A` is the physical chunk admission (with physical IDs for inserted rows), owned by `DirectRelationRoot::prepare_from_receipt`.

For a legal source-bound transition, the target locator function is determined:

```
L' = (L restricted to dom(L) \ D) union { (I[j] -> A.inserted[j].physical_id) }
```

`r.certifies_transition` requires exact immutable source authority, exact delta and exact target revision; it is not based on ambient Rust `Eq` for Γ. `ChunkAuthority62::plan/apply` validates physical generations. `DirectRelationRoot::prepare_from_receipt` calculates `L'` exactly once and retains it with its successor physical pages and Γ occurrence witness.

## Lemma P09-302 (changed-frontier certification)

If (1) `DirectRelationCandidate` comes from the above private, checked constructor, (2) its exact `Arc` source and successor relation roots are those in `DirectRelationSetCandidate`, (3) receipt's source authority and successor Γ authority match, and (4) every source-deletion and target-insertion physical ID equals its corresponding producer-bound locator at that semantic handle, then the physical effects and the canonical locator successor derive from the *same* `A`. A second independent application of the edit to `L` cannot contribute additional semantic information; it checks an equality already enforced by the constructor.

The `DirectRelationSetCandidate.changed_relations` transiently retains only changed producer candidates. `physical_changes181` obtains physical row deltas directly from them. `certify_source_bound_locations302` checks source `Arc` identity, producer→catalog relation `Arc` identity, exact changed handle sequences, and per-edit physical IDs with generations. `assemble_source_physical_effects181` consumes that certificate rather than patching a second locator map and comparing it. This is not hash equality and does not discard any Γ/Bag/Set semantics.

**Proof scope limitation:** This is an in-process constructor/provenance proof of the locator transition, not a serialized cryptographic receipt, independent proof checker, WAL authentication, schema/Γ completeness certification or a universal `Revision` replacement. The changed candidate's private construction is a crucial trusted invariant; if future code exposes constructors/unsafe mutation, this proof must be revisited. The public committed world still retains logical `Revision`, direct root, and historical index.

## Hostile obligations and acceptance

- Source `Arc` substitution with equal row data: reject.
- Stale target revision/receipt: reject.
- Wrong physical generation on inserted slot or wrong removed slot: reject.
- Bag Γ FIFO and custom ASCII-case-insensitive equality: exact source witness, not physical payload equality.
- Compare target `L'` to the independent full replay oracle **in tests only**, never build a second map on production hot path.
- Untouched relations: same locator projections with target revision; no accidental relation drop.
- Mixed candidate with WAL/ownership/authorization/causal and retained contexts: regressions + multi-epoch proofs still required.

Complexity of locator *certification* after producer Apply is O(|D|+|I|) physical lookups plus bounded relation descriptor/authority checks, rather than a second map construction. This says nothing about the still-existing all-relations iteration, authenticated physical page encoding, eager FiniteModel, historical replay, or required durability syncs. No SQLite performance parity is claimed without matched measurements.

## Follow-on root cut-over

The next owner cut is broader than P09: `VerifiedSourceRoot` must be the exclusive semantic Γ + physical data authority, with typed revision views and history/causal/ownership as derivable, epoch-pinned evidence. `Candidate == committed future world` must hold across P04–P21, and the same root receipt must be WAL-authenticated, reopened and delivered to readers. Do not add an `Arc<CommittedRoot>` wrapper retaining the eager `Revision.state.model` as another payload authority.
