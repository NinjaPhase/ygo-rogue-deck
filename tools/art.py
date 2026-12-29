"""The game's art, kept in a private GitHub repo of its own.

    python tools/art.py check
    python tools/art.py upload [-m "what changed"] [--force]
    python tools/art.py download [--force]
    python tools/art.py merge [--keep mine|theirs]
    python tools/art.py tag

The art (`ART` in release.py: card artwork, portraits, packs, sigils, sounds,
the field's skin; and the cutouts the packs are drawn from) isn't in this repo. The art repo holds it, each file by its
path here, and `art.lock`, which is in this repo, names the commit there that
goes with this one. You keep working in `assets/` as ever.

`check` says whether your art is art.lock's, and which files differ; it fails
(exit code 1) when they do.

`upload` commits your art to the art repo, on a branch named as this
worktree's, and writes art.lock: commit it with the change that needs the new
art. Only new and changed files are sent. It stops if files are missing here,
or are older than art.lock's: `download` gets those; `--force` uploads your
art as it is, without them.

`download` makes your art art.lock's. It replaces and removes only files the
art repo has a copy of. Your own are kept: it stops if one is in the way
(`--force` overwrites it) and leaves the others alone.

`merge`: when `main` got new art while you did too, so that merging it leaves
a conflict in art.lock, this puts both together and writes art.lock. If both
changed the same picture, say whose to `--keep`.

`tag`: once a pull request with new art is merged, this moves the art repo's
`main` to it, as the next version (`art-v2`, `art-v3`...), and removes the
branches that are now part of it.

It uses git, with `gh`'s login (or a token in `GH_TOKEN`), which must be able to
read the art repo, and write to it for all but `check` and `download`. What it
fetches is kept once for every worktree, in `.git/art.git`.
"""

from __future__ import annotations

import argparse
import json
import os
import re
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from release import ART as SHIPPED, ROOT  # noqa: E402  (what the game ships)

# And what its art is made from: the cutouts on Spirit Mode's packs.
ART = SHIPPED + ["assets/img/pack_stars"]
REPO = "NinjaPhase/ygo-rogue-art"
LOCK = "art.lock"
# Left by the system in folders it has shown.
JUNK = ["Thumbs.db", "desktop.ini", ".DS_Store"]


def run(cmd: list[str], cwd: Path, env: dict | None = None, stdin: str | None = None, ok: tuple[int, ...] = (0,)) -> subprocess.CompletedProcess:
    res = subprocess.run(cmd, cwd=cwd, env=env, input=stdin, capture_output=True, text=True, encoding="utf-8")
    if res.returncode not in ok:
        what = " ".join(c for c in cmd if not c.startswith("-"))[:80]
        raise SystemExit(f"{what} failed:\n{(res.stderr or res.stdout).strip()}")
    return res


