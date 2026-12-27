"""Import ygo-rogue-duelist's (CC0) Rogue opponents: one file per duelist in
assets/data/rogue/opponents/, holding a fixed deck for each tier they duel
in, with their portraits in assets/img/duelists/. See docs/rogue/OPPONENTS.md.

Their roster (content.py at the pinned commit):
  data/fixed-opponents.json           the 22 character duelists, a YDK per Tier 1-3
  data/tier-exclusive-opponents.json  NPCs met in some tiers only (`tier_decks`)
  data/tier4-decks.json               the decks of their later loops (Tier 4)
  data/tutorial-opponents.json        who can be met in duel 1 (Tier 0), and
  data/tutorial-decks.json            with which tutorial deck
  data/boss-deck-names.json           deck names, per duelist and tier
  data/stall-opponents.json           decks that win by stalling (drawn less)
Deck files are data/decks/<name>.ydk (data/decks/index.json renames some).

A card not in cards.db (by id, by their alias, or by name) is listed in its
deck's `pending`, never played, until it is imported; then run --refresh.
docs/rogue/OPPONENT_CARDS_MISSING.md lists every pending card.

Usage (from the repo root):
    python tools/rogue/import_opponents.py [--src CLONE] [--commit SHA] [--where]
    python tools/rogue/import_opponents.py --refresh
    python tools/rogue/import_opponents.py --partial-sets

--src reads a local clone (checked out at the commit) instead of downloading
the commit's tarball. --where looks up where each pending card was first
printed (YGOPRODeck); lookups already in the opponent files are kept.
--partial-sets writes tools/cards/partial_sets.json: each product a pending
card was first printed in, with only those cards, for
tools/cards/import_promos.py --list (sets stored with complete = 0 when they
hold only part of the product).
"""

import argparse
import io
import json
import re
import sqlite3
import sys
import tarfile
import tempfile
import time
import urllib.parse
from collections import defaultdict
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from import_character_pack import COMMIT, REPO, first_prints, get  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
DB = ROOT / "assets/data/cards/cards.db"
OUT = ROOT / "assets/data/rogue/opponents"
CHARS = ROOT / "assets/data/rogue/characters"
PORTRAITS = ROOT / "assets/img/duelists"
DOC = ROOT / "docs/rogue/OPPONENT_CARDS_MISSING.md"
# Each first-print set's card list (YGOPRODeck), for the missing-cards doc.
SET_CACHE = ROOT / "tools/rogue/opponent_sets.json"
NO_PRINT = "No TCG print on YGOPRODeck (OCG or video-game cards)"
PARTIAL = ROOT / "tools/cards/partial_sets.json"


def slug(name: str) -> str:
    return re.sub(r"[^a-z0-9]+", "_", name.lower().replace("'", "")).strip("_")


def camel(name: str) -> str:
    words = re.sub(r"[^A-Za-z0-9 ]+", " ", name.replace("'", "")).split()
    return "".join(w[0].upper() + w[1:] for w in words)


class Source:
    """Their repo at one commit: a local clone, or the commit's tarball."""

    def __init__(self, src: str | None, commit: str):
        if src:
            self.root = Path(src)
        else:
            self.tmp = tempfile.TemporaryDirectory()
            print(f"downloading {REPO}@{commit[:7]}...")
            data = get(f"https://codeload.github.com/{REPO}/tar.gz/{commit}")
            with tarfile.open(fileobj=io.BytesIO(data)) as tar:
                want = [m for m in tar.getmembers() if "/data/" in m.name or "/assets/opponents/" in m.name]
                tar.extractall(self.tmp.name, members=want, filter="data")
            self.root = next(Path(self.tmp.name).iterdir())

    def json(self, path: str):
        return json.loads((self.root / path).read_text(encoding="utf-8-sig"))


def read_ydk(src: Source, name: str) -> dict:
    """A deck file as deck_files.read reads it: main, extra and side ids."""
    index = src.json("data/decks/index.json")
    path = src.root / "data/decks" / (index.get(name, name) + ".ydk")
    out = {"main": [], "extra": [], "side": []}
    section = "main"
    for line in path.read_text(encoding="utf-8-sig").splitlines():
        line = line.strip()
        if line == "#main":
            section = "main"
        elif line == "#extra":
            section = "extra"
        elif line == "!side":
            section = "side"
        elif line and not line.startswith(("#", "!")):
            out[section].append(int(line))
    return out


