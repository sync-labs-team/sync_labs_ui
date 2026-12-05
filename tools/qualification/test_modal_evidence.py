import unittest,tempfile,pathlib,json
import modal_evidence as m
class ModalTests(unittest.TestCase):
    def test_strict_modal(self):
        tile={'key':m.KEY,'role':'img','label':'CPU two-color tile','inert':True,'rect':[0,0,64,24]};dialog={'key':'palette','role':'dialog','inert':False}
        tree={'elements':[tile,dialog],'accessibility':{'children':[{'key':'palette','role':'dialog','states':['modal']}]}}
        self.assertIsNotNone(m.modal_isolation(tree));tile['inert']=False;self.assertIsNone(m.modal_isolation(tree));tile['inert']=True
        tree['accessibility']['children'][0]['states']=[];self.assertIsNone(m.modal_isolation(tree))
        tree['accessibility']['children'][0]['states']=['modal'];tree['accessibility']['children'].append({'key':m.KEY,'role':'image'});self.assertIsNone(m.modal_isolation(tree))
    def test_result_hash_mismatch_rejected(self):
        with tempfile.TemporaryDirectory() as tmp:
            root=pathlib.Path(tmp);(root/'result.json').write_text('{}');index={'schema':1,'runs':[{}],'states':[{'hybrid_attempts':[{'hybrid_context':'unproven','run_index':0,'relative_result':'result.json','artifact_hashes':{'result':'0'*64}}]}]}
            with self.assertRaises(ValueError):m.derive(index,[root])
if __name__=='__main__':unittest.main()
