"""The path from the new duel engine back to parity: writes docs/rogue/PARITY_PATH.md.

Rogue Mode hands out only what works (`CardDb::gate`, `RogueData::gate`):
a pack only when every card in it is scripted, an opponent deck only when
all its cards are, a sigil only when what it does in a Duel is scripted
(or it does nothing there) and the cards it brings are too, a loadout only when
its packs, staples and relic all work. This works out, from cards.db's
`unimplemented` column and the Rogue data, the order to script sets in so
the duelists come back one by one:

- Each unscripted card belongs to the OCG set it was first printed in
  (tools/cards/set_chronology.json, as set_progress.py reads it); a card
  past the chronology to its cards.db `set_code`.
- Sets are scripted whole, earliest first, even for one card a duelist
  needs (a late set cards.db holds only a few cards of: those cards).
- Next is always the loadout whose missing sets cost the fewest cards.

Usage (from the repo root):
    python tools/rogue/parity_path.py            # rewrite the doc
    python tools/rogue/parity_path.py --check    # exit 1 if the doc is out of date

Rerun it after scripting a set: the order follows what is left.
"""

import argparse
import json
import re
import sqlite3
import struct
import sys
from collections import Counter, defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DB = ROOT / "assets/data/cards/cards.db"
SIGILS_IDX = ROOT / "assets/data/cards/sigils.idx"
PACKS = ROOT / "assets/data/cards/packs"
ROGUE = ROOT / "assets/data/rogue"
CHRONOLOGY = ROOT / "tools/cards/set_chronology.json"
DOC = ROOT / "docs/rogue/PARITY_PATH.md"
START_PACKS = 4  # core/src/rogue/mod.rs


def key(name: str) -> str:
    return re.sub(r"[^a-z0-9]", "", name.lower().replace("é", "e"))


def order(date: str) -> str:
    """Sort key: a date known only to the month or year comes at its end."""
    return date + "-99" * (2 - date.count("-"))


def read(path: Path):
    return json.loads(path.read_text(encoding="utf-8-sig"))


def scripted_sigils() -> set[str]:
    """The ids in sigils.idx (core/src/script/file.rs): the scripted sigils and curses."""
    raw = SIGILS_IDX.read_bytes()
    if raw[:4] != b"YGOI" or raw[7] != 1:
        raise SystemExit(f"{SIGILS_IDX} is no sigil index")
    (count,) = struct.unpack_from("<I", raw, 8)
    out = set()
    for i in range(count):
        (at,) = struct.unpack_from("<I", raw, 16 + i * 12)
        (n,) = struct.unpack_from("<H", raw, at)
        out.add(raw[at + 2 : at + 2 + n].decode())
    return out


class World:
    """The cards, sets, sigils, duelists and opponents, and what works."""

    def __init__(self):
        con = sqlite3.connect(f"file:{DB}?mode=ro", uri=True)
        self.cards = {i: (n, bool(u), s) for i, n, u, s in con.execute("SELECT id, name, unimplemented, set_code FROM cards")}
        released = {c.upper(): d for c, d in con.execute("SELECT code, released FROM sets")}
        self.sets: dict[str, set[int]] = defaultdict(set)
        for code, cid in con.execute("SELECT set_code, card_id FROM set_cards"):
            self.sets[code].add(cid)
        con.close()
        for f in sorted(PACKS.glob("*.json")):
            p = read(f)
            self.sets[p["code"]] = {c["id"] for c in p["cards"]}
        first = {}
        chron = read(CHRONOLOGY)["sets"]
        for s in sorted((s for s in chron if s["region"] == "ocg"), key=lambda s: order(s["date"])):
            for n in s["cards"]:
                first.setdefault(key(n), (order(s["date"])[:10], s["name"]))
        # Each unscripted card's first set: (date, name).
        self.home = {}
        for cid, (name, missing, code) in self.cards.items():
            if missing:
                self.home[cid] = first.get(key(name)) or (released.get((code or "").upper()) or "9999", f"{(code or '?').upper()} (TCG)")
        self.need = defaultdict(set)
        for cid, s in self.home.items():
            self.need[s].add(cid)
        self.scripted = scripted_sigils()
        self.sigils = {}
        for f in sorted((ROGUE / "sigils").glob("*.json")):
            for s in read(f):
                self.sigils[s["id"]] = s
        self.characters = [read(f) for f in sorted((ROGUE / "characters").glob("*.json"))]
        self.opponents = [read(f) for f in sorted((ROGUE / "opponents").glob("*.json"))]

    def missing(self, ids) -> set:
        """The first sets of those of `ids` that aren't scripted."""
        return {self.home[i] for i in ids if i in self.home}

    def pack(self, code: str) -> set[int]:
        return self.sets.get(code, set())

    def duel_half(self, sid: str) -> bool:
        """As `SigilDef::duel_half` (core/src/rogue/sigil.rs)."""
        s = self.sigils.get(sid, {})
        run = s.get("run", [])
        return bool(
            s.get("effects") or s.get("start") or s.get("atk") or s.get("def") or s.get("extra")
            or s.get("opening_less") or s.get("hand_limit") is not None or s.get("hand_limit_less")
            or s.get("consumed_on_save")
            or any(r.get("do") == "pure_chaos" or (r.get("do") == "choose" and r.get("weight", 0) > 0) for r in run)
        )

    def brought(self, sid: str) -> set[int]:
        out = set()
        for r in self.sigils.get(sid, {}).get("run", []):
            if r.get("do") in ("gain_cards", "shop_stock"):
                out |= set(r.get("cards", [])) | set(r.get("missing_first", []))
        return out

    def sigil_label(self, sid: str) -> str:
        s = self.sigils.get(sid)
        if not s:
            return f"`{sid}` (no such sigil)"
        return f"{s['name']} ({self.sigil_state(sid)})"

    def sigil_state(self, sid: str) -> str:
        if not self.duel_half(sid):
            return "run: works"
        return "duel: scripted" if sid in self.scripted else "duel: port to YGOScript"


