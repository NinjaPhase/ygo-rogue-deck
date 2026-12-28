"""Build the game's release: one file to hand out, `dist/ygo-rogue.zip`,
with the game for Windows and for Linux, and the two files the game updates
itself from (see `duel_core::update`).

    python tools/release.py [--tag vX.Y.Z] [--out dist] [--features story] [--previous vX.Y.Z]

GitHub does this by itself for every tag `vX.Y.Z` pushed, and publishes the
release (`.github/workflows/release.yml`): run it here only to try a release,
or if that can't. On Windows it builds the Windows game, then runs itself in
WSL to build the Linux one (WSL's Ubuntu needs Rust and the game's build
libraries: libxkbcommon, libasound2, libudev, libwayland, libvulkan,
libfontconfig, each `-dev`).

The version is the git tag: `--tag`, else `DUEL_VERSION`, else the tag the
checkout is at. It is built into the game (`core/src/version.rs`), and the
card scripts are compiled for it, beside the repo's own: nothing in the repo
changes for a release, `Cargo.toml` included. The script stops if that
release exists already.

The workflow does it in steps, on several machines:

    --check             only whether the tag can be released
    --make game         only this system's game, into `--out`
    --make scripts      only the card scripts, into `--out`
    --made DIR          all but those: they are in DIR

Each build has every path from the machine that built it rewritten (your
home folder, cargo's and rustup's folders, the repo), so the game carries
no user name or folder layout; the script then checks each for any that
slipped through and stops if it finds one.

The zip holds `YGO Rogue - Deck Edition/`: `YGO Rogue.exe` (Windows),
`ygo-rogue` and `run.sh` to start it (Linux: x86-64, glibc 2.35 or newer),
NOTICE.txt and `assets/`: the data and icons from the repo, and the art
(card artwork and faces, portraits, packs, sigils, sounds, the field skin)
from your `assets/`. The art isn't in the repo (see the README); the
script stops if any of it is missing.

Set `DUEL_SAVE_KEY` (environment or `.env`) for a real release: save files
are signed with it (see the README).

Besides the zip it writes:

- `manifest.json`: every file in the game's folder, with its sha256 and
  size, and the files the release before had that this one doesn't;
- `vX.Y.Z.patch`: a zip of the files added or changed since the release
  before (both games included), laid out as the game's folder is.

The release before is the highest version below this one on GitHub (or
`--previous`); its manifest comes from there with `gh`. Without one (the
first release with an updater) there is no patch: players update from the
full zip. The game is always built with the `updater`, `telemetry` and
`spirit` features; Story Mode isn't ready for a release (`--features story`
puts it in). Publish all three files with the `gh release create` line it prints.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import platform
import re
import shutil
import subprocess
import sys
import tempfile
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
NAME = "YGO Rogue - Deck Edition"
WINDOWS_GAME = "YGO Rogue.exe"
LINUX_GAME = "ygo-rogue"
ZIP = "ygo-rogue.zip"
MANIFEST = "manifest.json"
# A release's features, in place of the game's default ones: it updates
# itself, sends duel logs, and has Spirit Mode on its title menu.
FEATURES = ["updater", "telemetry", "spirit"]
# The telemetry server's key, built into the game (core/build.rs).
TELEMETRY_KEY = ROOT / "telemetry" / "keys" / "telemetry.key"

# What the game is made of: everything it reads from `assets/` is in one of
# these (a test, `ui/src/paths.rs`'s `the_release_ships_every_asset_the_game_reads`,
# fails if not), and the Steam Deck deploy stages these same paths
# (`--list`). In the repo, and always shipped: all of `assets/data` (the
# card database and its compiled YGOScript for cards and sigils, the
# duelists' boosters, the AI, Rogue and Story Mode), so a new file there
# ships without a change here.
DATA = ["assets/data", "assets/img/gamepad", "assets/img/icons"]
# Supplied separately (not in the repo). `assets/fonts` is built into the
# game; `assets/img/cards` (the uncropped art) isn't read.
ART = ["assets/img/cards_cropped", "assets/img/card_face", "assets/img/duelists", "assets/img/packs", "assets/img/sigils", "assets/img/spirits", "assets/img/ui",
       "assets/sound", "assets/textures"]
# Build settings passed on to WSL when they're set in Windows' environment.
SETTINGS = ["DUEL_VERSION", "DUEL_SAVE_KEY", "DUEL_TELEMETRY_URL", "DUEL_TELEMETRY_KEY", "DUEL_UPDATE_REPO"]
# Where the compiled scripts are, and what ygoc writes: them, and which cards
# have none, in the database.
CARDS = "assets/data/cards"
SCRIPTS = ["cards.dat", "cards.idx", "sigils.dat", "sigils.idx"]
CARD_DB = "cards.db"
# Compressed already: stored as they are.
STORED = {".png", ".jpg", ".jpeg", ".webp", ".mp3", ".ogg"}

RUN_SH = """\
#!/bin/sh
# Starts YGO Rogue - Deck Edition, wherever it was unpacked.
cd "$(dirname "$0")" || exit 1
missing=$(ldd ./ygo-rogue 2>/dev/null | awk '/not found/ { print $1 }')
if [ -n "$missing" ]; then
    echo "YGO Rogue needs these libraries, which aren't installed:" >&2
    echo "$missing" | sed 's/^/    /' >&2
    echo "Install them with your package manager, then run this again." >&2
    exit 1
