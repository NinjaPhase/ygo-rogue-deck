"""Write each duelist's Loadout II from ygo-rogue-duelist's alternate loadouts.

    python tools/rogue/import_variants.py [--only ID ...] [--dry-run]

Reads upstream's `data/character-variants.json` (at the pinned commit) and
writes `loadouts[1]` into each character file, as upstream's
`character_variants.install` builds it: the duelist's own booster twice and
the variant's two supporting packs, its signature cards as staples, and its
starting relic as our relic of that name. Upstream's `pack_additions` are dropped (upstream
drops them too). Loadout II opens once a run is won as that duelist at
Challenge Lv. 2 (`LOADOUT_II_LEVEL` in core).

It also applies the two main-loadout overrides `install` makes after the
progression relics, so Loadout I matches upstream's game: Pegasus's Ritual
build (his Toon build becomes his Loadout II) and Marik's Burn Proficiency.

Ryou Bakura's Fortune's Favorite is written by `import_fortune.py` (its
booster → relics table needs upstream's code run); this keeps that table
when it runs again, and skips Ryou until it exists. Skipped: Copycat's
Randomizer (randomised cards: never built here) and the Dueling Engine.
"""

import argparse
import json
import sqlite3
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from import_character_pack import COMMIT, raw  # noqa: E402
from upstream_roster import UPSTREAM, pack_code  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
DB = ROOT / "assets/data/cards/cards.db"
CHARS = ROOT / "assets/data/rogue/characters"
RELICS = ROOT / "assets/data/rogue/relics"
CATALOG = ROOT / "tools/relics/relics.json"
SKIP = {"copycat", "dueling_engine"}
# character_variants.install's changes to main loadouts, by our id.
MAIN = {
    "maximillion_pegasus": {
        "relic": "ten_thousand_hands",
        "cards": ["Relinquished", "Black Illusion Ritual", "Dark-Eyes Illusionist"],
        "support": ["JP-DL1", "EN-MFC"],
    },
    "marik_ishtar": {"relic": "burn_proficiency"},
}
LOADOUT_II_TODO = "Loadout II (the design locks it behind Challenge Lv. 2)"


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--only", nargs="*", help="our duelist ids (default: all)")
    ap.add_argument("--commit", default=COMMIT)
    ap.add_argument("--dry-run", action="store_true")
    args = ap.parse_args()

    variants = json.loads(raw(args.commit, "data/character-variants.json"))["variants"]
    relics = json.loads(CATALOG.read_text(encoding="utf-8"))["relics"]
    ours = [s for f in sorted(RELICS.glob("*.json")) for s in json.loads(f.read_text(encoding="utf-8"))]
    by_name = {s["name"]: s["id"] for s in ours}
    con = sqlite3.connect(DB)
    card_ids: dict[str, list[int]] = {}
    for cid, name in con.execute("SELECT id, name FROM cards"):
        card_ids.setdefault(name.lower(), []).append(cid)
    sets = {r[0] for r in con.execute("SELECT code FROM sets")}
    con.close()
    sets |= {json.loads(p.read_text(encoding="utf-8"))["code"] for p in (ROOT / "assets/data/cards/packs").glob("*.json")}

    files = {json.loads(f.read_text(encoding="utf-8"))["id"]: f for f in sorted(CHARS.glob("*.json"))}
    known = [c for f in files.values() for l in json.loads(f.read_text(encoding="utf-8")).get("loadouts", [])
             for c in l.get("staples", [])]

    def relic(key: str) -> str:
        name = relics.get(key, {}).get("name")
        if name not in by_name:
            sys.exit(f"upstream relic {key!r} ({name}) is not one of our relics")
        return by_name[name]

    def staple(name: str) -> int:
        # Upstream writes some names with symbols cards.db spells out.
        name = name.replace("\u03a9", "Omega")
        ids = card_ids.get(name.lower(), [])
        if len(ids) > 1:
            ids = [c for c in ids if c in known] or ids
        if len(ids) != 1:
            sys.exit(f"staple {name!r}: {len(ids)} cards of that name in cards.db")
        return ids[0]

    def packs(own: str, support: list[str], who: str) -> list[str]:
        out = [own, own] + [pack_code(p) for p in support]
        for p in out:
            if p not in sets:
                sys.exit(f"{who}: pack {p} is not a set here")
        return out

    for cid, i in UPSTREAM.items():
        if cid in SKIP or (args.only is not None and cid not in args.only):
            continue
        row = variants.get(str(i))
        if not row:
            print(f"{cid}: no upstream variant")
            continue
        f = files[cid]
        data = json.loads(f.read_text(encoding="utf-8"))
        main = data["loadouts"][0]
        own = main["packs"][0] if main["packs"] else None
        if cid in MAIN:
            o = MAIN[cid]
            main["relic"] = relic(o["relic"])
            if "cards" in o:
                main["staples"] = [staple(n) for n in o["cards"]]
            if "support" in o:
                main["packs"] = packs(own, o["support"], cid)
        if row.get("one_character_packs"):
            # Fortune's Favorite: import_fortune.py's table, kept.
            kept = (data["loadouts"][1:2] or [{}])[0].get("booster_relics", {})
            if not kept:
                print(f"{f.name}: {row['name']} needs its booster table: run import_fortune.py")
                continue
            second = {"name": row["name"], "packs": [], "staples": [staple(n) for n in row.get("cards", [])], "relic": "",
                      "booster_relics": kept}
        else:
            second = {
                "name": row["name"],
                "packs": packs(own, row.get("supporting_packs", []), cid),
                "staples": [staple(n) for n in row.get("cards", [])],
                "relic": relic(row["starting_relic"]),
            }
        data["loadouts"] = [main, second]
        data["todo"] = [t for t in data.get("todo", []) if t != LOADOUT_II_TODO]
        if not data["todo"]:
            del data["todo"]
        print(f"{f.name}: {second['name']}, {second['packs']}, relic {second['relic']}, {len(second['staples'])} staples")
        if not args.dry_run:
            f.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n")


if __name__ == "__main__":
    main()
