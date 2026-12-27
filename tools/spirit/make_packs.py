"""Make the halves Spirit Mode's packs are built from (docs/spirit/PACKS.md).

    python tools/spirit/make_packs.py make    # draft them all from pack_recipes.py
    python tools/spirit/make_packs.py make armory veto   # only these halves
    python tools/spirit/make_packs.py check   # the rules every half keeps
    python tools/spirit/make_packs.py shop weevil        # what Pack 2 would be for a Deck
    python tools/spirit/make_packs.py page    # docs/spirit/packs.html and starting_packs.html

`make` writes assets/data/spirit/packs.json, the same for the same recipes and
cards, and says what changed. With it:
    --try      only say what would change
    --reroll   other cards beyond the 60 and another share for the halves named
Once the packs are settled, set `"fixed": true` there: `make` then only does
halves it is given by name. `make` needs scipy; the rest doesn't.
"""
import hashlib
import json
import math
import random
import re
import sqlite3
import sys
from collections import Counter, defaultdict
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import pack_recipes as recipes  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "assets/data/spirit/packs.json"
PAGE = ROOT / "docs/spirit/packs.html"
FOLLOW = ROOT / "core/tests/spirit_follow.json"
START_PAGE = ROOT / "docs/spirit/starting_packs.html"
SIZE, SHARE, EXTRAS = 60, 30, 20
PREMIUM_EXTRAS = 6
PLAIN, PLAIN_HIGH = 20, 4  # a Duel Spirit's Normal Monsters; those of Level 5 or 6
STAPLES_EACH = 5  # staple Spells, and as many Traps, in place of half a Duel Spirit's EXTRAS
WOBBLE = 12  # how far from a Spirit's target a staple's rating is drawn
PLAIN_ATK = 1600  # at most, at Level 4 or lower: they thin the pack, not lead it
CORE_WEIGHT = 2.5  # an archetype's own cards against the rest of the half
RARITIES = ["common", "short_print", "rare", "super", "ultra", "secret"]
MONSTERS_PER_TYPE_HALF = 54


ALL_RACES = {"warrior", "fiend", "spellcaster", "machine", "beast", "aqua", "dragon", "fairy", "zombie", "insect", "rock", "winged beast", "plant", "pyro", "thunder", "fish", "dinosaur", "reptile"}


def themed(c):
    """A row of the half's 60: not one of the others put with them."""
    return not (c.get("extra") or c.get("plain") or c.get("staple"))


def noise(*key):
    """0..1, always the same for the same key (Python's hash() isn't)."""
    return int.from_bytes(hashlib.sha256("|".join(map(str, key)).encode()).digest()[:6], "big") / 2**48


class Card:
    def __init__(self, row, rarity):
        self.id, self.name, self.kind, sub, self.attr, race, self.level, self.atk, self.text = row
        self.sub = json.loads(sub)
        self.race = recipes.RACE_AS.get(race, race)
        self.rarity = rarity
        self.words = f"{self.name} {self.text}".lower()
        # The Types its text names (a Normal Monster's says nothing).
        self.types = set() if "normal" in self.sub or self.name in recipes.AGAINST else {t for t in ALL_RACES if re.search(rf"\b{t}s?\b", self.text.lower())}

    monster = property(lambda c: c.kind == "monster")
    premium = property(lambda c: c.rarity not in RARITIES[:2])
    extra_deck = property(lambda c: "fusion" in c.sub)
    # Opens a Duel: the run's packs give up to three of these each.
    starter = property(lambda c: c.monster and c.level <= 4 and not {"fusion", "ritual"} & set(c.sub))
    # As the game counts them (`is_starter`, core/src/rogue/packs.rs).
    opens = property(lambda c: c.starter and c.level > 0 and "cannot be normal summoned" not in c.text.lower())


def load():
    db = sqlite3.connect(f"file:{ROOT.as_posix()}/assets/data/cards/cards.db?mode=ro", uri=True)
    prints = defaultdict(lambda: defaultdict(list))
    for i, r, kind in db.execute("SELECT card_id, rarity, s.kind FROM set_cards c JOIN sets s ON s.code = c.set_code"):
        prints[i][kind == "pack"].append(RARITIES.index(r))
    rows = db.execute("SELECT id,name,kind,subtypes,attribute,race,level,atk,text FROM cards WHERE unimplemented=0 AND era IS NULL ORDER BY id").fetchall()
    cards = []
    for r in rows:
        if "token" in json.loads(r[3]) or r[0] in recipes.SAME_CARD:
            continue
        p = prints[r[0]][True] or prints[r[0]][False] or [0]
        cards.append(Card(r, RARITIES[min(p)]))
    links = defaultdict(set)
    for a, b in db.execute("SELECT card_id, related_id FROM card_relations WHERE link IN ('name','archetype')"):
        links[a].add(b)
        links[b].add(a)
    return cards, links


UNKNOWN = []


def named(cards, names, half):
    """The cards `names` lists, in its order (see pack_recipes)."""
    out = []
    for n in names:
        if n.startswith("~"):
            hit = [c for c in cards if n[1:] in c.sub]
        elif n.startswith("/"):
            hit = [c for c in cards if re.search(n[1:-1], c.name)]
        else:
            hit = [c for c in cards if c.name.lower() == n.lower()]
        if not hit:
            UNKNOWN.append((half, n))
        out += [c for c in hit if c not in out]
    return out


def split_types(count):
    """How many monsters of each of its two types each type half takes: all of
    them, halves as even as they can be."""
    q = {}
    for h, _, pair, _, _ in recipes.TYPES:
        for t in pair:
            q[h, t] = 0
    where = defaultdict(list)
    for h, t in q:
        where[t].append(h)
    total = Counter()

    def cost(h, t):  # of one more monster of `t` in `h`
        other = total[h] - q[h, t]
        return (total[h] - MONSTERS_PER_TYPE_HALF) * 2 + (q[h, t] - other) * 0.2

    for t, hs in where.items():
        for i in range(count[t]):
            h = hs[i % len(hs)]
            q[h, t] += 1
            total[h] += 1
    for _ in range(4000):
        t, a, b = max(((t, a, b) for t, hs in where.items() for a in hs for b in hs if a != b and q[a, t] > 8), key=lambda m: cost(m[1], m[0]) - cost(m[2], m[0]))
        if cost(a, t) - cost(b, t) <= 2.5:
            break
        q[a, t] -= 1
        q[b, t] += 1
        total[a] -= 1
        total[b] += 1
    return q


