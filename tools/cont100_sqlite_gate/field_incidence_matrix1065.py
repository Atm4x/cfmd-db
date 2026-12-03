#!/usr/bin/env python3
"""Matched ABBA component processes, same field stream and independent oracle."""
import argparse, hashlib, json, pathlib, statistics, subprocess, tempfile
p=argparse.ArgumentParser(description=__doc__)
p.add_argument('old',type=pathlib.Path);p.add_argument('new',type=pathlib.Path);p.add_argument('output',type=pathlib.Path)
p.add_argument('--cpu',type=int,default=2);p.add_argument('--blocks',type=int,default=2)
p.add_argument('--sizes',type=int,nargs='+',default=[128,4096,16384]);a=p.parse_args()
binaries={'old':a.old.resolve(),'new':a.new.resolve()}; result={'binary_sha256':{k:hashlib.sha256(v.read_bytes()).hexdigest() for k,v in binaries.items()},'cpu':a.cpu,'runs':[],'medians':[]}
fields=['alloc','grow','shrink','free','requested','live_before','live_after','peak']
with tempfile.TemporaryDirectory() as td:
    rss=pathlib.Path(td)/'rss'
    for n in a.sizes:
        for scenario in ['short','shared']:
            for mode in ['cold','bulk','sparse']:
                for label in ['old','new','new','old']*a.blocks:
                    cmd=['/usr/bin/time','-f','%M','-o',str(rss),'taskset','-c',str(a.cpu),str(binaries[label]),mode,scenario,str(n)]
                    run=subprocess.run(cmd,capture_output=True,timeout=60,check=True)
                    lines=run.stdout.decode().splitlines();assert 'ORACLE,PASS' in lines
                    rec=dict(n=n,scenario=scenario,mode=mode,label=label,oracle='PASS',rss_kib=int(rss.read_text()),stdout_sha256=hashlib.sha256(run.stdout).hexdigest(),domains={})
                    for l in lines:
                        parts=l.split(',')
                        if parts[0]=='TIME':rec['ns']=int(parts[1])
                        elif parts[0]=='DOMAIN':rec['domains'][parts[1]]=dict(zip(fields,map(int,parts[2:])))
                    result['runs'].append(rec)
                for label in binaries:
                    rows=[r for r in result['runs'] if (r['n'],r['scenario'],r['mode'],r['label'])==(n,scenario,mode,label)]
                    result['medians'].append(dict(n=n,scenario=scenario,mode=mode,label=label,count=len(rows),ns=statistics.median(r['ns'] for r in rows),min_ns=min(r['ns'] for r in rows),max_ns=max(r['ns'] for r in rows),rss_kib=statistics.median(r['rss_kib'] for r in rows),domains={d:{f:statistics.median(r['domains'][d][f] for r in rows) for f in fields} for d in rows[0]['domains']}))
                a.output.write_text(json.dumps(result,separators=(',',':'))+'\n')
print('PASS',len(result['runs']),'component oracle')
