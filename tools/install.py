"""Copy the reviewed local build into a new, private, versioned directory."""
import argparse
import hashlib
from pathlib import Path
import subprocess
import sys
import tomllib

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))
from demo import BINARY, configure_output


def install(parent):
    version = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf8"))["package"]["version"]
    if not BINARY.is_file() or BINARY.is_symlink():
        raise SystemExit("Run tools/build.py first.")
    data = BINARY.read_bytes()
    digest = hashlib.sha256(data).hexdigest()
    folder = parent.resolve() / f"helmwing-{version}-{digest[:12]}"
    try:
        folder.mkdir(mode=0o700, parents=True)
    except FileExistsError:
        raise SystemExit(f"Destination exists. Inspect the existing installation at {folder}")
    exe = folder / BINARY.name
    with exe.open("xb") as out:
        out.write(data)
    exe.chmod(0o700)
    if exe.read_bytes() != data or subprocess.check_output([exe, "--version"], text=True).strip() != version:
        raise SystemExit(f"Installation check failed. Do not use {folder}")
    print("Installed", exe)
    print("SHA-256", digest)
    print("Run the installed executable with guide. PATH is unchanged.")


if __name__ == "__main__":
    configure_output()
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("parent", type=Path, help="A user-owned installation directory")
    install(parser.parse_args().parent)
