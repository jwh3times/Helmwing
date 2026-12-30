"""Exercise the real CLI on disposable, independently committed checkouts."""
import json, os, subprocess, tempfile, time, unittest
from pathlib import Path
from demo import Session,git
from fixture.setup import write

class IncrementC(unittest.TestCase):
    def setUp(self):
        temp=tempfile.TemporaryDirectory(prefix='HW recovery β ')
        self.addCleanup(temp.cleanup)
        self.s=s=Session(Path(temp.name)/'lab')
        self.dir=s.cwd/'.local/changes/HW-042'
        self.ws=s.cwd/'workspace.json'
        s.fix()
        s.call('plan','--confirm')
        s.complete()
    def adapt(self,name,code):
        spec=json.loads(self.ws.read_bytes())
        next(x for x in spec['checks'] if x['id']==name).update(harnessRevision='exit-only',args=['-I','-c',code])
        write(self.ws,spec)
    def reject(self,code,exitcode,*args):
        p=subprocess.run(self.s.cmd(*args),capture_output=True,cwd=self.s.cwd,stdin=subprocess.DEVNULL,timeout=45)
        self.assertEqual(p.returncode,exitcode,p.stdout+p.stderr)
        e=json.loads(p.stderr)
        self.assertEqual(e['code'],code,e)
        self.assertEqual(e['exit'],exitcode)
        self.assertEqual(e['changeId'],'HW-042')
        self.assertTrue(e['nextAction'])
        return p
    def test_grant_exact_single_use(self):
        s=self.s
        token=s.token()
        s.call('verify','--authorize','--trust',token)
        self.assertEqual(json.loads(s.call('history'))['attempts'],[])
        self.reject('TRUST_REQUIRED',3,'verify','--non-interactive','--check','allow-other')
        self.reject('TRUST_REQUIRED',3,'verify','--non-interactive','--capture-logs')
        s.call('verify','--non-interactive','--json')
        self.reject('TRUST_REQUIRED',3,'verify','--non-interactive')
        s.call('verify','--authorize','--trust',s.token())
        self.adapt('web-action','raise SystemExit(1)')
        self.reject('TRUST_REQUIRED',3,'verify','--non-interactive')
        s.status(2)
    def test_private_capture_cleanup_and_changed_inventory(self):
        s=self.s
        self.adapt('web-action','import sys;print("TOPSECRET"*12000);print("sensitive",file=sys.stderr)')
        s.verify()
        self.assertFalse(list(self.dir.glob('capture-*')))
        args=['--check','web-action','--capture-logs']
        self.reject('TRUST_REQUIRED',3,'verify',*args,'--trust',s.token('--check','web-action'))
        s.verify(*args)
        log=next(self.dir.glob('capture-*-stdout.log'))
        self.assertEqual(log.stat().st_size,65536)
        self.assertIn(b'TOPSECRET',log.read_bytes())
        for text in [s.call('history'),s.call('report','--dry-run'),s.call('status','--json')]:
            for leak in ('TOPSECRET','sensitive',str(s.root)):
                self.assertNotIn(leak,text)
        preview=json.loads(s.call('cleanup','--dry-run'))
        self.assertTrue(log.exists())
        s.call('status','--timings')
        self.reject('CLEANUP_CHANGED',3,'cleanup','--apply',preview['confirmationToken'])
        self.assertTrue(log.exists())
        keep=self.dir/'keep.txt'
        keep.write_text('manual')
        m=json.loads(s.call('cleanup'))
        self.assertEqual(len(m['files']),3)
        self.reject('INVALID_INPUT',3,'cleanup','--apply',m['confirmationToken'],'--non-interactive')
        s.call('cleanup','--apply',m['confirmationToken'])
        self.assertFalse(log.exists())
        s.status(0)
        before={f:f.read_bytes() for f in (self.ws,s.cwd/'HW-042.md',s.cwd/'plans/HW-042.json',s.cwd/'.local/bindings.json',s.api/'api.py',keep)}
        s.save('before')
        p=json.loads(s.call('cleanup','--include-history'))
        s.call('cleanup','--include-history','--apply',p['confirmationToken'])
        self.assertTrue((s.root/'before.html').is_file())
        self.assertEqual(before,{f:f.read_bytes() for f in before})
        self.assertFalse(list(self.dir.glob('*.json')))
        s.status(3)
    def test_history_failure_precedence_and_retry(self):
        s=self.s
        self.adapt('allow-other','raise SystemExit(1)')
        self.adapt('authorization','raise SystemExit(7)')
        p=self.reject('UNEXPECTED_EXIT',4,'verify','--json','--trust',s.token())
        self.assertEqual(json.loads(p.stdout)['decision'],'blocked')
        self.assertEqual(json.loads(p.stderr)['check'],'authorization')
        self.adapt('authorization','pass')
        s.verify('--retry',rc=1)
        rows=json.loads(s.call('history'))['attempts']
        self.assertEqual([x['check'] for x in rows].count('allow-other'),1)
        self.assertEqual([x['status'] for x in rows if x['check']=='authorization'],['inconclusive','passed'])
    def test_packet_preview_preserves_active_credit(self):
        s=self.s
        s.verify()
        old=s.plan()['progress']
        pkt=s.packet('transfers-api','--dry-run')
        self.assertEqual(pkt['packetId'],'PREVIEW-NOT-ISSUED')
        self.assertEqual(old,s.plan()['progress'])
        self.assertEqual(s.status(0)['snapshotId'],json.loads(s.call('report','--dry-run','--json'))['snapshotId'])
    def test_lost_head_and_interrupted_cleanup_fail_closed(self):
        s=self.s
        s.verify()
        sorted(self.dir.glob('*.json'))[-1].unlink()
        self.reject('STATE_CORRUPT',4,'status')
        (self.dir/'purge-in-progress').write_bytes(b'Helmwing cleanup v1')
        self.reject('CLEANUP_PENDING',4,'verify','--dry-run')
        m=json.loads(s.call('cleanup','--include-history'))
        s.call('cleanup','--include-history','--apply',m['confirmationToken'])
        s.status(3)
    @unittest.skipUnless(os.name=='posix','Unix symlink test')
    def test_cleanup_rejects_link(self):
        link=self.dir/'capture-123-stdout.log'
        link.symlink_to(self.ws)
        self.reject('UNSAFE_ENTRY',3,'cleanup')
        self.assertTrue(self.ws.is_file())
    def test_concurrent_writer_forced_termination_and_restart(self):
        s=self.s
        self.adapt('authorization','from pathlib import Path;import time;Path("../running").touch();time.sleep(20)')
        with subprocess.Popen(s.cmd('verify','--trust',s.token()),cwd=s.cwd,stdout=subprocess.PIPE,stderr=subprocess.PIPE) as proc:
            try:
                for _ in range(250):
                    if (s.root/'running').exists():break
                    time.sleep(.05)
                self.assertTrue((s.root/'running').exists())
                self.reject('LOCK_BUSY',4,'cleanup')
            finally:
                proc.kill()
                proc.communicate(timeout=25)
        time.sleep(.3)
        (self.dir/'pending-111-222').write_bytes(b'{"broken":')
        self.assertEqual([x['reason'] for x in json.loads(s.call('history'))['attempts']][-1],'RUN_INTERRUPTED')
        self.assertEqual([x['check'] for x in s.status(2)['results'] if x['status']=='passed'],['allow-other'])
        self.adapt('authorization','pass')
        s.verify('--retry')
        attempts=json.loads(s.call('history'))['attempts']
        self.assertEqual([r['check'] for r in attempts].count('allow-other'),1)
        self.assertEqual(len(attempts),5)
        self.assertIn('pending-111-222',s.call('cleanup'))
    def test_missing_root_and_parse_failure(self):
        s=self.s
        self.reject('INVALID_INPUT',3,'status','--unknown')
        s.api.rename(s.root/'missing')
        self.reject('ROOT_MISSING',3,'status')
