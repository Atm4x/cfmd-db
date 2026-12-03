# CONT1143 — native typed equivalence and exact compound coordinates (reconstructed MAIN)

Input: CONT1142 source-only + original NEXT_AGENT + supplied CONT1143 reasoning fragment. The previous CONT1143 code was unavailable; this is a new implementation, not recovery of its missing working tree. Canonical V4. Rust 1.100.0 offline locked. PASS653 6/7, zero downtime 13/17 (no promotion).

## Architecture
- `StructuralRoleKind1134::FoldText` is a deterministic relation from an active raw atom to its ASCII-folded class key. JoinEq, AntiJoin, FilterEqColumns and FilterEqConst use that key where the pinned equivalence module matches ASCII case-insensitive. Raw origin remains the output and physical occurrence identity. Fold over Mux/Union is supported; optional neutral control row participates only in inactive branches. Non-ASCII case is not folded.
- Existing persistent atom owner interns canonical keys without collisions; changed Scan roles fold once per distinct raw word, using the existing allocator-aware persistent set. Unchanged source roles share existing Arc controls. No new output-sized authority; previous specialized I64 paths retained. Folded predicates do not authorize non-injective storage Bag equivalence.
- Admit exact typed LiveEntityRef and HistoricalEntityId with full 128-bit identity, including domain distinctions. Lifecycle enforced by existing native model constraints; no truncation. Scoped native fixture rejects dangling references and partial deletion and permits removing entity with all live consumers, preserving historical ID.
- `ExactCompound1143` certifies the finite injective structural constructors Product, Sum, Option and Seq, recursively checking the schema equivalence graph. Raw values remain intact; lexicographic dictionary order is only a symbol ordering, not semantic ordering. Compound checkpoint tag reuses the existing durability row codec; reject malformed row shape and wrong type. No SQL fallback or compatibility promise. Compound non-injective/recursive/unordered semantics remain open.
- Finite independent folded-query oracle checks exact output raw rows, signed range accounting and B1 coordinates. New test file `typed_product1143.rs` covers two materializations with mixed operators, transformed/passthrough and staged/nonstaged migration, hidden retry, cold reopen and compaction; Unicode-vs-ASCII distinction, entity identity/lifecycle, compound nested values and N4096 stress.

## Changed source files
- `crates/kernel-query/src/{lib.rs,structural_product1134.rs,product_compound1143.rs}`
- `crates/kernel-plan/src/runtime_impl/{causal_atoms1142.rs,causal_structural_product1134.rs,causal_payload_product1130.rs}`
- `crates/kernel-plan/src/{tests.rs,test_parts/structural_product1134.rs,test_parts/typed_product1143.rs}`

## Completed checks
- V1: cargo check and initial folded 12/12 migration matrix, baseline exact text/F64 single cases; initial test build invocation interrupted before completion, not counted. V2: compile FAILED for unstable `BTreeSet::new_in` / missing AllocatorClone; resolved in V3 via existing persistent allocator-aware set. V3: 12/12 migration, 15/15 SIGKILL, entity lifecycle and folded N4096 passed. V4: cargo check exit 0, compound end-to-end test exit 0; final binary results below. No complete workspace suite run.

Validation cutoff UTC 2026-11-29T15:55:59.450390+00:00. Approximate reconstruction start UTC 15:35:36, 2026-11-29; elapsed about 20 minutes (packaging follows).