class Cards:
    """Their card ids matched to ours."""

    def __init__(self, src: Source):
        con = sqlite3.connect(DB)
        self.have = {i: n for i, n in con.execute("SELECT id, name FROM cards")}
        self.fusions = {i for i, t in con.execute("SELECT id, subtypes FROM cards") if "fusion" in json.loads(t)}
        con.close()
        self.by_name = {}
        for i, n in sorted(self.have.items()):
            self.by_name.setdefault(n.lower(), i)
        self.names = {}
        for path in ("data/era-cards.json", "data/custom-cards.json"):
            rows = src.json(path)
            for c in rows if isinstance(rows, list) else rows.get("cards", []):
                self.names.setdefault(c["id"], c["name"])
        self.aliases = {int(k): v for k, v in src.json("data/card-aliases.json").items()}

    def name(self, cid: int) -> str:
        return self.have.get(cid) or self.names.get(cid) or str(cid)

    def ours(self, cid: int) -> int | None:
        """Our id for their card (None: not in cards.db)."""
        for c in (cid, self.aliases.get(cid)):
            if c in self.have:
                return c
        for theirs, canon in self.aliases.items():
            if canon == cid and theirs in self.have:
                return theirs
        return self.by_name.get(self.name(cid).lower())


def entries(cards: Cards, ids: list[int], pending: list) -> list:
    """Card counts in first-seen order; cards we lack go to `pending`."""
    counts: dict[int, int] = {}
    for cid in ids:
        counts[cid] = counts.get(cid, 0) + 1
    out = []
    for cid, n in counts.items():
        ours = cards.ours(cid)
        if ours is None:
            pending.append({"id": cid, "count": n, "name": cards.name(cid)})
        else:
            out.append({"id": ours, "count": n, "name": cards.have[ours]})
    return out


def make_deck(cards: Cards, tier: int, name: str | None, src_note: str | None, ydk: dict) -> dict:
    main_pending: list = []
    extra_pending: list = []
    deck = {"tier": tier}
    if name:
        deck["name"] = name
    if src_note:
        deck["source"] = src_note
    deck["main"] = entries(cards, ydk["main"], main_pending)
    deck["extra"] = entries(cards, ydk["extra"], extra_pending)
    # A Fusion Monster listed in the Main Deck goes to the Extra Deck.
    moved = [e for e in deck["main"] if e["id"] in cards.fusions]
    deck["main"] = [e for e in deck["main"] if e["id"] not in cards.fusions]
    for e in moved:
        same = next((x for x in deck["extra"] if x["id"] == e["id"]), None)
        if same:
            same["count"] += e["count"]
        else:
            deck["extra"].append(e)
    # An Extra Deck card says so, for --refresh to put it back there.
    deck["pending"] = main_pending + [dict(p, extra=True) for p in extra_pending]
    return deck


def local_characters() -> dict[str, dict]:
    out = {}
    for f in sorted(CHARS.glob("*.json")):
        c = json.loads(f.read_text(encoding="utf-8"))
        out[c["name"].lower()] = {"id": c["id"], "portrait": c.get("portrait"), "num": int(f.name.split("_")[0])}
    return out


def existing() -> dict[str, dict]:
    out = {}
    for f in OUT.glob("*.json"):
        try:
            d = json.loads(f.read_text(encoding="utf-8"))
        except json.JSONDecodeError:
            continue
        out[d.get("id") or slug(d.get("name", f.stem))] = d
    return out


