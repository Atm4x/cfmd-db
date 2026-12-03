# CONT1176 — native composed Set algebra and retained structural graph, ZDM #14

Canonical input CONT1175. Rust 1.100.0 (0ef1bc386 2026-11-09); offline locked, jobs 2, test debug 0, codegen units 256, incremental disabled. PASS653 6/7; ZDM 13/17; I strict 2/10; H scoped 5/10. No broad gate promotion. First observed UTC 2026-11-30T16:05:55+00:00; pre-packaging UTC 2026-11-30T16:24:52.799426+00:00; elapsed 0:18:57.799426. Excludes final packaging.

## Active cutover

- `structural_product1134.rs`: schema-derived multiplicity routing `set_semantics1176`, split reduction compiler into input walk and `reduce_shape1176`; native nested Distinct/Group, quotient at Set Project/Union boundaries, terminal reduction reuse. `SetDifference1176` consumes two independently reduced Set operands; full canonical tuple-class support membership excludes left rows if right present; no Bag FIFO cancellation. Left raw representative and logical order remain, consumed roles hidden, synthetic control has no physical leaf. Bag rank Difference remains its own active producer. Set roots no longer route through Bag key-product ownership.
- `causal_structural_product1134.rs`: exact full tuple support anti-membership with the existing semantic atom transform, rebuild and validation against immutable role graph, COW role reuse; existing `ReductionCut1171`/FirstWitness paths retained. No second graph owner or dense path. Factor row budget unchanged.
- `owner_types.rs`, `bundle/gamma_pair.rs`: replace retained `NativeSet(Arc<RelationValue>)` with one `NativeSet(Arc<PayloadInput1130>)`, reusing the active graph producer. Scan COW requires exact immutable physical content/order/coordinate lineage; derived roles reuse exact dependencies/content. Decode bounded current representatives for reads/digest. If output role pointer is shared, exact empty delta; otherwise `RelationDelta::between_values` on terminal Set outputs. Private atom vocabulary refreshed via the same producer at count > 2× current role row/class-width budget +64; this is not a fallback or historical atom owner. No persistent second ready-row cache. Affected scans/derived roles, dictionary and digest still have nontrivial rebuild/scan cost; not a universal incremental bound.
- `carrier_observation.rs` and `causal_checkpoint416.rs`: direct derived Set grammar selection and CFSF1121 durable acceptance synchronized, existing encoded commitment and independent import validation unchanged. No wire format change, no compatibility adapter.
- `cont1171_native_reduction.rs`: 20→32 roots; direct Union/Project/Join/Difference/AntiJoin/Filter/Group over derived Set, raw folded aliases, nonempty Difference, nested empty right, self-difference empty, projection/group over difference. Exact finite evaluator, signed deltas, concurrent rolling migration, three profiles, snapshots, cold reopen and compaction. Twenty Set images per profile forged with substituted digest, independent import rejection (60 cases); structural envelope validation alone deliberately not authorization. New N4096 workload with four composed Set roots, exact analytical oracle over 68,719,476,736 logical join occurrences; no enumeration of that mass. Raw representative changes A0→a0 without semantic delta; inserted A32 exact. Physical B1 and historical FirstWitness remain distinct. All seven changed source/test files verified against original manifest; no unrelated legacy/vendor edits.

## N4096: retained graph vs prior same-iteration ready-row Set owner

Two sequential ABBA blocks, immutable before/after graph-retention binaries, same fixture (four composed Set roots), no concurrent regression/check jobs started during paired tests. A = complete algebra, retained ready-row Set; B = canonical retained graph. All eight exit 0. Single workload, unoptimized test profile, not SQLite or general performance claim. Requested bytes are cumulative build-phase allocator census, peak RSS is full test process. Native live delta recorded by B only.

| Run | A/B | Build ms | Commit ms | Peak RSS KiB |
|---|---|---:|---:|---:|
| A1 | A | 1215.476 | 540.959 | 86356 |
| B1 | B | 1025.881 | 202.619 | 102996 |
| B2 | B | 922.368 | 196.380 | 102680 |
| A2 | A | 909.855 | 510.040 | 86896 |
| A3 | A | 877.514 | 477.441 | 86120 |
| B3 | B | 974.965 | 191.521 | 102680 |
| B4 | B | 993.055 | 197.669 | 102764 |
| A4 | A | 976.648 | 489.703 | 86136 |

