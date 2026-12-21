"""Everything Yugipedia says about a set, for implementing it whole: the set
(type, size, release dates, prefixes, the card lists it has), its card list
for one region (number, card, rarities, new or reprint), and every card's
own information as tools/cards/card_info.py gives it (text and stats, TCG
and OCG prints, rulings, tips), all fetched together.

It reads, never writes: cards.db doesn't need to have the set. Each card
says where we are with it: not in cards.db, needs a script, needs none, or
scripted (and in which file), and where cards.db's stats differ from
Yugipedia's. A summary at the top lists what is left to do.

Usage (from the repo root):
    python tools/cards/set_info.py "Booster 7"
    python tools/cards/set_info.py B7 --out B7.md           # our code
    python tools/cards/set_info.py "Metal Raiders" --game tcg --list-only
    python tools/cards/set_info.py "Metal Raiders" --list TCG-NA --only basic rulings --json --out mrd.json

Lists: OCG sets default to OCG-JP; --game tcg takes TCG-EN, else TCG-NA,
else the first TCG list; --list names one (OCG-JP, TCG-EU...). A set cards.db
has is read as its region's. Requests go through tools/cards/yugipedia.py
(one every 1.5 s): about 1 for the set, 1 for every 16 cards, and with
--dates 1 more for every 50 sets the cards were printed in.
"""

import argparse
import json
import re
import sqlite3
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import card_info  # noqa: E402
import yugipedia  # noqa: E402

DB = card_info.DB

# Set list rarity abbreviations.
RARITIES = {
    "C": "Common", "R": "Rare", "SR": "Super Rare", "UR": "Ultra Rare", "ScR": "Secret Rare",
    "UtR": "Ultimate Rare", "SP": "Short Print", "SSP": "Super Short Print", "GR": "Ghost Rare",
    "PScR": "Prismatic Secret Rare", "StR": "Starlight Rare", "CR": "Collector's Rare",
    "QCScR": "Quarter Century Secret Rare", "PGR": "Premium Gold Rare", "GUR": "Gold Rare",
    "GScR": "Gold Secret Rare", "PlR": "Platinum Rare", "HGR": "Holographic Rare",
    "NR": "Normal Rare", "NPR": "Normal Parallel Rare", "PR": "Parallel Rare",
    "SPR": "Super Parallel Rare", "UPR": "Ultra Parallel Rare", "MLR": "Millennium Rare",
    "MSR": "Millennium Super Rare", "MUR": "Millennium Ultra Rare", "MScR": "Millennium Secret Rare",
    "EScR": "Extra Secret Rare", "20ScR": "20th Secret Rare", "SE": "Secret Rare", "UL": "Ultimate Rare",
}
NUMBER = re.compile(r"^[A-Z0-9]+-[A-Z]*\d+[a-z]?$")
SET_FIELDS = [("type", "Type"), ("series", "Series"), ("size", "Size"), ("cover_card", "Cover card")]


def rarity(r: str) -> str:
    return RARITIES.get(r.strip(), r.strip())


# --- The set --------------------------------------------------------------------

def resolve(arg: str) -> tuple[str, str | None, str | None]:
    """(Yugipedia set name, our code, our region) for a set name or our code."""
    con = sqlite3.connect(DB)
    row = con.execute("SELECT name, code, region FROM sets WHERE code = ? COLLATE NOCASE OR name = ?", (arg, arg)).fetchone()
    return (row[0], row[1], row[2]) if row else (arg, None, None)


def set_page(name: str) -> tuple[str, dict[str, str]]:
    """The set's page title and its {{Infobox set}} fields; suggestions if none."""
    page = yugipedia.pages([name]).get(name)
    if page is None or "{{Infobox set" not in page:
        hits = yugipedia.api(action="query", list="search", srsearch=name, srlimit=8)["query"]["search"]
        names = "\n  ".join(h["title"] for h in hits)
        raise SystemExit(f"Yugipedia has no set page {name!r}. Close matches:\n  {names}")
    return name, card_info.fields(page.split("{{Infobox set", 1)[1].split("\n}}", 1)[0] + "\n}}")


def lists_of(name: str) -> list[str]:
    """The card lists Yugipedia has for the set: OCG-JP, TCG-EN, TCG-NA..."""
    prefix = f"Set Card Lists:{name} ("
    data = yugipedia.api(action="query", list="prefixsearch", pssearch=prefix, pslimit=100)
    out = []
    for p in data["query"]["prefixsearch"]:
        m = re.fullmatch(re.escape(prefix) + r"([A-Z]+-[A-Z]+)\)", p["title"])
        if m:
            out.append(m.group(1))
    return out