class Art:
    """The art repo's local copy, and the art under `root` (a checkout of the
    game's repo)."""

    def __init__(self, root: Path = ROOT, url: str = f"https://github.com/{REPO}.git"):
        self.root = root
        self.git_dir = (root / self.game("rev-parse", "--git-common-dir")).resolve() / "art.git"
        # This worktree's own list of its art, so only what changed is read.
        index = (root / self.game("rev-parse", "--git-path", "art-index")).resolve()
        self.env = {**os.environ, "GIT_INDEX_FILE": str(index)}
        for name in ("GIT_DIR", "GIT_WORK_TREE", "GIT_PREFIX"):
            self.env.pop(name, None)
        if not (self.git_dir / "HEAD").exists():
            run(["git", "init", "-q", "--bare", str(self.git_dir)], root)
        settings = {
            "core.autocrlf": "false", "core.fileMode": "false", "core.longPaths": "true", "core.bare": "false",
            "remote.origin.url": url, "remote.origin.fetch": "+refs/heads/*:refs/remotes/origin/*",
        }
        for k, v in settings.items():
            self("config", k, v)
        (self.git_dir / "info").mkdir(exist_ok=True)
        # Every file as it is, whatever the game's repo says of line endings.
        (self.git_dir / "info" / "attributes").write_text("* -text -filter -ident\n", encoding="utf-8")

    def game(self, *args: str) -> str:
        """git, in the game's repo."""
        return run(["git", *args], self.root).stdout.strip()

    def __call__(self, *args: str, stdin: str | None = None, ok: tuple[int, ...] = (0,), env: dict | None = None) -> str:
        """git, in the art repo, with this checkout's files as its own."""
        return run(["git", f"--git-dir={self.git_dir}", f"--work-tree={self.root}", *args], self.root, {**self.env, **(env or {})}, stdin, ok).stdout.strip()

    def remote(self, *args: str) -> str:
        login = ["-c", "credential.helper=", "-c", "credential.helper=!gh auth git-credential"]
        return self(*login, *args)

    def fetch(self) -> None:
        self.remote("fetch", "-q", "--prune", "--tags", "origin")

    def has(self, commit: str) -> bool:
        return run(["git", f"--git-dir={self.git_dir}", "cat-file", "-e", f"{commit}^{{commit}}"], self.root, ok=(0, 1, 128)).returncode == 0

    def is_in(self, old: str, new: str) -> bool:
        """Whether commit `new` has all of `old`'s history."""
        return run(["git", f"--git-dir={self.git_dir}", "merge-base", "--is-ancestor", old, new], self.root, ok=(0, 1)).returncode == 0

    def local(self) -> str:
        """The tree of the art here."""
        there = [a for a in ART if (self.root / a).is_dir()]
        gone = [a for a in ART if a not in there]
        if gone:
            self("rm", "-r", "-q", "--cached", "--ignore-unmatch", "--", *gone)
        if there:
            self("add", "-A", "-f", "--", *there, *(f":(exclude,icase,glob)**/{j}" for j in JUNK))
        return self("write-tree")

    def differences(self, have: str, want: str) -> tuple[list[str], list[str], list[str]]:
        """The files of tree `want` that `have` lacks, those that differ, and
        those only `have` has."""
        out = self("diff-tree", "-r", "-z", "--no-renames", "--name-status", have, want).split("\0")
        by: dict[str, list[str]] = {"A": [], "M": [], "D": []}
        for status, name in zip(out[::2], out[1::2]):
            by["M" if status == "T" else status].append(name)
        return by["A"], by["M"], by["D"]

    def saved(self, tree: str, names: list[str]) -> set[str]:
        """Those of `names` whose file, as in `tree`, the art repo on GitHub
        has or had: nothing is lost with them."""
        if not names:
            return set()
        known = {line.split(" ", 1)[0] for line in self("rev-list", "--objects", "--remotes", "--tags").splitlines()}
        blobs = {}
        for line in self("ls-tree", "-r", "-z", tree).split("\0"):
            if line:
                info, name = line.split("\t", 1)
                blobs[name] = info.split()[2]
        return {n for n in names if blobs.get(n) in known}

    def put(self, tree: str, names: list[str], gone: list[str]) -> None:
        """Bring `names` here from `tree`, and remove `gone`. git makes each
        file anew, never writing into the old one: in a worktree that may be
        a hard link to the main checkout's."""
        for n in names + gone:
            if not any(n.startswith(a + "/") for a in ART):
                raise SystemExit(f"{n} isn't an art file")
        for n in gone:
            (self.root / n).unlink(missing_ok=True)
        self("read-tree", tree)
        if names:
            self("checkout-index", "-f", "-z", "--stdin", stdin="\0".join(names) + "\0")

    def push(self, *refs: str) -> None:
        self.remote("push", "-q", "--atomic", "origin", *refs)
        self.fetch()

    def commit(self, tree: str, parents: list[str], message: str) -> str:
        who = {f"GIT_{r}_{k.upper()}": self.game("config", f"user.{k}") for r in ("AUTHOR", "COMMITTER") for k in ("name", "email")}
        return self("commit-tree", tree, *(x for p in parents for x in ("-p", p)), "-m", message, env=who)

    def branch(self) -> str:
        name = self.game("branch", "--show-current")
        if name in ("", "main"):
            raise SystemExit("upload from a worktree's own branch, not main")
        return name

    # art.lock

    def lock(self) -> dict:
        path = self.root / LOCK
        if not path.exists():
            raise SystemExit(f"no {LOCK} here")
        return parse_lock(path.read_text(encoding="utf-8"), LOCK)

    def lock_at(self, rev: str) -> dict:
        return parse_lock(self.game("show", f"{rev}:{LOCK}"), f"{rev}'s {LOCK}")

    def write_lock(self, commit: str) -> None:
        lock = {"repo": REPO, "commit": commit, "tree": self("rev-parse", f"{commit}^{{tree}}")}
        path = self.root / LOCK
        if path.exists() and "<<<<<<<" not in (text := path.read_text(encoding="utf-8")) and json.loads(text) == lock:
            return
        path.write_text(json.dumps(lock, indent=2) + "\n", encoding="utf-8", newline="\n")

    def get(self, lock: dict) -> None:
        """Have the lock's commit."""
        if not self.has(lock["commit"]):
            self.fetch()
        if not self.has(lock["commit"]):
            raise SystemExit(f"the art repo has no commit {lock['commit']}, which {LOCK} names")

    def name(self, commit: str) -> str:
        """`art-v2`, or how far past one a commit is."""
        res = run(["git", f"--git-dir={self.git_dir}", "describe", "--tags", "--match", "art-v*", commit], self.root, ok=(0, 128))
        return res.stdout.strip() or commit[:10]


