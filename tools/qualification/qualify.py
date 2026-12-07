"""Local qualification evidence; never promotes catalog status or approves a component."""
import argparse
import csv
import hashlib
import json
import os
import platform
import re
import sys
import subprocess
import time
import ctypes
import struct
import zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
MODES = ('cpu', 'gpu', 'auto', 'hybrid')
BAD_VERDICTS = ('failed', 'unproven', 'unexpected-path')


def declared_last_id(path):
    value = path.with_name('catalog-last-id.txt').read_text(encoding='utf-8').strip()
    if not re.fullmatch(r'[1-9][0-9]{0,3}', value):
        raise ValueError('invalid declared last catalogue ID')
    return int(value)

def catalog(path):
    with path.open(encoding='utf-8-sig', newline='') as handle:
        rows = list(csv.DictReader(handle, delimiter='\t'))
    last = declared_last_id(path)
    expected = {'theme', *(f'{n:02d}' for n in range(1, last+1))}
    if len(rows) != last+1 or {r['id'] for r in rows} != expected:
        raise ValueError('unexpected catalog IDs; review ledger contract')
    if len({r['scene'] for r in rows}) != len(rows) or any(not r['scene'] for r in rows):
        raise ValueError('missing or duplicate catalog scene')
    return rows


def state_scenes(rows, source):
    # Static discovery of registered fixture states; runtime --list-scenes remains the authority.
    names = re.findall(r'\("(v2-[^"]+)",\s*\|s\|', source.read_text(encoding='utf-8'))
    result = {r['id']: [n for n in names if n == r['scene'] or n.startswith(r['scene'] + '-')]
              for r in rows}
    if any(r['scene'] not in result[r['id']] for r in rows):
        raise ValueError('catalog scene not registered')
    return result


def select_scenes(rows,states,ids,all_ids,state,all_states):
    by_id={r['id']:r for r in rows}
    selected=list(by_id) if all_ids else ids
    if not selected or (all_ids and ids) or len(set(selected))!=len(selected) or any(i not in by_id for i in selected):
        raise ValueError('choose known unique IDs or --all')
    if state and (all_states or len(selected)!=1 or state not in states[selected[0]]):
        raise ValueError('state must match one ID, without --all-states')
    result=[]
    for i in selected:
        variants=states[i] if all_states else [state or by_id[i]['scene']]
        result.extend((i,name) for name in variants)
    if len({name for _,name in result})!=len(result):
        raise ValueError('duplicate selected scene')
    return result


def ledger():
    rows = catalog(ROOT / 'crates/xtask/catalog.tsv')
    states = state_scenes(rows, ROOT / 'crates/sync_labs_ui_rune/examples/vitrine.rs')
    for r in rows:
        r['state_scenes'] = ';'.join(states[r['id']])
        r['historical_visual'] = 'not reconciled; catalog pending'
        r.update({field:'unproven' for field in ('native_cpu','native_gpu','native_auto','native_pixels',
                 'platform_linux','platform_macos','platform_web','platform_mobile','AX','replay','checker','human_approval')})
        r['hybrid'] = 'not applicable unless explicit composition'
    return rows


def verdict(mode, log, exit_code, completed):
    if exit_code != 0:
        return 'failed'
    if not completed:
        return 'unproven'
    end = [ln.removeprefix('qualification.end ') for ln in log.splitlines() if ln.startswith('qualification.end ')]
    if len(end) != 1:
        return 'unproven'
    try:
        marks = json.loads(end[0])['marks']
        if not isinstance(marks, list) or not all(isinstance(m, str) for m in marks):
            return 'unproven'
    except (ValueError, KeyError, TypeError):
        return 'unproven'
    views = [ln.removeprefix('qualification.view ') for ln in log.splitlines() if ln.startswith('qualification.view ')]
    if 'frame.first.presented' not in marks or not views:
        return 'unproven'
    cpu = 'frame.first.cpu' in marks and 'Cpu' in views
    gpu = {'frame.first.gpu_done','gpu.device'}.issubset(marks) and 'Gpu' in views
    handed = 'gpu.window.handed' in marks
    handover_gpu = {'gpu.device','frame.first.gpu'}.issubset(marks) and 'Gpu' in views
    if mode == 'cpu':
        return 'unexpected-path' if gpu or handover_gpu or handed else 'cpu-observed' if cpu and views[-1] == 'Cpu' else 'unproven'
    if mode == 'gpu':
        return 'unexpected-path' if cpu else 'gpu-observed' if gpu and views[-1] == 'Gpu' else 'unproven'
    if cpu:
        if gpu or handed:
            return 'transition-observed' if (gpu or handover_gpu) and handed and views[-1] == 'Gpu' and views.index('Cpu') < len(views)-1 else 'unproven'
        return 'cpu-observed-no-handover' if views[-1] == 'Cpu' else 'unproven'
    return 'gpu-observed' if gpu and views[-1] == 'Gpu' else 'unproven'


