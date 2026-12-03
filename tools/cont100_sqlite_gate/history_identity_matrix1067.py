#!/usr/bin/env python3
"""Matched public recovery ABBA with exact point and independent Gamma/Bag oracles."""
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

from gamma_bag_matrix1061 import validate as gamma_validate


def sha(path):
    with open(path, 'rb') as f:
        return hashlib.file_digest(f, 'sha256').hexdigest()


def counters(lines):
    domains = {}
    for line in lines:
        if line.startswith('CONT1037_PHASE '):
            fields = dict(x.split('=', 1) for x in line.split()[1:])
            phase = fields.pop('phase')
            fields['requested'] = fields.pop('bytes')
            fields['peak_absolute'] = fields.pop('peak')
            fields['adopted'] = 0
            key = phase + ':heap'
        elif line.startswith('CONT1055_ALLOC_DOMAIN '):
            fields = dict(x.split('=', 1) for x in line.split()[1:])
            key = fields.pop('phase') + ':' + fields.pop('domain')
        else:
            continue
        f = {k: int(v) for k, v in fields.items()}
        dest = domains.setdefault(key, collections.defaultdict(int))
        dest['calls'] += 1
        for k in ('alloc', 'grow', 'shrink', 'free', 'requested', 'adopted', 'failures', 'elapsed_ns'):
            dest[k] += f[k]
        dest['live_delta'] += f['live_after'] - f['live_before']
        dest['max_live'] = max(dest['max_live'], f['live_after'])
        dest['peak_absolute'] = max(dest['peak_absolute'], f['peak_absolute'])
    return domains


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('old_point', type=pathlib.Path)
    p.add_argument('new_point', type=pathlib.Path)
    p.add_argument('old_gamma', type=pathlib.Path)
    p.add_argument('new_gamma', type=pathlib.Path)
    p.add_argument('output', type=pathlib.Path)
    p.add_argument('--sizes', nargs='+', type=int, default=[128, 4096])
    p.add_argument('--blocks', type=int, default=2)
    p.add_argument('--shared-fixture', action='store_true', help='Use only for identical on-disk formats')
    p.add_argument('--no-profile', action='store_true')
    p.add_argument('--profile-no-audit', action='store_true')
    p.add_argument('--cpu', type=int, default=2)
    p.add_argument('--steps', type=int, default=16)
    p.add_argument('--cycles', type=int, default=8)
    a = p.parse_args()
    binaries = {'point': {'old': a.old_point, 'new': a.new_point}, 'gamma': {'old': a.old_gamma, 'new': a.new_gamma}}
    evidence = {'binary_sha256': {kind: {k: sha(v) for k, v in pair.items()} for kind, pair in binaries.items()},
                'configuration': {k: str(v) if isinstance(v, pathlib.Path) else v for k, v in vars(a).items()},
                'fixtures': {}, 'runs': [], 'profiles': [], 'failures': []}
    a.output.parent.mkdir(parents=True, exist_ok=True)
    env = {k: v for k, v in os.environ.items() if not k.startswith('CFMD_')}
    def save():
        a.output.write_text(json.dumps(evidence, indent=2, sort_keys=True))
    with tempfile.TemporaryDirectory(prefix='cont1067-matrix-') as tmp:
        tmp = pathlib.Path(tmp)
        def run(binary, args, log, profile=False):
            e = dict(env)
            if profile:
                e.update(CFMD_ALLOC_PHASES='1')
                if not a.profile_no_audit:
                    e.update(CFMD_POINT1066_AUDIT='1', CFMD_HISTORY1055_AUDIT='1', CFMD_B1051_AUDIT_VMF='1')
            rss = log.with_suffix('.rss')
            with log.open('w') as out:
                result = subprocess.run(['/usr/bin/time', '-f', '%M', '-o', str(rss), 'taskset', '-c', str(a.cpu), str(binary.resolve()), *map(str, args)], env=e, stdout=out, stderr=subprocess.STDOUT, timeout=120)
            if result.returncode:
                raise RuntimeError(f'exit={result.returncode}; tail={log.read_text()[-1000:]}')
            return {'rss_kib': int(rss.read_text()), 'stdout_sha256': sha(log), 'stdout_bytes': log.stat().st_size}
        for n in a.sizes:
            fixtures = {}
            for label in ('old', 'new'):
                if label == 'new' and a.shared_fixture:
                    fixtures[label] = fixtures['old']
                    continue
                fixture = tmp / f'fixture-{n}-{label}'
                fixture.mkdir()
                log = tmp / 'seed.log'
                meta = run(binaries['point'][label], ['seed', fixture / 'db', n, a.steps], log)
                target = int(next(l.split(',')[1] for l in log.read_text().splitlines() if l.startswith('TARGET,')))
                file_map = {f.relative_to(fixture).as_posix(): sha(f) for f in fixture.rglob('*') if f.is_file()}
                fixtures[label] = (fixture, target, file_map)
                evidence['fixtures'].setdefault(n, {})[label] = {'target': target, 'files': file_map, 'bytes': sum(f.stat().st_size for f in fixture.rglob('*') if f.is_file()), 'seed': meta}
            assert fixtures['old'][1] == fixtures['new'][1]
            for kind in ('point', 'gamma'):
                sequence = ['old', 'new', 'new', 'old'] * a.blocks
                for i, (label, profile) in enumerate([(l, False) for l in sequence] + ([] if a.no_profile else [('old', True), ('new', True)])):
                    work = tmp / 'work'
                    log = tmp / 'run.log'
                    try:
                        if work.exists():
                            shutil.rmtree(work)
                        if kind == 'point':
                            fixture, target, file_map = fixtures[label]
                            shutil.copytree(fixture, work)
                            assert file_map == {f.relative_to(work).as_posix(): sha(f) for f in work.rglob('*') if f.is_file()}
                            args = ['read', work / 'db', n, a.steps, target]
                        else:
                            work.mkdir()
                            args = [work / 'db', n, a.cycles]
                        r = run(binaries[kind][label], args, log, profile)
                        lines = log.read_text().splitlines()
                        if kind == 'point':
                            assert 'ORACLE,PASS' in lines
                            phases = collections.defaultdict(dict)
                            for l in lines:
                                if l.startswith('PHASE,'):
                                    _, phase, domain, ns, alloc, grow, requested, delta, live, peak = l.split(',')
                                    phases[phase][domain] = dict(zip(('ns', 'alloc', 'grow', 'requested', 'live_delta', 'live', 'peak'), map(int, (ns, alloc, grow, requested, delta, live, peak))))
                            assert 'open' in phases and len(phases) == 8
                            r['phases'] = phases
                        else:
                            samples, alloc = gamma_validate(log, n, a.cycles, 2)
                            r.update(samples=samples, alloc=alloc)
                        r.update(n=n, kind=kind, label=label, index=i, oracle='PASS', disk_bytes=sum(f.stat().st_size for f in work.rglob('*') if f.is_file()))
                        if profile:
                            r['phase_domains'] = counters(lines)
                        evidence['profiles' if profile else 'runs'].append(r)
                        print(n, kind, label, 'profile' if profile else i, 'ORACLE PASS', flush=True)
                    except Exception as e:
                        evidence['failures'].append({'n': n, 'kind': kind, 'label': label, 'index': i, 'error': repr(e)})
                        print(n, kind, label, i, 'FAIL', repr(e), flush=True)
                    save()
    summary = []
    for n in a.sizes:
        for kind in ('point', 'gamma'):
            for label in ('old', 'new'):
                rs = [r for r in evidence['runs'] if (r['n'], r['kind'], r['label']) == (n, kind, label)]
                if not rs:
                    continue
                for op in rs[0]['phases' if kind == 'point' else 'samples']:
                    if kind == 'point':
                        rows = [r['phases'][op]['heap'] for r in rs]
                        ns = [r['ns'] for r in rows]
                        row = {k: statistics.median(x[k] for x in rows) for k in rows[0]}
                    else:
                        ns = [r['samples'][op] for r in rs]
                        row = {}
                        # One-time phases and per-cycle measurements are kept separately in raw alloc.
                        for key, col in [('alloc', 3), ('grow', 4), ('requested', 5), ('live', 7), ('peak', 8)]:
                            values = [statistics.median(int(a[col]) for a in r['alloc'] if a[0] == op and a[2] == 'heap' and (int(a[1]) < 0 or int(a[1]) >= 2)) for r in rs]
                            row[key] = statistics.median(values)
                    summary.append(dict(row, n=n, kind=kind, label=label, phase=op, ns=statistics.median(ns), min_ns=min(ns), max_ns=max(ns), count=len(rs), rss_kib=statistics.median(r['rss_kib'] for r in rs)))
    evidence['summary'] = summary
    save()
    if evidence['failures'] or len(evidence['runs']) != len(a.sizes) * 2 * 4 * a.blocks:
        raise SystemExit(1)

if __name__ == '__main__':
    main()
