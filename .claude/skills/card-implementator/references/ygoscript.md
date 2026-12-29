# YGOScript

The language card effects are written in. `.ygo` sources are compiled to
bytecode and run by the engine's VM; it is the only way an effect runs.
A card that needs a script and has none is marked `unimplemented` in
`cards.db` and plays without its effect.

The skill's files go together:

| File | What it is |
|---|---|
| `SKILL.md` | The workflow: list a set, script it, compile, test, seed, commit |
| `references/relics.md` | The workflow for Rogue Mode's relics and curses |
| `references/ygoscript.md` | The language: every field and function, with examples and recipes |
| `references/card-interpretations.md` | What card text means, and the rulings, as keyed rules (`pick-by-default`) |
| `references/sources.md` | Where card lists, text, rulings and ygopro scripts come from |
| `references/testing.md` | Test helpers, and the traps that have broken tests before |
| `references/seeds.md` | Seed files to try a set in the game |
| `references/engine-extension.md` | Adding to the language or the engine when a card needs it |

Read `references/card-interpretations.md` before scripting: this file says what the
language can say, that one says what a card's text means.

**Scripted so far:** all of Series 1 (OCG Vol.1 to Vol.7, Starter Box,
Premium Pack 1 and 2), Booster 1, 2, 3, 4 (but White Hole), 5, 6 and 7 (the cards the data import once left out of B2, B3 and B4 included), the promos
VB1, G3, G4 (the Duel Monsters 4 Yugi Deck), G4J (its Jonouchi Deck) and
G5, and all 160 effect cards of
Series 2 (Magic Ruler, Pharaoh's Servant, Curse of Anubis, Thousand Eyes
Bible).
The sources in `core/scripts/` are the best examples: search them for a
card like yours.

---

## Contents

1. Where things are, and compiling
2. A card: its fields
3. Values: players, zones, cards, filters, numbers
4. Finding cards
5. Conditions: `when(...)`, `during(...)` and the rest
6. Actions (steps of `cost:` and `resolve:`)
7. Control flow in a resolution
8. Lasting effects (`continuous:`)
9. Shared steps: procs and templates
10. Recipes: common card shapes
11. What doesn't exist yet

---

## 1. Where things are, and compiling

| Path | What |
|---|---|
| `core/scripts/<series>/<set>/<set>.ygo` | The sources, one file per set |
| `core/scripts/procs.ygo` | `proc`s and `template`s cards share |
| `core/src/script/` | The compiler: `lexer`, `parser`, `expand` (procs, templates), `compile`, `op` (instruction set), `load` |
| `core/src/engine/script.rs` | The VM and every action |
| `core/examples/ygoc.rs` | The compiler command |
| `assets/data/cards/cards.dat`, `cards.idx` | The compiled output, committed |
| `core/scripts/rogue/` | Rogue Mode's relics and curses (section 9b) |
| `core/scripts/spirit/` | Spirit Mode's sigils, groups, passives and buffs (section 9b, "Spirit Mode") |
| `assets/data/cards/sigils.dat`, `sigils.idx` | The compiled relics, sigils and curses, committed |

```sh
# Compile everything (also updates cards.db's `unimplemented` column)
cargo run -p duel_core --example ygoc -- core/scripts -o assets/data/cards
# What a set needs: !! needs a script, ok scripted already (where), -- needs nothing
cargo run -p duel_core --example ygoc -- --check VOL6
# One card's bytecode, or all of it
cargo run -p duel_core --example ygoc -- --disasm legendary_sword
```

`--check` takes a set code, a file of names (one per line), or names and
ids joined with commas: `--check "Sangan, Polymerization, 24094653"`.

Compile errors give file, line and column, and usually say what was
expected. A card scripted twice is an error naming the first place
(`one-script-per-card`). The test
`ygoscript_vol1::the_compiled_files_are_up_to_date` fails if the
committed `cards.dat` isn't what the sources compile to: always commit
`cards.dat`, `cards.idx`, `sigils.dat`, `sigils.idx` and `cards.db` together.

---

## 2. A card: its fields

```
card fissure {
    effect {
        label: "Destroy the 1 face-up monster your opponent controls that has the lowest ATK (your choice, if tied).";
        resolve: [
            select(face_up & atk == min(atk, face_up, $opp.monster_zone), 1, $opp.monster_zone, 1),
            destroy($out.1)
        ];
    }
}
```

- Every field ends with `;`. Steps in a list are separated by `,` (a
  trailing comma is allowed). Whitespace and newlines mean nothing.
- `//` and `/* */` are comments.
- The card's name is its database name in snake_case: lower case, every
  run of other characters one `_`, apostrophes dropped ("Harpie's
  Brother" is `harpies_brother`). Unknown or ambiguous names are errors.

### Card fields

| Field | Meaning |
|---|---|
| `effect { ... }` | One effect. A card may have several, in text order. |
| `summon { label; condition; cost; }` | Its own Special Summon procedure from the hand ("can be Special Summoned by ..."): no chain, summoned properly (rule `summon-procedures`). `cost: [];` if it has none. |
| `summon_condition: special_only;` | Can't be Normal Summoned or Set; only its own `summon` procedure. |
| `summon_condition: special_only(by = card);` | Only that card's effect summons it properly (Harpie Lady Sisters `by = elegant_egotist`, a Ritual Monster `by =` its Ritual Spell). |
| `materials: [a, b];` | A Fusion Monster's Fusion Materials, one card each (repeat a name for 2 copies). Either art of a card with two ids (Dark Magician) is the material. |
| `substitute: fusion_material;` | It may stand in for any 1 Fusion Material (Goddess with the Third Eye). |
| `lists: { card: action, ... };` | The cards the text names and what it does with them: `lists: { armed_dragon_lv5: special_summon };`. |

### Effect fields

| Field | Meaning |
|---|---|
| `label: "...";` | The card text for this effect, word for word (rule `labels-are-psct`). `label: same;` repeats the previous effect's label, for one text the engine needs as two effects (Solemn Judgment). |
| `condition: [ ... ];` | All must hold. The text before `:`. A `when(...)` or `during(...)` in it makes this a trigger or a timed effect (section 5). None: an ignition effect, or a Spell/Trap's activation. |
| `cost: [ ... ];` | Paid as it activates: the text between `:` and `;`. |
| `resolve: [ ... ];` | Done as it resolves: the text after `;`. `target(...)` steps in it are picked as it activates. A Continuous Trap's activation is `resolve: [];`. |
| `continuous: [ ... ];` | Lasting effects while the card is face-up (section 8). An effect with only `continuous:` is never activated. |
| `lasts: end_phases(n, who);` | The Spell/Trap stays on the field until `who`'s n-th End Phase, counted from the next turn (Swords of Revealing Light: `end_phases(3, $opp)`). |
| `optional: true;` | "You can": the player is asked. Needs `prompt:`. Trigger effects only. |
| `prompt: "...";` | The yes/no question for an optional effect: "Pay 500 LP to place Malevolent Nuzzler on top of your Deck?". |
| `speed: quick;` | A monster's Quick Effect, or a Quick-Play Spell. `speed: counter;` exists but Counter Traps get it from their type. Traps are Spell Speed 2 already. A Spell answering a `when(...)` is a Quick-Play: without `speed: quick;` loading refuses it (Sebek's Blessing). |
| `from: hand;` | Activated from the hand (Cocoon of Evolution, Kuriboh). |
| `from: field;` | A face-up Spell/Trap's own effect, used in your Main Phase, not its activation (Type Zero Magic Crusher). With `speed: quick;`, a Quick Effect usable in any window of the face-up card (Ultimate Offering). |
| `from: face_down;` | A monster's effect it can use while face-down too (Big Shield Gardna). Without it, a monster answering an activation (`when(card_activated(...))`) does so only face-up. Add `count(face_down, this) > 0` when it is face-down *only*. |
| `limit: once_per_turn;` | "Once per turn:", each copy on its own. |
| `limit: once_per_turn_by_name;` | "You can only use this effect of X once per turn", all copies. |
| `limit: once_while_face_up;` | Once, then not again until it leaves the field. |

---

## 3. Values: players, zones, cards, filters, numbers

### Players

