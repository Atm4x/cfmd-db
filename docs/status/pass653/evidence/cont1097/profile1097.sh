#!/bin/bash
P=/tmp/prof1087/prefix; O=/tmp/prof1097; mkdir -p "$O"; cd "$O"
if [ -f exits.txt ] && [ "$(grep -c 'exit=0 oracle=1' exits.txt)" = 3 ]; then exit 0; fi
export LD_LIBRARY_PATH="$P/usr/lib/x86_64-linux-gnu" VALGRIND_LIB="$P/usr/libexec/valgrind" PATH="$P/usr/bin:$PATH"
b=$(sed -n 's/^     Running unittests src\/lib.rs (\(.*\))$/\1/p' /tmp/kernel1097finalptr.log | tail -1)
sha256sum "$b" >binary.sha256
args=("$b" --exact tests::cont1087_rowlocal_carrier_catchup_two_retries_noninjective_bag --test-threads=1)
for name in callgrind heaptrack memcheck; do
 rc=0
 case "$name" in
 callgrind) timeout 40 taskset -c 4 "$P/usr/bin/valgrind" --tool=callgrind --callgrind-out-file=callgrind.out "${args[@]}" >callgrind.log 2>&1 || rc=$?; [ "$rc" = 0 ] && "$P/usr/bin/callgrind_annotate" --inclusive=yes --threshold=95 callgrind.out >callgrind.report 2>&1;;
 heaptrack) timeout 40 taskset -c 4 "$P/usr/bin/heaptrack" --record-only -o migration "${args[@]}" >heaptrack.log 2>&1 || rc=$?; f=$(find . -maxdepth 1 \( -name 'migration*.gz' -o -name 'migration*.zst' \) | head -1); [ "$rc" = 0 ] && [ -n "$f" ] && "$P/usr/bin/heaptrack_print" -f "$f" >heaptrack.report 2>&1;;
 memcheck) timeout 40 taskset -c 4 "$P/usr/bin/valgrind" --tool=memcheck --leak-check=summary --error-exitcode=97 "${args[@]}" >memcheck.log 2>&1 || rc=$?;;
 esac
 echo "$name exit=$rc oracle=$(grep -c 'test result: ok. 1 passed' "$name.log" || true)" | tee -a exits.txt
 done
