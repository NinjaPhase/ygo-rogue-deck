"""Where we are in the OCG and in the TCG, by date: writes docs/cards/SET_PROGRESS.md.

The sets, their dates and their cards are Yugipedia's (its Set chronology
page and each set's card list), saved in tools/cards/set_chronology.json;
which cards are playable is cards.db's `unimplemented`. So after scripting
cards, run it with no options: it makes no requests.

Usage (from the repo root):
    python tools/cards/set_progress.py                       # rewrite the doc
    python tools/cards/set_progress.py --check               # exit 1 if the doc is out of date
    python tools/cards/set_progress.py --fetch               # refresh the JSON first (about 20 requests)
    python tools/cards/set_progress.py --fetch --until 2005-12-31
"""

import argparse
import json
import re
import sqlite3
import sys
from datetime import datetime
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import card_info  # noqa: E402
import set_info  # noqa: E402
import yugipedia  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
DATA = Path(__file__).resolve().parent / "set_chronology.json"
DOC = ROOT / "docs" / "cards" / "SET_PROGRESS.md"
UNTIL = "2003-12-31"
LISTS = {"ocg": ["OCG-JP"], "tcg": ["TCG-NA", "TCG-EN"]}
# How many sets after the working date the doc lists.
NEXT = 12

# Prints that can't be played in a Duel: not a gap.
NOT_PLAYED = {
    "Duelist Kingdom (card)", "Set Sail for The Kingdom", "Glory of the King's Hand", "Duelist ID Card",
    "Masahiro the Dark Clown", "Yasushi the Skull Knight", "Tomohiro the Mountain Warrior",
    "Yu-Gi-Oh! (telephone card)", "Joey (VB3)", "Kaiba (VB3)", "Pegasus (VB3)", "Yugi (VB3)",
}
# Rule, FAQ and tip cards have a section of their own in a set's list.
NOT_CARDS = re.compile(r"\b(rules?|faq|combo|introduction|tip cards?)\b", re.I)
NOT_PLAYED_PRINT = re.compile(r" \((Normal|original)\)$")
# Old names Yugipedia's lists still use for a card cards.db has under its current one.
# Names cards.db has from YGOPRODeck that Yugipedia's lists spell otherwise.
RENAMED = {"Marie the Fallen One": "Darklord Marie", "After Genocide": "After the Struggle",
           "Cemetery Bomb": "Cemetary Bomb", "Big Core": "B.E.S. Big Core"}


# --- Fetching ---------------------------------------------------------------------

def iso(text: str) -> str | None:
    """'4 February 1999' -> 1999-02-04, 'April 2003' -> 2003-04, 'Unknown 2003' -> 2003."""
    text = card_info.plain(text).strip()
    for fmt, out in (("%d %B %Y", "%Y-%m-%d"), ("%B %d, %Y", "%Y-%m-%d"), ("%B %Y", "%Y-%m")):
        try:
            return datetime.strptime(text, fmt).strftime(out)
        except ValueError:
            pass
    m = re.search(r"\b(\d{4})\b", text)
    return m.group(1) if m else None


def order(date: str) -> str:
    """Sort key: a date known only to the month or year comes at its end."""
    return date + "-99" * (2 - date.count("-"))


def chronology(text: str, until: str) -> list[dict]:
    out = []
    for region, start, end in (("ocg", "== ''OCG'' ==", "== ''TCG'' =="), ("tcg", "== ''TCG'' ==", "==Rush Duel==")):
        part = text.split(start, 1)[1].split(end, 1)[0]
        for row in re.split(r"\n\|-[^\n]*", part):
            if "||" not in row:
                continue
            cells = [c.strip() for c in row.strip().lstrip("|").split("||")]
            if "[[" in cells[0]:  # OCG Series 1 has no code column
                cells.insert(0, "")
            if len(cells) < 4 or not (link := re.search(r"\[\[([^\]|]+)", cells[1])):
                print(f"skipped row: {row.strip()[:100]!r}", file=sys.stderr)
                continue
            date = iso(cells[3])
            if date is None:
                print(f"no date: {link.group(1)} ({cells[3]!r})", file=sys.stderr)
                continue
            if order(date) > until:
                continue
            notes = " ".join(cells[4:])
            # [[Card]] ([[UR]]): the links that a rarity follows.
            cards = [m.split("|")[0] for m in re.findall(r"\[\[([^\]]+)\]\]\s*\(\[\[", notes)]
            out.append({"region": region, "code": cells[0], "name": link.group(1).strip(),
                        "type": card_info.plain(cells[2]), "date": date, "cards": cards})
    return out


