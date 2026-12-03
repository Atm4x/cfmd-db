#!/usr/bin/env python3
"""CONT891 true public PhysicalStore A/B harness over one frozen test binary.
Usage: python tools/cont891_physical_store_ab/run.py /path/to/kernel_plan-test [output_directory]
The lib test binary contains both implementation branches; only the test fixture
selects a branch. Production build has no selector and always uses batch path.
"""
import csv
import os
import re
import statistics
import subprocess
import sys
from pathlib import Path

binary=Path(sys.argv[1]).resolve()
output=Path(sys.argv[2] if len(sys.argv)>2 else 'cont891_ab_output')
output.mkdir(parents=True,exist_ok=True)
reps=int(os.environ.get('CONT891_PROCESS_REPS','7'))
shapes=[(8192,32,1),(8192,8192,1),(8192,32,0),(32768,32,1)]
quantile=lambda a,p: sorted(a)[min(len(a)-1, int((len(a)-1)*p))]
raw=[]
for rows,classes,warm in shapes:
 for process in range(reps):
  order=['legacy','batch'] if process%2==0 else ['batch','legacy']
  for variant in order:
   env=os.environ.copy()
   env.update(CFMD_CONT891_VARIANT=variant, CFMD_CONT891_ROWS=str(rows), CFMD_CONT891_CLASSES=str(classes), CFMD_CONT891_WARM=str(warm), CFMD_CONT891_REPS='9')
   command=['/usr/bin/time','-f','CONT891_RSS_KIB=%M','taskset','-c','0',str(binary),'--ignored','--nocapture','bench_cont891_public_physical_store_real_delta']
   result=subprocess.run(command,env=env,text=True,capture_output=True,timeout=240)
   trace=(result.stdout+'\n'+result.stderr)
   (output/f'{rows}_{classes}_{warm}_{variant}_{process}.log').write_text(trace)
   if result.returncode: raise RuntimeError(f'failed {rows}/{classes}/{warm}/{variant}/{process}: {trace[-1200:]}')
   m=re.search(r'CONT891_BENCH variant=\w+ rows=\d+ classes=\d+ warm=\w+ ns=\[([^]]+)\]',trace)
   rss=re.search(r'CONT891_RSS_KIB=(\d+)',trace)
   if not m or not rss: raise RuntimeError(f'missing result: {trace[-1400:]}')
   nums=[int(x.strip()) for x in m.group(1).split(',')]
   row=dict(rows=rows,classes=classes,warm=warm,process=process,variant=variant,p50_us=quantile(nums,.50)/1000,p95_us=quantile(nums,.95)/1000,p99_us=quantile(nums,.99)/1000,peak_rss_kib=int(rss.group(1)),sample_ns=';'.join(map(str,nums)))
   raw.append(row)
   print(f'{rows}/{classes} warm={warm} process={process} {variant}: {row["p50_us"]:.1f} us RSS={row["peak_rss_kib"]} KiB',flush=True)
with (output/'raw.csv').open('w',newline='') as f:
 writer=csv.DictWriter(f,fieldnames=list(raw[0])); writer.writeheader();writer.writerows(raw)
summary=[]
for rows,classes,warm in shapes:
 by={v:[r for r in raw if (r['rows'],r['classes'],r['warm'],r['variant'])==(rows,classes,warm,v)] for v in ['legacy','batch']}
 base=by['legacy']; cand=by['batch']
 median=lambda a,k: statistics.median(row[k] for row in a)
 summary.append(dict(rows=rows,classes=classes,warm=warm,runs=len(base),legacy_p50_us=median(base,'p50_us'),batch_p50_us=median(cand,'p50_us'),speedup=median(base,'p50_us')/median(cand,'p50_us'),legacy_p95_us=median(base,'p95_us'),batch_p95_us=median(cand,'p95_us'),legacy_p99_us=median(base,'p99_us'),batch_p99_us=median(cand,'p99_us'),legacy_rss_kib=median(base,'peak_rss_kib'),batch_rss_kib=median(cand,'peak_rss_kib')))
with (output/'summary.csv').open('w',newline='') as f:
 writer=csv.DictWriter(f,fieldnames=list(summary[0]));writer.writeheader();writer.writerows(summary)
for row in summary: print('SUMMARY',row)
