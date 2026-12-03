#!/usr/bin/env python3
"""Independent Python bigint oracle for CFMD ExactNatural multiplication/addition."""
from pathlib import Path
import random
import sys
sys.set_int_max_str_digits(0)

rng = random.Random(0xCFD006)
out = Path(__file__).with_name('data') / 'oracle_vectors.tsv'
out.parent.mkdir(parents=True, exist_ok=True)
lengths = [0, 1, 2, 3, 4, 7, 8, 16, 32, 64, 128, 256]

def sample(n: int, index: int) -> list[int]:
    v = [rng.getrandbits(64) for _ in range(n)]
    if index % 7 == 0: v = [2**64-1 for _ in range(n)]
    if index % 11 == 0: v = [0 for _ in range(n)]
    if index % 19 == 0: v = [1] + [0 for _ in range(max(0, n-1))] if n else []
    if index % 23 == 0 and n: v = [0 for _ in range(n-1)] + [2**64-1]
    return v

def as_num(limbs: list[int]) -> int:
    return sum(limb << (64*i) for i,limb in enumerate(limbs))

with out.open('w', encoding='utf8') as f:
    for i in range(2400):
        a = sample(lengths[(i * 13 + i//31)%len(lengths)], i)
        b = sample(lengths[(i * 17 + i//17)%len(lengths)], i+31)
        v = rng.getrandbits(128)
        x, y = as_num(a), as_num(b)
        f.write('\t'.join([','.join(f'{n:016x}' for n in a), ','.join(f'{n:016x}' for n in b), str(v), str(x*y), str(x+v)])+'\n')
print(f'{out}: 2400 vectors, {out.stat().st_size} bytes')
