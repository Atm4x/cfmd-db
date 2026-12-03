#!/usr/bin/env bash
set -u
export PATH=/mnt/data/rust-toolchain/bin:$PATH
export CARGO_TARGET_DIR=/mnt/data/cfmd_cont446_target
export CARGO_BUILD_JOBS=2
cd /mnt/data/cfmd_cont449
mkdir -p CONT449_EVIDENCE
run() {
  local key="$1"; shift
  "$@" > "CONT449_EVIDENCE/${key}.log" 2>&1
  local status=$?
  printf '%s\n' "$status" > "CONT449_EVIDENCE/${key}.exit"
  printf '%s EXIT=%s\n' "$key" "$status" >> CONT449_EVIDENCE/RUN_STATUS.txt
  return "$status"
}
run targeted cargo test --offline --locked -p kernel-plan --lib cont449 -- --test-threads=1 || exit 101
for p in kernel-schema kernel-model kernel-query kernel-plan kernel-durability kernel-revision kernel-transport cfmd-runtime cfmd; do
  run "${p}_lib" cargo test --offline --locked -p "$p" --lib -- --test-threads=1 || exit 102
done
for target in end_to_end cont191_native_free_bootstrap cont194_direct_durability_hostile; do
  run "$target" cargo test --offline --locked -p cfmd-runtime --test "$target" -- --test-threads=1 || exit 103
done
run scoped_check cargo check --offline --locked --tests -p kernel-schema -p kernel-model -p kernel-query -p kernel-plan -p kernel-durability -p kernel-revision -p kernel-transport -p cfmd-runtime -p cfmd || exit 104
run workspace_check cargo check --offline --locked --tests
exit 0
