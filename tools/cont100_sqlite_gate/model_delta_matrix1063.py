#!/usr/bin/env python3
"""ABBA component runs over the same source-relative patch; no benchmark gate promotion."""
import argparse, hashlib, json, os, pathlib, statistics, subprocess, tempfile

p=argparse.ArgumentParser(description=__doc__)
p.add_argument('old');p.add_argument('new');p.add_argument('output',type=pathlib.Path)
p.add_argument('--cpu',type=int,default=2);p.add_argument('--blocks',type=int,default=3)
p.add_argument('--sizes',nargs='+',type=int,default=[128,4096,16384]);a=p.parse_args()
paths={'old':a.old,'new':a.new}
records=[];medians=[]
env={k:v for k,v in os.environ.items() if k not in ('CFMD_ALLOC_PHASES','CFMD_PASS653_PROFILE','CFMD_B1051_AUDIT_VMF','CFMD_HISTORY1055_AUDIT')}
fields=['alloc','grow','shrink','free','requested','live_delta','live','peak']
with tempfile.TemporaryDirectory() as td:
    rss=pathlib.Path(td)/'rss'
    for scenario in ['bulk','sparse']:
        for n in a.sizes:
            for comparison,variants in [('apply',[('old','apply'),('new','apply')]),('pair',[('new','pair_owned'),('new','pair_borrowed')])]:
                loops=8 if scenario=='bulk' else 32
                for i,(version,mode) in enumerate((variants+variants[::-1])*a.blocks):
                    cmd=['/usr/bin/time','-f','%M','-o',str(rss),'taskset','-c',str(a.cpu),paths[version],mode,scenario,str(n),str(loops)]
                    r=subprocess.run(cmd,env=env,capture_output=True,text=True,timeout=90)
                    assert r.returncode==0 and 'ORACLE,PASS' in r.stdout.splitlines(),r.stdout+r.stderr
                    row=next(l for l in r.stdout.splitlines() if l.startswith('RESULT,')).split(',')
                    assert row[1:5]==[mode,scenario,str(n),str(loops)]
                    rec=dict(scenario=scenario,n=n,comparison=comparison,version=version,mode=mode,index=i,loops=loops,
                        elapsed_ns=int(row[5]),ns_per_op=int(row[5])/loops,fields=int(row[6]),carrier_patches=int(row[7]),rss_kib=int(rss.read_text()),oracle='PASS',domains={})
                    for line in r.stdout.splitlines():
                        if line.startswith('DOMAIN,'):
                            _,domain,*values=line.split(',');rec['domains'][domain]=dict(zip(fields,map(int,values),strict=True))
                    records.append(rec)
                for version,mode in variants:
                    group=[r for r in records if (r['scenario'],r['n'],r['comparison'],r['version'],r['mode'])==(scenario,n,comparison,version,mode)]
                    medians.append(dict(scenario=scenario,n=n,comparison=comparison,version=version,mode=mode,loops=loops,count=len(group),fields=group[0]['fields'],
                        ns_per_op=statistics.median(r['ns_per_op'] for r in group),min_ns=min(r['ns_per_op'] for r in group),max_ns=max(r['ns_per_op'] for r in group),rss_kib=statistics.median(r['rss_kib'] for r in group),
                        domains={d:{f:statistics.median(r['domains'][d][f] for r in group) for f in fields} for d in group[0]['domains']}))
                a.output.write_text(json.dumps(dict(binary_sha256={k:hashlib.sha256(pathlib.Path(v).read_bytes()).hexdigest() for k,v in paths.items()},cpu=a.cpu,medians=medians,runs=records),separators=(',',':'))+'\n')
print('ORACLE PASS',len(records))
for r in medians:print(r['scenario'],r['n'],r['version'],r['mode'],r['ns_per_op']/1000,r['domains']['heap']['requested']/r['loops'])