def best_match(cards, slots, score):
    """Each card to one slot (a half's id, repeated for its room), the sum of
    the scores as high as it can be."""
    import numpy as np
    from scipy.optimize import linear_sum_assignment

    if len(cards) > len(slots):
        sys.exit(f"{len(cards)} cards for {len(slots)} places")
    halves = sorted(set(slots))
    col = {h: np.array([score(c, h) + 0.5 * noise("fit", c.id, h) for c in cards]) for h in halves}
    m = np.stack([col[h] for h in slots], axis=1)
    rows, cols = linear_sum_assignment(m, maximize=True)
    return {cards[r]: slots[c] for r, c in zip(rows, cols)}


def family(name):
    """"Armed Dragon" of "Armed Dragon LV5"; None for any other card."""
    m = re.fullmatch(r"(.+) LV\d+", name)
    return m and m[1]


def fits(c, races=(), attrs=(), words="", max_level=None, normal=False, effect=False):
    """How well a card fills an archetype half."""
    if family(c.name) or "toon" in c.sub:
        return -99  # only by name: useless without the rest of its set
    s = 0.0
    if words and "normal" not in c.sub:
        s += 2 * min(2, len(set(re.findall(words, c.words))))
    if c.monster:
        s += 3 * (c.race in races) + 2 * (c.attr in attrs)
        if max_level:
            s += 4 if c.level <= max_level else -3
        if normal:
            s += 6 * ("normal" in c.sub) + c.atk / 1000
        if effect:
            s += 4 * ("effect" in c.sub)
        s -= 3 * c.extra_deck + 3 * ("ritual" in c.sub) + 2 * ("toon" in c.sub)
        # Worth playing: strong for its Level.
        s += min(2.5, 2 * c.atk / (900 + 250 * c.level))
    elif c.name in recipes.AGAINST or races and c.types - {RACE_WORD.get(r, r) for r in races}:
        s -= 4  # another Type's support
    elif {"ritual"} & set(c.sub):
        s -= 6
    return s


RACE_WORD = {"winged": "winged beast"}


class Half:
    def __init__(self, id, name, kind, about, themes):
        self.id, self.name, self.kind, self.about, self.themes = id, name, kind, about, themes
        self.core, self.home, self.borrowed = [], [], []
        self.draft = False
        self.roll = 0  # times rerolled

    def cards(self):
        return self.core + [c for c in self.home if c not in self.core] + self.borrowed

    def fill(self, pool, score, mix=None, first=()):
        """Borrow up to SIZE: `first`, then the best by `score`, keeping `mix`
        (monsters, Spells, Traps)."""
        have = self.cards()
        for c in first:
            if c not in have and len(have) < SIZE:
                self.borrowed.append(c)
                have.append(c)
        ranked = sorted((c for c in pool if c not in have and "divine-beast" != c.race), key=lambda c: -score(c) - noise("fill", self.id, c.id))
        if mix:
            count = Counter(c.kind for c in have)
            want = dict(zip(("monster", "spell", "trap"), mix))
            for c in ranked:
                if len(have) < SIZE and count[c.kind] < want[c.kind]:
                    count[c.kind] += 1
                    self.borrowed.append(c)
                    have.append(c)
        for c in ranked:
            if len(have) >= SIZE:
                break
            if c not in have:
                self.borrowed.append(c)
                have.append(c)


def bundles(cards, links):
    """`cards` in groups that are only good together: a Ritual Monster and its
    Spell, Exodia's pieces, LV monsters. Named links, at most 6 a group."""
    left, out = list(cards), []
    ids = {c.id: c for c in cards}
    needy = lambda c: {"ritual", "fusion"} & set(c.sub) or re.search(r" LV\d+$|Forbidden One", c.name)
    while left:
        group = [left.pop(0)]
        for c in group:
            for i in sorted(links[c.id]):
                o = ids.get(i)
                if o in left and len(group) < 6 and (needy(c) or needy(o)) and family(c.name) == family(o.name):
                    group.append(o)
                    left.remove(o)
        out.append(group)
    return out


def share(half, links):
    """The half's fixed 30 for when it comes second: whole bundles, with the
    same balance (its own cards, types, rarities) as the 60."""
    cards = half.cards()
    core = set(half.core)
    tags = lambda c: [("core", c in core), ("type", c.race if c.monster and half.kind == "type" else c.kind), ("premium", c.premium), ("starter", c.starter)]
    want = Counter(t for c in cards for t in tags(c))
    groups = bundles(cards, links)
    best = None
    for n in range(300):
        pick = []
        order = list(groups)
        random.Random(f"share {half.id} {n}" + (f" roll {half.roll}" if half.roll else "")).shuffle(order)
        order.sort(key=lambda g: all(c.name != recipes.COVER.get(half.id) for c in g))  # the cover first
        for g in order:
            if len(pick) + len(g) <= SHARE:
                pick += g
        if len(pick) != SHARE:
            continue
        got = Counter(t for c in pick for t in tags(c))
        off = sum((want[t] / 2 - got[t]) ** 2 for t in want)
        if best is None or off < best[0]:
            best = (off, pick)
    return best[1]


RATING = {n: v for names in recipes.STAPLES.values() for n, v in names.items()}


def too_good(name, target):
    """A top staple out of a Spirit's reach (see recipes.TOP)."""
    return RATING.get(name, 0) >= recipes.TOP and RATING[name] > target + WOBBLE


def staples(half, cards, target):
    """STAPLES_EACH Spells and as many Traps, new to the half: for each, a
    rating is drawn, `target` give or take WOBBLE, and the nearest is taken."""
    have, out = {c.name for c in half.cards()}, []
    for kind, rated in recipes.STAPLES.items():
        left = [c for c in named(cards, rated, "staples") if c.name not in have and rated[c.name] <= target + WOBBLE]
        for n in range(STAPLES_EACH):
            aim = target + WOBBLE * (2 * noise("staple", half.id, kind, n, *([half.roll] if half.roll else [])) - 1)
            c = min(left, key=lambda c: (abs(rated[c.name] - aim), c.id))
            left.remove(c)
            out.append(c)
    return out


