"""Import early OCG sets (tools/cards/ocg_sets.json) into assets/data/cards/cards.db.

An OCG set (Vol.1, Booster 1, Starter Box...) is stored with region 'ocg':
listed with the sets, never sold. Its card list, rarities and order come from
Yugipedia's "Set Card Lists:<set> (OCG-JP)"; each card's stats and English text
from YGOPRODeck.

Only Normal Monsters are added to `cards` for now (they need no effects).
`set_cards` lists every card of the set that cards.db has, TCG cards it
already holds included; a set missing some of its cards is stored with
complete = 0. Series 1 sets had no printed numbers, so their prints are
numbered <CODE>-<nnn> in list order; from Series 2 (Magic Ruler: MR-01) the
printed number is kept. A new card's set_code is the first (oldest) OCG
set it is in, lowercase (like the existing `vol1`).

A set with `"era": "gx"` in ocg_sets.json is a Yu-Gi-Oh! GX era set
(Premium Pack 8, The Lost Millennium on): stored with `sets.era = 'gx'`,
and the cards it adds (those whose set_code is its own) with
`cards.era = 'gx'`, which the game keeps locked. Cards already in cards.db
(the old engine's) stay unlocked (rule `gx-cards-locked`).

Usage (from the repo root):
    python tools/cards/import_ocg.py [--code VOL2 B1 ...]
Then fetch the art (python tools/cards/fetch_images.py) and rebuild relations
(python tools/cards/relations.py). Re-running is safe: cards already in the
database keep their data, effects and set_code.
"""

import argparse
import json
import re
import sqlite3
import sys
import urllib.error
import urllib.parse
import urllib.request
from collections import Counter
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import yugipedia  # noqa: E402
from import_promos import rarity as promo_rarity  # noqa: E402
from import_set import USER_AGENT, card_row  # noqa: E402
from migrate import migrate  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
SETS = ROOT / "tools" / "cards" / "ocg_sets.json"
API = "https://db.ygoprodeck.com/api/v7/cardinfo.php?"
# OCG rarity names beyond the TCG's.
OCG_RARITY = {"Normal Rare": "rare", "Parallel Rare": "rare", "Normal Parallel Rare": "common"}


def rarity(text: str) -> str | None:
    first = text.split(",")[0].strip()
    return OCG_RARITY.get(first) or promo_rarity(text)


NUMBER = re.compile(r"^[A-Z0-9]+-[A-Z]*\d+$")
# Rule, FAQ and tip cards have a section of their own in a set's list
# (Booster R1 to R3): not game cards (as in set_progress.py).
NOT_CARDS = re.compile(r"\b(rules?|faq|combo|introduction)\b", re.I)


def card_list(name: str) -> list[tuple[str, str, str | None]]:
    """(card name, rarity text, printed number or None) for every card on the
    set's OCG-JP list, in order: every {{Set list}} on the page (EX Starter
    Box lists its promotional cards, then each Deck), each card once, but
    none from a rule, FAQ or tip section."""
    title = f"Set Card Lists:{name} (OCG-JP)"
    text = yugipedia.wikitext(title)
    if text is None:
        raise SystemExit(f"Yugipedia has no page {title!r}")
    out = []
    seen = set()
    blocks = text.split("{{Set list")
    for before, block in zip(blocks, blocks[1:]):
        # The block's section: the last heading before it.
        heads = re.findall(r"^=+\s*(.*?)\s*=+\s*$", before.rsplit("}}", 1)[-1], re.M)
        if heads and NOT_CARDS.search(heads[-1]):
            continue
        body = block.split("}}", 1)[0]
        head, _, entries = body.partition("\n")
        default = re.search(r"\|\s*rarities\s*=\s*([^|\n]+)", head)
        default = default.group(1).strip() if default else "Common"
        for line in entries.splitlines():
            line = line.split("//", 1)[0].strip()
            if not line or line.startswith(("|", "{", "}")):
                continue
            parts = [p.strip() for p in line.split(";")]
            number = parts.pop(0) if len(parts) > 1 and NUMBER.match(parts[0]) else None
            # No number in a numbered list: a ticket card that can't be used in
            # a Duel (Structure Deck: Pegasus's "Duelist Kingdom").
            if not parts[0]:
                continue
            if parts[0] in seen:
                continue
            seen.add(parts[0])
            out.append((parts[0], parts[1] if len(parts) > 1 and parts[1] else default, number))
    return out


def ygoprodeck(**query) -> list[dict]:
    req = urllib.request.Request(API + urllib.parse.urlencode(query), headers={"User-Agent": USER_AGENT})
    try:
        with urllib.request.urlopen(req, timeout=60) as resp:
            return json.load(resp)["data"]
    except urllib.error.HTTPError as e:
        if e.code == 400:  # none of the cards asked for exist
            return []
        raise


