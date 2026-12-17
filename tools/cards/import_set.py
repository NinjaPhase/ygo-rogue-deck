"""Import a booster set from YGOPRODeck into assets/data/cards/cards.db.

Adds the set's cards to `cards` (cards already there keep their effects and
set_code), its card list with rarities to `set_cards`, and a `sets` row so
the shop sells it. Card art is fetched separately by tools/cards/fetch_images.py.

Usage (from the repo root):
    python tools/cards/import_set.py "Legend of Blue Eyes White Dragon" --code LOB \
        --image LOB-BoosterEN.webp [--price 300] [--pack-size 9]

When YGOPRODeck numbers the set's prints under another code (Spell Ruler is
listed as SRL-###, its North American first print was MRL-###), pass
--print-code to match those prints; they are stored under --code:
    python tools/cards/import_set.py "Spell Ruler" --code MRL --print-code SRL \
        --image MRL-BoosterNA.png

A starter deck is imported as a deck: its cards are listed under its code but
it is never sold as packs (no pack image needed):
    python tools/cards/import_set.py "Starter Deck: Kaiba" --code SDK --kind deck \
        --released 2002-03-29

Where YGOPRODeck lacks a card's North American print (SDY-004 is only listed
as SDY-E004), the European number (CODE-E###) stands in for it.

With --source yugipedia the card list, numbers and rarities come from
Yugipedia's "Set Card Lists:<set> (TCG-NA)" page instead (cards its list
leaves Common but a North American gallery marks as a Short Print count as
short prints), card stats and text still come from YGOPRODeck, and any
difference between the two is printed. A missing pack image is downloaded
from Yugipedia's File:<image>:
    python tools/cards/import_set.py "Pharaonic Guardian" --code PGD --source yugipedia \
        --image PGD-BoosterNA.png --released 2003-07-18
"""

import argparse
import json
import re
import sqlite3
import sys
import urllib.error
import urllib.parse
import urllib.request
from pathlib import Path

from migrate import migrate

ROOT = Path(__file__).resolve().parents[2]
API = "https://db.ygoprodeck.com/api/v7/cardinfo.php?cardset={}"
USER_AGENT = "yugioh-set-importer/1.0"

RARITY = {
    "Common": "common",
    "Short Print": "short_print",
    "Super Short Print": "short_print",
    "Rare": "rare",
    "Super Rare": "super",
    "Ultra Rare": "ultra",
    "Secret Rare": "secret",
    # The abbreviations some card lists use (Rise of Destiny's).
    "C": "common",
    "SP": "short_print",
    "SSP": "short_print",
    "R": "rare",
    "SR": "super",
    "UR": "ultra",
    "ScR": "secret",
}


def our_rarity(text: str) -> str | None:
    """Our rarity for a written one. "Rare, Ultimate Rare" lists a card's prints:
    Ultimate Rare is a parallel print (from Soul of the Duelist on), so the
    first rarity we know is the card's own."""
    for part in text.split(","):
        if (r := RARITY.get(part.strip())) is not None:
            return r
    return None


# Race names as the Vol. 1 data already spells them.
RACE = {"Winged Beast": "winged"}
SPELL_TRAP_SUBTYPE = {
    "Normal": None,
    "Equip": "equip",
    "Field": "field",
    "Continuous": "continuous",
    "Quick-Play": "quickplay",
    "Counter": "counter",
    "Ritual": "ritual",
}


def fetch(set_name: str) -> list[dict]:
    url = API.format(urllib.parse.quote(set_name))
    req = urllib.request.Request(url, headers={"User-Agent": USER_AGENT})
    with urllib.request.urlopen(req, timeout=60) as resp:
        return json.load(resp)["data"]


def fetch_name(name: str) -> dict | None:
    url = "https://db.ygoprodeck.com/api/v7/cardinfo.php?name=" + urllib.parse.quote(name)
    req = urllib.request.Request(url, headers={"User-Agent": USER_AGENT})
    try:
        with urllib.request.urlopen(req, timeout=60) as resp:
            return json.load(resp)["data"][0]
    except urllib.error.HTTPError:
        return None


