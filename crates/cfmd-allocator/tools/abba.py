#!/usr/bin/env python3
"""Run identical isolated kernel fixtures in ABBA order; Linux /usr/bin/time required."""
import argparse
import json
from pathlib import Path
import re
import statistics
import subprocess
import os


def run_one(binary, test, label, directory, probe):
    command = ["/usr/bin/time", "-v", str(Path(binary).resolve()), "--exact", test,
               "--test-threads=1", "--nocapture"]
    result = subprocess.run(command, text=True, stdout=subprocess.PIPE,
                            stderr=subprocess.STDOUT, env={**os.environ, "LC_ALL": "C"})
    log = directory / f"{label}.log"
    log.write_text(result.stdout)
    (directory / f"{label}.exit").write_text(f"{result.returncode}\n")
    if result.returncode or not re.search(r"test result: ok\. 1 passed; 0 failed;", result.stdout):
        raise RuntimeError(f"fixture failed or did not match exactly: {log}")
    checkpoint = [float(x) for x in re.findall(r"checkpoint_s=([0-9.]+)", result.stdout)]
    elapsed = re.findall(r"finished in ([0-9.]+)s", result.stdout)
    rss = re.findall(r"Maximum resident set size \(kbytes\):\s*(\d+)", result.stdout)
    if not elapsed or not rss:
        raise RuntimeError(f"missing elapsed/RSS data: {log}")
    phases = {}
    for line in result.stdout.splitlines():
        if "CONT1036_HEAP " in line:
            pairs = dict(token.split("=", 1) for token in line.split("CONT1036_HEAP ", 1)[1].split())
            name = pairs.pop("phase")
            if name in phases:
                raise RuntimeError(f"duplicate phase {name}: {log}")
            phases[name] = {key: int(value) for key, value in pairs.items()}
    if probe and not phases:
        raise RuntimeError(f"missing heap probe instrumentation: {log}")
    if probe and test.endswith("cont1031_native_directory_page_publication_reuses_unchanged_physical_packs"):
        if set(phases) != {"create", "commit1", "checkpoint1", "commit2", "checkpoint2", "cold"}:
            raise RuntimeError(f"incomplete probe phases: {log}")
    return {"label": label, "revision": "baseline" if label.endswith(("a1", "a2")) else "candidate",
            "elapsed_s": float(elapsed[-1]), "rss_kib": int(rss[-1]),
            "checkpoint_s": checkpoint, "heap_phases": phases}


def abba(baseline, candidate, test, prefix, directory, probe):
    runs = [run_one(binary, test, f"{prefix}-{label}", directory, probe)
            for label, binary in [("a1", baseline), ("b1", candidate), ("b2", candidate), ("a2", baseline)]]
    groups = {revision: [row for row in runs if row["revision"] == revision]
              for revision in ("baseline", "candidate")}
    phase_set = set(runs[0]["heap_phases"])
    if any(set(row["heap_phases"]) != phase_set for row in runs):
        raise RuntimeError("baseline/candidate phase sets differ")
    if any(len(row["checkpoint_s"]) != len(runs[0]["checkpoint_s"]) for row in runs):
        raise RuntimeError("baseline/candidate checkpoint counts differ")
    medians = {}
    for revision, group in groups.items():
        medians[revision] = {"elapsed_s": statistics.median(row["elapsed_s"] for row in group),
                            "rss_kib": statistics.median(row["rss_kib"] for row in group),
                            "checkpoint_s": [statistics.median(row["checkpoint_s"][i] for row in group)
                                             for i in range(len(runs[0]["checkpoint_s"]))],
                            "heap_phases": {phase: {key: statistics.median(row["heap_phases"][phase][key] for row in group)
                                                    for key in runs[0]["heap_phases"][phase]}
                                            for phase in sorted(phase_set)}}
    return {"runs": runs, "medians": medians}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--baseline", required=True, help="unmodified baseline fixture executable")
    parser.add_argument("--candidate", required=True, help="unmodified candidate fixture executable")
    parser.add_argument("--probe-baseline", required=True, help="baseline with identical heap instrumentation")
    parser.add_argument("--probe-candidate", required=True, help="candidate with identical heap instrumentation")
    parser.add_argument("--test", default="tests::cont1031_native_directory_page_publication_reuses_unchanged_physical_packs")
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    args.output.mkdir(parents=True, exist_ok=True)
    timing = abba(args.baseline, args.candidate, args.test, "timing", args.output, False)
    heap = abba(args.probe_baseline, args.probe_candidate, args.test, "heap", args.output, True)
    result = {"fixture": args.test, "timing_uninstrumented": timing, "allocation_instrumented": heap,
              "notes": "Requested layout bytes are not actual copies or resident pages. Run with no concurrent build/test. Two repetitions per revision; fixture-specific."}
    (args.output / "abba.json").write_text(json.dumps(result, indent=2) + "\n")
    print(json.dumps(result["timing_uninstrumented"]["medians"], indent=2))
    print(json.dumps(result["allocation_instrumented"]["medians"], indent=2))


if __name__ == "__main__":
    main()