def build(args) -> None:
    src = Source(args.src, args.commit)
    cards = Cards(src)
    chars = local_characters()
    old = existing()
    # The hand-placed faces of the opponents this replaces.
    faces = {slug(d["name"]): d["face"] for d in old.values() if d.get("face")}
    known_prints = {p["id"]: p["first_print"] for d in old.values() for deck in d.get("decks", []) for p in deck.get("pending", []) if p.get("first_print")}

    fixed = src.json("data/fixed-opponents.json")["opponents"]
    exclusive = src.json("data/tier-exclusive-opponents.json")["opponents"]
    tier4 = src.json("data/tier4-decks.json")
    tutorial_of = {int(k): v for k, v in src.json("data/tutorial-opponents.json").items()}
    tutorials = src.json("data/tutorial-decks.json")
    deck_names = src.json("data/boss-deck-names.json")["names"]
    stall = src.json("data/stall-opponents.json")["decks"]

    duelists: dict[str, dict] = {}

    def duelist(index: int, name: str, theme: str | None = None, sprite: str | None = None) -> dict:
        local = chars.get(name.lower())
        oid = local["id"] if local else slug(name)
        if oid not in duelists:
            d = {"id": oid, "name": name}
            if local and local["portrait"]:
                d["portrait"] = local["portrait"]
            elif sprite:
                d["portrait"] = camel(name) + Path(sprite).suffix
                d["_sprite"] = sprite
            if oid in faces:
                d["face"] = faces[oid]
            if theme:
                d["theme"] = theme
            d["source"] = {"repo": REPO, "commit": args.commit, "character": index}
            d["decks"] = []
            d["_num"] = local["num"] if local else index
            duelists[oid] = d
        return duelists[oid]

    def deck_name(index: int, tier: int) -> str | None:
        names = deck_names.get(str(index), {})
        return names.get(str(tier)) or names.get("*")

    for key, rows in fixed.items():
        index = int(key)
        for r in rows:
            d = duelist(index, r["name"])
            d["decks"].append(make_deck(cards, r["tier"], deck_name(index, r["tier"]), r.get("source"), read_ydk(src, r["deck"])))
    for r in exclusive:
        if r.get("retired"):
            continue
        index = r["character"]
        d = duelist(index, r["name"], r.get("theme"), r.get("sprite"))
        tiers = r.get("tier_decks") or {str(r["tier"]): r["deck"]}
        for t, name in sorted(tiers.items()):
            if int(t) == 4 or not name:
                continue  # Tier 4 comes from tier4-decks.json
            d["decks"].append(make_deck(cards, int(t), deck_name(index, int(t)), r.get("source"), read_ydk(src, name)))
    by_index = {d["source"]["character"]: d for d in duelists.values()}
    for key, r in tier4.items():
        d = by_index.get(int(key))
        if d is None:
            print(f"tier 4 deck {key} ({r.get('name') or r.get('title')}): no such duelist, skipped", file=sys.stderr)
            continue
        if (src.root / "data/decks" / (src.json("data/decks/index.json").get(r.get("deck"), r.get("deck") or "") + ".ydk")).exists():
            ydk = read_ydk(src, r["deck"])
        else:
            ydk = {"main": r.get("main", []), "extra": r.get("extra", []), "side": []}
        name = deck_name(int(key), 4) or r.get("name") or r.get("title")
        d["decks"].append(make_deck(cards, 4, name, r.get("source"), ydk))
    for index, n in tutorial_of.items():
        d = by_index[index]
        t = tutorials[n]
        ydk = read_ydk(src, f"tutorial-{n + 1}")
        d["decks"].append(make_deck(cards, 0, t.get("name"), t.get("source"), ydk))
    for row in stall:
        d = by_index.get(row["opponent"])
        if d is not None:
            d["stall"] = sorted(set(d.get("stall", [])) | set(row["tiers"]))

    # Portraits of the NPCs.
    PORTRAITS.mkdir(parents=True, exist_ok=True)
    for d in duelists.values():
        sprite = d.pop("_sprite", None)
        if sprite and not (PORTRAITS / d["portrait"]).exists():
            path = src.root / "assets" / sprite
            if path.exists():
                (PORTRAITS / d["portrait"]).write_bytes(path.read_bytes())
            else:
                try:
                    (PORTRAITS / d["portrait"]).write_bytes(get(f"https://raw.githubusercontent.com/{REPO}/{args.commit}/assets/{sprite}"))
                except Exception as e:  # noqa: BLE001 - a missing picture just leaves the portrait out
                    print(f"{d['name']}: no portrait ({e})", file=sys.stderr)
                    d.pop("portrait")

    for d in duelists.values():
        d["decks"].sort(key=lambda x: x["tier"])
    pending_ids = sorted({p["id"] for d in duelists.values() for deck in d["decks"] for p in deck["pending"]})
    prints = {i: known_prints[i] for i in pending_ids if i in known_prints}
    if args.where:
        todo = [i for i in pending_ids if i not in prints]
        if todo:
            print(f"looking up {len(todo)} pending cards on YGOPRODeck...")
            prints.update(first_prints(todo))
            # OCG and video-game cards: YGOPRODeck has no TCG print of them.
            for i in todo:
                prints.setdefault(i, NO_PRINT)
    for d in duelists.values():
        for deck in d["decks"]:
            for p in deck["pending"]:
                if p["id"] in prints:
                    p["first_print"] = prints[p["id"]]

    OUT.mkdir(parents=True, exist_ok=True)
    written = set()
    for d in duelists.values():
        num = d.pop("_num")
        path = OUT / f"{num:03}_{d['id']}.json"
        write(path, d)
        written.add(path.name)
    for f in OUT.glob("*.json"):
        if f.name not in written:
            f.unlink()
            print(f"removed {f.relative_to(ROOT)}")
    doc(list(duelists.values()))
    total = sum(len(d["decks"]) for d in duelists.values())
    print(f"{len(duelists)} duelists, {total} decks, {len(pending_ids)} distinct pending cards")