def loadouts(w: World):
    """(label, character, loadout, the card sets it needs) for each fixed-pack loadout."""
    out = []
    for c in w.characters:
        if c.get("status", "soon") != "playable":
            continue
        for lo in c.get("loadouts", []):
            if lo.get("random_packs") or lo.get("booster_relics") or lo.get("copies_deck"):
                continue
            ids = set(lo.get("staples", []))
            for p in lo.get("packs", []):
                ids |= w.pack(p)
            ids |= w.brought(lo.get("relic", ""))
            out.append((f"{c['name']}: {lo['name']}", c, lo, w.missing(ids)))
    return out


def decks(w: World):
    """(opponent, tier, the card sets it needs) for each opponent deck."""
    return [
        (o["name"], d["tier"], w.missing(e["id"] for e in d.get("main", []) + d.get("extra", [])))
        for o in w.opponents
        for d in o.get("decks", [])
    ]


def tiers(done: set, ds) -> dict[int, int]:
    return dict(sorted(Counter(t for _, t, need in ds if need <= done).items()))


def tier_text(t: dict[int, int]) -> str:
    return ", ".join(f"T{k} {v}" for k, v in t.items()) or "none"


def build(w: World) -> str:
    los = loadouts(w)
    ds = decks(w)
    done: set = set()
    ready = {name for name, _, _, need in los if not need}
    lines = [
        "# The path to parity",
        "",
        "How the duelists come back now that cards run on YGOScript. Rogue Mode offers only what",
        "works: a pack when every card in it is scripted (no half packs), an opponent deck when all",
        "its cards are (a round with none at its tier plays a lower tier's), a sigil when what it",
        "does in a Duel is scripted and its cards are too, a loadout when its packs, staples and relic all work.",
        "See `CardDb::gate` and `RogueData::gate`.",
        "",
        "*Generated by `python tools/rogue/parity_path.py`: don't edit it by hand. Run it after*",
        "*scripting a set or a sigil; the order follows what is left.*",
        "",
        "How the order is made: each unscripted card belongs to the OCG set it was first printed in",
        "(a card past `tools/cards/set_chronology.json`, to its TCG set). Sets are scripted **whole,",
        "earliest first**, even when a duelist needs one card of it. Next is always the loadout whose",
        "missing sets cost the fewest cards. A relic or favored sigil marked *port to",
        "YGOScript* needs a script before it works; the others work already.",
        "",
        "## Now",
        "",
        f"- Unscripted cards: {len(w.home)}.",
        f"- Loadouts whose cards are all scripted: {len(ready)} of {len(los)}"
        + (f" ({', '.join(sorted(ready))})" if ready else "") + ".",
        f"- Ready opponent decks by tier: {tier_text(tiers(done, ds))}.",
        "",
        "## Milestones",
        "",
    ]
    step = 0
    total = 0
    seen_decks = {(n, t) for n, t, need in ds if not need}
    while True:
        left = [(sum(len(w.need[s]) for s in need - done), name, c, lo, need) for name, c, lo, need in los if name not in ready]
        if not left:
            break
        cost, name, c, lo, need = min(left, key=lambda x: (x[0], x[1]))
        new = sorted(need - done)
        done |= need
        total += cost
        step += 1
        now = [(n, c2, lo2) for n, c2, lo2, nd in los if n not in ready and nd <= done]
        ready |= {n for n, _, _ in now}
        lines += [f"### {step}. {name}", "", f"{cost} cards ({total} in all)." + (" Sets, earliest first:" if new else ""), ""]
        lines += [f"- {date} {set_name}: {len(w.need[(date, set_name)])}" for date, set_name in new]
        lines += ["", "Loadouts ready (cards):", ""]
        for n, _, lo2 in now:
            relic = lo2.get("relic", "")
            lines.append(f"- **{n}**, relic {w.sigil_label(relic) if relic else 'none'}")
            fav = [w.sigil_label(s) for s in lo2.get("favored", [])]
            if fav:
                lines.append(f"  - Sigils for this run: {', '.join(fav)}")
        opened = [(n, t) for n, t, nd in ds if nd <= done and (n, t) not in seen_decks]
        seen_decks |= set(opened)
        lines += ["", f"Opponent decks this opens: {len(opened)}; ready by tier: {tier_text(tiers(done, ds))}.", ""]
    rest = [f"{c['name']}: {lo['name']}" for c in w.characters if c.get("status") == "playable" for lo in c.get("loadouts", [])
            if lo.get("random_packs") or lo.get("booster_relics") or lo.get("copies_deck")]
    lines += [
        "## Loadouts without fixed packs",
        "",
        f"Ready on their own as the rest come in: random boosters need {START_PACKS} ready duelist",
        "boosters, one-booster starts a ready booster with a working relic, and a borrowed-Deck start",
        "ready opponent decks.",
        "",
    ]
    lines += [f"- {r}" for r in rest]
    return "\n".join(lines) + "\n"


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--check", action="store_true", help="exit 1 if the doc is out of date")
    a = ap.parse_args()
    text = build(World())
    if a.check:
        if not DOC.is_file() or DOC.read_text(encoding="utf-8") != text:
            print(f"{DOC.relative_to(ROOT)} is out of date: run python tools/rogue/parity_path.py", file=sys.stderr)
            return 1
        return 0
    DOC.write_text(text, encoding="utf-8", newline="\n")
    print(f"wrote {DOC.relative_to(ROOT)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