def choose(lists: list[str], want: str | None, game: str | None, region: str | None) -> str:
    if want:
        if want not in lists:
            raise SystemExit(f"no {want} list; there are: {', '.join(lists) or 'none'}")
        return want
    game = game or ("tcg" if region == "tcg" else "ocg" if region == "ocg" or "OCG-JP" in lists else "tcg")
    order = ["OCG-JP"] if game == "ocg" else ["TCG-EN", "TCG-NA"]
    for l in order + [l for l in lists if l.startswith(game.upper())]:
        if l in lists:
            return l
    raise SystemExit(f"no {game.upper()} list; there are: {', '.join(lists) or 'none'}")


def card_list(name: str, which: str) -> list[dict]:
    """The list's entries, in order: number (or None), card, rarities,
    print (New, Reprint...) and the section they're under."""
    title = f"Set Card Lists:{name} ({which})"
    out = entries_of(yugipedia.pages([title]).get(title) or "")
    if not out:
        raise SystemExit(f"{title}: no cards found")
    return out


def entries_of(text: str) -> list[dict]:
    """card_list's entries from the list page's wikitext, every {{Set list}}
    in it (tools/cards/set_progress.py reads many pages at once)."""
    out = []
    section = ""
    for block in re.split(r"(?=\{\{Set list)", text):
        before, _, body = block.partition("{{Set list")
        if not body:
            heads = re.findall(r"^=+\s*(.*?)\s*=+\s*$", before, re.M)
            section = heads[-1] if heads else section
            continue
        body, _, after = body.partition("\n}}")
        head, _, entries = body.partition("\n")
        opt = dict(re.findall(r"\|\s*(\w+)\s*=\s*([^|]*)", head))
        numbered = "noabbr" not in opt.get("options", "")
        default_r = [rarity(r) for r in opt.get("rarities", "").split(",") if r.strip()]
        default_p = opt.get("print", "").strip()
        for line in entries.splitlines():
            line = line.split("//", 1)[0].strip()
            if not line or line.startswith(("|", "{", "}")):
                continue
            parts = [p.strip() for p in line.split(";")]
            number = parts.pop(0) if numbered and len(parts) > 1 and (NUMBER.match(parts[0]) or not parts[0]) else None
            card = card_info.plain(parts[0])
            rs = [rarity(r) for r in parts[1].split(",") if r.strip()] if len(parts) > 1 and parts[1] else default_r
            pr = parts[2] if len(parts) > 2 and parts[2] else default_p
            out.append({"number": number or None, "card": card, "rarities": rs or ["Common"],
                        "print": pr or "New", "section": section})
        heads = re.findall(r"^=+\s*(.*?)\s*=+\s*$", after, re.M)
        section = heads[-1] if heads else section
    return out


def info(arg: str, game: str | None, want: str | None, only: set[str], list_only: bool, all_regions: bool, dates: bool) -> dict:
    name, code, region = resolve(arg)
    title, box = set_page(name)
    lists = lists_of(title)
    which = choose(lists, want, game, region)
    entries = card_list(title, which)
    s = {"name": title, "code": code, "list": which, "lists": lists,
         "set": {label: card_info.plain(box[k]) for k, label in SET_FIELDS if box.get(k)}}
    s["set"].update({k.replace("_release_date", "").upper() + " release": card_info.iso(card_info.plain(v)) or card_info.plain(v)
                     for k, v in box.items() if k.endswith("_release_date") and v})
    s["set"].update({k.replace("_prefix", "").upper() + " prefix": v for k, v in box.items() if k.endswith("_prefix") and v})
    names = list(dict.fromkeys(e["card"] for e in entries))
    if list_only:
        cards = {n: {"name": n, "local": card_info.local(n)} for n in names}
    else:
        cards = {c["name"]: c for c in card_info.infos(names, only, all_regions, dates)}
    # Our set's cards and numbers (an early OCG set's numbers are ours:
    # its cards had none printed).
    ours: dict[str, str] = {}
    if code:
        ours = {n.lower(): num for n, num in sqlite3.connect(DB).execute(
            "SELECT c.name, s.number FROM set_cards s JOIN cards c ON c.id = s.card_id WHERE s.set_code = ?", (code,))}
    for e in entries:
        e["in_our_set"] = e["card"].lower() in ours if code else None
        e["our_number"] = ours.get(e["card"].lower())
    s["entries"] = entries
    s["cards"] = [cards[n] for n in names]
    s["summary"] = summary(entries, cards, code)
    return s


