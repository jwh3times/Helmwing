"""Run via python -B -m unittest discover -s tests -v from the project root."""
import json, os, shutil, signal, subprocess, tempfile, time, unittest
from pathlib import Path
from demo import Session, ROOT, BINARY, git
from fixture.setup import write

def read(p):
    return json.loads(p.read_text(encoding='utf8'))

class CLI(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        tmp=tempfile.TemporaryDirectory(prefix='HW path α ')
        cls.addClassCleanup(tmp.cleanup)
        cls.base=Path(tmp.name)
        cls.template=Session(cls.base/'original')
    def setUp(self):
        s=self.s=object.__new__(Session)
        s.root=self.base/self._testMethodName
        shutil.copytree(self.template.root,s.root)
        s.cwd=s.root/'control'
        s.api=s.root/'transfers-api'
        self.plan=s.cwd/'plans/HW-042.json'
        self.spec=s.cwd/'HW-042.md'
        self.workspace=s.cwd/'workspace.json'
        self.bindings=s.cwd/'.local/bindings.json'
        self.history=s.cwd/'.local/changes/HW-042'
    def reject(self,op,*args,reason,rc=3):
        p=subprocess.run(self.s.cmd(op,*args),cwd=self.s.cwd,capture_output=True,encoding='utf8',timeout=30)
        self.assertEqual(p.returncode,rc,p.stdout+p.stderr)
        self.assertIn(reason,json.loads(p.stderr)['error'])
    def adapt(self,code,timeout=6):
        ws=read(self.workspace)
        c=next(x for x in ws['checks'] if x['id']=='deny-self')
        c.update(harnessRevision='exit-only',args=['-I','-c',code],timeoutSeconds=timeout)
        write(self.workspace,ws)
    def test_end_to_end(self):
        s=self.s
        s.status(3)
        s.call('plan','--confirm')
        s.status(2)
        s.verify(rc=1)
        self.assertEqual([r['check'] for r in s.status(1)['results'] if r['status']=='failed'],['deny-self'])
        s.verify('--retry',rc=1)
        s.fix()
        self.assertEqual([r['check'] for r in s.status(2)['results'] if r['status']=='passed'],['web-action'])
        s.complete()
        s.verify('--retry')
        self.assertEqual(next(r['sequence'] for r in s.status(0)['results'] if r['check']=='web-action'),4)
        git(s.api,'checkout','-q','--detach','red')
        s.status(2)
        s.fix()
        s.status(2)
        s.complete()
        s.verify('--retry')
        (s.api/'scratch').touch()
        s.status(2)
        self.reject('verify',reason='DIRTY_INPUT')
        (s.api/'scratch').unlink()
        s.status(2)
        self.spec.write_bytes(self.spec.read_bytes()+b'\nCorrection.\n')
        self.assertTrue(all(x['status']=='stale' for x in s.status(3)['results']))
        self.reject('plan','--confirm',reason='REVISION')
    def test_graph_and_grammar(self):
        s=self.s
        text=self.spec.read_bytes()
        for bad,reason in [(text.replace(b'"version":',b'"version":1,"version":'),'duplicate key'),
                           (text.replace(b'AC-02',b'AC-01'),'duplicate'),
                           (text.replace(b'"intent"',b'"unexpected"'),'required'),
                           (text.replace(b'"version": 1',b'"version": 9'),'version')]:
            self.spec.write_bytes(bad)
            self.reject('plan','--confirm',reason=reason)
        self.spec.write_bytes(text)
        p=read(self.plan)
        p['tasks'][0]['requires']=['T3']
        write(self.plan,p)
        self.reject('plan',reason='T2 -> T3 -> T2')
        p['tasks'][0]['requires']=['X']
        write(self.plan,p)
        self.reject('plan',reason='missing prerequisite')
        p['tasks'][0]['requires']=[]
        p['openIssues']=['Who owns this?']
        write(self.plan,p)
        self.reject('plan','--confirm',reason='OPEN_ISSUES')
        p['openIssues']=[]
        for l in p['links']:
            if 'AC-02' in l['criteria']: l['required']=False
        write(self.plan,p)
        self.reject('plan',reason='COVERAGE_GAP')
    def test_alias_substitution_worktree(self):
        s=self.s
        s.call('plan','--confirm')
        b=read(self.bindings)
        b['roots'][0]['path']=b['roots'][1]['path']
        write(self.bindings,b)
        self.reject('status',reason='ROOT_OVERLAP')
        git(s.api,'worktree','add','-q','--detach',str(s.root/'copy'),'red')
        b['roots'][0]['path']='../copy'
        write(self.bindings,b)
        s.status(3)
        b['roots'][0]['base']='refs/tags/absent'
        write(self.bindings,b)
        self.reject('status',reason='GIT_INPUT')
    def test_consent_and_report(self):
        s=self.s
        self.spec.write_bytes(self.spec.read_bytes().replace(b'Allow a different',b'<img onerror=alert(1)> Allow a different'))
        s.call('plan','--confirm')
        args=['--check','deny-self']
        t=s.token(*args)
        self.reject('verify','--non-interactive',reason='TRUST_REQUIRED')
        self.reject('verify',*args,'--trust',t,'--non-interactive',reason='TRUST_REQUIRED')
        self.adapt('import sys;print("dummy-secret"*100000);sys.stderr.write("private"*200000)')
        self.reject('verify',*args,'--trust',t,reason='TRUST_REQUIRED')
        t=s.token(*args)
        s.call('verify',*args,'--trust',t,rc=2)
        self.reject('verify',*args,'--trust',t,reason='TRUST_REQUIRED')
        html=s.call('report')
        self.assertIn('&lt;img',html)
        for leak in ['<img','<script',str(s.root),'dummy-secret','private','HELMWING_INPUTS']:
            self.assertNotIn(leak,html)
        s.call('report','--out','test.html')
        self.reject('report','--out','test.html',rc=4,reason='IO_ERROR')
        self.assertFalse(list((s.cwd/'.local').glob('inputs-*')))
    def test_errors_and_timeout(self):
        s=self.s
        s.call('plan','--confirm')
        args=['--check','deny-self']
        for code,reason in [('import sys;sys.exit(7)','UNEXPECTED_EXIT'),('import time;time.sleep(12)','TIMEOUT')]:
            self.adapt(code,1)
            self.reject('verify',*args,'--trust',s.token(*args),reason=reason,rc=4)
            self.assertIn(reason,str(s.status(2)))
        b=read(self.bindings)
        b['tools'][0]['executable']=str(s.root/'missing')
        write(self.bindings,b)
        self.reject('verify','--dry-run',reason='TOOL_MISSING')
        if os.name=='posix':
            b['tools'][0]['executable']=str(self.spec)
            write(self.bindings,b)
            s.call("plan","--confirm")
            self.reject('verify',*args,'--trust',s.token(*args),reason='LAUNCH_FAILED',rc=4)
    @unittest.skipUnless(os.name=='posix','Linux process tests')
    def test_descendant_pipe(self):
        s=self.s
        s.call('plan','--confirm')
        self.adapt('import subprocess,sys;p=subprocess.Popen([sys.executable,"-c","import time;time.sleep(15)"]);open("../child","w").write(str(p.pid))')
        args=['--check','deny-self']
        self.reject('verify',*args,'--trust',s.token(*args),reason='OPEN_PIPE',rc=4)
        pid=int((s.root/'child').read_text())
        path=Path('/proc')/str(pid)/'stat'
        self.assertTrue(not path.exists() or path.read_text().split()[2]=='Z')
    @unittest.skipUnless(os.name=='posix','Linux signal tests')
    def test_lock_cancel_kill_recovery(self):
        s=self.s
        s.fix()
        self.adapt('from pathlib import Path;import time;p=Path("../hold");p.exists() and (Path("../started").touch() or time.sleep(15))',20)
        s.call('plan','--confirm')
        s.complete()
        s.verify()
        for sig,reason in [(signal.SIGINT,'CANCELLED'),(signal.SIGKILL,'RUN_INTERRUPTED')]:
            (s.root/'hold').touch()
            args=['--check','deny-self']
            with subprocess.Popen(s.cmd('verify',*args,'--trust',s.token(*args)),cwd=s.cwd,stderr=subprocess.PIPE) as p:
                for _ in range(200):
                    if (s.root/'started').exists(): break
                    time.sleep(.05)
                self.assertTrue((s.root/'started').exists())
                self.reject('plan','--confirm',reason='LOCK_BUSY',rc=4)
                self.reject('preflight',reason='LOCK_BUSY',rc=4)
                p.send_signal(sig)
                p.wait(timeout=6)
            time.sleep(.2)
            self.assertIn(reason,str(s.status(2)))
            (s.root/'hold').unlink()
            (s.root/'started').unlink()
            s.complete()
            s.verify('--retry')
        latest=sorted(self.history.glob('*.json'))[-1]
        self.assertEqual(len(read(latest)['Attempts']),8)
        latest.write_text('{}')
        self.reject('status',reason='STATE_CORRUPT',rc=4)
    def test_init(self):
        path=self.s.root/'other'
        path.mkdir()
        (path/'.gitignore').write_text('keep')
        subprocess.run([BINARY,'init'],cwd=path,check=True,capture_output=True)
        self.assertEqual((path/'.gitignore').read_text(),'keep')
        self.assertTrue((path/'.local/bindings.json').exists())
        subprocess.run([BINARY,'init'],cwd=self.s.cwd,check=True,capture_output=True)


    def test_environment_and_harness_drift(self):
        s=self.s
        s.fix()
        s.call('plan','--confirm')
        s.complete()
        s.verify()
        ws=read(self.workspace)
        ws['checks'][0]['harnessRevision']='new-v2'
        write(self.workspace,ws)
        self.assertEqual([r['check'] for r in s.status(2)['results'] if r['status']=='stale'],[ws['checks'][0]['id']])
        s.complete()
        s.verify('--retry')
        b=read(self.bindings)
        b['environment']='changed'
        write(self.bindings,b)
        self.assertTrue(all(r['status']=='stale' for r in s.status(2)['results']))
    def test_plan_revision_and_multi_criterion(self):
        s=self.s
        p=read(self.plan)
        link=next(x for x in p['links'] if x['check']=='deny-self')
        link['criteria'].append('AC-02')
        write(self.plan,p)
        s.call('plan','--confirm')
        s.verify(rc=1)
        html=s.call('report')
        for a in ('AC-01','AC-02'):
            self.assertIn(a+' · blocked',html)
        link['required']=False
        write(self.plan,p)
        self.reject('plan','--confirm',reason='REVISION')
        p['revision']+=1
        write(self.plan,p)
        s.call('plan','--confirm')
        s.status(2)
        s.complete()
        s.verify()
        self.assertTrue(any(x['status']=='failed' and not x['required'] for x in s.status(0)['results']))
    def test_mid_run_dirtiness(self):
        self.adapt('from pathlib import Path;Path("untracked.txt").touch()')
        s=self.s
        s.call('plan','--confirm')
        args=['--check','deny-self']
        self.reject('verify',*args,'--trust',s.token(*args),reason='INPUT_CHANGED',rc=4)
        (s.api/'untracked.txt').unlink()
        self.assertEqual(next(r['status'] for r in s.status(2)['results'] if r['check']=='deny-self'),'stale')
    def test_preflight_and_freshness(self):
        s=self.s
        self.reject('verify',reason='PLAN_REQUIRED')
        s.call('plan','--confirm')
        token=s.token()
        s.fix()
        self.reject('verify','--trust',token,reason='TRUST_REQUIRED')
        self.reject('verify','--retry','--check','web-action',reason='incompatible')
        self.reject('verify','--check','missing',reason='unknown linked check')
        s.verify('--check','web-action',rc=2)
        m=json.loads(s.call('report','--format','json'))
        self.assertEqual(m['decision'],'review-required')
        self.assertEqual(sum(r['status']=='missing' for r in m['results']),3)
        s.complete()
        s.verify('--retry')
        git(s.api,'tag','-f','red','fixed')
        self.assertEqual(sum(r['status']=='passed' for r in s.status(2)['results']),1)

if __name__=='__main__': unittest.main()
