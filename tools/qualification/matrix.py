"""Index checker artifacts for an exact source checkout without promoting runtime status."""
import argparse
import hashlib
import json
import re
import subprocess
from collections import Counter
from pathlib import Path
import qualify


def require_revision(revision):
    if not re.fullmatch(r'[0-9a-f]{40}', revision):
        raise ValueError('require exact lowercase 40-hex revision')
    return revision


def digest(path):
    with path.open('rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest()


def scene_report(report, scene):
    summary = {k: sum(1 for item in report.get(k, []) if item.get('scene') == scene)
               for k in ('failures','indeterminate','warnings','observing')}
    text = report.get('matrix',{}).get('coverage_warning') or ''
    warning = text.removeprefix('low coverage: ').split(';')[0].split(', ')
    summary['low_coverage'] = scene in warning
    summary['status'] = 'report-only'
    return summary


def capture_pair(root, stem, time_bounds=None):
    if not re.fullmatch(r'[\w-]+',stem):
        raise ValueError('invalid capture stem')
    png, tree = root/(stem+'.png'), root/(stem+'.json')
    if not png.is_file() or not tree.is_file():
        return {'status':'missing'}
    vp, vt = qualify.capture_status(png,tree,0)
    if not (vp and vt): return {'status':'invalid','png_valid':vp,'tree_valid':vt}
    if time_bounds and any(not time_bounds[0]<=p.stat().st_mtime<=time_bounds[1] for p in (png,tree)):
        return {'status':'outside-report-window','png_sha256':digest(png),'tree_sha256':digest(tree)}
    data=json.loads(tree.read_text(encoding='utf-8'))
    roles=Counter()
    def walk(node):
        if isinstance(node,dict):
            if isinstance(node.get('role'),str): roles[node['role']]+=1
            for child in node.get('children',[]): walk(child)
        elif isinstance(node,list):
            for child in node: walk(child)
    walk(data.get('accessibility'))
    return {'status':'artifact-present','png':png.name,'tree':tree.name,'png_sha256':digest(png),
            'tree_sha256':digest(tree),'viewport':data.get('viewport'),'scale':data.get('scale'),
            'elements':len(data.get('elements',[])),'ax_roles':dict(sorted(roles.items()))}


def scene_test_refs(source, scene):
    # Only direct literal references inside a #[test] function are mapped. Other tests need review.
    pattern=re.compile(r'#\[test\]\s+fn\s+(\w+)\s*\(',re.MULTILINE)
    refs=[]
    for file in source.glob('crates/sync_labs_ui_rune/examples/vitrine*.rs'):
        text=file.read_text(encoding='utf-8')
        for match in pattern.finditer(text):
            body=text[match.end():]
            next_test=pattern.search(body)
            if next_test: body=body[:next_test.start()]
            if f'"{scene}"' in body:
                refs.append({'file':file.relative_to(source).as_posix(),'function':match.group(1),
                             'line':text.count('\n',0,match.start())+1,'status':'source-reference-only'})
    return refs


def passed_names(logs):
    passed=Counter()
    for log in logs:
        data=log.read_bytes()
        encoding='utf-16' if data.startswith((b'\xff\xfe',b'\xfe\xff')) else 'utf-8-sig'
        text=data.decode(encoding,errors='replace')
        for name in re.findall(r'^test ([A-Za-z0-9_:]+) \.\.\. ok\s*$',text,re.MULTILINE):
            passed[name.split('::')[-1]]+=1
    return passed


def component_test_refs(source, rows, logs):
    passed=passed_names(logs)
    pattern=re.compile(r'#\[test\]\s*(?:#\[[^\]]+\]\s*)*fn\s+(\w+)\s*\(')
    tests=[]
    for crate in ('sync_labs_ui_rune','sync_labs_ui_core','sync_labs_ui_tokens','sync_labs_ui'):
        for subdir in ('src','tests','examples'):
            for file in (source/'crates'/crate/subdir).rglob('*.rs'):
                text=file.read_text(encoding='utf-8')
                matches=list(pattern.finditer(text))
                for i,match in enumerate(matches):
                    end=matches[i+1].start() if i+1<len(matches) else len(text)
                    tests.append((file.relative_to(source).as_posix(),match.group(1),text.count('\n',0,match.start())+1,
                                  text[match.end():end]))
    result={}
    roots={'r':'sync_labs_ui_rune','c':'sync_labs_ui_core','t':'sync_labs_ui_tokens'}
    for row in rows:
        modules={f'crates/{roots[entry[0]]}/src/{entry[2:]}' for entry in row['paths'].split(',')
                 if len(entry)>2 and entry[0] in roots and entry[1]==':'}
        tokens=[s for s in row['symbols'].split(',') if re.fullmatch(r'[A-Za-z_][A-Za-z_0-9]*',s)]
        symbol=re.compile(r'\b(?:'+'|'.join(map(re.escape,tokens))+r')\b') if tokens else None
        refs=[]
        for file,name,line,body in tests:
            basis='implementation-module' if file in modules else 'symbol-in-test-source' if symbol and symbol.search(body) else None
            if basis:
                refs.append({'file':file,'function':name,'line':line,'basis':basis,
                             'status':'historical-unit-pass-name-match' if passed[name]==1 else 'source-reference-only'})
        result[row['id']]=refs
    return result


def replay_requirement(row, captures):
    if row['id']=='52':
        return 'static-divider-pointer-replay-not-applicable; geometry-and-semantics-still-required'
    actionable={'button','checkbox','radio-button','switch','slider','text-input','text-field','combobox',
                'menu-item','tab','link','option','tree-item','spinbutton','textbox'}
    roles=set()
    for theme in captures.values():
        roles.update(theme['normal'].get('ax_roles',{}))
    return 'interactive-role-observed; replay-unproven' if roles & actionable else 'no-actionable-role-in-capture; review-replay-requirement'


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('--source',type=Path,required=True)
    p.add_argument('--revision',required=True)
    p.add_argument('--report',type=Path,required=True)
    p.add_argument('--captures',type=Path,required=True)
    p.add_argument('--out',type=Path,required=True)
    p.add_argument('--size',default='1280x800')
    p.add_argument('--test-log',type=Path,action='append',default=[])
    p.add_argument('--provenance-note',required=True,help='Explain exact tested revision and report metadata caveats')
    a=p.parse_args()
    source=a.source.resolve(strict=True); revision=require_revision(a.revision)
    head=subprocess.check_output(['git','-C',str(source),'rev-parse','HEAD'],text=True).strip()
    if head!=revision: p.error('source checkout mismatch')
    if subprocess.check_output(['git','-C',str(source),'status','--porcelain','--untracked-files=no'],text=True).strip():
        p.error('tracked source checkout dirty')
    # Match archived report to the original in the capture folder.
    report_origin=a.captures/'report.json'
    if digest(report_origin)!=digest(a.report): p.error('report/capture directory mismatch')
    data=json.loads(a.report.read_text(encoding='utf-8-sig'))
    if data.get('version')!=1 or data.get('status')!='done': p.error('unknown/incomplete report')
    rows=qualify.catalog(source/'crates/xtask/catalog.tsv')
    states=qualify.state_scenes(rows,source/'crates/sync_labs_ui_rune/examples/vitrine.rs')
    end=report_origin.stat().st_mtime; duration=data['matrix']['seconds']; bounds=(end-duration-30,end+2)
    component_refs=component_test_refs(source,rows,a.test_log)
    results=[]
    for row in rows:
        for scene in states[row['id']]:
            variants={}
            for theme in ('dark','light'):
                normal=f'{scene}-{theme}-{a.size}'
                variants[theme]={kind:capture_pair(a.captures,normal+suffix,bounds)
                                 for kind,suffix in [('normal',''),('tab','-tab'),('reduced_transparency','-reduced-transparency')]
                                 if kind=='normal' or (a.captures/(normal+suffix+'.json')).exists()}
            refs=scene_test_refs(source,scene)
            r=scene_report(data,scene)
            actual=all(variants[theme]['normal']['status']=='artifact-present' for theme in ('dark','light'))
            r['status']='historical-artifacts-and-report' if actual else 'incomplete-artifacts'
            results.append({'id':row['id'],'scene':scene,'primary':scene==row['scene'],'checker':r,
                     'captures':variants,'harness_source_refs':refs,'replay_requirement':replay_requirement(row,variants),
                     'qualification':'unproven',
                     'native_cpu':'unproven','native_gpu':'unproven','native_auto':'unproven',
                     'native_hybrid':'unproven','native_pixels':'unproven','os_ax':'unproven','replay':'unproven'})
    payload={'schema':1,'scope':'historical-checker-only','tested_source_revision':revision,
             'source_commit_verified':head,'provenance_note':a.provenance_note,'report_sha256':digest(a.report),
             'reported_checker_rev':data['checker']['rev'],'reported_library_rev':data['app']['library_rev'],
             'rune_rev':data['checker']['rune_rev'],'report_summary':data['summary'],'report_matrix':data['matrix'],
             'component_test_refs':component_refs, 'test_log_sha256':[digest(p) for p in a.test_log], 'states':results}
    with a.out.open('x',encoding='utf-8') as stream: json.dump(payload,stream,ensure_ascii=False,indent=2)
    print('indexed',len(results),'states','artifact-backed',sum(r['checker']['status']=='historical-artifacts-and-report' for r in results))

if __name__=='__main__': main()
