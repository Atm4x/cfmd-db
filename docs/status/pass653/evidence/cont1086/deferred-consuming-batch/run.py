from pathlib import Path
import subprocess,json,statistics,time
p=Path(__file__).parent;rows=[]
for n in [4096,32768]:
 for mode in ['dense','sparse','mixed','insert','pinned']:
  for v in ['old','new','new','old']:
   r=subprocess.run(['taskset','-c','4',str(p/'probe'),str(n),v,mode],capture_output=True,text=True,check=True); line=r.stdout.strip().split(',');assert line[-1]=='ORACLE_PASS',r.stdout
   rows.append(dict(n=n,mode=mode,variant=v,ns=int(line[4]),alloc=int(line[5]),grow=int(line[6]),requested=int(line[7]),live=int(line[8]),peak=int(line[9]),persistent_alloc=int(line[10]),persistent_grow=int(line[11]),persistent_requested=int(line[12])))
   (p/'results.json').write_text(json.dumps(rows,indent=2))
  print(n,mode,[(v,statistics.median(r['ns']/1e6 for r in rows if (r['n'],r['mode'],r['variant'])==(n,mode,v)),statistics.median(r['alloc'] for r in rows if (r['n'],r['mode'],r['variant'])==(n,mode,v))) for v in ['old','new']],flush=True)
