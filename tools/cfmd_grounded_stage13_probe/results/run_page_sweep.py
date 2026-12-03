from pathlib import Path
import os,subprocess,time,json,csv
root=Path('/mnt/data/cfmd_stage12_work')
path=root/'crates/kernel-grounded-closure/src/maintenance.rs'
orig=path.read_text()
assert 'const SCRATCH_PAGE_SIZE: usize = 128;' in orig
out=Path('/mnt/data/cfmd_stage12_results')
env=os.environ.copy();env['PATH']='/mnt/data/toolchains/rust100/installed/bin:'+env.get('PATH','');env['CARGO_TARGET_DIR']='/mnt/data/cfmd_stage12_target';env['RUSTFLAGS']='-Awarnings'
manifest='tools/cfmd_grounded_stage11_probe/Cargo.toml'
for sz in (16,32,64,128):
 path.write_text(orig.replace('const SCRATCH_PAGE_SIZE: usize = 128;', f'const SCRATCH_PAGE_SIZE: usize = {sz};'))
 for mode in ('profile','raw'):
  for rep in range(3 if mode=='raw' else 1):
   cmd=['cargo','run','--offline','--locked','--release','-q','--manifest-path',manifest]
   if mode=='raw':cmd+=['--features','raw']
   cmd+=['--','sparse']
   t=time.monotonic()
   p=subprocess.run(cmd,cwd=root,env=env,text=True,capture_output=True,timeout=85)
   (out/f'page{sz}_{mode}_{rep}.csv').write_text(p.stdout)
   (out/f'page{sz}_{mode}_{rep}.err').write_text(p.stderr)
   print(sz,mode,rep,'exit=',p.returncode,'secs=',round(time.monotonic()-t,1),'rows=',len(p.stdout.splitlines()),flush=True)
   if p.returncode!=0:
    print(p.stderr[-1200:]);raise SystemExit(1)
path.write_text(orig)
print('Restored original stage11 source',flush=True)
