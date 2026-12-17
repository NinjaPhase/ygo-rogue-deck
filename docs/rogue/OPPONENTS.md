# Rogue opponents

Every duelist a Rogue run can meet is a file in `assets/data/rogue/opponents/`.
The file holds a fixed deck for each tier of duel they are met in. The roster
comes from ygo-rogue-duelist (CC0) and is imported with
`tools/rogue/import_opponents.py`. Their portraits are in `assets/img/duelists/`.

## When each tier is played

A run is 9 duels. Each round in `assets/data/rogue/rounds.json` sets the
opponent's LP, whether the duel is a Shadow Duel (a boss), and the `tier` of
the decks the opponents play:

| Duel | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 |
|---|---|---|---|---|---|---|---|---|---|
| Tier | 0 | 1 | 1 | 2 | 2 | 2 | 3 | 3 | 3 |
| LP | 3000 | 4000 | 4500 | 6000 | 6000 | 6500 | 7500 | 7500 | 8000 |

- **Tier 0**: the first duel. Seven duelists have a weak tutorial deck for it:
  Tea, Tristan, Yugi, Bonz, Espa Roba, Rex Raptor and Mako Tsunami.
- **Tiers 1 to 3**: three duels each. Upstream's rule is
  `tier = min(3, duel_index / 3 + 1)`, counting duels from 0 and skipping the
  first duel.
- **Tier 4**: their later loops, after duel 9. Each loop adds 2000 LP and
  100 ATK/DEF to every opponent monster. We have no loops, so these decks are
  stored and never played.

Upstream's bosses are duels 3, 6 and 9. Ours are the `shadow` rounds:
duels 3, 5 and 9.

Before each duel the run offers the opponents to choose from
(`rogue::roll_offers`):

- A normal duel offers `PATH_CHOICES` (5), each with its own shop guidance.
- A Shadow Duel offers 1: the boss, always shown, with one shop boost (none in
  the last round). Reroll draws another boss from the same pool, never the one
  on offer, with a new boost (`RogueRun::reroll_boss`). It costs 30, then 50,
  then 100, 150, 200 and so on, counted over the whole run (as upstream's
  `boss_selection.py`).
- A boss brings curses: 1, 2 and 3 for the three bosses. They are rolled with
  the boss, and a reroll draws new ones, none of them the last boss's curses.
  See [CURSES.md](CURSES.md).
- Opponents are drawn from everyone with a deck for the round's tier. The run's
  own duelist is never offered. Opponents beaten this run aren't offered again
  while others are left.
- A deck listed in a duelist's `stall` tiers (it wins by locking, burn or
  deck-out) is drawn half as often.
- When a duelist has more than one deck for the tier, one is picked at random.

The offers are saved in the run (`RogueRun::offers`), so they stay put.

## A file

```json
{
  "id": "yami_yugi",
  "name": "Yami Yugi",
  "portrait": "YamiYugi.png",
  "face": [500, 390, 180],
  "theme": "A line about them (optional)",
  "stall": [1, 2],
  "source": {"repo": "Thronior/ygo-rogue-duelist", "commit": "f8db079...", "character": 0},
  "decks": [
    {
      "tier": 1,
      "name": "Heart of the Cards",
      "source": "where the list comes from",
      "main": [{"id": 46986414, "count": 3, "name": "Dark Magician"}],
      "extra": [],
      "pending": [{"id": 79571449, "count": 1, "name": "Graceful Charity", "first_print": "..."}]
    }
  ]
}
```

- `id` must be unique. When the opponent is also a playable duelist, it is
  their character id (`characters/*.json`).
- `face` is optional: the face's centre and height, for framing the portrait.
  See `OpponentDef`.
- `decks[].name` is shown with the opponent. Without it, `theme` is shown.
- `pending` lists cards the deck should hold that aren't in `cards.db` yet.
  They are never played, so the deck is that much smaller. A pending card from
  the Extra Deck has `"extra": true`.

The game checks that ids are unique, that every deck lists cards, and that
every round's tier has at least one opponent.

## Importing

```
python tools/rogue/import_opponents.py [--src CLONE] [--commit SHA] [--where]
python tools/rogue/import_opponents.py --refresh
python tools/rogue/import_opponents.py --partial-sets
```

The import rewrites every opponent file (one card per line), downloads any
missing NPC portraits, and regenerates
[OPPONENT_CARDS_MISSING.md](OPPONENT_CARDS_MISSING.md). That file lists every
pending card by first print, with the decks that want it. It also has a table of
those sets with their release dates, and how many new cards importing each whole
set would add. The sets' card lists come from YGOPRODeck and are cached in
`tools/rogue/opponent_sets.json`. Delete that file to look them up again.

Where the importer reads upstream's opponents:

| Their file | What it gives |
|---|---|
| `data/fixed-opponents.json` | The 22 character duelists' Tier 1-3 decks |
| `data/tier-exclusive-opponents.json` | The NPCs (`tier_decks`); retired ones are skipped |
| `data/tier4-decks.json` | Tier 4 decks |
| `data/tutorial-opponents.json`, `tutorial-decks.json` | Tier 0 decks |
| `data/boss-deck-names.json` | Deck names |
| `data/stall-opponents.json` | `stall` tiers |

Decks are read from `data/decks/*.ydk`, with names resolved through
`data/decks/index.json`. Upstream's `opponents.json` and `opponent-tiers.json`
are older data the game no longer reads.

Card matching:

- A card is matched by id, then by their `card-aliases.json`, then by name.
- A Fusion Monster listed in a Main Deck is moved to the Extra Deck.
- An NPC whose name is a playable duelist joins that duelist's file. This
  covers Mokuba, Duke, Rebecca and Ryou.

After importing a set, `--refresh` moves the pending cards `cards.db` now has
into their decks.

`--partial-sets` writes `tools/cards/partial_sets.json`: each product a pending
card was first printed in, holding only the pending cards. Import it with
`python tools/cards/import_promos.py --list tools/cards/partial_sets.json`.
That stores each product as a partial set (`complete = 0`, never sold) unless
those cards are all of it. Re-running keeps the codes and kinds in the file,
so hand edits stay.