fi
# On a Steam Deck, Gamescope reports a tiny screen, so gpui guesses a ~2x
# scale and draws a window twice the screen's size: the Deck is 1:1.
if grep -qs Valve /sys/devices/virtual/dmi/id/sys_vendor; then
    export GPUI_X11_SCALE_FACTOR="${GPUI_X11_SCALE_FACTOR:-1}"
fi
exec ./ygo-rogue "$@"
"""


def wsl_path(path: Path) -> str:
    """`path` as WSL sees it."""
    return subprocess.run(["wsl", "--exec", "wslpath", "-a", str(path.resolve())], capture_output=True, text=True, check=True).stdout.strip()


def build_in_wsl(out: Path, features: str | None) -> Path:
    """Build the Linux game in WSL (this script, `--make game`); returns it."""
    out.mkdir(parents=True, exist_ok=True)
    argv = ["--make", "game", "--out", wsl_path(out)] + (["--features", features] if features else [])
    env = dict(os.environ)
    passed = [k for k in SETTINGS if k in env]
    if passed:
        env["WSLENV"] = ":".join(filter(None, [env.get("WSLENV", "")] + [f"{k}/u" for k in passed]))
    script = wsl_path(Path(__file__))
    print("==> in WSL:", script, *argv)
    # A login shell, for cargo on the PATH.
    cmd = ["wsl", "--exec", "bash", "-l", "-c", 'exec python3 "$0" "$@"', script, *argv]
    if subprocess.run(cmd, env=env).returncode != 0:
        raise SystemExit("The Linux build failed.")
    return out / LINUX_GAME


def remaps() -> list[tuple[Path, str]]:
    """The machine's paths and what they become. rustc uses the last
    match, so the more specific come later."""
    home = Path.home()
    cargo = Path(os.environ.get("CARGO_HOME", home / ".cargo"))
    rustup = Path(os.environ.get("RUSTUP_HOME", home / ".rustup"))
    return [(home, "~"), (cargo, "/cargo"), (rustup, "/rustup"), (ROOT, "/ygo-rogue")]


def target_dir() -> Path:
    """Where cargo builds: in WSL, off the Windows drive (building there is slow)."""
    if str(ROOT).startswith("/mnt/"):
        return Path.home() / ".cache" / "ygo-rogue" / "target"
    return ROOT / "target" / "dist"


def build(features: str | None) -> Path:
    """Build the game for this system; returns it, checked for leaks."""
    flags = [f for f in os.environ.get("CARGO_ENCODED_RUSTFLAGS", "").split("\x1f") if f]
    flags += [f.strip() for f in os.environ.get("RUSTFLAGS", "").split() if f.strip()]
    for path, to in remaps():
        flags.append(f"--remap-path-prefix={path}={to}")
    env = dict(os.environ, CARGO_ENCODED_RUSTFLAGS="\x1f".join(flags))
    env.pop("RUSTFLAGS", None)
    target = target_dir()
    cmd = ["cargo", "build", "--release", "-p", "duel_ui", "--target-dir", str(target), "--no-default-features"]
    if features:
        cmd += ["--features", features]
    print("==>", " ".join(cmd))
    subprocess.run(cmd, cwd=ROOT, env=env, check=True)
    exe = target / "release" / ("duel_ui.exe" if platform.system() == "Windows" else "duel_ui")
    if found := leaks(exe):
        raise SystemExit("The game still holds paths from this machine:\n  " + "\n  ".join(found))
    return exe


def make_game(out: Path, features: str) -> Path:
    """Build this system's game into `out`."""
    if not TELEMETRY_KEY.exists() and not os.environ.get("DUEL_TELEMETRY_KEY"):
        raise SystemExit(f"Without {TELEMETRY_KEY.relative_to(ROOT)}, the release couldn't send duel logs (see telemetry/keys/README.md).")
    exe = build(features)
    out.mkdir(parents=True, exist_ok=True)
    return Path(shutil.copyfile(exe, out / (WINDOWS_GAME if platform.system() == "Windows" else LINUX_GAME)))