Median build 943.252→984.010 ms; median commit 499.871→197.024 ms (2.54× speedup, 60.6% less elapsed); median peak RSS 86246→102722 KiB (19.1% increase). Both requested build bytes 28,694,744; B native live delta 15,141,856 bytes; B shared 18/27 scan roles and 19 derived roles. Union 64→66; Project/Difference/Group each 32→33.

## Residuals and decisions

The previous CONT1175 Set Difference rejection is resolved for the reproduced typed derived Set composition. No claim for all arbitrary relational queries. Physical base Set scans remain rejected by structural Scan; broader typed durability admission must be synchronized, not weakened. General PromoteToBag, TopK, zero-width terminal structural output, arbitrary crossing/rank and actual touched-key/output-sensitive budget remain open. No dedicated long-churn atom-compaction trigger test yet. COW retention increases live memory/peak RSS; no sharing of graph owners across independent materializations claimed. No full workspace test suite or SQLite comparison executed. #15 mixed/object/inverse/cascade group, cumulative credit/FIFO, #16 integrated crash recertification and #17 bounded writer pause remain open.

## Completed canonical exact exits

- `build1176c` exit 0 — Finished `test` profile [unoptimized] target(s) in 1m 22s
- `matrix1176c` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1581 filtered out; finished in 25.58s
- `n4096c` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1581 filtered out; finished in 4.73s
- `check1176final` exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 1m 46s
- `final1176-cont1121_factor_set_migration_lease` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1581 filtered out; finished in 5.36s
- `final1176-cont1121_large_factor_set_migration_lease` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1581 filtered out; finished in 26.71s
- `final1176-cont1146_first_witness` exit 0 — test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 1576 filtered out; finished in 16.85s
- `final1176-cont1163` exit 0 — test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 1576 filtered out; finished in 13.82s
- `final1176-cont1168` exit 0 — test result: ok. 6 passed; 0 failed; 1 ignored; 0 measured; 1575 filtered out; finished in 6.40s
- `final1176-cont1170_hidden_witness_crash_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1581 filtered out; finished in 46.75s
- `final1176-cont1170_hidden_witness_dense_class_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1581 filtered out; finished in 0.05s
- `final1176-cont1170_hidden_witness_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1581 filtered out; finished in 12.41s
- `final1176-cont1170_hidden_witness_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1581 filtered out; finished in 6.47s
- `final1176-cont1170_hidden_witness_tree_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1581 filtered out; finished in 1.16s
- `final1176-cont1171_reduction_crash_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1581 filtered out; finished in 147.15s
- `final1176-cont1171_reduction_exact_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1581 filtered out; finished in 4.16s
- `final1176-cont1171_reduction_exact_wide_and_nonfinite` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1581 filtered out; finished in 0.00s
- `final1176-cont1171_reduction_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1581 filtered out; finished in 6.45s
- `final1176-cont1172_compound_rank_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1581 filtered out; finished in 12.48s
- `final1176-cont1172_fused_bucket_selective_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1581 filtered out; finished in 0.01s
- `final1176-cont1173_boundary_support_exact_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1581 filtered out; finished in 0.05s
- `final1176-cont1174_hidden_witness_selects_reduction_geometry` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1581 filtered out; finished in 0.00s
- `final1176-cont1174_quotient_budget_and_empty` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1581 filtered out; finished in 0.00s
- `final1176-cont1174_quotient_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1581 filtered out; finished in 7.22s
- `final1176-ingress_i0019` exit 0 — test result: ok. 8 passed; 0 failed; 2 ignored; 0 measured; 1572 filtered out; finished in 59.40s
- `final1176-parallel_history_` exit 0 — test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 1554 filtered out; finished in 41.95s
- `abba1176-B1` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1581 filtered out; finished in 4.39s
- `abba1176-B2` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1581 filtered out; finished in 4.17s
- `abba1176-B3` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1581 filtered out; finished in 4.38s
- `abba1176-B4` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1581 filtered out; finished in 4.25s

Canonical production code is the retained-graph candidate, with all 24 unique targeted test filters (22 final regression filters + migration matrix + N4096) on the same immutable binary, plus the 4 repeated B measurement runs, workspace all-target check and build. Ignored prior cases remain ignored. The following intermediate before/after experiments are evidence, not separate published versions.

## Intermediate exact exits (not canonical)

