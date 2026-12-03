#!/bin/bash
set +e
export PATH=/mnt/data/rust-install/bin:$PATH
export CARGO_TARGET_DIR=/mnt/data/cfmd452-target
cd /mnt/data/cfmd_cont452 || exit 99
mkdir -p CONT452_EVIDENCE
for pkg in kernel-schema kernel-model kernel-query kernel-plan kernel-durability kernel-revision kernel-transport cfmd-runtime cfmd; do
  cargo test --offline --locked -j 2 -p "$pkg" --lib -- --test-threads=1 > "CONT452_EVIDENCE/${pkg}.log" 2>&1
  echo "$?" > "CONT452_EVIDENCE/${pkg}.exit"
done
cargo test --offline --locked -j 2 -p cfmd-runtime --test end_to_end -- --test-threads=1 > CONT452_EVIDENCE/end_to_end.log 2>&1
echo "$?" > CONT452_EVIDENCE/end_to_end.exit
for name in cont191_native_free_bootstrap cont194_direct_durability_hostile; do
  cargo test --offline --locked -j 2 -p kernel-plan --test "$name" -- --test-threads=1 > "CONT452_EVIDENCE/${name}.log" 2>&1
  echo "$?" > "CONT452_EVIDENCE/${name}.exit"
done
cargo check --offline --locked -j 2 --tests -p kernel-schema -p kernel-model -p kernel-query -p kernel-plan -p kernel-durability -p kernel-revision -p kernel-transport -p cfmd-runtime -p cfmd > CONT452_EVIDENCE/scoped_check.log 2>&1
echo "$?" > CONT452_EVIDENCE/scoped_check.exit
cargo check --offline --locked -j 2 --tests > CONT452_EVIDENCE/workspace_check.log 2>&1
echo "$?" > CONT452_EVIDENCE/workspace_check.exit
printf '%s\n' finished > CONT452_EVIDENCE/finished