def yugipedia_members(args, cards: list[dict]) -> tuple[list[tuple], list[tuple]]:
    """Card rows and set_cards rows with Yugipedia's list, numbers and rarities."""
    import yugipedia

    entries = yugipedia.set_list(args.set_name, args.region)
    marked: dict[str, str] = {}
    for title in yugipedia.galleries(args.set_name, args.region):
        for number, rarity in yugipedia.gallery_rarities(title).items():
            if "Short Print" in rarity:
                marked[number] = rarity
    by_name = {c["name"].lower(): c for c in cards}
    print_code = args.print_code or args.code
    rows, members = [], []
    for number, name, rarity in entries:
        if rarity == "Common" and number in marked:
            print(f"note  {number} {name}: Common on the list, {marked[number]} in a gallery", file=sys.stderr)
            rarity = marked[number]
        c = by_name.get(name.lower()) or fetch_name(name)
        if c is None:
            raise SystemExit(f"{number} {name}: not on YGOPRODeck, can't read its stats")
        if c["name"] != name:
            print(f"diff  {number}: Yugipedia names it {name!r}, YGOPRODeck {c['name']!r}", file=sys.stderr)
        ours = our_rarity(rarity)
        if ours is None:
            raise SystemExit(f"{number} {name}: unknown rarity {rarity}")
        prints = [p for p in c.get("card_sets", []) if p["set_name"] == args.set_name
                  and p["set_code"] == number.replace(args.code, print_code, 1)]
        if not prints:
            print(f"diff  {number} {name}: YGOPRODeck has no such print", file=sys.stderr)
        elif ours not in {our_rarity(p["set_rarity"]) for p in prints}:
            print(f"diff  {number} {name}: Yugipedia {rarity}, YGOPRODeck {prints[0]['set_rarity']} (Yugipedia kept)",
                  file=sys.stderr)
        rows.append(card_row(c, args.code.lower()))
        members.append((args.code, number, c["id"], ours))
    check_stats(entries, rows, members)
    return rows, members


def check_stats(entries, rows: list[tuple], members: list[tuple]) -> None:
    """Compare each card's stats with its Yugipedia page; Yugipedia's win."""
    import yugipedia

    # A page title can't hold '#' (it starts a section link): "Skull Knight
    # #2" would read Skull Knight's page.
    tables = yugipedia.card_tables([name for _, name, _ in entries if "#" not in name])
    for i, (number, name, _) in enumerate(entries):
        t = tables.get(name)
        if t is None:
            print(f"diff  {number} {name}: no Yugipedia card page to check", file=sys.stderr)
            continue
        row = list(rows[i])
        password = t.get("password", "")
        if password.isdigit() and int(password) != row[0]:
            # Another card's page (a redirect): don't take its stats.
            print(f"diff  {number} {name}: Yugipedia's page has password {password}, YGOPRODeck {row[0]} "
                  "(not checked)", file=sys.stderr)
            continue
        want = {}
        if t.get("password", "").isdigit():
            want[0] = int(t["password"])
        if row[2] == "monster":
            if t.get("attribute"):
                want[4] = t["attribute"].lower()
            if t.get("types"):
                race = t["types"].split("/")[0].strip()
                want[5] = RACE.get(race, race.lower())
            for col, key in ((6, "level"), (7, "atk"), (8, "def")):
                if t.get(key, "").isdigit():
                    want[col] = int(t[key])
        for col, value in want.items():
            if row[col] != value:
                print(f"diff  {number} {name}: column {col} YGOPRODeck {row[col]!r}, Yugipedia {value!r} (Yugipedia kept)",
                      file=sys.stderr)
                row[col] = value
        rows[i] = tuple(row)
        members[i] = (*members[i][:2], row[0], members[i][3])


def fetch_pack_image(name: str) -> None:
    import yugipedia

    dest = ROOT / "assets" / "img" / "packs" / name
    if dest.exists():
        return
    data = yugipedia.get(yugipedia.file_url(name))
    dest.parent.mkdir(parents=True, exist_ok=True)
    dest.write_bytes(data)
    print(f"pack image saved to {dest.relative_to(ROOT)}")


