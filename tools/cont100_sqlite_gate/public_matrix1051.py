"""Frozen public matched scalar matrix. Exact oracle precedes accepted timing."""
import argparse
import csv
import json
import math
import os
import pathlib
import random
import signal
import statistics
import subprocess
import tempfile
import time
from collections import defaultdict


def expected(n, cycles):
    rows = {k: 2*k for k in range(1, n+1)}
    out = []
    tx = (n+127)//128
    for c in range(cycles):
        key = c % n + 1
        out.append(f"POINT,{c},{key},{rows[key]}")
        rows[key] = 1000000000+c
        tx += 3
    out.extend(f"STATE,{k},{v}" for k,v in sorted(rows.items()))
    out.extend(f"RECEIPT,{k},{k}" for k in range(1,tx+1))
    return out


def expected_effects(n, cycles):
    rows={}; out=[]; history=[]; tx=1
    def commit(changes, live=True):
        nonlocal tx
        changes=sorted(changes)
        for direction,k,v in changes:
            if direction==-1: assert rows.pop(k)==v
            else: assert k not in rows; rows[k]=v
        history.append(f"RECEIPT,{tx},{tx}")
        for d,k,v in changes:
            history.append(f"EFFECT,{tx},{d},{k},{v}")
            if live: out.append(f"DELTA,{tx},{d},{k},{v}")
        tx+=1
    for first in range(1,n+1,128): commit([(1,k,k%64) for k in range(first,min(n+1,first+128))],False)
    for c in range(cycles):
        key=(c*2654435761 % n)+1; key2=key%n+1; temp=n+2*c+1; temp2=temp+1
        out.append(f"POINT,{c},{key},{rows[key]}")
        out.extend(f"FILTER,{c},{k},{v}" for k,v in sorted(rows.items()) if 12<=v<=15)
        cutoff=sorted(rows.values(),reverse=True)[2]
        out.extend(f"TOP,{c},{k},{v}" for k,v in sorted(rows.items()) if v>=cutoff)
        commit([(1,temp,-temp)])
        commit([(-1,key,rows[key]),(1,key,1000000000+c)])
        commit([(1,temp2,-temp2),(-1,key2,rows[key2]),(1,key2,2000000000+c),(-1,temp,-temp)])
        commit([(-1,temp2,-temp2)])
        commit([(1,temp2,-temp2)])
        commit([(-1,temp2,-temp2)])
    out.append('PAST,1,1')
    out.extend(f"STATE,{k},{v}" for k,v in sorted(rows.items()))
    out.extend(history)
    return out


def percentile(xs, p):
    return sorted(xs)[max(0, math.ceil(len(xs)*p)-1)]


