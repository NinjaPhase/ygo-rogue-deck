# Seeds for a set

Seeds open the game straight into a duel. The file format is below. Make two per set, in `seeds/` (Series 2, done in waves
across four sets, has `series2_spells.json`, `series2_monsters.json` and
`series2_duel.json` instead):

- **`<set>_effects.json`**: Turn 3, your Main Phase 1. Every effect card
  is in your hand or on the field, with what each one needs: targets,
  GY contents, and opponent monsters to attack it. The `desc` says what
  to try. Leave free zones for Special Summons.
- **`<set>_duel.json`**: Turn 1, 40 of the set's Main Deck cards per
  side, shuffled with a fixed seed, and its Fusion Monsters in each
  Extra Deck.

Generate them with a short Python script and check every name against
`cards.db`, and that none is `unimplemented`: a seed can't hold a card
with no script. A Fusion whose material has none (Vol.6's Thousand
Dragon: Time Wizard) stays out of the seeds' Extra Decks; say so in the
`desc`. To launch one (close any game window first, since a running
game locks `duel_ui.exe`):

```sh
cargo run -p duel_ui --features seed -- seed seeds/<set>_effects.json
```

## The seed file format

Everything is optional. Cards are names (case ignored) or ids.

| key | |
|---|---|
| `screen` | `"duel"` (left out: the same) starts the duel; `"prep"` opens the run's prep screen instead (deck building, the shop, the next duel); `"shop"` opens the run's shop, its stock rolled as after a win (round 2 unless `round` is given; not round 1, when the shop isn't open). `board` is for `"duel"` only |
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
relics`, `sigils` and `curses` list them; `seeds/relic_boosts.json` shows some at
work). What a relic does as the duel
starts (a Token, a card to the hand) is laid over by the board, and a duel
on a laid-out board isn't quick-saved (its record doesn't replay to it):
quitting it ends it.
