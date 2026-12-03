#!/usr/bin/env python3
"""Measure explicit source-native checkpoint cost versus current and historical reopen."""
import pathlib, subprocess, tempfile, json, statistics, os, hashlib, shutil, sys
from pathlib import Path
from history_identity_matrix1067 import counters
binary=Path(sys.argv[1]).resolve(); out=Path(sys.argv[2]); e={k:v for k,v in os.environ.items() if not k.startswith('CFMD_')};data={'binary_sha256':hashlib.sha256(binary.read_bytes()).hexdigest(),'runs':[],'profiles':[],'failures':[]}
def run(args,log,env):
    rss=log.with_suffix('.rss')
    with log.open('w') as f:
        r=subprocess.run(['/usr/bin/time','-f','%M','-o',str(rss),'taskset','-c','2',str(binary),*map(str,args)],env=env,stdout=f,stderr=subprocess.STDOUT,timeout=120)
    lines=log.read_text().splitlines()
    if r.returncode:raise RuntimeError(str(r.returncode)+': '+ '\n'.join(lines[-6:]))
    phase={}
    for line in lines:
        if line.startswith('PHASE,'):
            _,name,domain,*numbers=line.split(',');phase.setdefault(name,{})[domain]=dict(zip(('ns','alloc','grow','requested','live_delta','live','peak'),map(int,numbers)))
    result={'phase':phase,'rss_kib':int(rss.read_text()),'sha':hashlib.sha256(log.read_bytes()).hexdigest()}
    if env.get('CFMD_ALLOC_PHASES'):result['phase_domains']=counters(lines)
    return result,lines
with tempfile.TemporaryDirectory(prefix='cont1070-head-') as tmp:
    tmp=Path(tmp)
    for n in (128,4096):
        fixtures={}
        for mode in ('seed','seed-cut','seed-head'):
            d=tmp/f'{mode}-{n}';d.mkdir()
            try:
                r,lines=run([mode,d/'db',n,16],tmp/'seed.log',e)
                target=int(next(s.split(',')[1] for s in lines if s.startswith('TARGET,')))
                fixtures[mode]=(d,target)
                sha=hashlib.sha256((d/'db').read_bytes()).hexdigest()
                data['runs'].append(dict(n=n,mode=mode,stage='seed',fixture_sha256=sha,bytes=sum(f.stat().st_size for f in d.rglob('*') if f.is_file()),target=target,**r))
            except Exception as ex:data['failures'].append(dict(n=n,mode=mode,stage='seed',error=str(ex)))
        assert len({target for _,target in fixtures.values()}) <= 1
        for mode in ['seed','seed-cut','seed-head','seed-head','seed-cut','seed']*3:
            if mode not in fixtures:continue
            d,target=fixtures[mode];work=tmp/'work';shutil.rmtree(work,ignore_errors=True);shutil.copytree(d,work)
            try:
                r,lines=run(['read',work/'db',n,16,target],tmp/'read.log',e)
                assert 'ORACLE,PASS' in lines
                data['runs'].append(dict(n=n,mode=mode,stage='read',oracle='PASS',**r))
            except Exception as ex:data['failures'].append(dict(n=n,mode=mode,stage='read',error=str(ex)))
            out.write_text(json.dumps(data,indent=1))
        for mode,(d,target) in fixtures.items():
            work=tmp/'work';shutil.rmtree(work,ignore_errors=True);shutil.copytree(d,work)
            try:
                r,lines=run(['read',work/'db',n,16,target],tmp/'profile.log',dict(e,CFMD_ALLOC_PHASES='1'))
                assert 'ORACLE,PASS' in lines
                data['profiles'].append(dict(n=n,mode=mode,stage='read',oracle='PASS',**r))
            except Exception as ex:data['failures'].append(dict(n=n,mode=mode,stage='profile',error=str(ex)))
print('runs',len(data['runs']),'failures',data['failures']);out.write_text(json.dumps(data,indent=1))

if data["failures"] or len(data["runs"]) != 42 or len(data["profiles"]) != 6:raise SystemExit(1)