def write(path: Path, d: dict) -> None:
    """One card per line, so diffs stay readable."""
    lines = ["{"]
    for k, v in d.items():
        if k != "decks":
            lines.append(f"  {json.dumps(k)}: {json.dumps(v, ensure_ascii=False)},")
    lines.append('  "decks": [')
    for di, deck in enumerate(d["decks"]):
        lines.append("    {")
        keys = [k for k in deck if k not in ("main", "extra", "pending")]
        for k in keys:
            lines.append(f"      {json.dumps(k)}: {json.dumps(deck[k], ensure_ascii=False)},")
        for li, key in enumerate(("main", "extra", "pending")):
            rows = deck.get(key, [])
            end = "," if li < 2 else ""
            if not rows:
                lines.append(f'      "{key}": []{end}')
                continue
            lines.append(f'      "{key}": [')
            lines += [f"        {json.dumps(r, ensure_ascii=False)}," for r in rows]
            lines[-1] = lines[-1].rstrip(",")
            lines.append(f"      ]{end}")
        lines.append("    }," if di + 1 < len(d["decks"]) else "    }")
    lines.append("  ]")
    lines.append("}")
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")


TIER_LABEL = {0: "T0", 1: "T1", 2: "T2", 3: "T3", 4: "T4"}


def set_lists(names: list[str]) -> dict[str, dict]:
    """Each set's code, TCG release date and card list (ids and names), from
    YGOPRODeck, kept in SET_CACHE so later runs need no lookups."""
    cache = json.loads(SET_CACHE.read_text(encoding="utf-8")) if SET_CACHE.exists() else {}
    todo = [n for n in names if n not in cache]
    if todo:
        try:
            sets = {s["set_name"]: s for s in json.loads(get("https://db.ygoprodeck.com/api/v7/cardsets.php"))}
        except Exception as e:  # noqa: BLE001 - offline: the doc leaves the sizes out
            print(f"no set lists ({e})", file=sys.stderr)
            return cache
        print(f"looking up {len(todo)} sets on YGOPRODeck...")
        for name in todo:
            meta = sets.get(name, {})
            try:
                url = "https://db.ygoprodeck.com/api/v7/cardinfo.php?cardset=" + urllib.parse.quote(name)
                rows = json.loads(get(url))["data"]
            except Exception as e:  # noqa: BLE001
                print(f"  {name}: no card list ({e})", file=sys.stderr)
                continue
            cards = sorted({(c["id"], c["name"]) for c in rows})
            cache[name] = {
                "code": meta.get("set_code", ""),
                "date": meta.get("tcg_date") or "",
                "cards": [list(c) for c in cards],
            }
            time.sleep(0.06)  # YGOPRODeck asks for under 20 requests a second
        cache = dict(sorted(cache.items()))
        lines = ["{"] + [f"  {json.dumps(k, ensure_ascii=False)}: {json.dumps(v, ensure_ascii=False)}," for k, v in cache.items()]
        lines[-1] = lines[-1].rstrip(",")
        SET_CACHE.write_text("\n".join(lines + ["}"]) + "\n", encoding="utf-8")
    return cache


PRINT = re.compile(r"^(?P<name>.*) \((?P<code>[^()]*)\), (?P<date>.*)$")


