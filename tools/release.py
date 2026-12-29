"""Assemble and verify the handoff after compiling both installers."""
import hashlib
from pathlib import Path
import shutil
import tomllib

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "dist"
version = tomllib.loads((ROOT / "Cargo.toml").read_text())["workspace"]["package"]["version"]
artifacts = [OUT / f"Deathrace-{version}-{suffix}"
             for suffix in ("windows-x86_64.exe", "linux-x86_64")]
for binary, signature in zip(artifacts, (b"MZ", b"\x7fELF")):
    with binary.open("rb") as handle:
        if handle.read(len(signature)) != signature:
            raise ValueError(f"Invalid binary: {binary}")
for source in (ROOT / "docs/PLAY.md", ROOT / "assets/CREDITS.md"):
    destination = OUT / source.name
    shutil.copyfile(source, destination)
    artifacts.append(destination)
with (OUT / "SHA256SUMS").open("w", encoding="ascii", newline="\n") as checksums:
    for artifact in artifacts:
        digest = hashlib.sha256(artifact.read_bytes()).hexdigest()
        print(f"{digest}  {artifact.name}", file=checksums)
