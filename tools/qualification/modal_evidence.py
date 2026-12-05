"""Derive scoped modal AX isolation from an exact, already strictly revalidated native index."""
import argparse
import hashlib
import json
from pathlib import Path

KEY='qualification-cpu-surface'


def walk(node):
    if isinstance(node,dict):
        yield node
        for child in node.get('children',[]):yield from walk(child)
    elif isinstance(node,list):
        for child in node:yield from walk(child)


def modal_isolation(tree):
    ax=list(walk(tree.get('accessibility')))
    if any(n.get('key')==KEY for n in ax):return None
    tile=[e for e in tree.get('elements',[]) if e.get('key')==KEY]
    if len(tile)!=1 or tile[0].get('role')!='img' or tile[0].get('label')!='CPU two-color tile' or tile[0].get('inert') is not True:return None
    rect=tile[0].get('rect')
    if not isinstance(rect,list) or len(rect)!=4 or rect[2:]!=[64.,24.]:return None
    modals=[]
    for n in ax:
        key=n.get('key')
        if key and n.get('role') in ('dialog','alert-dialog') and 'modal' in (n.get('states') or []):
            if any(e.get('key')==key and e.get('role') in ('dialog','alertdialog','alert-dialog') and e.get('inert') is False for e in tree.get('elements',[])):
                modals.append(key)
    return {'tile_inert':True,'tile_omitted_ax':True,'active_modal_keys':modals} if modals else None


def classify(result,tree,head_log):
    required=('hybrid_headless_capture','hybrid_headless_tree','hybrid_headless_cpu_bytes','hybrid_native_cpu_bytes','hybrid_native_cpu_updated_bytes')
    if result.get('mode')!='hybrid' or result.get('native_observation')!='gpu-observed' or result.get('native_exit')!=0 or result.get('hybrid_context')!='unproven' or not all(result.get(k) is True for k in required):return None
    if result.get('hybrid_headless_semantic_image') is not False or 'qualification.view Unknown' not in head_log:return None
    evidence=modal_isolation(tree)
    return dict(evidence,derived_context='modal-isolated-coexistence-no-native-tile') if evidence else None


def digest(path):
    with path.open('rb') as stream:return hashlib.file_digest(stream,'sha256').hexdigest()


def bound(root,relative):
    path=(root/relative).resolve()
    if not path.is_relative_to(root.resolve()):raise ValueError('artifact outside run directory')
    return path


def derive(index,roots):
    if index.get('schema')!=1 or len(index.get('runs',[]))!=len(roots):raise ValueError('strict native index/run count mismatch')
    records=[]
    for state in index['states']:
        for attempt in state['hybrid_attempts']:
            if attempt.get('hybrid_context')!='unproven':continue
            ix=attempt['run_index'];root=roots[ix];result_path=bound(root,attempt['relative_result']);hashes=attempt['artifact_hashes']
            if digest(result_path)!=hashes['result']:raise ValueError('result hash mismatch')
            result=json.loads(result_path.read_text(encoding='utf-8'))
            if any(attempt.get(k)!=v for k,v in result.items()):raise ValueError('strict result altered')
            head=bound(root,result_path.parent.relative_to(root.resolve())/result['hybrid_headless_artifacts'])
            tree=head/'tree.json';log=head/'headless.log'
            if digest(tree)!=hashes['hybrid_headless_tree'] or digest(log)!=hashes['hybrid_headless_log']:
                raise ValueError('hybrid semantic artifact hash mismatch')
            derived=classify(result,json.loads(tree.read_text(encoding='utf-8')),log.read_text(encoding='utf-8',errors='replace'))
            if derived:records.append(dict(id=result['id'],scene=result['scene'],run_index=ix,relative_result=attempt['relative_result'],result_sha256=hashes['result'],tree_sha256=hashes['hybrid_headless_tree'],head_log_sha256=hashes['hybrid_headless_log'],**derived))
    return records


def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--index',type=Path,required=True);p.add_argument('--run',type=Path,action='append',required=True);p.add_argument('--out',type=Path,required=True);a=p.parse_args();index=json.loads(a.index.read_text(encoding='utf-8'));records=derive(index,[r.resolve(strict=True) for r in a.run])
    with a.out.open('x',encoding='utf-8') as f:json.dump({'revision':index['revision'],'native_index_sha256':digest(a.index),'scope':'modal isolation derivation, original runtime evidence unchanged','records':records},f,indent=2)
    print('modal-isolated',len(records))
if __name__=='__main__':main()
