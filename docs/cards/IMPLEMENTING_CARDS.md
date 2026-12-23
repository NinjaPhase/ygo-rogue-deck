# Implementing cards: a step-by-step guide

How to make a card's effect work in the game, end to end. Every effect is
**YGOScript**: `.ygo` source, compiled to bytecode and run by the
engine's VM.

The three card docs are a complete brief. Read them in this order:

1. **This file**: the workflow, sections 0 to 7. Addendum A when a card
   needs something the language doesn't have.
2. **`docs/cards/CARD_INTERPRETATIONS.md`**: what card text means and the
   rulings already made, as keyed rules (`pick-by-default`). Sections 1
   to 3 before you start.
3. **`docs/cards/YGOSCRIPT.md`**: the language, every field and function,
   and recipes for common card shapes.

The scripts in `core/scripts/**` and the tests in
`core/tests/it/ygoscript_*.rs` are the worked examples: when unsure how
to say something, find a card that does it already (`grep -rn
"when(flipped" core/scripts`).

For a Rogue Mode sigil or curse, follow
[IMPLEMENTING_SIGILS.md](IMPLEMENTING_SIGILS.md) instead of sections 1 to 7.

---

## 0. Ground rules

- **Follow CARD_INTERPRETATIONS.md.** A rule tagged **(user)** is final.
  If a card seems to need something else, stop and ask.
- **No shortcuts** (rule `no-shortcuts`). A card is scripted to its full
  text and rulings, or it stays unimplemented. Never ship an
  approximation, and never call one a "known limitation".
- **Ask, don't guess.** When a ruling isn't in CARD_INTERPRETATIONS.md
  and the card's rulings and its ygopro script don't settle it, ask the
  user. If you can't ask (you are a subagent), leave the card
  unimplemented and list the question in your summary.
- **Every call you make becomes a rule.** A reading or ruling that isn't
  in CARD_INTERPRETATIONS.md goes there as a new keyed rule tagged
  "(for review)", and your summary names it (see that file's "Adding a
  rule").
- **The player decides** (rule `player-decides`). No auto-picks; never
  offer a choice that can't finish.
- **Real cards only; stats from `cards.db`; labels are PSCT with "LP"**
  (rules `real-cards-only`, `stats-from-the-database`,
  `labels-are-psct`).
- **Work in a worktree** (see `CLAUDE.md`). If the worktree has a
  `.keeptree` file, commit there and do not merge into `main`.
- **Run the test suite once, at the end** (section 5). Not mid-task.
- **Never run `cargo fmt`.** The repo isn't rustfmt-formatted.
- **Keep each file's line endings.** Some sources are CRLF
  (`compile.rs`, `script.rs`, `legal.rs`), some LF (`op.rs`,
  `effects.rs`, `stats.rs`). Edit in place; never rewrite a whole file
  with other line endings.
- **No `Co-Authored-By` or other Claude attribution in commits.**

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
| A card's text, stats, TCG and OCG prints (first print, which of our sets has it), rulings and tips | `python tools/cards/card_info.py "<name or id>"` (Yugipedia's card, Card Rulings and Card Tips pages in one request; `--dates` for release dates in order, `--only rulings tips`, `--json`). Read every ruling section: OCG rulings decide; Previously Official ones (UDE, Judge List) are context |
| A whole set: its release, size and card lists, each card's number, rarity, New/Reprint, our status (not in `cards.db`, needs a script, needs none, scripted in which file, stats that differ), and every card's text, prints, rulings and tips | `python tools/cards/set_info.py "<set name or our code>" --out <file>` (`--game tcg` or `--list TCG-NA` for another list, `--list-only` for just the list, `--only rulings`, `--json`). It only reads: the set needn't be in `cards.db` |
| Rulings it doesn't settle | Ask the user, or say in your summary that you guessed |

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
above), and its ygopro Lua script for how it behaves on resolution. Then
read the text with CARD_INTERPRETATIONS.md section 2. In short:

| In the text | In the script |
|---|---|
| Before `:` | `condition: [ ... ];` (rule `colon-is-the-condition`) |
| Between `:` and `;` | `cost: [ ... ];` (rule `semicolon-is-the-cost`) |
| After `;` | `resolve: [ ... ];` |
| "Target" | `target(...)` in `resolve:` (rule `target-means-target`) |
| "You can" on a trigger | `optional: true;` and `prompt: "...";` |
| "You can" mid-resolution | `if(ask("..."), [ ... ])` |
| "FLIP:" | `condition: [ when(flipped(this)) ];` |
| "When/If ... is Summoned" etc. | a `when(...)` event (YGOSCRIPT.md section 5) |
| "During your Standby Phase" | `during($user.standby_phase)` |
| "During your opponent's turn" | `condition: [ turn_of($opp) ];` |
| A Continuous Spell/Trap that only holds a rule | one effect with only `continuous:` (rule `continuous-trap-activation`) |
| "Once per turn:" | `limit: once_per_turn;` |
| "... and if you do, ..." | a condition step (rule `and-if-you-do`) |
| Old text with no `:` | decide whether it starts a chain; add a rule |

