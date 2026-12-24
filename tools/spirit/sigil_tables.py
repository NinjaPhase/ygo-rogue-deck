"""Check the planned sigils (docs/spirit/sigils/*.json) and write their tables.

    python tools/spirit/sigil_tables.py    writes docs/spirit/sigils/README.md

Edit the JSON, then run this. It stops on an unknown group or rarity, and on an
id or name used twice, also by a sigil the game already has.
"""
import json
import sys
from collections import Counter
from itertools import combinations
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DIR = ROOT / 'docs/spirit/sigils'
RARITIES = ['common', 'rare', 'super', 'ultra']
load = lambda p: json.loads(p.read_text(encoding='utf-8'))

files = [(f, load(f)) for f in sorted(DIR.glob('[0-9]*.json'))]
groups = [g for _, d in files for g in d['groups']]
sigils = [s for _, d in files for s in d['sigils']]
names = {g['id']: g['name'] for g in groups}

data = ROOT / 'assets/data'
built = [s for p in [*data.glob('rogue/sigils/*.json'), data / 'rogue/curses.json', *data.glob('spirit/*.json')] for s in load(p)]
taken = {x.lower() for s in built for x in [s['id'], s['name'], *s.get('aliases', [])]}

wrong = []
for key in ('id', 'name'):
    count = Counter(x[key] for x in groups + sigils)
    wrong += [f'{x!r} is used twice' for x, n in count.items() if n > 1]
    wrong += [f'{x!r} is in the game already' for x in count if x.lower() in taken]
for g in groups:
    if len(g['ranks']) != 3:
        wrong.append(f"{g['name']}: needs 3 Ranks")
for s in sigils:
    wrong += [f"{s['name']}: unknown group {g!r}" for g in s['groups'] if g not in names]
    if len(set(s['groups'])) != 2:
        wrong.append(f"{s['name']}: needs 2 groups")
    if s['rarity'] not in RARITIES:
        wrong.append(f"{s['name']}: unknown rarity {s['rarity']!r}")
if wrong:
    sys.exit('\n'.join(wrong))

size = Counter(g for s in sigils for g in s['groups'])
rarity = Counter(s['rarity'] for s in sigils)
out = [
    '# The planned sigils and groups',
    '',
    'Written by `tools/spirit/sigil_tables.py` from the `.json` files here: edit those,',
    'then run it. What they are for, and how the text reads, is in',
    '[COMMON_SIGILS.md](../COMMON_SIGILS.md).',
    '',
    f"{len(sigils)} sigils in {sum(1 for g in groups if size[g['id']])} groups: "
    + ', '.join(f'{rarity[r]} {r}' for r in RARITIES) + '.',
    '',
    '| Group | Built on | Pool | Asks you to | Sigils |',
    '|---|---|---|---|---|',
    *(f"| **{g['name']}** | {g['built_on']} | {g['pool']} | {g['asks']} | {size[g['id']]} |" for g in groups),
    '',
    "Pool is the share of the game's scripted Main Deck monsters. A sigil is in the file",
    'of its first group.',
]
for f, d in files:
    out += ['', f"## {d['theme']}", '', f"{d['about']} [`{f.name}`]({f.name})"]
    for g in d['groups']:
        out += ['', f"### {g['name']}", '', '| Rank | Effect |', '|---|---|']
        out += [f'| **Rank {n}** | {t} |' for n, t in zip(('I', 'II', 'III'), g['ranks'])]
    if d['sigils']:
        out += ['', '### Sigils', '', '| Sigil | Effect | Groups | Rarity |', '|---|---|---|---|']
        out += [f"| **{s['name']}** | {s['effect_text']} | {', '.join(names[g] for g in s['groups'])} | {s['rarity'].capitalize()} |" for s in d['sigils']]
(DIR / 'README.md').write_text('\n'.join(out) + '\n', encoding='utf-8', newline='\n')

hands = list(combinations(sigils, 3))
pair = sum(any(set(a['groups']) & set(b['groups']) for a, b in combinations(h, 2)) for h in hands) / len(hands)
print(f'{len(sigils)} sigils, {len(groups)} groups. 3 random sigils give a Rank I {pair:.0%} of the time.')
