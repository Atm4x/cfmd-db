#!/usr/bin/env python3
from pathlib import Path
import re
import sys

root = Path(__file__).resolve().parents[2]

def expand_rust_source_closure(path: Path) -> str:
    text = path.read_text()
    include_pattern = re.compile(r'include!\("([^"]+)"\);')

    def replace_include(match: re.Match[str]) -> str:
        included = (path.parent / match.group(1)).resolve()
        return expand_rust_source_closure(included)

    text = include_pattern.sub(replace_include, text)
    module_pattern = re.compile(
        r'(?m)^\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+(?P<name>[A-Za-z_][A-Za-z0-9_]*)\s*;'
    )

    def replace_module(match: re.Match[str]) -> str:
        name = match.group('name')
        candidates = []
        if path.name not in {'lib.rs', 'main.rs', 'mod.rs'}:
            candidates.append(path.parent / path.stem / f'{name}.rs')
            candidates.append(path.parent / path.stem / name / 'mod.rs')
        candidates.append(path.parent / f'{name}.rs')
        candidates.append(path.parent / name / 'mod.rs')
        module_path = next((candidate for candidate in candidates if candidate.is_file()), None)
        if module_path is None:
            return match.group(0)
        return expand_rust_source_closure(module_path.resolve())

    return module_pattern.sub(replace_module, text)


store = expand_rust_source_closure(root / 'crates/kernel-durability/src/store.rs')
model = (root / 'crates/kernel-durability/src/store/publication_model.rs').read_text()
lean = (root / 'formal/lean/CFMD/Publication.lean').read_text()

expected = [
    'AfterCheckpointSync',
    'AfterWalSync',
    'AfterMetadataSync',
    'AfterPrerequisiteDirectorySync',
    'AfterPendingManifestSync',
    'AfterManifestRename',
    'AfterManifestDirectorySync',
    'BeforeCompactionRemove',
    'AfterCompactionRemove',
    'AfterCompactionDirectorySync',
]

m = re.search(r'enum StoreFaultPoint\s*\{(?P<body>.*?)\n\}', store, re.S)
if not m:
    raise SystemExit('StoreFaultPoint enum not found')
actual = re.findall(r'^\s*([A-Za-z][A-Za-z0-9_]*)\s*,\s*$', m.group('body'), re.M)
if actual != expected:
    raise SystemExit(f'StoreFaultPoint mismatch: {actual!r}')

for name in expected:
    if f'StoreFaultPoint::{name}' not in model:
        raise SystemExit(f'Rust model refinement missing {name}')

lean_names = [name[0].lower() + name[1:] for name in expected]
for name in lean_names:
    if f'| {name}' not in lean:
        raise SystemExit(f'Lean fault-point mirror missing {name}')

# Production protocol ordering witnesses.  These are intentionally lexical
# because they validate that the hooked source still exposes the same cuts.
ordered_needles = [
    'hook.hit(StoreFaultPoint::AfterCheckpointSync)?;',
    'hook.hit(StoreFaultPoint::AfterWalSync)?;',
    'hook.hit(StoreFaultPoint::AfterMetadataSync)?;',
    'hook.hit(StoreFaultPoint::AfterPrerequisiteDirectorySync)?;',
]
positions = [store.find(n) for n in ordered_needles]
if any(p < 0 for p in positions) or positions != sorted(positions):
    raise SystemExit(f'prerequisite fault-point order changed: {positions}')

publish_start = store.find('fn publish_manifest_with_hook(')
publish_end = store.find('\nfn encode_manifest', publish_start)
publish = store[publish_start:publish_end]
publish_needles = [
    'stage_issued_manifest_h0010(directory, prepared, hook)?;',
    'commit_pending_manifest_h0010(directory, prepared.record.generation, hook, publication)',
    'io_work::sync_all(&file)?;',
    'hook.hit(StoreFaultPoint::AfterPendingManifestSync)?;',
    'publication.mark_manifest_rename_attempted();',
    'fs::rename(&pending_path, &final_path)?;',
    'hook.hit(StoreFaultPoint::AfterManifestRename)?;',
    'sync_directory(directory)?;',
    'hook.hit(StoreFaultPoint::AfterManifestDirectorySync)?;',
]
pos = [publish.find(n) for n in publish_needles]
if any(p < 0 for p in pos) or pos != sorted(pos):
    raise SystemExit(f'manifest publication refinement changed: {pos}')

# Synchronous generation rotation must publish the already-durable local
# authority before attempting the external freshness acknowledgement.
rotate_start = store.find('fn rotate_checkpoint_with_hook(')
rotate_end = store.find('pub fn compact_obsolete_generations(', rotate_start)
rotate = store[rotate_start:rotate_end]
rotate_needles = [
    'publish_manifest_with_hook(',
    'self.generation = generation;',
    'self.checkpoint = authority;',
    'self.wal = wal.into();',
    'self.advance_external_freshness_generation_with_digest(',
]
pos = [rotate.find(n) for n in rotate_needles]
if any(p < 0 for p in pos) or pos != sorted(pos):
    raise SystemExit(f'synchronous publication authority order changed: {pos}')

