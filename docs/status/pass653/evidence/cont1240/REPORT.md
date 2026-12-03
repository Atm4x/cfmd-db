# CONT1240 — scoped Rank probe layout admission and independent cold pruning

Canonical input CONT1239 B, canonical output CONT1240 B. Observed UTC start approximately 2026-12-02T02:43:42+00:00, evidence cutoff 2026-12-02T03:06:27.111744+00:00, elapsed 0:22:45.111744 (packaging excluded). Input manifest 5256 entries checked. Rust 1.100.0 offline locked, check -j2 / test -j1 under 4 GiB; CARGO_PROFILE_TEST_DEBUG=0, CARGO_PROFILE_TEST_CODEGEN_UNITS=256, CARGO_INCREMENTAL=0. Plan feature allocation-probe enabled. No cap raises, formats, SQL/fallback or extra permanent owner. PASS653 6/7; ZDM 15/17; I strict 2/10; H scoped 5/10. #14 scoped progress, #17 production unchanged.

## Production cut

Hot Rank mass contraction uses private consuming persistent ordered maps. Coordinate vectors in inner map keys are Arc-backed so branch separators share backing. Source-derived reservation envelope uses remaining logical terms (each emission charged), max coordinate widths, sum of input-role bit lengths, and private insertion height bounds. Product of subtree cardinalities bounds each coefficient; reserve limbs before insertion, reject a carry beyond reserved capacity before mutation. Temporary products account for left clone plus m+n limbs. Checked layout reserves recursive prefix/merge vectors, map paths, coefficient/Arc/vector backing and overlapping child messages before use; retire child maps after last tree consumer. Existing rank ledger now maintains nested scope live overlap, returns errors without publication. No fixed arbitrary byte cap was introduced for data; explicit optional Rank cap is exercised by the oracle, not wired to migration-wide byte policy. Structural requested total is conservative reservation accounting, not measured malloc traffic. Map layout bound excludes nested K/V backing (accounted separately on scoped path), allocator bookkeeping and unrelated owners. Persistent test checks 8192 permuted inserts against ordered reference and page invariants. Exact arithmetic test checks insufficient capacity leaves old value unchanged. Independent cold fresh fold for Rank fixes requested output class and skips Raw/Order witness work; normal cold fold unchanged. No cold memory-bound claim.

## Candidate decisions

A query check/build succeeded; prior 404 unit tests passed, one new test failed because right Scan selected ordinary graph (zero Rank peak). A rejected. First B combined test build failed on new persistent test helper type mismatch (u64 vs i32), fixed test fixture; no production changes from this correction. B edge test uses two factorized operands, signed removal of blocker and exact pinned/delta identity. B full plan check covers production and full harness with allocation-probe. Plan scoped registration used only for test linking; harness restored byte-for-byte before packaging. The new edge admission oracle is independently tested, no broad gate promotion.

## Changed source files (input manifest comparison)

- `crates/kernel-exact/src/lib.rs`
- `crates/kernel-persistent/src/ordered.rs`
- `crates/kernel-query/src/differential_program/ordered_occurrence1105.rs`
- `crates/kernel-query/src/differential_program/tree_group1216.rs`
- `crates/kernel-query/src/parts/relational_tests.rs`
- `crates/kernel-query/src/rel_eval_group1216.rs`

## Actual build/check exits

- check1240Q: exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 11.49s
- build1240Q: exit 0 — Finished `test` profile [unoptimized] target(s) in 55.28s; Elapsed (wall clock) time (h:mm:ss or m:ss): 0:55.30; Maximum resident set size (kbytes): 1142240; Exit status: 0
- check1240P: exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 47.96s
- build1240BQcompile_error: exit 101 — Elapsed (wall clock) time (h:mm:ss or m:ss): 0:50.30; Maximum resident set size (kbytes): 1140748; Exit status: 101
- build1240BQ: exit 0 — Finished `test` profile [unoptimized] target(s) in 53.73s; Elapsed (wall clock) time (h:mm:ss or m:ss): 0:53.76; Maximum resident set size (kbytes): 1138996; Exit status: 0
- build1240BP: exit 0 — Finished `test` profile [unoptimized] target(s) in 2m 20s; Elapsed (wall clock) time (h:mm:ss or m:ss): 2:20.72; Maximum resident set size (kbytes): 3115616; Exit status: 0

## Actual test exits

- test1240Q: exit not separately recorded — test result: FAILED. 404 passed; 1 failed; 21 ignored; 0 measured; 0 filtered out; finished in 42.34s
- test1240Bedge: exit 0 — CONT1240_RANK_SCRATCH bootstrap_peak=27208 bootstrap_requested=334346992 signed_peak=27208 signed_requested=9345488 exact=true one_byte_short_rejected=true pinned_unchanged=true PASS; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 425 filtered out; finished in 0.21s
- test1240BQ: exit 0 — test result: ok. 405 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 42.14s
- test1240Bkernel_exact: exit 0 — test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
- test1240Bkernel_persistent: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 74 filtered out; finished in 0.02s
- test1240Bcont301_source_certified_successor: exit 0 — test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
- test1240Brnd61_join_count_oracle: exit 0 — test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

The bootstrap requested reservation sum (334,346,992) and signed sum (9,345,488) include repeated upper reservations; neither is actual allocated bytes. Peak layout reserve 27,208 bytes.

## B physical filters

```text
cont1233_compound_project_one_survivor_query exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 608 filtered out; finished in 35.47s
cont1230_rank_one_survivor_query exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 608 filtered out; finished in 31.51s
cont1236_integrated_source_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 608 filtered out; finished in 5.47s
cont1236_integrated_migration_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 608 filtered out; finished in 7.91s
cont1237_group_rolling_writers_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 608 filtered out; finished in 5.50s
cont1115_bootstrap_physical_budget_revokes exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 608 filtered out; finished in 49.25s
cont1228_typed_crossing_tree_rolling_n4096 exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 608 filtered out; finished in 43.13s
cont1232_nonidentical_query_forest_rolling exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 608 filtered out; finished in 32.08s
cont1232_compound_anti_one_survivor_query exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 608 filtered out; finished in 32.94s
cont1234_payload_lease_history exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 608 filtered out; finished in 2.53s
```

### cont1115_bootstrap_physical_budget_revokes

```text
CONT1115_BOOTSTRAP_PHYSICAL mode=0 chunk_bytes=9524874 exact=false writer_completed_before_stage ns=138813326 PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=0 cold_source_and_same_txid_restart PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=1 chunk_bytes=9524874 exact=true writer_completed_before_stage ns=170274720 PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=1 cold_source_and_same_txid_restart PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=2 chunk_bytes=9524874 exact=false writer_completed_before_stage ns=136559369 PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=2 cold_source_and_same_txid_restart PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 608 filtered out; finished in 49.25s
```

### cont1228_typed_crossing_tree_rolling_n4096

```text
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false mode=0 n=4096 mass=17167292415 groups=4 attempts=3 ms=16695.976 PASS
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false mode=1 n=4096 mass=17167292415 groups=4 attempts=3 ms=10368.570 PASS
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false mode=2 n=4096 mass=17167292415 groups=4 attempts=3 ms=12881.253 PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 608 filtered out; finished in 43.13s
```

Allocation-probe feature enabled. Global and domain counters are overlapping diagnostic scopes, not additive or an enforced memory ceiling. Selected phase lines:

