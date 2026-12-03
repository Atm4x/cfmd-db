"""Correctness-first public probe. Raw latencies are not B-gate acceptance."""
import argparse
import csv
import pathlib
import subprocess
import tempfile


def run(binary, path, size, cycles):
    result = subprocess.run([str(binary.resolve()), str(path), str(size), str(cycles)],
                            capture_output=True, text=True, timeout=300, check=True)
    samples, semantic = {}, []
    for line in result.stdout.splitlines():
        if line.startswith("SAMPLE,"):
            _, op, cycle, ns = line.split(",")
            key = (op, int(cycle))
            assert key not in samples and int(ns) > 0
            samples[key] = int(ns)
        elif line.startswith(("STATE,", "POINT,", "RECEIPT,")):
            semantic.append(line)
        else:
            raise ValueError(f"Unexpected output: {line}")
    keys = {(op, c) for op in ("point", "insert", "update", "delete") for c in range(cycles)} | {("reopen", 0)}
    assert samples.keys() == keys
    assert len(semantic) == size + cycles + (size + 127)//128 + cycles*3
    return samples, semantic, result.stderr


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("cfmd", "sqlite", "output"):
        parser.add_argument(name, type=pathlib.Path)
    parser.add_argument("--size", type=int, default=16)
    parser.add_argument("--cycles", type=int, default=3)
    parser.add_argument("--pairs", type=int, default=2)
    args = parser.parse_args()
    assert min(args.size, args.cycles, args.pairs) > 0
    expected = None
    with args.output.open("w", newline="") as out, tempfile.TemporaryDirectory() as root:
        writer = csv.writer(out)
        writer.writerow(["n", "pair", "order", "engine", "op", "cycle", "ns"])
        for pair in range(args.pairs):
            order = "AB" if pair % 2 == 0 else "BA"
            for engine in order:
                binary = args.cfmd if engine == "A" else args.sqlite
                samples, semantic, meta = run(binary, pathlib.Path(root)/f"{pair}-{engine}.db", args.size, args.cycles)
                if expected is None:
                    expected = semantic
                if semantic != expected:
                    raise RuntimeError(f"Semantic mismatch: pair={pair} engine={engine}\n{semantic}\n{expected}")
                for (op, cycle), ns in sorted(samples.items()):
                    writer.writerow([args.size, pair, order, engine, op, cycle, ns])
                print(f"pair={pair} order={order} engine={engine} exact_records={len(semantic)} samples={len(samples)}", flush=True)
                if pair == 0 and engine == "B":
                    print(meta, end="")
    print("PUBLIC_PROBE_PARITY PASS (no performance acceptance)")


if __name__ == "__main__":
    main()
