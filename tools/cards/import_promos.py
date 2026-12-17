"""Import promotional cards (tools/cards/promos.json) into assets/data/cards/cards.db.

A promo product (a video game's promo cards, a tin, a sneak peek, a
tournament prize...) is stored as a set of kind 'promo': listed with the
sets, never sold. Only the cards promos.json names go in: the ones we need,
not every card the product held. Each card's stats and text come from
YGOPRODeck, and its print number and rarity from its print in that product
(the North American print where there are several).

promos.json holds one entry per product: our set code (unique: a product
whose YGOPRODeck code is already taken gets its own, e.g. FETSP for the
Flaming Eternity Sneak Peek's SP1), YGOPRODeck's set name, its first North
American release date, and its cards by id (a card may give its `rarity`
when YGOPRODeck's is not one: Attack Guidance Armor's "New").

partial_sets.json (written by tools/rogue/import_opponents.py --partial-sets)
holds the products the Rogue opponents' later cards were first printed in,
in the same form plus each product's `kind` (pack, deck or promo; default
promo) and `size` (every card it held). A product with fewer cards here than
its size is stored with complete = 0: a partial set, listed but never sold.

Usage (from the repo root):
    python tools/cards/import_promos.py [--list tools/cards/partial_sets.json] [--code DDS ...]
Then fetch the art (python tools/cards/fetch_images.py) and apply the
effects (python tools/cards/apply_sql.py tools/cards/sql/effects/promo.sql).
Re-running is safe: cards already in the database keep their effects.
"""

import argparse
import json
import re
import sqlite3
import sys
import urllib.request
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from import_set import USER_AGENT, card_row, our_rarity  # noqa: E402
from migrate import migrate  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
PROMOS = ROOT / "tools" / "cards" / "promos.json"
API = "https://db.ygoprodeck.com/api/v7/cardinfo.php?id={}"

# Promo rarities beyond a booster's.
PROMO_RARITY = {
    "Prismatic Secret Rare": "secret",
    "Ultra Parallel Rare": "ultra",
    "Gold Rare": "ultra",
    # A parallel print, used only when the card has no other in the product.
    "Ultimate Rare": "ultra",
}
PARALLEL = ("Ultimate Rare", "Ghost Rare")


def rarity(text: str) -> str | None:
    return our_rarity(text) or next((PROMO_RARITY[p.strip()] for p in text.split(",") if p.strip() in PROMO_RARITY), None)


def fetch(ids: list[int]) -> dict[int, dict]:
    url = API.format(",".join(map(str, ids)))
    req = urllib.request.Request(url, headers={"User-Agent": USER_AGENT})
    with urllib.request.urlopen(req, timeout=60) as resp:
        return {c["id"]: c for c in json.load(resp)["data"]}


def print_of(card: dict, set_name: str) -> dict | None:
    """The card's print in `set_name`: the North American one (XXX-ENnnn or
    XXX-nnn) before a European one (XXX-Ennn), and its own print before a
    parallel (Ultimate Rare) one."""
    prints = [p for p in card.get("card_sets", []) if p["set_name"] == set_name]
    prints.sort(key=lambda p: (bool(re.search(r"-E\d", p["set_code"])), p["set_rarity"].strip() in PARALLEL))
    return prints[0] if prints else None


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--list", type=Path, default=PROMOS, help="the products to import (default: promos.json)")
    ap.add_argument("--code", nargs="*", help="only these products (our codes)")
    ap.add_argument("--db", type=Path, default=ROOT / "assets" / "data" / "cards" / "cards.db")
    args = ap.parse_args()
    products = json.loads(args.list.read_text(encoding="utf-8"))
    if args.code:
        products = [p for p in products if p["code"] in args.code]
    cards = fetch(sorted({c["id"] for p in products for c in p["cards"]}))
    with sqlite3.connect(args.db) as db:
        migrate(db)
        for p in products:
            rows, members = [], []
            for want in p["cards"]:
                c = cards.get(want["id"])
                if c is None:
                    raise SystemExit(f"{p['code']}: {want['name']} ({want['id']}) is not on YGOPRODeck")
                pr = print_of(c, p["name"])
                if pr is None:
                    raise SystemExit(f"{p['code']}: {c['name']} has no print in {p['name']!r}")
                # A print YGOPRODeck has no rarity for names its own ("rarity").
                r = want.get("rarity") or rarity(pr["set_rarity"])
                if r is None:
                    raise SystemExit(f"{p['code']}: {c['name']}: unknown rarity {pr['set_rarity']}")
                rows.append(card_row(c, p["code"].lower()))
                members.append((p["code"], pr["set_code"], c["id"], r))
            db.executemany(
                """INSERT INTO cards (id, name, kind, subtypes, attribute, race, level, atk, def, text, set_code)
                   VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
                   ON CONFLICT (id) DO NOTHING""",
                rows,
            )
            kind = p.get("kind", "promo")
            if kind not in ("pack", "deck", "promo"):
                raise SystemExit(f"{p['code']}: unknown kind {kind!r}")
            complete = len(p["cards"]) >= p.get("size", 0)
            db.execute(
                """INSERT INTO sets (code, name, pack_image, price, pack_size, kind, released, complete)
                   VALUES (?, ?, '', 0, 0, ?, ?, ?)
                   ON CONFLICT (code) DO UPDATE SET name = excluded.name, kind = excluded.kind,
                       released = excluded.released, complete = excluded.complete, price = 0, pack_size = 0""",
                (p["code"], p["name"], kind, p["released"], int(complete)),
            )
            arts = dict(db.execute("SELECT card_id, art FROM set_cards WHERE set_code = ? AND art IS NOT NULL", (p["code"],)))
            db.execute("DELETE FROM set_cards WHERE set_code = ?", (p["code"],))
            db.executemany(
                "INSERT INTO set_cards (set_code, number, card_id, rarity, art) VALUES (?, ?, ?, ?, ?)",
                [(*m, arts.get(m[2])) for m in members],
            )
            partial = "" if complete else f" ({len(members)} of {p['size']}, partial)"
            print(f"{p['code']}: {', '.join(f'{m[1]} {c[1]}' for m, c in zip(members, rows))}{partial}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
