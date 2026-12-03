# CONT1309 live requested owners, native residency and isolated diagnostics
Start 2026-12-03T21:31:28+00:00, cut 2026-12-03T21:51:48.418428+00:00, wall 1220s; canonical c1711 carried unchanged from CONT1308. The c1711 matrix and memory data below are explicitly inherited; any new trial results are marked staged, not selected.
SQLite gate OPEN, original PASS653 6/7; original c1700 ZDM exactly 17/17 and only explicitly tested later scopes may be claimed.
Actual diagnostics statuses {'c1711-owner-census': '0', 'sqlite-owner-census': '0', 'c1717-owner-geometry-build': '0', 'c1717-owner-geometry': '0', 'c1718-owner-geometry-build': '0', 'c1718-owner-geometry': '0', 'c1711-owner-stack': '0', 'c1711-owner-controls': '0'}. Do not equate any queued test or fixture with a pass.
After original 31×2, public 29, large 42, exhaustive 1M both exact, and scoped original candidate verification, new diagnostic passes take exact before-query/live/verify/drop/trim boundaries. Geometry is a separate binary with no timings claim. Trace heaptrack output labels deliberately live blocks at explicit pre-query cutoff as “leaked”; this is not a leak finding. Paired post-drop trace controls lifetime.
## Exact live owner data
| Rows | Phase | Global live B | Global peak since start B | RSS anon/file/shm KiB | PSS anon/file/shm KiB | untagged Global live B | anon RSS ×1024 − Global live B |
|---:|---|---:|---:|---:|---:|---:|---:|
| 131072 | seed/baseline | 1,850 | 1,850 | 368/1772/0 | 368/1157/0 | 1,850 | +374,982 |
| 131072 | seed/create | 35,521 | 83,261 | 516/13392/0 | 516/12758/0 | 32,310 | +492,863 |
| 131072 | seed/seed | 194,200,281 | 194,868,017 | 215576/18808/0 | 215576/18172/0 | 87,551,022 | +26,549,543 |
| 131072 | seed/steady | 194,200,281 | 194,868,017 | 215576/18808/0 | 215576/18172/0 | 87,551,022 | +26,549,543 |
| 131072 | seed/verify | 194,200,281 | 194,868,017 | 215576/18808/0 | 215576/18172/0 | 87,551,022 | +26,549,543 |
| 131072 | seed/close | 1,850 | 194,868,017 | 215576/18872/0 | 215576/18236/0 | 1,850 | +220,747,974 |
| 131072 | seed/allocator_trim_diagnostic | 1,850 | 194,868,017 | 2268/18876/0 | 2268/18237/0 | 1,850 | +2,320,582 |
| 131072 | reopen/baseline | 1,852 | 1,852 | 364/1772/0 | 364/1155/0 | 1,852 | +370,884 |
| 131072 | reopen/reopen | 196,545,507 | 197,133,639 | 215376/17024/0 | 215376/16388/0 | 85,507,240 | +23,999,517 |
| 131072 | reopen/steady | 196,552,779 | 197,133,639 | 215376/17880/0 | 215376/17244/0 | 85,514,512 | +23,992,245 |
| 131072 | reopen/verify | 196,552,779 | 197,133,639 | 215376/18328/0 | 215376/17692/0 | 85,514,512 | +23,992,245 |
| 131072 | reopen/close | 1,852 | 197,133,639 | 215376/18328/0 | 215376/17692/0 | 1,852 | +220,543,172 |
| 131072 | reopen/allocator_trim_diagnostic | 1,852 | 197,133,639 | 2316/18332/0 | 2316/17693/0 | 1,852 | +2,369,732 |
| 1000000 | seed/baseline | 1,852 | 1,852 | 368/1772/0 | 368/1155/0 | 1,852 | +374,980 |
| 1000000 | seed/create | 35,526 | 83,265 | 516/13380/0 | 516/12744/0 | 32,315 | +492,858 |
| 1000000 | seed/seed | 1,493,646,358 | 1,494,288,934 | 1650620/18872/0 | 1650620/18236/0 | 671,496,147 | +196,588,522 |
| 1000000 | seed/steady | 1,493,646,358 | 1,494,288,934 | 1650620/18872/0 | 1650620/18236/0 | 671,496,147 | +196,588,522 |
| 1000000 | seed/verify | 1,493,646,358 | 1,494,288,934 | 1650620/18872/0 | 1650620/18236/0 | 671,496,147 | +196,588,522 |
| 1000000 | seed/close | 1,852 | 1,494,288,934 | 1650592/18936/0 | 1650592/18300/0 | 1,852 | +1,690,204,356 |
| 1000000 | seed/allocator_trim_diagnostic | 1,852 | 1,494,288,934 | 2312/18940/0 | 2312/18301/0 | 1,852 | +2,365,636 |
| 1000000 | reopen/baseline | 1,854 | 1,854 | 364/1836/0 | 364/1219/0 | 1,854 | +370,882 |
| 1000000 | reopen/reopen | 1,511,613,264 | 1,513,946,325 | 1653772/17024/0 | 1653772/16390/0 | 655,984,013 | +181,849,264 |
| 1000000 | reopen/steady | 1,511,620,536 | 1,513,946,325 | 1653772/17856/0 | 1653772/17222/0 | 655,991,285 | +181,841,992 |
| 1000000 | reopen/verify | 1,511,620,536 | 1,513,946,325 | 1653772/18368/0 | 1653772/17734/0 | 655,991,285 | +181,841,992 |
| 1000000 | reopen/close | 1,854 | 1,513,946,325 | 1653772/18368/0 | 1653772/17732/0 | 1,854 | +1,693,460,674 |
| 1000000 | reopen/allocator_trim_diagnostic | 1,854 | 1,513,946,325 | 2320/18372/0 | 2320/17733/0 | 1,854 | +2,373,826 |

Disjoint explicit domain lower bounds, scoped to native allocations; untagged remainder is real Global live but not logically attributed. Signed anonymous-RSS minus requested-live is arithmetic across distinct measures, not allocator overhead in isolation: it may include untouched requested pages, other native memory, allocator fragmentation, and sampling/accounting differences. Do not call it leaks.
| Phase | Domain | 131072 live B | 1M live B | observed Δ live B / Δ rows |
|---|---|---:|---:|---:|
| seed/seed | global_live | 194,200,281 | 1,493,646,358 | 1495.46 |
| seed/seed | untagged_global_live | 87,551,022 | 671,496,147 | 672.03 |
| seed/seed | persistent mixed COW pages | 62,590,184 | 486,007,992 | 487.29 |
| seed/seed | native indexes & allocations | 17,074,627 | 130,266,971 | 130.27 |
| seed/seed | history allocated arrays | 7,602,176 | 58,000,000 | 58.00 |
| seed/seed | codec/WAL/scratch (tagged only) | 0 | 0 | 0.00 |
| seed/seed | typed values (all origins) | 19,382,272 | 147,875,248 | 147.88 |
| seed/seed | explicit metadata | 0 | 0 | 0.00 |
| seed/verify | global_live | 194,200,281 | 1,493,646,358 | 1495.46 |
| seed/verify | untagged_global_live | 87,551,022 | 671,496,147 | 672.03 |
| seed/verify | persistent mixed COW pages | 62,590,184 | 486,007,992 | 487.29 |
| seed/verify | native indexes & allocations | 17,074,627 | 130,266,971 | 130.27 |
| seed/verify | history allocated arrays | 7,602,176 | 58,000,000 | 58.00 |
| seed/verify | codec/WAL/scratch (tagged only) | 0 | 0 | 0.00 |
| seed/verify | typed values (all origins) | 19,382,272 | 147,875,248 | 147.88 |
| seed/verify | explicit metadata | 0 | 0 | 0.00 |
| seed/close | global_live | 1,850 | 1,852 | 0.00 |
| seed/close | untagged_global_live | 1,850 | 1,852 | 0.00 |
| seed/close | persistent mixed COW pages | 0 | 0 | 0.00 |
| seed/close | native indexes & allocations | 0 | 0 | 0.00 |
| seed/close | history allocated arrays | 0 | 0 | 0.00 |
| seed/close | codec/WAL/scratch (tagged only) | 0 | 0 | 0.00 |
| seed/close | typed values (all origins) | 0 | 0 | 0.00 |
| seed/close | explicit metadata | 0 | 0 | 0.00 |
| seed/allocator_trim_diagnostic | global_live | 1,850 | 1,852 | 0.00 |
| seed/allocator_trim_diagnostic | untagged_global_live | 1,850 | 1,852 | 0.00 |
| seed/allocator_trim_diagnostic | persistent mixed COW pages | 0 | 0 | 0.00 |
| seed/allocator_trim_diagnostic | native indexes & allocations | 0 | 0 | 0.00 |
| seed/allocator_trim_diagnostic | history allocated arrays | 0 | 0 | 0.00 |
| seed/allocator_trim_diagnostic | codec/WAL/scratch (tagged only) | 0 | 0 | 0.00 |
| seed/allocator_trim_diagnostic | typed values (all origins) | 0 | 0 | 0.00 |
| seed/allocator_trim_diagnostic | explicit metadata | 0 | 0 | 0.00 |
| reopen/reopen | global_live | 196,545,507 | 1,511,613,264 | 1513.44 |
| reopen/reopen | untagged_global_live | 85,507,240 | 655,984,013 | 656.53 |
| reopen/reopen | persistent mixed COW pages | 62,588,280 | 485,986,936 | 487.27 |
| reopen/reopen | native indexes & allocations | 17,074,627 | 130,266,971 | 130.27 |
| reopen/reopen | history allocated arrays | 7,602,176 | 58,000,000 | 58.00 |
| reopen/reopen | codec/WAL/scratch (tagged only) | 0 | 0 | 0.00 |
| reopen/reopen | typed values (all origins) | 23,773,184 | 181,375,344 | 181.38 |
| reopen/reopen | explicit metadata | 0 | 0 | 0.00 |
| reopen/verify | global_live | 196,552,779 | 1,511,620,536 | 1513.44 |
| reopen/verify | untagged_global_live | 85,514,512 | 655,991,285 | 656.53 |
| reopen/verify | persistent mixed COW pages | 62,588,280 | 485,986,936 | 487.27 |
| reopen/verify | native indexes & allocations | 17,074,627 | 130,266,971 | 130.27 |
| reopen/verify | history allocated arrays | 7,602,176 | 58,000,000 | 58.00 |
| reopen/verify | codec/WAL/scratch (tagged only) | 0 | 0 | 0.00 |
| reopen/verify | typed values (all origins) | 23,773,184 | 181,375,344 | 181.38 |
| reopen/verify | explicit metadata | 0 | 0 | 0.00 |
| reopen/close | global_live | 1,852 | 1,854 | 0.00 |
| reopen/close | untagged_global_live | 1,852 | 1,854 | 0.00 |
| reopen/close | persistent mixed COW pages | 0 | 0 | 0.00 |
| reopen/close | native indexes & allocations | 0 | 0 | 0.00 |
| reopen/close | history allocated arrays | 0 | 0 | 0.00 |
| reopen/close | codec/WAL/scratch (tagged only) | 0 | 0 | 0.00 |
| reopen/close | typed values (all origins) | 0 | 0 | 0.00 |
| reopen/close | explicit metadata | 0 | 0 | 0.00 |
| reopen/allocator_trim_diagnostic | global_live | 1,852 | 1,854 | 0.00 |
| reopen/allocator_trim_diagnostic | untagged_global_live | 1,852 | 1,854 | 0.00 |
| reopen/allocator_trim_diagnostic | persistent mixed COW pages | 0 | 0 | 0.00 |
| reopen/allocator_trim_diagnostic | native indexes & allocations | 0 | 0 | 0.00 |
| reopen/allocator_trim_diagnostic | history allocated arrays | 0 | 0 | 0.00 |
| reopen/allocator_trim_diagnostic | codec/WAL/scratch (tagged only) | 0 | 0 | 0.00 |
| reopen/allocator_trim_diagnostic | typed values (all origins) | 0 | 0 | 0.00 |
| reopen/allocator_trim_diagnostic | explicit metadata | 0 | 0 | 0.00 |

## Pointer-deduplicated owner geometry
Diagnostic overlay only on exact c1711. `EXACT_OWNER,<phase>,b1` columns: relation/catalog and map roots (native layout/header capacity only), canonical class page layout, reverse posting pages, exact handle and explicit order pages, unique canonical-key vector backing, physical handle→row directory pages, exact physical chunk fixed arrays plus their vector paths. Excludes nested canonical key payloads (e.g. text), physical child values and cached frames, and auxiliary index bodies. History columns: fixed-lane map pages, dynamic class/edge/timeline map pages, exact short-array element capacity, sampled typed relation support/relation delta map pages, and shared-core-dedup historical/current retained Γ version pages (nested unknown payloads excluded). Model columns exact carrier, lifecycle, field persistent pages; base standard BTreeMap initialized K/V payload lower bound, no private libstd node/header assumptions. Durability columns: causal ledger/frontier map pages, live unique receipt object body lower bound, exact shared model delta container, exact unique typed roster layouts, WAL native committed/binding persistent vectors and prefix slots lower bound, unique bound descriptor body minimum. Unmeasured retained epoch internals, other Arc payload/allocator/free-list/data copies, standard map nodes, and additional sources remain unexplained.
One pointer-address set covers allocations across all emitted categories. For a live allocation, not any previously dropped address, the first counted group takes ownership credit; later groups do not add it again. Map geometry counts header+capacity exactly with existing `audit_requested_owners1665` rather than per-root estimated bytes duplicating shared separator backing. Masked/unprofiled main retains allocation counters as independent check. The audit holds a consistent exact current head only, in separate diagnostic, no writes. Snapshots of Global and native RSS/PSS before geometry/scratch, and independent unmodified-binary phase census remains the authority for RSS/drop comparisons. The geometry is a lower bound for each introduced category definition, not an additive layer atop KernelAllocationCensus.

| Boundary | Owner | 131072 live B | 1M live B | observed Δ live B / Δ rows |
|---|---|---:|---:|---:|
| seed | Global live (not another group) | 194,200,290 | 1,493,646,367 | 1495.46 |
| seed | No disjoint geometry yet (residual requested live) | 92,282,706 | 704,365,415 | 704.41 |
| seed | Physical chunk fixed layout | 17,637,152 | 134,557,040 | 134.56 |
| seed | History fixed write pages | 16,918,096 | 129,035,152 | 129.03 |
| seed | B1 current canonical vectors | 16,777,216 | 128,000,000 | 128.00 |
| seed | B1 posting pages | 14,232,352 | 108,590,384 | 108.59 |
| seed | B1 class/bucket pages | 6,818,248 | 52,025,960 | 52.03 |
| seed | History dynamic write pages | 6,561,008 | 50,065,920 | 50.07 |
| seed | History retained Gamma version pages | 4,853,816 | 48,981,168 | 50.78 |
| seed | Physical handle-location directory | 5,475,896 | 41,784,592 | 41.79 |
| seed | B1 order/handle pages | 4,258,360 | 32,494,832 | 32.50 |
| seed | Model carrier pages | 3,590,480 | 27,121,904 | 27.08 |
| seed | Durable exact typed ID roster owners | 2,129,920 | 16,250,016 | 16.25 |
| seed | WAL bound descriptor bodies | 950,272 | 7,250,464 | 7.25 |
| seed | History relation/effect/top structure | 690,224 | 5,293,128 | 5.30 |
| seed | Durable receipt object body minimum | 475,136 | 3,625,232 | 3.63 |
| seed | Durable model-delta payload owner | 262,144 | 2,000,128 | 2.00 |
| seed | Causal ledger maps | 162,088 | 1,250,112 | 1.25 |
| seed | WAL vectors and prefix slots lower bound | 125,064 | 954,808 | 0.95 |
| seed | Catalog/index directories | 112 | 112 | 0.00 |
| seed | History short timeline element buffers | 0 | 0 | 0.00 |
| seed | Model lifecycle pages | 0 | 0 | 0.00 |
| seed | Model field pages | 0 | 0 | 0.00 |
| seed | Model base standard-map key/value body minimum | 0 | 0 | 0.00 |
| reopen | Global live (not another group) | 196,545,516 | 1,511,613,273 | 1513.44 |
| reopen | No disjoint geometry yet (residual requested live) | 90,238,924 | 688,853,281 | 688.91 |
| reopen | Physical chunk fixed layout | 17,637,152 | 134,557,040 | 134.56 |
| reopen | History fixed write pages | 16,916,192 | 129,014,096 | 129.01 |
| reopen | B1 current canonical vectors | 16,777,216 | 128,000,000 | 128.00 |
| reopen | B1 posting pages | 14,232,352 | 108,590,384 | 108.59 |
| reopen | B1 class/bucket pages | 6,818,248 | 52,025,960 | 52.03 |
| reopen | History dynamic write pages | 6,561,008 | 50,065,920 | 50.07 |
| reopen | History retained Gamma version pages | 4,853,816 | 48,981,168 | 50.78 |
| reopen | Durable exact typed ID roster owners | 6,389,760 | 48,750,048 | 48.75 |
| reopen | Physical handle-location directory | 5,475,896 | 41,784,592 | 41.79 |
| reopen | B1 order/handle pages | 4,258,360 | 32,494,832 | 32.50 |
| reopen | Model carrier pages | 3,590,480 | 27,121,904 | 27.08 |
| reopen | WAL bound descriptor bodies | 950,272 | 7,250,464 | 7.25 |
| reopen | History relation/effect/top structure | 690,224 | 5,293,128 | 5.30 |
| reopen | Durable receipt object body minimum | 475,136 | 3,625,232 | 3.63 |
| reopen | Durable model-delta payload owner | 393,216 | 3,000,192 | 3.00 |
| reopen | Causal ledger maps | 162,088 | 1,250,112 | 1.25 |
| reopen | WAL vectors and prefix slots lower bound | 125,064 | 954,808 | 0.95 |
| reopen | Catalog/index directories | 112 | 112 | 0.00 |
| reopen | History short timeline element buffers | 0 | 0 | 0.00 |
| reopen | Model lifecycle pages | 0 | 0 | 0.00 |
| reopen | Model field pages | 0 | 0 | 0.00 |
| reopen | Model base standard-map key/value body minimum | 0 | 0 | 0.00 |

## Extended pointer-deduplicated Carrier / WAL object ownership
c1718 diagnostic overlay (not selected): reuses the full c1717 exact live-pointer ledger. It additionally counts native Carrier raw owners pointed at by the committed causal receipt and native WAL PREPARE descriptors. Arc compatibility does not imply duplication, or conversely absence; one seen set dedups the exact owner addresses even across role/receipt/change/descriptor and historical-route surfaces already represented in an emitted group. Record standard Vec capacity, per-occurrence Carrier struct lower body, raw Vec<Value> owner/body+capacity or opaque bytes, semantic-coordinate slice bodies and independently shared exact key byte arrays. Include model delta native arrays and legacy intent/raw mutation vectors as separate owner geometry. Unknown recursive nested values, uninstrumented Arc header/layout, native physical checkpoint frames, capture/archive internals and some route bodies remain omitted. All measurements before diagnostics remain c1711 unchanged.
A geometry bucket is an explicit reachable allocation set credited once in traversal order, not a proof of the reclaimable set from dropping one logical reference. E.g. a historical relation transition and durable causal map can pin the same receipt. To claim reclaimed bytes, a proposed production owner cut must remove all redundant strong references (or transfer the one shared authority), verify old pins, and measure Global live/RSS again.

| Boundary | Owner | 131072 live B | 1M live B | observed Δ live B / Δ rows |
|---|---|---:|---:|---:|
| seed | Global live (not another group) | 194,200,290 | 1,493,646,367 | 1495.46 |
| seed | No disjoint geometry yet (residual requested live) | 35,430,226 | 270,615,303 | 270.66 |
| seed | Physical chunk fixed layout | 17,637,152 | 134,557,040 | 134.56 |
| seed | History fixed write pages | 16,918,096 | 129,035,152 | 129.03 |
| seed | B1 current canonical vectors | 16,777,216 | 128,000,000 | 128.00 |
| seed | Durable intent/raw-mutation vectors | 15,859,712 | 121,000,064 | 121.00 |
| seed | Carrier raw row/body arrays minimum | 15,728,640 | 120,000,000 | 120.00 |
| seed | B1 posting pages | 14,232,352 | 108,590,384 | 108.59 |
| seed | Carrier mutation exact inline roster | 12,582,912 | 96,000,000 | 96.00 |
| seed | Carrier object bodies minimum | 12,582,912 | 96,000,000 | 96.00 |
| seed | B1 class/bucket pages | 6,818,248 | 52,025,960 | 52.03 |
| seed | History dynamic write pages | 6,561,008 | 50,065,920 | 50.07 |
| seed | History retained Gamma version pages | 4,853,816 | 48,981,168 | 50.78 |
| seed | Physical handle-location directory | 5,475,896 | 41,784,592 | 41.79 |
| seed | B1 order/handle pages | 4,258,360 | 32,494,832 | 32.50 |
| seed | Model carrier pages | 3,590,480 | 27,121,904 | 27.08 |
| seed | Durable exact typed ID roster owners | 2,129,920 | 16,250,016 | 16.25 |
| seed | WAL bound descriptor bodies | 950,272 | 7,250,464 | 7.25 |
| seed | History relation/effect/top structure | 690,224 | 5,293,128 | 5.30 |
| seed | Durable receipt object body minimum | 475,136 | 3,625,232 | 3.63 |
| seed | Durable model-delta payload owner | 262,144 | 2,000,128 | 2.00 |
| seed | Causal ledger maps | 162,088 | 1,250,112 | 1.25 |
| seed | WAL vectors and prefix slots lower bound | 125,064 | 954,808 | 0.95 |
| seed | Durable model delta untagged Vec arrays | 98,304 | 750,048 | 0.75 |
| seed | Catalog/index directories | 112 | 112 | 0.00 |
| seed | History short timeline element buffers | 0 | 0 | 0.00 |
| seed | Model lifecycle pages | 0 | 0 | 0.00 |
| seed | Model field pages | 0 | 0 | 0.00 |
| seed | Model base standard-map key/value body minimum | 0 | 0 | 0.00 |
| seed | Carrier semantic-coordinate entries minimum | 0 | 0 | 0.00 |
| seed | Carrier exact key byte payloads minimum | 0 | 0 | 0.00 |
| reopen | Global live (not another group) | 196,545,516 | 1,511,613,273 | 1513.44 |
| reopen | No disjoint geometry yet (residual requested live) | 33,337,292 | 254,728,145 | 254.79 |
| reopen | Physical chunk fixed layout | 17,637,152 | 134,557,040 | 134.56 |
| reopen | History fixed write pages | 16,916,192 | 129,014,096 | 129.01 |
| reopen | B1 current canonical vectors | 16,777,216 | 128,000,000 | 128.00 |
| reopen | Durable intent/raw-mutation vectors | 15,859,712 | 121,000,064 | 121.00 |
| reopen | Carrier raw row/body arrays minimum | 15,728,640 | 120,000,000 | 120.00 |
| reopen | B1 posting pages | 14,232,352 | 108,590,384 | 108.59 |
| reopen | Carrier mutation exact inline roster | 12,582,912 | 96,000,000 | 96.00 |
| reopen | Carrier object bodies minimum | 12,582,912 | 96,000,000 | 96.00 |
| reopen | B1 class/bucket pages | 6,818,248 | 52,025,960 | 52.03 |
| reopen | History dynamic write pages | 6,561,008 | 50,065,920 | 50.07 |
| reopen | History retained Gamma version pages | 4,853,816 | 48,981,168 | 50.78 |
| reopen | Durable exact typed ID roster owners | 6,389,760 | 48,750,048 | 48.75 |
| reopen | Physical handle-location directory | 5,475,896 | 41,784,592 | 41.79 |
| reopen | B1 order/handle pages | 4,258,360 | 32,494,832 | 32.50 |
| reopen | Model carrier pages | 3,590,480 | 27,121,904 | 27.08 |
| reopen | WAL bound descriptor bodies | 950,272 | 7,250,464 | 7.25 |
| reopen | History relation/effect/top structure | 690,224 | 5,293,128 | 5.30 |
| reopen | Durable receipt object body minimum | 475,136 | 3,625,232 | 3.63 |
| reopen | Durable model-delta payload owner | 393,216 | 3,000,192 | 3.00 |
| reopen | Causal ledger maps | 162,088 | 1,250,112 | 1.25 |
| reopen | Durable model delta untagged Vec arrays | 147,456 | 1,125,072 | 1.13 |
| reopen | WAL vectors and prefix slots lower bound | 125,064 | 954,808 | 0.95 |
| reopen | Catalog/index directories | 112 | 112 | 0.00 |
| reopen | History short timeline element buffers | 0 | 0 | 0.00 |
| reopen | Model lifecycle pages | 0 | 0 | 0.00 |
| reopen | Model field pages | 0 | 0 | 0.00 |
| reopen | Model base standard-map key/value body minimum | 0 | 0 | 0.00 |
| reopen | Carrier semantic-coordinate entries minimum | 0 | 0 | 0.00 |
| reopen | Carrier exact key byte payloads minimum | 0 | 0 | 0.00 |

Verified cold 1M disjoint owner geometry: durability/receipts 498,955,992 B; B1/Physical 497,452,920 B; history 233,354,312 B; model 27,121,904 B; residual 254,728,145 B against 1,511,613,273 B requested live. The broad domain ledger is not additive over this set.
The concrete large connected durability raw owner subset is 433,000,064 B: 96,000,000 B carrier mutation roster, 96,000,000 B Carrier bodies, 120,000,000 B row backing, 121,000,064 B intent/raw vectors. Semantic coordinate arrays and key bytes in these Carrier instances are zero in this exact workload. Pure array/body sizes exclude known omitted Arc/allocator details, but are measured unique requested layouts, not stack estimates.
Choose the connected receipt/Carrier owner first, because its raw bytes plus exact PREPARE decoding form a coherent lifetime/latency cut; B1/Physical remains a separate similarly large structural group. An exact native WAL lease and compact causal metadata must share authority across all existing WAL, durable receipt, and historical consumers. One removed pointer does not guarantee reclaim. No production cut yet or x1.5 claim.
## Last production N4096 paired matrix from prior verified c1711 (not a fresh result)

