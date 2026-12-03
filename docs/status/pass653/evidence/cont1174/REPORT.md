# CONT1174 — native structural quotient, ZDM #14

Input canonical CONT1173. Rust 1.100.0 (0ef1bc386 2026-11-09), offline locked, jobs 2, test debug 0, codegen units 256, incremental disabled. First observed UTC 2026-11-30T14:53:43+00:00, pre-packaging UTC 2026-11-30T15:13:08.780241+00:00, elapsed 0:19:25.780241. Excludes final packaging. PASS653 6/7; ZDM 13/17; I strict 2/10; H scoped 5/10. No broad gate promoted.

## Active cutover

`ReductionResult1174` distinguishes Count, Sum and Quotient. `ReductionAnnotation1174` distinguishes measured arbitrary-precision count/sum/nonfinite from support-only lexicographic first witness. Quotient does not allocate/compute exact multiplicity or require i64 count conversion. Empty quotient has no synthetic global row. Shared graph compiler accepts direct composed Distinct and nested Group over Distinct. `FirstWitnessGeometry1174` selects scan-only tree specialization or native reduction for multi-axis/cyclic projections; existing witness slices preserve original B1 coordinates across all roles. Geometry selected at compilation, not a fallback. Existing active Factor/Gamma workload-selected producers are preserved as distinct producers; no obsolete compatibility path, no new durable encoding. The extensional Set owner retains current representatives; the promoted Bag owner retains historic FIFO witness. Cold importer independently reconstructs exact ordered Set result, checks existing commitment. 8 direct Set roots checked with 3 profiles and hostile substitution of digest in reissued CFSF1121 envelope. 20-root reduction and 8-root witness matrices include migration, signed deltas, exact cold recovery/compaction; 15 crash points each. Existing finite measured oracle extended with quotient first-witness checks (32,768 quotient cases on count branch), wide 2^72 support tested without COUNT overflow. Native allocator requested bytes cumulative, not peak or full RSS; ordinary maps and output allocations not all in domain.

## Residual / decisions

Scan-only multi-axis/cyclic witness scope is not arbitrary promoted Distinct over composed graphs. Direct structural Set grammar is not universal; output budget unchanged, greedy elimination and support growth can reject other legal queries. No universal touched-key update bound; currently graph reduction may rebuild. Existing fast tree and Factor producers retained because they serve active distinct workloads. No SQL/dense fallback or backward compatibility. No full workspace test or SQLite comparison. ZDM #15–17 remain open. No legacy/vendor edits.

## Builds and exact completed exits

Initial check/build succeeded; one intermediate test build failed on Vec versus &Vec comparison in fixture, corrected. First final production test build exit 0. Old `cont1146_first_witness_hidden_key_rejected` assertion expected the now implemented multi-axis grammar to be rejected; replaced by positive native reduction geometry test (production unchanged). Final test-only rebuild adds budget/empty quotient oracle and updated obsolete rejection assertion. Workspace all-target check exit 0 on production source prior to these final test-only edits. Exact completed tests below; no empty/incomplete filter counted as pass. During the final test-only relink, ingress subprocess spawning returned ENOENT for the nested prefix crash matrix (7 other tests passed, 2 ignored); the isolated matrix then passed on the stable final executable. The obsolete FirstWitness rejection assertion was also replaced and all six tests passed on the final executable. Both original failed exits are retained below. Final production sources were unchanged by these fixture edits.

