# CONT1165 — Payload FIFO live coordinate authority and historical support erasure

Canonical V4, input CONT1164 V4, SHA256 manifest verified. Rust 1.100.0 offline locked jobs 2, test debug=0/codegen units=256/incremental=0. Investigation start UTC 2026-11-30T00:41:40+00:00, pre-packaging UTC 2026-11-30T01:00:39.091822+00:00, elapsed 0:18:59.091822. PASS653 6/7; ZDM 13/17; I local 11/13, strict 2/10; H 5/10; H06 5/6 scoped; H09 7/8; H10 11/14. No gate promotion.

## H06f implementation

CONT1165: historical PayloadChronology endpoints now remove never-joined physical rows while preserving exact ordered join occurrences, raw handles, class masses and frontier. Plain common-key support intersection and acyclic equality tree two-pass semijoin; current endpoint and immutable prior snapshots/signed sections unchanged. Decoder rejects unsupported-row historical endpoints for this canonical form (no compatibility shim; older noncanonical histories require regeneration). Common-visible-key exact FIFO live roster groups role classes by full historical multiplicity signatures, with signature combinations capped by sum of current input class counts per key. Computes class-local birth suffix marginals before visiting physical handles, checks complete current mass, rejects unsupported shapes/origins. Native retention now dispatches Uniform or Payload using a single active product API; common-key Payload acquisition, canonical CPH1 replacement, original generation reclamation and dead-pin retirement 3 storage profiles, 42 SIGKILL (21 replacement +21 retirement), N4096 4097→2049→0 pins, 2048 live handles absent HEAD. No separate replacement archive. Acyclic tree with one current output class per role also derives exact FIFO marginal roster from ranked first surviving tuple and restricted two-pass semijoins; hidden keys permitted within this scoped tree shape. Three storage profiles acquisition/replacement/retirement verified. H06f remains partial: full participating-but-FIFO-dead rank history retained in Q endpoints, canonical CPH1 physical/causal payload unchanged, older/multiple origins, re-cut with live pins, arbitrary multi-output tree/hidden common keys, cyclic/structural/union branch forms and over-budget signature products remain open. No broad gate promotion.

Historical support reduction runs when an endpoint ceases to be current. Rebuild reduced roles via existing allocator-aware native geometry owner, preserve original handle order and share identical roles. The source endpoint is not altered and issued signed sections precede reduction. Coalesce redundant historical endpoints when exact reduced geometry agrees. Both full rank history and current geometry remain authoritative. Pruning unmatched rows is NOT selective erasure of arbitrary formerly participating FIFO-dead rows.

Roster for common-visible-key products: group current payload classes by multiplicity vector over historical endpoints per key/role; enumerate only signature combinations bounded by input class count. For each group tuple replay class mass backward, take newest births until current mass covered, project mixed-radix suffix to role marginals and union before traversing coordinates. Refuse hidden common keys, structural or multi-branch shapes, too many signature combinations, and live origins before the requested boundary. No dense join fallback. At retirement all live origins are included conservatively, dedup by consumer/role/relation/handle, so equal handles across epochs may retain a pin conservatively. The existing original B1 source verification and atomic maintenance publication remain. For supported tree form, split lexicographic suffix into at most number-of-roles disjoint local bounds after selecting its first tuple by existing tree rank. Exact bottom-up/top-down support in each restricted tree and union of masks computes the marginal support without enumerating tuples. Reject multiple live payload classes per role; general tree still open. 

CPH1 is deliberately unchanged. `ReplayCutAuthorityH0001::verify_metadata` validates the complete physical and causal checkpoint and `certify_replay_cut_h0001` verifies the image and prefix. Dropping archive rows based only on absence of a Query pin breaks independent replay authority. Need a distinct verified replay-cut proof covering all surviving obligations and exact original coordinates, not another persistent owner or weaker guard. Original generation reclamation is not CPH1 payload reclamation. Existing destructive Γ and manual-reference guards intact. Maintenance explicit, not automatically run each write. Runtime retirement independently reconstructs HEAD and compares physical/causal checkpoint and roster; acquisition uses live owner plus independently certified boundary and original B1. No new I feature. Allocator-aware inner vectors and masks used, BTreeMap/BTreeSet and outer scratch not comprehensively metered; no writer pause or total RSS proof. Work depends on history length, signature count, input rows and tree arity; no universal bound. Full workspace test suite and SQLite comparison not run.