def make_scripts(out: Path) -> None:
    """Compile the cards and sigils for this version into `out`, with a copy
    of the card database."""
    out.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(ROOT / CARDS / CARD_DB, out / CARD_DB)
    cmd = ["cargo", "run", "-p", "duel_core", "--example", "ygoc", "--target-dir", str(target_dir()), "--", "core/scripts", "-o", str(out)]
    print("==>", " ".join(cmd), flush=True)
    subprocess.run(cmd, cwd=ROOT, check=True)


def leaks(exe: Path) -> list[str]:
    """The machine's paths still in `exe`, in either slash style."""
    data = exe.read_bytes().lower()
    found = []
    for path, _ in remaps():
        for form in {str(path), path.as_posix(), str(path).replace("\\", "\\\\")}:
            if form.lower().encode() in data:
                found.append(form)
    user = Path.home().name
    if f"users\\{user}".lower().encode() in data or f"/home/{user}".lower().encode() in data:
        found.append(f"the user name {user!r}")
    # The Windows user's folder, as WSL sees it.
    if b"/mnt/c/users/" in data:
        found.append("a /mnt/c/Users/ path")
    return sorted(set(found))


def add(z: zipfile.ZipFile, src: Path, name: str, mode: int = 0o644) -> tuple[str, int]:
    """`src` into the zip as `name`, with Unix permissions `mode` (kept by
    `unzip` on Linux); returns its sha256 and size."""
    info = zipfile.ZipInfo(name, date_time=(1980, 1, 1, 0, 0, 0))
    info.create_system = 3  # Unix: its permissions are read
    info.external_attr = (0o100000 | mode) << 16
    info.compress_type = zipfile.ZIP_STORED if src.suffix.lower() in STORED else zipfile.ZIP_DEFLATED
    h = hashlib.sha256()
    size = 0
    with open(src, "rb") as f, z.open(info, "w") as w:
        while chunk := f.read(1 << 20):
            w.write(chunk)
            h.update(chunk)
            size += len(chunk)
    return h.hexdigest(), size


# A file of the game: its path in the game's folder, where it comes from,
# its Unix permissions.
Part = tuple[str, Path, int]


def parts(made: Path, run_sh: Path) -> list[Part]:
    """Every file of the game; `made` has the games and the scripts."""
    out: list[Part] = [
        (WINDOWS_GAME, made / WINDOWS_GAME, 0o755),
        (LINUX_GAME, made / LINUX_GAME, 0o755),
        ("run.sh", run_sh, 0o755),
        ("NOTICE.txt", ROOT / "NOTICE", 0o644),
    ]
    for rel in DATA + ART:
        src = ROOT / rel
        files = [src] if src.is_file() else sorted(p for p in src.rglob("*") if p.is_file())
        out += [(f.relative_to(ROOT).as_posix(), f, 0o644) for f in files]
    # The scripts compiled for this version, in place of the repo's.
    ours = {f"{CARDS}/{n}": made / n for n in [*SCRIPTS, CARD_DB]}
    return [(name, ours.get(name, src), mode) for name, src, mode in out]