def expected_surface(updated=False):
    left=24 if updated else 8
    return bytes(channel for y in range(24) for x in range(64)
                 for channel in ([68,181,170,255] if left<=x<left+32 and 4<=y<20 else [21,25,31,255]))


def surface_matches(path,updated=False):
    try: return path.read_bytes()==expected_surface(updated)
    except OSError: return False


def surface_semantics(path):
    try:
        tree=json.loads(path.read_text(encoding='utf-8'))
        def walk(node):
            if isinstance(node,dict):
                if node.get('key')=='qualification-cpu-surface':
                    return node.get('role')=='image' and node.get('name')=='CPU two-color tile'
                return any(walk(child) for child in node.get('children',[]))
            if isinstance(node,list): return any(walk(child) for child in node)
            return False
        return walk(tree.get('accessibility')) and any(e.get('key')=='qualification-cpu-surface' and e.get('role')=='img' for e in tree.get('elements',[]))
    except (OSError,ValueError,TypeError): return False


def capture_status(png, tree, exit_code):
    if exit_code != 0:
        return False, False
    try:
        with png.open('rb') as image:
            # Signature and first chunk geometry, not a pixel/contrast verdict.
            prefix = image.read(24)
        valid_png = (len(prefix) == 24 and prefix[:8] == b'\x89PNG\r\n\x1a\n' and prefix[12:16] == b'IHDR'
                     and int.from_bytes(prefix[16:20], 'big') > 0 and int.from_bytes(prefix[20:24], 'big') > 0)
    except OSError:
        valid_png = False
    try:
        data = json.loads(tree.read_text(encoding='utf-8'))
        valid_tree = isinstance(data, dict) and isinstance(data.get('elements'), list) and bool(data.get('accessibility'))
    except (OSError, ValueError):
        valid_tree = False
    return valid_png, valid_tree


def inspect_owned_png(path, record):
    """Recompute sampled client colors, never trust a saved verdict alone."""
    if path.stat().st_size>80*1024*1024: raise ValueError('PNG exceeds bounded capture size')
    data=path.read_bytes()
    if data[:8]!=b'\x89PNG\r\n\x1a\n': raise ValueError('PNG signature')
    offset=8;header=None;compressed=bytearray();ended=False
    while offset+12<=len(data):
        length=struct.unpack_from('>I',data,offset)[0]
        kind=data[offset+4:offset+8];end=offset+12+length
        if end>len(data): raise ValueError('PNG chunk length')
        payload=data[offset+8:offset+8+length]
        if zlib.crc32(kind+payload)&0xffffffff!=struct.unpack_from('>I',data,end-4)[0]: raise ValueError('PNG CRC')
        if kind==b'IHDR': header=struct.unpack('>IIBBBBB',payload)
        elif kind==b'IDAT': compressed.extend(payload)
        elif kind==b'IEND': ended=True;break
        offset=end
    if not ended or not header: raise ValueError('PNG structure')
    w,h,depth,color,compression,filter_method,interlace=header
    if not (0<w<=4096 and 0<h<=4096 and (w,h)==(record.get('width'),record.get('height')) and
            depth==8 and color in (2,6) and compression==filter_method==interlace==0):
        raise ValueError('unsupported or mismatched owned PNG geometry')
    channels=3 if color==2 else 4;stride=w*channels;size=(stride+1)*h
    stream=zlib.decompressobj();raw=stream.decompress(compressed,size+1)
    if len(raw)!=size or not stream.eof or stream.unconsumed_tail: raise ValueError('invalid PNG data size')
    xs=range(0,w,max(1,round(w/64)));ys=set(range(0,h,max(1,round(h/64))))
    dpi=record.get('dpi',0);tile_points={}
    if isinstance(dpi,(int,float)) and dpi>0:
        for x,y,r,g,b in ((4,12,21,25,31),(12,12,21,25,31),(48,12,68,181,170)):
            sx,sy=round(x*dpi/96),round(y*dpi/96)
            if sx<w and sy<h:tile_points[(sx,sy)]=(r,g,b)
    colors=set();tile_actual={};prev=bytearray(stride)
    for y in range(h):
        kind=raw[y*(stride+1)];row=bytearray(raw[y*(stride+1)+1:(y+1)*(stride+1)])
        if kind>4:raise ValueError('invalid PNG scanline filter')
        if kind:
            for i in range(stride):
                left=row[i-channels] if i>=channels else 0;up=prev[i];ul=prev[i-channels] if i>=channels else 0
                if kind==1:predict=left
                elif kind==2:predict=up
                elif kind==3:predict=(left+up)//2
                else:
                    p=left+up-ul;pa,pb,pc=abs(p-left),abs(p-up),abs(p-ul)
                    predict=left if pa<=pb and pa<=pc else up if pb<=pc else ul
                row[i]=(row[i]+predict)&255
        if y in ys: colors.update(tuple(row[x*channels:x*channels+3]) for x in xs)
        for x,sy in tile_points:
            if y==sy:tile_actual[(x,sy)]=tuple(row[x*channels:x*channels+3])
        prev=row
    tile_match=len(tile_points)==3 and all(all(abs(a-b)<=2 for a,b in zip(tile_actual[k],expected)) for k,expected in tile_points.items())
    return ('owned-printwindow-nonuniform' if len(colors)>1 else 'owned-printwindow-uniform-unreliable'),tile_match


