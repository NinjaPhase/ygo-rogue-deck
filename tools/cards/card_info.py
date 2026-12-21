"""What Yugipedia says about a card: its text and stats, its TCG and OCG
prints, its rulings and its tips, as plain text (or JSON).

The card page, "Card Rulings:<name>" and "Card Tips:<name>" come in one
request through Yugipedia's API (tools/cards/yugipedia.py: one request every
1.5 s, never the web pages, which refuse automated fetches). `--dates` asks
for every set's release date too (one more request per 50 sets), which
shows each region's first print.

Each print says whether cards.db has the set (our code), so a card's first
OCG set can be matched to a script file under core/scripts/.

Usage (from the repo root):
    python tools/cards/card_info.py "Harpie's Feather Duster"
    python tools/cards/card_info.py 18144506 --dates
    python tools/cards/card_info.py "Gryphon Wing" "Harpie's Feather Duster" --only rulings tips
    python tools/cards/card_info.py "Dark Magician" --only ocg --all-regions --json

Sections (--only): basic, tcg, ocg, rulings, tips. TCG prints are the
English ones (en/na/eu/oc lists); OCG prints are the Japanese ones, and with
--all-regions the Asian-English, Korean and Simplified Chinese ones too.
Rulings keep their sections (TCG Rulings, OCG Rulings, Previously Official
Rulings...) and list the sources they cite.
"""

import argparse
import json
import re
import sqlite3
import sys
from datetime import datetime
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import yugipedia  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
DB = ROOT / "assets" / "data" / "cards" / "cards.db"

SECTIONS = ("basic", "tcg", "ocg", "rulings", "tips")

# Set list fields on a card page, by game: (field, region label).
TCG_LISTS = [("en_sets", "EN"), ("na_sets", "NA"), ("eu_sets", "EU"), ("oc_sets", "OC")]
OCG_LISTS = [("jp_sets", "JP"), ("ja_sets", "JP")]
OCG_OTHER = [("ae_sets", "AE"), ("kr_sets", "KR"), ("sc_sets", "SC")]

# A set page's release date fields, in the order tried, by game.
TCG_DATES = ("na_release_date", "en_release_date", "eu_release_date", "oc_release_date")
OCG_DATES = ("jp_release_date", "ja_release_date", "ae_release_date", "kr_release_date", "sc_release_date")

# The card's own fields worth showing, in order, with their labels.
BASIC_FIELDS = [
    ("card_type", "Card type"), ("property", "Property"), ("attribute", "Attribute"),
    ("types", "Types"), ("level", "Level"), ("rank", "Rank"), ("link_arrows", "Link Arrows"),
    ("pendulum_scale", "Pendulum Scale"), ("atk", "ATK"), ("def", "DEF"), ("password", "Password"),
    ("materials", "Materials"), ("archseries", "Archetype"), ("database_id", "Konami database id"),
]


# --- Wikitext to plain text -------------------------------------------------

def _template(body: str) -> str:
    """What an innermost {{...}} reads as in prose."""
    parts = [p.strip() for p in body.split("|")]
    name = parts[0].lower()
    args = [p for p in parts[1:] if "=" not in p]
    if name in ("ruby", "sic", "nowrap", "smallcaps", "lang", "j", "ja", "tt", "c", "card"):
        return args[0] if args else ""
    if name in ("nihongo",):
        return args[0] if args else ""
    if name.startswith("navigation") or name in ("stub", "cardtable2"):
        return ""
    # Anything else with one argument reads as it ({{Some template|text}}).
    return args[-1] if len(args) == 1 else ""


def plain(text: str, sources: list[str] | None = None) -> str:
    """Wikitext as plain text; the URLs its <ref>s cite go in `sources`."""
    def ref(m: re.Match) -> str:
        if sources is not None:
            for url in re.findall(r"\[(https?://\S+)", m.group(0)):
                if url not in sources:
                    sources.append(url)
        return ""
    text = re.sub(r"<ref[^>/]*>.*?</ref>", ref, text, flags=re.S)
    text = re.sub(r"<ref[^>]*/>", "", text)
    text = re.sub(r"<br\s*/?>", " ", text)
    text = re.sub(r"<[^>]+>", "", text)
    # Links first: a `|` in one would split the template around it.
    text = re.sub(r"\[\[(?:File|Image|Category):[^\]]*\]\]", "", text)
    text = re.sub(r"\[\[[^\]|{}]*\|([^\]{}]*)\]\]", r"\1", text)
    text = re.sub(r"\[\[([^\]{}|]*)\]\]", r"\1", text)
    # Templates, innermost first.
    for _ in range(10):
        new = re.sub(r"\{\{([^{}]*)\}\}", lambda m: _template(m.group(1)), text)
        if new == text:
            break
        text = new
    text = re.sub(r"\[\[(?:File|Image|Category):[^\]]*\]\]", "", text)
    text = re.sub(r"\[\[[^\]|]*\|([^\]]*)\]\]", r"\1", text)
    text = re.sub(r"\[\[([^\]]*)\]\]", r"\1", text)
    text = re.sub(r"\[(https?://\S+) ([^\]]*)\]", r"\2", text)
    text = text.replace("'''", "").replace("''", "").replace("&nbsp;", " ")
    return re.sub(r"[ \t]+", " ", text).strip()