def pack(files: list[Part], out: Path) -> tuple[Path, dict[str, dict]]:
    """The zip: every file under `NAME/`. Returns it and each file's sha256
    and size."""
    zip_path = out / ZIP
    tmp = out / f"{ZIP}.tmp"
    print(f"==> {zip_path}")
    entries = {}
    try:
        with zipfile.ZipFile(tmp, "w", compresslevel=6) as z:
            for name, src, mode in files:
                sha, size = add(z, src, f"{NAME}/{name}", mode)
                entries[name] = {"sha256": sha, "size": size}
        tmp.replace(zip_path)
    finally:
        tmp.unlink(missing_ok=True)
    return zip_path, entries


def write_patch(files: list[Part], changed: list[str], path: Path) -> None:
    """The patch: the `changed` files, by their paths in the game's folder."""
    print(f"==> {path} ({len(changed)} files)")
    tmp = path.with_suffix(".tmp")
    try:
        with zipfile.ZipFile(tmp, "w", compresslevel=6) as z:
            for name, src, mode in files:
                if name in changed:
                    add(z, src, name, mode)
        tmp.replace(path)
    finally:
        tmp.unlink(missing_ok=True)


def release_tag(asked: str | None) -> str:
    """The tag to release: the one asked for, else the one HEAD has."""
    tag = asked or os.environ.get("DUEL_VERSION")
    if not tag:
        res = subprocess.run(["git", "describe", "--tags", "--exact-match", "--match", "v*", "HEAD"], cwd=ROOT, capture_output=True, text=True)
        tag = res.stdout.strip()
    if not tag:
        raise SystemExit("Which version? This commit has no tag: give one with --tag vX.Y.Z.")
    if not tag.startswith("v") or not semver_key(tag) or "+" in tag:
        raise SystemExit(f"{tag} isn't a version tag: vX.Y.Z, or vX.Y.Z-beta.1 for a pre-release.")
    return tag


def check_scripts(made: Path, tag: str) -> None:
    """Stop if the compiled cards and sigils aren't this version's: each file
    says which it was compiled for (after 4 bytes), and the game won't read
    another's."""
    want = bytes(semver_key(tag)[:3])
    for name in SCRIPTS:
        with open(made / name, "rb") as f:
            have = f.read(7)[4:]
        if have != want:
            raise SystemExit(f"{name} is for {'.'.join(map(str, have))}, the game is {tag}.")


def semver_key(tag: str):
    """A version tag's sort key (a pre-release before its release), or None."""
    m = re.fullmatch(r"v?(\d+)\.(\d+)\.(\d+)(?:-([0-9A-Za-z.-]+))?(?:\+.*)?", tag)
    if not m:
        return None
    pre = m.group(4)
    ids = tuple((0, int(p), "") if p.isdigit() else (1, 0, p) for p in pre.split(".")) if pre else ()
    return (int(m.group(1)), int(m.group(2)), int(m.group(3)), 0 if pre else 1, ids)


def release_tags() -> list[str]:
    """The tags of the repo's releases on GitHub (drafts too)."""
    res = subprocess.run(["gh", "release", "list", "--limit", "200", "--json", "tagName"], cwd=ROOT, capture_output=True, text=True)
    if res.returncode != 0:
        raise SystemExit(f"gh release list failed (is gh signed in?):\n{res.stderr}")
    return [r["tagName"] for r in json.loads(res.stdout)]