def owned_capture_status(folder, expected_pid):
    result={'uia':'unproven','pixels':'unproven','tile_match':False,'tile_semantic_updated':False}
    try:
        data=json.loads((folder/'owned-window.json').read_text(encoding='utf-8-sig'))
        if not expected_pid or data.get('pid')!=expected_pid or not data.get('hwnd'):
            return result
        if data.get('uia')=='owned-tree-observed' and isinstance(data.get('nodes'),list) and data['nodes']:
            result['uia']='owned-tree-observed'
            result['tile_semantic_updated']=any(isinstance(n,dict) and n.get('key')=='qualification-cpu-surface' and n.get('role')=='ControlType.Image' and n.get('name')=='CPU two-color tile, updated' and n.get('offscreen') is False for n in data['nodes'])
        elif data.get('uia') in ('unavailable','owned-tree-empty'):
            result['uia']=data['uia']
        screenshot=folder/'owned-client.png'
        if data.get('printWindowReturn') is True and screenshot.is_file():
            status,tile=inspect_owned_png(screenshot,data)
            result['pixels']=status
            result['tile_match']=tile and status=='owned-printwindow-nonuniform'
        elif data.get('pixels') in ('unavailable','owned-printwindow-failed'):
            result['pixels']=data['pixels']
    except (OSError,ValueError,TypeError,KeyError,struct.error,zlib.error):
        pass
    return result


def pid_from_log(log):
    lines=re.findall(r'^qualification\.pid ([1-9]\d*)$',log,re.MULTILINE)
    return int(lines[0]) if len(lines)==1 else None

def available_memory_mib():
    if platform.system()!='Windows': return None
    class MemoryStatus(ctypes.Structure):
        _fields_=[('length',ctypes.c_uint32),('load',ctypes.c_uint32),('total_phys',ctypes.c_uint64),
                  ('available_phys',ctypes.c_uint64),('total_page',ctypes.c_uint64),('available_page',ctypes.c_uint64),
                  ('total_virtual',ctypes.c_uint64),('available_virtual',ctypes.c_uint64),('available_extended',ctypes.c_uint64)]
    value=MemoryStatus();value.length=ctypes.sizeof(value)
    if not ctypes.windll.kernel32.GlobalMemoryStatusEx(ctypes.byref(value)): return None
    return value.available_phys//(1024*1024)


def low_memory(limit):
    available=available_memory_mib()
    return available is not None and available<limit


def guarded_wait(child,deadline):
    while child.poll() is None:
        reason='memory-pressure' if low_memory(1024) else 'timeout' if time.monotonic()>=deadline else None
        if reason:
            child.kill();child.wait();return reason
        time.sleep(.15)
    return child.returncode


