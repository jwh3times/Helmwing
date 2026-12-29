import json,tempfile,unittest
from pathlib import Path
from tools.policy import check_direct,verify_vendor,toml,load,digest

class Policy(unittest.TestCase):
    def test_new_crate_and_feature_drift(self):
        m=toml('Cargo.toml')
        r=load('security/approved.json')
        check_direct(m,r)
        m['dependencies']['extra']='1'
        with self.assertRaises(SystemExit):check_direct(m,r)
        del m['dependencies']['extra']
        m['dependencies']['serde']['features'].append('rc')
        with self.assertRaises(SystemExit):check_direct(m,r)
    def test_tampered_vendor(self):
        with tempfile.TemporaryDirectory() as tmp:
            root=Path(tmp)
            d=root/'demo'
            d.mkdir()
            f=d/'Cargo.toml'
            f.write_text('[package]\nversion="1.0.0"')
            lock={'demo':{'version':'1.0.0','checksum':'abc'}}
            (d/'.cargo-checksum.json').write_text(json.dumps(dict(package='abc',files={'Cargo.toml':digest(f)})))
            verify_vendor(root,lock)
            f.write_text('[package]\nversion="1.0.0"\n')
            with self.assertRaises(SystemExit):verify_vendor(root,lock)
