"""Import Story Mode's decks from Yu-Gi-Oh! The Eternal Duelist Soul (EDS).

Reads Yugipedia's pages (through tools/cards/yugipedia.py) and writes:

- assets/data/story/starters.json: the Initial Deck's eleven pools and how
  many cards the Black, Red and Green Decks take from each;
- assets/data/story/opponents/<nn>_<id>.json: one file per duelist, with
  their Deck;
- docs/story/STORY_CARDS_MISSING.md: the cards not in cards.db (left out
  of the decks, kept under `pending`) and the ones there without a
  YGOScript (played without their effects).

Usage, from the repo root:

    python tools/story/import_eds.py               # fetch from Yugipedia
    python tools/story/import_eds.py --cache DIR   # read/write DIR/<page>.wiki
    python tools/story/import_eds.py --offline --cache DIR   # never fetch

Re-run it when a missing card arrives: the decks pick it up.
"""

import argparse
import json
import re
import sqlite3
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "cards"))

DB = ROOT / "assets" / "data" / "cards" / "cards.db"
OUT = ROOT / "assets" / "data" / "story"
REPORT = ROOT / "docs" / "story" / "STORY_CARDS_MISSING.md"
GAME = "Yu-Gi-Oh! The Eternal Duelist Soul"

STARTER_PAGE = "Initial Deck (EDS)"
# The duelists of the character select, in its order: (id, page, portrait).
OPPONENTS = [
    ("tristan_taylor", "Tristan Taylor (EDS)", "TristanTaylor.png"),
    ("tea_gardner", "Tea Gardner (EDS)", "TéaGardner.png"),
    ("yugi_muto", "Yugi Muto (EDS)", "YugiMuto.png"),
    ("bakura_ryou", "Bakura Ryou (EDS)", "RyouBakura.png"),
    ("joey_wheeler", "Joey Wheeler (EDS)", "JoeyWheeler.png"),
]
# The Initial Deck's colours, in the order they are offered.
COLOURS = [
    ("black", "Black Deck", "black_choices"),
    ("red", "Red Deck", "red_choices"),
    ("green", "Green Deck", "green_choices"),
]
# EDS spellings that don't fold to the database's name.
ALIASES = {
    "jinzo7": "Jinzo #7",
    "redeyesbdragon": "Red-Eyes Black Dragon",
    "airmarmotofnefariousness": "Archfiend Marmot of Nefariousness",
    "magicarmshield": "Magical Arm Shield",
    "bellofdestruction": "Ring of Destruction",
    "kaminarikozou": "Thunder Kid",
    "wickedmirror": "Archfiend Mirror",
    "dryad": "Doriado",
    "oscillohero2": "Wattkid",
}


def fold(name: str) -> str:
    """A name with case, spaces and punctuation gone (EDS writes
    "Winged Dragon,Guardian of the Fortress 1", "M-Warrior 1")."""
    return re.sub(r"[^a-z0-9]", "", name.lower())


def page_text(title: str, cache: Path | None, offline: bool) -> str:
    file = cache / (title.replace(" ", "_") + ".wiki") if cache else None
    if file and file.is_file():
        return file.read_text(encoding="utf-8")
    if offline:
        raise SystemExit(f"{title!r} is not in the cache ({file})")
    import yugipedia

    text = yugipedia.wikitext(title)
    if text is None:
        raise SystemExit(f"Yugipedia has no page {title!r}")
    if file:
        file.parent.mkdir(parents=True, exist_ok=True)
        file.write_text(text, encoding="utf-8")
    return text


def templates(text: str, name: str) -> list[str]:
    """The bodies of every {{name ...}} in `text` (not nested)."""
    return re.findall(r"\{\{" + re.escape(name) + r"\s*\n(.*?)\n\}\}", text, re.S)


def fields(body: str) -> dict[str, str]:
    """A template's `| key = value` fields (values may run over lines)."""
    out, key = {}, None
    for line in body.splitlines():
        m = re.match(r"^\|\s*([\w ]+?)\s*=\s*(.*)$", line)
        if m:
            key = m.group(1).strip()
            out[key] = m.group(2).strip()
        elif key:
            out[key] += "\n" + line
    return out


def card_lines(value: str) -> list[tuple[str, int]]:
    """(name, copies) from a list of "Name (EDS)" or "Name (EDS); 2" lines."""
    out = []
    for line in value.splitlines():
        line = line.strip()
        if not line:
            continue
        name, _, count = line.partition(";")
        name = re.sub(r"\s*\(EDS\)\s*$", "", name.strip())
        out.append((name, int(count.strip()) if count.strip() else 1))
    return out


class Cards:
    def __init__(self, db: Path):
        con = sqlite3.connect(db)
        self.by_fold = {}
        for cid, name, unimpl, kind, subtypes in con.execute(
            "SELECT id, name, unimplemented, kind, subtypes FROM cards"
        ):
            self.by_fold.setdefault(fold(name), (cid, name, bool(unimpl), "fusion" in (subtypes or "").lower()))
        self.missing: dict[str, set[str]] = {}
        self.unimplemented: dict[str, set[str]] = {}

    def find(self, name: str, where: str):
        hit = self.by_fold.get(fold(ALIASES.get(fold(name), name)))
        if hit is None:
            self.missing.setdefault(name, set()).add(where)
            return None
        if hit[2]:
            self.unimplemented.setdefault(hit[1], set()).add(where)
        return hit

    def entries(self, cards: list[tuple[str, int]], where: str):
        """(main, extra, pending) DeckEntry lists."""
        main, extra, pending = [], [], []
        for name, count in cards:
            hit = self.find(name, where)
            if hit is None:
                pending.append({"id": 0, "count": count, "name": name})
                continue
            entry = {"id": hit[0], "count": count, "name": hit[1]}
            (extra if hit[3] else main).append(entry)
        return main, extra, pending


