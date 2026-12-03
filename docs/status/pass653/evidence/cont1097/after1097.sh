#!/bin/bash
source /tmp/env1096.sh
while [ ! -f /tmp/publicall1097final.exit ]; do
 for s in kernel1097final release1097final checkall1097final; do if [ -f /tmp/$s.exit ] && [ "$(cat /tmp/$s.exit)" != 0 ]; then exit 1; fi; done
 sleep 2
done
cp /tmp/cf-target1087/release/examples/cont1091_admission_probe /tmp/admission1097-release.bin
bash /tmp/measure1097.sh
step matchedscalar1097 python tools/cont100_sqlite_gate/public_matrix1051.py /tmp/cf-target1087/release/examples/cont1051_scalar_effect_probe /tmp/scalar1096-release.bin /tmp/measure1097/matched-scalar --mode effects --sizes 4096 --pairs 4 --cycles 8 --warmup 2 --cpu 0
step probe1097matched python /tmp/admission1097.py matched
step scale1097 python /tmp/scale1097.py matched
step kernel1097finalptr cargo test --offline --locked -j3 -p kernel-plan --lib cont1089_passthrough_gamma_pair_retained_across_unrelated_retry -- --nocapture --test-threads=1
b=$(sed -n 's/^     Running unittests src\/lib.rs (\(.*\))$/\1/p' /tmp/kernel1097finalptr.log|tail -1)
if [ ! -x "$b" ]; then b=$(sed -n 's/^     Running unittests src\/lib.rs (\(.*\))$/\1/p' /tmp/kernel1097final.log|tail -1); fi
[ -x "$b" ] || exit 1
mkdir -p /tmp/phases1097; sha256sum "$b" >/tmp/phases1097/binary.sha256
for i in 1 2 3; do
 /usr/bin/time -v env CFMD_ALLOC_PHASES=1 taskset -c 3 "$b" --exact tests::cont1087_rowlocal_multi_record_tail_and_overflow_fail_closed --nocapture --test-threads=1 >/tmp/phases1097/${i}.log 2>&1
 echo $? >/tmp/phases1097/${i}.exit
done
step kernel1097scaleprofile env CFMD_ALLOC_PHASES=1 taskset -c 3 "$b" --exact tests::cont1096_rowlocal_32768_delta_cold_oracle --nocapture --test-threads=1
bash /tmp/profile1097.sh