def lookup(names: list[str]) -> dict[str, dict]:
    """Lowercase Yugipedia name -> YGOPRODeck card. Names YGOPRODeck spells
    differently are found by their Yugipedia password."""
    out: dict[str, dict] = {}
    for i in range(0, len(names), 40):
        for c in ygoprodeck(name="|".join(names[i:i + 40])):
            out[c["name"].lower()] = c
    missing = [n for n in names if n.lower() not in out]
    if missing:
        tables = yugipedia.card_tables(missing)
        ids = {n: tables.get(n, {}).get("password", "").strip() for n in missing}
        found = {c["id"]: c for c in ygoprodeck(id=",".join(i for i in ids.values() if i.isdigit()))} if any(
            i.isdigit() for i in ids.values()) else {}
        for n, i in ids.items():
            if i.isdigit() and int(i) in found:
                out[n.lower()] = found[int(i)]
    return out


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--code", nargs="*", help="only these sets (our codes)")
    ap.add_argument("--db", type=Path, default=ROOT / "assets" / "data" / "cards" / "cards.db")
    args = ap.parse_args()
    sets = sorted(json.loads(SETS.read_text(encoding="utf-8")), key=lambda s: s["released"])
    if args.code:
        sets = [s for s in sets if s["code"] in args.code]
    lists = {s["code"]: card_list(s["name"]) for s in sets}
    names = sorted({n for cards in lists.values() for n, _, _ in cards})
    cards = lookup(names)
    unknown = [n for n in names if n.lower() not in cards]
    if unknown:
        raise SystemExit(f"not on YGOPRODeck: {', '.join(unknown)}")

    with sqlite3.connect(args.db) as db:
        migrate(db)
        for s in sets:
            have = {i for i, in db.execute("SELECT id FROM cards")}
            by_name = {n.lower(): i for i, n in db.execute("SELECT id, name FROM cards ORDER BY id DESC")}
            # A card we hold under two passcodes (Dark Magician's alternate
            # art) is the one whose own set this is.
            own = {n.lower(): i for i, n in db.execute("SELECT id, name FROM cards WHERE set_code = ?", (s["code"].lower(),))}

            def ours(c: dict) -> int | None:
                name = c["name"].lower()
                return own.get(name) or (c["id"] if c["id"] in have else by_name.get(name))

            rows, left_out = [], Counter()
            for name, _, _ in lists[s["code"]]:
                c = cards[name.lower()]
                if ours(c) is not None or any(r[0] == c["id"] for r in rows):
                    continue
                if c["type"] == "Normal Monster":
                    rows.append(card_row(c, s["code"].lower()))
                else:
                    left_out[c["type"]] += 1
            db.executemany(
                """INSERT INTO cards (id, name, kind, subtypes, attribute, race, level, atk, def, text, set_code)
                   VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
                   ON CONFLICT (id) DO NOTHING""",
                rows,
            )
            have |= {r[0] for r in rows}
            by_name.update({r[1].lower(): r[0] for r in rows})
            own.update({r[1].lower(): r[0] for r in rows})

            members, seen = [], set()
            for n, (name, written, number) in enumerate(lists[s["code"]], 1):
                c = cards[name.lower()]
                cid = ours(c)
                if cid is None or cid in seen:
                    continue
                r = rarity(written)
                if r is None:
                    raise SystemExit(f"{s['code']}: {name}: unknown rarity {written!r}")
                seen.add(cid)
                members.append((s["code"], number or f"{s['code']}-{n:03}", cid, r))
            complete = len(members) == len(lists[s["code"]])
            # A video game's promo cards (G4, the Duel Monsters 4 Yugi Deck's)
            # are a promo, not a pack.
            kind = s.get("kind", "pack")
            era = s.get("era")
            db.execute(
                """INSERT INTO sets (code, name, pack_image, price, pack_size, kind, released, region, complete, era)
                   VALUES (?, ?, '', 0, 0, ?, ?, 'ocg', ?, ?)
                   ON CONFLICT (code) DO UPDATE SET name = excluded.name, kind = excluded.kind, released = excluded.released,
                       region = 'ocg', complete = excluded.complete, price = 0, pack_size = 0, era = excluded.era""",
                (s["code"], s["name"], kind, s["released"], int(complete), era),
            )
            # A GX set's own cards are GX cards: locked in the game.
            if era == "gx":
                db.execute("UPDATE cards SET era = 'gx' WHERE set_code = ?", (s["code"].lower(),))
            arts = dict(db.execute("SELECT card_id, art FROM set_cards WHERE set_code = ? AND art IS NOT NULL", (s["code"],)))
            db.execute("DELETE FROM set_cards WHERE set_code = ?", (s["code"],))
            db.executemany(
                "INSERT INTO set_cards (set_code, number, card_id, rarity, art) VALUES (?, ?, ?, ?, ?)",
                [(*m, arts.get(m[2])) for m in members],
            )
            out = ", ".join(f"{k} {v}" for k, v in sorted(left_out.items()))
            print(f"{s['code']}: {len(lists[s['code']])} listed, {len(members) - len(rows)} already here, "
                  f"{len(rows)} added{'; left out: ' + out if out else ''}{'' if complete else ' (incomplete)'}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
