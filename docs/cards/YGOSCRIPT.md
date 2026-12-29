# YGOScript

The language card effects are written in. `.ygo` sources are compiled to
bytecode and run by the engine's VM; it is the only way an effect runs.
A card that needs a script and has none is marked `unimplemented` in
`cards.db` and plays without its effect.

The three card docs go together:

| Doc | What it is |
|---|---|
| `docs/cards/IMPLEMENTING_CARDS.md` | The workflow: list a set, script it, compile, test, seed, commit |
| `docs/cards/IMPLEMENTING_RELICS.md` | The same for Rogue Mode's relics and curses |
| `docs/cards/YGOSCRIPT.md` | This file: every field and function, with examples |
| `docs/cards/CARD_INTERPRETATIONS.md` | What card text means, and the rulings, as keyed rules (`pick-by-default`) |

Read CARD_INTERPRETATIONS.md before scripting: this file says what the
language can say, that one says what a card's text means.

**Scripted so far:** all of Series 1 (OCG Vol.1 to Vol.7, Starter Box,
Premium Pack 1 and 2), Booster 5 and 6, G4 (the Duel Monsters 4 Yugi Deck
promos), and all 160 effect cards of
Series 2 (Magic Ruler, Pharaoh's Servant, Curse of Anubis, Thousand Eyes
Bible; `docs/cards/SERIES2_PORT.md`), and every OCG set up to and including
Power of the Guardian (2002-11-21), Threat of the Dark Demon World (2003-02-20),
Controller of Chaos (2003-04-24) and the promos between Volume 31 and it
(Volume 31, Duel Monsters 8 and its guides, Limited Edition 5), with the promos and decks before it (V
Jump, Structure Deck: Yugi, Joey, Kaiba and Pegasus, Expert 1 and Expert 2
First and Second Volume, Weekly Shōnen Jump, True Duel Monsters II and its
guide book, The Valuable Book 4, Limited Edition 4, Duel Monsters 7 and its
guide book, Champion of Black Magic, Duel Monsters 7 Gekkou-ban, The
Valuable Book 5, the Yu-Gi-Oh! Duel Monsters card book). Also Pharaonic
Guardian, Invader of Darkness (2003-07-17) and The Sanctuary in the Sky
(2003-11-20), with The Valuable Book 6 and what is new in Structure Deck:
Yugi and Joey Volume 2, and the promos and decks after it up to World Ranking
Promos: Series 4 (2004-05-01): Structure Deck: Kaiba Volume 2, Premium Pack
6, Expert 3 and its guide, Limited Edition 6, V Jump June 2004, all of
Pharaoh's Inheritance, Soul of the Duelist (SOD) and Card of Sanctity
(EP104), Rise of Destiny (RDS), Premium Pack 7 (OPP7), the Capsule Monster
Coliseum promos (OCMC);
Flaming Eternity (FET, 2004-11-25) and the late 2004 promos (V Jump October
2004, The Valuable Book 7, Master Guide, Limited Edition 7), all 63 effect
cards; the Structure Decks of late 2004 (Dragon's Roar, Zombie Madness,
Blaze of Destruction, Fury from the Deep: OSD1 to OSD4), the Duel Monsters
International 2 promos (DI2) and Overpowering Eye (Premium Pack 8, PP8): 8
cards, all but the GX cards of those sets (locked, rule `gx-cards-locked`);
and the later cards Rogue Mode uses (the Lost Millennium, Elemental
Energy, Cybernetic Revolution, the Wicked Gods and the rest:
55 of 66 cards, rules in "Later cards Rogue Mode uses: Series 3 to 5"; the
rest wait for engine features, rule `later-cards-unscripted`);
and 39 of the later cards (OCG Series 6 to 12) that Rogue Mode's packs and
decks use, in the sets they were first printed in (`series6` to `series11`:
Amazoness, Toon, Plant, Fish and Trap Monster support, Card of Demise, Tiki
Curse, Swamp Mirrorer...); rule section "Later cards Rogue Mode uses".
A card named by digits only ("7") is written `card 7 { ... }` and `name == 7`.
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
9. Shared steps: procs and templates (9b: relics, sigils and curses)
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
| `summon { from: deck; label; cost; }` | The procedure from the Deck ("Must first be Special Summoned (from your Deck) by Tributing ..."): its player uses it from the monster its cost Tributes, as the card's own summon (Metalzoa: `cost: [ tribute(select(face_up & name == zoa & turns_equipped(metalmorph) >= 0, 1, $user.monster_zone)) ];`); the Deck is shuffled after (rule `deck-summon-procedures`). |
| `summon { from: extra_deck; label; cost; }` | The procedure from the Extra Deck, by banishing other cards from the field (XY-Dragon Cannon; rule `union-fusions`). No Fusion Summon: it needs no `materials:`. |
| `summon { from: field; label; condition: [ can_gemini_summon(this) ]; cost: []; resolve: [ gemini_summon(this) ]; }` | A Gemini monster's Gemini Summon: no Special Summon, its controller's Normal Summon used on it face-up on the field; it can be answered as a summon, and is usable while its effects are negated (Gigaplant, rule `gemini-monsters`) |
| `summon { to_opponent: true; ... }` | The procedure to the opponent's field: the free Monster Zone is theirs, counted once the cost is paid (Lava Golem, rule `lava-golem`) |
| `summon_condition: special_only;` | Can't be Normal Summoned or Set; only its own `summon` procedure. |
| `summon_condition: special_only(by = card);` | Only that card's effect summons it properly (Harpie Lady Sisters `by = elegant_egotist`, a Ritual Monster `by =` its Ritual Spell, Silent Swordsman LV7 `by = silent_swordsman_lv5`: LV5 names it even though it sent itself to the GY as its cost; rule `level-up-source`). |
| `summon_condition: not_from_graveyard;` | It can't be Special Summoned from the GY (Dark Ruler Ha Des). Several conditions: `summon_condition: special_only, not_from_graveyard;` |
| `summon_condition: tribute_from_graveyard(DRAGON);` | It is Special Summoned from the GY only by Tributing 1 monster of that Type its summoner controls, as the summoning card resolves: the player picks which; with none the card can't summon it, and no other card in the effect is offered for it (Tyrant Dragon, rule `summon-conditions`) |
| `summon_condition: no_normal_summon_while_controlling;` | It can't be Normal Summoned (it can be Set) while its controller controls a monster (Cave Dragon) |
| `summon_condition: no_special_summon;` | It can't be Special Summoned at all (the Spirit monsters) |
| `summon_condition: can_tribute(3, monster);` | It can also be Tribute Summoned (not Set) with 3 Tributes, while the opponent controls a monster, or with `spell_trap` a Spell or Trap (Gilford the Lightning, Moisture Creature: `when(summoned(this, TRIBUTE)), this.tributes == 3`; rule `three-tributes`) |
| `summon { label; cost; resolve; }` | A procedure's `resolve:` runs once the monster is summoned, `this` the monster, with the cost's slots (Gradius' Option: `cost: [ keep(select(face_up & name == gradius, 1, $user.monster_zone), 1) ]; resolve: [ link($out.1) ];`) |
| `summon_condition: materials_only;` | A Fusion Monster summoned only with its own `materials:`: no substitute (Dark Balter the Terrible, Ryu Senshi, Fiend Skull Dragon) |
| `summon_condition: fusion_only;` | It must be Fusion Summoned; nothing else summons it before that (Five-Headed Dragon) |
| `summon_condition: own_procedure_only;` | "Cannot be Special Summoned by other ways": nothing but its own `summon`, ever, not from the GY either (Archlord Zerato, rule `own-procedure-only`). With `special_only` |
| `summon_condition: material_type(DRAGON, 5);` | A Fusion Monster made with that many monsters of a Type, no substitute (Five-Headed Dragon). Instead of `materials:` |
| `summon_condition: control_face_up(card);` | It can't be Summoned in any way, Set included, unless its controller controls that card face-up (the Guardians: `control_face_up(gravity_axe_grarl)`; rule `guardian-summons`). Not an effect: Skill Drain doesn't stop it |
| `summon_condition: fusion_summon_only;` | It must be Fusion Summoned: no other Special Summon, and a Fusion Summon only by a Fusion Spell (Dark Paladin) |
| `materials: [a, b];` | A Fusion Monster's Fusion Materials, one card each (repeat a name for 2 copies). Either art of a card with two ids (Dark Magician) is the material. |
| `substitute: fusion_material;` | It may stand in for any 1 Fusion Material (Goddess with the Third Eye). |
| `lists: { card: action, ... };` | The cards the text names and what it does with them: `lists: { armed_dragon_lv5: special_summon };`. |
| (none) | A card whose text starts `(This card's name is always treated as "X".)` goes by the name X, in the duel and in deck building (it shares X's copy limit), and keeps its own effects (A Legendary Ocean is "Umi"; Cyber Harpie Lady is "Harpie Lady"); the card database maps the name (rule `always-treated-as`). It needs no script for that; `lists: { harpie_lady: mention };` alone marks it scripted. |
| `summon_condition: no_revival;` | Special Summoned only its own way, from wherever: never brought back, even once properly summoned (Chaos Emperor Dragon, Dark Magician Knight) |
| `summon_condition: must_tribute(3, DRAGON);` | It can only be Tribute Summoned with that many Tributes of that Type (Victory Dragon) |
| `summon_condition: must_tribute(3, monster);` | The same with any monsters as the Tributes; with `no_special_summon` for The Wicked Gods (rule `wicked-gods`) |
| `summon_condition: no_set, unnegatable_summon, no_answers_on_summon;` | The Egyptian Gods, with `must_tribute(3, monster)`: never Normal Set; their Normal Summon can't be negated (no window for Solemn Judgment); when it succeeds nothing can be activated, the Tributed monsters' effects and triggers on summons included, and no window opens. `no_answers_on_summon(own)`: its own "When this card is Normal Summoned" effect alone, and the chain it starts takes no other card's effects (The Winged Dragon of Ra). Rule `egyptian-gods` |
| `summon_condition: set_only;` | It can't be Normal Summoned, only Normal Set (Mystic Swordsman LV4) |
| `summon_condition: no_summon_without_archfiend;` | It can't be Normal or Flip Summoned (it can be Set) while its player controls no face-up "Archfiend" monster (Terrorking Archfiend) |

### Effect fields

| Field | Meaning |
|---|---|
| `label: "...";` | The card text for this effect, word for word (rule `labels-are-psct`). `label: same;` repeats the previous effect's label, for one text the engine needs as two effects (Solemn Judgment). |
| `condition: [ ... ];` | All must hold. The text before `:`. A `when(...)` or `during(...)` in it makes this a trigger or a timed effect (section 5). None: an ignition effect, or a Spell/Trap's activation. |
| `cost: [ ... ];` | Paid as it activates: the text between `:` and `;`. A cost that reads `$target.N` is paid once the targets are chosen, and can't `select` (Sword of the Soul-Eater: `tribute(all(monster & normal & !token, $user.monster_zone) - $target.1)`) |
| `resolve: [ ... ];` | Done as it resolves: the text after `;`. `target(...)` steps in it are picked as it activates. A Continuous Trap's activation is `resolve: [];`. |
| `continuous: [ ... ];` | Lasting effects while the card is face-up (section 8). An effect with only `continuous:` is never activated. |
| `lasts: end_phases(n, who);` | The Spell/Trap stays on the field until `who`'s n-th End Phase, counted from the next turn (Swords of Revealing Light: `end_phases(3, $opp)`). |
| `optional: true;` | "You can": the player is asked. Needs `prompt:`. Trigger effects only. |
| `prompt: "...";` | The yes/no question for an optional effect: "Pay 500 LP to place Malevolent Nuzzler on top of your Deck?". |
| `speed: quick;` | A monster's Quick Effect, or a Quick-Play Spell (loading refuses a Quick-Play Spell's activation without it). `speed: counter;` exists but Counter Traps get it from their type. Traps are Spell Speed 2 already. A Spell answering a `when(...)` is a Quick-Play: without `speed: quick;` loading refuses it (Sebek's Blessing). |
| `from: hand;` | Activated from the hand (Cocoon of Evolution, Kuriboh). With `when(destroyed_to_graveyard($user))` and no `speed: quick`, a Trigger Effect of the hand; `from: deck;` the same from the Deck (two effects, as Theinen the Great Sphinx), used once the chain is done and only for one copy. |
| (two effects with no `from:` or `when`) | A monster in the Monster Zone with two effects to start by hand: when both can be used, its player says which by their `prompt:`s (Orca Mega-Fortress of Darkness, rule `orca`) |
| `from: field;` | A face-up Spell/Trap's own effect, used in your Main Phase, not its activation (Type Zero Magic Crusher). A Spell/Trap with several of them that can be used now asks its player which, by each effect's `prompt:` (The World Tree; the Monster Zone ones have always done so). With `when(attack_declared($opp))`, a trigger of the face-up card at each of the opponent's attack declarations (Fairy Box, Jam Defender). |
| `from: graveyard;` | A `during(...)` effect that works from the GY (Darklord Marie). |
| `from: union;` | A Union Monster's effect while it is an Equip Card by its own effect, used from the Spell & Trap Zone in its controller's Main Phase (rule `union-monsters`). With two of them (Kiryu), the player is asked which, by their `prompt:`s |
| `from: granted;` | An effect the card's own resolution gives its player with `grant_this_turn()`: they may use it once for the rest of that turn, in their own turn while they act freely (not during an attack), from wherever the card is then (its GY, as a rule), with no chain (Last Will, rule `last-will`). Its `condition:` is checked when it is used. |
| `from: registered;` | The effect `register_battle_damage(monster)` arms for the rest of the turn: each time that monster inflicts battle damage to the user's opponent, it is used from wherever this card is then, as a trigger (The Secret of the Bandit, rule `secret-of-the-bandit`) |
| `from: later;` | An effect the card's own resolution schedules with `at_end_phase(players)` (or `at_draw_phase(players)`: at the start of that player's next Draw Phase, before the draw, dropped if that Draw Phase is skipped, Maharaghi and Hino-Kagu-Tsuchi): it resolves at the start of that player's next End Phase (not this turn's), mandatory, with no chain, wherever the card is by then (Sinister Serpent's banish, rule `sinister-serpent`). It has no `condition:`; `$user` is the player who used the first effect. A monster that schedules its own `from: later;` effect is found where it was when it resolves (`this`), after the End Phase triggers set off with it (Fiendish Engine Omega, rule `fiendish-engine-omega`) |
| `from: face_down;` | A monster's effect it can use while face-down too (Big Shield Gardna). Without it, a monster answering an activation (`when(card_activated(...))`) does so only face-up. Add `count(face_down, this) > 0` when it is face-down *only*. |
| `limit: once_per_turn;` | "Once per turn:", each copy on its own. |
| `limit: once_per_turn_by_name;` | "You can only use this effect of X once per turn", all copies. |
| `limit: once_per_duel_by_name;` | "... once per Duel", all copies of the card's player (Twin-Headed Behemoth) |
| `limit: once_per_battle;` | Once in each battle (from the attack's declaration to the end of its Damage Step), each copy on its own (Injection Fairy Lily) |
| `limit: once_while_face_up;` | Once, then not again until it leaves the field. |
| `limit: once_per_chain;` | Not again while a link of this effect of this copy is on the chain (Skull Lair). |
| `limit: once_per_turn_as_union;` | A Union Monster's "Once per turn, you can either": its equip and its unequip share the turn's one use |
| `damage_step: true;` | It can be activated in damage calculation's window too, besides wherever it fits (Gravekeeper's Watcher, Barrel Behind the Door) |
| `ignores_graveyard_lock: true;` | "This card's activation and effect are unaffected by \"Necrovalley\"" (Rite of Spirit) |
| `needs_zone: false;` | It can be used with no free Monster Zone though it summons: its own target and conditions see to that (Relieve Monster, Combination Attack) |
| `cannot_be_negated: true;` | Negating effects (`negate_effect`, `negate_activation`) skip its chain link (Spiritualism). |
| `either_player: true;` | With `from: field;`: the turn player uses it in their Main Phase, whoever controls the card (Fusion Gate). On a phase trigger (`during(($user \| $opp).end_phase), turn_of($user)`): it happens in each player's phase, for the turn player, who is `$user` (Ectoplasmer, Two-Man Cell Battle; rule `turn-player-effects`) |
| `both_players: true;` | With `from: field;`: either player uses it in any window where it fits, whoever controls the card; `$user` is the player using it and pays its cost (Royal Oppression, rule `royal-oppression`) |
| `maintenance: true;` | With `during(...)`: the card's upkeep, applied at the start of that phase with no chain, so it can't be responded to or negated as a chain link (Spirit's Invitation's 500 LP, Spiritual Energy Settle Machine's discard; rule `maintenance-costs`) |
| `smart: opponent;` | Smart Activation (rule `smart-activation`): the effect is meant for the opponent's cards. While FULL CHAIN isn't held it stops its player at a window only when it can target an opponent's card (Mystical Space Typhoon). It only decides when to stop: every legal target is offered, its user's own cards too. With no targets, it stops its player only when the card or summon the window answers is the opponent's (Magic Jammer, Solemn Judgment) |
| `from: banished;` | Used while the card is banished face-up, in a phase: `during(($user \| $opp).end_phase)` with `count(banished_this_turn, this) > 0` (D.D. Scout Plane) |
| `limit: once_per_turn_shared;` | Once per turn between all the card's effects that say so: one used, the others can't be (Black Luster Soldier - Envoy of the Beginning) |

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
| `controlled` | On the field on the effect user's side ("a monster you control" among both sides: Kunai with Chain) |
| `affects_one_player` | A Spell Card activated on the chain whose effect affects 1 player (rule `affects-one-player`: Mystical Refpanel) |
| `attacked` | Attacked this turn |
| `summoned_this_turn` | Normal or Flip Summoned this turn |
| `summoned_or_flipped_this_turn` | Normal Summoned, or flipped face-up (Flip Summon or not), this turn (the Spirits) |
| `summoned_without_tributes` | On the field, Normal Summoned (not Set) without the Tributes its Level needs, while it stays there (Mist Archfiend) |
| `destroyed_this_turn` | In the GY, destroyed on the field and sent there this turn (Twin-Headed Behemoth) |
| `kept_on_field` | A monster a `no_spirit_return` rule holds for |
| `spirit` | A Spirit monster |
| `summons_monsters` | A chain link whose effect Special Summons (Royal Oppression: `count(summons_monsters, $event.card) > 0`) |
| `equipped` | A monster with an Equip Card on it; in a rule's filter, the monster this card is equipped to (Raregold Armor: `!equipped`) |
| `toon` | A Toon monster: on the field a face-up `toon(...)`, `destroyed_with(toon_world)` or `treated_as_toon` one; in a hand, Deck, GY or banished, a monster card with the Toon Type (Toon Mask, Toon Dark Magician) |
| `flipped_by_attack` | The attack's target, that the attack turned face-up (8-Claws Scorpion) |
| `counting_turns` | A card whose turns are being counted (Swords of Revealing Light; Lightforce Sword from the GY: Pyro Clock of Destiny) |
| `holds_condemned` | The monster this card's `destroy_at_standby` will destroy is still on the field (Viser Des) |
| `dealt_battle_damage` | It inflicted battle damage since its controller's last Standby Phase (Mucus Yolk) |
| `effect_destroyed_this_standby` | In its owner's GY, destroyed by a card effect (either player's) from anywhere, and this is the owner's first Standby Phase since (Sacred Phoenix of Nephthys) |
| `dealt_direct_damage` | It inflicted battle damage by a direct attack since its controller's last Standby Phase (Silent Swordsman LV5) |
| `avenged_this_standby` | In its owner's GY, destroyed by the opponent's effect while its owner had it, and this is the owner's first Standby Phase since (Vampire Lord) |
| `destroys_one_spell_trap` | A chain link that would destroy exactly 1 Spell or Trap (Curse of Royal) |
| `cannot_attack_directly` | Something keeps it from attacking directly (Zombyra the Dark: Toon Defense) |
| `special_summoned_this_turn` | Special Summoned this turn |
| `special_summoned` | On the field, Special Summoned (face-down too: Jowgen the Spiritualist) |
| `fusion_material` | In the GY, sent there as a material of a Fusion Summon (Supply) |
| `can_move_equip` | An Equip Card that could go on another monster now (Tailor of the Fickle) |
| `on_field` | On the field, either side (`face_up` also holds for cards in a GY) |
| `destroyed_by_it` | This monster destroyed a monster by battle this turn, whatever became of that monster (Insect Queen: `count(destroyed_by_it, this) > 0`) |
| `battle_destroyed` | Destroyed by the battle just fought, still on the field until the end of the Damage Step (Wall of Illusion: `all(on_field & !battle_destroyed, $event.card)`) |
| `union`, `union_equipped` | A Union Monster; one that is an Equip Card by its own effect (its `spell` test holds too) |
| `union_free`, `carries_union` | A monster with no Union Monster equipped by its own effect; one with such a Union Monster that could be Special Summoned now (Combination Attack) |
| `can_equip_as_union` | A face-up Union Monster its own effect could equip to something now (Formation Union) |
| `died_in_battle`, `died_in_attack_position` | In a GY because battle destroyed it (Helpoemer); and it was in Attack Position (Winged Sage Falcos) |
| `died_face_up` | In a GY after being destroyed face-up on the field (Fox Fire: face-up when it was destroyed by battle) |
| `died_flipped` | In a GY after being destroyed by battle, and it had been flipped face-up while on the field, by an attack, a Flip Summon or an effect, even if it was turned face-down again (Batteryman Micro-Cell) |
| `normal_summonable` | A monster that can be Normal Summoned or Set (Tribute Doll, Reasoning) |
| `extra_summonable` | A Fusion Monster an effect that isn't a Fusion Summon may Special Summon from the Extra Deck (Metamorphosis): not one with `special_only`, `fusion_only` or `materials_only` |
| `battled_this_turn` | It attacked or was attacked this turn, and battled (Mirage Knight's End Phase banish) |
| `equips_this` | An Equip Spell whose own equip target would take this monster now (Guardian Elma: `target(spell & equips_this, 1, $user.graveyard, 1)`; Chopman the Desperate Outlaw), with a zone for it and its GY not under Necrovalley |
| `copyable` | A Spell whose card activation the effect's user could make now (conditions, targets, cost), with a free Spell & Trap Zone if it stays on the field (2 while this card is in the hand), and not of this card's name (Double Spell, rule `double-spell`) |
| `spell_counter_room > 0` | A number filter: how many more Spell Counters it can hold (Pitch-Black Power Stone's target) |
| `effective` | A card on the field face-up whose effects aren't negated ("Pandemonium" for the "Archfiend"s) |
| `banished_this_turn` | Banished in this turn (D.D. Scout Plane) |
| `avenged_face_up` | In the GY, destroyed there face-up from the field by the opponent's effect in the turn before this Standby Phase (Gernia) |
| `ritual_ready` | A Ritual Monster in the hand whose exact Level the player can Tribute now (Contract with the Abyss) |
| `came_from_graveyard` | On the field, Special Summoned from a GY (Molten Zombie) |
| `normal_or_special_summoned_this_turn` | Face-up on the field, Normal or Special Summoned this turn, not Flip Summoned (Dark Magician of Chaos) |
| `sent_to_graveyard_this_turn` | In a GY, sent there this turn from anywhere (Manticore of Darkness) |
| `sent_from_owners_field` | In a GY, sent there this turn from its owner's Monster Zones (Pinch Hopper) |
| `quick_play` | A Quick-Play Spell (Invader of Darkness) |
| `attacking_directly` | The attacker of a direct attack (Piranha Army) |
| `hit_directly` | The monster that last inflicted battle damage by a direct attack (Des Counterblow: `count(hit_directly, $event.card)`) |
| `held_with_empty_hand` | It was face-up as the last turn, the opponent's, ended, its controller with no cards in the hand (The Agent of Wisdom - Mercury) |
| `control_can_change` | Its control can switch (not Mataza the Zapper or Blindly Loyal Goblin: Enemy Controller) |
| `sent_by_continuous_spell` | In the GY, sent there from the field by a face-up Continuous Spell's effect (Continuous Destruction Punch too), not its cost, since its owner's last Standby Phase (Malice Doll of Demise) |
| `chain_attackable` | A face-up monster in the Battle Phase that has attacked fewer than 2 times this turn: `attack_again` would let it attack (Element Dragon) |
| `free_summonable` | A monster, not a Token, that could be placed on the field now: what `special_summon(..., ignore_conditions = true)` can summon (Level Up!) |
| `listed_by(cards)` | Its name is in those cards' `lists:` (any kind): `listed_by(outer)`, `listed_by($out.1)` (Level Up!) |

**Properties:** `atk`, `def`, `level`, `race` (Type), `attribute`, `name`,
`equips` (how many cards equip it), `original_atk`, `original_def`,
`summoned_by` (the card whose effect Special Summoned it). Compare with
`==`, `!=`, `<`, `<=`, `>`, `>=`.

- `name == harpie_lady` compares with a card name (`==` and `!=` only).
  `name == $target.1.name` compares with another card's.
- `archetype("Archfiend")`: an "Archfiend" card. Its name contains the
  quoted text (case counts: "Toon" isn't in "Platoon"), the name it is
  always treated as does, or its text says "(This card is always treated
  as an "Archfiend" card.)" (Lesser Fiend, Axe of Despair; rule
  `always-treated-as`). Write the archetype as the card text quotes it:
  `count(archetype("Toon") & monster, $user.deck)`. A face-down card
  needs `face_up &`, as with `name`.
- `race == FIEND`, `attribute == LIGHT`. Types: `AQUA`, `BEAST`,
  `BEAST_WARRIOR`, `DINOSAUR`, `DRAGON`, `FAIRY`, `FIEND`, `FISH`,
  `INSECT`, `MACHINE`, `PLANT`, `PYRO`, `REPTILE`, `ROCK`,
  `SEA_SERPENT`, `SPELLCASTER`, `THUNDER`, `WARRIOR`, `WINGED`
  (Winged Beast), `ZOMBIE`. Attributes: `DARK`, `EARTH`, `FIRE`, `LIGHT`,
  `WATER`, `WIND`. A monster with several Types matches each.
- `turns_equipped(cocoon_of_evolution) >= 2`: how many of its
  controller's End Phases an Equip Card of that name has been on the
  monster (-1 with none). `turns_equipped(metalmorph) >= 0`: it is
  equipped with one (Metalzoa).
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

Also a card's `tributes` (how many monsters were Tributed for its Tribute
Summon), `tributes_atk` (the printed ATK of those Tributes, added up; 0 if
it wasn't Tribute Summoned: Maju Garzett), `spell_counters` (how many Spell
Counters it has), `spell_counter_room` (how many more it can take), `defeated` (how many monsters it destroyed by battle while face-up
here: Great Dezard) and `zone` (1 to 5 from its controller's left, its
opponent's right: Needle Wall).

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
and DEF as they were there, and `original_atk`/`original_def`. Its other stats read
0 (rule `cards-that-left-still-answer`).

---

## 4. Finding cards

| Function | Gives | Notes |
|---|---|---|
| `all(filter, zones)` | Every card there that matches | As it resolves. `all(spell, $target.1)` filters cards already found |
| `select(filter, n, zones[, out])` | The player picks `n` as it resolves | `up_to = true`: 1 to `n`, Done to stop. `select = true`: shown even with one choice from a Deck. `by = $opp`: the opponent picks, seeing the cards |
| `target(filter, n, zones, slot)` | Picked as the effect activates, into `$target.slot` | At resolution the engine checks only that it is still the same card (rule `targets-are-cards`): followed if it moved within the field, gone if it left or was turned face-down. Re-check anything else with `all(filter, $target.1)`. `select = true` (only matters from a Deck); `up_to = true` (only on the effect's last `target`); `optional = "question"` (only on the last `target`): none up to `n`, the player asked the question first, so the count can make the target a choice of modes (Kunai with Chain: `target(face_up, count(attacking & !controlled, $target.1), $user.monster_zone, 2, optional = "Also equip ...?")`, rule `kunai-with-chain`). `by = $opp` (only on the last `target`): the opponent picks it once the user has activated the card and chosen the rest (Soul Demolition: `target(monster, 1, $user.graveyard, 2, by = $opp)`). Never inside `if` |
| `select_level_sum(level, cards[, out])` | The player picks among the cards until their Levels add up to exactly `level` | Picks that can't finish a sum aren't offered; Done only at the sum (The Puppet Magic of Dark Ruler: `banish(select_level_sum(sum(level, $target.1), all(card, $user.monster_zone), 2))`; check `level_sum_possible` in the target first) |
| `target(cards, slot)` | Target known cards (Trap Hole: `target($event.card, 1)`) | |
| `random(filter, n, zones)` | `n` at random (the duel's RNG) | White Magical Hat: `discard(random(card, 1, $opp.hand))` |
| `top_of_deck(players, n)` | The top `n` of their Decks | |
| `excavate(player, n)` | Their Deck from the top down to the n-th monster | Morphing Jar #2 |
| `excavate_spell_trap(player)` | Their Deck from the top down to the first Spell/Trap, moved nowhere; nothing if the Deck has none. Reveal it, then move the parts (`all(monster, $out.1)`, `all(spell \| trap, $out.1)`) | Magical Merchant |
| `tribute_materials()` | The monsters Tributed for this card's Tribute Summon, in the GY they went to (rule `tribute-memory`) | Guardian Tryce |
| `kept_by_this()` | The cards this card's `banish_kept` holds, still banished | Different Dimension Gate |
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
| `fusion_materials(cards[, out])` | The cards Fusion Summoned these monsters, as GY cards, only if every one of them is still in its owner's GY (else none) (De-Fusion) |
| `destroyed_by_opponent(players)` | Their monsters the opponent destroyed this turn (in battle with the opponent's monster, or by the opponent's card effect), still in their GY; use `this_card` to ask about the card itself (Dark Necrofear: `count(this_card, destroyed_by_opponent($user)) > 0`) |
| `controller_turns_equipped(this)` | How many End Phases of the equipped monster's controller there have been since it was equipped, counting the current one; resets when the monster or its controller changes (Ekibyo Drakmord) |
| `count(cards)` | How many cards (Monster Recovery's `count($out.1)`) |
| `min(prop, filter, zones)`, `max(...)` | The lowest/highest value (Fissure's `min(atk, face_up, $opp.monster_zone)`) |
| `sum(prop, cards)`, `sum(prop, filter, zones)` | The total. `face_up = true`: a Set monster counts 0 |
| `free_zones()`, `free_zones(players)` | Empty usable Main Monster Zones |
| `lp(player)` | LP |
| `targets_chosen()` | How many cards the effect's targets picked: 0 when an `optional` target was declined (Dark Scorpion modes) |
| `highest_level_sent_to_graveyard(players)` | The highest printed Level among monsters that went from their Monster Zones to a GY this turn; 0 if none (A Deal with Dark Ruler: `>= 8`) |

---

## 5. Conditions

`condition: [ ... ]` holds when every item does. Items are a `when(...)`
(at most one), a `during(...)`, and comparisons.

### Events: `when(...)`

A `when(...)` makes the effect answer an event. On a monster or a face-up
card it is a trigger; on a Set Trap, it can be activated in the window
the event opens. `$event.card` is the card the event happened to.
Monsters one action summons at the same time (`summon_tokens`,
`special_summon` of several, Valkyrion's three) are one summon: one
window, and a card watching summons triggers once. `$event.card` is then
the first of them for which the rest of the condition holds, and
`$event.cards` is all of them (Chain Destruction: `target(all(face_up &
atk <= 2000, $event.cards), 1)`); for anything else `$event.cards` is
`$event.card` alone (rule `summoned-together`).

| Event | When |
|---|---|
| `summoned(who, kinds)` | A monster of `who`'s was summoned by those kinds (`summoned($opp, NORMAL \| FLIP)`: Trap Hole; on a face-up monster, a trigger: Mysterious Puppeteer) |
| `summoned(this, kinds)` | This card was summoned so (Senju) |
| `would_be_summoned(who)` | A summon is about to succeed (Solemn Judgment, Horn of Heaven); only effects with this event are offered then |
| `flipped(this)` | "FLIP:" |
| `attacked(this)` | A monster attacked this card; after damage calculation, from the field or GY; `$event.card` the attacker |
| `battled(this)` | It battled; after damage calculation, before destruction; `$event.card` the other monster |
| `destroyed_by_battle(this)` | It was destroyed by battle (in the GY) |
| `destroyed_by_battle(who)` | The only monster a battle destroyed, `who`'s, went to its owner's GY; `$event.card` is it there (Time Machine) |
| `attacked_face_down(this)` | It was attacked face-down in Defense Position and the attack flipped it face-up: at the start of the Damage Step, before damage calculation; `$event.card` the attacker. If it leaves the field, there is no damage calculation (Blast Sphere, Ancient Lamp) |
| `destroys_by_battle(this)` | It destroyed a monster by battle and is still on the field (Zombyra the Dark) |
| `attacks_face_up_defense(this)` | At the start of the Damage Step it attacks a face-up Defense Position monster; `$event.card` is that monster (Ninja Grandmaster Sasuke) |
| `becomes_face_up(this)` | It is now face-up on the field (summoned face-up, flipped); applies with no chain, as rules are checked (Ojama King, rule `ojama-king`) |
| `battle_damage(this, $opp)` | It inflicted battle damage |
| `battle_damage($user.monster_zone, $opp)` | Any of your monsters did (a face-up card: Robbin' Goblin) |
| `any_battle_damage($user \| $opp)` | Any monster inflicted battle damage to either player; `$event.card` is the monster (Begone, Knave!) |
| `attack_declared($opp)` | The opponent declared an attack; `$event.card` the attacker (Mirror Force) |
| `attack_declared($user \| $opp)` | Either player's monster declared an attack, the card's controller's too (Attack Guidance Armor); a Trap or Quick-Play Spell Set answers it. The attacker is `$event.card` |
| `monsters_left_field($user \| $opp)` | A face-up monster of theirs went from a Monster Zone to the GY, of the same Type on the field as in the GY (a Type DNA Surgery changed doesn't count); once for those sent together that the rest of the condition holds for; a face-up monster's trigger (Gigantic Cephalotus: `count(race == PLANT, $event.card) > 0`). `$event.card` is it in the GY |
| `equipped_returned_to_hand(this)` | The monster this Equip Card equipped, its controller's, was returned to the hand and this card was sent to the GY with it; it activates in the GY (Orb of Yasaka) |
| `banished(this)` | This card was banished, from anywhere; it activates in the banished zone (Giant Rex) |
| `trap_monster_battled($user)` | After damage calculation, another Trap Card that is a monster (`as_trap_monster`), of the card's controller's, battled an opponent's monster that is still on the field; a face-up monster's trigger (Tiki Curse). `$event.card` is the opponent's monster |
| `activated($opp)` | The opponent's chain link was just activated (Anti Raigeki) |
| `card_activated(who)` | A Spell/Trap Card was activated (Solemn Judgment) |
| `sent_to_graveyard(this)` | This card went to the GY from anywhere |
| `sent_to_graveyard(this, from = field)` | ... from the field (Sangan). `from = deck, by = $opp` (Penguin Knight) |
| `sent_to_graveyard(who[, from = field])` | A card went to `who`'s GY (Michizure) |
| `destroyed(who, by = who)` | A card of `who`'s was destroyed by an effect of `by`'s (Gust) |
| `destroyed(this)` | This card was destroyed, by battle or by an effect (Chimera the Flying Mythical Beast) |
| `summoned_from_graveyard(who)` | A monster was Special Summoned from `who`'s GY, whoever's card did it; it misses a summon made while the chain still has links to resolve (Card of Safe Return, rule `safe-return-timing`) |
| `took_damage(who)` | `who` took damage (Numinous Healer) |
| `monster_to_defense(who)` | A face-up Attack Position monster `who` controls was changed to face-up Defense Position (Tragedy; Blade Rabbit uses `position_changed(this, to = defense)`) |
| `equipped_destroyed(this)`, `equipped_destroyed_by_battle(this)` | This Equip Card went to the GY because the monster it equipped was destroyed (by battle) (Flint, Necklace of Command); an effect `from: graveyard;` |
| `set(who)` | `who` Set a monster, or Special Summoned one face-down (Shadow of Eyes) |
| `drew(who)` | `who` drew (once for cards drawn together). `outside = draw_phase`: not the Draw Phase's own draw (Appropriate). `normal = true`: only their normal draw, `$event.card` the card drawn (Drop Off) |
| `returned_to_deck(this)` | This face-up monster went from the field to the Deck; it triggers in the Deck (Serpentine Princess) |
| `left_field(this)` | This face-up card left the field, by any means; it applies at once, with no chain (Spiritual Energy Settle Machine) |
| `turned_face_up(this)` | This card was turned face-up by a Flip Summon, an attack (it triggers after damage calculation) or a card effect; no FLIP effect (Royal Keeper) |
| `defeats(this)` | It destroyed a monster by battle, wherever that monster went, and even if both were destroyed (Timeater, Mystical Beast of Serket). `destroys_by_battle(this)` needs the monster in the GY |
| `attacks_face_down(this)` | The start of the Damage Step of its attack on a face-down monster, `$event.card`, before that is flipped (Sasuke Samurai, Paladin of White Dragon) |
| `destroyed_while_set(this)` | This card was destroyed face-down on the field and sent to the GY (Statue of the Wicked, rule `destroyed-while-set`). A face-down monster destroyed and sent to the GY counts too (Sand Moth, rule `destroyed-while-set`) |
| `damage_step_end_flipped(this)` | The end of the Damage Step of an attack that found this card face-down, if damage was calculated and it is still on the field; `$event.card` the attacker (Giant Axe Mummy) |
| `damage_step_end_battled(this)` | The end of the Damage Step of its battle, if damage was calculated and the other monster, `$event.card`, is still on the field, wherever this card is by then (Hyper Hammerhead, rule `damage-step-end-battled`) |
| `attacks_defense_position(this)` | It attacks a monster in Defense Position, `$event.card`, flipped face-up already: before damage calculation (Disc Fighter) |
| `sent_to_graveyard(this, from = monster_zone)` | Only from a Monster Zone (Makyura the Destructor) |
| `sent_to_graveyard(this, from = hand)` | From its owner's hand, by any means: discard, cost, hand limit (Night Assailant). With `by = $opp`: by an effect of the opponent's (Elephant Statue of Blessing, Regenerating Mummy) |
| `destroyed_while_equipped(this)` | This Equip Card was destroyed by a card effect while equipped; it triggers in the GY (Smoke Grenade of the Thief, Blast with Chain) |
| `monster_returned_to_hand(who)` | Monsters owned by `who` went from the field to the hand, by anything: once each time; `$event.card` is the first of them the effect's conditions hold for (Spring of Rebirth, Spirit's Invitation). A card may have one such effect for each side: all of them run (Criosphinx, rule `criosphinx`) |
| `drawn(this)` | This card was drawn (Parasite Paracide) |
| `discarded(this, by = $opp)` | This card was discarded by the opponent's effect (Electric Snake) |
| `damage_step_end(this)` | At the end of the Damage Step in which it attacked or was attacked, if it is still on the field (Spear Dragon) |
| `tributed_for_summon(this)` | It was Tributed for a Tribute Summon or Set, by either player; `$user` is who controlled it, `$event.card` the monster summoned (Skull Knight #2: `$event.card.race == FIEND`; Zolga: `count(face_up, $event.card) > 0`, not a Set) |
| `normal_draw(this)` | In its controller's Draw Phase, before the normal draw, while this card is face-up on the field: using the effect gives up that draw (Freed the Matchless General, rule `freed-draw`) |
| `damage_calculation(this)` | At the start of damage calculation, when it attacks or is attacked (The Hunter with 7 Weapons, Cipher Soldier); it resolves before either player's damage calculation window (rule `damage-calculation-boosts`) |
| `discarded_from_hand(who[, by = who])` | `who` discarded (Forced Requisition, Magical Thorn); `by = $opp` only for discards by the opponent's card effects, not as costs (Blessings of the Nile); `discarded()` is how many, `reset_discarded()` marks them answered |
| `returned_to_hand(who, by = who)` | `who`'s cards returned to the hand by `by`'s effect (Major Riot) |
| `control_changed(this)` | This card changed control (Ameba) |
| `equipped(this)` | An Equip Card was put on this card; `$event.card` the Equip Card |
| `equipped(who)` | A monster of theirs was equipped; `$event.card` the monster |
| `destroys_by_battle(equipped)` | The monster this card equips destroyed one by battle; `$event.card` is it in the GY (Zombie Tiger) |
| `battle_damage(equipped, $opp)` | The monster this card equips dealt the opponent battle damage (Burning Beast) |
| `took_effect_damage(who)` | They took damage from a card effect, not from a card of this card's name (Dark Room of Nightmare, rule `dark-room`) |
| `monsters_sent_to_graveyard(who)` | Monsters went to their GY, from anywhere: once for those sent together (Coffin Seller, rule `coffin-seller`) |
| `activated($user \| $opp)` | Either player's link was just activated (Barrel Behind the Door) |
| `equip_card_equipped(who)` | An Equip Spell Card of `who`'s was equipped to a monster; a trigger of a face-up card, once for those equipped at the same time (Morale Boost; rule `morale-boost`) |
| `equip_card_left_field(who)` | An Equip Spell Card of `who`'s that was equipped left the field, face-up; once for those leaving at the same time (Morale Boost) |
| `sent_to_graveyard(this, from = hand_or_deck, by = $opp)` | This card went from its owner's hand or Deck to the GY by an effect of the opponent's (Despair from the Dark) |
| `cards_banished()` | Cards were banished, either player's: once for those banished together; `cards_banished_count()` is how many, face-down ones too, Tokens not (Soul Absorption) |
| `destroyed_to_graveyard(players)`, `(..., by = effect)` | Those players' monsters were destroyed and sent to the GY, by battle or effect; `by = effect`: by an effect only. Once for each player's destroyed together, that player using it when both are named; `$event.cards` is all of them (Pandemonium). With `from: hand; speed: quick; damage_step: true;` it is answered in its window (Desrook Archfiend). On a Trap, the Set Trap answers it in the window after, not for a destruction in the Damage Step (Soul Rope). `destroyed_to_graveyard(this, by = effect)`: the card itself, destroyed on the field by an effect (Mecha-Dog Marron). A face-up monster on the field with a non-Quick trigger on it answers a destruction like a Spell or Trap does (Firebird: `destroyed_to_graveyard($user)`, `count(race == WINGED, face_up_destroyed($user)) > 0`; Maji-Gire Panda) |
| `spell_resolved($user \| $opp)` | A Spell Card finished resolving, its activation not negated. The player who activated it uses the effect: they are its `$user` (Spirit of the Pot of Greed) |
| `spell_counted(this)` | `counts_spells` just put a counter on this card (Tower of Babel) |
| `counter_negated(who)` | A Counter Trap Card of `who`'s negated the activation of an opponent's card or effect, outside the Damage Step; offered once the chain has resolved, also from the hand (Van'Dalgyon the Dark Dragon Lord). `counter_negated_types(who)` says what it negated |
| `damage_step_end_attacked(this)` | The end of the Damage Step in which this monster was attacked, both still there; `$event.card` is the attacker (Des Kangaroo) |

Put any narrowing in the rest of the condition, not in the event:
`condition: [ when(summoned($opp, NORMAL | FLIP)), $event.card.atk >= 1000 ];`.
For happenings (damage, GY, destroyed, Set, draw, discard, return),
`$event.card` is the first card for which the rest of the condition
holds: `count(monster, $event.card) > 0`.

### Phases: `during(...)`

| Form | Meaning |
|---|---|
| `during($user.standby_phase)` | A trigger as `$user`'s Standby Phase starts (also `end_phase`, `battle_phase_end`). `($user \| $opp).standby_phase`: each player's |
| `during($user.draw_phase)` | A trigger as `$user`'s Draw Phase starts, before the normal draw: a card that draws one more (Cyber Archfiend, rule `cyber-archfiend`) |
| `during($opp.damage_calculation)` with `speed: quick;` | Usable only in damage calculation of that player's turn (Sanga) |
| `during(phase($user, standby_phase))` | The same as `$user.standby_phase` |

A Spell with `during($user.standby_phase)` and no `speed:` is activated
only in that Standby Phase (Curse of Fiend). A Trap activated in a phase
needs `speed: quick;`, or it would be a trigger of the face-up card
(Thunder of Ruler, Non Aggression Area).

### Other conditions

| Condition | Holds |
|---|---|
| comparisons | `count(face_up & name == harpie_lady, ($user \| $opp).monster_zone) > 0`, `lp($user) >= 1000` |
| `on_field(filter[, players])` | A face-up card it holds for is on the field (either side's, or those players'): `on_field(name == castle_of_dark_illusions)`, `on_field(name == toon_world, $user)`. Short for `count(face_up & filter, ($user \| $opp).field) > 0` |
| `takes_battle_damage(player)` | The battle being fought would deal them damage (Kuriboh) |
| `battle_phase()`, `battle_phase($opp)` | It is the Battle Phase (that player's) |
| `turn_of($opp)` | It is that player's turn (Ring of Destruction's "During your opponent's turn") |
| `start_of_main_phase_1()` | Main Phase 1 with nothing done in it yet (Cold Wave) |
| `main_phase_1()` | It is Main Phase 1 (The Secret of the Bandit, After the Struggle) |
| `can_battle(who)` | A Battle Phase of theirs is on, or can still come this turn (Secret Pass to the Treasures, Meteorain) |
| `battle_damage_amount(who)` | A number: the battle damage `who` would take in the damage calculation going on (Nutrient Z: `battle_damage_amount($user) >= 2000`) |
| `marked(card)` | `mark(card)` was done since it was last placed on the field |
| `this.being_attacked` | This card is the attack's target |
| `hand_revealed(players)` | Their hand is shown to their opponent (The Eye of Truth): Crush Card Virus needs a card it may find |
| `free_spell_trap_zones(players)` | A number: their free Spell & Trap Zones (Blast Sphere) |
| `call_coin()`, `toss_coins(n) >= 2` | Coins, as values |
| `monster_sent_to_graveyard(players)` | A monster on their field went to their GY this turn, by any means (destroyed, Tributed, sent); not a Token (Last Will) |
| `special_summoned(player)` | They Special Summoned a monster this turn (Card of Demise: ygopro checks it as the Spell is activated) |
| `left_as_race($event.card, RACE)` | That monster was a face-up monster of that Type on the field as it left it (The World Tree: `left_as_race($event.card, PLANT)` with `when(destroyed_to_graveyard(...))`) |
| `has_summoned(players)` | They Normal, Flip or Special Summoned this turn; a Set doesn't count, a negated summon does (Dark Magic Curtain) |
| `had_battle_phase(players)` | They conducted a Battle Phase this turn: not once past Main Phase 1 (Soul Exchange: `!had_battle_phase($user)`) |
| `battle_step()` | It is the Battle Step of an attack: after the attack is declared, before the Damage Step (Spirit Ryu). Both players get a window there |
| `half_lp_paid_last_turn(players)` | A number: half of each LP cost they paid during their own previous turn, each rounded up, added up (Life Absorbing Machine, rule `life-absorbing-machine`) |
| `counters_when_destroyed()` | A number: the counters this card had as it was destroyed this turn (Balloon Lizard) |
| `destroyed_by_card_of(player)` | A card of theirs destroyed this card this turn: the effect's, or the monster it battled (Balloon Lizard, Atomic Firefly) |
| `destroyed_after_flip()` | The attack that destroyed this card had found it face-down (Atomic Firefly) |
| `event_destroyed_after_flip()` | The event's card, a monster this one destroyed by battle (`destroys_by_battle(this)`), had been found face-down by that attack (Legacy Hunter) |
| `attacked_in_defense()` | In the battle just fought this card was the target, in Defense Position (Legendary Jujitsu Master) |
| `attacker_atk()`, `defender_def()` | Numbers: the attacker's ATK and its target's DEF as damage was last calculated (Two Thousand Needles) |
| `only_draws()` | The chain link this answers (`when(activated(...))`) is an effect whose only action is drawing (Muko) |
| `effect_draws_counted()` | How many cards `counts_effect_draws` has counted since the last `greed_damage` (Greed) |
| `has_attacked(player, card_name)` | A monster of that name declared an attack this turn while they controlled it, wherever it is now (Burst Stream of Destruction) |
| `discarded_to_graveyard()` | A number: how many cards of the last `discard` went to a GY, not elsewhere (Beckoning Light under Banisher of the Light) |
| `discarded_or_tributed(players, DRAGON)` | A number: their monsters of that Type discarded from the hand or Tributed this turn, by any means (Super Rejuvenation) |
| `level_sum_possible(level, cards)` | Some of those cards' Levels add up to exactly `level` (The Puppet Magic of Dark Ruler; as a filter's test on the card being checked, the card's own `level`) |
| `would_discard(players)`, `would_damage(players)` | The link this card answers would surely make one of them discard, or deal one of them effect damage, whatever is chosen or rolled as it resolves (Gravekeeper's Watcher, Barrel Behind the Door; rule `would-damage`) |
| `targets_one_monster()` | The link this card answers targets exactly 1 card, a monster on the field (Spell Shield Type-8) |
| `normal_summoned(players)` | They Normal Summoned or Set a monster this turn (Lava Golem) |
| `counter_negated_types(players)` | What the last Counter Trap of theirs that negated an opponent's activation negated: 1 a Spell Card, 2 a Trap Card, 4 a monster effect, added up; 0 once `claim_counter_negation(players)` took it (Van'Dalgyon the Dark Dragon Lord, rule `van-dalgyon`) |
| `link_coins(cards)` | How many coins the effect of that card's chain link tosses: each `toss_coins(n)` and `call_coin()` in its resolution (Proton Blast: `link_coins($event.card) >= 2`) |
| `one_coin_monster_below()` | As this card's effect resolves, the card of the chain link right below it, if that is a monster effect that tosses 1 coin; else nothing (Lucky Chance) |
| `coin_heads()` | In an `after_coin_effects` card's `from: later;` effect: how many Heads the effect it answers tossed (Proton Blast) |
| `judged_card()` | In a `judges_opponent_effects` card's `from: later;` effect: the card of the chain link about to resolve (Ms. Judge: `negate_effect(judged_card())`) |
| `can_summon_untributed(players, n)` | `normal_summon_untributed(players, n)` would have a monster to summon (Mausoleum of the Emperor) |
| `can_special_summon(players)` | They could Special Summon a monster now (Reasoning) |
| `hit_directly()` | This monster's last battle damage was a direct attack's (Spirit Reaper) |
| `sent_by_effect_of(players)` | This card is in the GY because a card effect of theirs sent it there, from its owner's possession (Neko Mane King) |
| `standby_phases()` | A number: how many of its controller's Standby Phases this card has been face-up for; still answered once its cost sent it away (Wave-Motion Cannon) |
| `equipped_atk()` | A number: the ATK of the monster this card equips, without this card's own `damage_calculation_boost` (Buster Rancher) |
| `lower_of(a, b)` | A number: the lower of two numbers (Infernal Flame Emperor: `select(..., lower_of(5, count(spell \| trap, ($user \| $opp).field)), $user.graveyard, up_to = true)`: up to 5, and no more than the Spells/Traps on the field) |
| `doubled(n, times)` | A number: `n` doubled that many times (Dark Snake Syndrome: `doubled(200, standby_phases() - 1)`) |
| `has_activated(players)` | They activated a card or effect this turn (Chaos Emperor Dragon) |
| `draw_phase(player)` | It is that player's Draw Phase (Heart of the Underdog) |
| `counted_spell_of(player)` | The Spell last counted on this card was that player's (Tower of Babel) |
| `battle_damage_dealt(player)` | The battle damage that player last took, a number (Cestus of Dagla) |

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
| `destroy(cards, to_deck_top = true)` | A destroyed monster not owned by the effect's player goes on top of its owner's Deck, not shuffled, in place of the GY (Mystic Swordsman LV6) |
| `send_to_graveyard(cards[, out])` | Not destroyed |
| `keep(cards, out)` | Puts the cards in an out slot and does nothing else: a "cost" that only counts (Deal of Phantom: `cost: [ keep(all(monster, $user.graveyard), 1) ];`) |
| `place_face_up(cards)` | Hand or Deck cards go face-up into the user's Spell & Trap Zones, not activated (Destiny Board's Spirit Messages) |
| `banish_source(zones)` | The zones, but under `graveyard_banish_from_field` a GY is the user's Monster Zone instead. Inserted by itself for every GY zone inside `banish(...)`; write it for a target banished later (Kycoo) or a count of what could be banished (Skull Lair) |
| `graveyard_banish_from_field(players)` | For the rest of the turn, when they would banish monsters from a GY, they banish the same number of monsters they control that meet the same conditions instead (Spirit Elimination, rule `spirit-elimination`) |
| `force_activate(cards)` | Each Set card is revealed: a Trap that could be activated now (free-chain, Set before this turn, targets to choose) is activated by its controller and resolves next with no response; one that can't is destroyed face-down; another card stays Set (Bait Doll, rule `bait-doll`) |
| `discard(cards[, out])` | From the hand |
| `tribute(cards[, out])` | From the Monster Zone |
| `banish(cards[, out])` | `back = standby($opp, 4)`: back at that player's 4th Standby Phase from now (Dimensionhole, Lightforce Sword) |
| `return_to_hand(cards[, out])` | From the field |
| `add_to_hand(cards)` | From a GY or Deck |
| `to_deck(cards[, out])` | Into the owners' Decks, shuffled. `to = $opp`: into the opponent's Deck (Parasite Paracide) |
| `to_deck_top(cards)` | On top of the owner's Deck (a Fusion Monster to the Extra Deck) |
| `draw(player, n[, out])` | |
| `reveal(cards[, out])` | Shows them |
| `reorder_deck_top(player, n)` | The player orders the top `n` (Big Eye) |
| `set_card(cards)` | Sets Spells/Traps from the hand (Dust Tornado), or from the Deck (Pure Chaos; not a Field Spell; shuffle after) |
| `borrow(cards)` | The opponent's GY cards to this player's hand till the end of the turn (Graverobber) |
| `banish_face_down(cards)` | From the Deck, known only to its owner, kept for this card: `banished_by_this()` is it, while this card is on the field (Different Dimension Capsule) |
| `excavate_summonable(player)` | Cards, moved nowhere: the top of the Deck down to the first monster that can be Normal Summoned or Set (Reasoning) |
| `bottom_monster(player)` | A card: the monster nearest the bottom of their GY (Question). While the opponent declares a name in an effect that uses it, they can't look at that GY |
| `banish_kept(cards[, out])` | Banished face-up; this card keeps them, with their controller and position, for `return_to_field(kept_by_this())` (Different Dimension Gate; rule `returned-to-the-field`) |
| `banish_until_end_phase(cards[, out])` | Banished; each returns to its controller's field in the position it had, in this turn's End Phase, not as a Summon (Interdimensional Matter Transporter) |
| `banish_until_end_phase_doubled(cards[, out])` | The same; as each comes back its ATK then is doubled for as long as it stays face-up (what it gains later isn't), and it is destroyed in its controller's next Standby Phase, no chain (Cybernetic Zone, rule `cybernetic-zone`) |
| `return_to_field(cards)` | Kept cards back to the field they left, in their position, not as a Summon; with no free zone, to the GY |
| `to_extra_deck_at_end_phase(cards)` | Those monsters go back to the Extra Deck in this turn's End Phase (Magical Scientist) |
| `banish(cards, back = end_phase)` | They come back to the field in this turn's End Phase, in the position they were in (Strike Ninja) |
| `forbid_names(player, cards)` | That player can't activate Spells with those cards' names for the rest of the Duel (Cursed Seal of the Forbidden Spell) |
| `face_up_destroyed(player)` | Cards, in a GY: the monsters destroyed face-up on their side with the event's card (Backfire: `when(monsters_sent_to_graveyard($user \| $opp)), count(attribute == FIRE, face_up_destroyed($user)) > 0`) |
| `equips_that_fit(cards)` | Cards: the Equip Spells in their controller's GY that could be equipped to those monsters (The Kick Man) |

### Summoning

| Action | Notes |
|---|---|
| `special_summon(cards)` | Cards already chosen (`$target.1`) |
| `special_summon(filter, n, zones)` | Picks as it resolves (Elegant Egotist) |
| `ignore_conditions = true` | Its Summoning conditions are ignored (`special_only`, `no_revival`, `set_only`...) and it is properly summoned; the cards picked must be `free_summonable` (Level Up!) |
| `fusion_summon(banish = true)` | As `fusion_summon()`, the materials banished instead of sent to the GY (Fusion Gate) |
| `position = ...` | Left out: the player chooses face-up Attack or Defense. `attack`, `defense`, `set` (face-down Defense), `attack_or_set` |
| `to = owner` | Each to its owner's field |
| `to = before` | Each to the field it was destroyed by battle on, in the position it had then, no choice (Time Machine: `special_summon($event.card, to = before)`) |
| `fusion_summon()` | Polymerization: the engine's Fusion choices |
| `ritual_summon(monster)` | A Ritual Spell (Black Luster Ritual) |
| `summon_as_monsters(cards[, out])` | Spells/Traps as face-down 0/0 monsters (Magical Hats), with `shuffle_zones(cards)` |
| `summon_tokens(token, n, position = attack \| defense)` | `n` Tokens of that card (its `lists:` names it `special_summon`), no more than the free zones: `free_zones($user)` is as many as possible. `tribute_summon = false`: they can't be Tributed for a Tribute Summon (Multiply). The effect can't be activated while its player can't summon them |
| `special_summon_at_standby(cards, position = attack \| defense)` | They come back from the GY at the user's next Standby Phase, no chain (Revival Jam via Chosen One) |
| `no_summons(players)` | For the rest of the turn they can't Normal, Flip or Special Summon, but can Normal Set; the effect's own card still can (Dark Magic Curtain) |
| `tribute_as_own(cards)` | This turn the user may Tribute those monsters of the opponent's as their own (Tribute Summon or Set, costs, effects; a Ritual only face-up) and must Tribute one of them whenever they Tribute (Soul Exchange, rule `soul-exchange`). In `tribute(...)`, `$user.monster_zone` offers them |
| `summon_tokens(..., position = choose)` | Its player chooses each Token's position (Cobra Jar) |
| `summon_copy_token(token, card)` | A Token with that face-up monster's Type, Attribute, Level, ATK and DEF as they are now; its player chooses the position; the result is the Token (Physical Double) |
| `no_normal_summons(players)` | They can't Normal Summon or Set for the rest of the turn (Lava Golem) |
| `no_normal_or_flip_summons(players)` | They can't Normal Summon or Flip Summon for the rest of the turn; Normal Sets and Special Summons still (Tour of Doom) |
| `no_normal_or_flip_summons_next_turn(players)` | The same, in each one's next turn (Tour of Doom) |
| `fusion_support(players)` | Once this turn, their Fusion Summon of a Machine Fusion Monster may take monsters from their GY as materials (not under Necrovalley); one that does uses it, and all its materials are banished (Cybernetic Fusion Support, rule `cybernetic-fusion-support`) |
| `lucky_call(cards, call)` | The player's call for the 1 coin the effect of that card's chain link tosses, 0 Heads, 1 Tails: if it is right, this card's last `from: later;` effect resolves right after that effect, wherever the card is then (Lucky Chance: `lucky_call(one_coin_monster_below(), declare("Heads", "Tails"))`) |
| `name_next_trap_monster(card)` | After `as_trap_monster(...)`: the Trap Card this effect Special Summons is named that while it is a monster, face-down too, whatever negates it (Tiki Peace: `name_next_trap_monster(tiki_peace)`) |
| `all_heads(cards)` | Every coin the effect of that card's chain link tosses is Heads (Proton Blast) |
| `claim_counter_negation(players)` | Only this card uses what their Counter Trap negated: `counter_negated_types` is 0 after (Van'Dalgyon the Dark Dragon Lord: one copy) |
| `normal_summon_untributed(players, n)` | Once the effect has resolved, they Normal Summon (not Set) a monster from their hand that needs `n` Tributes, without Tributing, as their Normal Summon for the turn (Mausoleum of the Emperor) |
| `no_summons_next_turn(players)` | They can't Normal Summon, Set or Special Summon in their next turn (Non Aggression Area) |
| `summon_tokens(..., to_opponent = true)` | The Tokens go to the opponent's field (Ojama Trio: `summon_tokens(ojama_token, 3, position = defense, tribute_summon = false, to_opponent = true)`) |
| `summon_tokens(..., tribute_summon = not_this_turn)` | The Tokens can't be Tributed for a Tribute Summon the turn they are Special Summoned, but can after (Dandylion, rule `dandylion-tokens`) |
| `as_trap_monster(RACE, ATTR, level, atk, def, trap = false)` | The Trap Card is a Normal Monster and not a Trap Card while it is one: not `trap`, not `continuous`, its own effects don't apply (Tiki Peace's, rule `tiki-peace`). `name_next_trap_monster(card)` after it: named that, face-down too |
| `as_trap_monster(RACE, ATTR, level, atk, def, effect = true)` | The Trap Monster is an Effect Monster, not a Normal Monster (Metal Reflect Slime) |
| `lower_hand_levels_this_turn(players, n)` | The monsters in their hands now are `n` Levels lower (not below 1) for the rest of the turn, there and once Summoned (Cost Down) |
| `set_level_this_turn(cards, n)` | The Level of those cards in the hand or face-up on the field is `n` (1 to 12) until the end of the turn, and so are the Tributes needed; a Cost Down before it is dropped (Level Conversion Lab) |
| `ritual_summon(filter, exact = true)` | The Tributes' Levels equal the Ritual Monster's exactly; the player picks which monster the filter allows (Contract with the Abyss, Earth Chant: `ritual_summon(attribute == EARTH, exact = true)`, with `ritual_ready`) |
| `summon_original_token(token, card)` | A Token with that monster's original Type, Attribute, Level, ATK and DEF (Cloning) |
| `destroyed_along_with(tokens, card)` | When that card is destroyed, so are they (Cloning) |

A summon anywhere in an effect makes it need a free Monster Zone.

### LP

| Action | Notes |
|---|---|
| `damage(player, n)` | Damage |
| `gain_lp(player, n)` | |
| `lose_lp(player, n)` | Not damage (The Immortal of Thunder) |
| `pay_lp(player, n)`, `pay_lp(player, half)` | A cost: it can't be activated with less (half rounds down) |
| `pay_lp(player, lp_amount(step, a, b, ...))` | The player chooses the amount as the card is activated: a multiple of `step`, from `step` up to the first multiple at or above the highest of `a`, `b`, ..., and no more than their LP (Bark of Dark Ruler: `lp_amount(100, max(atk, ...), max(def, ...))`, rule `bark-of-dark-ruler`) |
| `paid_lp()` | A number: what this card paid with `lp_amount` (Bark of Dark Ruler: `boost(..., 0 - paid_lp(), 0 - paid_lp())`) |
| `swap_lp()` | Both players' LP change places: neither damage nor a gain (Reversal Quiz) |
| `lp_become_zero()` | Both players' LP become 0: the duel is a draw (Self-Destruct Button) |
| `reflect_effect_damage(player)`, `no_effect_damage(player)` | The damage the answered link would deal them goes to the other player; or none of it is dealt (Barrel Behind the Door, Trap of Board Eraser) |
| `share_lp()` | Both players' LP become half their total (rounded down) (Yu-Jo Friendship) |

### Stats and positions

| Action | Notes |
|---|---|
| `boost(cards, atk, def, until = end_of_turn)` | Worked out for each card (`boost(all(...), atk, 0, ...)` doubles each) |
| `set_atk(cards, n, until = damage_calculation \| end_of_turn \| battle_phase_end)` | Its ATK becomes `n` |
| `boost(cards, atk, def, until = end_of_opponents_turn \| face_up)` | Lasting on the card: till the end of the opponent's next turn (Bazoo the Soul-Eater), or for as long as it stays face-up on the field (Zombyra the Dark) |
| `collect_equips(card)` | Every Equip Card on the field goes onto that monster; one that can't equip it is destroyed, and all are if it is gone (Collected Power) |
| `swap_atk_def(cards, until = end_of_turn)` | Original ATK and DEF switched |
| `set_def_this_turn(cards, n)` | Their DEF is `n` till the end of this turn (Micro Ray) |
| `switch_stats_while_face_up(cards)` | Their current ATK and DEF change places till the end of the opponent's next turn, while this card stays face-up; later changes are added on top (Weapon Change, rule `weapon-change`) |
| `set_stats(cards, atk, def)` | Face-up monsters' ATK and DEF become those numbers while they stay face-up on the field, over every other change; negating the card that did it ends it (Copycat: `set_stats(this, $target.1.original_atk, $target.1.original_def)`, rule `copycat`) |
| `change_position(cards, position = attack \| defense \| set \| other)` | `flip_effects = false`: no FLIP effect |
| `flip(cards)` | Face-up; FLIP effects start (`flip_effects = false`: they don't) |
| `keep_position(cards, until = end_of_turn \| end_of_next_turn)` | Its controller can't change it |
| `cannot_attack_next_turn(cards)` | |
| `destroy_at(cards, end_phases(n, who))`, `destroy_at(cards, end_of_turn)` | A countdown |
| `cannot_attack_this_turn(cards)` | They can't attack for the rest of the turn (Tribute Doll) |
| `halve_original_atk(cards)` | Their original ATK is halved while they stay face-up: boosts come after (Adhesion Trap Hole) |
| `halve_original_atk_this_turn(cards)` | Their original ATK is halved (rounded up) till the end of the turn, after every other change to it; boosts come after (Shrink, rule `shrink`) |
| `race_this_turn(players, RACE)` | Their face-up monsters are that Type until the End Phase, newcomers too (D. Tribe) |
| `this_turn(rule(filter))` | `cannot_be_destroyed_by_battle`, `piercing`, `cannot_attack`, `cannot_be_destroyed_by_effects` (card effects, not battle) or `cannot_be_targeted_by_monster_effects` (neither player's monster effects can target it) holds for the rest of the turn for whatever monster the filter holds for then, whatever becomes of this card (Charm of Shabti, Meteorain, Paladin of White Dragon, Aegis of the Ocean Dragon Lord) |
| `this_turn(rule(filter), current)` | As above, but only for the monsters the filter holds for as it resolves, not those that come later (Amazoness Scouts: `this_turn(cannot_be_destroyed_by_effects(face_up & archetype("Amazoness") & controlled), current)`) |
| `no_special_summons_this_turn(player)` | In `cost:`: they can't Special Summon for the rest of this turn (Card of Demise) |
| `no_damage_this_turn(player)` | They take no damage of any kind for the rest of this turn (Card of Demise); the LP loss of `lose_lp` is no damage |
| `raise_level(cards)` | Each face-up monster's Level goes up by 1 for as long as it is face-up on the field (Ancient Dragon) |
| `boost(cards, atk, def, until = end_of_next_turn)` | Till the end of the turn after this one (Juragedo) |
| `boost(cards, atk, def, until = negated)` | While it stays face-up on the field, and lost for good once the card's effects are negated (The Winged Dragon of Ra) |
| `swap_original_atk(a, b)` | The two face-up monsters' original ATK change places till the end of the turn (Amazoness Spellcaster) |
| `set_def_this_turn(cards, n)` | Their DEF becomes `n` till the end of the turn (Unity) |
| `add_spell_counters(cards, n)`, `remove_spell_counters(cards, n)` | Spell Counters on face-up cards that can hold them (`spell_counters(...)`, rule `spell-counters`); adding stops at their maximum. Also in a `cost:` (Pitch-Black Power Stone) |
| `remove_field_spell_counters(player, n)` | Removes `n` from among their face-up cards; they pick which (Mega Ton Magical Cannon) |
| `clear_spell_counters(cards)` | Removes all of them (Exhausting Spell) |

### Equips, links, control

| Action | Notes |
|---|---|
| `equip(monster, atk, def)` | An Equip Spell, or a Trap that equips itself (Metalmorph, Kunai with Chain: it stays on the field; with no monster to go on it goes to the GY). `original = true`: the numbers become its original ATK/DEF. `control = true`: the monster is yours while it is on it (Snatch Steal). `destroy_when = leaves \| destroyed` |
| `link(monster)` | A card tied to a monster without equipping it (Call of the Haunted: `link(special_summon($target.1, position = attack), destroy_when = leaves)`) |
| `link(card, destroyed_with = leaves)` | Tied to any face-up card (a Spell: Mask of Dispel); this card is destroyed when that one leaves the field, and leaving itself frees nothing. `this.linked` is the card |
| `equip_monster(cards, monster, atk, def)` | Cards from the field or GY equipped to a face-up monster as Equip Cards, in the effect's player's Spell & Trap Zones whoever controls the monster (none free: to the GY). Sword Hunter: `equip_monster(destroyed_by_battle(this), this, 200, 0)`; Archfiend of Gilfer equips itself to either side's monster: `equip_monster(this, $target.1, -500, 0)`; `original = true` (Relinquished) |
| `equip_monster(cards, monster, atk, def, control = true)` | As `equip_monster`, and the user takes control of the monster while it is equipped this way (Dark Necrofear) |
| `move_equip(equip, monster)` | Tailor of the Fickle |
| `equip_from_graveyard(equip, monster)` | The Equip Spell in the GY is equipped to that monster in the user's Spell & Trap Zone, giving what its own effect gives, no cost paid (The Kick Man) |
| `take_control(cards, until = end_phase)` | Change of Heart |
| `take_control(cards)` | For good (Possessed Dark Soul) |
| `return_control_to_owners(cards)` | Control of those monsters goes back to their owners once (Owner's Seal: `return_control_to_owners(all(monster, ($user \| $opp).monster_zone))`) |
| `no_draw_next_draw_phase(players)` | They can't draw in their next Draw Phase (Penalty Game!) |
| `double_battle_damage_to(players)` | The battle damage they take in this battle is doubled (Cross Counter) |
| `union_attack(cards)` | Each gains the ATK of the controller's other face-up Attack Position monsters from the start of the Battle Phase, inflicts no battle damage, and the others can't attack this turn (Union Attack) |
| `special_summon_at_standby(cards, next_turn = true)` | As `special_summon_at_standby`, in the opponent's next Standby Phase, onto its owner's side (Vampire's Curse) |
| `pierced()` | In the battle just fought the attacker's ATK was higher than the DEF of the Defense Position monster it attacked (Spiral Spear Strike) |
| `material_listed_on(cards)` (card test) | Its name is a Fusion Material of one of those Fusion Monsters (Centrifugal Field) |
| `equip(..., banish_when = destroyed)` | The equipped monster is banished when the equip card is destroyed (Fulfillment of the Contract, Re-Fusion) |
| `fusion_summon(tributed = true)` | A Fusion effect from a monster on the field: its cost `tribute($target.1)` Tributes the materials the player picked, and this Special Summons the Fusion Monster, no Fusion Summon (The Light - Hex-Sealed Fusion) |
| `when(added_from_deck(this))` | This card was added from the Deck to the hand by a card effect, drawing included; it activates in the hand (Watapon) |
| `take_control(cards, until = your_end_phase)` | Until the End Phase of the user's next turn (Electromagnetic Bagworm) |
| `give_control(cards)` | To the opponent, for good |
| `switch_control(a, b)` | Invader of the Throne |
| `equip_from_graveyard(card, monster)` | That Equip Spell (in a GY) goes face-up to the user's field and is equipped to the monster by its own equip resolution, not activated. No zone, or it no longer fits: nothing; it equips nothing: it goes to the GY (Guardian Elma, rule `guardian-elma`; Chopman the Desperate Outlaw). Not from a GY under Necrovalley |
| `copy_spell(card)` | Double Spell: that Spell in the opponent's GY is used by the effect's user. An Equip, Continuous or Field Spell goes face-up to their field first. Once the link resolving now is done, they choose its targets and pay its cost, and it resolves with no chain (rule `double-spell`) |
| `union_equip(card, monster)` | That Union Monster is equipped to that monster as by its own effect. The monster gone, or no zone: it goes to the GY. The templates `union(host)` and `union_return` do both halves |
| `equip_captive(card, monster)` | The same by another card's effect: the Union Monster gets none of its own effects (Union Rider) |
| `unions_on(cards)`, `union_hosts(cards)` | Cards: the Union Monsters equipped to them; the monsters a Union Monster could be equipped to now |
| `host_before()` | The monster this card is equipped to, or was before its cost took it away (Kiryu) |
| `linked_to(cards)` | The cards linked to those (Battle-Scarred, from its "Archfiend") |

### Negation and chains

| Action | Notes |
|---|---|
| `negate_effect(cards[, out])` | The chain links of those cards resolve to nothing |
| `change_attacker(card)` | That monster becomes the attacker; the attack target stays (Dark Spirit of the Silent) |
| `destroy_at_damage_step_end(cards)` | Destroyed at the end of this Damage Step (Destruction Punch) |
| `negate_activation(cards[, out])` | A Spell/Trap Card's activation |
| `negate_summon(cards[, out])` | The summon fails; the card stays for `destroy($out.1)` |
| `negate(cards, until = end_of_turn)` | Face-up cards negated for the turn |
| `retarget(card, cards)`, `redirect_attack(cards)` | Shift, Fairy's Hand Mirror |
| `apply_to_other_player(card)` | That card's activation on the chain resolves for the other player, `$user` and `$opp` swapped (Mystical Refpanel) |
| `destroy_instead(this)` | Fake Trap |
| `cannot_be_destroyed_by_answered(players)` | The link this card answered (`when(activated(...))`) destroys none of the monsters those players control as it resolves: whatever is in their Monster Zones then. Only that link, only this chain (White Hole on Dark Hole) |
| `cannot_activate(players, cards)` | Those names can't be activated this turn (Sangan's lock) |

### Cards gone this turn

| Value | Cards |
|---|---|
| `destroyed_in_battle(players)` | Theirs destroyed by battle this turn, still in their GY (Lady Panther, The Forgiving Maiden) |
| `sent_by_opponent(players)` | Theirs the opponent's card effects sent to their GY this turn, still there (Fairy Guardian) |
| `mark(cards)`, `unmark(cards)` | `marked(card)` holds from `mark` until `unmark` or until it is placed again; any card, not only monsters (Return of the Doomed) |

### The turn and battle

| Action | Notes |
|---|---|
| `no_battle_damage(player)` | For this battle (Kuriboh) |
| `no_battle_damage(players, until = end_of_turn)` | They take no battle damage for the rest of the turn (Waboku) |
| `no_damage(players, until = end_of_next_turn)` | They take no damage at all, battle or effect, till the end of the next turn (Crush Card Virus) |
| `battle_own_monster(cards)` | The attack's target becomes that monster of the attacker's controller's own, and the Damage Step goes on to damage calculation with it; its battle damage is that player's (Ancient Lamp, rule `ancient-lamp`) |
| `cannot_be_destroyed_by_battle(players, until = end_of_turn)` | Their monsters, those summoned later too, can't be destroyed by battle for the rest of the turn (Waboku). As a lasting effect with a condition it is a rule (section 8) |
| `at_end_phase(players)` | The card's `from: later;` effect resolves at the start of that player's next End Phase, not this turn's (Sinister Serpent: `at_end_phase($opp)`). Scheduled as this step runs, so put it before any step that could stop the resolution |
| `at_draw_phase(players)` | The card's `from: later;` effect resolves at the start of that player's next Draw Phase, before the draw, with no chain; a skipped Draw Phase drops it (Maharaghi, Hino-Kagu-Tsuchi, rule `draw-phase-laters`) |
| `register_battle_damage(cards)` | Arms the card's `from: registered;` effect on that monster for the rest of the turn (The Secret of the Bandit); the same card and monster again add nothing |
| `destroy_battled_at_battle_end()` | At the end of this turn's Battle Phase, every monster still on the field that was involved in damage calculation this turn after this resolved is destroyed by the user's effect (After the Struggle, rule `after-the-struggle`) |
| `set_base_stats(cards, atk, def)` | Their original ATK and DEF become these while they stay on the field (Twin-Headed Behemoth: `set_base_stats(special_summon(this), 1000, 1000)`) |
| `last_turn(kept)` | What Last Turn sets up once its chain is done: the turn player Special Summons 1 monster from their Deck (one that could be Normal Summoned) in Attack Position, a Battle Phase of its own in the middle of the current phase where it attacks the monster kept, for no battle damage, then the End Phase's decision (`keep(select(monster, 1, $user.monster_zone), 1), send_to_graveyard(... - $out.1), last_turn($out.1)`, rule `last-turn`) |
| `add_shield(cards)` | A counter on each: the next time it would be destroyed by another card's effect, the counter goes instead (Magic Reflector, rule `magic-reflector`) |
| `piercing_this_turn(cards)` | Their attacks pierce till the end of the turn (Exarion Universe) |
| `direct_attack_this_turn(cards[, max])` | They can attack directly till the end of the turn, while their ATK is no more than `max` (Jowls of Dark Demise, Kiryu; Secret Pass to the Treasures: 1000) |
| `make_direct_attack()` | The attack under way becomes a direct attack (Toon Defense) |
| `destroy_at_standby(cards, n)` | This card destroys them in its controller's `n`-th Standby Phase from now, with no chain, while both stay (Viser Des, rule `viser-des`) |
| `protect_set_spell_traps()` | Set Spells and Traps can't be destroyed until the opponent's next End Phase (Timidity) |
| `skip_draw_phases(players, n)` | They skip their next `n` Draw Phases; it doesn't add up (Reckless Greed). `skip_next(...)` also takes `main_phase_1` (Timeater) |
| `advance_turn_count(cards)` | A card that counts turns counts 1 more (Pyro Clock of Destiny) |
| `trap_from_hand_this_turn(players)` | Each may activate 1 Trap from the hand this turn (Makyura the Destructor) |
| `swap_deck_and_graveyard()` | Each player's Deck and GY trade places (Exchange of the Spirit) |
| `to_deck_face_up(cards)` | Shuffled into its Deck face-up; drawn, it is `face_up` in the hand (Pharaoh's Treasure: `when(drawn(this)), count(face_up, this) > 0`) |
| `rearrange_face_down(players)` | Each puts their face-down Defense Position monsters in any of the zones those are in (Wandering Mummy) |
| `at_end_phase_this_turn(players)` | As `at_end_phase`, in this turn's End Phase; activated in the End Phase, once the chain has resolved (Super Rejuvenation, rule `super-rejuvenation`) |
| `extra_attack(cards)` | Those monsters can attack twice this turn (Gray Wing) |
| `face_down_cannot_be_attacked()` | For the rest of the turn, no face-down Defense Position monster can be attacked (A Feint Plan) |
| `as_trap_monster(RACE, ATTR, level, atk, def)` | The next Trap Card this effect Special Summons is a Normal Monster with these stats while on the field, and still a Trap Card (Embodiment of Apophis: `as_trap_monster(REPTILE, EARTH, 4, 1600, 1800), special_summon(this)`, rule `trap-monsters`) |
| `grant_this_turn()` | The card's `from: granted;` effect becomes its user's for the rest of the turn (Last Will) |
| `end_battle_phase()` | |
| `no_battle_phase(players)` | They can't conduct their Battle Phase this turn. In `cost:`, an oath: a negated activation lifts it, a negated effect doesn't (Soul Exchange) |
| `second_battle_phase()` | Weather Report |
| `skip_next(players, draw_phase \| standby_phase \| battle_phase \| turn)` | |
| `no_spell_traps(players)` | Cold Wave |
| `watch_draws(players, atk, turns)` | Until the end of their `turns`-th turn from now (this turn counts if it is theirs), each card those players draw is shown to this card's user, and a monster of `atk` or less is destroyed as it is drawn (Deck Devastation Virus, rule `deck-devastation-virus`) |
| `no_spell_cards(players)` | They can't activate Spell Cards until the end of the next turn (Sonic Jammer) |
| `no_position_changes(players)` | Their controllers can't change battle positions or Flip Summon during those players' next turn; card effects still can (Mesmeric Control) |
| `lock_zones(n)` | The player picks n empty Main Monster Zones (Ground Collapse) |
| `lock_zones(n, $opp, up_to = true)` | Only those players' zones; the player may stop ("Done") after the first. The zones stay locked while this monster is face-up on the field, chosen again when it next is (Ojama King) |
| `copy_chained_spell(player)` | Serial Spell: the Spell of the chain link right below is used again by `player`, with no chain, its cost not paid again, its conditions not checked, its targets chosen anew (rule `serial-spell`) |
| `no_trap_cards(players)` | No Trap Cards can be activated by those players till the end of the turn (Forced Ceasefire, Triangle Ecstasy Spark) |
| `negate_traps_this_turn(players)` | The effects of Traps those players control are negated till the end of the turn (Triangle Ecstasy Spark) |
| `cannot_attack_turns(cards, n)` | They cannot declare an attack in their controller's next `n` turns (Harpie Lady 3) |
| `no_attacks_next_turn(players)` | Those players cannot declare an attack during their next turn (Teva) |
| `atk_by_name_this_turn(player, name, n)` | The ATK of each of the player's monsters with that name becomes `n` till the end of the turn (Mokey Mokey Smackdown) |
| `no_effect_damage_this_turn(players)` | Those players take no effect damage till the end of the turn (Pikeru's Circle of Enchantment) |
| `lock_activation(cards)` | The cards cannot be activated while the card whose effect locked them is face-up (Xing Zhen Hu) |
| `attack_only_this_turn(cards)` | This turn the opponent's attacks must target those monsters while they are on the field (several: any of them); no direct attacks (Taunt) |
| `attacks_become_direct(players)` | This turn those players' monsters' attacks are direct attacks, the one under way too (Absolute End) |
| `negate_defense_position_this_turn()` | Until the end of the turn, face-up Defense Position monsters' effects are negated (Gorgon's Eye) |
| `no_damage_from_opponent_this_turn(players)` | They take no damage from their opponent's cards this turn, battle or effect (Hallowed Life Barrier) |
| `attack_again(cards)` | The monster may attack again at once, its next attack (Element Dragon, rule `chain-attack`) |
| `draws_go_to_graveyard()` | The chain link this answers draws its cards to the GY instead, shown to both players (Muko, with `only_draws()`) |
| `greed_damage(n)` | Each player takes `n` for each card `counts_effect_draws` counted them drawing, and the counts start again (Greed) |
| `go_to_end_phase()` | Once the chain has resolved, the turn goes on to its End Phase (Neko Mane King) |
| `hand_limit(players, n)` | Their hand size limit for the rest of the duel (Hieroglyph Lithograph) |
| `must_attack_this_turn(cards)` | They must attack this turn if they can: the Battle Phase can't end first (Diffusion Wave-Motion; rule `must-attack`) |
| `must_attack_only(cards)` | This turn the opponent can attack only those monsters, and must attack with all theirs that can (Staunch Defender) |
| `attack_all_this_turn(cards)` | They can attack each of the opponent's monsters once this turn |
| `only_attacker_this_turn(cards)` | No other monster of their controller's can attack this turn |
| `negate_destroyed_this_turn(cards)` | This turn, effects of monsters they destroy by battle can't activate and are negated |
| `cannot_attack_directly(cards)` | They can't attack directly while on the field (Magical Scientist) |
| `no_activation_this_turn(cards)` | Those cards can't be activated this turn, wherever they go (Fairy of the Spring; do it before moving them) |
| `no_activations(player)` | In `cost:`: they can activate nothing else this turn (Chaos Emperor Dragon) |
| `no_monster_effects(player)`, `no_spell_trap_activations(players)`, `no_spell_trap_sets(player)` | They can't do that for the rest of this turn (Judgment of the Pharaoh, Sasuke Samurai #2) |
| `no_spell_trap_activations_for(players, n)` | They can't activate Spell or Trap Cards from now to the end of their `n`-th turn (this turn too, if it is theirs; Setting is not stopped): The Wicked Avatar `no_spell_trap_activations_for($opp, 2)` |
| `negate_spell_traps_this_turn(player)` | Their Spells and Traps on the field are negated for the rest of this turn, later ones too (Judgment of the Pharaoh) |
| `negate_monsters_this_turn(player)` | Their monsters on the field are negated for the rest of this turn, later ones too, and their monster effects already on the chain (Judgment of the Pharaoh) |
| `piercing_while_face_up(cards)`, `battle_proof_while_face_up(cards)` | Those face-up monsters inflict piercing battle damage, or can't be destroyed by battle, while they stay face-up on the field (Pure Chaos) |
| `cannot_attack_while_face_up(cards)` | They can't attack while they stay face-up on the field (Silent Doom) |
| `cannot_be_tributed(cards)` | They can't be Tributed while they stay as they are (Archfiend's Roar) |
| `cannot_be_tributed_this_turn(cards)` | They can't be Tributed for the rest of this turn, whoever controls them (Mind Control: `take_control($target.1, 1, until = end_phase), cannot_attack_this_turn($out.1), cannot_be_tributed_this_turn($out.1)`) |
| `direct_damage_becomes(cards, n)` | The battle damage of their direct attacks this turn is n (Dark Scorpion Combination) |
| `final_countdown(player)` | That player wins at the end of the 20th turn from this one, it counting as the 1st; `Duel::countdowns` for the UI (Final Countdown). `final_countdown_after(player, n)`: of the `n`th (Time Limit). Nothing if one is under way for them |

### Choices and chance

| Function | Notes |
|---|---|
| `ask("question")` | Yes/no as it resolves; `by = $opp` |
| `either(a, b, prompt = "...")` | Do A or B (section 7) |
| `choose_player()` | A player |
| `declare(race)`, `declare(attribute)`, `declare(card_name)`, `declare("ATK", "DEF")` | The player declares; the card keeps it as `declared()`. `pick = 2, by = $opp`: declare 2, the opponent picks 1 (Earthshaker) |
| `declare(level, max = n)` | As it resolves, the player declares a Level among the face-up monsters' Levels up to `n`; `declared()` is that Level. Not in a `cost:` (its picks are made before anything is declared): use `levels_of` there |
| `declare(count, max = n)` | In a `cost:`, the player declares a number from 1 to `n` (`max = this.spell_counters`), the numbers a target still allows when the effect also has `target(...)`; `declared()` is that number in the cost and in the resolution (Blast Magician: `cost: [ declare(count, max = this.spell_counters), remove_spell_counters(this, declared()) ];`, rule `blast-magician-counters`) |
| `declare("A", "B", "C", by = $opp)` | The opponent declares 1 of the options, as it resolves; `declared()` is which, from 0 (Ordeal of a Traveler) |
| `choose_effect("A", condition, "B", condition)` | In `cost:`: the player chooses 1 of 2 effects as they activate it, each offered only while its condition holds; `declared()` is which (0 or 1) (Don Zaloog, Pyramid Energy). An effect that targets does so once it is chosen: `target(filter, count(declared() == 0, this), zones, 1)`, and it isn't offered with nothing to target (Dark Scorpion - Gorg the Strong) |
| `roll_die(again = 6)` | Rolled again while it shows that number (Needle Wall). A pick by `rolled()` is not needed beforehand (rule `requirements`) |
| `roll_off()` | Both players roll, again on a tie: the player who rolled lower, and `rolled()` is the winner's roll (Dice Jar) |
| `roll_die(by = $opp)` | The opponent rolls (Sixth Sense) |
| `remember(n)` | The card keeps the number for `declared()`, in its other effects too, while it stays (Mirage of Nightmare), and the rest of this effect has it even with the card gone (Chaos Emperor Dragon). In `cost:`, the resolution has it (Pandemonium) |
| `levels_of(cards)` | Their Levels, as a set. As `select`'s count in a `cost:`, the player picks exactly one of those many; it must be the effect's last pick, with no `target` after it (Skull Lair: `banish(select(monster, levels_of(all(face_up, ($user \| $opp).monster_zone)), $user.graveyard), 1)`) |
| `call_coin()` | True if the call was right |
| `toss_coins(n)` | How many Heads |
| `declare_name(player, 0 \| 1)` | They declare a card name (1: a Monster Card's); `declared_name()` is it: `name == declared_name()` (Dark Designator, Great Phantom Thief). In `cost:`, the name is declared as it is activated and kept for the resolution (Mind Crush) |
| `declare(race \| attribute, by = $opp)` | The opponent declares as it resolves, one Type or Attribute alone (DNA Checkup); `declare_second(attribute, by = $opp)` is their second declaration, which can't be the first's |
| `as_trap_monster(declared(), declared_second(), 4, 1800, 1000)` | The Trap Monster is the Type and Attribute the card declared as it was activated, Divine-Beast and DIVINE too: `cost: [ declare(any_race), declare_second(any_attribute) ]` (Swamp Mirrorer) |
| `declare_second(race \| attribute)` | In `cost:`, after a `declare`: a second declaration, `declared_second()` (Abyssal Designator: `declare(any_attribute), declare_second(any_race)`) |
| `declare(any_attribute)`, `declare(any_race)` | DIVINE and Divine-Beast can be declared too (Abyssal Designator) |
| `declare_number(player, a, b)` | They declare a Level from `a` to `b`; `declared_number()` is it (Reasoning) |
| `roll_and_choose(n)` | `n` dice, and the player keeps one result: `rolled()` (Roulette Barrel) |
| `select(..., optional_if = condition)` | In a `cost:`: none may be picked while the condition holds (Spell Shield Type-8) |
| `select(..., optional = "question")` | In a `cost:`: the player is asked first, and may leave it out; `count($out.1)` says which, for the `target` after it too (Enemy Controller) |
| `mark(cards)` | Remembered until placed on the field again; `marked(cards)` |
| `redo_dice_this_turn(player)` | Once this turn that player may have a die, or all the dice of one roll, rolled again (Dice Re-Roll) |
| `select(..., different_names = true)` | No two of the picks have the same name (Mustering of the Dark Scorpions) |
| `remove_counters(this, n)` | In `cost:`: it can't be activated with fewer (Legendary Flame Lord) |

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
| `boost(equipped, atk, def, per = n)` | An Equip Spell's; `standby_phases_equipped()` (Germ Infection) |
| `boost(linked, atk, def)` | A Trap `link`ed to a monster (Shadow Spell: `boost(linked, -700, 0)`) |
| `cannot_attack(who)`, `cannot_attack(filter[, who])`, `cannot_attack(equipped \| linked)` | |
| `fewer_tributes(n)`, `fewer_tributes(n, original_atk = a)` | This monster can also be Normal Summoned/Set with `n` Tributes; with fewer than its Level needs its original ATK and DEF are halved, or ATK becomes `a` (Fusilier Dragon: `fewer_tributes(0)`; Behemoth the King of All Animals: `fewer_tributes(1, original_atk = 2000)`) |
| `trap_activation_damage(n)` | Each Trap Card activation deals `n` damage to its player right after it resolves (Chain Burst) |
| `cannot_be_tributed_for_summon(filter)` | Those cards cannot be Tributed for a Tribute Summon/Set (Fox Fire) |
| `cannot_be_tributed(this_card)` | While it is face-up it can't be Tributed at all: for a Tribute Summon or Set, a cost or an effect (Summoner Monk, rule `summoner-monk`) |
| `takes_no_effect_damage(this_card)` | While it is face-up, its controller takes no effect damage (Des Wombat, rule `des-wombat`) |
| `halves_other_monsters(this_card)` | While it is face-up the ATK and DEF of every other monster on the field are halved, rounded up, once everything else is worked out (The Wicked Dreadroot, rule `wicked-gods`) |
| `no_traps_on_normal_summon(filter)` | When one of these is Normal Summoned, no Trap Card can be activated in response to it or anything chained to it (Eagle Eye, Tactical Espionage Expert, Invasion of Flames, Creeping Doom Manta) |
| `negate_first_spell_targeting(filter)` | The first Spell that targets one of these is negated (once per card; Rare Metalmorph: `equipped`) |
| `cannot_be_attacked(condition)`, `unaffected_by_spells(condition)` | Deepsea Warrior, The Legendary Fisherman |
| `cannot_change_position(filter)` | Thousand-Eyes Restrict |
| `to_defense_position(filter)` | Face-up Attack Position monsters matching are turned to Defense Position and stay (Level Limit - Area B) |
| `spell_economics(this_card)` | Its controller pays no LP to activate Spell Cards (Spell Economics) |
| `pins_flipped_monsters(this_card)` | Monsters flipped face-up while it is face-up can't be changed in position by their controller (Judgment of the Desert) |
| `opponent_draws_only_in_draw_phase(this_card)` | Its controller's opponent draws nothing outside the Draw Phase (no Deck-out either), and can't activate what would surely make them draw: a Spell, Trap or monster effect they choose to use, not a mandatory trigger (Protector of the Sanctuary; Pot of Greed and Card Destruction can't be activated, Morphing Jar still flips) |
| `dora_of_fate(target)` | Records the monster's Level for its controller's next-turn Normal Summon of 1 Level lower, dealing 500 x Level (Dora of Fate) |
| `boost_original_this_turn(filter, atk, def)`, `original_def_this_turn(filter, def)` | Change original ATK/DEF for the turn (Thousand Energy, Curse of Anubis) |
| `low_normals_lost_in_battle(who)` | How many Level 2 or lower Normal Monsters of `who` were destroyed by battle this turn (Human-Wave Tactics) |
| `lock_position(race == DRAGON, defense)`, `lock_position(equipped \| linked)` | Dragon Capture Jar, Spellbinding Circle |
| `direct_attack(this)` | It can attack directly |
| `attack_half_target(equipped)` | When its monster attacks a monster, it gains half that monster's ATK (rounded up) during damage calculation only; each copy adds its own; Reverse Trap turns it to a loss (Metalmorph, rule `metalmorph`) |
| `attack_in_defense(this)` | It can attack while in face-up Defense Position, with its ATK, and stays in Defense Position (Total Defense Shogun, rule `total-defense-shogun`) |
| `attack_tribute(this)` | It declares an attack only by Tributing 1 other monster its controller controls (Panther Warrior, Insect Queen) |
| `destroy_flip_summoned(filter)` | A monster it holds for is destroyed as its Flip Summon succeeds, by this card's controller, before its own effects (FLIP or "when Flip Summoned") start; no chain (Goblin Fan: `face_up & level <= 2`, rule `goblin-fan`) |
| `piercing(this \| equipped)` | |
| `piercing(filter)` | Every monster it holds for (Dragon's Rage: `face_up & race == DRAGON & controlled`) |
| `negate_battle_destroyed(filter)` | A monster destroyed by battle with a monster the filter holds for has its effects negated, on the field and in the GY (Dark Ruler Ha Des: `face_up & race == FIEND & controlled`). The filter is tested on the monster that destroyed it; `$event.card` is the destroyed monster (Twin-Headed Wolf: `this_card & count(flip, $event.card) > 0 & ...`) |
| `banish_battle_destroyed(filter)` | A monster a monster it holds for destroys by battle is banished instead of going to the GY (Lesser Fiend) |
| `negate_spells_targeting(filter)`, `negate_traps_targeting(filter)` | A Spell (Trap) effect that targets a card it holds for is negated, and its card destroyed; a Continuous card or Equip that stays on it (a `link` or a bound card) is destroyed as soon as rules are checked (Freed the Matchless General, Tyrant Dragon, rule `negate-targeting-effects`) |
| `opponent_cannot_attack(filter)` | The opponent's monsters can't attack a monster it holds for (Marauding Captain: `face_up & race == WARRIOR & controlled & !this_card`) |
| `no_direct_attacks(filter)` | A monster it holds for can't attack directly, even by its own effect; one that can only attack directly attacks as any other (Marshmallon Glasses: `!controlled & count(face_up & name == marshmallon, $user.monster_zone) > 0`) |
| `second_attack_if_monster(filter)` | A monster it holds for can attack twice each Battle Phase while the opponent controls a monster: never a direct attack with the second (Tyrant Dragon) |
| `monster_grave_damage(n)` | Each time a monster is sent from a Monster Zone to a GY, its owner takes `n` (Fatal Abacus) |
| `no_spirit_return(filter)` | Spirits it holds for don't return to the hand in the End Phase (Spiritual Energy Settle Machine: `spirit`) |
| `choose_attack_targets(filter)` | When a monster it holds for declares an attack with a choice of targets, this card's controller picks the target (Pass: a direct attack, when one is possible); the attacker's player only says which monster attacks (Patrician of Darkness: `!controlled`, rule `patrician-of-darkness`) |
| `direct_attack_only(filter)` | It can attack only directly (Inaba White Rabbit: `this_card`) |
| `halve_battle_damage(filter)` | Battle damage it inflicts is halved, rounded up (Susa Soldier) |
| `attack_all(filter)` | It can attack each of the opponent's monsters once a Battle Phase, and directly only before it has attacked a monster (Asura Priest, rule `asura-priest`) |
| `cannot_be_destroyed_by_targeting(filter)` | Not destroyed by a card effect that targets it (Heart of Clear Water: `equipped`) |
| `cannot_be_destroyed_by_effects(filter)` | Not destroyed by card effects (Fusion Sword Murasame Blade: `this_card`) |
| `lower_level(filter[, n])` | Its Level is 1 (or `n`) lower, not below 1, in the hand and face-up on the field (A Legendary Ocean: `attribute == WATER & (face_up \| !on_field)`; Demotion: `lower_level(equipped, 2)`) |
| `copy_linked_stats(filter)` | Its ATK and DEF are those of the card it is `link`ed to (Gradius' Option) |
| `redo_coin_toss()` | When a coin toss is performed, this card's controller may toss all the coins again, once per turn (Second Coin Toss) |
| `deck_top_revealed()` | Both Decks are upside down: their top cards are shown to both players (Convulsion of Nature) |
| `gains_become_damage(who)` | An effect that would make `who` gain LP inflicts that much damage instead (Bad Reaction to Simochi: `$opp`) |
| `double_tribute(filter)` | This monster can be 2 Tributes for the Tribute Summon or Set of a monster it holds for (Kaiser Sea Horse: `attribute == LIGHT`) |
| `original_stats_while(atk, def, condition)` | Its original ATK and DEF are these while the condition holds; other changes apply on top (Arsenal Bug) |
| `gains_per_spell(this, n)` | It gains `n` ATK till the end of the turn each time a Normal or Quick-Play Spell resolves (Des Volstgalph) |
| `field_treated_as(card)` | The field is treated as that Field Spell while none is face-up on either side (Maiden of the Aqua: `umi`) |
| `destroyed_with(card)` | It is destroyed when a face-up copy of that card on the field is, either player's (the `newer_toon` template) |
| `destroy_in_standby(condition)` | It is destroyed in its controller's Standby Phase, with no chain, if the condition holds then (Bottomless Shifting Sand) |
| `trap_same_turn()` | Its controller can activate 1 Trap a turn the turn it was Set (Temple of the Kings) |
| `attacks(this, n)` | Attacks a turn (Hayabusa Knight) |
| `attacks_per_equip(this)` | One more attack each Battle Phase for each Equip Card on it (Armed Samurai - Ben Kei) |
| `attack_cost(this \| who, n)`, `attack_cost(who, deck = n)` | LP (or top Deck cards) to declare an attack |
| `negate(filter)` | Negates face-up cards (Jinzo's `trap`, Imperial Order's `spell`); never its own card |
| `cannot_activate(filter)` | They can't be activated (`name == monster_reborn`) |
| `send_to_graveyard(filter)` | Sends matching monsters to the GY whenever rules are checked (Call of Darkness) |
| `cannot_set()`, `banish_instead()` | Light of Intervention, Banisher of the Light |
| `set_spells_first()` | Spell Cards are activated only Set, from their controller's next turn (Anti-Spell Fragrance) |
| `reveal_hand(who \| turn_player())` | The Eye of Truth |
| `opponent_cannot_target(filter)` | The opponent's cards can't target a card it holds for (Horus' Servant: `monster & face_up & controlled & archetype("Horus the Black Flame Dragon")`) |
| `no_battle_damage_while(condition)` | Its controller takes no battle damage while the condition holds (Spirit Barrier: `this_card & count(monster, $user.monster_zone) > 0`) |
| `counts_effect_draws(this_card)` | While it is face-up, every card a player draws by a card effect is counted, for `effect_draws_counted()` and `greed_damage` (Greed) |
| `opponent_hand_limit(n)` | Its controller's opponent's hand size limit is `n` (Enervating Mist); with Infinite Cards, the last to resolve decides |
| `race_becomes(declared())` | DNA Surgery |
| `attribute_becomes(declared())` | On a monster itself: its own declared Attribute (Homunculus the Alchemic Being). An Equip Spell: the equipped monster is the Attribute declared as it resolved (Scroll of Bewitchment: `resolve: [ equip_spell(0, 0), declare(attribute) ]`) |
| `cannot_be_targeted(filter)` | No card effect can target a card on the field it holds for; `select`, costs and effects that don't target still can, and a target already chosen stays (Lord of D.: `monster & face_up & race == DRAGON`, rule `lord-of-d`) |
| `cannot_be_destroyed_by_battle(condition)`, `no_damage_from_battle(condition)` | While it holds, this monster isn't destroyed by battle, and its controller takes no battle damage from its battles (Rocket Warrior: `battle_phase($user)`). On a Spell or Trap, the monster it names: `cannot_be_destroyed_by_battle(equipped)` (Heart of Clear Water; a `link`ed one too: Ninjitsu Art of Decoy) |
| `no_damage_from_attacks(condition)` | While it holds, this card's controller takes no battle damage from the opponent's attacking monsters; the monsters still do (Tornado Wall) |
| `destroy_unless(condition)` | Destroyed whenever rules are checked and it doesn't hold (Tornado Wall without "Umi") |
| `no_tributes()` | Neither player can Tribute: Tribute Summons and Sets, costs, Ritual Summons (Mask of Restrict, rule `mask-of-restrict`) |
| `no_summons_except(token)` | Its controller summons only that card; Sets are not Summons (Jam Breeding Machine) |
| `no_hand_limit()` | No hand size limit for either player (Infinite Cards) |
| `gain_damage(n)` | Each time its controller gains LP, the opponent takes `n`, at once and with no chain (Fire Princess, rule `gains-burn-at-once`) |
| `megamorph(equipped)`, `grave_damage(n)`, `halve_attackers()`, `hand_cost(n)`, `unique_names()`, `parasite()`, `toon(toon_world)`, `battle_substitute(equipped_monster)`, `reflect_battle_damage(this)` | One card each: Megamorph, Skull Invitation, Mirror Wall, Chain Energy, Kotodama, Kiseitai, the Toons, Relinquished |
| `win(condition)` | With `from: hand;`: that player wins when it holds (Exodia). On a face-up Spell/Trap, its controller wins when it holds (Destiny Board) |
| `no_special_summons()` | Neither player can Special Summon (Jowgen the Spiritualist) |
| `no_summons()` | Neither player can Normal, Flip or Special Summon; Sets still can (The Last Warrior from Another Planet) |
| `no_direct_attack(this)` | It can't attack directly (Zombyra the Dark) |
| `one_attacker()` | Each Battle Phase, only 1 monster may attack (The Dark Door) |
| `no_grave_banish(players)` | They can't banish cards from either GY (Kycoo the Ghost Destroyer: `no_grave_banish($opp)`) |
| `summon_without_tributes_alone()` | It can be Normal Summoned (not Set) without Tributing while it is the only card in its owner's hand (Swift Gaia the Fierce Knight) |
| `summon_without_tributes()` | It can be Normal Summoned (not Set) without Tributing; `summoned_without_tributes` tells it was (Mist Archfiend) |
| `no_extra_deck_summons()` | Its controller can't Special Summon from the Extra Deck, Fusion Summons included (The Seal of Orichalcos) |
| `calls_one_coin_monster_effects()` | When a monster effect that tosses 1 coin is activated, this face-up card's first `from: later;` effect is activated in chain to it, once per chain per copy, in the Damage Step too, before the opponent can answer (Lucky Chance, rule `lucky-chance`) |
| `judges_opponent_effects()` | Before each effect of the opponent's activated while this card was face-up resolves, if it is still face-up, its `from: later;` effect resolves first, with no chain, once per turn per player (Ms. Judge, rule `ms-judge`) |
| `after_coin_effects()` | Right after an activated effect that tossed coins, activated while this card was face-up, resolves, if it is still face-up, its `from: later;` effect resolves, with no chain, once per turn per copy; `coin_heads()` is how many Heads (Proton Blast, rule `proton-blast`) |
| `borrows_graveyard_trap()` | On a Trap's only effect, with an empty `resolve:`: its activation targets a Normal Trap in its player's GY, then that Trap's targets; it resolves that Trap's effect (a GY Trap whose resolution reads its cost can't be chosen), then banishes it, if it is still in the GY (Trap of Darkness, rule `trap-of-darkness`) |
| `sets_destroyed_trap_monsters()` | While this card is a Trap Monster, when an opponent's card (an effect's `destroy`, or battle) would destroy its controller's other face-up Trap Monsters (still Traps, theirs) and send them to the GY, they are asked whether those are Set in their Spell & Trap Zone instead, all of them, given the free zones (Tiki Soul, rule `tiki-soul`) |
| `gemini()` | A Gemini monster: a Normal Monster (`normal`, not `effect`) face-up on the field or in the GY, its other effects off, until `gemini_summon(this)` (Gigaplant, rule `gemini-monsters`) |
| `indestructible_once_per_turn()` | The first card effect each turn that would destroy it doesn't (The Seal of Orichalcos) |
| `leave_together(filter)` | This card and its controller's face-up cards it holds for are one group: once any leaves the field, the rest are sent to the GY (Destiny Board and the Spirit Messages) |
| `graveyard_locked(this_card)`, `graveyard_unaffected(this_card)` | Necrovalley: nothing is banished from a GY, and an effect that would move a card in one is negated; its controller's GY is unaffected (Gravekeeper's Chief). Rule `necrovalley` |
| `destroyed_when_targeted(filter)` | Destroyed once an effect that targeted it has resolved (Spirit Reaper) |
| `destroyed_instead(this_card)`, `destroyed_instead_in_battle(this_card)` | This Union Monster is destroyed instead of the monster it equips by its own effect: by anything, or by battle only |
| `battle_damage_as_effect(filter)` | Its battle damage is effect damage (Gravekeeper's Vassal) |
| `control_only_one(this_card)` | Its controller can control only 1 face-up card of its name (Gravekeeper's Chief) |
| `opponent_monster_limit(this_card)` | Kaiser Colosseum |
| `one_type_each(this_card)` | Rivalry of Warlords |
| `double_battle_damage(filter)` | The battle damage the other player takes from a battle with a monster it holds for is doubled (Stone Statue of the Aztecs: `this_card & being_attacked`) |
| `no_battle_damage_to_controller(filter)` | The controller of a monster it holds for, on either side, takes no battle damage from its battles (The Sanctuary in the Sky) |
| `opponent_cannot_activate(filter)` | The opponent can't activate Spell and Trap Cards it holds for (Invader of Darkness: `quick_play`) |
| `spell_activation_damage(n)` | A Spell Card's player takes `n` once it has resolved, no chain (Curse of Darkness, rule `curse-of-darkness`) |
| `all_attributes_become(declared())` | Every face-up monster is the declared Attribute (DNA Transplant) |
| `kept_in_attack_position(filter)` | Those monsters are put in Attack Position and stay so (Insect Princess) |
| `banished_when_it_leaves(this_card)` | Leaving the field face-up it is banished, its effects negated or not (Dark Magician of Chaos) |
| `negate_opponents_targeting(filter)` | The opponent's Spell and Trap effects that target it are negated, the cards not destroyed (Gora Turtle of Illusion) |
| `can_attack_directly(filter)` | Monsters it holds for can attack directly (Opti-Camouflage Armor: `equipped`) |
| `second_attack(filter)` | A monster it holds for can attack twice each Battle Phase (Mermaid Knight: `this_card & on_field(name == umi)`) |
| `spares_controllers_traps(filter)` | The `negate` and `cannot_activate` of a monster it holds for leave its controller's Traps alone (Amplifier: `equipped`) |
| `never_negated(this_card)` | Nothing negates its effects on the field (Amplifier) |
| `pins_battled_monsters(this_card)` | A monster that battled it while it was in Attack Position can't attack or be turned by its player while it stays so (The Unhappy Girl) |
| `two_normal_summons_each(this_card)` | Narrow Pass |
| `survives_equal_atk(filter)` | Not destroyed by battle with a monster of equal ATK (Kishido Spirit) |
| `cannot_be_destroyed_by_battle_with(filter)` | This monster isn't destroyed by battle with a monster the filter holds for (Five-Headed Dragon) |
| `opponent_cannot_target_one(filter)` | The opponent can't use an effect that targets just 1 monster on a monster it holds for (Metalsilver Armor) |
| `stays_on_field(this_card)` | A Normal Spell/Trap that stays on the field once it resolved (Different Dimension Capsule) |
| `damage_calculation_boost(equipped, atk, def, against = filter)` | For the damage calculation against a monster the filter holds for (Buster Rancher) |
| `spell_counters(max)`, `spell_counters(max, per_spell = false)` | It can hold Spell Counters, up to `max` (no max: `spell_counters(per_spell = false)`); with `per_spell` left in, it takes 1 as each Spell resolves (Royal Magical Library). Rule `spell-counters` |
| `negate_effects(filter)` | Face-up monsters it holds for have their effects negated on the field, but can still activate them (Skill Drain; rule `skill-drain`) |
| `atk_becomes(this, n)` | Its ATK becomes `n`, before boosts (Maju Garzett: `atk_becomes(this, this.tributes_atk)`) |
| `attacks(equipped, n)` | The monster it equips can attack `n` times each Battle Phase (Twin Swords of Flashing Light - Tryce) |
| `unaffected_by_other_spells(filter)` | Monsters it holds for are unaffected by Spell effects but this card's (Non-Spellcasting Area: `face_up & monster & !effect`) |
| `battle_damage_becomes(equipped, n)` | Battle damage the monster it equips inflicts to the opponent becomes `n` (Rod of the Mind's Eye) |
| `battle_damage_to_opponent(filter)` | Battle damage its controller would take from battles involving it goes to the opponent instead (Metal Fiend Token; rule `battle-damage-redirect`) |
| `battlers_original_atk_200(this_card)` | During the opponent's turn, an opponent's monster battling it has original ATK 200 in the Damage Step (Cat's Ear Tribe; rule `cats-ear-tribe`) |
| `destroy_weaker_attackers(filter)` | A Defense Position monster it holds for whose DEF is higher than its attacker's ATK destroys the attacker at the end of the Damage Step (Continuous Destruction Punch) |
| `gains_battler_original_atk(this_card)` | In damage calculation only, it gains the original ATK of the opponent's monster it battles (Mirage Knight) |
| `cannot_be_destroyed_by_spell_traps(filter)`, `cannot_be_destroyed_by_untargeted_spell_traps(filter)` | Not destroyed by Spell/Trap effects (that don't target it) (Exodia Necross; Different Dimension Dragon) |
| `negate_monster_effects_targeting_only(filter)` | A monster effect that targets only this card is negated (Chaos Command Magician; rule `negate-targeting-only`) |
| `control_cannot_switch(filter)` | Control of it can't change (Blindly Loyal Goblin) |
| `control_returns_to_owners(filter)` | Monsters it holds for are controlled by their owners (Remove Brainwashing) |
| `to_attack_position(filter)` | Face-up monsters it holds for are put in Attack Position (Final Attack Orders) |
| `must_attack(filter)` | They must attack if they can: their controller must enter the Battle Phase, and can't leave it before (Berserk Gorilla) |
| `no_battle_phases(filter)` | Neither player conducts a Battle Phase while the filter fits this card (D.D. Borderline) |
| `five_cards_each(this_card)` | Each player has 5 cards on the field at most (Spatial Collapse) |
| `no_discard_costs(this_card)` | Neither player can discard as a cost (Goblin of Greed) |
| `counts_spells(this_card)` | A Spell Counter on it as each Spell Card resolves, with `spell_counted(this)` triggered (Tower of Babel, Legendary Flame Lord; with `spell_counters(per_spell = false)` so it holds them, rule `spell-counters`) |
| `counters_go_after_attack(this_card)` | Its counters go once it attacked, after damage calculation (Satellite Cannon) |
| `negated_on_a_roll_of_3(filter)`, `_2_5`, `_1_3_6` | An opponent's effect that targets one of them rolls a die as it resolves: on those numbers it is negated and its card destroyed (the "Archfiend" monsters) |
| `cannot_be_destroyed_by_opponents_effects(filter)` | Pandemonium Watchbear, for "Pandemonium" |
| `unaffected_by_opponents_spells(filter)` | Metallizing Parasite - Lunatite |
| `tributed_atk_doubled(this_card)` | It gains twice the original ATK of the monster Tributed for its Tribute Summon (Great Maju Garzett) |
| `wins_the_match(this_card)` | The Duel won by its direct attack wins the Match (Victory Dragon) |
| `no_damage_from_battles_with(filter)` | Its controller takes no battle damage from a battle involving a monster the filter holds for, on either side; the other player takes theirs (Emissary of the Oasis: `face_up & monster & !effect & !ritual & !fusion & level <= 3`) |
| `bottom_battle_destroyed(filter)` | A monster destroyed by battle with a monster of this card's the filter holds for (`this_card`) goes to the bottom of its owner's Deck instead of the GY, face-down (Amazoness Trainee, rule `amazoness-trainee`); a banish by battle, Banisher of the Light and a `shuffle_battle_destroyed` rule on the same monster win |
| `optional_spirit_return(equipped)` | The Spirit this card equips is asked, as the End Phase effect that returns it resolves, whether to return it (Mirror of Yata, rule `mirror-of-yata`) |
| `equip_destroyed_instead(equipped)` | Destruction by battle of the equipped monster destroys this Equip Card instead (Mirror of Yata) |
| `treated_as_toon(equipped)` | The monster is a Toon monster for `toon` tests and Toon rules (Comic Hand) |
| `extra_tribute_summon(filter)` | Its controller can Tribute Summon 1 monster from the hand the filter holds for, face-up Attack only, in addition to their Normal Summon/Set; once a turn however many give it (Legion the Fiend Jester: `race == SPELLCASTER`; rule `extra-tribute-summon`) |
| `name_becomes(umi)` | While face-up on the field, this card's name is that card's, for every `name ==` test (Forgotten Temple of the Deep); a name listed with `lists: { umi: mention }` |
| `shuffle_battle_destroyed(filter)` | A monster destroyed by battle that the filter holds for is shuffled into its owner's Deck instead of going to the GY (Grave Protector: `!this_card`); a banish by battle or Banisher of the Light wins |
| `negate_graveyard_effects(this_card)` | Effects that target a card in a GY are negated as they resolve, and effects that activate in a GY don't start (The End of Anubis) |

---

## 9. Shared steps: procs and templates

In `core/scripts/procs.ygo`. They expand before compiling, so the card
compiles as if written out.

- `proc name(a, b) [ steps ];` - steps several cards share. A step
  `equip_only(race == WARRIOR, 300, 300)` becomes the proc's steps. Its
  slots are the card's. It can't take a built-in function's name.
  - `equip_only(filter, atk, def)`: "Equip only to <filter>." Equip Spells.
  - `equip_spell(atk, def)`: an Equip Spell for any face-up monster.
  - `tribute_equipped(base, equip, turns)`: a `summon`'s cost, Tributing
    `base` that has had `equip` on it for that many of your turns
    (`tribute_equipped(petit_moth, cocoon_of_evolution, 2)`: Larvae Moth;
    0: Metalzoa).
  - `summon_copies(name, question, position)`: "then you can Special
    Summon any number of <name> from your Deck" (Giant Germ).
- `template name(a) effect { ... }` (or `summon { ... }`) - a whole
  effect. The card writes `effect floater(EARTH) { label: "..."; prompt:
  "..."; }`; every field it writes replaces the template's. A template
  has no `label:`.
  - `floater(attribute)`: "destroyed by battle ... Special Summon 1
    <attribute> monster with 1500 or less ATK from your Deck".
  - `legendary_guardian`: the damage-calculation ATK-to-0 effect.
  - `toon_summon` (a `summon`) and `toon` (the Toon rules).
  - `union(host)`, with `union_return` or `union_return_attack` (the older
    Union Monsters', "in Attack Position"): a Union Monster's two halves.
    For "1 monster can only be equipped with 1 Union Monster at a time",
    the host is `union_free & ...` (rule `union-monsters`).
  - `union_gains(atk, def)`, `union_gains_in_battle(atk, def)`: what it
    gives, only as a Union, and that it is destroyed instead of its
    monster, by anything (Y-Dragon Head) or by battle only (Kiryu).
  - `direct_hit_discard`: "inflicts battle damage by a direct attack:
    Discard 1 random card from their hand" (Spirit Reaper).
  - `destroy_attacked_face_down`: "attacks a face-down Defense Position
    monster: Destroy it" at the start of the Damage Step (Sasuke Samurai).
  - `banish_summon(filter, n)` (a `summon`): "Must first be Special
    Summoned (from your hand) by banishing n <filter> monsters from your
    GY" (`banish_summon(attribute == WATER, 1)`: Aqua Spirit).
  - `pay_to_keep(n, question)`: "During each of your Standby Phases, pay n
    LP or destroy this card" (Mirror Wall).
  - `destroy_type(type)`: "Destroy all <type> monsters on the field"
    (Warrior Elimination).
  - `attribute_shift(up, down)`: "All <up> monsters gain 500 ATK, also all
    <down> monsters lose 400 ATK" (Hoshiningen).
  - `flip_take_control(type, end)`: "FLIP: Target 1 <type> monster your
    opponent controls; take control of that target until ..." (Shadow
    Tamer).
  - `weaken_destroyer`: "destroyed by battle: The monster that destroyed it
    loses 500 ATK and DEF" (Slate Warrior).
  - `defense_after_attack`: to Defense Position at the end of the Battle
    Phase it attacked in, and kept there (Goblin Attack Force).
  - `field_searcher(filter)`: "sent from the field to the GY: Add 1 monster
    ..." with Sangan's limits (`field_searcher(atk <= 1500)`).
  - `absorb_monster`: once per turn, equip an opponent's monster to this
    card (Relinquished).

`turn_face_down` is "Once per turn: You can change this card to face-down
Defense Position" (rule `turn-itself-face-down`; Wandering Mummy gives it
its own `resolve:`), `newer_toon` the Toons of Structure Deck: Pegasus
(rule `newer-toons`).

For the sets of early 2003: `summon chaos_summon { label: "..."; }` (banish 1
LIGHT and 1 DARK monster from the GY) and `effect archfiend_upkeep(500) {
label: "..."; }` (the "Archfiend" monsters' LP each Standby Phase, with what
"Pandemonium" and "Battle-Scarred" change about it).

---

## 9b. Relics, sigils and curses

Rogue Mode has relics, Spirit Mode has sigils ([Spirit Mode](#spirit-mode), below). They
are one thing to the language but for the block's first word: `relic dark_orb { ... }`,
`sigil pot_luck { }`. In this section and in the engine's names, "sigil" means either.

A Rogue Mode relic or curse is scripted like a card, in
`core/scripts/rogue/<kind>/<group>.ygo`. Read section 14 of
CARD_INTERPRETATIONS.md first: it is **not a card**. The steps from picking one
to finishing it are in [IMPLEMENTING_RELICS.md](IMPLEMENTING_RELICS.md).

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
follow IMPLEMENTING_CARDS.md, Addendum A: add it to the language, or
leave the card unimplemented and say why. Never approximate (rule
`no-shortcuts`).

- Several called coins.
- An Equip Spell being destroyed when its monster stops matching it.
- `target(...)` prompt text of its own (the UI says "Choose a target").
- `during(...)` knows the Draw Phase, Standby Phase, End Phase, end of the
  Battle Phase and damage calculation only.
- `limit:` has no hard once-per-turn shared by different effects.
- `ritual_summon` takes Levels equal or more, or exactly the Level, with
  Tributes from the hand or field and the monster from the hand. No other
  Tribute places, or summons from the GY.
- `fusion_summon()` banishes materials only with `banish = true`: no Fusion
  Spells using the GY or Deck.
- `lock_position` takes one Type.
- `$event.destroys` sees `destroy`s only.
- `target(..., by = $opp)` (the opponent picks the target, Soul Demolition)
  works only as an effect's last target.
- `lp_amount` only in `pay_lp` in a `cost:`.