- `final-cont1121_factor_set_migration_lease` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1579 filtered out; finished in 4.69s
- `final-cont1121_large_factor_set_migration_lease` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1579 filtered out; finished in 20.33s
- `final-cont1146_first_witness` exit 101 — test result: FAILED. 5 passed; 1 failed; 0 ignored; 0 measured; 1574 filtered out; finished in 19.17s
- `final-cont1163` exit 0 — test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 1575 filtered out; finished in 15.29s
- `final-cont1168` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1580 filtered out; finished in 0.08s / test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1580 filtered out; finished in 0.02s / test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1580 filtered out; finished in 0.02s / test result: ok. 6 passed; 0 failed; 1 ignored; 0 measured; 1574 filtered out; finished in 5.82s
- `final-cont1170_hidden_witness_crash_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1579 filtered out; finished in 18.75s
- `final-cont1170_hidden_witness_dense_class_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1579 filtered out; finished in 0.13s
- `final-cont1170_hidden_witness_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1579 filtered out; finished in 2.91s
- `final-cont1170_hidden_witness_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1579 filtered out; finished in 5.60s
- `final-cont1170_hidden_witness_tree_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1579 filtered out; finished in 0.57s
- `final-cont1171_reduction_crash_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1579 filtered out; finished in 113.45s
- `final-cont1171_reduction_exact_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1579 filtered out; finished in 4.42s
- `final-cont1171_reduction_exact_wide_and_nonfinite` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1579 filtered out; finished in 0.00s
- `final-cont1171_reduction_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1579 filtered out; finished in 21.70s
- `final-cont1171_reduction_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1579 filtered out; finished in 5.30s
- `final-cont1172_compound_rank_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1579 filtered out; finished in 12.45s
- `final-cont1172_fused_bucket_selective_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1579 filtered out; finished in 0.05s
- `final-cont1173_boundary_support_exact_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1579 filtered out; finished in 0.06s
- `final-cont1174_hidden_witness_selects_reduction_geometry` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1579 filtered out; finished in 0.00s
- `final-cont1174_quotient_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1579 filtered out; finished in 7.30s
- `final-ingress_i0019` exit 101 — test result: FAILED. 7 passed; 1 failed; 2 ignored; 0 measured; 1570 filtered out; finished in 39.69s
- `final-parallel_history_` exit 0 — test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 1552 filtered out; finished in 56.69s
- `initial-cont1170_hidden_witness_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1578 filtered out; finished in 8.46s
- `initial-cont1171_reduction_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1578 filtered out; finished in 15.05s
- `initial-cont1174_hidden_witness_selects_reduction_geometry` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1578 filtered out; finished in 0.00s
- `recheck-cont1146_first_witness` exit 0 — test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 1575 filtered out; finished in 16.25s
- `recheck-cont1146_first_witness_hidden_key_native` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1580 filtered out; finished in 0.00s
- `recheck-cont1174_hidden_witness_selects_reduction_geometry` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1580 filtered out; finished in 0.00s
- `recheck-cont1174_quotient_budget_and_empty` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1580 filtered out; finished in 0.09s
- `recheck-cont1174_quotient_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1580 filtered out; finished in 8.37s
- `recheck-ingress_i0019_nested_prefix_crash_matrix1149` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1580 filtered out; finished in 4.65s
- `workspace-check` exit 0
- `build1174` exit 0
- `build1174b` exit 101
- `build1174c` exit 0
- `build1174d` exit 0

## Case evidence and N4096 measurements

Single runs, not ABBA; no SQLite comparison.

