"""Exercise a prebuilt distribution from its root. Keep generated artifacts outside the tree."""
import argparse, csv, hashlib, json, platform, subprocess, sys, tempfile
from pathlib import Path

ROOT=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(ROOT))
from demo import BINARY,prepare

def main():
    parser=argparse.ArgumentParser()
    parser.add_argument('destination',type=Path)
    parser.add_argument('--chromium',type=Path,help='Optional Chromium executable with Playwright installed')
    a=parser.parse_args()
    out=a.destination.resolve()
    if out.is_relative_to(ROOT):parser.error('Choose a new location outside the distribution.')
    out.mkdir(mode=0o700)
    prepare()
    facts=dict(os=platform.system(),architecture=platform.machine(),python=platform.python_version(),
        git=subprocess.check_output(['git','--version'],text=True).strip(),
        cli=subprocess.check_output([BINARY,'--version'],text=True).strip(),
        sha256=hashlib.sha256(BINARY.read_bytes()).hexdigest(),checks={},
        manual=['Verify host isolation','Review scale on representative hardware','Confirm independent keyboard and zoom review','Rehearse unaided handoff and removal'])
    def record():
        (out/'qualification.json').write_text(json.dumps(facts,indent=2))
    def run(name,*args):
        print('Running',name,flush=True)
        p=subprocess.run([sys.executable,'-B',*args],cwd=ROOT,stdin=subprocess.DEVNULL,timeout=1800)
        facts['checks'][name]=p.returncode
        record()
        p.check_returncode()
    record()
    run('tests','-m','unittest','discover','-s','tests','-v')
    with tempfile.TemporaryDirectory(prefix='Helmwing handoff β ') as temp:
        run('demo','demo.py',str(Path(temp)/'review'))
    run('seeded cases','tools/trials.py',out/'trials.json')
    run('scale','tools/scale.py',out/'timing.csv')
    with (out/'timing.csv').open(newline='') as f:rows=list(csv.DictReader(f))
    for op,limit in [('status',3000),('report',5000)]:
        warm=sorted(float(x['ms']) for x in rows if x['operation']==op and x['sample_0_first']!='0')
        if len(warm)!=30:raise SystemExit('Incomplete timing set')
        facts[op+'P95ms']=warm[28]
        record()
        if warm[28]>=limit:raise SystemExit(op+' over p95 budget')
    if a.chromium:run('layout','tools/layout.py',a.chromium.resolve())
    record()
    print('Automated checks passed. Manual qualification remains. Results in',out)
if __name__=='__main__':main()
