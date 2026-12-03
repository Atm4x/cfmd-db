#!/usr/bin/env python3
"""Compare exact field diff over identical retained delta trees."""
import argparse
import hashlib
import json
import os
import pathlib
import statistics
import subprocess
import tempfile


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('old')
    p.add_argument('new')
    p.add_argument('output', type=pathlib.Path)
    p.add_argument('--sizes', nargs='+', type=int, default=[4096,32768])
    p.add_argument('--blocks', type=int, default=3)
    p.add_argument('--loops', type=int, default=32)
    p.add_argument('--cpu', type=int, default=2)
    a = p.parse_args()
    paths = {'old':a.old, 'new':a.new}
    records = []
    env = dict(os.environ)
    env.pop('CFMD_ALLOC_PHASES', None)
    env.pop('CFMD_PASS653_PROFILE', None)
    fields = ['n','loops','elapsed_ns','alloc','grow','requested','live_delta','heap_peak','metadata_requested','persistent_requested','value_requested','persistent_live_delta','persistent_peak']
    hashes = {k:hashlib.sha256(pathlib.Path(v).read_bytes()).hexdigest() for k,v in paths.items()}
    with tempfile.TemporaryDirectory() as tmp:
        rss = pathlib.Path(tmp)/'rss'
        for n in a.sizes:
            for i,mode in enumerate(['old','new','new','old']*a.blocks):
                result = subprocess.run(['/usr/bin/time','-f','%M','-o',str(rss),'taskset','-c',str(a.cpu),paths[mode],str(n),str(a.loops)],capture_output=True,text=True,env=env,timeout=60)
                assert result.returncode==0 and 'ORACLE,PASS' in result.stdout.splitlines(), result.stdout+result.stderr
                line = next(l for l in result.stdout.splitlines() if l.startswith('RESULT,'))
                record = dict(zip(fields,map(int,line.split(',')[1:]),strict=True))
                assert record['n']==n and record['loops']==a.loops
                record.update(mode=mode,index=i,rss_kib=int(rss.read_text()),oracle='PASS',ns_per_diff=record['elapsed_ns']/a.loops)
                records.append(record)
    medians = []
    for n in a.sizes:
        for mode in paths:
            rows = [r for r in records if r['n']==n and r['mode']==mode]
            medians.append(dict(n=n,mode=mode,count=len(rows),min_ns=min(r['ns_per_diff'] for r in rows),max_ns=max(r['ns_per_diff'] for r in rows),
                **{k:statistics.median(r[k] for r in rows) for k in fields[2:]+['ns_per_diff','rss_kib']}))
    a.output.write_text(json.dumps(dict(binary_sha256=hashes,cpu=a.cpu,runs=records,medians=medians),indent=2)+'\n')
    print('ORACLE PASS',len(records))
    for r in medians:print(r['n'],r['mode'],r['ns_per_diff']/1000,r['requested'],r['alloc'])


if __name__=='__main__':main()