```text
test tests::cont1121_factor_set_migration_lease ... CONT1120_FORGED_COUNT mode=0 staged=false factor_and_anti_rejected PASS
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
test tests::cont1121_large_factor_set_migration_lease ... CONT1119_TRANSFORMED_OBSERVATIONS mode=0 n=4096 staged=true paired=false factor=true canonical=true retries=2 cross_self_count cold PASS
CONT1163_REPREPARE mode=0 n=4 offset=0 suffix=1 materialized=false original=after_prepare replacement=Some(("disabled", Some("before_write"))) retry_ms=15.617 scratch_requested=224 native_requested=14828 physical_requested=4170 persistent_requested=38912 history_requested=34 codec_requested=120 native_live_before=10816 native_live_after=11016 PASS
CONT1163_REPREPARE mode=0 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=Some(("disabled", Some("torn_body"))) retry_ms=11.799 scratch_requested=320 native_requested=16748 physical_requested=4670 persistent_requested=41320 history_requested=68 codec_requested=240 native_live_before=11016 native_live_after=11208 PASS
CONT1163_REPREPARE mode=0 n=4 offset=0 suffix=1 materialized=false original=after_prepare replacement=Some(("disabled", Some("torn_root"))) retry_ms=13.572 scratch_requested=224 native_requested=14828 physical_requested=4170 persistent_requested=38912 history_requested=34 codec_requested=120 native_live_before=10816 native_live_after=11016 PASS
CONT1163_REPREPARE mode=0 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=Some(("disabled", Some("after_sync"))) retry_ms=87.624 scratch_requested=320 native_requested=16748 physical_requested=4670 persistent_requested=41320 history_requested=68 codec_requested=240 native_live_before=11016 native_live_after=11208 PASS
CONT1163_REPREPARE mode=0 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=Some(("after_prepare", None)) retry_ms=16.671 scratch_requested=320 native_requested=16748 physical_requested=4670 persistent_requested=41320 history_requested=68 codec_requested=240 native_live_before=11016 native_live_after=11208 PASS
CONT1163_REPREPARE mode=0 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=Some(("after_commit", None)) retry_ms=0.066 scratch_requested=0 native_requested=0 physical_requested=0 persistent_requested=0 history_requested=0 codec_requested=0 native_live_before=11208 native_live_after=11208 PASS
CONT1163_REPREPARE mode=1 n=4 offset=0 suffix=1 materialized=false original=after_prepare replacement=Some(("disabled", Some("before_write"))) retry_ms=12.649 scratch_requested=224 native_requested=14828 physical_requested=4170 persistent_requested=38912 history_requested=34 codec_requested=2933 native_live_before=10816 native_live_after=11016 PASS
CONT1163_REPREPARE mode=1 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=Some(("disabled", Some("torn_body"))) retry_ms=12.466 scratch_requested=320 native_requested=16748 physical_requested=4670 persistent_requested=41320 history_requested=68 codec_requested=3053 native_live_before=11016 native_live_after=11208 PASS
CONT1163_REPREPARE mode=1 n=4 offset=0 suffix=1 materialized=false original=after_prepare replacement=Some(("disabled", Some("torn_root"))) retry_ms=12.708 scratch_requested=224 native_requested=14828 physical_requested=4170 persistent_requested=38912 history_requested=34 codec_requested=2933 native_live_before=10816 native_live_after=11016 PASS
CONT1163_REPREPARE mode=1 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=Some(("disabled", Some("after_sync"))) retry_ms=15.005 scratch_requested=320 native_requested=16748 physical_requested=4670 persistent_requested=41320 history_requested=68 codec_requested=3053 native_live_before=11016 native_live_after=11208 PASS
CONT1163_REPREPARE mode=1 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=Some(("after_prepare", None)) retry_ms=13.897 scratch_requested=320 native_requested=16748 physical_requested=4670 persistent_requested=41320 history_requested=68 codec_requested=3053 native_live_before=11016 native_live_after=11208 PASS
CONT1163_REPREPARE mode=1 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=Some(("after_commit", None)) retry_ms=0.094 scratch_requested=0 native_requested=0 physical_requested=0 persistent_requested=0 history_requested=0 codec_requested=0 native_live_before=11208 native_live_after=11208 PASS
CONT1163_REPREPARE mode=2 n=4 offset=0 suffix=1 materialized=false original=after_prepare replacement=Some(("disabled", Some("before_write"))) retry_ms=18.590 scratch_requested=224 native_requested=14828 physical_requested=4170 persistent_requested=38912 history_requested=34 codec_requested=3035 native_live_before=10816 native_live_after=11016 PASS
CONT1163_REPREPARE mode=2 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=Some(("disabled", Some("torn_body"))) retry_ms=29.357 scratch_requested=320 native_requested=16748 physical_requested=4670 persistent_requested=41320 history_requested=68 codec_requested=3155 native_live_before=11016 native_live_after=11208 PASS
CONT1163_REPREPARE mode=2 n=4 offset=0 suffix=1 materialized=false original=after_prepare replacement=Some(("disabled", Some("torn_root"))) retry_ms=13.545 scratch_requested=224 native_requested=14828 physical_requested=4170 persistent_requested=38912 history_requested=34 codec_requested=3035 native_live_before=10816 native_live_after=11016 PASS
CONT1163_REPREPARE mode=2 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=Some(("disabled", Some("after_sync"))) retry_ms=13.279 scratch_requested=320 native_requested=16748 physical_requested=4670 persistent_requested=41320 history_requested=68 codec_requested=3155 native_live_before=11016 native_live_after=11208 PASS
CONT1163_REPREPARE mode=2 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=Some(("after_prepare", None)) retry_ms=14.249 scratch_requested=320 native_requested=16748 physical_requested=4670 persistent_requested=41320 history_requested=68 codec_requested=3155 native_live_before=11016 native_live_after=11208 PASS
CONT1163_REPREPARE mode=2 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=Some(("after_commit", None)) retry_ms=0.113 scratch_requested=0 native_requested=0 physical_requested=0 persistent_requested=0 history_requested=0 codec_requested=0 native_live_before=11208 native_live_after=11208 PASS
CONT1163_NO_PREPARE mode=0 offset=0 PASS
CONT1163_REPREPARE mode=0 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=None retry_ms=32.561 scratch_requested=320 native_requested=16748 physical_requested=4670 persistent_requested=41320 history_requested=68 codec_requested=240 native_live_before=11016 native_live_after=11208 PASS
CONT1163_REPREPARE mode=0 n=4 offset=0 suffix=1 materialized=false original=after_commit replacement=None retry_ms=0.093 scratch_requested=0 native_requested=0 physical_requested=0 persistent_requested=0 history_requested=0 codec_requested=0 native_live_before=11016 native_live_after=11016 PASS
CONT1163_NO_PREPARE mode=1 offset=0 PASS
CONT1163_REPREPARE mode=1 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=None retry_ms=11.323 scratch_requested=320 native_requested=16748 physical_requested=4670 persistent_requested=41320 history_requested=68 codec_requested=3053 native_live_before=11016 native_live_after=11208 PASS
CONT1163_REPREPARE mode=1 n=4 offset=0 suffix=1 materialized=false original=after_commit replacement=None retry_ms=0.072 scratch_requested=0 native_requested=0 physical_requested=0 persistent_requested=0 history_requested=0 codec_requested=0 native_live_before=11016 native_live_after=11016 PASS
CONT1163_NO_PREPARE mode=2 offset=0 PASS
CONT1163_REPREPARE mode=2 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=None retry_ms=41.019 scratch_requested=320 native_requested=16748 physical_requested=4670 persistent_requested=41320 history_requested=68 codec_requested=3155 native_live_before=11016 native_live_after=11208 PASS
CONT1163_REPREPARE mode=2 n=4 offset=0 suffix=1 materialized=false original=after_commit replacement=None retry_ms=1.202 scratch_requested=0 native_requested=0 physical_requested=0 persistent_requested=0 history_requested=0 codec_requested=0 native_live_before=11016 native_live_after=11016 PASS
CONT1163_REPREPARE mode=0 n=4 offset=4 suffix=5 materialized=true original=after_prepare replacement=Some(("after_prepare", None)) retry_ms=18.065 scratch_requested=672 native_requested=52883 physical_requested=7214 persistent_requested=72856 history_requested=170 codec_requested=600 native_live_before=14880 native_live_after=18288 PASS
CONT1163_REPREPARE mode=1 n=4 offset=4 suffix=5 materialized=true original=after_prepare replacement=Some(("after_prepare", None)) retry_ms=15.782 scratch_requested=672 native_requested=52883 physical_requested=7214 persistent_requested=72856 history_requested=170 codec_requested=3968 native_live_before=14880 native_live_after=18288 PASS
CONT1163_REPREPARE mode=2 n=4 offset=4 suffix=5 materialized=true original=after_prepare replacement=Some(("after_prepare", None)) retry_ms=22.866 scratch_requested=672 native_requested=52883 physical_requested=7214 persistent_requested=72856 history_requested=170 codec_requested=4070 native_live_before=14880 native_live_after=18288 PASS
CONT1163_RECOVERED_LEASE mode=0 staged=false charge=Some((139535, 168062)) PASS
CONT1163_RECOVERED_LEASE mode=0 staged=true charge=Some((149919, 180750)) PASS
CONT1163_RECOVERED_LEASE mode=1 staged=false charge=Some((139535, 168062)) PASS
CONT1163_RECOVERED_LEASE mode=1 staged=true charge=Some((149919, 180750)) PASS
CONT1163_RECOVERED_LEASE mode=2 staged=false charge=Some((139535, 168062)) PASS
CONT1163_RECOVERED_LEASE mode=2 staged=true charge=Some((149919, 180750)) PASS
CONT1163_REPREPARE mode=0 n=4096 offset=1 suffix=1 materialized=false original=after_prepare replacement=None retry_ms=549.352 scratch_requested=320 native_requested=1299880 physical_requested=904709 persistent_requested=16282664 history_requested=68 codec_requested=240 native_live_before=1277488 native_live_after=1277480 PASS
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
test tests::cont1168_group_lease_matrix ... CONT1168_GROUP_LEASE mode=0 staged=false charges=[(2140, 468), (2156, 516)] PASS
CONT1168_GROUP_LEASE mode=0 staged=true charges=[(2140, 468), (2156, 516)] PASS
CONT1168_GROUP_LEASE mode=1 staged=false charges=[(2140, 468), (2156, 516)] PASS
CONT1168_GROUP_LEASE mode=1 staged=true charges=[(2140, 468), (2156, 516)] PASS
CONT1168_GROUP_LEASE mode=2 staged=false charges=[(2140, 468), (2156, 516)] PASS
CONT1168_GROUP_LEASE mode=2 staged=true charges=[(2140, 468), (2156, 516)] PASS
test tests::cont1168_group_n4096 ... CONT1168_GROUP mode=0 n=4096 group_ms=124.468 metadata_requested=2160 persistent_requested=22664 PASS
test tests::cont1168_group_storage_matrix ... CONT1168_GROUP mode=0 n=4 group_ms=10.285 metadata_requested=2160 persistent_requested=11576 PASS
CONT1168_GROUP mode=1 n=4 group_ms=6.880 metadata_requested=2160 persistent_requested=11544 PASS
CONT1168_GROUP mode=2 n=4 group_ms=8.305 metadata_requested=2160 persistent_requested=11544 PASS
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
test runtime_impl::cont1170_hidden_witness_dense_class_n4096 ... CONT1170_WITNESS_DENSE n=4096 input_join_mass=68719476736 classes=4096 ms=15.192 native_requested=1048576 PASS
test tests::cont1170_hidden_witness_migration_matrix ... CONT1170_WITNESS mode=0 attempts=3 PASS
CONT1170_WITNESS mode=1 attempts=3 PASS
CONT1170_WITNESS mode=2 attempts=3 PASS
test tests::cont1170_hidden_witness_runtime_n4096 ... CONT1170_WITNESS_RUNTIME input_join_mass=68719476736 build_ms=1157.472 commit_ms=95.592 before=(12419, 32, 886342, 32) after=(24843, 33, 886532, 33) PASS
test runtime_impl::cont1170_hidden_witness_tree_oracle ... CONT1170_WITNESS_ORACLE cases=111132 PASS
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
test runtime_impl::cont1171_reduction_exact_oracle ... CONT1171_REDUCTION_ORACLE cases=65536 PASS
test runtime_impl::cont1171_reduction_exact_wide_and_nonfinite ... CONT1171_REDUCTION_WIDE mass=2^72 exact_sum=2^71 count_overflow=1 nonfinite_guard=1 PASS
test tests::cont1171_reduction_migration_matrix ... CONT1171_REDUCTION mode=0 roots=20 attempts=3 PASS
CONT1171_REDUCTION mode=1 roots=20 attempts=3 PASS
CONT1171_REDUCTION mode=2 roots=20 attempts=3 PASS
test tests::cont1171_reduction_runtime_n4096 ... CONT1171_REDUCTION_N4096 mass=68719476736 groups=64 build_ms=557.663 commit_ms=134.192 native_requested=8434048 PASS
test tests::cont1172_compound_rank_n4096 ... CONT1172_RANK_N4096 left_mass=8192 cancelled=4096 survivors=4096 groups=32 build_ms=1221.685 commit_ms=565.509 native_requested=15804432 PASS
test runtime_impl::cont1172_fused_bucket_selective_oracle ... CONT1172_FUSED_ORACLE cases=36 pair_prefix=4096 constrained_rows=64 limit=193 over_limit_rejected=1 PASS
test runtime_impl::cont1173_boundary_support_exact_oracle ... CONT1173_BOUNDARY_ORACLE cases=18 + propagation PASS
test tests::cont1174_quotient_runtime_n4096 ... CONT1174_QUOTIENT_N4096 mass=68719476736 direct_set=64->66 historical_witness=64->66 build_ms=662.535 commit_ms=295.744 native_requested=14388256 PASS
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
test tests::cont1146_first_witness_cyclic_runtime ... CONT1146_WITNESS_CYCLIC rows=5 PASS
test tests::cont1146_first_witness_hidden_key_native ... CONT1174_WITNESS_HIDDEN_KEY native reduction PASS
CONT1146_WITNESS_LARGE input_mass=16777216 before=(4096, 4194304, 346092, 4194304) after=(8193, 4196352, 346326, 4196352) births=2048 ranges=2048 PASS
test tests::cont1146_first_witness_migration ... CONT1146 witness=true recursive=true mode=0 compound=false unordered=false bilateral=false folded_storage=false migrate=true PASS
CONT1146 witness=true recursive=true mode=0 compound=false unordered=false bilateral=false folded_storage=true migrate=true PASS
CONT1146 witness=true recursive=true mode=1 compound=false unordered=false bilateral=false folded_storage=false migrate=true PASS
CONT1146 witness=true recursive=true mode=1 compound=false unordered=false bilateral=false folded_storage=true migrate=true PASS
CONT1146 witness=true recursive=true mode=2 compound=false unordered=false bilateral=false folded_storage=false migrate=true PASS
CONT1146 witness=true recursive=true mode=2 compound=false unordered=false bilateral=false folded_storage=true migrate=true PASS
test tests::cont1146_first_witness_storage ... CONT1146 witness=true recursive=false mode=0 compound=false unordered=false bilateral=false folded_storage=true migrate=false PASS
test tests::cont1146_first_witness_hidden_key_native ... CONT1174_WITNESS_HIDDEN_KEY native reduction PASS
test runtime_impl::cont1174_quotient_budget_and_empty ... CONT1174_QUOTIENT_BUDGET output=4096 limit=129 rejected=1 accepted=64 empty=1 PASS
test tests::cont1174_quotient_runtime_n4096 ... CONT1174_QUOTIENT_N4096 mass=68719476736 direct_set=64->66 historical_witness=64->66 build_ms=897.491 commit_ms=630.654 native_requested=14388256 PASS
CONT1149 nested prefix crash mode=0 staged=false quotient=false point=before_prepare PASS
CONT1149 nested prefix crash mode=0 staged=false quotient=false point=after_prepare PASS
CONT1149 nested prefix crash mode=0 staged=false quotient=false point=after_commit PASS
CONT1149 nested prefix crash mode=0 staged=false quotient=true point=before_prepare PASS
CONT1149 nested prefix crash mode=0 staged=false quotient=true point=after_prepare PASS
CONT1149 nested prefix crash mode=0 staged=false quotient=true point=after_commit PASS
CONT1149 nested prefix crash mode=0 staged=true quotient=false point=before_prepare PASS
CONT1149 nested prefix crash mode=0 staged=true quotient=false point=after_prepare PASS
CONT1149 nested prefix crash mode=0 staged=true quotient=false point=after_commit PASS
CONT1149 nested prefix crash mode=0 staged=true quotient=true point=before_prepare PASS
CONT1149 nested prefix crash mode=0 staged=true quotient=true point=after_prepare PASS
CONT1149 nested prefix crash mode=0 staged=true quotient=true point=after_commit PASS
CONT1149 nested prefix crash mode=1 staged=false quotient=false point=before_prepare PASS
CONT1149 nested prefix crash mode=1 staged=false quotient=false point=after_prepare PASS
CONT1149 nested prefix crash mode=1 staged=false quotient=false point=after_commit PASS
CONT1149 nested prefix crash mode=1 staged=false quotient=true point=before_prepare PASS
CONT1149 nested prefix crash mode=1 staged=false quotient=true point=after_prepare PASS
CONT1149 nested prefix crash mode=1 staged=false quotient=true point=after_commit PASS
CONT1149 nested prefix crash mode=1 staged=true quotient=false point=before_prepare PASS
CONT1149 nested prefix crash mode=1 staged=true quotient=false point=after_prepare PASS
CONT1149 nested prefix crash mode=1 staged=true quotient=false point=after_commit PASS
CONT1149 nested prefix crash mode=1 staged=true quotient=true point=before_prepare PASS
CONT1149 nested prefix crash mode=1 staged=true quotient=true point=after_prepare PASS
CONT1149 nested prefix crash mode=1 staged=true quotient=true point=after_commit PASS
CONT1149 nested prefix crash mode=2 staged=false quotient=false point=before_prepare PASS
CONT1149 nested prefix crash mode=2 staged=false quotient=false point=after_prepare PASS
CONT1149 nested prefix crash mode=2 staged=false quotient=false point=after_commit PASS
CONT1149 nested prefix crash mode=2 staged=false quotient=true point=before_prepare PASS
CONT1149 nested prefix crash mode=2 staged=false quotient=true point=after_prepare PASS
CONT1149 nested prefix crash mode=2 staged=false quotient=true point=after_commit PASS
CONT1149 nested prefix crash mode=2 staged=true quotient=false point=before_prepare PASS
CONT1149 nested prefix crash mode=2 staged=true quotient=false point=after_prepare PASS
CONT1149 nested prefix crash mode=2 staged=true quotient=false point=after_commit PASS
CONT1149 nested prefix crash mode=2 staged=true quotient=true point=before_prepare PASS
CONT1149 nested prefix crash mode=2 staged=true quotient=true point=after_prepare PASS
CONT1149 nested prefix crash mode=2 staged=true quotient=true point=after_commit PASS
```

Unfinished at packaging: none in original regression runner.
