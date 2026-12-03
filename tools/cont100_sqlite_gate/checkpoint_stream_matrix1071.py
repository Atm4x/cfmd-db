#!/usr/bin/env python3
"""Matched ABBA checkpoint recovery using the same byte-identical fixture."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
from history_identity_matrix1067 import counters


def sha(p):
    with p.open('rb') as f:
        return hashlib.file_digest(f, 'sha256').hexdigest()


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('old', type=Path)
    p.add_argument('new', type=Path)
    p.add_argument('output', type=Path)
    p.add_argument('--blocks', type=int, default=3)
    p.add_argument('--cpu', type=int, default=2)
    p.add_argument('--sizes', nargs='+', type=int, default=[128,4096])
    a = p.parse_args()
    binaries = {'old':a.old.resolve(),'new':a.new.resolve()}
    env = {k:v for k,v in os.environ.items() if not k.startswith('CFMD_')}
    report = {'binaries':{k:sha(v) for k,v in binaries.items()}, 'blocks':a.blocks,
              'cpu':a.cpu,'sizes':a.sizes,'fixtures':[],'runs':[],'profiles':[], 'failures':[]}
    def save():
        a.output.write_text(json.dumps(report,sort_keys=True,indent=1))
    with tempfile.TemporaryDirectory(prefix='cont1071-checkpoint-') as tmp:
        tmp = Path(tmp)
        def run(binary,args,profile=False):
            log=tmp/'run.log'; rss=tmp/'run.rss'
            with log.open('w') as f:
                rc=subprocess.run(['/usr/bin/time','-f','%M','-o',str(rss),'taskset','-c',str(a.cpu),str(binary),*map(str,args)],
                    env=dict(env,CFMD_ALLOC_PHASES='1') if profile else env,stdout=f,stderr=subprocess.STDOUT,timeout=120)
            lines=log.read_text().splitlines()
            if rc.returncode:raise RuntimeError(f'exit {rc.returncode}: {lines[-8:]}')
            phases={}
            for line in lines:
                if line.startswith('PHASE,'):
                    _,name,domain,*numbers=line.split(',')
                    if profile or domain=='heap':
                        phases.setdefault(name,{})[domain]=dict(zip(('ns','alloc','grow','requested','live_delta','live','peak'),map(int,numbers)))
            data={'phase':phases,'rss_kib':int(rss.read_text()),'sha256':sha(log)}
            if profile:data['phase_domains']=counters(lines)
            return data,lines
        for n in a.sizes:
            for mode in ['seed','seed-cut','seed-head']:
                fixture=tmp/'fixture';shutil.rmtree(fixture,ignore_errors=True);fixture.mkdir()
                try:
                    seeded,lines=run(binaries['old'],[mode,fixture/'db',n,16])
                    target=int(next(s.split(',')[1] for s in lines if s.startswith('TARGET,')))
                    files={f.relative_to(fixture).as_posix():sha(f) for f in fixture.rglob('*') if f.is_file()}
                    report['fixtures'].append(dict(n=n,mode=mode,files=files,target=target,bytes=sum(f.stat().st_size for f in fixture.rglob('*') if f.is_file()),seed=seeded))
                    for label,profile in [(x,False) for x in ['old','new','new','old']*a.blocks]+[('old',True),('new',True)]:
                        work=tmp/'work';shutil.rmtree(work,ignore_errors=True);shutil.copytree(fixture,work)
                        assert files=={f.relative_to(work).as_posix():sha(f) for f in work.rglob('*') if f.is_file()}
                        data,lines=run(binaries[label],['read',work/'db',n,16,target],profile)
                        assert 'ORACLE,PASS' in lines
                        report['profiles' if profile else 'runs'].append(dict(n=n,mode=mode,label=label,oracle='PASS',**data))
                except Exception as e:
                    report['failures'].append(dict(n=n,mode=mode,error=str(e)))
                save()
    print('normal',len(report['runs']),'profile',len(report['profiles']),'failures',report['failures'])
    if report['failures'] or len(report['runs'])!=len(a.sizes)*3*a.blocks*4 or len(report['profiles'])!=len(a.sizes)*6:
        raise SystemExit(1)


if __name__=='__main__':main()
