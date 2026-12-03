#!/bin/bash
# Separate instruction counts for exact public function boundaries. The whole
# public probe still executes and validates its oracle; only selected calls
# contribute to Callgrind counters. Not a native wall-clock benchmark.
set -eu
if [ "$#" -ne 5 ]; then echo 'usage: profile_scoped1075.sh BINARY FIXTURE PROFILER_PREFIX OUTPUT_DIR CPU' >&2; exit 2; fi
binary=$(realpath "$1"); fixture=$(realpath "$2"); prefix=$(realpath "$3"); out=$(realpath -m "$4"); cpu=$5
mkdir -p "$out"; cd "$out"
p="$prefix/usr/bin"
export LD_LIBRARY_PATH="$prefix/usr/lib/x86_64-linux-gnu${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
export VALGRIND_LIB="$prefix/usr/libexec/valgrind"
for scope in historical context typed_point; do
 case $scope in
 historical) symbol='<cfmd_runtime::runtime::Database>::at';;
 context) symbol='<cfmd_runtime::runtime::Database>::context::<cont1066_point_probe::Model>';;
 typed_point) symbol='<cfmd_runtime::source_scope488::SourceScopedContext488>::get_object492::<cont1066_point_probe::Item>';;
 esac
 cp "$fixture" "$scope.db"
 sha256sum "$binary" "$scope.db" > "$scope.identity"
 printf '%s\n' "$symbol" >> "$scope.identity"
 rc=0
 timeout 60 taskset -c "$cpu" "$p/valgrind" --tool=callgrind --collect-atstart=no --toggle-collect="$symbol" --callgrind-out-file="$scope.out" "$binary" read "$scope.db" 4096 16 33 >"$scope.log" 2>&1 || rc=$?
 oracle=$(grep -c 'ORACLE,PASS' "$scope.log" || true)
 echo "$scope exit=$rc oracle=$oracle" >> exits.txt
 test "$rc" = 0 && test "$oracle" = 1
 "$p/callgrind_annotate" --inclusive=no --threshold=95 "$scope.out" > "$scope.self.report"
 "$p/callgrind_annotate" --inclusive=yes --threshold=95 "$scope.out" > "$scope.inclusive.report"
 rm -f "$scope.db"
done
