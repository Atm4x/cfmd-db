# Reproduction
Toolchain: supplied Rust 1.100.0. From unpacked workspace, with its vendor config, use `CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0`.

```sh
cargo check --workspace --offline --locked -j1
cargo test -p kernel-plan --lib --no-run --offline --locked -j1
# K is the exact executable path printed by cargo (build-script out dir in this workspace).
$K --exact tests::cont1100_gamma_factorized_positive_lease_all_profiles --nocapture --test-threads=1
$K --exact tests::cont1100_gamma_factorized_positive_lease_scale --ignored --nocapture --test-threads=1
$K --exact tests::cont1100_gamma_competing_writers_under_positive_lease --nocapture --test-threads=1
$K --exact tests::cont1100_gamma_lease_staging_wal_crash_all_profiles --nocapture --test-threads=1
CFMD_B1051_AUDIT_VMF=1 $K gamma --test-threads=1
$K checkpoint_compaction --test-threads=1
$K seven_real_sigkill --test-threads=1
$K cont1058 --test-threads=1
# D is kernel-durability's test executable.
$D migration --test-threads=1
$D --exact native_causal_journal::tests::cont1092_extent_process_crash_each_durable_boundary --nocapture --test-threads=1
```

For the allocation oracle use `CFMD_ALLOC_PHASES=1` in both size invocations; see `GAMMA_PHASES.json` for exact per-domain recorded lines. `COMMANDS.json` records actual statuses (including failures, interruptions and intermediate attempts). No aggregate suite pass can be inferred from interrupted runs. For release comparison build `cargo build --release --offline --locked -j1 -p cfmd --example cont1051_scalar_effect_probe --example cont1061_gamma_bag_probe --example cont1091_admission_probe` then run the unchanged `tools/cont100_sqlite_gate/public_matrix1051.py` (scalar, `--mode effects`) and `gamma_bag_matrix1061.py` (Gamma), with `--sizes 4096 --pairs 4 --cycles 8 --warmup 2 --cpu 0`, distinct fresh run/output directories. Do not substitute debug or stale release outputs.