### Final V4 binary exits
```text
CONT1143_FOLD_RUNTIME mode=0 staged=false passthrough=true PASS
CONT1143_FOLD_RUNTIME mode=0 staged=true passthrough=true PASS
CONT1143_FOLD_RUNTIME mode=1 staged=false passthrough=true PASS
CONT1143_FOLD_RUNTIME mode=1 staged=true passthrough=true PASS
CONT1143_FOLD_RUNTIME mode=2 staged=false passthrough=true PASS
CONT1143_FOLD_RUNTIME mode=2 staged=true passthrough=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1300 filtered out; finished in 19.95s
cont1143_fold_passthrough EXIT=0
CONT1143_FOLD_RUNTIME mode=0 staged=false passthrough=false PASS
CONT1143_FOLD_RUNTIME mode=0 staged=true passthrough=false PASS
CONT1143_FOLD_RUNTIME mode=1 staged=false passthrough=false PASS
CONT1143_FOLD_RUNTIME mode=1 staged=true passthrough=false PASS
CONT1143_FOLD_RUNTIME mode=2 staged=false passthrough=false PASS
CONT1143_FOLD_RUNTIME mode=2 staged=true passthrough=false PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1300 filtered out; finished in 19.08s
cont1143_fold_transformed EXIT=0
CONT1143_FOLD_CRASH mode=0 point=extent_reserved PASS
CONT1143_FOLD_CRASH mode=0 point=extent_staged PASS
CONT1143_FOLD_CRASH mode=0 point=before_prepare PASS
CONT1143_FOLD_CRASH mode=0 point=after_prepare PASS
CONT1143_FOLD_CRASH mode=0 point=after_commit PASS
CONT1143_FOLD_CRASH mode=1 point=extent_reserved PASS
CONT1143_FOLD_CRASH mode=1 point=extent_staged PASS
CONT1143_FOLD_CRASH mode=1 point=before_prepare PASS
CONT1143_FOLD_CRASH mode=1 point=after_prepare PASS
CONT1143_FOLD_CRASH mode=1 point=after_commit PASS
CONT1143_FOLD_CRASH mode=2 point=extent_reserved PASS
CONT1143_FOLD_CRASH mode=2 point=extent_staged PASS
CONT1143_FOLD_CRASH mode=2 point=before_prepare PASS
CONT1143_FOLD_CRASH mode=2 point=after_prepare PASS
CONT1143_FOLD_CRASH mode=2 point=after_commit PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1300 filtered out; finished in 24.21s
cont1143_fold_crash_matrix EXIT=0
CONT1143_ENTITY_IDENTITY 128-bit exact live/historical lifecycle PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1300 filtered out; finished in 0.07s
cont1143_entity_identity_and_lifecycle EXIT=0
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1300 filtered out; finished in 3.58s
cont1142_text_passthrough EXIT=0
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1300 filtered out; finished in 3.32s
cont1142_text_transformed EXIT=0
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1300 filtered out; finished in 3.29s
cont1142_typed_passthrough EXIT=0
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1300 filtered out; finished in 3.24s
cont1142_typed_transformed EXIT=0
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1300 filtered out; finished in 3.87s
cont1142_typed_crash_matrix EXIT=0
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1300 filtered out; finished in 3.81s
cont1142_text_crash_matrix EXIT=0
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1300 filtered out; finished in 3.50s
cont1141_nested_rank_large_runtime EXIT=0
CONT1143_COMPOUND Product/Sum/Option/Seq exact FIFO recovery PASS; EXIT=0
CONT1143_FOLD_LARGE before=(6147, 8388608, 344250, 8388608) after=(14343, 16777216, 458994, 16777216) births=8388608 ranges=4096
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1300 filtered out; finished in 6.27s
LARGE_EXIT=0
```