## 3. Write the script

One file per set, in a folder per series:
`core/scripts/<series>/<set>/<set>.ygo` (rule `scripts-by-series`), for
example `core/scripts/series1/booster5/booster5.ygo`. Start with a header
comment saying how many cards have effects, then group the cards by kind
(monsters, Spells, Traps, Fusion Monsters). Card names are the database
name in snake_case (`harpie_lady_sisters`, `man_eater_bug`); the compiler
looks each up in `cards.db`.

Copy the closest recipe in YGOSCRIPT.md section 10, or the closest card
in `core/scripts/**`. Use a `proc` or `template` from
`core/scripts/procs.ygo` where one fits (Equip Spells: `equip_only`,
`equip_spell`; floaters: `floater`; `docs/cards/YGOSCRIPT.md` section 9
lists them all).

### Checklist for each card

- [ ] The label is the card's current text, word for word, with `\"`
  around quoted card names and "LP".
- [ ] Zones belong to a player: `$user.graveyard`; both sides as
  `($user | $opp).monster_zone`. There is no `$both`.
- [ ] Filters use `&` for and, `|` for or, `!` for not; a face-down
  monster has no Type, Attribute or Level (`face_up &`).
- [ ] `select = true` only on a pick from a Deck or Extra Deck (rule
  `select-flag-for-deck-picks`). Picks elsewhere are always shown.
- [ ] `up_to = true` only on the effect's last `target`.
- [ ] Card names are compared with `name == harpie_lady`.
- [ ] A Spell or Trap never targets itself; a monster can.
- [ ] Compared with its ygopro script: what it re-checks as it resolves
  (`destroy(all(face_up & atk >= 1000, $target.1))`) and whether a gone
  target stops all of it (a condition step, `count(...) == 3`).
- [ ] No `count(...) > 0` condition for what the resolution already needs
  (rule `requirements`); one for anything else it needs.
- [ ] `optional: true;` has a `prompt:`.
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
`core/tests/it/main.rs`. Start it with `use crate::common::*;`: the
helpers in `core/tests/it/common.rs`. A file whose test needs one to do
something else defines its own, which hides the shared one there. Those
marked with a file aren't shared: copy them from it.

| Helper | What it does |
|---|---|
| `db()` | Loads `cards.db` and the compiled scripts |
| `duel(hand)` | Player 0 in Main Phase 1 of turn 1 holding `hand`; both Decks are 40 Silver Fang; player 1's hand empty |
| `place(d, p, zone, id, pos)` | Puts a monster straight into a Monster Zone (no summon, no triggers) |
| `set_trap(d, p, zone, id)` | Puts a Spell or Trap in a Spell & Trap Zone, Set before this turn |
| `face_up_st(d, p, zone, id)` (booster5) | The same, face-up |
| `monster(d, p, zone)` | The card in a Monster Zone |
| `options_at(d, source)` | Every target list the card at `source` can be activated with now; empty: it can't be |
| `activate(d, id, targets)` | Activates a card from player 0's hand |
| `pass_windows(d)` | Passes windows, answers Asks yes, takes the first Pick; stops at anything else. Returns the events |
| `run(d)` | `pass_windows`, using every trigger with its first choice |
| `respond(d, source, pick)` | Passes windows until `source` can be activated with targets `pick` takes, then activates it |
| `use_trigger(d)` | Activates a trigger waiting for its targets (`PromptKind::ChooseTargets`) |
| `to_phase(d, phase)`, `next_turn(d, phase)` | On to that phase of this turn, or of the next, using triggers on the way |
| `third_turn(hand)` | Player 0's turn 3, Main Phase 1, holding `hand` (they can attack) |
| `into_their_turn(d)` (g4) | From player 0's turn to player 1's Main Phase 1 |

Card ids are constants at the top (`const SILVER_FANG: CardId =
90357090;`): look them up in `cards.db` and say in a comment what the
test needs from them (`// Dragon`, `// 1200 ATK`).

Write one test per card or mechanic that checks:

- the card loads (`db.get(id).effects.len()`, its trigger);
- it can't be activated when it shouldn't be (`options_at(...)` is
  empty), and can when it should;
- the exact target lists offered;
- the state after it resolves (zones, ATK, LP, hand, GY);
- for battle or turn effects, the turn they take effect on.

**Traps when writing tests.** Each of these has broken tests before:

- **Zones fill from the centre**: zone 2 first, then 1, 3, 0, 4. A
  monster summoned onto an empty field is in zone 2, not 0.