## Exact executed exits
- build1: exit 0
- build2: exit 0
- build3: exit 0
- build4: exit 0
- check2: exit 0
- check4: exit 0
- v1-cont1128_binary_finite_history: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1537 filtered out; finished in 1.09s
- v1-cont1128_binary_transformed_migration: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1537 filtered out; finished in 1.65s
- v1-cont1129_history_copy: exit 0 — test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1536 filtered out; finished in 0.29s
- v1-cont1129_keyless_finite_history: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1537 filtered out; finished in 2.17s
- v1-cont1130_nary: exit 0 — test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 1532 filtered out; finished in 5.09s
- v1-cont1131_tree_history_shares: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1537 filtered out; finished in 0.00s
- v1-cont1131_tree_signed_fifo_oracle: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1537 filtered out; finished in 2.93s
- v1-cont1131_tree_transformed_migration: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1537 filtered out; finished in 10.19s
- v1-cont1132_graph_signed_fifo_oracle: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1537 filtered out; finished in 1.72s
- v1-parallel_history_: exit 0 — test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 1510 filtered out; finished in 11.19s
- v2-cont1131_tree_signed_fifo_oracle: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1543 filtered out; finished in 2.94s
- v2-cont1165_payload_fifo_roster_finite: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1543 filtered out; finished in 0.46s
- v2-cont1165_payload_fifo_roster_n4096: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1543 filtered out; finished in 0.10s
- v2-cont1165_payload_retention_crash_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1543 filtered out; finished in 10.78s
- v2-cont1165_payload_retention_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1543 filtered out; finished in 0.68s
- v2-cont1165_payload_retention_n4096: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1543 filtered out; finished in 10.67s
- v2-cont1165_unjoined_support_n4096: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1543 filtered out; finished in 0.15s
- v3-cont1131_tree_signed_fifo_oracle: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1546 filtered out; finished in 2.83s
- v3-cont1165_: exit 0 — test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 1538 filtered out; finished in 10.49s
- v3-parallel_history_: exit 0 — test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 1519 filtered out; finished in 10.62s
- v4-cont1128_binary_finite_history: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1549 filtered out; finished in 1.01s
- v4-cont1129_keyless_finite_history: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1549 filtered out; finished in 2.09s
- v4-cont1130_nary: exit 0 — test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 1544 filtered out; finished in 6.03s
- v4-cont1131_tree_archived_lineage: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1549 filtered out; finished in 0.07s
- v4-cont1131_tree_crash_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1549 filtered out; finished in 2.42s
- v4-cont1131_tree_history_shares_unchanged_indexes: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1549 filtered out; finished in 0.00s
- v4-cont1131_tree_signed_fifo_oracle: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1549 filtered out; finished in 3.09s
- v4-cont1131_tree_transformed_migration: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1549 filtered out; finished in 10.14s
- v4-cont1132_graph_crash_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1549 filtered out; finished in 2.20s
- v4-cont1132_graph_signed_fifo_oracle: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1549 filtered out; finished in 1.42s
- v4-cont1156_native_carrier_pin_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1549 filtered out; finished in 1.82s
- v4-cont1156_native_pin_acquire_crash_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1549 filtered out; finished in 14.50s
- v4-cont1156_native_pin_edit_crash_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1549 filtered out; finished in 30.56s
- v4-cont1159_multi_axis_fifo_runtime_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1549 filtered out; finished in 7.73s
- v4-cont1159_native_mixed_rolling_lease_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1549 filtered out; finished in 0.80s
- v4-cont1160_native_cohort_storage_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1549 filtered out; finished in 0.14s
- v4-cont1160_uniform_query_pin_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1549 filtered out; finished in 0.19s
- v4-cont1161_cohort_head_lease_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1549 filtered out; finished in 0.99s
- v4-cont1161_uniform_query_pin_retirement_crash_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1549 filtered out; finished in 5.02s
- v4-cont1162_stale_lease_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1549 filtered out; finished in 0.99s
- v4-cont1163_atomic_reprepare_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1549 filtered out; finished in 1.97s
- v4-cont1164_boundary_replacement_crash_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1549 filtered out; finished in 5.12s
- v4-cont1164_boundary_replacement_late_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1549 filtered out; finished in 0.72s
- v4-cont1164_boundary_replacement_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1549 filtered out; finished in 1.15s
- v4-cont1165_: exit 0 — test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 1538 filtered out; finished in 11.12s
- v4-ingress_i0019: exit 0 — test result: ok. 8 passed; 0 failed; 2 ignored; 0 measured; 1540 filtered out; finished in 12.28s
- v4-parallel_history_: exit 0 — test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 1522 filtered out; finished in 11.67s

