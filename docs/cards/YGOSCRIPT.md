# YGOScript

Card effects written as `.ygo` source, compiled to bytecode and run by the
engine's VM: the only effects a duel runs. A card that needs a script and
has none is marked `unimplemented` in `cards.db` (`ygoc` keeps the column
up to date) and plays without its effect. The old JSON effects stay in
`cards.db` as data, unread. Card stats (ATK, Type, text) always come from
`cards.db`.

So far all of Series 1 is scripted: the effect cards of OCG Vol.1 to
Vol.7, Starter Box: Theatrical Release and Premium Pack 1 and 2 (`core/scripts/series1/vol1/vol1.ygo`,
`core/scripts/series1/starter_box/starter_box.ygo`,
`core/scripts/series1/premium_pack/premium_pack.ygo` and so on). Try them with
`seeds/<set>_effects.json` (every effect card in hand or Set) or
`seeds/<set>_duel.json` (a duel), `<set>` being `vol1` to `vol7`,
`starter_box` or `premium_pack` (and `seeds/premium_pack_exodia.json`).

Series 2 (Magic Ruler, Pharaoh's Servant, Curse of Anubis, Thousand Eyes
Bible) is being scripted in waves, in `core/scripts/series2/`: 82 of its
160 effect cards so far. `docs/cards/SERIES2_PORT.md` lists which, and
what the rest need. Seeds: `seeds/series2_spells.json`,
`seeds/series2_monsters.json`, `seeds/series2_wave2.json`,
`seeds/series2_duel.json`.

How to script a new set, step by step (and how to add what the language
lacks): `docs/cards/IMPLEMENTING_CARDS.md`.

## Where things are

| | |
|---|---|
| `core/scripts/**/*.ygo` | the sources |
| `core/scripts/procs.ygo` | the `proc`s and `template`s cards share |
| `core/src/script/` | the compiler: `lexer`, `parser`, `expand` (procs, templates, shorthands), `compile`, the instruction set (`op`), smart shorts (`smart`), the file format (`file`), header loading (`load`), `disasm` |
| `core/src/engine/script.rs` | the VM and its actions |
| `core/examples/ygoc.rs` | the compiler command |
| `assets/data/cards/cards.dat`, `cards.idx` | the compiled output, committed like `cards.db` |

## Compiling

```
cargo run -p duel_core --example ygoc -- core/scripts -o assets/data/cards
cargo run -p duel_core --example ygoc -- --disasm legendary_sword
cargo run -p duel_core --example ygoc -- --disasm all > before.asm
cargo run -p duel_core --example ygoc -- --check VOL6
```

`--check` takes a set code, a file of names (one a line) or names and ids
joined with commas, and prints each card: needs a script (`!!`), scripted
already and where (`ok ... (don't script it again)`), needs none (`--`),
no such card (`??`), listed twice. Use it before scripting a set: its
reprints are already done.

**A card has one script.** The same card in two `card` blocks, in one
file or two, is a compile error naming the first place (`` `polymerization`
is already scripted at series1/starter_box/starter_box.ygo:8 ``): a reprint stays
where it was first scripted.

Card names in scripts (`legendary_sword`) are looked up in `cards.db` and
compiled to card codes; an unknown or ambiguous name is an error with its
file, line and column. `ygoc` then sets `cards.db`'s `unimplemented`
column: 1 for each card that needs a script (anything but a Normal Monster
or a Token) and has none. A test (`ygoscript_vol1::the_compiled_files_are_up_to_date`)
fails if the committed `cards.dat` isn't what the sources compile to.

The files carry the game's version (`major.minor.patch`), and the game
refuses a `cards.dat` compiled for another: recompile after a version bump.

## A card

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

- Fields end with `;`, steps in a list with `,`. Whitespace means nothing.
- `condition: [...]`: all must hold. `when(summoned($opp, NORMAL | FLIP))`
  or `when(flipped(this))` (a FLIP effect) is the trigger; no condition is
  an ignition effect, or a Spell/Trap's activation.
- `cost: [...]` is paid on activation, `resolve: [...]` happens on
  resolution. `target(...)` inside `resolve:` is chosen on activation.
