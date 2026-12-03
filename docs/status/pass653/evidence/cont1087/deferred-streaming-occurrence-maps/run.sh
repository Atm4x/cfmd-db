#!/bin/bash
cd /tmp/cf1087
export PATH=/tmp/rust1087/install/bin:$PATH CARGO_TARGET_DIR=/tmp/cf-target1087 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
mkdir -p /tmp/bulk1087
CFMD_ALLOC_PHASES=1 cargo test --offline --locked -j2 -p kernel-plan --lib cont1087 -- --nocapture --test-threads=1 >/tmp/bulk1087/test.log 2>&1
echo $? >/tmp/bulk1087/test.exit
[ "$(cat /tmp/bulk1087/test.exit)" = 0 ] || exit 1
b=$(sed -n 's/^     Running unittests src\/lib.rs (\(.*\))$/\1/p' /tmp/bulk1087/test.log | tail -1)
sha256sum /tmp/kernel1087-shipped.bin "$b" >/tmp/bulk1087/binary.sha256
for name in cont629_native_migration_concurrent_txid_and_exact_root_admission cont630_native_migration_process_crash_at_wal_boundaries cont717_row_local_rank_bridge_reissues_handles; do
 taskset -c 3 "$b" "$name" --test-threads=1 >/tmp/bulk1087/$name.log 2>&1; echo $? >/tmp/bulk1087/$name.exit
done
for pair in 1 2 3; do
 if [ "$pair" = 2 ]; then order='candidate shipped'; else order='shipped candidate'; fi
 for arm in $order; do
  testbin="$b"; [ "$arm" = shipped ] && testbin=/tmp/kernel1087-shipped.bin
  /usr/bin/time -v env CFMD_ALLOC_PHASES=1 taskset -c 3 "$testbin" --exact tests::cont1087_rowlocal_multi_record_tail_and_overflow_fail_closed --nocapture --test-threads=1 >/tmp/bulk1087/${pair}_${arm}.log 2>&1
  echo $? >/tmp/bulk1087/${pair}_${arm}.exit
 done
done
echo 0 >/tmp/bulk1087/done.exit
