#!/usr/bin/env python3
"""Create a compact offline CFMD source continuation, not an evidence archive."""
import argparse
import hashlib
import pathlib
import zipfile


ROOT_FILES = {'Cargo.toml', 'Cargo.lock', 'PASS653_START_HERE.md',
              'run_regress.sh', 'run_regressions.sh', 'run_targeted.sh', 'run_tests.sh'}
STATUS_FILES = {'BASELINE_AND_MISSING_PROVENANCE.md', 'GLOBAL_ACCEPTANCE_MATRIX.md',
                'RECOVERY_R2_TASKS.md', 'SEGMENTED_PROGRESS.md', 'WORK_ITEMS.tsv',
                'CONT_REPORT_CONTRACT.md'}
STATUS_ROOT = pathlib.PurePosixPath('docs/status/pass653')
MANIFEST = 'SOURCE_SHA256_MANIFEST.txt'


def keep(name, evidence):
    p = pathlib.PurePosixPath(name)
    if len(p.parts) == 1:
        return name in ROOT_FILES
    if p.parts[0] in ('.cargo', 'crates', 'vendor', 'tools'):
        return not ({'target', '__pycache__', '.git'} & set(p.parts[1:-1])) and p.suffix != '.pyc'
    if p.parts[:2] == ('docs', 'architecture'):
        return True
    if p.parts[:2] == ('docs', 'status') and len(p.parts) == 3:
        return p.name in {'PASS653_GLOBAL_ROADMAP.md', 'CFMD_ORIGINAL_SEMANTICS_COMPARISON_RND134.md'}
    if p.parent == STATUS_ROOT:
        return p.name.startswith('GATE_') and p.suffix == '.md' or p.name in STATUS_FILES
    if p.parent == STATUS_ROOT / 'evidence' / evidence:
        return p.suffix in ('.json', '.patch', '.md', '.txt', '.csv')
    return False


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument('root', type=pathlib.Path)
    ap.add_argument('output', type=pathlib.Path)
    ap.add_argument('--evidence', required=True, help='Current iteration directory only, e.g. cont1062')
    ap.add_argument('--max-bytes', type=int, default=20_000_000)
    ap.add_argument('--max-evidence-bytes', type=int, default=3_000_000)
    a = ap.parse_args()
    root = a.root.resolve()
    assert a.evidence.startswith('cont') and a.evidence[4:].isdigit(), 'invalid evidence iteration'
    files = sorted(p.relative_to(root).as_posix() for p in root.rglob('*') if p.is_file() and keep(p.relative_to(root).as_posix(), a.evidence))
    assert len(files) == len(set(files))
    required = ROOT_FILES | {'.cargo/config.toml', 'tools/pack_source_only.py'}
    assert required <= set(files), f'missing required paths {required-set(files)}'
    evidence_prefix = (STATUS_ROOT / 'evidence' / a.evidence).as_posix() + '/'
    evidence_size = sum((root / f).stat().st_size for f in files if f.startswith(evidence_prefix))
    if evidence_size > a.max_evidence_bytes:
        raise SystemExit(f'Current evidence {evidence_size} bytes exceeds compact budget; aggregate, do not raise cap silently')
    output = a.output.resolve()
    if output.exists():
        raise SystemExit(f'Refusing to overwrite {output}')
    manifest = []
    try:
        with zipfile.ZipFile(output, 'w', zipfile.ZIP_DEFLATED, compresslevel=9) as z:
            for name in files:
                payload = (root / name).read_bytes()
                manifest.append(f'{hashlib.sha256(payload).hexdigest()}  {name}\n')
                z.writestr(name, payload)
            z.writestr(MANIFEST, ''.join(manifest).encode())
        if output.stat().st_size > a.max_bytes:
            raise ValueError(f'Package {output.stat().st_size} bytes exceeds {a.max_bytes}; inspect source payload')
        with zipfile.ZipFile(output) as z:
            assert z.testzip() is None
            assert len(z.namelist()) == len(files) + 1
            assert set(z.namelist()) == set(files) | {MANIFEST}
            for entry in manifest:
                expected, name = entry.rstrip('\n').split('  ', 1)
                assert hashlib.sha256(z.read(name)).hexdigest() == expected, name
                assert hashlib.sha256((root / name).read_bytes()).hexdigest() == expected, name
        with output.open('rb') as f:
            sha = hashlib.file_digest(f, 'sha256').hexdigest()
        print(f'CRC/MANIFEST/MEMBER SET PASS: {len(files)} digests, {len(files)+1} members, {output.stat().st_size} bytes; evidence {evidence_size} uncompressed; SHA256 {sha}')
    except BaseException:
        output.unlink(missing_ok=True)
        raise


if __name__ == '__main__':
    main()