```text
CONT1037_PHASE phase=query1216_projected_tree_join alloc=284551 grow=26372 shrink=0 free=280432 bytes=33372272 live_before=20760875 live_after=21753259 failures=0 elapsed_ns=222210646 peak=22425498
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=persistent elapsed_ns=222210646 alloc=68407 grow=1794 shrink=0 free=66437 requested=11962376 adopted=0 live_before=3014936 live_after=3841104 peak_absolute=3841656 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=native elapsed_ns=222210646 alloc=122 grow=0 shrink=0 free=77 requested=14672 adopted=0 live_before=1314816 live_after=1319696 peak_absolute=1758304 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=value elapsed_ns=222210646 alloc=61439 grow=24574 shrink=0 free=61385 requested=10420080 adopted=0 live_before=2563200 live_after=2570304 peak_absolute=3415168 failures=0
CONT1037_PHASE phase=query1216_projected_tree_join alloc=297863 grow=26372 shrink=0 free=293741 bytes=34732712 live_before=21785860 live_after=22778668 failures=0 elapsed_ns=270552358 peak=22781276
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=persistent elapsed_ns=270552358 alloc=68407 grow=1794 shrink=0 free=66437 requested=11962376 adopted=0 live_before=3843152 live_after=4669320 peak_absolute=4669872 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=native elapsed_ns=270552358 alloc=122 grow=0 shrink=0 free=77 requested=14672 adopted=0 live_before=1323408 live_after=1328288 peak_absolute=1758304 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=value elapsed_ns=270552358 alloc=61439 grow=24574 shrink=0 free=61385 requested=10420080 adopted=0 live_before=2572864 live_after=2579968 peak_absolute=3415168 failures=0
CONT1037_PHASE phase=query1216_projected_tree_join alloc=296775 grow=26372 shrink=0 free=292688 bytes=34582072 live_before=22812361 live_after=23803089 failures=0 elapsed_ns=231060464 peak=23805697
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=persistent elapsed_ns=231060464 alloc=68402 grow=1794 shrink=0 free=66437 requested=11961768 adopted=0 live_before=4671368 live_after=5497016 peak_absolute=5497216 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=native elapsed_ns=231060464 alloc=92 grow=0 shrink=0 free=62 requested=11936 adopted=0 live_before=1332000 live_after=1335552 peak_absolute=1758304 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=value elapsed_ns=231060464 alloc=61439 grow=24574 shrink=0 free=61385 requested=10420080 adopted=0 live_before=2582528 live_after=2589632 peak_absolute=3415168 failures=0
CONT1037_PHASE phase=query1216_projected_tree_join alloc=284477 grow=26368 shrink=0 free=280373 bytes=33369872 live_before=23836814 live_after=24828142 failures=0 elapsed_ns=219681946 peak=24830750
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=persistent elapsed_ns=219681946 alloc=68407 grow=1794 shrink=0 free=66437 requested=11962376 adopted=0 live_before=5499064 live_after=6325232 peak_absolute=6325784 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=native elapsed_ns=219681946 alloc=122 grow=0 shrink=0 free=77 requested=14672 adopted=0 live_before=1339264 live_after=1344144 peak_absolute=1758304 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=value elapsed_ns=219681946 alloc=61439 grow=24574 shrink=0 free=61385 requested=10420080 adopted=0 live_before=2592192 live_after=2599296 peak_absolute=3415168 failures=0
CONT1037_PHASE phase=query1216_projected_tree_join alloc=252353 grow=14073 shrink=0 free=248317 bytes=27368032 live_before=24857726 live_after=25839590 failures=0 elapsed_ns=174920808 peak=25842014
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=persistent elapsed_ns=174920808 alloc=72863 grow=1786 shrink=0 free=70887 requested=12259440 adopted=0 live_before=6327280 live_after=7153640 peak_absolute=7154480 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=native elapsed_ns=174920808 alloc=45 grow=0 shrink=0 free=31 requested=2992 adopted=0 live_before=1347312 live_after=1347936 peak_absolute=1758304 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=value elapsed_ns=174920808 alloc=45053 grow=12287 shrink=0 free=45023 requested=5963360 adopted=0 live_before=2601664 live_after=2604976 peak_absolute=3415168 failures=0
CONT1037_PHASE phase=query1216_projected_tree_join alloc=140 grow=4 shrink=0 free=83 bytes=14944 live_before=22875645 live_after=22882213 failures=0 elapsed_ns=334261 peak=25849302
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=persistent elapsed_ns=334261 alloc=15 grow=0 shrink=0 free=2 requested=2128 adopted=0 live_before=7165144 live_after=7167240 peak_absolute=7167240 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=native elapsed_ns=334261 alloc=38 grow=0 shrink=0 free=30 requested=6144 adopted=0 live_before=1357408 live_after=1358656 peak_absolute=1758304 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=value elapsed_ns=334261 alloc=7 grow=2 shrink=0 free=3 requested=1200 adopted=0 live_before=2605776 live_after=2606336 peak_absolute=3415168 failures=0
CONT1037_PHASE phase=query1216_projected_tree_join alloc=151 grow=4 shrink=0 free=88 bytes=16576 live_before=22885885 live_after=22893301 failures=0 elapsed_ns=168958 peak=25849302
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=persistent elapsed_ns=168958 alloc=15 grow=0 shrink=0 free=2 requested=2128 adopted=0 live_before=7167576 live_after=7169672 peak_absolute=7169672 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=native elapsed_ns=168958 alloc=38 grow=0 shrink=0 free=30 requested=6144 adopted=0 live_before=1358656 live_after=1359904 peak_absolute=1758304 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=value elapsed_ns=168958 alloc=7 grow=2 shrink=0 free=3 requested=1200 adopted=0 live_before=2606336 live_after=2606896 peak_absolute=3415168 failures=0
CONT1037_PHASE phase=query1216_projected_tree_join alloc=490 grow=10 shrink=0 free=351 bytes=47648 live_before=22894413 live_after=22908813 failures=0 elapsed_ns=443641 peak=25849302
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=persistent elapsed_ns=443641 alloc=39 grow=4 shrink=0 free=14 requested=5648 adopted=0 live_before=7170008 live_after=7173688 peak_absolute=7173688 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=native elapsed_ns=443641 alloc=171 grow=0 shrink=0 free=143 requested=22816 adopted=0 live_before=1359904 live_after=1363376 peak_absolute=1758304 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=value elapsed_ns=443641 alloc=9 grow=2 shrink=0 free=1 requested=1552 adopted=0 live_before=2606896 live_after=2608016 peak_absolute=3415168 failures=0
CONT1037_PHASE phase=query1216_projected_tree_join alloc=116 grow=2 shrink=0 free=63 bytes=14016 live_before=22908885 live_after=22915085 failures=0 elapsed_ns=145924 peak=25849302
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=persistent elapsed_ns=145924 alloc=15 grow=0 shrink=0 free=2 requested=2128 adopted=0 live_before=7174024 live_after=7176120 peak_absolute=7176120 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=native elapsed_ns=145924 alloc=38 grow=0 shrink=0 free=30 requested=6144 adopted=0 live_before=1363376 live_after=1364624 peak_absolute=1758304 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=value elapsed_ns=145924 alloc=7 grow=2 shrink=0 free=3 requested=1200 adopted=0 live_before=2607664 live_after=2608224 peak_absolute=3415168 failures=0
CONT1037_PHASE phase=query1216_projected_tree_join alloc=75 grow=1 shrink=0 free=42 bytes=6864 live_before=22914197 live_after=22917613 failures=0 elapsed_ns=104082 peak=25849302
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=persistent elapsed_ns=104082 alloc=12 grow=0 shrink=0 free=0 requested=1840 adopted=0 live_before=7176184 live_after=7178024 peak_absolute=7178024 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=native elapsed_ns=104082 alloc=12 grow=0 shrink=0 free=11 requested=1216 adopted=0 live_before=1364624 live_after=1364672 peak_absolute=1758304 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=value elapsed_ns=104082 alloc=3 grow=1 shrink=0 free=3 requested=416 adopted=0 live_before=2607872 live_after=2607872 peak_absolute=3415168 failures=0
CONT1037_PHASE phase=query1216_projected_tree_join alloc=619 grow=14 shrink=0 free=438 bytes=57152 live_before=23009036 live_after=23027916 failures=0 elapsed_ns=685676 peak=25849302
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=persistent elapsed_ns=685676 alloc=62 grow=4 shrink=0 free=25 requested=9872 adopted=0 live_before=7196624 live_after=7202904 peak_absolute=7202904 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=native elapsed_ns=685676 alloc=204 grow=0 shrink=0 free=166 requested=26048 adopted=0 live_before=1373568 live_after=1378080 peak_absolute=1758304 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=value elapsed_ns=685676 alloc=19 grow=6 shrink=0 free=9 requested=3248 adopted=0 live_before=2613232 live_after=2614560 peak_absolute=3415168 failures=0
CONT1037_PHASE phase=query1216_projected_tree_join alloc=645 grow=14 shrink=0 free=458 bytes=61168 live_before=23030892 live_after=23050628 failures=0 elapsed_ns=569005 peak=25849302
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=persistent elapsed_ns=569005 alloc=62 grow=4 shrink=0 free=25 requested=9872 adopted=0 live_before=7203240 live_after=7209520 peak_absolute=7209520 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=native elapsed_ns=569005 alloc=204 grow=0 shrink=0 free=166 requested=26048 adopted=0 live_before=1378080 live_after=1382592 peak_absolute=1758304 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=value elapsed_ns=569005 alloc=19 grow=6 shrink=0 free=9 requested=3248 adopted=0 live_before=2614384 live_after=2615712 peak_absolute=3415168 failures=0
CONT1037_PHASE phase=query1216_projected_tree_join alloc=559 grow=14 shrink=0 free=400 bytes=56328 live_before=23051044 live_after=23068540 failures=0 elapsed_ns=515567 peak=25849302
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=persistent elapsed_ns=515567 alloc=55 grow=4 shrink=0 free=22 requested=9200 adopted=0 live_before=7209856 live_after=7215512 peak_absolute=7215512 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=native elapsed_ns=515567 alloc=171 grow=0 shrink=0 free=143 requested=22816 adopted=0 live_before=1382592 live_after=1386064 peak_absolute=1758304 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=value elapsed_ns=515567 alloc=19 grow=6 shrink=0 free=11 requested=3248 adopted=0 live_before=2615536 live_after=2616656 peak_absolute=3415168 failures=0
CONT1037_PHASE phase=query1216_projected_tree_join alloc=497 grow=10 shrink=0 free=330 bytes=54288 live_before=23069404 live_after=23087308 failures=0 elapsed_ns=472714 peak=25849302
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=persistent elapsed_ns=472714 alloc=62 grow=4 shrink=0 free=25 requested=9872 adopted=0 live_before=7215848 live_after=7222128 peak_absolute=7222128 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=native elapsed_ns=472714 alloc=204 grow=0 shrink=0 free=166 requested=26048 adopted=0 live_before=1386064 live_after=1390576 peak_absolute=1758304 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=value elapsed_ns=472714 alloc=19 grow=6 shrink=0 free=9 requested=3248 adopted=0 live_before=2616480 live_after=2617808 peak_absolute=3415168 failures=0
CONT1037_PHASE phase=query1216_projected_tree_join alloc=374 grow=6 shrink=0 free=261 bytes=28144 live_before=23087868 live_after=23097988 failures=0 elapsed_ns=369643 peak=25849302
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=persistent elapsed_ns=369643 alloc=57 grow=3 shrink=0 free=23 requested=8080 adopted=0 live_before=7222464 live_after=7227376 peak_absolute=7227408 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=native elapsed_ns=369643 alloc=80 grow=0 shrink=0 free=68 requested=5440 adopted=0 live_before=1390576 live_after=1391120 peak_absolute=1758304 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=value elapsed_ns=369643 alloc=13 grow=3 shrink=0 free=5 requested=1664 adopted=0 live_before=2617632 live_after=2618464 peak_absolute=3415168 failures=0
CONT1037_PHASE phase=query1216_projected_tree_join alloc=284551 grow=26372 shrink=0 free=280432 bytes=33372272 live_before=20757583 live_after=21749967 failures=0 elapsed_ns=215373590 peak=42347162
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=persistent elapsed_ns=215373590 alloc=68407 grow=1794 shrink=0 free=66437 requested=11962376 adopted=0 live_before=3014936 live_after=3841104 peak_absolute=7230112 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=native elapsed_ns=215373590 alloc=122 grow=0 shrink=0 free=77 requested=14672 adopted=0 live_before=1314816 live_after=1319696 peak_absolute=2669656 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=value elapsed_ns=215373590 alloc=61439 grow=24574 shrink=0 free=61385 requested=10420080 adopted=0 live_before=2563200 live_after=2570304 peak_absolute=10294464 failures=0
CONT1037_PHASE phase=query1216_projected_tree_join alloc=297863 grow=26372 shrink=0 free=293741 bytes=34732712 live_before=21782568 live_after=22775376 failures=0 elapsed_ns=237452576 peak=42347162
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=persistent elapsed_ns=237452576 alloc=68407 grow=1794 shrink=0 free=66437 requested=11962376 adopted=0 live_before=3843152 live_after=4669320 peak_absolute=7230112 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=native elapsed_ns=237452576 alloc=122 grow=0 shrink=0 free=77 requested=14672 adopted=0 live_before=1323408 live_after=1328288 peak_absolute=2669656 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=value elapsed_ns=237452576 alloc=61439 grow=24574 shrink=0 free=61385 requested=10420080 adopted=0 live_before=2572864 live_after=2579968 peak_absolute=10294464 failures=0
CONT1037_PHASE phase=query1216_projected_tree_join alloc=296775 grow=26372 shrink=0 free=292688 bytes=34582072 live_before=22809069 live_after=23799797 failures=0 elapsed_ns=240416905 peak=42347162
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=persistent elapsed_ns=240416905 alloc=68402 grow=1794 shrink=0 free=66437 requested=11961768 adopted=0 live_before=4671368 live_after=5497016 peak_absolute=7230112 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=native elapsed_ns=240416905 alloc=92 grow=0 shrink=0 free=62 requested=11936 adopted=0 live_before=1332000 live_after=1335552 peak_absolute=2669656 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=value elapsed_ns=240416905 alloc=61439 grow=24574 shrink=0 free=61385 requested=10420080 adopted=0 live_before=2582528 live_after=2589632 peak_absolute=10294464 failures=0
CONT1037_PHASE phase=query1216_projected_tree_join alloc=284477 grow=26368 shrink=0 free=280373 bytes=33369872 live_before=23833522 live_after=24824850 failures=0 elapsed_ns=215858041 peak=42347162
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=persistent elapsed_ns=215858041 alloc=68407 grow=1794 shrink=0 free=66437 requested=11962376 adopted=0 live_before=5499064 live_after=6325232 peak_absolute=7230112 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=native elapsed_ns=215858041 alloc=122 grow=0 shrink=0 free=77 requested=14672 adopted=0 live_before=1339264 live_after=1344144 peak_absolute=2669656 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=value elapsed_ns=215858041 alloc=61439 grow=24574 shrink=0 free=61385 requested=10420080 adopted=0 live_before=2592192 live_after=2599296 peak_absolute=10294464 failures=0
CONT1037_PHASE phase=query1216_projected_tree_join alloc=252353 grow=14073 shrink=0 free=248317 bytes=27368032 live_before=24854434 live_after=25836298 failures=0 elapsed_ns=173104370 peak=42347162
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=persistent elapsed_ns=173104370 alloc=72863 grow=1786 shrink=0 free=70887 requested=12259440 adopted=0 live_before=6327280 live_after=7153640 peak_absolute=7230112 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=native elapsed_ns=173104370 alloc=45 grow=0 shrink=0 free=31 requested=2992 adopted=0 live_before=1347312 live_after=1347936 peak_absolute=2669656 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=value elapsed_ns=173104370 alloc=45053 grow=12287 shrink=0 free=45023 requested=5963360 adopted=0 live_before=2601664 live_after=2604976 peak_absolute=10294464 failures=0
CONT1037_PHASE phase=query1216_projected_tree_join alloc=140 grow=4 shrink=0 free=83 bytes=14944 live_before=22872353 live_after=22878921 failures=0 elapsed_ns=254394 peak=42347162
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=persistent elapsed_ns=254394 alloc=15 grow=0 shrink=0 free=2 requested=2128 adopted=0 live_before=7165144 live_after=7167240 peak_absolute=7230112 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=native elapsed_ns=254394 alloc=38 grow=0 shrink=0 free=30 requested=6144 adopted=0 live_before=1357408 live_after=1358656 peak_absolute=2669656 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=value elapsed_ns=254394 alloc=7 grow=2 shrink=0 free=3 requested=1200 adopted=0 live_before=2605776 live_after=2606336 peak_absolute=10294464 failures=0
CONT1037_PHASE phase=query1216_projected_tree_join alloc=151 grow=4 shrink=0 free=88 bytes=16576 live_before=22882593 live_after=22890009 failures=0 elapsed_ns=169629 peak=42347162
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=persistent elapsed_ns=169629 alloc=15 grow=0 shrink=0 free=2 requested=2128 adopted=0 live_before=7167576 live_after=7169672 peak_absolute=7230112 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=native elapsed_ns=169629 alloc=38 grow=0 shrink=0 free=30 requested=6144 adopted=0 live_before=1358656 live_after=1359904 peak_absolute=2669656 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=value elapsed_ns=169629 alloc=7 grow=2 shrink=0 free=3 requested=1200 adopted=0 live_before=2606336 live_after=2606896 peak_absolute=10294464 failures=0
CONT1037_PHASE phase=query1216_projected_tree_join alloc=490 grow=10 shrink=0 free=351 bytes=47648 live_before=22891121 live_after=22905521 failures=0 elapsed_ns=553713 peak=42347162
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=persistent elapsed_ns=553713 alloc=39 grow=4 shrink=0 free=14 requested=5648 adopted=0 live_before=7170008 live_after=7173688 peak_absolute=7230112 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=native elapsed_ns=553713 alloc=171 grow=0 shrink=0 free=143 requested=22816 adopted=0 live_before=1359904 live_after=1363376 peak_absolute=2669656 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=value elapsed_ns=553713 alloc=9 grow=2 shrink=0 free=1 requested=1552 adopted=0 live_before=2606896 live_after=2608016 peak_absolute=10294464 failures=0
CONT1037_PHASE phase=query1216_proje
```