def fetch(until: str) -> list[dict]:
    sets = chronology(yugipedia.wikitext("Set chronology") or "", until)
    titles = {}
    for s in sets:
        for which in LISTS[s["region"]]:
            for name in dict.fromkeys((s["name"], base(s["name"]))):
                titles.setdefault(f"Set Card Lists:{name} ({which})", []).append(s)
    names = list(titles)
    done = set()
    texts = {}
    for i in range(0, len(names), 50):
        texts.update(yugipedia.pages(names[i:i + 50]))
    for title, owners in titles.items():
        entries = [e for e in set_info.entries_of(texts.get(title, "")) if not NOT_CARDS.search(e["section"])]
        for s in owners:
            if entries and id(s) not in done:
                s["cards"] = list(dict.fromkeys(e["card"] for e in entries))
                done.add(id(s))
    return sorted(sets, key=lambda s: (s["region"], order(s["date"])))


# --- Where we are -----------------------------------------------------------------

def base(name: str) -> str:
    return re.sub(r" \((Japanese|set)\)$", "", name)


def key(name: str) -> str:
    return re.sub(r"[^a-z0-9]", "", name.lower().replace("é", "e"))


def main_set(s: dict) -> bool:
    """A main booster: the ones a working date is read from."""
    t = s["type"].lower()
    return "core booster" in t or (s["region"] == "ocg" and "booster pack" in t)


def load() -> tuple[dict[str, bool], dict[str, dict[str, str]], set[str], set[str]]:
    """Each card's name -> playable, each region's set name -> our code, the
    GX cards (`cards.era`) and the GX sets' codes (`sets.era`)."""
    con = sqlite3.connect(f"file:{card_info.DB}?mode=ro", uri=True)
    era = "era" in {r[1] for r in con.execute("PRAGMA table_info(cards)")}
    rows = con.execute(f"SELECT name, unimplemented, {'era' if era else 'NULL'} FROM cards").fetchall()
    cards = {key(n): not u for n, u, _ in rows}
    gx = {key(n) for n, _, e in rows if e == "gx"}
    codes: dict[str, dict[str, str]] = {"ocg": {}, "tcg": {}}
    gx_sets = set()
    for code, name, region, e in con.execute(f"SELECT code, name, region, {'era' if era else 'NULL'} FROM sets"):
        codes[region][key(name)] = code
        if e == "gx":
            gx_sets.add(code)
    return cards, codes, gx, gx_sets


def rate(sets: list[dict]) -> None:
    """Fill in each set's playable cards, missing ones and our code. GX
    cards are locked, not missing: a GX set's cards that cards.db lacks and
    the cards marked GX are left out (rule `gx-cards-locked`)."""
    cards, codes, gx, gx_sets = load()
    first: dict[str, dict] = {}
    seen: dict[str, set[str]] = {"ocg": set(), "tcg": set()}
    for s in sets:
        s["ours"] = codes[s["region"]].get(key(s["name"])) or codes[s["region"]].get(key(base(s["name"])))
        s["gx"] = s["ours"] in gx_sets
        s["played"], s["missing"], s["locked"] = [], [], []
        for c in s["cards"]:
            if c in NOT_PLAYED or NOT_PLAYED_PRINT.search(c):
                continue
            c = RENAMED.get(c, c)
            plain = re.sub(r" \([^)]*\)$", "", c)
            k = key(c) if key(c) in cards else key(plain)
            if k in gx or (s["gx"] and k not in cards):
                s["locked"].append(plain)
                continue
            s["played"].append(k)
            if s["region"] == "ocg":
                first.setdefault(k, s)
            if not cards.get(k, False):
                s["missing"].append((k, plain))
        s["new"] = [(k, n) for k, n in s["missing"] if k not in seen[s["region"]]]
        seen[s["region"]].update(k for k, _ in s["missing"])
    for s in sets:
        s["first"] = {k: first.get(k) for k, _ in s["missing"]}


