"""Fetch the Python that ships inside PyDE's installers.

PyDE bundles a full CPython build from python-build-standalone, so a learner
needs no separate Python install and ``turtle`` works on every system. Each
archive is pinned by name and SHA-256: the download is refused if the digest
differs.

    python tools/fetch_python.py                       # this computer's target
    python tools/fetch_python.py x86_64-apple-darwin   # another target

The result is ``target/python/<target>/python``, which the packaging scripts
copy into the installers. A second run reuses the verified archive and the
unpacked folder.

Standard library only, like the rest of PyDE's Python.
"""

from __future__ import annotations

import hashlib
import platform
import shutil
import subprocess
import sys
import tarfile
import tempfile
import urllib.request
from pathlib import Path

PYTHON_VERSION = "3.14.10"
RELEASE = "20261201"
BASE_URL = (
    "https://github.com/astral-sh/python-build-standalone"
    f"/releases/download/{RELEASE}"
)

# The "stripped" builds leave out debug symbols, which learners never need.
# Digests are the ones GitHub lists for release 20261201.
PINS = {
    "x86_64-pc-windows-msvc": (
        "9da2532eff1a9e6615487c342e62dfc023ade01e7c1d55e87ad68b2a034599d3"
    ),
    "aarch64-apple-darwin": (
        "3106ec6408d5b9ebbb759ca09a1206e5191223d571af57de5fb34fe8c30fa703"
    ),
    "x86_64-apple-darwin": (
        "644e71fbc22f61118444e0efaa3a20ef1d427c4ebe345916acded7f02f44d8ad"
    ),
    "x86_64-unknown-linux-gnu": (
        "5fb0ad8fb10728de5e0edc7d70b816263cbeed6760cea9d0bcd9846fd2039589"
    ),
}

# Python's own test suites are about a third of the unpacked size and never
# run on a learner's computer.
TRIMMED = ("test", "idlelib/idle_test")

ROOT = Path(__file__).resolve().parent.parent


def archive_name(target: str) -> str:
    return (f"cpython-{PYTHON_VERSION}+{RELEASE}-{target}"
            "-install_only_stripped.tar.gz")


def host_target() -> str:
    machine = platform.machine().lower()
    if sys.platform == "win32":
        return "x86_64-pc-windows-msvc"
    if sys.platform == "darwin":
        if machine in ("arm64", "aarch64"):
            return "aarch64-apple-darwin"
        return "x86_64-apple-darwin"
    return "x86_64-unknown-linux-gnu"


def sha256(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for block in iter(lambda: handle.read(1 << 20), b""):
            digest.update(block)
    return digest.hexdigest()


def download(target: str, downloads: Path) -> Path:
    name = archive_name(target)
    archive = downloads / name
    expected = PINS[target]
    if archive.is_file() and sha256(archive) == expected:
        return archive
    downloads.mkdir(parents=True, exist_ok=True)
    url = f"{BASE_URL}/{name.replace('+', '%2B')}"
    print(f"Downloading {url}")
    partial = archive.with_suffix(".part")
    with urllib.request.urlopen(url, timeout=120) as response:
        with partial.open("wb") as out:
            shutil.copyfileobj(response, out)
    actual = sha256(partial)
    if actual != expected:
        partial.unlink()
        sys.exit(f"{name}: SHA-256 is {actual}, expected {expected}. "
                 "Nothing was kept.")
    partial.replace(archive)
    return archive


def stdlib_dir(python: Path) -> Path:
    if (python / "Lib").is_dir():
        return python / "Lib"
    return next((python / "lib").glob("python3.*"))


def interpreter(python: Path) -> Path:
    if (python / "python.exe").is_file():
        return python / "python.exe"
    return python / "bin" / "python3"


def precompile(python: Path) -> None:
    """Compile every module ahead of time.

    The archive has about half of them compiled. Inside a Mac app or under
    /usr/lib the folder is read-only, so the rest would be compiled again on
    every run. "unchecked-hash" files stay valid however the installer sets
    the files' dates.
    """
    lib = stdlib_dir(python)
    command = [
        str(interpreter(python)), "-I", "-m", "compileall", "-q", "-f",
        "-j", "0", "--invalidation-mode", "unchecked-hash", str(lib),
    ]
    result = subprocess.run(command, capture_output=True, text=True)
    if result.returncode != 0:
        # Say which files, but go on: a module that does not compile here is
        # one Python could not import either.
        print(result.stdout.strip(), file=sys.stderr)


def unpack(archive: Path, dest: Path, compile_modules: bool) -> Path:
    """Unpack into ``dest/python``, replacing an older copy only when done."""
    python = dest / "python"
    stamp = python / ".pyde-archive"
    if stamp.is_file():
        if stamp.read_text(encoding="utf-8").strip() == archive.name:
            return python
    dest.mkdir(parents=True, exist_ok=True)
    work = Path(tempfile.mkdtemp(prefix="unpack-", dir=dest))
    try:
        with tarfile.open(archive) as tar:
            # The "data" filter refuses absolute paths, links that leave the
            # folder and device files.
            tar.extractall(work, filter="data")
        unpacked = work / "python"
        lib = stdlib_dir(unpacked)
        for part in TRIMMED:
            shutil.rmtree(lib / part, ignore_errors=True)
        # Only this computer's own target can run its interpreter.
        if compile_modules:
            precompile(unpacked)
        stamp_text = archive.name + "\n"
        (unpacked / ".pyde-archive").write_text(stamp_text, encoding="utf-8")
        if python.exists():
            shutil.rmtree(python)
        unpacked.replace(python)
    finally:
        shutil.rmtree(work, ignore_errors=True)
    return python


def main(argv: list[str]) -> int:
    target = argv[1] if len(argv) > 1 else host_target()
    if target not in PINS:
        known = ", ".join(PINS)
        print(f"No Python is pinned for {target}. Known: {known}",
              file=sys.stderr)
        return 2
    base = ROOT / "target" / "python"
    archive = download(target, base / "downloads")
    own = target == host_target()
    python = unpack(archive, base / target, compile_modules=own)
    print(python)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
