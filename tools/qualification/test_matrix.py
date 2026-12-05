import tempfile
import unittest
import json
from pathlib import Path
import matrix

class MatrixTests(unittest.TestCase):
    def test_report_classification_is_not_universal_pass(self):
        report={'status':'done','summary':{'blocking':False},'matrix':{'coverage_warning':'low coverage: s1'},
                'failures':[], 'indeterminate':[], 'warnings':[{'scene':'s1'}], 'observing':[{'scene':'s1','verdict':'indeterminate'}]}
        self.assertEqual(matrix.scene_report(report,'s1')['warnings'],1)
        self.assertTrue(matrix.scene_report(report,'s1')['low_coverage'])
        self.assertEqual(matrix.scene_report(report,'s1')['observing'],1)
        self.assertEqual(matrix.scene_report(report,'s2')['observing'],0)
        self.assertEqual(matrix.scene_report(report,'s2')['status'],'report-only')
    def test_missing_capture_stays_missing(self):
        with tempfile.TemporaryDirectory() as d:
            self.assertEqual(matrix.capture_pair(Path(d),'s1-dark-1280x800')['status'],'missing')
    def test_malformed_capture_not_evidence(self):
        with tempfile.TemporaryDirectory() as d:
            root=Path(d); (root/'s1.png').write_bytes(b'invalid'); (root/'s1.json').write_text('{}')
            self.assertEqual(matrix.capture_pair(root,'s1')['status'],'invalid')
    def test_source_test_index(self):
        root=Path(__file__).resolve().parents[2]
        rows=matrix.qualify.catalog(root/'crates/xtask/catalog.tsv')
        refs=matrix.component_test_refs(root,rows,[])
        self.assertEqual(set(refs),{r['id'] for r in rows})
        self.assertTrue(refs['01'])
        self.assertTrue(all(t['status']=='source-reference-only' for t in refs['01']))
    def test_utf16_log_pass_names(self):
        with tempfile.TemporaryDirectory() as d:
            p=Path(d)/'ci.log';p.write_text('test module::specific_test ... ok\n',encoding='utf-16')
            self.assertEqual(matrix.passed_names([p])['specific_test'],1)
    def test_reject_noncanonical_revision(self):
        with self.assertRaises(ValueError): matrix.require_revision('main')

if __name__ == '__main__': unittest.main()