def parse_lock(text: str, where: str) -> dict:
    if "<<<<<<<" in text:
        raise SystemExit(f"{where} has a conflict: `python tools/art.py merge` puts both sides' art together")
    lock = json.loads(text)
    if "commit" not in lock:
        raise SystemExit(f"{where} is from before the art repo held files: merge main")
    return lock


def show(title: str, names: list[str], most: int = 20) -> None:
    if names:
        print(f"{title}: {len(names)}")
        for n in names[:most]:
            print(f"    {n}")
        if len(names) > most:
            print(f"    ... and {len(names) - most} more")


def check(art: Art) -> int:
    lock = art.lock()
    have = art.local()
    if have == lock["tree"]:
        print(f"Your art is {LOCK}'s ({art.name(lock['commit']) if art.has(lock['commit']) else lock['commit'][:10]}).")
        return 0
    art.get(lock)
    missing, changed, extra = art.differences(have, lock["tree"])
    print(f"Your art isn't {LOCK}'s ({art.name(lock['commit'])}):")
    show("missing here", missing)
    show("different here", changed)
    show("only here", extra)
    print("`upload` saves yours; `download` fetches that one.")
    return 1


def upload(art: Art, message: str, force: bool) -> int:
    branch = art.branch()
    lock = art.lock()
    art.fetch()
    art.get(lock)
    have = art.local()
    if have == lock["tree"]:
        print(f"Nothing to upload: your art is {LOCK}'s ({art.name(lock['commit'])}).")
        return 0
    missing, changed, extra = art.differences(have, lock["tree"])
    old = sorted(art.saved(have, changed))
    show("new", extra)
    show("changed", [n for n in changed if n not in old])
    show("an older one here", old)
    show("missing here", missing)
    if (missing or old) and not force:
        raise SystemExit("your art lacks some of what it should have. `download` gets it; `upload --force` leaves it out.")
    message = message or f"{len(extra)} new, {len(changed)} changed, {len(missing)} removed"
    commit = art.commit(have, [lock["commit"]], message)
    print(f"Uploading to {REPO}, branch {branch}", flush=True)
    art.push(f"{commit}:refs/heads/{branch}")
    art.write_lock(commit)
    print(f"{LOCK} is {commit[:10]}: commit it.")
    return 0


def download(art: Art, force: bool) -> int:
    lock = art.lock()
    have = art.local()
    if have == lock["tree"]:
        print(f"You have it already ({LOCK}).")
        return 0
    art.fetch()
    art.get(lock)
    missing, changed, extra = art.differences(have, lock["tree"])
    saved = art.saved(have, changed + extra)
    yours = [n for n in changed if n not in saved]
    if yours and not force:
        show("yours, saved nowhere", yours)
        raise SystemExit("these would be overwritten: `upload` them first, or `download --force`")
    gone = [n for n in extra if n in saved]
    art.put(lock["tree"], missing + changed, gone)
    print(f"{art.name(lock['commit'])}: {len(missing)} files added, {len(changed)} replaced, {len(gone)} removed.")
    show("yours, saved nowhere, left alone", [n for n in extra if n not in saved])
    return 0


