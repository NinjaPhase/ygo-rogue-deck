"""Build the game's release: one file to hand out, `dist/ygo-rogue-linux.tar.gz`.

    python tools/release.py [--out dist] [--features telemetry]

The release is for Linux. Run on Windows, the script runs itself in WSL
(its Ubuntu needs Rust and the game's build libraries: libxkbcommon,
libasound2, libudev, libwayland, libvulkan, libfontconfig, each `-dev`).

It builds `duel_ui` in release mode with every path from the machine that
built it rewritten (your home folder, cargo's and rustup's folders, the
repo), so the game carries no user name or folder layout; it then checks
the game for any that slipped through and stops if it finds one.

The tarball holds `YGO Rogue - Deck Edition/`: the game (`ygo-rogue`),
`run.sh` to start it, NOTICE.txt and `assets/`: the data and icons from
the repo, and the art (card artwork and faces, portraits, packs, sigils,
sounds, the field skin) from your `assets/`. The art isn't in the repo (see
the README); the script stops if any of it is missing.

Set `DUEL_SAVE_KEY` (environment or `.env`) for a real release: save files
are signed with it (see the README).
"""

from __future__ import annotations

import argparse
import os
import platform
import subprocess
import sys
import tarfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
NAME = "YGO Rogue - Deck Edition"
GAME = "ygo-rogue"
TARBALL = "ygo-rogue-linux.tar.gz"

# In the repo, and always shipped.
DATA = ["assets/data/cards/cards.db", "assets/data/cards/packs", "assets/data/ai", "assets/data/rogue",
        "assets/img/gamepad", "assets/img/icons"]
# Supplied separately (not in the repo).
ART = ["assets/img/cards_cropped", "assets/img/card_face", "assets/img/duelists", "assets/img/packs", "assets/img/sigils", "assets/img/ui",
       "assets/sound", "assets/textures"]
# Build settings passed on to WSL when they're set in Windows' environment.
SETTINGS = ["DUEL_SAVE_KEY", "DUEL_TELEMETRY_URL", "DUEL_TELEMETRY_KEY"]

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
exec ./ygo-rogue "$@"
"""


def wsl_path(path: Path) -> str:
    """`path` as WSL sees it."""
    return subprocess.run(["wsl", "--exec", "wslpath", "-a", str(path.resolve())], capture_output=True, text=True, check=True).stdout.strip()


def in_wsl(argv: list[str]) -> int:
    """Run this script, with `argv`, in WSL."""
    script = wsl_path(Path(__file__))
    env = dict(os.environ)
    passed = [k for k in SETTINGS if k in env]
    if passed:
        env["WSLENV"] = ":".join(filter(None, [env.get("WSLENV", "")] + [f"{k}/u" for k in passed]))
    print("==> in WSL:", script, *argv)
    # A login shell, for cargo on the PATH.
    cmd = ["wsl", "--exec", "bash", "-l", "-c", 'exec python3 "$0" "$@"', script, *argv]
    return subprocess.run(cmd, env=env).returncode


def remaps() -> list[tuple[Path, str]]:
    """The machine's paths and what they become. rustc uses the last
    match, so the more specific come later."""
    home = Path.home()
    cargo = Path(os.environ.get("CARGO_HOME", home / ".cargo"))
    rustup = Path(os.environ.get("RUSTUP_HOME", home / ".rustup"))
    return [(home, "~"), (cargo, "/cargo"), (rustup, "/rustup"), (ROOT, "/ygo-rogue")]


def target_dir() -> Path:
    """Where cargo builds: off the Windows drive in WSL (building there is slow)."""
    if str(ROOT).startswith("/mnt/"):
        return Path.home() / ".cache" / "ygo-rogue" / "target"
    return ROOT / "target" / "dist"


def build(features: str | None) -> Path:
    flags = [f for f in os.environ.get("CARGO_ENCODED_RUSTFLAGS", "").split("\x1f") if f]
    flags += [f.strip() for f in os.environ.get("RUSTFLAGS", "").split() if f.strip()]
    for path, to in remaps():
        flags.append(f"--remap-path-prefix={path}={to}")
    env = dict(os.environ, CARGO_ENCODED_RUSTFLAGS="\x1f".join(flags))
    env.pop("RUSTFLAGS", None)
    target = target_dir()
    cmd = ["cargo", "build", "--release", "-p", "duel_ui", "--target-dir", str(target)]
    if features:
        cmd += ["--features", features]
    print("==>", " ".join(cmd))
    subprocess.run(cmd, cwd=ROOT, env=env, check=True)
    return target / "release" / "duel_ui"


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


def tidy(info: tarfile.TarInfo) -> tarfile.TarInfo:
    """No owner from this machine, and ordinary permissions (from WSL every
    file on the Windows drive looks executable)."""
    info.uid = info.gid = 0
    info.uname = info.gname = ""
    if info.isdir() or info.name.endswith((f"/{GAME}", "/run.sh")):
        info.mode = 0o755
    else:
        info.mode = 0o644
    return info


def pack(exe: Path, out: Path) -> Path:
    """The tarball: the game, run.sh, NOTICE.txt and the assets, under `NAME/`."""
    out.mkdir(parents=True, exist_ok=True)
    tar_path = out / TARBALL
    tmp = out / f"{TARBALL}.tmp"
    run_sh = out / "run.sh.tmp"
    run_sh.write_text(RUN_SH, newline="\n")
    print(f"==> {tar_path}")
    try:
        with tarfile.open(tmp, "w:gz", compresslevel=6) as tar:
            tar.add(exe, f"{NAME}/{GAME}", filter=tidy)
            tar.add(run_sh, f"{NAME}/run.sh", filter=tidy)
            tar.add(ROOT / "NOTICE", f"{NAME}/NOTICE.txt", filter=tidy)
            for rel in DATA + ART:
                tar.add(ROOT / rel, f"{NAME}/{rel}", filter=tidy)
        tmp.replace(tar_path)
    finally:
        run_sh.unlink(missing_ok=True)
        tmp.unlink(missing_ok=True)
    return tar_path


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--out", type=Path, default=ROOT / "dist")
    ap.add_argument("--features")
    args = ap.parse_args()

    if platform.system() == "Windows":
        args.out.mkdir(parents=True, exist_ok=True)
        argv = ["--out", wsl_path(args.out)] + (["--features", args.features] if args.features else [])
        return in_wsl(argv)
    if platform.system() != "Linux":
        print("The release is built on Linux (or from Windows, in WSL).", file=sys.stderr)
        return 1

    missing = [rel for rel in DATA + ART if not (ROOT / rel).exists()]
    if missing:
        print("The release needs these, which aren't here:", *missing, sep="\n  ", file=sys.stderr)
        return 1
    exe = build(args.features)
    if found := leaks(exe):
        print("The game still holds paths from this machine:", *found, sep="\n  ", file=sys.stderr)
        return 1
    tar_path = pack(exe, args.out.resolve())
    print(f"    {tar_path.stat().st_size / 1e6:.0f} MB")
    return 0


if __name__ == "__main__":
    sys.exit(main())
