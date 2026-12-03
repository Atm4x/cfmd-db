# Repro
Rust 1.100.0 supplied toolchain, offline vendor. `CARGO_BUILD_JOBS=2 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0`.
- cargo check --workspace --offline --locked
- cargo test -p kernel-query --lib --offline --locked -- --test-threads=1
- cargo test -p kernel-plan --lib --offline --locked cont1107 -- --nocapture --test-threads=1
- CFMD_ALLOC_PHASES=1 cargo test -p kernel-plan --lib --offline --locked cont1107_sparse_join_bootstrap_exact_credit -- --nocapture --test-threads=1
- cargo test -p cfmd --test cont1086_online_migration --offline --locked -- --nocapture --test-threads=1
- See COMMANDS.json for actual campaign statuses and registered test counts. Test hooks are cfg(test), subprocess kills use selected residual attempt 1, not initial staging. Tests overlap; ignored never counted as passed. No release or SQLite run.
