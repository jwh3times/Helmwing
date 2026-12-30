"""Offline guided demo. Automatic consent only for a brand-new synthetic workspace."""
import json, os, platform, subprocess, sys, tempfile
from pathlib import Path
from fixture.setup import create, git

ROOT=Path(__file__).resolve().parent
BINARY=ROOT/'bin'/('windows-amd64/helmwing.exe' if os.name=='nt' else 'linux-amd64/helmwing')

def prepare():
    if platform.machine().lower() not in ('x86_64','amd64') or platform.system() not in ('Windows','Linux'):
        raise SystemExit("Use a Windows or Linux x64 host.")
    if not os.access(BINARY,os.X_OK) and os.name!='nt':
        BINARY.chmod(BINARY.stat().st_mode | 0o100)

class Session:
    def __init__(self,root,full=False):
        prepare()
        self.root=root
        self.cwd=create(root,full)
        self.api=root/'transfers-api'
    def cmd(self,op,*args):
        return [str(BINARY),op,'HW-042',*args]
    def call(self,op,*args,rc=0):
        p=subprocess.run(self.cmd(op,*args),cwd=self.cwd,encoding='utf8',capture_output=True,timeout=360)
        if p.returncode!=rc:
            raise RuntimeError(f'{op} expected exit {rc}, got {p.returncode}\n{p.stderr}\n{p.stdout}')
        return p.stdout
    def token(self,*args):
        return json.loads(self.call('verify',*args,'--dry-run','--json'))['trustToken']
    def verify(self,*args,rc=0):
        return self.call('verify',*args,'--trust',self.token(*args),rc=rc)
    def status(self,rc):
        return json.loads(self.call('status','--json',rc=rc))
    def save(self,name):
        for fmt in ['json','html']:
            self.call('report','--format',fmt,'--out',str(self.root/(name+'.'+fmt)))
    def fix(self):
        git(self.api,'checkout','-q','--detach','fixed')

    def plan(self):
        return json.loads(self.call('plan','--json'))
    def packet(self,repo,*args):
        return json.loads(self.call('packet','--repo',repo,'--json',*args))
    def complete(self,export=False):
        # Only for this disposable fixture with one task per alias.
        for layer in self.plan()['layers']:
            rows=self.plan()['progress']
            for task in layer:
                row=rows[task]
                if row['state']=='returned': continue
                a=row['repo']
                pkt=self.packet(a)
                if export: (self.root/("packet-v2-"+a+".json")).write_text(json.dumps(pkt,indent=2))
                self.call('record','--repo',a,'--head','HEAD','--contributor','Simulated '+task)
    def returned(self,pkt):
        from datetime import datetime, timezone
        v={k:pkt[k] for k in ('version','workspaceId','changeId','planRevision','packetId','taskId','repo','upstream')}
        v.update(returnId='RET-'+pkt['packetId'],contributor='Simulated contracts engineer',
                 candidate=pkt['base'],questions=[],notes='Reviewed the actor IDs.',
                 time=datetime.now(timezone.utc).strftime('%Y-%m-%dT%H:%M:%SZ'))
        return v
    def manual(self,outcome='passed'):
        from datetime import datetime, timezone
        v=json.loads((ROOT/'examples/HW-042/observation.json').read_text())
        v.update(json.loads(self.call('request','--check','ux-review','--json'))['response'])
        v.update(actor='Simulated reviewer',planRevision=self.plan()['planRevision'],outcome=outcome,
                 time=datetime.now(timezone.utc).strftime('%Y-%m-%dT%H:%M:%SZ'))
        v['inputs']=[r for r in json.loads(self.call('report','--json'))['commits'] if r['alias']=='accounting-web']
        (self.root/'observation.json').write_text(json.dumps(v))
        self.call('record','--observation',str(self.root/'observation.json'))
    def revise(self):
        p=self.cwd/'HW-042.md'
        p.write_text(p.read_text().replace('"revision": 1','"revision": 2').replace('General approval permission','Even a manager’s approval permission'),encoding='utf8')
        p=self.cwd/'plans/HW-042.json'
        plan=json.loads(p.read_text())
        plan.update(revision=2,specRevision=2)
        p.write_text(json.dumps(plan))