### cont1230_rank_one_survivor_query

```text
CONT1230_RANK_ONE direct=true compound=false anti=false nonidentical=false projection=false mode=0 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=false anti=false nonidentical=false projection=false mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=false anti=false nonidentical=false projection=false mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 608 filtered out; finished in 31.51s
```

### cont1232_compound_anti_one_survivor_query

```text
CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=false projection=false mode=0 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=false projection=false mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=false projection=false mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 608 filtered out; finished in 32.94s
```

### cont1232_nonidentical_query_forest_rolling

```text
CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=true projection=false mode=0 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=true projection=false mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=true projection=false mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 608 filtered out; finished in 32.08s
```

### cont1233_compound_project_one_survivor_query

```text
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=true mode=0 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=true mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=true mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 608 filtered out; finished in 35.47s
```

Allocation-probe feature enabled. Global and domain counters are overlapping diagnostic scopes, not additive or an enforced memory ceiling. Selected phase lines:

```text
CONT1037_PHASE phase=query1216_projected_tree_join alloc=108912 grow=1277 shrink=0 free=106262 bytes=11589024 live_before=9342335 live_after=9968543 failures=0 elapsed_ns=123526647 peak=9979239
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=persistent elapsed_ns=123526647 alloc=46536 grow=1141 shrink=0 free=45253 requested=7761344 adopted=0 live_before=2940248 live_after=3464528 peak_absolute=3800664 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=native elapsed_ns=123526647 alloc=86 grow=0 shrink=0 free=71 requested=8784 adopted=0 live_before=712672 live_after=713648 peak_absolute=1082208 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=value elapsed_ns=123526647 alloc=7794 grow=134 shrink=0 free=7781 requested=647200 adopted=0 live_before=1632 live_after=3056 peak_absolute=3056 failures=0
CONT1037_PHASE phase=query1216_projected_tree_join alloc=8768 grow=188 shrink=0 free=8218 bytes=1074960 live_before=10487847 live_after=10584159 failures=0 elapsed_ns=6015700 peak=10597023
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=persistent elapsed_ns=6015700 alloc=3134 grow=182 shrink=0 free=2908 requested=715352 adopted=0 live_before=3605648 live_after=3679360 peak_absolute=3800664 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=native elapsed_ns=6015700 alloc=102 grow=0 shrink=0 free=85 requested=10768 adopted=0 live_before=713648 live_after=714720 peak_absolute=1082208 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=value elapsed_ns=6015700 alloc=1100 grow=4 shrink=0 free=1085 requested=88800 adopted=0 live_before=3056 live_after=4640 peak_absolute=4640 failures=0
CONT1037_PHASE phase=query1216_projected_tree_join alloc=108945 grow=1206 shrink=0 free=106310 bytes=11581160 live_before=14117167 live_after=14741703 failures=0 elapsed_ns=53044424 peak=14751103
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=persistent elapsed_ns=53044424 alloc=46583 grow=1137 shrink=0 free=45303 requested=7771488 adopted=0 live_before=4722728 live_after=5246712 peak_absolute=5247176 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=native elapsed_ns=53044424 alloc=52 grow=0 shrink=0 free=40 requested=3280 adopted=0 live_before=714720 live_after=715152 peak_absolute=1082208 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=value elapsed_ns=53044424 alloc=7793 grow=67 shrink=0 free=7782 requested=632016 adopted=0 live_before=4800 live_after=5728 peak_absolute=5776 failures=0
CONT1037_PHASE phase=query1230_rank_suffix alloc=17515 grow=4 shrink=0 free=17483 bytes=751016 live_before=14744271 live_after=14746895 failures=0 elapsed_ns=8579283 peak=14751167
CONT1055_ALLOC_DOMAIN phase=query1230_rank_suffix domain=persistent elapsed_ns=8579283 alloc=3814 grow=0 shrink=0 free=3812 requested=183032 adopted=0 live_before=5246744 live_after=5246800 peak_absolute=5247896 failures=0
CONT1055_ALLOC_DOMAIN phase=query1230_rank_suffix domain=native elapsed_ns=8579283 alloc=320 grow=0 shrink=0 free=320 requested=75080 adopted=0 live_before=715152 live_after=715152 peak_absolute=1082208 failures=0
CONT1055_ALLOC_DOMAIN phase=query1230_rank_suffix domain=value elapsed_ns=8579283 alloc=2 grow=0 shrink=0 free=1 requested=160 adopted=0 live_before=5728 live_after=5808 peak_absolute=5808 failures=0
CONT1037_PHASE phase=query1216_projected_tree_join alloc=12 grow=2 shrink=0 free=12 bytes=1392 live_before=14698066 live_after=14698066 failures=0 elapsed_ns=24085 peak=15194320
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=persistent elapsed_ns=24085 alloc=0 grow=0 shrink=0 free=0 requested=0 adopted=0 live_before=6416512 live_after=6416512 peak_absolute=6416512 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=native elapsed_ns=24085 alloc=0 grow=0 shrink=0 free=0 requested=0 adopted=0 live_before=773480 live_after=773480 peak_absolute=1082208 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=value elapsed_ns=24085 alloc=0 grow=0 shrink=0 free=0 requested=0 adopted=0 live_before=6088 live_after=6088 peak_absolute=6088 failures=0
CONT1037_PHASE phase=query1216_projected_tree_join alloc=14 grow=2 shrink=0 free=14 bytes=1536 live_before=14708522 live_after=14708522 failures=0 elapsed_ns=10115 peak=15194320
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=persistent elapsed_ns=10115 alloc=0 grow=0 shrink=0 free=0 requested=0 adopted=0 live_before=6417024 live_after=6417024 peak_absolute=6417024 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=native elapsed_ns=10115 alloc=0 grow=0 shrink=0 free=0 requested=0 adopted=0 live_before=773480 live_after=773480 peak_absolute=1082208 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=value elapsed_ns=10115 alloc=0 grow=0 shrink=0 free=0 requested=0 adopted=0 live_before=6088 live_after=6088 peak_absolute=6088 failures=0
CONT1037_PHASE phase=query1216_projected_tree_join alloc=12 grow=2 shrink=0 free=12 bytes=1392 live_before=14718018 live_after=14718018 failures=0 elapsed_ns=9444 peak=15194320
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=persistent elapsed_ns=9444 alloc=0 grow=0 shrink=0 free=0 requested=0 adopted=0 live_before=6417024 live_after=6417024 peak_absolute=6417024 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=native elapsed_ns=9444 alloc=0 grow=0 shrink=0 free=0 requested=0 adopted=0 live_before=773480 live_after=773480 peak_absolute=1082208 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=value elapsed_ns=9444 alloc=0 grow=0 shrink=0 free=0 requested=0 adopted=0 live_before=6088 live_after=6088 peak_absolute=6088 failures=0
CONT1037_PHASE phase=query1230_rank_suffix alloc=11 grow=0 shrink=0 free=10 bytes=1096 live_before=14721458 live_after=14721826 failures=0 elapsed_ns=54470 peak=15194320
CONT1055_ALLOC_DOMAIN phase=query1230_rank_suffix domain=persistent elapsed_ns=54470 alloc=2 grow=0 shrink=0 free=2 requested=56 adopted=0 live_before=6417152 live_after=6417152 peak_absolute=6417208 failures=0
CONT1055_ALLOC_DOMAIN phase=query1230_rank_suffix domain=native elapsed_ns=54470 alloc=0 grow=0 shrink=0 free=0 requested=0 adopted=0 live_before=773480 live_after=773480 peak_absolute=1082208 failures=0
CONT1055_ALLOC_DOMAIN phase=query1230_rank_suffix domain=value elapsed_ns=54470 alloc=1 grow=0 shrink=0 free=1 requested=80 adopted=0 live_before=6168 live_after=6168 peak_absolute=6248 failures=0
CONT1037_PHASE phase=query1216_projected_tree_join alloc=12 grow=2 shrink=0 free=12 bytes=1392 live_before=15430766 live_after=15430766 failures=0 elapsed_ns=23785 peak=15466016
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=persistent elapsed_ns=23785 alloc=0 grow=0 shrink=0 free=0 requested=0 adopted=0 live_before=6839392 live_after=6839392 peak_absolute=6839392 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=native elapsed_ns=23785 alloc=0 grow=0 shrink=0 free=0 requested=0 adopted=0 live_before=778632 live_after=778632 peak_absolute=1082208 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=value elapsed_ns=23785 alloc=0 grow=0 shrink=0 free=0 requested=0 adopted=0 live_before=6584 live_after=6584 peak_absolute=6584 failures=0
CONT1037_PHASE phase=query1216_projected_tree_join alloc=14 grow=2 shrink=0 free=14 bytes=1536 live_before=15441222 live_after=15441222 failures=0 elapsed_ns=10716 peak=15466016
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=persistent elapsed_ns=10716 alloc=0 grow=0 shrink=0 free=0 requested=0 adopted=0 live_before=6839904 live_after=6839904 peak_absolute=6839904 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=native elapsed_ns=10716 alloc=0 grow=0 shrink=0 free=0 requested=0 adopted=0 live_before=778632 live_after=778632 peak_absolute=1082208 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=value elapsed_ns=10716 alloc=0 grow=0 shrink=0 free=0 requested=0 adopted=0 live_before=6584 live_after=6584 peak_absolute=6584 failures=0
CONT1037_PHASE phase=query1216_projected_tree_join alloc=12 grow=2 shrink=0 free=12 bytes=1392 live_before=15450718 live_after=15450718 failures=0 elapsed_ns=8813 peak=15466016
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=persistent elapsed_ns=8813 alloc=0 grow=0 shrink=0 free=0 requested=0 adopted=0 live_before=6839904 live_after=6839904 peak_absolute=6839904 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=native elapsed_ns=8813 alloc=0 grow=0 shrink=0 free=0 requested=0 adopted=0 live_before=778632 live_after=778632 peak_absolute=1082208 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=value elapsed_ns=8813 alloc=0 grow=0 shrink=0 free=0 requested=0 adopted=0 live_before=6584 live_after=6584 peak_absolute=6584 failures=0
CONT1037_PHASE phase=query1230_rank_suffix alloc=17515 grow=4 shrink=0 free=17483 bytes=751016 live_before=15453558 live_after=15456182 failures=0 elapsed_ns=8271833 peak=15466016
CONT1055_ALLOC_DOMAIN phase=query1230_rank_suffix domain=persistent elapsed_ns=8271833 alloc=3814 grow=0 shrink=0 free=3812 requested=183032 adopted=0 live_before=6839936 live_after=6839992 peak_absolute=6841088 failures=0
CONT1055_ALLOC_DOMAIN phase=query1230_rank_suffix domain=native elapsed_ns=8271833 alloc=320 grow=0 shrink=0 free=320 requested=75080 adopted=0 live_before=778632 live_after=778632 peak_absolute=1082208 failures=0
CONT1055_ALLOC_DOMAIN phase=query1230_rank_suffix domain=value elapsed_ns=8271833 alloc=2 grow=0 shrink=0 free=1 requested=160 adopted=0 live_before=6664 live_after=6744 peak_absolute=6744 failures=0
CONT1037_PHASE phase=query1216_projected_tree_join alloc=108912 grow=1277 shrink=0 free=106262 bytes=11589024 live_before=8970449 live_after=9596657 failures=0 elapsed_ns=53935273 peak=23567274
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=persistent elapsed_ns=53935273 alloc=46536 grow=1141 shrink=0 free=45253 requested=7761344 adopted=0 live_before=2940248 live_after=3464528 peak_absolute=6933672 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=native elapsed_ns=53935273 alloc=86 grow=0 shrink=0 free=71 requested=8784 adopted=0 live_before=712672 live_after=713648 peak_absolute=1717111 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=value elapsed_ns=53935273 alloc=7794 grow=134 shrink=0 free=7781 requested=647200 adopted=0 live_before=1632 live_after=3056 peak_absolute=11488 failures=0
CONT1037_PHASE phase=query1216_projected_tree_join alloc=8768 grow=188 shrink=0 free=8218 bytes=1074960 live_before=10115961 live_after=10212273 failures=0 elapsed_ns=5237158 peak=23567274
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=persistent elapsed_ns=5237158 alloc=3134 grow=182 shrink=0 free=2908 requested=715352 adopted=0 live_before=3605648 live_after=3679360 peak_absolute=6933672 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=native elapsed_ns=5237158 alloc=102 grow=0 shrink=0 free=85 requested=10768 adopted=0 live_before=713648 live_after=714720 peak_absolute=1717111 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=value elapsed_ns=5237158 alloc=1100 grow=4 shrink=0 free=1085 requested=88800 adopted=0 live_before=3056 live_after=4640 peak_absolute=11488 failures=0
CONT1037_PHASE phase=query1216_projected_tree_join alloc=108945 grow=1206 shrink=0 free=106310 bytes=11581160 live_before=13745281 live_after=14369817 failures=0 elapsed_ns=52198074 peak=23567274
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=persistent elapsed_ns=52198074 alloc=46583 grow=1137 shrink=0 free=45303 requested=7771488 adopted=0 live_before=4722728 live_after=5246712 peak_absolute=6933672 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=native elapsed_ns=52198074 alloc=52 grow=0 shrink=0 free=40 requested=3280 adopted=0 live_before=714720 live_after=715152 peak_absolute=1717111 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=value elapsed_ns=52198074 alloc=7793 grow=67 shrink=0 free=7782 requested=632016 adopted=0 live_before=4800 live_after=5728 peak_absolute=11488 failures=0
CONT1037_PHASE phase=query1230_rank_suffix alloc=17515 grow=4 shrink=0 free=17483 bytes=751016 live_before=14372385 live_after=14375009 failures=0 elapsed_ns=8823843 peak=23567274
CONT1055_ALLOC_DOMAIN phase=query1230_rank_suffix domain=persistent elapsed_ns=8823843 alloc=3814 grow=0 shrink=0 free=3812 requested=183032 adopted=0 live_before=5246744 live_after=5246800 peak_absolute=6933672 failures=0
CONT1055_ALLOC_DOMAIN phase=query1230_rank_suffix domain=native elapsed_ns=8823843 alloc=320 grow=0 shrink=0 free=320 requested=75080 adopted=0 live_before=715152 live_after=715152 peak_absolute=1717111 failures=0
CONT1055_ALLOC_DOMAIN phase=query1230_rank_suffix domain=value elapsed_ns=8823843 alloc=2 grow=0 shrink=0 free=1 requested=160 adopted=0 live_before=5728 live_after=5808 peak_absolute=11488 failures=0
CONT1037_PHASE phase=query1216_projected_tree_join alloc=12 grow=2 shrink=0 free=12 bytes=1392 live_before=14326180 live_after=14326180 failures=0 elapsed_ns=24636 peak=23567274
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=persistent elapsed_ns=24636 alloc=0 grow=0 shrink=0 free=0 requested=0 adopted=0 live_before=6416512 live_after=6416512 peak_absolute=6933672 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=native elapsed_ns=24636 alloc=0 grow=0 shrink=0 free=0 requested=0 adopted=0 live_before=773480 live_after=773480 peak_absolute=1717111 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=value elapsed_ns=24636 alloc=0 grow=0 shrink=0 free=0 requested=0 adopted=0 live_before=6088 live_after=6088 peak_absolute=11488 failures=0
CONT1037_PHASE phase=query1216_projected_tree_join alloc=14 grow=2 shrink=0 free=14 bytes=1536 live_before=14336636 live_after=14336636 failures=0 elapsed_ns=11106 peak=23567274
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=persistent elapsed_ns=11106 alloc=0 grow=0 shrink=0 free=0 requested=0 adopted=0 live_before=6417024 live_after=6417024 peak_absolute=6933672 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=native elapsed_ns=11106 alloc=0 grow=0 shrink=0 free=0 requested=0 adopted=0 live_before=773480 live_after=773480 peak_absolute=1717111 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=value elapsed_ns=11106 alloc=0 grow=0 shrink=0 free=0 requested=0 adopted=0 live_before=6088 live_after=6088 peak_absolute=11488 failures=0
CONT1037_PHASE phase=query1216_projected_tree_join alloc=12 grow=2 shrink=0 free=12 bytes=1392 live_before=14346132 live_after=14346132 failures=0 elapsed_ns=8793 peak=23567274
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=persistent elapsed_ns=8793 alloc=0 grow=0 shrink=0 free=0 requested=0 adopted=0 live_before=6417024 live_after=6417024 peak_absolute=6933672 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=native elapsed_ns=8793 alloc=0 grow=0 shrink=0 free=0 requested=0 adopted=0 live_before=773480 live_after=773480 peak_absolute=1717111 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=value elapsed_ns=8793 alloc=0 grow=0 shrink=0 free=0 requested=0 adopted=0 live_before=6088 live_after=6088 peak_absolute=11488 failures=0
CONT1037_PHASE phase=query1230_rank_suffix alloc=11 grow=0 shrink=0 free=10 bytes=1096 live_before=14349572 live_after=14349940 failures=0 elapsed_ns=53238 peak=23567274
CONT1055_ALLOC_DOMAIN phase=query1230_rank_suffix domain=persistent elapsed_ns=53238 alloc=2 grow=0 shrink=0 free=2 requested=56 adopted=0 live_before=6417152 live_after=6417152 peak_absolute=6933672 failures=0
CONT1055_ALLOC_DOMAIN phase=query1230_rank_suffix domain=native elapsed_ns=53238 alloc=0 grow=0 shrink=0 free=0 requested=0 adopted=0 live_before=773480 live_after=773480 peak_absolute=1717111 failures=0
CONT1055_ALLOC_DOMAIN phase=query1230_rank_suffix domain=value elapsed_ns=53238 alloc=1 grow=0 shrink=0 free=1 requested=80 adopted=0 live_before=6168 live_after=6168 peak_absolute=11488 failures=0
CONT1037_PHASE phase=query1216_projected_tree_join alloc=12 grow=2 shrink=0 free=12 bytes=1392 live_before=15058768 live_after=15058768 failures=0 elapsed_ns=24145 peak=23567274
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=persistent elapsed_ns=24145 alloc=0 grow=0 shrink=0 free=0 requested=0 adopted=0 live_before=6839360 live_after=6839360 peak_absolute=6933672 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=native elapsed_ns=24145 alloc=0 grow=0 shrink=0 free=0 requested=0 adopted=0 live_before=778632 live_after=778632 peak_absolute=1717111 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=value elapsed_ns=24145 alloc=0 grow=0 shrink=0 free=0 requested=0 adopted=0 live_before=6584 live_after=6584 peak_absolute=11488 failures=0
CONT1037_PHASE phase=query1216_projected_tree_join alloc=14 grow=2 shrink=0 free=14 bytes=1536 live_before=15069224 live_after=15069224 failures=0 elapsed_ns=10766 peak=23567274
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=persistent elapsed_ns=10766 alloc=0 grow=0 shrink=0 free=0 requested=0 adopted=0 live_before=6839872 live_after=6839872 peak_absolute=6933672 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=native elapsed_ns=10766 alloc=0 grow=0 shrink=0 free=0 requested=0 adopted=0 live_before=778632 live_after=778632 peak_absolute=1717111 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=value elapsed_ns=10766 alloc=0 grow=0 shrink=0 free=0 requested=0 adopted=0 live_before=6584 live_after=6584 peak_absolute=11488 failures=0
CONT1037_PHASE phase=query1216_projected_tree_join alloc=12 grow=2 shrink=0 free=12 bytes=1392 live_before=15078720 live_after=15078720 failures=0 elapsed_ns=8703 peak=23567274
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=persistent elapsed_ns=8703 alloc=0 grow=0 shrink=0 free=0 requested=0 adopted=0 live_before=6839872 live_after=6839872 peak_absolute=6933672 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=native elapsed_ns=8703 alloc=0 grow=0 shrink=0 free=0 requested=0 adopted=0 live_before=778632 live_after=778632 peak_absolute=1717111 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=value elapsed_ns=8703 alloc=0 grow=0 shrink=0 free=0 requested=0 adopted=0 live_before=6584 live_after=6584 peak_absolute=11488 failures=0
CONT1037_PHASE phase=query1230_rank_suffix alloc=17515 grow=4 shrink=0 free=17483 bytes=751016 live_before=15081560 live_after=15084184 failures=0 elapsed_ns=9026621 peak=23567274
CONT1055_ALLOC_DOMAIN phase=query1230_rank_suffix domain=persistent elapsed_ns=9026621 alloc=3814 grow=0 shrink=0 free=3812 requested=183032 adopted=0 live_before=6839904 live_after=6839960 peak_absolute=6933672 failures=0
CONT1055_ALLOC_DOMAIN phase=query1230_rank_suffix domain=native elapsed_ns=9026621 alloc=320 grow=0 shrink=0 free=320 requested=75080 adopted=0 live_before=778632 live_after=778632 peak_absolute=1717111 failures=0
CONT1055_ALLOC_DOMAIN phase=query1230_rank_suffix domain=value elapsed_ns=9026621 alloc=2 grow=0 shrink=0 free=1 requested=160 adopted=0 live_before=6664 live_after=6744 peak_absolute=11488 failures=0
CONT1037_PHASE phase=query1216_projected_tree_join alloc=108912 grow=1277 shrink=0 free=106262 bytes=11589024 live_before=8970641 live_after=9596849 failures=0 elapsed_ns=52542309 peak=23567274
CONT1055_ALLOC_DOMAIN p
```

