"""Rebuild the card_relations table (the trunk's Related slideout) from the cards' effects.

    python tools/cards/relations.py [--db assets/data/cards/cards.db]

For every card S, the cards related to S, each under the most specific way
it relates ("link"), in this order:

    name         names S (an effect picks S by id, S is a Fusion material,
                 "treated as" S), or S's own effect names it
    archetype    picks cards whose name has a word S's name has
    race         picks S's Monster Type (Yami: Spellcaster)
    attribute    picks S's Attribute (Mystic Plasma Zone: DARK)
    level        picks S's Level (Tribute Doll: Level 7)
    normal       picks Normal Monsters (Dust Barrier)
    kind         picks S's Spell/Trap kind (Terraforming: Field Spell)
    spell_trap   counts or uses your Spells and Traps (Mage Power)
    any_spell    picks any Spell (Magician of Faith)
    any_trap     picks any Trap (Mask of Darkness)
    any_monster  equips or boosts any monster (Axe of Despair)

Only effects that help S count for the broad links (from race down): an
effect aimed at the opponent's cards, or one that destroys/banishes what
it picks, isn't "related" just because it can hit S. `rank` orders cards
inside a link, more constrained picks first. `match` holds the words in
the related card's text that made the match, '|'-separated, for the UI to
light up.

Hand fixes go in tools/cards/sql/relations.sql, applied after the rebuild.
Run this after adding a set (after its effects SQL).
"""
import argparse
import json
import re
import sqlite3
from pathlib import Path

from migrate import ROOT, migrate

LINKS = ["name", "archetype", "race", "attribute", "level", "normal", "kind", "spell_trap", "any_spell", "any_trap", "any_monster"]

# Keys that narrow which cards a filter picks.
CONSTRAINTS = {"ids", "race", "attribute", "level", "level_min", "level_max", "subtype", "kind", "name_has", "name_contains"}
# Operations that hurt what they pick (a pick by an effect that does these
# isn't support for the picked card).
HARMFUL = {
    "destroy", "banish", "banish_random", "negate", "negate_until_end", "take_control", "return_to_hand", "to_deck",
    "send_to_grave", "change_position", "switch_position", "toggle_position", "set_face_down", "discard", "discard_random",
    "bind", "lock_position", "zero_atk_this_battle", "destroy_after_battle", "doom", "mill", "halve_base_atk", "swap_control",
    "exchange_control", "give_control", "weaken", "no_attack_this_turn", "no_attack_next_turn", "negate_attack", "tie_monster",
}
# Lasting effects that hold back what they pick (Gravity Bind, Jinzo).
HARMFUL_STATICS = {
    "negate", "no_attack", "lock_position", "no_summon", "binds_monster", "negate_targeting", "negate_targeting_spell_traps",
    "negate_flip_effects", "no_position_change", "attack_tax", "destroyed_if", "dies_when_targeted", "unique_on_field",
}
# Operations and statics that make an "any monster" pick worth listing.
BOOSTS = {"equip", "boost_until_end", "field_boost", "boost", "battle_boost", "equip_boost_per_done", "double_base_atk"}
RACE_WORDS = {"winged": "Winged Beast"}


def race_word(r):
    return RACE_WORDS.get(r, r.title())


class Pick:
    """One filter in an effect: what it picks, and the context it's in."""

    def __init__(self, f, ops, statics, chosen, cost, ctx=None):
        self.f = f
        self.ctx = ctx  # the op or static the filter sits in
        self.ops = ops
        self.statics = statics
        self.chosen = chosen  # a `choose` target (the cards the operation acts on)
        self.cost = cost

    def helps(self):
        if self.f.get("controller") == "opponent" or self.cost:
            return False
        if self.ctx in HARMFUL or self.ctx in HARMFUL_STATICS:
            return False
        # Picked by a boost itself (Yami's Spellcasters): its own figures
        # decide (weakening ones never get here), not the rest of the effect.
        if self.ctx in BOOSTS:
            return True
        # An effect that destroys, negates… what it looks at, unless it only
        # looks at your own cards (Dark Magic Attack: "if you control").
        if self.f.get("controller") != "you" and self.ops & HARMFUL:
            return False
        return True

    def boosts(self):
        return bool((self.ops | self.statics) & BOOSTS)


def subtypes(c):
    return set(json.loads(c["subtypes"]))


