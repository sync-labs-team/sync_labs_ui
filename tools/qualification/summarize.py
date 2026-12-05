"""Aggregate exact-revision native qualification evidence without inferring missing cases."""
import argparse
import hashlib
import json
import re
import subprocess
from pathlib import Path
import qualify
import matrix


def case_key(row):
    if row.get('mode') not in qualify.MODES or row.get('theme') not in ('dark','light'):
        raise ValueError('invalid result coordinate')
    if not re.fullmatch(r'[1-9]\d*x[1-9]\d*',row.get('size','')):
        raise ValueError('invalid size')
    return row['id'],row['scene'],row['theme'],row['size'],row['mode']


def read_run(root, revision, exe_sha):
    provenance=json.loads((root/'provenance.json').read_text(encoding='utf-8'))
    if provenance.get('tree')!=revision or provenance.get('exe_sha256')!=exe_sha:
        raise ValueError('incompatible run revision/code; never mix evidence')
    records=[]
    for path in sorted(root.glob('*/*/result.json')):
        result=json.loads(path.read_text(encoding='utf-8'))
        key=case_key(result)
        log=path.parent/'native.log'
        raw=log.read_text(encoding='utf-8',errors='replace')
        observed=qualify.verdict('gpu' if key[-1]=='hybrid' else key[-1],raw,result.get('native_exit'),
                                'qualification.ready' in raw and 'qualification.end' in raw and
                                result.get('launched_pid') is not None and qualify.pid_from_log(raw)==result.get('launched_pid'))
        if observed!=result.get('native_observation'):
            raise ValueError('native verdict mismatch')
        head=(path.parent/result['headless_artifacts']).resolve()
        if not head.is_relative_to(root.resolve()): raise ValueError('artifact path outside run')
        png,tree=head/'capture.png',head/'tree.json'
        p,t=qualify.capture_status(png,tree,result.get('headless_exit'))
        if (p,t)!=(result.get('headless_capture'),result.get('headless_tree')):
            raise ValueError('headless artifact mismatch')
        owned=qualify.owned_capture_status(path.parent,result.get('launched_pid'))
        if owned['uia']!=result.get('os_ax') or owned['pixels']!=result.get('native_pixels'):
            raise ValueError('owned capture verdict mismatch')
        hashes={'result':matrix.digest(path),'native_log':matrix.digest(log)}
        for name,file in [('headless_png',png),('headless_tree',tree),('owned_window',path.parent/'owned-window.json'),
                          ('owned_pixels',path.parent/'owned-client.png')]:
            if file.is_file():hashes[name]=matrix.digest(file)
        if key[-1]=='hybrid':
            hybrid_head=(path.parent/result['hybrid_headless_artifacts']).resolve()
            if not hybrid_head.is_relative_to(root.resolve()) or hybrid_head!=head.parent/'headless-hybrid':
                raise ValueError('hybrid artifact path mismatch')
            fields=qualify.hybrid_fields(path.parent,hybrid_head,observed,owned,result.get('hybrid_headless_exit'))
            if any(result.get(k)!=v for k,v in fields.items()):
                raise ValueError('hybrid evidence verdict mismatch')
            parts=[('surface_initial',path.parent/'surface.rgba'),('surface_updated',path.parent/'surface-updated.rgba'),
                   ('hybrid_headless_png',hybrid_head/'capture.png'),('hybrid_headless_tree',hybrid_head/'tree.json'),
                   ('hybrid_headless_surface',hybrid_head/'surface.rgba'),('hybrid_headless_log',hybrid_head/'headless.log')]
            for name,file in parts:
                if file.is_file():hashes[name]=matrix.digest(file)
        records.append((key,dict(result,artifact_hashes=hashes,relative_result=path.relative_to(root).as_posix())))
    return provenance,records


def state_summary(id,scene,theme,size,attempts):
    row={'id':id,'scene':scene,'theme':theme,'size':size,'qualification':'unproven','checker':'unproven','replay':'unproven'}
    for mode in qualify.MODES:
        found=attempts.get((id,scene,theme,size,mode),[])
        row[mode]='unproven' if not found else 'multiple-attempts-review' if len(found)>1 else found[0]['native_observation']
        row[mode+'_attempts']=found
    return row


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('--revision',required=True)
    p.add_argument('--exe-sha256',required=True)
    p.add_argument('--run',type=Path,action='append',required=True)
    p.add_argument('--theme',choices=('dark','light'),required=True)
    p.add_argument('--size',default='1280x800')
    p.add_argument('--out',type=Path,required=True)
    a=p.parse_args();revision=matrix.require_revision(a.revision);exe=a.exe_sha256.lower()
    if not re.fullmatch(r'[a-f0-9]{64}',exe):p.error('invalid exe SHA')
    head=subprocess.check_output(['git','rev-parse','HEAD'],cwd=qualify.ROOT,text=True).strip()
    if head!=revision:p.error('current source mismatch')
    rows=qualify.catalog(qualify.ROOT/'crates/xtask/catalog.tsv')
    states=qualify.state_scenes(rows,qualify.ROOT/'crates/sync_labs_ui_rune/examples/vitrine.rs')
    allowed={(row['id'],scene) for row in rows for scene in states[row['id']]}
    attempts={};runs=[]
    for ix,root in enumerate(a.run):
        provenance,records=read_run(root,revision,exe)
        for source,expected in provenance.get('source_sha256',{}).items():
            file=(qualify.ROOT/source).resolve()
            if not file.is_relative_to(qualify.ROOT.resolve()) or matrix.digest(file)!=expected:
                p.error('source fingerprint mismatch')
        for key,record in records:
            if key[:2] not in allowed or key[2:4]!=(a.theme,a.size):p.error('unexpected result coordinate')
            attempts.setdefault(key,[]).append(dict(record,run_index=ix))
        runs.append({'index':ix,'provenance':provenance})
    results=[state_summary(row['id'],scene,a.theme,a.size,attempts) for row in rows for scene in states[row['id']]]
    payload={'schema':1,'scope':'native-per-state-observation','revision':revision,'exe_sha256':exe,'runs':runs,'states':results}
    with a.out.open('x',encoding='utf-8') as output:json.dump(payload,output,ensure_ascii=False,indent=2)
    print('states',len(results),'observed attempt coordinates',len(attempts),'total expected',len(results)*len(qualify.MODES))

if __name__=='__main__':main()