### cont1234_payload_lease_history

```text
CONT1234_PAYLOAD_LEASE mode=0 exact_bytes=51306 cold_historical=PASS
CONT1234_PAYLOAD_LEASE mode=1 exact_bytes=51306 cold_historical=PASS
CONT1234_PAYLOAD_LEASE mode=2 exact_bytes=51306 cold_historical=PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 608 filtered out; finished in 2.53s
```

### cont1236_integrated_migration_crash_matrix

```text
CONT1236_INTEGRATED mode=0 staged=false source=false point=extent_reserved committed=true migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=false source=false point=extent_staged committed=true migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=false source=false point=before_credit_refund committed=true migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=false source=false point=after_credit_refund committed=true migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=false source=false point=before_prepare committed=true migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=false source=false point=after_prepare committed=true migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=false source=false point=after_commit committed=true migrated=true PASS
CONT1236_INTEGRATED mode=0 staged=true source=false point=extent_reserved committed=true migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=true source=false point=extent_staged committed=true migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=true source=false point=before_credit_refund committed=true migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=true source=false point=after_credit_refund committed=true migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=true source=false point=before_prepare committed=true migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=true source=false point=after_prepare committed=true migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=true source=false point=after_commit committed=true migrated=true PASS
CONT1236_INTEGRATED mode=1 staged=false source=false point=extent_reserved committed=true migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=false source=false point=extent_staged committed=true migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=false source=false point=before_credit_refund committed=true migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=false source=false point=after_credit_refund committed=true migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=false source=false point=before_prepare committed=true migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=false source=false point=after_prepare committed=true migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=false source=false point=after_commit committed=true migrated=true PASS
CONT1236_INTEGRATED mode=1 staged=true source=false point=extent_reserved committed=true migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=true source=false point=extent_staged committed=true migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=true source=false point=before_credit_refund committed=true migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=true source=false point=after_credit_refund committed=true migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=true source=false point=before_prepare committed=true migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=true source=false point=after_prepare committed=true migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=true source=false point=after_commit committed=true migrated=true PASS
CONT1236_INTEGRATED mode=2 staged=false source=false point=extent_reserved committed=true migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=false source=false point=extent_staged committed=true migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=false source=false point=before_credit_refund committed=true migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=false source=false point=after_credit_refund committed=true migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=false source=false point=before_prepare committed=true migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=false source=false point=after_prepare committed=true migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=false source=false point=after_commit committed=true migrated=true PASS
CONT1236_INTEGRATED mode=2 staged=true source=false point=extent_reserved committed=true migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=true source=false point=extent_staged committed=true migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=true source=false point=before_credit_refund committed=true migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=true source=false point=after_credit_refund committed=true migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=true source=false point=before_prepare committed=true migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=true source=false point=after_prepare committed=true migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=true source=false point=after_commit committed=true migrated=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 608 filtered out; finished in 7.91s
```

