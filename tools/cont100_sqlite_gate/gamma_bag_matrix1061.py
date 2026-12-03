#!/usr/bin/env python3
import argparse, collections, hashlib, json, os, pathlib, statistics, subprocess, time

def expected(n,cycles):
    left=[];right=[]
    def row(g,upper,v): return (('K' if upper else 'k')+str(g),str(v))
    for g in range(n//4):
        left.extend([row(g,True,2*g),row(g,False,2*g),row(g,True,2*g+1),row(g,False,2*g+1)])
        if g%4!=3:right.extend([row(g,True,g),row(g,False,g)])
    initial_l=left.copy();initial_r=right.copy();result={}
    def pair(l,r):
        groups=collections.defaultdict(list)
        for a in r:groups[a[0].lower()].append(a)
        return ([a+b for a in l for b in groups.get(a[0].lower(),[])],[a for a in l if a[0].lower() not in groups])
    def delete(rows,g,v):
        request=row(g,False,v)
        pos=next(i for i,r in enumerate(rows) if (r[0].lower(),r[1])==request)
        rows.pop(pos)
    for c in range(cycles):
        result['join',c],result['anti',c]=pair(left,right)
        delete(left,c,2*c);left.append(row(c,True,2*c))
        if c%4==3:right.extend([row(c,True,c),row(c,False,c)])
        else:delete(right,c,c);delete(right,c,c)
    result['left',-1]=left;result['right',-1]=right
    result['final_join',-1],result['final_anti',-1]=pair(left,right)
    result['history_left',-1]=initial_l;result['history_right',-1]=initial_r
    result['history_join',-1],result['history_anti',-1]=pair(initial_l,initial_r)
    return result

def validate(log,n,cycles,warmup):
    rows=collections.defaultdict(list);counts={};samples=collections.defaultdict(list);receipts=[];alloc=[];complete=False
    for line in log.read_text().splitlines():
        a=line.split(',')
        if a[0]=='ROW':rows[a[1],int(a[2])].append(tuple(a[3:]))
        elif a[0]=='COUNT':
            k=a[1],int(a[2]);assert k not in counts;counts[k]=int(a[3])
        elif a[0]=='SAMPLE':
            op,c,ns=a[1],int(a[2]),int(a[3]);assert ns>=0
            if c<0 or c>=warmup:samples[op].append(ns)
        elif a[0]=='ALLOC':alloc.append(a[1:])
        elif line=='COMPLETE':complete=True
        elif a[0]=='RECEIPT':receipts.append(int(a[1]))
    oracle=expected(n,cycles);assert complete
    assert set(counts)==set(oracle) and not(set(rows)-set(oracle))
    for key,desired in oracle.items():
        actual=rows[key];assert counts[key]==len(actual)==len(desired),(key,counts[key],len(actual),len(desired))
        if key[0] in ('left','right','history_left','history_right'):assert actual==desired,(key,'ordered raw scan mismatch')
        else:assert collections.Counter(actual)==collections.Counter(desired),(key,'raw multiset mismatch')
    assert sorted(receipts)==list(range(1,n//128+cycles+1))
    for op in ['join','anti','mixed']:assert len(samples[op])==cycles-warmup
    for op in ['seed','reopen','left','right','final_join','final_anti','history_admit','history_left','history_right','history_join','history_anti','receipts']:assert len(samples[op])==1
    return {k:statistics.median(v) for k,v in samples.items()},alloc

def main():
    p=argparse.ArgumentParser();p.add_argument('cfmd');p.add_argument('sqlite');p.add_argument('root');p.add_argument('--sizes',type=int,nargs='+',default=[128,4096]);p.add_argument('--pairs',type=int,default=4);p.add_argument('--cycles',type=int,default=8);p.add_argument('--warmup',type=int,default=2);p.add_argument('--cpu',type=int,default=2);p.add_argument('--timeout',type=int,default=60);args=p.parse_args();root=pathlib.Path(args.root);root.mkdir(exist_ok=True,parents=True)
    runs=[];failures=[];env=os.environ.copy()
    for k in ['CFMD_HISTORY1055_AUDIT','CFMD_B1051_AUDIT_VMF','CFMD_ALLOC_PHASES','CFMD_PASS653_PROFILE']:env.pop(k,None)
    for n in args.sizes:
        for pair in range(args.pairs):
            for mode in (['cfmd','sqlite'] if pair%2==0 else ['sqlite','cfmd']):
                name=f'n{n}-p{pair}-{mode}';db=root/(name+'.db');log=root/(name+'.log');rss=root/(name+'.rss')
                binary=args.cfmd if mode=='cfmd' else args.sqlite
                try:
                    with log.open('w') as f:subprocess.run(['/usr/bin/time','-f','%M','-o',str(rss),'taskset','-c',str(args.cpu),binary,str(db),str(n),str(args.cycles)],stdout=f,stderr=subprocess.STDOUT,check=True,timeout=args.timeout,env=env)
                    samples,alloc=validate(log,n,args.cycles,args.warmup)
                    files=list(root.glob(db.name+'*'));sizes={f.name:f.stat().st_size for f in files if f.is_file()};runs.append(dict(n=n,pair=pair,mode=mode,samples=samples,alloc=alloc,rss_kib=int(rss.read_text()),file_bytes=sizes));print(name,'ORACLE PASS',flush=True)
                except Exception as e:
                    failures.append([name,repr(e)]);print(name,'FAIL',repr(e),flush=True)
                finally:
                    for f in root.glob(db.name+'*'):
                        if f.is_file():f.unlink()
                (root/'raw.json').write_text(json.dumps({'runs':runs,'failures':failures},indent=2))
    summary=[]
    for n in args.sizes:
        pairs=[(a,b) for a in runs for b in runs if a['n']==b['n']==n and a['pair']==b['pair'] and a['mode']=='cfmd' and b['mode']=='sqlite']
        if not pairs:continue
        for op in pairs[0][0]['samples']:
            av=[a['samples'][op] for a,b in pairs];bv=[b['samples'][op] for a,b in pairs];ratios=[a/max(1,b) for a,b in zip(av,bv)]
            summary.append(dict(n=n,op=op,pairs=len(pairs),cfmd_ns=statistics.median(av),sqlite_ns=statistics.median(bv),ratio=statistics.median(ratios),ratio_min=min(ratios),ratio_max=max(ratios)))
    (root/'summary.json').write_text(json.dumps({'configuration':vars(args),'runs':runs,'failures':failures,'summary':summary},indent=2))
    print('RUNS',len(runs),'FAILURES',failures)
    for r in summary:print(r['n'],r['op'],round(r['cfmd_ns']/1e6,5),round(r['sqlite_ns']/1e6,5),round(r['ratio'],3))
    if failures or len(runs)!=len(args.sizes)*args.pairs*2:raise SystemExit(1)
if __name__=='__main__':main()
