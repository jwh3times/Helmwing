"""Create isolated example checkouts. Refuse an existing destination."""
import json, os, shutil, subprocess, sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
EXAMPLE = HERE.parent/'examples'/'HW-042'
def write(path, obj):
    path.write_text(json.dumps(obj, indent=2)+'\n',encoding='utf8')

def git(root, *args):
    env = {k:v for k,v in os.environ.items() if not k.startswith('GIT_')}
    env.update(GIT_CONFIG_NOSYSTEM='1',GIT_CONFIG_GLOBAL=os.devnull,
               GIT_AUTHOR_DATE='2026-12-29T12:00:00Z',GIT_COMMITTER_DATE='2026-12-29T12:00:00Z')
    subprocess.run(['git','-c','user.name=Fixture','-c','user.email=fixture@example.invalid',
                    '-c','core.autocrlf=false',*args],cwd=root,env=env,check=True)

def create(root,full=False):
    root.mkdir(mode=0o700)
    control = root/'control'
    (control/'plans').mkdir(parents=True)
    (control/'.local').mkdir(mode=0o700)
    (control/'.gitignore').write_text('/.local/\n/exports/\n')
    shutil.copyfile(EXAMPLE/'HW-042.md',control/'HW-042.md')
    def read(f):
        return json.loads((EXAMPLE/f).read_text(encoding='utf8'))
    ws,plan,b = map(read, ['workspace.json','plans/HW-042.json','bindings.example.json'])
    repos = ws['repositories'] = ws['repositories'] if full else ['transfers-api','accounting-web']
    b['roots'] = [x for x in b['roots'] if x['alias'] in repos]
    b['tools'][0]['executable'] = sys.executable
    for x in b['roots']:
        x['base']='refs/tags/red'
        dest=root/x['alias']
        dest.mkdir()
        git(dest,'init','-q','--template=','-b','main')
        file = {'transfers-api':'api.py','accounting-web':'web.py','shared-contracts':'contracts.py','audit-events':'events.py'}[x['alias']]
        for f in [file,'check.py','observations.json']:
            (dest/f).write_bytes((HERE/f).read_bytes().replace(b'\r\n',b'\n'))
        git(dest,'add','.')
        git(dest,'commit','-qm','Initial local behavior')
        git(dest,'tag','red')
        if file=='api.py':
            p=dest/file
            p.write_bytes(p.read_bytes().replace(b"elif actor not in",b"elif actor == transfer['requester'] or actor not in"))
            git(dest,'commit','-qam','Enforce independent approval before mutation')
            git(dest,'tag','fixed')
            git(dest,'checkout','-q','--detach','red')
    checks = {'web-action','authorization','deny-self','allow-other'}
    if full: checks.update(['contract','audit','ux-review'])
    ws['checks']=[x for x in ws['checks'] if x['id'] in checks]
    for c in ws['checks']:
        if c['kind']=='human': continue
        c['inputs']=[a for a in c['inputs'] if a in repos]
        c['cwd']='transfers-api' if len(c['inputs'])>1 and full else c['inputs'][0]
        c['harnessRevision']='result-v1:approval-1'
        c['args']=['-I','-B','check.py',c['id']]
    plan['links']=[l for l in plan['links'] if l['check'] in checks]
    plan['scope']=[s for s in plan['scope'] if s['alias'] in repos]
    plan['tasks']=[t for t in plan['tasks'] if t['repo'] in repos]
    for t in ([] if full else plan['tasks']):
        t['requires']=[] if t['id']=='T2' else ['T2']
    write(control/'workspace.json',ws)
    write(control/'plans'/'HW-042.json',plan)
    write(control/'.local'/'bindings.json',b)
    return control

if __name__=='__main__':
    print(create(Path(sys.argv[1]).resolve(),True))