def working(sets: list[dict]) -> dict:
    """The latest main booster we have whole, every card playable."""
    return [s for s in sets if main_set(s) and s["ours"] and s["played"] and not s["missing"]][-1]


def count(s: dict) -> str:
    return f"{len(s['played']) - len(s['missing'])}/{len(s['played'])}"


def label(s: dict) -> str:
    # Yugipedia's OCG prefixes clash with our codes (its B1 is Booster R1).
    code = s["ours"] or (s["code"] if s["region"] == "tcg" else None)
    return base(s["name"]) + (f" ({code})" if code else "") + (" [GX]" if s.get("gx") else "")


def missing_by_set(s: dict, at: dict, until: str) -> str:
    """A TCG set's missing cards by the OCG set they come from: how many
    are behind our OCG working date, and which sets the rest wait for."""
    behind, later, unknown = [], {}, []
    for k, name in s["missing"]:
        o = s["first"][k]
        if o is None:
            unknown.append(name)
        elif order(o["date"]) <= order(at["date"]):
            behind.append(name)
        else:
            later.setdefault(label(o), []).append(name)
    parts = []
    if behind:
        parts.append(f"{len(behind)} from OCG sets we've passed")
    parts += [f"{len(v)} from {n}" for n, v in sorted(later.items(), key=lambda x: -len(x[1]))[:3]]
    rest = sum(len(v) for v in sorted(later.values(), key=len, reverse=True)[3:])
    if rest:
        parts.append(f"{rest} from other later OCG sets")
    if unknown:
        parts.append(f"{len(unknown)} with no OCG print by {until[:4]}")
    return ", ".join(parts) or "none"