Same fresh paired AB/BA CPU0 release windows; SQLite 3.46.1 C -O3, Rust 1.100.0 offline --locked. WAL/FULL with no close checkpoint. Reopen fresh process/runtime (cold OS page cache not asserted). Ratios are per-operation paired medians with independent bounds. Missing forward results remain pending.
| Operation | predecessor ms | SQLite, predecessor window ms | predecessor/SQLite | c1711 ms | SQLite, c1711 window ms | c1711/SQLite | c1711/predecessor |
|---|---:|---:|---:|---:|---:|---:|---:|
| Γ/Bag historical admission | 0.1365 | 3.6680 | 0.035× [0.033–0.070] | 0.1272 | 3.8310 | 0.034× [0.029–0.045] | 0.512× [0.069–0.887] |
| Γ/Bag historical right | 0.2603 | 0.3064 | 0.849× [0.817–0.950] | 0.2580 | 0.3015 | 0.869× [0.818–1.082] | 1.011× [0.638–1.190] |
| Γ/Bag historical left | 0.6834 | 1.0001 | 0.660× [0.153–0.715] | 0.7425 | 0.9733 | 0.716× [0.611–0.878] | 0.868× [0.621–1.088] |
| Γ/Bag receipts | 0.0411 | 0.0211 | 1.656× [1.282–2.310] | 0.0349 | 0.0205 | 1.719× [1.066–2.378] | 0.514× [0.122–1.145] |
| Delta | 0.0282 | 0.0246 | 1.131× [0.971–1.322] | 0.0256 | 0.0222 | 1.125× [1.008–1.224] | 0.967× [0.945–0.997] |
| Γ/Bag final antijoin | 1.6164 | 1.1776 | 1.341× [1.098–1.434] | 1.6119 | 1.2315 | 1.297× [1.120–1.441] | 0.958× [0.879–1.003] |
| Γ/Bag seed | 55.5425 | 61.0690 | 0.878× [0.373–1.137] | 50.6983 | 59.4055 | 0.830× [0.734–0.931] | 0.992× [0.937–1.025] |
| Γ/Bag historical join | 3.7489 | 2.2148 | 1.625× [1.493–1.834] | 3.4454 | 2.2626 | 1.523× [1.344–1.630] | 0.901× [0.800–1.288] |
| Γ/Bag left scan | 0.6139 | 0.5568 | 1.065× [0.917–1.283] | 0.6494 | 0.5777 | 1.164× [0.988–1.325] | 0.930× [0.162–1.037] |
| Γ/Bag final join | 3.4986 | 2.1368 | 1.580× [1.242–1.694] | 3.4753 | 2.6948 | 1.302× [1.259–1.657] | 0.861× [0.314–0.894] |
| History | 0.6912 | 0.8150 | 0.821× [0.704–1.173] | 0.7740 | 0.8015 | 0.981× [0.866–1.271] | 1.523× [0.904–23.361] |
| Γ/Bag right scan | 0.2358 | 0.1817 | 1.275× [1.014–2.902] | 0.2357 | 0.1887 | 1.208× [1.190–1.313] | 0.987× [0.540–1.239] |
| Γ/Bag historical antijoin | 1.8799 | 1.2117 | 1.474× [1.389–1.657] | 1.7357 | 1.2246 | 1.442× [1.202–1.650] | 0.917× [0.581–1.022] |
| Γ/Bag join | 3.4207 | 2.1105 | 1.608× [1.310–1.908] | 3.4392 | 2.2379 | 1.541× [1.428–1.605] | 0.846× [0.452–1.843] |
| Retry | 0.0265 | 0.0180 | 1.502× [1.303–1.868] | 0.0265 | 0.0157 | 1.667× [1.619–1.723] | 1.016× [1.002–1.059] |
| Γ/Bag antijoin | 1.5976 | 1.2231 | 1.350× [1.121–1.505] | 1.6551 | 1.2554 | 1.319× [1.264–1.462] | 1.008× [0.647–1.161] |
| Delete | 0.8928 | 0.6100 | 1.396× [1.119–1.685] | 0.7518 | 0.4537 | 1.658× [1.552–1.744] | 0.943× [0.799–1.096] |
| Γ/Bag mixed transaction | 1.1078 | 0.7816 | 1.367× [0.895–1.492] | 0.9283 | 0.7309 | 1.327× [1.172–1.407] | 0.822× [0.079–1.616] |
| Insert | 0.9945 | 0.6527 | 1.420× [1.265–2.214] | 0.8197 | 0.5371 | 1.515× [1.304–1.614] | 0.931× [0.833–0.975] |
| Update | 0.8822 | 0.5771 | 1.510× [1.343–2.380] | 0.7539 | 0.4808 | 1.580× [1.479–1.694] | 0.971× [0.810–1.012] |
| Scalar mixed transaction | 0.9822 | 0.6179 | 1.578× [1.506–2.479] | 0.8501 | 0.5012 | 1.674× [1.508–1.859] | 0.939× [0.666–1.006] |
| Redo | 0.9025 | 0.5929 | 1.529× [1.182–1.844] | 0.8099 | 0.4666 | 1.690× [1.627–1.860] | 0.855× [0.815–0.910] |
| Inverse | 0.9266 | 0.6095 | 1.496× [1.339–1.845] | 0.7705 | 0.4821 | 1.646× [1.629–1.681] | 0.912× [0.756–1.011] |
| Ordered top with ties | 0.3302 | 0.3464 | 0.933× [0.856–1.061] | 0.3105 | 0.3308 | 0.950× [0.916–1.035] | 0.964× [0.889–1.005] |
| Filter | 0.3932 | 0.1439 | 2.727× [2.470–3.602] | 0.3732 | 0.1382 | 2.643× [1.777–2.774] | 0.890× [0.812–1.052] |
| Scalar seed | 96.9826 | 47.0840 | 2.060× [1.956–4.993] | 81.4896 | 39.4224 | 2.061× [1.967–2.258] | 0.968× [0.441–1.061] |
| Point | 0.0271 | 0.0054 | 4.749× [4.142–29.007] | 0.0257 | 0.0049 | 5.397× [4.008–5.630] | 0.941× [0.811–1.021] |
| Watch init | 2.8585 | 0.4214 | 5.968× [4.985–44.547] | 2.2144 | 0.5105 | 4.223× [3.719–5.268] | 0.939× [0.265–0.950] |
| Γ/Bag reopen | 22.4296 | 1.2899 | 17.097× [0.830–17.798] | 22.0761 | 1.3432 | 17.275× [14.751–17.837] | 0.715× [0.157–0.963] |
| Historical point | 0.2514 | 0.0138 | 18.157× [17.339–129.771] | 0.2628 | 0.0128 | 19.740× [19.383–27.109] | 1.091× [0.342–1.432] |
| Scalar reopen | 30.0893 | 1.1778 | 24.736× [24.193–29.854] | 29.1983 | 1.0977 | 26.345× [25.026–28.727] | 1.167× [0.900–2.156] |
- selected reference c1710 ≤1.5×: medians 16/31, all four pairs 10/31.
- selected reference c1710 ≤3×: medians 26/31, all four pairs 24/31.
- selected reference c1710 Scalar reopen: absolute excess to 1.5× 28.3226 ms.
- selected reference c1710 Scalar seed: absolute excess to 1.5× 26.3565 ms.
- selected reference c1710 Γ/Bag reopen: absolute excess to 1.5× 20.4948 ms.
- selected reference c1710 Watch init: absolute excess to 1.5× 2.2265 ms.
- selected reference c1710 Γ/Bag historical join: absolute excess to 1.5× 0.4268 ms.
- forward c1711 ≤1.5×: medians 14/31, all four pairs 12/31.
- forward c1711 ≤3×: medians 26/31, all four pairs 26/31.
- forward c1711 Scalar reopen: absolute excess to 1.5× 27.5518 ms.
- forward c1711 Scalar seed: absolute excess to 1.5× 22.3560 ms.
- forward c1711 Γ/Bag reopen: absolute excess to 1.5× 20.0614 ms.
- forward c1711 Watch init: absolute excess to 1.5× 1.4486 ms.
- forward c1711 Historical point: absolute excess to 1.5× 0.2437 ms.


