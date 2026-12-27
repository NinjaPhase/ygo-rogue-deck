"""Write spirit-data.js, the game's own Spirit Mode data, for the mockup.

    python make_data.py <checkout>    the checkout whose assets/data/spirit to read
"""
import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
src = Path(sys.argv[1]) / 'assets/data/spirit'


def load(name):
    return json.loads((src / name).read_text(encoding='utf-8'))


def keep(row, *keys):
    return {k: row[k] for k in keys if k in row}


passives = {p['id']: p['effect_text'] for p in load('passives.json')}
spirits = []
for f in sorted((src / 'spirits').glob('*.json')):
    s = json.loads(f.read_text(encoding='utf-8'))
    spirits.append({**keep(s, 'id', 'name', 'portrait', 'unlock', 'unlock_by'), 'focus': s['spirit']['focus'],
                    'passive': passives[s['spirit']['passive']], 'relic': s['loadouts'][0]['relic']})
out = {
    'spirits': spirits,
    'groups': [keep(g, 'id', 'name', 'glyph', 'color', 'ranks') for g in load('groups.json')],
    'sigils': [keep(s, 'id', 'name', 'icon', 'price', 'groups', 'effect_text') for s in load('sigils.json')],
    'buffs': [keep(b, 'id', 'name', 'glyph', 'spirit', 'effect_text') for b in load('buffs.json')],
}
(HERE / 'spirit-data.js').write_text('// Made by make_data.py from assets/data/spirit.\nwindow.SPIRIT_DATA = ' + json.dumps(out, ensure_ascii=False, indent=1) + ';\n', encoding='utf-8', newline='\n')
print({k: len(v) for k, v in out.items()})
