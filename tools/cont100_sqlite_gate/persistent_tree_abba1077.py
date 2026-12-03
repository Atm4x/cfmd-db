#!/usr/bin/env python3
"""Paired diagnostic for the actual kernel-persistent examples, not SQLite acceptance."""
import argparse, hashlib, json, pathlib, statistics, subprocess, tempfile

def sha(path):
    with path.open('rb') as f: return hashlib.file_digest(f,'sha256').hexdigest()

def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('baseline',type=pathlib.Path);p.add_argument('candidate',type=pathlib.Path)
    p.add_argument('output',type=pathlib.Path);p.add_argument('--probe',choices=('route','diff'),default='route')
    p.add_argument('--cpu',type=int,default=0);p.add_argument('--pairs',type=int,default=4)
    p.add_argument('--sizes',type=int,nargs='+',default=[4096,262144]);a=p.parse_args()
    assert a.pairs>=2 and a.pairs%2==0
    binary={'baseline':a.baseline.resolve(),'candidate':a.candidate.resolve()};runs=[]
    with tempfile.TemporaryDirectory() as tmp:
        rss=pathlib.Path(tmp)/'rss'
        for n in a.sizes:
            for key in ('u64' if a.probe=='route' else 'u128','string'):
                for pair in range(a.pairs):
                    order=('baseline','candidate') if pair%2==0 else ('candidate','baseline')
                    for label in order:
                        cmd=['/usr/bin/time','-f','%M','-o',str(rss),'taskset','-c',str(a.cpu),str(binary[label]),str(n),key]
                        out=subprocess.run(cmd,check=True,capture_output=True,text=True,timeout=120).stdout
                        assert 'ORACLE,PASS' in out
                        phases={};tree=None
                        for l in out.splitlines():
                            fields=l.split(',')
                            if fields[0]=='PHASE':phases[fields[1]+':'+fields[2]]=dict(zip(('ns','alloc','grow','requested','live_delta','live','peak'),map(int,fields[3:])))
                            if fields[0]=='TREE':tree=list(map(int,fields[1:]))
                        assert phases
                        runs.append(dict(n=n,key=key,pair=pair,label=label,tree=tree,phases=phases,rss_kib=int(rss.read_text()),stdout_sha256=hashlib.sha256(out.encode()).hexdigest()))
    summary=[]
    for n in a.sizes:
        for key in ('u64' if a.probe=='route' else 'u128','string'):
            base=[r for r in runs if r['n']==n and r['key']==key and r['label']=='baseline'];new=[r for r in runs if r['n']==n and r['key']==key and r['label']=='candidate']
            for phase in base[0]['phases']:
                x=statistics.median(r['phases'][phase]['ns'] for r in base);y=statistics.median(r['phases'][phase]['ns'] for r in new)
                summary.append(dict(n=n,key=key,phase=phase,baseline_ns=x,candidate_ns=y,speedup=x/y))
    a.output.write_text(json.dumps(dict(binary_sha256={k:sha(v) for k,v in binary.items()},runs=runs,summary=summary),indent=2))
if __name__=='__main__':main()
