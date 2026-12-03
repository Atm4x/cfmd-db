#!/usr/bin/env python3
"""Seven-process paired Release A/B for full registered semantic occurrence reuse."""
import argparse
import csv
import os
from pathlib import Path
import re
import statistics
import subprocess

PATTERN = re.compile(r'CONT894_BENCH rows=(\d+) classes=(\d+) ns=\[([^]]+)\]')


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--baseline', required=True)
    parser.add_argument('--candidate', required=True)
    parser.add_argument('--output', required=True)
    parser.add_argument('--pairs', type=int, default=7)
    parser.add_argument('--reps', type=int, default=9)
    args = parser.parse_args()
    out = Path(args.output)
    out.mkdir(parents=True, exist_ok=True)
    rows = []
    for n, cardinality in [(8192, 32), (8192, 8192), (32768, 32)]:
        for pair in range(args.pairs):
            order = ('baseline', 'candidate') if pair % 2 == 0 else ('candidate', 'baseline')
            for variant in order:
                executable = args.baseline if variant == 'baseline' else args.candidate
                env = os.environ.copy()
                env['CFMD_CONT894_ROWS'] = str(n)
                env['CFMD_CONT894_CLASSES'] = str(cardinality)
                env['CFMD_CONT894_REPS'] = str(args.reps)
                cmd = ['taskset', '-c', '0', '/usr/bin/time', '-f', 'CONT894_RSS_KIB=%M',
                       executable, 'storage_impl::cont891_public_store_comparison::bench_cont894_registered_full_row_occurrence_reuse',
                       '--ignored', '--exact', '--nocapture', '--test-threads=1']
                completed = subprocess.run(cmd, env=env, capture_output=True, text=True)
                log = completed.stdout + '\n' + completed.stderr
                (out / f'{n}_{cardinality}_pair{pair}_{variant}.log').write_text(log)
                if completed.returncode:
                    raise RuntimeError(f'{variant} rows={n} classes={cardinality} pair={pair} exit={completed.returncode}')
                match = PATTERN.search(log)
                rss = re.search(r'CONT894_RSS_KIB=(\d+)', log)
                if not (match and rss):
                    raise RuntimeError('missing measurement data')
                samples = [int(x.strip()) for x in match.group(3).split(',')]
                samples.sort()
                rows.append({'rows': n, 'classes': cardinality, 'pair': pair, 'variant': variant,
                             'p50_us': statistics.median(samples)/1000,
                             'p95_us': samples[max(0, int((len(samples)-1)*.95))]/1000,
                             'rss_kib': int(rss.group(1))})
        with (out / 'raw.csv').open('w', newline='') as f:
            w=csv.DictWriter(f,fieldnames=list(rows[0]));w.writeheader();w.writerows(rows)
    summary=[]
    for n, cardinality in [(8192, 32), (8192, 8192), (32768, 32)]:
        a=[r for r in rows if r['rows']==n and r['classes']==cardinality and r['variant']=='baseline']
        b=[r for r in rows if r['rows']==n and r['classes']==cardinality and r['variant']=='candidate']
        old=statistics.median(r['p50_us'] for r in a)
        new=statistics.median(r['p50_us'] for r in b)
        summary.append(dict(rows=n,classes=cardinality,old_p50_us=old,new_p50_us=new,ratio=old/new,
                            old_rss_kib=statistics.median(r['rss_kib'] for r in a),
                            new_rss_kib=statistics.median(r['rss_kib'] for r in b)))
    with (out/'summary.csv').open('w',newline='') as f:
        w=csv.DictWriter(f,fieldnames=list(summary[0]));w.writeheader();w.writerows(summary)
    print('\n'.join(map(str,summary)))


if __name__=='__main__':
    main()