def rehearse_recovery(s):
    # A known local fixture is the only place this script grants consent.
    ws=s.cwd/'workspace.json'
    original=ws.read_bytes()
    config=json.loads(original)
    target=next(c for c in config['checks'] if c['id']=='allow-other')
    target['args'].append('--timeout')
    try:
        ws.write_text(json.dumps(config))
        s.verify('--check','allow-other',rc=4)
        timed_out=s.status(2)
        if 'COLLECTOR_TIMEOUT' not in str(timed_out):raise RuntimeError('Timeout missing')
        s.save('inconclusive')
    finally:
        ws.write_bytes(original)
    selection=['--retry','--capture-logs']
    preview=json.loads(s.call('verify',*selection,'--dry-run','--json'))
    if [x['check'] for x in preview['commands']]!=['allow-other']:
        raise RuntimeError('Unexpected retry list')
    s.call('verify',*selection,'--authorize','--trust',preview['trustToken'])
    s.call('verify',*selection,'--non-interactive','--timings')
    s.status(0)
    s.save('resumed')
    history=json.loads(s.call('history','--json'))
    if [r['reason'] for r in history['attempts'][-2:]]!=['CHECK_INCONCLUSIVE','ONCE']:
        raise RuntimeError('Unexpected recovery history')
    (s.root/'history.json').write_text(json.dumps(history,indent=2),encoding='utf8')
    clean=json.loads(s.call('cleanup','--json'))
    if len(clean['files'])!=3:raise RuntimeError('Unexpected private files')
    s.call('cleanup','--apply',clean['confirmationToken'])
    if json.loads(s.call('cleanup'))['files']:raise RuntimeError('Cleanup incomplete')
    s.status(0)
    print('Simulated collector timeout. One authorized retry restored readiness. Temporary logs and timing data removed.')

def configure_output():
    # Redirected Windows output can default to an encoding that cannot name the lab.
    if not sys.stdout.isatty() and hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(encoding="utf-8")

def demo(path):
    configure_output()
    s=Session(path,True)
    print('Created',s.cwd,flush=True)
    setup=json.loads(s.call('preflight','--json'))
    if not setup['setupOk'] or setup['confirmed']:raise RuntimeError('Unexpected pilot setup')
    (path/'preflight.json').write_text(json.dumps(setup,indent=2),encoding='utf8')
    print('Preflight passed. Plan confirmation and evidence are still required.')
    s.call('plan','--confirm')
    pkt=s.packet('shared-contracts')
    (path/'packet-contracts.json').write_text(json.dumps(pkt,indent=2))
    ret=path/'return.json'
    ret.write_text(json.dumps(s.returned(pkt),indent=2))
    s.call('record','--from',str(ret))
    for alias in ['transfers-api','accounting-web','audit-events']:
        (path/('packet-'+alias+'.json')).write_text(json.dumps(s.packet(alias),indent=2))
        s.call('record','--repo',alias,'--head','HEAD','--contributor','Simulated '+alias)
    s.manual()
    print(s.verify(rc=1),flush=True)
    rows=s.status(1)['results']
    if [r['check'] for r in rows if r['status']!='passed']!=['deny-self']:
        raise RuntimeError('Expected exactly one failed assertion')
    s.save('blocked')
    s.call('status','--against',str(path/'blocked.json'),'--json',rc=1)
    s.fix()
    s.call('status','--against',str(path/'blocked.json'),'--json',rc=3)
    print(s.call('status',rc=2),flush=True)
    stale=s.status(2)
    if {r['check'] for r in stale['results'] if r['status']=='stale'}!={'authorization','deny-self','allow-other'}:
        raise RuntimeError('Unexpected invalidation scope')
    s.save('stale')
    s.complete()
    print(s.verify('--retry'),flush=True)
    s.save('ready')
    s.revise()
    s.status(3)
    s.call('plan','--confirm')
    s.call('record','--from',str(ret),rc=3)
    if any(r['status']!='stale' for r in s.status(2)['results']):
        raise RuntimeError('Old evidence retained credit')
    s.save('revised')
    s.complete(export=True)
    s.manual()
    s.verify()
    s.status(0)
    s.save('reverified')
    print('Revision 2 rejected the obsolete return and reached ready-for-review after fresh handoffs and checks.')
    rehearse_recovery(s)
    s.call('status','--against',str(path/'resumed.json'),'--json')
    print('The earlier export stopped matching after the API change. The final export matches live evidence.')
    print('Open blocked.html, stale.html, ready.html, revised.html, reverified.html, inconclusive.html and resumed.html in',s.root)

if __name__=='__main__':
    demo(Path(sys.argv[1]).resolve() if len(sys.argv)>1 else Path(tempfile.mkdtemp(prefix='helmwing-'))/'review')
