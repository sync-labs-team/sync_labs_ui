import unittest, tempfile, json
from pathlib import Path
import summarize

class SummaryTests(unittest.TestCase):
    def test_mismatch_never_mixes_evidence(self):
        with tempfile.TemporaryDirectory() as d:
            p=Path(d);(p/'provenance.json').write_text(json.dumps({'tree':'a'*40,'exe_sha256':'b'*64}))
            with self.assertRaises(ValueError):summarize.read_run(p,'c'*40,'b'*64)
    def test_owned_result_mismatch_rejected(self):
        with tempfile.TemporaryDirectory() as d:
            p=Path(d);(p/'provenance.json').write_text(json.dumps({'tree':'a'*40,'exe_sha256':'b'*64}))
            scene=p/'01-v2-01-button';head=scene/'headless';folder=scene/'gpu';head.mkdir(parents=True);folder.mkdir()
            (folder/'native.log').write_text('qualification.pid 101\nqualification.ready\nqualification.view Gpu\nqualification.end '+json.dumps({'marks':['frame.first.presented','frame.first.gpu_done','gpu.device']}))
            r={'id':'01','scene':'v2-01-button','mode':'gpu','theme':'dark','size':'1280x800','launched_pid':101,'native_exit':0,'native_observation':'gpu-observed','headless_artifacts':'../headless','headless_exit':1,'headless_capture':False,'headless_tree':False,'native_pixels':'owned-printwindow-nonuniform','os_ax':'unproven'}
            (folder/'result.json').write_text(json.dumps(r))
            with self.assertRaises(ValueError):summarize.read_run(p,'a'*40,'b'*64)
    def test_hybrid_stale_context_rejected(self):
        import qualify,struct
        with tempfile.TemporaryDirectory() as d:
            p=Path(d);(p/'provenance.json').write_text(json.dumps({'tree':'a'*40,'exe_sha256':'b'*64}))
            scene=p/'01-v2-01-button';head=scene/'headless';hy=scene/'headless-hybrid';folder=scene/'hybrid'
            for x in (head,hy,folder):x.mkdir(parents=True)
            (folder/'native.log').write_text('qualification.pid 101\nqualification.ready\nqualification.view Gpu\nqualification.end '+json.dumps({'marks':['frame.first.presented','frame.first.gpu_done','gpu.device']}))
            (folder/'surface.rgba').write_bytes(qualify.expected_surface());(folder/'surface-updated.rgba').write_bytes(qualify.expected_surface(True))
            (hy/'surface.rgba').write_bytes(qualify.expected_surface());(hy/'headless.log').write_text('qualification.view Unknown')
            # Structural headless PNG fixture: capture_status checks the header; independent checker owns pixel validation.
            (hy/'capture.png').write_bytes(b'\x89PNG\r\n\x1a\n'+b'\0\0\0\rIHDR'+struct.pack('>II',64,24))
            (hy/'tree.json').write_text(json.dumps({'accessibility':{'children':[{'role':'image','key':'qualification-cpu-surface','name':'CPU two-color tile'}]},'elements':[{'role':'img','key':'qualification-cpu-surface'}]}))
            r={'id':'01','scene':'v2-01-button','mode':'hybrid','theme':'dark','size':'1280x800','launched_pid':101,'native_exit':0,'native_observation':'gpu-observed','headless_artifacts':'../headless','headless_exit':1,'headless_capture':False,'headless_tree':False,'native_pixels':'unproven','os_ax':'unproven'}
            r.update(qualify.hybrid_fields(folder,hy,'gpu-observed',qualify.owned_capture_status(folder,101),0));q=folder/'result.json';q.write_text(json.dumps(r));self.assertEqual(len(summarize.read_run(p,'a'*40,'b'*64)[1]),1)
            r['hybrid_context']='composition-observed';q.write_text(json.dumps(r))
            with self.assertRaises(ValueError):summarize.read_run(p,'a'*40,'b'*64)
    def test_key_and_verdict(self):
        r={'id':'01','scene':'v2-01-button','mode':'cpu','theme':'dark','size':'1280x800'}
        self.assertEqual(summarize.case_key(r),('01','v2-01-button','dark','1280x800','cpu'))
        with self.assertRaises(ValueError):summarize.case_key(dict(r,mode='unknown'))
    def test_missing_case_explicit(self):
        row=summarize.state_summary('01','v2-01-button','dark','1280x800',{})
        self.assertEqual(row['cpu'],'unproven');self.assertEqual(row['hybrid'],'unproven')

if __name__=='__main__':unittest.main()
