#!/bin/bash
source /tmp/env1096.sh
b=$(sed -n 's/^     Running unittests src\/lib.rs (\(.*\))$/\1/p' /tmp/kernel1097finalptr.log|tail -1)
for f in migration rowlocal gamma; do step "kernel1097sealed$f" "$b" "$f" --test-threads=1; done
for f in cont384 cont389 cont399 cont619 cont714 cont716 cont723 cont866 cont868; do step "kernel1097sealed-$f" "$b" "$f" --test-threads=1; done
