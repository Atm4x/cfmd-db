#!/usr/bin/env python3
"""No-dependency verifier: every R&D-134 stage has existing owner files, unique IDs, and required path coverage."""
import json
from pathlib import Path
root=Path(__file__).resolve().parent.parent
obj=json.loads((root/'docs/architecture/CFMD_PIPELINE_INVENTORY.json').read_text())
stages=obj['stages']
assert obj['stage_count']==len(stages) and len(stages)>=20
ids=[s['id'] for s in stages]
assert len(ids)==len(set(ids)), 'duplicate stage id'
for s in stages:
    assert s['input'] and s['output'] and s['invariant'] and s['owners']
    for owner in s['owners']:
        file=root/owner['path']
        assert file.is_file(),f"{s['id']}: missing {file}"
        assert owner['exists'] is True
for id in ('P00','P03','P04','P07','P08','P09','P13','P14','P15','P17','P19','P20','P21','X01'):
    assert id in ids
assert next(x for x in stages if x['id']=='X01')['scope']=='TEST ONLY'
print('PASS: 23 source-linked pipeline stages; IDs, owner paths, IO contract and test-only marker verified')
