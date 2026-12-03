#!/usr/bin/env python3
"""Render the existing scalar/Gamma paired diagnostics without changing B00/B07."""
import argparse
import json
from pathlib import Path

OPS = {
    'scalar': {'delta': 'Delta', 'history': 'History', 'retry': 'Retry',
               'insert': 'Insert', 'inverse': 'Inverse', 'point': 'Point',
               'history_point': 'Historical point', 'reopen': 'Scalar reopen',
               'filter': 'Filter', 'top': 'Ordered top with ties', 'update': 'Update',
               'delete': 'Delete', 'mixed': 'Scalar mixed transaction',
               'redo': 'Redo', 'seed': 'Scalar seed', 'watch_init': 'Watch init'},
    'gamma': {'join': 'Γ/Bag join', 'anti': 'Γ/Bag antijoin',
              'seed': 'Γ/Bag seed', 'mixed': 'Γ/Bag mixed transaction',
              'reopen': 'Γ/Bag reopen', 'left': 'Γ/Bag left scan', 'right': 'Γ/Bag right scan',
              'final_join': 'Γ/Bag final join', 'final_anti': 'Γ/Bag final antijoin',
              'history_admit': 'Γ/Bag historical admission', 'history_left': 'Γ/Bag historical left',
              'history_right': 'Γ/Bag historical right', 'history_join': 'Γ/Bag historical join',
              'history_anti': 'Γ/Bag historical antijoin', 'receipts': 'Γ/Bag receipts'},
}


STABLE_ORDER = ['Γ/Bag historical admission', 'Γ/Bag historical right', 'Γ/Bag historical left', 'Γ/Bag receipts', 'Delta', 'Γ/Bag final antijoin', 'Γ/Bag seed', 'Γ/Bag historical join', 'Γ/Bag left scan', 'Γ/Bag final join', 'History', 'Γ/Bag right scan', 'Γ/Bag historical antijoin', 'Γ/Bag join', 'Retry', 'Γ/Bag antijoin', 'Delete', 'Γ/Bag mixed transaction', 'Insert', 'Update', 'Scalar mixed transaction', 'Redo', 'Inverse', 'Ordered top with ties', 'Filter', 'Scalar seed', 'Point', 'Watch init', 'Γ/Bag reopen', 'Historical point', 'Scalar reopen']

def load(kind, path, n):
    j = json.loads(path.read_text())
    if j['failures']:
        raise ValueError(f'{kind}: failed oracle or pair: {j["failures"]}')
    rows = [r for r in j['summary'] if r['n'] == n]
    if len(rows) != len(OPS[kind]) or {r['op'] for r in rows} != set(OPS[kind]):
        raise ValueError(f'{kind}: incomplete scenario set N={n}')
    out = {}
    for r in rows:
        if kind == 'scalar':
            ratio, lo, hi = r['ratio_paired'], r['pair_min'], r['pair_max']
            cfmd, sqlite = r['A']['p50_ns'], r['B']['p50_ns']
        else:
            ratio, lo, hi = r['ratio'], r['ratio_min'], r['ratio_max']
            cfmd, sqlite = r['cfmd_ns'], r['sqlite_ns']
        assert r['pairs'] == j['configuration']['pairs'] and r['pairs'] > 0
        out[(kind, r['op'])] = dict(name=OPS[kind][r['op']], ratio=ratio, lo=lo, hi=hi,
                                     cfmd_ns=cfmd, sqlite_ns=sqlite, pairs=r['pairs'])
    return out


def fmt(ratio):
    return f'{ratio:.2f}×'.replace('.', ',')


def compact_rows(rows):
    return {':'.join(key): r for key, r in rows.items()}


def read_compact(path, cont, n):
    data = json.loads(path.read_text())
    if data['cont'] != cont:
        raise ValueError(f'baseline mismatch: {data["cont"]} != {cont}')
    rows = {tuple(k.split(':', 1)): v for k, v in data['sizes'][str(n)].items()}
    expected = {(kind, op): name for kind, ops in OPS.items() for op, name in ops.items()}
    if set(rows) != set(expected) or any(r['name'] != expected[k] for k, r in rows.items()):
        raise ValueError('incomplete or mismatched baseline')
    return rows


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('scalar', type=Path)
    p.add_argument('gamma', type=Path)
    previous_group = p.add_mutually_exclusive_group()
    previous_group.add_argument('--previous', nargs=2, type=Path)
    previous_group.add_argument('--previous-compact', type=Path)
    p.add_argument('--previous-cont')
    p.add_argument('--current-cont')
    p.add_argument('--compact-out', type=Path)
    p.add_argument('--all-sizes', action='store_true')
    p.add_argument('--n', type=int, default=4096)
    a = p.parse_args()
    comparison = bool(a.previous_cont or a.current_cont or a.previous_compact)
    if comparison and not (a.previous_cont and a.current_cont and (a.previous or a.previous_compact)):
        p.error('comparison requires both CONT labels and previous measurement source')
    if a.compact_out and not a.current_cont:
        p.error('--compact-out requires --current-cont')
    sizes = [4096, 128] if a.all_sizes else [a.n]
    compact = dict(cont=a.current_cont, sizes={})
    for n in sizes:
        current = load('scalar', a.scalar, n) | load('gamma', a.gamma, n)
        previous = (load('scalar', a.previous[0], n) | load('gamma', a.previous[1], n)) if a.previous else (
            read_compact(a.previous_compact, a.previous_cont, n) if a.previous_compact else {})
        compact['sizes'][str(n)] = compact_rows(current)
        print(f'## Diagnostic checklist — N={n}')
        print(f'\nMedian ratio ≤1.5: {sum(r["ratio"] <= 1.5 for r in current.values())}/{len(current)}; '
              f'all paired ratios ≤1.5: {sum(r["hi"] <= 1.5 for r in current.values())}/{len(current)}. '
              'Not official gate acceptance; incomplete B00 scope.\n')
        if comparison:
            print(f'| Операция, {n} строк | {a.previous_cont} | {a.current_cont} |')
            print('|---|---:|---:|')
            by_name = {r['name']: (k, r) for k, r in current.items()}
            for name in STABLE_ORDER:
                key, r = by_name[name]
                flag = '[x]' if r['ratio'] <= 1.5 else '[ ]'
                print(f'| {flag} {name} | {fmt(previous[key]["ratio"])} | {fmt(r["ratio"])} |')
        else:
            print('| Operation | Previous | CFMD / SQLite | Pair range |' if previous else '| Operation | CFMD / SQLite | Pair range |')
            print('|---|---:|---:|---:|' if previous else '|---|---:|---:|')
            for key, r in sorted(current.items(), key=lambda kv: kv[1]['ratio']):
                flag = '[x]' if r['ratio'] <= 1.5 else '[ ]'
                old = f'{previous[key]["ratio"]:.2f}× | ' if previous else ''
                print(f'| {flag} {r["name"]} | {old}{r["ratio"]:.2f}× | {r["lo"]:.2f}–{r["hi"]:.2f}× |')
        print()
    if a.compact_out:
        a.compact_out.write_text(json.dumps(compact, ensure_ascii=False, indent=2) + '\n')


if __name__ == '__main__':
    main()