- fresh SQLite ≤1.5×: medians 15/31, all four pairs 8/31.
- fresh SQLite ≤3×: medians 25/31, all four pairs 20/31.
- identical-c1711 A/A (not progress) ≤1.5×: medians 31/31, all four pairs 27/31.
- identical-c1711 A/A (not progress) ≤3×: medians 31/31, all four pairs 27/31.
## Inherited previous-cut c1711 matched SQLite and identical-binary A/A host-noise controls
No new production candidate: identical column reruns the same byte-identical verified c1711 under both labels. Not an algorithmic speedup. AB/BA CPU0 release, 4 paired medians and exact results, no compiler or profiler during these windows.
| Operation | c1711 ms | SQLite ms | c1711/SQLite [pair range] | identical c1711 A/A [pair range] |
|---|---:|---:|---|---|
| Γ/Bag historical admission | 0.1458 | 3.6469 | 0.039× [0.028–0.185] | 0.934× [0.758–1.454] |
| Γ/Bag historical right | 0.2537 | 0.3416 | 0.718× [0.675–0.822] | 1.103× [0.900–1.166] |
| Γ/Bag historical left | 0.7262 | 0.9688 | 0.727× [0.638–0.832] | 0.994× [0.824–1.045] |
| Γ/Bag receipts | 0.0416 | 0.0304 | 1.327× [0.488–4.605] | 0.882× [0.730–4.416] |
| Delta | 0.0285 | 0.0227 | 1.252× [1.187–1.875] | 0.899× [0.896–0.995] |
| Γ/Bag final antijoin | 1.6576 | 1.1786 | 1.441× [1.207–1.515] | 0.923× [0.908–1.025] |
| Γ/Bag seed | 51.0892 | 60.6752 | 0.841× [0.687–1.042] | 0.948× [0.912–1.003] |
| Γ/Bag historical join | 3.8430 | 2.1349 | 1.760× [1.491–2.218] | 0.964× [0.912–1.043] |
| Γ/Bag left scan | 0.6571 | 0.5867 | 1.147× [1.020–1.290] | 1.065× [0.830–1.100] |
| Γ/Bag final join | 3.6768 | 2.3053 | 1.586× [1.318–1.735] | 0.980× [0.935–1.011] |
| History | 0.8365 | 0.8138 | 1.023× [0.825–1.453] | 1.010× [0.927–1.385] |
| Γ/Bag right scan | 0.2324 | 0.1950 | 1.161× [1.071–1.392] | 1.027× [0.908–1.197] |
| Γ/Bag historical antijoin | 1.7635 | 1.2535 | 1.388× [1.220–1.504] | 0.943× [0.838–0.982] |
| Γ/Bag join | 3.7229 | 2.0603 | 1.795× [1.403–2.627] | 0.989× [0.965–1.050] |
| Retry | 0.0279 | 0.0155 | 1.781× [1.745–3.356] | 0.927× [0.890–1.006] |
| Γ/Bag antijoin | 1.7499 | 1.1683 | 1.488× [1.117–3.410] | 0.935× [0.924–1.037] |
| Delete | 0.7677 | 0.5114 | 1.638× [1.537–1.697] | 0.966× [0.921–1.028] |
| Γ/Bag mixed transaction | 1.1201 | 0.7263 | 1.482× [1.248–8.735] | 0.959× [0.911–1.160] |
| Insert | 0.8887 | 0.6063 | 1.416× [1.259–3.575] | 1.034× [0.925–1.157] |
| Update | 0.8182 | 0.5242 | 1.713× [1.519–2.786] | 0.978× [0.902–1.008] |
| Scalar mixed transaction | 1.0047 | 0.5564 | 1.726× [1.626–2.641] | 0.953× [0.904–1.010] |
| Redo | 0.8091 | 0.4742 | 1.666× [1.612–1.916] | 0.990× [0.975–1.059] |
| Inverse | 0.8562 | 0.5017 | 1.619× [1.426–2.303] | 0.996× [0.924–1.019] |
| Ordered top with ties | 0.3223 | 0.3559 | 0.882× [0.862–1.219] | 1.000× [0.939–1.068] |
| Filter | 0.4080 | 0.1388 | 3.195× [2.478–10.299] | 0.991× [0.944–1.119] |
| Scalar seed | 86.8067 | 42.6760 | 1.997× [1.862–2.311] | 1.004× [0.996–4.224] |
| Point | 0.0282 | 0.0049 | 5.516× [5.031–32.161] | 0.983× [0.862–1.003] |
| Watch init | 2.2333 | 0.4558 | 5.110× [4.608–11.207] | 1.073× [0.665–4.005] |
| Γ/Bag reopen | 25.4095 | 1.3281 | 19.170× [9.665–25.100] | 1.004× [0.957–1.085] |
| Historical point | 0.2757 | 0.0134 | 21.251× [19.168–100.611] | 1.073× [0.892–4.506] |
| Scalar reopen | 32.5564 | 1.2513 | 26.154× [21.292–30.317] | 1.001× [0.887–1.160] |
### sqlite raw gamma n4096-p2-sqlite.log, SHA256 858a656c7f4260e853888d0d4926dfb1b3b8126fa74c1f20c8d9b0653901da16
```csv
SAMPLE,seed,-1,57586374
SAMPLE,join,0,2533859
SAMPLE,anti,0,1215648
SAMPLE,mixed,0,863148
SAMPLE,join,1,2218195
SAMPLE,anti,1,1137180
SAMPLE,mixed,1,1116699
SAMPLE,join,2,2318566
SAMPLE,anti,2,1412194
SAMPLE,mixed,2,673974
SAMPLE,join,3,2210193
SAMPLE,anti,3,1151411
SAMPLE,mixed,3,625962
SAMPLE,join,4,2047198
SAMPLE,anti,4,1113144
SAMPLE,mixed,4,790799
SAMPLE,join,5,2039998
SAMPLE,anti,5,1158452
SAMPLE,mixed,5,604820
SAMPLE,join,6,2033948
SAMPLE,anti,6,1122287
SAMPLE,mixed,6,956948
SAMPLE,join,7,2065215
SAMPLE,anti,7,1309489
SAMPLE,mixed,7,600743
SAMPLE,reopen,-1,1290841
SAMPLE,left,-1,611559
SAMPLE,right,-1,202915
SAMPLE,final_join,-1,2094138
SAMPLE,final_anti,-1,1133414
SAMPLE,history_admit,-1,3618661
SAMPLE,history_left,-1,961967
SAMPLE,history_right,-1,316015
SAMPLE,history_join,-1,2145906
SAMPLE,history_anti,-1,1235057
SAMPLE,receipts,-1,22383
```
### sqlite raw gamma n4096-p1-sqlite.log, SHA256 f472eb8d222b8429c03cd993280b1b4fa4f1817c8287536bd709910dae9ef012
```csv
SAMPLE,seed,-1,64604295
SAMPLE,join,0,2890956
SAMPLE,anti,0,1645974
SAMPLE,mixed,0,705721
SAMPLE,join,1,3078799
SAMPLE,anti,1,1175167
SAMPLE,mixed,1,764399
SAMPLE,join,2,2318506
SAMPLE,anti,2,1330730
SAMPLE,mixed,2,727273
SAMPLE,join,3,2171565
SAMPLE,anti,3,1409920
SAMPLE,mixed,3,768436
SAMPLE,join,4,2498787
SAMPLE,anti,4,1612815
SAMPLE,mixed,4,843438
SAMPLE,join,5,2767821
SAMPLE,anti,5,1457121
SAMPLE,mixed,5,755436
SAMPLE,join,6,2524115
SAMPLE,anti,6,1664553
SAMPLE,mixed,6,697619
SAMPLE,join,7,2487450
SAMPLE,anti,7,1338843
SAMPLE,mixed,7,1965926
SAMPLE,reopen,-1,2259687
SAMPLE,left,-1,584268
SAMPLE,right,-1,187031
SAMPLE,final_join,-1,2822444
SAMPLE,final_anti,-1,1376310
SAMPLE,history_admit,-1,4022789
SAMPLE,history_left,-1,1041206
SAMPLE,history_right,-1,367212
SAMPLE,history_join,-1,2533920
SAMPLE,history_anti,-1,1244862
SAMPLE,receipts,-1,86230
```
### sqlite raw gamma n4096-p0-cfmd.log, SHA256 fc68d3b7b75595fc461b1afd033ccd9700720630579494968020f7f89f1d3d6d
```csv
SAMPLE,seed,-1,54346393
SAMPLE,join,0,4145543
SAMPLE,anti,0,2076752
SAMPLE,mixed,0,1581488
SAMPLE,join,1,4114907
SAMPLE,anti,1,1752064
SAMPLE,mixed,1,1050570
SAMPLE,join,2,3732392
SAMPLE,anti,2,3030047
SAMPLE,mixed,2,1069859
SAMPLE,join,3,4448198
SAMPLE,anti,3,1983622
SAMPLE,mixed,3,1292444
SAMPLE,join,4,3654986
SAMPLE,anti,4,1685985
SAMPLE,mixed,4,1123829
SAMPLE,join,5,3921887
SAMPLE,anti,5,1813317
SAMPLE,mixed,5,1089008
SAMPLE,join,6,3972653
SAMPLE,anti,6,3916889
SAMPLE,mixed,6,1392734
SAMPLE,join,7,5453139
SAMPLE,anti,7,1687768
SAMPLE,mixed,7,3174153
SAMPLE,reopen,-1,27929714
SAMPLE,left,-1,682706
SAMPLE,right,-1,257207
SAMPLE,final_join,-1,3730559
SAMPLE,final_anti,-1,1815319
SAMPLE,history_admit,-1,145819
SAMPLE,history_left,-1,762176
SAMPLE,history_right,-1,260662
SAMPLE,history_join,-1,4710182
SAMPLE,history_anti,-1,1855410
SAMPLE,receipts,-1,37857
```
### sqlite raw gamma n4096-p2-cfmd.log, SHA256 abc183c13b350e987775b54e3952230179b07dcbb47de347d19d1a0cf1ef005b
```csv
SAMPLE,seed,-1,60011149
SAMPLE,join,0,4005212
SAMPLE,anti,0,1725814
SAMPLE,mixed,0,1493596
SAMPLE,join,1,4122898
SAMPLE,anti,1,1757582
SAMPLE,mixed,1,1523351
SAMPLE,join,2,3674234
SAMPLE,anti,2,1697292
SAMPLE,mixed,2,1266384
SAMPLE,join,3,3569146
SAMPLE,anti,3,1795730
SAMPLE,mixed,3,1283470
SAMPLE,join,4,3534765
SAMPLE,anti,4,5443705
SAMPLE,mixed,4,3818901
SAMPLE,join,5,7130961
SAMPLE,anti,5,8778448
SAMPLE,mixed,5,87313950
SAMPLE,join,6,127012779
SAMPLE,anti,6,17132970
SAMPLE,mixed,6,74409278
SAMPLE,join,7,17426862
SAMPLE,anti,7,2433218
SAMPLE,mixed,7,7535460
SAMPLE,reopen,-1,32400486
SAMPLE,left,-1,742366
SAMPLE,right,-1,223597
SAMPLE,final_join,-1,3633954
SAMPLE,final_anti,-1,1649730
SAMPLE,history_admit,-1,668866
SAMPLE,history_left,-1,757119
SAMPLE,history_right,-1,259690
SAMPLE,history_join,-1,3531760
SAMPLE,history_anti,-1,1857353
SAMPLE,receipts,-1,103065
```
### sqlite raw gamma n4096-p3-sqlite.log, SHA256 0974563fb6fe7332fdad7ddfd6350345839d596a3ad2c7f811ff9fff9503ff1e
```csv
SAMPLE,seed,-1,58655291
SAMPLE,join,0,2421792
SAMPLE,anti,0,1168257
SAMPLE,mixed,0,722776
SAMPLE,join,1,2412097
SAMPLE,anti,1,1205062
SAMPLE,mixed,1,719182
SAMPLE,join,2,2126627
SAMPLE,anti,2,1141757
SAMPLE,mixed,2,703458
SAMPLE,join,3,2066047
SAMPLE,anti,3,1221637
SAMPLE,mixed,3,632441
SAMPLE,join,4,2058184
SAMPLE,anti,4,1207435
SAMPLE,mixed,4,796227
SAMPLE,join,5,2040247
SAMPLE,anti,5,1155808
SAMPLE,mixed,5,656517
SAMPLE,join,6,2025325
SAMPLE,anti,6,1123640
SAMPLE,mixed,6,701074
SAMPLE,join,7,2035310
SAMPLE,anti,7,1259624
SAMPLE,mixed,7,769797
SAMPLE,reopen,-1,1279744
SAMPLE,left,-1,589226
SAMPLE,right,-1,220943
SAMPLE,final_join,-1,2294771
SAMPLE,final_anti,-1,1158993
SAMPLE,history_admit,-1,3675075
SAMPLE,history_left,-1,975697
SAMPLE,history_right,-1,304578
SAMPLE,history_join,-1,2084925
SAMPLE,history_anti,-1,1370531
SAMPLE,receipts,-1,35303
```
### sqlite raw gamma n4096-p0-sqlite.log, SHA256 8948499bef601efcc8c092e6975be3fe10aa3692856d5a964c610233c4c1e8d6
```csv
SAMPLE,seed,-1,62695044
SAMPLE,join,0,2555543
SAMPLE,anti,0,1217621
SAMPLE,mixed,0,704630
SAMPLE,join,1,2206568
SAMPLE,anti,1,1137530
SAMPLE,mixed,1,694805
SAMPLE,join,2,2062701
SAMPLE,anti,2,1160095
SAMPLE,mixed,2,633242
SAMPLE,join,3,2064544
SAMPLE,anti,3,1200546
SAMPLE,mixed,3,732131
SAMPLE,join,4,2039927
SAMPLE,anti,4,1138061
SAMPLE,mixed,4,658350
SAMPLE,join,5,2064244
SAMPLE,anti,5,1125482
SAMPLE,mixed,5,768606
SAMPLE,join,6,2147579
SAMPLE,anti,6,1320235
SAMPLE,mixed,6,957140
SAMPLE,join,7,2163874
SAMPLE,anti,7,1127495
SAMPLE,mixed,7,841545
SAMPLE,reopen,-1,1365453
SAMPLE,left,-1,529075
SAMPLE,right,-1,184738
SAMPLE,final_join,-1,2315872
SAMPLE,final_anti,-1,1198121
SAMPLE,history_admit,-1,3552101
SAMPLE,history_left,-1,916428
SAMPLE,history_right,-1,385950
SAMPLE,history_join,-1,2123973
SAMPLE,history_anti,-1,1262118
SAMPLE,receipts,-1,25399
```
### sqlite raw gamma n4096-p3-cfmd.log, SHA256 0ddc019ff49b6e769c1af641d484bc41ad3f8d3f30ae7e0d8a07f3e44a5fcc06
```csv
SAMPLE,seed,-1,47832048
SAMPLE,join,0,4025642
SAMPLE,anti,0,1705334
SAMPLE,mixed,0,1033654
SAMPLE,join,1,3391970
SAMPLE,anti,1,1611503
SAMPLE,mixed,1,794024
SAMPLE,join,2,3324969
SAMPLE,anti,2,1560666
SAMPLE,mixed,2,772682
SAMPLE,join,3,3629347
SAMPLE,anti,3,1543410
SAMPLE,mixed,3,987264
SAMPLE,join,4,3319862
SAMPLE,anti,4,1569981
SAMPLE,mixed,4,865361
SAMPLE,join,5,3419491
SAMPLE,anti,5,1642149
SAMPLE,mixed,5,850860
SAMPLE,join,6,3457859
SAMPLE,anti,6,1545444
SAMPLE,mixed,6,1159463
SAMPLE,join,7,3624419
SAMPLE,anti,7,1795099
SAMPLE,mixed,7,887234
SAMPLE,reopen,-1,22889386
SAMPLE,left,-1,601294
SAMPLE,right,-1,236646
SAMPLE,final_join,-1,3583208
SAMPLE,final_anti,-1,1654047
SAMPLE,history_admit,-1,104407
SAMPLE,history_left,-1,622445
SAMPLE,history_right,-1,231528
SAMPLE,history_join,-1,3907615
SAMPLE,history_anti,-1,1671563
SAMPLE,receipts,-1,41102
```
### sqlite raw gamma n4096-p1-cfmd.log, SHA256 669a1829033fd32cc3b1e6b26d8cf8e30117404a06c393698abcb9433ba54366
```csv
SAMPLE,seed,-1,44356842
SAMPLE,join,0,4175798
SAMPLE,anti,0,1659865
SAMPLE,mixed,0,903008
SAMPLE,join,1,3393452
SAMPLE,anti,1,1582039
SAMPLE,mixed,1,943809
SAMPLE,join,2,3437168
SAMPLE,anti,2,1610352
SAMPLE,mixed,2,839492
SAMPLE,join,3,3759042
SAMPLE,anti,3,1588017
SAMPLE,mixed,3,1012773
SAMPLE,join,4,3548135
SAMPLE,anti,4,1685605
SAMPLE,mixed,4,1250109
SAMPLE,join,5,3448755
SAMPLE,anti,5,1592325
SAMPLE,mixed,5,1051481
SAMPLE,join,6,3331599
SAMPLE,anti,6,1585995
SAMPLE,mixed,6,966803
SAMPLE,join,7,3578630
SAMPLE,anti,7,1689690
SAMPLE,mixed,7,1057740
SAMPLE,reopen,-1,21840588
SAMPLE,left,-1,631450
SAMPLE,right,-1,228233
SAMPLE,final_join,-1,3719633
SAMPLE,final_anti,-1,1661168
SAMPLE,history_admit,-1,145770
SAMPLE,history_left,-1,695296
SAMPLE,history_right,-1,247693
SAMPLE,history_join,-1,3778441
SAMPLE,history_anti,-1,1626606
SAMPLE,receipts,-1,42074
```
### sqlite raw scalar, SHA256 00d42bdba15c8a90f1836e7f0d10f39e14d86806d37d197821ec7121cf9300a2
```csv
n,pair,order,engine,op,cycle,ns,included
4096,0,AB,A,delete,0,627253,0
4096,0,AB,A,delete,1,618780,0
4096,0,AB,A,delete,2,761706,1
4096,0,AB,A,delete,3,763848,1
4096,0,AB,A,delete,4,682506,1
4096,0,AB,A,delete,5,659612,1
4096,0,AB,A,delete,6,723528,1
4096,0,AB,A,delete,7,801856,1
4096,0,AB,A,delta,33,43956,0
4096,0,AB,A,delta,34,23475,0
4096,0,AB,A,delta,35,32439,0
4096,0,AB,A,delta,36,24076,0
4096,0,AB,A,delta,37,24988,0
4096,0,AB,A,delta,38,25759,0
4096,0,AB,A,delta,39,27251,0
4096,0,AB,A,delta,40,24447,0
4096,0,AB,A,delta,41,32509,0
4096,0,AB,A,delta,42,31588,0
4096,0,AB,A,delta,43,24597,0
4096,0,AB,A,delta,44,27321,0
4096,0,AB,A,delta,45,27010,1
4096,0,AB,A,delta,46,24096,1
4096,0,AB,A,delta,47,36405,1
4096,0,AB,A,delta,48,25338,1
4096,0,AB,A,delta,49,25408,1
4096,0,AB,A,delta,50,25789,1
4096,0,AB,A,delta,51,26890,1
4096,0,AB,A,delta,52,51517,1
4096,0,AB,A,delta,53,35924,1
4096,0,AB,A,delta,54,25578,1
4096,0,AB,A,delta,55,25138,1
4096,0,AB,A,delta,56,26220,1
4096,0,AB,A,delta,57,26961,1
4096,0,AB,A,delta,58,73221,1
4096,0,AB,A,delta,59,32890,1
4096,0,AB,A,delta,60,53480,1
4096,0,AB,A,delta,61,25158,1
4096,0,AB,A,delta,62,24236,1
4096,0,AB,A,delta,63,24507,1
4096,0,AB,A,delta,64,25117,1
4096,0,AB,A,delta,65,32128,1
4096,0,AB,A,delta,66,24397,1
4096,0,AB,A,delta,67,24016,1
4096,0,AB,A,delta,68,25008,1
4096,0,AB,A,delta,69,26019,1
4096,0,AB,A,delta,70,24727,1
4096,0,AB,A,delta,71,31678,1
4096,0,AB,A,delta,72,23806,1
4096,0,AB,A,delta,73,24977,1
4096,0,AB,A,delta,74,24426,1
4096,0,AB,A,delta,75,25368,1
4096,0,AB,A,delta,76,23715,1
4096,0,AB,A,delta,77,31427,1
4096,0,AB,A,delta,78,24326,1
4096,0,AB,A,delta,79,24066,1
4096,0,AB,A,delta,80,24958,1
4096,0,AB,A,filter,0,382575,0
4096,0,AB,A,filter,1,374794,0
4096,0,AB,A,filter,2,378389,1
4096,0,AB,A,filter,3,365649,1
4096,0,AB,A,filter,4,393752,1
4096,0,AB,A,filter,5,581594,1
4096,0,AB,A,filter,6,391519,1
4096,0,AB,A,filter,7,362044,1
4096,0,AB,A,history,0,851050,1
4096,0,AB,A,history_point,0,261283,1
4096,0,AB,A,insert,0,819042,0
4096,0,AB,A,insert,1,737098,0
4096,0,AB,A,insert,2,790709,1
4096,0,AB,A,insert,3,1017980,1
4096,0,AB,A,insert,4,789978,1
4096,0,AB,A,insert,5,709276,1
4096,0,AB,A,insert,6,965972,1
4096,0,AB,A,insert,7,775356,1
4096,0,AB,A,inverse,0,709236,0
4096,0,AB,A,inverse,1,749337,0
4096,0,AB,A,inverse,2,884230,1
4096,0,AB,A,inverse,3,764860,1
4096,0,AB,A,inverse,4,776047,1
4096,0,AB,A,inverse,5,735235,1
4096,0,AB,A,inverse,6,620713,1
4096,0,AB,A,inverse,7,719571,1
4096,0,AB,A,mixed,0,717629,0
4096,0,AB,A,mixed,1,1131852,0
4096,0,AB,A,mixed,2,1128898,1
4096,0,AB,A,mixed,3,763808,1
4096,0,AB,A,mixed,4,1133234,1
4096,0,AB,A,mixed,5,1087045,1
4096,0,AB,A,mixed,6,834755,1
4096,0,AB,A,mixed,7,807304,1
4096,0,AB,A,point,0,29544,0
4096,0,AB,A,point,1,25278,0
4096,0,AB,A,point,2,24898,1
4096,0,AB,A,point,3,25349,1
4096,0,AB,A,point,4,25909,1
4096,0,AB,A,point,5,25068,1
4096,0,AB,A,point,6,24778,1
4096,0,AB,A,point,7,24607,1
4096,0,AB,A,redo,0,688576,0
4096,0,AB,A,redo,1,759322,0
4096,0,AB,A,redo,2,700263,1
4096,0,AB,A,redo,3,937800,1
4096,0,AB,A,redo,4,724550,1
4096,0,AB,A,redo,5,750338,1
4096,0,AB,A,redo,6,704709,1
4096,0,AB,A,redo,7,671840,1
4096,0,AB,A,reopen,0,32666116,1
4096,0,AB,A,retry,0,25959,0
4096,0,AB,A,retry,1,24376,0
4096,0,AB,A,retry,2,24727,1
4096,0,AB,A,retry,3,30035,1
4096,0,AB,A,retry,4,25778,1
4096,0,AB,A,retry,5,25569,1
4096,0,AB,A,retry,6,25338,1
4096,0,AB,A,retry,7,25298,1
4096,0,AB,A,seed,0,81604536,1
4096,0,AB,A,top,0,297047,0
4096,0,AB,A,top,1,555175,0
4096,0,AB,A,top,2,310277,1
4096,0,AB,A,top,3,340742,1
4096,0,AB,A,top,4,366891,1
4096,0,AB,A,top,5,333892,1
4096,0,AB,A,top,6,306120,1
4096,0,AB,A,top,7,292921,1
4096,0,AB,A,update,0,736367,0
4096,0,AB,A,update,1,604829,0
4096,0,AB,A,update,2,665941,1
4096,0,AB,A,update,3,565661,1
4096,0,AB,A,update,4,754895,1
4096,0,AB,A,update,5,780644,1
4096,0,AB,A,update,6,697469,1
4096,0,AB,A,update,7,677769,1
4096,0,AB,A,watch_init,0,2172737,1
4096,0,AB,B,delete,0,508945,0
4096,0,AB,B,delete,1,393202,0
4096,0,AB,B,delete,2,507583,1
4096,0,AB,B,delete,3,748786,1
4096,0,AB,B,delete,4,416086,1
4096,0,AB,B,delete,5,385830,1
4096,0,AB,B,delete,6,431038,1
4096,0,AB,B,delete,7,489025,1
4096,0,AB,B,delta,33,25758,0
4096,0,AB,B,delta,34,20841,0
4096,0,AB,B,delta,35,26510,0
4096,0,AB,B,delta,36,23435,0
4096,0,AB,B,delta,37,22814,0
4096,0,AB,B,delta,38,24096,0
4096,0,AB,B,delta,39,24277,0
4096,0,AB,B,delta,40,13711,0
4096,0,AB,B,delta,41,24357,0
4096,0,AB,B,delta,42,22413,0
4096,0,AB,B,delta,43,20791,0
4096,0,AB,B,delta,44,22163,0
4096,0,AB,B,delta,45,23565,1
4096,0,AB,B,delta,46,12729,1
4096,0,AB,B,delta,47,24006,1
4096,0,AB,B,delta,48,21302,1
4096,0,AB,B,delta,49,21152,1
4096,0,AB,B,delta,50,20231,1
4096,0,AB,B,delta,51,21383,1
4096,0,AB,B,delta,52,12849,1
4096,0,AB,B,delta,53,22194,1
4096,0,AB,B,delta,54,22754,1
4096,0,AB,B,delta,55,20741,1
4096,0,AB,B,delta,56,21813,1
4096,0,AB,B,delta,57,24106,1
4096,0,AB,B,delta,58,12459,1
4096,0,AB,B,delta,59,23435,1
4096,0,AB,B,delta,60,20251,1
4096,0,AB,B,delta,61,20170,1
4096,0,AB,B,delta,62,19369,1
4096,0,AB,B,delta,63,21532,1
4096,0,AB,B,delta,64,12639,1
4096,0,AB,B,delta,65,24758,1
4096,0,AB,B,delta,66,19719,1
4096,0,AB,B,delta,67,25017,1
4096,0,AB,B,delta,68,22884,1
4096,0,AB,B,delta,69,23615,1
4096,0,AB,B,delta,70,12889,1
4096,0,AB,B,delta,71,23395,1
4096,0,AB,B,delta,72,20711,1
4096,0,AB,B,delta,73,21342,1
4096,0,AB,B,delta,74,21092,1
4096,0,AB,B,delta,75,22404,1
4096,0,AB,B,delta,76,12799,1
4096,0,AB,B,delta,77,24997,1
4096,0,AB,B,delta,78,22464,1
4096,0,AB,B,delta,79,22253,1
4096,0,AB,B,delta,80,20912,1
4096,0,AB,B,filter,0,186480,0
4096,0,AB,B,filter,1,145719,0
4096,0,AB,B,filter,2,165619,1
4096,0,AB,B,filter,3,173440,1
4096,0,AB,B,filter,4,143616,1
4096,0,AB,B,filter,5,145048,1
4096,0,AB,B,filter,6,162425,1
4096,0,AB,B,filter,7,148303,1
4096,0,AB,B,history,0,817309,1
4096,0,AB,B,history_point,0,13631,1
4096,0,AB,B,insert,0,575335,0
4096,0,AB,B,insert,1,626693,0
4096,0,AB,B,insert,2,581745,1
4096,0,AB,B,insert,3,483647,1
4096,0,AB,B,insert,4,538489,1
4096,0,AB,B,insert,5,531650,1
4096,0,AB,B,insert,6,681735,1
4096,0,AB,B,insert,7,641935,1
4096,0,AB,B,inverse,0,434063,0
4096,0,AB,B,inverse,1,474133,0
4096,0,AB,B,inverse,2,422395,1
4096,0,AB,B,inverse,3,386171,1
4096,0,AB,B,inverse,4,503888,1
4096,0,AB,B,inverse,5,547733,1
4096,0,AB,B,inverse,6,601655,1
4096,0,AB,B,inverse,7,620312,1
4096,0,AB,B,mixed,0,675947,0
4096,0,AB,B,mixed,1,558379,0
4096,0,AB,B,mixed,2,472771,1
4096,0,AB,B,mixed,3,483387,1
4096,0,AB,B,mixed,4,497448,1
4096,0,AB,B,mixed,5,741825,1
4096,0,AB,B,mixed,6,684750,1
4096,0,AB,B,mixed,7,806082,1
4096,0,AB,B,point,0,9915,0
4096,0,AB,B,point,1,5438,0
4096,0,AB,B,point,2,4887,1
4096,0,AB,B,point,3,4427,1
4096,0,AB,B,point,4,4627,1
4096,0,AB,B,point,5,4547,1
4096,0,AB,B,point,6,4617,1
4096,0,AB,B,point,7,5178,1
4096,0,AB,B,redo,0,558009,0
4096,0,AB,B,redo,1,400893,0
4096,0,AB,B,redo,2,432129,1
4096,0,AB,B,redo,3,443417,1
4096,0,AB,B,redo,4,411329,1
4096,0,AB,B,redo,5,591830,1
4096,0,AB,B,redo,6,424298,1
4096,0,AB,B,redo,7,555785,1
4096,0,AB,B,reopen,0,1163430,1
4096,0,AB,B,retry,0,66600,0
4096,0,AB,B,retry,1,33300,0
4096,0,AB,B,retry,2,14391,1
4096,0,AB,B,retry,3,14782,1
4096,0,AB,B,retry,4,13711,1
4096,0,AB,B,retry,5,15424,1
4096,0,AB,B,retry,6,15534,1
4096,0,AB,B,retry,7,13941,1
4096,0,AB,B,seed,0,43832634,1
4096,0,AB,B,top,0,391719,0
4096,0,AB,B,top,1,351920,0
4096,0,AB,B,top,2,351519,1
4096,0,AB,B,top,3,372931,1
4096,0,AB,B,top,4,377698,1
4096,0,AB,B,top,5,373982,1
4096,0,AB,B,top,6,356286,1
4096,0,AB,B,top,7,380092,1
4096,0,AB,B,update,0,1094616,0
4096,0,AB,B,update,1,431829,0
4096,0,AB,B,update,2,466031,1
4096,0,AB,B,update,3,439050,1
4096,0,AB,B,update,4,417948,1
4096,0,AB,B,update,5,557598,1
4096,0,AB,B,update,6,643137,1
4096,0,AB,B,update,7,407293,1
4096,0,AB,B,watch_init,0,409566,1
4096,1,BA,B,delete,0,588465,0
4096,1,BA,B,delete,1,842707,0
4096,1,BA,B,delete,2,1318773,1
4096,1,BA,B,delete,3,850524,1
4096,1,BA,B,delete,4,490938,1
4096,1,BA,B,delete,5,415144,1
4096,1,BA,B,delete,6,529286,1
4096,1,BA,B,delete,7,515135,1
4096,1,BA,B,delta,33,30336,0
4096,1,BA,B,delta,34,15213,0
4096,1,BA,B,delta,35,22955,0
4096,1,BA,B,delta,36,40541,0
4096,1,BA,B,delta,37,22624,0
4096,1,BA,B,delta,38,24827,0
4096,1,BA,B,delta,39,22604,0
4096,1,BA,B,delta,40,13701,0
4096,1,BA,B,delta,41,23946,0
4096,1,BA,B,delta,42,28302,0
4096,1,BA,B,delta,43,23726,0
4096,1,BA,B,delta,44,24637,0
4096,1,BA,B,delta,45,28884,1
4096,1,BA,B,delta,46,13690,1
4096,1,BA,B,delta,47,24076,1
4096,1,BA,B,delta,48,28123,1
4096,1,BA,B,delta,49,30646,1
4096,1,BA,B,delta,50,29094,1
4096,1,BA,B,delta,51,25158,1
4096,1,BA,B,delta,52,13901,1
4096,1,BA,B,delta,53,68734,1
4096,1,BA,B,delta,54,35143,1
4096,1,BA,B,delta,55,28162,1
4096,1,BA,B,delta,56,24527,1
4096,1,BA,B,delta,57,51928,1
4096,1,BA,B,delta,58,14482,1
4096,1,BA,B,delta,59,23956,1
4096,1,BA,B,delta,60,23154,1
4096,1,BA,B,delta,61,21433,1
4096,1,BA,B,delta,62,21252,1
4096,1,BA,B,delta,63,22894,1
4096,1,BA,B,delta,64,13170,1
4096,1,BA,B,delta,65,24647,1
4096,1,BA,B,delta,66,50837,1
4096,1,BA,B,delta,67,21793,1
4096,1,BA,B,delta,68,20200,1
4096,1,BA,B,delta,69,28002,1
4096,1,BA,B,delta,70,13350,1
4096,1,BA,B,delta,71,23726,1
4096,1,BA,B,delta,72,20992,1
4096,1,BA,B,delta,73,21713,1
4096,1,BA,B,delta,74,20170,1
4096,1,BA,B,delta,75,23835,1
4096,1,BA,B,delta,76,13270,1
4096,1,BA,B,delta,77,21933,1
4096,1,BA,B,delta,78,23375,1
4096,1,BA,B,delta,79,20711,1
4096,1,BA,B,delta,80,23205,1
4096,1,BA,B,filter,0,140621,0
4096,1,BA,B,filter,1,139920,0
4096,1,BA,B,filter,2,136676,1
4096,1,BA,B,filter,3,183846,1
4096,1,BA,B,filter,4,147071,1
4096,1,BA,B,filter,5,138057,1
4096,1,BA,B,filter,6,138538,1
4096,1,BA,B,filter,7,138348,1
4096,1,BA,B,history,0,810349,1
4096,1,BA,B,history_point,0,13090,1
4096,1,BA,B,insert,0,616597,0
4096,1,BA,B,insert,1,479411,0
4096,1,BA,B,insert,2,1989161,1
4096,1,BA,B,insert,3,777479,1
4096,1,BA,B,insert,4,608555,1
4096,1,BA,B,insert,5,504969,1
4096,1,BA,B,insert,6,2904897,1
4096,1,BA,B,insert,7,531118,1
4096,1,BA,B,inverse,0,463597,0
4096,1,BA,B,inverse,1,552230,0
4096,1,BA,B,inverse,2,1745474,1
4096,1,BA,B,inverse,3,1263620,1
4096,1,BA,B,inverse,4,499511,1
4096,1,BA,B,inverse,5,473051,1
4096,1,BA,B,inverse,6,482015,1
4096,1,BA,B,inverse,7,407212,1
4096,1,BA,B,mixed,0,498590,0
4096,1,BA,B,mixed,1,591789,0
4096,1,BA,B,mixed,2,639993,1
4096,1,BA,B,mixed,3,4708118,1
4096,1,BA,B,mixed,4,548574,1
4096,1,BA,B,mixed,5,564158,1
4096,1,BA,B,mixed,6,509356,1
4096,1,BA,B,mixed,7,434834,1
4096,1,BA,B,point,0,11207,0
4096,1,BA,B,point,1,6229,0
4096,1,BA,B,point,2,6029,1
4096,1,BA,B,point,3,6930,1
4096,1,BA,B,point,4,6089,1
4096,1,BA,B,point,5,4777,1
4096,1,BA,B,point,6,4307,1
4096,1,BA,B,point,7,4577,1
4096,1,BA,B,redo,0,537468,0
4096,1,BA,B,redo,1,577228,0
4096,1,BA,B,redo,2,1236340,1
4096,1,BA,B,redo,3,662846,1
4096,1,BA,B,redo,4,457047,1
4096,1,BA,B,redo,5,550187,1
4096,1,BA,B,redo,6,420373,1
4096,1,BA,B,redo,7,480482,1
4096,1,BA,B,reopen,0,1341798,1
4096,1,BA,B,retry,0,18097,0
4096,1,BA,B,retry,1,16054,0
4096,1,BA,B,retry,2,14591,1
4096,1,BA,B,retry,3,16395,1
4096,1,BA,B,retry,4,16625,1
4096,1,BA,B,retry,5,14241,1
4096,1,BA,B,retry,6,15423,1
4096,1,BA,B,retry,7,15834,1
4096,1,BA,B,seed,0,41519376,1
4096,1,BA,B,top,0,351288,0
4096,1,BA,B,top,1,328634,0
4096,1,BA,B,top,2,422565,1
4096,1,BA,B,top,3,354403,1
4096,1,BA,B,top,4,521545,1
4096,1,BA,B,top,5,332169,1
4096,1,BA,B,top,6,356175,1
4096,1,BA,B,top,7,353792,1
4096,1,BA,B,update,0,635485,0
4096,1,BA,B,update,1,438159,0
4096,1,BA,B,update,2,585961,1
4096,1,BA,B,update,3,532691,1
4096,1,BA,B,update,4,887875,1
4096,1,BA,B,update,5,460692,1
4096,1,BA,B,update,6,515776,1
4096,1,BA,B,update,7,469346,1
4096,1,BA,B,watch_init,0,444779,1
4096,1,BA,A,delete,0,723558,0
4096,1,BA,A,delete,1,813052,0
4096,1,BA,A,delete,2,837569,1
4096,1,BA,A,delete,3,806353,1
4096,1,BA,A,delete,4,856898,1
4096,1,BA,A,delete,5,750479,1
4096,1,BA,A,delete,6,688826,1
4096,1,BA,A,delete,7,798691,1
4096,1,BA,A,delta,33,51908,0
4096,1,BA,A,delta,34,28443,0
4096,1,BA,A,delta,35,37266,0
4096,1,BA,A,delta,36,29064,0
4096,1,BA,A,delta,37,29484,0
4096,1,BA,A,delta,38,28834,0
4096,1,BA,A,delta,39,32058,0
4096,1,BA,A,delta,40,28022,0
4096,1,BA,A,delta,41,37807,0
4096,1,BA,A,delta,42,29123,0
4096,1,BA,A,delta,43,28272,0
4096,1,BA,A,delta,44,51958,0
4096,1,BA,A,delta,45,30546,1
4096,1,BA,A,delta,46,32228,1
4096,1,BA,A,delta,47,39509,1
4096,1,BA,A,delta,48,28123,1
4096,1,BA,A,delta,49,28673,1
4096,1,BA,A,delta,50,28522,1
4096,1,BA,A,delta,51,29254,1
4096,1,BA,A,delta,52,29164,1
4096,1,BA,A,delta,53,65949,1
4096,1,BA,A,delta,54,28573,1
4096,1,BA,A,delta,55,28303,1
4096,1,BA,A,delta,56,40501,1
4096,1,BA,A,delta,57,28924,1
4096,1,BA,A,delta,58,27932,1
4096,1,BA,A,delta,59,38488,1
4096,1,BA,A,delta,60,28723,1
4096,1,BA,A,delta,61,30045,1
4096,1,BA,A,delta,62,30396,1
4096,1,BA,A,delta,63,30576,1
4096,1,BA,A,delta,64,25258,1
4096,1,BA,A,delta,65,38508,1
4096,1,BA,A,delta,66,29414,1
4096,1,BA,A,delta,67,29665,1
4096,1,BA,A,delta,68,29204,1
4096,1,BA,A,delta,69,30215,1
4096,1,BA,A,delta,70,26070,1
4096,1,BA,A,delta,71,38147,1
4096,1,BA,A,delta,72,28022,1
4096,1,BA,A,delta,73,28623,1
4096,1,BA,A,delta,74,28142,1
4096,1,BA,A,delta,75,28332,1
4096,1,BA,A,delta,76,26290,1
4096,1,BA,A,delta,77,37026,1
4096,1,BA,A,delta,78,28623,1
4096,1,BA,A,delta,79,27622,1
4096,1,BA,A,delta,80,29144,1
4096,1,BA,A,filter,0,376245,0
4096,1,BA,A,filter,1,359841,0
4096,1,BA,A,filter,2,363116,1
4096,1,BA,A,filter,3,381984,1
4096,1,BA,A,filter,4,356907,1
4096,1,BA,A,filter,5,386681,1
4096,1,BA,A,filter,6,437758,1
4096,1,BA,A,filter,7,413021,1
4096,1,BA,A,history,0,668906,1
4096,1,BA,A,history_point,0,287362,1
4096,1,BA,A,insert,0,1101876,0
4096,1,BA,A,insert,1,1075437,0
4096,1,BA,A,insert,2,783348,1
4096,1,BA,A,insert,3,899042,1
4096,1,BA,A,insert,4,846603,1
4096,1,BA,A,insert,5,1087465,1
4096,1,BA,A,insert,6,974816,1
4096,1,BA,A,insert,7,759262,1
4096,1,BA,A,inverse,0,714754,0
4096,1,BA,A,inverse,1,691640,0
4096,1,BA,A,inverse,2,775066,1
4096,1,BA,A,inverse,3,883548,1
4096,1,BA,A,inverse,4,978842,1
4096,1,BA,A,inverse,5,871511,1
4096,1,BA,A,inverse,6,743078,1
4096,1,BA,A,inverse,7,817759,1
4096,1,BA,A,mixed,0,865872,0
4096,1,BA,A,mixed,1,874244,0
4096,1,BA,A,mixed,2,883268,1
4096,1,BA,A,mixed,3,895426,1
4096,1,BA,A,mixed,4,1089277,1
4096,1,BA,A,mixed,5,1006433,1
4096,1,BA,A,mixed,6,957981,1
4096,1,BA,A,mixed,7,1002948,1
4096,1,BA,A,point,0,24326,0
4096,1,BA,A,point,1,54092,0
4096,1,BA,A,point,2,30085,1
4096,1,BA,A,point,3,114662,1
4096,1,BA,A,point,4,30726,1
4096,1,BA,A,point,5,28803,1
4096,1,BA,A,point,6,30827,1
4096,1,BA,A,point,7,26851,1
4096,1,BA,A,redo,0,751120,0
4096,1,BA,A,redo,1,818641,0
4096,1,BA,A,redo,2,755506,1
4096,1,BA,A,redo,3,861395,1
4096,1,BA,A,redo,4,1510532,1
4096,1,BA,A,redo,5,869938,1
4096,1,BA,A,redo,6,775236,1
4096,1,BA,A,redo,7,800434,1
4096,1,BA,A,reopen,0,28570097,1
4096,1,BA,A,retry,0,30886,0
4096,1,BA,A,retry,1,28653,0
4096,1,BA,A,retry,2,53070,1
4096,1,BA,A,retry,3,28133,1
4096,1,BA,A,retry,4,27932,1
4096,1,BA,A,retry,5,27962,1
4096,1,BA,A,retry,6,31518,1
4096,1,BA,A,retry,7,27992,1
4096,1,BA,A,seed,0,85625462,1
4096,1,BA,A,top,0,294663,0
4096,1,BA,A,top,1,478940,0
4096,1,BA,A,top,2,301073,1
4096,1,BA,A,top,3,308654,1
4096,1,BA,A,top,4,330738,1
4096,1,BA,A,top,5,322374,1
4096,1,BA,A,top,6,331618,1
4096,1,BA,A,top,7,312960,1
4096,1,BA,A,update,0,900915,0
4096,1,BA,A,update,1,768616,0
4096,1,BA,A,update,2,849498,1
4096,1,BA,A,update,3,796288,1
4096,1,BA,A,update,4,895066,1
4096,1,BA,A,update,5,749296,1
4096,1,BA,A,update,6,1140054,1
4096,1,BA,A,update,7,709437,1
4096,1,BA,A,watch_init,0,2049742,1
4096,2,AB,A,delete,0,4255548,0
4096,2,AB,A,delete,1,2037894,0
4096,2,AB,A,delete,2,2064324,1
4096,2,AB,A,delete,3,22577006,1
4096,2,AB,A,delete,4,726813,1
4096,2,AB,A,delete,5,820945,1
4096,2,AB,A,delete,6,750889,1
4096,2,AB,A,delete,7,1042818,1
4096,2,AB,A,delta,33,530178,0
4096,2,AB,A,delta,34,203025,0
4096,2,AB,A,delta,35,620162,0
4096,2,AB,A,delta,36,186049,0
4096,2,AB,A,delta,37,418880,0
4096,2,AB,A,delta,38,210697,0
4096,2,AB,A,delta,39,671880,0
4096,2,AB,A,delta,40,364118,0
4096,2,AB,A,delta,41,503167,0
4096,2,AB,A,delta,42,49685,0
4096,2,AB,A,delta,43,230176,0
4096,2,AB,A,delta,44,293171,0
4096,2,AB,A,delta,45,214082,1
4096,2,AB,A,delta,46,147432,1
4096,2,AB,A,delta,47,301593,1
4096,2,AB,A,delta,48,78118,1
4096,2,AB,A,delta,49,5992791,1
4096,2,AB,A,delta,50,896919,1
4096,2,AB,A,delta,51,489166,1
4096,2,AB,A,delta,52,236906,1
4096,2,AB,A,delta,53,106460,1
4096,2,AB,A,delta,54,6146832,1
4096,2,AB,A,delta,55,109595,1
4096,2,AB,A,delta,56,42183,1
4096,2,AB,A,delta,57,228043,1
4096,2,AB,A,delta,58,76455,1
4096,2,AB,A,delta,59,70266,1
4096,2,AB,A,delta,60,25629,1
4096,2,AB,A,delta,61,27482,1
4096,2,AB,A,delta,62,26160,1
4096,2,AB,A,delta,63,36235,1
4096,2,AB,A,delta,64,154553,1
4096,2,AB,A,delta,65,33070,1
4096,2,AB,A,delta,66,24186,1
4096,2,AB,A,delta,67,25058,1
4096,2,AB,A,delta,68,25088,1
4096,2,AB,A,delta,69,24757,1
4096,2,AB,A,delta,70,189485,1
4096,2,AB,A,delta,71,34902,1
4096,2,AB,A,delta,72,49575,1
4096,2,AB,A,delta,73,25929,1
4096,2,AB,A,delta,74,25949,1
4096,2,AB,A,delta,75,27311,1
4096,2,AB,A,delta,76,269405,1
4096,2,AB,A,delta,77,35213,1
4096,2,AB,A,delta,78,25639,1
4096,2,AB,A,delta,79,25859,1
4096,2,AB,A,delta,80,25529,1
4096,2,AB,A,filter,0,1421317,0
4096,2,AB,A,filter,1,2230974,0
4096,2,AB,A,filter,2,2326068,1
4096,2,AB,A,filter,3,6778001,1
4096,2,AB,A,filter,4,4952926,1
4096,2,AB,A,filter,5,503087,1
4096,2,AB,A,filter,6,402886,1
4096,2,AB,A,filter,7,425429,1
4096,2,AB,A,history,0,1148587,1
4096,2,AB,A,history_point,0,1469129,1
4096,2,AB,A,insert,0,7459686,0
4096,2,AB,A,insert,1,6060412,0
4096,2,AB,A,insert,2,4790993,1
4096,2,AB,A,insert,3,9007463,1
4096,2,AB,A,insert,4,3091227,1
4096,2,AB,A,insert,5,916468,1
4096,2,AB,A,insert,6,751219,1
4096,2,AB,A,insert,7,1295918,1
4096,2,AB,A,inverse,0,3327413,0
4096,2,AB,A,inverse,1,3671661,0
4096,2,AB,A,inverse,2,32633676,1
4096,2,AB,A,inverse,3,24086946,1
4096,2,AB,A,inverse,4,956097,1
4096,2,AB,A,inverse,5,843759,1
4096,2,AB,A,inverse,6,1152884,1
4096,2,AB,A,inverse,7,954255,1
4096,2,AB,A,mixed,0,7024332,0
4096,2,AB,A,mixed,1,6148825,0
4096,2,AB,A,mixed,2,2650825,1
4096,2,AB,A,mixed,3,3433132,1
4096,2,AB,A,mixed,4,1985476,1
4096,2,AB,A,mixed,5,991451,1
4096,2,AB,A,mixed,6,1254185,1
4096,2,AB,A,mixed,7,1410460,1
4096,2,AB,A,point,0,435595,0
4096,2,AB,A,point,1,330667,0
4096,2,AB,A,point,2,230928,1
4096,2,AB,A,point,3,1227776,1
4096,2,AB,A,point,4,588184,1
4096,2,AB,A,point,5,96665,1
4096,2,AB,A,point,6,68803,1
4096,2,AB,A,point,7,27331,1
4096,2,AB,A,redo,0,3223256,0
4096,2,AB,A,redo,1,3533132,0
4096,2,AB,A,redo,2,25476114,1
4096,2,AB,A,redo,3,2161960,1
4096,2,AB,A,redo,4,772381,1
4096,2,AB,A,redo,5,817729,1
4096,2,AB,A,redo,6,1055587,1
4096,2,AB,A,redo,7,948806,1
4096,2,AB,A,reopen,0,34371228,1
4096,2,AB,A,retry,0,614935,0
4096,2,AB,A,retry,1,775145,0
4096,2,AB,A,retry,2,140291,1
4096,2,AB,A,retry,3,188143,1
4096,2,AB,A,retry,4,92008,1
4096,2,AB,A,retry,5,28753,1
4096,2,AB,A,retry,6,26730,1
4096,2,AB,A,retry,7,31698,1
4096,2,AB,A,seed,0,93572621,1
4096,2,AB,A,top,0,1135638,0
4096,2,AB,A,top,1,1476510,0
4096,2,AB,A,top,2,1098131,1
4096,2,AB,A,top,3,1797532,1
4096,2,AB,A,top,4,510467,1
4096,2,AB,A,top,5,335354,1
4096,2,AB,A,top,6,306501,1
4096,2,AB,A,top,7,322325,1
4096,2,AB,A,update,0,6615636,0
4096,2,AB,A,update,1,5457836,0
4096,2,AB,A,update,2,2506138,1
4096,2,AB,A,update,3,3597058,1
4096,2,AB,A,update,4,2271295,1
4096,2,AB,A,update,5,1160815,1
4096,2,AB,A,update,6,1115156,1
4096,2,AB,A,update,7,1332484,1
4096,2,AB,A,watch_init,0,6624390,1
4096,2,AB,B,delete,0,489336,0
4096,2,AB,B,delete,1,633262,0
4096,2,AB,B,delete,2,703598,1
4096,2,AB,B,delete,3,545265,1
4096,2,AB,B,delete,4,567053,1
4096,2,AB,B,delete,5,552811,1
4096,2,AB,B,delete,6,530348,1
4096,2,AB,B,delete,7,503597,1
4096,2,AB,B,delta,33,25298,0
4096,2,AB,B,delta,34,15493,0
4096,2,AB,B,delta,35,27321,0
4096,2,AB,B,delta,36,23085,0
4096,2,AB,B,delta,37,21863,0
4096,2,AB,B,delta,38,23155,0
4096,2,AB,B,delta,39,24137,0
4096,2,AB,B,delta,40,31607,0
4096,2,AB,B,delta,41,21793,0
4096,2,AB,B,delta,42,25298,0
4096,2,AB,B,delta,43,25088,0
4096,2,AB,B,delta,44,25388,0
4096,2,AB,B,delta,45,25388,1
4096,2,AB,B,delta,46,14071,1
4096,2,AB,B,delta,47,26890,1
4096,2,AB,B,delta,48,25268,1
4096,2,AB,B,delta,49,24507,1
4096,2,AB,B,delta,50,25429,1
4096,2,AB,B,delta,51,25098,1
4096,2,AB,B,delta,52,13841,1
4096,2,AB,B,delta,53,26630,1
4096,2,AB,B,delta,54,32068,1
4096,2,AB,B,delta,55,29063,1
4096,2,AB,B,delta,56,28293,1
4096,2,AB,B,delta,57,28252,1
4096,2,AB,B,delta,58,17055,1
4096,2,AB,B,delta,59,28983,1
4096,2,AB,B,delta,60,24126,1
4096,2,AB,B,delta,61,24427,1
4096,2,AB,B,delta,62,21963,1
4096,2,AB,B,delta,63,22604,1
4096,2,AB,B,delta,64,13951,1
4096,2,AB,B,delta,65,26110,1
4096,2,AB,B,delta,66,24276,1
4096,2,AB,B,delta,67,20391,1
4096,2,AB,B,delta,68,21893,1
4096,2,AB,B,delta,69,26019,1
4096,2,AB,B,delta,70,13751,1
4096,2,AB,B,delta,71,25328,1
4096,2,AB,B,delta,72,24407,1
4096,2,AB,B,delta,73,20291,1
4096,2,AB,B,delta,74,21553,1
4096,2,AB,B,delta,75,24647,1
4096,2,AB,B,delta,76,16976,1
4096,2,AB,B,delta,77,26990,1
4096,2,AB,B,delta,78,25809,1
4096,2,AB,B,delta,79,21622,1
4096,2,AB,B,delta,80,23044,1
4096,2,AB,B,filter,0,145098,0
4096,2,AB,B,filter,1,137036,0
4096,2,AB,B,filter,2,135864,1
4096,2,AB,B,filter,3,135774,1
4096,2,AB,B,filter,4,162645,1
4096,2,AB,B,filter,5,137146,1
4096,2,AB,B,filter,6,223857,1
4096,2,AB,B,filter,7,137557,1
4096,2,AB,B,history,0,790309,1
4096,2,AB,B,history_point,0,14602,1
4096,2,AB,B,insert,0,488084,0
4096,2,AB,B,insert,1,599071,0
4096,2,AB,B,insert,2,667263,1
4096,2,AB,B,insert,3,595616,1
4096,2,AB,B,insert,4,631720,1
4096,2,AB,B,insert,5,466291,1
4096,2,AB,B,insert,6,682586,1
4096,2,AB,B,insert,7,501084,1
4096,2,AB,B,inverse,0,391428,0
4096,2,AB,B,inverse,1,609827,0
4096,2,AB,B,inverse,2,587964,1
4096,2,AB,B,inverse,3,558400,1
4096,2,AB,B,inverse,4,471719,1
4096,2,AB,B,inverse,5,437317,1
4096,2,AB,B,inverse,6,444098,1
4096,2,AB,B,inverse,7,412390,1
4096,2,AB,B,mixed,0,561124,0
4096,2,AB,B,mixed,1,464789,0
4096,2,AB,B,mixed,2,964470,1
4096,2,AB,B,mixed,3,743909,1
4096,2,AB,B,mixed,4,1010104,1
4096,2,AB,B,mixed,5,452070,1
4096,2,AB,B,mixed,6,542005,1
4096,2,AB,B,mixed,7,481363,1
4096,2,AB,B,point,0,16976,0
4096,2,AB,B,point,1,4917,0
4096,2,AB,B,point,2,5118,1
4096,2,AB,B,point,3,5068,1
4096,2,AB,B,point,4,6560,1
4096,2,AB,B,point,5,5148,1
4096,2,AB,B,point,6,4717,1
4096,2,AB,B,point,7,4878,1
4096,2,AB,B,redo,0,553122,0
4096,2,AB,B,redo,1,727594,0
4096,2,AB,B,redo,2,816197,1
4096,2,AB,B,redo,3,551970,1
4096,2,AB,B,redo,4,627033,1
4096,2,AB,B,redo,5,480262,1
4096,2,AB,B,redo,6,628805,1
4096,2,AB,B,redo,7,451849,1
4096,2,AB,B,reopen,0,1133745,1
4096,2,AB,B,retry,0,20621,0
4096,2,AB,B,retry,1,14301,0
4096,2,AB,B,retry,2,18889,1
4096,2,AB,B,retry,3,17967,1
4096,2,AB,B,retry,4,21312,1
4096,2,AB,B,retry,5,16615,1
4096,2,AB,B,retry,6,16614,1
4096,2,AB,B,retry,7,20381,1
4096,2,AB,B,seed,0,40481606,1
4096,2,AB,B,top,0,388354,0
4096,2,AB,B,top,1,323056,0
4096,2,AB,B,top,2,377318,1
4096,2,AB,B,top,3,355725,1
4096,2,AB,B,top,4,329505,1
4096,2,AB,B,top,5,348164,1
4096,2,AB,B,top,6,332330,1
4096,2,AB,B,top,7,345650,1
4096,2,AB,B,update,0,629577,0
4096,2,AB,B,update,1,403958,0
4096,2,AB,B,update,2,697949,1
4096,2,AB,B,update,3,595475,1
4096,2,AB,B,update,4,490237,1
4096,2,AB,B,update,5,556226,1
4096,2,AB,B,update,6,753883,1
4096,2,AB,B,update,7,1696340,1
4096,2,AB,B,watch_init,0,591079,1
4096,3,BA,B,delete,0,519271,0
4096,3,BA,B,delete,1,479942,0
4096,3,BA,B,delete,2,615626,1
4096,3,BA,B,delete,3,465269,1
4096,3,BA,B,delete,4,951906,1
4096,3,BA,B,delete,5,405479,1
4096,3,BA,B,delete,6,369776,1
4096,3,BA,B,delete,7,443427,1
4096,3,BA,B,delta,33,31107,0
4096,3,BA,B,delta,34,35994,0
4096,3,BA,B,delta,35,30145,0
4096,3,BA,B,delta,36,29003,0
4096,3,BA,B,delta,37,27281,0
4096,3,BA,B,delta,38,25268,0
4096,3,BA,B,delta,39,29174,0
4096,3,BA,B,delta,40,16175,0
4096,3,BA,B,delta,41,30075,0
4096,3,BA,B,delta,42,28183,0
4096,3,BA,B,delta,43,27712,0
4096,3,BA,B,delta,44,29174,0
4096,3,BA,B,delta,45,25839,1
4096,3,BA,B,delta,46,13951,1
4096,3,BA,B,delta,47,30205,1
4096,3,BA,B,delta,48,25689,1
4096,3,BA,B,delta,49,21983,1
4096,3,BA,B,delta,50,21442,1
4096,3,BA,B,delta,51,23045,1
4096,3,BA,B,delta,52,13110,1
4096,3,BA,B,delta,53,24096,1
4096,3,BA,B,delta,54,22473,1
4096,3,BA,B,delta,55,21913,1
4096,3,BA,B,delta,56,19809,1
4096,3,BA,B,delta,57,22244,1
4096,3,BA,B,delta,58,13640,1
4096,3,BA,B,delta,59,21162,1
4096,3,BA,B,delta,60,27081,1
4096,3,BA,B,delta,61,25438,1
4096,3,BA,B,delta,62,23054,1
4096,3,BA,B,delta,63,25869,1
4096,3,BA,B,delta,64,18148,1
4096,3,BA,B,delta,65,27041,1
4096,3,BA,B,delta,66,23235,1
4096,3,BA,B,delta,67,23926,1
4096,3,BA,B,delta,68,19780,1
4096,3,BA,B,delta,69,25849,1
4096,3,BA,B,delta,70,13210,1
4096,3,BA,B,delta,71,25729,1
4096,3,BA,B,delta,72,21823,1
4096,3,BA,B,delta,73,22333,1
4096,3,BA,B,delta,74,22223,1
4096,3,BA,B,delta,75,24416,1
4096,3,BA,B,delta,76,13971,1
4096,3,BA,B,delta,77,54572,1
4096,3,BA,B,delta,78,21132,1
4096,3,BA,B,delta,79,27792,1
4096,3,BA,B,delta,80,21552,1
4096,3,BA,B,filter,0,519471,0
4096,3,BA,B,filter,1,209936,0
4096,3,BA,B,filter,2,138108,1
4096,3,BA,B,filter,3,138278,1
4096,3,BA,B,filter,4,138969,1
4096,3,BA,B,filter,5,138108,1
4096,3,BA,B,filter,6,140401,1
4096,3,BA,B,filter,7,135944,1
4096,3,BA,B,history,0,818630,1
4096,3,BA,B,history_point,0,12849,1
4096,3,BA,B,insert,0,578299,0
4096,3,BA,B,insert,1,604669,0
4096,3,BA,B,insert,2,683308,1
4096,3,BA,B,insert,3,528034,1
4096,3,BA,B,insert,4,604108,1
4096,3,BA,B,insert,5,623667,1
4096,3,BA,B,insert,6,632521,1
4096,3,BA,B,insert,7,585059,1
4096,3,BA,B,inverse,0,496477,0
4096,3,BA,B,inverse,1,616017,0
4096,3,BA,B,inverse,2,594313,1
4096,3,BA,B,inverse,3,526442,1
4096,3,BA,B,inverse,4,590338,1
4096,3,BA,B,inverse,5,450538,1
4096,3,BA,B,inverse,6,446040,1
4096,3,BA,B,inverse,7,951200,1
4096,3,BA,B,mixed,0,535445,0
4096,3,BA,B,mixed,1,556396,0
4096,3,BA,B,mixed,2,619056,1
4096,3,BA,B,mixed,3,518630,1
4096,3,BA,B,mixed,4,428635,1
4096,3,BA,B,mixed,5,624098,1
4096,3,BA,B,mixed,6,583948,1
4096,3,BA,B,mixed,7,407192,1
4096,3,BA,B,point,0,10396,0
4096,3,BA,B,point,1,6470,0
4096,3,BA,B,point,2,6440,1
4096,3,BA,B,point,3,4857,1
4096,3,BA,B,point,4,4647,1
4096,3,BA,B,point,5,5629,1
4096,3,BA,B,point,6,30546,1
4096,3,BA,B,point,7,4978,1
4096,3,BA,B,redo,0,526923,0
4096,3,BA,B,redo,1,494293,0
4096,3,BA,B,redo,2,486973,1
4096,3,BA,B,redo,3,371498,1
4096,3,BA,B,redo,4,468144,1
4096,3,BA,B,redo,5,367532,1
4096,3,BA,B,redo,6,458189,1
4096,3,BA,B,redo,7,394944,1
4096,3,BA,B,reopen,0,1339073,1
4096,3,BA,B,retry,0,19399,0
4096,3,BA,B,retry,1,16605,0
4096,3,BA,B,retry,2,14862,1
4096,3,BA,B,retry,3,14222,1
4096,3,BA,B,retry,4,15333,1
4096,3,BA,B,retry,5,39219,1
4096,3,BA,B,retry,6,15203,1
4096,3,BA,B,retry,7,18007,1
4096,3,BA,B,seed,0,45555595,1
4096,3,BA,B,top,0,341483,0
4096,3,BA,B,top,1,326721,0
4096,3,BA,B,top,2,345710,1
4096,3,BA,B,top,3,324949,1
4096,3,BA,B,top,4,356176,1
4096,3,BA,B,top,5,338408,1
4096,3,BA,B,top,6,466180,1
4096,3,BA,B,top,7,389856,1
4096,3,BA,B,update,0,486761,0
4096,3,BA,B,update,1,406971,0
4096,3,BA,B,update,2,408955,1
4096,3,BA,B,update,3,391859,1
4096,3,BA,B,update,4,564258,1
4096,3,BA,B,update,5,392451,1
4096,3,BA,B,update,6,471519,1
4096,3,BA,B,update,7,549496,1
4096,3,BA,B,watch_init,0,466731,1
4096,3,BA,A,delete,0,839592,0
4096,3,BA,A,delete,1,702436,0
4096,3,BA,A,delete,2,771469,1
4096,3,BA,A,delete,3,643838,1
4096,3,BA,A,delete,4,738811,1
4096,3,BA,A,delete,5,1048917,1
4096,3,BA,A,delete,6,667914,1
4096,3,BA,A,delete,7,865271,1
4096,3,BA,A,delta,33,52990,0
4096,3,BA,A,delta,34,28503,0
4096,3,BA,A,delta,35,40031,0
4096,3,BA,A,delta,36,30125,0
4096,3,BA,A,delta,37,29365,0
4096,3,BA,A,delta,38,29895,0
4096,3,BA,A,delta,39,26069,0
4096,3,BA,A,delta,40,83115,0
4096,3,BA,A,delta,41,59569,0
4096,3,BA,A,delta,42,24798,0
4096,3,BA,A,delta,43,28533,0
4096,3,BA,A,delta,44,29364,0
4096,3,BA,A,delta,45,29194,1
4096,3,BA,A,delta,46,28453,1
4096,3,BA,A,delta,47,39740,1
4096,3,BA,A,delta,48,29615,1
4096,3,BA,A,delta,49,28964,1
4096,3,BA,A,delta,50,25969,1
4096,3,BA,A,delta,51,29304,1
4096,3,BA,A,delta,52,23776,1
4096,3,BA,A,delta,53,34102,1
4096,3,BA,A,delta,54,24486,1
4096,3,BA,A,delta,55,30426,1
4096,3,BA,A,delta,56,25468,1
4096,3,BA,A,delta,57,24216,1
4096,3,BA,A,delta,58,28102,1
4096,3,BA,A,delta,59,37126,1
4096,3,BA,A,delta,60,27881,1
4096,3,BA,A,delta,61,27602,1
4096,3,BA,A,delta,62,29845,1
4096,3,BA,A,delta,63,27081,1
4096,3,BA,A,delta,64,23655,1
4096,3,BA,A,delta,65,37737,1
4096,3,BA,A,delta,66,28393,1
4096,3,BA,A,delta,67,28583,1
4096,3,BA,A,delta,68,29134,1
4096,3,BA,A,delta,69,30016,1
4096,3,BA,A,delta,70,26830,1
4096,3,BA,A,delta,71,36294,1
4096,3,BA,A,delta,72,27161,1
4096,3,BA,A,delta,73,28042,1
4096,3,BA,A,delta,74,27352,1
4096,3,BA,A,delta,75,26400,1
4096,3,BA,A,delta,76,23866,1
4096,3,BA,A,delta,77,32659,1
4096,3,BA,A,delta,78,24407,1
4096,3,BA,A,delta,79,24317,1
4096,3,BA,A,delta,80,24487,1
4096,3,BA,A,filter,0,413792,0
4096,3,BA,A,filter,1,360201,0
4096,3,BA,A,filter,2,520002,1
4096,3,BA,A,filter,3,386982,1
4096,3,BA,A,filter,4,478730,1
4096,3,BA,A,filter,5,380873,1
4096,3,BA,A,filter,6,564469,1
4096,3,BA,A,filter,7,599140,1
4096,3,BA,A,history,0,821935,1
4096,3,BA,A,history_point,0,264027,1
4096,3,BA,A,insert,0,896137,0
4096,3,BA,A,insert,1,789988,0
4096,3,BA,A,insert,2,853503,1
4096,3,BA,A,insert,3,1025652,1
4096,3,BA,A,insert,4,834114,1
4096,3,BA,A,insert,5,878320,1
4096,3,BA,A,insert,6,927604,1
4096,3,BA,A,insert,7,866844,1
4096,3,BA,A,inverse,0,912893,0
4096,3,BA,A,inverse,1,727835,0
4096,3,BA,A,inverse,2,1148627,1
4096,3,BA,A,inverse,3,811050,1
4096,3,BA,A,inverse,4,825180,1
4096,3,BA,A,inverse,5,732541,1
4096,3,BA,A,inverse,6,907464,1
4096,3,BA,A,inverse,7,868586,1
4096,3,BA,A,mixed,0,1088336,0
4096,3,BA,A,mixed,1,750729,0
4096,3,BA,A,mixed,2,1292653,1
4096,3,BA,A,mixed,3,800624,1
4096,3,BA,A,mixed,4,775957,1
4096,3,BA,A,mixed,5,1137090,1
4096,3,BA,A,mixed,6,900764,1
4096,3,BA,A,mixed,7,962787,1
4096,3,BA,A,point,0,29704,0
4096,3,BA,A,point,1,29684,0
4096,3,BA,A,point,2,28533,1
4096,3,BA,A,point,3,25017,1
4096,3,BA,A,point,4,25458,1
4096,3,BA,A,point,5,23405,1
4096,3,BA,A,point,6,28723,1
4096,3,BA,A,point,7,27902,1
4096,3,BA,A,redo,0,783327,0
4096,3,BA,A,redo,1,879502,0
4096,3,BA,A,redo,2,763468,1
4096,3,BA,A,redo,3,721074,1
4096,3,BA,A,redo,4,789427,1
4096,3,BA,A,redo,5,845491,1
4096,3,BA,A,redo,6,864319,1
4096,3,BA,A,redo,7,990009,1
4096,3,BA,A,reopen,0,32446584,1
4096,3,BA,A,retry,0,30025,0
4096,3,BA,A,retry,1,25819,0
4096,3,BA,A,retry,2,28032,1
4096,3,BA,A,retry,3,25999,1
4096,3,BA,A,retry,4,27852,1
4096,3,BA,A,retry,5,26681,1
4096,3,BA,A,retry,6,27271,1
4096,3,BA,A,retry,7,26500,1
4096,3,BA,A,seed,0,87987933,1
4096,3,BA,A,top,0,413622,0
4096,3,BA,A,top,1,356596,0
4096,3,BA,A,top,2,364648,1
4096,3,BA,A,top,3,326821,1
4096,3,BA,A,top,4,300432,1
4096,3,BA,A,top,5,295414,1
4096,3,BA,A,top,6,309666,1
4096,3,BA,A,top,7,300582,1
4096,3,BA,A,update,0,820254,0
4096,3,BA,A,update,1,615325,0
4096,3,BA,A,update,2,736728,1
4096,3,BA,A,update,3,840043,1
4096,3,BA,A,update,4,793863,1
4096,3,BA,A,update,5,844129,1
4096,3,BA,A,update,6,681215,1
4096,3,BA,A,update,7,871480,1
4096,3,BA,A,watch_init,0,2293839,1

```
### identical raw gamma n4096-p2-sqlite.log, SHA256 1b2a1477bcae0b24c561c0448bda6f947d45f2c92f0082d2c9052ffaaccce74a
```csv
SAMPLE,seed,-1,53544396
SAMPLE,join,0,4541068
SAMPLE,anti,0,1746185
SAMPLE,mixed,0,1274196
SAMPLE,join,1,3596237
SAMPLE,anti,1,1835380
SAMPLE,mixed,1,1018502
SAMPLE,join,2,3291979
SAMPLE,anti,2,1760667
SAMPLE,mixed,2,1025432
SAMPLE,join,3,4976643
SAMPLE,anti,3,1959105
SAMPLE,mixed,3,1928500
SAMPLE,join,4,5040278
SAMPLE,anti,4,1747297
SAMPLE,mixed,4,1094736
SAMPLE,join,5,3685912
SAMPLE,anti,5,1563301
SAMPLE,mixed,5,986763
SAMPLE,join,6,3886093
SAMPLE,anti,6,1796120
SAMPLE,mixed,6,1051651
SAMPLE,join,7,3495666
SAMPLE,anti,7,1624732
SAMPLE,mixed,7,807664
SAMPLE,reopen,-1,23031929
SAMPLE,left,-1,612120
SAMPLE,right,-1,221883
SAMPLE,final_join,-1,3676047
SAMPLE,final_anti,-1,1581367
SAMPLE,history_admit,-1,107742
SAMPLE,history_left,-1,634254
SAMPLE,history_right,-1,360121
SAMPLE,history_join,-1,3971171
SAMPLE,history_anti,-1,2078715
SAMPLE,receipts,-1,35794
```
### identical raw gamma n4096-p1-sqlite.log, SHA256 c84171225617ea7eab50aade12b26febada773922f4cb4b9caaa93c4de8dca7b
```csv
SAMPLE,seed,-1,49025613
SAMPLE,join,0,3763669
SAMPLE,anti,0,1604913
SAMPLE,mixed,0,818490
SAMPLE,join,1,3397949
SAMPLE,anti,1,1566926
SAMPLE,mixed,1,762486
SAMPLE,join,2,3325880
SAMPLE,anti,2,1586285
SAMPLE,mixed,2,847945
SAMPLE,join,3,3365430
SAMPLE,anti,3,1547777
SAMPLE,mixed,3,835647
SAMPLE,join,4,3286301
SAMPLE,anti,4,1684623
SAMPLE,mixed,4,863629
SAMPLE,join,5,3439962
SAMPLE,anti,5,1698735
SAMPLE,mixed,5,928976
SAMPLE,join,6,3314113
SAMPLE,anti,6,1898104
SAMPLE,mixed,6,1089939
SAMPLE,join,7,3611710
SAMPLE,anti,7,1756762
SAMPLE,mixed,7,1186905
SAMPLE,reopen,-1,22526600
SAMPLE,left,-1,725301
SAMPLE,right,-1,246040
SAMPLE,final_join,-1,3585851
SAMPLE,final_anti,-1,1707267
SAMPLE,history_admit,-1,129295
SAMPLE,history_left,-1,692892
SAMPLE,history_right,-1,306801
SAMPLE,history_join,-1,3458129
SAMPLE,history_anti,-1,1673316
SAMPLE,receipts,-1,34952
```
### identical raw gamma n4096-p0-cfmd.log, SHA256 d48ed444ecd693c519e096f1106788662eced0ec8f69495c8f9a2c3016e74d32
```csv
SAMPLE,seed,-1,48592231
SAMPLE,join,0,3914255
SAMPLE,anti,0,1713506
SAMPLE,mixed,0,1069628
SAMPLE,join,1,3330547
SAMPLE,anti,1,1633897
SAMPLE,mixed,1,859152
SAMPLE,join,2,3370768
SAMPLE,anti,2,1915260
SAMPLE,mixed,2,876298
SAMPLE,join,3,3730629
SAMPLE,anti,3,1734138
SAMPLE,mixed,3,1060835
SAMPLE,join,4,3893534
SAMPLE,anti,4,1562119
SAMPLE,mixed,4,908536
SAMPLE,join,5,3386602
SAMPLE,anti,5,1807768
SAMPLE,mixed,5,895416
SAMPLE,join,6,3337619
SAMPLE,anti,6,1547587
SAMPLE,mixed,6,958752
SAMPLE,join,7,3660985
SAMPLE,anti,7,1541207
SAMPLE,mixed,7,800123
SAMPLE,reopen,-1,22726490
SAMPLE,left,-1,668845
SAMPLE,right,-1,228333
SAMPLE,final_join,-1,3566662
SAMPLE,final_anti,-1,1649691
SAMPLE,history_admit,-1,133630
SAMPLE,history_left,-1,647223
SAMPLE,history_right,-1,293081
SAMPLE,history_join,-1,3358239
SAMPLE,history_anti,-1,1692465
SAMPLE,receipts,-1,27691
```
### identical raw gamma n4096-p2-cfmd.log, SHA256 e54cab6f6a453cd629f1f7a67f4f0ab10fcba001e334c4cbf75d506064ba3224
```csv
SAMPLE,seed,-1,51313282
SAMPLE,join,0,4129089
SAMPLE,anti,0,1723561
SAMPLE,mixed,0,1138041
SAMPLE,join,1,3387162
SAMPLE,anti,1,1557902
SAMPLE,mixed,1,995948
SAMPLE,join,2,3409917
SAMPLE,anti,2,1847438
SAMPLE,mixed,2,908916
SAMPLE,join,3,3508405
SAMPLE,anti,3,1838714
SAMPLE,mixed,3,1219243
SAMPLE,join,4,3981075
SAMPLE,anti,4,2711056
SAMPLE,mixed,4,1190039
SAMPLE,join,5,4386936
SAMPLE,anti,5,1800387
SAMPLE,mixed,5,2251345
SAMPLE,join,6,4312013
SAMPLE,anti,6,1726666
SAMPLE,mixed,6,1297911
SAMPLE,join,7,3965772
SAMPLE,anti,7,1699625
SAMPLE,mixed,7,1128106
SAMPLE,reopen,-1,24981160
SAMPLE,left,-1,673372
SAMPLE,right,-1,226751
SAMPLE,final_join,-1,3715426
SAMPLE,final_anti,-1,1620236
SAMPLE,history_admit,-1,156666
SAMPLE,history_left,-1,657638
SAMPLE,history_right,-1,324227
SAMPLE,history_join,-1,3622036
SAMPLE,history_anti,-1,1741919
SAMPLE,receipts,-1,29675
```
### identical raw gamma n4096-p3-sqlite.log, SHA256 c13b80051dfde53e6f78bba113fd5497deb93d42d1f69d6d1ed77ace2716ae6b
```csv
SAMPLE,seed,-1,48181493
SAMPLE,join,0,3836087
SAMPLE,anti,0,1643201
SAMPLE,mixed,0,1005522
SAMPLE,join,1,3483267
SAMPLE,anti,1,1687377
SAMPLE,mixed,1,844520
SAMPLE,join,2,3815146
SAMPLE,anti,2,1930152
SAMPLE,mixed,2,851810
SAMPLE,join,3,4224522
SAMPLE,anti,3,1730531
SAMPLE,mixed,3,1037610
SAMPLE,join,4,3810069
SAMPLE,anti,4,1736241
SAMPLE,mixed,4,930699
SAMPLE,join,5,3387954
SAMPLE,anti,5,1552233
SAMPLE,mixed,5,927875
SAMPLE,join,6,3318499
SAMPLE,anti,6,1628209
SAMPLE,mixed,6,776878
SAMPLE,join,7,3503158
SAMPLE,anti,7,1543320
SAMPLE,mixed,7,835686
SAMPLE,reopen,-1,22290164
SAMPLE,left,-1,621644
SAMPLE,right,-1,221923
SAMPLE,final_join,-1,3684680
SAMPLE,final_anti,-1,1717672
SAMPLE,history_admit,-1,110807
SAMPLE,history_left,-1,677449
SAMPLE,history_right,-1,232830
SAMPLE,history_join,-1,3705932
SAMPLE,history_anti,-1,1776241
SAMPLE,receipts,-1,29915
```
### identical raw gamma n4096-p0-sqlite.log, SHA256 6ac7438014871252c1b83b23a17a9ee0fe5e1ad495edbdcee3bf8b83c9796bff
```csv
SAMPLE,seed,-1,53299308
SAMPLE,join,0,3970109
SAMPLE,anti,0,1806426
SAMPLE,mixed,0,1265162
SAMPLE,join,1,3580033
SAMPLE,anti,1,1914779
SAMPLE,mixed,1,980374
SAMPLE,join,2,3534905
SAMPLE,anti,2,1709400
SAMPLE,mixed,2,911741
SAMPLE,join,3,3347443
SAMPLE,anti,3,1815950
SAMPLE,mixed,3,921646
SAMPLE,join,4,3590238
SAMPLE,anti,4,1776491
SAMPLE,mixed,4,857129
SAMPLE,join,5,3522837
SAMPLE,anti,5,1569410
SAMPLE,mixed,5,1006023
SAMPLE,join,6,3744450
SAMPLE,anti,6,1867518
SAMPLE,mixed,6,1403771
SAMPLE,join,7,3698151
SAMPLE,anti,7,1639435
SAMPLE,mixed,7,1016929
SAMPLE,reopen,-1,22641442
SAMPLE,left,-1,609356
SAMPLE,right,-1,221393
SAMPLE,final_join,-1,3543688
SAMPLE,final_anti,-1,1816821
SAMPLE,history_admit,-1,169254
SAMPLE,history_left,-1,785291
SAMPLE,history_right,-1,263076
SAMPLE,history_join,-1,3658721
SAMPLE,history_anti,-1,1794869
SAMPLE,receipts,-1,37917
```
### identical raw gamma n4096-p3-cfmd.log, SHA256 146865d7ed8550a91186dc631f8bdb1d86f750f283600de88abb1230fcc11269
```csv
SAMPLE,seed,-1,48344357
SAMPLE,join,0,4461288
SAMPLE,anti,0,1609229
SAMPLE,mixed,0,959552
SAMPLE,join,1,4296200
SAMPLE,anti,1,1618774
SAMPLE,mixed,1,937189
SAMPLE,join,2,3746513
SAMPLE,anti,2,1543200
SAMPLE,mixed,2,841335
SAMPLE,join,3,3996930
SAMPLE,anti,3,1572704
SAMPLE,mixed,3,910519
SAMPLE,join,4,3615426
SAMPLE,anti,4,1550030
SAMPLE,mixed,4,755826
SAMPLE,join,5,3402686
SAMPLE,anti,5,1563691
SAMPLE,mixed,5,906193
SAMPLE,join,6,3322025
SAMPLE,anti,6,1555418
SAMPLE,mixed,6,811310
SAMPLE,join,7,3442396
SAMPLE,anti,7,1519655
SAMPLE,mixed,7,988637
SAMPLE,reopen,-1,22365207
SAMPLE,left,-1,642046
SAMPLE,right,-1,265610
SAMPLE,final_join,-1,3514314
SAMPLE,final_anti,-1,1581548
SAMPLE,history_admit,-1,119519
SAMPLE,history_left,-1,643848
SAMPLE,history_right,-1,271458
SAMPLE,history_join,-1,3865151
SAMPLE,history_anti,-1,1673396
SAMPLE,receipts,-1,132098
```
### identical raw gamma n4096-p1-cfmd.log, SHA256 9890d99e46179910f878bbcdba7d25fc17b1b0a8b6bcf92f7eb355597c2c3272
```csv
SAMPLE,seed,-1,45981735
SAMPLE,join,0,3861626
SAMPLE,anti,0,1668358
SAMPLE,mixed,0,1014405
SAMPLE,join,1,3858661
SAMPLE,anti,1,1736541
SAMPLE,mixed,1,800154
SAMPLE,join,2,3593794
SAMPLE,anti,2,1555219
SAMPLE,mixed,2,816958
SAMPLE,join,3,3330658
SAMPLE,anti,3,1570071
SAMPLE,mixed,3,832702
SAMPLE,join,4,3273411
SAMPLE,anti,4,1607567
SAMPLE,mixed,4,744039
SAMPLE,join,5,3281383
SAMPLE,anti,5,1541068
SAMPLE,mixed,5,733012
SAMPLE,join,6,3283427
SAMPLE,anti,6,1544723
SAMPLE,mixed,6,816418
SAMPLE,join,7,3383758
SAMPLE,anti,7,1933437
SAMPLE,mixed,7,1033444
SAMPLE,reopen,-1,21560817
SAMPLE,left,-1,601645
SAMPLE,right,-1,223526
SAMPLE,final_join,-1,3352771
SAMPLE,final_anti,-1,1578213
SAMPLE,history_admit,-1,97967
SAMPLE,history_left,-1,724399
SAMPLE,history_right,-1,335014
SAMPLE,history_join,-1,3491469
SAMPLE,history_anti,-1,1643581
SAMPLE,receipts,-1,32690
```
### identical raw scalar, SHA256 64387cfbe8f6832be182d3c0414e1538f3d30efa76785503957514d78b906c76
```csv
n,pair,order,engine,op,cycle,ns,included
4096,0,AB,A,delete,0,687284,0
4096,0,AB,A,delete,1,667554,0
4096,0,AB,A,delete,2,700634,1
4096,0,AB,A,delete,3,790769,1
4096,0,AB,A,delete,4,699922,1
4096,0,AB,A,delete,5,713182,1
4096,0,AB,A,delete,6,611790,1
4096,0,AB,A,delete,7,593372,1
4096,0,AB,A,delta,33,46921,0
4096,0,AB,A,delta,34,25638,0
4096,0,AB,A,delta,35,33751,0
4096,0,AB,A,delta,36,28633,0
4096,0,AB,A,delta,37,30837,0
4096,0,AB,A,delta,38,28613,0
4096,0,AB,A,delta,39,28973,0
4096,0,AB,A,delta,40,27381,0
4096,0,AB,A,delta,41,36185,0
4096,0,AB,A,delta,42,28663,0
4096,0,AB,A,delta,43,29595,0
4096,0,AB,A,delta,44,29574,0
4096,0,AB,A,delta,45,25339,1
4096,0,AB,A,delta,46,23966,1
4096,0,AB,A,delta,47,33089,1
4096,0,AB,A,delta,48,23956,1
4096,0,AB,A,delta,49,27791,1
4096,0,AB,A,delta,50,27862,1
4096,0,AB,A,delta,51,28262,1
4096,0,AB,A,delta,52,25929,1
4096,0,AB,A,delta,53,33711,1
4096,0,AB,A,delta,54,25298,1
4096,0,AB,A,delta,55,25919,1
4096,0,AB,A,delta,56,26880,1
4096,0,AB,A,delta,57,24697,1
4096,0,AB,A,delta,58,24206,1
4096,0,AB,A,delta,59,32559,1
4096,0,AB,A,delta,60,24417,1
4096,0,AB,A,delta,61,24347,1
4096,0,AB,A,delta,62,23886,1
4096,0,AB,A,delta,63,24997,1
4096,0,AB,A,delta,64,22994,1
4096,0,AB,A,delta,65,31478,1
4096,0,AB,A,delta,66,23736,1
4096,0,AB,A,delta,67,23696,1
4096,0,AB,A,delta,68,24437,1
4096,0,AB,A,delta,69,25248,1
4096,0,AB,A,delta,70,23726,1
4096,0,AB,A,delta,71,32079,1
4096,0,AB,A,delta,72,24186,1
4096,0,AB,A,delta,73,47662,1
4096,0,AB,A,delta,74,25418,1
4096,0,AB,A,delta,75,26620,1
4096,0,AB,A,delta,76,24347,1
4096,0,AB,A,delta,77,31377,1
4096,0,AB,A,delta,78,24116,1
4096,0,AB,A,delta,79,24577,1
4096,0,AB,A,delta,80,24527,1
4096,0,AB,A,filter,0,363977,0
4096,0,AB,A,filter,1,344839,0
4096,0,AB,A,filter,2,382395,1
4096,0,AB,A,filter,3,399981,1
4096,0,AB,A,filter,4,345439,1
4096,0,AB,A,filter,5,338969,1
4096,0,AB,A,filter,6,352650,1
4096,0,AB,A,filter,7,378779,1
4096,0,AB,A,history,0,823168,1
4096,0,AB,A,history_point,0,265570,1
4096,0,AB,A,insert,0,803928,0
4096,0,AB,A,insert,1,1161817,0
4096,0,AB,A,insert,2,865932,1
4096,0,AB,A,insert,3,1107475,1
4096,0,AB,A,insert,4,688515,1
4096,0,AB,A,insert,5,805081,1
4096,0,AB,A,insert,6,776588,1
4096,0,AB,A,insert,7,809167,1
4096,0,AB,A,inverse,0,894324,0
4096,0,AB,A,inverse,1,790549,0
4096,0,AB,A,inverse,2,729727,1
4096,0,AB,A,inverse,3,770138,1
4096,0,AB,A,inverse,4,711911,1
4096,0,AB,A,inverse,5,748856,1
4096,0,AB,A,inverse,6,1513241,1
4096,0,AB,A,inverse,7,733683,1
4096,0,AB,A,mixed,0,863579,0
4096,0,AB,A,mixed,1,843238,0
4096,0,AB,A,mixed,2,830739,1
4096,0,AB,A,mixed,3,823738,1
4096,0,AB,A,mixed,4,767163,1
4096,0,AB,A,mixed,5,872382,1
4096,0,AB,A,mixed,6,847414,1
4096,0,AB,A,mixed,7,699221,1
4096,0,AB,A,point,0,27121,0
4096,0,AB,A,point,1,24957,0
4096,0,AB,A,point,2,29965,1
4096,0,AB,A,point,3,27522,1
4096,0,AB,A,point,4,25739,1
4096,0,AB,A,point,5,24326,1
4096,0,AB,A,point,6,25338,1
4096,0,AB,A,point,7,27101,1
4096,0,AB,A,redo,0,680273,0
4096,0,AB,A,redo,1,867865,0
4096,0,AB,A,redo,2,749496,1
4096,0,AB,A,redo,3,761576,1
4096,0,AB,A,redo,4,613793,1
4096,0,AB,A,redo,5,795817,1
4096,0,AB,A,redo,6,792741,1
4096,0,AB,A,redo,7,673933,1
4096,0,AB,A,reopen,0,29414967,1
4096,0,AB,A,retry,0,29835,0
4096,0,AB,A,retry,1,29154,0
4096,0,AB,A,retry,2,24978,1
4096,0,AB,A,retry,3,54331,1
4096,0,AB,A,retry,4,25258,1
4096,0,AB,A,retry,5,24116,1
4096,0,AB,A,retry,6,25358,1
4096,0,AB,A,retry,7,25458,1
4096,0,AB,A,seed,0,81975249,1
4096,0,AB,A,top,0,299490,0
4096,0,AB,A,top,1,325580,0
4096,0,AB,A,top,2,335945,1
4096,0,AB,A,top,3,301664,1
4096,0,AB,A,top,4,300382,1
4096,0,AB,A,top,5,296646,1
4096,0,AB,A,top,6,309396,1
4096,0,AB,A,top,7,299250,1
4096,0,AB,A,update,0,841546,0
4096,0,AB,A,update,1,749016,0
4096,0,AB,A,update,2,806713,1
4096,0,AB,A,update,3,1043209,1
4096,0,AB,A,update,4,659952,1
4096,0,AB,A,update,5,574213,1
4096,0,AB,A,update,6,754845,1
4096,0,AB,A,update,7,684750,1
4096,0,AB,A,watch_init,0,2233058,1
4096,0,AB,B,delete,0,844399,0
4096,0,AB,B,delete,1,826433,0
4096,0,AB,B,delete,2,704970,1
4096,0,AB,B,delete,3,731801,1
4096,0,AB,B,delete,4,663377,1
4096,0,AB,B,delete,5,640824,1
4096,0,AB,B,delete,6,735916,1
4096,0,AB,B,delete,7,851561,1
4096,0,AB,B,delta,33,67952,0
4096,0,AB,B,delta,34,29534,0
4096,0,AB,B,delta,35,41312,0
4096,0,AB,B,delta,36,31798,0
4096,0,AB,B,delta,37,32009,0
4096,0,AB,B,delta,38,32569,0
4096,0,AB,B,delta,39,54783,0
4096,0,AB,B,delta,40,51637,0
4096,0,AB,B,delta,41,41222,0
4096,0,AB,B,delta,42,30255,0
4096,0,AB,B,delta,43,30846,0
4096,0,AB,B,delta,44,30856,0
4096,0,AB,B,delta,45,28213,1
4096,0,AB,B,delta,46,24637,1
4096,0,AB,B,delta,47,33931,1
4096,0,AB,B,delta,48,24417,1
4096,0,AB,B,delta,49,24136,1
4096,0,AB,B,delta,50,25438,1
4096,0,AB,B,delta,51,30075,1
4096,0,AB,B,delta,52,28162,1
4096,0,AB,B,delta,53,37736,1
4096,0,AB,B,delta,54,27972,1
4096,0,AB,B,delta,55,27972,1
4096,0,AB,B,delta,56,30505,1
4096,0,AB,B,delta,57,27161,1
4096,0,AB,B,delta,58,24086,1
4096,0,AB,B,delta,59,36945,1
4096,0,AB,B,delta,60,27802,1
4096,0,AB,B,delta,61,27742,1
4096,0,AB,B,delta,62,28733,1
4096,0,AB,B,delta,63,26971,1
4096,0,AB,B,delta,64,27781,1
4096,0,AB,B,delta,65,35374,1
4096,0,AB,B,delta,66,26810,1
4096,0,AB,B,delta,67,27992,1
4096,0,AB,B,delta,68,28473,1
4096,0,AB,B,delta,69,29354,1
4096,0,AB,B,delta,70,26891,1
4096,0,AB,B,delta,71,36846,1
4096,0,AB,B,delta,72,27161,1
4096,0,AB,B,delta,73,27131,1
4096,0,AB,B,delta,74,28313,1
4096,0,AB,B,delta,75,30265,1
4096,0,AB,B,delta,76,23795,1
4096,0,AB,B,delta,77,80612,1
4096,0,AB,B,delta,78,27831,1
4096,0,AB,B,delta,79,27672,1
4096,0,AB,B,delta,80,27732,1
4096,0,AB,B,filter,0,410106,0
4096,0,AB,B,filter,1,479962,0
4096,0,AB,B,filter,2,376026,1
4096,0,AB,B,filter,3,399881,1
4096,0,AB,B,filter,4,360032,1
4096,0,AB,B,filter,5,398469,1
4096,0,AB,B,filter,6,398590,1
4096,0,AB,B,filter,7,371599,1
4096,0,AB,B,history,0,765080,1
4096,0,AB,B,history_point,0,297848,1
4096,0,AB,B,insert,0,1912115,0
4096,0,AB,B,insert,1,860834,0
4096,0,AB,B,insert,2,870098,1
4096,0,AB,B,insert,3,807915,1
4096,0,AB,B,insert,4,761845,1
4096,0,AB,B,insert,5,735997,1
4096,0,AB,B,insert,6,684739,1
4096,0,AB,B,insert,7,912092,1
4096,0,AB,B,inverse,0,1085192,0
4096,0,AB,B,inverse,1,1189659,0
4096,0,AB,B,inverse,2,615726,1
4096,0,AB,B,inverse,3,735476,1
4096,0,AB,B,inverse,4,841175,1
4096,0,AB,B,inverse,5,743278,1
4096,0,AB,B,inverse,6,676888,1
4096,0,AB,B,inverse,7,822006,1
4096,0,AB,B,mixed,0,974946,0
4096,0,AB,B,mixed,1,985492,0
4096,0,AB,B,mixed,2,1081626,1
4096,0,AB,B,mixed,3,759312,1
4096,0,AB,B,mixed,4,942628,1
4096,0,AB,B,mixed,5,796788,1
4096,0,AB,B,mixed,6,828226,1
4096,0,AB,B,mixed,7,829146,1
4096,0,AB,B,point,0,46860,0
4096,0,AB,B,point,1,39209,0
4096,0,AB,B,point,2,33901,1
4096,0,AB,B,point,3,24277,1
4096,0,AB,B,point,4,25829,1
4096,0,AB,B,point,5,27902,1
4096,0,AB,B,point,6,26450,1
4096,0,AB,B,point,7,29534,1
4096,0,AB,B,redo,0,883708,0
4096,0,AB,B,redo,1,911791,0
4096,0,AB,B,redo,2,704479,1
4096,0,AB,B,redo,3,717910,1
4096,0,AB,B,redo,4,789617,1
4096,0,AB,B,redo,5,797009,1
4096,0,AB,B,redo,6,759752,1
4096,0,AB,B,redo,7,855255,1
4096,0,AB,B,reopen,0,33156122,1
4096,0,AB,B,retry,0,29654,0
4096,0,AB,B,retry,1,30015,0
4096,0,AB,B,retry,2,25228,1
4096,0,AB,B,retry,3,27932,1
4096,0,AB,B,retry,4,28412,1
4096,0,AB,B,retry,5,27121,1
4096,0,AB,B,retry,6,26861,1
4096,0,AB,B,retry,7,48783,1
4096,0,AB,B,seed,0,82187633,1
4096,0,AB,B,top,0,302355,0
4096,0,AB,B,top,1,360232,0
4096,0,AB,B,top,2,343396,1
4096,0,AB,B,top,3,317807,1
4096,0,AB,B,top,4,300071,1
4096,0,AB,B,top,5,295665,1
4096,0,AB,B,top,6,323216,1
4096,0,AB,B,top,7,332470,1
4096,0,AB,B,update,0,1048666,0
4096,0,AB,B,update,1,857229,0
4096,0,AB,B,update,2,690318,1
4096,0,AB,B,update,3,771601,1
4096,0,AB,B,update,4,690428,1
4096,0,AB,B,update,5,716146,1
4096,0,AB,B,update,6,712681,1
4096,0,AB,B,update,7,742546,1
4096,0,AB,B,watch_init,0,3359271,1
4096,1,BA,B,delete,0,770659,0
4096,1,BA,B,delete,1,788406,0
4096,1,BA,B,delete,2,720934,1
4096,1,BA,B,delete,3,906152,1
4096,1,BA,B,delete,4,700022,1
4096,1,BA,B,delete,5,762497,1
4096,1,BA,B,delete,6,694194,1
4096,1,BA,B,delete,7,1002788,1
4096,1,BA,B,delta,33,48994,0
4096,1,BA,B,delta,34,27521,0
4096,1,BA,B,delta,35,38107,0
4096,1,BA,B,delta,36,28913,0
4096,1,BA,B,delta,37,53230,0
4096,1,BA,B,delta,38,28613,0
4096,1,BA,B,delta,39,28994,0
4096,1,BA,B,delta,40,23435,0
4096,1,BA,B,delta,41,37867,0
4096,1,BA,B,delta,42,28763,0
4096,1,BA,B,delta,43,29635,0
4096,1,BA,B,delta,44,29284,0
4096,1,BA,B,delta,45,29945,1
4096,1,BA,B,delta,46,27311,1
4096,1,BA,B,delta,47,37116,1
4096,1,BA,B,delta,48,28453,1
4096,1,BA,B,delta,49,28132,1
4096,1,BA,B,delta,50,28874,1
4096,1,BA,B,delta,51,27702,1
4096,1,BA,B,delta,52,43405,1
4096,1,BA,B,delta,53,37446,1
4096,1,BA,B,delta,54,27661,1
4096,1,BA,B,delta,55,28442,1
4096,1,BA,B,delta,56,28223,1
4096,1,BA,B,delta,57,28283,1
4096,1,BA,B,delta,58,28102,1
4096,1,BA,B,delta,59,35503,1
4096,1,BA,B,delta,60,28273,1
4096,1,BA,B,delta,61,27902,1
4096,1,BA,B,delta,62,28363,1
4096,1,BA,B,delta,63,30546,1
4096,1,BA,B,delta,64,24878,1
4096,1,BA,B,delta,65,39930,1
4096,1,BA,B,delta,66,27281,1
4096,1,BA,B,delta,67,29444,1
4096,1,BA,B,delta,68,28733,1
4096,1,BA,B,delta,69,28283,1
4096,1,BA,B,delta,70,26540,1
4096,1,BA,B,delta,71,36815,1
4096,1,BA,B,delta,72,27902,1
4096,1,BA,B,delta,73,27742,1
4096,1,BA,B,delta,74,29454,1
4096,1,BA,B,delta,75,28723,1
4096,1,BA,B,delta,76,28192,1
4096,1,BA,B,delta,77,37025,1
4096,1,BA,B,delta,78,29164,1
4096,1,BA,B,delta,79,28373,1
4096,1,BA,B,delta,80,28212,1
4096,1,BA,B,filter,0,377518,0
4096,1,BA,B,filter,1,395264,0
4096,1,BA,B,filter,2,356425,1
4096,1,BA,B,filter,3,380322,1
4096,1,BA,B,filter,4,353642,1
4096,1,BA,B,filter,5,389186,1
4096,1,BA,B,filter,6,363115,1
4096,1,BA,B,filter,7,387042,1
4096,1,BA,B,history,0,669537,1
4096,1,BA,B,history_point,0,242855,1
4096,1,BA,B,insert,0,798010,0
4096,1,BA,B,insert,1,730158,0
4096,1,BA,B,insert,2,751159,1
4096,1,BA,B,insert,3,856208,1
4096,1,BA,B,insert,4,771861,1
4096,1,BA,B,insert,5,1257211,1
4096,1,BA,B,insert,6,694915,1
4096,1,BA,B,insert,7,865671,1
4096,1,BA,B,inverse,0,869397,0
4096,1,BA,B,inverse,1,723698,0
4096,1,BA,B,inverse,2,775366,1
4096,1,BA,B,inverse,3,765911,1
4096,1,BA,B,inverse,4,951591,1
4096,1,BA,B,inverse,5,658950,1
4096,1,BA,B,inverse,6,770929,1
4096,1,BA,B,inverse,7,809107,1
4096,1,BA,B,mixed,0,800304,0
4096,1,BA,B,mixed,1,1030920,0
4096,1,BA,B,mixed,2,1003488,1
4096,1,BA,B,mixed,3,853193,1
4096,1,BA,B,mixed,4,793192,1
4096,1,BA,B,mixed,5,1105462,1
4096,1,BA,B,mixed,6,963669,1
4096,1,BA,B,mixed,7,912632,1
4096,1,BA,B,point,0,21973,0
4096,1,BA,B,point,1,25899,0
4096,1,BA,B,point,2,29915,1
4096,1,BA,B,point,3,24086,1
4096,1,BA,B,point,4,25118,1
4096,1,BA,B,point,5,27732,1
4096,1,BA,B,point,6,26330,1
4096,1,BA,B,point,7,24777,1
4096,1,BA,B,redo,0,718840,0
4096,1,BA,B,redo,1,881575,0
4096,1,BA,B,redo,2,750168,1
4096,1,BA,B,redo,3,674374,1
4096,1,BA,B,redo,4,767574,1
4096,1,BA,B,redo,5,966944,1
4096,1,BA,B,redo,6,948026,1
4096,1,BA,B,redo,7,781295,1
4096,1,BA,B,reopen,0,28130866,1
4096,1,BA,B,retry,0,28372,0
4096,1,BA,B,retry,1,27752,0
4096,1,BA,B,retry,2,29044,1
4096,1,BA,B,retry,3,27792,1
4096,1,BA,B,retry,4,27191,1
4096,1,BA,B,retry,5,27602,1
4096,1,BA,B,retry,6,27401,1
4096,1,BA,B,retry,7,29364,1
4096,1,BA,B,seed,0,83360316,1
4096,1,BA,B,top,0,291369,0
4096,1,BA,B,top,1,317017,0
4096,1,BA,B,top,2,298088,1
4096,1,BA,B,top,3,300722,1
4096,1,BA,B,top,4,298769,1
4096,1,BA,B,top,5,320312,1
4096,1,BA,B,top,6,298128,1
4096,1,BA,B,top,7,308223,1
4096,1,BA,B,update,0,938021,0
4096,1,BA,B,update,1,763738,0
4096,1,BA,B,update,2,734814,1
4096,1,BA,B,update,3,755877,1
4096,1,BA,B,update,4,927335,1
4096,1,BA,B,update,5,771300,1
4096,1,BA,B,update,6,715436,1
4096,1,BA,B,update,7,842697,1
4096,1,BA,B,watch_init,0,2083172,1
4096,1,BA,A,delete,0,774865,0
4096,1,BA,A,delete,1,714253,0
4096,1,BA,A,delete,2,739402,1
4096,1,BA,A,delete,3,679692,1
4096,1,BA,A,delete,4,656407,1
4096,1,BA,A,delete,5,680003,1
4096,1,BA,A,delete,6,918301,1
4096,1,BA,A,delete,7,740434,1
4096,1,BA,A,delta,33,49254,0
4096,1,BA,A,delta,34,24227,0
4096,1,BA,A,delta,35,36164,0
4096,1,BA,A,delta,36,27552,0
4096,1,BA,A,delta,37,29414,0
4096,1,BA,A,delta,38,29945,0
4096,1,BA,A,delta,39,32418,0
4096,1,BA,A,delta,40,24587,0
4096,1,BA,A,delta,41,36875,0
4096,1,BA,A,delta,42,57617,0
4096,1,BA,A,delta,43,30265,0
4096,1,BA,A,delta,44,30656,0
4096,1,BA,A,delta,45,29605,1
4096,1,BA,A,delta,46,25979,1
4096,1,BA,A,delta,47,35283,1
4096,1,BA,A,delta,48,27722,1
4096,1,BA,A,delta,49,27441,1
4096,1,BA,A,delta,50,28303,1
4096,1,BA,A,delta,51,29805,1
4096,1,BA,A,delta,52,26560,1
4096,1,BA,A,delta,53,35764,1
4096,1,BA,A,delta,54,27742,1
4096,1,BA,A,delta,55,28303,1
4096,1,BA,A,delta,56,28893,1
4096,1,BA,A,delta,57,28533,1
4096,1,BA,A,delta,58,25088,1
4096,1,BA,A,delta,59,34782,1
4096,1,BA,A,delta,60,27341,1
4096,1,BA,A,delta,61,27611,1
4096,1,BA,A,delta,62,28272,1
4096,1,BA,A,delta,63,28542,1
4096,1,BA,A,delta,64,24066,1
4096,1,BA,A,delta,65,35123,1
4096,1,BA,A,delta,66,26761,1
4096,1,BA,A,delta,67,27691,1
4096,1,BA,A,delta,68,27882,1
4096,1,BA,A,delta,69,28193,1
4096,1,BA,A,delta,70,26750,1
4096,1,BA,A,delta,71,36645,1
4096,1,BA,A,delta,72,28333,1
4096,1,BA,A,delta,73,28603,1
4096,1,BA,A,delta,74,29014,1
4096,1,BA,A,delta,75,29424,1
4096,1,BA,A,delta,76,26921,1
4096,1,BA,A,delta,77,34912,1
4096,1,BA,A,delta,78,27702,1
4096,1,BA,A,delta,79,27832,1
4096,1,BA,A,delta,80,27691,1
4096,1,BA,A,filter,0,360582,0
4096,1,BA,A,filter,1,380652,0
4096,1,BA,A,filter,2,398779,1
4096,1,BA,A,filter,3,355855,1
4096,1,BA,A,filter,4,337397,1
4096,1,BA,A,filter,5,339580,1
4096,1,BA,A,filter,6,424869,1
4096,1,BA,A,filter,7,384078,1
4096,1,BA,A,history,0,620763,1
4096,1,BA,A,history_point,0,284408,1
4096,1,BA,A,insert,0,880364,0
4096,1,BA,A,insert,1,863549,0
4096,1,BA,A,insert,2,741084,1
4096,1,BA,A,insert,3,930809,1
4096,1,BA,A,insert,4,765681,1
4096,1,BA,A,insert,5,712532,1
4096,1,BA,A,insert,6,902707,1
4096,1,BA,A,insert,7,732592,1
4096,1,BA,A,inverse,0,874305,0
4096,1,BA,A,inverse,1,722697,0
4096,1,BA,A,inverse,2,746893,1
4096,1,BA,A,inverse,3,760283,1
4096,1,BA,A,inverse,4,769627,1
4096,1,BA,A,inverse,5,779533,1
4096,1,BA,A,inverse,6,833914,1
4096,1,BA,A,inverse,7,660042,1
4096,1,BA,A,mixed,0,984490,0
4096,1,BA,A,mixed,1,850468,0
4096,1,BA,A,mixed,2,858951,1
4096,1,BA,A,mixed,3,795056,1
4096,1,BA,A,mixed,4,774285,1
4096,1,BA,A,mixed,5,841335,1
4096,1,BA,A,mixed,6,956849,1
4096,1,BA,A,mixed,7,855586,1
4096,1,BA,A,point,0,32168,0
4096,1,BA,A,point,1,28513,0
4096,1,BA,A,point,2,25469,1
4096,1,BA,A,point,3,24937,1
4096,1,BA,A,point,4,26000,1
4096,1,BA,A,point,5,25588,1
4096,1,BA,A,point,6,28283,1
4096,1,BA,A,point,7,52499,1
4096,1,BA,A,redo,0,729577,0
4096,1,BA,A,redo,1,815005,0
4096,1,BA,A,redo,2,770708,1
4096,1,BA,A,redo,3,744089,1
4096,1,BA,A,redo,4,709307,1
4096,1,BA,A,redo,5,773403,1
4096,1,BA,A,redo,6,801555,1
4096,1,BA,A,redo,7,720574,1
4096,1,BA,A,reopen,0,27452876,1
4096,1,BA,A,retry,0,30706,0
4096,1,BA,A,retry,1,28653,0
4096,1,BA,A,retry,2,27221,1
4096,1,BA,A,retry,3,27812,1
4096,1,BA,A,retry,4,27852,1
4096,1,BA,A,retry,5,28122,1
4096,1,BA,A,retry,6,27902,1
4096,1,BA,A,retry,7,28232,1
4096,1,BA,A,seed,0,83039864,1
4096,1,BA,A,top,0,296065,0
4096,1,BA,A,top,1,331939,0
4096,1,BA,A,top,2,299180,1
4096,1,BA,A,top,3,300662,1
4096,1,BA,A,top,4,297838,1
4096,1,BA,A,top,5,335384,1
4096,1,BA,A,top,6,299610,1
4096,1,BA,A,top,7,296466,1
4096,1,BA,A,update,0,819402,0
4096,1,BA,A,update,1,719572,0
4096,1,BA,A,update,2,623627,1
4096,1,BA,A,update,3,802236,1
4096,1,BA,A,update,4,684869,1
4096,1,BA,A,update,5,673102,1
4096,1,BA,A,update,6,739932,1
4096,1,BA,A,update,7,692482,1
4096,1,BA,A,watch_init,0,2315682,1
4096,2,AB,A,delete,0,945081,0
4096,2,AB,A,delete,1,842486,0
4096,2,AB,A,delete,2,729697,1
4096,2,AB,A,delete,3,757629,1
4096,2,AB,A,delete,4,868186,1
4096,2,AB,A,delete,5,713383,1
4096,2,AB,A,delete,6,598149,1
4096,2,AB,A,delete,7,891481,1
4096,2,AB,A,delta,33,562555,0
4096,2,AB,A,delta,34,141282,0
4096,2,AB,A,delta,35,61542,0
4096,2,AB,A,delta,36,26470,0
4096,2,AB,A,delta,37,27241,0
4096,2,AB,A,delta,38,26310,0
4096,2,AB,A,delta,39,25969,0
4096,2,AB,A,delta,40,24728,0
4096,2,AB,A,delta,41,32659,0
4096,2,AB,A,delta,42,25088,0
4096,2,AB,A,delta,43,25619,0
4096,2,AB,A,delta,44,25839,0
4096,2,AB,A,delta,45,25469,1
4096,2,AB,A,delta,46,25218,1
4096,2,AB,A,delta,47,32009,1
4096,2,AB,A,delta,48,24747,1
4096,2,AB,A,delta,49,25057,1
4096,2,AB,A,delta,50,25739,1
4096,2,AB,A,delta,51,25468,1
4096,2,AB,A,delta,52,55643,1
4096,2,AB,A,delta,53,34592,1
4096,2,AB,A,delta,54,24677,1
4096,2,AB,A,delta,55,24247,1
4096,2,AB,A,delta,56,27391,1
4096,2,AB,A,delta,57,25358,1
4096,2,AB,A,delta,58,23435,1
4096,2,AB,A,delta,59,31667,1
4096,2,AB,A,delta,60,25639,1
4096,2,AB,A,delta,61,24928,1
4096,2,AB,A,delta,62,23836,1
4096,2,AB,A,delta,63,26480,1
4096,2,AB,A,delta,64,23425,1
4096,2,AB,A,delta,65,31357,1
4096,2,AB,A,delta,66,24858,1
4096,2,AB,A,delta,67,25037,1
4096,2,AB,A,delta,68,26049,1
4096,2,AB,A,delta,69,25999,1
4096,2,AB,A,delta,70,23706,1
4096,2,AB,A,delta,71,32268,1
4096,2,AB,A,delta,72,24727,1
4096,2,AB,A,delta,73,25048,1
4096,2,AB,A,delta,74,24848,1
4096,2,AB,A,delta,75,46510,1
4096,2,AB,A,delta,76,23065,1
4096,2,AB,A,delta,77,91468,1
4096,2,AB,A,delta,78,24557,1
4096,2,AB,A,delta,79,25178,1
4096,2,AB,A,delta,80,24086,1
4096,2,AB,A,filter,0,1171041,0
4096,2,AB,A,filter,1,442085,0
4096,2,AB,A,filter,2,449366,1
4096,2,AB,A,filter,3,454453,1
4096,2,AB,A,filter,4,391198,1
4096,2,AB,A,filter,5,416516,1
4096,2,AB,A,filter,6,743868,1
4096,2,AB,A,filter,7,365439,1
4096,2,AB,A,history,0,1039242,1
4096,2,AB,A,history_point,0,1058411,1
4096,2,AB,A,insert,0,1928990,0
4096,2,AB,A,insert,1,800614,0
4096,2,AB,A,insert,2,844079,1
4096,2,AB,A,insert,3,1052062,1
4096,2,AB,A,insert,4,1015817,1
4096,2,AB,A,insert,5,804630,1
4096,2,AB,A,insert,6,926563,1
4096,2,AB,A,insert,7,863459,1
4096,2,AB,A,inverse,0,2278255,0
4096,2,AB,A,inverse,1,865031,0
4096,2,AB,A,inverse,2,817128,1
4096,2,AB,A,inverse,3,720213,1
4096,2,AB,A,inverse,4,795856,1
4096,2,AB,A,inverse,5,939903,1
4096,2,AB,A,inverse,6,753784,1
4096,2,AB,A,inverse,7,908515,1
4096,2,AB,A,mixed,0,1444232,0
4096,2,AB,A,mixed,1,933233,0
4096,2,AB,A,mixed,2,844560,1
4096,2,AB,A,mixed,3,923709,1
4096,2,AB,A,mixed,4,903809,1
4096,2,AB,A,mixed,5,900354,1
4096,2,AB,A,mixed,6,1009829,1
4096,2,AB,A,mixed,7,879983,1
4096,2,AB,A,point,0,99680,0
4096,2,AB,A,point,1,25528,0
4096,2,AB,A,point,2,24056,1
4096,2,AB,A,point,3,60271,1
4096,2,AB,A,point,4,24908,1
4096,2,AB,A,point,5,23976,1
4096,2,AB,A,point,6,25659,1
4096,2,AB,A,point,7,25409,1
4096,2,AB,A,redo,0,831120,0
4096,2,AB,A,redo,1,795646,0
4096,2,AB,A,redo,2,853664,1
4096,2,AB,A,redo,3,911150,1
4096,2,AB,A,redo,4,744529,1
4096,2,AB,A,redo,5,832031,1
4096,2,AB,A,redo,6,877089,1
4096,2,AB,A,redo,7,856788,1
4096,2,AB,A,reopen,0,33506028,1
4096,2,AB,A,retry,0,90136,0
4096,2,AB,A,retry,1,25498,0
4096,2,AB,A,retry,2,44647,1
4096,2,AB,A,retry,3,26600,1
4096,2,AB,A,retry,4,26350,1
4096,2,AB,A,retry,5,25328,1
4096,2,AB,A,retry,6,25939,1
4096,2,AB,A,retry,7,25078,1
4096,2,AB,A,seed,0,353270388,1
4096,2,AB,A,top,0,650368,0
4096,2,AB,A,top,1,358379,0
4096,2,AB,A,top,2,373371,1
4096,2,AB,A,top,3,319761,1
4096,2,AB,A,top,4,357217,1
4096,2,AB,A,top,5,323666,1
4096,2,AB,A,top,6,315614,1
4096,2,AB,A,top,7,317528,1
4096,2,AB,A,update,0,1703842,0
4096,2,AB,A,update,1,799261,0
4096,2,AB,A,update,2,616988,1
4096,2,AB,A,update,3,748405,1
4096,2,AB,A,update,4,989849,1
4096,2,AB,A,update,5,763719,1
4096,2,AB,A,update,6,771850,1
4096,2,AB,A,update,7,689136,1
4096,2,AB,A,watch_init,0,9349487,1
4096,2,AB,B,delete,0,653863,0
4096,2,AB,B,delete,1,768646,0
4096,2,AB,B,delete,2,738039,1
4096,2,AB,B,delete,3,697689,1
4096,2,AB,B,delete,4,861896,1
4096,2,AB,B,delete,5,709096,1
4096,2,AB,B,delete,6,694554,1
4096,2,AB,B,delete,7,757709,1
4096,2,AB,B,delta,33,43525,0
4096,2,AB,B,delta,34,23826,0
4096,2,AB,B,delta,35,32899,0
4096,2,AB,B,delta,36,24446,0
4096,2,AB,B,delta,37,99510,0
4096,2,AB,B,delta,38,37015,0
4096,2,AB,B,delta,39,33350,0
4096,2,AB,B,delta,40,27060,0
4096,2,AB,B,delta,41,40220,0
4096,2,AB,B,delta,42,29344,0
4096,2,AB,B,delta,43,31197,0
4096,2,AB,B,delta,44,29043,0
4096,2,AB,B,delta,45,30877,1
4096,2,AB,B,delta,46,26530,1
4096,2,AB,B,delta,47,62334,1
4096,2,AB,B,delta,48,27782,1
4096,2,AB,B,delta,49,27832,1
4096,2,AB,B,delta,50,28132,1
4096,2,AB,B,delta,51,29354,1
4096,2,AB,B,delta,52,27221,1
4096,2,AB,B,delta,53,37687,1
4096,2,AB,B,delta,54,28913,1
4096,2,AB,B,delta,55,27241,1
4096,2,AB,B,delta,56,28333,1
4096,2,AB,B,delta,57,49774,1
4096,2,AB,B,delta,58,27130,1
4096,2,AB,B,delta,59,59159,1
4096,2,AB,B,delta,60,27802,1
4096,2,AB,B,delta,61,27942,1
4096,2,AB,B,delta,62,27872,1
4096,2,AB,B,delta,63,29394,1
4096,2,AB,B,delta,64,27942,1
4096,2,AB,B,delta,65,36735,1
4096,2,AB,B,delta,66,28002,1
4096,2,AB,B,delta,67,28092,1
4096,2,AB,B,delta,68,28142,1
4096,2,AB,B,delta,69,28353,1
4096,2,AB,B,delta,70,26940,1
4096,2,AB,B,delta,71,36675,1
4096,2,AB,B,delta,72,26901,1
4096,2,AB,B,delta,73,27712,1
4096,2,AB,B,delta,74,28382,1
4096,2,AB,B,delta,75,29644,1
4096,2,AB,B,delta,76,27261,1
4096,2,AB,B,delta,77,35243,1
4096,2,AB,B,delta,78,28693,1
4096,2,AB,B,delta,79,27792,1
4096,2,AB,B,delta,80,27802,1
4096,2,AB,B,filter,0,388234,0
4096,2,AB,B,filter,1,459450,0
4096,2,AB,B,filter,2,356967,1
4096,2,AB,B,filter,3,395655,1
4096,2,AB,B,filter,4,385049,1
4096,2,AB,B,filter,5,393952,1
4096,2,AB,B,filter,6,369265,1
4096,2,AB,B,filter,7,388635,1
4096,2,AB,B,history,0,750438,1
4096,2,AB,B,history_point,0,234873,1
4096,2,AB,B,insert,0,851060,0
4096,2,AB,B,insert,1,938821,0
4096,2,AB,B,insert,2,770849,1
4096,2,AB,B,insert,3,775947,1
4096,2,AB,B,insert,4,837630,1
4096,2,AB,B,insert,5,710388,1
4096,2,AB,B,insert,6,754324,1
4096,2,AB,B,insert,7,784649,1
4096,2,AB,B,inverse,0,1795679,0
4096,2,AB,B,inverse,1,913613,0
4096,2,AB,B,inverse,2,791981,1
4096,2,AB,B,inverse,3,799402,1
4096,2,AB,B,inverse,4,850950,1
4096,2,AB,B,inverse,5,791530,1
4096,2,AB,B,inverse,6,732852,1
4096,2,AB,B,inverse,7,782126,1
4096,2,AB,B,mixed,0,872111,0
4096,2,AB,B,mixed,1,1776401,0
4096,2,AB,B,mixed,2,858131,1
4096,2,AB,B,mixed,3,986123,1
4096,2,AB,B,mixed,4,839873,1
4096,2,AB,B,mixed,5,942907,1
4096,2,AB,B,mixed,6,922106,1
4096,2,AB,B,mixed,7,864770,1
4096,2,AB,B,point,0,30395,0
4096,2,AB,B,point,1,78037,0
4096,2,AB,B,point,2,52188,1
4096,2,AB,B,point,3,28323,1
4096,2,AB,B,point,4,26420,1
4096,2,AB,B,point,5,30075,1
4096,2,AB,B,point,6,31818,1
4096,2,AB,B,point,7,27421,1
4096,2,AB,B,redo,0,1334246,0
4096,2,AB,B,redo,1,855366,0
4096,2,AB,B,redo,2,951491,1
4096,2,AB,B,redo,3,779932,1
4096,2,AB,B,redo,4,875446,1
4096,2,AB,B,redo,5,835276,1
4096,2,AB,B,redo,6,773303,1
4096,2,AB,B,redo,7,734975,1
4096,2,AB,B,reopen,0,28895345,1
4096,2,AB,B,retry,0,26640,0
4096,2,AB,B,retry,1,28543,0
4096,2,AB,B,retry,2,48432,1
4096,2,AB,B,retry,3,27642,1
4096,2,AB,B,retry,4,28673,1
4096,2,AB,B,retry,5,27832,1
4096,2,AB,B,retry,6,27331,1
4096,2,AB,B,retry,7,28162,1
4096,2,AB,B,seed,0,83628349,1
4096,2,AB,B,top,0,303567,0
4096,2,AB,B,top,1,316336,0
4096,2,AB,B,top,2,298118,1
4096,2,AB,B,top,3,302295,1
4096,2,AB,B,top,4,318820,1
4096,2,AB,B,top,5,316405,1
4096,2,AB,B,top,6,300251,1
4096,2,AB,B,top,7,299109,1
4096,2,AB,B,update,0,761515,0
4096,2,AB,B,update,1,882327,0
4096,2,AB,B,update,2,730589,1
4096,2,AB,B,update,3,700703,1
4096,2,AB,B,update,4,956287,1
4096,2,AB,B,update,5,781545,1
4096,2,AB,B,update,6,697869,1
4096,2,AB,B,update,7,793443,1
4096,2,AB,B,watch_init,0,2334620,1
4096,3,BA,B,delete,0,796548,0
4096,3,BA,B,delete,1,855276,0
4096,3,BA,B,delete,2,810028,1
4096,3,BA,B,delete,3,763789,1
4096,3,BA,B,delete,4,1042978,1
4096,3,BA,B,delete,5,909808,1
4096,3,BA,B,delete,6,774635,1
4096,3,BA,B,delete,7,728225,1
4096,3,BA,B,delta,33,49645,0
4096,3,BA,B,delta,34,23796,0
4096,3,BA,B,delta,35,36996,0
4096,3,BA,B,delta,36,29694,0
4096,3,BA,B,delta,37,29975,0
4096,3,BA,B,delta,38,28794,0
4096,3,BA,B,delta,39,29845,0
4096,3,BA,B,delta,40,25348,0
4096,3,BA,B,delta,41,37907,0
4096,3,BA,B,delta,42,28884,0
4096,3,BA,B,delta,43,29404,0
4096,3,BA,B,delta,44,30146,0
4096,3,BA,B,delta,45,29134,1
4096,3,BA,B,delta,46,45418,1
4096,3,BA,B,delta,47,38748,1
4096,3,BA,B,delta,48,27702,1
4096,3,BA,B,delta,49,29565,1
4096,3,BA,B,delta,50,55203,1
4096,3,BA,B,delta,51,25529,1
4096,3,BA,B,delta,52,24597,1
4096,3,BA,B,delta,53,33520,1
4096,3,BA,B,delta,54,25699,1
4096,3,BA,B,delta,55,28312,1
4096,3,BA,B,delta,56,28072,1
4096,3,BA,B,delta,57,29444,1
4096,3,BA,B,delta,58,27362,1
4096,3,BA,B,delta,59,37907,1
4096,3,BA,B,delta,60,28713,1
4096,3,BA,B,delta,61,27952,1
4096,3,BA,B,delta,62,28242,1
4096,3,BA,B,delta,63,28984,1
4096,3,BA,B,delta,64,28072,1
4096,3,BA,B,delta,65,37486,1
4096,3,BA,B,delta,66,28022,1
4096,3,BA,B,delta,67,27661,1
4096,3,BA,B,delta,68,28362,1
4096,3,BA,B,delta,69,80231,1
4096,3,BA,B,delta,70,27571,1
4096,3,BA,B,delta,71,37807,1
4096,3,BA,B,delta,72,28553,1
4096,3,BA,B,delta,73,27311,1
4096,3,BA,B,delta,74,28153,1
4096,3,BA,B,delta,75,29024,1
4096,3,BA,B,delta,76,31227,1
4096,3,BA,B,delta,77,37877,1
4096,3,BA,B,delta,78,24758,1
4096,3,BA,B,delta,79,27251,1
4096,3,BA,B,delta,80,24798,1
4096,3,BA,B,filter,0,352340,0
4096,3,BA,B,filter,1,397598,0
4096,3,BA,B,filter,2,415795,1
4096,3,BA,B,filter,3,362576,1
4096,3,BA,B,filter,4,392670,1
4096,3,BA,B,filter,5,396416,1
4096,3,BA,B,filter,6,366632,1
4096,3,BA,B,filter,7,396977,1
4096,3,BA,B,history,0,708696,1
4096,3,BA,B,history_point,0,246441,1
4096,3,BA,B,insert,0,899572,0
4096,3,BA,B,insert,1,869788,0
4096,3,BA,B,insert,2,781374,1
4096,3,BA,B,insert,3,861055,1
4096,3,BA,B,insert,4,813923,1
4096,3,BA,B,insert,5,788405,1
4096,3,BA,B,insert,6,1144921,1
4096,3,BA,B,insert,7,783407,1
4096,3,BA,B,inverse,0,880725,0
4096,3,BA,B,inverse,1,886373,0
4096,3,BA,B,inverse,2,1263479,1
4096,3,BA,B,inverse,3,821666,1
4096,3,BA,B,inverse,4,869618,1
4096,3,BA,B,inverse,5,866733,1
4096,3,BA,B,inverse,6,833733,1
4096,3,BA,B,inverse,7,2612447,1
4096,3,BA,B,mixed,0,893844,0
4096,3,BA,B,mixed,1,958431,0
4096,3,BA,B,mixed,2,916458,1
4096,3,BA,B,mixed,3,1007515,1
4096,3,BA,B,mixed,4,911441,1
4096,3,BA,B,mixed,5,967404,1
4096,3,BA,B,mixed,6,1135487,1
4096,3,BA,B,mixed,7,4140015,1
4096,3,BA,B,point,0,23525,0
4096,3,BA,B,point,1,29475,0
4096,3,BA,B,point,2,30646,1
4096,3,BA,B,point,3,26700,1
4096,3,BA,B,point,4,26730,1
4096,3,BA,B,point,5,32268,1
4096,3,BA,B,point,6,26059,1
4096,3,BA,B,point,7,27240,1
4096,3,BA,B,redo,0,912912,0
4096,3,BA,B,redo,1,888606,0
4096,3,BA,B,redo,2,875957,1
4096,3,BA,B,redo,3,813283,1
4096,3,BA,B,redo,4,797820,1
4096,3,BA,B,redo,5,791610,1
4096,3,BA,B,redo,6,792362,1
4096,3,BA,B,redo,7,818941,1
4096,3,BA,B,reopen,0,27887880,1
4096,3,BA,B,retry,0,30045,0
4096,3,BA,B,retry,1,29054,0
4096,3,BA,B,retry,2,27751,1
4096,3,BA,B,retry,3,25879,1
4096,3,BA,B,retry,4,28353,1
4096,3,BA,B,retry,5,27912,1
4096,3,BA,B,retry,6,29554,1
4096,3,BA,B,retry,7,26770,1
4096,3,BA,B,seed,0,80339193,1
4096,3,BA,B,top,0,306261,0
4096,3,BA,B,top,1,310537,0
4096,3,BA,B,top,2,333472,1
4096,3,BA,B,top,3,303206,1
4096,3,BA,B,top,4,297477,1
4096,3,BA,B,top,5,306431,1
4096,3,BA,B,top,6,330026,1
4096,3,BA,B,top,7,314693,1
4096,3,BA,B,update,0,828556,0
4096,3,BA,B,update,1,1005732,0
4096,3,BA,B,update,2,812332,1
4096,3,BA,B,update,3,704680,1
4096,3,BA,B,update,4,796157,1
4096,3,BA,B,update,5,870158,1
4096,3,BA,B,update,6,724639,1
4096,3,BA,B,update,7,759712,1
4096,3,BA,B,watch_init,0,2116943,1
4096,3,BA,A,delete,0,660202,0
4096,3,BA,A,delete,1,779342,0
4096,3,BA,A,delete,2,2526098,1
4096,3,BA,A,delete,3,894255,1
4096,3,BA,A,delete,4,783328,1
4096,3,BA,A,delete,5,676938,1
4096,3,BA,A,delete,6,656337,1
4096,3,BA,A,delete,7,662936,1
4096,3,BA,A,delta,33,65158,0
4096,3,BA,A,delta,34,60612,0
4096,3,BA,A,delta,35,33740,0
4096,3,BA,A,delta,36,25158,0
4096,3,BA,A,delta,37,26249,0
4096,3,BA,A,delta,38,25979,0
4096,3,BA,A,delta,39,26439,0
4096,3,BA,A,delta,40,25048,0
4096,3,BA,A,delta,41,34882,0
4096,3,BA,A,delta,42,25819,0
4096,3,BA,A,delta,43,31467,0
4096,3,BA,A,delta,44,33761,0
4096,3,BA,A,delta,45,28593,1
4096,3,BA,A,delta,46,26049,1
4096,3,BA,A,delta,47,268624,1
4096,3,BA,A,delta,48,26951,1
4096,3,BA,A,delta,49,25458,1
4096,3,BA,A,delta,50,28633,1
4096,3,BA,A,delta,51,88703,1
4096,3,BA,A,delta,52,28403,1
4096,3,BA,A,delta,53,33640,1
4096,3,BA,A,delta,54,25388,1
4096,3,BA,A,delta,55,25359,1
4096,3,BA,A,delta,56,26099,1
4096,3,BA,A,delta,57,24687,1
4096,3,BA,A,delta,58,24797,1
4096,3,BA,A,delta,59,31558,1
4096,3,BA,A,delta,60,24927,1
4096,3,BA,A,delta,61,25198,1
4096,3,BA,A,delta,62,25408,1
4096,3,BA,A,delta,63,26410,1
4096,3,BA,A,delta,64,24397,1
4096,3,BA,A,delta,65,31407,1
4096,3,BA,A,delta,66,23656,1
4096,3,BA,A,delta,67,23516,1
4096,3,BA,A,delta,68,26320,1
4096,3,BA,A,delta,69,25749,1
4096,3,BA,A,delta,70,24988,1
4096,3,BA,A,delta,71,31657,1
4096,3,BA,A,delta,72,24386,1
4096,3,BA,A,delta,73,24316,1
4096,3,BA,A,delta,74,24967,1
4096,3,BA,A,delta,75,24898,1
4096,3,BA,A,delta,76,24877,1
4096,3,BA,A,delta,77,31327,1
4096,3,BA,A,delta,78,24136,1
4096,3,BA,A,delta,79,24828,1
4096,3,BA,A,delta,80,25629,1
4096,3,BA,A,filter,0,435235,0
4096,3,BA,A,filter,1,395084,0
4096,3,BA,A,filter,2,386491,1
4096,3,BA,A,filter,3,481194,1
4096,3,BA,A,filter,4,348834,1
4096,3,BA,A,filter,5,556697,1
4096,3,BA,A,filter,6,392310,1
4096,3,BA,A,filter,7,344548,1
4096,3,BA,A,history,0,669146,1
4096,3,BA,A,history_point,0,240371,1
4096,3,BA,A,insert,0,986904,0
4096,3,BA,A,insert,1,856548,0
4096,3,BA,A,insert,2,925321,1
4096,3,BA,A,insert,3,941165,1
4096,3,BA,A,insert,4,710638,1
4096,3,BA,A,insert,5,668275,1
4096,3,BA,A,insert,6,884009,1
4096,3,BA,A,insert,7,780754,1
4096,3,BA,A,inverse,0,931540,0
4096,3,BA,A,inverse,1,3180903,0
4096,3,BA,A,inverse,2,800113,1
4096,3,BA,A,inverse,3,819342,1
4096,3,BA,A,inverse,4,804730,1
4096,3,BA,A,inverse,5,631549,1
4096,3,BA,A,inverse,6,776407,1
4096,3,BA,A,inverse,7,809187,1
4096,3,BA,A,mixed,0,1026894,0
4096,3,BA,A,mixed,1,1103259,0
4096,3,BA,A,mixed,2,1304412,1
4096,3,BA,A,mixed,3,866824,1
4096,3,BA,A,mixed,4,999312,1
4096,3,BA,A,mixed,5,807594,1
4096,3,BA,A,mixed,6,857960,1
4096,3,BA,A,mixed,7,926803,1
4096,3,BA,A,point,0,31618,0
4096,3,BA,A,point,1,26180,0
4096,3,BA,A,point,2,63896,1
4096,3,BA,A,point,3,27362,1
4096,3,BA,A,point,4,25548,1
4096,3,BA,A,point,5,26991,1
4096,3,BA,A,point,6,26680,1
4096,3,BA,A,point,7,26600,1
4096,3,BA,A,redo,0,854806,0
4096,3,BA,A,redo,1,3312400,0
4096,3,BA,A,redo,2,3035564,1
4096,3,BA,A,redo,3,781275,1
4096,3,BA,A,redo,4,809648,1
4096,3,BA,A,redo,5,852081,1
4096,3,BA,A,redo,6,805040,1
4096,3,BA,A,redo,7,784539,1
4096,3,BA,A,reopen,0,28608405,1
4096,3,BA,A,retry,0,27692,0
4096,3,BA,A,retry,1,24517,0
4096,3,BA,A,retry,2,27681,1
4096,3,BA,A,retry,3,32189,1
4096,3,BA,A,retry,4,24867,1
4096,3,BA,A,retry,5,24497,1
4096,3,BA,A,retry,6,23735,1
4096,3,BA,A,retry,7,24687,1
4096,3,BA,A,seed,0,81209753,1
4096,3,BA,A,top,0,306641,0
4096,3,BA,A,top,1,324388,0
4096,3,BA,A,top,2,305199,1
4096,3,BA,A,top,3,317358,1
4096,3,BA,A,top,4,295544,1
4096,3,BA,A,top,5,345619,1
4096,3,BA,A,top,6,316346,1
4096,3,BA,A,top,7,304047,1
4096,3,BA,A,update,0,891851,0
4096,3,BA,A,update,1,736608,0
4096,3,BA,A,update,2,2758708,1
4096,3,BA,A,update,3,822977,1
4096,3,BA,A,update,4,681575,1
4096,3,BA,A,update,5,807074,1
4096,3,BA,A,update,6,637639,1
4096,3,BA,A,update,7,629206,1
4096,3,BA,A,watch_init,0,2190373,1

```
## Native SQLite exact boundary control
### 1000000/reopen
```csv
SQLITE_LIVE,baseline,0,0
EXACT_PROC,baseline,status,VmHWM,1060
EXACT_PROC,baseline,status,VmRSS,1060
EXACT_PROC,baseline,status,RssAnon,160
EXACT_PROC,baseline,status,RssFile,900
EXACT_PROC,baseline,status,RssShmem,0
EXACT_PROC,baseline,smaps,Rss,1080
EXACT_PROC,baseline,smaps,Pss,408
EXACT_PROC,baseline,smaps,Pss_Anon,160
EXACT_PROC,baseline,smaps,Pss_File,248
EXACT_PROC,baseline,smaps,Pss_Shmem,0
EXACT_PROC,baseline,smaps,Private_Dirty,184
EXACT_PROC,baseline,smaps,Anonymous,160
EXACT_PROC,baseline,io,rchar,7671
EXACT_PROC,baseline,io,wchar,0
EXACT_PROC,baseline,io,read_bytes,0
EXACT_PROC,baseline,io,write_bytes,0
SQLITE_LIVE,reopen,155720,162680
SQLITE_CACHE,reopen,9520
EXACT_PROC,reopen,status,VmHWM,2884
EXACT_PROC,reopen,status,VmRSS,2884
EXACT_PROC,reopen,status,RssAnon,352
EXACT_PROC,reopen,status,RssFile,2532
EXACT_PROC,reopen,status,RssShmem,0
EXACT_PROC,reopen,smaps,Rss,2884
EXACT_PROC,reopen,smaps,Pss,2171
EXACT_PROC,reopen,smaps,Pss_Anon,352
EXACT_PROC,reopen,smaps,Pss_File,1819
EXACT_PROC,reopen,smaps,Pss_Shmem,0
EXACT_PROC,reopen,smaps,Private_Dirty,1304
EXACT_PROC,reopen,smaps,Anonymous,352
EXACT_PROC,reopen,io,rchar,476800852
EXACT_PROC,reopen,io,wchar,894
EXACT_PROC,reopen,io,read_bytes,0
EXACT_PROC,reopen,io,write_bytes,946176
SQLITE_LIVE,steady,155720,162680
SQLITE_CACHE,steady,48688
EXACT_PROC,steady,status,VmHWM,2896
EXACT_PROC,steady,status,VmRSS,2896
EXACT_PROC,steady,status,RssAnon,356
EXACT_PROC,steady,status,RssFile,2540
EXACT_PROC,steady,status,RssShmem,0
EXACT_PROC,steady,smaps,Rss,2896
EXACT_PROC,steady,smaps,Pss,2183
EXACT_PROC,steady,smaps,Pss_Anon,356
EXACT_PROC,steady,smaps,Pss_File,1827
EXACT_PROC,steady,smaps,Pss_Shmem,0
EXACT_PROC,steady,smaps,Private_Dirty,1308
EXACT_PROC,steady,smaps,Anonymous,356
EXACT_PROC,steady,io,rchar,476839692
EXACT_PROC,steady,io,wchar,1571
EXACT_PROC,steady,io,read_bytes,0
EXACT_PROC,steady,io,write_bytes,946176
SQLITE_LIVE,verify,2175784,2175784
SQLITE_CACHE,verify,2102832
EXACT_PROC,verify,status,VmHWM,4852
EXACT_PROC,verify,status,VmRSS,4852
EXACT_PROC,verify,status,RssAnon,2312
EXACT_PROC,verify,status,RssFile,2540
EXACT_PROC,verify,status,RssShmem,0
EXACT_PROC,verify,smaps,Rss,4852
EXACT_PROC,verify,smaps,Pss,4139
EXACT_PROC,verify,smaps,Pss_Anon,2312
EXACT_PROC,verify,smaps,Pss_File,1827
EXACT_PROC,verify,smaps,Pss_Shmem,0
EXACT_PROC,verify,smaps,Private_Dirty,3264
EXACT_PROC,verify,smaps,Anonymous,2312
EXACT_PROC,verify,io,rchar,486831813
EXACT_PROC,verify,io,wchar,2324
EXACT_PROC,verify,io,read_bytes,0
EXACT_PROC,verify,io,write_bytes,946176
SQLITE_LIVE,close,0,2175784
EXACT_PROC,close,status,VmHWM,4736
EXACT_PROC,close,status,VmRSS,2020
EXACT_PROC,close,status,RssAnon,400
EXACT_PROC,close,status,RssFile,1620
EXACT_PROC,close,status,RssShmem,0
EXACT_PROC,close,smaps,Rss,2020
EXACT_PROC,close,smaps,Pss,1307
EXACT_PROC,close,smaps,Pss_Anon,400
EXACT_PROC,close,smaps,Pss_File,907
EXACT_PROC,close,smaps,Pss_Shmem,0
EXACT_PROC,close,smaps,Private_Dirty,424
EXACT_PROC,close,smaps,Anonymous,400
EXACT_PROC,close,io,rchar,486833790
EXACT_PROC,close,io,wchar,3097
EXACT_PROC,close,io,read_bytes,0
EXACT_PROC,close,io,write_bytes,946176
```
### 1000000/seed
```csv
SQLITE_LIVE,baseline,0,0
EXACT_PROC,baseline,status,VmHWM,1064
EXACT_PROC,baseline,status,VmRSS,1064
EXACT_PROC,baseline,status,RssAnon,164
EXACT_PROC,baseline,status,RssFile,900
EXACT_PROC,baseline,status,RssShmem,0
EXACT_PROC,baseline,smaps,Rss,1084
EXACT_PROC,baseline,smaps,Pss,412
EXACT_PROC,baseline,smaps,Pss_Anon,164
EXACT_PROC,baseline,smaps,Pss_File,248
EXACT_PROC,baseline,smaps,Pss_Shmem,0
EXACT_PROC,baseline,smaps,Private_Dirty,188
EXACT_PROC,baseline,smaps,Anonymous,164
EXACT_PROC,baseline,io,rchar,7671
EXACT_PROC,baseline,io,wchar,0
EXACT_PROC,baseline,io,read_bytes,0
EXACT_PROC,baseline,io,write_bytes,0
SQLITE_LIVE,create,159376,167208
SQLITE_CACHE,create,31280
EXACT_PROC,create,status,VmHWM,2044
EXACT_PROC,create,status,VmRSS,2044
EXACT_PROC,create,status,RssAnon,336
EXACT_PROC,create,status,RssFile,1708
EXACT_PROC,create,status,RssShmem,0
EXACT_PROC,create,smaps,Rss,2044
EXACT_PROC,create,smaps,Pss,1331
EXACT_PROC,create,smaps,Pss_Anon,336
EXACT_PROC,create,smaps,Pss_File,995
EXACT_PROC,create,smaps,Pss_Shmem,0
EXACT_PROC,create,smaps,Private_Dirty,392
EXACT_PROC,create,smaps,Anonymous,336
EXACT_PROC,create,io,rchar,13781
EXACT_PROC,create,io,wchar,54762
EXACT_PROC,create,io,read_bytes,0
EXACT_PROC,create,io,write_bytes,126976
SQLITE_LIVE,seed,2179912,2269152
SQLITE_CACHE,seed,2102832
EXACT_PROC,seed,status,VmHWM,5324
EXACT_PROC,seed,status,VmRSS,5324
EXACT_PROC,seed,status,RssAnon,2708
EXACT_PROC,seed,status,RssFile,2616
EXACT_PROC,seed,status,RssShmem,0
EXACT_PROC,seed,smaps,Rss,5324
EXACT_PROC,seed,smaps,Pss,4611
EXACT_PROC,seed,smaps,Pss_Anon,2708
EXACT_PROC,seed,smaps,Pss_File,1903
EXACT_PROC,seed,smaps,Pss_Shmem,0
EXACT_PROC,seed,smaps,Private_Dirty,3660
EXACT_PROC,seed,smaps,Anonymous,2708
EXACT_PROC,seed,io,rchar,150919
EXACT_PROC,seed,io,wchar,644987518
EXACT_PROC,seed,io,read_bytes,20480
EXACT_PROC,seed,io,write_bytes,509730816
SQLITE_LIVE,steady,2179912,2269152
SQLITE_CACHE,steady,2102832
EXACT_PROC,steady,status,VmHWM,5324
EXACT_PROC,steady,status,VmRSS,5324
EXACT_PROC,steady,status,RssAnon,2708
EXACT_PROC,steady,status,RssFile,2616
EXACT_PROC,steady,status,RssShmem,0
EXACT_PROC,steady,smaps,Rss,5324
EXACT_PROC,steady,smaps,Pss,4611
EXACT_PROC,steady,smaps,Pss_Anon,2708
EXACT_PROC,steady,smaps,Pss_File,1903
EXACT_PROC,steady,smaps,Pss_Shmem,0
EXACT_PROC,steady,smaps,Private_Dirty,3660
EXACT_PROC,steady,smaps,Anonymous,2708
EXACT_PROC,steady,io,rchar,173385
EXACT_PROC,steady,io,wchar,644988502
EXACT_PROC,steady,io,read_bytes,20480
EXACT_PROC,steady,io,write_bytes,509730816
SQLITE_LIVE,verify,2179912,2269152
SQLITE_CACHE,verify,2102832
EXACT_PROC,verify,status,VmHWM,5324
EXACT_PROC,verify,status,VmRSS,5324
EXACT_PROC,verify,status,RssAnon,2708
EXACT_PROC,verify,status,RssFile,2616
EXACT_PROC,verify,status,RssShmem,0
EXACT_PROC,verify,smaps,Rss,5324
EXACT_PROC,verify,smaps,Pss,4611
EXACT_PROC,verify,smaps,Pss_Anon,2708
EXACT_PROC,verify,smaps,Pss_File,1903
EXACT_PROC,verify,smaps,Pss_Shmem,0
EXACT_PROC,verify,smaps,Private_Dirty,3660
EXACT_PROC,verify,smaps,Anonymous,2708
EXACT_PROC,verify,io,rchar,10165515
EXACT_PROC,verify,io,wchar,644989271
EXACT_PROC,verify,io,read_bytes,20480
EXACT_PROC,verify,io,write_bytes,509730816
SQLITE_LIVE,close,0,2269152
EXACT_PROC,close,status,VmHWM,5248
EXACT_PROC,close,status,VmRSS,3112
EXACT_PROC,close,status,RssAnon,1420
EXACT_PROC,close,status,RssFile,1692
EXACT_PROC,close,status,RssShmem,0
EXACT_PROC,close,smaps,Rss,3112
EXACT_PROC,close,smaps,Pss,2399
EXACT_PROC,close,smaps,Pss_Anon,1420
EXACT_PROC,close,smaps,Pss_File,979
EXACT_PROC,close,smaps,Pss_Shmem,0
EXACT_PROC,close,smaps,Private_Dirty,1444
EXACT_PROC,close,smaps,Anonymous,1420
EXACT_PROC,close,io,rchar,10167505
EXACT_PROC,close,io,wchar,644990055
EXACT_PROC,close,io,read_bytes,20480
EXACT_PROC,close,io,write_bytes,509730816
```
### 131072/reopen
```csv
SQLITE_LIVE,baseline,0,0
EXACT_PROC,baseline,status,VmHWM,1060
EXACT_PROC,baseline,status,VmRSS,1060
EXACT_PROC,baseline,status,RssAnon,160
EXACT_PROC,baseline,status,RssFile,900
EXACT_PROC,baseline,status,RssShmem,0
EXACT_PROC,baseline,smaps,Rss,1080
EXACT_PROC,baseline,smaps,Pss,408
EXACT_PROC,baseline,smaps,Pss_Anon,160
EXACT_PROC,baseline,smaps,Pss_File,248
EXACT_PROC,baseline,smaps,Pss_Shmem,0
EXACT_PROC,baseline,smaps,Private_Dirty,184
EXACT_PROC,baseline,smaps,Anonymous,160
EXACT_PROC,baseline,io,rchar,7671
EXACT_PROC,baseline,io,wchar,0
EXACT_PROC,baseline,io,read_bytes,0
EXACT_PROC,baseline,io,write_bytes,0
SQLITE_LIVE,reopen,155312,162272
SQLITE_CACHE,reopen,9512
EXACT_PROC,reopen,status,VmHWM,2060
EXACT_PROC,reopen,status,VmRSS,2060
EXACT_PROC,reopen,status,RssAnon,328
EXACT_PROC,reopen,status,RssFile,1732
EXACT_PROC,reopen,status,RssShmem,0
EXACT_PROC,reopen,smaps,Rss,2060
EXACT_PROC,reopen,smaps,Pss,1347
EXACT_PROC,reopen,smaps,Pss_Anon,328
EXACT_PROC,reopen,smaps,Pss_File,1019
EXACT_PROC,reopen,smaps,Pss_Shmem,0
EXACT_PROC,reopen,smaps,Private_Dirty,480
EXACT_PROC,reopen,smaps,Anonymous,328
EXACT_PROC,reopen,io,rchar,61348292
EXACT_PROC,reopen,io,wchar,694
EXACT_PROC,reopen,io,read_bytes,0
EXACT_PROC,reopen,io,write_bytes,126976
SQLITE_LIVE,steady,155312,162272
SQLITE_CACHE,steady,31272
EXACT_PROC,steady,status,VmHWM,2068
EXACT_PROC,steady,status,VmRSS,2068
EXACT_PROC,steady,status,RssAnon,328
EXACT_PROC,steady,status,RssFile,1740
EXACT_PROC,steady,status,RssShmem,0
EXACT_PROC,steady,smaps,Rss,2068
EXACT_PROC,steady,smaps,Pss,1355
EXACT_PROC,steady,smaps,Pss_Anon,328
EXACT_PROC,steady,smaps,Pss_File,1027
EXACT_PROC,steady,smaps,Pss_Shmem,0
EXACT_PROC,steady,smaps,Private_Dirty,480
EXACT_PROC,steady,smaps,Anonymous,328
EXACT_PROC,steady,io,rchar,61370745
EXACT_PROC,steady,io,wchar,1369
EXACT_PROC,steady,io,read_bytes,0
EXACT_PROC,steady,io,write_bytes,126976
SQLITE_LIVE,verify,1459024,1459024
SQLITE_CACHE,verify,1389096
EXACT_PROC,verify,status,VmHWM,3348
EXACT_PROC,verify,status,VmRSS,3348
EXACT_PROC,verify,status,RssAnon,1608
EXACT_PROC,verify,status,RssFile,1740
EXACT_PROC,verify,status,RssShmem,0
EXACT_PROC,verify,smaps,Rss,3348
EXACT_PROC,verify,smaps,Pss,2635
EXACT_PROC,verify,smaps,Pss_Anon,1608
EXACT_PROC,verify,smaps,Pss_File,1027
EXACT_PROC,verify,smaps,Pss_Shmem,0
EXACT_PROC,verify,smaps,Private_Dirty,1760
EXACT_PROC,verify,smaps,Anonymous,1608
EXACT_PROC,verify,io,rchar,62650671
EXACT_PROC,verify,io,wchar,2115
EXACT_PROC,verify,io,read_bytes,0
EXACT_PROC,verify,io,write_bytes,126976
SQLITE_LIVE,close,0,1459024
EXACT_PROC,close,status,VmHWM,3200
EXACT_PROC,close,status,VmRSS,2076
EXACT_PROC,close,status,RssAnon,456
EXACT_PROC,close,status,RssFile,1620
EXACT_PROC,close,status,RssShmem,0
EXACT_PROC,close,smaps,Rss,2076
EXACT_PROC,close,smaps,Pss,1363
EXACT_PROC,close,smaps,Pss_Anon,456
EXACT_PROC,close,smaps,Pss_File,907
EXACT_PROC,close,smaps,Pss_Shmem,0
EXACT_PROC,close,smaps,Private_Dirty,480
EXACT_PROC,close,smaps,Anonymous,456
EXACT_PROC,close,io,rchar,62652645
EXACT_PROC,close,io,wchar,2881
EXACT_PROC,close,io,read_bytes,0
EXACT_PROC,close,io,write_bytes,126976
```
### 131072/seed
```csv
SQLITE_LIVE,baseline,0,0
EXACT_PROC,baseline,status,VmHWM,1060
EXACT_PROC,baseline,status,VmRSS,1060
EXACT_PROC,baseline,status,RssAnon,160
EXACT_PROC,baseline,status,RssFile,900
EXACT_PROC,baseline,status,RssShmem,0
EXACT_PROC,baseline,smaps,Rss,1080
EXACT_PROC,baseline,smaps,Pss,408
EXACT_PROC,baseline,smaps,Pss_Anon,160
EXACT_PROC,baseline,smaps,Pss_File,248
EXACT_PROC,baseline,smaps,Pss_Shmem,0
EXACT_PROC,baseline,smaps,Private_Dirty,184
EXACT_PROC,baseline,smaps,Anonymous,160
EXACT_PROC,baseline,io,rchar,7671
EXACT_PROC,baseline,io,wchar,0
EXACT_PROC,baseline,io,read_bytes,0
EXACT_PROC,baseline,io,write_bytes,0
SQLITE_LIVE,create,159368,167200
SQLITE_CACHE,create,31272
EXACT_PROC,create,status,VmHWM,2044
EXACT_PROC,create,status,VmRSS,2044
EXACT_PROC,create,status,RssAnon,336
EXACT_PROC,create,status,RssFile,1708
EXACT_PROC,create,status,RssShmem,0
EXACT_PROC,create,smaps,Rss,2044
EXACT_PROC,create,smaps,Pss,1331
EXACT_PROC,create,smaps,Pss_Anon,336
EXACT_PROC,create,smaps,Pss_File,995
EXACT_PROC,create,smaps,Pss_Shmem,0
EXACT_PROC,create,smaps,Private_Dirty,392
EXACT_PROC,create,smaps,Anonymous,336
EXACT_PROC,create,io,rchar,13781
EXACT_PROC,create,io,wchar,54762
EXACT_PROC,create,io,read_bytes,0
EXACT_PROC,create,io,write_bytes,126976
SQLITE_LIVE,seed,2179504,2264568
SQLITE_CACHE,seed,2102824
EXACT_PROC,seed,status,VmHWM,4504
EXACT_PROC,seed,status,VmRSS,4504
EXACT_PROC,seed,status,RssAnon,2688
EXACT_PROC,seed,status,RssFile,1816
EXACT_PROC,seed,status,RssShmem,0
EXACT_PROC,seed,smaps,Rss,4504
EXACT_PROC,seed,smaps,Pss,3791
EXACT_PROC,seed,smaps,Pss_Anon,2688
EXACT_PROC,seed,smaps,Pss_File,1103
EXACT_PROC,seed,smaps,Pss_Shmem,0
EXACT_PROC,seed,smaps,Private_Dirty,2840
EXACT_PROC,seed,smaps,Anonymous,2688
EXACT_PROC,seed,io,rchar,15749
EXACT_PROC,seed,io,wchar,62295758
EXACT_PROC,seed,io,read_bytes,0
EXACT_PROC,seed,io,write_bytes,65695744
SQLITE_LIVE,steady,2179504,2264568
SQLITE_CACHE,steady,2102824
EXACT_PROC,steady,status,VmHWM,4504
EXACT_PROC,steady,status,VmRSS,4504
EXACT_PROC,steady,status,RssAnon,2688
EXACT_PROC,steady,status,RssFile,1816
EXACT_PROC,steady,status,RssShmem,0
EXACT_PROC,steady,smaps,Rss,4504
EXACT_PROC,steady,smaps,Pss,3791
EXACT_PROC,steady,smaps,Pss_Anon,2688
EXACT_PROC,steady,smaps,Pss_File,1103
EXACT_PROC,steady,smaps,Pss_Shmem,0
EXACT_PROC,steady,smaps,Private_Dirty,2840
EXACT_PROC,steady,smaps,Anonymous,2688
EXACT_PROC,steady,io,rchar,30013
EXACT_PROC,steady,io,wchar,62296462
EXACT_PROC,steady,io,read_bytes,0
EXACT_PROC,steady,io,write_bytes,65695744
SQLITE_LIVE,verify,2179504,2264568
SQLITE_CACHE,verify,2102824
EXACT_PROC,verify,status,VmHWM,4504
EXACT_PROC,verify,status,VmRSS,4504
EXACT_PROC,verify,status,RssAnon,2688
EXACT_PROC,verify,status,RssFile,1816
EXACT_PROC,verify,status,RssShmem,0
EXACT_PROC,verify,smaps,Rss,4504
EXACT_PROC,verify,smaps,Pss,3791
EXACT_PROC,verify,smaps,Pss_Anon,2688
EXACT_PROC,verify,smaps,Pss_File,1103
EXACT_PROC,verify,smaps,Pss_Shmem,0
EXACT_PROC,verify,smaps,Private_Dirty,2840
EXACT_PROC,verify,smaps,Anonymous,2688
EXACT_PROC,verify,io,rchar,1199349
EXACT_PROC,verify,io,wchar,62297219
EXACT_PROC,verify,io,read_bytes,0
EXACT_PROC,verify,io,write_bytes,65695744
SQLITE_LIVE,close,0,2264568
EXACT_PROC,close,status,VmHWM,4480
EXACT_PROC,close,status,VmRSS,3112
EXACT_PROC,close,status,RssAnon,1420
EXACT_PROC,close,status,RssFile,1692
EXACT_PROC,close,status,RssShmem,0
EXACT_PROC,close,smaps,Rss,3112
EXACT_PROC,close,smaps,Pss,2399
EXACT_PROC,close,smaps,Pss_Anon,1420
EXACT_PROC,close,smaps,Pss_File,979
EXACT_PROC,close,smaps,Pss_Shmem,0
EXACT_PROC,close,smaps,Private_Dirty,1444
EXACT_PROC,close,smaps,Anonymous,1420
EXACT_PROC,close,io,rchar,1201328
EXACT_PROC,close,io,wchar,62297990
EXACT_PROC,close,io,read_bytes,0
EXACT_PROC,close,io,write_bytes,65695744
```
## Stack ownership diagnostics (different binary, separate from RSS/time)
Only phase-cut backing stack provenance. Do not add Stack views or geometry over Global.
Same-run Global requested live 196,545,457 B before query and 1,838 B after DB drop. The native Heaptrack phase cuts captured 196,544,433 and 814 B respectively (exact 1,024 B difference at both cuts). Durable birth stacks 70,666,408 B, including disjoint precise ancestry totals decode_carrier 32,505,856 B, enclosing Carrier mutation/effect decode with no decode_carrier frame 12,599,296 B, and decoded intent mutation 15,859,712 B. These are provenance amounts at the cut, not structural ownership or extra bytes added over Global.
- close.latest-live.folded SHA256 87a387b65f37e1d272752393dfdcb91fefff262419fc0c6dd7c0c9d447ba1e06; folded stack evidence remains separate from production source.
- reopen.latest-live.folded SHA256 09f17d1ba648a2aef248f2f88e829fcb98d2741501dcaf891d285dd21c88421e; folded stack evidence remains separate from production source.
Heaptrack birth-stack attribution at intentional configured phase cut. The tool calls truly live process allocations “leaked” because the fixture deliberately exits at that barrier; use the actual drop and Global census to distinguish lifetime/retention. A stack is placed in exactly one first-matching group; unknown ancestry is not assigned. Never add these to Global or exact geometry.
| Stack-provenance group | Pre-query traced live B | Post-drop traced live B |
|---|---:|---:|
| B1 physical index / class / posting provenance | 71,093,755 | 0 |
| History / exact snapshot transition provenance | 24,300,144 | 0 |
| Nonrelation and identity model provenance | 12,646,576 | 0 |
| Durable record / decode / journal provenance | 70,666,408 | 0 |
| Other or unsymbolized provenance | 17,837,550 | 814 |
| All captured C allocator trace stacks | 196,544,433 | 814 |

