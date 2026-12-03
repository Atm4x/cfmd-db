#!/usr/bin/env bash
set +e
export PATH=/mnt/data/rust-1.98.1/bin:$PATH CARGO_TARGET_DIR=/mnt/data/cfmd_target CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=2
cd /mnt/data/cfmd_cont478
for target in 'cfmd --test cont473_atomic_scalar' 'cfmd --test cont476_owned_closure' 'cfmd-runtime --lib' 'kernel-plan --lib' 'kernel-query --lib' 'kernel-durability --lib' 'kernel-revision --lib' 'kernel-model --lib' 'kernel-schema --lib' 'kernel-integration --lib' 'kernel-persistent --lib' 'storage-memory --lib' 'cfmd --test public_surface'; do
  safe=$(echo "$target" | tr ' -' '__')
  cargo test -p $target --offline --quiet > CONT478_EVIDENCE/${safe}.log 2>&1
  status=$?
  echo "$safe $status" >> CONT478_EVIDENCE/RUNS.txt
  echo "$safe $status" >> CONT478_EVIDENCE/progress.log
  if [ "$status" != 0 ]; then tail -15 CONT478_EVIDENCE/${safe}.log >> CONT478_EVIDENCE/progress.log; fi
done
cargo check --workspace --tests --offline --quiet > CONT478_EVIDENCE/workspace_check.log 2>&1
status=$?
echo "workspace_check $status" >> CONT478_EVIDENCE/RUNS.txt
echo "workspace_check $status" >> CONT478_EVIDENCE/progress.log