- Filters: `face_up`, `face_down`, `monster`, `spell`, `trap`,
  `summonable` (could be Special Summoned now), `attack_position`,
  `defense_position`, `ritual` (a Ritual Monster or Spell), `effect` (an
  Effect Monster: Backup Soldier's `!effect`), `this_card` (the card whose
  effect it is: Giant Trunade's `!this_card`), `atk`, `def`, `level`,
  `race`, `attribute`, `equips` (how many cards equip it: Eternal Rest's
  `equips > 0`); `&` and, `|` or, `!` not. Numbers take `+`, `-`, `*` and
  `/` (Buster Blader's `count(...) + count(...)`). A Spell or Trap never targets itself; a monster can
  (Man-Eater Bug).
- "If it is a Spell": filter the target, `destroy(all(spell, $target.1))`.
  The same re-checks a target as it resolves: Trap Hole's
  `destroy(all(face_up & atk >= 1000, $target.1))`.
- A condition in `resolve:` (`count(monster, $target.1 | $target.2) ==
  3`) ends the resolution there unless it holds: Two-Pronged Attack
  destroys nothing unless all 3 targets are still there. Not in `cost:`.
- `lasts: end_phases(3, $opp);`: the Spell stays on the field and is
  destroyed in that player's 3rd End Phase. `continuous: [
  cannot_attack($opp) ];`: lasting effects while it is face-up (Swords of
  Revealing Light). Also `boost(race == INSECT | race == BEAST, 200, 200)`
  (a Field Spell: face-up monsters of those Types on the field; negative
  numbers weaken, Umi's `-200`) and `lock_position(race == DRAGON,
  defense)` (Dragon Capture Jar). A Field Spell or Continuous Trap with
  only `continuous:` needs no `resolve:`.
- `fusion_summon()` (Polymerization): its targets, a Fusion Monster in the
  Extra Deck and then its materials, come from the engine's Fusion rules.
- A Fusion Monster names its Fusion Materials, one card each, as a card
  field: `card flame_swordsman { materials: [flame_manipulator,
  masaki_the_legendary_swordsman]; }`. Without it, it can't be Fusion
  Summoned.
- `when(attacked(this))`: a monster attacked this card; it triggers after
  damage calculation, from the field or the GY, while the attacker is
  still there (`$event.card`). Electric Lizard:
  `cannot_attack_next_turn($event.card)`; Steel Scorpion:
  `destroy_at($event.card, end_phases(2, $opp))` (a countdown on the
  monster, counting End Phases after this turn).
- `from: hand;`: a monster's effect activated from the hand (Cocoon of
  Evolution). `equip(this card's monster, atk, def, original = true)`
  makes the numbers the monster's original ATK/DEF; `this.atk` is the
  card's own. A monster card equips from the hand to a Spell & Trap Zone;
  if its monster is gone, face-down or no longer yours, or there's no
  zone, it goes to the GY instead.
- `summon_condition: special_only(by = elegant_egotist);` (a card field):
  it can't be Normal Summoned or Set, and that card's effect summons it
  properly (Monster Reborn needs that first).
- `name == harpie_lady`: a card's name against a card.
  `special_summon(filter, count, zones)` picks as it resolves (the player
  chooses when there's a choice): Elegant Egotist.
- `add_to_hand(cards)`: from a GY or the Deck (Magician of Faith).
- `choose_player()`: the player picks a player as it resolves (Mooyan
  Curry: `gain_lp(choose_player(), 200)`).
- Zones are a player's: `$user.hand | $user.deck`, `$opp.monster_zone`,
  `($user | $opp).graveyard`. Players are a bit mask: there is no
  `$both`, `$user | $opp` is both (`($user | $opp).graveyard`,
  `summoned($user | $opp, NORMAL)`). Write a zone of both players as
  `($user | $opp).monster_zone`, not `$user.monster_zone |
  $opp.monster_zone`: one zone lookup instead of two and a union.
- Slots: `target(..., N)` fills `$target.N`; an action's last argument
  `N` fills `$out.N`.
- Named arguments come after the others: `target(..., 1, select = true)`
  makes the player pick even when there is only one choice. Since D205 the
  engine does that for any pick on the field, in a hand or a GY, so the
  flag is written only for a pick from a Deck (Thunder Dragon, the
  floaters); a Deck `target` an `equip` or `link` takes must have it, or
  the script doesn't compile. `up_to = true`: from 1 to the count (Gravedigger Ghoul;
  only an effect's last `target`). `select(..., up_to = true)` too, as it
  resolves: the player picks 1 or more and stops with Done (The Cheerful
  Coffin).
- `continuous: [ direct_attack(this) ];` on a monster: it can attack
  directly though they have monsters (Mystic Lamp).
- `ask("question")`: the effect's player answers yes or no as it
  resolves, for a "you can" in the middle of a resolution (Giant Germ's
  "you can Special Summon any number") or a choice between two costs
  (Messenger of Peace: pay 100 LP or destroy it). Put it inside `if`
  after checking that the yes can finish. `lp(player)` is a player's LP.
- `when(summoned(this, NORMAL | FLIP))`: this card was summoned so
  (Senju of the Thousand Hands, Boar Soldier).
- `continuous:` filters can be anything a card filter says:
  `cannot_attack(atk >= 1500)` (both players' monsters; Messenger of
  Peace), `cannot_attack(race == INSECT, $opp)` (Insect Barrier),
  `boost(defense_position, 0, 500)` (Chorus of Sanctuary). The filter of
  a `boost` can't read ATK or DEF. `piercing(this)` / `piercing(equipped)`
  give piercing battle damage; `attack_cost($user | $opp, 500)` charges
  every attack (Toll). `boost(this, ..., per = <condition>)` counts 1
  while the condition holds (Boar Soldier).
- `summon { condition: [...]; cost: []; }`: a summon procedure that needs
  something to hold now (The Fiend Megacyber).
- `when(battle_damage(this, $opp))`: this card inflicted battle damage to
  the opponent (Masked Sorcerer, White Magical Hat).
- `cost: [ discard(select(card, 1, $user.hand)) ]`: a `select` in
  `cost:` is picked as it activates, with the targets (not shown as
  one), and paid then; `tribute(this)` (Blast Juggler) likewise. A cost
  can't pick the Spell being activated, and a card it takes can't then be
  targeted.
- `discard(cards)`, `tribute(cards)`, `random(filter, count, zones)`
  (White Magical Hat: `discard(random(card, 1, $opp.hand))`); `card` is
  any card.
- `during(phase($user, standby_phase))` in `condition:`: a trigger as that
  phase starts (Blast Juggler; `optional: true` asks). With `speed:
  quick;`, `during(phase($opp, damage_calculation))`: usable only in
  damage calculation, and only that is (Sanga of the Thunder); with
  `this.being_attacked` and `attacking` (the attacker) and `limit:
  once_while_face_up;`. `set_atk(cards, n, until = damage_calculation)`.
- `take_control(cards, until = end_phase)` (Change of Heart): to your
  Monster Zone, back to its owner's in the End Phase. A card leaving the
  field goes to its owner's GY, hand or banishment.
- `when(activated($opp))`: answering the opponent's chain link just
  activated, `$event.card` its card. `negate_effect(cards[, out])` (Anti
  Raigeki: `negate_effect($event.card, 1), count(card, $out.1) > 0,
  ...`). `$event.destroys`: the cards that link would destroy now;
  `$event.destroys & $user.spell_trap_zone` the ones in a zone.
  `destroy_instead(this)` (Fake Trap): when that link destroys Traps of
  yours, this card is destroyed in their place (the Set ones are shown);
  it stays on the field till the chain is resolved.
- `reorder_deck_top($user, 5)` (Big Eye): the player orders the top 5
  (fewer if the Deck has fewer) in one pick: clicking numbers the cards 1
  (the top), 2, 3..., clicking one again takes it back (those after it
  move down), and Done sends the order.
- `summon { label: ...; cost: [...]; }` (a card field): a summon
  procedure: from the hand in your Main Phase, its cost paid and the card
  Special Summoned properly, no chain (Larvae Moth Tributes
  `select(face_up & name == petit_moth & turns_equipped(cocoon_of_evolution)
  >= 2, 1, $user.monster_zone)`). `summon_condition: special_only;` with
  no `by`: only its own procedure. `turns_equipped(name)`: how many of its
  controller's End Phases an Equip Card of that name has been on the
  monster (-1: none).

- `when(sent_to_graveyard(this, from = field))` (Sangan, Witch of the
  Black Forest): this card went from the field to the GY, face-up or Set,
  by any means (destroyed, Tributed, sent); a trigger that starts once
  the chain or summon in progress is done. `limit:
  once_per_turn_by_name;`: one use a turn of that effect, of all its
  copies (the card's name). `limit: once_per_turn;` ("Once per turn:"):
  one use a turn for each copy (Time Wizard).
  `cannot_activate(players, cards)`: those players can't activate cards,
  or effects of cards, with those names for the rest of the turn.
- In `continuous:`, `boost(attribute == LIGHT | attribute == ..., atk,
  def)`: every face-up monster of those Attributes on the field
  (Hoshiningen's `boost(attribute == DARK, -400, 0)` lowers).
  `boost(this, atk, def, per = <int expression>)`: this card gains that
  much for each counted (Shadow Ghoul: `per = count(monster,
  $user.graveyard)`; Muka Muka: `count(card, $user.hand)`), recounted
  whenever its stats are read.
- `pay_lp(player, n)` or `pay_lp(player, half)` in `cost:` (Seven Tools of
  the Bandit, Solemn Judgment): it can't be activated with less than `n`
  LP.
- Counter Traps (Spell Speed 3): when a chain's last link is a Counter
  Trap, only a Counter Trap can answer it.
  `when(would_be_summoned($user | $opp))`: a window as a monster is
  Normal, Tribute, Flip or Special Summoned by its own procedure (Great
  Moth), before it succeeds: only effects with this event are offered in
  it, and it opens only if one can be used. `negate_summon($event.card[,
  out])`: the summon fails (no "summoned" window, no FLIP effect, a
  Normal Summon is still used); the card stays where it is for the script
  to `destroy($out.1)`. A summon by a card's effect (Monster Reborn,
  Polymerization) is part of that effect: it can't be negated.
  `when(card_activated($user | $opp))`: answering a Spell or Trap Card's
  activation, the chain's last link (`count(spell, $event.card) > 0` for
  a Spell only); `negate_activation($event.card[, out])` negates it.

- `call_coin()` (Time Wizard, Goddess of Whim): the player calls Heads or
  Tails, the coin is tossed; true if they called it right. `if(condition,
  [ steps ], [ steps ])` runs the one list or the other (the second may be
  left out); a condition step inside one ends the resolution as anywhere
  else. No `target` inside an `if`.
- Arithmetic: `+`, `-`, `*`, `/` (rounded down; by 0 makes 0):
  `this.atk * 2`. `sum(atk, cards)` or `sum(atk, filter, zones)` adds up
  a stat; for monsters a `destroy` just took off the field, the ATK they
  had there face-up (0 if Set): Time Wizard's `destroy(all(monster,
  $user.monster_zone), 1), count(card, $out.1) > 0, damage($user,
  sum(atk, $out.1, face_up = true) / 2)`. Such cards still count as
  `card` for the rest of that step. Without `face_up = true` a Set one
  counts its ATK (Catapult Turtle's Tribute).
- `set_atk(cards, n, until = end_of_turn)`: its ATK is `n` till this turn
  ends (Goddess of Whim's `this.atk * 2`).
- `continuous: [ win(condition) ];` with `from: hand;` (Exodia the
  Forbidden One): checked whenever anything happens; when it holds for a
  card in a player's hand, that player wins the Duel.
- `ritual_summon(monster)` (a Ritual Spell: Black Luster Ritual): it can
  be activated while that monster is in the hand, the player has
  monsters in the hand or on the field whose Levels make its Level, and
  a Monster Zone is free. As it resolves, the player picks the Tributes
  together, taking picks back as they like (only cards that still leave
  a way to finish are offered: Levels that make the Level or more, none
  more than needed); once the Levels are made they confirm ("Tribute
  these cards?"), then choose its position (face-up Attack or Defense).
  They are Tributed, and the monster is Ritual Summoned properly. In the engine it is one pick (`Pick`
  each, then `Pass` for Done; `Duel::pick_allowed` and `pick_complete`
  say what the picks so far allow). The Ritual Monster has
  `summon_condition: special_only(by = black_luster_ritual);`.

Vol.7 (the last of Series 1):

- A cost's `$out` reaches `resolve:`: `cost: [ tribute(select(monster, 1,
  $user.monster_zone, select = true), 1) ]; resolve: [ damage($opp,
  sum(atk, $out.1) / 2) ]` (Catapult Turtle). `select(..., select = true)`
  shows the pick even with one choice, as `target` does.
- **By default the player picks** (D205): a `select` or `target` among
  cards on the field, in a hand or in a GY is always shown, even the only
  choice. Only a forced pick from a Deck or the Extra Deck (the one card
  there to draw, add or summon) goes ahead without asking. `select = true`
  forces the pick from a Deck too (Magical Hats' 2 Spells/Traps).
- `from: hand; speed: quick;` on a monster: a Quick Effect from the hand
  (Kuriboh: `during(phase($opp, damage_calculation))`,
  `takes_battle_damage($user)`, `cost: [ discard(this) ]`,
  `no_battle_damage($user)` for that battle).
- Events: `battled(this)` (after damage calculation, before the battle's
  destruction; `$event.card` the other monster: D.D. Warrior),
  `destroyed_by_battle(this)` (The Unhappy Maiden, with
  `end_battle_phase()`), `attack_declared($opp)` (Mirror Force; `$event.card`
  the attacker), `battle_damage($user.monster_zone, $opp)` (a face-up
  card, for any of your monsters: Robbin' Goblin), and
  `sent_to_graveyard(this)` from anywhere (Sword of Deep-Seated, with
  `to_deck_top(this)`) where `from = field` is from the field only.
- `during(phase($user, end_phase))`: an End Phase trigger (Mushroom Man
  #2's optional `pay_lp`, then `give_control(this)`: to its controller's
  opponent for good).
- `lose_lp(player, n)`: LP lost, not damage (The Immortal of Thunder).
  `mark(this)` in its FLIP effect and `marked(this)` in the other: only
  once the FLIP effect resolved; the mark lasts till it is placed on the
  field again.
- `toss_coins(n)`: uncalled coins, the number of Heads (Barrel Dragon's
  `toss_coins(3) >= 2`).
- `swap_atk_def(cards, until = end_of_turn)`: original ATK and DEF
  switched (Shield & Sword).
- In `continuous:`, `attack_cost(this, n)` (Dark Elf pays `n` LP to
  attack), and for an Equip Spell `cannot_attack(equipped)` (Paralyzing
  Potion) and `boost(equipped, atk, def, per = n)` with
  `standby_phases_equipped()` (Germ Infection: -300 at each of the
  equipped monster's controller's Standby Phases).
- A Continuous Trap is two effects: its activation (`resolve: [];`) and
  what it does while face-up (Robbin' Goblin).

Series 2, wave 2:

- `link(cards)`: a Continuous Trap or a monster tied to one monster, any
  position, without equipping it (Spellbinding Circle, Invitation to a
  Dark Sleep); `cannot_attack(linked)` and `lock_position(linked)` in
  `continuous:` hold it (`equipped` and `linked` mean the same tie).
  `equip` and `link` take `control = true` (Snatch Steal: the monster is
  yours while the card is on it) and `destroy_when = leaves |
  destroyed` (Call of the Haunted: `link(special_summon($target.1,
  position = attack), destroy_when = leaves)`; Premature Burial). A
  monster's destruction destroys the Spells/Traps linked to it.
  `this.equipped` (`this.linked`) is the monster. A monster turned
  face-down is a new card to them: its Equip Cards let go of it and are
  destroyed (Snatch Steal's monster goes back; Premature Burial's stays),
  and linked cards stay, linked to nothing (Call of the Haunted then
  leaving doesn't take it). A Special Summon or taking control anywhere
  in an effect, inside `equip(...)` or `link(...)` too, needs a free
  Monster Zone to activate (Snatch Steal, Premature Burial, Call of the
  Haunted, Change of Heart), unless its cost surely empties one (Magical
  Labyrinth's `tribute(this.equipped)`). `summonable` counts a monster
  only this card's effect may summon (Wall Shadow by Magical Labyrinth).
- `from: field;`: an effect a face-up Spell/Trap uses in your Main Phase
  (Type Zero Magic Crusher's discard, Magical Labyrinth's Tribute), not
  its activation.
- A `boost` step's numbers are each card's own: `boost(all(...), atk, 0,
  until = end_of_turn)` doubles each (Limiter Removal); `original_atk`,
  `original_def` (Karate Man). `destroy_at(cards, end_of_turn)`.
- Filters see the slots (`name == $target.1.name`), and a card an action
  just took from the field keeps its name and tests in `$out` for the
  rest of the step. `destroy(cards, out, banish = true)`; `destroy` takes
  hand and Deck cards too (Chain Destruction). `$target.1.controller`
  is a player (`$target.1.controller.hand`). The `flip` (a FLIP monster)
  and `owned` (owned by the user) tests.
- `summoned($user | $opp, kinds)`: either player's summon.
  `during(phase($user | $opp, standby_phase))` with `turn_player()`
  (Burning Land).
- In `continuous:`, `attacks(this, 2)` (Hayabusa Knight) and
  `attack_cost($opp, deck = 1)` (Gravekeeper's Servant).
- `flip(cards, flip_effects = false)` (Ceasefire), `set_card(cards)`
  (Dust Tornado Sets from the hand), `skip_next(players, draw_phase |
  standby_phase | battle_phase)` (Time Seal, Solomon's Lawbook),
  `count(cards)` (how many, wherever they went) and `to_deck(cards,
  out)` (Monster Recovery).

Series 2, wave 3:

- Set Traps that answer what just happened: `when(took_damage($user))`
  (Numinous Healer), `when(sent_to_graveyard($user, from = field))` (a
  card into that player's GY: Michizure), `when(destroyed($user, by =
  $opp))` (a card of theirs destroyed on the field by an effect of the
  opponent's card: Gust), `when(set($opp))` (a monster Set, or Special
  Summoned face-down: Shadow of Eyes). Once the chain is done and nothing
  waits, each player (the turn player first) may answer in a window of
  its own. `$event.card` is the first card it happened to for which the
  effect's `condition:` holds: Michizure's `count(monster, $event.card) >
  0`, Gust's `count(spell, $event.card) > 0`.
- A card's own triggers: `when(discarded(this, by = $opp))` (Electric
  Snake, from the GY), `when(control_changed(this))` (Ameba: its owner
  uses it, the opponent controlling it; `limit: once_while_face_up`),
  `when(drew($user))` (a face-up card: Solemn Wishes, once for cards
  drawn together), `when(equipped(this))` (Gearfried the Iron Knight;
  `$event.card` is the Equip Card).
- `change_position(cards, position = attack, flip_effects = false)`
  (Shadow of Eyes), `keep_position(cards, until = end_of_turn)` (Dark
  Zebra: its controller can't change it this turn), the
  `summoned_this_turn` test (Normal or Flip Summoned this turn: Infinite
  Dismissal).

Series 2, wave 4:

- In `continuous:`, rules on the cards a filter holds for:
  `negate(trap)` (Jinzo; `negate(spell)`: Imperial Order) negates the
  effects of the face-up cards it holds for (their lasting effects,
  triggers and effects to activate on the field; a Spell or Trap that
  resolves negated), and `cannot_activate(trap)` stops them being
  activated. A negated card's own `negate` stops too; who negates whom is
  looked at two cards deep, so two that negate each other don't loop.
- `negate(cards, until = end_of_turn)` (Mystic Probe, Metal Detector,
  World Suppression, Armored Glass) negates face-up cards for the turn,
  with the tests `continuous`, `field` and `equip_card` (an Equip Spell,
  or any card equipped to a monster), and `when(equipped($user | $opp))`
  (a monster was equipped; `$event.card` is the monster).
- `cannot_set()` (Light of Intervention: a Set is a Normal Summon in
  face-up Defense Position, a face-down Special Summon is face-up, nothing
  turns face-down) and `banish_instead()` (Banisher of the Light).
- `no_spell_traps($user | $opp)` (Cold Wave: no Spell/Trap Card is
  activated or Set till the user's next turn; effects of face-up ones
  still are), `start_of_main_phase_1()`.
- A Spell with `during(phase($user, standby_phase))` is activated only in
  that Standby Phase (Curse of Fiend). `change_position(..., position =
  other)` flips a Set monster to face-up Attack.

Series 2, wave 5:

- `select(filter, n, cards, slot, by = $opp)`: the opponent picks, from
  cards shown to them (Delinquent Duo's second discard, Painful Choice's
  card, The Shallow Grave's monster in their own GY).
- `draw(player, n, slot)`: the cards drawn go in the slot (Hiro's Shadow
  Scout: `draw($opp, 3, 1), reveal($out.1), discard(all(spell, $out.1))`).
- `cards - cards`: the first without the second (Painful Choice's
  `send_to_graveyard($out.1 - $out.2)`). A step that takes cards out of
  a hand, Deck or GY moves the slots that point further along it, so
  `$out.2` still names its card after the rest left the Deck.
- `special_summon(cards, position = set, to = owner)`: each to its
  owner's field. `switch_control(this, cards)` (Invader of the Throne:
  each goes to the other's zone), `battle_phase()`, `skip_next($user,
  turn)` (Gamble). `to_deck_top` from the Deck shuffles it first (Drill
  Bug).
- In `continuous:`, `reveal_hand($opp)` (The Eye of Truth),
  `reveal_hand($user | $opp)` (Ceremonial Bell), `reveal_hand(turn_player())`
  (Respect Play).
- `when(drew($opp, outside = draw_phase))`: a Set Trap answers it in a
  window (Appropriate's activation); face-up, the same event is its
  trigger, once for cards drawn together.

Series 2, wave 6:

- `during(phase($user | $opp, battle_phase_end))`: a trigger at the end
  of that Battle Phase (Vampire Baby, Sword Hunter); the `attacked` test
  (Goblin Attack Force), `keep_position(this, until = end_of_next_turn)`.
- `destroyed_by_battle(this)`: the monsters this card destroyed by battle
  this turn, still in a GY. `equips_of(this)`: the cards equipped to it.
- `equip_monster(cards, this, atk, def)` (Sword Hunter: each to the
  user's Spell & Trap Zone as an Equip Card on this monster) and
  `equip_monster(cards, this, original = true)` (Relinquished: its
  ATK/DEF become the equipped monster's).
- In `continuous:`, `battle_substitute(equipped_monster)` (destroyed by
  battle, the monster equipped to it as a card is destroyed instead),
  `reflect_battle_damage(this)`, `cannot_change_position(filter)`, and the
  `other` test (Thousand-Eyes Restrict: `cannot_attack(other)`).

Series 2, wave 7:

- `declare(race)`, `declare(attribute)`, `declare("ATK", "DEF")`: the
  player declares (a grid of Type or Attribute icons, or buttons) → the
  index declared. A card on the field keeps it: `declared()` (DNA
  Surgery's `race_becomes(declared())`, The Regulation of Tribe's
  `cannot_attack(race == declared())`).
- In `continuous:`, `unaffected_by_spells(<condition>)` and
  `cannot_be_attacked(<condition>)` (Deepsea Warrior, The Legendary
  Fisherman: while "Umi" is face-up; a Spell's effect doesn't see them,
  nor do Equip Spells and Field Spells boost them; the Fisherman alone
  lets them attack directly), `megamorph(equipped)`, `grave_damage(300)`
  (Skull Invitation).

Series 2, wave 8:

- `declare(attribute, pick = 2, by = $opp)`: the player declares 2, the
  opponent picks 1 of them (Earthshaker). `ask(..., by = $opp)`: the
  opponent answers (Magic Drain).
- `banish(cards, back = standby(<player>, <n>))`: back at that player's
  n-th Standby Phase from now; a monster to its zone in its position
  (the zone can't be used meanwhile: Dimensionhole), another card to its
  owner's hand (Lightforce Sword).
- `top_of_deck(players, n)`; `reveal(cards, slot)` keeps them (Cyber
  Jar); cards taken from a pile leave the out slots that held them.
- `special_summon(..., position = attack_or_set)`: face-up Attack or
  face-down Defense, chosen by the player it goes to.
- `outer` in a filter inside a filter: the outer one's card (Insect
  Imitation's `level == outer.level + 1`). A Tribute's `level` is read
  after it has gone.
- `sent_to_graveyard(this, from = deck, by = $opp)` (Penguin Knight);
  `halve_attackers()` in `continuous:` (Mirror Wall).

Series 2, wave 9:

- `targets_of(cards[, where])`: what those cards' chain links target;
  `other_targets(cards[, where])`: what a single-target link could
  target instead; `retarget(card, cards)` (Fairy's Hand Mirror, Shift).
- `attack_target()`, `redirect_attack(cards)`: the attack goes on to
  that monster, with no replay (Shift).
- `equipped_to(cards)`, `move_equip(equips, monster)` (Tailor of the
  Fickle).
- In `continuous:`, `hand_cost(500)` (Chain Energy: Normal Summons, Sets,
  Spell/Trap activations and Special Summons from the hand; can't be
  done without the LP) and `unique_names()` (Kotodama).
- `when(returned_to_hand($user, by = $opp))`: a Set Trap's (Major Riot).
  `return_to_hand(cards, slot)` keeps what went back.

Series 2, wave 10 (the Toons):

- In `continuous:`, `toon(toon_world)`: the Toon attack rule (directly,
  unless the opponent has a face-up Toon: then only Toons), and
  destroyed when a face-up card of that name on the field is destroyed.
  With `summon_condition: special_only;`, a `summon { condition; cost }`
  procedure, `cannot_attack(this_card & special_summoned_this_turn)` and
  `attack_cost(this, 500)`.
- The `special_summoned_this_turn` test.

Series 2, wave 11:

- In `continuous:`, `parasite()` (Kiseitai: attacked face-down, it
  becomes an Equip Card on the attacker; `equipped_to(this)` then).
- `excavate(player, n)`: their Deck from the top down to the n-th monster
  (Morphing Jar #2, with `reveal(..., slot)`).
- `second_battle_phase()` (Weather Report).
- `free_zones()`, `lock_zones(n)`: the player picks n empty Main Monster
  Zones, either side, unusable while this card is face-up (Ground
  Collapse).

Correct targets (no shortcuts):

- `attack_options()`: the monsters the attacking monster could attack now
  (Shift's appropriate targets).
- `other_targets(<equip card>)`: the other monsters that Equip Card could
  be equipped to now (its own target); the `can_move_equip` filter test
  holds for one that has any (Tailor of the Fickle). `move_equip`,
  `retarget` and `redirect_attack` check their new target again when
  they resolve.

Series 2, wave 13:

- `declare(card_name)`: any card's name (`Action::DeclareName`), kept on
  this card; while it is face-up, cards with that name can't be used
  unless they were on the field then (Prohibition).
- `battle_phase($opp)`: in that player's Battle Phase.
- `free_zones($user)`: that player's empty usable Main Monster Zones.
- `summon_as_monsters(cards, slot)`: Spells/Traps Special Summoned as
  0/0 Normal Monsters, face-down, no effects, gone at the end of the
  Battle Phase; `shuffle_zones(cards)`: face-down monsters swap zones at
  random (Magical Hats).

Series 2, wave 12:

- `to_deck(cards, to = $opp)`: into the opponent's Deck, still the
  owner's (Parasite Paracide). A card of another player's that is
  summoned, activated or Set keeps its owner.
- `drawn(this)`: this card was drawn (any draw).
- `race_becomes(<Type>)` in `continuous:`: its controller's face-up
  monsters are that Type.
- `discarded_from_hand(<whose>)`: a Trap's activation answers a discard;
  a later effect of a face-up card answers each discard. `discarded()`
  is how many (since it was face-up, or the discard its activation
  answered); `reset_discarded()` marks them answered (Forced
  Requisition).
- `borrow(cards)`: the opponent's GY cards to this player's hand till the
  end of the turn; activating one deals them 2000 (Graverobber).

Booster 5:

- `summoned_by` (a card property, a card code): the card whose effect
  Special Summoned it (`summoned_by == monster_reborn`). In `continuous:`,
  `send_to_graveyard(<filter>)` sends the monsters it holds for to the GY
  whenever the rules are checked, while the card is face-up and not
  negated (Call of Darkness, with `cannot_activate(name == monster_reborn)`).
  Royal Decree is `negate(trap)`: a negating card is never negated by its
  own rule.

Booster 6:

- `substitute: fusion_material;` (a card field): it can stand in for any 1
  Fusion Material of a Fusion Summon (Goddess with the Third Eye, Beastking
  of the Swamps, Versago the Destroyer, Mystical Sheep #1). Never both
  materials of a 2-material Fusion; the player picks it among the
  offered sets.
- The `fusion` filter test (a Fusion Monster): Cyber-Stein's
  `special_summon(select(fusion, 1, $user.extra_deck, select = true),
  position = attack)`, Gale Dogra's `send_to_graveyard(select(monster, 1,
  $user.extra_deck, select = true))`.
- `when(discarded_from_hand($opp))` face-up answers the opponent's
  discards (Magical Thorn: `damage($opp, 500 * discarded()),
  reset_discarded()`).

### Sharing and shorthands

These are spelled out before the card is compiled (`script/expand.rs`):
the card compiles exactly as if it had written them out, so
`--disasm` shows the same code.

- **`proc name(a, b) [ steps ];`** (any file; they live in
  `core/scripts/procs.ygo`): steps several cards share. A step
  `equip_only(race == WARRIOR, 300, 300)` becomes the proc's steps with
  the arguments put in. A proc can't take a built-in function's name, and
  its `$target.N`/`$out.N` slots are the card's.
- **`template name(a) effect { ... }`** (or `summon { ... }`): a whole
  effect. The card writes `effect floater(EARTH) { label: "..."; prompt:
  "..."; }`; every field it writes replaces the template's. A template has
  no `label:` (the text is always the card's).
- **`label: same;`**: the label of the effect before it, for one text the
  engine needs two effects for (Solemn Judgment, Shift, the Toons).
- **`($user | $opp).field`**, `$opp.field`: "on the field", the Monster
  Zones, Spell & Trap Zones and Field Zone (MST's "Spell/Trap on the
  field", Final Destiny's "all cards on the field"). A face-down Magical
  Hats Spell/Trap is a monster there, not a Spell/Trap (the user's
  ruling); another Spell/Trap in a Monster Zone is still one. Not for
  "Target 1 Spell on the field ... if Set, reveal it" (De-Spell): its
  `face_down` would take face-down monsters too, so it names the Spell &
  Trap and Field Zones.
- **`during($user.standby_phase)`**, `during(($user |
  $opp).end_phase)`: phases as a player's, like zones; the same as
  `during(phase($user, standby_phase))`.
- **`either(a, b, prompt = "...")`**: "do A or B" (Mirror Wall's "pay
  2000 LP or destroy this card"): if A can be done the player is asked,
  `yes` does A, else B. A is `pay_lp(who, n)`, `tribute(select(...))` or
  `discard(select(...))` (what it needs is known); B a step or a list.
  `by = $opp`: the opponent chooses (Magic Drain).

`count(filter, zones) > 0` (also `>= 1`, `!= 0`, `== 0`, `< 1`) compiles
to `exists`, which stops at the first card that matches.

What the language means and why: `.claude/ideas/ygoscript/DECISIONS.md`
(D1–D213) and `COMPILE.md` there (the bytecode).

## Functions so far

`all(filter, zones)`, `count(filter, zones)`, `min`/`max(prop, filter,
zones)`, `select(filter, count, zones[, out])`, `target(filter, count,
zones, slot[, select = true])` or `target(card, slot[, select = true])`, `destroy(cards[, out])`,
`send_to_graveyard(cards[, out])`, `special_summon(cards[, position =
attack | defense])` (left out: the player chooses) or
`special_summon(filter, count, zones[, position = ...])`,
`add_to_hand(cards)`, `destroy_at(cards, end_phases(n, who))`,
`cannot_attack_next_turn(cards)`, `flip(cards)`,
`reveal(cards)`, `return_to_hand(cards)`, `banish(cards)`,
`change_position(cards, position = attack | defense)`, `draw(player, n)`,
`equip(card, atk, def[, original = true])`,
`gain_lp(player, n)`, `damage(player, n)`, `choose_player()`,
`when(summoned(who, kinds))`, `when(flipped(this))`,
`when(attacked(this))`, `fusion_summon()`, `discard(cards[, out])`,
`tribute(cards[, out])`, `random(filter, count, zones)`,
`reorder_deck_top(player, n)`, `set_atk(cards, n, until =
damage_calculation)`, `take_control(cards, until = end_phase[, out])`,
`negate_effect(cards[, out])`, `destroy_instead(this)`,
`turns_equipped(card_name)`, `when(battle_damage(this, $opp))`,
`when(activated($opp))`, `during(phase(who, standby_phase |
damage_calculation))`, `when(sent_to_graveyard(this, from = field))`,
`when(would_be_summoned(who))`, `when(card_activated(who))`,
`negate_summon(cards[, out])`, `negate_activation(cards[, out])`,
`cannot_activate(players, cards)`, `pay_lp(player, n | half)`,
`call_coin()`, `if(condition, [...], [...])`, `sum(prop, cards)`,
`set_atk(cards, n, until = end_of_turn)`, `ritual_summon(monster)`,
`select(..., select = true)`, `sum(prop, cards, face_up = true)`,
`when(battled(this))`, `when(destroyed_by_battle(this))`,
`when(attack_declared(who))`, `when(battle_damage($user.monster_zone,
$opp))`, `when(sent_to_graveyard(this))`, `during(phase(who,
end_phase))`, `takes_battle_damage(player)`, `no_battle_damage(player)`,
`end_battle_phase()`, `lose_lp(player, n)`, `toss_coins(n)`,
`give_control(cards)`, `swap_atk_def(cards, until = end_of_turn)`,
`to_deck_top(cards)`, `mark(cards)`, `marked(cards)`,
`standby_phases_equipped()`, `ask("question")`, `lp(player)`,
`boost(cards, atk, def, until = end_of_turn)`, `to_deck(cards)` (their
Decks shuffled), `when(summoned(this, kinds))`, `special_summon(...,
position = set)`, `change_position(cards, position = set | other)`; in
`continuous:` `cannot_attack(who)`, `cannot_attack(equipped)`,
`cannot_attack(filter[, who])`, `boost(races, atk, def)`,
`boost(attributes, atk, def)`, `boost(filter, atk, def)`, `boost(this,
atk, def, per = n)`, `boost(equipped, atk, def, per = n)`,
`attack_cost(this, n)`, `attack_cost(who, n)`, `piercing(this |
equipped)`, `lock_position(race, position)`, `direct_attack(this)`,
`win(condition)`. Wave 2: `link(cards[, destroy_when = ...])`,
`equip(..., control = true, destroy_when = leaves | destroyed)`,
`destroy(cards[, out], banish = true)`, `destroy_at(cards,
end_of_turn)`, `flip(cards, flip_effects = false)`, `set_card(cards)`,
`skip_next(players, phase)`, `turn_player()`, `count(cards)`,
`to_deck(cards[, out])`, `cards.controller`, `this.equipped`; in
`continuous:` `cannot_attack(linked)`, `lock_position(equipped |
linked)`, `attacks(this, n)`, `attack_cost(who, deck = n)`. Wave 3: `when(took_damage(who))`,
`when(sent_to_graveyard(who[, from = field]))`, `when(destroyed(who, by =
who))`, `when(set(who))`, `when(discarded(this, by = who))`,
`when(control_changed(this))`, `when(drew(who))`, `when(equipped(this))`,
`change_position(..., flip_effects = false)`, `keep_position(cards, until
= end_of_turn)`. Wave 4: `negate(cards, until = end_of_turn)`,
`when(equipped(who))`, `no_spell_traps(players)`,
`start_of_main_phase_1()`, the `continuous`, `field` and `equip_card`
tests; in `continuous:` `negate(filter)`, `cannot_activate(filter)`,
`cannot_set()`, `banish_instead()`. Wave 5: `select(..., by = $opp)`,
`draw(player, n, slot)`, `cards - cards`, `special_summon(..., to =
owner)`, `switch_control(a, b)`, `battle_phase()`, `skip_next(players,
turn)`, `when(drew(who, outside = draw_phase))`; in `continuous:`
`reveal_hand(who | turn_player())`. Wave 6: `during(phase(who,
battle_phase_end))`, `destroyed_by_battle(card)`, `equips_of(card)`,
`equip_monster(cards, card, atk, def | original = true)`,
`keep_position(..., until = end_of_next_turn)`, the `attacked` and
`other` tests; in `continuous:` `battle_substitute(equipped_monster)`,
`reflect_battle_damage(this)`, `cannot_change_position(filter)`. Wave 7:
`declare(race | attribute | "a", "b", ...)`, `declared()`; in
`continuous:` `race_becomes(declared())`, `unaffected_by_spells(cond)`,
`cannot_be_attacked(cond)`, `megamorph(equipped)`, `grave_damage(n)`.
Wave 8: `declare(..., pick = 2, by = $opp)`, `ask(..., by = $opp)`,
`banish(cards, back = standby(p, n))`, `top_of_deck(players, n)`,
`reveal(cards, slot)`, `position = attack_or_set`, `outer`,
`sent_to_graveyard(this, from = deck, by = $opp)`, `halve_attackers()`.
Wave 9: `targets_of`, `other_targets`, `retarget`, `attack_target()`,
`redirect_attack`, `equipped_to`, `move_equip`, `hand_cost(n)`,
`unique_names()`, `returned_to_hand(whose, by = who)`. Wave 10:
`toon(name)`, `special_summoned_this_turn`. Wave 11: `parasite()`,
`excavate(player, n)`, `second_battle_phase()`, `free_zones()`,
`lock_zones(n)`. Wave 12: `to_deck(..., to = $opp)`, `drawn(this)`,
`race_becomes(<Type>)`, `discarded_from_hand`, `discarded()`,
`reset_discarded()`, `borrow(cards)`. Wave 13: `declare(card_name)`,
`battle_phase($opp)`, `free_zones($user)`, `summon_as_monsters`,
`shuffle_zones`. Booster 5: `summoned_by`, `send_to_graveyard(filter)` in
`continuous:`. Booster 6: `substitute: fusion_material;`, the `fusion` test.

Each action is the engine's own code (`vm_action` in
`core/src/engine/script.rs`).

## Not yet

- An Equip Spell isn't destroyed when its monster stops being of its Type.
- Negation is of a chain link's effect (`negate_effect`), a Spell/Trap
  Card's activation (`negate_activation`) or a summon (`negate_summon`);
  not of a monster effect's activation. No protection, dice or
  declarations yet: the cards that need them are unimplemented. Coins:
  one called (`call_coin()`) or several uncalled (`toss_coins(n)`); not
  several called.
- Sigils and curses have no duel effects until written in YGOScript.
- `target(...)` has no prompt text of its own.
- Only the `summoned`, `flipped`, `attacked`, `battled`,
  `destroyed_by_battle`, `attack_declared`, `battle_damage`, `activated`,
  `card_activated`, `would_be_summoned`, `sent_to_graveyard`,
  `took_damage`, `destroyed`, `set`, `discarded`, `control_changed`,
  `drew` and `equipped` events exist; `battle_damage` takes `this` or
  `$user.monster_zone`, `attack_declared` `$opp`, `discarded`,
  `control_changed` and `equipped` `this`.
- An `If ...:` condition (Elegant Egotist's) is checked on activation
  only, as PSCT means (and ygopro does); this is intended, not a gap.
- `$event.destroys` sees `destroy`s only, not a card's own move to the GY
  by other means; a `select` in that link counts every card it could
  pick.
- `during(...)` knows the Standby Phase, the End Phase and damage
  calculation only. `skip_next` skips the Draw, Standby or Battle Phase.
- `continuous:` knows `cannot_attack`, `boost`, `attack_cost`,
  `piercing`, `lock_position`, `direct_attack`, `attacks` and `win`; a `boost`
  filter can't read ATK or DEF, and `lock_position` takes one Type.
- `ask(...)` asks the effect's player; no effect yet asks the opponent
  (Imperial Order, Delinquent Duo).
- `limit:` knows `once_while_face_up`, `once_per_turn` (each copy) and
  `once_per_turn_by_name`; no hard once per turn shared between different
  effects.
- `ritual_summon(...)` is the plain Ritual Spell: Levels equal or more,
  Tributes from the hand or field, the monster from the hand, in Attack
  Position. No Ritual Spells that Tribute from elsewhere, need the exact
  Level, or summon from the GY; no Ritual Monsters' own effects.
- `win(...)` is checked for cards in the hand only.
- `fusion_summon()` takes no arguments: other Fusion Spells (materials
  from the GY or Deck, banished materials) aren't there yet.
