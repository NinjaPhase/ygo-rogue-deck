"""Import ygo-rogue-duelist's (CC0) shop boosters as custom packs, and the
card tables its shop singles use.

Every pack in their data/packs.json that a shop can sell (not a duelist's
"draft" pack) and that cards.db doesn't already hold as a set becomes
assets/data/cards/packs/<CODE>.json, kind "pack" (CardDb::load_custom_packs),
its art in assets/img/packs/. Their Tournament Pack Collection (their
EN-TP4: TP1-TP5 in one 9-card pack) is our TPC and takes TP1-TP5 off sale
("replaces"); Stinkers (Junk curse) is in a quarter of the shops
("shop_chance"), as theirs.

Packs open like theirs (campaign_expansion.open_pack): nine cards, eight
from the common list and one from the rare list, each card as likely as
card_rarity.weight (0.65 for their Ultra list, x1.5 for Exodia's pieces)
times the pack's rarity_weights. Here that is each card's "weight" (x100),
the rare slot's rarity odds summing the rare list's weights by rarity.
(Their pack also guarantees up to three Normal Monsters; ours doesn't.)

A card not in cards.db (by id, by their alias, or by name) goes in the
pack's `pending`: listed, never drawn, until it is imported (then run
--refresh: it moves them into their packs, recounts the rare odds and
rewrites the list of the cards still missing). docs/rogue/SHOP_PACK_CARDS_MISSING.md lists every pending card.

It also writes assets/data/rogue/shop.json: their single-card weights
(card_rarity.weight) and the cards their shop's removal slot draws from
(shop_rewards.BACKROW_REMOVAL), by our ids.

Usage (from the repo root):
    python tools/rogue/import_shop_packs.py [--src CLONE] [--commit SHA]
    python tools/rogue/import_shop_packs.py --refresh
"""

import argparse
import ast
import json
import sqlite3
import sys
from collections import defaultdict
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from import_character_pack import ART_DIR, DB, PACK_DIR, REPO, db_names, raw, write  # noqa: E402
from import_opponents import Cards, Source  # noqa: E402
from import_weights import COMMIT  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
SHOP = ROOT / "assets/data/rogue/shop.json"
DOC = ROOT / "docs/rogue/SHOP_PACK_CARDS_MISSING.md"

# Their pack id -> our code, where theirs is taken (our TP4 is the real
# Tournament Pack 4) or not a set code.
CODES = {"EN-TP4": "TPC"}
NAMES = {"EN-TP4": "Tournament Pack Collection"}
REPLACES = {"EN-TP4": ["TP1", "TP2", "TP3", "TP4", "TP5"]}
PRICE = 300
PACK_SIZE = 9
# Print rarities, highest first, as our rarities.
RARITY = [
    ("Secret Rare", "secret"), ("Ultimate Rare", "ultra"), ("Ultra Rare", "ultra"), ("Ultraparallel", "ultra"),
    ("Super Rare", "super"),
]
# Card weights (card_rarity.py).
ULTRA_WEIGHT = 0.65
EXODIA = {33396948, 7902349, 44519536, 70903634, 8124921}
EXODIA_WEIGHT = 1.5
# WC2004's Millennium Puzzle packs have no wrapper art upstream (drawn by
# their UI from data/wc4-pack-art.json); ours is drawn here.
PUZZLE = {"WC4-20", "WC4-21", "WC4-22", "WC4-23"}


def ultra_ids(src: Source) -> set[int]:
    ids = set(src.json("data/champion-ultra.json")["cards"])
    ids |= {int(c) for c, n in src.json("data/collector-banlist.json")["limits"].items() if n == 1}
    return ids


def card_weight(cid: int, ultra: set[int]) -> float:
    w = ULTRA_WEIGHT if cid in ultra else 1.0
    return w * (EXODIA_WEIGHT if cid in EXODIA else 1.0)


def backrow_removal(src: Source) -> list[str]:
    """shop_rewards.BACKROW_REMOVAL: card names."""
    tree = ast.parse((src.root / "shop_rewards.py").read_text(encoding="utf-8"))
    for node in tree.body:
        if isinstance(node, ast.Assign) and any(getattr(t, "id", "") == "BACKROW_REMOVAL" for t in node.targets):
            call = node.value
            return sorted(ast.literal_eval(call.args[0] if isinstance(call, ast.Call) else call))
    sys.exit("BACKROW_REMOVAL not found in their shop_rewards.py")


def rare_odds(rows: list[dict]) -> dict[str, int]:
    """The rare slot's odds: the rare list's weights summed by rarity."""
    odds = defaultdict(int)
    for r in rows:
        if r["rarity"] != "common":
            odds[r["rarity"]] += r.get("weight", 1)
    return dict(sorted(odds.items()))


