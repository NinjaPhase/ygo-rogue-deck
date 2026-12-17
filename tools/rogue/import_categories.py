"""Import ygo-rogue-duelist's (CC0) shop categories.

After each duel upstream lets the player steer the next shop towards one
category (shop_rewards.py: LABELS, reward_keys, matches, focus_weight,
deck_weighted_slots, CATEGORY_TIERS / CATEGORY_RELICS). This script reads
that module's tables without running it (import_weights.Eval), works out
each category's cards from upstream's own card records (data/era-cards.json,
the same text upstream matches against) for the cards in our cards.db, and
writes assets/data/rogue/categories.json:

- "categories", in upstream's offer order (sorted keys): id, label, offer
  weight (DIVINE 0.12), the cards it holds, the cards that weigh more or less
  on its shelf ("focus": archetype core x6..x14, Type/Attribute support x1.5,
  weak Normal Monsters x0.5), how much of its shelf follows the Deck
  ("deck_share"), whether its Deck weighting is broad (Types, Attributes) or
  an archetype's, the cards one of which its shelf always shows ("guarantee":
  Exodia's pieces, Spirit and Union monsters) and its sigils in tiers.
- "retired": old keys and what they became (upstream's RETIRED_THEMES and
  our own earlier guidance card types), so old saves keep a category.

The matching rules below are upstream's (shop_rewards.matches and the
helpers it calls), trimmed of what we don't have (randomized cards, mods).
Run it again after new cards or sigils.

Usage (from the repo root):
    python tools/rogue/import_categories.py [--src CLONE] [--commit SHA]
"""

import argparse
import ast
import functools
import json
import re
import sqlite3
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from import_character_pack import REPO, raw  # noqa: E402
from import_weights import COMMIT, DB, RELICS, ROGUE, ROOT, TIERS, Eval  # noqa: E402

OUT = ROGUE / "categories.json"

# Our earlier guidance card types (assets/data/rogue/boosts/*.json), for
# saves that still name one.
LOCAL_RETIRED = {
    "warrior": "Warrior", "dragon": "Dragon", "spellcaster": "Spellcaster", "beast": "Beast",
    "fiend": "Fiend", "aqua": "Aqua", "insect_plant": "Insect", "machine": "Machine",
    "winged": "Winged Beast", "thunder_pyro": "Thunder", "yugi": "darkmagician", "kaiba": "blueeyes",
}
# relic_affinity.ARCHETYPE_CATEGORIES: their Deck weighting uses the
# archetype ceiling.
ARCHETYPES = {"amazoness", "archfiend", "darkmagician", "darkscorpion", "exodia", "gravekeeper", "guardian",
              "harpie", "toon", "blueeyes", "chaos", "ninja", "ojama", "lv"}