def card_row(c: dict, set_code: str) -> tuple:
    t = c["type"]
    if t == "Spell Card" or t == "Trap Card":
        kind = "spell" if t == "Spell Card" else "trap"
        sub = SPELL_TRAP_SUBTYPE.get(c.get("race", "Normal"))
        subtypes = [sub] if sub else []
        return (c["id"], c["name"], kind, json.dumps(subtypes), None, None, 0, 0, 0, c["desc"], set_code)
    subtypes = []
    if "Toon" in t:
        subtypes.append("toon")
    if "Fusion" in t:
        subtypes.append("fusion")
    elif "Ritual" in t:
        subtypes.append("ritual")
    if "Normal" in t:
        subtypes.append("normal")
    elif "Effect" in t or "Toon" in t or "Spirit" in t:
        subtypes.append("effect")
    if "Flip" in t:
        subtypes.append("flip")
    if "Spirit" in t:
        subtypes.append("spirit")
    if "Union" in t:
        subtypes.append("union")
    race = c.get("race", "")
    race = RACE.get(race, race.lower())
    attr = (c.get("attribute") or "").lower() or None
    return (
        c["id"], c["name"], "monster", json.dumps(subtypes), attr, race,
        c.get("level", 0), c.get("atk", 0), c.get("def", 0), c["desc"], set_code,
    )


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("set_name")
    ap.add_argument("--code", required=True, help="set code prefix, e.g. LOB")
    ap.add_argument("--print-code", help="set code YGOPRODeck numbers the prints with (default: --code)")
    ap.add_argument("--image", default="", help="pack image file in assets/img/packs (needed for packs)")
    ap.add_argument("--kind", choices=["pack", "deck"], default="pack")
    ap.add_argument("--released", help="first North American release, YYYY-MM-DD")
    ap.add_argument("--price", type=int, default=300)
    ap.add_argument("--pack-size", type=int, default=9)
    ap.add_argument("--db", type=Path, default=ROOT / "assets" / "data" / "cards" / "cards.db")
    ap.add_argument("--source", choices=["ygoprodeck", "yugipedia"], default="ygoprodeck",
                    help="where the card list, numbers and rarities come from")
    ap.add_argument("--region", default="NA", help="Yugipedia card list region (TCG-<region>)")
    args = ap.parse_args()
    if args.kind == "pack" and not args.image:
        ap.error("a pack needs --image")

    cards = fetch(args.set_name)
    if args.source == "yugipedia":
        rows, members = yugipedia_members(args, cards)
        if args.image:
            fetch_pack_image(args.image)
        return store(args, rows, members)
    # Only the original print run's numbers (LOB-001, not LOB-EN001 / LOB-E001).
    print_code = args.print_code or args.code
    number_re = re.compile(rf"^{re.escape(print_code)}-(\d+)$")
    european_re = re.compile(rf"^{re.escape(print_code)}-E(\d+)$")
    rows, members = [], []
    for c in cards:
        in_set = [s for s in c.get("card_sets", []) if s["set_name"] == args.set_name]
        prints = [s for s in in_set if number_re.match(s["set_code"])]
        if not prints:
            prints = [s for s in in_set if european_re.match(s["set_code"])]
            if prints:
                print(f"note  {c['name']}: only {prints[0]['set_code']} listed, used as its number", file=sys.stderr)
        if not prints:
            print(f"skip  {c['name']}: no {print_code}-### print", file=sys.stderr)
            continue
        # Ultimate Rare prints are parallels of the card's own print.
        prints = [s for s in prints if our_rarity(s["set_rarity"])] or prints
        rarity = our_rarity(prints[0]["set_rarity"])
        if rarity is None:
            print(f"skip  {c['name']}: unknown rarity {prints[0]['set_rarity']}", file=sys.stderr)
            continue
        rows.append(card_row(c, args.code.lower()))
        number = (number_re.match(prints[0]["set_code"]) or european_re.match(prints[0]["set_code"])).group(1)
        members.append((args.code, f"{args.code}-{number}", c["id"], rarity))
    return store(args, rows, members)


def store(args, rows: list[tuple], members: list[tuple]) -> int:
    with sqlite3.connect(args.db) as db:
        migrate(db)
        # A card YGOPRODeck gives under an alternate-art passcode (Final Flame
        # 73134082 in TP3) that we already have under its own is that card.
        have = {i for i, in db.execute("SELECT id FROM cards")}
        by_name = {n.lower(): i for i, n in db.execute("SELECT id, name FROM cards ORDER BY id DESC")}
        same = {r[0]: by_name[r[1].lower()] for r in rows if r[0] not in have and r[1].lower() in by_name}
        for alt, ours in same.items():
            print(f"note  {alt}: already here as {ours}, kept", file=sys.stderr)
        rows = [r for r in rows if r[0] not in same]
        members = [(m[0], m[1], same.get(m[2], m[2]), m[3]) for m in members]
        db.executemany(
            """INSERT INTO cards (id, name, kind, subtypes, attribute, race, level, atk, def, text, set_code)
               VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
               ON CONFLICT (id) DO NOTHING""",
            rows,
        )
        db.execute(
            """INSERT INTO sets (code, name, pack_image, price, pack_size, kind, released) VALUES (?, ?, ?, ?, ?, ?, ?)
               ON CONFLICT (code) DO UPDATE SET name = excluded.name, pack_image = excluded.pack_image,
                   price = excluded.price, pack_size = excluded.pack_size, kind = excluded.kind,
                   released = COALESCE(excluded.released, sets.released)""",
            (args.code, args.set_name, args.image, 0 if args.kind == "deck" else args.price,
             args.pack_size, args.kind, args.released),
        )
        # Keep art variants already tagged on this set's prints.
        arts = dict(db.execute("SELECT card_id, art FROM set_cards WHERE set_code = ? AND art IS NOT NULL", (args.code,)))
        db.execute("DELETE FROM set_cards WHERE set_code = ?", (args.code,))
        db.executemany(
            "INSERT INTO set_cards (set_code, number, card_id, rarity, art) VALUES (?, ?, ?, ?, ?)",
            [(*m, arts.get(m[2])) for m in members],
        )
    print(f"{args.code}: {len(members)} cards in set, {len(rows)} card rows offered (existing cards kept)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
