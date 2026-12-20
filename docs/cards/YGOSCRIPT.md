# YGOScript

Card effects written as `.ygo` source, compiled to bytecode and run by the
engine's VM. The JSON effects in `cards.db` stay for every card without a
script; a card with one uses the script instead. Card stats (ATK, Type,
text) always come from `cards.db`.

So far the effect cards of OCG Vol.1, Vol.2, Vol.3 and Starter Box:
Theatrical Release are scripted (`core/scripts/vol1/vol1.ygo`,
`core/scripts/starter_box/starter_box.ygo` and so on). Try them with
`seeds/<set>_effects.json` (every effect card in hand or Set) or
`seeds/<set>_duel.json` (a duel), `<set>` being `vol1` to `vol3` or
`starter_box`.

## Where things are

| | |
|---|---|
| `core/scripts/**/*.ygo` | the sources |
| `core/src/script/` | the compiler: `lexer`, `parser`, `compile`, the instruction set (`op`), smart shorts (`smart`), the file format (`file`), header loading (`load`), `disasm` |
| `core/src/engine/script.rs` | the VM |
| `core/examples/ygoc.rs` | the compiler command |
| `assets/data/cards/cards.dat`, `cards.idx` | the compiled output, committed like `cards.db` |

## Compiling

```
cargo run -p duel_core --example ygoc -- core/scripts -o assets/data/cards
cargo run -p duel_core --example ygoc -- --disasm legendary_sword
```

Card names in scripts (`legendary_sword`) are looked up in `cards.db` and
compiled to card codes; an unknown or ambiguous name is an error with its
file, line and column. A test (`ygoscript_vol1::the_compiled_files_are_up_to_date`)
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
(D1–D62) and `COMPILE.md` there (the bytecode).

## Functions so far

`all(filter, zones)`, `count(filter, zones)`, `min`/`max(prop, filter,
zones)`, `select(filter, count, zones[, out])`, `target(filter, count,
zones, slot[, select = true])` or `target(card, slot[, select = true])`, `destroy(cards[, out])`,
`send_to_graveyard(cards[, out])`, `special_summon(cards[, position =
attack | defense])` (left out: the player chooses), `flip(cards)`,
`reveal(cards)`, `return_to_hand(cards)`, `banish(cards)`,
`change_position(cards, position = attack | defense)`, `draw(player, n)`,
`equip(card, atk, def)`,
`gain_lp(player, n)`, `damage(player, n)`, `when(summoned(who, kinds))`,
`when(flipped(this))`, `fusion_summon()`; in `continuous:`
`cannot_attack(who)`, `boost(races, atk, def)`, `lock_position(race,
position)`.

The VM's actions hand over to the engine's own operations, so negation,
protection and the rest apply as to any effect.

## Not yet

- `$out.N` filled by a `cost:` isn't carried to `resolve:`.
- A scripted Equip Spell isn't destroyed when its monster stops being of
  its Type (the JSON `choose` filter's equip limit).
- `target(...)` has no prompt text of its own.
- Only the `summoned` and `flipped` events exist.
- `special_summon(filter, count, zones)` (D14's form, picking from zones)
  isn't there yet: only `special_summon(cards)`.
- `continuous:` knows `cannot_attack`, `boost` and `lock_position`; their
  filters are Types only (`race == A | race == B`), and `lock_position`
  takes one.
- `fusion_summon()` takes no arguments: other Fusion Spells (materials
  from the GY or Deck, banished materials) aren't there yet.
