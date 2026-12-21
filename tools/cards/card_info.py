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

SCRIPTS = ROOT / "core" / "scripts"
_scripts: dict[str, str] | None = None


def card_ident(name: str) -> str:
    """A card's name as scripts write it (core/src/script/mod.rs's card_ident)."""
    out = ""
    for ch in name:
        if ch in "'\"":
            continue
        if ch.isascii() and ch.isalnum():
            out += ch.lower()
        elif not out.endswith("_"):
            out += "_"
    return out.strip("_")


def script_file(name: str) -> str | None:
    """The .ygo file under core/scripts/ that scripts the card, if any."""
    global _scripts
    if _scripts is None:
        _scripts = {}
        for f in sorted(SCRIPTS.rglob("*.ygo")):
            for m in re.finditer(r"^card\s+(\w+)", f.read_text(encoding="utf-8"), re.M):
                _scripts.setdefault(m.group(1), f.relative_to(ROOT).as_posix())
    return _scripts.get(card_ident(name))


def our_sets() -> dict[str, str]:
    """Every set cards.db has: name -> our code."""
    return {n: c for c, n in sqlite3.connect(DB).execute("SELECT code, name FROM sets")}


# cards.db's names for Types Yugipedia spells out.
RACES = {"winged": "Winged Beast"}


def _norm(v) -> str:
    return re.sub(r"[^a-z0-9?]", "", str(RACES.get(v, v)).lower())


def local(name: str, table: dict[str, str] | None = None) -> dict | None:
    """cards.db's card by `name` (None: not there): id, set_code, our sets
    it is in, its script file and status, and where its stats differ from
    Yugipedia's card table (`table`)."""
    con = sqlite3.connect(DB)
    row = con.execute("SELECT id, set_code, unimplemented, kind, attribute, race, level, atk, def FROM cards"
                      " WHERE name = ? COLLATE NOCASE ORDER BY id", (name,)).fetchone()
    if not row:
        return None
    cid, set_code, unimplemented, kind, attribute, race, level, atk, def_ = row
    in_sets = [c for (c,) in con.execute("SELECT DISTINCT set_code FROM set_cards WHERE card_id = ?", (cid,))]
    file = script_file(name)
    status = f"scripted in {file}" if file else "needs a script" if unimplemented else "needs no script"
    card = {"id": cid, "set_code": set_code, "sets": in_sets, "script": file, "status": status, "differs": []}
    if table:
        theirs_kind = "monster" if table.get("attribute") else plain(table.get("card_type", "")).lower()
        types = plain(table.get("types", "")).split("/")
        pairs = [("kind", kind, theirs_kind)]
        if kind == "monster":
            pairs += [("attribute", attribute, plain(table.get("attribute", ""))),
                      ("race", race, types[0].strip() if types else ""),
                      ("level", level, plain(table.get("level") or table.get("rank") or "")),
                      ("atk", atk, plain(table.get("atk", ""))), ("def", def_, plain(table.get("def", "")))]
        for field, ours, theirs in pairs:
            # `?` ATK is stored as -1.
            if theirs and _norm(ours) != _norm(theirs) and not (theirs == "?" and ours in (-1, None)):
                card["differs"].append(f"{field}: cards.db {ours!r}, Yugipedia {theirs!r}")
    return card


def name_of(arg: str) -> str:
    """A card name, from a name or a cards.db id (its password)."""
    if not arg.isdigit():
        return arg
    row = sqlite3.connect(DB).execute("SELECT name FROM cards WHERE id = ?", (int(arg),)).fetchone()
    if not row:
        raise SystemExit(f"cards.db has no card {arg}")
    return row[0]


# --- Cards --------------------------------------------------------------------

# Titles per API request (MediaWiki's limit): 16 cards' three pages each.
BATCH = 48


def title_of(name: str) -> str:
    """A card's page title: MediaWiki titles have no `#` ("Jinzo #7" is
    "Jinzo 7")."""
    return re.sub(r" +", " ", name.replace("#", "")).strip()


def _batched(titles: list[str]) -> dict[str, str]:
    pages: dict[str, str] = {}
    for i in range(0, len(titles), BATCH):
        pages.update(yugipedia.pages(titles[i:i + BATCH]))
    return pages


def _is_card(page: str | None) -> bool:
    return "{{CardTable2" in (page or "")


