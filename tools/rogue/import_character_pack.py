"""Import a duelist's character booster from ygo-rogue-duelist (CC0) as a
custom pack: assets/data/cards/packs/<CODE>.json, art in assets/img/packs/.

Their `data/packs.json` holds each duelist's "draft" pack (e.g.
DRAFT-YAMI-YUGI): a common and a rare list, each card's rarities, and card
weights. Cards already in cards.db go in the pack's `cards`. The rest go in
`pending`: listed, never drawn, until the card is imported (then run
--refresh). The game loads every pack file next to cards.db
(CardDb::load_custom_packs); see docs/rogue/CHARACTERS.md.

Usage (from the repo root):
    python tools/rogue/import_character_pack.py --pack DRAFT-YAMI-YUGI --code YAMI-YUGI \
        [--name "Yami Yugi"] [--commit SHA] [--where]
    python tools/rogue/import_character_pack.py --refresh

--where looks up where each pending card was first printed (YGOPRODeck),
for the roadmap. --refresh moves every pack's pending cards that cards.db
now has into `cards`, and prints what is still pending.

Their custom cards (data/custom-cards.json) are left out.

Rarity mapping: their common list is Common; their rare list is Ultra Rare
when the card's rarities name Ultra Rare, else Rare. A rare slot draws Rare
or Ultra Rare by the pack's `rare_odds`.
"""

import argparse
import json
import sqlite3
import sys
import time
import urllib.parse
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DB = ROOT / "assets/data/cards/cards.db"
PACK_DIR = ROOT / "assets/data/cards/packs"
ART_DIR = ROOT / "assets/img/packs"
REPO = "Thronior/ygo-rogue-duelist"
# The commit the first packs were read from. Pass --commit to read another.
COMMIT = "f8db07955bbc5d0c297e858390d9a1cca1df5ef4"
USER_AGENT = "yugioh-character-pack-importer/1.0"
# Rare-slot odds for a pack whose rare list mixes Rare and Ultra Rare.
RARE_ODDS = {"rare": 80, "ultra": 20}


def get(url: str) -> bytes:
    req = urllib.request.Request(url, headers={"User-Agent": USER_AGENT})
    with urllib.request.urlopen(req, timeout=120) as resp:
        return resp.read()


def raw(commit: str, path: str) -> bytes:
    return get(f"https://raw.githubusercontent.com/{REPO}/{commit}/{path}")


def db_names() -> dict[int, str]:
    con = sqlite3.connect(DB)
    try:
        return {i: n for i, n in con.execute("SELECT id, name FROM cards")}
    finally:
        con.close()


def first_prints(ids: list[int]) -> dict[int, str]:
    """Each card's first TCG print ("Magician's Force (MFC), 2003-10-10"),
    from YGOPRODeck."""
    dates = {s["set_name"]: s.get("tcg_date") or "" for s in json.loads(get("https://db.ygoprodeck.com/api/v7/cardsets.php"))}
    out = {}
    for cid in ids:
        try:
            card = json.loads(get(f"https://db.ygoprodeck.com/api/v7/cardinfo.php?id={cid}"))["data"][0]
        except Exception as e:  # noqa: BLE001 - a lookup that fails just leaves the field out
            print(f"  {cid}: no YGOPRODeck entry ({e})", file=sys.stderr)
            continue
        sets = [(dates.get(s["set_name"], "") or "9999", s["set_name"], s["set_code"].split("-")[0]) for s in card.get("card_sets", [])]
        if sets:
            date, name, code = min(sets)
            out[cid] = f"{name} ({code}), {date}"
        time.sleep(0.06)  # YGOPRODeck asks for under 20 requests a second
    return out


def write(path: Path, pack: dict) -> None:
    """One card per line, so diffs stay readable."""
    head = {k: v for k, v in pack.items() if k not in ("cards", "pending")}
    lines = ["{"]
    for k, v in head.items():
        lines.append(f"  {json.dumps(k)}: {json.dumps(v, ensure_ascii=False)},")
    for key in ("cards", "pending"):
        rows = pack.get(key, [])
        lines.append(f'  "{key}": [')
        lines += [f"    {json.dumps(r, ensure_ascii=False)}," for r in rows]
        if rows:
            lines[-1] = lines[-1].rstrip(",")
        lines.append("  ]," if key == "cards" else "  ]")
    lines.append("}")
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")