## N4096 folded stress and allocation instrumentation
- Logical output: 8,388,608 → 16,777,216; 8,388,608 births, 4096 ranges. Owner descriptors: 6147 → 14343; encoded payload bytes: 344250 → 458994. These bytes are encoded state, not total RSS or heap.
- V4 instrumented whole-test wall 6.28 s, peak RSS 83040 KiB. V3 uninstrumented whole-test 6.54 s, peak RSS 79964 KiB; different binaries and instrumentation, no speedup claim.
- NativeAllocation phase data (examples, not global allocation totals):
```text
CONT1055_ALLOC_DOMAIN phase=payload1134_structural_capture domain=native elapsed_ns=25101958 alloc=60 grow=65 shrink=0 free=4 requested=886360 adopted=0 live_before=675840 live_after=1218152 peak_absolute=1218152 failures=0
CONT1055_ALLOC_DOMAIN phase=payload1134_structural_capture domain=native elapsed_ns=31994445 alloc=60 grow=65 shrink=0 free=4 requested=886360 adopted=0 live_before=1218152 live_after=1760464 peak_absolute=1760464 failures=0
CONT1055_ALLOC_DOMAIN phase=payload1134_structural_capture domain=native elapsed_ns=28334495 alloc=60 grow=65 shrink=0 free=4 requested=886360 adopted=0 live_before=1447976 live_after=1990288 peak_absolute=2302776 failures=0
CONT1055_ALLOC_DOMAIN phase=payload1134_structural_capture domain=native elapsed_ns=15380814 alloc=35 grow=38 shrink=0 free=2 requested=590744 adopted=0 live_before=1990288 live_after=2351680 peak_absolute=2351680 failures=0
CONT1055_ALLOC_DOMAIN phase=payload1134_structural_capture domain=native elapsed_ns=22983940 alloc=60 grow=65 shrink=0 free=4 requested=886360 adopted=0 live_before=1447976 live_after=1990288 peak_absolute=3008640 failures=0
CONT1055_ALLOC_DOMAIN phase=payload1134_structural_capture domain=native elapsed_ns=16793170 alloc=35 grow=38 shrink=0 free=2 requested=590744 adopted=0 live_before=1990288 live_after=2351680 peak_absolute=3008640 failures=0
CONT1055_ALLOC_DOMAIN phase=payload1134_structural_capture domain=native elapsed_ns=34422649 alloc=60 grow=65 shrink=0 free=4 requested=886360 adopted=0 live_before=675840 live_after=1218152 peak_absolute=3008640 failures=0
CONT1055_ALLOC_DOMAIN phase=payload1134_structural_capture domain=native elapsed_ns=20801905 alloc=60 grow=65 shrink=0 free=4 requested=886360 adopted=0 live_before=1218152 live_after=1760464 peak_absolute=3008640 failures=0
CONT1055_ALLOC_DOMAIN phase=payload1134_structural_capture domain=native elapsed_ns=22028394 alloc=60 grow=65 shrink=0 free=4 requested=886360 adopted=0 live_before=1447976 live_after=1990288 peak_absolute=3008640 failures=0
CONT1055_ALLOC_DOMAIN phase=payload1134_structural_capture domain=native elapsed_ns=15177960 alloc=35 grow=38 shrink=0 free=2 requested=590744 adopted=0 live_before=1990288 live_after=2351680 peak_absolute=3008640 failures=0
CONT1055_ALLOC_DOMAIN phase=payload1134_structural_capture domain=native elapsed_ns=33310770 alloc=70 grow=76 shrink=0 free=4 requested=1181488 adopted=0 live_before=1809368 live_after=2532152 peak_absolute=3008640 failures=0
CONT1055_ALLOC_DOMAIN phase=payload1134_structural_capture domain=native elapsed_ns=42011906 alloc=70 grow=76 shrink=0 free=4 requested=1181488 adopted=0 live_before=901120 live_after=1623904 peak_absolute=4091912 failures=0
CONT1055_ALLOC_DOMAIN phase=payload1134_structural_capture domain=native elapsed_ns=46419193 alloc=70 grow=76 shrink=0 free=4 requested=1181488 adopted=0 live_before=1623904 live_after=2346688 peak_absolute=4091912 failures=0
```

## Limits
No universal arbitrary Query rewrite or zero-downtime gate promotion. General non-injective storage Bag semantics, recursive/compound non-injective and unordered collections, nested relational Set/Aggregate, arbitrary bilateral composition and quotient work bound remain open. Full entity/compound migration and crash cross-product not completed; lifecycle and compound runtime fixtures are scoped. Historical authority after pruning, mixed lease, complete crash recertification and bounded writer pause remain open. No full workspace test run; compiler emitted warnings. No new SQLite N4096 timings; no external heaptrack or strace in this run. Allocation instrumentation and RSS are not isolated query latency. No I/H changes, cumulative MAIN patch, SQL routing/fallback or Legacy/Obsolete edits.
