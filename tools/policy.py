"""Offline dependency gate. Run in the project root with Python 3.11+."""
import argparse, hashlib, json, subprocess, tomllib
from pathlib import Path

def require(ok,msg):
    if not ok: raise SystemExit('POLICY: '+msg)
def load(p): return json.loads(Path(p).read_bytes())
def toml(p): return tomllib.loads(Path(p).read_text(encoding='utf8'))
def digest(p): return hashlib.sha256(Path(p).read_bytes()).hexdigest()
def write(p,v): Path(p).write_bytes((json.dumps(v,indent=2,sort_keys=True)+'\n').encode())
def direct(manifest):
    out={}
    for target,cfg in [('all',manifest),*manifest.get('target',{}).items()]:
        for kind in ('dependencies','build-dependencies','dev-dependencies'):
            for name,config in cfg.get(kind,{}).items():
                out[f'{target}/{kind}/{name}']=config
    return out
def check_direct(manifest,reviews):
    actual=direct(manifest)
    require(set(actual)==set(reviews),'direct dependency list changed')
    for name,cfg in actual.items():
        row=reviews[name]
        require(row['config']==cfg and all(row.get(k,'').strip() for k in ('reason','owner','alternative')),name+' needs review')
def verify_vendor(directory,lock):
    require({p.name for p in directory.iterdir()}==set(lock),'unexpected vendor inventory')
    files={}
    for name,item in lock.items():
        d=directory/name
        require(not d.is_symlink(),name+' is a symlink')
        sums=d/'.cargo-checksum.json'
        c=load(sums)
        require(c['package']==item['checksum'],name+' archive checksum')
        require(toml(d/'Cargo.toml')['package']['version']==item['version'],name+' version')
        actual={}
        for f in d.rglob('*'):
            require(not f.is_symlink(),'symlink '+str(f))
            if f.is_file() and f!=sums: actual[f.relative_to(d).as_posix()]=digest(f)
        require(c['files']==actual,'changed files '+name)
        files[name]=digest(sums)
    return files
def main():
    parser=argparse.ArgumentParser()
    parser.add_argument('--refresh',action='store_true',help='prepare updated records for independent review')
    refresh=parser.parse_args().refresh
    manifest=toml('Cargo.toml')
    check_direct(manifest,load('security/approved.json'))
    require(manifest['package']['publish']==False,'private package required')
    tool=toml('rust-toolchain.toml')['toolchain']['channel']
    require(subprocess.check_output(['rustc','--version'],text=True).split()[1]==tool,'toolchain mismatch')
    packages=toml('Cargo.lock')['package']
    lock={p['name']:p for p in packages if p['name']!='helmwing'}
    require(len(lock)==len(packages)-1,'duplicate package version')
    for p in lock.values():
        require(p.get('source')=='registry+https://github.com/rust-lang/crates.io-index',p['name']+' unapproved source')
    snapshot={'files':{f:digest(f) for f in ['Cargo.toml','Cargo.lock','rust-toolchain.toml','.cargo/config.toml','deny.toml','security/approved.json']},'vendorManifests':verify_vendor(Path('vendor'),lock)}
    record='security/reviewed.json'
    if not refresh: require(snapshot==load(record),'reviewed inventory differs')
    data=json.loads(subprocess.check_output(['cargo','metadata','--frozen','--format-version','1']))
    pkgs={p['name']:p for p in data['packages']}
    require(set(pkgs)==set(lock)|{'helmwing'} and len(pkgs)==len(data['packages']),'metadata inventory differs')
    def component(n):
        v=pkgs[n]['version']
        ref=f'pkg:cargo/{n}@{v}'
        result={'type':'application' if n=='helmwing' else 'library','name':n,'version':v,'bom-ref':ref,'purl':ref}
        if n in lock:
            result['hashes']=[{'alg':'SHA-256','content':lock[n]['checksum']}]
            result['licenses']=[{'expression':pkgs[n]['license']}]
        return result
    refs={p['id']:component(n)['bom-ref'] for n,p in pkgs.items()}
    edges=[{'ref':refs[row['id']],'dependsOn':sorted(refs[k] for k in row['dependencies'])} for row in data['resolve']['nodes']]
    bom={'bomFormat':'CycloneDX','specVersion':'1.6','version':1,'metadata':{'component':component('helmwing')},'components':[component(n) for n in sorted(lock)],'dependencies':sorted(edges,key=lambda x:x['ref'])}
    path='security/helmwing.cdx.json'
    notes='\n'.join(f"{n} {lock[n]['version']}   {pkgs[n]['license']}   vendor/{n}/" for n in sorted(lock))+'\n'
    notice=Path('notices/crate-licenses.txt')
    if refresh:
        write(record,snapshot)
        write(path,bom)
        notice.write_bytes(notes.encode())
    else:
        require(load(path)==bom and notice.read_bytes()==notes.encode(),'SBOM or notices differ')
    print(f"{len(direct(manifest))} direct, {len(lock)} locked external crates. Vendor files, graph and licenses inventoried.")
if __name__=='__main__':main()