def doc(duelists: list[dict]) -> None:
    """docs/rogue/OPPONENT_CARDS_MISSING.md: every pending card, by first print."""
    uses: dict[int, list[str]] = defaultdict(list)
    copies: dict[int, int] = defaultdict(int)
    info: dict[int, dict] = {}
    deck_rows = []
    for d in sorted(duelists, key=lambda d: d["name"].lower()):
        for deck in d["decks"]:
            for p in deck["pending"]:
                uses[p["id"]].append(f"{d['name']} {TIER_LABEL[deck['tier']]}")
                copies[p["id"]] += p["count"]
                info[p["id"]] = p
            have = sum(e["count"] for e in deck["main"])
            missing = sum(p["count"] for p in deck["pending"])
            if missing:
                deck_rows.append((d["name"], deck["tier"], have, missing))
    # Nothing missing: no list (and none left from before).
    if not info:
        DOC.unlink(missing_ok=True)
        print(f"{DOC.relative_to(ROOT)}: no cards missing, removed")
        return
    groups: dict[str, list[int]] = defaultdict(list)
    set_of: dict[str, str] = {}
    for cid, p in info.items():
        fp = p.get("first_print") or ""
        m = PRINT.match(fp)
        key = f"{m['name']} ({m['code']})" if m else fp or "Unknown (run the importer with --where)"
        if m:
            set_of[key] = m["name"]
        groups[key].append(cid)
    total_decks = sum(len(d["decks"]) for d in duelists)
    # What importing each set whole would add to cards.db.
    con = sqlite3.connect(DB)
    have = {i: n.lower() for i, n in con.execute("SELECT id, name FROM cards")}
    con.close()
    have_names = set(have.values())
    lists = set_lists(sorted(set(set_of.values())))
    sizes: dict[str, tuple[str, int, int]] = {}
    for key, name in set_of.items():
        s = lists.get(name)
        if s:
            new = [c for c, n in s["cards"] if c not in have and n.lower() not in have_names]
            sizes[key] = (s["date"], len(s["cards"]), len(new))

    def date_of(key: str) -> str:
        if key in sizes and sizes[key][0]:
            return sizes[key][0]
        m = PRINT.match(info[groups[key][0]].get("first_print") or "")
        return m["date"] if m else ""
    out = [
        "# Opponent cards not in the database",
        "",
        "Generated by `tools/rogue/import_opponents.py` (see [OPPONENTS.md](OPPONENTS.md)); don't edit by hand.",
        "These cards are in the imported opponent decks (their `pending` lists) but not in `cards.db`, so the",
        "opponent plays without them. Import their sets, then run `python tools/rogue/import_opponents.py --refresh`.",
        "",
        f"**{len(info)} cards** ({sum(copies.values())} copies) are missing from **{len(deck_rows)} of {total_decks} decks**.",
        "",
        "## By set",
        "",
        "Each set the missing cards were first printed in (TCG, by YGOPRODeck), oldest first. *Missing*: the",
        "opponent cards it would bring in; *Set size*: every card in it; *New cards*: those `cards.db` lacks,",
        "which importing the whole set would add.",
        "",
        "| Set | Code | Released | Missing | Copies | Decks helped | Set size | New cards |",
        "|---|---|---|---|---|---|---|---|",
    ]
    ordered = sorted(groups, key=lambda k: (k not in set_of, date_of(k) or "9999", k))
    for key in ordered:
        if key not in set_of:
            continue
        ids = groups[key]
        decks = len({u for c in ids for u in uses[c]})
        size, new = (str(sizes[key][1]), str(sizes[key][2])) if key in sizes else ("?", "?")
        m = PRINT.match(info[ids[0]]["first_print"])
        out.append(f"| {m['name']} | {m['code']} | {date_of(key)} | {len(ids)} | {sum(copies[c] for c in ids)} | {decks} | {size} | {new} |")
    if sizes:
        total_new = len({c for key, name in set_of.items() for c, n in lists.get(name, {}).get("cards", []) if c not in have and n.lower() not in have_names})
        out += ["", f"Importing every set above would add **{total_new} new cards** (cards in several sets counted once)."]
    out += ["", "## By first print", ""]
    for key in ordered:
        ids = sorted(groups[key], key=lambda c: (-len(uses[c]), info[c]["name"]))
        when = f", released {date_of(key)}" if key in set_of and date_of(key) else ""
        extra = f"; the whole set adds {sizes[key][2]} new cards of {sizes[key][1]}" if key in sizes else ""
        out += [f"### {key} ({len(ids)} cards{when}{extra})", "", "| Card | Id | Decks | Used by |", "|---|---|---|---|"]
        for c in ids:
            who = ", ".join(sorted(set(uses[c])))
            out.append(f"| {info[c]['name']} | {c} | {len(uses[c])} | {who} |")
        out.append("")
    out += ["## Decks with missing cards", "", "| Duelist | Tier | Playable | Missing |", "|---|---|---|---|"]
    for name, tier, have, missing in sorted(deck_rows, key=lambda r: (-r[3], r[0], r[1])):
        out.append(f"| {name} | {tier} | {have} | {missing} |")
    DOC.write_text("\n".join(out) + "\n", encoding="utf-8")
    print(f"{DOC.relative_to(ROOT)}: {len(info)} cards")


