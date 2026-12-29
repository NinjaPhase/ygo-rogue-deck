"""Write Ryou Bakura's Fortune's Favorite table from ygo-rogue-duelist.

    python tools/rogue/import_fortune.py --src CLONE [--dry-run]

Fortune's Favorite (his Loadout II) opens 4 copies of one random duelist's
booster and starts with an archetype relic that fits that booster. Which
relics fit is upstream's `campaign_expansion.pack_main_relics`: the
archetype relics with at least 2 of the booster's cards (by
`archetype_relics.weight_test`), and of those the ones with at least half
as many as the best fit. That test is most of upstream's relic system, so
this runs upstream's own code: CLONE is a checkout of ygo-rogue-duelist at
the pinned commit (import_character_pack.COMMIT), e.g.

    git clone https://github.com/Thronior/ygo-rogue-duelist CLONE
    git -C CLONE checkout <COMMIT>

It writes Ryou's `loadouts[1]` (name and staples from upstream's variant
row) with `booster_relics`: our booster code →
the fitting relics as our relic ids (matched by name through
tools/relics/relics.json). Boosters we don't have and relics that aren't
our relics are left out, and printed.
"""

import argparse
import json
import os
import sqlite3
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from upstream_roster import pack_code  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
RYOU = ROOT / "assets/data/rogue/characters/33_ryou_bakura.json"
DB = ROOT / "assets/data/cards/cards.db"
RELICS = ROOT / "assets/data/rogue/relics"
CATALOG = ROOT / "tools/relics/relics.json"
PACKS = ROOT / "assets/data/cards/packs"


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--src", required=True, help="a checkout of ygo-rogue-duelist at the pinned commit")
    ap.add_argument("--dry-run", action="store_true")
    args = ap.parse_args()

    src = str(Path(args.src).resolve())
    sys.path.insert(0, src)
    here = os.getcwd()
    os.chdir(src)
    # Their code, run from their folder; campaign first, as their app does
    # (campaign_expansion and campaign import each other).
    import campaign  # noqa: F401
    import campaign_expansion as ce
    table = {p["id"]: ce.pack_main_relics(p["id"]) for p in ce.PACKS
             if p["id"].startswith("DRAFT-") and ce.pack_archetype_relics(p["id"])}
    os.chdir(here)

    relics = json.loads(CATALOG.read_text(encoding="utf-8"))["relics"]
    by_name = {s["name"]: s["id"] for f in sorted(RELICS.glob("*.json")) for s in json.loads(f.read_text(encoding="utf-8"))}
    ours = {json.loads(p.read_text(encoding="utf-8"))["code"] for p in PACKS.glob("*.json")}
    out: dict[str, list[str]] = {}
    for pack, keys in sorted(table.items()):
        code = pack_code(pack)
        if code not in ours:
            print(f"{pack}: not a booster here, left out")
            continue
        ids = []
        for k in keys:
            sid = by_name.get(relics.get(k, {}).get("name"))
            if sid is None:
                print(f"{pack}: relic {k!r} is not one of our relics, left out")
            elif sid not in ids:
                ids.append(sid)
        if ids:
            out[code] = ids
            print(f"{code}: {', '.join(ids)}")
    # The loadout itself: upstream's variant row for Ryou (index 36).
    row = json.loads((Path(src) / "data/character-variants.json").read_text(encoding="utf-8"))["variants"]["36"]
    con = sqlite3.connect(DB)
    staples = []
    for name in row.get("cards", []):
        ids = [r[0] for r in con.execute("SELECT id FROM cards WHERE name = ?", (name,))]
        if len(ids) != 1:
            sys.exit(f"staple {name!r}: {len(ids)} cards of that name in cards.db")
        staples.append(ids[0])
    con.close()
    data = json.loads(RYOU.read_text(encoding="utf-8"))
    second = {"name": row["name"], "packs": [], "staples": staples, "relic": "", "booster_relics": out}
    data["loadouts"] = data["loadouts"][:1] + [second]
    data["todo"] = [t for t in data.get("todo", []) if not t.startswith("Loadout II")]
    if not data["todo"]:
        del data["todo"]
    if not args.dry_run:
        RYOU.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n")


if __name__ == "__main__":
    main()