### cont1236_integrated_source_crash_matrix

```text
CONT1236_INTEGRATED mode=0 staged=false source=true point=before_write committed=false migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=false source=true point=torn_body committed=false migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=false source=true point=torn_root committed=false migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=false source=true point=after_sync committed=true migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=false source=true point=uncertain committed=true migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=true source=true point=before_write committed=false migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=true source=true point=torn_body committed=false migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=true source=true point=torn_root committed=false migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=true source=true point=after_sync committed=true migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=true source=true point=uncertain committed=true migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=false source=true point=before_write committed=false migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=false source=true point=torn_body committed=false migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=false source=true point=torn_root committed=false migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=false source=true point=after_sync committed=true migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=false source=true point=uncertain committed=true migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=true source=true point=before_write committed=false migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=true source=true point=torn_body committed=false migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=true source=true point=torn_root committed=false migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=true source=true point=after_sync committed=true migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=true source=true point=uncertain committed=true migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=false source=true point=before_write committed=false migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=false source=true point=torn_body committed=false migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=false source=true point=torn_root committed=false migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=false source=true point=after_sync committed=true migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=false source=true point=uncertain committed=true migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=true source=true point=before_write committed=false migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=true source=true point=torn_body committed=false migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=true source=true point=torn_root committed=false migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=true source=true point=after_sync committed=true migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=true source=true point=uncertain committed=true migrated=false PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 608 filtered out; finished in 5.47s
```

