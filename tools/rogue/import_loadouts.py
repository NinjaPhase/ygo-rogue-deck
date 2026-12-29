"""Write each duelist's loadout and unlock from ygo-rogue-duelist (CC0).

For every duelist in upstream_roster.UPSTREAM, reads upstream's
  data/character-drafts.json      the 4 starting packs
  data/loadout-names.json         the loadout's name
  data/character-signatures.json  the staples (card names)
  data/character-progression.json the starting relic and the unlock
and writes into assets/data/rogue/characters/NN_<id>.json: `loadouts[0]`
(name, packs, staples, relic; `random_packs` for Ryou Bakura, `copies_deck`
for Copycat), `status: "playable"`, `unlock` and `unlock_by`. It keeps
`favored` (import_weights.py writes those) and drops `source_pack` and
`relic_hint`. See docs/rogue/CHARACTERS.md.

Duelists already playable are left alone unless named with --only. Their
differences from upstream are printed.

Usage (from the repo root):
    python tools/rogue/import_loadouts.py [--only ID ...] [--commit SHA] [--dry-run]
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
# Not built here (docs/rogue/CHARACTERS.md).
SKIP = {"dueling_engine"}
# Upstream's Copycat unlock ("Beat the World Champion", `champion_win`)
# can't be met: there is no World Champion here. A run won at this
# Challenge level instead (upstream's rule for the Dueling Engine).
COPYCAT_LEVEL = 5
LOADOUT_II = "Loadout II (the design locks it behind Challenge Lv. 2)"


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--only", nargs="*", help="our duelist ids (default: every duelist not playable yet)")
    ap.add_argument("--commit", default=COMMIT)
    ap.add_argument("--dry-run", action="store_true")
    args = ap.parse_args()

    def data(name: str):
        return json.loads(raw(args.commit, f"data/{name}"))

    drafts = data("character-drafts.json")
    names = data("loadout-names.json")["names"]
    signatures = data("character-signatures.json")
    progression = data("character-progression.json")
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
    by_index = {i: cid for cid, i in UPSTREAM.items()}

    def relic(key: str) -> str:
        name = relics.get(key, {}).get("name")
        if name not in by_name:
            sys.exit(f"upstream relic {key!r} ({name}) is not one of our relics")
        return by_name[name]

    def staple(name: str, known: list[int]) -> int:
        """The card of that name; of several (Dark Magician's two arts), the
        one a loadout already has."""
        ids = card_ids.get(name.lower(), [])
        if len(ids) > 1:
            ids = [c for c in ids if c in known] or ids
        if len(ids) != 1:
            sys.exit(f"staple {name!r}: {len(ids)} cards of that name in cards.db")
        return ids[0]

    def unlock(i: int):
        rule = progression["unlocks"].get(str(i))
        if rule is None:
            return None, None
        metric, target, text = rule["metric"], rule["target"], rule["description"]
        if metric.startswith("won_as:"):
            return text, {"won_as": by_index[int(metric.split(":")[1])]}
        if metric == "champion_win":
            return f"Win a run at Challenge Lv. {COPYCAT_LEVEL}", {"level": COPYCAT_LEVEL}
        return text, {"feat": {"metric": metric, "target": target}}

    files = {json.loads(f.read_text(encoding="utf-8"))["id"]: f for f in sorted(CHARS.glob("*.json"))}
    known = [c for f in files.values() for l in json.loads(f.read_text(encoding="utf-8")).get("loadouts", [])
             for c in l.get("staples", [])]
    for cid, i in UPSTREAM.items():
        if cid in SKIP:
            continue
        f = files[cid]
        old = json.loads(f.read_text(encoding="utf-8"))
        key = str(i)
        packs = [pack_code(p) for p in drafts.get(key, [])]
        for p in packs:
            if p not in sets:
                sys.exit(f"{cid}: pack {p} is not a set here")
        loadout = {"name": names[key]}
        if cid == "ryou_bakura":
            loadout["random_packs"] = True
        if cid == "copycat":
            loadout["copies_deck"] = True
        loadout["packs"] = packs
        loadout["staples"] = [staple(n, known) for n in signatures.get(key, [])]
        loadout["relic"] = relic(progression["starting_relics"][key])
        text, rule = unlock(i)

        mine = args.only is not None and cid in args.only
        if old.get("status") == "playable" and not mine:
            have = old["loadouts"][0]
            diff = {k: (have.get(k), v) for k, v in loadout.items() if have.get(k) != v}
            if diff or old.get("unlock") != text:
                print(f"{f.name}: playable, left alone; upstream differs: {diff} unlock {old.get('unlock')!r} vs {text!r}")
            continue
        if args.only is not None and not mine:
            continue
        favored = (old.get("loadouts") or [{}])[0].get("favored")
        if favored:
            loadout["favored"] = favored
        new = {"id": old["id"], "name": old["name"], "portrait": old["portrait"], "status": "playable"}
        if text:
            new["unlock"] = text
            new["unlock_by"] = rule
        new["loadouts"] = [loadout] + old.get("loadouts", [])[1:]
        new["todo"] = [LOADOUT_II]
        out = json.dumps(new, indent=2, ensure_ascii=False) + "\n"
        print(f"{f.name}: {loadout['name']}, {packs or 'random packs' if cid == 'ryou_bakura' else packs}, "
              f"relic {loadout['relic']}, {len(loadout['staples'])} staples, unlock {rule}")
        if not args.dry_run:
            f.write_text(out, encoding="utf-8", newline="\n")


if __name__ == "__main__":
    main()