class Module(Eval):
    """Eval, plus the statements shop_rewards.py builds its tables with:
    `X[k] = v`, `X |= v`, `X -= v`, `X.update(v)` and a `for` loop of
    `X.pop(k, None)`."""

    def ev(self, n, local=None):
        local = local or {}
        if isinstance(n, ast.BinOp) and isinstance(n.op, ast.Add):
            return self.ev(n.left, local) + self.ev(n.right, local)
        if isinstance(n, ast.BinOp) and isinstance(n.op, ast.Sub):
            return self.ev(n.left, local) - self.ev(n.right, local)
        if isinstance(n, ast.BoolOp):
            vals = (self.ev(v, local) for v in n.values)
            return all(vals) if isinstance(n.op, ast.And) else any(vals)
        if isinstance(n, ast.Compare) and len(n.ops) == 1:
            a, b = self.ev(n.left, local), self.ev(n.comparators[0], local)
            op = type(n.ops[0])
            ops = {ast.In: lambda: a in b, ast.NotIn: lambda: a not in b, ast.Eq: lambda: a == b, ast.NotEq: lambda: a != b}
            return ops[op]()
        if isinstance(n, ast.Attribute) and isinstance(n.value, ast.Name) and n.value.id in self.env:
            return getattr(self.env[n.value.id], n.attr)
        return super().ev(n, local)

    def run(self, names):
        for node in self.tree.body:
            try:
                self.statement(node, names)
            except Exception:
                continue
        return self.env

    def statement(self, node, names):
        if isinstance(node, ast.Assign) and len(node.targets) == 1 and isinstance(node.targets[0], ast.Subscript):
            t = node.targets[0]
            if isinstance(t.value, ast.Name) and t.value.id in names:
                self.env[t.value.id][self.ev(t.slice)] = self.ev(node.value)
        elif isinstance(node, ast.Assign):
            # One statement at a time, through Eval's own.
            Eval.run(self._one(node), names)
        elif isinstance(node, ast.AugAssign) and isinstance(node.target, ast.Name) and node.target.id in names:
            cur, val = self.env[node.target.id], self.ev(node.value)
            if isinstance(node.op, ast.BitOr):
                self.env[node.target.id] = set(cur) | set(val)
            elif isinstance(node.op, ast.Sub):
                self.env[node.target.id] = set(cur) - set(val)
        elif isinstance(node, ast.Expr) and isinstance(node.value, ast.Call):
            f = node.value.func
            if isinstance(f, ast.Attribute) and isinstance(f.value, ast.Name) and f.value.id in names and f.attr == "update":
                self.env[f.value.id].update(self.ev(node.value.args[0]))
        elif isinstance(node, ast.For) and isinstance(node.target, ast.Name) and len(node.body) == 1:
            call = node.body[0].value if isinstance(node.body[0], ast.Expr) else None
            f = getattr(call, "func", None)
            if isinstance(f, ast.Attribute) and f.attr == "pop" and isinstance(f.value, ast.Name) and f.value.id in names:
                for item in list(self.ev(node.iter)):
                    self.env[f.value.id].pop(item, None)

    def _one(self, node):
        """This evaluator over a tree of just `node`."""
        sub = Module.__new__(Module)
        sub.tree = ast.Module(body=[node], type_ignores=[])
        sub.env = self.env
        return sub


TABLES = {
    "NEGATION", "DRAW", "BURN", "HEAL", "STALL", "PIERCE", "SEARCH", "DESTRUCTION", "SUMMON", "WARRIOR_SUPPORT",
    "OJAMA_SUPPORT", "DM_SUPPORT", "TOON_SUPPORT", "GRAVE_SUPPORT", "DICE", "MAGICIAN_SUPPORT", "FLIP_SUPPORT",
    "MONSTER_REMOVAL", "SPELLTRAP_REMOVAL", "REMOVAL_BOTH", "GREED", "BOOKCASTER", "DEFENSE", "MACHINE_SUPPORT",
    "CHAOS_SUPPORT", "SPIRIT_SUPPORT", "UNION_SUPPORT", "ARCHFIEND_SUPPORT", "RACE_SUPPORT", "ATTR_SUPPORT", "EQUIPTRAP",
    "EXODIA_SET", "CONTROL_EXTRA", "LABELS", "MONSTER_TYPES", "ATTRIBUTES", "DIVINE_SUPPORT", "DIVINE_WEIGHT",
    "FIELD_SUPPORT", "DIRECT_ATTACKS", "RETIRED_THEMES", "NON_REWARD_KEYS", "FUSION_SUPPORT", "STAPLE_TRAPS",
    "STAPLE_SPELLS", "STAPLE_MONSTERS", "NORMAL_RECOVERY", "BOUNCE_EXCLUDE", "DISCARD_EXCLUDE", "GUARDIAN_ARCHETYPE",
    "FOCUS_WEIGHT", "GUARDIAN_FOCUS_WEIGHT", "FOCUS_WEIGHTS", "CORE_WORDS", "CORE_EXTRA", "CORE_SETS", "CORE_EXCLUDE",
    "SUPPORT_WEIGHT", "WEAK_NORMAL_WEIGHT", "STINKERS_PACK", "DECK_WEIGHTED", "PARTLY_DECK_WEIGHTED",
    "SHELF_MONSTER_TYPE", "EXODIA_PIECES", "CATEGORY_RELICS", "CATEGORY_TIERS",
}


