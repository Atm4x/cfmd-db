#!/usr/bin/env python3
"""Compare two frozen Rust kernel-plan release-test binaries on public PhysicalStore transitions.

python tools/cont893_full_store_ab/run.py CONT891_TEST_BINARY CONT893_TEST_BINARY OUT_DIR
CFMD893_PROCESSES=7 optionally overrides paired-process count.
"""
import csv
import os
import re
import statistics
import subprocess
import sys
from pathlib import Path

baseline, candidate, output = [Path(x).resolve() for x in sys.argv[1:4]]
output.mkdir(parents=True, exist_ok=True)
processes = int(os.environ.get('CFMD893_PROCESSES', '7'))
shapes = [(8192, 32, 0), (8192, 8192, 0), (8192, 32, 1),
          (8192, 8192, 1), (32768, 32, 0), (32768, 32, 1)]
raw = []

def percentile(values, quantile):
    ordered = sorted(values)
    return ordered[min(len(ordered) - 1, int((len(ordered) - 1) * quantile))]

for rows, classes, warm in shapes:
    for trial in range(processes):
        order = [('CONT891', baseline), ('CONT893', candidate)]
        if trial % 2:
            order.reverse()
        for version, binary in order:
            env = os.environ.copy()
            env.update(CFMD_CONT891_VARIANT='batch', CFMD_CONT891_ROWS=str(rows),
                       CFMD_CONT891_CLASSES=str(classes), CFMD_CONT891_WARM=str(warm),
                       CFMD_CONT891_REPS='9')
            command = ['/usr/bin/time', '-f', 'CFMD893_RSS=%M', 'taskset', '-c', '0',
                       str(binary), '--ignored', '--nocapture',
                       'bench_cont891_public_physical_store_real_delta']
            completed = subprocess.run(command, env=env, capture_output=True,
                                       text=True, timeout=180)
            log = completed.stdout + '\n' + completed.stderr
            (output / f'{rows}_{classes}_{warm}_{version}_{trial}.log').write_text(log)
            if completed.returncode:
                raise RuntimeError(f'failed {rows}/{classes}/{warm}/{version}/{trial}: {log[-1500:]}')
            match = re.search(r'CONT891_BENCH variant=batch rows=\d+ classes=\d+ warm=\w+ ns=\[([^]]+)\]', log)
            rss = re.search(r'CFMD893_RSS=(\d+)', log)
            if not match or not rss:
                raise RuntimeError(f'missing metrics: {log[-1500:]}')
            ns = [int(value.strip()) for value in match.group(1).split(',')]
            datum = dict(rows=rows, classes=classes, warm=warm, trial=trial, version=version,
                         p50_us=percentile(ns, .5)/1000,
                         p95_us=percentile(ns, .95)/1000,
                         p99_us=percentile(ns, .99)/1000,
                         peak_rss_kib=int(rss.group(1)), samples_ns=';'.join(map(str, ns)))
            raw.append(datum)
            print('RUN', rows, classes, warm, trial, version, datum['p50_us'], datum['peak_rss_kib'], flush=True)

with (output / 'raw.csv').open('w', newline='') as handle:
    writer = csv.DictWriter(handle, fieldnames=list(raw[0]))
    writer.writeheader()
    writer.writerows(raw)

summaries = []
for rows, classes, warm in shapes:
    versions = {version: [r for r in raw if (r['rows'], r['classes'], r['warm'], r['version']) ==
                 (rows, classes, warm, version)] for version in ('CONT891', 'CONT893')}
    def metric(version, key):
        return statistics.median(row[key] for row in versions[version])
    old = metric('CONT891', 'p50_us')
    new = metric('CONT893', 'p50_us')
    summaries.append(dict(rows=rows, classes=classes, warm=warm, processes=processes,
                          baseline_p50_us=old, candidate_p50_us=new, speedup=old/new,
                          baseline_p95_us=metric('CONT891', 'p95_us'),
                          candidate_p95_us=metric('CONT893', 'p95_us'),
                          baseline_p99_us=metric('CONT891', 'p99_us'),
                          candidate_p99_us=metric('CONT893', 'p99_us'),
                          baseline_rss_kib=metric('CONT891', 'peak_rss_kib'),
                          candidate_rss_kib=metric('CONT893', 'peak_rss_kib')))
with (output / 'summary.csv').open('w', newline='') as handle:
    writer = csv.DictWriter(handle, fieldnames=list(summaries[0]))
    writer.writeheader()
    writer.writerows(summaries)
for row in summaries:
    print('SUMMARY', row, flush=True)
