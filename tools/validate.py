"""Validate sample wire formats and selected semantic invariants. Run with Python 3.10+."""
import csv,json,re,copy
from pathlib import Path
from jsonschema import Draft202012Validator, FormatChecker
root=Path(__file__).resolve().parents[1]
ex=root/'examples/HW-042'
def load(p):
    return json.loads(p.read_text(encoding='utf-8'))
def require(ok,msg):
    if not ok:
        raise ValueError(msg)
def unique(items):
    items=list(items)
    require(len(items)==len(set(items)),'duplicate ID')
    return set(items)
schema={}
docs={}
for f in sorted((root/'schemas').glob('*.schema.json')):
    name=f.name.split('.')[0]
    s=load(f)
    Draft202012Validator.check_schema(s)
    schema[name]=Draft202012Validator(s,format_checker=FormatChecker())
    if name=='spec':
        d=json.loads((ex/'HW-042.md').read_text(encoding='utf-8').split('```helmwing')[1].split('```')[0])
    else:
        d=load(ex/({'bindings':'bindings.example.json','plan':'plans/HW-042.json'}.get(name,name+'.json')))
    schema[name].validate(d)
    docs[name]=d

def verify(d):
    w,p,s=d['workspace'],d['plan'],d['spec']
    aliases=set(w['repositories'])
    require(aliases==unique(r['alias'] for r in p['scope'])==unique(r['alias'] for r in d['bindings']['roots']),'scope')
    require(p['specRevision']==s['revision'] and not p['openIssues'],'confirmation')
    for rec in d.values():
        for k,v in [('changeId',s['changeId']),('workspaceId',w['workspaceId']),('planRevision',p['revision'])]:
            require(rec.get(k,v)==v,k)
    criteria=unique(r['id'] for r in s['criteria'])
    unique(r['id'] for r in p['tasks'])
    tasks={r['id']:r for r in p['tasks']}
    remaining=set(tasks)
    while remaining:
        layer={t for t in remaining if set(tasks[t]['requires'])<=set(tasks)-remaining}
        require(layer,'cycle or missing task')
        remaining-=layer
    unique(r['id'] for r in w['checks'])
    checks={r['id']:r for r in w['checks']}
    require(all(set(c['inputs'])<=aliases and c.get('cwd',c['inputs'][0]) in c['inputs'] for c in checks.values()),'input')
    require(unique(l['check'] for l in p['links'])==set(checks),'link')
    required=[l for l in p['links'] if l['required']]
    require(any(checks[l['check']]['kind']=='automated' and len(checks[l['check']]['inputs'])>=2 for l in required),'integration')
    require(criteria=={a for t in tasks.values() for a in t['criteria']},'criterion')
    for t in tasks.values():
        for a in t['criteria']:
            require(any(a in l['criteria'] and t['repo'] in checks[l['check']]['inputs'] for l in required),'coverage')
    packet=d['packet']
    require(all(d['return'][k]==packet[k] for k in ['packetId','taskId','repo','upstream']),'packet')
    require(packet['work']==tasks[packet['taskId']]['work'] and packet['criteria']==s['criteria'],'handoff')
    report=d['report']
    require(unique(r['check'] for r in report['results'])==set(checks),'results')
    for result in report['results']:
        link=next(x for x in p['links'] if x['check']==result['check'])
        require(result['required']==link['required'] and result['criteria']==link['criteria'] and result['inputs']==checks[result['check']]['inputs'],'evidence')
    require(report['decision']=='blocked' and any(r['required'] and r['status']=='failed' for r in report['results']),'decision')
verify(docs)
for i in range(5):
    bad=copy.deepcopy(docs)
    if i==0:bad['plan']['tasks'][0]['requires']=['T2']
    if i==1:bad['plan']['scope'].pop()
    if i==2:bad['return']['planRevision']=2
    if i==3:
        for link in bad['plan']['links'][4:]:link['required']=False
    if i==4:bad['report']['decision']='ready-for-review'
    try:verify(bad)
    except ValueError:continue
    raise RuntimeError('invalid example accepted')
rows=list(csv.DictReader((root/'Helmwing-MVP-Backlog.csv').read_text(encoding='utf-8-sig').splitlines()))
seen=set()
for row in rows:
    require(set(row['Depends on'].split())<=seen,'backlog dependency')
    seen.add(row['ID'])
require(seen=={f'{letter}{i:02}' for letter,n in [('A',6),('B',6),('C',5),('D',3),('E',7)] for i in range(1,n+1)}
        and len(rows)==len(seen) and {x for r in rows for x in r['Requirements'].split()}=={f'R{i:02}' for i in range(1,19)},'traceability')
for f in root.rglob('*.md'):
    if set(f.relative_to(root).parts)&{'target','vendor','.git'}: continue
    for path in re.findall(r'\]\(([^)]+)\)',f.read_text(encoding='utf-8')):
        if not path.startswith('https://'):
            require((f.parent/path).exists(),str(f)+' missing '+path)
print(len(schema),'schemas and samples, 5 negative controls, 27 backlog items, 18 requirements and local links passed')
samples=root/'samples'
for stem, verdict in [('blocked','blocked'),('stale','review-required'),('ready','ready-for-review'),('revised','review-required'),('reverified','ready-for-review'),('inconclusive','review-required'),('resumed','ready-for-review')]:
    report=load(samples/(stem+'.json'))
    schema['report'].validate(report)
    require(report['decision']==verdict,stem)
    require(len(report['results'])==7 and len(report['commits'])==4,'cardinality')
    html=(samples/(stem+'.html')).read_text(encoding='utf8')
    require(report['snapshotId'] in html and '<script' not in html.lower() and 'Content-Security-Policy' in html and html.count('<article')==7,'report')
    if stem=='revised':require(all(x['status']=='stale' for x in report['results']),'correction')
for kind in ['return','observation']:schema[kind].validate(load(samples/(kind+'.json')))
packets=list(samples.glob('packet-*.json'))
require(len(packets)==8,'packet count')
for f in packets:
    packet=load(f)
    schema['packet'].validate(packet)
    if packet['planRevision']==2:
        require('manager' in packet['decisions'][0]['text'],'correction missing')
hist=load(samples/'history.json')
require([a['reason'] for a in hist['attempts'][-2:]]==['COLLECTOR_TIMEOUT','ONCE'],'recovery')
for file in samples.iterdir():
    text=file.read_text(encoding='utf8')
    require(not any(s in text for s in ('TOPSECRET','HELMWING_INPUTS','.local/','ghp_dummy','/home/','C:\\\\Users')),file.name+' privacy')
print('7 JSON and HTML snapshots, 8 packets, a return and an observation passed')

setup = load(samples/'preflight.json')
require(setup['setupOk'] and not setup['confirmed'] and not setup['findings']
        and len(setup['repositories']) == 4 and 'decision' not in setup, 'draft preflight')
print('Four-repository preflight sample passed')