def picks(effect):
    """Every filter-like object in one effect, with its context."""
    ops = set()
    statics = set()
    out = []

    def scan(v):
        if isinstance(v, dict):
            name = v.get("op") or v.get("static")
            # A boost with no positive figure weakens (Demotion, Germ Infection).
            if name in BOOSTS and v.get("atk", 0) <= 0 and v.get("def", 0) <= 0:
                name = "weaken"
            if "op" in v:
                ops.add(name)
            elif "static" in v:
                statics.add(name)
            for x in v.values():
                scan(x)
        elif isinstance(v, list):
            for x in v:
                scan(x)

    scan(effect)

    def walk(v, chosen=False, cost=False, ctx=None):
        if isinstance(v, dict):
            is_filter = "zone" in v or CONSTRAINTS & v.keys() or "races" in v or "attributes" in v
            # A boost with no positive figure weakens what it picks (Yami's
            # Fairies, Demotion).
            boost = v.get("op") in BOOSTS or v.get("static") in BOOSTS
            if boost and v.get("atk", 0) <= 0 and v.get("def", 0) <= 0:
                return
            # "While you control no …" (Theban Nightmare) wants none of them.
            if "if" in v and v.get("max") == 0:
                return
            ctx = v.get("op") or v.get("static") or ctx
            if is_filter and not ("op" in v or "static" in v):
                out.append(Pick(v, ops, statics, chosen, cost, ctx))
            for k, x in v.items():
                if k == "choose":
                    for ch in x:
                        walk(ch.get("filter", {}), chosen=True, cost=str(ch.get("name", "")).startswith("cost"), ctx=ctx)
                elif k in ("races", "attributes") and isinstance(x, list):
                    key = "race" if k == "races" else "attribute"
                    for r in x:
                        out.append(Pick({key: r}, ops, statics, False, False, ctx))
                elif k == "cost":
                    walk(x, cost=True, ctx=ctx)
                else:
                    walk(x, chosen, cost, ctx)
        elif isinstance(v, list):
            for x in v:
                walk(x, chosen, cost, ctx)

    walk(effect)
    return out


def named_ids(effect):
    """Card ids an effect names anywhere (ids lists, `id` keys, materials)."""
    out = set()

    def walk(v):
        if isinstance(v, dict):
            for k, x in v.items():
                if k in ("ids", "not_equipped_with") and isinstance(x, list):
                    out.update(i for i in x if isinstance(i, int))
                elif k == "id" and isinstance(x, int):
                    out.add(x)
                else:
                    walk(x)
        elif isinstance(v, list):
            for x in v:
                walk(x)

    walk(effect)
    return out


def matches(p, s):
    """The link under which pick `p` (by another card) picks card `s`, else None."""
    f = p.f
    if f.get("ids"):
        return None  # names are handled by named_ids
    kind = f.get("kind")
    sub = f.get("subtype")
    st = subtypes(s)
    if s["kind"] == "monster":
        if kind and kind != "monster":
            return None
        zones = f.get("zone") or []
        if zones and not set(zones) & {"monster", "hand", "deck", "grave", "banished"}:
            return None
        race, attr = f.get("race"), f.get("attribute")
        if race and race != s["race"] or attr and attr != s["attribute"]:
            return None
        if f.get("race_not") == s["race"]:
            return None
        lv = s["level"]
        if f.get("level") is not None and f["level"] != lv:
            return None
        if f.get("level_min") is not None and lv < f["level_min"]:
            return None
        if f.get("level_max") is not None and lv > f["level_max"]:
            return None
        if sub and sub not in st:
            return None
        if f.get("subtype_not") and f["subtype_not"] in st:
            return None
        name = (f.get("name_has") or f.get("name_contains") or "")
        if name:
            return "archetype" if name.lower() in s["name"].lower() else None
        if not p.helps():
            return None
        if race:
            return "race"
        if attr:
            return "attribute"
        if f.get("level") is not None or f.get("level_min") is not None:
            return "level"
        if sub == "normal":
            return "normal"
        if not sub and p.boosts() and (not zones or "monster" in zones):
            return "any_monster"
        return None
    # Spells and Traps.
    if f.get("race") or f.get("attribute") or any(k.startswith("level") for k in f):
        return None
    if not p.helps():
        return None
    zones = set(f.get("zone") or [])
    if kind and kind != s["kind"]:
        return None
    if f.get("kind_not") == s["kind"]:
        return None
    if sub:
        return "kind" if sub in st else None
    if kind:
        return "any_spell" if kind == "spell" else "any_trap"
    if zones and zones <= {"spell_trap", "field"} and f.get("controller") == "you":
        return "spell_trap"
    return None


