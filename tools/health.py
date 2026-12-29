"""Maintenance signals. This optional operator/CI tool requires network access."""
from concurrent.futures import ThreadPoolExecutor
import datetime as dt, json, subprocess, sys
from policy import direct,toml
deps={k.split('/')[-1] for k in direct(toml('Cargo.toml'))}
def report(p):
    n=p['name']
    path=('1' if len(n)==1 else '2' if len(n)==2 else '3/'+n[0] if len(n)==3 else n[:2]+'/'+n[2:4])+'/'+n
    try:
        data=subprocess.check_output(['curl','-fsSL','--max-time','25','--retry','1','https://index.crates.io/'+path])
        rows=[json.loads(x) for x in data.splitlines()]
        pinned=next(x for x in rows if x['vers']==p['version'])
        current=next(x for x in reversed(rows) if not x['yanked'] and '-' not in x['vers'])
        flags=[]
        if pinned['yanked']:flags.append('yanked')
        if pinned['cksum']!=p['checksum']:flags.append('checksum mismatch')
        published=current.get('pubtime','')[:10]
        if n in deps and (not published or (dt.date.today()-dt.date.fromisoformat(published)).days>365):
            flags.append('review upstream activity')
        return [n,p['version'],current['vers'],published,'direct' if n in deps else 'transitive',','.join(flags) or 'ok']
    except Exception:
        return [n,p['version'],'?','?','?','index unavailable or incomplete']
if __name__=='__main__':
    with ThreadPoolExecutor(max_workers=5) as pool:
        lines=list(pool.map(report,[p for p in toml('Cargo.lock')['package'] if 'source' in p]))
    print('crate\tlocked\tlatestStableByPublication\tpublished\trole\treview')
    for row in lines:print('\t'.join(row))
    sys.exit(int(any(x[-1]!='ok' for x in lines)))
