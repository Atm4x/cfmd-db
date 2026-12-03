import csv
import random
import sqlite3
import statistics
import subprocess
import sys
import time
from pathlib import Path

workspace = Path(__file__).resolve().parents[1]
cfmd = workspace / 'RND110_EVIDENCE/cfmd20k.cfmd'
sqlite = workspace / 'RND110_EVIDENCE/sqlite_20k.sqlite'
public = Path(sys.argv[1])
gate = Path(sys.argv[2])
output = workspace / 'RND118_EVIDENCE/root_gate_abba20.csv'
records = []
random.seed(118)
for iteration in range(20):
    order = ['cfmd_public', 'sqlite_public', 'wal_envelope_only']
    if iteration % 2:
        order.reverse()
    for candidate in order:
        if candidate == 'sqlite_public':
            start = time.perf_counter_ns()
            conn = sqlite3.connect(f'file:{sqlite}?mode=ro', uri=True)
            open_ms = (time.perf_counter_ns() - start) / 1e6
            start = time.perf_counter_ns()
            point = conn.execute('SELECT v FROM users WHERE k=?', (10001,)).fetchall()
            point_ms = (time.perf_counter_ns() - start) / 1e6
            assert len(point) == 1
            conn.close()
            records.append((iteration, candidate, round(open_ms, 6), round(point_ms, 6), 'INDEXED'))
        else:
            command = [str(public), str(cfmd), 'read', '0'] if candidate == 'cfmd_public' else [str(gate), str(cfmd), '1']
            result = subprocess.run(command, capture_output=True, text=True, check=True)
            lines = result.stdout.strip().splitlines()
            if candidate == 'cfmd_public':
                open_ms = float(lines[0].split(',')[1])
                point_ms = float(lines[1].split(',')[1])
                assert lines[1].split(',')[-1] == '1'
                records.append((iteration, candidate, open_ms, point_ms, 'SCAN'))
            else:
                value = dict(pair.split('=', 1) for pair in lines[0].split(',')[1:])
                assert value['has_current_candidate'] == 'false'
                records.append((iteration, candidate, float(value['total_ms']), 0.0, 'NO-QUERY'))

with output.open('w', newline='') as stream:
    writer = csv.writer(stream)
    writer.writerow(['iteration', 'source', 'open_or_gate_ms', 'point_ms', 'physical_plan'])
    writer.writerows(records)

for name in ['cfmd_public', 'sqlite_public', 'wal_envelope_only']:
    rows = sorted(row[2] for row in records if row[1] == name)
    def percentile(p):
        pos = (len(rows) - 1) * p / 100
        low = int(pos)
        high = min(low + 1, len(rows) - 1)
        return rows[low] + (rows[high] - rows[low]) * (pos - low)
    print(name, 'n=', len(rows), 'p50=', f'{percentile(50):.3f}', 'p95=', f'{percentile(95):.3f}', 'p99=', f'{percentile(99):.3f}')