### cont1237_group_rolling_writers_matrix

```text
CONT1237_GROUP_WRITERS mode=0 staged=false writers=1 stale=0 elapsed_ms=3.875 credit=(254, 4086, 8387500, 1048372) PASS
CONT1237_GROUP_WRITERS mode=0 staged=false writers=4 stale=6 elapsed_ms=13.667 credit=(248, 4056, 8384128, 1047568) PASS
CONT1237_GROUP_WRITERS mode=0 staged=false writers=16 stale=118 elapsed_ms=117.381 credit=(224, 3936, 8370640, 1041472) PASS
CONT1237_GROUP_WRITERS mode=0 staged=true writers=1 stale=0 elapsed_ms=3.512 credit=(254, 4086, 8387500, 1048372) PASS
CONT1237_GROUP_WRITERS mode=0 staged=true writers=4 stale=6 elapsed_ms=12.514 credit=(248, 4056, 8384128, 1047568) PASS
CONT1237_GROUP_WRITERS mode=0 staged=true writers=16 stale=111 elapsed_ms=109.306 credit=(224, 3936, 8370640, 1041472) PASS
CONT1237_GROUP_WRITERS mode=1 staged=false writers=1 stale=0 elapsed_ms=4.777 credit=(254, 4086, 8387500, 1048372) PASS
CONT1237_GROUP_WRITERS mode=1 staged=false writers=4 stale=6 elapsed_ms=12.725 credit=(248, 4056, 8384128, 1047568) PASS
CONT1237_GROUP_WRITERS mode=1 staged=false writers=16 stale=111 elapsed_ms=147.213 credit=(224, 3936, 8370640, 1041472) PASS
CONT1237_GROUP_WRITERS mode=1 staged=true writers=1 stale=0 elapsed_ms=3.501 credit=(254, 4086, 8387500, 1048372) PASS
CONT1237_GROUP_WRITERS mode=1 staged=true writers=4 stale=6 elapsed_ms=14.883 credit=(248, 4056, 8384128, 1047568) PASS
CONT1237_GROUP_WRITERS mode=1 staged=true writers=16 stale=111 elapsed_ms=127.084 credit=(224, 3936, 8370640, 1041472) PASS
CONT1237_GROUP_WRITERS mode=2 staged=false writers=1 stale=0 elapsed_ms=3.982 credit=(254, 4086, 8387500, 1048372) PASS
CONT1237_GROUP_WRITERS mode=2 staged=false writers=4 stale=6 elapsed_ms=15.146 credit=(248, 4056, 8384128, 1047568) PASS
CONT1237_GROUP_WRITERS mode=2 staged=false writers=16 stale=118 elapsed_ms=157.506 credit=(224, 3936, 8370640, 1041472) PASS
CONT1237_GROUP_WRITERS mode=2 staged=true writers=1 stale=0 elapsed_ms=3.942 credit=(254, 4086, 8387500, 1048372) PASS
CONT1237_GROUP_WRITERS mode=2 staged=true writers=4 stale=6 elapsed_ms=13.878 credit=(248, 4056, 8384128, 1047568) PASS
CONT1237_GROUP_WRITERS mode=2 staged=true writers=16 stale=114 elapsed_ms=129.093 credit=(224, 3936, 8370640, 1041472) PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 608 filtered out; finished in 5.50s
```