- **Decks are shuffled** at the start of the duel. Don't expect a card at
  a Deck position; use a Deck of one card, or search for it.
- **A Trap must be Set first**, and can be activated only from the turn
  after it was Set. To test a Trap now, `set_trap` it on the field: it is
  made with `FieldCard::new(id, pos, 0)`, placed on turn 0, so on turn 1
  it counts as Set before this turn.
- **Every pick on the field, in a hand or a GY prompts**
  (`PromptKind::Pick`), even with one choice (rule `pick-by-default`).
  `run` takes the first; pick yourself when the test is about which.
- **Turn 1 has no Battle Phase.** Use `next_turn` to get to turn 2 or
  later.
- **A window opens only for a player with something to activate.** To
  test a card in the opponent's turn, `next_turn`, then `NextPhase`
  from their Main Phase 1: player 0 gets a `PromptKind::Window` if (and
  only if) something of theirs can be used.
- **The End Phase needs `Action::EndTurn`** to finish the turn.
- **Asks and windows** stop the duel until answered: `run` answers them;
  a bare `d.apply(...)` leaves them open.
- **Tributes take a zone index**: `NormalSummon { hand_idx, tributes:
  vec![zone] }`. Don't Tribute the monster the test needs (Dragon
  Seeker's test once Tributed the only Dragon).
- **`place` doesn't summon**: a monster put there with `place` sets off
  no summon trigger. Summon it through `Action::NormalSummon` to test
  "when summoned".

**Don't run tests while working**: the suite takes minutes. Catch
compile errors with `cargo check -p duel_core --tests`. Run the tests
at the end (and again after fixing what failed): your file first if you
like
(`cargo test -p duel_core --test it -- ygoscript_<set>`), then the full
suite:

```sh
cargo test --workspace -q --no-fail-fast
```

A test that breaks only because newly scripted cards changed what it
samples is fixed in the test, and your summary says so.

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

1. **CARD_INTERPRETATIONS.md**: every reading or ruling you had to decide
   is a new rule there, tagged "(for review)".
2. **YGOSCRIPT.md**: any new field, function, event, test or
   `continuous:` effect goes in its section (with an example card), the
   set goes in "Scripted so far", and anything still missing in "What
   doesn't exist yet".
3. Recompile (section 4) and run the test suite once. Fix what fails.
4. Commit with a message like `YGOScript: Booster 5 (new things...);
   its seeds and tests`. No Claude attribution trailers.
5. Run `python tools/cards/set_progress.py` (no requests) and commit
   `docs/cards/SET_PROGRESS.md` with the cards: it says where we are by date.
6. Your summary lists: the cards scripted, the cards left unimplemented
   and why, every new rule key, and every question for the user.

---

# Addendum A: adding new effects or functionality

When a card needs something YGOScript doesn't have yet.

**First, make sure it is missing.** Search YGOSCRIPT.md and
`core/scripts/**` for a card that does the same thing; most "missing"
things are a filter or an `if` away. Then, in this order:

1. **It's a new reading of the text, not a new mechanic**: write it with
   what exists and add a rule to CARD_INTERPRETATIONS.md.
2. **It's a small addition** (a test, a property, a named argument, an
   event like the existing ones): add it, following A1 to A6.
3. **It's a whole new mechanic** (a new kind of summon, protection, a new
   phase): stop and ask the user, or, as a subagent, leave the card
   unimplemented and describe what it needs in your summary.

Pick the smallest addition that reads like the card's text (rule
`name-it-for-what-it-does`). One function and opcode per action (rule
`one-instruction-per-action`). Every addition goes in YGOSCRIPT.md, and
the reading behind it in CARD_INTERPRETATIONS.md.

## A1. Where each part lives