def alone(c, names):
    """Whether `c` is dead among the cards called `names`: a Spell, a Trap or a
    monster that can't be Normal Summoned, naming only cards that aren't there
    (or, for one that needs them all, any that isn't)."""
    if c.monster and "cannot be normal summoned" not in c.text.lower() or "normal" in c.sub and c.monster:
        return False
    said = {q.rstrip(",.").lower() for q in re.findall(r'"([^"]+)"', c.text)}
    said = {q for q in said if "token" not in q and "counter" not in q and q != c.name.lower()}
    here = [q for q in said if any(q in n.lower() for n in names if n != c.name)]
    return bool(said) and (len(here) < len(said) if c.name in recipes.NEEDS_ALL else not here)


def spread(halves, cards, links, score):
    """The EXTRAS more cards of every half, first half only: those that suit
    it best by `score`, the ones in the fewest halves before the rest. The
    halves take one each in turn, so the cards are shared out. Never one that
    is dead without another card. PREMIUM_EXTRAS of each half's are premium."""
    ok = [c for c in cards if not {"fusion", "ritual", "toon", "union", "divine-beast"} & {*c.sub, c.race} and not re.search(r"Forbidden One|Spirit Message| LV\d+$|Exodia", c.name)]
    seen, room, out = Counter(c.id for h in halves for c in h.cards()), {}, {h.id: [] for h in halves}
    rank, have = {}, {h.id: {c.id for c in h.cards()} for h in halves}
    for h in halves:
        spirit, near = h.kind == "spirit", {c.id for c in h.core or h.home}
        n, premium = (EXTRAS - 2 * STAPLES_EACH, PREMIUM_EXTRAS // 2) if spirit else (EXTRAS, PREMIUM_EXTRAS)
        mix = recipes.MORE[h.kind] if h.kind in recipes.MORE else recipes.MORE["other"]
        traps, spells = round(n * mix[2]), round(n * mix[1])
        room[h.id] = {"monster": n - spells - traps, "spell": spells, "trap": traps, True: premium, False: n - premium}
        # A Spirit's staples are chosen: no better one by chance.
        names = {c.name for c in h.cards()}
        mine = [c for c in ok if c.id not in have[h.id] and not alone(c, names) and not (spirit and (c.name in RATING or c.name.lower() == h.name.lower()))]
        again = [h.roll] if h.roll else []
        rank[h.id] = [(s + 0.8 * noise("more", h.id, c.id, *again), c) for c in mine if (s := score(h, c) + 2 * min(2, len(links[c.id] & near))) > 1.5 or c.monster]
    left = True
    while left:
        left = False
        for h in sorted(halves, key=lambda h: noise("turn", h.id)):
            r = room[h.id]
            can = [(s - 0.4 * min(seen[c.id], 6), c.id, c) for s, c in rank[h.id] if r[c.kind] > 0 and r[c.premium] > 0 and c.id not in have[h.id]]
            if not can and r["spell"] + r["trap"]:  # none left that suits it: monsters
                r["monster"] += r["spell"] + r["trap"]
                r["spell"] = r["trap"] = 0
                left = True
            if can:
                c = max(can)[2]
                r[c.kind] -= 1
                r[c.premium] -= 1
                have[h.id].add(c.id)
                seen[c.id] += 1
                out[h.id].append(c)
                left = True
    return out


def plain(half, cards, races=(), attrs=(), max_level=None):
    """A Duel Spirit's PLAIN common Normal Monsters, so that a pack isn't all
    support: its Type first, then its Attribute, mostly Level 4 or lower."""
    have = {c.id for c in half.cards()}
    ok = [c for c in cards if c.id not in have and "normal" in c.sub and not c.premium and c.level <= (max_level or 6)
          and (c.level > 4 or c.atk <= PLAIN_ATK) and c.name != half.name]
    ok.sort(key=lambda c: (-2 * (c.race in races) - (c.attr in attrs), noise("plain", half.id, c.id)))
    high = [c for c in ok if c.level > 4 and c.race in races][:PLAIN_HIGH]
    low = [c for c in ok if c.level <= 4]
    if len(races) > 1:  # two Types: as many of each
        per = (PLAIN - len(high)) // len(races)
        first = [c for t in races for c in [c for c in low if c.race == t][:per]]
        low = first + [c for c in low if c not in first]
    return high + low[: PLAIN - len(high)]


def make(*args):
    flags, only = {a for a in args if a.startswith("--")}, [a for a in args if not a.startswith("--")]
    if flags - {"--try", "--reroll"}:
        sys.exit(__doc__)
    old = json.loads(OUT.read_text(encoding="utf8")) if OUT.exists() else {"fixed": False, "halves": []}
    was = {h["id"]: h for h in old["halves"]}
    if "--reroll" in flags and not only:
        sys.exit("--reroll needs the halves to reroll")
    if old["fixed"] and not only:
        sys.exit("The packs are fixed: name the halves to make again, or edit assets/data/spirit/packs.json by hand, then `check`.")
    rolls = {i: h.get("roll", 0) + ("--reroll" in flags and i in only) for i, h in was.items()}
    cards, links = load()
    doc = draft(cards, links, rolls)
    if missing := set(only) - {h["id"] for h in doc["halves"]}:
        sys.exit(f"no such half: {', '.join(sorted(missing))}. They are: {' '.join(h['id'] for h in doc['halves'])}")
    if only:
        doc["halves"] = [h if h["id"] in only else was.get(h["id"], h) for h in doc["halves"]]
        doc["fixed"] = old["fixed"]
        moved(doc["halves"], was, {c.id: c for c in cards})
    for half, n in UNKNOWN:
        print(f"  not a card here: {n} ({half})")
    effects(was, doc["halves"], {c.id: c for c in cards})
    if "--try" in flags:
        print("nothing written (--try)")
    else:
        write(doc)


def moved(halves, was, by_id):
    """Stop if remaking only some halves leaves a card with no home, or two."""
    homes = defaultdict(list)
    for h in halves:
        for c in h["cards"]:
            if c.get("home"):
                homes[c["id"]].append(h["id"])
    lost = [i for i in by_id if not homes[i]]
    twice = {i: hs for i, hs in homes.items() if len(hs) > 1}
    if lost or twice:
        rest = sorted({h for hs in twice.values() for h in hs})
        names = ", ".join(by_id[i].name for i in [*twice, *lost][:8])
        sys.exit(f"{len(lost) + len(twice)} cards would change home ({names}...), so other halves must be made too. Name them as well, or `make` them all: {' '.join(rest)}")


def stats(h, by_id):
    """What a half gives as a pure pack, over 1,500 opened."""
    rng, n, t = random.Random("stats"), 1500, Counter()
    theme = {c["id"] for c in h["cards"] if themed(c)}
    own = {c["id"] for c in h["cards"] if c.get("weight")}
    for _ in range(n):
        for c in open_pack(h["cards"], by_id, rng):
            k = by_id[c["id"]]
            t.update({"from the 60": c["id"] in theme, "own cards": c["id"] in own, "Rare+": c["rarity"] not in RARITIES[:2], "monsters": k.monster, "Spells": k.kind == "spell", "Traps": k.kind == "trap"})
    low = [by_id[i].atk for i in theme if by_id[i].starter]
    return {k: v / n for k, v in t.items()} | {"ATK of its Level 4 or lower": sum(low) / max(1, len(low))}


def effects(was, halves, by_id):
    """What changed in each half, and in what its packs give."""
    same = 0
    for h in halves:
        o = was.get(h["id"])
        if o is None:
            print(f"\n{h['name']}: new")
            continue
        if o["cards"] == h["cards"]:
            same += 1
            continue
        print(f"\n{h['name']}")
        name = {c["id"]: c["name"] for x in (o, h) for c in x["cards"]}
        for what, has in (("the 60", themed), ("the share", lambda c: c.get("share")), ("plain", lambda c: c.get("plain")), ("staples", lambda c: c.get("staple")), ("more that suit it", lambda c: c.get("extra"))):
            a, b = ({c["id"] for c in x["cards"] if has(c)} for x in (o, h))
            for sign, ids in (("+", b - a), ("-", a - b)):
                if ids:
                    print(f"  {what} {sign}{len(ids)}: {', '.join(sorted(name[i] for i in ids))}")
        if all(c["id"] in by_id for c in o["cards"]):
            a, b = stats(o, by_id), stats(h, by_id)
            print("  of 9 opened, pure: " + ", ".join(f"{k} {a[k]:.1f} -> {b[k]:.1f}" for k in a if k[:3] != "ATK") + f"; ATK of its Level 4 or lower {a['ATK of its Level 4 or lower']:.0f} -> {b['ATK of its Level 4 or lower']:.0f}")
    print(f"\n{len(halves)} halves, {same} unchanged")


def draft(cards, links, rolls):
    """Every half, from the recipes. `rolls`: how often each was rerolled."""
    halves, taken = {}, set()

    def add(h):
        halves[h.id] = h
        return h

    def claim(h, cs):
        h.core = [c for c in cs if c not in taken]
        taken.update(h.core)

    # 1. Archetypes with a home of their own, Ritual and Fusion.
    for r in recipes.ARCHETYPES:
        h = add(Half(r["id"], r["name"], "archetype", r["about"], []))
        core = named(cards, r["core"], h.id)
        if r.get("borrow"):
            h.core = sorted(core, key=lambda c: noise("core", h.id, c.id))[: r["core_max"]] if "core_max" in r else core[:SIZE]
            h.core = [c for c in h.core if c.name not in r.get("never", ())]
        else:
            claim(h, core[:SIZE])
    r = recipes.RITUAL
    ritual = add(Half(r["id"], r["name"], "archetype", r["about"], []))
    claim(ritual, [c for c in cards if "ritual" in c.sub] + named(cards, r["core"], ritual.id))
    r = recipes.FUSION
    fusion = add(Half(r["id"], r["name"], "archetype", r["about"], []))
    support = named(cards, r["core"], fusion.id)
    made = [c for c in cards if c.extra_deck and c not in taken and c not in support]
    made.sort(key=lambda c: -(c.atk + 400 * ("effect" in c.sub)) - noise("fusion", c.id))
    claim(fusion, support + made[: r["fusions"]])

    # 2. Every other monster to a type half.
    monsters = [c for c in cards if c.monster and c not in taken and c.race]
    quota = split_types(Counter(c.race for c in monsters))
    spec = {}
    for id, name, pair, attrs, words in recipes.TYPES:
        add(Half(id, name, "type", "", list(pair)))
        spec[id] = (pair, attrs, words)
    home = {}
    for _ in range(3):  # again with the last round's neighbours known
        near = {h: {c.id for c, x in home.items() if x == h} for h in spec}
        now = {}
        for t in sorted({c.race for c in monsters}):
            def score(c, h):
                pair, attrs, words = spec[h]
                other = [RACE_WORD.get(x, x) for x in pair if x != t]
                s = 1.5 * (c.attr in attrs) + 1.5 * min(3, len(set(re.findall(words, c.words))))
                s += 2 * any(o in c.types for o in other)
                s += 100 * (recipes.HOME.get(c.name) == h)
                return s + 3 * min(2, len(links[c.id] & near[h]))
            slots = [h for (h, x), n in sorted(quota.items()) if x == t for _ in range(n)]
            now |= best_match([c for c in monsters if c.race == t], slots, score)
        home = now
    for c, h in home.items():
        halves[h].home.append(c)
        taken.add(c)

    # 3. Every other Spell and Trap: its Type's half, or a Spell or Trap half.
    rest = [c for c in cards if not c.monster and c not in taken]
    rules = {}
    for id, name, kind, subs, words in recipes.SPELL_TRAP:
        add(Half(id, name, kind, recipes.ABOUT[id], [kind]))
        rules[id] = (kind, subs, words)

    def st_score(c, h):
        if h in rules:
            kind, subs, words = rules[h]
            if kind != c.kind:
                return -50
            sub = c.sub[0] if c.sub else ""
            return subs.get(sub, 0) + sum(n for w, n in words if re.search(w, c.text.lower()))
        pair = [RACE_WORD.get(x, x) for x in spec[h][0]]
        support = [x for x in pair if x in c.types]
        near = {x.id for x in halves[h].home}
        s = 9 * len(support) / max(1, len(c.types)) + 2 * min(2, len(links[c.id] & near)) if support or links[c.id] & near else -4
        return s + 1.5 * bool(re.search(spec[h][2], c.words))

    slots = [h for h in rules for _ in range(SIZE)] + [h for h in spec for _ in range(max(0, SIZE - len(halves[h].home)))]
    for c, h in best_match(rest, slots, st_score).items():
        halves[h].home.append(c)
        taken.add(c)

    # The Divine-Beasts have no type half: an Egyptian God is Kaiba's or Yugi's.
    for c in cards:
        if c not in taken:
            halves["necrovalley"].core.append(c)
            taken.add(c)

    # 4. Fill to 60 with borrowed cards.
    for h in halves.values():
        if h.id in spec:
            h.fill([c for c in cards if not c.monster], lambda c, h=h: st_score(c, h.id))
        elif h.id in rules:
            h.fill([c for c in cards if c.kind == h.kind], lambda c, h=h: st_score(c, h.id))
    for r in recipes.ARCHETYPES + [recipes.RITUAL, recipes.FUSION] + recipes.SPIRITS:
        if r in recipes.SPIRITS:
            h = add(Half(r["id"], r["name"], "spirit", r["about"], []))
            h.core, h.draft = [c for c in named(cards, [r["name"]] * (h.id not in recipes.NOT_OWN) + [n for n in r["core"] if n != r["name"]], h.id) if not too_good(c.name, r["staples"])][:SIZE], r.get("draft", False)
        h = halves[r["id"]]
        first = named(cards, r["named"], h.id) if r.get("named") else []
        if r is recipes.FUSION:  # the materials its Fusion Monsters name
            mats = Counter(i for c in h.core if c.extra_deck for i in links[c.id])
            first = sorted((c for c in cards if c.id in mats and c.monster and not c.extra_deck), key=lambda c: (-mats[c.id], c.id))
        rule = {k: r[k] for k in ("races", "attrs", "words", "max_level", "normal", "effect") if k in r}
        own = [c for c in cards if c.name.lower() != r["name"].lower() and not ("staples" in r and too_good(c.name, r["staples"]))]
        h.fill(own, lambda c: fits(c, **rule), r["mix"], first)

    doc = {"_note": "The halves Spirit Mode's packs are built from (docs/spirit/PACKS.md). Drafted by tools/spirit/make_packs.py; once `fixed` is true they are only edited by hand. `share`: with the half's 30 when it comes second. `home`: this half is the card's home. `plain`: one of a Duel Spirit's 20 Normal Monsters. `staple`: one of its 10 staple Spells and Traps. `art`: its picture, if not the usual one. `fits` and `shop`: how the shop's second pack follows the Deck. `extra`: one of 20 more cards that suit it (a Duel Spirit's 10), given only when it comes first.",
           "fixed": False, "halves": []}
    recipe = {r["id"]: r for r in recipes.SPIRITS}
    for h in halves.values():
        h.roll = rolls.get(h.id, 0)
        h.sixty, h.share = h.cards(), share(h, links)
        if h.kind == "spirit":
            r = recipe[h.id]
            h.plain = plain(h, cards, **r.get("plain", {k: r[k] for k in ("races", "attrs") if k in r}))
            h.borrowed += h.plain
            h.staples = staples(h, cards, r["staples"])
            h.borrowed += h.staples
    rule = {r["id"]: r for r in recipes.ARCHETYPES + [recipes.RITUAL, recipes.FUSION] + recipes.SPIRITS}

    def suits(h, c):
        """How well a card goes with a half it isn't in."""
        if h.id in rules:
            if c.kind == h.kind:
                return st_score(c, h.id)
            return 4 * len(set(re.findall(recipes.MORE_MONSTERS[h.id], c.text.lower()))) if "normal" not in c.sub else 0
        if h.id in spec:
            pair, attrs, words = spec[h.id]
            if not c.monster:
                return st_score(c, h.id)
            return fits(c, pair, attrs, words)
        r = rule[h.id] | recipes.MORE_LIKE.get(h.id, {})
        return fits(c, **{k: v for k, v in r.items() if k in ("races", "attrs", "words", "max_level", "normal", "effect")})

    more = spread(list(halves.values()), cards, links, suits)
    for h in halves.values():
        sh, core = h.share, set(h.core)
        rows = []
        for c in sorted(h.sixty, key=lambda c: (c not in core, ["monster", "spell", "trap"].index(c.kind), c.race or "", c.name)):
            row = {"id": c.id, "name": c.name, "rarity": c.rarity}
            if c in core and h.kind != "type":
                row["weight"] = CORE_WEIGHT if h.kind in ("archetype", "spirit") and (h.kind == "spirit" or len(core) <= SIZE * 0.75) else 1.5
            if c in sh:
                row["share"] = True
            if c in h.home or (c in core and h.kind != "spirit" and not any(r["id"] == h.id and r.get("borrow") for r in recipes.ARCHETYPES)):
                row["home"] = True
            rows.append(row)
        if h.kind == "spirit":
            rows += [{"id": c.id, "name": c.name, "rarity": c.rarity, "plain": True} for c in h.plain]
            rows += [{"id": c.id, "name": c.name, "rarity": c.rarity, "staple": True} for c in h.staples]
        rows += [{"id": c.id, "name": c.name, "rarity": c.rarity, "extra": True} for c in sorted(more[h.id], key=lambda c: (["monster", "spell", "trap"].index(c.kind), c.race or "", c.name))]
        for row in rows:
            if row["name"] in recipes.SECRET.get(h.id, ()):
                row["rarity"] = "secret"
            if h.kind == "spirit" and row["rarity"] not in RARITIES[:2] and (row["name"] == h.name or row["name"] in recipes.SECRET.get(h.id, ())):
                row["weight"] = row.get("weight", 1) * recipes.CHASE
            if row["id"] in recipes.ART:
                row["art"] = recipes.ART[row["id"]]
        e = {"id": h.id, "name": h.name, "kind": h.kind}
        if h.themes:
            e["themes"] = h.themes
        if h.about:
            e["about"] = h.about
        if h.draft:
            e["draft"] = True
        if h.roll:
            e["roll"] = h.roll
        doc["halves"].append(e | {"cards": rows})
    return doc


def tags(c):
    """What a card says about the Deck it is in."""
    if not c.monster:
        return [f"kind:{c.kind}"] + [f"sub:{s} {c.kind}" for s in c.sub]
    out = [f"race:{c.race}", f"attr:{c.attr}"] + [f"sub:{s}" for s in c.sub if s in ("flip", "union", "spirit", "normal", "ritual", "fusion")]
    return out + ["lv"] * bool(family(c.name)) + ["toon"] * ("toon" in c.sub)


def profiles(halves, cards):
    """For each half a shop's Pack 2 can follow the Deck to: the tags it has
    more of than the game's cards do, and how much each counts."""
    by_id, every = {c.id: c for c in cards}, Counter(t for c in cards for t in tags(c))
    out = {}
    for h in halves:
        if h["kind"] == "spirit":
            continue
        n = Counter(t for c in h["cards"] if themed(c) for t in tags(by_id[c["id"]]))
        w = {t: recipes.TAGS[t.split(":")[0]] * k / SIZE * math.log2(max(1, k / SIZE * len(cards) / every[t])) for t, k in n.items()}
        size = math.sqrt(sum(v * v for v in w.values())) or 1
        w = {t: v / size for t, v in w.items() if v / size > 0.05}
        # (The Attributes' halves and the like are no card's home: those are about just that.)
        loose = h["kind"] == "archetype" and any(c.get("home") for c in h["cards"])
        quiet = lambda t: recipes.DULL if t in recipes.DULL_TAGS else recipes.LOOSE if loose and t[:5] in ("race:", "attr:") else 1
        out[h["id"]] = {t: round(v * quiet(t), 3) for t, v in sorted(w.items())}
    return out


def follow(deck, halves, by_id):
    """The chance of each half as Pack 2's first when it follows `deck` (card
    ids, a copy each)."""
    rule, deck = recipes.SHOP, [by_id[i] for i in deck if i in by_id]
    bodies = {h["id"]: {c["id"] for c in h["cards"] if themed(c)} for h in halves if "fits" in h}
    held = Counter(i for b in bodies.values() for i in b)
    w = {}
    for h in halves:
        if "fits" in h:
            w[h["id"]] = sum(sum(h["fits"].get(t, 0) for t in tags(c)) + (rule["own"] / held[c.id] if c.id in bodies[h["id"]] else 0) for c in deck) ** rule["power"]
    total, most = sum(w.values()), rule["most"] / 100
    if not total:
        return {h: 1 / len(w) for h in w}
    w = {h: v / total for h, v in w.items()}
    top = set()
    while over := {h for h, v in w.items() if v > most + 1e-9}:  # what is over goes to the rest
        top |= over
        rest = sum(v for h, v in w.items() if h not in top)
        if not rest:
            break
        w = {h: most if h in top else v * (1 - most * len(top)) / rest for h, v in w.items()}
    return w


def test_decks(cards):
    """Decks to try the shop with: name -> card ids."""
    names, out = {c.name: c.id for c in cards}, {}
    pick = lambda n, want: [c.id for c in sorted((c for c in cards if want(c)), key=lambda c: noise("deck", c.id))[:n]]
    basics = pick(10, lambda c: c.kind == "spell" and "normal" in c.sub) + pick(6, lambda c: c.kind == "trap")
    lv = [c.id for c in cards if family(c.name) in ("Silent Swordsman", "Mystic Swordsman", "Armed Dragon", "Horus the Black Flame Dragon")]
    out["LV monsters, some Warriors"] = lv + [names["Level Up!"]] * 2 + pick(12, lambda c: c.race == "warrior" and c.starter) + basics
    for t in ("dragon", "zombie", "warrior", "spellcaster", "machine"):
        out[f"{t.title()}s"] = pick(24, lambda c: c.race == t and not c.extra_deck) + basics
    for p in sorted((ROOT / "assets/data/rogue/opponents").glob("*.json")):
        o = json.loads(p.read_text(encoding="utf8"))
        d = max((d for d in o["decks"] if d.get("main")), key=lambda d: d["tier"], default=None)
        if d:
            out[f"{o['name']}: {d['name'].split(' - ')[-1]}" if d.get("name") else o["name"]] = [c["id"] for c in d["main"] for _ in range(c["count"])]
    return out


def shop(*args):
    """What Pack 2 would be for a Deck: the test Decks, or those `args` name."""
    halves, (cards, _) = json.loads(OUT.read_text(encoding="utf8"))["halves"], load()
    by_id, name = {c.id: c for c in cards}, {h["id"]: h["name"] for h in halves}
    print(f"Pack 2 follows the Deck {', '.join(map(str, recipes.SHOP['follow']))}% of the time after Duels 1 to 8. When it does:")
    for deck, ids in test_decks(cards).items():
        if not args or any(a.lower() in deck.lower() for a in args):
            w = sorted(follow(ids, halves, by_id).items(), key=lambda x: -x[1])
            print(f"  {deck[:46]:46}  {', '.join(f'{name[h]} {v:.0%}' for h, v in w[:6])}")


def write(doc):
    """One card a line, so a change to a pack reads well in a diff."""
    cards, _ = load()
    fits = profiles(doc["halves"], cards)
    doc["shop"] = recipes.SHOP
    for i, h in enumerate(doc["halves"]):
        h.pop("fits", None)
        if h["id"] in fits:  # before the long list of cards
            doc["halves"][i] = {**{k: v for k, v in h.items() if k != "cards"}, "fits": fits[h["id"]], "cards": h["cards"]}
    j = lambda x: json.dumps(x, ensure_ascii=False)
    out = [f'{{"_note": {j(doc["_note"])},\n"fixed": {j(doc["fixed"])},\n"shop": {j(doc["shop"])},\n"halves": [']
    blocks = []
    for h in doc["halves"]:
        head = ", ".join(f"{j(k)}: {j(v)}" for k, v in h.items() if k != "cards")
        blocks.append("{" + head + ', "cards": [\n  ' + ",\n  ".join(j(c) for c in h["cards"]) + "\n]}")
    OUT.write_text(out[0] + "\n" + ",\n".join(blocks) + "\n]}\n", encoding="utf8", newline="\n")
    # What `follow` gives for some Decks, which the game's own must match.
    decks, by_id = list(test_decks(cards).values())[::8], {c.id: c for c in cards}
    FOLLOW.write_text("[\n" + ",\n".join(j({"deck": d, "chances": follow(d, doc["halves"], by_id)}) for d in decks) + "\n]\n", encoding="utf8", newline="\n")


def check():
    doc = json.loads(OUT.read_text(encoding="utf8"))
    cards, _ = load()
    by_id, bad, homes = {c.id: c for c in cards}, [], Counter()
    print(f"{'half':32}{'kind':10} mon  sp  tr  premium starters home  avg ATK (Lv4-)")
    for h in doc["halves"]:
        body = [c for c in h["cards"] if themed(c)]
        dull = [by_id[c["id"]] for c in h["cards"] if c.get("plain")]
        if len(dull) != PLAIN * (h["kind"] == "spirit") or any("normal" not in c.sub or c.premium for c in dull):
            bad.append(f"{h['id']}: {len(dull)} Normal Monsters, or one that isn't common")
        more = [c for c in h["cards"] if c.get("extra")]
        ids = [c["id"] for c in h["cards"]]
        sh = [c for c in body if c.get("share")]
        spirit = h["kind"] == "spirit"
        basics = Counter(by_id[c["id"]].kind for c in h["cards"] if c.get("staple"))
        if basics != (Counter(spell=STAPLES_EACH, trap=STAPLES_EACH) if spirit else Counter()):
            bad.append(f"{h['id']}: staples {dict(basics)}")
        if (len(body), len(sh), len(more)) != (SIZE, SHARE, EXTRAS - 2 * STAPLES_EACH * spirit):
            bad.append(f"{h['id']}: {len(body)} cards, {len(sh)} shared, {len(more)} extras")
        if len(set(ids)) != len(ids):
            bad.append(f"{h['id']}: a card twice")
        bad += [f"{h['id']}: {c['name']} ({c['id']}) is not a card to be had" for c in h["cards"] if c["id"] not in by_id]
        names = {c["name"] for c in body}
        every = {c["name"] for c in h["cards"]}
        bad += [f"{h['id']}: {c['name']} is dead without the cards it names" for c in more if alone(by_id[c["id"]], every)]
        if h["kind"] != "type":  # those are only homes
            for f in sorted({family(n) for n in names} - {None}):
                if gone := ({c.name for c in cards if family(c.name) == f} | {"Level Up!"}) - names:
                    bad.append(f"{h['id']}: {f} without {', '.join(sorted(gone))}")
            if "Toon World" not in names and any("toon" in by_id[c["id"]].sub for c in body):
                bad.append(f"{h['id']}: a Toon without Toon World")
        cover = recipes.COVER.get(h["id"])
        if h["kind"] != "spirit" and not any(c["name"] == cover and c.get("share") for c in h["cards"]):
            bad.append(f"{h['id']}: its cover {cover} isn't in its shared cards")
        parts = ("pure", "first", "second")[: 2 if h["kind"] == "spirit" else 3]
        if h["id"] not in recipes.COLOR or not all((ROOT / f"assets/img/packs/spirit/{h['id']}_{p}.webp").exists() for p in parts):
            bad.append(f"{h['id']}: no wrapper (make_wrappers.py make {h['id']}, or python tools/art.py download)")
        if spirit and (h["id"] in recipes.NOT_OWN) == any(c["name"].lower() == h["name"].lower() for c in h["cards"]):
            bad.append(f"{h['id']}: its own card is {'' if h['id'] in recipes.NOT_OWN else 'not '}in its packs")
        if gone := set(recipes.SECRET.get(h["id"], ())) - {c["name"] for c in body if c["rarity"] == "secret"}:
            bad.append(f"{h['id']}: not there as Secret Rares: {', '.join(sorted(gone))}")
        for c in h["cards"]:
            if c.get("art") != recipes.ART.get(c["id"]):
                bad.append(f"{h['id']}: {c['name']} has the picture {c.get('art')}")
            elif c.get("art") and not (ROOT / f"assets/img/cards_cropped/{c['id']}_{c['art']}.jpg").exists():
                bad.append(f"{c['name']}: no picture {c['art']} (python tools/art.py download)")
        homes.update(c["id"] for c in body if c.get("home"))
        cs = [by_id[c["id"]] for c in body if c["id"] in by_id]
        k = Counter(c.kind for c in cs)
        low = [c.atk for c in cs if c.starter] or [0]
        print(f"{h['name']:32}{h['kind']:10}{k['monster']:4}{k['spell']:4}{k['trap']:4}{sum(c.premium for c in cs):9}{sum(c.starter for c in cs):9}{sum(bool(c.get('home')) for c in body):5}{sum(low) / len(low):9.0f}")
    bad += [f"{by_id[i].name}: {homes[i]} homes" for i in by_id if homes[i] != 1]
    print("\nstaples: target, mean and range of the ratings")
    for r in sorted(recipes.SPIRITS, key=lambda r: -r["staples"]):
        h = next(h for h in doc["halves"] if h["id"] == r["id"])
        got = sorted(((RATING[c["name"]], c["name"]) for c in h["cards"] if c.get("staple")), reverse=True)
        mean = sum(v for v, _ in got) / len(got)
        print(f"  {r['name']:30}{r['staples']:4}{mean:6.0f}  {got[-1][0]}-{got[0][0]}  {', '.join(n for _, n in got)}")
        if abs(mean - r["staples"]) > WOBBLE / 2:
            bad.append(f"{h['id']}: staples rate {mean:.0f}, not about {r['staples']}")
        bad += [f"{h['id']}: {c['name']} is too good for it" for c in h["cards"] if too_good(c["name"], r["staples"])]
    want = profiles(doc["halves"], cards)
    if doc.get("shop") != recipes.SHOP or any(h.get("fits") != want.get(h["id"]) for h in doc["halves"]):
        bad.append("what each half fits is out of date: make_packs.py make")
    for h in doc["halves"]:  # a Deck of the half's own cards must lead to it
        if h["id"] in want:
            w = follow([c["id"] for c in h["cards"] if c.get("share")], doc["halves"], by_id)
            if sum(v > w[h["id"]] + 1e-9 for v in w.values()) >= 5:
                bad.append(f"{h['id']}: a Deck of its own cards leads elsewhere: {sorted(w, key=w.get)[:-6:-1]}")
            if max(w.values()) > recipes.SHOP["most"] / 100 + 1e-6 or abs(sum(w.values()) - 1) > 1e-6:
                bad.append(f"{h['id']}: chances wrong for a Deck of its cards")
    for p in sorted((ROOT / "assets/data/spirit/spirits").glob("*.json")):
        s = json.loads(p.read_text(encoding="utf8"))
        third, fourth = recipes.START[s["id"]]
        if s["loadouts"][0]["packs"] != [f"spirit:{x}" for x in (s["id"], s["id"] + "+?", third + "+?", fourth + "+?")]:
            bad.append(f"{p.name}: its packs aren't the recipes' START")
    odds(doc["halves"], by_id)
    for b in bad:
        print("BAD", b)
    print(f"{len(doc['halves'])} halves, {len(by_id)} cards, {len(bad)} problems")
    sys.exit(bool(bad))


def pack_cards(first, second=None):
    """The rows of a pack: all of `first`, the share of `second`."""
    rows = list(first["cards"])
    have = {c["id"] for c in rows}
    return rows + [c for c in second["cards"] if c.get("share") and c["id"] not in have] if second else rows


def open_pack(rows, by_id, rng):
    """As PackRules::open does for `premium_starters` (core/src/rogue/packs.rs)."""
    def draw(pool):
        return rng.choices(pool, [c.get("weight", 1) for c in pool])[0]
    rare = lambda c: c["rarity"] not in RARITIES[:2]
    premium = [c for c in rows if rare(c)]
    got = [draw(premium or rows)]
    starters = 3 - by_id[got[0]["id"]].starter
    for want in (lambda c: by_id[c["id"]].starter,) * starters + (lambda c: not rare(c),) * 8:
        pool = [c for c in rows if c not in got and want(c)]
        if pool and len(got) < 9:
            got.append(draw(pool))
    return got


def odds(halves, by_id):
    """What the packs give, over a few thousand opened."""
    rng, n = random.Random("odds"), 3000
    normal = [h for h in halves if h["kind"] != "spirit"]
    own, size, core, spirit_core = 0, [], 0, 0
    for _ in range(n):
        a, b = rng.sample(normal, 2)
        rows = pack_cards(a, b)
        size.append(len(rows))
        ids = {c["id"] for c in a["cards"] if themed(c)}
        own += sum(c["id"] in ids for c in open_pack(rows, by_id, rng))
        s = rng.choice([h for h in halves if h["kind"] == "spirit"])
        ids = {c["id"] for c in s["cards"] if c.get("weight")}
        core += sum(c["id"] in ids for c in open_pack(pack_cards(s), by_id, rng))
        spirit_core += sum(c["id"] in ids for c in open_pack(pack_cards(s, b), by_id, rng))
    print(f"hybrids hold {min(size)}-{max(size)} cards (mean {sum(size) / n:.0f}); of 9 opened, {own / n:.1f} are from the first half")
    print(f"a Duel Spirit's own cards, of 9 opened: {core / n:.1f} pure, {spirit_core / n:.1f} hybrid")


def starting(cards):
    """What each Duel Spirit starts with, as the starting packs' page needs
    it, and the sets it started with before: code -> name, picture, cards."""
    known, db = {c.id for c in cards}, sqlite3.connect(f"file:{ROOT.as_posix()}/assets/data/cards/cards.db?mode=ro", uri=True)
    short = lambda r: {"short_print": "c", "secret": "x"}.get(r, r[0])
    rules, shop = (json.loads((ROOT / f"assets/data/rogue/{f}.json").read_text(encoding="utf8")) for f in ("packs", "shop"))
    starts, sets = [], {}
    for p in sorted((ROOT / "assets/data/spirit/spirits").glob("*.json")):
        s = json.loads(p.read_text(encoding="utf8"))
        kit = s["loadouts"][0]
        packs = [(code.removeprefix("spirit:").split("+") + [""])[:2] for code in kit["packs"]]
        starts.append({"id": s["id"], "name": s["name"], "races": [recipes.RACE_AS.get(r, r) for r in s["spirit"].get("races", [])], "staples": kit["staples"], "before": recipes.BEFORE[s["id"]],
                       "packs": packs})
        for code in recipes.BEFORE[s["id"]]:
            own = ROOT / f"assets/data/cards/packs/{code}.json"
            if code in sets:
                continue
            if own.exists():
                f = json.loads(own.read_text(encoding="utf8"))
                sets[code] = {"name": f["name"], "image": f["pack_image"], "own": f.get("kind", "character") == "character", "cards": [[c["id"], short(c["rarity"]), c.get("weight", 1)] for c in f["cards"]]}
            else:
                name, image = db.execute("SELECT name, pack_image FROM sets WHERE code = ?", (code,)).fetchone()
                rows = db.execute("SELECT card_id, rarity FROM set_cards WHERE set_code = ? ORDER BY number", (code,)).fetchall()
                rows += [(int(i), r) for i, r in rules["extra_cards"].get(code, {}).items() if int(i) not in dict(rows)]
                sets[code] = {"name": name, "image": image, "own": False, "cards": [[i, short(r), shop["card_weights"].get(str(i), 1)] for i, r in rows]}
            if gone := [c[0] for c in sets[code]["cards"] if c[0] not in known]:
                print(f"  {code}: left out, not cards here: {gone}")
                sets[code]["cards"] = [c for c in sets[code]["cards"] if c[0] in known]
    return starts, sets


def page():
    doc = json.loads(OUT.read_text(encoding="utf8"))
    cards, _ = load()
    short = lambda r: {"short_print": "c", "secret": "x"}.get(r, r[0])
    info = {c.id: [c.name, c.kind[0], short(c.rarity), c.race or "/".join(c.sub), c.attr or "", c.level, c.atk, c.text, int(c.starter), f"{c.id}_{recipes.ART[c.id]}" if c.id in recipes.ART else c.id, tags(c), int(c.opens)] for c in cards}
    data = [[h["id"], h["name"], h["kind"], h.get("about") or " & ".join(t.replace("winged", "winged beast").title() for t in h.get("themes", [])), [[c["id"], c.get("weight", 1), int(c.get("share", 0)), int(c.get("home", 0)), 2 if c.get("plain") else 3 if c.get("staple") else int(c.get("extra", 0)), short(c["rarity"])] for c in h["cards"]], int(h.get("draft", 0)), h.get("fits")] for h in doc["halves"]]
    j = lambda x: json.dumps(x, ensure_ascii=False, separators=(",", ":")).replace("</", "<\\/")
    starts, sets = starting(cards)
    good = {c.id: RATING[c.name] for c in cards if c.name in RATING}
    for template, out, extra in (("packs_page.html", PAGE, f"RULE={j(recipes.SHOP)},DECKS={j(test_decks(cards))}"), ("start_page.html", START_PAGE, f"START={j(starts)},SETS={j(sets)},GOOD={j(good)}")):
        html = (Path(__file__).parent / template).read_text(encoding="utf8")
        out.write_text(html.replace("/*DATA*/", f"const H={j(data)},C={j(info)},{extra};"), encoding="utf8", newline="\n")
        print(out)


if __name__ == "__main__":
    commands = {"make": make, "check": check, "shop": shop, "page": page}
    if len(sys.argv) < 2 or sys.argv[1] not in commands or (len(sys.argv) > 2 and sys.argv[1] not in ("make", "shop")):
        sys.exit(__doc__)
    commands[sys.argv[1]](*sys.argv[2:])
