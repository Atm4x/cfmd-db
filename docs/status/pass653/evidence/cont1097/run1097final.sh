#!/bin/bash
cd /tmp/cf1087
export PATH=/tmp/rust1087/install/bin:$PATH CARGO_TARGET_DIR=/tmp/cf-target1087 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
step(){ local n=$1; shift; date -u +%FT%TZ >/tmp/$n.start; timeout 360 "$@" >/tmp/$n.log 2>&1; local rc=$?; echo "$rc" >/tmp/$n.exit; date -u +%FT%TZ >/tmp/$n.end; return "$rc"; }
step durability1097final cargo test --offline --locked -j3 -p kernel-durability --lib native_causal_journal -- --nocapture --test-threads=1 || exit 1
step durability1096stagefinal cargo test --offline --locked -j3 -p kernel-durability --test cont1090_staged_migration -- --test-threads=1 || exit 1
step kernel1097final cargo test --offline --locked -j3 -p kernel-plan --lib migration -- --nocapture --test-threads=1 || exit 1
BIN=$(sed -n 's/^     Running unittests src\/lib.rs (\(.*\))$/\1/p' /tmp/kernel1097final.log | tail -1)
for f in cont1097 cont1091 cont1090 cont1087 cont1089 cont629 cont630 rowlocal row_local gamma retention checkpoint_rehydrates cont1032 cont1073 cont177 cont873 cont875 cont125; do step "kernel1097final-$f" "$BIN" "$f" --test-threads=1 || exit 1; done
step release1097final cargo build --offline --locked --release -j3 -p cfmd --example cont1051_scalar_effect_probe --example cont1061_gamma_bag_probe --example cont1091_admission_probe || exit 1
step checkall1097final cargo check --offline --locked --workspace --all-targets -j3 || exit 1
step publicall1097final cargo test --offline --locked -j3 -p cfmd --tests -- --test-threads=1
