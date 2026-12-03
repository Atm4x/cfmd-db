#!/usr/bin/env python3
"""Link probes against explicit release rlib paths (no source or format changes)."""
import argparse,hashlib,pathlib,subprocess
p=argparse.ArgumentParser(description=__doc__);p.add_argument('rustc');p.add_argument('probe',choices=['field_incidence','b1_posting']);p.add_argument('output',type=pathlib.Path);p.add_argument('--lib-dir',type=pathlib.Path,required=True);p.add_argument('--extern',action='append',required=True,help='crate=exact-rlib-filename');p.add_argument('--bulk',action='store_true');a=p.parse_args()
source=pathlib.Path(__file__).with_name(a.probe+'_probe1065.rs');cmd=[a.rustc,'--edition=2024','-C','opt-level=3','-C','debuginfo=0','-L',f'dependency={a.lib_dir}']
if a.bulk:cmd+=['--cfg','cont1065_bulk']
for pair in a.extern:
    name,file=pair.split('=',1);path=a.lib_dir/file;print(hashlib.sha256(path.read_bytes()).hexdigest(),path,flush=True);cmd+=['--extern',f'{name}={path}']
cmd += [str(source),'-o',str(a.output)];subprocess.run(cmd,check=True);print(hashlib.sha256(a.output.read_bytes()).hexdigest(),a.output)
