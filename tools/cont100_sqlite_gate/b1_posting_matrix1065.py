#!/usr/bin/env python3
"""Matched exact B1 receipt component (no new posting authority)."""
import argparse,hashlib,json,pathlib,statistics,subprocess,tempfile
p=argparse.ArgumentParser(description=__doc__);p.add_argument('old',type=pathlib.Path);p.add_argument('new',type=pathlib.Path);p.add_argument('output',type=pathlib.Path);p.add_argument('--cpu',type=int,default=2);p.add_argument('--blocks',type=int,default=2);a=p.parse_args()
bins={'old':a.old.resolve(),'new':a.new.resolve()};out={'binary_sha256':{k:hashlib.sha256(v.read_bytes()).hexdigest() for k,v in bins.items()},'cpu':a.cpu,'runs':[],'medians':[]};fields=['alloc','grow','shrink','free','requested','live_before','live_after','peak']
with tempfile.TemporaryDirectory() as td:
    rss=pathlib.Path(td)/'rss'
    for n,width in [(128,16),(4096,16),(4096,128),(16384,128),(16384,1024)]:
        for mode in ['dense','sparse','delete','unchanged']:
            for label in ['old','new','new','old']*a.blocks:
                r=subprocess.run(['/usr/bin/time','-f','%M','-o',str(rss),'taskset','-c',str(a.cpu),str(bins[label]),mode,str(width),str(n)],capture_output=True,timeout=60,check=True);lines=r.stdout.decode().splitlines();assert 'ORACLE,PASS' in lines
                rec=dict(n=n,width=width,mode=mode,label=label,oracle='PASS',rss_kib=int(rss.read_text()),stdout_sha256=hashlib.sha256(r.stdout).hexdigest(),domains={})
                for l in lines:
                    parts=l.split(',')
                    if parts[0]=='TIME':rec['ns']=int(parts[1])
                    elif parts[0]=='DOMAIN':rec['domains'][parts[1]]=dict(zip(fields,map(int,parts[2:])))
                out['runs'].append(rec)
            for label in bins:
                rows=[r for r in out['runs'] if (r['n'],r['width'],r['mode'],r['label'])==(n,width,mode,label)]
                out['medians'].append(dict(n=n,width=width,mode=mode,label=label,count=len(rows),ns=statistics.median(r['ns'] for r in rows),min_ns=min(r['ns'] for r in rows),max_ns=max(r['ns'] for r in rows),rss_kib=statistics.median(r['rss_kib'] for r in rows),domains={d:{f:statistics.median(r['domains'][d][f] for r in rows) for f in fields} for d in rows[0]['domains']}))
            a.output.write_text(json.dumps(out,separators=(',',':'))+'\n')
print('PASS',len(out['runs']),'component oracle')
