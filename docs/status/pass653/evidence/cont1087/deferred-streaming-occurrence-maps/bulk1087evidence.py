from pathlib import Path
import re,json,hashlib,statistics,shutil
b=Path('/tmp/bulk1087');e=Path('/tmp/cf1087/docs/status/pass653/evidence/cont1087/deferred-streaming-occurrence-maps');e.mkdir(parents=True,exist_ok=True)
def read(p):return p.read_text(errors='replace') if p.exists() else ''
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
shutil.copy('/tmp/bulk1087.patch',e/'CANDIDATE.patch');shutil.copy('/tmp/run1087bulk.sh',e/'run.sh')
rows=[]
for pair in [1,2,3]:
 for arm in ['shipped','candidate']:
  log=b/f'{pair}_{arm}.log'; ex=b/f'{pair}_{arm}.exit'
  if not log.exists():continue
  s=read(log); phases={}
  for line in s.splitlines():
   if not line.startswith('CONT1055_ALLOC_DOMAIN phase=migration1087_'):continue
   d=dict(x.split('=',1) for x in line.split()[1:]);p=d['phase'];domain=d['domain']; key=f'{p}:{domain}'
   if key not in phases:phases[key]={k:int(v) for k,v in d.items() if k not in ['phase','domain']}
  # First occurrence of a phase is N4096; second initial/retry phases belong to N2 257-effect rejection.
  rows.append({'pair':pair,'arm':arm,'exit':read(ex).strip() or 'INCOMPLETE','oracle':'test result: ok. 1 passed; 0 failed' in s,'sha256':sha(log),'phases_n4096':phases,'rss_kib':re.findall(r'Maximum resident set size \(kbytes\):\s*(\d+)',s)[-1:]})
med={}
for arm in ['shipped','candidate']:
 valid=[x for x in rows if x['arm']==arm and x['exit']=='0' and x['oracle']]
 med[arm]={}
 if len(valid)==3:
  for phase in ['migration1087_initial_target','migration1087_bind_occurrences','migration1087_carrier_catchup','migration1087_retry_target']:
   med[arm][phase]={}
   for domain in ['persistent','native','physical']:
    key=f'{phase}:{domain}'
    med[arm][phase][domain]={k:statistics.median(r['phases_n4096'][key][k] for r in valid) for k in ['requested','alloc','grow','elapsed_ns','live_before','live_after','peak_absolute']}
checks={}
for n in ['test','cont629_native_migration_concurrent_txid_and_exact_root_admission','cont630_native_migration_process_crash_at_wal_boundaries','cont717_row_local_rank_bridge_reissues_handles']:
 log=b/(n+'.log');checks[n]={'exit':read(b/(n+'.exit')).strip() or 'NOT RUN','results':re.findall(r'test result: (?:ok|FAILED)\. \d+ passed; \d+ failed; \d+ ignored;[^\n]*',read(log)),'sha256':sha(log) if log.exists() else None}
result={'status':'DEFERRED_DEBUG_CANDIDATE_NOT_IN_ACTIVE_SOURCE','candidate_patch_sha256':sha(e/'CANDIDATE.patch'),'base_file_sha256':sha(Path('/tmp/direct1087.shipped.rs')),'candidate_file_sha256':sha(Path('/tmp/direct1087.bulk.rs')),'binary_sha256':read(b/'binary.sha256'),'tests':checks,'matched_configuration':{'cpu':3,'pairs':3,'order':['shipped candidate','candidate shipped','shipped candidate'],'debug':True,'fixture':'N4096 3 exact updates then N2 257-record rejection','phase_selection':'first occurrence = N4096; global HeapProbe not installed, domain counters only'},'runs':rows,'median':med,'release_public_sqlite':'NOT RUN ON CANDIDATE; production ZIP contains baseline tested production source, candidate is patch-only evidence.'}
(e/'RESULTS.json').write_text(json.dumps(result,indent=2)+'\n')
print(json.dumps({'tests':checks,'runs':len(rows),'median':med},indent=2))
