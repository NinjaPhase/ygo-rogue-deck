# The AI

A computer player is a `RuleAgent` (`core/src/ai/`) playing by an AI file
(`assets/data/ai/*.json`). The game uses `2004.json`, which extends
`basic.json`.

## How it decides

Prompts with one sensible answer (a coin call, "you can", a position) are
answered at once, and picks go to `general/`. For everything else it asks,
in order:

1. **Behaviours**: what it knows about single cards. Each one loaded says
   *play* (an action, a score, why) or *hold* (why). The highest score is
   played.
2. **Rules**: the AI file's list, by what effects do (`category`). Only for
   cards without a loaded behaviour: when a behaviour holds its card, the
   rules can't play it.
3. **General play**: Normal Summon, Set, battle positions, attacks.

If nothing is worth doing it passes or moves to the next phase.

## Where things are

| Path in `core/src/ai/` | What it is |
|---|---|
| `agent.rs` | `RuleAgent`: the order above |
| `behaviour/mod.rs` | `Behaviour`, `Verdict` (play or hold), `Set` |
| `behaviour/kit.rs` | `Kit`: the behaviours loaded for this duel |
| `behaviour/referee.rs` | takes the highest score |
| `behaviour/aim.rs` | choosing targets, and what a removal is worth |
| `cards/` | the behaviours, a file per family; `ids.rs` has the passcodes |
| `sigils.rs` | how it uses its own sigils' effects |
| `view/` | `View`: what the AI may see, what it is worth (`value.rs`), battles (`battle.rs`), trying an effect out (`ahead.rs`) |
| `general/` | summons, Sets, positions, attacks, picks |
| `rules/` | the AI file's rules; `waste.rs` stops pointless activations |
| `config.rs`, `tables.rs` | the AI file |
| `trace.rs` | why it did something, for duel logs |

## Only what the Deck needs

As a duel starts the `Kit` loads the behaviours for the cards in the AI's own
Main and Extra Deck. A card it gets later (a Spell taken with Graverobber, a
monster it stole) loads the moment it can be activated. The opponent's Deck is
never looked at.

## What it may see

Behaviours get a `View`, never the `Duel`. The opponent's Set cards, hand and
Deck read as unknown: `id_at` and `known` return `None`. If you need something
`View` doesn't have, add a method there, and keep hidden cards hidden.

## Scores

All behaviours share one scale:

| Score | Meaning |
|---|---|
| 180 and up | wins or saves the Duel |
| 140–179 | a power card at its moment |
| 100–139 | a good trade |
| 70–99 | useful now |
| 40–69 | better than nothing |

## Teaching it a card

1. Add the passcode to `cards/ids.rs`.
2. Pick the family file in `cards/` (`removal.rs`, `attack_traps.rs`, …) and
   add a line to its `ALL`:

   ```rust
   Behaviour { name: "Upstart Goblin", cards: &[ids::UPSTART_GOBLIN], set: Set::RogueDuelist, activate: upstart_goblin },
   ```

   `cards` can list several cards that are played alike.