def refresh() -> None:
    """Move the pending cards cards.db now has into their packs."""
    have = db_names()
    missing: dict[int, dict] = {}
    for path in sorted(PACK_DIR.glob("*.json")):
        pack = json.loads(path.read_text(encoding="utf-8"))
        if pack.get("kind") != "pack" or "pack" not in pack.get("source", {}):
            continue
        now = [r for r in pack.get("pending", []) if r["id"] in have]
        if now:
            for r in now:
                r["name"] = have[r["id"]]
            pack["cards"] += now
            pack["pending"] = [r for r in pack["pending"] if r["id"] not in have]
            pack["rare_odds"] = rare_odds(pack["cards"])
            write(path, pack)
            print(f"{path.name}: moved in {len(now)}; {len(pack['pending'])} still pending")
        for r in pack.get("pending", []):
            missing.setdefault(r["id"], {"name": r["name"], "packs": []})["packs"].append(pack["code"])
    doc(missing)


def rarity_of(src_pack: dict, cid: int) -> str:
    named = src_pack.get("rarities", {}).get(str(cid), [])
    return next((ours for theirs, ours in RARITY if theirs in named), "rare")


def puzzle_art(path: Path, name: str, tint: str) -> None:
    """A foil wrapper in the pack's colour with a Millennium Puzzle."""
    from PIL import Image, ImageDraw, ImageFont

    w, h = 400, 700
    rgb = tuple(int(tint[i:i + 2], 16) for i in (1, 3, 5))
    img = Image.new("RGB", (w, h))
    px = ImageDraw.Draw(img)
    for y in range(h):
        t = abs(y / h - 0.45) * 1.6
        px.line([(0, y), (w, y)], fill=tuple(int(c * (1 - 0.55 * t) + 40 * (1 - t)) for c in rgb))
    for y in (0, h - 34):
        px.rectangle([0, y, w, y + 34], fill=(200, 200, 210))
        for x in range(0, w, 10):
            px.line([(x, y), (x + 5, y + 34)], fill=(160, 160, 172))
    # The Puzzle: an inverted pyramid with its eye.
    cx, top, bottom = w // 2, 200, 430
    gold, dark = (232, 196, 92), (120, 88, 24)
    px.polygon([(cx - 120, top), (cx + 120, top), (cx, bottom)], fill=gold, outline=dark)
    for k in range(1, 4):
        y = top + (bottom - top) * k // 4
        half = 120 * (bottom - y) // (bottom - top)
        px.line([(cx - half, y), (cx + half, y)], fill=dark, width=2)
    px.ellipse([cx - 38, top + 34, cx + 38, top + 74], outline=dark, width=4)
    px.ellipse([cx - 12, top + 42, cx + 12, top + 66], fill=dark)
    try:
        font = ImageFont.truetype("arialbd.ttf", 34)
        small = ImageFont.truetype("arialbd.ttf", 22)
    except OSError:
        font = small = ImageFont.load_default()
    words = name.split()
    lines = [" ".join(words[:1]), " ".join(words[1:])]
    y = 470
    for line in lines:
        tw = px.textlength(line, font=font)
        px.text(((w - tw) / 2 + 2, y + 2), line, font=font, fill=(20, 20, 20))
        px.text(((w - tw) / 2, y), line, font=font, fill=(250, 250, 250))
        y += 44
    label = "WORLD CHAMPIONSHIP 2004"
    tw = px.textlength(label, font=small)
    px.text(((w - tw) / 2, 90), label, font=small, fill=(250, 250, 250))
    img.save(path, quality=90)


