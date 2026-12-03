#!/usr/bin/env python3
"""Matched isolated ABBA for the scalar and real Value ordered-map workloads."""
import argparse
import json
from pathlib import Path
import re
import statistics
import subprocess
import os


def run_one(binary, payload, mode, label, directory):
    result = subprocess.run(["/usr/bin/time", "-v", str(Path(binary).resolve()), payload],
                            stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True,
                            env={**os.environ, "LC_ALL": "C"})
    log = directory / f"{payload}-{mode}-{label}.log"
    log.write_text(result.stdout)
    log.with_suffix('.exit').write_text(f"{result.returncode}\n")
    if result.returncode or f"CONT1037_MAP payload={payload} PASS" not in result.stdout:
        raise RuntimeError(f"fixture failed: {log}")
    phases = {}
    for line in result.stdout.splitlines():
        if line.startswith(f"CONT1037_MAP payload={payload} phase="):
            pairs = dict(token.split('=', 1) for token in line.split()[1:])
            name = pairs.pop('phase')
            pairs.pop('payload')
            phases[name] = {key: float(value) if key == 'seconds' else int(value)
                            for key, value in pairs.items()}
    expected = {'prepare', 'build', 'lookup_iter', 'pinned_patch', 'pinned_get_mut', 'pinned_retain', 'pinned_append'}
    if set(phases) != expected:
        raise RuntimeError(f"incomplete phases: {log}")
    if mode == 'heap' and phases['build']['alloc'] == 0:
        raise RuntimeError(f"missing heap instrumentation: {log}")
    if mode == 'normal' and any(v['alloc'] for v in phases.values()):
        raise RuntimeError(f"unexpected heap instrumentation: {log}")
    rss = re.findall(r'Maximum resident set size \(kbytes\):\s*(\d+)', result.stdout)
    if not rss:
        raise RuntimeError(f"missing RSS: {log}")
    return {'label': label, 'rss_kib': int(rss[-1]), 'phases': phases}


def abba(old, new, payload, mode, directory):
    runs = [run_one(binary, payload, mode, label, directory)
            for label, binary in [('a1', old), ('b1', new), ('b2', new), ('a2', old)]]
    medians = {}
    for name, group in [('baseline', (runs[0], runs[3])), ('candidate', (runs[1], runs[2]))]:
        medians[name] = {'rss_kib': statistics.median(r['rss_kib'] for r in group),
                         'phases': {phase: {key: statistics.median(r['phases'][phase][key] for r in group)
                                            for key in runs[0]['phases'][phase]}
                                    for phase in runs[0]['phases']}}
    return {'runs': runs, 'medians': medians}


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--baseline', required=True)
    p.add_argument('--candidate', required=True)
    p.add_argument('--probe-baseline', required=True)
    p.add_argument('--probe-candidate', required=True)
    p.add_argument('--output', type=Path, required=True)
    a = p.parse_args()
    a.output.mkdir(parents=True, exist_ok=True)
    data = {}
    for payload in ('scalar', 'value', 'direct_value'):
        data[payload] = {
            'normal': abba(a.baseline, a.candidate, payload, 'normal', a.output),
            'heap': abba(a.probe_baseline, a.probe_candidate, payload, 'heap', a.output),
        }
    (a.output/'ordered_map_abba.json').write_text(json.dumps(data, indent=2)+'\n')
    print(json.dumps({key: {mode: r['medians'] for mode, r in result.items()}
                      for key, result in data.items()}, indent=2))


if __name__ == '__main__':
    main()
