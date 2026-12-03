"""Summarize public A/B/BA samples and paired run-median uncertainty."""

import csv
import json
import math
import random
import statistics
import sys
from collections import defaultdict
from pathlib import Path


def percentile(xs, fraction):
    values = sorted(xs)
    return values[max(0, math.ceil(len(values) * fraction) - 1)]


def main():
    records = list(csv.DictReader(Path(sys.argv[1]).open()))
    grouped = defaultdict(list)
    runs = defaultdict(list)
    for r in records:
        n = int(r["n"])
        pair = int(r["pair"])
        variant = r["variant"]
        op = r["op"]
        value = int(r["us"])
        grouped[n, op, variant].append(value)
        runs[n, op, pair, variant].append(value)
    result = []
    rng = random.Random(135)
    for n in (128, 4096):
        for op in ("insert", "update", "delete"):
            a = grouped[n, op, "A"]
            b = grouped[n, op, "B"]
            ratios = [
                statistics.median(runs[n, op, pair, "B"])
                / statistics.median(runs[n, op, pair, "A"])
                for pair in range(20)
            ]
            boots = sorted(
                statistics.median([rng.choice(ratios) for _ in range(len(ratios))])
                for _ in range(5000)
            )
            result.append({
                "n": n,
                "op": op,
                "before": {"count": len(a), "p50_us": statistics.median(a), "p95_us": percentile(a, .95), "p99_us": percentile(a, .99)},
                "after": {"count": len(b), "p50_us": statistics.median(b), "p95_us": percentile(b, .95), "p99_us": percentile(b, .99)},
                "paired_median_B_div_A": statistics.median(ratios),
                "paired_bootstrap_95_interval": [percentile(boots, .025), percentile(boots, .975)],
            })
    Path(sys.argv[2]).write_text(json.dumps(result, indent=2, ensure_ascii=False) + "\n")
    for row in result:
        print(f"N={row['n']} {row['op']:<6} paired B/A={row['paired_median_B_div_A']:.3f} CI={row['paired_bootstrap_95_interval']}")


if __name__ == "__main__":
    main()