## Limits and required closure

No full workspace suite. Scoped layout proof excludes general normalization, other message owners, cold replay scratch, output backing and allocator overhead. No universal byte or affected-work bound, no #14 gate promotion. #17 untouched. Final #16 recertification required after remaining production changes.

## Current ZDM closure map — original gates

Urgent user directive: close original working mandatory scenarios, not speculative generalized subsystems. Carry this granular remaining map forward. 15/17 ZDM, 6/7 PASS653, I strict 2/10, H scoped 5/10. Original 13 baseline diagnostics remain as inherited.

### #14 Arbitrary Query rewrite — OPEN, immediate priority
- [x] Scoped factorized global/keyed Count/Sum, Distinct/Set projection, Filter/Bag projection over projected separator tree; exact signed incremental change and independent cold replay (CONT1213–1218).
- [x] Scoped compound Anti/Bag Difference, Union/Project exact FIFO natural debt, shared private debt owners (CONT1219–1221). N4096 physical and independent oracle scope only.
- [x] Typed inter-role equality crossing in existing conditioned tree, nested Seq<Option<Text>> finite oracle and N4096 three-profile rolling/cold evidence (CONT1228). This does not claim arbitrary typed composition or all Rank.
- [x] Exact saturated FIFO Rank in native full/persistent/bilateral owner; exact mass comparison and prefix selection, verified scoped tests (CONT1229).
- [x] Local typed EqConst/OrderConst admission in existing conditioned tree, independent finite/signed oracle and physical nested typed filter regression as recorded (CONT1229).
- [x] Native one-survivor signed toggle: fixture arity corrected, exact adjacent products, signed 1→0→1 with pinned coordinate, staged rolling and cold/compaction across three profiles (CONT1230).
- [x] Scoped direct Query rewrite of two large factorized Bag operands: projected separator mass, exact FIFO survivor rank, independently recomputed cold result; 1→0→1 on adjacent masses above 2^64, three profiles (CONT1230). Compound left/Anti boundaries and general shared forest remain.
- [x] Scoped full-row Bag compound-left Rank, including Union/Difference nesting, exact FIFO survivor selection and signed/cold parity; same coefficient graph, 1920 finite/signed oracle comparisons, huge compound 1→0→1 with two target relations, three profiles (CONT1231).
- [x] Scoped sharing: mass-only consumer of an earlier structurally equal Rank owner, identical target Query AST roots share compilation and persistent graph states; both physical identities and placement separately validated. Actual 2 roots / 1 initial graph owner, 51,414 charged work in each profile (CONT1231).
- [x] Scoped aggregate bootstrap and uncached residual work ledgers across ordered Query roots; original 1,048,576 / 65,536 caps unchanged. Staged preview already shares its work ledger. Directory many-root fail-closed public rejection passed; internal error code not isolated (CONT1231).
- [x] Scoped compound AntiJoin in factored left/right Bag Difference, exact matching full-row canonical class anti-key, FIFO rank/identity and independent cold replay. 1920 finite/signed oracle comparisons; three-profile 1→0→1 rolling over adjacent masses above 2^64 (CONT1232).
- [x] Scoped nonidentical target root shared subexpressions: same local NodeId/lowered op, exact predecessor Arc and child transition identity within one source edit/context; physical outputs and placements remain separate. Bootstrap and hot graph memo, exact finite signed/placement oracle and three-profile rolling fixture (CONT1232 B).
- [x] Scoped compound Bag Project, including hidden-key projection over Union/Difference/Anti and nested zero-column projection, exact FIFO merge of disjoint ordered class streams with exact-natural rank probes. 1920 finite/signed comparisons, large rank oracle through 2^72, actual 8341-row adjacent-mass two-target 1→0→1 migration and all three cold/compaction profiles (CONT1233 A).
- [ ] Remaining required typed/structural/shared forest outside tested grammar: only reproduce an actual original acceptance failure before expanding. Shifted NodeId shared derivation spaces are not certified; do not make optional commoning or arbitrary AST variants a new gate. Existing live-ref/recursive type and general huge-intermediate requirements remain scoped.
- [x] Scoped aggregate logical Building bound for forest memo dependencies, candidate comparisons, exports and output placement; shared Arc transition/debt buffers instead of duplicate vector backing; separately measured input/output payload units (CONT1234 B). Full prior logical oracle retained and augmented with 1960 shared forest transitions. Payload is a measured structural metric, NOT heap bytes and NOT consumed from cardinality credit.
- [x] Scoped exact hidden-preimage merge workspace: checked layout from class count and coefficient bit length, reused range/binary-search buffers, borrowed hot mass/preimage descriptors; includes Global limb reservation and Native descriptors, nested live/peak/requested ledger. Tested five streams at 2^1024 and original adjacent huge masses physical regression (CONT1235). Reservation excludes recursive callback scratch, return objects, existing input rank, allocator overhead and resident owners; not an overall heap cap.
- [x] Scoped hot Rank mass probe uses only temporary exact coefficient messages with fixed output coordinates and original crossing checks; no full role clone or first-witness/Raw/Order construction. Retires consumed child frontiers. CONT1235 B; exact arithmetic and cold path remain independently checked.
- [x] CONT1240 B scoped hot Rank census: private consuming two-level persistent map insert; Arc shared coordinate backing, source-derived checked layout envelope from remaining logical terms, maximum coordinate width, role cardinality bit lengths and private map height; overlapping child messages, prefix/merge vectors, temporary Global exact-natural products and retained coefficient capacity reserved in existing nested live/peak/requested ledger. Reserved-capacity addition rejects growth before mutation. Edge oracle peak 27,208 bytes, exact cap succeeds, one byte less rejects both bootstrap and signed preview without changing pinned roots. Requested sum is not allocator traffic. Explicit optional rank cap is tested, not wired to whole migration byte policy. Independent cold rank census prunes to requested output class and omits unused witnesses, not a byte bound.
- [ ] Aggregate scratch incl Global, variable-size payloads, exact-natural arithmetic and actual affected-work admission. Remaining: canonical normalization and keys outside scoped hot Rank census, other coefficient/message maps and limb operations, cold replay scratch, forest-wide live/peak accounting including Global, canonical comparison work, source-aware ceiling before allocation for resident/transient/output owners, explicit Building/Staged source-bound memory/affected work. Wire separate byte admission to existing physical ceiling, do not treat logical/payload units as bytes, no global allocator abort-based budget, no cap raise. Preserve original 31×300 KiB physical bootstrap and lease revoke/restart. Scoped layout reservations and HeapProbe measurements do NOT prove whole-query scratch bound or writer pause. Stop optional Rank refinements: close aggregate contract in existing owners. No new grammar unless original required acceptance fails.