def previous_manifest(tag: str) -> dict | None:
    """Release `tag`'s manifest, or None if it has none."""
    with tempfile.TemporaryDirectory() as d:
        res = subprocess.run(["gh", "release", "download", tag, "-p", MANIFEST, "-D", d], cwd=ROOT, capture_output=True, text=True)
        path = Path(d) / MANIFEST
        if res.returncode != 0 or not path.exists():
            return None
        return json.loads(path.read_text(encoding="utf-8"))


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--tag", help="the version, vX.Y.Z (default: DUEL_VERSION, else the tag this commit has)")
    ap.add_argument("--out", type=Path, default=ROOT / "dist")
    ap.add_argument("--features", help="more features, besides updater, telemetry and spirit")
    ap.add_argument("--previous", help="the release to patch from (default: the highest version below this one)")
    ap.add_argument("--check", action="store_true", help="only see that the tag can be released")
    ap.add_argument("--make", choices=["game", "scripts"], help="only build this system's game, or the scripts, into --out")
    ap.add_argument("--made", type=Path, help="the folder with both games and the scripts, made already")
    ap.add_argument("--list", choices=["data", "art", "all"], help="print the paths shipped (data, art or both), one a line, and stop")
    ap.add_argument("--run-sh", action="store_true", help="print the Linux launcher (run.sh) and stop")
    args = ap.parse_args()
    out = args.out.resolve()

    if args.list:
        print("\n".join({"data": DATA, "art": ART, "all": DATA + ART}[args.list]))
        return 0
    if args.run_sh:
        sys.stdout.write(RUN_SH)
        return 0

    tag = release_tag(args.tag)
    # Built into the game (core/src/version.rs), in WSL too.
    os.environ["DUEL_VERSION"] = tag
    features = ",".join(filter(None, [*FEATURES, args.features]))
    if args.make == "game":
        make_game(out, features)
        return 0
    if args.make == "scripts":
        make_scripts(out)
        check_scripts(out, tag)
        return 0

    tags = release_tags()
    if tag in tags:
        print(f"{tag} is released already.", file=sys.stderr)
        return 1
    if args.check:
        print(f"{tag} can be released.")
        return 0
    if not args.made and platform.system() != "Windows":
        print("Run the release on Windows: it builds the Windows game, and the Linux one in WSL.", file=sys.stderr)
        return 1
    missing = [rel for rel in DATA + ART if not (ROOT / rel).exists()]
    if missing:
        print("The release needs these, which aren't here:", *missing, sep="\n  ", file=sys.stderr)
        return 1
    if args.previous:
        previous = args.previous
    else:
        older = sorted((t for t in tags if semver_key(t) and semver_key(t) < semver_key(tag)), key=semver_key)
        previous = older[-1] if older else None
    before = previous_manifest(previous) if previous else None
    if previous and before is None:
        print(f"    {previous} has no {MANIFEST}: no patch this time (players update from the full zip).")

    out.mkdir(parents=True, exist_ok=True)
    made = args.made.resolve() if args.made else out / ".made"
    if not args.made:
        make_scripts(made)
        make_game(made, features)
        build_in_wsl(made, args.features)
    check_scripts(made, tag)
    run_sh = out / "run.sh.tmp"
    run_sh.write_text(RUN_SH, newline="\n")
    try:
        files = parts(made, run_sh)
        zip_path, entries = pack(files, out)
        manifest = {"version": tag[1:], "files": entries, "removed": []}
        assets = [zip_path, out / MANIFEST]
        if before is not None:
            old = before.get("files", {})
            changed = [n for n, e in entries.items() if old.get(n, {}).get("sha256") != e["sha256"]]
            manifest["removed"] = sorted(n for n in old if n not in entries)
            patch = out / f"{tag}.patch"
            write_patch(files, changed, patch)
            assets.append(patch)
        (out / MANIFEST).write_text(json.dumps(manifest, indent=1, sort_keys=True), encoding="utf-8")
    finally:
        if not args.made:
            shutil.rmtree(made)
        run_sh.unlink(missing_ok=True)
    for a in assets:
        print(f"    {a.name}: {a.stat().st_size / 1e6:.1f} MB")
    print("Publish it with (add --prerelease for a test release):")
    print(f'    gh release create {tag} --title "{tag}" ' + " ".join(f'"{a.relative_to(ROOT) if a.is_relative_to(ROOT) else a}"' for a in assets))
    return 0


if __name__ == "__main__":
    sys.exit(main())