def summary(entries: list[dict], cards: dict[str, dict], code: str | None) -> dict:
    by_status: dict[str, list[str]] = {}
    for n, c in cards.items():
        loc = c.get("local")
        key = "not in cards.db" if not loc else loc["status"].split(" in ")[0]
        by_status.setdefault(key, []).append(n)
    out = {"cards": len(entries), "distinct": len(cards), "by status": by_status,
           "reprints": [e["card"] for e in entries if e["print"].lower().startswith("reprint")],
           "differs": {n: c["local"]["differs"] for n, c in cards.items() if c.get("local") and c["local"]["differs"]},
           "no Yugipedia page": [n for n, c in cards.items() if c.get("missing")]}
    if code:
        out["missing from our set"] = [e["card"] for e in entries if not e["in_our_set"]]
    return out


# --- Output -----------------------------------------------------------------------

def show(s: dict) -> None:
    print(f"# {s['name']}" + (f" (ours: {s['code']})" if s["code"] else " (not in cards.db)"))
    for k, v in s["set"].items():
        print(f"{k}: {v}")
    print(f"Card lists: {', '.join(s['lists'])}; this is {s['list']}")
    sm = s["summary"]
    print(f"\n## Summary\n{sm['cards']} entries, {sm['distinct']} cards")
    for status, names in sm["by status"].items():
        print(f"- {status} ({len(names)}): {', '.join(names)}")
    for key in ("missing from our set", "no Yugipedia page"):
        if sm.get(key):
            print(f"- {key} ({len(sm[key])}): {', '.join(sm[key])}")
    if sm["reprints"]:
        print(f"- reprints ({len(sm['reprints'])}): {', '.join(sm['reprints'])}")
    for n, ds in sm["differs"].items():
        print(f"- {n} DIFFERS: {'; '.join(ds)}")
    print("\n## Card list")
    section = None
    for e in s["entries"]:
        if e["section"] != section and e["section"]:
            print(f"\n### {e['section']}")
        section = e["section"]
        loc = next((c["local"] for c in s["cards"] if c["name"] == e["card"]), None)
        state = loc["status"] if loc else "not in cards.db"
        mark = "" if e["in_our_set"] in (None, True) else "  (not in our set)"
        print(f"- {e['number'] or e['our_number'] or '-'}  {e['card']}; {', '.join(e['rarities'])}; {e['print']}; {state}{mark}")
    if any(len(c) > 2 for c in s["cards"]):
        print("\n## Cards\n")
        for c in s["cards"]:
            card_info.show(c)


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("set", help="a Yugipedia set name, or our set code (B7, MRD...)")
    ap.add_argument("--game", choices=("ocg", "tcg"), help="which game's card list")
    ap.add_argument("--list", dest="which", help="the card list by region: OCG-JP, TCG-EN, TCG-NA...")
    ap.add_argument("--list-only", action="store_true", help="the set and its list, not each card's information")
    ap.add_argument("--only", nargs="+", choices=card_info.SECTIONS, default=list(card_info.SECTIONS),
                    help="each card's sections to fetch")
    ap.add_argument("--all-regions", action="store_true", help="OCG prints in Asian-English, Korean, Simplified Chinese too")
    ap.add_argument("--dates", action="store_true", help="every print's release date, prints in date order")
    ap.add_argument("--json", action="store_true", help="JSON instead of text")
    ap.add_argument("--out", type=Path, help="write to this file instead of the screen")
    args = ap.parse_args()
    s = info(args.set, args.game, args.which, set(args.only), args.list_only, args.all_regions, args.dates)
    if args.out:
        sys.stdout = open(args.out, "w", encoding="utf-8")
    elif hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(encoding="utf-8")
    if args.json:
        print(json.dumps(s, ensure_ascii=False, indent=2))
    else:
        show(s)
    if args.out:
        sys.stdout.close()
        sys.stdout = sys.__stdout__
        print(f"{args.out}: {s['name']}, {s['summary']['cards']} entries")


if __name__ == "__main__":
    main()