def refresh() -> None:
    con = sqlite3.connect(DB)
    have = {i: n for i, n in con.execute("SELECT id, name FROM cards")}
    con.close()
    by_name = {n.lower(): i for i, n in have.items()}
    duelists = []
    for path in sorted(OUT.glob("*.json")):
        d = json.loads(path.read_text(encoding="utf-8"))
        moved = []
        for deck in d["decks"]:
            left = []
            for p in deck["pending"]:
                ours = p["id"] if p["id"] in have else by_name.get(p["name"].lower())
                if ours is None:
                    left.append(p)
                    continue
                moved.append(p["name"])
                deck["extra" if p.get("extra") else "main"].append({"id": ours, "count": p["count"], "name": have[ours]})
            deck["pending"] = left
        if moved:
            write(path, d)
            print(f"{path.name}: moved in {', '.join(sorted(set(moved)))}")
        duelists.append(d)
    doc(duelists)


def set_kind(name: str) -> str:
    """deck, pack or promo, by the product's name."""
    n = name.lower()
    if "structure deck" in n or "starter deck" in n or "legendary decks" in n:
        return "deck"
    promo = ("sneak peek", "shonen jump", "promotional", "prize card", "participation card",
             "special edition", "special set", "subscription", "limited edition", "ultimate edition")
    if any(w in n for w in promo):
        return "promo"
    return "pack"


def partial_sets() -> None:
    """tools/cards/partial_sets.json: every first-print product of a pending
    card, with only the pending cards. Codes already in the file are kept;
    a code taken (by cards.db or an earlier product) gets the year, then a
    letter."""
    old = {p["name"]: p for p in json.loads(PARTIAL.read_text(encoding="utf-8"))} if PARTIAL.exists() else {}
    con = sqlite3.connect(DB)
    taken = {c for c, in con.execute("SELECT code FROM sets")}
    have = {i for i, in con.execute("SELECT id FROM cards")}
    con.close()
    cards: dict[str, dict[int, str]] = defaultdict(dict)
    meta: dict[str, tuple[str, str]] = {}
    for path in sorted(OUT.glob("*.json")):
        for deck in json.loads(path.read_text(encoding="utf-8"))["decks"]:
            for p in deck["pending"]:
                m = PRINT.match(p.get("first_print") or "")
                if m is None or p["id"] in have:
                    continue
                cards[m["name"]][p["id"]] = p["name"]
                meta[m["name"]] = (m["code"], m["date"])
    lists = set_lists(sorted(cards))
    taken -= {p["code"] for p in old.values()}
    out = []
    for name in sorted(cards, key=lambda n: (lists.get(n, {}).get("date") or meta[n][1], n)):
        if name in old:
            code = old[name]["code"]
        else:
            base = re.sub(r"[^A-Z0-9]", "", meta[name][0].upper()) or "PROMO"
            year = (lists.get(name, {}).get("date") or meta[name][1])[2:4]
            code = next(c for c in [base, base + year] + [f"{base}{year}{x}" for x in "ABCDEFGH"] if c not in taken)
        taken.add(code)
        size = len(lists[name]["cards"]) if name in lists else len(cards[name])
        out.append({
            "code": code,
            "name": name,
            "released": lists.get(name, {}).get("date") or meta[name][1],
            "kind": old.get(name, {}).get("kind") or set_kind(name),
            "size": size,
            "cards": [{"id": i, "name": n} for i, n in sorted(cards[name].items(), key=lambda c: c[1])],
        })
    lines = ["["] + [f"  {json.dumps(e, ensure_ascii=False)}," for e in out]
    lines[-1] = lines[-1].rstrip(",")
    PARTIAL.write_text("\n".join(lines + ["]"]) + "\n", encoding="utf-8")
    print(f"{PARTIAL.relative_to(ROOT)}: {len(out)} products, {sum(len(c) for c in cards.values())} cards")


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--src", help="a local clone of their repo at --commit")
    ap.add_argument("--commit", default=COMMIT)
    ap.add_argument("--where", action="store_true", help="note each pending card's first print")
    ap.add_argument("--refresh", action="store_true", help="move newly imported cards out of pending")
    ap.add_argument("--partial-sets", action="store_true", help="write tools/cards/partial_sets.json")
    args = ap.parse_args()
    if args.partial_sets:
        partial_sets()
    elif args.refresh:
        refresh()
    else:
        build(args)


if __name__ == "__main__":
    main()