# --- Pages --------------------------------------------------------------------

def fields(page: str) -> dict[str, str]:
    """A {{CardTable2}}'s fields: a field runs until the next `| name =` line."""
    out: dict[str, str] = {}
    key = None
    for line in page.splitlines():
        m = re.match(r"^\|\s*([\w/]+)\s*=\s*(.*)$", line)
        if m:
            key = m.group(1)
            out[key] = m.group(2).strip()
        elif line.startswith("}}") and key is not None:
            key = None
        elif key is not None:
            out[key] = (out[key] + "\n" + line).strip()
    return out


def prints(table: dict[str, str], lists: list[tuple[str, str]]) -> list[dict]:
    """The prints in those set lists: number, set, rarities, regions."""
    out: dict[str, dict] = {}
    for field, region in lists:
        for line in table.get(field, "").splitlines():
            parts = [p.strip() for p in line.split(";")]
            if len(parts) < 2 or not parts[1]:
                continue
            number, name = parts[0], plain(parts[1])
            rarities = [r.strip() for r in parts[2].split(",")] if len(parts) > 2 and parts[2] else []
            p = out.setdefault(name, {"set": name, "numbers": [], "rarities": [], "regions": []})
            if number and number not in p["numbers"]:
                p["numbers"].append(number)
            p["rarities"] += [r for r in rarities if r not in p["rarities"]]
            if region not in p["regions"]:
                p["regions"].append(region)
    return list(out.values())


def sections(page: str) -> list[dict]:
    """A rulings or tips page as its sections: heading path and items (each
    item's depth is its number of leading `*`), with the sources cited."""
    lines = []
    for line in page.splitlines():
        # {{Previously Official Rulings |UDE's Rulings = ...}}: its
        # arguments are sections.
        if line.startswith("{{Previously Official Rulings"):
            continue
        m = re.match(r"^\|\s*([^=|]+?)\s*=\s*$", line)
        if m:
            lines.append(f"=== {m.group(1)} ===")
            continue
        if line.strip() == "}}":
            continue
        lines.append(line)
    out: list[dict] = []
    path: list[str] = []
    current = {"section": "", "items": [], "sources": []}
    for line in lines:
        h = re.match(r"^(=+)\s*(.*?)\s*\1\s*$", line)
        if h:
            if h.group(2) == "References":
                break
            depth = len(h.group(1)) - 2
            path = path[:depth] + [h.group(2)]
            if current["items"]:
                out.append(current)
            current = {"section": " > ".join(path), "items": [], "sources": []}
            continue
        b = re.match(r"^([*#:]+)\s*(.*)$", line)
        text = plain(b.group(2) if b else line, current["sources"])
        if not text:
            continue
        current["items"].append({"depth": len(b.group(1)) if b else 0, "text": text})
    if current["items"]:
        out.append(current)
    return out


def release_dates(names: list[str]) -> dict[str, dict[str, str]]:
    """Set name -> {"tcg": date, "ocg": date} from the sets' pages (ISO dates)."""
    tables = yugipedia.card_tables(names)
    out = {}
    for name in names:
        t = tables.get(name, {})
        dates = {}
        for game, keys in (("tcg", TCG_DATES), ("ocg", OCG_DATES)):
            for k in keys:
                d = iso(plain(t.get(k, "")))
                if d:
                    dates[game] = d
                    break
        out[name] = dates
    return out


def iso(date: str) -> str | None:
    for fmt in ("%B %d, %Y", "%B %Y", "%Y"):
        try:
            d = datetime.strptime(date, fmt)
            return d.strftime({"%B %d, %Y": "%Y-%m-%d", "%B %Y": "%Y-%m", "%Y": "%Y"}[fmt])
        except ValueError:
            pass
    return None


# --- Our side -----------------------------------------------------------------

def local(name: str) -> tuple[dict | None, dict[str, str]]:
    """cards.db's card by `name` (or None), and every set it has: name -> code."""
    con = sqlite3.connect(DB)
    row = con.execute("SELECT id, set_code, unimplemented FROM cards WHERE name = ? ORDER BY id", (name,)).fetchone()
    sets = {n: c for c, n in con.execute("SELECT code, name FROM sets")}
    card = None
    if row:
        in_sets = [c for (c,) in con.execute("SELECT DISTINCT set_code FROM set_cards WHERE card_id = ?", (row[0],))]
        card = {"id": row[0], "set_code": row[1], "scripted": not row[2], "sets": in_sets}
    return card, sets


