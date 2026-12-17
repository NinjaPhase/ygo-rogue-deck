"""Write docs/cards/EFFECTS_REFERENCE.md: every word of the card effect DSL
(core/src/effects.rs) with its doc comment, its fields, and the cards and
sigils that already use it.

The how-to is docs/cards/EFFECTS.md; this is the lookup table it points to. It is
generated, so it can't drift from the code: re-run it after adding a
trigger, operation, static, condition or filter field, or a batch of cards.

Usage (from the repo root):
    python tools/cards/effects_reference.py          # print a summary
    python tools/cards/effects_reference.py --write  # regenerate the doc
"""

import argparse
import json
import re
import sqlite3
import sys
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
EFFECTS_RS = ROOT / "core" / "src" / "effects.rs"
DB = ROOT / "assets" / "data" / "cards" / "cards.db"
SIGILS = ROOT / "assets" / "data" / "rogue" / "sigils"
CURSES = ROOT / "assets" / "data" / "rogue" / "curses.json"
OUT = ROOT / "docs" / "cards" / "EFFECTS_REFERENCE.md"

# How many users to name for each word.
EXAMPLES = 5

# Tagged enums: (Rust name, JSON tag key, section title).
ENUMS = [
    ("Trigger", "on", "Triggers (`trigger.on`)"),
    ("Condition", "if", "Conditions (`condition[].if`, `if` operations)"),
    ("Operation", "op", "Operations (`cost[]`, `operation[]`: `op`)"),
    ("Static", "static", "Statics (`statics[].static`)"),
    ("Selector", "select", "Selectors (`what`, `to`, `of`...: `select`)"),
    ("DeclareKind", "declare", "Declarations (`declare[].declare`)"),
]
TAGS = ("op", "static", "if", "on", "select", "declare")

# Plain structs whose fields are JSON keys: (Rust name, section title, where the keys sit).
STRUCTS = [
    ("EffectDecl", "Effect fields (one object in the `effects` list)", "effect"),
    ("Choice", "Choice fields (`choose[]`)", "choice"),
    ("CardFilter", "Filter fields (`filter`, `needs`, `per`, `vs`...)", "filter"),
    ("GraveFilter", "GY filter fields (`filter.grave`)", "grave"),
]


def snake(name: str) -> str:
    """serde's rename_all = "snake_case"."""
    return re.sub(r"(?<!^)([A-Z])", r"_\1", name).lower()


def block(lines: list[str], header: re.Pattern) -> list[str]:
    """The body of the first `pub enum/struct` matching `header`, up to its closing brace."""
    start = next(i for i, l in enumerate(lines) if header.match(l))
    body = []
    for l in lines[start + 1:]:
        if l.startswith("}"):
            break
        body.append(l)
    return body


def parse_enum(lines: list[str], name: str) -> list[dict]:
    """Variants of `pub enum name`: their JSON name, doc and fields (name, doc)."""
    body = block(lines, re.compile(rf"^pub enum {name}\b"))
    out, doc, rename, field_rename = [], [], None, None
    cur = None
    for l in body:
        m4 = re.match(r"^    ///\s?(.*)", l)
        m8 = re.match(r"^        ///\s?(.*)", l)
        if m4:
            doc.append(m4[1])
            continue
        if re.match(r"^    #\[serde\(rename = \"(\w+)\"", l):
            rename = re.match(r"^    #\[serde\(rename = \"(\w+)\"", l)[1]
            continue
        v = re.match(r"^    ([A-Z]\w*)\b(.*)", l)
        if v:
            cur = {"rust": v[1], "json": rename or snake(v[1]), "doc": " ".join(doc), "fields": []}
            out.append(cur)
            doc, rename = [], None
            # A one-line struct variant: Foo { a: T, b: U },
            inline = re.match(r"\s*\{(.*)\}", v[2])
            if inline:
                for f in re.finditer(r"(?:r#)?(\w+)\s*:", inline[1]):
                    cur["fields"].append((f[1], ""))
            continue
        if m8:
            doc.append(m8[1])
            continue
        r = re.match(r'^        #\[serde\(.*\brename = "(\w+)"', l)
        if r:
            field_rename = r[1]
            continue
        f = re.match(r"^        (?:pub )?(?:r#)?(\w+)\s*:", l)
        if f and cur is not None:
            cur["fields"].append((field_rename or f[1], " ".join(doc)))
            doc, field_rename = [], None
            continue
        if not l.startswith("        "):
            doc = []
    return out


