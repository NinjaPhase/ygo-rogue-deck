"""Import ygo-rogue-duelist's (CC0) offer weighting for our sigils.

ygo-rogue-duelist weighs every relic offer and shop single by the run's Deck
(relic_affinity.py, archetype_relics.py, shop_rewards.py). This script reads
the tables that drive it, without running the other repo's code (it walks
their syntax trees with a small evaluator), maps each relic to our sigil by
name (tools/sigils/relics.json), and writes:

- assets/data/rogue/weights.json: per sigil its Deck rules (RULES and
  EXTRA_RULES), archetype card list (data/relic-theme-cards.json), rarity,
  named cards it needs, LP-recovery and economy flags; theme dampening; and
  each card's archetypes (set codes from data/cards.json) for weighting shop
  singles. See docs/rogue/OFFER_WEIGHTS.md.
- assets/data/rogue/characters/*.json loadouts' "favored": the hidden
  loadout relics (data/loadout-relics.json), by the duelist's upstream index
  (upstream_roster.UPSTREAM).

The shop categories and their sigil tiers are import_categories.py's.
Only cards in cards.db are kept. Run it again after new sigils or cards.

Usage (from the repo root):
    python tools/rogue/import_weights.py [--src CLONE] [--commit SHA]
"""

import argparse
import ast
import json
import sqlite3
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from import_character_pack import REPO, raw  # noqa: E402
from upstream_roster import UPSTREAM  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
DB = ROOT / "assets/data/cards/cards.db"
ROGUE = ROOT / "assets/data/rogue"
OUT = ROGUE / "weights.json"
RELICS = ROOT / "tools/sigils/relics.json"
COMMIT = "f9e1b5a933a6737e052614a941d2c27e7fda6d86"

# Upstream Types as our cards.db spells them.
RACES = {"winged beast": "winged"}
TIERS = ("strong", "medium", "light")


def tag(t: str) -> str:
    """An upstream card tag as ours: lower case, our Type names."""
    if t.startswith("race:"):
        r = t[5:].lower()
        return "race:" + RACES.get(r, r)
    if t.startswith("attr:"):
        return "attr:" + t[5:].lower()
    return t