compact_start = store.find('pub(super) fn compact_obsolete_generations(')
compact_end = store.find('\nfn directory_freshness_material', compact_start)
compact = store[compact_start:compact_end]
compact_needles = [
    'hook.hit(StoreFaultPoint::BeforeCompactionRemove)?;',
    'fs::remove_file(entry.path())?;',
    'hook.hit(StoreFaultPoint::AfterCompactionRemove)?;',
    'super::file_io::sync_directory(&backend.root)?;',
    'hook.hit(StoreFaultPoint::AfterCompactionDirectorySync)?;',
]
pos = [compact.find(n) for n in compact_needles]
if any(p < 0 for p in pos) or pos != sorted(pos):
    raise SystemExit(f'GC refinement changed: {pos}')

# Streaming publication must close every extra immutable prerequisite before it
# enters the same manifest publisher proved above.
stream_start = store.find('pub fn begin_streaming_checkpoint(')
stream_end = store.find('pub fn write_streaming_checkpoint_chunks(', stream_start)
start_stream = store[stream_start:stream_end]
for needle in [
    'self.wal\n            .durability_barrier()',
    'write_prepared_cut_capsule(',
    'write_metadata_root1035(',
    'sync_directory(&directory)?;',
]:
    if needle not in start_stream:
        raise SystemExit(f'streaming start prerequisite missing: {needle}')

chunks_start = store.find('pub fn write_streaming_checkpoint_chunks(')
chunks_end = store.find('pub fn finalize_streaming_checkpoint(', chunks_start)
chunks = store[chunks_start:chunks_end]
for needle in ['write_next_directory_checkpoint_chunk(job, directory)', 'write_chunked_checkpoint_root(', 'sync_directory(directory)?;']:
    if needle not in chunks:
        raise SystemExit(f'streaming chunk durability step missing: {needle}')

chunk_writer_start = store.find('fn write_next_directory_checkpoint_chunk(')
chunk_writer_end = store.find('\nimpl DurableRevisionStore', chunk_writer_start)
if chunk_writer_start < 0 or chunk_writer_end < 0:
    raise SystemExit('directory streaming chunk writer not found')
chunk_writer = store[chunk_writer_start:chunk_writer_end]
chunk_writer_needles = [
    '.create_new(true)',
    'write_spooled_checkpoint_chunk(',
    'file.sync_all()?;',
    'Ok(crc)',
]
positions = [chunk_writer.find(needle) for needle in chunk_writer_needles]
if any(position < 0 for position in positions) or positions != sorted(positions):
    raise SystemExit(f'directory streaming chunk durability order changed: {positions}')

final_start = store.find('pub fn finalize_streaming_checkpoint(')
final_end = store.find('fn finalize_single_file_streaming_checkpoint(', final_start)
if final_end < 0:
    final_end = store.find('pub fn ', final_start + 40)
finalize = store[final_start:final_end]
final_needles = [
    '.durability_barrier()',
    'self.barrier_streaming_shadow();',
    'NativeCausalAppendJournal::create_with_cut_seeds(',
    '.carry_since_cut(&mut candidate, job.wal_first_lsn)?;',
    'read_checkpoint_generation(',
    'prepared_capsule_path(',
    'sync_directory(&directory)?;',
    'publish_manifest_with_hook(',
]
pos = [finalize.find(n) for n in final_needles]
if any(p < 0 for p in pos) or pos != sorted(pos):
    raise SystemExit(f'streaming finalize refinement changed: {pos}')

# Generation creation remains monotone by construction through next_generation.
if not re.search(r'let generation\s*=\s*next_generation\(&directory\)\?;', rotate):
    raise SystemExit('generation monotonicity binding changed')

encoding_start = store.find('fn prepare_store_checkpoint_encoding(')
encoding_end = store.find('\nfn ', encoding_start + 1)
if encoding_start < 0 or encoding_end < 0:
    raise SystemExit('streaming generation preparation not found')
encoding = store[encoding_start:encoding_end]
for needle in ['next_generation(store.backend.directory_root()?)?', '.checked_add(1)']:
    if needle not in encoding:
        raise SystemExit(f'streaming generation monotonicity binding missing: {needle}')
if 'prepare_store_checkpoint_encoding(self, section, chunk_size)' not in start_stream:
    raise SystemExit('streaming start no longer uses monotone generation preparation')

# Immutable generation artifacts must be created as new files rather than
# opened for in-place overwrite.
for fn_name in [
    'fn write_checkpoint_generation(',
    'fn write_metadata_root_at_predecessor_h0010(',
    'fn write_prepared_cut_capsule(',
]:
    start = store.find(fn_name)
    if start < 0:
        raise SystemExit(f'immutable writer missing: {fn_name}')
    end = store.find('\nfn ', start + len(fn_name))
    body = store[start:end if end >= 0 else len(store)]
    if '.create_new(true)' not in body:
        raise SystemExit(f'immutable writer no longer uses create_new: {fn_name}')

print('P18 refinement check: PASS')
print('fault points:', len(expected))
