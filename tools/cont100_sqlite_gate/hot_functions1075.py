#!/usr/bin/env python3
"""Report self/inclusive instruction cost from matched Callgrind outputs.

Instruction counts are not native wall times. Recursive inclusive entries may
exceed 100%; do not sum overlapping call paths. Compiler inlining can move cost.
"""
import argparse
from collections import defaultdict
import json
import re
import subprocess
from pathlib import Path

ROW = re.compile(r'^\s*([\d,]+)\s+\(\s*[\d.]+%\)\s+(.*)$')
TARGETS = {
    'sha_software': r'sha2::sha256::soft::.*compress',
    'section_read': r'SingleFileSectionReader as .*::Read>::read$',
    'section_read_exact': r'(default_read_exact::<.*SingleFileSectionReader>|SingleFileSectionReader as .*::Read>::read_exact)$',
    'decode_entities': r'kernel_durability::metadata::model_delta_codec::decode_entities',
    'decode_model_delta': r'kernel_durability::metadata::model_delta_codec::decode_model_delta',
    'decode_carrier': r'kernel_durability::metadata::revision_change_codec::decode_carrier(?:<|$)',
    'decode_carrier_effect': r'kernel_durability::metadata::revision_change_codec::decode_carrier_effect',
    'decode_revision_effect_state': r'kernel_durability::metadata::aggregate::decode_revision_effect_state',
    'receipt_select': r'ReceiptIndex1074>::select$',
    'receipt_resolve': r'ReceiptIndex1074>::resolve$',
    'receipt_partition': r'partition_point.*ReceiptIndex1074>::select',
    'receipt_index': r'ReceiptIndex1074>::new$',
    'wal_replay': r'replay_native_relation_wal_observed794$',
    'prepare': r'prepare_rowless_volatile_publication369$',
    'directory': r'advance_page_directory121$',
    'public_at': r'<cfmd_runtime::runtime::Database>::at$',
    'public_context': r'<cfmd_runtime::runtime::Database>::context::',
    'typed_point': r'SourceScopedContext488>::get_object492::',
    'historical_semantics': r'HistoricalSource1054>::validate_semantics1055$',
    'historical_set_edits': r'RelationBaseWitness>::certify_historical_set_edits1055',
    'historical_carrier_effects': r'DurableRuntime.*>::source_retained_carrier_effects1053$',
    'history_upsert': r'kernel_persistent::ordered::upsert_page1064.*RuntimeHistoryCoordinate',
    'typed_collection_get': r'EntitySet<.*>::get$',
    'typed_certificate1076': r'SourceObjectSet469<.*>::(?:certify_coordinates1076|certify_read_binding1076)$',
    'typed_bound_point1076': r'(?:SourceObjectSet469<.*>::identity_row_bound1076|SourceScoped(?:Context|Read)488>::get_object_bound1076)',
    'canonical_mass1076': r'canonical_row_mass_eq1076',
    'causal_ideal': r'project_revision_effect_ideal_in1053|pin_revision_effect_ideal1043',
    'schema_exact_eq': r'SemanticContext as core::cmp::PartialEq>::eq$',
    'schema_rebind1076': r'bind_equal_schema1076',
    'tree_routing': r'kernel_persistent::ordered::child_index',

}


def report(tool, path, inclusive):
    result = subprocess.run([str(tool), '--inclusive='+('yes' if inclusive else 'no'),
                             '--threshold=100', str(path)], check=True, capture_output=True, text=True)
    totals = None
    rows = []
    for line in result.stdout.splitlines():
        match = ROW.match(line)
        if not match:
            continue
        cost, name = int(match[1].replace(',', '')), match[2]
        if name == 'PROGRAM TOTALS':
            totals = cost
            continue
        name = re.sub(r' \[[^\]]+\]$', '', name)
        if '???' in name:
            name = name.removeprefix('???:')
        rows.append({'function': name, 'ir': cost})
    if totals is None:
        raise ValueError('Callgrind total missing: '+str(path))
    targeted = {k: [x for x in rows if re.search(rx, x['function'])] for k, rx in TARGETS.items()}
    core = [x for x in rows if re.search(r'kernel_|cfmd_|sha2::|SingleFileSectionReader', x['function'])]
    return {'total_ir': totals, 'top': core[:30], 'targeted': targeted}



def call_edges(path):
    """Count actual direct caller/callee edges in an Ir-only Callgrind dump.

    Keep function IDs distinct until names are resolved; recursive edges and
    template instantiations are not a disjoint decomposition of CPU cost.
    """
    names = {}
    edges = defaultdict(lambda: [0, 0])
    caller = callee = pending = None
    for line in path.open(errors='replace'):
        line = line.strip()
        if line.startswith(('fn=', 'cfn=')):
            tag, value = line.split('=', 1)
            match = re.match(r'^\((\d+)\)(?: (.*))?$', value)
            key = ('id', int(match[1])) if match else ('name', value)
            if match and match[2]: names[key] = match[2]
            elif not match: names[key] = value
            if tag == 'fn': caller = key
            else: callee = key
        elif line.startswith('calls='):
            pending = (caller, callee, int(line[6:].split()[0]))
        elif pending is not None and re.match(r'^[+*\-0-9]', line):
            parts = line.split()
            count = int(parts[-1])
            a,b,n = pending
            pair = edges[a,b]
            pair[0] += n
            pair[1] += count
            pending = None
    result = {}
    for target, pattern in TARGETS.items():
        selected = [{'caller': names.get(a, str(a)), 'callee': names.get(b, str(b)),
                     'calls': v[0], 'inclusive_ir': v[1]}
                    for (a,b),v in edges.items() if re.search(pattern,names.get(b,''))]
        result[target] = {'calls': sum(e['calls'] for e in selected),
                          'inclusive_ir_on_edges': sum(e['inclusive_ir'] for e in selected),
                          'top_callers': sorted(selected,key=lambda e:e['inclusive_ir'],reverse=True)[:8]}
    return result


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('annotate', type=Path)
    p.add_argument('output', type=Path)
    p.add_argument('inputs', nargs='+', type=Path)
    a=p.parse_args()
    reports={}
    for file in a.inputs:
        key = str(file.resolve())
        if key in reports:
            raise ValueError('Duplicate profile input: '+key)
        reports[key]={'self':report(a.annotate,file,False),'inclusive':report(a.annotate,file,True), 'direct_edges':call_edges(file)}
    a.output.write_text(json.dumps(reports,indent=1,ensure_ascii=False))

if __name__=='__main__':
    main()
