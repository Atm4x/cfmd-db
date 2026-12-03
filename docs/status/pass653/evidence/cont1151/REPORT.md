# CONT1151 — inherited rule codec, primitive ordering and historical complement shape
Canonical V4, Rust 1.100.0 offline locked. Edit execution started 2026-11-29T18:51:43+00:00, packaging 2026-11-29T19:08:08.599162+00:00 (986s, excluding initial source inspection). PASS653 6/7, ZDM 13/17, I local 11/13, H 5/10 unchanged.

## Changes
- `kernel-durability/checkpoint/revision_codec.rs`: decode entity rules into allocator-aware metadata staging, resolve inclusion graph before invoking existing `add_entity_rule`. The persisted field layout and encoder are unchanged. Valid transitive subtype rules using inherited capability fields decode and reencode byte-identically. Incompatible inclusion still rejected. Test restores three-level inclusion. No compatibility bypass.
- `kernel-plan/admission1090.rs`: allow recursive payload with primitive I64 FilterOrderConst/TopKWithTies keys when actual column origins prove scalar I64, no structural ordering, and constant (if used) is I64. Project/Union origins are tracked; primitive module is already schema-pinned and typechecked. Extra comparison work/bytes charged across scanned extent, history, prefix and comparison rounds. No credit limit raised. General recursive-key ordering remains denied; cost ledger is not an end-to-end CPU/IO pause theorem.
- `parallel_ingress_i0019.rs`: 48 scoped stale ordering guard combinations (two recursive shapes, two ordered operators, three backends, two lease phases, two rewrite modes), with stale conflict, exact retry, credit, ABA, raw results, historical formation and cold reconstruction. Head guard in the finalized fixture is scalar/joint (not a distinct head ordered capsule); stale ordered capsules are the positive tested scope.
- `parallel_ingress_i0007.rs`: replace inherited-rule baseline blocker with 12 live rolling lease combinations; four guarded commits, rejected invalid capability/cross-field updates, retry preserves credit, source/target oracle, cold recovery before and after attempted checkpoint. The independent target-only witness removal case still checked on non-inherited rule fixtures. The full combined field/query destructive checkpoint stays blocked.
- `rowless_runtime371.rs` and `history_index.rs`: exact equality of scalar and joint observation maps added to existing cold relational capsule parity. Negative unit oracle checks missing route and changed exact scalar/group; no skipped or synthetic capsule.
- `store/migration_history.rs`: complement pair must respect carrier/keeps_alive container presence: cannot insert into absent target, remove from absent source, or claim unchanged empty membership/presence as an edit. Existing membership reversal/ordering/disjointness remains. Exhaustive 512 shape cases against an independent finite state-pair oracle. This is a necessary local shape constraint only; it cannot certify actual historical preimage without source authority. No lower durability guard removed.

## Verification
V4 production build, workspace all targets check, new tests, inherited rule codec and presence oracle, historical H and selected Γ/ingress regressions. Exit details below. The V1 high-cost ordered head+stale fixture parked the second writer; stopped. V2 fixture initially failed due to expecting zero instead of one domain binder lookup for the shallow recursive type. V3 fixes that assertion, retains credit ceilings and narrows head observation. V4 changes only the lower complement shape and its oracle. Earlier uncompleted tests are not counted. Final V4: 3 new plan tests, 25 selected historical Γ tests, 28 H runtime tests, 14 ingress regression tests and 2 baseline-negative ignored. Full workspace test suite not run. N4096 existing capability workload (4096 entities, not 4096 relation rows): 7.47s, peak RSS 87104 KiB; catalog workload (4096 entities): 3.40s, peak RSS 69980 KiB. Both PASS with CFMD_ALLOC_PHASES=1 and GNU time, executed while other tests/checks were running; not isolated latency or AB performance comparison. Raw logs include allocation domain census. No new SQLite comparison, no universal allocator/writer pause claim.

## Remaining shared Γ blockers
`certify_historical_operator_classes721`: source-bound exact original occurrence/guard/complement and retained source archive for mixed epochs; scalar/joint maps now cold-checked, but not a sealed lower proof. `certify_query_source_archive722`, `validate_query_source_issuer722`, publisher `source_issued_query722`: field-rewrite epochs still fail closed. CPH1 exact source binding does not itself establish complete retained B1 lineage, particularly for native pin/transfer/release, coordinate erasure and ordinary guarded mixed publication. Do not remove lower checks or substitute opaque digest. Historical catalog presence has a live regression and local shape oracle, not generalized destructive-cut authority. Product proof owners, original stale retry after loss, deeper nonlinear credit bounds, arbitrary crossing/relational aggregate, and bounded writer pause remain open.