def render(data: dict) -> str:
    sets = data["sets"]
    rate(sets)
    by = {r: [s for s in sets if s["region"] == r] for r in ("ocg", "tcg")}
    at = {r: working(by[r]) for r in by}
    out = ["# Set progress", "",
           "Where we are in each game, by release date. Cards are implemented by the OCG set they",
           "were first printed in, so the OCG date leads and TCG sets fill in behind it.", "",
           "*Generated by `python tools/cards/set_progress.py`: don't edit it by hand. Run it after*",
           "*scripting cards or importing a set.*", "",
           "| | Working date | Latest main set done | First gap | Cards missing up to the working date | Next main set |",
           "|---|---|---|---|---|---|"]
    behind = {}
    for r in by:
        w = at[r]
        behind[r] = [s for s in by[r] if order(s["date"]) <= order(w["date"])]
        gaps = [s for s in behind[r] if s["missing"]]
        n = len({k for s in gaps for k, _ in s["missing"]})
        nxt = next((s for s in by[r] if main_set(s) and order(s["date"]) > order(w["date"]) and s["missing"]), None)
        gap = f"{gaps[0]['date']}, {label(gaps[0])}" if gaps else "none"
        after = f"{label(nxt)}, {nxt['date']} ({count(nxt)} playable)" if nxt else "-"
        out.append(f"| **{r.upper()}** | **{w['date']}** | {label(w)} | {gap} | {n} | {after} |")
    out += ["",
            "- **Working date**: the release date of the latest main booster that is in `cards.db` with every",
            "  card playable. Smaller sets and promos before it can still have gaps.",
            "- **First gap**: the earliest set with a card that needs a script. Everything released before it is playable.",
            "- A Normal Monster is playable without a script. Prints that can't be used in a Duel (the original",
            "  Egyptian God Cards, tournament prize versions, novelty cards) aren't counted.",
            "- **[GX]**: a Yu-Gi-Oh! GX era set (`sets.era`). The game is Duel Monsters only for now: its GX",
            "  cards are locked, never handed out, and not counted here (rule `gx-cards-locked`)."]
    locked = [f"{label(s)}: {', '.join(s['locked'])}" for s in sets if s["locked"]]
    if locked:
        out += ["", f"Locked GX cards: {'; '.join(locked)}."]
    for r in by:
        w = at[r]
        out += ["", f"## {r.upper()}", "", f"### Missing up to {w['date']}", ""]
        gaps = [s for s in behind[r] if s["missing"]]
        if not gaps:
            out.append("Nothing.")
        elif r == "ocg":
            out += ["Each card is listed once, under the first set it was printed in.", "",
                    "| Released | Set | Playable | Cards needing a script |", "|---|---|---|---|"]
            out += [f"| {s['date']} | {label(s)} | {count(s)} | {', '.join(n for _, n in s['new'])} |" for s in gaps if s["new"]]
            again = [f"{label(s)} {count(s)}" for s in gaps if not s["new"]]
            if again:
                out += ["", f"Also short, of cards already listed: {'; '.join(again)}."]
        else:
            out += ["| Released | Set | Playable | Cards needing a script (first OCG set) |", "|---|---|---|---|"]
            for s in gaps:
                names = [f"{n} ({label(s['first'][k])}, {s['first'][k]['date']})" if s["first"][k] else f"{n} (no OCG print by {data['until'][:4]})"
                         for k, n in s["missing"]]
                out.append(f"| {s['date']} | {label(s)} | {count(s)} | {'; '.join(names)} |")
        whole = [f"{label(s)}, {s['date']}" for s in behind[r] if not s["ours"] and s["played"] and not s["missing"]
                 and ("booster" in s["type"].lower() or "deck" in s["type"].lower())]
        if whole:
            out += ["", f"Boosters and decks with every card playable, but not in `cards.db` as sets: {'; '.join(whole)}."]
        unlisted = [f"{label(s)}, {s['date']}" for s in behind[r] if not s["cards"]]
        if unlisted:
            out += ["", f"No card list on Yugipedia, so not checked: {'; '.join(unlisted)}."]
        later = [s for s in by[r] if order(s["date"]) > order(w["date"]) and s["missing"]][:NEXT]
        out += ["", f"### Next after {w['date']}", ""]
        if r == "ocg":
            out += ["| Released | Set | Playable | New cards needing a script |", "|---|---|---|---|"]
            out += [f"| {s['date']} | {label(s)} | {count(s)} | {len(s['new'])} |" for s in later]
        else:
            out += ["| Released | Set | Playable | What it waits for |", "|---|---|---|---|"]
            out += [f"| {s['date']} | {label(s)} | {count(s)} | {missing_by_set(s, at['ocg'], data['until'])} |" for s in later]
    out += ["", "## Sources", "",
            f"Sets, dates and card lists up to {data['until']}: Yugipedia's",
            "[Set chronology](https://yugipedia.com/wiki/Set_chronology) and set lists, saved in",
            f"`tools/cards/set_chronology.json` (fetched {data['fetched']}; `--fetch` refreshes it, `--until` goes further).",
            "[Yu-Gi-Oh! Card Guide](https://www.yugiohcardguide.com/yugioh-sets-by-date.html) is a second list of TCG",
            "dates; it is not read by the script.", ""]
    return "\n".join(out)


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--fetch", action="store_true", help="refresh set_chronology.json from Yugipedia first")
    ap.add_argument("--until", help=f"with --fetch, the last release date to fetch (default: the saved one, else {UNTIL})")
    ap.add_argument("--check", action="store_true", help="write nothing; exit 1 if the doc is out of date")
    args = ap.parse_args()
    data = json.loads(DATA.read_text(encoding="utf-8")) if DATA.exists() else None
    if args.fetch:
        until = args.until or (data or {}).get("until") or UNTIL
        data = {"fetched": datetime.now().strftime("%Y-%m-%d"), "until": until, "sets": fetch(until)}
        rows = ",\n".join("  " + json.dumps(s, ensure_ascii=False) for s in data["sets"])
        DATA.write_text(f'{{"fetched": "{data["fetched"]}", "until": "{until}", "sets": [\n{rows}\n]}}\n', encoding="utf-8", newline="\n")
    if data is None:
        raise SystemExit(f"no {DATA.name}: run with --fetch")
    text = render(data)
    if args.check:
        if not DOC.exists() or DOC.read_text(encoding="utf-8") != text:
            raise SystemExit(f"{DOC.relative_to(ROOT)} is out of date: run python tools/cards/set_progress.py")
        return
    DOC.write_text(text, encoding="utf-8", newline="\n")
    print(f"{DOC.relative_to(ROOT)} written: {len(data['sets'])} sets")


if __name__ == "__main__":
    main()
