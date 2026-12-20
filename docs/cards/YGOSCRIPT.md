# YGOScript

Card effects written as `.ygo` source, compiled to bytecode and run by the
engine's VM: the only effects a duel runs. A card that needs a script and
has none is marked `unimplemented` in `cards.db` (`ygoc` keeps the column
up to date) and plays without its effect. The old JSON effects stay in
`cards.db` as data, unread. Card stats (ATK, Type, text) always come from
`cards.db`.

So far the effect cards of OCG Vol.1 to Vol.4 and Starter Box:
Theatrical Release are scripted (`core/scripts/vol1/vol1.ygo`,
`core/scripts/starter_box/starter_box.ygo` and so on). Try them with
`seeds/<set>_effects.json` (every effect card in hand or Set) or
`seeds/<set>_duel.json` (a duel), `<set>` being `vol1` to `vol4` or
`starter_box`.

How to script a new set, step by step (and how to add what the language
lacks): `docs/cards/IMPLEMENTING_CARDS.md`.

## Where things are

| | |
|---|---|
| `core/scripts/**/*.ygo` | the sources |
| `core/src/script/` | the compiler: `lexer`, `parser`, `compile`, the instruction set (`op`), smart shorts (`smart`), the file format (`file`), header loading (`load`), `disasm` |
| `core/src/engine/script.rs` | the VM and its actions |
| `core/examples/ygoc.rs` | the compiler command |
| `assets/data/cards/cards.dat`, `cards.idx` | the compiled output, committed like `cards.db` |

## Compiling

```
cargo run -p duel_core --example ygoc -- core/scripts -o assets/data/cards
cargo run -p duel_core --example ygoc -- --disasm legendary_sword
```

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
  `defense_position`, `atk`, `def`, `level`, `race`, `attribute`; `&` and,
  `|` or, `!` not. A Spell or Trap never targets itself; a monster can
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
  `$user.graveyard | $opp.graveyard`. Players are a bit mask: there is no
  `$both`, `$user | $opp` is both (`($user | $opp).graveyard`,
  `summoned($user | $opp, NORMAL)`).
- Slots: `target(..., N)` fills `$target.N`; an action's last argument
  `N` fills `$out.N`.
- Named arguments come after the others: `target(..., 1, select = true)`
  makes the player pick even when there is only one choice (the Equip
  Spells); without it (`select = false`, the default) a lone target is
  picked for them. `up_to = true`: from 1 to the count (Gravedigger Ghoul;
  only an effect's last `target`).

What the language means and why: `.claude/ideas/ygoscript/DECISIONS.md`
(D1–D76) and `COMPILE.md` there (the bytecode).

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
`when(attacked(this))`, `fusion_summon()`; in
`continuous:`
`cannot_attack(who)`, `boost(races, atk, def)`, `lock_position(race,
position)`.

Each action is the engine's own code (`vm_action` in
`core/src/engine/script.rs`).

## Not yet

- `$out.N` filled by a `cost:` isn't carried to `resolve:`.
- An Equip Spell isn't destroyed when its monster stops being of its Type.
- No negation, protection, coin tosses or declarations yet: the cards that
  need them are unimplemented.
- Sigils and curses have no duel effects until written in YGOScript.
- `target(...)` has no prompt text of its own.
- Only the `summoned`, `flipped` and `attacked` events exist.
- An `If ...:` condition (Elegant Egotist's) is checked on activation
  only, as PSCT means (and ygopro does); this is intended, not a gap.
- Petit Moth's evolution (Cocoon of Evolution's turn count) waits for
  Larvae Moth's set.
- `continuous:` knows `cannot_attack`, `boost` and `lock_position`; their
  filters are Types only (`race == A | race == B`), and `lock_position`
  takes one.
- `fusion_summon()` takes no arguments: other Fusion Spells (materials
  from the GY or Deck, banished materials) aren't there yet.