def parse_struct(lines: list[str], name: str) -> list[dict]:
    """Fields of `pub struct name`: their JSON name and doc."""
    body = block(lines, re.compile(rf"^pub struct {name}\b"))
    out, doc = [], []
    for l in body:
        m = re.match(r"^    ///\s?(.*)", l)
        if m:
            doc.append(m[1])
            continue
        f = re.match(r"^    pub (\w+)\s*:\s*(.*?),?\s*$", l)
        if f:
            out.append({"json": f[1], "type": f[2], "doc": " ".join(doc)})
            doc = []
            continue
        if not l.strip().startswith("#["):
            doc = []
    return out


def filter_keys(lines: list[str]) -> set[str]:
    """JSON keys whose value is a CardFilter (or a list of them)."""
    keys = set()
    for l in lines:
        m = re.match(r"^\s*(?:pub )?(\w+)\s*:\s*(?:Option<|Vec<|Box<)*CardFilter\b", l)
        if m:
            keys.add(m[1])
    return keys


class Uses:
    """Which cards and sigils use each word."""

    def __init__(self, fkeys: set[str]):
        self.fkeys = fkeys
        self.tags = defaultdict(list)  # (tag, value) -> [who]
        self.keys = defaultdict(list)  # (where, key) -> [who]
        self.size = {}  # who -> length of their effect JSON
        # (where, None) or (tag, value) -> key -> {who}: for --check.
        self.seen = defaultdict(lambda: defaultdict(set))

    def note(self, bucket, key, who):
        lst = bucket[key]
        if not lst or lst[-1] != who:
            lst.append(who)

    def walk(self, node, who: str, where: str = "effect"):
        if isinstance(node, list):
            for x in node:
                self.walk(x, who, where)
            return
        if not isinstance(node, dict):
            return
        tagged = None
        for tag in TAGS:
            if isinstance(node.get(tag), str):
                self.note(self.tags, (tag, node[tag]), who)
                tagged = tagged or (tag, node[tag])
        # A tagged object is what its tag says, wherever it sits (a
        # selector under `with`, which elsewhere holds a filter).
        if tagged:
            for k in node:
                self.seen[tagged][k].add(who)
        elif where in ("effect", "choice", "filter", "grave"):
            for k in node:
                self.note(self.keys, (where, k), who)
                self.seen[(where, None)][k].add(who)
        for k, v in node.items():
            if k in self.fkeys:
                self.walk(v, who, "filter")
            elif k == "grave" and where == "filter":
                self.walk(v, who, "grave")
            elif k == "choose":
                self.walk(v, who, "choice")
            elif isinstance(v, (dict, list)):
                self.walk(v, who, "inner")

    def effects(self, effects: list, who: str):
        self.size[who] = len(json.dumps(effects))
        for e in effects:
            self.walk(e, who, "effect")


def load_uses(fkeys: set[str]) -> tuple[Uses, int, int]:
    uses = Uses(fkeys)
    cards = 0
    con = sqlite3.connect(DB)
    for name, effects in con.execute("SELECT name, effects FROM cards WHERE effects IS NOT NULL AND effects != '[]' ORDER BY name"):
        uses.effects(json.loads(effects), name)
        cards += 1
    con.close()
    sigils = 0
    for f in sorted(SIGILS.glob("*.json")):
        for s in json.loads(f.read_text(encoding="utf-8")):
            if s.get("effects"):
                uses.effects(s["effects"], f"sigil {s['name']}")
                sigils += 1
    if CURSES.exists():
        for c in json.loads(CURSES.read_text(encoding="utf-8")):
            if isinstance(c, dict) and c.get("effects"):
                uses.effects(c["effects"], f"curse {c.get('name', c.get('id'))}")
    return uses, cards, sigils


def users(lst: list[str], size: dict) -> str:
    """The users with the shortest effects first: the easiest to copy."""
    if not lst:
        return "*unused*"
    lst = sorted(lst, key=lambda w: (size.get(w, 0), w))
    shown = ", ".join(lst[:EXAMPLES])
    more = len(lst) - EXAMPLES
    return shown + (f" (+{more})" if more > 0 else "")


def cell(text: str) -> str:
    return text.replace("|", "\\|").strip() or " "


