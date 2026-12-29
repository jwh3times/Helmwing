"""Measure the real compiled product on disposable, local git inputs."""
import csv, json, platform, statistics, sys, tempfile, time
from pathlib import Path
sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from demo import Session, ROOT
from fixture.setup import write, git

def prepare_scale(root):
    s=Session(root)
    names=[f'r{i}' for i in range(8)]
    ac=[f'AC-{i:02}' for i in range(20)]
    checks=[f'check-{i:02}' for i in range(40)]
    for name in names:
        d=root/name
        d.mkdir()
        git(d,'init','-q','-b','main','--template=')
        (d/'name').write_text(name)
        git(d,'add','.')
        git(d,'commit','-qm','Sample')
    ids=dict(version=1,workspaceId='scale')
    write(s.cwd/'workspace.json',dict(**ids,repositories=names,checks=[
        dict(id=c,kind='automated',inputs=names,cwd='r0',tool='fixture',args=['-I','-c','pass'],timeoutSeconds=10,harnessRevision='1')
        for c in checks]))
    write(s.cwd/'.local/bindings.json',dict(**ids,environment='test',roots=[
        dict(alias=a,path='../'+a,base='refs/heads/main') for a in names],tools=[dict(key='fixture',executable=sys.executable)]))
    spec=dict(version=1,changeId='HW-042',revision=1,owner='Scale',intent='Measure projection latency',
              exclusions=[],decisions=[],criteria=[dict(id=a,text='Synthetic criterion '+a) for a in ac])
    (s.cwd/'HW-042.md').write_text('# Scale\n\n```helmwing\n'+json.dumps(spec)+'\n```\n')
    write(s.cwd/'plans/HW-042.json',dict(**ids,changeId='HW-042',revision=1,specRevision=1,openIssues=[],
        scope=[dict(alias=a,owner='Team',mode='change',reason='Test') for a in names],
        tasks=[dict(id='T'+a,repo=a,owner='Team',work='Test',criteria=ac,requires=[],contracts=[]) for a in names],
        links=[dict(check=c,required=True,criteria=[ac[i%20]]) for i,c in enumerate(checks)]))
    s.call('plan','--confirm')
    s.complete()
    s.verify()
    return s

def main(root):
    s=prepare_scale(root)
    rows=[]
    for mode in ['status','report']:
        times=[]
        for i in range(31):
            start=time.perf_counter_ns()
            result=s.call(mode,*(['--json'] if mode=='status' else []))
            elapsed=round((time.perf_counter_ns()-start)/1e6,3)
            if mode=='status':
                m=json.loads(result)
                assert len(m['results'])==40 and m['decision']=='ready-for-review'
            else:
                assert result.count('<article')==40 and 'Ready for review' in result
            rows.append((mode,i,elapsed))
            times.append(elapsed)
        print(mode,'first',times[0],'warm median',statistics.median(times[1:]),'p95',sorted(times[1:])[28],flush=True)
    file=Path(sys.argv[1]) if len(sys.argv)>1 else Path('product-'+platform.system().lower()+'.csv')
    with file.open('x',newline='') as f:
        w=csv.writer(f)
        w.writerow(['operation','sample_0_first','ms'])
        w.writerows(rows)

if __name__=='__main__':
    with tempfile.TemporaryDirectory(prefix='HW scale ') as d:
        main(Path(d)/'bench')