def starters(text: str, cards: Cards) -> dict:
    pools = []
    for body in templates(text, "Initial Deck pool"):
        f = fields(body)
        name = f["name"]
        main, extra, pending = cards.entries(card_lines(f["cards"]), f"Initial Deck, {name}")
        size = sum(e["count"] for e in main + extra + pending)
        picks = {}
        for colour, _, key in COLOURS:
            picks[colour] = int(f.get(key) or f["choices"])
        pools.append({
            "name": name,
            # Every card of the pool is taken (Pools 1 and 5).
            "fixed": all(n == size for n in picks.values()),
            "picks": picks,
            "cards": main + extra,
            "pending": pending,
        })
    decks = [{"id": c, "name": n} for c, n, _ in COLOURS]
    for d in decks:
        d["size"] = sum(p["picks"][d["id"]] for p in pools)
    return {
        "source": f"https://yugipedia.com/wiki/{STARTER_PAGE.replace(' ', '_')}",
        "decks": decks,
        "pools": pools,
    }


def opponent(oid: str, title: str, portrait: str, text: str, cards: Cards) -> dict:
    body = templates(text, "Video game Deck list")
    if not body:
        raise SystemExit(f"{title}: no Deck list")
    f = fields(body[0])
    listed = card_lines(f.get("main_deck") or f.get("cards") or "")
    listed += card_lines(f.get("fusion_deck") or f.get("extra_deck") or "")
    name = re.search(r"\|\s*en_name\s*=\s*(.+)", text).group(1).strip()
    main, extra, pending = cards.entries(listed, name)
    intro = re.search(r"^'''.*$", text, re.M)
    blurb = re.sub(r"\[\[(?:[^|\]]*\|)?([^\]]*)\]\]", r"\1", intro.group(0)) if intro else ""
    blurb = blurb.replace("'''", "").replace("''", "")
    stage = re.search(r"Stage (\d+)", text)
    return {
        "id": oid,
        "name": name,
        "portrait": portrait,
        "stage": int(stage.group(1)) if stage else 1,
        "about": blurb.strip(),
        "source": f"https://yugipedia.com/wiki/{title.replace(' ', '_')}",
        "deck": {"tier": 1, "main": main, "extra": extra, "pending": pending},
    }


def dump(data) -> str:
    """JSON with each card entry on one line, as the Rogue opponent files."""
    text = json.dumps(data, indent=2, ensure_ascii=False)
    entry = re.compile(r'\{\n\s+("id": .*?),\n\s+("count": .*?),\n\s+("name": .*?)\n\s+\}')
    return entry.sub(lambda m: "{" + ", ".join(m.groups()) + "}", text) + "\n"


def report(cards: Cards) -> str:
    lines = [
        "# Story Mode: cards missing",
        "",
        "Written by `tools/story/import_eds.py`; re-run it after importing a card.",
        "",
        "## Not in `cards.db`",
        "",
        "Left out of the decks (kept under `pending`): a starter pool or",
        "opponent Deck short of these plays with fewer cards.",
        "",
    ]
    if cards.missing:
        lines += ["| Card | Where |", "|---|---|"]
        lines += [f"| {n} | {', '.join(sorted(w))} |" for n, w in sorted(cards.missing.items())]
    else:
        lines.append("None.")
    lines += [
        "",
        "## In `cards.db` without a YGOScript (Unimplemented)",
        "",
        "In the decks, but they play without their effects.",
        "",
    ]
    if cards.unimplemented:
        lines += ["| Card | Where |", "|---|---|"]
        lines += [f"| {n} | {', '.join(sorted(w))} |" for n, w in sorted(cards.unimplemented.items())]
    else:
        lines.append("None.")
    return "\n".join(lines) + "\n"


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--cache", type=Path, help="folder of <page>.wiki files to read first and write to")
    ap.add_argument("--offline", action="store_true", help="read only the cache")
    args = ap.parse_args()

    cards = Cards(DB)
    (OUT / "opponents").mkdir(parents=True, exist_ok=True)
    data = starters(page_text(STARTER_PAGE, args.cache, args.offline), cards)
    (OUT / "starters.json").write_text(dump(data), encoding="utf-8")
    for old in (OUT / "opponents").glob("*.json"):
        old.unlink()
    for i, (oid, title, portrait) in enumerate(OPPONENTS):
        opp = opponent(oid, title, portrait, page_text(title, args.cache, args.offline), cards)
        file = OUT / "opponents" / f"{i:03}_{oid}.json"
        file.write_text(dump(opp), encoding="utf-8")
        size = sum(e["count"] for e in opp["deck"]["main"])
        print(f"{opp['name']}: {size} in the Main Deck, {len(opp['deck']['pending'])} pending")
    REPORT.parent.mkdir(parents=True, exist_ok=True)
    REPORT.write_text(report(cards), encoding="utf-8")
    print(f"{len(cards.missing)} cards not in cards.db, {len(cards.unimplemented)} unimplemented: {REPORT.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