Only completed exits are counted; worker invocations without environment are not independent tests.

## Final case evidence
```text
CONT1165_TREE_ROSTER N4096 mass=8589934592 handles=6144 ms=7.798 PASS
CONT1165_FIFO_ROSTER N4096 mass=34359738368 handles=10240 ms=17.901 PASS
CONT1165_MULTI_SIGNATURE finite=162 PASS
CONT1165_TREE_UNJOINED N4096 mass=8589934592 erased=6144 raw_bytes=901224 canonical_bytes=655464 PASS
CONT1165_UNJOINED N4096 mass=4194304 erased=4096 raw_bytes=458832 canonical_bytes=327760 PASS
CONT1165_TREE_ROSTER finite_checks=6480 PASS
CONT1165_SIGNATURE_ROSTER N4096 distinct_output_classes=34359738368 handles=10240 ms=30.009 PASS
CONT1165_FIFO_ROSTER finite_checks=8640 PASS
CONT1165_PAYLOAD_RETENTION mode=0 n=4 crash=None absent=2 pins=5/3/0 PASS
CONT1165_PAYLOAD_RETENTION mode=0 n=4 crash=Some((true, 0)) absent=2 pins=5/3/0 PASS
CONT1165_TREE_RETENTION mode=0 pins=6 PASS
CONT1165_PAYLOAD_RETENTION mode=1 n=4 crash=None absent=2 pins=5/3/0 PASS
CONT1165_TREE_RETENTION mode=1 pins=6 PASS
CONT1165_PAYLOAD_RETENTION mode=2 n=4 crash=None absent=2 pins=5/3/0 PASS
CONT1165_PAYLOAD_RETENTION mode=0 n=4 crash=Some((true, 1)) absent=2 pins=5/3/0 PASS
CONT1165_TREE_RETENTION mode=2 pins=6 PASS
CONT1165_PAYLOAD_RETENTION mode=0 n=4 crash=Some((true, 2)) absent=2 pins=5/3/0 PASS
CONT1165_PAYLOAD_RETENTION mode=0 n=4 crash=Some((true, 3)) absent=2 pins=5/3/0 PASS
CONT1165_PAYLOAD_RETENTION mode=0 n=4 crash=Some((true, 4)) absent=2 pins=5/3/0 PASS
CONT1165_PAYLOAD_RETENTION mode=0 n=4 crash=Some((true, 5)) absent=2 pins=5/3/0 PASS
CONT1165_PAYLOAD_RETENTION mode=0 n=4 crash=Some((true, 6)) absent=2 pins=5/3/0 PASS
CONT1165_PAYLOAD_RETENTION mode=0 n=4 crash=Some((false, 0)) absent=2 pins=5/3/0 PASS
CONT1165_PAYLOAD_RETENTION mode=0 n=4 crash=Some((false, 1)) absent=2 pins=5/3/0 PASS
CONT1165_PAYLOAD_RETENTION mode=0 n=4 crash=Some((false, 2)) absent=2 pins=5/3/0 PASS
CONT1165_PAYLOAD_RETENTION mode=0 n=4 crash=Some((false, 3)) absent=2 pins=5/3/0 PASS
CONT1165_PAYLOAD_RETENTION mode=0 n=4 crash=Some((false, 4)) absent=2 pins=5/3/0 PASS
CONT1165_PAYLOAD_RETENTION mode=0 n=4 crash=Some((false, 5)) absent=2 pins=5/3/0 PASS
CONT1165_PAYLOAD_RETENTION mode=0 n=4 crash=Some((false, 6)) absent=2 pins=5/3/0 PASS
CONT1165_PAYLOAD_RETENTION mode=1 n=4 crash=Some((true, 0)) absent=2 pins=5/3/0 PASS
CONT1165_PAYLOAD_RETENTION mode=1 n=4 crash=Some((true, 1)) absent=2 pins=5/3/0 PASS
CONT1165_PAYLOAD_RETENTION mode=1 n=4 crash=Some((true, 2)) absent=2 pins=5/3/0 PASS
CONT1165_PAYLOAD_RETENTION mode=1 n=4 crash=Some((true, 3)) absent=2 pins=5/3/0 PASS
CONT1165_PAYLOAD_RETENTION mode=1 n=4 crash=Some((true, 4)) absent=2 pins=5/3/0 PASS
CONT1165_PAYLOAD_RETENTION mode=1 n=4 crash=Some((true, 5)) absent=2 pins=5/3/0 PASS
CONT1165_PAYLOAD_RETENTION mode=1 n=4 crash=Some((true, 6)) absent=2 pins=5/3/0 PASS
CONT1165_PAYLOAD_RETENTION mode=1 n=4 crash=Some((false, 0)) absent=2 pins=5/3/0 PASS
CONT1165_PAYLOAD_RETENTION mode=1 n=4 crash=Some((false, 1)) absent=2 pins=5/3/0 PASS
CONT1165_PAYLOAD_RETENTION mode=1 n=4 crash=Some((false, 2)) absent=2 pins=5/3/0 PASS
CONT1165_PAYLOAD_RETENTION mode=1 n=4 crash=Some((false, 3)) absent=2 pins=5/3/0 PASS
CONT1165_PAYLOAD_RETENTION mode=1 n=4 crash=Some((false, 4)) absent=2 pins=5/3/0 PASS
CONT1165_PAYLOAD_RETENTION mode=1 n=4 crash=Some((false, 5)) absent=2 pins=5/3/0 PASS
CONT1165_PAYLOAD_RETENTION mode=1 n=4 crash=Some((false, 6)) absent=2 pins=5/3/0 PASS
CONT1165_PAYLOAD_RETENTION mode=2 n=4 crash=Some((true, 0)) absent=2 pins=5/3/0 PASS
CONT1165_PAYLOAD_RETENTION mode=2 n=4 crash=Some((true, 1)) absent=2 pins=5/3/0 PASS
CONT1165_PAYLOAD_RETENTION mode=2 n=4 crash=Some((true, 2)) absent=2 pins=5/3/0 PASS
CONT1165_PAYLOAD_RETENTION mode=2 n=4 crash=Some((true, 3)) absent=2 pins=5/3/0 PASS
CONT1165_PAYLOAD_RETENTION mode=2 n=4 crash=Some((true, 4)) absent=2 pins=5/3/0 PASS
CONT1165_PAYLOAD_RETENTION mode=2 n=4 crash=Some((true, 5)) absent=2 pins=5/3/0 PASS
CONT1165_PAYLOAD_RETENTION mode=2 n=4 crash=Some((true, 6)) absent=2 pins=5/3/0 PASS
CONT1165_PAYLOAD_RETENTION mode=2 n=4 crash=Some((false, 0)) absent=2 pins=5/3/0 PASS
CONT1165_PAYLOAD_RETENTION mode=2 n=4 crash=Some((false, 1)) absent=2 pins=5/3/0 PASS
CONT1165_PAYLOAD_RETENTION mode=2 n=4 crash=Some((false, 2)) absent=2 pins=5/3/0 PASS
CONT1165_PAYLOAD_RETENTION mode=2 n=4 crash=Some((false, 3)) absent=2 pins=5/3/0 PASS
CONT1165_PAYLOAD_RETENTION mode=2 n=4 crash=Some((false, 4)) absent=2 pins=5/3/0 PASS
CONT1165_PAYLOAD_RETENTION mode=2 n=4 crash=Some((false, 5)) absent=2 pins=5/3/0 PASS
CONT1165_PAYLOAD_RETENTION mode=1 n=4096 crash=None absent=2048 pins=4097/2049/0 PASS
CONT1165_PAYLOAD_RETENTION mode=2 n=4 crash=Some((false, 6)) absent=2 pins=5/3/0 PASS
```

## Changed source paths
- crates/kernel-plan/src/runtime_impl/causal_payload_product1130.rs
- crates/kernel-plan/src/runtime_impl/causal_tree_rank1131.rs
- crates/kernel-plan/src/runtime_impl/durable/rowless_runtime371.rs
- crates/kernel-plan/src/test_parts/cont1160_native_cohort.rs
- crates/kernel-plan/src/test_parts/cont1161_cohort_lease.rs
- crates/kernel-plan/src/test_parts/cont1164_boundary_replacement.rs
- crates/kernel-plan/src/test_parts/cont1165_payload_retention.rs
- crates/kernel-plan/src/tests.rs
