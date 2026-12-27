"""The game's art, kept as numbered versions in a private GitHub repo.

    python tools/art.py check
    python tools/art.py upload [--notes "what changed"]
    python tools/art.py download [--force]

The art (`ART` in release.py: card artwork, portraits, packs, sigils, sounds,
the field's skin) isn't in this repo. `art.lock`, which is, names the version
this commit goes with. Each version is a release of the art repo, tagged
`art-v1`, `art-v2`...: `art.zip`, every file by its path here, and
`art.json`, each file's sha256 and size. A version is never changed once made.

`check` says whether your art is art.lock's version, and which files differ;
it fails (exit code 1) when they do. `upload` makes your art the next version
and writes art.lock: commit it with the change that needs the new art.
Your art must include the version before's changes: what is missing here is
missing from the new version, so it lists those files and stops, unless `--remove`.
`download` fetches art.lock's version. It adds what is missing, and stops if
that would overwrite files of yours that differ, unless `--force`. Files the
version doesn't have are left alone, and listed.

It uses `gh`, signed in to an account that can read the art repo (and write to
it, to upload), or a token in `GH_TOKEN`.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import re
import subprocess
import sys
import tempfile
import zipfile
from pathlib import Path, PurePosixPath

sys.path.insert(0, str(Path(__file__).resolve().parent))
from release import ART, ROOT, STORED  # noqa: E402  (what the game ships)

REPO = "NinjaPhase/ygo-rogue-art"
LOCK = "art.lock"
ZIP = "art.zip"
LIST = "art.json"
# Left by the system in folders it has shown.
JUNK = {"thumbs.db", "desktop.ini", ".ds_store"}

Files = dict[str, dict]


def gh(*args: str) -> str:
    try:
        res = subprocess.run(["gh", *args], capture_output=True, text=True, encoding="utf-8")
    except FileNotFoundError:
        raise SystemExit("needs GitHub's command line tool: https://cli.github.com")
    if res.returncode != 0:
        raise SystemExit(f"gh {' '.join(args[:3])} failed:\n{res.stderr.strip()}")
    return res.stdout


def sha256(path: Path) -> str:
    with open(path, "rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


def local(root: Path) -> Files:
    """Every art file under `root`: its sha256 and size, by path."""
    out = {}
    for folder in ART:
        for p in (root / folder).rglob("*"):
            if p.is_file() and p.name.lower() not in JUNK:
                out[p.relative_to(root).as_posix()] = {"sha256": sha256(p), "size": p.stat().st_size}
    return dict(sorted(out.items()))


def digest(files: Files) -> str:
    """One sha256 for them all: the same art, the same digest."""
    lines = "".join(f"{f['sha256']}  {name}\n" for name, f in sorted(files.items()))
    return hashlib.sha256(lines.encode()).hexdigest()


def differences(have: Files, want: Files) -> tuple[list[str], list[str], list[str]]:
    """The files of `want` that `have` lacks, those that differ, and those
    only `have` has."""
    missing = [n for n in want if n not in have]
    changed = [n for n in want if n in have and have[n]["sha256"] != want[n]["sha256"]]
    return missing, changed, [n for n in have if n not in want]


def show(title: str, names: list[str], most: int = 20) -> None:
    if names:
        print(f"{title}: {len(names)}")
        for n in names[:most]:
            print(f"    {n}")
        if len(names) > most:
            print(f"    ... and {len(names) - most} more")


def read_lock(root: Path) -> dict | None:
    path = root / LOCK
    return json.loads(path.read_text(encoding="utf-8")) if path.exists() else None


def need_lock(root: Path) -> dict:
    lock = read_lock(root)
    if lock is None:
        raise SystemExit(f"no {LOCK}: no version has been uploaded yet")
    return lock


def fetch(lock: dict, name: str, folder: Path) -> Path:
    """Download `name` of art.lock's version, checked."""
    gh("release", "download", lock["version"], "--repo", lock["repo"], "--pattern", name, "--dir", str(folder))
    path = folder / name
    want = lock["zip_sha256"] if name == ZIP else lock["list_sha256"]
    if sha256(path) != want:
        raise SystemExit(f"{name} of {lock['version']} isn't the one {LOCK} names: its sha256 differs")
    return path


def fetch_list(lock: dict) -> Files:
    with tempfile.TemporaryDirectory() as d:
        return json.loads(fetch(lock, LIST, Path(d)).read_text(encoding="utf-8"))


def write_zip(root: Path, files: Files, path: Path) -> None:
    with zipfile.ZipFile(path, "w", compresslevel=6) as z:
        for name in files:
            # Always the same date: the same art makes the same zip.
            info = zipfile.ZipInfo(name, (1980, 1, 1, 0, 0, 0))
            info.external_attr = 0o644 << 16
            info.compress_type = zipfile.ZIP_STORED if Path(name).suffix.lower() in STORED else zipfile.ZIP_DEFLATED
            z.writestr(info, (root / name).read_bytes())


