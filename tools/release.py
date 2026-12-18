"""Build the game's release: one file to hand out, `dist/ygo-rogue.zip`,
with the game for Windows and for Linux.

    python tools/release.py [--out dist] [--features telemetry]

Run it on Windows: it builds the Windows game, then runs itself in WSL to
build the Linux one (WSL's Ubuntu needs Rust and the game's build
libraries: libxkbcommon, libasound2, libudev, libwayland, libvulkan,
libfontconfig, each `-dev`).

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
"""

from __future__ import annotations

import argparse
import os
import platform
import subprocess
import sys
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
NAME = "YGO Rogue - Deck Edition"
WINDOWS_GAME = "YGO Rogue.exe"
LINUX_GAME = "ygo-rogue"
ZIP = "ygo-rogue.zip"

# In the repo, and always shipped.
DATA = ["assets/data/cards/cards.db", "assets/data/cards/packs", "assets/data/ai", "assets/data/rogue",
        "assets/img/gamepad", "assets/img/icons"]
# Supplied separately (not in the repo).
ART = ["assets/img/cards_cropped", "assets/img/card_face", "assets/img/duelists", "assets/img/packs", "assets/img/sigils", "assets/img/ui",
       "assets/sound", "assets/textures"]
# Build settings passed on to WSL when they're set in Windows' environment.
SETTINGS = ["DUEL_SAVE_KEY", "DUEL_TELEMETRY_URL", "DUEL_TELEMETRY_KEY"]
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
    """Build the Linux game in WSL (this script, `--linux-only`); returns it."""
    out.mkdir(parents=True, exist_ok=True)
    argv = ["--linux-only", "--out", wsl_path(out)] + (["--features", features] if features else [])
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
    cmd = ["cargo", "build", "--release", "-p", "duel_ui", "--target-dir", str(target)]
    if features:
        cmd += ["--features", features]
    print("==>", " ".join(cmd))
    subprocess.run(cmd, cwd=ROOT, env=env, check=True)
    exe = target / "release" / ("duel_ui.exe" if platform.system() == "Windows" else "duel_ui")
    if found := leaks(exe):
        raise SystemExit("The game still holds paths from this machine:\n  " + "\n  ".join(found))
    return exe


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


def add(z: zipfile.ZipFile, src: Path, name: str, mode: int = 0o644) -> None:
    """`src` into the zip as `name`, with Unix permissions `mode` (kept by
    `unzip` on Linux)."""
    info = zipfile.ZipInfo(name, date_time=(1980, 1, 1, 0, 0, 0))
    info.create_system = 3  # Unix: its permissions are read
    info.external_attr = (0o100000 | mode) << 16
    info.compress_type = zipfile.ZIP_STORED if src.suffix.lower() in STORED else zipfile.ZIP_DEFLATED
    with open(src, "rb") as f, z.open(info, "w") as w:
        while chunk := f.read(1 << 20):
            w.write(chunk)


def pack(windows: Path, linux: Path, out: Path) -> Path:
    """The zip: both games, run.sh, NOTICE.txt and the assets, under `NAME/`."""
    zip_path = out / ZIP
    tmp = out / f"{ZIP}.tmp"
    run_sh = out / "run.sh.tmp"
    run_sh.write_text(RUN_SH, newline="\n")
    print(f"==> {zip_path}")
    try:
        with zipfile.ZipFile(tmp, "w", compresslevel=6) as z:
            add(z, windows, f"{NAME}/{WINDOWS_GAME}", 0o755)
            add(z, linux, f"{NAME}/{LINUX_GAME}", 0o755)
            add(z, run_sh, f"{NAME}/run.sh", 0o755)
            add(z, ROOT / "NOTICE", f"{NAME}/NOTICE.txt")
            for rel in DATA + ART:
                src = ROOT / rel
                files = [src] if src.is_file() else sorted(p for p in src.rglob("*") if p.is_file())
                for f in files:
                    add(z, f, f"{NAME}/{f.relative_to(ROOT).as_posix()}")
        tmp.replace(zip_path)
    finally:
        run_sh.unlink(missing_ok=True)
        tmp.unlink(missing_ok=True)
    return zip_path


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--out", type=Path, default=ROOT / "dist")
    ap.add_argument("--features")
    ap.add_argument("--linux-only", action="store_true", help=argparse.SUPPRESS)  # the WSL half
    args = ap.parse_args()
    out = args.out.resolve()

    if args.linux_only:
        exe = build(args.features)
        out.mkdir(parents=True, exist_ok=True)
        (out / LINUX_GAME).write_bytes(exe.read_bytes())
        return 0
    if platform.system() != "Windows":
        print("Run the release on Windows: it builds the Windows game, and the Linux one in WSL.", file=sys.stderr)
        return 1

    missing = [rel for rel in DATA + ART if not (ROOT / rel).exists()]
    if missing:
        print("The release needs these, which aren't here:", *missing, sep="\n  ", file=sys.stderr)
        return 1
    windows = build(args.features)
    staged = out / ".linux"
    linux = build_in_wsl(staged, args.features)
    try:
        zip_path = pack(windows, linux, out)
    finally:
        linux.unlink(missing_ok=True)
        staged.rmdir()
    print(f"    {zip_path.stat().st_size / 1e6:.0f} MB")
    return 0


if __name__ == "__main__":
    sys.exit(main())
