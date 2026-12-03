import sys,subprocess,time,tempfile,pathlib,statistics,math,json,hashlib,os
T=pathlib.Path('/tmp'); O=T/'measure1097'; O.mkdir(exist_ok=True)
mode=sys.argv[1] if len(sys.argv)>1 else 'matched'
bs={'candidate':T/'admission1097-release.bin','baseline':T/'admission1096-release.bin'}
def pct(x,p):return sorted(x)[max(0,math.ceil(p*len(x))-1)] if x else None
runs=[]
for workers,limit,kind,pairs in [(1,64,'ordinary',4),(4,64,'ordinary',4),(4,512,'migration',4)] if mode=='matched' else ([(1,64,'ordinary',4),(4,64,'ordinary',4)] if mode=='ordinary' else [(4,512,'migration',3)]):
 for pair in range(pairs):
  order=['candidate','baseline'] if pair%2==0 else ['baseline','candidate']
  if mode!='matched':order=['candidate']
  for arm in order:
   p=bs[arm];stem=f'{kind}-{workers}-{pair}-{arm}'; log=O/(stem+'.log')
   with tempfile.TemporaryDirectory(prefix='cf1097-probe-') as d:
    args=['/usr/bin/time','-f','RESOURCE,%M,%U,%S','taskset','-c','0' if workers==1 else '0-3',str(p),str(pathlib.Path(d)/'db'),'4096',str(workers),str(limit),kind]
    try:
     rr=subprocess.run(args,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=60);s=rr.stdout;rc=rr.returncode
    except subprocess.TimeoutExpired as e:s=(e.stdout or b'').decode(errors='replace');rc=124
    log.write_text(s)
    r={'arm':arm,'pair':pair,'workers':workers,'limit':limit,'kind':kind,'exit':rc,'sha256_log':hashlib.sha256(log.read_bytes()).hexdigest(),'argv':args}
    lines=s.splitlines(); o=[l.split(',') for l in lines if l.startswith('ORACLE,PASS,')]
    r['oracle']=rc==0 and len(o)==1
    if r['oracle']:
     _,_,n,w,l,status,wall,mig,cut,before,after,final,count=o[0]
     r.update(status=status,wall_ns=int(wall),migration_ns=int(mig),cutover=int(cut),before=int(before),after=int(after),final_rev=int(final),count=int(count))
     ws=[l.split(',') for l in lines if l.startswith('WRITE,')];rs=[l.split(',') for l in lines if l.startswith('READ,')];a=[l.split(',') for l in lines if l.startswith('ALLOC,')]
     r['write_ns']={str(q):pct([int(x[3]) for x in ws],q) for q in [0.5,0.99,1]};r['read_ns']={str(q):pct([int(x[2]) for x in rs],q) for q in [0.5,0.99,1]};r['read_count']=len(rs);r['stale_retries']=sum(int(x[2]) for x in ws);r['read_epochs']=sorted(set(int(x[1]) for x in rs));r['alloc']={x[1]:dict(zip(['alloc','grow','requested','live_before','live_after','peak_absolute','adopted_bytes'],map(int,x[2:]))) for x in a};r['throughput']=r['count']/(r['wall_ns']/1e9)
     res=[l.split(',') for l in lines if l.startswith('RESOURCE,')];r['rss_cpu']=res[-1][1:] if res else []
    runs.append(r);print(stem,rc,r.get('status'),r.get('count'),r.get('wall_ns'),flush=True)
    (O/f'admission-{mode}.json').write_text(json.dumps({'runs':runs,'binaries':{a:hashlib.sha256(p.read_bytes()).hexdigest() for a,p in bs.items() if p.exists()}},indent=2))
    if not r['oracle']:sys.exit(1)