def check(root: Path) -> int:
    lock = need_lock(root)
    have = local(root)
    if digest(have) == lock["digest"]:
        print(f"Your art is {lock['version']} ({len(have)} files).")
        return 0
    missing, changed, extra = differences(have, fetch_list(lock))
    print(f"Your art isn't {lock['version']}:")
    show("missing here", missing)
    show("different here", changed)
    show("only here", extra)
    print("`download` fetches that version; `upload` makes yours the next one.")
    return 1


def upload(root: Path, notes: str, remove: bool) -> int:
    have = local(root)
    empty = [a for a in ART if not any(n.startswith(a + "/") for n in have)]
    if empty:
        raise SystemExit(f"no art in {', '.join(empty)}")
    lock = read_lock(root)
    if lock and digest(have) == lock["digest"]:
        print(f"Nothing to upload: your art is {lock['version']}.")
        return 0
    made = [int(m.group(1)) for r in json.loads(gh("release", "list", "--repo", REPO, "--limit", "1000", "--json", "tagName")) if (m := re.fullmatch(r"art-v(\d+)", r["tagName"]))]
    last = max(made, default=0)
    if last and (lock is None or lock["version"] != f"art-v{last}"):
        raise SystemExit(f"the last version is art-v{last}, but {LOCK} says {lock['version'] if lock else 'nothing'}: "
                         f"get the newer {LOCK} (merge main), then `download`, so its art isn't left out")
    if lock:
        missing, changed, extra = differences(have, fetch_list(lock))
        show("new", extra)
        show("changed", changed)
        show("removed", missing)
        if missing and not remove:
            raise SystemExit(f"{len(missing)} files of {lock['version']} aren't here. `download` gets them back; to leave them out, `upload --remove`.")
        notes = notes or f"{len(extra)} new, {len(changed)} changed, {len(missing)} removed since {lock['version']}."
    version = f"art-v{last + 1}"
    with tempfile.TemporaryDirectory() as d:
        zip_path, list_path = Path(d) / ZIP, Path(d) / LIST
        write_zip(root, have, zip_path)
        list_path.write_bytes(json.dumps(have, indent=1, ensure_ascii=False).encode())
        new = {
            "version": version,
            "repo": REPO,
            "files": len(have),
            "digest": digest(have),
            "zip_sha256": sha256(zip_path),
            "list_sha256": sha256(list_path),
        }
        print(f"Uploading {version}: {len(have)} files, {zip_path.stat().st_size / 1e6:.0f} MB", flush=True)
        print(gh("release", "create", version, str(zip_path), str(list_path), "--repo", REPO, "--title", version, "--notes", notes or "The first version.").strip())
    (root / LOCK).write_text(json.dumps(new, indent=2) + "\n", encoding="utf-8", newline="\n")
    print(f"{LOCK} is {version}: commit it.")
    return 0


def unpack(zip_path: Path, names: list[str], want: Files, root: Path) -> None:
    """Write `names` from the zip, each checked and put in place whole. The
    old file is replaced, never written into: in a worktree it may be a hard
    link to the main checkout's."""
    with zipfile.ZipFile(zip_path) as z:
        for name in names:
            if ".." in PurePosixPath(name).parts or not any(name.startswith(a + "/") for a in ART):
                raise SystemExit(f"{zip_path.name}: {name} isn't an art file")
            data = z.read(name)
            if hashlib.sha256(data).hexdigest() != want[name]["sha256"]:
                raise SystemExit(f"{zip_path.name}: {name} is damaged")
            path = root / name
            path.parent.mkdir(parents=True, exist_ok=True)
            tmp = path.with_name(path.name + ".tmp")
            try:
                tmp.write_bytes(data)
                os.replace(tmp, path)
            finally:
                tmp.unlink(missing_ok=True)


def download(root: Path, force: bool) -> int:
    lock = need_lock(root)
    have = local(root)
    if digest(have) == lock["digest"]:
        print(f"You have {lock['version']} already.")
        return 0
    want = fetch_list(lock)
    missing, changed, extra = differences(have, want)
    if changed and not force:
        show("different here", changed)
        raise SystemExit(f"these would be overwritten with {lock['version']}'s: `download --force` to do it")
    if missing or changed:
        with tempfile.TemporaryDirectory() as d:
            print(f"Downloading {lock['version']}", flush=True)
            unpack(fetch(lock, ZIP, Path(d)), missing + changed, want, root)
    print(f"{lock['version']}: {len(missing)} files added, {len(changed)} replaced.")
    show("not in it, left alone", extra)
    return 0


def main() -> int:
    sys.stdout.reconfigure(encoding="utf-8")
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    sub = ap.add_subparsers(dest="cmd", required=True)
    sub.add_parser("check", help="is your art art.lock's version?")
    up = sub.add_parser("upload", help="make your art the next version")
    up.add_argument("--notes", default="", help="what changed")
    up.add_argument("--remove", action="store_true", help="leave out files the last version had and you don't")
    down = sub.add_parser("download", help="fetch art.lock's version")
    down.add_argument("--force", action="store_true", help="overwrite files of yours that differ")
    a = ap.parse_args()
    if a.cmd == "check":
        return check(ROOT)
    if a.cmd == "upload":
        return upload(ROOT, a.notes, a.remove)
    return download(ROOT, a.force)


if __name__ == "__main__":
    sys.exit(main())
