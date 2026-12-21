# Implementing cards: a step-by-step guide

How to make a card's effect work in the game. Every effect is
**YGOScript**: `.ygo` source, compiled to bytecode and run by the
engine's VM. The language reference is `docs/cards/YGOSCRIPT.md`. This
guide is the workflow, written so an AI agent can follow it end to end.
The worked examples are OCG Vol.1–Vol.6 and Starter Box
(`core/scripts/**`).

---

## 0. Ground rules

- **Real cards only.** Never invent cards, misprints or randomised cards.
  Custom sigil Tokens are the only exception.
- **Labels are PSCT** (Problem-Solving Card Text), as printed, with "LP"
  and never "Life Points". Cards never reprinted with PSCT keep their
  database text (Vol.4's Electric Lizard, Steel Scorpion).
- **Every Equip Card and link asks who it goes on.** An `equip(...)` or
  `link(...)` whose monster is a `target` needs `select = true`, so the
  player picks it even when there is only one (Magical Labyrinth on the
  only "Labyrinth Wall"). `ygoc` refuses the script without it.
- **Block what can't finish.** A Special Summon or taking control, even
  inside another step (`equip(special_summon(...))`), can't be activated
  without a free Monster Zone, unless its cost surely empties one
  (Magical Labyrinth Tributes its monster). Write a `condition:` for
  anything else the effect needs to find (`count(...) > 0`).
- **Card stats come from `cards.db`.** A script holds only the effect.
  ATK, Type, Level and text are never copied into it.
- **Follow the decisions log.** The language's design calls (D1, D2, …)
  are in `.claude/ideas/ygoscript/DECISIONS.md` (gitignored, in the main
  checkout). Read it before inventing syntax. Every new call you make gets
  appended there as the next `D<n>`, marked "Claude's call, for review".
- **Work in a worktree** (see `CLAUDE.md`). If the worktree has a
  `.keeptree` file, commit there and do not merge into `main`.
- **Run the test suite once, at the end.** Don't run it mid-task.
  `cargo test --workspace --no-fail-fast`.
- **Never run `cargo fmt`.** The repo isn't rustfmt-formatted.

### Yugipedia constraints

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
| Rulings you're unsure of | Ask the user, or say in your summary that you guessed |

ygopro is a reference for behaviour, not text, and not always the ruling:
its FLIP monsters activate with no target (Magician of Faith with no Spell
in the GY); ours don't, as the official ruling says.

A card number missing from `set_cards` (Vol.4 has no `VOL4-030`) is a gap
in the data import. Report it; don't make the card up.

**A set `cards.db` doesn't have** (`ygoc --check <CODE>` finds no cards):
add it to `tools/cards/ocg_sets.json` (`code`, its Yugipedia name, the
Japanese release date, in date order) and run
`python tools/cards/import_ocg.py --code <CODE>`. It reads the set's
"Set Card Lists:<name> (OCG-JP)" page through the API and adds the `sets`
row and its `set_cards` (numbered `<CODE>-001` on), linking cards
already in `cards.db`. Premium Pack and Premium Pack 2 (`PP1`, `PP2`) were
added this way; mind codes already taken (the TCG's `PP01`).

---

## 1. List the set's cards

Start with `ygoc --check`: it lists a set's cards and says, for each,
whether it needs a script, has one already (and where), or needs none:

```sh
cargo run -p duel_core --example ygoc -- --check VOL6
```

```
VOL6-008  Sangan                             !! needs a script
VOL6-048  Polymerization                     ok scripted at series1/starter_box/starter_box.ygo:8 (don't script it again)
VOL6-001  Baby Dragon                        -- nothing to script
...
ygoc: 52 card(s): 21 need a script, 1 scripted already, 30 need nothing
```

It takes a set code, a file of card names (one per line, `#` comments),
or names and ids joined with commas: `--check "Sangan, Polymerization,
24094653"`. A name no card has is marked `??`, and a card listed twice
`(listed twice)`. Run it again after compiling (section 4): it should say
`0 need a script`.

**Reprints.** A set often reprints cards scripted for an earlier one
(Vol.6's Polymerization is Starter Box's). A card has one script whatever
sets reprint it: leave a reprint out of the new file. Scripting a card
twice is a compile error that names both places, so a reprint you miss is
caught at section 4, not in a duel.

For the full rows (text, stats), query the database:

```sh
python -c "
import sqlite3; c = sqlite3.connect('assets/data/cards/cards.db')
for r in c.execute('''select s.number, c.id, c.name, c.kind, c.subtypes, c.race,
        c.level, c.atk, c.def, c.unimplemented, c.text
    from set_cards s join cards c on c.id = s.card_id
    where s.set_code = 'VOL4' order by s.number'''):
    print(r)"
```

- `unimplemented = 1` marks a card that needs a script and has none:
  anything but a Normal Monster or a Token. A Fusion Monster needs one for
  its materials.
- Normal Monsters need nothing.
- The `effects` column holds old JSON. It isn't read any more, but it can
  hint at what an effect does.

Sort the cards that need scripts into three groups:

1. **Expressible now.** Every function and field they need is in
   `YGOSCRIPT.md` ("Functions so far").
2. **Need something new.** A function, event, field or engine rule. See
   the addendum (section A).
3. **Fusion Monsters.** They only need `materials:`.

## 2. Get each card's text

Fetch the PSCT text for every effect card (see the Yugipedia constraints
above). Note where the punctuation falls:

- **`:`** ends the activation condition. What comes before it goes in
  `condition:`.
- **`;`** ends the cost. Before it goes in `cost:`, after it in
  `resolve:`.
- **"Target"** means a `target(...)`. Targets are picked as the effect
  activates and checked again when it resolves.
- **"You can"** means `optional: true;`, which needs a `prompt:`. This
  only applies to trigger effects. Ignition effects are chosen from a
  menu.
- **"FLIP:"** means `when(flipped(this))`.
- **No `:` in old text** (it reads like a continuous effect): decide
  whether it starts a chain, and log the decision.

## 3. Write the script

One file per set, in a folder per series:
`core/scripts/<series>/<set>/<set>.ygo`, for example
`core/scripts/series1/vol4/vol4.ygo` (Series 1: Vol.1 to Vol.7, Starter
Box and the Premium Packs) or `core/scripts/series2/magic_ruler/magic_ruler.ygo`
(Series 2: Magic Ruler, Pharaoh's Servant, Curse of Anubis and Thousand
Eyes Bible, scripted together in waves; `docs/cards/SERIES2_PORT.md`
tracks which cards are in and what the rest need). Start with a header comment saying how many
cards have effects, then group the cards by kind. Card names are
snake_case versions of the database name (`harpie_lady_sisters`,
`man_eater_bug`). The compiler looks each name up in `cards.db`, and an
unknown or ambiguous name is a compile error.

### Patterns to copy

```
// A Normal Spell (no condition: the card's activation)
card pot_of_greed {
    effect {
        label: "Draw 2 cards.";
        resolve: [ draw($user, 2) ];
    }
}

// An Equip Spell: the pick always shows (select = true)
card dark_energy {
    effect {
        label: "Equip only to a Fiend monster. It gains 300 ATK/DEF.";
        resolve: [
            target(face_up & race == FIEND, 1, $user.monster_zone | $opp.monster_zone, 1, select = true),
            equip($target.1, 300, 300)
        ];
    }
}

// A FLIP effect
card magician_of_faith {
    effect {
        label: "FLIP: Target 1 Spell in your GY; add that target to your hand.";
        condition: [ when(flipped(this)) ];
        resolve: [
            target(spell, 1, $user.graveyard, 1, select = true),
            add_to_hand($target.1)
        ];
    }
}

// A Trap that answers a summon, with a condition on the summoned card
card trap_hole {
    effect {
        label: "When your opponent Normal or Flip Summons 1 monster with 1000 or more ATK: Target that monster; destroy that target.";
        condition: [ when(summoned($opp, NORMAL | FLIP)), $event.card.atk >= 1000 ];
        resolve: [ target($event.card, 1), destroy($target.1) ];
    }
}

// A card that stays on the field with a lasting effect
card swords_of_revealing_light {
    effect {
        label: "...";
        lasts: end_phases(3, $opp);
        resolve: [ flip(all(face_down, $opp.monster_zone)) ];
        continuous: [ cannot_attack($opp) ];
    }
}

// Sent from the field to the GY, once per turn, with a name lock (Vol.6)
card sangan {
    effect {
        label: "If this card is sent from the field to the GY: ...";
        condition: [ when(sent_to_graveyard(this, from = field)) ];
        limit: once_per_turn_by_name;
        resolve: [
            select(monster & atk <= 1500, 1, $user.deck, 1),
            add_to_hand($out.1),
            cannot_activate($user, $out.1)
        ];
    }
}

// An aura by Attribute, and ATK that counts (Vol.6)
card hoshiningen {
    effect {
        label: "All LIGHT monsters on the field gain 500 ATK, also all DARK monsters on the field lose 400 ATK.";
        continuous: [ boost(attribute == LIGHT, 500, 0), boost(attribute == DARK, -400, 0) ];
    }
}
card shadow_ghoul {
    effect {
        label: "This card gains 100 ATK for each monster in your Graveyard.";
        continuous: [ boost(this, 100, 0, per = count(monster, $user.graveyard)) ];
    }
}

// A Counter Trap: a summon, or an activation (Vol.6)
card solemn_judgment {
    effect {
        label: "...";
        condition: [ when(would_be_summoned($user | $opp)) ];
        cost: [ pay_lp($user, half) ];
        resolve: [ negate_summon($event.card, 1), destroy($out.1) ];
    }
    effect {
        label: "...";
        condition: [ when(card_activated($user | $opp)) ];
        cost: [ pay_lp($user, half) ];
        resolve: [ negate_activation($event.card, 1), destroy($out.1) ];
    }
}

// "Once per turn:" (each copy), a called coin toss and a branch; damage
// from the destroyed monsters' ATK (Premium Pack)
card time_wizard {
    effect {
        label: "...";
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

// Win from the hand (Premium Pack)
card exodia_the_forbidden_one {
    effect {
        label: "...";
        continuous: [ win(count(name == right_leg_of_the_forbidden_one, $user.hand) > 0 & ...) ];
    }
}

// A Ritual Spell and its Ritual Monster (Premium Pack 2)
card black_luster_ritual {
    lists: { black_luster_soldier: special_summon };
    effect { label: "..."; resolve: [ ritual_summon(black_luster_soldier) ]; }
}
card black_luster_soldier { summon_condition: special_only(by = black_luster_ritual); }

// A cost's pick kept for the resolution (Vol.7)
card catapult_turtle {
    effect {
        label: "...";
        limit: once_per_turn;
        cost: [ tribute(select(monster, 1, $user.monster_zone, select = true), 1) ];
        resolve: [ damage($opp, sum(atk, $out.1) / 2) ];
    }
}

// A monster's Quick Effect from the hand (Vol.7)
card kuriboh {
    effect {
        label: "...";
        from: hand;
        speed: quick;
        condition: [ during(phase($opp, damage_calculation)), takes_battle_damage($user) ];
        cost: [ discard(this) ];
        resolve: [ no_battle_damage($user) ];
    }
}

// A Trap answering an attack (Vol.7)
card mirror_force {
    effect {
        label: "...";
        condition: [ when(attack_declared($opp)) ];
        resolve: [ destroy(all(attack_position, $opp.monster_zone)) ];
    }
}

// A Continuous Trap: its activation, then its effect while face-up (Vol.7)
card robbin_goblin {
    effect { label: "Activate this card."; resolve: []; }
    effect {
        label: "...";
        condition: [ when(battle_damage($user.monster_zone, $opp)) ];
        resolve: [ discard(random(card, 1, $opp.hand)) ];
    }
}

// A Set Trap answering what just happened; the condition picks the card
// (Series 2, wave 3)
card michizure {
    effect {
        label: "...";
        condition: [ when(sent_to_graveyard($user, from = field)), count(monster, $event.card) > 0 ];
        resolve: [ target(monster, 1, $user.monster_zone | $opp.monster_zone, 1, select = true), destroy($target.1) ];
    }
}

// An Equip Spell's lasting effects on its monster (Vol.7)
card germ_infection {
    effect {
        label: "...";
        resolve: [
            target(face_up & !(race == MACHINE), 1, $user.monster_zone | $opp.monster_zone, 1, select = true),
            equip($target.1, 0, 0)
        ];
        continuous: [ boost(equipped, -300, 0, per = standby_phases_equipped()) ];
    }
}

// Leaving the field for the GY: an optional cost to come back (Series 2)
card malevolent_nuzzler {
    effect { label: "..."; resolve: [ target(face_up, 1, $user.monster_zone | $opp.monster_zone, 1, select = true), equip($target.1, 700, 0) ]; }
    effect {
        label: "...";
        condition: [ when(sent_to_graveyard(this, from = field)) ];
        optional: true;
        prompt: "Pay 500 LP to place Malevolent Nuzzler on top of your Deck?";
        cost: [ pay_lp($user, 500) ];
        resolve: [ to_deck_top(this) ];
    }
}

// A recruiter: destroyed by battle, one from the Deck (Series 2)
card giant_rat {
    effect {
        label: "...";
        condition: [ when(destroyed_by_battle(this)), count(monster & attribute == EARTH & atk <= 1500, $user.deck) > 0 ];
        optional: true;
        prompt: "...";
        resolve: [ special_summon(select(monster & attribute == EARTH & atk <= 1500, 1, $user.deck, select = true), position = attack) ];
    }
}

// "You can" in the middle of a resolution: ask (Series 2)
card giant_germ {
    effect {
        label: "...";
        condition: [ when(destroyed_by_battle(this)) ];
        resolve: [
            damage($opp, 500),
            if(count(name == giant_germ, $user.deck) > 0 & count(card, $user.monster_zone) < 5, [
                if(ask("Special Summon \"Giant Germ\" from your Deck?"), [
                    special_summon(select(name == giant_germ, 2, $user.deck, up_to = true, select = true), position = attack)
                ])
            ])
        ];
    }
}

// Pay or lose it, each Standby Phase (Series 2)
card messenger_of_peace {
    effect { label: "..."; continuous: [ cannot_attack(atk >= 1500) ]; }
    effect {
        label: "...";
        condition: [ during(phase($user, standby_phase)) ];
        resolve: [
            if(lp($user) >= 100, [
                if(ask("Pay 100 LP to keep \"Messenger of Peace\"?"), [ pay_lp($user, 100) ], [ destroy(this) ])
            ], [ destroy(this) ])
        ];
    }
}

// Its own Special Summon, while a condition holds (Series 2)
card the_fiend_megacyber {
    summon {
        label: "...";
        condition: [ count(monster, $opp.monster_zone) >= count(monster, $user.monster_zone) + 2 ];
        cost: [];
    }
}

// A Continuous Trap tied to a monster: it goes when the card goes, and
// the card goes when it is destroyed (Series 2)
card call_of_the_haunted {
    effect {
        label: "...";
        resolve: [
            target(monster & summonable, 1, $user.graveyard, 1, select = true),
            link(special_summon($target.1, position = attack), destroy_when = leaves)
        ];
    }
}

// An Equip Spell that takes the monster while it is on it (Series 2)
card snatch_steal {
    effect {
        label: "...";
        resolve: [
            target(face_up, 1, $opp.monster_zone, 1, select = true),
            equip($target.1, 0, 0, control = true)
        ];
    }
}

// A face-up Spell/Trap's own effect, beside its activation (Series 2)
card type_zero_magic_crusher {
    effect { label: "Activate this card."; resolve: []; }
    effect {
        label: "...";
        from: field;
        condition: [ count(spell, $user.hand) > 0 ];
        cost: [ discard(select(spell, 1, $user.hand)) ];
        resolve: [ damage($opp, 500) ];
    }
}

// "Destroy, and if you do, banish it", then every copy of its name: read
// the destroyed card through $out (Series 2)
card nobleman_of_crossout {
    effect {
        label: "...";
        resolve: [
            target(face_down & monster, 1, $user.monster_zone | $opp.monster_zone, 1, select = true),
            destroy($target.1, 1, banish = true),
            count(flip, $out.1) > 0,
            banish(all(name == $out.1.name, $user.deck | $opp.deck))
        ];
    }
}

// A summon condition, and a Fusion Monster
card harpie_lady_sisters { summon_condition: special_only(by = elegant_egotist); }
card flame_swordsman { materials: [flame_manipulator, masaki_the_legendary_swordsman]; }
```

### Checklist for each card

- [ ] The label is the exact text, with `\"` around quoted card names.
- [ ] Zones belong to a player: `$user.graveyard`, and both sides as
  `$user.monster_zone | $opp.monster_zone`. There is no `$both`.
- [ ] Filters use `&` for and, `|` for or, `!` for not.
- [ ] Use `select = true` when the player should see the pick even with
  only one choice (De-Spell, picks from a GY). Every Equip Card and link
  must: `ygoc` refuses one without it.
- [ ] Use `up_to = true` only on the effect's last `target`.
- [ ] Card names are compared with `name == harpie_lady`.
- [ ] A Spell or Trap never targets itself. A monster can.
- [ ] Compared with its ygopro script: what it re-checks as it resolves
  (`destroy(all(face_up & atk >= 1000, $target.1))`) and whether a gone
  target stops all of it (a condition step, `count(...) == 3`).
- [ ] `lists:` names the cards the effect mentions and what it does with
  them.
- [ ] It isn't a reprint: `ygoc --check` doesn't say "scripted at".

## 4. Compile

```sh
cargo run -p duel_core --example ygoc -- core/scripts -o assets/data/cards
cargo run -p duel_core --example ygoc -- --disasm <card_name>   # inspect
```

This rewrites `assets/data/cards/cards.dat` and `cards.idx`, and updates
`cards.db`'s `unimplemented` column. Commit all three; a test fails if
`cards.dat` doesn't match the sources. Check the set is now clean:

```sh
python -c "import sqlite3; c=sqlite3.connect('assets/data/cards/cards.db');
print(list(c.execute(\"select c.name from set_cards s join cards c on c.id=s.card_id where s.set_code='VOL4' and c.unimplemented=1\")))"
```

It should print `[]` (or run `ygoc --check <SET>` again: `0 need a
script`). Compile errors give the file, line and column. A card scripted
in two places is one of them:

```
series1/vol6/vol6.ygo:3:6: `polymerization` is already scripted at series1/starter_box/starter_box.ygo:8: ...
```

Delete the new copy; if the old one is wrong, fix it where it is.

## 5. Test

Add `core/tests/it/ygoscript_<set>.rs` and a `mod` line for it in
`core/tests/it/main.rs`. Copy the helpers from `ygoscript_vol4.rs`:
`duel(hand)`, `place(...)`, `options(...)`, `activate(...)`,
`pass_windows`, `next_turn`, and `attacked(...)` for battle effects.
Write one test per card or mechanic that checks:

- the card loads (`db.get(id).effects.len()`, its trigger);
- it can't be activated when it shouldn't be (`options(...)` is empty);
- the exact target lists offered;
- the state after it resolves (zones, ATK, LP, hand);
- for battle or turn effects, the turn they take effect on.

## 6. Make seeds

Seeds open the game straight into a duel. The format is in
`docs/SEEDS.md`. Make two per set, in `seeds/` (Series 2, done in waves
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

## 7. Document and finish

1. Update `docs/cards/YGOSCRIPT.md`: the list of scripted sets, any new
   function under "Functions so far", and anything not done yet under
   "Not yet".
2. Append your calls to `DECISIONS.md` as a new "Milestone" section.
3. Run the test suite once. Fix what fails. If a test breaks only because
   newly implemented cards changed what it samples, fix the test and say
   so in your summary.
4. Commit with a message like `YGOScript: OCG Vol.N (new things...); its
   seeds and tests`. Don't add Claude attribution trailers.

---

# Addendum A: adding new effects or functionality

When a card needs something YGOScript doesn't have yet. Pick the
smallest addition that reads like the card's text (D8: name it after what
the card does). One instruction per action (D31).

## A1. Where each part lives

| Layer | File | What to add |
|---|---|---|
| Instruction set | `core/src/script/op.rs` | An opcode in `ops!` (operands: `Smart`, `Code`, `Int32`, `Str`, `Addr`), constants (`event::*`, `category::*`, `PROPS`, `TESTS`, flags) |
| AST | `core/src/script/ast.rs` | A field on `CardDef` or `EffectDef` (only for new *fields*) |
| Parser | `core/src/script/parser.rs` | The new field's parsing in `card()` or `effect()` |
| Compiler | `core/src/script/compile.rs` | The function in `Cx::call` (arity, types, emit op), named args at the top of `call`, `categories()` for the AI, `requirements()` (what must exist for it to be activatable, D18), events in `trigger()`, header ops in `compile_card` |
| Loader | `core/src/script/load.rs` | Header ops into `EffectScript` or `CardScript` (`read_card`), and into the engine's `EffectDecl` (`shells`) |
| Engine shell | `core/src/effects.rs` | `EffectDecl` fields, `Trigger` variants, `Continuous` kinds |
| VM | `core/src/engine/script.rs` | List the op among the actions in `vm_step`; handle it in `script_plan` (how many stack values it pops while planning, with no side effects); carry it out in `vm_action` |
| Rules | `core/src/engine/*.rs` | `legal.rs` (what can be done), `chain.rs` (activating, resolving), `battle.rs`, `turn.rs` (phases, End Phase counts), `stats.rs` (ATK/DEF), `marks.rs` (badges), `apply.rs` (todo queue) |
| Field state | `core/src/state.rs` | `FieldCard` fields. They're serialised in saves, so add `#[serde(default)]` |

### The VM contract

- **Values on the stack:** `Int`, `Set` (multi-valued properties like
  race), `Cards(Vec<CardRef>)`, `Zones`, `Players`.
- **An action pops its operands in reverse order** and pushes its result.
  It pushes `Cards` if the compiler's type says so. A `Ty::Unit` action
  pushes nothing.
- **`vm_action` returns `false` to wait for the player** (a pick, a
  position, a player choice). Set the matching `Duel` field
  (`picking`, `choosing_position`, `choosing_player`), push the
  operands back, and set `st.pc = i.at` so it runs again once answered.
  The answer arrives in `Ctx`.
- **Always re-check cards at resolution.** A `CardRef` is a place, not a
  card. Compare `card_at(r)` with the id you expect (see
  `ctx.trigger_card` in `chain.rs`).
- **Emit an `Event`** for everything visible. Reuse an existing variant
  when one fits (`AddedToHand`, `Placed`, `Equip`, `Destroyed`...).

### Bytecode compatibility

Changing an opcode's operands changes every card's bytes. That's fine:
`ygoc` recompiles everything. Recompile and commit `cards.dat`,
`cards.idx` and `cards.db` together.

## A2. How the duel flows

`Duel::apply(action)` → `apply_action` → `settle` → `advance`, which
pops `todo` until a player must decide. Things that happen while
resolving go to `spawned` and are pushed to the *front* of `todo`
(`flush_spawned`), so they come before what was already waiting.

```
Idle (turn player acts)
  │ Activate ─► activate(): a Spell from the hand goes to its zone
  │             (a monster's `from: hand` effect stays in the hand);
  │             a Link goes on the chain; the opponent gets a Chain window
  ▼
Window(responder) ── Pass ──► other player's window ── Pass ──► resolve_chain()
                                                                    │ last link first
                                                                    ▼
                                              script_resolve → script_run (VM)
                                              after_resolving: Normal Spell → GY,
                                              Equip / lasting card stays
Triggers: spawn_trigger() → Todo::Effect → `choosing` (prompt ChooseTargets)
          → start_pending() → a chain link (several triggers build one chain)
```

**Windows** open after summons (`SummonDone`), attack declarations,
damage calculation, phase changes, and each link. A window is only shown
to a player who has something to activate, unless they turned on full
chain.

**Battle**, in `battle.rs`:

1. `attack_on`: the Attack window, then `DamageStart`.
2. `start_damage_step`: a replay if the opponent's monsters changed;
   otherwise a face-down target is flipped face-up (`Event::Flip`), and
   the DamageCalc windows open.
3. `calculate_damage`: battle damage. Monsters destroyed by battle **stay
   on the field**. FLIP effects (of a target flipped by the attack) and
   `attacked` effects are spawned.
4. `Todo::DamageEnd`: the destroyed monsters go to the GY, **after**
   those effects have resolved. That gives the order flip → activate →
   resolve → GY. Never destroy by battle inside damage calculation:
   triggers would then start from the GY, and the UI would show the card
   vanish before its effect.

**Turns**, in `turn.rs`: `start_turn` resets per-turn flags. Entering the
End Phase runs `count_end_phase`, which handles `lasts:` cards and
`destroy_at` dooms. Count from the turn *after* the effect, as "your
opponent's 2nd turn after this" means.

## A3. Activation-order considerations

- **Targets are chosen on activation**: the activation block runs as a
  *plan* (`script_plan`) to list every legal target set
  (`script_target_options`). **Selects happen on resolution**:
  `select(...)`, or `special_summon(filter, count, zones)`. The engine
  asks only when there's a real choice (D16).
- **Costs are paid on activation**. They aren't paid while planning, so
  `script_plan` must pop a cost's operands without doing anything.
- **Requirements (D18):** an effect isn't offered when its resolution
  can't do anything. Destroy/send/select sources go into `requirements()`.
  A Special Summon needs a free Monster Zone; a card from the hand needs a
  free Spell & Trap Zone.
- **Conditions** (anything in `condition:` besides `when(...)`) are
  checked on activation (`script_conditions_hold`). They aren't
  re-checked on resolution yet.
- **Several triggers at once** form one chain (`building`), and the
  opponent answers only after the last link is on.
- **Mandatory triggers with nothing to choose** activate by themselves
  (the UI applies the only action). Optional ones need `optional: true`
  and a `prompt:`.
- **Hand indices shift** when a card leaves the hand. `activate()`
  adjusts targets for a Spell leaving the hand. Code that finds a card in
  the hand later should look it up by id.

## A4. A new trigger (event)

1. Add `op::event::NEW`. In `compile.rs` `trigger()`, accept
   `when(new(...))` and emit `Op::Trigger`.
2. Add `Trigger::New` in `effects.rs`, and map the event to it in
   `load.rs` `shells`.
3. Call `self.spawn_trigger(where_the_card_is, card, Trigger::New,
   Some(event_card))` where the event happens in the engine. That place
   decides timing (e.g. after damage calculation). Pass the card that
   caused it as the trigger card. Scripts read it as `$event.card`, and
   it's cleared if that card has moved.
4. If it's a response window rather than a trigger (like Trap Hole's
   `OpponentSummon`, Mirror Force's `OpponentAttack`), wire it into
   `legal.rs`: the `answers` list and a `fits` arm for its
   `WindowCause` (and the `Chain` case), plus `usable_now`.
5. A trigger of a face-up card for something another card did (Robbin'
   Goblin) is spawned at that card's zone, with the other card as the
   trigger card.
6. A Set Trap's "When X happens" that isn't a summon, an attack or an
   activation (Numinous Healer's damage, Michizure's monster sent to the
   GY) is a happening: push a `Happening` where it happens, and match it
   in `legal.rs` `answers_happening` (`Trigger::Happened` with the event
   in `EffectDecl::event`). The window opens by itself once the chain is
   done. Filter the cards in the script's `condition:` with
   `$event.card`, not in the event.

## A5. UI considerations (`ui/`)

- **Events become animations** in `ui/src/fx.rs` `push_events`. Each
  `Event` maps to a `Cue`: a flight (`ToGrave`, `Draw` with
  `from: Some(ghost)` for any card flying into the hand), a `Showcase`
  (activate, summon, reveal), a turn, LP, or just a sound. A new event, or
  an old one from a new place, needs a cue there. Otherwise cards pop in
  or out with no motion. Cues read `before`/`after` player states. A card
  that leaves and moves in the same batch has no field state to animate,
  which is why engine order matters (A2).
- **The duel log**: add a line for each new `Event` in
  `ui/src/battle/log.rs`.
- **Badges**: a turn countdown goes in `Marks` (`engine/marks.rs`:
  `timer` for lasting cards, `doom` for doomed monsters). The HUD draws
  and ticks them.
- **Picks**: `Choice.select = true` (from `target(..., select = true)`
  or `Duel::choices`) makes the UI show the pick even with one option.
  Polymerization's picks always show. `PromptKind::Pick` shows a `select`
  at resolution. `ChoosePosition` and `ChoosePlayer` have their own
  modals.
- **The UI waits for animations** (`fx.busy()`) before opening the
  human's next prompt, so animations play before the modal.
- **The seed card adder** (`ui/src/screens/duel/seed_search.rs`) hides
  unimplemented cards, and sets with any unimplemented card. A newly
  scripted set appears there once its last card is done.

## A6. The AI

`core/src/ai/`: the rules in `assets/data/ai/basic.json` pick among
effects by `category` (`op::category::*`, set in `compile.rs`
`categories()`). Give a new action a category if the AI should treat it
like an existing kind of effect, or add one and map it in
`ai/mod.rs` (`EffectKind` → `cat::`). Effects with no category are still
legal; the AI just doesn't seek them out.

## A7. Before you finish

- [ ] `ygoc` compiles cleanly and the set has no unimplemented cards
- [ ] Tests cover the new mechanic's edges (can't activate, timing, wrong
  side)
- [ ] `YGOSCRIPT.md` and `DECISIONS.md` updated
- [ ] UI cue and log line for any new event
- [ ] Seeds in `seeds/` with a `desc` that says what to try
- [ ] Full suite run once, green; committed in the worktree
