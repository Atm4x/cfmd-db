# Reproduction
Use supplied Rust 1.100.0, vendored dependencies, locked offline. CARGO_BUILD_JOBS=2 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0. See COMMANDS.json for actual completed and incomplete campaigns, overlapping registered tests, timestamps and exit statuses. No release benchmark or SQLite campaign. Test-only callbacks and crash hooks do not create production paths.
- cargo check --workspace --all-targets --offline --locked
- cargo test -p kernel-query --lib --offline --locked -- --test-threads=1
- cargo test -p cfmd-runtime --lib --offline --locked -- --test-threads=1
- cargo test -p kernel-plan --lib --offline --locked cont1108 -- --nocapture --test-threads=1
- cargo test -p kernel-plan --lib --offline --locked cont1107 -- --nocapture --test-threads=1
- cargo test -p cfmd --test cont1086_online_migration --offline --locked -- --nocapture --test-threads=1
Selective crash worker uses actual residual attempt 1; parked writer excludes its uncommitted effect from independent cold oracle. No whole-chain claim. Count graph units are not wall time. Instrumented allocator domains exclude std global allocations; process RSS includes test harness/oracle, not isolated candidate heap.