### #15 Mixed/object/inverse/group under rolling positive-credit lease — CLOSED original functional diagnostic
- [x] Native atomic group publisher; mixed/model, object annotations, cascade; private predecessor, shared WAL, all three profiles and Building/Staged tested.
- [x] Exact whole-group retry, no prefix/suffix masquerade, cumulative credit and FIFO park/revoke/refund/rollback.
- [x] Same-epoch relation/mixed historical inverse, scoped adjacent identity/field permutation epoch inverse; 18/18 strict epoch checkpoint scenarios.
- [x] Guarded scalar/private literal and typed reference/owned prefixes; intermediate double ownership rejected.
- [x] Retained stale relational formation (group initial and explicit earlier committed snapshot), contiguous committed/private suffix, participant ABA and exact query class preservation; 36/36 prior matrix rechecked.
- [x] Whole-member object/annotation prefix at certified atomic lifecycle boundary.
- [x] Strict migrated checkpoint, compaction, cold reopen, retry for guarded mixed lifecycle and scalar+relational group. CONT1228 archive replay and exact group header proof.
- [x] Original selected #15 acceptance matrix all 39 filters green on B. No further speculative inverse/prefix classes required by original map. No universal I/H promotion; revisit only if a required integrated regression actually fails.

### #16 Complete crash recertification — CLOSED original functional diagnostic (CONT1236 C)
- [x] Scoped isolated relation/mixed/cascade/object/inverse/epoch/reduction crash matrices and earlier 18/18 rolling-refund.
- [x] Integrated Q/I/H guarded mixed source group + real Query Filter/Union and Join/Count materialization, 30/30 source COMMIT faults including uncertainty, 42/42 extent/refund/PREPARE/COMMIT faults with a second source wave, exact live/cold causal history, retry, rollback and physical images/compaction; all three profiles, Building/Staged, C 72/72. Actual Watch lease revocation and recovered migration PREPARE conflict fixed on C. Changed-complement retry rejected in all six after_prepare cases. Five prior filters green on C. Small fixture; partial extent/stage failure/parking earlier isolated evidence not recertified on C.
- [x] CONT1237 off-turn group candidate recertified the 72 integrated cases as recorded.
- [x] CONT1238 B recertified all 72 integrated cases on final production candidate.
- [x] CONT1239 B recertified all 72 integrated cases, now including public revision_history equality under rolling lease and unchanged credit.
- [x] CONT1240 B reran both integrated crash matrices (72 original scenarios) with allocation-probe enabled.
- [ ] Rerun same full integrated matrix after remaining #14/#17 production changes (final regression, not a new diagnostic or reason to expand grammar).

### #17 Proven bounded writer pause — OPEN
- [x] Scoped positive credit, FIFO ticket preservation, debt/refund/placement accounting, previous 1/4/16-writer measurements; not a universal bound.
- [x] Scoped off-turn native group private B1/model/causal/guard/Query preview and cumulative credit/debt preparation. Sealed pin authority and exact retry on reacquire, rejected preview cannot publish. CONT1237 B: six racing retries and 18 small grouped writer cohorts passed.
- [x] Scoped historical suffix and inverse formation from pinned persistent causal roots outside FIFO (CONT1237 B only). Coverage/checkpoint floor exact on reacquire; initial epoch-origin and archive read cost remain.
- [x] Scoped off-turn native revision-group WAL preparation: existing WAL owner issues single-use physical-cut sealer, exact group encoding and strict descriptor/effect roundtrip, encrypted seal and hash-chain root before FIFO reacquisition. Live prepared-key/target/causal-frontier checks, same append, sync, publication remain. Directory/SingleFile/Encrypted reject changed physical cut with same semantic HEAD and foreign owner; encrypted competing nonces differ, volatile owner and live PREPARE conflict rejected. CONT1238 B 3 direct tests (including 1.33 MB record), 30 native causal journal tests passed, 1 ignored, 17 actual plan filters passed. Generic direct group entry uses same sealed publisher but may still run synchronously. No new WAL format, no extra publisher.
- [x] Scoped observed holder timings CONT1238 B: 126 marked writer turns in 18 small group cohorts; median 0.573 ms, p99 3.547 ms, max 4.412 ms. Wait max 19.288 ms; 16 writers 101–118 stale preparations. These are measurements, not hard ceilings, exclude unmarked initial capture and other critical sections. Direct 1.33 MB WAL seal 296–465 ms outside turn, append 0.85–3.97 ms, not whole runtime writer turn.
- [x] CONT1239 scoped detached Watch and revision/causal history: original two immutable COW roots + coverage floor captured while validating the exact current Physical/B1 root. Original lineage, ideal, page, migration proof and DTO projection run after release. Each new page validates current root and floor; error does not advance cursor. Full revision_history uses the supported read entrance, does not revoke lease or spend credit. Three-profile Watch append/stale-pin/retirement/cold oracle, H0007 65-effect/5 same-WAL authority edits pin oracle, integrated crash 72/72. No second index.
- [x] CONT1239 B moves initial historical group epoch-origin search off FIFO onto that same read pin; archive replay and final authority recheck unchanged. Epoch-discovery pin may still release its last reference under the reacquired turn; move that drop before reacquisition when addressing publication/deallocation. Same native group decoder builds two ordinal rosters off-turn, sorts once, rejects duplicate transaction/effect IDs, then live admission binary-searches only earlier members; no sorted insertion or roster construction inside detached append. Independent old state-clone corruption and explicit future-reference/duplicate tests, native journal suite, three-profile cross-epoch acceptance.
- [ ] Remaining initial/final turn work: lease pin/clone, epoch archive read/transport, exact retry and per-member live authority checks (prerequisite traversal and live target/identity lookups), residual migration encoder/pack/encrypt, native append/sync and full authority publication/deallocation. Bound aggregate work/scratch before allocation and measure actual critical sections; do not claim constant cost from off-turn group encoding. Synchronous generic path unchanged in lock placement. No duplicate owner.
- [x] Scoped small two-member relation-group Scan rewrites: 1/4/16 writers x Building/Staged x 3 profiles, all 18 passed with stale reformation and exact credit, pinned/cold verification. This is not a universal bound or starvation proof.
- [ ] Actual hostile rolling 1/4/16 writers with all required Q/I/H mechanisms, bounded holder time and progress, no ticket loss, no starvation; measure and prove actual hot critical-section bound including encrypted profile. No promotion from off-lock exact replay alone.

### Closure order
#14 aggregate scratch/affected-work admission and only remaining actual original typed/compound acceptance failures, then #17 bounded writer pause/progress, rerun #16 integrated matrix on final candidate. Do not continue #15 unless a real required scenario fails. I/H broader backlog preserved but not a parallel priority except when blocking these gates.



