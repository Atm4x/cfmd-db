#!/usr/bin/env bash
export PATH=/mnt/data/rust-1.98.1/bin:$PATH CARGO_TARGET_DIR=/mnt/data/cfmd_target CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=2
cd /mnt/data/cfmd_cont478
cargo test -p cfmd --test cont473_atomic_scalar --offline --quiet > CONT478_EVIDENCE/targeted2.log 2>&1
printf '%s\n' "$?" > CONT478_EVIDENCE/targeted2.exit
