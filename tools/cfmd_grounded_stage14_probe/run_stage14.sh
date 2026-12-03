#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
cargo test --offline --locked -p kernel-grounded-closure --lib
cargo test --offline --locked --release -p kernel-grounded-closure --lib
cargo run --offline --release --manifest-path tools/cfmd_grounded_stage14_probe/Cargo.toml -- verify
cargo run --offline --release --manifest-path tools/cfmd_grounded_stage14_probe/Cargo.toml -- large
cargo run --offline --release --manifest-path tools/cfmd_grounded_stage14_probe/Cargo.toml -- sparse
cargo run --offline --release --features raw --manifest-path tools/cfmd_grounded_stage14_probe/Cargo.toml -- coldwarm
cargo check --offline --locked -p kernel-query -p kernel-plan -p kernel-durability -p kernel-integration