def resolver(have: dict[int, str], era: dict[int, str], aliases: dict[int, int]):
    """Our id for their card: theirs, their alias for it (either way), or
    the card of that name in cards.db; else theirs (it goes to pending).
    Tiger Axe is 49791927 upstream and 49791928 here."""
    by_name: dict[str, int] = {}
    for i, n in sorted(have.items()):
        by_name.setdefault(n.lower(), i)

    def ours(cid: int) -> int:
        for c in (cid, aliases.get(cid)):
            if c in have:
                return c
        for theirs, canon in aliases.items():
            if canon == cid and theirs in have:
                return theirs
        name = era.get(cid)
        return by_name.get(name.lower(), cid) if name else cid

    return ours


def import_pack(args) -> None:
    packs = json.loads(raw(args.commit, "data/packs.json"))
    src = next((p for p in packs if p["id"] == args.pack), None)
    if src is None:
        sys.exit(f"{args.pack} is not in their data/packs.json at {args.commit[:7]}")
    era = {c["id"]: c["name"] for c in json.loads(raw(args.commit, "data/era-cards.json"))}
    have = db_names()
    ours = resolver(have, era, {int(k): v for k, v in json.loads(raw(args.commit, "data/card-aliases.json")).items()})
    weights = {int(k): w for k, w in src.get("rarity_weights", {}).items()}
    # Their made-up cards (Gate Guardian-F ...) never come here: no custom cards.
    custom = {c["id"]: c["name"] for c in json.loads(raw(args.commit, "data/custom-cards.json"))}
    cards, pending = [], []
    for slot in ("common", "rare"):
        for theirs in src[slot]:
            if theirs in custom:
                print(f"  skipped {custom[theirs]} ({theirs}): one of their custom cards")
                continue
            cid = ours(theirs)
            rarity = "common"
            if slot == "rare":
                rarity = "ultra" if "Ultra Rare" in src.get("rarities", {}).get(str(theirs), []) else "rare"
            row = {"id": cid, "name": have.get(cid) or era.get(cid, str(cid)), "rarity": rarity}
            if weights.get(theirs, 1) != 1:
                row["weight"] = weights[theirs]
            (cards if cid in have else pending).append(row)
    if args.where and pending:
        print(f"looking up {len(pending)} pending cards on YGOPRODeck...")
        where = first_prints([r["id"] for r in pending])
        for r in pending:
            if r["id"] in where:
                r["first_print"] = where[r["id"]]
    image = f"{args.code}.jpg"
    pack = {
        "code": args.code,
        "name": args.name or src["name"],
        "kind": "character",
        "pack_image": image,
        "pack_size": src.get("size", 9),
        "short_print_chance": 0,
        "rare_odds": RARE_ODDS,
        "source": {"repo": REPO, "commit": args.commit, "pack": args.pack},
        "cards": cards,
        "pending": pending,
    }
    PACK_DIR.mkdir(parents=True, exist_ok=True)
    out = PACK_DIR / f"{args.code}.json"
    write(out, pack)
    art = ART_DIR / image
    if not art.exists():
        try:
            art.write_bytes(raw(args.commit, f"assets/packs/{args.pack}.jpg"))
            print(f"pack art -> {art.relative_to(ROOT)}")
        except Exception as e:  # noqa: BLE001
            print(f"no pack art ({e}); add {art.relative_to(ROOT)} by hand", file=sys.stderr)
    print(f"{out.relative_to(ROOT)}: {len(cards)} cards, {len(pending)} pending")


def refresh() -> None:
    have = db_names()
    for path in sorted(PACK_DIR.glob("*.json")):
        pack = json.loads(path.read_text(encoding="utf-8"))
        now = [r for r in pack.get("pending", []) if r["id"] in have]
        if now:
            for r in now:
                r.pop("first_print", None)
                r["name"] = have[r["id"]]
            pack["cards"] += now
            pack["pending"] = [r for r in pack["pending"] if r["id"] not in have]
            write(path, pack)
        left = len(pack.get("pending", []))
        moved = ", ".join(r["name"] for r in now) or "none"
        print(f"{path.name}: moved in {len(now)} ({moved}); {left} still pending")


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--pack", help="their pack id, e.g. DRAFT-YAMI-YUGI")
    ap.add_argument("--code", help="our set code, e.g. YAMI-YUGI")
    ap.add_argument("--name", help="pack name (default: theirs)")
    ap.add_argument("--commit", default=COMMIT)
    ap.add_argument("--where", action="store_true", help="note each pending card's first print")
    ap.add_argument("--refresh", action="store_true", help="move newly imported cards out of pending")
    args = ap.parse_args()
    if args.refresh:
        refresh()
    elif args.pack and args.code:
        import_pack(args)
    else:
        ap.error("give --pack and --code, or --refresh")


if __name__ == "__main__":
    main()
