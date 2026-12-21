"""Drive one running game over `duel_ui control --listen` (see ui/src/control.rs).

    python tools/dev/control.py start [--from saves] [--deck-up] [--size WxH] [--port 7878] [--release] [--features story]
    python tools/dev/control.py '{"cmd":"press","button":"lb"}' '{"cmd":"nav","dir":"down"}'
    some-command | python tools/dev/control.py          # JSON lines on stdin
    python tools/dev/control.py stop

`start` launches the game in the background (its log in
target/control/game.log) and waits for it to listen. It keeps running
between calls, so each check is just more commands.

Sending: each command (the arguments, else stdin's lines) goes to the game
as one JSON line, and each answer comes back as one JSON line on stdout,
in order, passed through as is. A command may be a bare name: `state`,
`quit`. `--brief` shortens each answer's state to its screen, highlight and
reachable target ids, for reading by eye.
"""
import argparse
import json
import socket
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
LOG = ROOT / "target" / "control" / "game.log"


def connect(port, wait=0.0):
    end = time.time() + wait
    while True:
        try:
            return socket.create_connection(("127.0.0.1", port), timeout=120)
        except OSError:
            if time.time() >= end:
                raise
            time.sleep(0.3)


def brief(answer):
    """The answer with its state cut down to what a person checks."""
    out = dict(answer)
    # `state` answers with the state itself; inputs carry it under "state".
    st = out.pop("state", None) if "state" in out else (out if "targets" in out else None)
    if isinstance(st, dict):
        if st is out:
            out = {k: v for k, v in out.items() if k not in ("targets", "save", "shadow", "busy")}
        out["screen"] = st.get("screen")
        out["focused"] = st.get("focused")
        out["targets"] = [t.get("id") for t in st.get("targets", [])]
    return out


def start(a):
    try:
        connect(a.port).close()
        print(f"already running on port {a.port}", file=sys.stderr)
        return 0
    except OSError:
        pass
    profile = "release" if a.release else "debug"
    features = ",".join(["control"] + ([a.features] if a.features else []))
    build = ["cargo", "build", "-p", "duel_ui", "--features", features] + (["--release"] if a.release else [])
    subprocess.run(build, cwd=ROOT, check=True)
    exe = ROOT / "target" / profile / ("duel_ui.exe" if sys.platform == "win32" else "duel_ui")
    cmd = [str(exe), "control", "--listen", f"127.0.0.1:{a.port}"]
    if a.src:
        cmd += ["--from", a.src]
    if a.deck_up:
        cmd += ["--deck-up"]
    if a.size:
        cmd += ["--size", a.size]
    LOG.parent.mkdir(parents=True, exist_ok=True)
    flags = subprocess.CREATE_NEW_PROCESS_GROUP | subprocess.DETACHED_PROCESS if sys.platform == "win32" else 0
    with open(LOG, "w", encoding="utf-8") as log:
        p = subprocess.Popen(cmd, cwd=ROOT, stdin=subprocess.DEVNULL, stdout=log, stderr=log, creationflags=flags, start_new_session=sys.platform != "win32")
    connect(a.port, wait=60).close()
    print(f"game running (pid {p.pid}) on port {a.port}; log: {LOG}", file=sys.stderr)
    return 0


def send(a, lines):
    s = connect(a.port)
    f = s.makefile("rw", encoding="utf-8", newline="\n")
    f.readline()  # the greeting
    for line in lines:
        line = line.strip()
        if not line or line.startswith("#"):
            continue
        if not line.startswith("{"):
            line = json.dumps({"cmd": line})
        f.write(line + "\n")
        f.flush()
        answer = f.readline()
        if not answer:
            print("the game closed the connection", file=sys.stderr)
            return 1
        if a.brief:
            answer = json.dumps(brief(json.loads(answer))) + "\n"
        sys.stdout.write(answer)
        sys.stdout.flush()
    s.close()
    return 0


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--port", type=int, default=7878)
    ap.add_argument("--brief", action="store_true")
    ap.add_argument("--from", dest="src", help="start: copy this saves folder in first (never changed)")
    ap.add_argument("--deck-up", action="store_true", help="start: move each Rogue run's trunk into its deck, so its Duel opens")
    ap.add_argument("--size", help="start: the window's size, e.g. 1920x1080 (default 1280x800)")
    ap.add_argument("--release", action="store_true", help="start: a release build")
    ap.add_argument("--features", help="start: more cargo features, e.g. story")
    ap.add_argument("commands", nargs="*")
    a = ap.parse_args()
    if a.commands[:1] == ["start"]:
        return start(a)
    if a.commands[:1] == ["stop"]:
        try:
            return send(a, ["quit"])
        except OSError:
            print("not running", file=sys.stderr)
            return 0
    return send(a, a.commands if a.commands else sys.stdin)


if __name__ == "__main__":
    sys.exit(main())
