#!/bin/bash
# Reproducible external profiler campaign. Prefix contains unpacked Debian 13
# tools from rust-huge-profiler.zip. No system package changes.
set -u
if [ "$#" -ne 6 ]; then echo 'usage: profile_native1074.sh BINARY LABEL FIXTURE_DIR PROFILER_PREFIX OUTPUT_DIR CPU' >&2; exit 2; fi
binary=$(realpath "$1"); label=$2; fixtures=$(realpath "$3"); prefix=$(realpath "$4"); r=$(realpath -m "$5"); cpu=$6
mkdir -p "$r"; cd "$r" || exit 2
p="$prefix/usr/bin"
export LD_LIBRARY_PATH="$prefix/usr/lib/x86_64-linux-gnu${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
export VALGRIND_LIB="$prefix/usr/libexec/valgrind"
for mode in head wal; do
 for profiler in perfstat perf heaptrack callgrind strace dhat cachegrind massif memcheck; do
  work="$r/$label-$mode.work"; cp "$fixtures/$mode.db" "$work" || exit 3
  base="$label-$mode-$profiler"; args=("$binary" read "$work" 4096 16 33)
  sha256sum "$binary" "$work" >>"$base.identity"
  case $profiler in
   perfstat) timeout 30 taskset -c "$cpu" "$p/perf" stat -e cpu-clock,task-clock,context-switches,page-faults -o "$base.report" -- "${args[@]}" >"$base.log" 2>&1; rc=$?;;
   perf) timeout 30 taskset -c "$cpu" "$p/perf" record -e cpu-clock:u -F 1999 --call-graph dwarf,8192 -o "$base.data" -- "${args[@]}" >"$base.log" 2>&1; rc=$?; if [ "$rc" = 0 ]; then "$p/perf" report --stdio --no-children --percent-limit 0.4 -i "$base.data" >"$base.report" 2>&1; fi;;
   heaptrack) timeout 45 taskset -c "$cpu" "$p/heaptrack" --record-only -o "$base" "${args[@]}" >"$base.log" 2>&1; rc=$?; f=$(find . -maxdepth 1 \( -name "$base*.gz" -o -name "$base*.zst" \) | head -1); if [ "$rc" = 0 ] && [ -n "$f" ]; then "$p/heaptrack_print" -f "$f" >"$base.report" 2>&1; fi;;
   callgrind) timeout 60 taskset -c "$cpu" "$p/valgrind" --tool=callgrind --callgrind-out-file="$base.out" "${args[@]}" >"$base.log" 2>&1; rc=$?; if [ "$rc" = 0 ]; then "$p/callgrind_annotate" --inclusive=yes --threshold=90 "$base.out" >"$base.report" 2>&1; fi;;
   strace) timeout 30 taskset -c "$cpu" "$p/strace" -f -c -o "$base.report" "${args[@]}" >"$base.log" 2>&1; rc=$?;;
   dhat) timeout 60 taskset -c "$cpu" "$p/valgrind" --tool=dhat --dhat-out-file="$base.out" "${args[@]}" >"$base.log" 2>&1; rc=$?;;
   cachegrind) timeout 60 taskset -c "$cpu" "$p/valgrind" --tool=cachegrind --cache-sim=yes --branch-sim=yes --cachegrind-out-file="$base.out" "${args[@]}" >"$base.log" 2>&1; rc=$?; if [ "$rc" = 0 ]; then "$p/cg_annotate" "$base.out" >"$base.report" 2>&1; fi;;
   massif) timeout 60 taskset -c "$cpu" "$p/valgrind" --tool=massif --time-unit=B --massif-out-file="$base.out" "${args[@]}" >"$base.log" 2>&1; rc=$?; if [ "$rc" = 0 ]; then "$p/ms_print" "$base.out" >"$base.report" 2>&1; fi;;
   memcheck) timeout 90 taskset -c "$cpu" "$p/valgrind" --tool=memcheck --leak-check=summary --error-exitcode=97 "${args[@]}" >"$base.log" 2>&1; rc=$?;;
  esac
  echo "$base exit=$rc oracle=$(grep -c 'ORACLE,PASS' "$base.log")" | tee -a profile-exits.txt
  rm -f "$work"
 done
done
