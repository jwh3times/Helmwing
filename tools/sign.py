"""Sign or verify a distribution tree. The private key must be outside the tree."""
import argparse, subprocess
from pathlib import Path
from policy import digest,write

def run(*args):
    subprocess.run(['openssl',*args],check=True)
def included(p):
    return (p.parts[0] not in {'.git','target'} and '__pycache__' not in p.parts
            and p.as_posix() not in {'SHA256SUMS','SHA256SUMS.sig'})
def listing():
    paths=[]
    for p in sorted(Path('.').rglob('*'),key=lambda p:p.as_posix()):
        if not included(p):continue
        if p.is_symlink() or '.local' in p.parts:raise SystemExit(f'Unsafe package entry {p}')
        if p.is_file():paths.append(p)
    return ''.join(f'{digest(p)}  {p.as_posix()}\n' for p in paths).encode()
def subject(path):
    return {'name':path,'digest':{'sha256':digest(path)}}
def main():
    parser=argparse.ArgumentParser()
    mode=parser.add_mutually_exclusive_group(required=True)
    mode.add_argument('--sign',type=Path)
    mode.add_argument('--verify',type=Path)
    parser.add_argument('--label',help='Declared builder and trust scope')
    args=parser.parse_args()
    if args.sign:
        if not args.label or args.sign.resolve().is_relative_to(Path.cwd()):
            raise SystemExit('Provide --label and an external private key')
        run('pkey','-in',args.sign,'-pubout','-out','security/signer.pem')
        artifacts=['bin/linux-amd64/helmwing','bin/windows-amd64/helmwing.exe','security/helmwing.cdx.json']
        write('security/provenance.json',{
            '_type':'https://in-toto.io/Statement/v1',
            'subject':[subject(f) for f in artifacts],
            'predicateType':'urn:helmwing:local-build:v1',
            'predicate':{'builder':args.label,'compiler':subprocess.check_output(['rustc','-V'],text=True).strip(),
                'targets':['x86_64-unknown-linux-gnu','x86_64-pc-windows-gnu'],
                'commands':['python3 -B tools/build.py','python3 -B tools/build.py --windows-gnu'],
                'materials':[subject(p) for p in ('Cargo.lock','Cargo.toml','rust-toolchain.toml','security/reviewed.json')],
                'scope':'Local declaration. The signed checksum list covers the source, this statement and both binaries.'}})
        Path('SHA256SUMS').write_bytes(listing())
        run('dgst','-sha256','-sign',args.sign,'-out','SHA256SUMS.sig','SHA256SUMS')
    else:
        run('dgst','-sha256','-verify',args.verify,'-signature','SHA256SUMS.sig','SHA256SUMS')
        if Path('SHA256SUMS').read_bytes()!=listing():
            raise SystemExit('File set or content differs from signed manifest')
        print('Verified distribution contents. Signer key SHA-256 (PEM bytes):',digest(args.verify))
if __name__=='__main__':main()