def name_of(arg: str) -> str:
    """A card name, from a name or a cards.db id (its password)."""
    if not arg.isdigit():
        return arg
    row = sqlite3.connect(DB).execute("SELECT name FROM cards WHERE id = ?", (int(arg),)).fetchone()
    if not row:
        raise SystemExit(f"cards.db has no card {arg}")
    return row[0]


# --- One card -----------------------------------------------------------------

def info(arg: str, only: set[str], all_regions: bool, dates: bool) -> dict:
    name = name_of(arg)
    titles = [name, f"Card Rulings:{name}", f"Card Tips:{name}"]
    pages = yugipedia.pages(titles)
    page = pages.get(name)
    if page is None or "{{CardTable2" not in page:
        # A name shared with something else: "<name> (card)".
        alt = f"{name} (card)"
        page = yugipedia.pages([alt]).get(alt)
        if page is None or "{{CardTable2" not in page:
            raise SystemExit(f"Yugipedia has no card page for {name!r}")
    table = fields(page)
    card, our_sets = local(name)
    out: dict = {"name": name, "local": card}
    if "basic" in only:
        basic = {label: plain(table[k]) for k, label in BASIC_FIELDS if table.get(k)}
        text = table.get("text") or table.get("lore") or ""
        basic["Text"] = plain(text)
        if table.get("pendulum_effect"):
            basic["Pendulum Effect"] = plain(table["pendulum_effect"])
        for status, label in (("tcg_status", "TCG status"), ("ocg_status", "OCG status")):
            if table.get(status):
                basic[label] = plain(table[status])
        out["basic"] = basic
    games = {"tcg": TCG_LISTS, "ocg": OCG_LISTS + (OCG_OTHER if all_regions else [])}
    wanted = [g for g in ("tcg", "ocg") if g in only]
    for g in wanted:
        out[g] = prints(table, games[g])
        for p in out[g]:
            p["ours"] = our_sets.get(p["set"])
    if dates and wanted:
        names = sorted({p["set"] for g in wanted for p in out[g]})
        known = release_dates(names)
        for g in wanted:
            for p in out[g]:
                p["released"] = known.get(p["set"], {}).get(g)
            out[g].sort(key=lambda p: p["released"] or "9999")
    for kind, title in (("rulings", titles[1]), ("tips", titles[2])):
        if kind in only:
            text = pages.get(title)
            out[kind] = sections(text) if text else []
    return out


def show(c: dict) -> None:
    print(f"# {c['name']}")
    loc = c["local"]
    if loc:
        state = "scripted" if loc["scripted"] else "unimplemented"
        print(f"cards.db: id {loc['id']}, set_code {loc['set_code']}, {state}; in our sets: {', '.join(loc['sets']) or 'none'}")
    else:
        print("cards.db: not there")
    if "basic" in c:
        print("\n## Card")
        for k, v in c["basic"].items():
            print(f"{k}: {v}")
    for g, title in (("tcg", "TCG sets"), ("ocg", "OCG sets")):
        if g not in c:
            continue
        print(f"\n## {title} ({len(c[g])})")
        if not c[g]:
            print("(none)")
        for p in c[g]:
            date = f"{p['released']}  " if p.get("released") else ("????-??-??  " if "released" in p else "")
            nums = ", ".join(p["numbers"]) or "(no number)"
            ours = f"  [ours: {p['ours']}]" if p["ours"] else ""
            regions = f" ({'/'.join(p['regions'])})"
            print(f"- {date}{p['set']}{regions}: {nums}; {', '.join(p['rarities'])}{ours}")
    for kind, title in (("rulings", "Rulings"), ("tips", "Tips")):
        if kind not in c:
            continue
        print(f"\n## {title}")
        if not c[kind]:
            print("(no page)")
        for s in c[kind]:
            if s["section"]:
                print(f"\n### {s['section']}")
            for it in s["items"]:
                print(f"{'  ' * max(it['depth'] - 1, 0)}{'- ' if it['depth'] else ''}{it['text']}")
            for url in s["sources"]:
                print(f"  source: {url}")
    print()


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("cards", nargs="+", help="card names or cards.db ids")
    ap.add_argument("--only", nargs="+", choices=SECTIONS, default=list(SECTIONS), help="the sections to show")
    ap.add_argument("--all-regions", action="store_true", help="OCG prints in Asian-English, Korean and Simplified Chinese too")
    ap.add_argument("--dates", action="store_true", help="each set's release date, sets in date order")
    ap.add_argument("--json", action="store_true", help="JSON instead of text")
    args = ap.parse_args()
    if hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(encoding="utf-8")
    cards = [info(a, set(args.only), args.all_regions, args.dates) for a in args.cards]
    if args.json:
        print(json.dumps(cards if len(cards) > 1 else cards[0], ensure_ascii=False, indent=2))
    else:
        for c in cards:
            show(c)


if __name__ == "__main__":
    main()
