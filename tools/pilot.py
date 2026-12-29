"""Evaluate a pilot without treating missing evidence as a successful rollout."""
import csv, json, math, re, sys
from collections import Counter
from pathlib import Path
from statistics import median

def require(ok,msg):
    if not ok:raise ValueError(msg)
def code(x):
    require(isinstance(x,str) and re.fullmatch('[a-zA-Z0-9_-]{1,40}',x),'use short pseudonymous codes')
    return x
def number(value):
    v=float(value)
    require(math.isfinite(v) and v>=0,'invalid measurement')
    return v
def stat(rows,key):
    nums=[number(r[key]) for r in rows if r[key]!='']
    return dict(n=len(nums),median=median(nums),low=min(nums),high=max(nums)) if nums else dict(n=0,median=None)
def score(rows,study,trial):
    out={'owner':code(study['owner']),'baseline':0,'pilot':0,'decision':'hold','nextAction':'Complete the missing qualification and pilot evidence.'}
    if study.get('safetyIncident') is True or any(r.get('unsafeReady')=='yes' or r.get('disclosure')=='yes' for r in rows) or trial['unsafe']>0 or any(x['unsafe'] for x in trial['cases']):
        return dict(out,decision='pause',nextAction='Stop trials immediately, preserve evidence and investigate with the stop authority.')
    cases=trial['cases']
    require(len(cases)==16 and [r['case'] for r in cases]==[f'M{i:02}' for i in range(1,11)]+[f'V{i:02}' for i in range(1,6)]+['X01'],'expected the full trial set')
    found=sum(r['attributed'] and r['matched'] for r in cases[:10])
    blocks=sum(r['observed']!='ready-for-review' for r in cases[10:15])
    out.update(detected=found,seeded=10,falseBlocks=blocks,controls=5,trialPlatform=trial['platform'])
    seen=set()
    base=[];pilot=[]
    for r in rows:
        require(code(r['caseId']) not in seen,'duplicate case')
        seen.add(r['caseId'])
        for k in ('team','reviewer','complexity','confounder'):code(r[k])
        require(r['phase'] in ('baseline','pilot'),'unknown phase')
        require(2<=int(r['repos'])<=8 and int(r['criteria'])>0,'scope')
        for k in ('missed','unsafeReady','disclosure','eligible','voluntaryLeadReuse','agentAssisted'):
            require(r[k] in ('yes','no'),'use yes or no for '+k)
        require(r['voluntaryLeadReuse']=='no' or r['eligible']=='yes','ineligible repeat')
        for k in ['activeMinutes','prepMinutes']:number(r[k])
        (base if r['phase']=='baseline' else pilot).append(r)
    teams={r['team'] for r in pilot}
    reviewers={r['reviewer'] for r in pilot}
    repeats={r['team'] for r in pilot if r['voluntaryLeadReuse']=='yes'}
    signature=lambda r:(r['team'],int(r['repos']),int(r['criteria']),r['complexity'])
    baseline_groups={signature(r) for r in base}
    comparable=baseline_groups=={signature(r) for r in pilot}
    before=stat(base,'activeMinutes')
    after=stat(pilot,'activeMinutes')
    setup=stat(pilot,'setupMinutes')
    reuse_eligible={r['team'] for r in pilot if r['eligible']=='yes'}
    improvement=1-after['median']/before['median'] if before['median'] and pilot else None
    misses=[sum(r['missed']=='yes' for r in part) for part in (base,pilot)]
    out.update(baseline=len(base),pilot=len(pilot),teams=len(teams),reviewers=len(reviewers),
        activeBaseline=before,activePilot=after,setup=setup,preparation=stat(pilot,'prepMinutes'),
        baselineMisses=misses[0],pilotMisses=misses[1],eligibleTeams=len(reuse_eligible),repeatTeams=len(repeats),
        confounders=dict(Counter(r['confounder'] for r in rows)),improvement=improvement)
    required={'five baselines':len(base)>=5,'ten real changes':len(pilot)>=10,'two teams':len(teams)>=2,
        'three independent reviewers':len(reviewers)>=3,'comparable strata':comparable,'nonzero baseline':improvement is not None,
        'setup per team':{r['team'] for r in pilot if r['setupMinutes']!=''}==teams and bool(teams),
        'repeat opportunity per team':reuse_eligible==teams and bool(teams),'agent-assisted change':any(r['agentAssisted']=='yes' for r in pilot),
        'four weeks':number(study['weeks'])>=4,'decision owner assigned':study['owner']!='unassigned'}
    for key in ['baselineBeforeOnboarding','independentReviewers','windowsQualified','linuxQualified','unaidedHandoff','twoToolCorrection','reviewWithinTwoMinutes','authorizedStudy']:
        required[key]=study.get(key) is True
    out['missing']=[k for k,met in required.items() if not met]
    if out['missing']:return out
    gates={'detection':found>=8,'validControls':blocks<=1,'reviewImprovement':improvement>=.25,'noAdditionalMisses':misses[1]<=misses[0],
        'setup':setup['median']<=30,'reuse':teams==repeats,'concreteBenefit':study.get('concreteBenefit') is True}
    out['failed']=[k for k,v in gates.items() if not v]
    if not repeats or (study.get('repeatStudy') is True and improvement<=0):
        return dict(out,decision='stop-or-narrow',nextAction='Reassess the use case against the existing checklist and CI.')
    if out['failed']:
        return dict(out,decision='revise',nextAction='Address the largest missed threshold and repeat once.')
    return dict(out,decision='advance',nextAction='Ask the decision owner to review the evidence before authorizing M1.')
if __name__=='__main__':
    if len(sys.argv)!=4:raise SystemExit('Usage: pilot.py CASES.csv STUDY.json TRIALS.json')
    try:
        with open(sys.argv[1],encoding='utf-8-sig',newline='') as f:rows=list(csv.DictReader(f))
        result=score(rows,*(json.loads(Path(p).read_bytes()) for p in sys.argv[2:]))
        print(json.dumps(result,indent=2))
        sys.exit({'advance':0,'pause':1,'hold':2,'revise':2,'stop-or-narrow':2}[result['decision']])
    except (OSError,KeyError,TypeError,ValueError,OverflowError):
        print(json.dumps({'error':'Invalid or incomplete pilot input. Check the template and all required measurements.'}),file=sys.stderr)
        sys.exit(3)
