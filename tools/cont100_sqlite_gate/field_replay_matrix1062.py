#!/usr/bin/env python3
"""Matched public field replay, compact per-run and per-phase evidence only."""
import argparse
import collections
import hashlib
import json
import os
import pathlib
import shutil
import statistics
import subprocess
import tempfile


def digest(path):
    with open(path, 'rb') as f:
        return hashlib.file_digest(f, 'sha256').hexdigest()


def profile_summary(lines):
    totals = {}
    flat = collections.Counter()
    for line in lines:
        if line.startswith('CONT1037_PHASE '):
            domain = 'heap'
        elif line.startswith('CONT1055_ALLOC_DOMAIN '):
            domain = None
        elif line.startswith('CFMD_B1051|stage=semantic|'):
            fields = dict(x.split('=', 1) for x in line.split('|')[1:])
            flat[f"mixed={fields.get('mixed')},flat={fields.get('flat')}"] += 1
            continue
        else:
            continue
        fields = dict(x.split('=', 1) for x in line.split()[1:] if '=' in x)
        key = f"{fields['phase']}:{domain or fields['domain']}"
        r = totals.setdefault(key, dict(calls=0, elapsed_ns=0, alloc=0, grow=0,
                                        shrink=0, free=0, requested=0, adopted=0,
                                        live_delta=0, max_live=0, peak_absolute=0, failures=0))
        r['calls'] += 1
        for k in ('elapsed_ns', 'alloc', 'grow', 'shrink', 'free', 'adopted', 'failures'):
            r[k] += int(fields.get(k, 0))
        r['requested'] += int(fields.get('requested', fields.get('bytes', 0)))
        r['live_delta'] += int(fields['live_after']) - int(fields['live_before'])
        r['max_live'] = max(r['max_live'], int(fields['live_before']), int(fields['live_after']))
        r['peak_absolute'] = max(r['peak_absolute'], int(fields.get('peak_absolute', fields.get('peak', 0))))
    return {'phase_domains': totals, 'semantic_class_counts': dict(flat)}


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('output', type=pathlib.Path)
    p.add_argument('--binary', action='append', required=True, metavar='LABEL=PATH')
    p.add_argument('--sizes', nargs='+', type=int, default=[128, 4096])
    p.add_argument('--blocks', type=int, default=2)
    p.add_argument('--steps', type=int, default=16)
    p.add_argument('--cpu', type=int, default=2)
    args = p.parse_args()
    binaries = {label: pathlib.Path(path).resolve() for label, path in (x.split('=', 1) for x in args.binary)}
    assert len(binaries) >= 2 and args.blocks > 0
    args.output.parent.mkdir(parents=True, exist_ok=True)
    out = {'binary_sha256': {k: digest(v) for k, v in binaries.items()}, 'cpu': args.cpu,
           'steps': args.steps, 'blocks': args.blocks, 'fixtures': {}, 'runs': [], 'profiles': [], 'failures': []}
    env = os.environ.copy()
    for name in ('CFMD_HISTORY1055_AUDIT', 'CFMD_B1051_AUDIT_VMF', 'CFMD_ALLOC_PHASES', 'CFMD_PASS653_PROFILE'):
        env.pop(name, None)
    labels = list(binaries)
    def save():
        args.output.write_text(json.dumps(out, indent=2, sort_keys=True) + '\n')
    with tempfile.TemporaryDirectory(prefix='cfmd1062-') as td:
        root = pathlib.Path(td)
        def call(label, argv, profile=False):
            rss = root / 'rss'
            e = dict(env)
            if profile:
                e.update(CFMD_ALLOC_PHASES='1', CFMD_PASS653_PROFILE='1')
            cmd = ['/usr/bin/time', '-f', '%M', '-o', str(rss), 'taskset', '-c', str(args.cpu), str(binaries[label]), *map(str, argv)]
            process = subprocess.run(cmd, env=e, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=90)
            text = process.stdout.decode('utf-8', errors='replace')
            record = {'label': label, 'exit': process.returncode, 'stdout_sha256': hashlib.sha256(process.stdout).hexdigest(),
                      'stdout_bytes': len(process.stdout), 'rss_kib': int(rss.read_text().strip())}
            if process.returncode:
                record['tail'] = text[-3000:]
                out['failures'].append(record)
                save()
                raise RuntimeError(f'{label}: process failed {process.returncode}')
            return record, text.splitlines()
        for n in args.sizes:
            fixture = root / 'fixture.cfmd'
            fixture.unlink(missing_ok=True)
            seed, lines = call(labels[0], ['seed', fixture, n, args.steps])
            target = int(next(l.split(',')[1] for l in lines if l.startswith('TARGET,')))
            sha = digest(fixture)
            out['fixtures'][str(n)] = dict(sha256=sha, bytes=fixture.stat().st_size, target=target, seed=seed)
            def read(label, index, profile=False):
                path = root / 'read.cfmd'
                path.unlink(missing_ok=True)
                shutil.copyfile(fixture, path)
                assert digest(path) == sha
                record, lines = call(label, ['read', path, n, args.steps, target], profile)
                record.update(n=n, index=index, phases={})
                if 'ORACLE,PASS' not in lines:
                    out['failures'].append(record)
                    save()
                    raise RuntimeError('missing oracle')
                for line in lines:
                    if line.startswith('PHASE,'):
                        _, phase, domain, *vals = line.split(',')
                        record['phases'].setdefault(phase, {})[domain] = dict(zip(
                            ['ns', 'alloc', 'grow', 'requested', 'live_delta', 'live', 'peak'], map(int, vals)))
                record['oracle'] = 'PASS'
                if profile:
                    record.update(profile_summary(lines))
                out['profiles' if profile else 'runs'].append(record)
                save()
                path.unlink()
            for i, label in enumerate((labels + labels[::-1]) * args.blocks):
                read(label, i)
            for i, label in enumerate(labels):
                read(label, i, True)
            fixture.unlink()
    medians = []
    for n in args.sizes:
        for label in labels:
            runs = [r for r in out['runs'] if r['n'] == n and r['label'] == label]
            for phase in runs[0]['phases']:
                vals = [r['phases'][phase]['heap'] for r in runs]
                medians.append(dict(n=n, label=label, phase=phase, count=len(runs),
                    rss_kib=statistics.median(r['rss_kib'] for r in runs),
                    min_ns=min(v['ns'] for v in vals), max_ns=max(v['ns'] for v in vals),
                    **{k: statistics.median(v[k] for v in vals) for k in vals[0]}))
    out['medians'] = medians
    save()
    print(f"PASS {len(out['runs'])} matched reads + {len(out['profiles'])} diagnostic profiles")
    for r in medians:
        if r['phase'] == 'open':
            print(r['n'], r['label'], r['ns']/1e6, r['requested'], r['alloc'])


if __name__ == '__main__':
    main()