def native_run(exe,args,env,folder,timeout,capture_owned,mode):
    log_path=folder/'native.log'
    if not capture_owned:
        code,pid=run_with_pid(exe,args,env,log_path,timeout)
        return code, dict(owned_capture_status(folder,pid),launched_pid=pid)
    started=time.monotonic()
    capture_helper=ROOT/'tools/qualification/capture_owned.ps1'
    with log_path.open('xb') as log:
        if low_memory(1200):
            log.write(b'memory pressure before launch\n')
            return 'memory-pressure-before-launch',dict(owned_capture_status(folder,None),launched_pid=None)
        child=subprocess.Popen([str(exe),*args],env=env,stdout=log,stderr=subprocess.STDOUT)
        try:
            while child.poll() is None and time.monotonic()-started<timeout:
                if low_memory(1024):
                    child.kill();child.wait();return 'memory-pressure',dict(owned_capture_status(folder,child.pid),launched_pid=child.pid)
                if b'qualification.ready' in log_path.read_bytes():
                    # Give Auto a chance to hand over before this discrete snapshot.
                    if mode in ('auto','hybrid'): time.sleep(2)
                    if child.poll() is None:
                        remain=max(0.1, min(8,timeout-(time.monotonic()-started)))
                        run(Path('powershell.exe'),['-NoProfile','-NonInteractive','-File',str(capture_helper),
                            '-OwnedPid',str(child.pid),'-ExpectedExe',str(exe),'-OutputDir',str(folder.resolve())],
                            env,folder/'owned-capture.log',remain)
                    break
                time.sleep(.1)
            code=guarded_wait(child,started+timeout)
            return code,dict(owned_capture_status(folder,child.pid),launched_pid=child.pid)
        finally:
            if child.poll() is None:
                child.kill();child.wait()


def run_with_pid(exe,args,env,log_path,timeout):
    with log_path.open('xb') as log:
        if low_memory(1200):
            log.write(b'memory pressure before launch\n')
            return 'memory-pressure-before-launch',None
        child=subprocess.Popen([str(exe),*args],env=env,stdout=log,stderr=subprocess.STDOUT)
        try:
            return guarded_wait(child,time.monotonic()+timeout),child.pid
        finally:
            if child.poll() is None:
                child.kill();child.wait()


def run(exe,args,env,log_path,timeout):
    return run_with_pid(exe,args,env,log_path,timeout)[0]


def hybrid_fields(folder,head,native_result,owned,hcode):
    hp,ht=capture_status(head/'capture.png',head/'tree.json',hcode)
    hlog=(head/'headless.log').read_text(encoding='utf-8',errors='replace')
    hsemantic=ht and surface_semantics(head/'tree.json') and 'qualification.view Unknown' in hlog
    hbytes=surface_matches(head/'surface.rgba')
    actual_bytes=surface_matches(folder/'surface.rgba')
    changed_bytes=surface_matches(folder/'surface-updated.rgba',updated=True)
    context=native_result=='gpu-observed' and actual_bytes and changed_bytes and hbytes and hsemantic
    return dict(hybrid_headless_exit=hcode,hybrid_headless_capture=hp,hybrid_headless_tree=ht,
                hybrid_headless_semantic_image=hsemantic,hybrid_headless_cpu_bytes=hbytes,
                hybrid_native_cpu_bytes=actual_bytes,hybrid_native_cpu_updated_bytes=changed_bytes,
                hybrid_native_semantic_updated=owned['tile_semantic_updated'],hybrid_native_tile_match=owned['tile_match'],
                hybrid_context='composition-observed' if context and owned['tile_match'] and owned['tile_semantic_updated'] else
                               'coexistence-evidence-no-native-tile' if context else 'unproven',
                hybrid_headless_artifacts='../headless-hybrid')