| Layer | File | What to add |
|---|---|---|
| Instruction set | `core/src/script/op.rs` | An opcode in `ops!` (operands: `Smart`, `Code`, `Int32`, `Str`, `Addr`), constants (`event::*`, `category::*`, `PROPS`, `TESTS`, flags) |
| AST | `core/src/script/ast.rs` | A field on `CardDef` or `EffectDef` (only for new *fields*) |
| Parser | `core/src/script/parser.rs` | The new field's parsing in `card()` or `effect()` |
| Compiler | `core/src/script/compile.rs` | The function in `Cx::call` (arity, types, emit op) and its name in `FUNCTIONS`, named args at the top of `call`, `categories()` for the AI, `requirements()` (what must exist for it to be activatable, rule `requirements`), events in `trigger()`, `continuous:` effects in `continuous()`, header ops in `compile_card` |
| Loader | `core/src/script/load.rs` | Header ops into `EffectScript` or `CardScript` (`read_card`), and into the engine's `EffectDecl` (`shells`) |
| Engine shell | `core/src/effects.rs` | `EffectDecl` fields, `Trigger` variants, `Continuous` kinds |
| VM | `core/src/engine/script.rs` | List the op among the actions in `vm_step`; handle it in `script_plan` (how many stack values it pops while planning, with no side effects); carry it out in `vm_action` |
| Rules | `core/src/engine/*.rs` | `legal.rs` (what can be done), `chain.rs` (activating, resolving), `battle.rs`, `turn.rs` (phases, End Phase counts), `stats.rs` (ATK/DEF), `marks.rs` (badges), `apply.rs` (todo queue) |
| Field state | `core/src/state.rs` | `FieldCard` fields. They're serialised in saves, so add `#[serde(default)]` |
| Duel-wide timed state | `core/src/engine/mod.rs` | A `Duel` field for an effect on a player for some turns, tied to no card on the field (Cold Wave's `no_spell_traps`, Mesmeric Control's `position_locks`): set by the VM action, read where the rule is checked (`legal.rs`, `stats.rs`) |

**A value or an action for one card** needs no opcode of its own: add it
to `op::calls::QUERIES` (a value: changes nothing) or `ACTS` (an action;
return `false` to wait for an answer) with its operands, then to
`vm_query` or `vm_call` in `core/src/engine/script/calls.rs`, and its name
to `FUNCTIONS` in `compile.rs`. State that outlives the card goes in
`Lasting` (`core/src/engine/lasting.rs`), with the turn it is for. A
yes/no rule of a face-up card is a number in `op::rule` and its name in
`op::rule::NAMED`: the compiler and loader need nothing more. Read it with
`rule_holds(kind, card)` (any face-up card's), `own_rule` (the monster's
own) or `live_rules(kind)`.

**A card test** (`face_up`) is one line in `tests!` in `op.rs`; match it as
`card_test::<NAME>` in `vm_is` or `vm_is_more`. Never write a test's number:
it changes when another branch's tests are merged. Events, rules and limits
have written numbers: after a merge, a test fails if two are the same.

**Where a lasting effect lives.** While a face-up card stays: a
`continuous:` effect (`Continuous` in `effects.rs`, or a filter rule).
On particular cards for a while: a `FieldCard` field (`kept_until`,
Dark Zebra). On a player for a while, whatever arrives later: a `Duel`
field, as above.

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
- **Keep a card, not a place or a code** (rule `targets-are-cards`). A
  `CardRef` is a place, good only till something moves; a `CardId` is a
  card code, shared by every copy. To point at a card past this step,
  keep `duel.tracked(r)` (a `Tracked`); `duel.find(t)` is where it is now
  (`None` once it is a new card: it left, or was turned face-down) and
  `duel.is(r, t)` whether the card at `r` is still it. A link's targets,
  its own card, its trigger card, equips and links
  (`FieldCard.equipped_to`, read with `equipped_monster`), the attack and
  timed returns are kept this way already. Never look a card up by its
  code.
- **Move the card, not its code.** `take` gives the `Card` (code and
  identity): push that onto the pile it goes to (`put_in_grave`,
  `put_in_hand`, `pile.push(card)`), and put it on the field with
  `FieldCard::placed(card, ...)`. `FieldCard::new(code, ...)` makes a new
  card: for Tokens and test boards only.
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
  `select(...)`, or `special_summon(filter, count, zones)`. Every pick on
  the field, in a hand or a GY is shown (rule `pick-by-default`).
- **Costs are paid on activation**. They aren't paid while planning, so
  `script_plan` must pop a cost's operands without doing anything.
- **Requirements (rule `requirements`):** an effect isn't offered when its resolution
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
   caused it as the trigger card. Scripts read it as `$event.card`: it
   follows that card if it moved within the field, and is cleared once it
   is a new card (`targets-are-cards`).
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
- **Picks**: every pick on the field, in a hand or a GY is shown, even
  with one option (rule `pick-by-default`); `Choice.select = true` (from
  `select = true`) shows a Deck pick too. `PromptKind::Pick` shows a `select`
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
`ai/rules/mod.rs` (`EffectKind` → `cat::`). Effects with no category are still
legal; the AI just doesn't seek them out.

A card whose timing or target the rules get wrong gets a behaviour of its
own in `core/src/ai/cards/`: see `docs/AI.md`.

## A7. Before you finish

- [ ] `ygoc` compiles cleanly and the set has no unimplemented cards
- [ ] Tests cover the new mechanic's edges (can't activate, timing, wrong
  side)
- [ ] `YGOSCRIPT.md` and `CARD_INTERPRETATIONS.md` updated
- [ ] UI cue and log line for any new event
- [ ] Seeds in `seeds/` with a `desc` that says what to try
- [ ] Full suite run once, green; committed in the worktree
