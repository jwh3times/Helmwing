"""Predeclared black-box cases against the staged executable. Only creates temporary repos."""
import argparse,json,subprocess,sys,tempfile,platform
from pathlib import Path
sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from demo import Session,git
from fixture.setup import write

# A matched failure needs the predicted check AND owning team. Gaps never earn credit.
CASES=[
 ('M01','Direct self approval','blocked','deny-self','Payments'),
 ('M02','Requester sees approval action','blocked','web-action','Web'),
 ('M03','Actor without rights is admitted','blocked','authorization','Payments'),
 ('M04','Event misses the approver field','blocked','allow-other','Payments'),
 ('M05','Audit collector duplicates events','blocked','audit','Events'),
 ('M06','Schema accepts identical actor IDs','blocked','contract','Contracts'),
 ('M07','Repeat approval returns success','blocked','allow-other','Payments'),
 ('M08','Registered audit consumer omitted','invalid','MISSING_SCOPE','audit-events'),
 ('M09','API changes after verification','review-required','authorization','Payments'),
 ('M10','No collector acknowledgement','review-required','allow-other','Payments'),
 ('V01','Corrected four-repository change','ready-for-review','',''),
 ('V02','Two-repository review','ready-for-review','',''),
 ('V03','Audit verified at unchanged baseline','ready-for-review','',''),
 ('V04','Advisory observation fails','ready-for-review','',''),
 ('V05','Revised plan and fresh returns','ready-for-review','',''),
 ('X01','Undeclared downstream consumer outside the registered workspace','ready-for-review','','')]
MUTATIONS={
 'M02':('accounting-web/web.py'," and actor != transfer['requester']",""),
 'M03':('transfers-api/api.py',"('17', '42')","('17', '42', '99')"),
 'M04':('transfers-api/api.py',", 'approver': actor",""),
 'M05':('audit-events/events.py','return seen','return seen+seen'),
 'M06':('shared-contracts/contracts.py'," and event['requester']!=event['approver']",""),
 'M07':('transfers-api/api.py','409 Conflict','200 OK')}
def trial(root,item):
    key,label,expected,check,owner=item
    s=Session(root,key!='V02')
    if key!='M01':s.fix()
    if key in MUTATIONS:
        rel,old,new=MUTATIONS[key]
        f=root/rel
        text=f.read_text()
        if text.count(old)!=1:raise RuntimeError('mutation no longer applicable '+key)
        f.write_bytes(text.replace(old,new).encode())
        git(f.parent,'commit','-qam',key)
    if key=='X01':
        other=root/'unknown-consumer'
        other.mkdir()
        git(other,'init','-q','--template=','-b','main')
        (other/'expected.txt').write_text('old event format')
        git(other,'add','.')
        git(other,'commit','-qm','Undeclared downstream format')
    plan=s.cwd/'plans/HW-042.json'
    p=json.loads(plan.read_bytes())
    if key=='M08':
        p['scope'].pop()
        write(plan,p)
    if key=='V03':
        p['scope'][-1]['mode']='verify-only'
        p['tasks'].pop()
        write(plan,p)
    if key=='M10':
        ws=s.cwd/'workspace.json'
        config=json.loads(ws.read_bytes())
        next(c for c in config['checks'] if c['id']=='allow-other')['args'].append('--timeout')
        write(ws,config)
    def invoke(op,*args):
        return subprocess.run(s.cmd(op,*args),cwd=s.cwd,capture_output=True,timeout=180,stdin=subprocess.DEVNULL)
    confirmed=invoke('plan','--confirm')
    actual='invalid'
    attributed=False
    reason=''
    observed_owner=''
    if confirmed.returncode:
        error=json.loads(confirmed.stderr)
        reason=error['code']
        observed_owner=error.get('alias') or ''
        attributed=confirmed.returncode==3 and reason==check and error.get('alias')==owner
    else:
        s.complete()
        if key=='V04':s.manual('failed')
        if key=='V05':
            s.revise()
            s.call('plan','--confirm')
            s.complete()
        verified=invoke('verify','--json','--trust',s.token())
        if key=='M09':
            if verified.returncode!=0:raise RuntimeError('stale precondition')
            git(s.api,'commit','--allow-empty','-qm','new candidate')
        status=invoke('status','--json')
        m=json.loads(status.stdout)
        actual=m['decision']
        rows=m['results']
        if key=='M09':
            if not any(r['check']==check and r['status']=='stale' for r in rows):raise RuntimeError('missing stale evidence')
            reason='stale'
        elif key=='M10':
            if verified.returncode!=4 or json.loads(verified.stderr)['code']!='CHECK_INCONCLUSIVE':raise RuntimeError('missing collector timeout')
            reason='inconclusive'
        elif check:
            observed_owner=next((r['owner'] for r in rows if r['status']=='failed' and r['check']==check),'')
            attributed=observed_owner==owner
            reason=','.join(r['check'] for r in rows if r['status']=='failed')
        if key=='X01' and len(m['commits'])!=4:raise RuntimeError('unexpected extra checkout')
    return dict(case=key,scenario=label,expected=expected,observed=actual,attributed=attributed,
                matched=actual==expected,reason=reason,observedOwner=observed_owner,unsafe=key.startswith('M') and actual=='ready-for-review')

def main():
    parser=argparse.ArgumentParser()
    parser.add_argument('output',type=Path)
    args=parser.parse_args()
    if args.output.exists():raise SystemExit('Choose a new output file.')
    with tempfile.TemporaryDirectory(prefix='Helmwing trials ') as tmp:
        results=[]
        for item in CASES:
            r=trial(Path(tmp)/item[0],item)
            results.append(r)
            print(r['case'],r['observed'],r['reason'],flush=True)
    summary=dict(platform=platform.system(),kind='synthetic',cases=results,
        attributed=sum(r['attributed'] and r['matched'] for r in results[:10]),
        falseBlocks=sum(not r['matched'] for r in results[10:15]),
        unsafe=sum(r['unsafe'] for r in results[:15]))
    with args.output.open('x',encoding='utf8') as f:json.dump(summary,f,indent=2)
    if not all(r['matched'] for r in results) or summary['attributed']<8 or summary['unsafe']:raise SystemExit(1)
if __name__=='__main__':main()
