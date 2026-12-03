#!/bin/bash
cd /tmp/cf1087
M=/tmp/measure1097; mkdir -p "$M"; T=tools/cont100_sqlite_gate; N=/tmp/cf-target1087/release/examples
step(){ local n=$1; shift; date -u +%FT%TZ >"$M/$n.start"; "$@" >"$M/$n.log" 2>&1; echo $? >"$M/$n.exit"; date -u +%FT%TZ >"$M/$n.end"; }
[ "$(cat /tmp/release1097final.exit 2>/dev/null)" = 0 ] || exit 1
step sqlite-scalar python "$T/public_matrix1051.py" "$N/cont1051_scalar_effect_probe" "$M/sqlite_scalar" "$M/sqlite-scalar" --mode effects --sizes 4096 128 --pairs 4 --cycles 8 --warmup 2 --cpu 0
step sqlite-gamma python "$T/gamma_bag_matrix1061.py" "$N/cont1061_gamma_bag_probe" "$M/sqlite_gamma" "$M/sqlite-gamma" --sizes 4096 128 --pairs 4 --cycles 8 --warmup 2 --cpu 0
