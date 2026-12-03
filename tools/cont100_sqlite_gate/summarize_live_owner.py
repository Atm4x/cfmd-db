"""Conservative exact-boundary CFMD retention arithmetic (not a benchmark)."""
import argparse,json
from pathlib import Path
p=argparse.ArgumentParser()
p.add_argument('out',type=Path)
args=p.parse_args()
groups={
    'persistent mixed COW pages':['persistent'],
    'native indexes & allocations':['native','physical'],
    'history allocated arrays':['history'],
    'codec/WAL/scratch (tagged only)':['journal','codec','history_scratch'],
    'typed values (all origins)':['value'],
    'explicit metadata':['metadata'],
}
def summarize(src):
 g={};proc={}
 for l in src.read_text().splitlines():
  xs=l.split(',')
  if xs[0]=='ALLOC_TOTAL' and xs[1]!='seed_progress':
   if not len(xs)==9:raise ValueError(xs)
   g.setdefault(xs[1],{})[xs[2]]=tuple(map(int,xs[-3:]))
  if xs[0]=='EXACT_PROC':
   _,phase,kind,key,val=xs
   proc.setdefault(phase,{})[kind+':'+key]=int(val)
 ans={}
 for ph,vals in g.items():
  g_live, g_peak=vals['global'][-2:]
  flat={k:sum(vals[n][-2] for n in v) for k,v in groups.items()}
  remainder=g_live-sum(flat.values())
  if not 0<=remainder<=g_live:raise ValueError((src,ph,remainder))
  ans[ph]={'global_live':g_live,'global_peak_since_start':g_peak, 'domains':flat,
           'untagged_global_live':remainder,'proc':proc.get(ph,{})}
 return ans
sizes=[131072,1000000]
plain={}
for n in sizes:
 plain[n]={m:summarize(args.out/str(n)/(m+'.stdout')) for m in ['seed','reopen']}
print('| Rows | Phase | Global live B | Global peak since start B | RSS anon/file/shm KiB | PSS anon/file/shm KiB | untagged Global live B | anon RSS ×1024 − Global live B |')
print('|---:|---|---:|---:|---:|---:|---:|---:|')
for n in sizes:
 for m in ('seed','reopen'):
  for phase,row in plain[n][m].items():
   pr=row['proc']
   triple=lambda prefix,keys:'/'.join(str(pr.get(prefix+':'+k,'—')) for k in keys)
   anon=pr.get('status:RssAnon')
   resid=f"{anon*1024-row['global_live']:+,}" if anon is not None else '—'
   print(f"| {n} | {m}/{phase} | {row['global_live']:,} | {row['global_peak_since_start']:,} | {triple('status',('RssAnon','RssFile','RssShmem'))} | {triple('smaps',('Pss_Anon','Pss_File','Pss_Shmem'))} | {row['untagged_global_live']:,} | {resid} |")
print()
print('Disjoint explicit domain lower bounds, scoped to native allocations; untagged remainder is real Global live but not logically attributed. Signed anonymous-RSS minus requested-live is arithmetic across distinct measures, not allocator overhead in isolation: it may include untouched requested pages, other native memory, allocator fragmentation, and sampling/accounting differences. Do not call it leaks.')
print('| Phase | Domain | 131072 live B | 1M live B | observed Δ live B / Δ rows |')
print('|---|---|---:|---:|---:|')
for m in ('seed','reopen'):
 for ph in (m,'verify','close','allocator_trim_diagnostic'):
  a,b=(plain[n][m][ph] for n in sizes)
  for k in ('global_live','untagged_global_live',*groups):
   va=a[k] if k in a else a['domains'][k]
   vb=b[k] if k in b else b['domains'][k]
   print(f'| {m}/{ph} | {k} | {va:,} | {vb:,} | {(vb-va)/(sizes[1]-sizes[0]):.2f} |')
