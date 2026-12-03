import argparse
import json
from pathlib import Path
import re
import statistics
import subprocess

p = argparse.ArgumentParser()
p.add_argument('--old', required=True)
p.add_argument('--new', required=True)
p.add_argument('--db', required=True)
p.add_argument('--match', required=True, type=int)
p.add_argument('--pairs', default=6, type=int)
p.add_argument('--output', required=True)
a = p.parse_args()
rows = []
for i in range(a.pairs):
    variants = [('old', a.old), ('new', a.new)]
    if i % 2:
        variants.reverse()
    for variant, binary in variants:
        process = subprocess.run(
            [binary, a.db, str(a.match)], capture_output=True, text=True,
            env={'CFMD_RND82_STAGE': '1', 'CFMD_RND100_STAGE': '1', 'PATH': '/usr/bin:/bin'},
            timeout=20, check=True
        )
        def get(pattern, stream):
            m = re.search(pattern, stream)
            return None if m is None else float(m.group(1))
        row = {
            'pair': i + 1, 'variant': variant,
            'open_ms': get(r'REOPEN ms=([\d.]+)', process.stdout),
            'point_ms': get(r'POINT ms=([\d.]+)', process.stdout),
            'revision': get(r'revision=(\d+)', process.stdout),
            'source_bound_ms': get(r'physical_and_logical_source_bound_ms=([\d.]+)', process.stderr),
            'final_cert_ms': get(r'bundle_certify_ms=([\d.]+)', process.stderr),
            'intermediate_cert_ms': get(r'source_bound_certify_ms=([\d.]+)', process.stderr),
        }
        if row['open_ms'] is None or row['point_ms'] is None:
            raise RuntimeError(f'Incomplete public test: {row}')
        rows.append(row)
Path(a.output).write_text(json.dumps(rows, indent=2))
for variant in ('old', 'new'):
    d = [x for x in rows if x['variant'] == variant]
    print(variant, {
        field: statistics.median(x[field] for x in d if x[field] is not None)
        for field in ('open_ms', 'point_ms', 'source_bound_ms', 'final_cert_ms')
    })
