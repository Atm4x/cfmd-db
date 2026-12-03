#!/usr/bin/env python3
"""Run source-bound page-root release A/B. Must be invoked from repository root."""
import csv
import os
import re
import subprocess
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
TARGET = Path(os.environ.get('CARGO_TARGET_DIR', str(ROOT / 'target')))
OUT = ROOT / 'evidence' / 'rnd99' / 'rerun_ab.csv'


def run(argv):
    done = subprocess.run(argv, check=True, capture_output=True, text=True)
    return dict(re.findall(r'(\w+)=([\d.]+)', done.stdout))


def main():
    for sample in ('rnd95_cow_page_root', 'rnd99_onebarrier_page_root'):
        subprocess.run(['cargo', 'build', '--release', '--offline', '--locked', '-p', 'kernel-durability', '--example', sample], cwd=ROOT, check=True)
    rows = []
    with tempfile.TemporaryDirectory() as tmp:
        tmp = Path(tmp)
        binaries = {name: TARGET / 'release' / 'examples' / sample for name, sample in [('R95', 'rnd95_cow_page_root'), ('R99', 'rnd99_onebarrier_page_root')]}
        bases = {}
        for name, binary in binaries.items():
            path = tmp / f'{name}.base'
            run([str(binary), 'build', str(path), '100000'])
            bases[name] = path.read_bytes()
        for edits in (1, 100, 1000):
            for iteration in range(11):
                variants = ('R95', 'R99') if iteration % 2 == 0 else ('R99', 'R95')
                for name in variants:
                    path = tmp / f'{name}.work'
                    path.write_bytes(bases[name])
                    result = run([str(binaries[name]), 'delta_atomic', str(path), str(edits), '1000000', str(edits)])
                    rows.append(dict(variant=name, edits=edits, iteration=iteration, elapsed_ms=result['delta_atomic_ms'], new_bytes=result['page_write_bytes']))
    OUT.parent.mkdir(parents=True, exist_ok=True)
    with OUT.open('w', newline='') as f:
        writer = csv.DictWriter(f, fieldnames=rows[0])
        writer.writeheader()
        writer.writerows(rows)
    print(OUT)


if __name__ == '__main__':
    main()