def fetch(names: list[str]) -> dict[str, tuple[str | None, str | None, str | None]]:
    """name -> (card page, rulings page, tips page) wikitext, in as few
    requests as fit. A name whose page isn't a card's is tried as
    "<name> (card)", then by a search for the same name in another case
    ("Tribute to The Doomed")."""
    title = {n: title_of(n) for n in names}
    pages = _batched([t for n in names for t in (title[n], f"Card Rulings:{title[n]}", f"Card Tips:{title[n]}")])
    missing = [n for n in names if not _is_card(pages.get(title[n]))]
    alt = _batched([f"{title[n]} (card)" for n in missing])
    found = {n: f"{title[n]} (card)" for n in missing if _is_card(alt.get(f"{title[n]} (card)"))}
    for n in missing:
        if n in found:
            continue
        hits = yugipedia.api(action="query", list="search", srsearch=title[n], srlimit=10)["query"]["search"]
        for h in hits:
            if h["title"].lower() in (title[n].lower(), f"{title[n]} (card)".lower()):
                found[n] = h["title"]
                break
    # The cards found under another title: their pages again, with their
    # rulings and tips.
    again = _batched([t for n in found for t in (found[n], f"Card Rulings:{found[n]}", f"Card Tips:{found[n]}")])
    pages.update(again)
    title.update(found)
    return {n: (pages.get(title[n]) if _is_card(pages.get(title[n])) else None,
                pages.get(f"Card Rulings:{title[n]}"), pages.get(f"Card Tips:{title[n]}")) for n in names}


def infos(args: list[str], only: set[str], all_regions: bool = False, dates: bool = False) -> list[dict]:
    """Every card's information (see the module's doc), fetched together.
    A card Yugipedia has no page for comes back with `"missing": true`."""
    names = [name_of(a) for a in args]
    got = fetch(names)
    sets = our_sets()
    games = {"tcg": TCG_LISTS, "ocg": OCG_LISTS + (OCG_OTHER if all_regions else [])}
    wanted = [g for g in ("tcg", "ocg") if g in only]
    out = []
    for name in names:
        page, rulings, tips = got[name]
        if page is None:
            out.append({"name": name, "missing": True, "local": local(name)})
            continue
        table = fields(page)
        c: dict = {"name": name, "local": local(name, table)}
        if "basic" in only:
            basic = {label: plain(table[k]) for k, label in BASIC_FIELDS if table.get(k)}
            basic["Text"] = plain(table.get("text") or table.get("lore") or "")
            if table.get("pendulum_effect"):
                basic["Pendulum Effect"] = plain(table["pendulum_effect"])
            for status, label in (("tcg_status", "TCG status"), ("ocg_status", "OCG status")):
                if table.get(status):
                    basic[label] = plain(table[status])
            c["basic"] = basic
        for g in wanted:
            c[g] = prints(table, games[g])
            for p in c[g]:
                p["ours"] = sets.get(p["set"])
        if "rulings" in only:
            c["rulings"] = sections(rulings) if rulings else []
        if "tips" in only:
            c["tips"] = sections(tips) if tips else []
        out.append(c)
    if dates and wanted:
        known = release_dates(sorted({p["set"] for c in out for g in wanted for p in c.get(g, [])}))
        for c in out:
            for g in wanted:
                for p in c.get(g, []):
                    p["released"] = known.get(p["set"], {}).get(g)
                if g in c:
                    c[g].sort(key=lambda p: p["released"] or "9999")
    return out


def show(c: dict) -> None:
    print(f"# {c['name']}")
    loc = c["local"]
    if loc:
        print(f"cards.db: id {loc['id']}, set_code {loc['set_code']}, {loc['status']}; in our sets: {', '.join(loc['sets']) or 'none'}")
        for d in loc["differs"]:
            print(f"  DIFFERS {d}")
    else:
        print("cards.db: not there")
    if c.get("missing"):
        print("Yugipedia: no card page\n")
        return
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
    cards = infos(args.cards, set(args.only), args.all_regions, args.dates)
    if args.json:
        print(json.dumps(cards if len(cards) > 1 else cards[0], ensure_ascii=False, indent=2))
    else:
        for c in cards:
            show(c)


if __name__ == "__main__":
    main()