class Rules:
    """shop_rewards.matches and its helpers over upstream's tables `t`."""

    def __init__(self, t: dict, guardian_equips: set, weak_normals: set):
        self.t = t
        self.guardian_equips = guardian_equips
        self.weak_normals = weak_normals
        names = sorted(t["MONSTER_TYPES"] + t["ATTRIBUTES"], key=len, reverse=True)
        self.mention = re.compile(r'(?<![A-Za-z-])(' + '|'.join(re.escape(n) for n in names) + r')(?![A-Za-z])')
        self.clauses = re.compile(r'[.;,]|\band\b|\bwhile\b')
        self.harm = re.compile(r'\b(lose|loses|lost|decrease|decreases|decreased|reduce|reduces|halve|halved|halves)\b|\bdestroy(?!ed)|\bdestroy all\b', re.I)
        self.search_re = re.compile(r"from your Deck to your hand|add (?:1|one|up to \w+) [^.]*?from your Deck|take 1 [^.]*from your Deck", re.I)
        self.token_re = re.compile(r'\bTokens?\b')
        self.no_tribute = re.compile(r'cannot be Tributed for a Tribute Summon|cannot be used as a Tribute')
        self.core_keys = frozenset(t["CORE_WORDS"]) | frozenset(t["CORE_EXTRA"])
        self.core_patterns = {k: re.compile(r'\b(?:' + '|'.join(re.escape(w) for w in ws) + r')\b') for k, ws in t["CORE_WORDS"].items()}
        self.core_quoted = {k: re.compile(r'"(?:' + '|'.join(re.escape(w) for w in ws) + r')\b') for k, ws in t["CORE_WORDS"].items()}
        self.supported = functools.lru_cache(maxsize=None)(self._supported)

    def mentioned(self, text):
        return frozenset(m.group(1) for m in self.mention.finditer(text or ''))

    def _supported(self, text):
        good = set()
        for clause in self.clauses.split(text or ''):
            if not self.harm.search(clause) or re.search(r'cannot be destroyed|is not destroyed|are not destroyed', clause, re.I):
                good |= self.mentioned(clause)
        return frozenset(good)

    def retired(self, key):
        return self.t["RETIRED_THEMES"].get(key, key)

    def in_core_set(self, card, key):
        return any((int(x) & 0xfff) == (code & 0xfff) and (int(x) & code) == code
                   for code in self.t["CORE_SETS"].get(key, ()) for x in card.get('data', {}).get('setcodes', []))

    def is_core(self, card, key):
        key = self.retired(key)
        if key not in self.core_keys:
            return False
        name = card['name']
        if name in self.t["CORE_EXCLUDE"].get(key, ()):
            return False
        if name in self.t["CORE_EXTRA"].get(key, ()):
            return True
        if key == 'guardian':
            return name in self.guardian_equips
        if key == 'toon' and card['data']['type'] & 1 and card['data']['type'] & 0x400000:
            return True
        if key in self.core_patterns:
            return bool(self.core_patterns[key].search(name) or self.core_quoted[key].search(card.get('desc') or '') or self.in_core_set(card, key))
        return False

    def supports(self, card, key):
        t = self.t
        if key not in t["MONSTER_TYPES"] and key not in t["ATTRIBUTES"]:
            return False
        name = card['name']
        return (key in self.supported(card.get('desc')) or name in t["RACE_SUPPORT"].get(key, ())
                or name in t["ATTR_SUPPORT"].get(key, ()) or (key == 'DIVINE' and name in t["DIVINE_SUPPORT"]))

    def weak_normal(self, card):
        ty = card['data']['type']
        return bool(ty & 1 and ty & 16) and card.get('id') in self.weak_normals

    def focus_weight(self, card, key):
        t = self.t
        key = self.retired(key)
        weight = t["FOCUS_WEIGHTS"].get(key, t["FOCUS_WEIGHT"]) if self.is_core(card, key) else 1.0
        if self.supports(card, key):
            weight *= t["SUPPORT_WEIGHT"]
        if key != 'normal' and self.weak_normal(card):
            weight *= t["WEAK_NORMAL_WEIGHT"]
        return weight

    def deck_share(self, key):
        """deck_weighted_slots as a share of the shelf."""
        key = self.retired(key)
        if key in self.t["PARTLY_DECK_WEIGHTED"]:
            return self.t["PARTLY_DECK_WEIGHTED"][key] / 5
        return 1.0 if key in self.t["DECK_WEIGHTED"] else 0.0

    @staticmethod
    def archetype_matches(key, c):
        """archetype_relics.matches for the two keys matches() uses."""
        n = c['name']
        typ = c['data']['type']
        if key == 'ninja_scroll':
            return (bool(typ & 1) and 'Ninja' in n) or n.startswith('Ninjitsu Art') or n == 'Fuhma Shuriken'
        if key == 'evolution_tablet':
            return (bool(typ & 1) and bool(re.search(r' LV[0-9]+$', n))) or n in {'Level Up!', 'The Graveyard in the Fourth Dimension', "Horus' Servant"}
        raise KeyError(key)

    def matches(self, card, key):
        T = self.t
        key = self.retired(key)
        t = card['data']['type']
        name = card['name']
        desc = card.get('desc') or ''
        low = desc.lower()
        if key in self.core_keys and self.is_core(card, key):
            return True
        if key in T["ATTRIBUTES"]:
            if key == 'DIVINE' and name in T["DIVINE_SUPPORT"]:
                return True
            return (bool(t & 1) and card['attribute'] == key) or key in self.supported(card.get('desc'))
        if key == 'normal':
            return bool(t & 1 and t & 16)
        if key == 'effect':
            return bool(t & 1 and t & 32)
        if key == 'flip':
            return bool(t & 1 and t & 0x200000)
        if key == 'spell':
            return bool(t & 2) and not bool(t & 0x80)
        if key == 'trap':
            return bool(t & 4)
        if key in ('staple_trap', 'staple_spell', 'staple_monster'):
            return name in {'staple_trap': T["STAPLE_TRAPS"], 'staple_spell': T["STAPLE_SPELLS"], 'staple_monster': T["STAPLE_MONSTERS"]}[key]
        if key == 'lv':
            return self.archetype_matches('evolution_tablet', card)
        if key == 'ninja':
            return self.archetype_matches('ninja_scroll', card)
        if key == 'tribute':
            return 'Monarch' in name or ('Tribute Summon' in desc and not self.no_tribute.search(desc))
        if key == 'spell_counter':
            return 'Spell Counter' in desc
        if key == 'token':
            return bool(self.token_re.search(desc))
        if key == 'search':
            return bool(self.search_re.search(desc)) or name in ('Painful Choice', 'Different Dimension Capsule')
        if key == 'blueeyes':
            return name in T["RACE_SUPPORT"]['Dragon']
        if key == 'chaos':
            return name in T["CHAOS_SUPPORT"]
        if key == 'ojama':
            return name in T["OJAMA_SUPPORT"]
        if key == 'quick_counter':
            return bool((t & 2 and t & 0x10000) or (t & 4 and t & 0x100000))
        if key == 'continuous':
            return bool(t & 6 and t & 0x20000)
        if key == 'ritual':
            return bool(t & 0x80 and t & 3)
        if key == 'toon':
            return bool(t & 1 and t & 0x400000) or name in T["TOON_SUPPORT"]
        if key == 'amazoness':
            return 'amazoness' in name.lower() or name in T["WARRIOR_SUPPORT"]
        if key == 'negation':
            return bool(t & 4 and t & 0x100000) or name in T["NEGATION"] or name in ('Dark Balter the Terrible', 'Ryu Senshi')
        if key == 'destruction':
            return name in T["DESTRUCTION"] or 'destroy' in low
        if key == 'graveyard':
            return 'graveyard' in low or 'GY' in desc
        if key == 'bounce':
            return 'return' in low and 'hand' in low and name not in T["BOUNCE_EXCLUDE"]
        if key == 'banish':
            return 'remove from play' in low or 'removed from play' in low or 'banish' in low or 'remove from the game' in low or 'removed from the game' in low
        if key == 'discard':
            return 'discard' in low and name not in T["DISCARD_EXCLUDE"]
        if key == 'control':
            if name in T["CONTROL_EXTRA"]:
                return True
            return 'control' in low and any(w in low for w in (
                'take control', 'takes control', 'gain control', 'switch control', 'switches control', 'change control',
                'shifts to your opponent', 'returns to the owner', 'return control'))
        if key == 'summon':
            return name in T["SUMMON"]
        level = card.get('level') or 0
        if key == 'lowlevel':
            return bool(t & 1) and level <= 2
        if key == 'midlevel':
            return bool(t & 1) and 3 <= level <= 4
        if key == 'highlevel':
            return bool(t & 1) and 5 <= level <= 6
        if key == 'toplevel':
            return bool(t & 1) and level >= 7
        if key == 'spirit':
            return (bool(t & 1) and 'spirit' in (card.get('type') or '').lower()) or name in T["SPIRIT_SUPPORT"]
        if key == 'union':
            return (bool(t & 1) and 'union' in (card.get('type') or '').lower()) or name in T["UNION_SUPPORT"]
        if key == 'fusion':
            return bool(t & 0x40) or name in T["FUSION_SUPPORT"]
        if key == 'equip':
            return bool(t & 0x40000) or name in T["EQUIPTRAP"]
        if key == 'direct':
            return name in T["DIRECT_ATTACKS"] or name in T["PIERCE"] or 'piercing' in low
        if key == 'field':
            return bool(t & 2 and t & 0x80000) or name in T["FIELD_SUPPORT"]
        if key == 'draw':
            return name in T["DRAW"]
        if key == 'burn':
            return name in T["BURN"]
        if key == 'heal':
            return name in T["HEAL"]
        if key == 'stall':
            return name in T["STALL"]
        if key == 'archfiend':
            return 'archfiend' in name.lower() or name in T["ARCHFIEND_SUPPORT"]
        if key == 'harpie':
            return 'harpie' in name.lower() or (bool(t & 1) and card.get('race') == 'Winged Beast')
        if key == 'exodia':
            return name in T["EXODIA_SET"] or name in T["DRAW"] or name in T["NORMAL_RECOVERY"]
        if key == 'gravekeeper':
            return 'gravekeeper' in name.lower() or name in T["GRAVE_SUPPORT"]
        if key == 'guardian':
            return 'guardian' in name.lower() or name in ('Shine Palace', 'Backup Soldier') or name in self.guardian_equips
        if key == 'jar':
            return 'jar' in name.lower() or 'pot' in name.lower() or name in T["FLIP_SUPPORT"] or name in T["DRAW"] or name in T["GREED"]
        if key == 'monster_removal':
            return name in T["MONSTER_REMOVAL"] or name in T["REMOVAL_BOTH"]
        if key == 'spelltrap_removal':
            return name in T["SPELLTRAP_REMOVAL"] or name in T["REMOVAL_BOTH"]
        if key == 'darkmagician':
            return 'dark magician' in name.lower() or name in T["DM_SUPPORT"]
        if key == 'darkscorpion':
            return 'dark scorpion' in name.lower() or name == 'Don Zaloog' or name in T["WARRIOR_SUPPORT"]
        if name in T["RACE_SUPPORT"].get(key, ()):
            return True
        if name in T["ATTR_SUPPORT"].get(key, ()):
            return True
        if key == 'gambling':
            return any(w in low for w in ('six-sided die', 'toss a coin', 'coin toss', 'roll a die', 'die roll', 'heads or tails'))
        return (bool(t & 1) and card.get('race', '').casefold() == key.casefold()) or key in self.supported(card.get('desc'))


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--src", type=Path, help="a local ygo-rogue-duelist checkout (at --commit)")
    ap.add_argument("--commit", default=COMMIT)
    args = ap.parse_args()

    def text(path: str) -> str:
        if args.src:
            return (args.src / path).read_text(encoding="utf-8")
        return raw(args.commit, path).decode("utf-8")

    t = Module(text("shop_rewards.py")).run(TABLES)
    missing = sorted(TABLES - set(t))
    if missing:
        sys.exit(f"shop_rewards.py: could not read {missing}")
    guardian_equips = Eval(text("archetype_relics.py")).run({"GUARDIAN_EQUIPS"})["GUARDIAN_EQUIPS"]
    stinkers = next(p for p in json.loads(text("data/packs.json")) if p.get("id") == t["STINKERS_PACK"])
    rules = Rules(t, set(guardian_equips), set(stinkers.get("common", [])) | set(stinkers.get("rare", [])))

    # Our cards, as upstream's records (by id, else by name).
    con = sqlite3.connect(DB)
    ours = {r[0]: r[1] for r in con.execute("SELECT id, name FROM cards")}
    con.close()
    era = json.loads(text("data/era-cards.json"))
    by_id = {c["id"]: c for c in era}
    by_name = {}
    for c in era:
        by_name.setdefault(c["name"], c)
    cards = []
    for cid, name in sorted(ours.items()):
        c = by_id.get(cid) or by_name.get(name)
        if c:
            cards.append(dict(c, id=cid))

    # Sigils: upstream relic -> our sigil, by name.
    relics = json.loads(RELICS.read_text(encoding="utf-8"))["relics"]
    sigils = [s for f in sorted((ROGUE / "sigils").glob("*.json")) for s in json.loads(f.read_text(encoding="utf-8"))]
    sigil_by_name = {s["name"]: s["id"] for s in sigils}
    sid = {key: sigil_by_name[r["name"]] for key, r in relics.items() if r.get("name") in sigil_by_name}

    def tiers(key):
        out = {}
        for name, group in zip(TIERS, t["CATEGORY_TIERS"].get(key, ((), (), ()))):
            for r in group:
                out.setdefault(r, name)
        for r in t["CATEGORY_RELICS"].get(key, ()):
            out.setdefault(r, "strong")
        mine = {sid[r]: x for r, x in out.items() if r in sid}
        return {x: sorted(s for s, y in mine.items() if y == x) for x in TIERS}

    exodia = [c["id"] for c in cards if c["name"] in t["EXODIA_PIECES"]]
    categories = []
    for key in sorted(t["LABELS"]):
        if key in t["NON_REWARD_KEYS"]:
            continue
        pool = [c for c in cards if rules.matches(c, key)]
        focus = {}
        for c in pool:
            w = rules.focus_weight(c, key)
            if w != 1.0:
                focus[str(c["id"])] = round(w, 4)
        entry = {"id": key, "name": t["LABELS"][key]}
        if key == "DIVINE":
            entry["weight"] = t["DIVINE_WEIGHT"]
        share = rules.deck_share(key)
        if share:
            entry["deck_share"] = share
        if key in t["MONSTER_TYPES"] or key in t["ATTRIBUTES"]:
            entry["broad"] = True
        if key in ARCHETYPES:
            entry["archetype"] = True
        if key == "exodia":
            entry["guarantee"] = {"cards": exodia, "slot": "first"}
        elif key in t["SHELF_MONSTER_TYPE"]:
            bit = t["SHELF_MONSTER_TYPE"][key]
            kind = [c["id"] for c in cards if c["data"]["type"] & 1 and c["data"]["type"] & bit]
            entry["guarantee"] = {"cards": kind, "slot": "last"}
        entry["sigils"] = tiers(key)
        entry["cards"] = [c["id"] for c in pool]
        if focus:
            entry["focus"] = focus
        categories.append(entry)

    retired = dict(LOCAL_RETIRED)
    retired.update(t["RETIRED_THEMES"])
    keys = {c["id"] for c in categories}
    bad = {k: v for k, v in retired.items() if v not in keys}
    if bad:
        sys.exit(f"retired keys lead nowhere: {bad}")

    out = {
        "_source": {"repo": REPO, "commit": args.commit,
                    "note": "Generated by tools/rogue/import_categories.py; see docs/rogue/OFFER_WEIGHTS.md."},
        "retired": dict(sorted(retired.items())),
        "categories": categories,
    }
    OUT.write_text(json.dumps(out, indent=1, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n")
    empty = [c["id"] for c in categories if not c["cards"]]
    print(f"{OUT.relative_to(ROOT)}: {len(categories)} categories from {len(cards)} of our {len(ours)} cards"
          + (f"; empty: {empty}" if empty else ""))
    for c in categories:
        print(f"  {c['id']:18} {len(c['cards']):4} cards  {sum(len(v) for v in c['sigils'].values()):2} sigils  {c['name']}")


if __name__ == "__main__":
    main()
