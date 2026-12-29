"""Stage the native release CLI or a Windows x64 GNU cross-build."""
import argparse,os,platform,shutil,subprocess
from pathlib import Path

parser=argparse.ArgumentParser()
parser.add_argument('--windows-gnu',action='store_true',help='Linux host with Windows GNU target and MinGW')
args=parser.parse_args()
if platform.machine().lower() not in ('amd64','x86_64') or platform.system() not in ('Linux','Windows'):
    raise SystemExit('Use a supported x64 Linux or Windows host.')
root=Path.cwd().resolve()
env=os.environ.copy()
flags=['--remap-path-prefix='+str(root)+'=/helmwing']
cmd=['cargo','build','--release','--frozen']
build=Path('target')
if args.windows_gnu:
    target='x86_64-pc-windows-gnu'
    cmd+=['--target',target]
    build/=target
    flags.append('-Clink-arg=-Wl,--no-insert-timestamp')
if env.get('RUSTFLAGS') or env.get('CARGO_ENCODED_RUSTFLAGS') or env.get('CARGO_TARGET_DIR'):
    raise SystemExit('Use a clean release environment without custom flags or CARGO_TARGET_DIR.')
env['CARGO_ENCODED_RUSTFLAGS']='\x1f'.join(flags)
subprocess.run(cmd,check=True,env=env)
windows=os.name=='nt' or args.windows_gnu
name='helmwing.exe' if windows else 'helmwing'
out=Path('bin')/('windows-amd64' if windows else 'linux-amd64')
out.mkdir(parents=True,exist_ok=True)
stage=out/(name+'.stage-'+str(os.getpid()))
shutil.copy2(build/'release'/name,stage)
os.replace(stage,out/name)