def main():
    p = argparse.ArgumentParser(description=__doc__)
    for key in ('cfmd','sqlite','output'):
        p.add_argument(key, type=pathlib.Path)
    p.add_argument('--sizes', type=int, nargs='+', default=[128,4096,32768])
    p.add_argument('--pairs', type=int, default=6)
    p.add_argument('--cycles', type=int, default=28)
    p.add_argument('--warmup', type=int, default=4)
    p.add_argument('--timeout', type=int, default=300)
    p.add_argument('--cpu', type=int, default=None)
    p.add_argument('--mode', choices=['scalar','effects'], default='scalar')
    a=p.parse_args()
    assert a.pairs >= 2 and a.pairs%2==0 and a.cycles>a.warmup>=0 and min(a.sizes)>0
    a.output.mkdir(parents=True,exist_ok=True)
    allrows=[]; runs=[]; failures=[]
    per_cycle=('point','insert','update','delete') if a.mode=='scalar' else ('point','filter','top','insert','update','mixed','delete','retry','inverse','redo')
    once=('reopen',) if a.mode=='scalar' else ('seed','watch_init','history_point','reopen','history')
    ops=per_cycle+once+(() if a.mode=='scalar' else ('delta',))
    with (a.output/'raw.csv').open('w',newline='') as raw:
        writer=csv.writer(raw); writer.writerow(['n','pair','order','engine','op','cycle','ns','included'])
        for n in a.sizes:
            oracle=(expected if a.mode=='scalar' else expected_effects)(n,a.cycles)
            seed=(n+127)//128
            for pair in range(a.pairs):
                order='AB' if pair%2==0 else 'BA'
                for engine in order:
                    stem=f'n{n}-p{pair}-{engine}'
                    with tempfile.TemporaryDirectory(prefix='cfmd1051-') as tmp:
                        path=pathlib.Path(tmp)/'db'
                        cmd=[str((a.cfmd if engine=='A' else a.sqlite).resolve()),str(path),str(n),str(a.cycles)]
                        if a.cpu is not None: cmd=['taskset','-c',str(a.cpu)]+cmd
                        # GNU time supplies per-process peak RSS; no samples overlap.
                        cmd=['/usr/bin/time','-f','%M,%U,%S,%e','-o',str((a.output/(stem+'.resource')).resolve())]+cmd
                        env=dict(os.environ)
                        for k in ('CFMD_PASS653_PROFILE','CFMD_RND135_DIAG','CFMD_PASS652_DIAG'): env.pop(k,None)
                        start=time.monotonic()
                        proc=subprocess.Popen(cmd,stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True,env=env,start_new_session=True)
                        try:
                            stdout,stderr=proc.communicate(timeout=a.timeout)
                        except subprocess.TimeoutExpired:
                            os.killpg(proc.pid,signal.SIGKILL)
                            stdout,stderr=proc.communicate()
                            (a.output/(stem+'.stdout')).write_text(stdout)
                            (a.output/(stem+'.stderr')).write_text(stderr)
                            failures.append({'n':n,'pair':pair,'engine':engine,'reason':'timeout'})
                            print(stem,'TIMEOUT',flush=True); continue
                        r=subprocess.CompletedProcess(cmd,proc.returncode,stdout,stderr)
                        (a.output/(stem+'.stdout')).write_text(r.stdout)
                        (a.output/(stem+'.stderr')).write_text(r.stderr)
                        files={str(f.relative_to(tmp)):f.stat().st_size for f in pathlib.Path(tmp).rglob('*') if f.is_file()}
                        semantic=[]; samples={}; phases=[]
                        try:
                            assert r.returncode==0, f'exit {r.returncode}'
                            for line in r.stdout.splitlines():
                                if line.startswith('SAMPLE,'):
                                    _,op,c,ns=line.split(','); key=(op,int(c)); assert key not in samples and int(ns)>0
                                    samples[key]=int(ns)
                                elif line.startswith('PHASE,'): phases.append(line)
                                elif line.startswith(('STATE,','POINT,','RECEIPT,','FILTER,','TOP,','DELTA,','EFFECT,','PAST,')): semantic.append(line)
                                else: raise ValueError(f'unexpected line {line}')
                            if semantic!=oracle:
                                first=next((i for i,(l,r) in enumerate(zip(semantic,oracle)) if l!=r),min(len(semantic),len(oracle)))
                                raise ValueError(f'independent oracle mismatch at {first}: actual={semantic[first:first+2]} expected={oracle[first:first+2]} counts={len(semantic)}/{len(oracle)}')
                            keys={(op,c) for op in per_cycle for c in range(a.cycles)}|{(op,0) for op in once}
                            if a.mode=='effects': keys|={('delta',t) for t in range(seed+1,seed+1+6*a.cycles)}
                            assert set(samples)==keys, f'sample key mismatch {set(samples)^keys}'
                        except (AssertionError,ValueError) as e:
                            failures.append({'n':n,'pair':pair,'engine':engine,'reason':str(e)})
                            print(stem,'FAIL',str(e),flush=True);continue
                        resources=(a.output/(stem+'.resource')).read_text().strip().split(',')
                        runs.append({'n':n,'pair':pair,'engine':engine,'order':order,'records':len(semantic),'peak_rss_kib':int(resources[0]),'user_s':float(resources[1]),'system_s':float(resources[2]),'wall_s':time.monotonic()-start,'after_close_bytes':sum(files.values()),'files':files})
                        for (op,c),ns in sorted(samples.items()):
                            included=op in once or (c>=seed+1+6*a.warmup if op=='delta' else c>=a.warmup)
                            row=(n,pair,order,engine,op,c,ns,int(included)); writer.writerow(row); allrows.append(row)
                        raw.flush()
                        print(stem,'PASS',len(semantic),'records',f'{time.monotonic()-start:.3f}s',flush=True)
    groups=defaultdict(list); byrun=defaultdict(list)
    for n,pair,_,engine,op,c,ns,included in allrows:
        if included: groups[n,op,engine].append(ns);byrun[n,op,pair,engine].append(ns)
    summary=[]; rng=random.Random(1051)
    for n in a.sizes:
        for op in ops:
            pairs=[pair for pair in range(a.pairs) if byrun[n,op,pair,'A'] and byrun[n,op,pair,'B']]
            if not pairs: continue
            ratios=[statistics.median(byrun[n,op,p,'A'])/statistics.median(byrun[n,op,p,'B']) for p in pairs]
            result={'n':n,'op':op,'pairs':len(pairs),'ratio_paired':statistics.median(ratios),'pair_min':min(ratios),'pair_max':max(ratios)}
            for engine in 'AB':
                xs=[v for p in pairs for v in byrun[n,op,p,engine]]
                result[engine]={'count':len(xs),'p50_ns':statistics.median(xs),'p95_ns':percentile(xs,.95),'min_ns':min(xs),'max_ns':max(xs)}
            result['ratio_pooled_p50']=result['A']['p50_ns']/result['B']['p50_ns']
            boots=[statistics.median(rng.choices(ratios,k=len(ratios))) for _ in range(2000)]
            result['bootstrap_95']=[percentile(boots,.025),percentile(boots,.975)]
            summary.append(result)
    report={'configuration':{'sizes':a.sizes,'pairs':a.pairs,'cycles':a.cycles,'warmup':a.warmup,'cpu':a.cpu,'timeout_s':a.timeout},'runs':runs,'failures':failures,'summary':summary,'scope':('scalar row/receipt parity only' if a.mode=='scalar' else 'linear scalar effect/receipt and scan delta parity, no general Bag/Gamma/Watch semantics or crash equivalence')+'; no gate promotion', 'mode':a.mode}
    (a.output/'summary.json').write_text(json.dumps(report,indent=2)+'\n')
    for r in summary:
        print(f"N={r['n']} {r['op']:<6} {r['A']['p50_ns']/1000:10.2f}us / {r['B']['p50_ns']/1000:10.2f}us = {r['ratio_paired']:.2f}x ({r['pairs']} pairs)")
    if failures: raise SystemExit(1)


if __name__=='__main__': main()
