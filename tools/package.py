"""Build an unsigned local evaluation ZIP from the staged CLI and public files."""
import hashlib
import os
from pathlib import Path
import subprocess
import tomllib
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED

root = Path(__file__).resolve().parents[1]
os_name = "windows-amd64" if os.name == "nt" else "linux-amd64"
binary = root / "bin" / os_name / ("helmwing.exe" if os.name == "nt" else "helmwing")
version = tomllib.loads((root / "Cargo.toml").read_text(encoding="utf8"))["package"]["version"]
if subprocess.check_output([binary, "--version"], text=True).strip() != version:
    raise SystemExit("Rebuild the native executable first.")
files = {binary.name: binary}
for name in ("INCREMENT-E.md", "OPERATIONS.md", "WORKSPACE-FORMAT.md", "SPEC-FORMAT.md",
             "AGENT-CONTRACT.md", "VERIFICATION-MODEL.md", "security/helmwing.cdx.json",
             "notices/Apache-2.0.txt", "notices/MIT.txt", "notices/COPYRIGHT-library.html",
             "notices/crate-licenses.txt"):
    files[name] = root / name
for path in (root / "schemas").glob("*.schema.json"):
    files[path.relative_to(root).as_posix()] = path
for name in ("AGENTS.md", "CLAUDE.md", "quote.py", "cart.py", "verify.py"):
    files["examples/shipping/" + name] = root / "examples/shipping" / name
for folder in (root / "vendor").iterdir():
    for path in folder.glob("LICENSE*"):
        if path.is_file():
            files["notices/" + folder.name + "/" + path.name] = path
out = root / "bin" / f"helmwing-{version}-{os_name}.zip"
with ZipFile(out, "x") as archive:
    for name, path in sorted(files.items()):
        if path.is_symlink() or not path.is_file():
            raise ValueError("Expected regular distribution files")
        info = ZipInfo(name)
        info.create_system = 3
        info.external_attr = (0o100755 if path == binary else 0o100644) << 16
        archive.writestr(info, path.read_bytes(), compress_type=ZIP_DEFLATED)
with ZipFile(out) as archive:
    if archive.testzip() or set(archive.namelist()) != set(files) or any(
        archive.read(name) != source.read_bytes() for name, source in files.items()
    ):
        raise ValueError("Package verification failed")
digest = hashlib.sha256(out.read_bytes()).hexdigest()
with out.with_suffix(".zip.sha256").open("x", encoding="ascii", newline="\n") as checksum:
    checksum.write(f"{digest}  {out.name}\n")
print("Unsigned local package", out.name, digest)