## Isolated forward receipt R&D (not deployed)
First isolated c1719 compile failed E0599 (private persistent map constructor used new rather than default); fixed. The first running fixture then had an invalid assumption that physical GROUP necessarily sets optional semantic formation metadata. It failed before calling the detached reader. Corrected the test to check the actual authenticated physical GROUP envelope, requiring the exact first PREPARE and final COMMIT LSN to enclose both members and the actual group kind. Both first failures are retained and no path is promoted unless the corrected evidence passes.
c1719 current read-side proof 0; original subset statuses ['c1719-cont1092_extent_presealed.exit:0', 'c1719-cont1153_reprepare_seeded.exit:0', 'c1719-cont1715_one_pinned_epoch.exit:0', 'c1719-cont1716_exact_receipt_epoch.exit:0', 'c1719-cont1716_exact_receipt_epoch.initial.exit:101', 'c1719-extent-writer-flock-abort.exit:130', 'c1719-proof.exit:0', 'c1719-proof.initial.exit:101']. The detached owner spans ordinary/atomic group in earlier drafts and adds covered in-file replace/carried/extent forms, attempting original projection and authenticating the exact referenced bytes. Checkpoint-sourced PREPARE origin still has no bounded detached owner. No changes were selected from c1719.
c1720 compact admitted-seed linkage proof 0; original subset statuses ['c1720-cont1092_extent_presealed.exit:0', 'c1720-cont1153_reprepare_seeded.exit:0', 'c1720-cont1715_one_pinned_epoch.exit:0', 'c1720-cont1716_exact_receipt_epoch.exit:0', 'c1720-proof.exit:0', 'c1720-proof.initial.exit:1']. This separate variant pins one previously checked canonical raw seed owner and does not keep a second decoded seed graph solely for read-side indexing. Not a production path or a RAM gain claim.
c1721 persistent per-COMMIT receipt locator proof 0 (not selected). Capture must clone sealed index roots rather than reconstruct an all-history index on every reader request or commit group.
Current exact phase statuses: {'c1726-check': '0', 'c1726-proof': '0', 'c1726-cont1722_sealed_receipt_survives': '0', 'c1726-cont1724_public_native_tail_evidence': '0', 'c1726-cont1721_incremental_receipt_location': '0', 'c1726-cont1092_extent_presealed': '0', 'c1726-cont1153_reprepare_seeded': '0', 'c1727-entry-build': '0', 'c1727-scalar-sqlite': '0', 'c1727-gamma-sqlite': '0', 'c1727-scalar-previous': '0', 'c1727-gamma-previous': '0', 'c1728-check': '0', 'c1729-proof': '101', 'c1731-check': '0', 'c1731-proof': '0', 'c1733-check': '0', 'c1736-check': '101', 'c1736-entry-build': 'pending'}; c1731 exact per-test statuses: {'c1731-check.exit': '0', 'c1731-check.initial.exit': '101', 'c1731-cont1153_reprepare_seeded.exit': '0', 'c1731-cont1721_incremental_receipt_location.exit': '0', 'c1731-cont1722_sealed_receipt_survives.exit': '0', 'c1731-cont1724_public_native_tail_evidence.exit': '0', 'c1731-cont1730_compact_commit_tape.exit': '0', 'c1731-cont1731_cold_compact_wal.exit': '0', 'c1731-cont1731_cold_compact_wal.initial.exit': '101', 'c1731-proof.exit': '0', 'c1731-proof.initial.exit': '101'}.
c1726 detaches a real single-file authenticated receipt from all expanded receipt/Carrier/row owners. The tested writer reopens and rotates while a historical shared OFD lease is held. In-place compaction defers while the lease is held, and actually shrinks after its release. This is not a solution to keeping the live DB compactable if its persistent receipt references indefinitely hold an old-generation lease; generation handoff still needs verification/design.
Staged c1727 threads the resulting exact sealed owner into cold relation-transition history; c1728 extends it through the carrier history index, not the underlying WAL or source store. Neither establishes the complete retained savings or exact #14 cold materialization admission. A decode on a payload path before its history limit has been checked must not ship.
c1732 draft adds admitted raw per-relation endpoint counts so fixed historical quotients can preserve the saturated old bound without receipt materialization; variable payload budget is still open, and c1732 has no passing check here. Its source is not included in the selected code.
c1733/C1734 are draft-only work after the c1731 source: live fresh-store WAL retirement hook, and an admitted transport budget with distinct physical frame/extent/seed classes. Neither has a full runtime result or establishes an allocation cap.
c1735/c1736 explicitly rebase the receipt-only delta onto c1711 in a three-way merge. No conflicts; verified 5,346 unchanged out of 5,370 canonical source files present, only 24 intended Rust-file changes. The model roster/allocator/security source is byte-identical to c1711. Optional c1736 overlay applies with patch --dry-run to unmodified c1711. See exact check/build statuses. Do not select or reuse c1727 numerics as a measurement of this rebased candidate.
Lower c1729 adds exact admitted PREPARE envelope and receipt in a single positional authentication. c1730 adds ordered commit-ID pages shared from live publish to frozen tape; c1731 exercises compact native state as a real writer, not merely a standalone translated receipt. Each exact test status below its own candidate applies only to the lower layer; no lower owner cut counts as runtime gain until product integration.
First c1727 release build failed on two shared-file edits caused by development hardlinks. The copy boundaries were isolated, 5,370 available source files verified byte-for-byte against immutable c1711, and both baseline release hashes verified; neither published c1711 ZIP nor binaries changed. The first c1728 check and c1729 test-only compiler errors are retained separately with their nonzero exit codes.
Staged c1727 first 31×2 wall times **not comparable**: 2026-12-03T21:44:09Z–2026-12-03T21:44:20Z overlapped c1731 compile/test starting 2026-12-03T21:49:20Z. A separate reduced exact public matrix clean rerun is scheduled after process exit. Do not mix these early successful oracles with production comparison.
### Staged nonproduction scalar source boundary (native wait4; recheck clean timing separately)
| run | n | phase | exit | strict data oracle | RSS HWM KiB | wall s (not compared if compile overlapped) | SHA256 |
|---|---:|---|---|---|---:|---:|---|
| large-owner-c1711 | 1000000 | reopen | 0 | True | 1672388 | 41.945 | 79b0f533959f46f0354428b36fce03a6f89acafc4f7c1a119eaca42e2683eeaa |
| large-owner-c1711 | 1000000 | seed | 0 | True | 1669684 | 73.391 | c528ea8d5ebdfe95a980b985ae5b53ddafc24c4e146422a570b2bfcaefbe165d |
| large-owner-c1711 | 131072 | reopen | 0 | True | 234584 | 3.676 | 5c58b9edde1914712e35e8a430ae3e8f7eba821aab6f01ba80d0e6e7ad6f8085 |
| large-owner-c1711 | 131072 | seed | 0 | True | 235064 | 8.131 | 85e86c1e53e5c5626d71392e67961d30cf8a0db88889c7f63cdf902c61918fa1 |
| large-owner-c1711 | 32768 | reopen | 0 | True | 73432 | 1.152 | 32608e6ba690f68d4d691984b2fd3c808d2a9443dd6dae1bcc4799adcf9afdcc |
| large-owner-c1711 | 32768 | seed | 0 | True | 74060 | 1.356 | 4c55ad6169c5cf09b6118c5bb87a10bb73cd5a5d0d03be91f49a5731fdb6ae5e |
| large-owner-c1711 | 4096 | reopen | 0 | True | 26376 | 0.141 | 74a43ce5c54fe3ab4f2b675bda6fbf16d4dcf61943e81a1971128798396b25ac |
| large-owner-c1711 | 4096 | seed | 0 | True | 27328 | 0.247 | f10844f9e5e348013f696e334f6ac35c2cfb2afb5cd36719b645a37fb4bf8e78 |
| large-owner-c1727 | 1000000 | reopen | 0 | True | 1773180 | 44.999 | b87477635025d6f7c6f5cfbe120ad850d1e1ceeabc3e4dc0fc8642e4aed819f6 |
| large-owner-c1727 | 1000000 | seed | 0 | True | 1755040 | 78.502 | bcec5dc63ed6906f41b3111bf2d1d4632053e8f7d6ad6b4831ab1afd34a78c79 |
| large-owner-c1727 | 131072 | reopen | 0 | True | 247508 | 3.481 | 89bd58e14def46ce2ccc6effb662af2f0fc62ea532ceff7acea5931773fba9cd |
| large-owner-c1727 | 131072 | seed | 0 | True | 245756 | 8.032 | b2d2280ba3dd3caf0f1675c68b429d839ad5298053624f3ff55652db312b9fa1 |
| large-owner-c1727 | 32768 | reopen | 0 | True | 76448 | 1.129 | c669bc153e6d5514e81051754606f531308f01abe4a63ee914a42422e5962b6d |
| large-owner-c1727 | 32768 | seed | 0 | True | 76660 | 1.301 | e15491378fea060a5bcf931f62fbd4d0ee163edc79f846e032db53d51e137ac9 |
| large-owner-c1727 | 4096 | reopen | 0 | True | 26664 | 0.155 | 81981dc60d8f8a544e39f8867c1156687cc7c14d309bdd65495c24589f26f83d |
| large-owner-c1727 | 4096 | seed | 0 | True | 27004 | 0.213 | d65bf694ede37412a9f2ae2aff2140073c276c3bc32efae9b358bc7be9b836a2 |
| large-sqlite | 1000000 | reopen | 0 | True | 4736 | 0.320 | d04c49a39adbeb5545e82cd023ea53b190755ed9636bceacf108bac9d21b9c7c |
| large-sqlite | 1000000 | seed | 0 | True | 5248 | 13.119 | 0e99ae83aa9ddb518d3d057810d440b6c42bf6137f70db1ca8b50aaf0fab793d |
| large-sqlite | 131072 | reopen | 0 | True | 3200 | 0.181 | c1dba59d278da5de24f1f2c6a565664d66360d86545d2a8179dc51d5667ff37f |
| large-sqlite | 131072 | seed | 0 | True | 4480 | 2.085 | 809df51a6a22f1d22448d7c5b8c078cbef31b3f7ca476d2cbb9dd33c04ac72e7 |
| large-sqlite | 32768 | reopen | 0 | True | 2048 | 0.111 | 14a0800aaba7ad6d801adb71a4e3930461aa2fe0b6e6ba62ac1b11423167cadb |
| large-sqlite | 32768 | seed | 0 | True | 4096 | 0.870 | 39af181d5acf34be03de2ba5d1c4efffa494f7ee0c879d5d66321a1f29ecec1a |
| large-sqlite | 4096 | reopen | 0 | True | 1792 | 0.106 | 09cfd6f3ae04c2acaa5381ccdee76619765de0a7761a4f293c60ada0b11dbbb8 |
| large-sqlite | 4096 | seed | 0 | True | 2176 | 0.169 | f9196c8aefaed7661cb0bfa2a350cc42f6016662f056fd2b969758cb7ef7780f |
The staged 1M cold reopen high-water was 1,773,180 KiB versus fresh c1711 1,672,388 KiB, a **+98.4 MiB non-improvement**. The prototype branch independently reverts the c1711 model-roster sharing, so this is not attributable to receipt ownership alone. That invalidates this as an isolated speed or memory claim. It does not change the immutable c1711 source or baseline. No exhaustive or allocator live census for c1727 is claimed.
Clean staged c1727 31×2 exit statuses: {'scalar-sqlite': '0', 'gamma-sqlite': '0', 'scalar-previous': '0', 'gamma-previous': '0'}.
Exact clean window 2026-12-03T21:49:07Z–2026-12-03T21:49:17Z. Compound staged candidate versus SQLite (its prototype base predates model-roster sharing in c1711, independently verified from source diff): medians ≤1.5× 17/31 and ≤3× 26/31; all four pairs 6/31 and 12/31. Do not select: both reopen operations and Scalar historical point are slower than exact c1711 in the paired run; tail does not meet the SQLite gate.
### Fresh clean staged c1727 matrix (not selected)
| op | c1727 vs SQLite [pair range] | c1727 vs exact c1711 [pair range] |
|---|---:|---:|
| Γ/Bag historical admission | 0.049× [0.023–0.065] | 2.083× [1.528–14.232] |
| Γ/Bag historical right | 0.990× [0.552–3.605] | 1.107× [1.084–1.214] |
| Γ/Bag historical left | 0.752× [0.091–0.800] | 1.044× [0.807–1.078] |
| Γ/Bag receipts | 1.354× [0.943–21.769] | 1.638× [1.131–2.689] |
| Delta | 0.955× [0.868–20.992] | 1.108× [1.079–1.265] |
| Γ/Bag final antijoin | 1.326× [1.275–4.234] | 1.083× [1.056–1.466] |
| Γ/Bag seed | 0.759× [0.741–0.882] | 1.120× [0.994–1.253] |
| Γ/Bag historical join | 1.643× [1.396–1.709] | 1.171× [1.046–1.800] |
| Γ/Bag left scan | 1.205× [1.050–1.214] | 1.086× [1.022–7.608] |
| Γ/Bag final join | 1.647× [1.587–1.831] | 1.216× [1.080–4.002] |
| History | 0.932× [0.877–4.479] | 0.947× [0.897–1.591] |
| Γ/Bag right scan | 1.710× [0.990–2.365] | 1.106× [0.904–2.845] |
| Γ/Bag historical antijoin | 1.512× [1.099–4.942] | 1.177× [0.980–1.673] |
| Γ/Bag join | 1.543× [1.530–1.751] | 1.088× [1.042–2.393] |
| Retry | 1.385× [1.208–34.643] | 1.136× [1.049–1.341] |
| Γ/Bag antijoin | 1.369× [1.195–1.434] | 1.088× [1.031–4.325] |
| Delete | 1.472× [1.387–7.725] | 1.127× [1.024–1.218] |
| Γ/Bag mixed transaction | 1.147× [1.026–1.392] | 1.090× [1.048–8.091] |
| Insert | 1.362× [1.276–8.844] | 1.082× [1.032–1.335] |
| Update | 1.376× [1.247–7.739] | 1.088× [1.011–2.280] |
| Scalar mixed transaction | 1.453× [1.250–8.997] | 1.066× [0.960–1.732] |
| Redo | 1.697× [1.466–6.964] | 1.122× [0.983–1.210] |
| Inverse | 1.586× [1.119–8.330] | 1.163× [1.133–1.324] |
| Ordered top with ties | 0.850× [0.753–2.795] | 1.025× [0.995–1.093] |
| Filter | 2.179× [1.879–11.044] | 1.043× [0.997–1.404] |
| Scalar seed | 1.769× [1.560–1.817] | 0.999× [0.971–2.405] |
| Point | 4.341× [3.898–110.764] | 1.151× [0.859–4.343] |
| Watch init | 4.950× [4.581–6.116] | 1.188× [1.012–5.350] |
| Γ/Bag reopen | 24.355× [17.556–25.614] | 1.426× [1.312–10.999] |
| Historical point | 40.744× [18.774–288.303] | 1.747× [1.233–4.594] |
| Scalar reopen | 46.331× [42.068–204.010] | 1.289× [1.250–1.570] |
Raw clean summary identities: {'c1727-clean-previous/gamma/summary.json': '5428080ababbb0937e4df0e076a461663dee97b172006a1465a417fe6393fa24', 'c1727-clean-previous/scalar/summary.json': '3afba45a53be24ceee9dae0ad24e83b71736b47102a7ec18150e5f3e1fd0e0e8', 'c1727-clean-sqlite/gamma/summary.json': 'ccf97294712db8c8f0d97be32a9971b9d60b76dfe9eb514b32caa1e773a4cfc4', 'c1727-clean-sqlite/scalar/summary.json': 'b54b15cdc4192734b7904ebe5b0d96575b07b6bd1a8a73d10f87a43973358c2a'}.
c1727 exact public 31×2 staged timing recorded (not selected and not used for prior-CONT results). Raw summary identities: {'c1727-sqlite/gamma/summary.json': '5bb4a9ff6fcd12fe0997a3648fcfc5b9ef198903c2829bcdd9924c4edd4af849', 'c1727-sqlite/scalar/summary.json': '3af292dad71528f7f03ae3bb44470857181b31f5e8aa589b462b6fde7760a4ec'}; {'c1727-previous/gamma/summary.json': '2af9f1dbe7d1e6eeaf0f30c01321a715e3ca5fc09fa89fdfc41d93e2d2d74fad', 'c1727-previous/scalar/summary.json': '8d02f147eeeb3969bd4f50088257372ac0af32a23bbe37e7d8401e83012eeace'}
