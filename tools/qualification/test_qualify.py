import unittest
from pathlib import Path
import qualify

class QualificationTests(unittest.TestCase):
    def test_catalog(self):
        rows = qualify.catalog(Path(__file__).resolve().parents[2] / 'crates/xtask/catalog.tsv')
        self.assertEqual(len(rows), qualify.declared_last_id(qualify.ROOT/'crates/xtask/catalog.tsv')+1)
        self.assertEqual(len({r['id'] for r in rows}), len(rows))
        self.assertEqual(len({r['scene'] for r in rows}), len(rows))
    def test_catalog_rejects_missing_declared_tail_and_duplicates(self):
        import tempfile
        source = (qualify.ROOT / 'crates/xtask/catalog.tsv').read_text(encoding='utf-8')
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            path = root / 'catalog.tsv'
            last = len(source.splitlines())-2
            (root / 'catalog-last-id.txt').write_text(f'{last+1}\n', encoding='utf8')
            path.write_text(source, encoding='utf8')
            with self.assertRaises(ValueError):
                qualify.catalog(path)
            (root / 'catalog-last-id.txt').write_text(f'{last}\n', encoding='utf8')
            lines = source.splitlines()
            path.write_text('\n'.join(lines[:-1] + [lines[-2]])+'\n', encoding='utf8')
            with self.assertRaises(ValueError):
                qualify.catalog(path)
    def test_catalog_states(self):
        root = Path(__file__).resolve().parents[2]
        rows = qualify.catalog(root / 'crates/xtask/catalog.tsv')
        states = qualify.state_scenes(rows, root / 'crates/sync_labs_ui_rune/examples/vitrine.rs')
        self.assertEqual(len(states), len(rows))
        self.assertTrue(all(rows[i]['scene'] in states[rows[i]['id']] for i in range(len(rows))))
        self.assertGreater(sum(map(len, states.values())), len(rows))
    def test_select_scene_union(self):
        rows = qualify.catalog(qualify.ROOT/'crates/xtask/catalog.tsv')
        states = qualify.state_scenes(rows,qualify.ROOT/'crates/sync_labs_ui_rune/examples/vitrine.rs')
        chosen = qualify.select_scenes(rows,states,None,True,None,True)
        self.assertEqual(len(chosen),sum(map(len,states.values())))
        self.assertEqual(len({s for _,s in chosen}),len(chosen))
        self.assertEqual(len(qualify.select_scenes(rows,states,None,True,None,False)),len(rows))
        with self.assertRaises(ValueError): qualify.select_scenes(rows,states,['01','01'],False,None,False)
    def test_ledger_unproven(self):
        rows = qualify.ledger()
        self.assertEqual(len(rows),qualify.declared_last_id(qualify.ROOT/'crates/xtask/catalog.tsv')+1)
        self.assertTrue(all(r['native_cpu']=='unproven' and r['checker']=='unproven' and r['human_approval']=='unproven' for r in rows))
    def test_hybrid_ax_schema(self):
        import tempfile,json
        with tempfile.TemporaryDirectory() as tmp:
            p=Path(tmp)/'tree.json'
            p.write_text(json.dumps({'accessibility':{'children':[{'key':'qualification-cpu-surface','role':'image','name':'CPU two-color tile'}]}, 'elements':[{'key':'qualification-cpu-surface','role':'img'}]}))
            self.assertTrue(qualify.surface_semantics(p))
    def test_hybrid_surface_requires_exact_bytes(self):
        import tempfile
        with tempfile.TemporaryDirectory() as tmp:
            p=Path(tmp)/'surface.rgba'
            expected=qualify.expected_surface()
            self.assertEqual(len(expected),64*24*4)
            self.assertEqual(expected[:4],bytes([21,25,31,255]))
            self.assertEqual(expected[(4*64+8)*4:(4*64+8)*4+4],bytes([68,181,170,255]))
            p.write_bytes(expected)
            self.assertTrue(qualify.surface_matches(p))
            self.assertFalse(qualify.surface_matches(p,updated=True))
            self.assertNotEqual(qualify.expected_surface(updated=True),expected)
            p.write_bytes(qualify.expected_surface(updated=True))
            self.assertTrue(qualify.surface_matches(p,updated=True))
            p.write_bytes(expected[:-1]+b'0')
            self.assertFalse(qualify.surface_matches(p))
            self.assertFalse(qualify.surface_matches(Path(tmp)/'missing.rgba'))
    def test_owned_png_recomputes_sample_colors(self):
        import tempfile,struct,zlib
        def chunk(tag,data):return struct.pack('>I',len(data))+tag+data+struct.pack('>I',zlib.crc32(tag+data)&0xffffffff)
        def png(raw):
            rows=b''.join(b'\0'+raw[y*64*3:(y+1)*64*3] for y in range(24))
            return b'\x89PNG\r\n\x1a\n'+chunk(b'IHDR',struct.pack('>IIBBBBB',64,24,8,2,0,0,0))+chunk(b'IDAT',zlib.compress(rows))+chunk(b'IEND',b'')
        with tempfile.TemporaryDirectory() as tmp:
            p=Path(tmp)/'tile.png';rgba=qualify.expected_surface(True);rgb=bytes(c for i,c in enumerate(rgba) if i%4!=3);p.write_bytes(png(rgb))
            self.assertEqual(qualify.inspect_owned_png(p,{'width':64,'height':24,'dpi':96}),('owned-printwindow-nonuniform',True))
            p.write_bytes(png(bytes([255])*64*24*3))
            self.assertEqual(qualify.inspect_owned_png(p,{'width':64,'height':24,'dpi':96}),('owned-printwindow-uniform-unreliable',False))
    def test_pressure_skips_launch(self):
        import tempfile
        from unittest.mock import patch
        with tempfile.TemporaryDirectory() as tmp:
            with patch.object(qualify,'available_memory_mib',return_value=900), patch.object(qualify.subprocess,'Popen') as spawn:
                code=qualify.run(Path('not-an-exe'),[],{},Path(tmp)/'log',3)
                self.assertEqual(code,'memory-pressure-before-launch')
                spawn.assert_not_called()
    def test_owned_capture_guard(self):
        import tempfile, json
        with tempfile.TemporaryDirectory() as tmp:
            root=Path(tmp); (root/'owned-window.json').write_text(json.dumps({'pid':17,'hwnd':3,'uia':'owned-tree-observed','nodes':[{'role':'ControlType.Button','name':'Fixture'}],'pixels':'owned-printwindow-nonuniform'}))
            self.assertEqual(qualify.owned_capture_status(root,18)['uia'],'unproven')
            self.assertEqual(qualify.owned_capture_status(root,17)['uia'],'owned-tree-observed')
            self.assertEqual(qualify.owned_capture_status(root,17)['pixels'],'unproven')
    def test_capture_failure(self):
        import tempfile
        with tempfile.TemporaryDirectory() as tmp:
            png, tree = Path(tmp)/'a.png', Path(tmp)/'a.json'
            png.write_bytes(b'not png')
            tree.write_text('{}')
            self.assertEqual(qualify.capture_status(png,tree,0),(False,False))
            self.assertEqual(qualify.capture_status(png,tree,1),(False,False))
    def test_failed_or_incomplete(self):
        self.assertEqual(qualify.verdict('gpu','qualification.end malformed',0,True),'unproven')
        self.assertEqual(qualify.verdict('gpu','qualification.end malformed','timeout',True),'failed')
    def test_backend(self):
        def log(views, marks):
            import json
            return '\n'.join(['qualification.view '+v for v in views] + ['qualification.end '+json.dumps({'marks': marks})])
        cm = ['frame.first.cpu','frame.first.presented']
        gm = ['gpu.device','frame.first.gpu_done','frame.first.presented']
        cpu = log(['Cpu'], cm)
        gpu = log(['Gpu'], gm)
        self.assertEqual(qualify.verdict('cpu', cpu, 0, True), 'cpu-observed')
        self.assertEqual(qualify.verdict('gpu', gpu, 0, True), 'gpu-observed')
        self.assertEqual(qualify.verdict('auto', log(['Cpu','Gpu'], cm+['gpu.device','frame.first.gpu','gpu.window.handed']), 0, True), 'transition-observed')
        self.assertEqual(qualify.verdict('auto', log(['Cpu'], cm+['gpu.device']), 0, True), 'cpu-observed-no-handover')
        self.assertEqual(qualify.verdict('gpu', cpu, 0, True), 'unexpected-path')
        self.assertEqual(qualify.verdict('gpu', gpu, 1, True), 'failed')
        self.assertEqual(qualify.verdict('gpu', gpu, 0, False), 'unproven')
        self.assertEqual(qualify.verdict('gpu', 'gpu.device', 0, True), 'unproven')
        self.assertEqual(qualify.verdict('auto', log(['Gpu','Cpu'], cm+gm+['gpu.window.handed']), 0, True), 'unproven')