- `build1176` exit 0 — Finished `test` profile [unoptimized] target(s) in 1m 46s
- `matrix1176` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1580 filtered out; finished in 22.87s
- `build1176b` exit 0 — Finished `test` profile [unoptimized] target(s) in 1m 48s
- `matrix1176b` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1581 filtered out; finished in 26.34s
- `n4096b` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1581 filtered out; finished in 5.39s
- `crash1176b` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1581 filtered out; finished in 118.92s
- `pre1176-cont1146_first_witness` exit 0 — test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 1575 filtered out; finished in 11.51s
- `pre1176-cont1170_hidden_witness_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1580 filtered out; finished in 7.87s
- `pre1176-cont1171_reduction_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1580 filtered out; finished in 4.56s
- `pre1176-cont1174_quotient_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1580 filtered out; finished in 5.78s
- `abba1176-A1` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1581 filtered out; finished in 5.65s
- `abba1176-A2` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1581 filtered out; finished in 5.21s
- `abba1176-A3` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1581 filtered out; finished in 5.24s
- `abba1176-A4` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1581 filtered out; finished in 5.08s

Initial test invocation used an incorrect executable location and exited 127; corrected executable discovery and reran successfully. No semantic failure in completed tests of retained graph candidate. Earlier candidate ready-row owner removed; no legacy/obsolete source edits, no compatibility or alternate serving path.

## Selected canonical case evidence

```text
CONT1171_REDUCTION mode=0 roots=32 attempts=3 PASS
CONT1171_REDUCTION mode=1 roots=32 attempts=3 PASS
CONT1171_REDUCTION mode=2 roots=32 attempts=3 PASS
CONT1176_SET_ALGEBRA_N4096 input_join_mass=68719476736 union=64->66 project=32->33 difference=32->33 group=32->33 build_ms=957.210 commit_ms=258.558 native_requested=28694744 native_live_delta=15141856 shared_scans=18/27 shared_derived=19 PASS
CONT1119_TRANSFORMED_OBSERVATIONS mode=0 n=32 staged=false paired=false factor=true canonical=true retries=2 cross_self_count cold PASS
CONT1120_FORGED_COUNT mode=0 staged=false factor_and_anti_rejected PASS
CONT1119_TRANSFORMED_OBSERVATIONS mode=0 n=3 staged=false paired=false factor=true canonical=true retries=2 cross_self_count cold PASS
CONT1120_FORGED_COUNT mode=0 staged=true factor_and_anti_rejected PASS
CONT1119_TRANSFORMED_OBSERVATIONS mode=0 n=32 staged=true paired=false factor=true canonical=true retries=2 cross_self_count cold PASS
CONT1120_FORGED_COUNT mode=0 staged=true factor_and_anti_rejected PASS
CONT1119_TRANSFORMED_OBSERVATIONS mode=0 n=3 staged=true paired=false factor=true canonical=true retries=2 cross_self_count cold PASS
CONT1120_FORGED_COUNT mode=1 staged=false factor_and_anti_rejected PASS
CONT1119_TRANSFORMED_OBSERVATIONS mode=1 n=32 staged=false paired=false factor=true canonical=true retries=2 cross_self_count cold PASS
CONT1120_FORGED_COUNT mode=1 staged=false factor_and_anti_rejected PASS
CONT1119_TRANSFORMED_OBSERVATIONS mode=1 n=3 staged=false paired=false factor=true canonical=true retries=2 cross_self_count cold PASS
CONT1120_FORGED_COUNT mode=1 staged=true factor_and_anti_rejected PASS
CONT1119_TRANSFORMED_OBSERVATIONS mode=1 n=32 staged=true paired=false factor=true canonical=true retries=2 cross_self_count cold PASS
CONT1120_FORGED_COUNT mode=1 staged=true factor_and_anti_rejected PASS
CONT1119_TRANSFORMED_OBSERVATIONS mode=1 n=3 staged=true paired=false factor=true canonical=true retries=2 cross_self_count cold PASS
CONT1120_FORGED_COUNT mode=2 staged=false factor_and_anti_rejected PASS
CONT1119_TRANSFORMED_OBSERVATIONS mode=2 n=32 staged=false paired=false factor=true canonical=true retries=2 cross_self_count cold PASS
CONT1120_FORGED_COUNT mode=2 staged=false factor_and_anti_rejected PASS
CONT1119_TRANSFORMED_OBSERVATIONS mode=2 n=3 staged=false paired=false factor=true canonical=true retries=2 cross_self_count cold PASS
CONT1120_FORGED_COUNT mode=2 staged=true factor_and_anti_rejected PASS
CONT1119_TRANSFORMED_OBSERVATIONS mode=2 n=32 staged=true paired=false factor=true canonical=true retries=2 cross_self_count cold PASS
CONT1120_FORGED_COUNT mode=2 staged=true factor_and_anti_rejected PASS
CONT1119_TRANSFORMED_OBSERVATIONS mode=2 n=3 staged=true paired=false factor=true canonical=true retries=2 cross_self_count cold PASS
CONT1146_SEMANTIC_CRASH recursive=true witness=true aligned=false mode=0 point=extent_reserved PASS
CONT1146_SEMANTIC_CRASH recursive=true witness=true aligned=false mode=0 point=extent_staged PASS
CONT1146_SEMANTIC_CRASH recursive=true witness=true aligned=false mode=0 point=before_prepare PASS
CONT1146_SEMANTIC_CRASH recursive=true witness=true aligned=false mode=0 point=after_prepare PASS
CONT1146_SEMANTIC_CRASH recursive=true witness=true aligned=false mode=0 point=after_commit PASS
CONT1146_SEMANTIC_CRASH recursive=true witness=true aligned=false mode=1 point=extent_reserved PASS
CONT1146_SEMANTIC_CRASH recursive=true witness=true aligned=false mode=1 point=extent_staged PASS
CONT1146_SEMANTIC_CRASH recursive=true witness=true aligned=false mode=1 point=before_prepare PASS
CONT1146_SEMANTIC_CRASH recursive=true witness=true aligned=false mode=1 point=after_prepare PASS
CONT1146_SEMANTIC_CRASH recursive=true witness=true aligned=false mode=1 point=after_commit PASS
CONT1146_SEMANTIC_CRASH recursive=true witness=true aligned=false mode=2 point=extent_reserved PASS
CONT1146_SEMANTIC_CRASH recursive=true witness=true aligned=false mode=2 point=extent_staged PASS
CONT1146_SEMANTIC_CRASH recursive=true witness=true aligned=false mode=2 point=before_prepare PASS
CONT1146_SEMANTIC_CRASH recursive=true witness=true aligned=false mode=2 point=after_prepare PASS
CONT1146_SEMANTIC_CRASH recursive=true witness=true aligned=false mode=2 point=after_commit PASS
CONT1146_WITNESS_LARGE input_mass=16777216 before=(4096, 4194304, 346092, 4194304) after=(8193, 4196352, 346326, 4196352) births=2048 ranges=2048 PASS
CONT1163_REPREPARE mode=0 n=4 offset=0 suffix=1 materialized=false original=after_prepare replacement=Some(("disabled", Some("before_write"))) retry_ms=18.827 scratch_requested=224 native_requested=14828 physical_requested=4170 persistent_requested=38912 history_requested=34 codec_requested=120 native_live_before=10816 native_live_after=11016 PASS
CONT1163_REPREPARE mode=0 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=Some(("disabled", Some("torn_body"))) retry_ms=14.248 scratch_requested=320 native_requested=16748 physical_requested=4670 persistent_requested=41320 history_requested=68 codec_requested=240 native_live_before=11016 native_live_after=11208 PASS
CONT1163_REPREPARE mode=0 n=4 offset=0 suffix=1 materialized=false original=after_prepare replacement=Some(("disabled", Some("torn_root"))) retry_ms=12.955 scratch_requested=224 native_requested=14828 physical_requested=4170 persistent_requested=38912 history_requested=34 codec_requested=120 native_live_before=10816 native_live_after=11016 PASS
CONT1163_REPREPARE mode=0 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=Some(("disabled", Some("after_sync"))) retry_ms=12.809 scratch_requested=320 native_requested=16748 physical_requested=4670 persistent_requested=41320 history_requested=68 codec_requested=240 native_live_before=11016 native_live_after=11208 PASS
CONT1163_REPREPARE mode=0 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=Some(("after_prepare", None)) retry_ms=12.874 scratch_requested=320 native_requested=16748 physical_requested=4670 persistent_requested=41320 history_requested=68 codec_requested=240 native_live_before=11016 native_live_after=11208 PASS
CONT1163_REPREPARE mode=0 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=Some(("after_commit", None)) retry_ms=0.121 scratch_requested=0 native_requested=0 physical_requested=0 persistent_requested=0 history_requested=0 codec_requested=0 native_live_before=11208 native_live_after=11208 PASS
CONT1163_REPREPARE mode=1 n=4 offset=0 suffix=1 materialized=false original=after_prepare replacement=Some(("disabled", Some("before_write"))) retry_ms=28.005 scratch_requested=224 native_requested=14828 physical_requested=4170 persistent_requested=38912 history_requested=34 codec_requested=2933 native_live_before=10816 native_live_after=11016 PASS
CONT1163_REPREPARE mode=1 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=Some(("disabled", Some("torn_body"))) retry_ms=43.915 scratch_requested=320 native_requested=16748 physical_requested=4670 persistent_requested=41320 history_requested=68 codec_requested=3053 native_live_before=11016 native_live_after=11208 PASS
CONT1163_REPREPARE mode=1 n=4 offset=0 suffix=1 materialized=false original=after_prepare replacement=Some(("disabled", Some("torn_root"))) retry_ms=11.242 scratch_requested=224 native_requested=14828 physical_requested=4170 persistent_requested=38912 history_requested=34 codec_requested=2933 native_live_before=10816 native_live_after=11016 PASS
CONT1163_REPREPARE mode=1 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=Some(("disabled", Some("after_sync"))) retry_ms=29.568 scratch_requested=320 native_requested=16748 physical_requested=4670 persistent_requested=41320 history_requested=68 codec_requested=3053 native_live_before=11016 native_live_after=11208 PASS
CONT1163_REPREPARE mode=1 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=Some(("after_prepare", None)) retry_ms=16.271 scratch_requested=320 native_requested=16748 physical_requested=4670 persistent_requested=41320 history_requested=68 codec_requested=3053 native_live_before=11016 native_live_after=11208 PASS
CONT1163_REPREPARE mode=1 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=Some(("after_commit", None)) retry_ms=0.113 scratch_requested=0 native_requested=0 physical_requested=0 persistent_requested=0 history_requested=0 codec_requested=0 native_live_before=11208 native_live_after=11208 PASS
CONT1163_REPREPARE mode=2 n=4 offset=0 suffix=1 materialized=false original=after_prepare replacement=Some(("disabled", Some("before_write"))) retry_ms=42.091 scratch_requested=224 native_requested=14828 physical_requested=4170 persistent_requested=38912 history_requested=34 codec_requested=3035 native_live_before=10816 native_live_after=11016 PASS
CONT1163_REPREPARE mode=2 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=Some(("disabled", Some("torn_body"))) retry_ms=41.965 scratch_requested=320 native_requested=16748 physical_requested=4670 persistent_requested=41320 history_requested=68 codec_requested=3155 native_live_before=11016 native_live_after=11208 PASS
CONT1163_REPREPARE mode=2 n=4 offset=0 suffix=1 materialized=false original=after_prepare replacement=Some(("disabled", Some("torn_root"))) retry_ms=19.354 scratch_requested=224 native_requested=14828 physical_requested=4170 persistent_requested=38912 history_requested=34 codec_requested=3035 native_live_before=10816 native_live_after=11016 PASS
CONT1163_REPREPARE mode=2 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=Some(("disabled", Some("after_sync"))) retry_ms=42.012 scratch_requested=320 native_requested=16748 physical_requested=4670 persistent_requested=41320 history_requested=68 codec_requested=3155 native_live_before=11016 native_live_after=11208 PASS
CONT1163_REPREPARE mode=2 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=Some(("after_prepare", None)) retry_ms=24.400 scratch_requested=320 native_requested=16748 physical_requested=4670 persistent_requested=41320 history_requested=68 codec_requested=3155 native_live_before=11016 native_live_after=11208 PASS
CONT1163_REPREPARE mode=2 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=Some(("after_commit", None)) retry_ms=0.117 scratch_requested=0 native_requested=0 physical_requested=0 persistent_requested=0 history_requested=0 codec_requested=0 native_live_before=11208 native_live_after=11208 PASS
CONT1163_NO_PREPARE mode=0 offset=0 PASS
CONT1163_REPREPARE mode=0 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=None retry_ms=28.243 scratch_requested=320 native_requested=16748 physical_requested=4670 persistent_requested=41320 history_requested=68 codec_requested=240 native_live_before=11016 native_live_after=11208 PASS
CONT1163_REPREPARE mode=0 n=4 offset=0 suffix=1 materialized=false original=after_commit replacement=None retry_ms=0.101 scratch_requested=0 native_requested=0 physical_requested=0 persistent_requested=0 history_requested=0 codec_requested=0 native_live_before=11016 native_live_after=11016 PASS
CONT1163_NO_PREPARE mode=1 offset=0 PASS
CONT1163_REPREPARE mode=1 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=None retry_ms=21.045 scratch_requested=320 native_requested=16748 physical_requested=4670 persistent_requested=41320 history_requested=68 codec_requested=3053 native_live_before=11016 native_live_after=11208 PASS
CONT1163_REPREPARE mode=1 n=4 offset=0 suffix=1 materialized=false original=after_commit replacement=None retry_ms=0.076 scratch_requested=0 native_requested=0 physical_requested=0 persistent_requested=0 history_requested=0 codec_requested=0 native_live_before=11016 native_live_after=11016 PASS
CONT1163_NO_PREPARE mode=2 offset=0 PASS
CONT1163_REPREPARE mode=2 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=None retry_ms=17.430 scratch_requested=320 native_requested=16748 physical_requested=4670 persistent_requested=41320 history_requested=68 codec_requested=3155 native_live_before=11016 native_live_after=11208 PASS
CONT1163_REPREPARE mode=2 n=4 offset=0 suffix=1 materialized=false original=after_commit replacement=None retry_ms=0.095 scratch_requested=0 native_requested=0 physical_requested=0 persistent_requested=0 history_requested=0 codec_requested=0 native_live_before=11016 native_live_after=11016 PASS
CONT1163_REPREPARE mode=0 n=4 offset=4 suffix=5 materialized=true original=after_prepare replacement=Some(("after_prepare", None)) retry_ms=62.594 scratch_requested=672 native_requested=52883 physical_requested=7214 persistent_requested=72856 history_requested=170 codec_requested=600 native_live_before=14880 native_live_after=18288 PASS
CONT1163_REPREPARE mode=1 n=4 offset=4 suffix=5 materialized=true original=after_prepare replacement=Some(("after_prepare", None)) retry_ms=24.172 scratch_requested=672 native_requested=52883 physical_requested=7214 persistent_requested=72856 history_requested=170 codec_requested=3968 native_live_before=14880 native_live_after=18288 PASS
CONT1163_REPREPARE mode=2 n=4 offset=4 suffix=5 materialized=true original=after_prepare replacement=Some(("after_prepare", None)) retry_ms=21.426 scratch_requested=672 native_requested=52883 physical_requested=7214 persistent_requested=72856 history_requested=170 codec_requested=4070 native_live_before=14880 native_live_after=18288 PASS
CONT1163_RECOVERED_LEASE mode=0 staged=false charge=Some((139535, 168062)) PASS
CONT1163_RECOVERED_LEASE mode=0 staged=true charge=Some((149919, 180750)) PASS
CONT1163_RECOVERED_LEASE mode=1 staged=false charge=Some((139535, 168062)) PASS
CONT1163_RECOVERED_LEASE mode=1 staged=true charge=Some((149919, 180750)) PASS
CONT1163_RECOVERED_LEASE mode=2 staged=false charge=Some((139535, 168062)) PASS
CONT1163_RECOVERED_LEASE mode=2 staged=true charge=Some((149919, 180750)) PASS
CONT1163_REPREPARE mode=0 n=4096 offset=1 suffix=1 materialized=false original=after_prepare replacement=None retry_ms=699.007 scratch_requested=320 native_requested=1299880 physical_requested=904709 persistent_requested=16282664 history_requested=68 codec_requested=240 native_live_before=1277488 native_live_after=1277480 PASS
CONT1168_GROUP_CRASH mode=0 point=before_write committed=false PASS
CONT1168_GROUP_CRASH mode=0 point=torn_body committed=false PASS
CONT1168_GROUP_CRASH mode=0 point=torn_root committed=false PASS
CONT1168_GROUP_CRASH mode=0 point=after_sync committed=true PASS
CONT1168_GROUP_CRASH mode=0 point=uncertain committed=true PASS
CONT1168_GROUP_CRASH mode=1 point=before_write committed=false PASS
CONT1168_GROUP_CRASH mode=1 point=torn_body committed=false PASS
CONT1168_GROUP_CRASH mode=1 point=torn_root committed=false PASS
CONT1168_GROUP_CRASH mode=1 point=after_sync committed=true PASS
CONT1168_GROUP_CRASH mode=1 point=uncertain committed=true PASS
CONT1168_GROUP_CRASH mode=2 point=before_write committed=false PASS
CONT1168_GROUP_CRASH mode=2 point=torn_body committed=false PASS
CONT1168_GROUP_CRASH mode=2 point=torn_root committed=false PASS
CONT1168_GROUP_CRASH mode=2 point=after_sync committed=true PASS
CONT1168_GROUP_CRASH mode=2 point=uncertain committed=true PASS
CONT1168_GROUP_LEASE mode=0 staged=true charges=[(2140, 468), (2156, 516)] PASS
CONT1168_GROUP_LEASE mode=1 staged=false charges=[(2140, 468), (2156, 516)] PASS
CONT1168_GROUP_LEASE mode=1 staged=true charges=[(2140, 468), (2156, 516)] PASS
CONT1168_GROUP_LEASE mode=2 staged=false charges=[(2140, 468), (2156, 516)] PASS
CONT1168_GROUP_LEASE mode=2 staged=true charges=[(2140, 468), (2156, 516)] PASS
CONT1168_GROUP mode=1 n=4 group_ms=30.806 metadata_requested=2160 persistent_requested=11544 PASS
CONT1168_GROUP mode=2 n=4 group_ms=9.745 metadata_requested=2160 persistent_requested=11544 PASS
CONT1168_STREAM mode=0 PASS
CONT1168_STREAM mode=1 PASS
CONT1168_STREAM mode=2 PASS
CONT1170_WITNESS_CRASH mode=0 point=extent_reserved PASS
CONT1170_WITNESS_CRASH mode=0 point=extent_staged PASS
CONT1170_WITNESS_CRASH mode=0 point=before_prepare PASS
CONT1170_WITNESS_CRASH mode=0 point=after_prepare PASS
CONT1170_WITNESS_CRASH mode=0 point=after_commit PASS
CONT1170_WITNESS_CRASH mode=1 point=extent_reserved PASS
CONT1170_WITNESS_CRASH mode=1 point=extent_staged PASS
CONT1170_WITNESS_CRASH mode=1 point=before_prepare PASS
CONT1170_WITNESS_CRASH mode=1 point=after_prepare PASS
CONT1170_WITNESS_CRASH mode=1 point=after_commit PASS
CONT1170_WITNESS_CRASH mode=2 point=extent_reserved PASS
CONT1170_WITNESS_CRASH mode=2 point=extent_staged PASS
CONT1170_WITNESS_CRASH mode=2 point=before_prepare PASS
CONT1170_WITNESS_CRASH mode=2 point=after_prepare PASS
CONT1170_WITNESS_CRASH mode=2 point=after_commit PASS
CONT1170_WITNESS mode=1 attempts=3 PASS
CONT1170_WITNESS mode=2 attempts=3 PASS
CONT1171_REDUCTION_CRASH mode=0 point=extent_reserved PASS
CONT1171_REDUCTION_CRASH mode=0 point=extent_staged PASS
CONT1171_REDUCTION_CRASH mode=0 point=before_prepare PASS
CONT1171_REDUCTION_CRASH mode=0 point=after_prepare PASS
CONT1171_REDUCTION_CRASH mode=0 point=after_commit PASS
CONT1171_REDUCTION_CRASH mode=1 point=extent_reserved PASS
CONT1171_REDUCTION_CRASH mode=1 point=extent_staged PASS
CONT1171_REDUCTION_CRASH mode=1 point=before_prepare PASS
CONT1171_REDUCTION_CRASH mode=1 point=after_prepare PASS
CONT1171_REDUCTION_CRASH mode=1 point=after_commit PASS
CONT1171_REDUCTION_CRASH mode=2 point=extent_reserved PASS
CONT1171_REDUCTION_CRASH mode=2 point=extent_staged PASS
CONT1171_REDUCTION_CRASH mode=2 point=before_prepare PASS
CONT1171_REDUCTION_CRASH mode=2 point=after_prepare PASS
CONT1171_REDUCTION_CRASH mode=2 point=after_commit PASS
```
