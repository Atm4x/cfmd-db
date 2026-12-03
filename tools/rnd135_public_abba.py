"""Run fixed-source A/B/BA public CFMD CRUD experiments with raw per-commit samples."""

import csv
import os
import re
import subprocess
import sys
import time
from pathlib import Path


def run_one(binary, n, pair, order, variant, writer, sample_count):
    env = dict(os.environ)
    env.update({
        "CONT226_N": str(n),
        "CONT226_H": "0",
        "CONT226_DELTA": "1",
        "CONT226_SAMPLES": str(sample_count),
        "CFMD_RND135_PUBLIC_SAMPLES": "1",
    })
    env.pop("CFMD_PASS652_DIAG", None)
    env.pop("CFMD_PASS653_PROFILE", None)
    env.pop("CFMD_RND135_DIAG", None)
    started = time.monotonic()
    completed = subprocess.run(
        [binary, "--ignored", "--exact", "public_wal_crud_bench", "--nocapture"],
        env=env, text=True, capture_output=True, timeout=90,
    )
    if completed.returncode != 0:
        raise RuntimeError(f"{variant} N={n} failed: {completed.stdout[-3000:]} {completed.stderr[-3000:]}")
    duration = time.monotonic() - started
    count = 0
    for line in completed.stdout.splitlines():
        match = re.search(r"CFMD135_SAMPLE,(\d+),(\d+),(\d+),(insert|update|delete),(\d+),(\d+)", line)
        if match:
            nn, h, delta, op, cycle, micros = match.groups()
            writer.writerow([n, pair, order, variant, op, cycle, micros, f"{duration:.6f}"])
            count += 1
    if count != sample_count * 3:
        raise RuntimeError(f"Expected {sample_count * 3} samples, got {count} for {variant} N={n}")
    return duration


def main():
    before, after, destination = sys.argv[1:4]
    pairs = int(sys.argv[4]) if len(sys.argv) > 4 else 20
    samples = int(sys.argv[5]) if len(sys.argv) > 5 else 25
    with Path(destination).open("w", newline="") as output:
        writer = csv.writer(output)
        writer.writerow(["n", "pair", "order", "variant", "op", "cycle", "us", "wall_seconds"])
        for n in (128, 4096):
            for pair in range(pairs):
                order = "AB" if pair % 2 == 0 else "BA"
                for variant in order:
                    binary = before if variant == "A" else after
                    duration = run_one(binary, n, pair, order, variant, writer, samples)
                    output.flush()
                    print(f"n={n} pair={pair + 1}/{pairs} {order} {variant} wall={duration:.3f}s", flush=True)


if __name__ == "__main__":
    main()