def merge(art: Art, keep: str | None) -> int:
    branch = art.branch()
    merging = run(["git", "rev-parse", "-q", "--verify", "MERGE_HEAD"], art.root, ok=(0, 1)).stdout.strip()
    ours, theirs = art.lock_at("HEAD"), art.lock_at(merging or "origin/main")
    art.fetch()
    art.get(ours)
    art.get(theirs)
    if art.local() not in (ours["tree"], theirs["tree"]):
        raise SystemExit(f"your art isn't {LOCK}'s: `upload` it before merging (`git merge --abort` if you are in one)")
    a, b = ours["commit"], theirs["commit"]
    if art.is_in(b, a):
        commit = a
    elif art.is_in(a, b):
        commit = b
    else:
        side = ["-X", {"mine": "ours", "theirs": "theirs"}[keep]] if keep else []
        out = art("merge-tree", "--write-tree", "-z", "--name-only", "--no-messages", *side, a, b, ok=(0, 1)).split("\0")
        both = sorted({n for n in out[1:] if n.strip()})
        if both:
            show("changed by both", both)
            raise SystemExit("say whose to keep: `merge --keep mine` or `merge --keep theirs`" if not keep else "one side removed what the other changed: `upload` with it put right first")
        commit = art.commit(out[0].strip(), [a, b], f"Merge main's art into {branch}")
        art.push(f"{commit}:refs/heads/{branch}")
    art.write_lock(commit)
    print(f"{LOCK} is {art.name(commit)}: `git add {LOCK}` and carry on.")
    return download(art, False)


def tag(art: Art) -> int:
    art.game("fetch", "-q", "origin")
    commit = art.lock_at("origin/main")["commit"]
    art.fetch()
    art.get({"commit": commit})
    if have := [t for t in art("tag", "--points-at", commit).split() if t.startswith("art-v")]:
        print(f"main's art is {have[0]} already.")
        return 0
    if not art.is_in("refs/remotes/origin/main", commit):
        raise SystemExit("the art repo's main has art that the game's main doesn't: nothing was changed")
    last = max((int(m.group(1)) for t in art("tag").split() if (m := re.fullmatch(r"art-v(\d+)", t))), default=0)
    version = f"art-v{last + 1}"
    refs = art("for-each-ref", "--format=%(refname:lstrip=3)", "--merged", commit, "refs/remotes/origin").split()
    done = [b for b in refs if b not in ("main", "HEAD")]
    art.push(f"{commit}:refs/heads/main", f"{commit}:refs/tags/{version}", *(f":refs/heads/{b}" for b in done))
    print(f"main's art is {version}." + (f" Branches removed: {', '.join(done)}." if done else ""))
    return 0


def main() -> int:
    sys.stdout.reconfigure(encoding="utf-8")
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    sub = ap.add_subparsers(dest="cmd", required=True)
    sub.add_parser("check", help="is your art art.lock's?")
    up = sub.add_parser("upload", help="save your art in the art repo")
    up.add_argument("-m", "--message", default="", help="what changed")
    up.add_argument("--force", action="store_true", help="even without files art.lock's has")
    down = sub.add_parser("download", help="make your art art.lock's")
    down.add_argument("--force", action="store_true", help="overwrite your own files that differ")
    mer = sub.add_parser("merge", help="put your new art and main's together")
    mer.add_argument("--keep", choices=["mine", "theirs"], help="for a file both changed")
    sub.add_parser("tag", help="make main's art the next version")
    a = ap.parse_args()
    art = Art()
    return {
        "check": lambda: check(art),
        "upload": lambda: upload(art, a.message, a.force),
        "download": lambda: download(art, a.force),
        "merge": lambda: merge(art, a.keep),
        "tag": lambda: tag(art),
    }[a.cmd]()


if __name__ == "__main__":
    sys.exit(main())
