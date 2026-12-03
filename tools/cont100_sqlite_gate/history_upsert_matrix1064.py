#!/usr/bin/env python3
"""Independent process component comparison for sorted insertion/update-only pages."""
import argparse, hashlib, json, pathlib, statistics, subprocess, tempfile

p = argparse.ArgumentParser()
p.add_argument('binary',type=pathlib.Path)
p.add_argument('output',type=pathlib.Path)
p.add_argument('--cpu',type=int,default=2)
p.add_argument('--blocks',type=int,default=2)
a=p.parse_args()
binary=a.binary.resolve()
result={'binary_sha256':hashlib.sha256(binary.read_bytes()).hexdigest(),'cpu':a.cpu,'runs':[],'medians':[]}
fields=['alloc','grow','shrink','free','requested','live_before','live_after','peak','adopted']
with tempfile.TemporaryDirectory() as tmp:
    rss=pathlib.Path(tmp)/'rss'
    for n,width in [(128,32),(4096,128),(4096,1024),(32768,32),(32768,1024)]:
        for scenario in ['suffix','interleave','mixed']:
            for mode in ['scalar','batch','batch','scalar']*a.blocks:
                r=subprocess.run(['/usr/bin/time','-f','%M','-o',str(rss),'taskset','-c',str(a.cpu),str(binary),mode,scenario,str(n),str(width)],capture_output=True,timeout=30,check=True)
                lines=r.stdout.decode().splitlines();assert 'ORACLE,PASS' in lines
                record=dict(n=n,width=width,scenario=scenario,mode=mode,oracle='PASS',rss_kib=int(rss.read_text()),stdout_sha256=hashlib.sha256(r.stdout).hexdigest(),domains={})
                for l in lines:
                    parts=l.split(',')
                    if parts[0]=='TIME':record['ns']=int(parts[1])
                    elif parts[0]=='DOMAIN':record['domains'][parts[1]]=dict(zip(fields,map(int,parts[2:])))
                    elif parts[0]=='RELEASE':record['release_delta']=int(parts[1])
                assert record['release_delta']==0
                result['runs'].append(record)
            for mode in ['scalar','batch']:
                rows=[r for r in result['runs'] if (r['n'],r['width'],r['scenario'],r['mode'])==(n,width,scenario,mode)]
                result['medians'].append(dict(n=n,width=width,scenario=scenario,mode=mode,count=len(rows),ns=statistics.median(r['ns'] for r in rows),min_ns=min(r['ns'] for r in rows),max_ns=max(r['ns'] for r in rows),rss_kib=statistics.median(r['rss_kib'] for r in rows),domains={d:{f:statistics.median(r['domains'][d][f] for r in rows) for f in fields} for d in rows[0]['domains']}))
            a.output.write_text(json.dumps(result,separators=(',',':'))+'\n')
print('PASS',len(result['runs']),'component oracle')