class Eval:
    """Evaluates the literal tables of a module: literals, names bound
    earlier in it, f-strings, set/dict comprehensions, a few calls. Nothing
    else runs."""

    def __init__(self, src: str, env: dict | None = None):
        self.tree = ast.parse(src)
        self.env = dict(env or {})
        self.env.setdefault("frozenset", frozenset)
        self.env.setdefault("set", set)
        self.env.setdefault("tuple", tuple)

    def run(self, names: set[str]):
        """Bind each top-level assignment to a name in `names`, in order
        (unevaluable ones are skipped)."""
        for node in self.tree.body:
            if isinstance(node, ast.Assign):
                for t in node.targets:
                    targets = t.elts if isinstance(t, ast.Tuple) else [t]
                    if not all(isinstance(x, ast.Name) for x in targets):
                        continue
                    if not any(x.id in names for x in targets):
                        continue
                    try:
                        value = self.ev(node.value)
                    except Exception:
                        continue
                    if isinstance(t, ast.Tuple):
                        for x, v in zip(targets, value):
                            self.env[x.id] = v
                    else:
                        self.env[t.id] = value
            elif isinstance(node, ast.FunctionDef) and node.name == "_races":
                self.env["_races"] = lambda *n: tuple("race:" + x for x in n)
        return self.env

    def ev(self, n, local=None):
        local = local or {}
        if isinstance(n, ast.Constant):
            return n.value
        if isinstance(n, ast.Name):
            if n.id in local:
                return local[n.id]
            return self.env[n.id]
        if isinstance(n, ast.Tuple):
            return tuple(self.ev(x, local) for x in n.elts)
        if isinstance(n, ast.Subscript):
            return self.ev(n.value, local)[self.ev(n.slice, local)]
        if isinstance(n, ast.List):
            return [self.ev(x, local) for x in n.elts]
        if isinstance(n, ast.Set):
            return {self.ev(x, local) for x in n.elts}
        if isinstance(n, ast.Dict):
            out = {}
            for k, v in zip(n.keys, n.values):
                if k is None:
                    out.update(self.ev(v, local))
                else:
                    out[self.ev(k, local)] = self.ev(v, local)
            return out
        if isinstance(n, ast.JoinedStr):
            return "".join(str(self.ev(v.value, local)) if isinstance(v, ast.FormattedValue) else v.value for v in n.values)
        if isinstance(n, ast.BinOp) and isinstance(n.op, ast.BitOr):
            return self.ev(n.left, local) | self.ev(n.right, local)
        if isinstance(n, ast.Call) and isinstance(n.func, ast.Attribute) and n.func.attr == "lower":
            return self.ev(n.func.value, local).lower()
        if isinstance(n, ast.Call) and isinstance(n.func, ast.Name):
            f = self.env[n.func.id]
            return f(*[self.ev(a, local) for a in n.args])
        if isinstance(n, (ast.DictComp, ast.SetComp, ast.ListComp)):
            gen = n.generators[0]
            out = {} if isinstance(n, ast.DictComp) else []
            for item in self.ev(gen.iter, local):
                sub = dict(local)
                if isinstance(gen.target, ast.Name):
                    sub[gen.target.id] = item
                else:
                    for t, v in zip(gen.target.elts, item):
                        sub[t.id] = v
                if not all(self.ev(c, sub) for c in gen.ifs):
                    continue
                if isinstance(n, ast.DictComp):
                    out[self.ev(n.key, sub)] = self.ev(n.value, sub)
                else:
                    out.append(self.ev(n.elt, sub))
            return out if isinstance(n, (ast.DictComp, ast.ListComp)) else set(out)
        raise ValueError(ast.dump(n)[:80])


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--src", type=Path, help="a local ygo-rogue-duelist checkout (at --commit)")
    ap.add_argument("--commit", default=COMMIT)
    args = ap.parse_args()

    def text(path: str) -> str:
        if args.src:
            return (args.src / path).read_text(encoding="utf-8")
        return raw(args.commit, path).decode("utf-8")

    con = sqlite3.connect(DB)
    ids = {r[0] for r in con.execute("SELECT id FROM cards")}
    names = {r[1]: r[0] for r in con.execute("SELECT id, name FROM cards")}
    con.close()

    relics = json.loads(RELICS.read_text(encoding="utf-8"))["relics"]
    ours = [s for f in sorted((ROGUE / "sigils").glob("*.json")) for s in json.loads(f.read_text(encoding="utf-8"))]
    by_name = {s["name"]: s["id"] for s in ours}
    sid = {key: by_name[r["name"]] for key, r in relics.items() if r.get("name") in by_name}

    def mine(keys):
        return [sid[k] for k in keys if k in sid]

    aff = Eval(text("relic_affinity.py")).run({
        "BROAD", "COMMON", "NARROW", "RULES", "HIGH_DEF_RELICS", "EXTRA_RULES", "THEME_DAMPEN"})
    share = {aff["BROAD"]: "broad", aff["COMMON"]: "common", aff["NARROW"]: "narrow"}
    rules: dict[str, list] = {}
    for key, rule in aff["RULES"].items():
        if key in sid:
            rules.setdefault(sid[key], []).append({"tags": [tag(t) for t in rule[0]], "share": share[rule[1]]})
    for key, extra in aff["EXTRA_RULES"].items():
        if key in sid:
            for wanted, full in extra:
                rules.setdefault(sid[key], []).append({"tags": [tag(t) for t in wanted], "share": share[full]})
    dampen = {"+".join(sorted(tag(t) for t in k.split("+"))): v for k, v in aff["THEME_DAMPEN"].items()}

    arch = Eval(text("archetype_relics.py")).run({
        "RARITY", "SPECIFIC_CARDS", "HEAL_BETWEEN", "HEAL_IN_DUEL", "LAST_STAND", "ECONOMY_RELICS",
        "DEFINITIONS", "NEW_IDS", "FAMILY", "SHOP_RELICS"})
    rarity = {sid[k]: v for k, v in arch["RARITY"].items() if k in sid}
    needs = {sid[k]: {"names": list(v[0]), "count": v[1]} for k, v in arch["SPECIFIC_CARDS"].items() if k in sid}

    themes_raw = json.loads(text("data/relic-theme-cards.json"))
    themes = {sid[k]: sorted(c for c in v if c in ids) for k, v in themes_raw.items() if k in sid}
    themes = {k: v for k, v in themes.items() if v}

    # Each card's archetypes (low 12 bits of its set codes), and the extra
    # ones relic_affinity.CARD_EXTRA_SETS gives.
    extra_sets = {23171610: (100,), 74677422: (0x3b,), 64335804: (0x3b,), 11901678: (0x3b,), 90660762: (0x3b,)}
    card_sets: dict[str, list] = {}
    for c in json.loads(text("data/cards.json")):
        if c["id"] not in ids:
            continue
        codes = {int(x) & 0xFFF for x in c.get("data", {}).get("setcodes", []) if int(x) & 0xFFF}
        codes |= set(extra_sets.get(c["id"], ()))
        for code in codes:
            card_sets.setdefault(str(code), []).append(c["id"])
    card_sets = {k: sorted(v) for k, v in sorted(card_sets.items(), key=lambda kv: int(kv[0]))}

    out = {
        "_source": {"repo": REPO, "commit": args.commit,
                    "note": "Generated by tools/rogue/import_weights.py; see docs/rogue/OFFER_WEIGHTS.md."},
        "rules": dict(sorted(rules.items())),
        "themes": dict(sorted(themes.items())),
        "rarity": dict(sorted(rarity.items())),
        "needs": dict(sorted(needs.items())),
        "heal_between": sorted(mine(arch["HEAL_BETWEEN"])),
        "heal_in_duel": sorted(mine(arch["HEAL_IN_DUEL"])),
        "last_stand": sorted(mine(arch["LAST_STAND"])),
        "economy": sorted(mine(arch["ECONOMY_RELICS"])),
        "dampen": dampen,
        "card_sets": card_sets,
        "shop": sorted(mine(arch["SHOP_RELICS"])),
        "family": sorted(mine(arch["FAMILY"])),
    }
    OUT.write_text(json.dumps(out, indent=1, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n")
    print(f"{OUT.relative_to(ROOT)}: {len(rules)} sigils with rules, {len(themes)} archetype lists, "
          f"{len(card_sets)} card archetypes")

    # Hidden loadout relics, by the duelist's upstream index.
    loadouts = json.loads(text("data/loadout-relics.json"))
    index = UPSTREAM
    for f in sorted((ROGUE / "characters").glob("*.json")):
        c = json.loads(f.read_text(encoding="utf-8"))
        if c["id"] not in index or not c.get("loadouts"):
            continue
        changed = False
        for i, l in enumerate(c["loadouts"]):
            fav = mine(loadouts.get(f"{index[c['id']]}:{i}", []))
            if fav and l.get("favored") != fav:
                l["favored"] = fav
                changed = True
        if changed:
            f.write_text(json.dumps(c, indent=2, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n")
            print(f"{f.name}: favored {[l.get('favored') for l in c['loadouts']]}")


if __name__ == "__main__":
    main()