def render(lines: list[str]) -> tuple[str, dict]:
    fkeys = filter_keys(lines)
    uses, ncards, nsigils = load_uses(fkeys)
    out = [
        "# Card effect DSL: reference",
        "",
        "Generated by `python tools/cards/effects_reference.py --write` from",
        "`core/src/effects.rs` (the docs) and `cards.db` plus `assets/data/rogue/sigils/`",
        f"(who uses each word: {ncards} cards, {nsigils} sigils; the shortest effects first). Don't edit by hand.",
        "",
        "How to write an effect, with worked examples: [EFFECTS.md](EFFECTS.md).",
        "To see a user's whole effect: `grep -h -- \"-- <Card Name>$\" tools/cards/sql/effects/*.sql`.",
        "",
        "## Contents",
        "",
    ]
    sections = []
    stats = {}
    for rust, title, where in STRUCTS[:1]:
        sections.append((title, rust, "struct", where))
    for rust, tag, title in ENUMS:
        sections.append((title, rust, "enum", tag))
    for rust, title, where in STRUCTS[1:]:
        sections.append((title, rust, "struct", where))
    for title, *_ in sections:
        anchor = re.sub(r"[^a-z0-9 -]", "", title.lower()).replace(" ", "-")
        out.append(f"- [{title}](#{anchor})")
    for title, rust, kind, key in sections:
        out += ["", f"## {title}", ""]
        if kind == "enum":
            variants = parse_enum(lines, rust)
            stats[rust] = (len(variants), sum(1 for v in variants if not uses.tags.get((key, v["json"]))))
            out += ["| Name | What it does | Fields | Used by |", "|---|---|---|---|"]
            for v in variants:
                fields = ", ".join(f"`{f}`" for f, _ in v["fields"])
                out.append(f"| `{v['json']}` | {cell(v['doc'])} | {cell(fields)} | {cell(users(uses.tags.get((key, v['json']), []), uses.size))} |")
        else:
            fields = parse_struct(lines, rust)
            stats[rust] = (len(fields), sum(1 for f in fields if not uses.keys.get((key, f["json"]))))
            out += ["| Field | Type | What it does | Used by |", "|---|---|---|---|"]
            for f in fields:
                out.append(f"| `{f['json']}` | `{cell(f['type'])}` | {cell(f['doc'])} | {cell(users(uses.keys.get((key, f['json']), []), uses.size))} |")
    return "\n".join(out) + "\n", stats, uses


def check(lines: list[str], uses: Uses) -> list[str]:
    """Keys the DSL doesn't know. serde ignores an unknown key, so a typo
    (`"atk_mx"`) silently drops that part of the effect."""
    known = {(where, None): {f["json"] for f in parse_struct(lines, rust)} for rust, _, where in STRUCTS}
    for rust, tag, _ in ENUMS:
        for v in parse_enum(lines, rust):
            known[(tag, v["json"])] = {tag} | {f for f, _ in v["fields"]}
    # Declare flattens its kind into itself.
    for key in [k for k in known if k[0] == "declare"]:
        known[key] |= {"by"}
    problems = []
    for key, seen in sorted(uses.seen.items(), key=lambda kv: (kv[0][0], kv[0][1] or "")):
        if key not in known:
            if key[1] is not None:
                who = sorted(set().union(*seen.values()))
                problems.append(f"unknown {key[0]} {key[1]!r}: {', '.join(who[:5])}")
            continue
        for k, who in sorted(seen.items()):
            # Another tag in the same object (an `op: if` holding `if` conditions is a list, not a key).
            if k not in known[key] and k not in TAGS:
                place = key[0] if key[1] is None else f"{key[0]} {key[1]!r}"
                problems.append(f"{place}: unknown key {k!r}: {', '.join(sorted(who)[:5])}")
    return problems


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--write", action="store_true", help=f"write {OUT.relative_to(ROOT)}")
    ap.add_argument("--check", action="store_true", help="list keys the DSL doesn't know (typos serde ignores); exit 1 if any")
    args = ap.parse_args()
    lines = EFFECTS_RS.read_text(encoding="utf-8").split("\n")
    text, stats, uses = render(lines)
    if args.check:
        problems = check(lines, uses)
        print("\n".join(problems) or "every key is known")
        return 1 if problems else 0
    for rust, (n, unused) in stats.items():
        print(f"{rust}: {n} ({unused} unused)")
    if args.write:
        OUT.write_text(text, encoding="utf-8", newline="\n")
        print(f"wrote {OUT.relative_to(ROOT)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
