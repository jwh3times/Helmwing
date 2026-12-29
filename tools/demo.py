"""Small executable reference for AT01, AT02 and one AT04 transition."""
import json, os, subprocess, tempfile, sys
from pathlib import Path

def require(value, message):
    if not value:
        raise RuntimeError(message)

def git(root, *args):
    return subprocess.check_output(['git', '-C', str(root), *args], text=True,
                                   env=env, stderr=subprocess.STDOUT).strip()

def commit(root, message):
    git(root, 'add', 'behavior.json')
    git(root, '-c', 'user.name=Fixture', '-c', 'user.email=fixture@example.invalid',
        '-c', 'commit.gpgsign=false', 'commit', '-qm', message)
    return git(root, 'rev-parse', 'HEAD')

def set_rule(name, flag):
    (roots[name]/'behavior.json').write_text(json.dumps({'denySelf':flag}),encoding='utf-8')
    return commit(roots[name], f'{name} denySelf={flag}')

def evaluate():
    rev={k:git(v,'rev-parse','HEAD') for k,v in roots.items()}
    rules={k:json.loads((v/'behavior.json').read_text())['denySelf'] for k,v in roots.items()}
    def approve(actor, permitted, state):
        if not permitted or (actor==17 and rules['api']):
            return 403
        if state['pending']:
            state['pending']=False
            state['events'].append((17,actor))
        return 200
    t1={'pending':True,'events':[]}
    t2={'pending':True,'events':[]}
    unauthorized=approve(42,False,{'pending':True,'events':[]})==403
    code=approve(17,True,t1)
    valid=approve(42,True,t2)==200
    approve(42,True,t2)
    return rev, {'web':rules['web'],'api':unauthorized,
                 'deny-self':rules['web'] and code==403 and t1=={'pending':True,'events':[]},
                 'allow-other':valid and t2=={'pending':False,'events':[(17,42)]}}

with tempfile.TemporaryDirectory(prefix='Helmwing demo ') as base:
    # Avoid inherited Git roots, user hooks, signing configuration and remotes.
    env={k:v for k,v in os.environ.items() if not k.upper().startswith('GIT_')}
    env.update(GIT_CONFIG_GLOBAL=os.devnull,GIT_CONFIG_NOSYSTEM='1',GIT_TERMINAL_PROMPT='0')
    empty=Path(base)/'empty'
    empty.mkdir()
    roots={k:Path(base)/k for k in ('api','web')}
    for root in roots.values():
        root.mkdir()
        git(root,'init','-q','--template='+str(empty))
    set_rule('web',True)
    set_rule('api',False)
    old,bad=evaluate()
    require(bad=={'web':True,'api':True,'deny-self':False,'allow-other':True}, 'wrong baseline')
    print('AT01  BLOCKED            local checks passed, direct self-approval succeeded')
    set_rule('api',True)
    new,good=evaluate()
    dependencies={'web':['web'],'api':['api'],'deny-self':['web','api'],'allow-other':['web','api']}
    stale=[c for c,aliases in dependencies.items() if any(old[x]!=new[x] for x in aliases)]
    require(stale==['api','deny-self','allow-other'],'wrong invalidation')
    print('AT04  REVIEW REQUIRED    stale:',', '.join(stale))
    require(all(good.values()), 'corrected behavior failed')
    print('AT02  READY FOR REVIEW   direct request denied, independent approval emitted once')
