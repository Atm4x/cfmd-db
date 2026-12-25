#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

python3 - <<'PYAPI'
import json
from pathlib import Path
import re
import subprocess

metadata = json.loads(subprocess.check_output([
    "cargo", "metadata", "--no-deps", "--format-version", "1", "--locked", "--offline",
]))
facade = next(package for package in metadata["packages"] if package["name"] == "cfmd")
dependencies = {dep["name"] for dep in facade["dependencies"] if dep["kind"] is None}
if dependencies != {"cfmd-runtime", "cfmd-derive"}:
    raise SystemExit(
        "public cfmd crate may depend only on cfmd-runtime and cfmd-derive, "
        f"got {sorted(dependencies)}"
    )
for dependency in facade["dependencies"]:
    if dependency["name"].startswith("kernel-"):
        raise SystemExit(f"public cfmd crate depends directly on {dependency['name']}")

facade_root = Path(facade["manifest_path"]).parent
library = list((facade_root / "src").rglob("*.rs"))
consumers = [
    Path(target["src_path"]) for target in facade["targets"]
    if {"test", "example"}.intersection(target["kind"])
]
for paths, pattern in (
    (library + consumers, r"\bkernel_[A-Za-z0-9_]+\s*::"),
    (consumers, r"\b(?:cfmd_runtime|cfmd_derive)\b"),
):
    for path in paths:
        if re.search(pattern, path.read_text(encoding="utf-8")):
            raise SystemExit(f"public cfmd boundary exposes an implementation crate in {path}")
PYAPI

cargo check -p cfmd --all-targets --locked --offline
cargo test -p cfmd --all-targets --locked --offline

echo 'public Rust facade boundary: PASS'
