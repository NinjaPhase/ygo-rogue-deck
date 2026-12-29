# Seeds

A seed file opens the game straight into a Rogue duel you play yourself (the
AI plays the opponent): the run, its relics and curses, the opponent, your
Deck and, if you like, the board mid-duel. For testing a bug or a tweak
without playing a run up to it.

```
cargo run -p duel_ui --features seed -- seed seeds/example.json
```

The run is a real one and the duel starts the way a round's does, so relics,
curses, Challenge levels and LP behave as in a run. After the duel the run
carries on (rewards, the shop, the next round). It is a sandbox: saves in
`target/seed/saves` (emptied each time; your `saves/settings.txt` is copied
in), duel logs in `target/seed/logs`, nothing sent anywhere. Options:
`--saves DIR`, `--logs DIR`.

The pause menu (Menu, or Escape / Select) has **Restart**: the duel starts
again from the seed, the same board and shuffle (a seed with no `seed` keeps
the one it was dealt). Under it, **Seeds** lists every seed file in the
same folder (by `name`, with the file name under it; the one playing is
lit). Click one, or choose it with a controller, to switch to its duel from the start;
Restart then goes back to that one. Both are only in a `seed` build.

A seed that doesn't load opens the title screen with the reason (and prints
it).

## The file

Everything is optional. Cards are names (case ignored) or ids.

| key | |
|---|---|
| `mode` | `"rogue"` (left out: the same) or `"spirit"`: a Spirit Mode run ([spirit/SPIRIT_MODE.md](spirit/SPIRIT_MODE.md)). `character` is then a Duel Spirit (left out: Dark Magician), `sigils` those in its slots (`assets/data/spirit/sigils.json`; no more than the round has slots) |
| `spares`, `buffs` | `"spirit"` only: the sigils in no slot, and the buffs won (`assets/data/spirit/buffs.json`) |
| `screen` | `"buff"` (`"spirit"` only): the choice of a buff after a Shadow Duel. `"roulette"`: the card roulette of this round's won Duel, with 3 monsters destroyed by battle. `"duel"` (left out: the same) starts the duel; `"prep"` opens the run's prep screen instead (deck building, the shop, the next duel); `"shop"` opens the run's shop, its stock rolled as after a win (round 2 unless `round` is given; not round 1, when the shop isn't open). `board` is for `"duel"` only |
| `seed` | the duel's seed (shuffles, coins, dice); left out: the time |
| `round` | rounds won before this duel (0: round 1). The round decides the opponent's tier and whether it is a Shadow Duel (`assets/data/rogue/rounds.json`: rounds 3, 6 and 9, i.e. `round` 2, 5 and 8) |
| `shadow` | `true`: the first Shadow Duel round (instead of `round`) |
| `challenge` | Challenge level (sets the run's LP as a run at it would start) |
| `character` | the duelist you play as (`assets/data/rogue/characters/`), e.g. `"yami_yugi"` |
| `lp` | your LP (the run's, carried into the duel) |
| `sigils` | the run's relics, by id (`assets/data/rogue/relics/`); in Spirit Mode its sigils |
| `shop_sigils` | relic (or sigil) ids the shop stocks (screen `"shop"` only), in place of rolled ones |
| `curses` | curse ids (`assets/data/rogue/curses.json`). Only a Shadow Duel has curses; one left without is given random ones |
| `opponent`, `opponent_deck` | an opponent id (`assets/data/rogue/opponents/`) and which of their decks (0 first); left out: rolled for the round |
| `deck`, `extra` | your Main and Extra Deck; no `deck`: 40 random cards. The deck rules aren't checked |
| `coins` | the coins you hold |
| `trunk` | cards added to the trunk, a copy per entry |
| `run` | any other field of the saved run (`RogueRun`), by name, e.g. `{"chosen": {"dna_rewrite": {"race": "Dragon"}}}` for a relic's choice |
| `board` | the board to start from, below; left out: a normal turn 1 deal |
| `name`, `desc` | notes, unused |

### `board`

```json
"board": {
  "turn": 2, "active": "you", "phase": "main1",
  "you":  { "hand": [...], "monsters": [...], ... },
  "them": { ... }
}
```

- `turn` (default 2: turn 1 has no Battle Phase), `active`: `"you"` or
  `"them"` (default you), `phase`: draw, standby, main1 (default), battle,
  main2, end.
- Each side: `lp`, `hand`, `deck` (top card first), `extra`, `grave`
  (bottom first; `{"card": "X", "proper": true}` for a properly summoned
  Fusion Monster), `banished`, `field` (a Field Spell),
  `monsters`: `"X"` or `{"card": "X", "pos": "atk"|"def"|"set", "zone": 0-4, "this_turn": true}`,
  `spell_traps`: `"X"` or `{"card": "X", "up": true, "zone": 0-4, "this_turn": true}` (set unless `up`).
  `"equip": "M"` equips it to the monster M on the same side (face-up; M counts as Special Summoned), as the card's own resolution would: an Equip Spell gives its ATK/DEF (Legendary Sword's +300/+300) and refuses a monster that isn't a correct target; a card that links (Call of the Haunted and the monster it brought back) gets its link;
  `"turns": N` with it: it has been equipped for N of its controller's turns (Cocoon of Evolution on Petit Moth, for Larvae Moth).
- A side's `deck` left out: its real Deck (yours, or the opponent's) less
  the cards the board put elsewhere, shuffled. `extra` left out: its real
  Extra Deck. `hand` left out: empty.
- `lp` left out: the duel's starting LP (the run's, after relics and curses).

Relics, sigils and curses with a script act in the Duel as usual (`ygoc --check
relics`, `sigils` and `curses` list them; `seeds/relic_boosts.json`, `relic_triggers.json`, `relic_activated.json`, `relic_activations.json`, `relic_works.json`, `relic_blocks.json`, `relic_own.json` (and `_2`, `_3`), `relic_seal.json` and `relics_on_screen.json` show some at
work). What a relic does as the duel
starts (a Token, a card to the hand) is laid over by the board, what one
asks then (Unstable DNA's Type and Attribute) is the first on its list, and a duel
on a laid-out board isn't quick-saved (its record doesn't replay to it):
quitting it ends it.