## Exits
- build-v1: 0
- build-v2: 0
- build-v3: 0
- build-v4: 0
- check: 0
- codec-unit: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 712 filtered out; finished in 0.00s
- final-cont1150_recursive: 0 — test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 1471 filtered out; finished in 13.34s
- final-cont627_retained_formation_guards: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1474 filtered out; finished in 0.21s
- final-cont692_source_issued_relation_observation: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1474 filtered out; finished in 0.13s
- final-cont731_multiple_forest: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1474 filtered out; finished in 0.00s
- final-durability-cont1151_inherited_entity_rule: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 713 filtered out; finished in 0.00s
- final-durability-cont695: 0 — test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 712 filtered out; finished in 0.00s
- final-durability-cont864: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 713 filtered out; finished in 0.00s
- final-h: 0 — test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 1447 filtered out; finished in 36.61s
- final-ingress_i0007_capability_rolling_lease: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1474 filtered out; finished in 1.22s
- final-ingress_i0011_catalog_rolling_lease: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1474 filtered out; finished in 2.23s
- final-ingress_i0019: 0 — test result: ok. 8 passed; 0 failed; 2 ignored; 0 measured; 1465 filtered out; finished in 28.29s
- final-workspace: 0
- order-v1: 143
- order-v2: 101 — test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1473 filtered out; finished in 0.02s
- presence-oracle: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 713 filtered out; finished in 0.00s
- v2-cont1150_recursive_composite_rolling_lease: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1473 filtered out; finished in 6.97s
- v2-cont627_retained_formation_guards: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1473 filtered out; finished in 0.26s
- v2-cont692_source_issued_relation_observation: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1473 filtered out; finished in 0.14s
- v2-cont731_multiple_forest: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1473 filtered out; finished in 0.00s
- v3-cont1151_cold_scalar_and_joint_observation_parity: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1474 filtered out; finished in 0.00s
- v3-cont1151_inherited_rule_codec_rolling_lease: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1474 filtered out; finished in 1.76s
- v3-cont1151_recursive_payload_scalar_order: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1474 filtered out; finished in 12.05s
- v4-checkpoint-codec: 0 — test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 698 filtered out; finished in 0.26s
- v4-gamma-cont627: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1474 filtered out; finished in 0.26s
- v4-gamma-cont692: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1474 filtered out; finished in 0.23s
- v4-gamma-cont694: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1474 filtered out; finished in 0.17s
- v4-gamma-cont695: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1474 filtered out; finished in 0.52s
- v4-gamma-cont696: 0 — test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1473 filtered out; finished in 0.72s
- v4-gamma-cont697_native_mixed_owned: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1474 filtered out; finished in 2.79s
- v4-gamma-cont698: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1474 filtered out; finished in 0.33s
- v4-gamma-cont699: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1474 filtered out; finished in 0.21s
- v4-gamma-cont721_rowlocal_seven_real: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1474 filtered out; finished in 3.87s
- v4-gamma-cont722: 0 — test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 1471 filtered out; finished in 5.06s
- v4-gamma-cont724: 0 — test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 1472 filtered out; finished in 5.87s
- v4-gamma-cont725: 0 — test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1473 filtered out; finished in 9.84s
- v4-gamma-cont726: 0 — test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1473 filtered out; finished in 20.95s
- v4-gamma-cont728: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1474 filtered out; finished in 0.00s
- v4-gamma-cont730: 0 — test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1473 filtered out; finished in 9.65s
- v4-gamma-cont731: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1474 filtered out; finished in 0.00s
- v4-gamma: 0
- v4-h: 0 — test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 1447 filtered out; finished in 57.20s
- v4-h0018: 0 — test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 711 filtered out; finished in 1.30s
- v4-ingress-cont1150_recursive: 0 — test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 1471 filtered out; finished in 14.95s
- v4-ingress-ingress_i0007_capability_rolling_lease: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1474 filtered out; finished in 0.97s
- v4-ingress-ingress_i0011_catalog_rolling_lease: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1474 filtered out; finished in 2.56s
- v4-ingress-ingress_i0019: 0 — test result: ok. 8 passed; 0 failed; 2 ignored; 0 measured; 1465 filtered out; finished in 42.93s
- v4-ingress: 0
- v4-new: 0 — test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 1472 filtered out; finished in 21.26s
- v4-profile-ingress_i0007_capability_profile: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1474 filtered out; finished in 7.47s
- v4-profile-ingress_i0011_catalog_profile: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1474 filtered out; finished in 3.40s
- v4-workspace: 0
