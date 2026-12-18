"""Import the cards the Junk curse draws from: ygo-rogue-duelist's (CC0)
"Stinkers" pack (data/packs.json, pack CUSTOM-STINKERS: its common and rare
lists), cut to the cards in cards.db, into assets/data/rogue/junk.json. The
cards not in cards.db yet are listed in docs/rogue/CURSES.md (between the
junk-missing markers); import them, then run this again.

Usage (from the repo root):
    python tools/rogue/import_stinkers.py [--src CLONE] [--commit SHA]

--src reads a local clone (checked out at the commit) instead of downloading
the files.
"""

import argparse
import json
import sqlite3
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from import_character_pack import COMMIT, REPO, get  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
DB = ROOT / "assets/data/cards/cards.db"
OUT = ROOT / "assets/data/rogue/junk.json"
DOC = ROOT / "docs/rogue/CURSES.md"
BEGIN, END = "<!-- junk-missing:begin -->", "<!-- junk-missing:end -->"
PACK = "CUSTOM-STINKERS"


def read(args, path: str):
    if args.src:
        text = (Path(args.src) / path).read_text(encoding="utf-8-sig")
    else:
        text = get(f"https://raw.githubusercontent.com/{REPO}/{args.commit}/{path}").decode("utf-8-sig")
    return json.loads(text)


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--src", help="a local clone of their repo at --commit")
    ap.add_argument("--commit", default=COMMIT)
    args = ap.parse_args()

    packs = read(args, "data/packs.json")
    pack = next(p for p in packs if p.get("id") == PACK)
    ids = list(dict.fromkeys(pack["common"] + pack["rare"]))
    names = {}
    for row in read(args, "data/era-cards.json"):
        names.setdefault(row["id"], row["name"])

    con = sqlite3.connect(DB)
    have = {i for (i,) in con.execute("SELECT id FROM cards")}
    by_name = {n: i for i, n in con.execute("SELECT id, name FROM cards ORDER BY id DESC")}
    con.close()
    # A card upstream lists under another password (Tiger Axe's 49791927)
    # is ours by name.
    ids = list(dict.fromkeys(i if i in have else by_name.get(names.get(i), i) for i in ids))
    kept = sorted(i for i in ids if i in have)
    missing = sorted((i for i in ids if i not in have), key=lambda i: (names.get(i, ""), i))

    OUT.write_text("[\n" + ",\n".join(f"  {i}" for i in kept) + "\n]\n", encoding="utf-8", newline="\n")
    print(f"{OUT.relative_to(ROOT)}: {len(kept)} of {len(ids)} cards ({len(missing)} not in cards.db)")

    if missing:
        lines = [BEGIN, "", f"{len(missing)} of the {len(ids)} Stinkers cards are not in cards.db yet:", ""]
        lines += [f"- {i} {names.get(i, '(name unknown)')}" for i in missing]
        lines += ["", END]
    else:
        lines = [BEGIN, "", f"All {len(ids)} Stinkers cards are in cards.db.", "", END]
    text = DOC.read_text(encoding="utf-8")
    start, end = text.index(BEGIN), text.index(END) + len(END)
    DOC.write_text(text[:start] + "\n".join(lines) + text[end:], encoding="utf-8", newline="\n")
    print(f"{DOC.relative_to(ROOT)}: missing list updated")


if __name__ == "__main__":
    main()
