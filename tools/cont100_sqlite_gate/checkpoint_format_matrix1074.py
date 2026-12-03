#!/usr/bin/env python3
"""Matched ABBA checkpoint recovery on independently seeded identical transaction sequences; physical formats may differ."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import struct
import tempfile
from history_identity_matrix1067 import counters


def sha(p):
    with p.open('rb') as f:
        return hashlib.file_digest(f, 'sha256').hexdigest()


def sections(path, rows):
    # Plaintext fixture diagnostic only. Runtime remains the authority and
    # independently admits all rows in every measured read.
    data=path.read_bytes()
    roots=[data[o:o+4096] for o in (4096,8192)]
    root=max((x for x in roots if x[:4]==b'CFSR' and hashlib.sha256(x[:144]).digest()==x[144:176]),key=lambda x:struct.unpack_from('<Q',x,8)[0])
    seq,gen,offset=struct.unpack_from('<QQQ',root,8)
    header=data[offset:offset+128]
    assert header[:4]==b'CFSG' and hashlib.sha256(header[:88]).digest()==header[88:120]
    count=struct.unpack_from('<I',header,48)[0];table=struct.unpack_from('<Q',header,80)[0]
    result={'sequence':seq,'generation':gen,'sections':[]}
    for i in range(count):
        entry=data[offset+table+64*i:offset+table+64*(i+1)]
        kind,flags,ordinal,rel,length=struct.unpack_from('<HHIQQ',entry)
        payload=data[offset+rel:offset+rel+length]
        assert len(payload)==length and hashlib.sha256(payload).digest()==entry[24:56]
        record={'kind':kind,'ordinal':ordinal,'bytes':length,'sha256':entry[24:56].hex()}
        if kind==1:
            version,revision=struct.unpack_from('<HQ',payload)
            record.update(version=version,revision=revision)
            if version==4:
                # cont1066 point probe uses a single authoritative relation
                # with exactly N two-cell rows (historical id, i64).
                candidates=[]; pos=0; marker=struct.pack('<I',rows)
                while True:
                    pos=payload.find(marker,pos)
                    if pos<0:break
                    at=pos+4; pos+=1
                    if at<24 or payload[at-24:at-20]!=b'\x01\0\0\0':continue
                    try:
                        handles=set()
                        for _ in range(rows):
                            birth,slot,generation,coords=struct.unpack_from('<QQQI',payload,at);at+=28
                            assert birth<=revision and (slot,generation) not in handles and coords<=32
                            handles.add((slot,generation))
                            for _ in range(coords):
                                size=struct.unpack_from('<I',payload,at+32)[0];at+=36+size
                                assert at<=len(payload)
                        refs=0; literals=0
                        for _ in range(rows):
                            tag=payload[at];at+=1
                            if tag==1:at+=4;refs+=1
                            else:
                                assert tag==0 and struct.unpack_from('<I',payload,at)[0]==2;at+=4
                                assert payload[at]==6 and payload[at+33]==2;at+=42;literals+=1
                        if at==len(payload):candidates.append((refs,literals))
                    except (AssertionError,IndexError,struct.error):pass
                if len(candidates)==1:record.update(receipt_rows=candidates[0][0],literal_rows=candidates[0][1])
                else:record['selector_diagnostic']='not uniquely decoded'
        result['sections'].append(record)
    return result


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
                try:
                    fixtures = {}
                    for label in ['old','new']:
                        fixture=tmp/('fixture-'+label);shutil.rmtree(fixture,ignore_errors=True);fixture.mkdir()
                        seeded,lines=run(binaries[label],[mode,fixture/'db',n,16])
                        target=int(next(s.split(',')[1] for s in lines if s.startswith('TARGET,')))
                        files={f.relative_to(fixture).as_posix():sha(f) for f in fixture.rglob('*') if f.is_file()}
                        fixtures[label]=(fixture,files,target)
                        report['fixtures'].append(dict(n=n,mode=mode,label=label,files=files,target=target,bytes=sum(f.stat().st_size for f in fixture.rglob('*') if f.is_file()),seed=seeded,layout=sections(fixture/'db',n)))
                    assert fixtures['old'][2]==fixtures['new'][2]
                    for label,profile in [(x,False) for x in ['old','new','new','old']*a.blocks]+[('old',True),('new',True)]:
                        fixture,files,target=fixtures[label]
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
