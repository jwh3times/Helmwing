import json, os, runpy, sys, traceback
from pathlib import Path

def run(name):
    roots = json.loads(Path(os.environ['HELMWING_INPUTS']).read_text(encoding='utf8'))
    def load(alias, file, symbol):
        return runpy.run_path(str(Path(roots[alias]['root']) / file))[symbol]
    t = {'id': 'T1', 'requester': '17', 'state': 'pending', 'events': []}
    if 'shared-contracts' in roots:
        valid=load('shared-contracts','contracts.py','valid')
        if name=='contract':
            print('HW1 IDS')
            return valid({'requester':'17','approver':'42'}) and not valid({'requester':'17'}) and not valid({'requester':'17','approver':'17'})
    if 'audit-events' in roots:
        collect=load('audit-events','events.py','collect')
        if name=='audit':
            batch=[{'requester':'17','approver':'42'}]
            print('HW1 BATCH')
            return collect([])==[] and collect(batch)==batch
    def observed():
        if 'audit-events' not in roots: return t['events']
        received=collect(t['events'],'--timeout' in sys.argv)
        return received if all(valid(e) for e in received) else ['invalid event']
    if name != 'authorization':
        render = load('accounting-web','web.py','render')
    if name == 'web-action':
        print('HW1 WEB')
        return 'Approve' not in render(t,'17',True) and 'Approve' in render(t,'42',True)
    app = load('transfers-api','api.py','endpoint')(t)
    def post(user):
        codes = []
        env = dict(REMOTE_USER=user, REQUEST_METHOD='POST', PATH_INFO='/approve')
        list(app(env, lambda status, headers: codes.append(int(status.split()[0]))))
        return codes[0]
    if name == 'authorization':
        print('HW1 ROLE')
        return post('99') == 403 and t['state']=='pending' and not t['events'] and post('42')==200
    if name == 'deny-self':
        hidden = 'Approve' not in render(t,'17',True)
        code = post('17')
        events=observed()
        if hidden and code==200 and t['state']=='approved' and len(events)==1:
            print('HW1 SELF_ALLOWED')
        elif hidden and code==403 and t['state']=='pending' and not events:
            print('HW1 SELF_DENIED')
            return True
        return False
    if name == 'allow-other':
        t['id']='T2'
        ok = ('Approve' in render(t,'42',True) and post('42')==200 and post('42')==409
              and t['state']=='approved' and observed()==[{'requester':'17','approver':'42'}])
        if ok:
            print('HW1 ONCE')
        return ok
    raise ValueError(name)
try:
    passed = run(sys.argv[1])
except TimeoutError:
    sys.exit(75)
except Exception:
    traceback.print_exc()
    sys.exit(2)
sys.exit(0 if passed else 1)