3. Write the function. It gets the `View` and the card's legal activations,
   one for each choice of targets:

   ```rust
   fn upstart_goblin(v: &View, acts: &[&Action]) -> Verdict {
       Verdict::when(v.deck_len(v.me) > 3, acts, 95, "draw 1", "our Deck is running out")
   }
   ```

   - `Verdict::first`, `when` and `some` cover most cards.
   - For targets use `aim::best_removal`, `best_single` or `targeting`. Never
     take `acts[0]` of a card that targets: it may be our own.
   - Answering an attack: `v.their_attack()`, `v.attack_hurts()` and
     `v.already_answered(r)` (so two cards aren't spent on one attack).
   - A number worth tuning goes in the AI file's `thresholds`:
     `v.t.n("ring_threat", 3700)`.
4. Measure it (below), and add a test to `core/tests/it/ai_behaviours.rs`.

A monster's behaviour is for its effects on the field. Special Summoning it
from the hand (Black Luster Soldier) is also an activation, but stays with the
rules.

A card has one behaviour. Without one it is played by the rules, which is fine
for most cards: write one when the rules get its timing or target wrong.

## General play

`general/windbot.rs` follows WindBot, but for these:

- **Starting position** (`starts_in_attack`): a monster starts in Attack
  Position if it beats one of the opponent's monsters, if they have none and its
  ATK is higher than its DEF, or if its attack wins the Duel. Otherwise it is
  Set, or Special Summoned in Defense Position. A face-down monster is taken to
  have 1400 DEF (`thresholds.face_down_def`). An Effect Monster that needs a
  Tribute is always summoned face-up.
- **FLIP monsters** are always Set. They are Flip Summoned when trying the
  effect out (`v.gain`) leaves us better off by `thresholds.flip_gain` (300).
- **Tributes** are always weaker than the monster they are for, unless they go
  back to the opponent at the end of the turn anyway.

`rules/waste.rs` keeps the rules from activating a card for nothing: a Field
Spell over our own, an Equip Card on the wrong side, Rush Recklessly or Castle
Walls when they don't change the battle or save the Duel. Whose monster an
Equip Card is for is read from its script (`rules/equips.rs`), so a new one
needs nothing here.

The `respond` rule plays any Spell or Trap no behaviour knows as soon as it can,
which is usually the opponent's Draw Phase. `waste::in_vain` holds those whose
script only Special Summons, when nothing would be summoned, and those that only
change ATK or DEF for the turn (Shrink, Limiter Removal), unless trying them out
(`View::battle_gain`) makes the battle being fought go better. A card that does
anything else needs a behaviour to be kept for the right time.

In an attack, a face-down monster is taken to have
`thresholds.face_down_power` (1400) too.

## Relics, sigils and curses

"Sigil" here means a Rogue Mode relic too, as in the code. An opponent can have some (Relic Mirror, Challenge Level 5). Most need
nothing here, because the AI asks the engine instead of reading a card's
printed numbers:

| Question | Ask |
|---|---|
| The ATK/DEF a monster in the hand would have on our field | `v.played(id)`, never `c.atk` |
| Whether it needs Tributes | `v.no_tributes(i)`, never `c.level` |
| What an attack would do: who is destroyed, the damage | `v.clash(attacker, target)` |
| Whether a monster is destroyed by battle at all | `v.stands(r)` |
| Whether the card activated would destroy a monster | `v.destroys(acts, r)` |

These are worked out in `core/src/engine/foresee.rs` by the duel's own rules,
on a copy of the duel where something must change first. A new rule for sigils
counts there once the engine follows it.

An effect the AI activates itself (Jin Trio, Maelstrom) is judged by
`sigils.rs`. By default it is tried out: `v.gain(action)` plays it on a copy of
the duel, with the opponent answering nothing, and says how much better off we'd
be in ATK on the board (a card counts 700, 5 LP count 1). It is used from
`thresholds.sigil_gain` (200) up.

Add a line to `KNOWN`, by the sigil's id, only when that can't tell what the
effect is worth: it pays off later (Living Monolith), only in an attack
(Mimicry), or only with another effect (Tainted Goddess' Blessing). If its
effect has a pick where the most valuable card is the wrong one, add it to
`pick` too. Tests go in `core/tests/it/ai_sigils.rs`.

The set is `sigils` in an AI file's `behaviours`. To see it play with some:

```sh
cargo run --release -p duel_core --example selfplay -- --games 200 --swap --no-log --sigils jin_trio,maelstrom
```

## Measuring

`selfplay` plays two AI files against each other. `behaviours` in an AI file
names the sets it loads, so a file with one set less is the AI without them:

```json
{ "_extends": "2004.json", "behaviours": ["classic2004"] }
```

```sh
cargo run --release -p duel_core --example selfplay -- --games 2000 --swap --no-log \
    --cards 70368879 --rules assets/data/ai/2004.json --vs without.json
```

`--cards` puts 3 copies of each card in both Decks, so its way of being played
shows. The range printed is 95%: if it includes 50%, the test found no
difference. Without `--no-log` the duels are logged, and the log viewer shows
what every behaviour said at each decision.

## Where the behaviours come from

[Thronior/ygo-rogue-duelist](https://github.com/Thronior/ygo-rogue-duelist),
released as CC0 1.0. `Set::Classic2004` is its `Classic2004SmartExecutor`, a
WindBot executor. `Set::RogueDuelist` follows the card rules of its
`smart_policy.js`, rewritten for this engine and simpler in places: it is not a
line by line port, and only some of the cards that file covers are here.
