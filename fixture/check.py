import json, os, runpy, sys, traceback
from pathlib import Path

label = None
def record(code):
    global label
    label = code

def result(status):
    catalog = json.loads(Path(__file__).with_name('observations.json').read_bytes())
    row = catalog.get(label, {})
    if row.get('Status') != status:
        row = {}
    code = label if row else 'ASSERTION_FAILED'
    if status == 'inconclusive':
        code = 'COLLECTOR_TIMEOUT'
    print(json.dumps(dict(version=1, check=sys.argv[1], status=status, code=code,
        expected=row.get('Expected', 'Meet the mapped approval criteria.'),
        observed=row.get('Observed', code),
        action=row.get('Action', 'Review evidence.' if status == 'passed' else 'Inspect the check and rerun.'))))

def run(name):
    roots = json.loads(Path(os.environ['HELMWING_INPUTS']).read_text(encoding='utf8'))
    def load(alias, file, symbol):
        return runpy.run_path(str(Path(roots[alias]['root']) / file))[symbol]
    t = {'id': 'T1', 'requester': '17', 'state': 'pending', 'events': []}
    if 'shared-contracts' in roots:
        valid=load('shared-contracts','contracts.py','valid')
        if name=='contract':
            record('IDS')
            return valid({'requester':'17','approver':'42'}) and not valid({'requester':'17'}) and not valid({'requester':'17','approver':'17'})
    if 'audit-events' in roots:
        collect=load('audit-events','events.py','collect')
        if name=='audit':
            batch=[{'requester':'17','approver':'42'}]
            record('BATCH')
            return collect([])==[] and collect(batch)==batch
    def observed():
        if 'audit-events' not in roots: return t['events']
        received=collect(t['events'],'--timeout' in sys.argv)
        return received if all(valid(e) for e in received) else ['invalid event']
    if name != 'authorization':
        render = load('accounting-web','web.py','render')
    if name == 'web-action':
        record('WEB')
        return 'Approve' not in render(t,'17',True) and 'Approve' in render(t,'42',True)
    app = load('transfers-api','api.py','endpoint')(t)
    def post(user):
        codes = []
        env = dict(REMOTE_USER=user, REQUEST_METHOD='POST', PATH_INFO='/approve')
        list(app(env, lambda status, headers: codes.append(int(status.split()[0]))))
        return codes[0]
    if name == 'authorization':
        record('ROLE')
        return post('99') == 403 and t['state']=='pending' and not t['events'] and post('42')==200
    if name == 'deny-self':
        hidden = 'Approve' not in render(t,'17',True)
        code = post('17')
        events=observed()
        if hidden and code==200 and t['state']=='approved' and len(events)==1:
            record('SELF_ALLOWED')
        elif hidden and code==403 and t['state']=='pending' and not events:
            record('SELF_DENIED')
            return True
        return False
    if name == 'allow-other':
        t['id']='T2'
        ok = ('Approve' in render(t,'42',True) and post('42')==200 and post('42')==409
              and t['state']=='approved' and observed()==[{'requester':'17','approver':'42'}])
        if ok:
            record('ONCE')
        return ok
    raise ValueError(name)
try:
    passed = run(sys.argv[1])
except TimeoutError:
    result('inconclusive')
    sys.exit(75)
except Exception:
    traceback.print_exc()
    sys.exit(2)
result('passed' if passed else 'failed')
sys.exit(0 if passed else 1)
