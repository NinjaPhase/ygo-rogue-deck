# Sources: card lists, text, rulings

Yugipedia (`yugipedia.com`) is the reference for set lists, rulings and
PSCT, but **its pages refuse automated fetches (HTTP 403)**. Don't retry
them. Its MediaWiki API does answer, slowly and politely, through
`tools/cards/yugipedia.py` (one request every 1.5 s, its own User-Agent);
use that, never the pages. Otherwise use these:

| Need | Source |
|---|---|
| A set's card list, numbers, rarities | `assets/data/cards/cards.db`: `set_cards` joined with `cards` (below) |
| Stats, Type, Attribute, old card text | `cards.db` `cards` table |
| Current English text (PSCT) | `https://db.ygoprodeck.com/api/v7/cardinfo.php?name=A|B|C`, its `desc` field (one request takes several names, joined with `|`) |
| How an effect behaves (re-checks on resolution, what happens if a target is gone, activation with no target) | ygopro's Lua script: `https://raw.githubusercontent.com/Fluorohydride/ygopro-scripts/master/c<id>.lua` (`<id>` is the card's `cards.db` id). `target` is activation, `operation` is resolution, `IsRelateToEffect` means "still there" |
| A card's text, stats, TCG and OCG prints (first print, which of our sets has it), rulings and tips | `python tools/cards/card_info.py "<name or id>"` (Yugipedia's card, Card Rulings and Card Tips pages in one request; `--dates` for release dates in order, `--only rulings tips`, `--json`). Read every ruling section: OCG rulings decide; Previously Official ones (UDE, Judge List) are context |
| A whole set: its release, size and card lists, each card's number, rarity, New/Reprint, our status (not in `cards.db`, needs a script, needs none, scripted in which file, stats that differ), and every card's text, prints, rulings and tips | `python tools/cards/set_info.py "<set name or our code>" --out <file>` (`--game tcg` or `--list TCG-NA` for another list, `--list-only` for just the list, `--only rulings`, `--json`). It only reads: the set needn't be in `cards.db` |
| Rulings it doesn't settle | Ask the user, or say in your summary that you guessed |

ygopro is a reference for behaviour, not text, and not always the ruling:
its FLIP monsters activate with no target (Magician of Faith with no Spell
in the GY); ours don't, as the official ruling says.

A card number missing from `set_cards` (Vol.4 has no `VOL4-030`) is a gap
in the data import. If the card is in `cards.db` (under a later set, as
Booster 2's Dark-Piercing Light and Booster 4's Zone Eater were), re-run
`python tools/cards/import_ocg.py --code <SET>`: it links the cards of the
set's Yugipedia list that are in `cards.db` now, and is safe to repeat.
Only a card absent from `cards.db` is reported; don't make it up.

**A set `cards.db` doesn't have** (`ygoc --check <CODE>` finds no cards):
add it to `tools/cards/ocg_sets.json` (`code`, its Yugipedia name, the
Japanese release date, in date order) and run
`python tools/cards/import_ocg.py --code <CODE>`. It reads the set's
"Set Card Lists:<name> (OCG-JP)" page through the API and adds the `sets`
row and its `set_cards` (numbered `<CODE>-001` on), linking cards
already in `cards.db`. Premium Pack and Premium Pack 2 (`PP1`, `PP2`) were
added this way; mind codes already taken (the TCG's `PP01`): an OCG set
whose code is taken gets an `O` in front (`OLE6`, `OPP7`, `OSD1`). A
Yu-Gi-Oh! GX era set (The Lost Millennium on, and Premium Pack 8) also
gets `"era": "gx"`: its new cards are locked in the game and not
scripted (rule `gx-cards-locked`).

## Querying `cards.db`

For a set's full rows (text, stats):

```sh
python -c "
import sqlite3; c = sqlite3.connect('assets/data/cards/cards.db')
for r in c.execute('''select s.number, c.id, c.name, c.kind, c.subtypes, c.race,
        c.level, c.atk, c.def, c.unimplemented, c.text
    from set_cards s join cards c on c.id = s.card_id
    where s.set_code = 'VOL4' order by s.number'''):
    print(r)"
```