def build(args) -> None:
    src = Source(args.src, args.commit)
    cards = Cards(src)
    con = sqlite3.connect(DB)
    # A promo listing (the few cards we carry from a product, e.g. DB1) gives
    # way to the whole pack (CardDb::load_custom_packs).
    have_sets = {r[0] for r in con.execute("SELECT code FROM sets WHERE kind != 'promo'")}
    con.close()
    ultra = ultra_ids(src)
    tints = {p["id"]: p["tint"] for p in src.json("data/wc4-pack-art.json")["packs"]}
    # Their made-up cards are never imported.
    made_up = src.json("data/custom-cards.json")
    custom = {r["id"] for r in (made_up if isinstance(made_up, list) else made_up.get("cards", []))}
    missing: dict[int, dict] = {}
    written = []
    for p in src.json("data/packs.json"):
        if p.get("draft_only"):
            continue
        code = CODES.get(p["id"], p["code"])
        if code in have_sets:
            continue
        rows: dict[int, dict] = {}
        pending: dict[int, dict] = {}
        overrides = {int(k): float(v) for k, v in p.get("rarity_weights", {}).items()}
        for slot in ("common", "rare"):
            for theirs in p[slot]:
                if theirs in custom:
                    continue
                ours = cards.ours(theirs)
                rarity = "common" if slot == "common" else rarity_of(p, theirs)
                weight = round(100 * card_weight(theirs, ultra) * overrides.get(theirs, 1.0))
                if ours is None:
                    if theirs not in pending:
                        pending[theirs] = {"id": theirs, "name": cards.name(theirs), "rarity": rarity, "weight": weight}
                    m = missing.setdefault(theirs, {"name": cards.name(theirs), "packs": []})
                    m["packs"].append(code)
                    continue
                # A card on both lists is a rare-slot card.
                if ours in rows and slot == "common":
                    continue
                rows[ours] = {"id": ours, "name": cards.have[ours], "rarity": rarity, "weight": weight}
        uniform = all(r["weight"] == 100 for r in [*rows.values(), *pending.values()])
        for r in [*rows.values(), *pending.values()]:
            if uniform:
                r.pop("weight")
        image = f"{code}.jpg"
        pack = {
            "code": code,
            "name": NAMES.get(p["id"], p["name"]),
            "kind": "pack",
            "pack_image": image,
            "pack_size": PACK_SIZE,
            "price": PRICE,
            "short_print_chance": 0,
            "rare_odds": rare_odds(list(rows.values())),
        }
        if p.get("date"):
            pack["released"] = p["date"]
        if p.get("region") == "JP":
            pack["region"] = "ocg"
        if p.get("shop_chance") is not None:
            pack["shop_chance"] = p["shop_chance"]
        if p["id"] in REPLACES:
            pack["replaces"] = REPLACES[p["id"]]
        pack["source"] = {"repo": REPO, "commit": args.commit, "pack": p["id"]}
        pack["cards"] = list(rows.values())
        pack["pending"] = list(pending.values())
        write(PACK_DIR / f"{code}.json", pack)
        art = ART_DIR / image
        if not art.exists():
            if p["id"] in PUZZLE:
                puzzle_art(art, p["name"], tints.get(p["id"], "#888888"))
            else:
                local = src.root / "assets/packs" / f"{p['id']}.jpg"
                art.write_bytes(local.read_bytes() if local.is_file() else raw(args.commit, f"assets/packs/{p['id']}.jpg"))
        written.append((code, len(rows), len(pending)))
    for code, n, left in written:
        print(f"{code}: {n} cards, {left} pending")
    # Their single-card weights and removal slot, by our ids.
    weights = {}
    for theirs in sorted(ultra | EXODIA):
        ours = cards.ours(theirs)
        if ours is not None:
            weights[str(ours)] = card_weight(theirs, ultra)
    by_name = {n.lower(): i for i, n in sorted(cards.have.items(), reverse=True)}
    removal = sorted({by_name[n.lower()] for n in backrow_removal(src) if n.lower() in by_name})
    shop = {
        "_source": {"repo": REPO, "commit": args.commit, "note": "Generated by tools/rogue/import_shop_packs.py."},
        "card_weights": weights,
        "removal": removal,
    }
    SHOP.write_text(json.dumps(shop, indent=2) + "\n", encoding="utf-8")
    print(f"{SHOP.relative_to(ROOT)}: {len(weights)} card weights, {len(removal)} removal cards")
    doc(missing)


def doc(missing: dict[int, dict]) -> None:
    # Nothing missing: no list (and none left from before).
    if not missing:
        DOC.unlink(missing_ok=True)
        print(f"{DOC.relative_to(ROOT)}: no cards missing, removed")
        return
    lines = [
        "# Shop pack cards missing",
        "",
        "Cards in ygo-rogue-duelist's shop boosters (`assets/data/cards/packs/*.json`, kind",
        "`pack`) that `cards.db` doesn't have yet: each pack lists them in `pending` and",
        "never draws them. Import a card, then run",
        "`python tools/rogue/import_shop_packs.py --refresh`.",
        "",
        f"{len(missing)} cards.",
        "",
        "| Id | Card | Packs |",
        "|---|---|---|",
    ]
    for cid, m in sorted(missing.items(), key=lambda kv: kv[1]["name"].lower()):
        lines.append(f"| {cid} | {m['name']} | {', '.join(sorted(set(m['packs'])))} |")
    DOC.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"{DOC.relative_to(ROOT)}: {len(missing)} cards")


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--src", help="a local clone of their repo at --commit")
    ap.add_argument("--commit", default=COMMIT)
    ap.add_argument("--refresh", action="store_true", help="move newly imported cards out of pending, rewrite the missing list")
    args = ap.parse_args()
    if args.refresh:
        refresh()
    else:
        build(args)


if __name__ == "__main__":
    main()