`$user` (the effect's player) and `$opp` (their opponent). Players are a
bit mask: `$user | $opp` is both. There is no `$both`.
`choose_player()` asks the player to pick one as it resolves (Mooyan
Curry). `turn_player()` is whose turn it is. `$target.1.controller` is
the player controlling (or, off the field, owning) those cards.

### Zones

A zone belongs to players: `$user.hand`, `$opp.graveyard`,
`($user | $opp).monster_zone`. Join zones with `|`:
`$user.hand | $user.deck`.

| Zone | |
|---|---|
| `hand`, `deck`, `extra_deck`, `graveyard`, `banished` | Piles |
| `monster_zone` | The Main Monster Zones |
| `spell_trap_zone` | The 5 Spell & Trap Zones |
| `field_zone` | The Field Zone |
| `field` | All three of the above: "on the field" (rule `on-the-field`) |

Write a zone of both players as `($user | $opp).monster_zone`, not
`$user.monster_zone | $opp.monster_zone` (one lookup instead of two).

### Cards

| Value | |
|---|---|
| `this` | This card. `this.atk`, `this.equipped` (the monster it equips or is linked to; `this.linked` is the same) |
| `$target.N` | The cards `target(..., N)` picked |
| `$out.N` | The cards an action with last argument `N` took |
| `$event.card` | The card that set off a `when(...)` (the summoned monster, the attacker, the activated card) |
| `$event.destroys` | The cards the link being answered would destroy, as things stand (Fake Trap) |
| `a & zones`, `a - b` | `$event.destroys & $user.spell_trap_zone` keeps those in the zone; `$out.1 - $out.2` is `$out.1` without `$out.2` |

Read a property with `.`: `$out.1.atk`, `$target.1.name`,
`$event.card.atk >= 1000`.

### Filters

A filter is a test on one card, written with tests, properties and
`&` (and), `|` (or), `!` (not), with parentheses:
`face_up & (race == WARRIOR | race == BEAST)`.

**Tests:**

| Test | Holds for |
|---|---|
| `card` | Any card |
| `monster`, `spell`, `trap` | That kind (a face-down Magical Hats Spell/Trap is a `monster`) |
| `face_up`, `face_down` | Its face |
| `attack_position`, `defense_position` | Its battle position (face-down is Defense) |
| `effect` | An Effect Monster (`!effect`: not one) |
| `ritual`, `fusion`, `flip` | A Ritual Monster or Spell; a Fusion Monster; a FLIP monster |
| `continuous`, `field`, `equip_card` | A Continuous Spell/Trap; a Field Spell; an Equip Spell or any card equipped to a monster |
| `summonable` | It could be Special Summoned now, by this card (rule `summonable`) |
| `this_card` | The card whose effect this is (Giant Trunade's `!this_card`) |
| `other` | Not this card ("other monsters") |
| `owned` | Owned by the effect's user |
| `being_attacked`, `attacking` | The current attack's target; the attacker |
| `attacked` | Attacked this turn |
| `summoned_this_turn` | Normal or Flip Summoned this turn |
| `special_summoned_this_turn` | Special Summoned this turn |
| `can_move_equip` | An Equip Card that could go on another monster now (Tailor of the Fickle) |

**Properties:** `atk`, `def`, `level`, `race` (Type), `attribute`, `name`,
`equips` (how many cards equip it), `original_atk`, `original_def`,
`summoned_by` (the card whose effect Special Summoned it). Compare with
`==`, `!=`, `<`, `<=`, `>`, `>=`.

- `name == harpie_lady` compares with a card name (`==` and `!=` only).
  `name == $target.1.name` compares with another card's. Alternate arts
  (Dark Magician's two ids) are one card here and in `summoned_by` and
  `lists:`; `card dark_magician { }` itself is refused, as it names two.
- `race == FIEND`, `attribute == LIGHT`. Types: `AQUA`, `BEAST`,
  `BEAST_WARRIOR`, `DINOSAUR`, `DRAGON`, `FAIRY`, `FIEND`, `FISH`,
  `INSECT`, `MACHINE`, `PLANT`, `PYRO`, `REPTILE`, `ROCK`,
  `SEA_SERPENT`, `SPELLCASTER`, `THUNDER`, `WARRIOR`, `WINGED`
  (Winged Beast), `ZOMBIE`. Attributes: `DARK`, `EARTH`, `FIRE`, `LIGHT`,
  `WATER`, `WIND`. A monster with several Types matches each.
- `turns_equipped(cocoon_of_evolution) >= 2`: how many of its
  controller's End Phases an Equip Card of that name has been on the
  monster (-1 with none).
- `outer` in a filter inside another filter's count is the outer card:
  `count(name != outer.name & level == outer.level + 1, $user.deck) > 0`
  (Insect Imitation). In that count's zones it is the card being tested:
  `count(spell & equip_card, equips_of(outer)) >= 3` (Ultimate Armory).
- A face-down monster has no Type, Attribute, Level or name: add
  `face_up &` (rule `face-down-has-no-type`).

### Numbers

Integers, negative too (`-200`). `+`, `-`, `*`, `/` (rounds down; by 0
makes 0). `race == outer.race` holds if the two have a Type in common. `lp(player)` is a player's LP. Summon kinds for `summoned`:
`NORMAL`, `FLIP`, `SPECIAL`, `TRIBUTE`, joined with `|`.

### Named arguments

Options are `name = value` after the positional arguments:
`target(face_up, 1, $opp.monster_zone, 1, select = true)`. Each function
below lists the ones it takes; any other is a compile error that says
which it has.

### Slots

`target(..., N)` fills `$target.N`; an action whose last argument is a
number `N` fills `$out.N`. The two numberings are separate (`$target.1`
and `$out.1` can be used together). Slots last the whole effect: what
`cost:` puts in `$out.1`, `resolve:` can read (Catapult Turtle's
`sum(atk, $out.1)`). A card an action just took off the field still
answers through `$out` for the rest of that step: its name, tests, ATK
as it was there, and `original_atk`/`original_def`. Its other stats read
0 (rule `cards-that-left-still-answer`).

---

## 4. Finding cards

| Function | Gives | Notes |
|---|---|---|
| `all(filter, zones)` | Every card there that matches | As it resolves. `all(spell, $target.1)` filters cards already found |
| `select(filter, n, zones[, out])` | The player picks `n` as it resolves | `up_to = true`: 1 to `n`, Done to stop. `select = true`: shown even with one choice from a Deck. `by = $opp`: the opponent picks, seeing the cards |
| `target(filter, n, zones, slot)` | Picked as the effect activates, into `$target.slot` | At resolution the engine checks only that it is still the same card (rule `targets-are-cards`): followed if it moved within the field, gone if it left or was turned face-down. Re-check anything else with `all(filter, $target.1)`. `select = true` (only matters from a Deck); `up_to = true` (only on the effect's last `target`). Never inside `if` |
| `target(cards, slot)` | Target known cards (Trap Hole: `target($event.card, 1)`) | |
| `random(filter, n, zones)` | `n` at random (the duel's RNG) | White Magical Hat: `discard(random(card, 1, $opp.hand))` |
| `top_of_deck(players, n)` | The top `n` of their Decks | |
| `excavate(player, n)` | Their Deck from the top down to the n-th monster | Morphing Jar #2 |
| `equips_of(card)` | The cards equipped to it | |
| `equipped_to(cards)` | The monsters those Equip Cards are on | |
| `destroyed_by_battle(card)` | What it destroyed by battle this turn, still in a GY | Sword Hunter |
| `targets_of(cards[, where])` | What those cards' chain links target | |
| `other_targets(cards[, where])` | What a single-target link could target instead; for an Equip Card, the other monsters it could go on | Fairy's Hand Mirror, Tailor of the Fickle |
| `attack_target()`, `attack_options()` | The monster being attacked; the monsters the attacker could attack now | Shift |

**Counting:**

| Function | Gives |
|---|---|
| `count(filter, zones)` | How many match |
| `count(cards)` | How many cards (Monster Recovery's `count($out.1)`) |
| `min(prop, filter, zones)`, `max(...)` | The lowest/highest value (Fissure's `min(atk, face_up, $opp.monster_zone)`) |
| `sum(prop, cards)`, `sum(prop, filter, zones)` | The total. `face_up = true`: a Set monster counts 0 |
| `free_zones()`, `free_zones(players)` | Empty usable Main Monster Zones |
| `lp(player)` | LP |

---

## 5. Conditions

`condition: [ ... ]` holds when every item does. Items are a `when(...)`
(at most one), a `during(...)`, and comparisons.

### Events: `when(...)`

A `when(...)` makes the effect answer an event. On a monster or a face-up
card it is a trigger; on a Set Trap, it can be activated in the window
the event opens. `$event.card` is the card the event happened to.

| Event | When |
|---|---|
| `summoned(who, kinds)` | A monster of `who`'s was summoned by those kinds (`summoned($opp, NORMAL \| FLIP)`: Trap Hole; on a face-up monster, a trigger: Mysterious Puppeteer) |
| `summoned(this, kinds)` | This card was summoned so (Senju) |
| `would_be_summoned(who)` | A summon is about to succeed (Solemn Judgment, Horn of Heaven); only effects with this event are offered then |
| `flipped(this)` | "FLIP:" |
| `attacked(this)` | A monster attacked this card; after damage calculation, from the field or GY; `$event.card` the attacker |
| `battled(this)` | It battled; after damage calculation, before destruction; `$event.card` the other monster |
| `battled(equipped)` | The monster this card equips battled; the same timing (Sword of Dragon's Soul) |
| `attacked_monster(this)` | This card attacked a monster (not directly; not when it was attacked); after damage calculation, before destruction; `$event.card` the monster it attacked (Zone Eater, Karakuri Spider) |
| `destroyed_by_battle(this)` | It was destroyed by battle (in the GY) |
| `battle_damage(this, $opp)` | It inflicted battle damage |
| `battle_damage($user.monster_zone, $opp)` | Any of your monsters did (a face-up card: Robbin' Goblin) |
| `attack_declared($opp)` | The opponent declared an attack; `$event.card` the attacker (Mirror Force) |
| `attack_declared(this)` | This card declared an attack; a trigger before the attack's window (Jirai Gumo) |
| `position_changed(this, to = attack \| defense)` | It changed from Defense to Attack Position, or from Attack to face-up Defense Position, by its controller or an effect; not by a Flip Summon (Crass Clown, Dream Clown, rule `position-change-triggers`) |
| `direct_damage(who)` | A direct attack dealt `who` battle damage; answered once the battle is over (Sebek's Blessing: `last_battle_damage(who)`) |
| `activated($opp)` | The opponent's chain link was just activated (Anti Raigeki) |
| `card_activated(who)` | A Spell/Trap Card was activated (Solemn Judgment) |
| `sent_to_graveyard(this)` | This card went to the GY from anywhere |
| `sent_to_graveyard(this, from = field)` | ... from the field (Sangan). `from = deck, by = $opp` (Penguin Knight) |
| `sent_to_graveyard(who[, from = field])` | A card went to `who`'s GY (Michizure) |
| `destroyed(who, by = who)` | A card of `who`'s was destroyed by an effect of `by`'s (Gust) |
| `took_damage(who)` | `who` took damage (Numinous Healer) |
| `set(who)` | `who` Set a monster, or Special Summoned one face-down (Shadow of Eyes) |
| `drew(who)` | `who` drew (once for cards drawn together). `outside = draw_phase`: not the Draw Phase's own draw (Appropriate) |
| `drawn(this)` | This card was drawn (Parasite Paracide) |
| `discarded(this, by = $opp)` | This card was discarded by the opponent's effect (Electric Snake) |
| `discarded_from_hand(who)` | `who` discarded (Forced Requisition, Magical Thorn); `discarded()` is how many, `reset_discarded()` marks them answered |
| `returned_to_hand(who, by = who)` | `who`'s cards returned to the hand by `by`'s effect (Major Riot) |
| `control_changed(this)` | This card changed control (Ameba) |
| `equipped(this)` | An Equip Card was put on this card; `$event.card` the Equip Card |
| `equipped(who)` | A monster of theirs was equipped; `$event.card` the monster |

Put any narrowing in the rest of the condition, not in the event:
`condition: [ when(summoned($opp, NORMAL | FLIP)), $event.card.atk >= 1000 ];`.
For happenings (damage, GY, destroyed, Set, draw, discard, return),
`$event.card` is the first card for which the rest of the condition
holds: `count(monster, $event.card) > 0`.

### Phases: `during(...)`

| Form | Meaning |
|---|---|
| `during($user.standby_phase)` | A trigger as `$user`'s Standby Phase starts (also `end_phase`, `battle_phase_end`). `($user \| $opp).standby_phase`: each player's |
| `during($opp.damage_calculation)` with `speed: quick;` | Usable only in damage calculation of that player's turn (Sanga) |
| `during(phase($user, standby_phase))` | The same as `$user.standby_phase` |

A Spell with `during($user.standby_phase)` and no `speed:` is activated
only in that Standby Phase (Curse of Fiend).

### Other conditions

| Condition | Holds |
|---|---|
| comparisons | `count(face_up & name == harpie_lady, ($user \| $opp).monster_zone) > 0`, `lp($user) >= 1000` |
| `on_field(filter[, players])` | A face-up card it holds for is on the field (either side's, or those players'): `on_field(name == castle_of_dark_illusions)`, `on_field(name == toon_world, $user)`. Short for `count(face_up & filter, ($user \| $opp).field) > 0` |
| `takes_battle_damage(player)` | The battle being fought would deal them damage (Kuriboh) |
| `battle_phase()`, `battle_phase($opp)` | It is the Battle Phase (that player's) |
| `main_phase()`, `main_phase($user)` | It is a Main Phase (of that player's turn) (Ultimate Offering: `main_phase($user) \| battle_phase($opp)`) |
| `can_normal_summon($user)` | They have a monster in hand to Normal Summon or Set now (the turn's Normal Summon not counted, Tributes and a free zone as for the action), more than their `normal_summon_or_set` links already on the chain will use (Ultimate Offering) |
| `turn_of($opp)` | It is that player's turn (Ring of Destruction's "During your opponent's turn") |
| `start_of_main_phase_1()` | Main Phase 1 with nothing done in it yet (Cold Wave) |
| `marked(card)` | `mark(card)` was done since it was last placed on the field |
| `this.being_attacked` | This card is the attack's target |
| `call_coin()`, `toss_coins(n) >= 2` | Coins, as values |
| `damage_step()` | An attack is in its Damage Step, up to and through damage calculation (Insect Soldiers of the Sky) |
| `counters(cards)` | The counters on them (`add_counter`; Castle of Dark Illusions) |
| `last_battle_damage(player)` | The battle damage they took last (Sebek's Blessing) |

Conditions are checked as the effect activates (an "If ...:" is not
checked again on resolution: rule
`if-condition-is-checked-on-activation`). The compiler also refuses to
offer an effect whose resolution can't do anything (rule
`requirements`), so don't write a `count(...) > 0` for what
`destroy(all(...))` or `select(...)` already needs.

---

## 6. Actions

Steps of `cost:` and `resolve:`. Each takes cards (from section 4) and
most take an optional last `out` slot that keeps what they took.

### Moving cards

| Action | Notes |
|---|---|
| `destroy(cards[, out])` | `banish = true`: destroyed and banished ("destroy, and if you do, banish"). Works in the hand and Deck too |
| `send_to_graveyard(cards[, out])` | Not destroyed |
| `discard(cards[, out])` | From the hand |
| `tribute(cards[, out])` | From the Monster Zone |
| `banish(cards[, out])` | `back = standby($opp, 4)`: back at that player's 4th Standby Phase from now (Dimensionhole, Lightforce Sword) |
| `return_to_hand(cards[, out])` | From the field |
| `add_to_hand(cards)` | From a GY or Deck |
| `to_deck(cards[, out])` | Into the owners' Decks, shuffled. `to = $opp`: into the opponent's Deck (Parasite Paracide) |
| `to_deck_top(cards)` | On top of the owner's Deck (a Fusion Monster to the Extra Deck) |
| `to_deck_bottom(cards)` | From the hand to the bottom of the owner's Deck, in the order picked, the first lowest (Yado Karu: `to_deck_bottom(select(card, 10, $user.hand, up_to = true))`) |
| `shuffle_deck(players)` | Tainted Wisdom |
| `to_other_hand(cards)` | Hand cards to the other player's hand; they stay their owner's (Exchange) |
| `draw(player, n[, out])` | |
| `reveal(cards[, out])` | Shows them |
| `look(cards)` | Only the player using the effect sees them (ygopro's `ConfirmCards(tp, cards)`): hand and Deck cards give the `Looked` event, cards on the field are shown to both. Use it for "look at", "see", "confirm" and "pick up and see"; `reveal` for "reveal", "show" and "both players look" (rule `look-at-cards-is-private`) |
| `reorder_deck_top(player, n)` | The player orders the top `n` (Big Eye) |
| `set_card(cards)` | Sets Spells/Traps from the hand (Dust Tornado), or from the Deck (Pure Chaos; not a Field Spell; shuffle after) |
| `piercing_while_face_up(cards)`, `battle_proof_while_face_up(cards)` | Those face-up monsters inflict piercing battle damage, or can't be destroyed by battle, while they stay face-up on the field (Pure Chaos) |
| `borrow(cards)` | The opponent's GY cards to this player's hand till the end of the turn (Graverobber) |

### Summoning

| Action | Notes |
|---|---|
| `special_summon(cards)` | Cards already chosen (`$target.1`) |
| `special_summon(filter, n, zones)` | Picks as it resolves (Elegant Egotist) |
| `position = ...` | Left out: the player chooses face-up Attack or Defense. `attack`, `defense`, `set` (face-down Defense), `attack_or_set` |
| `to = owner` | Each to its owner's field |
| `fusion_summon()` | Polymerization: the engine's Fusion choices |
| `ritual_summon(monster)` | A Ritual Spell (Black Luster Ritual) |
| `summon_as_monsters(cards[, out])` | Spells/Traps as face-down 0/0 monsters (Magical Hats), with `shuffle_zones(cards)` |

A summon anywhere in an effect makes it need a free Monster Zone.

### LP

| Action | Notes |
|---|---|
| `damage(player, n)` | Damage |
| `gain_lp(player, n)` | |
| `lose_lp(player, n)` | Not damage (The Immortal of Thunder) |
| `pay_lp(player, n)`, `pay_lp(player, half)` | A cost: it can't be activated with less (half rounds down) |

### Stats and positions

| Action | Notes |
|---|---|
| `boost(cards, atk, def, until = end_of_turn)` | Worked out for each card (`boost(all(...), atk, 0, ...)` doubles each) |
| `set_atk(cards, n, until = damage_calculation \| end_of_turn)` | Its ATK becomes `n` |
| `swap_atk_def(cards, until = end_of_turn)` | Original ATK and DEF switched |
| `reverse_atk_def()` | Until the end of the turn (End Phase included), every effect that adds or subtracts ATK or DEF is reversed (Reverse Trap, rule `reverse-trap`); a doubling (a `boost` reading `atk`) is not |
| `change_position(cards, position = attack \| defense \| set \| other)` | `flip_effects = false`: no FLIP effect |
| `flip(cards)` | Face-up; FLIP effects start (`flip_effects = false`: they don't) |
| `keep_position(cards, until = end_of_turn \| end_of_next_turn)` | Its controller can't change it |
| `cannot_attack_next_turn(cards)` | |
| `destroy_at(cards, end_phases(n, who))`, `destroy_at(cards, end_of_turn)` | A countdown, from the next turn. `end_phases(5, $user \| $opp)` counts both players' End Phases, this turn's too (Zone Eater) |
| `halve_then_double_original(cards)` | Their original ATK and DEF are halved (rounded up) until the End Phase of their controller's next turn, then doubled while they stay (Hourglass of Courage) |
| `add_counter(cards)` | A counter on each face-up one; gone when it leaves the field or turns face-down (rule `counters`; Castle of Dark Illusions, Stim-Pack) |

### Equips, links, control

| Action | Notes |
|---|---|
| `equip(monster, atk, def)` | An Equip Spell. `original = true`: the numbers become its original ATK/DEF. `control = true`: the monster is yours while it is on it (Snatch Steal). `destroy_when = leaves \| destroyed` |
| `link(monster)` | A card tied to a monster without equipping it (Call of the Haunted: `link(special_summon($target.1, position = attack), destroy_when = leaves)`) |
| `equip_monster(cards, this, atk, def)` | Monsters equipped to this as cards (Sword Hunter); `original = true` (Relinquished) |
| `move_equip(equip, monster)` | Tailor of the Fickle |
| `take_control(cards, until = end_phase)` | Change of Heart. `until = battle_phase_end`: back as the Battle Phase ends (Magical Arm Shield) |
| `give_control(cards)` | To the opponent, for good |
| `switch_control(a, b)` | Invader of the Throne |

### Negation and chains

| Action | Notes |
|---|---|
| `negate_effect(cards[, out])` | The chain links of those cards resolve to nothing |
| `negate_activation(cards[, out])` | A Spell/Trap Card's activation |
| `negate_summon(cards[, out])` | The summon fails; the card stays for `destroy($out.1)` |
| `negate(cards, until = end_of_turn)` | Face-up cards negated for the turn |
| `retarget(card, cards)`, `redirect_attack(cards)` | Shift, Fairy's Hand Mirror |
| `destroy_instead(this)` | Fake Trap |
| `cannot_be_destroyed_by_answered(players)` | The link this card answered (`when(activated(...))`) destroys none of the monsters those players control as it resolves: whatever is in their Monster Zones then. Only that link, only this chain (White Hole on Dark Hole) |
| `cannot_activate(players, cards)` | Those names can't be activated this turn (Sangan's lock) |

### The turn and battle

| Action | Notes |
|---|---|
| `no_battle_damage(player)` | For this battle (Kuriboh) |
| `end_battle_phase()` | |
| `negate_attack()` | The attack being declared doesn't happen (Negate Attack) |
| `destroy_at_battle_end(cards)` | Destroyed as this Battle Phase ends, if still that card on the field (Sword of Dragon's Soul) |
| `normal_summon_or_set($user)` | They Normal Summon or Set 1 monster from their hand once the chain has resolved, with the hand's own Summon/Set actions and Tributes, whoever's turn it is; the turn's Normal Summon is not used up (Ultimate Offering, rule `ultimate-offering`) |
| `second_battle_phase()` | Weather Report |
| `skip_next(players, draw_phase \| standby_phase \| battle_phase \| turn)` | |
| `no_spell_traps(players)` | Cold Wave |
| `no_position_changes(players)` | Their controllers can't change battle positions or Flip Summon during those players' next turn; card effects still can (Mesmeric Control) |
| `lock_zones(n)` | The player picks n empty Main Monster Zones (Ground Collapse) |

### Choices and chance

| Function | Notes |
|---|---|
| `ask("question")` | Yes/no as it resolves; `by = $opp` |
| `either(a, b, prompt = "...")` | Do A or B (section 7) |
| `choose_player()` | A player |
| `declare(race)`, `declare(attribute)`, `declare(card_name)`, `declare("ATK", "DEF")` | The player declares; the card keeps it as `declared()`. `pick = 2, by = $opp`: declare 2, the opponent picks 1 (Earthshaker) |
| `call_coin()` | True if the call was right |
| `toss_coins(n)` | How many Heads |
| `roll_die()` | Rolls a six-sided die with the duel's RNG (the same seed rolls the same) and returns 1 to 6; `rolled()` is the last result, for the steps after (Skull Dice: `roll_die(), boost(all(face_up, $opp.monster_zone), rolled() * -100, rolled() * -100, until = end_of_turn)`; rule `dice`) |
| `mark(cards)` | Remembered until placed on the field again; `marked(cards)` |

---

## 7. Control flow in a resolution

- **A condition as a step** ends the resolution unless it holds:
  `destroy($target.1, 1), count(card, $out.1) > 0, damage(...)` ("and if
  you do"). Not in `cost:`.
- **`if(condition, [ steps ], [ steps ])`**: one list or the other; the
  second may be left out. No `target` inside.
- **`ask("...")`** inside `if`, after checking the yes can finish:

  ```
  if(count(name == giant_germ, $user.deck) > 0 & count(card, $user.monster_zone) < 5, [
      if(ask("Special Summon \"Giant Germ\" from your Deck?"), [ ... ])
  ])
  ```
- **`either(a, b, prompt = "...")`**: "do A or B". A is `pay_lp(...)`,
  `tribute(select(...))` or `discard(select(...))`; if it can be done the
  player is asked, yes does A; otherwise (or no) B. `by = $opp` lets the
  opponent choose (Magic Drain).

---

## 8. Lasting effects: `continuous:`

While the card is face-up (and not negated). A filter here is run on each
face-up monster on the field (both sides unless a player is given). A
`boost` filter can't read ATK or DEF.

| Effect | Meaning |
|---|---|
| `boost(filter, atk, def)` | Field Spells, auras: `boost(race == INSECT \| race == BEAST, 200, 200)`, `boost(attribute == DARK, -400, 0)` |
| `boost(this, atk, def, per = n)` | For each counted, recounted as stats are read (Shadow Ghoul: `per = count(monster, $user.graveyard)`); a condition counts 1 |
| `boost(filter, atk, def, while = condition)` | The boost while the condition holds, rechecked as stats are read (Pumpking: `while = on_field(name == castle_of_dark_illusions)`). Not with `per =` |
| `boost(equipped, atk, def, per = n)` | An Equip Spell's; `standby_phases_equipped()` (Germ Infection); `counters(this)` (Stim-Pack) |
| `boost(filter, atk, def, per = n)` | Any filter with a count (Castle of Dark Illusions: `boost(race == ZOMBIE, 200, 200, per = counters(this))`) |
| `keep_counters_while(condition)` | The monster's counters are dropped once it fails (Pumpking) |
| `direct_attack_if(condition)` | This monster can attack directly while it holds (Alligator's Sword Dragon) |
| `only_attacked(equipped)` | The opponent's monsters can attack only the equipped monster, and not directly (Ring of Magnetism) |
| `attack_tribute(this)` | It declares an attack only by Tributing another monster of its controller's, picked then (Panther Warrior, rule `attack-tribute`) |
| `cannot_attack(who)`, `cannot_attack(filter[, who])`, `cannot_attack(equipped \| linked)` | |
| `cannot_be_attacked(condition)`, `unaffected_by_spells(condition)` | Deepsea Warrior, The Legendary Fisherman |
| `cannot_change_position(filter)` | Thousand-Eyes Restrict |
| `lock_position(race == DRAGON, defense)`, `lock_position(equipped \| linked)` | Dragon Capture Jar, Spellbinding Circle |
| `direct_attack(this)` | It can attack directly |
| `piercing(this \| equipped)` | |
| `attacks(this, n)` | Attacks a turn (Hayabusa Knight) |
| `attack_cost(this \| who, n)`, `attack_cost(who, deck = n)` | LP (or top Deck cards) to declare an attack |
| `negate(filter)` | Negates face-up cards (Jinzo's `trap`, Imperial Order's `spell`); never its own card |
| `cannot_activate(filter)` | They can't be activated (`name == monster_reborn`) |
| `send_to_graveyard(filter)` | Sends matching monsters to the GY whenever rules are checked (Call of Darkness) |
| `cannot_set()`, `banish_instead()` | Light of Intervention, Banisher of the Light |
| `set_spells_first()` | Spell Cards are activated only Set, from their controller's next turn (Anti-Spell Fragrance) |
| `reveal_hand(who \| turn_player())` | The Eye of Truth |
| `race_becomes(declared())` | DNA Surgery |
| `halve_def_against(attribute == LIGHT)` | While this monster is attacked by one of those Attributes, its DEF is halved (rounded up) in damage calculation (Dark Artist) |
| `megamorph(equipped)`, `grave_damage(n)`, `halve_attackers()`, `hand_cost(n)`, `unique_names()`, `parasite()`, `toon(toon_world)`, `battle_substitute(equipped_monster)`, `reflect_battle_damage(this)` | One card each: Megamorph, Skull Invitation, Mirror Wall, Chain Energy, Kotodama, Kiseitai, the Toons, Relinquished |
| `win(condition)` | With `from: hand;`: that player wins when it holds (Exodia) |

---

## 9. Shared steps: procs and templates

In `core/scripts/procs.ygo`. They expand before compiling, so the card
compiles as if written out.

- `proc name(a, b) [ steps ];` - steps several cards share. A step
  `equip_only(race == WARRIOR, 300, 300)` becomes the proc's steps. Its
  slots are the card's. It can't take a built-in function's name.
  - `equip_only(filter, atk, def)`: "Equip only to <filter>." Equip Spells.
  - `equip_spell(atk, def)`: an Equip Spell for any face-up monster.
- `template name(a) effect { ... }` (or `summon { ... }`) - a whole
  effect. The card writes `effect floater(EARTH) { label: "..."; prompt:
  "..."; }`; every field it writes replaces the template's. A template
  has no `label:`.
  - `floater(attribute)`: "destroyed by battle ... Special Summon 1
    <attribute> monster with 1500 or less ATK from your Deck".
  - `legendary_guardian`: the damage-calculation ATK-to-0 effect.
  - `toon_summon` (a `summon`) and `toon` (the Toon rules).

---

## 9b. Relics, sigils and curses

Rogue Mode has relics, Spirit Mode has sigils ([Spirit Mode](#spirit-mode), below). They
are one thing to the language but for the block's first word: `relic dark_orb { ... }`,
`sigil pot_luck { }`. In this section and in the engine's names, "sigil" means either.

A Rogue Mode relic or curse is scripted like a card, in
`core/scripts/rogue/<kind>/<group>.ygo`. Read section 14 of
CARD_INTERPRETATIONS.md first: it is **not a card**.

`<kind>` is `relics`, `fusions` (fused relics), `cursed` (cursed relics) or
`curses`. `<group>` is what its main effect does:

| File | Holds those that |
|---|---|
| `boosts.ygo` | only raise or lower ATK/DEF |
| `counted.ygo` | raise ATK/DEF for each of something (`per =`) |
| `conditional.ygo` | raise ATK/DEF while something is true (`while =`) |
| `rules.ygo` | give a lasting rule: attacks, protection, positions (with or without a boost) |
| `start.ygo` | bring a card in as the Duel starts: added or placed from the Deck in a Standby Phase, once per Duel |
| `first_standby.ygo` | act in their player's first Standby Phase |
| `hand.ygo` | change the opening hand, the hand size limit or the normal draw |
| `phases.ygo` | act in a phase (Standby, Battle, End) |
| `summons.ygo` | answer a Summon |
| `battle.ygo` | act for a battle: a monster destroyed by battle, battle damage, an attack |
| `destroyed.ygo` | answer a monster being destroyed, or leaving the field |
| `damage.ygo` | change the damage dealt or taken (cursed sigils and curses: LP gained and paid too) |
| `cards.ygo` | answer cards that move or are activated: drawn, sent to the GY, returned to the hand |
| `lp.ygo` | answer LP: paid, gained, or lost to an effect |
| `activated.ygo` | you activate yourself, in your Main Phase |
| `negates.ygo` | negate activations or effects |
| `traits.ygo` | change what monsters are: Type, Attribute, archetype |
| `tokens.ygo` | Special Summon Tokens |
| `luck.ygo` | change or answer coins and dice |

A sigil with a boost and a trigger goes with its trigger. A new kind of
effect gets a new group file with a first line saying what it holds; `ygoc`
reads every `.ygo` file under `core/scripts`.

```
relic tribute_power {
    effect {
        label: "Level 5 or higher monsters you control gain 400 ATK.";
        continuous: [ boost(level >= 5 & controlled, 400, 0) ];
    }
}

curse frailty {
    effect {
        label: "Your monsters lose 200 ATK during this boss duel.";
        continuous: [ boost(controlled, -200, 0) ];
    }
    amplified {
        effect {
            label: "Your monsters lose 400 ATK during this duel.";
            continuous: [ boost(controlled, -400, 0) ];
        }
    }
}
```

- **The name is its `id`** in `assets/data/rogue/relics/*.json` or
  `curses.json`. An id that isn't there, or one scripted twice, is a compile
  error naming the place.
- **Only `effect` blocks.** No `summon`, `materials` or `lists`. Procs and
  templates work, and it may have several effects of the same kind.
- **`label:` is its text** (`SigilDef::text`, a curse's `text`), or the
  sentence of it that acts in a Duel: PSCT, with "LP". The test
  `sigils::labels_are_the_sigils_text` checks it.
- **Whose:** `$user` is the player holding it, so "monsters you control" is
  `controlled`. A curse is held by the cursed duelist, or by the boss when
  its data says `"seat": "boss"`.
- **`amplified { ... }`** (curses only) holds every effect it has from
  Challenge level 2, in place of the others. Needed when the data's
  `amplified` changes what it does in a Duel, not only its numbers in the run.
- **`opponents { ... }`** (relics only), written the same way, holds what the
  sigil does for the opponent who has it from Challenge level 5
  (`TYPE_SIGILS`, `core/src/rogue/challenge.rs`), when that isn't what it does
  for the player: Dragon Crest gives them 300 ATK, not 400 ATK/DEF. Its number
  is also in `OPPONENT_ATK` there, for the screens. In `sigils.idx` it is
  `dragon_crest@`.
- **Lasting effects (`continuous:`) work now.** Boosts and rules apply from
  the start of the Duel, and no card negates them or protects from them.
- **Counted boosts:** `boost(controlled, 100, 0, per = <number>)`. In
  `per =` and `while =`, `outer` is the monster boosted: "each other monster
  you control with the same Type" is `count(face_up & race == outer.race,
  $user.monster_zone) - 1`, its Unions `count(all(union, equips_of(outer)))`.
  - `max = 500`: it gains no more than that (a multiple of the ATK or DEF
    given; both, if it gives both, must be the same). Each copy has its own.
  - `different(race, face_up, $user.monster_zone)` (or `attribute`, or `name`):
    how many different Types (Attributes, names) those cards have. Storybook:
    `different(name, monster & normal, $user.graveyard)`.
  - "Spell Counters on your field": `sum(spell_counters, face_up,
    $user.field)`. "Face-up Spells/Traps on the field" has the Field Zones:
    `count(face_up & (spell | trap), ($user | $opp).field)`.
- **Conditional boosts:** `boost(controlled, 700, 0, while = count(card,
  $user.hand) == 0)`; join conditions with `&`. "You control exactly 1
  monster" counts face-down ones: `count(monster, $user.monster_zone) == 1`.
- **What monsters are, wherever they are** (rule
  `sigils-that-change-what-monsters-are`): `race_everywhere(<whose>, <what>)`,
  `attribute_everywhere(...)` and `archetype_everywhere(...)`. Hand, Deck,
  Extra Deck, GY, banished and face-up on the field; `except = extra_deck |
  banished` leaves those two out (the Transplants). Whose: `$user`, `$opp` or
  `$user | $opp`. What: a constant (`DRAGON`, `LIGHT`), `every`, `declared()`,
  `declared_second()`, or `chosen()`: what the player chose as they gained the
  sigil (its data's `choose`: DNA Rewrite, and the only one for an archetype,
  Name Changer). Every `race`, `attribute` and `archetype(...)` filter, Fusion
  Material and search sees it. Choosing "Toon" makes them pass `toon` too.
  In a test, set `SigilCard::choice` (`core/tests/it/sigils_traits.rs`), and
  `SigilCard::carried` for `carried()` (`core/tests/it/sigils_luck.rs`).
- **Whose GY a sigil means:** write `$user.sigil_graveyard` for "your GY" in
  Spirit Mode's sigils and groups, not `$user.graveyard`: it is the opponent's
  for a player with `passive_uses_opponents_graveyard()` (Vampire Lord). Keep
  `$user.graveyard` for what adds to the hand or Deck, and for `spirit_monster`.
  One that sends cards from the Deck asks `sigils_use_opponents_graveyard()` and
  sends `top_of_deck($opp, n)` then. `opponents_graveyard_is_zombie()`: the
  monsters there, and those Summoned from there, are Zombies too.
- **`can_normal_summon_from_graveyard(<filter>)`** (Skull Servant): those
  monsters can be Normal Summoned as if they were in the hand; leaving the field
  banishes them. In a test, `hand_idx` is `action::GRAVE_HAND` + its place.
- **`refills_empty_deck(card)`**, with a `limit:`: the GY and banished cards are
  shuffled into an empty Deck before a draw (Skull Servant).
- **`when(inflicted_damage($user))`**: damage they inflicted, by battle or effect
  (Drain the Man). **`when(destroyed_or_tributed($user))`**: a monster they
  controlled, Tokens too; `$event.amount` is its Level (Pumpking).
  **`when(monster_destroyed($opp, by = $user))`**: by battle or their effect.
- **`set_card(<monster>)`** Sets a monster from the Deck (Haunted Castle).
- **Lasting rules used a number of times:** `limit:` with `continuous:`, in an
  effect of its own ("Once per turn, a Defense Position monster you control
  cannot be destroyed by battle": Gaia Plate). It holds until it is used up,
  and is used only when nothing unlimited does the same (rule
  `limited-rules-are-used-when-needed`). Only
  `cannot_be_destroyed_by_battle`, `cannot_be_destroyed_by_effects`, `can_change_position_at_once`,
  `additional_normal_summon`, `normal_summon_without_tributing`,
  `can_attack_directly` and `can_attack_again_in_a_row` count their uses, and `stops_battle_damage` and `stops_effect_damage` (below); another
  needs `use_sigil_rule` in the engine where it is used, and its name in
  `op::rule::LIMITED`.
- **Lasting rules** (section 8) take a filter with `controlled`:
  `can_attack_directly(face_up & controlled)`. One that protects "this
  monster" on a card protects every monster the filter holds for.
- **Protection and immunity** (rules `sigil-spell-trap-immunity`,
  `sigil-immunity-from-spell-traps`), each with a filter. The filter alone
  says whether face-down monsters are covered: leave `face_up` out if they are.
  - `unaffected_by_spell_traps(<filter>)`: no Spell or Trap changes, targets
    for a change, negates, moves or destroys them, their controller's own
    neither, but "The Sanctuary in the Sky" still does (Blessing of Mars).
    `unaffected_by_opponents_spell_traps(<filter>)`: only the opponent's
    (Agents of Heaven). Neither stops sigils or monsters' effects.
  - `cannot_be_targeted_by_opponents_spell_traps(<filter>)` and
    `cannot_be_destroyed_by_opponents_spell_traps(<filter>)` (Invincible).
  - `control_cannot_switch(monster & owned & controlled)` (Loyalty).
- **The weakest or strongest monster:** `your_weakest` and `your_strongest`
  (filters): of its controller's face-up monsters, the one with the lowest or
  highest ATK. One monster only: the leftmost, if several tie (rule
  `one-weakest-monster`; Protect the Weak).
- `one_less_tribute(<filter>)`: those monsters take 1 Tribute less for each
  copy (rule `one-less-tribute`; Tribute-Free).
- `negates_activated_spells()` and `negates_activated_traps()`: every Spell or
  Trap either player activates has its effect negated, even if the card has
  left the field as it resolves. For the face-up ones, add `negate(spell)` or
  `negate(trap)` in the same list (rule `no-more-spells-or-traps`).
- `no_traps_on_normal_summon(<filter>)`: no Trap can be activated until the
  chain after the Normal Summon ends (Tactical Espionage).
- `unaffected_by_opponents_monsters(<filter>)`: by the effects of the
  opponent's monsters only (Level Up Chain).
- `negates_own_monster_effects()`: each monster effect its player activates,
  from anywhere, is negated as it resolves. For the face-up ones' other
  effects add `negate_effects(monster & controlled)`, which doesn't stop
  activations; `negate(...)` would (rule `iron-silence`).
- **Attacks:**
  - `attack_in_defense_with_def(<filter>)`: those in face-up Defense Position
    can attack, and battle with their DEF (Shield Bash).
  - `one_more_attack(<filter>)`: 1 attack more than they have, however many
    copies (Berserker's Pact).
  - `must_attack(<filter>)` from a sigil holds for every attack a monster
    still has. `must_conduct_battle_phase()`: they can't skip it, a monster or
    not (rule `berserkers-pact`).
  - `cannot_attack(normal_summoned_this_turn & controlled)`: Normal Summoned
    this turn; not Set, Flip or Special Summoned (Conscription Drum).
- **Normal Summons:**
  - `summon_or_set_without_tributing(<filter>)`: of monsters in the hand
    (`owned & level >= 5`); not those that take 3 Tributes by their own text
    (rule `no-tributes-needed`; Anime Rule #3).
    `normal_summon_without_tributing(...)` doesn't let them be Set.
  - `normal_summons_per_turn(2)`: that many Normal Summons or Sets each turn,
    in any mix; the highest counts, copies don't add up (Conscription Drum).
  - `can_normal_summon_in_defense()`: as they Normal Summon, its player is
    asked face-up Attack or Defense Position, before any Tribute (rule
    `normal-summon-in-defense`; Anime Rule #1).
  - `can_tribute_spell_traps_for(<filter>)` with a `limit:`: for the Tribute
    Summon or Set of a monster in the hand it holds for (`owned`), the Spells
    and Traps its player controls can be Tributed as monsters are. The use goes
    only when one is (rule `illusionary-tribute`). In an action's `tributes`
    they are numbers from `action::SPELL_TRAP_TRIBUTE` on
    (`action::tribute_ref`).
- **Ritual Summons** (rule `ritual-sigils`; `core/src/engine/sigil_rituals.rs`):
  - `ritual_spells_reach_deck()`: Ritual Spell Cards they activate find their
    monster in the Deck too (Ritual Archive).
  - `ritual_summons_can_banish_from_graveyard()`: monsters in their GY count as
    material, and are banished (Corpse Ritual).
  - `rituals_wait_in_extra_deck()`: the Ritual Monsters in their Main Deck go to
    the Extra Deck before the opening hands and at the start of every Draw
    Phase; their Ritual Spell Cards find them there, and then the material from
    the hand or GY is banished (Thousand-Hand Rite).
  - A script asking what a Ritual Spell could Summon uses `ritual_sources()`:
    the hand, and the Deck and Extra Deck those sigils add
    (`count(monster & ritual, ritual_sources()) > 0`: Earth Chant). Never write
    `$user.hand` there.
- **Fusion Summons** (rule `fusion-gate-sigil`): `any_monster_is_any_material()`:
  any monster as any material, as many as the Fusion Monster lists.
  `can_fusion_summon_without_materials()` (a condition) and
  `fusion_summon_without_materials()` (an act): they pick a Fusion Monster in
  their Extra Deck and it is Fusion Summoned with none (Fusion Gate).
- **Set Spells** (rule `set-spells-as-quick-play`):
  - `set_spells_act_in_opponents_turn()`: in the opponent's turn, even the one
    they were Set in (Spell Ambush).
  - `set_spells_act_as_quick_play()`: in either player's turn, from the turn
    after. `must_set_spells_first()`: no Spell Card from the hand, nor the turn
    it was Set (Spell Sanctuary).
  - `returns_to_hand_after_resolving(<filter>)` with a `limit:`: one they
    activated in the opponent's turn goes to the hand as it resolved, where it
    would go to the GY (Spell Ambush).
- `summons_gadgets_instead(<filter>)` with a `limit:`: the one monster it holds
  for that the effect of a "Gadget" monster would add to the hand is Special
  Summoned; its player picks the position (rule `gadget-call`). Put `owned &
  summonable` in the filter.
- `closes_outer_zones()`: neither player can use the first and last Monster
  Zones and Spell & Trap Zones (rule `narrow-gate`). Engine code that counts free
  zones uses `Player::free_monster_zones()` and `free_spell_trap_zones()`, never
  the empty ones.
- **ATK/DEF changes** (rules `almighty-and-stand-tall`, `field-amplifier`):
  - `atk_def_cannot_be_reduced(<filter>)`: they lose none, and the opponent's
    effects don't set, halve or switch them (Almighty).
  - `atk_def_losses_halved(<filter>)`: what they lose, added up, is halved,
    whatever the copies (Stand Tall).
  - `doubles_field_spell_gains()`: what the face-up Field Spell of its player
    adds, on either field, counts once more for each copy (Field Amplifier).
- **Cards sent to the GY:** `banish_instead()` as on a card: every card of both
  players (Dimensional Rift). `banishes_every(3)`: every third one, one count
  for the Duel (rule `the-third-gate`).
- `trap_monster` (a filter): a face-up monster that is a Trap Card (Embodiment
  of Apophis). A Trap Monster *card* in the Deck is named instead: `name ==
  zoma_the_spirit | ...` (Living Traps).
- `cannot_be_destroyed_by_effects(<filter>)` with a `limit:` also keeps the
  other cards it holds for that the same step would destroy. In one effect with
  `cannot_be_destroyed_by_battle(<filter>)` they share the use (rule
  `harpie-nest`).
- **Effects that trigger** work as described below.
- **Effects you activate** work as described at the end of this section.
- **The opening hand, the hand size limit and the draws** (rules
  `order-of-the-start-of-the-duel`, `sigil-hand-size-limit`,
  `extra-normal-draw`), each in a `continuous:` list, for the sigil's own
  player, with a plain number:
  - `opening_hand(1)`: 1 more card in the opening hand; `opening_hand(-2)`: 2
    fewer. They add up, and it is never below 0.
  - `opening_hands_are(1)`: both players are dealt that many, whatever else
    adds or takes away (Broke Man's Rulebook).
  - `hand_limit(3)`: "Your hand size limit is 3". `hand_limit_change(3)`: 3
    more; `hand_limit_change(-2)`: 2 fewer.
  - `extra_normal_draw(1)`: "Draw 1 additional card for your normal draw".
  - `only_draws_from_deck()`: "You cannot add cards from your Deck to your
    hand except by drawing them". `cannot_add_from_deck()`: the same once the
    Duel has started, so what sigils do as it starts isn't stopped (Ashen
    Droll); `only_normal_draws()`: no card is added to the hand from anywhere
    but the field, and the only draw is the normal one, 1 card (rule
    `ashen-droll`).
- **What its player can Summon or Set** (`continuous:`; rules
  `shield-breaker`, `tribute-payment`):
  - `cannot_special_summon()`: "You cannot Special Summon". For both players:
    `no_special_summons()`.
  - `cannot_set_monsters()`: no Normal Set. `cannot_summon_in_defense()`: no
    Special Summon in Defense Position either, and no effect that would do one
    is activated. The engine finds those effects by their scripts
    (`position = defense`, `set` or `attack_or_set`), so a new card needs
    nothing.
  - `more_tributes(1)`: each Tribute Summon and Tribute Set takes that many
    more. `cannot_tribute_to_summon()`: none can be done; a monster Summoned
    without Tributing still can (`cannot_tribute_summon()`, below, stops that
    too).
- `original_stats_swapped(<filter>)` (`continuous:`): the original ATK and DEF
  of those face-up monsters are each other's (rule `reversed-might`). The
  filter can't test ATK or DEF.
- **Damage and LP** (rules `order-of-damage-changes`, `order-of-lp-gains`,
  `order-of-lp-costs`), each in a `continuous:` list. The engine puts them in
  order (`core/src/engine/sigil_damage.rs`): a script only says what it does,
  and a curse's multiplier applies after the sigils' by itself. The first
  argument is whose damage or LP it is; a multiplier is `3 / 2`, `1 / 2`, `2`
  or `0`:
  - `battle_damage_taken($opp, 3 / 2)`: battle damage they take. Both kinds:
    `damage_taken($user, 1 / 2)`.
  - `effect_damage_taken($opp, 1 / 2)`: effect damage they take, whoever
    inflicts it. "Effect damage **you inflict** to your opponent":
    `effect_damage_inflicted($opp, 3 / 2)`.
  - `effect_damage_less($user, 400)`: "reduce that damage by 400 (min. 0)";
    with `inflict = true`, the opponent takes what it takes off.
  - `battle_damage_doubled_with(<filter>)`: the battle damage the opponent
    takes from battles with a monster it holds for (Bedrock).
  - `battle_damage_becomes_effect_damage($opp, 1 / 2)`: that much of it
    (Scorching Strikes).
  - `stops_battle_damage($user[, turn = $opp])` and `stops_effect_damage($user[,
    from = card])` with a `limit:` : "the first time you would take ... damage,
    you take no damage instead". `from = card`: not a sigil's or curse's.
  - `lp_gains($user, 1 / 2)`: LP they gain. `cannot_gain_lp($user)`.
  - `lp_changes_reversed($user | $opp)`: effect damage and LP costs become LP,
    LP gained becomes damage (Reversed Remedy). `effects_reversed(...)`: the
    same but for costs, with `by = $user` only by the holder's effects (Effect
    Reverser).
  - `activation_cost(spell, 300)`, `trap` or `monster`: the LP its player pays
    to activate one, before the card's own cost. "monster" is any monster
    effect that activates.
  - `saved_at_zero($user, 1000)` with `limit: once_per_duel`: "if your LP
    become 0, your LP become 1,000 instead and you do not lose the Duel" (rule
    `phoenix-feather`). The run then uses the sigil up (`consumed_on_save` in
    its data) or pays its `saved_coins`.
- **Coins and dice** (rule `coin-and-die-sigils`), each in a `continuous:`
  list, for the sigil's own player. Every toss and roll goes through
  `core/src/engine/luck.rs`, so they work on every card's:
  - `weighted_coins(chosen(), 2)`, `weighted_dice(chosen(), 3)`: the face or
    number they chose as they gained the sigil (the data's `choose`, `pick:
    coin` or `die`) is that many times as likely.
  - `tosses_again_once_per_turn()`: Let's Go Gambling.
  - `chooses_results()`: Divine Gambler.
- **What the run counted in earlier Duels** (rule `counts-across-duels`):
  `carried()` is the sigil's number from before this Duel, to add to this
  Duel's own: `ritual_summons($user)` (their Ritual Summons this Duel) or
  `turn_count()` (this turn's number; `turn_of($user)`: it is their turn). `boost(controlled, 100, 0, per =
  carried() + ritual_summons($user))` (Ritual Scar). Which count a sigil gets
  is in `RogueRun::duel_card` (`core/src/rogue/choice.rs`): another sigil that
  counts needs a line there, and its count kept in `RogueRun::record_duel`.
- **A result kept until the next one:** `remember(n)` in a sigil's effect
  keeps a number for its `declared()` all Duel (0 or more; -1 before the
  first). Jester's Coin: `remember(toss_coins(1) + 1)`, then
  `boost(controlled, 300, 300, while = declared() == 2)`.
- **`cannot_tribute_summon()`** (`continuous:`): "You cannot Tribute Summon or
  Tribute Set monsters": no Normal Summon or Set of a monster whose Level needs a
  Tribute, in any way (rule `fusion-fever`).
- **For a trigger:** `first_lp_payment($user)` (this is their first LP payment
  of the Duel), `declared_attack($user)` (they declared an attack this turn),
  `can_pay_lp($user, 500)` (write this, never `lp($user) >= 500`, before a
  `pay_lp`: Reversed Remedy makes every cost payable), and the action
  `clock_strikes($opp, 300, 100)` (Doomsday Clock).
- **A card brought in as the Duel starts** ("Once per Duel, during either
  player's Standby Phase, if you have "X" in your Deck: Add it to your
  hand"). It isn't tied to the first turn: with none in the Deck nothing
  triggers and the use is kept.
  ```
  relic final_hour {
      effect {
          label: "...";
          condition: [ during(($user | $opp).standby_phase), count(name == final_countdown & addable, $user.deck) > 0 ];
          limit: once_per_duel;
          resolve: [ add_to_hand(random(name == final_countdown & addable, 1, $user.deck)), shuffle_deck($user) ];
      }
  }
  ```
  - Always test `addable`: the card can go to the hand (false for a Token, an
    Extra Deck monster, and the Deck under `only_draws_from_deck()`).
  - `random(...)` when the text says "at random" or names one card;
    `select(..., select = true)` when the player chooses.
  - Its copies share the use ("This applies to all ... relics"):
    `limit: once_per_duel_by_name`.
  - Placed, not activated ("Place it face-up in your Spell & Trap Zone"):
    `place_face_up(...)`, with `free_spell_trap_zones($user) > 0` as a
    condition; no cost is paid. A Field Spell goes to the Field Zone: test
    `count(card, $user.field_zone) == 0`.
  - `activate_field_spell(<card>)`: that Field Spell is activated from the
    Deck, on a chain of its own (Heavenly Court).
  - `add_copy_from_outside(<cards>)`: a copy of each, from outside the Duel,
    goes to your hand (Echo Glass).
  - `summon_copy_from_outside(<monsters>)`: a copy of the first of them is
    Special Summoned to your field, ignoring its Summoning conditions; you
    choose the position (rule `copycat-mirror`).
  - `lock_names($opp, <cards>)`: they can't activate cards or effects with
    those names for the rest of the Duel. Put it before the negation, while the
    card still has its name (Royal Guard).
  - `battle_damage_this_turn($opp)`: a number: all the battle damage they took
    this turn (Labyrinth Bastion).
  - `remember_fallen(<cards>)` keeps the first of them in your GY as this
    turn's fallen one, unless there was one; `fallen()` is it, while it is
    still there (Undying Legion: "if it is destroyed, Special Summon it at the
    end of the Battle Phase").
  - `lost_equips()`, after `when(equip_spells_lost(...))`: the Equip Spells
    that monster had that are in your GY and fit another face-up monster of
    yours. `carry_equips(lost_equips())`: for each you pick that monster, or
    Done to leave it (Inherited Blade).
  - `effect_proof_until_standby_phase_ends(<monsters>)`: card effects don't
    destroy them until the end of your next Standby Phase (Seal of the Sun).
  - `union_equip(<Union>, <monster>)` also takes a Union monster from the hand
    or Deck. `lists_name_of($event.card)`, in a filter: cards whose `lists:`
    has that card (`monster & union & lists_name_of($event.card)`; Union
    Buster).
  - `shuffle_in_from_outside(parasite_paracide, $opp)`: 1 of that card, from
    outside the Duel, goes into that player's Deck.
  - `add_guardian_and_its_card($user)`: Guardian's Armory only.
  - `chosen_card` (a filter): the card chosen as the sigil was gained (Set It
    Up; in a test, `SigilCard::choice` is its number as text).
- **"During your first Standby Phase"**: `during($user.standby_phase),
  first_standby_phase()`. If it can't be used then, it is lost.
- **"Instead of conducting your normal draw"**: `when(normal_draw($user))`,
  `optional: true` and `cost: [ give_up_normal_draw() ]` (Destiny Draw).
- An event that takes a monster off the field (`monster_destroyed`...) is checked
  while it is still there: don't test `free_zones($user) > 0`, its zone counts
  as taken.
- `level_four_in_hand(owned & <filter>)`: those monsters are Level 4 in the
  hand (Shadow of Anubis); Tributes follow.
- `can_attack_when_summoned(<filter>)`: those monsters attack the turn they
  are Summoned though their own effect says they can't (Toon Kingdom).
- **Something the engine can't do yet:** don't script the sigil, or the game
  would offer it with that part missing (rule `no-shortcuts`).
- **A sigil about a card with no script** waits for that card: nobody can own it, so it would do nothing.
- **What the run does** (coins, the shop, starting LP, turn order) stays in
  the sigil's JSON (`run`, `start_lp`...), not in the script.

### Effects that trigger

```
relic dragons_claws {
    effect {
        label: "Each time a Dragon monster you control destroys an opponent's monster by battle, inflict 500 damage to your opponent.";
        condition: [ when(destroys_by_battle($user.monster_zone)), count(race == DRAGON, $event.by) > 0 ];
        resolve: [ damage($opp, 500) ];
    }
}
```

The first condition is **one** event or phase; the rest are checked as it
happens. The effect then goes on a chain (rule `sigil-effects-use-the-chain`).

| Condition | `$event.card` | `$event.by` / `$event.amount` |
|---|---|---|
| `during($user.standby_phase)`, `end_phase`, `main_phase_1_start`, `battle_phase_start` | | |
| `when(duel_start())`: the first turn's Draw Phase, the opening hands dealt | | |
| `when(normal_draw($user))`: before the normal draw, which still happens | | |
| `when(summoned($user, NORMAL \| FLIP \| SPECIAL \| TRIBUTE \| RITUAL \| FUSION))`: any of these; once for monsters summoned together | the monster | |
| `when(destroys_by_battle($user.monster_zone))` | the monster destroyed | the one that destroyed it / the destroyed monster's original ATK |
| `when(battle_damage($user.monster_zone, $opp))` | the monster that dealt it | the damage |
| `when(attack_declared($user))` | the attacker | its target (none: a direct attack) |
| `when(monster_destroyed($user[, by = battle \| effect]))`: Tokens too | the monster | by battle, the one that destroyed it / its ATK as it was destroyed |
| `when(monster_destroyed($user, by = effect, together = true))`: once for the monsters destroyed together; the filter `other_name_than_destroyed` leaves out all their names (Grandmaster's Scroll) | the first of them | |
| `when(monster_destroyed($opp, by = $user, together = true))`: "you destroy an opponent's monster by card effect", once for those destroyed together (Anime Rule #2) | the first of them | / their ATK, added up |
| `when(destroyed_to_graveyard($user))`: a monster of theirs, to their GY; `together = true`: once for those destroyed together (Immortal Dark Magic) | the monster (the first that meets the conditions) | as above |
| `when(monster_flipped($user))` | the monster flipped face-up, by a Flip Summon, an attack or an effect | |
| `when(monster_left_field($user))` | the monster, if it isn't in the hand or Deck | |
| `when(equip_spells_lost($user))`, `when(equip_spells_lost($user, by = destroyed))`: a face-up monster of theirs with Equip Spells on it left the field (was destroyed), all of them gone now. Test `count(card, lost_equips()) > 0` | | |
| `when(sent_to_graveyard($user))`: a monster, to their GY from anywhere; `by = $opp`: by the opponent's card effect | the monster | |
| `when(monster_returned_to_hand($user \| $opp))`: once for each monster | the monster | |
| `when(drew($opp))`: once for cards drawn together, not the opening hand | one of them | how many |
| `when(lp_paid($user))` | the card it was paid for (none for Chain Energy's and the Jammers' LP) | the LP paid |
| `when(lp_gained($user))`; `except = echoes`: not by any effect of a sigil that has this same condition (Healing Echo, Vampire's Feast) | the card whose effect gave them | the LP gained |
| `when(lp_lost($user))`: to damage or a cost, not to "lose LP" | | the LP lost |
| `when(rolled_die($user))`: any die an effect of theirs rolls, once its result stands; once for dice rolled together | | the result (the first die's) |
| `when(lp_cost_prevented($user))`: "Pandemonium" spares them an "Archfiend" monster's LP and they don't pay | the monster | the LP |
| `when(took_effect_damage($user))` | | the damage |
| `when(took_effect_damage($opp, by = $user))`: "you inflict effect damage to your opponent"; `except = echoes`: not by any effect of a sigil that has this same condition (Damage Echo) | | the damage |
| `when(activated($opp))`, `when(card_activated($opp))`: goes on that chain; only cards' activations (rule `sigils-answer-cards`) | the card | |

- `$event.by` is cards (`count(race == DRAGON, $event.by) > 0`,
  `return_to_hand($event.by)`): none if it is gone. `$event.amount` is a
  number (`$event.amount / 2` rounds down). Only sigils and curses have them.
- The player whose event it is may be `$user`, `$opp` or `$user | $opp`.
- **"You can":** `optional: true;` with a `prompt:`. Without it the effect is
  mandatory.
- **`limit: once_per_turn`**, **`twice_per_turn`** or **`once_per_duel`**, for each copy (rule
  `sigil-copies-have-their-own-uses`). "Each time" has none.
- **`limit: once_per_turn_by_name`** or **`once_per_duel_by_name`**: one use
  between all the copies its player has, for a text that says "(This applies
  to all ... relics.)" (rule `sigil-copies-that-share`: Solemn Relic).
- **Declared as the Duel starts** (rule `sigils-declare-as-the-duel-starts`):
  an effect with `when(duel_start())`, `maintenance: true;` and `declare(race)`
  or `declare(attribute)`; `declare_second(...)` for a second one. The sigil
  keeps them all Duel, each copy its own: its other effects read `declared()`
  and `declared_second()` (`boost(race == declared() & controlled, 300, 0)`).
- **`maintenance: true`**: no chain. Only for those listed in the rule
  `sigils-without-a-chain`, and in Spirit Mode as its texts say. With `card_activated` it is done before anyone can
  respond to that activation, and what it Summoned is answered once that chain
  has resolved (Agents of Heaven).
- `target(...)` only when the text says "target"; else `select(...)` as it
  resolves.
- Test one with `common::sigil_duel` and `run`, which uses every trigger
  (`core/tests/it/sigils_triggered.rs`).

### Effects you activate

```
relic dragon_blood_fusion {
    effect {
        label: "Once per turn: You can banish 1 ...; Special Summon 1 ...";
        limit: once_per_turn;
        cost: [ banish(select(face_up & archetype("Blue-Eyes") & material_of_your_fusion, 1, $user.monster_zone), 1) ];
        resolve: [ special_summon(select(fusion & lists_as_material($out.1) & free_summonable, 1, $user.extra_deck, select = true), ignore_conditions = true) ];
    }
}
```

An effect with no `when(...)` or `during(...)` is one its player starts in
their own Main Phase, from the Duel screen's Relics button (RB; Sigils in Spirit Mode), or the
Extra Deck's Relic button (`EXTRA_DECK_SIGILS` in
`ui/src/battle/commands.rs`). With
`speed: quick;` it can also answer a chain, in either turn.

- **What comes before the ";" is the `cost:`**, paid as it is activated.
- **It must never be offered when it can't finish.** A top-level
  `select(...)` in `resolve:` is required to have its cards; a nested one
  (`special_summon(select(...))`) isn't, so name what it needs in the cost's
  filter or a `condition:`. A cost that would use up the only card to Special
  Summon, or leave no zone for it, is refused by itself (Dragon Lord's
  Decree, Blue-Eyes Radiance).
- **No chain:** `maintenance: true;`, only for the rule
  `sigils-without-a-chain`.
- **Two effects to activate:** each needs a `prompt:`, its name in the menu
  that asks which (Oblivion Fusion Destruction).
- **"Ignoring its Summoning conditions"** is `ignore_conditions = true`, with
  `free_summonable` in the filter in place of `summonable`.

| Call | What it does |
|---|---|
| `can_fusion_summon(cards)` | A Fusion Monster can be Fusion Summoned with some of them. The `condition:` of the two below |
| `fusion_summon_with(cards[, out])` | The player picks the Fusion Monster, then its materials among the cards, sent to the GY (Fusion Time) |
| `fusion_summon_banishing(cards[, out])` | The same, banishing them (Soul Fusion) |
| `can_ritual_summon(cards)`, `ritual_summon_from(cards[, out])` | One of those Ritual Monsters, Tributing from the hand and field (Silent Rite) |
| `can_summon_spirit()`, `tribute_summon_spirit()` | Tribute Summon a Spirit monster from the hand, banishing monsters from the GY as its Tributes. It is the turn's Normal Summon (Spirit Sanctuary) |
| `materials_of_the_one_that_left()` | After `when(monster_left_field(...))`: its Fusion Materials now in the user's GY or banished (Oblivion Fusion Destruction) |
| `unaffected_until_opponents_turn_ends(cards)` | Other cards' effects don't affect those monsters till the opponent's next turn ends (Blue-Eyes Radiance) |
| `treat_as_materials(fusion, a, b)` | This turn `a` is also treated as the first material the Fusion Monster lists, `b` as the second (Tainted Goddess' Blessing) |
| `copy_monster_this_turn(cards, of)` | Their name and original ATK/DEF become that card's this turn (Mimicry) |
| `copy_monster(cards, of)` | And their Level, while they stay face-up (Perfect Adaptation) |
| `become_monster_this_turn(cards, of)` | Those face-up monsters become the face-up monster `of`'s name, Types, Attributes and Level, and their original ATK/DEF its original ones, this turn (Scapegoat Pasture) |
| `use_gift(cards)` | Those monsters used the effect the sigil gives each of them this turn (Jin Trio) |

| Filter word | Holds for |
|---|---|
| `lists_as_material(cards)` | A Fusion Monster that lists one of those cards |
| `material_of_your_fusion` | A card some Fusion Monster in your Extra Deck lists, that you could Special Summon |
| `two_named_materials` | A Fusion Monster with exactly 2 materials, named |
| `its_card_is_face_up` | A monster Summoned only while you control the card its text names, and you do (Guardian's Call) |
| `gift_unused` | A monster that hasn't used its `use_gift` this turn |
| `held_strongest` | A monster this card has as one with the highest ATK on the field, for a protection that itself changes ATK (Pole Position). Write it so, never `atk == max(...)`: that would read the ATK it is changing |
| `fusion_summoned` | A Fusion Summoned monster on the field |
| `counter_trap` | A Counter Trap Card |
| `negatable` | A card whose latest activation on the chain can be negated (Solemn Relic) |

| Lasting rule | While you have the sigil |
|---|---|
| `every_type_and_attribute(filter)` | Those face-up monsters are every Type and Attribute (Perfect Adaptation) |
| `attacked_monster_loses_atk(filter)` | An opponent's monster they attack has 0 ATK from the Damage Step to the End Phase (Jin Trio) |
| `can_change_position_at_once(filter)` | They can change position, or be Flip Summoned, the turn they came (Living Monolith) |
| `ritual_spells_need_no_tributes(card)` | Your Ritual Spells can Ritual Summon any Ritual Monster from your hand, Deck or Extra Deck with no Tributes; asked, when Tributing is possible too (Unbound Rite) |
| `additional_normal_summon(filter)` | With a `limit:`: you can Normal Summon (not Set) one of them in addition to your Normal Summon or Set. The filter sees the hand: `owned`, not `controlled` (Court Audience) |
| `normal_summon_without_tributing(filter)` | With a `limit:`: one of them can be Normal Summoned without Tributing; Tributing is still offered, and uses nothing. `owned` too (Court Audience) |
| `gains_doubled(filter)` | Those monsters gain twice the ATK and DEF from any card or sigil; losses count once (Token Resonance) |
| `field_spell_types(filter)` | Those face-up monsters are also each Type a face-up Field Spell of either player gives ATK/DEF to (Cold Blood) |
| `may_stay_on_field(filter)` | You are asked whether each Spirit monster returns to the hand (Good Spirits) |

Test one as in `core/tests/it/sigils_activated.rs`: `start` uses the sigil,
`finish` answers its picks in order.

Once compiled, a sigil or curse with a script is offered in the game
(`RogueData::gate`), and a fusion is made once the fusion itself has one.

```sh
cargo run -p duel_core --example ygoc -- --check relics     # or curses: what is left
cargo run -p duel_core --example ygoc -- --disasm frailty+  # `+`: the amplified version
python tools/rogue/parity_path.py                           # update PARITY_PATH.md
```

In a test, `common::sigil_duel(&["dark_orb"], &["frailty+"])` starts a Duel
with those on each side (`core/tests/it/sigils.rs`).

---

### Spirit Mode

Spirit Mode's sigils, groups, passives and buffs
(`docs/spirit/SPIRIT_MODE.md`) are all `sigil`s, in
`core/scripts/spirit/` (`sigils`, `groups`, `spirits`, `buffs`). Their ids are
in `assets/data/spirit/*.json`; one that Rogue Mode uses too is an error. An
effect whose text has no colon, no semicolon and no "Once per turn/Duel, you
can" starts no chain: `maintenance: true;` (rule `spirit-mode-chain-links`).
All the words below read the player's Duel Spirit, and are 0 or nothing in a
Duel without one.

| Word | |
|---|---|
| `focus` | filter: a monster of the Spirit's focus (Armory) |
| `spirit_monster` | filter: a monster with the Spirit's name (Manifest) |
| `spirit_counters($user)` | the Spell Counters on it |
| `spirit_counters_instead($user)` | how many of the counters a card removes from their field the Spirit can give (Ley Line; 0 without). A card with such a cost adds it: `condition: [ this.spell_counters + spirit_counters_instead($user) >= 3 ];`; the engine asks how many as the cost is paid |
| `spirit_counter_room($user)` | how many more it can hold now (Conduit) |
| `add_spirit_counters($user, n)` | places up to `n`, as many as it can hold |
| `remove_spirit_counters($user, n)` | in a `cost:`; check `spirit_counters($user) >= n` in `condition:` |
| `rank()` | in a group's script: its Rank now, 1 to 3. One script holds all three: `condition: [ rank() >= 2 ];` |
| `total_ranks($user)` | the Ranks of the player's active groups added up (Shared Strength) |
| `passive_removes_fewer_by()` | how many fewer counters the passive's cost removes (Quick Recall) |
| `passive_can_use_graveyard()` | the passive can Special Summon from the GY too (Second Order) |
| `equips_one_of(cards)` | filter: an Equip Spell that could be equipped to one of those cards |
| `can_be_equipped_with(cards)` | filter: a monster those Equip Spells could be equipped to |
| `equip_from_deck(card, monster)` | equips it from the Deck; it isn't activated (Armory III) |
| `coins($user)` | the coins they have now: the run's as the Duel began, less those paid in it (Treasury II, rule `coins-in-a-duel`) |
| `pay_coins($user, n)` | in a `cost:`; check `coins($user) >= n` in `condition:` (Treasury III) |
| `coins_if_you_win(n, max)` | this sigil gives its player `n` more coins if they win the Duel, `max` in all (Prize Belt) |
| `won_from_roulette` | filter: the player's own card, with the name of one won from the card roulette this run (Souvenir) |
| `weak_to(cards)` | filter: a monster weak to the Attribute of one of those monsters (Wanted Poster, rule `weak-to-an-attribute`) |
| `needs(cards)` | in a `cost:`: pays nothing, but the effect isn't offered with none of those cards (Reflection Mirror) |

Two more actions its texts need:

| Action | |
|---|---|
| `boost(cards, atk, def, until = end_of_your_next_turn)` | "until the end of your next turn": used in the opponent's turn, that is the next one (Dominoes) |
| `grow(cards, n, max)` | face-up monsters gain `n` ATK while they stay face-up, each `max` in all by this sigil (Beanstalk I, Notched Blade) |
| `flip_summonable_again(cards)` | face-down monsters that were Flip Summoned this turn can be Flip Summoned again this turn (Jack-in-the-Box III) |
| `set_level_this_turn(cards, n)` | the Level of face-up monsters is `n` until the end of this turn, while they stay face-up on the field (Stepladder) |

Events, for `when(...)`:

| Event | When |
|---|---|
| `first_spell_activated($user)` | the player activates their first Spell Card of the turn |
| `first_spell_resolved($user)` | that card has resolved (not one that was negated) |
| `spell_counters_removed($user)` | the player removes 1 or more, from the Spirit or from cards, once each time |
| `spell_counters_left_field($user)` | a card they controlled left the field with Spell Counters on it; `$event.amount` is how many (Moonlit Basin) |
| `field_monster_sent_to_graveyard($user)` | a monster they controlled goes from the field to the GY |
| `equip_card_sent_to_graveyard($user)` | an Equip Card they controlled goes to the GY |
| `banished_from_graveyard($user)` | a card is banished from their GY, once for each card; with `by = $user`, only by the player themselves (Pawn Ticket) |
| `set($user)` | the player Set a monster (Tribute Set too), or Special Summoned one face-down; `$event.card` the monster (Sleepover) |
| `finished_attack($user)` | the end of the Damage Step of an attack by a monster of theirs, `$event.card`, that is still on the field (Smoke Pellet) |
| `destroyed_by_group_effect($user)` | a group's effect of theirs destroys a card, once for each card |

In `continuous:`:

| Rule | |
|---|---|
| `equip_cards_hold_spell_counters(n)` | Equip Cards they control that are on a monster can hold Spell Counters, `n` at most (Inlaid Gem) |
| `spirit_counters_removed_instead(n)` | where a card they control removes Spell Counters from their field, any of those can come from their Duel Spirit instead, and `n` more (Ley Line) |
| `spirit_holds_six_counters(cond)` | while `cond`, the Spirit can hold 6 (Arcana II) |
| `counts_as_two_tributes(filter), double_tribute(filter)` | together, in one `continuous:`: monsters of the first filter can be 2 Tributes for a Tribute Summon or Set of one of the second (Baby Dragon) |
| `battle_level($user)` | a number: the Level of that player's monster in the battle being fought, until the end of the Damage Step even if it is destroyed; 0 with none, or face-down (Giant Slayers II) |
| `tributed_growth()` | a number, with `when(summoned($user, TRIBUTE))`: the ATK the monsters Tributed for it had by `grow` (Beanstalk II) |
| `event_def()` | a number, with `when(monster_destroyed(...))`: the DEF the monster had as it was destroyed (Hornet Nest III) |
| `can_attack_twice_in_a_row(filter)` | a monster it holds for that attacked once can attack a second time, before another attacks (Overwhelming Numbers) |
| `equip_sent_instead(filter)` | if a monster it holds for would be destroyed, by battle or by anything else, its player can send an Equip Card on it to the GY instead (Dented Shield) |
| `can_attack_again_in_a_row(filter)` | a monster it holds for that attacked can attack once more than it could, before another attacks; with `limit: once_per_turn;`, one of them each turn (Baby Dragon) |
| `raises_ranks(filter)` | while a face-up card fits, each active group is 1 Rank higher, III at most (True Form) |
| `passive_removes_fewer(n)` | what `passive_removes_fewer_by()` reads (Quick Recall) |
| `passive_reaches_graveyard()` | what `passive_can_use_graveyard()` reads (Second Order) |

What a sigil or a group's Rank does outside Duels (coins, the shop, the card
roulette) isn't script: it is `run` in `sigils.json`, `rank_run` in
`groups.json`. A group with nothing to do in a Duel still needs an empty
script, to count as active: `sigil pot_luck { }`.

Tests: `core/tests/it/spirit_effects.rs`.

The Dragon sigils' (`docs/spirit/sigils/12_dragons.md`), in the file's order:

| Event | `$event.card` |
|---|---|
| `when(monster_burnt($user))`, `(..., by = group)` | a Dragon or focus monster of the player's destroyed a monster by battle, or their group's effect destroyed some; the group's only with `by = group` (Backdraft, Scorch Mark) |
| `when(normal_spell_resolved($user))` | the Normal Spell Card they activated, still on the field, when a Dragon of theirs could be equipped with it (Spelleater) |
| `when(spell_lost_its_dragon($user))` | the Normal Spell Card that was on a monster that left the field, where it went (Hiccup) |
| `when(rider_dismounted($user))` | the focus monster on a Dragon that was destroyed, still in its Spell & Trap Zone (Dragonriders III) |

| Value | |
|---|---|
| `breathers(cards)` | the user's monsters Breath could use on those targets |
| `behind_burnt()` | the Spell/Trap Cards behind the monsters `monster_burnt` is about (from Rank II beside those too) |
| `spelleater_rank()` | the Rank of the user's Spelleater, 0 while it isn't active |
| `can_apply_swallowed()`, `can_mount()` | a condition: Spelleater's effect can be used at this time; Dragonriders' has a monster to equip |
| `tally()` | what this sigil has counted this Duel with `add_to_tally()` (Hidden Potential) |
| `destroyed_in_defense()` | a condition: the monster `destroys_by_battle` is about was the one attacked, in Defense Position (Spiral Charge) |
| `fusions_by(cards, leaving)` | of those Fusion Monsters in the Extra Deck, the ones the user could Fusion Summon once the other cards have left (Ultimate Fusion). In a cost, with `needs` |
| `gaia_and_his_mount(cards)` | those 2 cards, if one is a "Curse of Dragon" the user controls and the other the "Gaia The Fierce Knight" that rides it; else none (Gaia the Dragon Champion) |
| `appliable_spells(cards)` | of those, the Normal Spell Cards in a GY the user could apply now, cost and all |

| Filter | A card that |
|---|---|
| `rested` | didn't attack in its controller's last turn (Smoke Ring) |
| `nothing_behind`, `behind_attacked` | has no Spell/Trap Card behind it; is behind the monster being attacked |
| `normal_spell` | is a Normal Spell Card |
| `holds_a_spell`, `can_swallow` | is a monster equipped with one by Spelleater; is a Dragon of the player's that could be |
| `summoned_by_spirit_counters` | was Tribute Summoned by removing Spell Counters from the Duel Spirit (Feeding Time) |
| `equipped_with_warrior` | is a monster equipped with a Warrior monster (Spiral Charge) |
| `can_change_mount` | is a rider another Dragon could be equipped with (Reins) |

| Action | |
|---|---|
| `breathe(cards)` | the user picks who breathes on those targets; `$out` is the targets if they did |
| `burnt_column()` | the user picks one of those monsters; `$out` is the Spell/Trap Cards behind it |
| `close_zones(cards)`, `close_burnt_zones()` | the zones those cards were in (the monsters `monster_burnt` is about) can't be used until the end of the opponent's next turn |
| `move_to_another_zone(card)` | the user picks another free Spell & Trap Zone of its controller's for it |
| `swallow_spell(card)`, `equip_swallowed(card, monster)` | the user picks the Dragon equipped with that Spell Card, or none; it is equipped to that monster |
| `apply_spell(card)` | the user applies that Normal Spell Card in a GY after this effect: cost, targets and all |
| `fusion_summon_one_of(cards)` | the user Fusion Summons one of those Fusion Monsters with no Fusion Materials, whatever its cost was |
| `add_to_tally()` | 1 more for `tally()` |
| `mount_rider()`, `change_mount(card)` | the user picks the Dragon, then who rides it; the Dragon that rider goes to |

| `continuous:` | |
|---|---|
| `one_breather_can_attack()`, `rested_breathe_double()`, `can_breathe_after_spell()` | what Second Wind, Held Breath and Aftertaste change about Breath |
| `opponent_fills_behind_monsters()` | the opponent's Spell/Trap Cards go behind their monsters first (Chimney) |
| `swallows_opponents_spells()`, `swallowed_counters_from_anywhere()` | what Magpie Feather and Deep Gullet change about Spelleater |
| `warriors_only_ride()` | the user can't Summon Warrior monsters, but by Dragonriders' Rank III: they ride from the hand (Level 5 or higher: Tribute 1 monster), and instead of a Ritual or Fusion Summon (Gaia the Dragon Champion) |
| `dragons_never_ride()` | the user's Dragonriders can't equip Dragon monsters (Gaia the Dragon Champion) |
| `rider_one_level_higher()`, `two_riders()`, `strong_warriors_ride_any()` | what Stirrups, Two-Seat Saddle and Born to Ride change about Dragonriders |
| `rider_sent_instead(filter)` | as `equip_sent_instead`, with a rider (Leap Clear) |
| `two_swallowed_spells()`, `applied_spell_can_stay(filter)` | what Second Stomach and Never Full change about Spelleater |
| `can_breathe_from_hand(filter)` | those monsters in the hand can breathe, and then can't be Summoned that turn (Caged Fury) |
| `can_tribute_one_less(filter)`, `spirit_counters_for_tributes(filter)` | how a monster in the hand can be Tribute Summoned: with 1 less Tribute (Blue-Eyes White Dragon); removing 2 Spell Counters from the Duel Spirit for each Tribute (Curse of Dragon). Never a Set |

How Spelleater applies a Spell Card is in `engine/spelleater.rs` (its script only says when).
A ridden Dragon is a card of its own with both cards' effects (`core/src/ridden.rs`): compare
ids with `ridden::same`, or take the Dragon's with `ridden::plain`.

The Zombie sigils' (`docs/spirit/sigils/14_zombies.md`), in `core/src/engine/graves.rs` but for the simplest:

| Word | |
|---|---|
| `when(battles($user))` | a face-up monster of the player's is in a battle that reaches damage calculation (a direct attack too), once for each of the two; `$event.card` the monster, `$event.by` the other. `boost(..., until = damage_calculation)` lasts until the end of the Damage Step (Possession) |
| `answers_a_raise()` | a condition, with `when(card_activated($opp))`: that card answers a monster's Special Summon from the user's GY, or is chained to an effect that could Special Summon one from there (Will-o'-the-Wisp). An effect that can says so by itself: the compiler looks for `special_summon` of what comes from a GY |
| `banish_when_it_leaves(cards)` | an action: those face-up monsters are banished when they leave the field. `$out` is the cards (Graverise) |
| `also_treated_as(cards, ZOMBIE)` | an action: those monsters have that Type too while they are face-up on the field (Outbreak, Robber's Sack) |
| `sent_to_graveyard_instead_of_banished(filter)` | `continuous:`; if a monster it holds for would be banished, not as a cost, its player can send it to the GY instead. Asked before anything moves, by trying the step on a copy of the Duel (Unmarked Grave, with `limit: once_per_turn;`) |
| `can_tribute_from_graveyard_for(filter)` | `continuous:`; monsters in the player's GY can be banished as Tributes for the Tribute Summon, not the Set, of a monster in the hand it holds for (Family Plot). `Action::NormalSummon` numbers them from `action::GRAVE_TRIBUTE` |

A cost that banishes a card whose ATK the effect needs notes it first:
`cost: [ keep(select(...), 1), remember(sum(original_atk, $out.1)), banish($out.1) ];`, then
`declared()`. `$out.1` is where the card was.

### Recipes: common sigil shapes

Each is a sigil or curse of the game, whole. Copy the nearest, then look up in
this section what your text says differently.

| The text says | Write |
|---|---|
| "monsters you control" | `controlled` in a lasting effect, `$user.monster_zone` elsewhere |
| "Dark Magician" monster (a name in quotes, no "named") | `monster & archetype("Dark Magician")`; one card by its whole name, `name == dark_magician` |
| "Once per turn:", "Once per Duel:" | `limit: once_per_turn;`, `limit: once_per_duel;` |
| "(This applies to all ... relics.)" | `once_per_turn_by_name`, `once_per_duel_by_name` |
| "Each time ...", "If ...:" , "When ...:" | the event in `condition:`; no `limit:` unless the text has one |
| "You can" | `optional: true;` and `prompt: "...?";` (not for an effect you activate) |
| "target" | `target(...)`; without the word, `select(...)` |
| "from your Deck" | `select = true` in the `select(...)`, then `shuffle_deck($user)`; at random, `random(...)` |
| before the ";" | `cost:` |
| "ignoring its Summoning conditions" | `free_summonable`, `ignore_conditions = true` |
| "(rounded down)" | nothing: dividing does it. "(rounded up)": `(n + 1) / 2` |
| "(max. 500)" | `max = 500` |

**ATK/DEF for each of something, with a maximum** (`relics/counted.ygo`)

```
relic prismatic_menagerie {
    effect {
        label: "Monsters you control gain 100 ATK for each different Type among face-up monsters you control (max. 500).";
        continuous: [ boost(controlled, 100, 0, per = different(race, face_up, $user.monster_zone), max = 500) ];
    }
}
```

`per =` counts. Leave `max =` out when the text gives none.

**ATK/DEF while something is true** (`relics/conditional.ygo`)

```
relic last_word {
    effect {
        label: "While you have no cards in your hand, monsters you control gain 700 ATK.";
        continuous: [ boost(controlled, 700, 0, while = count(card, $user.hand) == 0) ];
    }
}
```

`while =`. A second boost with other terms is a second `boost(...)` in the same list.

**A lasting rule, a number of times a turn** (`relics/rules.ygo`)

```
relic restless_stone {
    effect {
        label: "Once per turn, a Rock monster you control can change its battle position the turn it was Summoned or Set. (This applies to all Restless Stone relics.)";
        limit: once_per_turn_by_name;
        continuous: [ can_change_position_at_once(race == ROCK & controlled) ];
    }
}
```

"(This applies to all ... relics.)" is `_by_name`. A rule with no number of times has no `limit:`.

**Something in a phase, once per turn** (`relics/phases.ygo`)

```
relic photosynthesis {
    effect {
        label: "Once per turn, during your Standby Phase: Gain 300 LP for each face-up Plant monster you control.";
        condition: [ during($user.standby_phase), count(face_up & race == PLANT, $user.monster_zone) > 0 ];
        limit: once_per_turn;
        resolve: [ gain_lp($user, 300 * count(face_up & race == PLANT, $user.monster_zone)) ];
    }
}
```

What must be true to use it goes after the `during(...)`.

**"Each time ..."** (`fusions/destroyed.ygo`)

```
relic inferno_crown {
    effect {
        label: "FIRE monsters you control gain 400 ATK/DEF.";
        continuous: [ boost(attribute == FIRE & controlled, 400, 400) ];
    }
    effect {
        label: "Each time a FIRE monster you control is destroyed and sent to your GY: Inflict 1000 damage to your opponent.";
        condition: [ when(destroyed_to_graveyard($user)), count(attribute == FIRE, $event.card) > 0 ];
        resolve: [ damage($opp, 1000) ];
    }
}
```

The first condition is the event, the next what it must have happened to. No `limit:`, and no `optional:` because the text has no "You can".

**"Once per turn, when you Summon ...: You can target ..."** (`relics/summons.ygo`)

```
relic tailwind {
    effect {
        label: "Once per turn, when you Normal or Flip Summon a WIND monster: You can target 1 Spell/Trap your opponent controls; return it to the hand.";
        condition: [ when(summoned($user, NORMAL | FLIP)), count(face_up & attribute == WIND, $event.card) > 0 ];
        optional: true;
        prompt: "Return 1 Spell/Trap your opponent controls to the hand?";
        limit: once_per_turn;
        resolve: [
            target(spell | trap, 1, $opp.field, 1),
            return_to_hand($target.1)
        ];
    }
}
```

"You can" is `optional: true;` with a `prompt:`; "target" is `target(...)`.

**Add a card from the Deck, or one that mentions a name** (`relics/summons.ygo`)

```
relic magicians_bond {
    effect {
        label: "Once per turn, if you Normal or Special Summon a \"Dark Magician\" monster: You can add 1 \"Dark Magician\" monster or card that mentions it from your Deck to your hand.";
        condition: [
            when(summoned($user, NORMAL | SPECIAL)),
            count(archetype("Dark Magician"), $event.card) > 0,
            count((monster & archetype("Dark Magician") | (name == dark_flare_knight | name == dark_magician_girl | name == dark_paladin | name == dark_sage | name == skilled_dark_magician | name == toon_dark_magician_girl | name == dark_magic_attack | name == dark_magic_curtain | name == dedication_through_light_and_darkness | name == knights_title | name == magic_formula | name == sages_stone | name == thousand_knives | name == miracle_restoring)) & addable, $user.deck) > 0
        ];
        optional: true;
        prompt: "Add 1 \"Dark Magician\" monster, or 1 card that mentions it, from your Deck to your hand?";
        limit: once_per_turn;
        resolve: [
            add_to_hand(select((monster & archetype("Dark Magician") | (name == dark_flare_knight | name == dark_magician_girl | name == dark_paladin | name == dark_sage | name == skilled_dark_magician | name == toon_dark_magician_girl | name == dark_magic_attack | name == dark_magic_curtain | name == dedication_through_light_and_darkness | name == knights_title | name == magic_formula | name == sages_stone | name == thousand_knives | name == miracle_restoring)) & addable, 1, $user.deck, select = true)),
            shuffle_deck($user)
        ];
    }
}
```

A card that "mentions" a name has it in quotes in its text. List those cards by name (search `cards.db`; compare with upstream's list) and add a test that finds one missing (`core/tests/it/sigils_dark_magician.rs`). The same filter goes in the condition, so it is never asked with nothing to add.

**Special Summon from the Deck for a monster lost** (`fusions/destroyed.ygo`)

```
relic storm_conduit {
    effect {
        label: "Thunder monsters you control gain 600 ATK. Thunder monsters you control gain 300 more ATK for each other face-up Thunder monster on the field.";
        continuous: [
            boost(race == THUNDER & controlled, 600, 0),
            boost(race == THUNDER & controlled, 300, 0, per = count(face_up & race == THUNDER, ($user | $opp).monster_zone) - 1)
        ];
    }
    effect {
        label: "Once per turn, when a Thunder monster you control leaves the field: Special Summon 1 Thunder monster from your Deck.";
        condition: [ when(monster_left_field($user)), count(race == THUNDER, $event.card) > 0 ];
        limit: once_per_turn;
        resolve: [ special_summon(select(monster & race == THUNDER & summonable, 1, $user.deck, select = true)) ];
    }
}
```

`summonable` in the filter; with "ignoring its Summoning conditions", `free_summonable` and `ignore_conditions = true`. For monsters destroyed together that count once: `together = true` in the event (Immortal Dark Magic).

**Two things, each done if it can be** (`fusions/summons.ygo`)

```
relic immortal_dark_magic {
    effect {
        label: "Spellcaster and \"Dark Magician\" monsters you control gain 600 ATK.";
        continuous: [ boost((race == SPELLCASTER | archetype("Dark Magician")) & controlled, 600, 0) ];
    }
    // It does what it can: with no zone, or none of them in the Deck, the
    // other half still happens.
    effect {
        label: "When you Normal Summon a Spellcaster monster: You can Special Summon 1 \"Dark Magician\" monster from your Deck, and add 1 card that mentions \"Dark Magician\" from your Deck to your hand.";
        condition: [
            when(summoned($user, NORMAL)),
            count(face_up & race == SPELLCASTER, $event.card) > 0,
            free_zones($user) > 0 & count(monster & archetype("Dark Magician") & summonable, $user.deck) > 0 | count((name == dark_flare_knight | name == dark_magician_girl | name == dark_paladin | name == dark_sage | name == skilled_dark_magician | name == toon_dark_magician_girl | name == dark_magic_attack | name == dark_magic_curtain | name == dedication_through_light_and_darkness | name == knights_title | name == magic_formula | name == sages_stone | name == thousand_knives | name == miracle_restoring) & addable, $user.deck) > 0
        ];
        optional: true;
        prompt: "Special Summon 1 \"Dark Magician\" monster and add 1 card that mentions it, from your Deck?";
        resolve: [
            if(free_zones($user) > 0 & count(monster & archetype("Dark Magician") & summonable, $user.deck) > 0, [
                special_summon(select(monster & archetype("Dark Magician") & summonable, 1, $user.deck, select = true))
            ]),
            if(count((name == dark_flare_knight | name == dark_magician_girl | name == dark_paladin | name == dark_sage | name == skilled_dark_magician | name == toon_dark_magician_girl | name == dark_magic_attack | name == dark_magic_curtain | name == dedication_through_light_and_darkness | name == knights_title | name == magic_formula | name == sages_stone | name == thousand_knives | name == miracle_restoring) & addable, $user.deck) > 0, [
                add_to_hand(select((name == dark_flare_knight | name == dark_magician_girl | name == dark_paladin | name == dark_sage | name == skilled_dark_magician | name == toon_dark_magician_girl | name == dark_magic_attack | name == dark_magic_curtain | name == dedication_through_light_and_darkness | name == knights_title | name == magic_formula | name == sages_stone | name == thousand_knives | name == miracle_restoring) & addable, 1, $user.deck, select = true))
            ]),
            shuffle_deck($user)
        ];
    }
    effect {
        label: "When a \"Dark Magician\" monster you control is destroyed and sent to the GY: Special Summon 1 monster that mentions \"Dark Magician\" from your Deck or Extra Deck, ignoring its Summoning conditions.";
        condition: [
            when(destroyed_to_graveyard($user, together = true)),
            count(archetype("Dark Magician"), $event.card) > 0,
            count((name == dark_flare_knight | name == dark_magician_girl | name == dark_paladin | name == dark_sage | name == skilled_dark_magician | name == toon_dark_magician_girl) & free_summonable, $user.deck | $user.extra_deck) > 0
        ];
        resolve: [
            special_summon(select((name == dark_flare_knight | name == dark_magician_girl | name == dark_paladin | name == dark_sage | name == skilled_dark_magician | name == toon_dark_magician_girl) & free_summonable, 1, $user.deck | $user.extra_deck, select = true), ignore_conditions = true),
            shuffle_deck($user)
        ];
    }
}
```

Each half is in an `if(...)`, and the condition holds when either can be done.

**A card brought in as the Duel starts** (`relics/start.ygo`)

```
relic final_hour {
    effect {
        label: "Once per Duel, during either player's Standby Phase, if you have \"Final Countdown\" in your Deck: Add it to your hand.";
        condition: [ during(($user | $opp).standby_phase), count(name == final_countdown & addable, $user.deck) > 0 ];
        limit: once_per_duel;
        resolve: [ add_to_hand(random(name == final_countdown & addable, 1, $user.deck)), shuffle_deck($user) ];
    }
}
```

See "A card brought in as the Duel starts" above for the rest.

**An effect you activate, with a cost** (`relics/activated.ygo`)

```
relic dragon_blood_fusion {
    effect {
        label: "Once per turn: You can banish 1 \"Blue-Eyes\" or \"Red-Eyes\" monster you control; Special Summon 1 Fusion Monster from your Extra Deck that lists the banished monster as Fusion Material, ignoring its Summoning conditions.";
        limit: once_per_turn;
        cost: [ banish(select(face_up & (archetype("Blue-Eyes") | archetype("Red-Eyes")) & material_of_your_fusion, 1, $user.monster_zone), 1) ];
        resolve: [ special_summon(select(fusion & lists_as_material($out.1) & free_summonable, 1, $user.extra_deck, select = true), ignore_conditions = true) ];
    }
}
```

No `when(...)`: it is used from the Relics button. The cost's filter names what the resolution will need.

**Damage changed** (`cursed/damage.ygo`)

```
relic duelists_wager {
    effect {
        label: "Battle damage you inflict is increased by 50%.";
        continuous: [ battle_damage_taken($opp, 3 / 2) ];
    }
    effect {
        label: "Battle damage you take is increased by 50%.";
        continuous: [ battle_damage_taken($user, 3 / 2) ];
    }
}
```

A cursed relic: its boon and its curse are two effects, each with its own part of the text.

**A Type or Attribute declared as the Duel starts** (`fusions/traits.ygo`)

```
relic unstable_dna {
    effect {
        label: "At the start of each Duel, declare 1 Type and 1 Attribute.";
        maintenance: true;
        condition: [ when(duel_start()) ];
        resolve: [ declare(race), declare_second(attribute) ];
    }
    effect {
        label: "All monsters of both players, wherever they are, become that Type and Attribute.";
        continuous: [ race_everywhere($user | $opp, declared()), attribute_everywhere($user | $opp, declared_second()) ];
    }
    effect {
        label: "Monsters you control gain 100 ATK for each face-up monster on the field with that Type and Attribute.";
        continuous: [ boost(controlled, 100, 0, per = count(face_up & race == declared() & attribute == declared_second(), ($user | $opp).monster_zone)) ];
    }
}
```

The other effects read `declared()` and `declared_second()`.

**A Token with the stats of another card** (`relics/tokens.ygo`)

```
relic moth_brood {
    effect {
        label: "Once per turn, during your Standby Phase, if you control a face-up Insect monster: Special Summon 1 \"Moth Token\" with the same Level and Type as the face-up Insect monster you control with the highest ATK, and half its ATK/DEF (rounded up).";
        condition: [ during($user.standby_phase), count(face_up & race == INSECT, $user.monster_zone) > 0 ];
        limit: once_per_turn;
        resolve: [
            select(face_up & race == INSECT & atk == max(atk, face_up & race == INSECT, $user.monster_zone), 1, $user.monster_zone, 1),
            summon_tokens(moth_token, 1, position = choose, atk = ($out.1.atk + 1) / 2, def = ($out.1.def + 1) / 2, level = $out.1.level, race = $out.1)
        ];
    }
}
```

See "Tokens" below.

**A curse, with its amplified version** (`curses/damage.ygo`)

```
curse mercy {
    effect {
        label: "Your outgoing battle damage is halved.";
        continuous: [ battle_damage_taken($opp, 1 / 2) ];
    }
    amplified {
        effect {
            label: "Your outgoing battle damage is reduced to one third.";
            continuous: [ battle_damage_taken($opp, 1 / 3) ];
        }
    }
}
```

`amplified` holds every effect of that version, not only what changes.

### Tokens

```
summon_tokens(clone_token, 1, position = attack,
    atk = $target.1.atk / 2, def = $target.1.def / 2,
    level = $target.1.level, attribute = $target.1)
```

- In a sigil or curse a Token of `assets/data/rogue/tokens.json` is named like
  a card: `moth_token`, `dandelion_token`, `clone_token` (the Machine one; in
  a card's script `clone_token` is Cloning's). They are never in `cards.db`:
  only a Duel with a sigil or curse knows them. Their art is
  `assets/img/cards_cropped/<id>.jpg`. A new one: add it there, with the id
  upstream's `data/custom-tokens.json` has. Real Tokens (`sheep_token`,
  `lamb_token`) stay the real cards.
- What the Token is given, in a sigil or curse only: `atk = n` and `def = n`
  (both or neither: its original ATK/DEF), `level = n` (at least 1),
  `race = cards` and `attribute = cards` (those of the first card, as they are
  now). What is left out is as printed (rule `given-tokens`).
  `leave_damage = 500`: its controller takes that much each time it leaves the
  field, however it does (Ojamagic).
- Two Tokens in `tokens.json` with one name each need a `script` there, the
  name scripts use: `"script": "Ojamagic Token"` is `ojamagic_token`.
- Dividing rounds down; for "rounded up" write `(n + 1) / 2`.
- `summon_tokens` at the top level of `resolve:` keeps the effect from
  starting without a free Monster Zone. When something comes before it that
  should happen anyway, put it in `if(free_zones($user) > 0, [ ... ])`
  (Eternal Garden's LP).
- Examples: `core/scripts/rogue/relics/tokens.ygo` and `fusions/tokens.ygo`;
  tests: `core/tests/it/sigils_tokens.rs`.

### What the Duel screen shows

Nothing to script: the screen asks the engine (`Duel::sigils_on`, in
`core/src/engine/sigil_marks.rs`) which sigils and curses change a face-up
monster, and lists them in its info. A monster in the hand or in a pile
being picked from is asked about as if it were played now.

Only an engine change needs a line there:

| You add | Also add it to |
|---|---|
| a `rule::` about one monster on the field | `ON_FIELD` |
| a `rule::` about a monster in the hand | `IN_HAND` |
| a `Continuous::Everywhere` kind | nothing; what it makes the monster is compared with and without the sigil |
| a rule that changes ATK, DEF, Level, Type, Attribute or name, not as a boost | `other`, in `sigils_making` |
| a call that gives a monster something that lasts (`piercing_while_face_up`) | `given`, in `vm_call` (`script/calls.rs`): how deep in the stack the monsters are, and until which turn |

A `boost` in a `resolve` is noted already. An effect
that starts no chain (`maintenance: true`) sends `Event::SigilApplied`: its
face shows and the Duel Log says it takes effect.
`core/tests/it/sigils_shown.rs` tests it all.

## 10. Recipes: common card shapes

```
// A Normal Spell: no condition, the card's activation
card pot_of_greed {
    effect {
        label: "Draw 2 cards.";
        resolve: [ draw($user, 2) ];
    }
}

// An Equip Spell (a proc)
card legendary_sword {
    effect {
        label: "Equip only to a Warrior monster. It gains 300 ATK/DEF.";
        resolve: [ equip_only(race == WARRIOR, 300, 300) ];
    }
}

// A FLIP effect with a target
card magician_of_faith {
    effect {
        label: "FLIP: Target 1 Spell in your GY; add that target to your hand.";
        condition: [ when(flipped(this)) ];
        resolve: [ target(spell, 1, $user.graveyard, 1), add_to_hand($target.1) ];
    }
}

// A Trap answering a summon, re-checking its target on resolution
card trap_hole {
    effect {
        label: "When your opponent Normal or Flip Summons 1 monster with 1000 or more ATK: Target that monster; destroy that target.";
        condition: [ when(summoned($opp, NORMAL | FLIP)), $event.card.atk >= 1000 ];
        resolve: [ target($event.card, 1), destroy(all(face_up & atk >= 1000, $target.1)) ];
    }
}

// A cost, then an effect that reads what the cost took
card catapult_turtle {
    effect {
        label: "Once per turn: You can Tribute 1 monster; inflict damage to your opponent equal to half the Tributed monster's ATK on the field.";
        limit: once_per_turn;
        cost: [ tribute(select(monster, 1, $user.monster_zone), 1) ];
        resolve: [ damage($opp, sum(atk, $out.1) / 2) ];
    }
}

// An optional trigger: "You can" needs a prompt
card malevolent_nuzzler {
    effect { label: "The equipped monster gains 700 ATK."; resolve: [ equip_spell(700, 0) ]; }
    effect {
        label: "When this card is sent from the field to the Graveyard: You can pay 500 LP; place this card on the top of your Deck.";
        condition: [ when(sent_to_graveyard(this, from = field)) ];
        optional: true;
        prompt: "Pay 500 LP to place Malevolent Nuzzler on top of your Deck?";
        cost: [ pay_lp($user, 500) ];
        resolve: [ to_deck_top(this) ];
    }
}

// A card that stays, with a lasting effect
card swords_of_revealing_light {
    effect {
        label: "After this card's activation, it remains on the field, but destroy it during the End Phase of your opponent's 3rd turn. When this card is activated: If your opponent controls a face-down monster, flip all monsters they control face-up. While this card is face-up on the field, your opponent's monsters cannot declare an attack.";
        lasts: end_phases(3, $opp);
        resolve: [ flip(all(face_down, $opp.monster_zone)) ];
        continuous: [ cannot_attack($opp) ];
    }
}

// A Continuous Trap: its activation, then what it does face-up
card robbin_goblin {
    effect { label: "Activate this card."; resolve: []; }
    effect {
        label: "Each time a monster you control inflicts Battle Damage to your opponent, your opponent discards 1 random card.";
        condition: [ when(battle_damage($user.monster_zone, $opp)) ];
        resolve: [ discard(random(card, 1, $opp.hand)) ];
    }
}

// A Counter Trap: two engine effects for one text
card solemn_judgment {
    effect {
        label: "When a monster(s) would be Summoned, OR a Spell/Trap Card is activated: Pay half your LP; negate the Summon or activation, and if you do, destroy that card.";
        condition: [ when(would_be_summoned($user | $opp)) ];
        cost: [ pay_lp($user, half) ];
        resolve: [ negate_summon($event.card, 1), destroy($out.1) ];
    }
    effect {
        label: same;
        condition: [ when(card_activated($user | $opp)) ];
        cost: [ pay_lp($user, half) ];
        resolve: [ negate_activation($event.card, 1), destroy($out.1) ];
    }
}

// A Quick Effect from the hand
card kuriboh {
    effect {
        label: "During your opponent's turn, at damage calculation: You can discard this card; you take no battle damage from that battle (this is a Quick Effect).";
        from: hand;
        speed: quick;
        condition: [ during($opp.damage_calculation), takes_battle_damage($user) ];
        cost: [ discard(this) ];
        resolve: [ no_battle_damage($user) ];
    }
}

// A coin toss and a branch, damage from what was destroyed
card time_wizard {
    effect {
        label: "Once per turn: You can toss a coin and call it. If you call it right, destroy all monsters your opponent controls. If you call it wrong, destroy as many monsters you control as possible, and if you do, take damage equal to half the total ATK those destroyed monsters had while face-up on the field.";
        limit: once_per_turn;
        resolve: [
            if(call_coin(),
                [ destroy(all(monster, $opp.monster_zone)) ],
                [
                    destroy(all(monster, $user.monster_zone), 1),
                    count(card, $out.1) > 0,
                    damage($user, sum(atk, $out.1, face_up = true) / 2)
                ])
        ];
    }
}

// A summon procedure (it can still be Normal Summoned)
card the_fiend_megacyber {
    summon {
        label: "If your opponent controls at least 2 more monsters than you do, you can Special Summon this card (from your hand).";
        condition: [ count(monster, $opp.monster_zone) >= count(monster, $user.monster_zone) + 2 ];
        cost: [];
    }
}

// A Ritual Spell and its Ritual Monster; a Fusion Monster
card black_luster_ritual {
    lists: { black_luster_soldier: special_summon };
    effect { label: "..."; resolve: [ ritual_summon(black_luster_soldier) ]; }
}
card black_luster_soldier { summon_condition: special_only(by = black_luster_ritual); }
card flame_swordsman { materials: [flame_manipulator, masaki_the_legendary_swordsman]; }
```

Labels above are shortened where marked `...`; a real script has the
full text.

---

## 11. What doesn't exist yet

If a card needs one of these, or anything else this file doesn't list,
follow `references/engine-extension.md`: add it to the language, or
leave the card unimplemented and say why. Never approximate (rule
`no-shortcuts`).

- Negating a monster effect's activation (only a chain link's effect, a
  Spell/Trap Card's activation, or a summon).
- Protection from destruction or targeting (White Hole: "cannot be destroyed by that Dark Hole's effect"); several called coins.
- Counters are not shown on the card in the game yet.
- An Equip Spell being destroyed when its monster stops matching it.
- `target(...)` prompt text of its own (the UI says "Choose a target").
- `during(...)` knows the Standby Phase, End Phase, end of the Battle
  Phase and damage calculation only.
- `limit:` has no hard once-per-turn shared by different effects.
- `ritual_summon` is the plain Ritual Spell (Levels equal or more,
  Tributes from the hand or field, the monster from the hand). No exact
  Levels, other Tribute places, or summons from the GY.
- `fusion_summon()` takes no arguments: no Fusion Spells using the GY,
  Deck or banishment.
- `win(...)` is checked for cards in the hand only.
- `lock_position` takes one Type.
- `$event.destroys` sees `destroy`s only.
