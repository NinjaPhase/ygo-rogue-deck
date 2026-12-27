"""Build the game for a browser, and serve it to try it (docs/WEB.md).

    python tools/web.py build [--dev] [--out target/web]
    python tools/web.py serve [--port 8080] [--out target/web]

`build` leaves a folder any web server can serve as it is. It needs the
wasm target and wasm-bindgen, of the version Cargo.lock has:

    rustup target add wasm32-unknown-unknown
    cargo install wasm-bindgen-cli --version <version> --locked

`--dev` builds the game unoptimized: quicker to build, slow to play.
"""

from __future__ import annotations

import argparse
import functools
import http.server
import json
import os
import re
import shutil
import struct
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools"))
from release import ART, DATA, check_scripts  # noqa: E402  (what the game ships)

TARGET = "wasm32-unknown-unknown"
# Fetched in one download before the game starts; the rest as it is shown.
BOOT = ["assets/data", "assets/img/card_face", "assets/img/icons", "assets/textures/linkevo/Textures", "icons"]
# Shipped for a computer, of no use here: the faces are drawn already
# (`faces/`), and the cards come from `cards.cbor`.
LEFT_OUT = {"assets/data/cards/cards.db", "assets/textures/linkevo/Textures/msc.rar"}


def run(*cmd: str, **kw) -> None:
    print("+", " ".join(cmd), flush=True)
    subprocess.run(cmd, cwd=ROOT, check=True, **kw)


def metadata() -> dict:
    args = ["cargo", "metadata", "--format-version", "1", "--filter-platform", TARGET]
    return json.loads(subprocess.run(args, cwd=ROOT, check=True, capture_output=True).stdout)


def files_in(folder: Path) -> list[Path]:
    return sorted(p for p in folder.rglob("*") if p.is_file())


def link(src: Path, dst: Path) -> None:
    """`dst` is `src`: a hard link, or a copy across drives."""
    if dst.exists():
        a, b = src.stat(), dst.stat()
        if a.st_ino == b.st_ino or (a.st_size == b.st_size and a.st_mtime == b.st_mtime):
            return
        dst.unlink()
    dst.parent.mkdir(parents=True, exist_ok=True)
    try:
        os.link(src, dst)
    except OSError:
        shutil.copy2(src, dst)


def build(out: Path, dev: bool) -> None:
    check_scripts()
    out.mkdir(parents=True, exist_ok=True)
    meta = metadata()
    want = next(p["version"] for p in meta["packages"] if p["name"] == "wasm-bindgen")
    have = subprocess.run(["wasm-bindgen", "--version"], capture_output=True, text=True).stdout.split() if shutil.which("wasm-bindgen") else []
    if not have or have[-1] != want:
        sys.exit(f"needs wasm-bindgen {want}: cargo install wasm-bindgen-cli --version {want} --locked")

    # The paths of the machine that built it stay out of the game.
    home = Path.home()
    flags = [f"--remap-path-prefix={ROOT}=.", f"--remap-path-prefix={home}=~"]
    env = {**os.environ, "CARGO_ENCODED_RUSTFLAGS": "\x1f".join(flags)}
    run("cargo", "build", "-p", "duel_ui", "--target", TARGET, *([] if dev else ["--release"]), env=env)
    wasm = Path(meta["target_directory"]) / TARGET / ("debug" if dev else "release") / "duel_ui.wasm"
    run("wasm-bindgen", "--target", "web", "--no-typescript", "--out-dir", str(out), str(wasm))
    run("cargo", "run", "-p", "card_face", "--bin", "web-assets", "--", str(out))

    # The game's files, those no longer in the game taken out.
    cards = "assets/data/cards/cards.cbor"
    shipped = {}
    for folder in DATA + ART:
        for p in files_in(ROOT / folder):
            rel = p.relative_to(ROOT).as_posix()
            if rel not in LEFT_OUT:
                shipped[rel] = p
    kit = next(Path(p["manifest_path"]).parent for p in meta["packages"] if p["name"] == "gpui-kit-assets")
    for p in files_in(kit / "assets" / "icons"):
        shipped["icons/" + p.relative_to(kit / "assets" / "icons").as_posix()] = p
    for folder in ("assets", "icons"):
        for p in files_in(out / folder):
            rel = p.relative_to(out).as_posix()
            if rel not in shipped and rel != cards:
                p.unlink()
    for rel, p in shipped.items():
        link(p, out / rel)
    shutil.copyfile(ROOT / "web" / "index.html", out / "index.html")

    # See `duel_core::plat::web`.
    listed = {p.relative_to(out).as_posix(): p.stat().st_size for folder in ("assets", "faces", "icons") for p in files_in(out / folder)}
    boot = [rel for rel in sorted(listed) if any(rel.startswith(b + "/") for b in BOOT)]
    index = json.dumps([[rel, listed[rel]] for rel in boot]).encode()
    with open(out / "boot.bin", "wb") as f:
        f.write(struct.pack("<I", len(index)) + index)
        for rel in boot:
            f.write((out / rel).read_bytes())
    (out / "files.json").write_text(json.dumps(listed, ensure_ascii=False), encoding="utf-8")
    mb = lambda n: f"{n / 1e6:.1f} MB"  # noqa: E731
    print(f"{out}: game {mb((out / 'duel_ui_bg.wasm').stat().st_size)}, boot.bin {mb((out / 'boot.bin').stat().st_size)}, all {mb(sum(listed.values()))}")


class Handler(http.server.SimpleHTTPRequestHandler):
    protocol_version = "HTTP/1.1"
    extensions_map = {**http.server.SimpleHTTPRequestHandler.extensions_map, ".wasm": "application/wasm", ".js": "text/javascript"}

    def end_headers(self) -> None:
        # Asked again each time, so a new build is always the one played.
        self.send_header("Cache-Control", "no-cache")
        super().end_headers()

    def log_message(self, fmt: str, *args) -> None:
        if len(args) > 1 and re.match(r"[45]", str(args[1])):
            super().log_message(fmt, *args)


def serve(out: Path, port: int) -> None:
    if not (out / "index.html").exists():
        sys.exit(f"nothing in {out}: python tools/web.py build")
    print(f"http://localhost:{port}/", flush=True)
    http.server.ThreadingHTTPServer(("127.0.0.1", port), functools.partial(Handler, directory=str(out))).serve_forever()


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    sub = ap.add_subparsers(dest="cmd", required=True)
    b = sub.add_parser("build")
    b.add_argument("--dev", action="store_true")
    s = sub.add_parser("serve")
    s.add_argument("--port", type=int, default=8080)
    for p in (b, s):
        p.add_argument("--out", type=Path, default=ROOT / "target" / "web")
    a = ap.parse_args()
    if a.cmd == "build":
        build(a.out.resolve(), a.dev)
    else:
        serve(a.out.resolve(), a.port)


if __name__ == "__main__":
    main()