def words(link, s, text):
    """The words in `text` that made a `link` match with card `s`."""
    cands = []
    if link == "name":
        cands = [f'"{s["name"]}"', s["name"]]
    elif link == "archetype":
        cands = [s["name"]]
    elif link == "race":
        w = race_word(s["race"])
        cands = [f"{w}-Type", w]
    elif link == "attribute":
        cands = [s["attribute"].upper()]
    elif link == "level":
        m = re.search(r"Level \d+( or (higher|lower|more|less))?", text)
        cands = [m.group(0)] if m else []
    elif link == "normal":
        cands = ["Normal Monsters", "Normal Monster"]
    elif link == "kind":
        sub = next(iter(subtypes(s) - {"normal"}), "")
        label = {"quickplay": "Quick-Play"}.get(sub, sub.title())
        k = s["kind"].title()
        cands = [f"{label} {k} Cards", f"{label} {k} Card", f"{label} {k}", label]
    elif link == "spell_trap":
        cands = ["Spell and Trap Cards", "Spell/Trap Cards", "Spell/Trap Card", "Spells/Traps", "Spell/Trap", "Spells and Traps"]
    elif link == "any_spell":
        cands = ["Spell Cards", "Spell Card", "Spells", "Spell"]
    elif link == "any_trap":
        cands = ["Trap Cards", "Trap Card", "Traps", "Trap"]
    elif link == "any_monster":
        cands = ["equipped monster", "monsters", "monster"]
    for c in cands:
        if c in text:
            return c
    return None


def param(link, s):
    return {
        "name": s["name"],
        "archetype": s["name"],
        "race": s["race"],
        "attribute": s["attribute"],
        "level": str(s["level"]),
        "kind": next(iter(subtypes(s) - {"normal"}), None),
    }.get(link)


def build(db):
    db.row_factory = sqlite3.Row
    cards = {r["id"]: dict(r) for r in db.execute("SELECT id, name, kind, subtypes, attribute, race, level, text, effects FROM cards")}
    cards = {i: c for i, c in cards.items() if "token" not in subtypes(c)}
    effects = {i: json.loads(c["effects"]) for i, c in cards.items()}
    pick_list = {i: [p for e in effs for p in picks(e)] for i, effs in effects.items()}
    names = {i: set().union(*(named_ids(e) for e in effs)) if effs else set() for i, effs in effects.items()}
    # Cards that share a name (Dark Magician's two prints) count as one.
    by_name = {}
    for i, c in cards.items():
        by_name.setdefault(c["name"], set()).add(i)

    rows = []
    for sid, s in cards.items():
        same = by_name[s["name"]]
        best = {}  # related id -> (link index, rank)
        for xid, x in cards.items():
            if xid in same:
                continue
            # Either names the other: by id, as a material, "treated as".
            if names[xid] & same or names[sid] & by_name[x["name"]]:
                best[xid] = (0, 0)
                continue
            found = None
            for p in pick_list[xid]:
                link = matches(p, s)
                if link is None:
                    continue
                k = LINKS.index(link)
                rank = -len(CONSTRAINTS & p.f.keys())
                if found is None or (k, rank) < found:
                    found = (k, rank)
            if found:
                best[xid] = found
        for xid, (k, rank) in best.items():
            link = LINKS[k]
            w = words(link, s, cards[xid]["text"])
            rows.append((sid, xid, link, param(link, s), rank, w))

    db.execute("DELETE FROM card_relations")
    db.executemany("INSERT INTO card_relations (card_id, related_id, link, param, rank, match) VALUES (?, ?, ?, ?, ?, ?)", rows)
    return len(rows)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--db", type=Path, default=ROOT / "assets" / "data" / "cards" / "cards.db")
    args = ap.parse_args()
    with sqlite3.connect(args.db) as db:
        migrate(db)
        n = build(db)
        fixes = ROOT / "tools" / "cards" / "sql" / "relations.sql"
        if fixes.exists():
            db.executescript(fixes.read_text(encoding="utf-8"))
        total = db.execute("SELECT COUNT(*) FROM card_relations").fetchone()[0]
    print(f"{n} relations derived, {total} after hand fixes, in {args.db}")


if __name__ == "__main__":
    main()