def main():
    """Exit 0 only when every selected scene/mode ran with a non-failing native verdict; else 1."""
    parser = argparse.ArgumentParser(description=__doc__, epilog='exit status: 0 only if every selected scene/mode finished with a native verdict other than failed, unproven or unexpected-path; 1 if any did, or the run stopped early (memory pressure) leaving coordinates missing.')
    parser.add_argument('--exe', type=Path, required=True)
    parser.add_argument('--out', type=Path, required=True, help='new task-owned directory')
    parser.add_argument('--id', action='append', help='catalog ID (repeat for scenes)')
    parser.add_argument('--all',action='store_true',help='all exact catalog IDs')
    parser.add_argument('--all-states',action='store_true',help='include all registered variants, without duplicate primary')
    parser.add_argument('--state', help='one exact registered variant; requires one --id')
    parser.add_argument('--mode', choices=MODES, action='append', required=True)
    parser.add_argument('--theme', choices=('dark', 'light'), default='dark')
    parser.add_argument('--size', default='1280x800')
    parser.add_argument('--timeout', type=int, default=60)
    parser.add_argument('--seconds',type=int,help='native dwell after readiness; default CPU/GPU/hybrid2, Auto5, capture12')
    parser.add_argument('--capture-owned',action='store_true',help='Windows: read only exact owned HWND UIA and PrintWindow')
    parser.add_argument('--native', action='store_true', required=True, help='consent to real owned windows')
    args = parser.parse_args()
    if args.capture_owned and platform.system()!='Windows': parser.error('owned capture requires Windows')
    exe = args.exe.resolve(strict=True)
    rows = {r['id']: r for r in catalog(ROOT / 'crates/xtask/catalog.tsv')}
    states = state_scenes(list(rows.values()), ROOT / 'crates/sync_labs_ui_rune/examples/vitrine.rs')
    try:
        selected = select_scenes(list(rows.values()),states,args.id,args.all,args.state,args.all_states)
    except ValueError as err:
        parser.error(str(err))
    if len(set(args.mode)) != len(args.mode) or args.timeout < 1 or (args.seconds is not None and not 1<=args.seconds<=15):
        parser.error('invalid mode / bounds')
    args.out.mkdir(parents=True, exist_ok=False)
    override_names = ('SYNC_UI_QUALIFICATION_MODE','SYNC_UI_QUALIFICATION_HYBRID_HEADLESS','SYNC_UI_QUALIFICATION_SURFACE_OUT','SYNC_UI_QUALIFICATION_SURFACE_UPDATED_OUT',
                      'SYNC_UI_QUALIFICATION_SECONDS','RUNE_CPU_FIRST','RUNE_GPU_BACKEND','WGPU_ADAPTER_NAME','WGPU_BACKEND',
                      'RUNE_REDUCE_TRANSPARENCY','RUNE_REDUCE_MOTION','WGPU_POWER_PREF','SYNC_UI_QUALIFICATION_GPU')
    override_presence = {name:name in os.environ for name in override_names}
    env = dict(os.environ, RUNE_MARKS='1')
    for name in ('RUNE_CPU_FIRST','SYNC_UI_QUALIFICATION_MODE','SYNC_UI_QUALIFICATION_HYBRID_HEADLESS',
                 'SYNC_UI_QUALIFICATION_SURFACE_OUT','SYNC_UI_QUALIFICATION_SURFACE_UPDATED_OUT','SYNC_UI_QUALIFICATION_SECONDS'):
        env.pop(name,None)
    head_env = dict(env)
    head_env.pop('SYNC_UI_QUALIFICATION_MODE', None)
    scene_list = args.out / 'scenes.log'
    if run(exe, ['--list-scenes'], head_env, scene_list, args.timeout) != 0:
        raise RuntimeError('scene enumeration failed')
    names = set(scene_list.read_text(encoding='utf-8', errors='replace').splitlines())
    if any(n not in names for variants in states.values() for n in variants):
        raise RuntimeError('compiled scene list does not match registered states')
    with exe.open('rb') as binary:
        digest = hashlib.file_digest(binary, 'sha256').hexdigest()
    sources = ['Cargo.lock', 'crates/xtask/catalog.tsv', 'crates/xtask/catalog-last-id.txt', 'crates/sync_labs_ui_rune/examples/vitrine.rs',
               'tools/qualification/qualify.py']
    fingerprints = {name:hashlib.sha256((ROOT/name).read_bytes()).hexdigest() for name in sources}
    provenance = dict(exe_sha256=digest, platform=platform.platform(), source_sha256=fingerprints, override_presence=override_presence,
                      effective_cpu_first_override=False,
                      tree=subprocess.check_output(['git','rev-parse','HEAD'], cwd=ROOT, text=True).strip(),
                      args={k:str(v) for k,v in vars(args).items()})
    (args.out/'provenance.json').write_text(json.dumps(provenance, indent=2), encoding='utf-8')
    bad=0
    for i,scene in selected:
        scene_root=args.out/f'{i}-{scene}'
        scene_root.mkdir()
        # One independent headless normal capture for this scene/theme/layout, never repeated per backend.
        head=scene_root/'headless'
        head.mkdir()
        snap,tree=head/'capture.png',head/'tree.json'
        head_code=run(exe,['--scene',scene,'--size',args.size,'--theme',args.theme,'--snap',str(snap.resolve()),
                           '--tree',str(tree.resolve()),'--settle'],head_env,head/'headless.log',args.timeout)
        valid_png,valid_tree=capture_status(snap,tree,head_code)
        if str(head_code).startswith('memory-pressure'):
            print('stopped: memory pressure during headless capture',flush=True);return 1
        hybrid_head=None
        if 'hybrid' in args.mode:
            hybrid_head=scene_root/'headless-hybrid'
            hybrid_head.mkdir()
            hsnap,htree=hybrid_head/'capture.png',hybrid_head/'tree.json'
            henv=dict(head_env,SYNC_UI_QUALIFICATION_HYBRID_HEADLESS='1',
                      SYNC_UI_QUALIFICATION_SURFACE_OUT=str((hybrid_head/'surface.rgba').resolve()))
            hcode=run(exe,['--scene',scene,'--size',args.size,'--theme',args.theme,'--snap',str(hsnap.resolve()),
                           '--tree',str(htree.resolve()),'--settle'],henv,hybrid_head/'headless.log',args.timeout)
            if str(hcode).startswith('memory-pressure'):
                print('stopped: memory pressure during hybrid headless capture',flush=True);return 1
        for mode in args.mode:
            folder=scene_root/mode
            folder.mkdir()
            dwell=args.seconds or (12 if args.capture_owned else 5 if mode=='auto' else 2)
            native_env=dict(env,SYNC_UI_QUALIFICATION_MODE=mode,SYNC_UI_QUALIFICATION_SECONDS=str(dwell))
            if mode=='hybrid':
                native_env['SYNC_UI_QUALIFICATION_SURFACE_OUT']=str((folder/'surface.rgba').resolve())
                native_env['SYNC_UI_QUALIFICATION_SURFACE_UPDATED_OUT']=str((folder/'surface-updated.rgba').resolve())
            log=folder/'native.log'
            code,owned=native_run(exe,['--scene',scene,'--size',args.size,'--theme',args.theme],
                                  native_env,folder,args.timeout,args.capture_owned,mode)
            native_log=log.read_text(encoding='utf-8',errors='replace')
            native_result=verdict('gpu' if mode=='hybrid' else mode,native_log,code,
                                  'qualification.ready' in native_log and 'qualification.end' in native_log and
                                  owned['launched_pid'] is not None and pid_from_log(native_log)==owned['launched_pid'])
            result=dict(id=i,scene=scene,mode=mode,theme=args.theme,size=args.size,dwell_seconds=dwell,
                        native_exit=code,native_observation=native_result,launched_pid=owned['launched_pid'],
                        headless_exit=head_code,headless_capture=valid_png,headless_tree=valid_tree,
                        headless_artifacts='../headless',checker='unproven',replay='unproven',
                        native_pixels=owned['pixels'],os_ax=owned['uia'],qualification='unproven')
            if mode=='hybrid':
                result.update(hybrid_fields(folder,hybrid_head,native_result,owned,hcode))
            (folder/'result.json').write_text(json.dumps(result,indent=2),encoding='utf-8')
            print(json.dumps(result),flush=True)
            bad+=native_result in BAD_VERDICTS
            if str(code).startswith('memory-pressure'):
                print('stopped: memory pressure during native probe',flush=True);return 1
    if bad: print(f'{bad} failed/unproven coordinate(s)',file=sys.stderr)
    return 1 if bad else 0

if __name__ == '__main__':
    if len(sys.argv) == 3 and sys.argv[1] == '--ledger':
        rows = ledger()
        with Path(sys.argv[2]).open('x', encoding='utf-8', newline='') as stream:
            writer = csv.DictWriter(stream, fieldnames=list(rows[0]), delimiter='\t')
            writer.writeheader()
            writer.writerows(rows)
    else:
        sys.exit(main())