class ExitCodeTests(unittest.TestCase):
    """main() exit code with a synthetic runner: no native window is started."""
    def run_main(self, native_log, code=0, pid=7):
        import sys, tempfile
        from unittest import mock
        def fake_run(exe, args, env, log_path, timeout):
            if args == ['--list-scenes']:
                rows = qualify.catalog(qualify.ROOT/'crates/xtask/catalog.tsv')
                states = qualify.state_scenes(rows, qualify.ROOT/'crates/sync_labs_ui_rune/examples/vitrine.rs')
                log_path.write_text('\n'.join(n for v in states.values() for n in v), encoding='utf-8')
            return 0
        def fake_native(exe, args, env, folder, timeout, capture_owned, mode):
            (folder/'native.log').write_text(native_log, encoding='utf-8')
            return code, {'launched_pid': pid, 'pixels': 'unavailable', 'uia': 'unavailable'}
        with tempfile.TemporaryDirectory() as tmp:
            argv = ['qualify.py', '--exe', sys.executable, '--out', str(Path(tmp)/'out'),
                    '--id', '01', '--mode', 'cpu', '--native']
            with mock.patch.object(qualify, 'run', fake_run), mock.patch.object(qualify, 'native_run', fake_native), \
                 mock.patch.object(sys, 'argv', argv), mock.patch('builtins.print'):
                return qualify.main()
    def test_exit_code(self):
        good = ('qualification.pid 7\nqualification.ready\nqualification.view Cpu\n'
                'qualification.end {"marks":["frame.first.presented","frame.first.cpu"]}\n')
        self.assertEqual(self.run_main(good), 0)
        self.assertEqual(self.run_main(good, code=1), 1)  # failed
        self.assertEqual(self.run_main('qualification.pid 7\n'), 1)  # unproven: observations missing
        self.assertEqual(self.run_main(good, code='memory-pressure'), 1)  # stopped early

if __name__ == '__main__': unittest.main()
