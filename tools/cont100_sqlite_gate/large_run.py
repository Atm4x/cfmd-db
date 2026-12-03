import os,sys,time,json,signal,resource,subprocess,selectors,shutil,csv,datetime
from pathlib import Path
w=Path.cwd(); t=w/'tmp'
cpu=0; rss_limit=4*1024*1024; mem_min=1536*1024; disk_min=3*1024**3; timeout=600
def fields(p,keys):
    try:return {a[0][:-1]:int(a[1]) for row in p.read_text().splitlines() if (a:=row.split()) and a[0][:-1] in keys and len(a)>1}
    except (OSError,ValueError,ProcessLookupError):return {}
def setup():
    os.sched_setaffinity(0,{cpu});resource.setrlimit(resource.RLIMIT_AS,(6*1024**3,)*2)
def run(binary,mode,db,n,folder,kind="scalar"):
    native=os.environ.get('CFMD_LARGE_LAUNCHER')=='1'; launcher=t/'bin/large-exec'; target_ru=None
    started=time.monotonic(); utc=datetime.datetime.now(datetime.timezone.utc).isoformat(); peak={};ends={};dur={};events=[];last={};phase='startup';pt=0;phase_last={};cause=None; procpath=None; prog=[]
    with open(folder/(mode+'.stderr'),'wb') as err,open(folder/(mode+'.samples.csv'),'w') as f,open(folder/(mode+'.stdout'),'wb') as out:
        argv=[str(binary),mode,str(db),str(n)]
        if native:argv.insert(0,str(launcher))
        p=subprocess.Popen(argv,stdout=subprocess.PIPE,stderr=err,start_new_session=True,preexec_fn=None if native else setup)
        procpath=None if native else Path('/proc')/str(p.pid)
        keys=['VmRSS','VmHWM','RssAnon','RssFile','RssShmem','Pss','Pss_Anon','Pss_File','Pss_Shmem','read_bytes','write_bytes','rchar','wchar']
        cw=csv.DictWriter(f,fieldnames=['ms','phase']+keys);cw.writeheader(); sel=selectors.DefaultSelector();sel.register(p.stdout,selectors.EVENT_READ);buf=b'';next_probe=0;last_roll=0; last_guard=0;last_coherent_rss=0
        while True:
            for src,_ in sel.select(0.010):
                b=os.read(src.fileobj.fileno(),65536)
                if not b:sel.unregister(src.fileobj);continue
                out.write(b);buf+=b
                while b'\n' in buf:
                    ln,buf=buf.split(b'\n',1);v=ln.decode(errors='replace').split(',')
                    if v[0] in ('POINT','MASS','COUNT','COMPLETE','RECEIPTS','PROGRESS','WRAPPER_RUSAGE'):prog.append(v)
                    if len(v)==2 and v[0]=='WRAPPER_PID':procpath=Path('/proc')/v[1]
                    if len(v)==3 and v[0]=='EVENT':
                        now=time.monotonic()-started;events.append([now,*v[1:]])
                        if v[1]=='begin':phase=v[2];pt=now
                        else:dur[v[2]]=now-pt;ends[v[2]]=phase_last.get(v[2],{});phase='between'
            now=time.monotonic()-started
            if now>=next_probe:
                next_probe=now+0.010;d=fields(procpath/'status',keys) if procpath else {};d.update(fields(procpath/'io',keys) if procpath else {})
                if procpath and (now-last_roll>=0.050 or phase=='steady'):d.update(fields(procpath/'smaps_rollup',keys));last_roll=now
                if d.get('VmRSS',0):
                    last_coherent_rss=d['VmRSS']; last=d;phase_last[phase]=d;agg=peak.setdefault(phase,{})
                    for k,v in d.items():agg[k]=max(agg.get(k,0),v)
                    cw.writerow({'ms':round(now*1e3,3),'phase':phase,**d})
                if now-last_guard>=0.1:
                    last_guard=now; available=fields(Path('/proc/meminfo'),['MemAvailable']).get('MemAvailable',mem_min)
                    if last_coherent_rss>=rss_limit:cause='childRSS>=4GiB'
                    elif available<mem_min:cause='host MemAvailable<1.5GiB'
                    elif shutil.disk_usage(folder).free<disk_min:cause='disk free<3GiB'
                    elif now>timeout:cause='timeout600s'
                    if cause:
                        try:os.killpg(p.pid,signal.SIGKILL)
                        except ProcessLookupError:pass
            pid,status,usage=os.wait4(p.pid,os.WNOHANG)
            if pid:
                code=os.waitstatus_to_exitcode(status);p.returncode=code
                b=p.stdout.read();out.write(b or b'')
                for ln in ((buf+b) or b'').splitlines():
                    v=ln.decode(errors='replace').split(',')
                    if v[0] in ('POINT','MASS','COUNT','COMPLETE','RECEIPTS','PROGRESS','WRAPPER_RUSAGE'):prog.append(v)
                break
        sel.close()
    expected=[(k,k%64) for k in [1,max(1,n//4),max(1,n//2),max(1,n-10),n]]
    received=[tuple(map(int,v[1:3])) for v in prog if v[0]=='POINT']
    counts=[int(v[1]) for v in prog if v[0]=='COUNT'];receipts=[int(v[1]) for v in prog if v[0]=='RECEIPTS'];complete=[int(v[1]) for v in prog if v[0]=='COMPLETE']
    groups=n//4;miss=groups//4;hit=groups-miss
    masses=[(v[1],int(v[2])) for v in prog if v[0]=='MASS']
    workload_ok=received==expected*2 if kind=='scalar' else masses==[('left',n),('right',hit*2),('join',hit*8),('anti',miss*4)]
    oracle=code==0 and workload_ok and counts==[n] and complete==[n] and receipts==([(n+127)//128] if mode=='seed' else [])
    target_ru=[v for v in prog if v[0]=='WRAPPER_RUSAGE']
    if target_ru:rss,user,sys_cpu=map(float,target_ru[-1][1:])
    elif native:rss,user,sys_cpu=max((q.get('VmHWM',0) for q in peak.values()),default=0),None,None
    else:rss,user,sys_cpu=usage.ru_maxrss,usage.ru_utime,usage.ru_stime
    source='native_wait4' if target_ru else ('sampled_vm_hwm_abort' if native else 'python_exec_chain_wait4')
    files={p.name:{'bytes':p.stat().st_size,'blocks':p.stat().st_blocks*512} for p in db.parent.iterdir() if p.is_file()}
    r=dict(binary=binary.name,mode=mode,n=n,utc=utc,exit=code,abort=cause,oracle=oracle,rss_hwm_kiB=int(rss),rss_accounting=source,cpu_user=user,cpu_sys=sys_cpu,wall_s=time.monotonic()-started,events=events,phase_s=dur,phase_max=peak,phase_end=ends,final_sample=last,files=files,last_progress=[v for v in prog if v[0]=='PROGRESS'][-1:])
    f=folder/(mode+'.json'); temp=f.with_suffix('.tmp');temp.write_text(json.dumps(r,indent=2));os.replace(temp,f)
    print(binary.name,n,mode,'exit',code,'oracle',oracle,'RSS_kiB',int(rss),source,'wall',round(r['wall_s'],2),cause,flush=True)
    return oracle
def main():
    namespace=sys.argv[1]; dest=t/namespace;dest.mkdir(exist_ok=True)
    kind='gamma' if 'gamma' in namespace else 'scalar'; engines=['base','current','sqlite']
    for i,n in enumerate(map(int,sys.argv[2:])):
        order=engines if i%2==0 else list(reversed(engines))
        for eng in order:
            folder=dest/f'{eng}-{n}';folder.mkdir(exist_ok=False); dbdir=folder/'store';dbdir.mkdir();db=dbdir/'main.db';binary=t/'bin'/(f'large-{eng}' if kind=='scalar' else f'large-gamma-{eng}')
            if run(binary,'seed',db,n,folder,kind):run(binary,'reopen',db,n,folder,kind)
            shutil.rmtree(dbdir)
if __name__=='__main__':main()
