---
name: card-implementator
description: Card Implementator. Scripts Yu-Gi-Oh! cards for this game in YGOScript (.ygo sources compiled to bytecode and run by the duel engine's VM), end to end - list a set, read each card's text and rulings, write the script, compile with ygoc, test, make seeds, document, commit. Use it whenever the task is to implement, script, fix or review a card's effect, add or finish a set or booster (Vol.N, Booster N, a promo set, a Series 2 set), clear `unimplemented` cards in cards.db, answer how card text maps to YGOScript, record or apply a card ruling, script a Rogue Mode relic, fused relic, cursed relic or curse, or a Spirit Mode sigil, or add a function, event or engine rule a card needs - even if the user just names a card ("make Ring of Destruction work", "Sangan doesn't trigger") or a set code, and even when the work is handed to a subagent.
---

# Card Implementator

How to make a card's effect work in the game, end to end. Every effect is
**YGOScript**: `.ygo` source in `core/scripts/**`, compiled to bytecode
(`assets/data/cards/cards.dat`) and run by the engine's VM. A card that
needs a script and has none is marked `unimplemented` in `cards.db` and
plays without its effect.

This file is the workflow. The detail lives in the skill's own
references; read them when the step says so:

| File | Read it |
|---|---|
| `references/card-interpretations.md` | **Before you start** (sections 1 to 3), and whenever card text is unclear. What the text means and every ruling made so far, as keyed rules (`pick-by-default`) |
| `references/ygoscript.md` | While writing scripts. The language: every field and function, conditions, actions, `continuous:` effects, and recipes for common card shapes (section 10) |
| `references/relics.md` | **Instead of the steps below, for a Rogue Mode relic or curse**: from its Trello card to ticking its fusions |
| `references/sources.md` | Step 2, and when a set is missing from `cards.db`. Where set lists, PSCT, rulings and ygopro scripts come from (Yugipedia refuses fetches) |
| `references/testing.md` | Step 5. Test helpers and the traps that have broken tests before |
| `references/seeds.md` | Step 6. Seed files and their format |
| `references/engine-extension.md` | Only when a card needs something the language doesn't have: where each layer lives, the VM contract, how the duel flows, new triggers, UI, AI |

The scripts in `core/scripts/**` and the tests in
`core/tests/it/ygoscript_*.rs` are the worked examples. When unsure how
to say something, find a card that does it already:
`grep -rn "when(flipped" core/scripts`.

---

## 0. Ground rules

These come from the user's corrections over many sets; each exists
because ignoring it cost a rework.

- **Follow `references/card-interpretations.md`.** A rule tagged
  **(user)** is final. If a card seems to need something else, stop and
  ask; don't work around it.
- **No shortcuts** (rule `no-shortcuts`). A card is scripted to its full
  text and rulings, or it stays unimplemented. An approximation is worse
  than nothing, because it plays wrong while looking done. Never call one
  a "known limitation".
- **Ask, don't guess.** When a ruling isn't in the interpretations file
  and the card's rulings and its ygopro script don't settle it, ask the
  user. If you can't ask (you are a subagent), leave the card
  unimplemented and list the question in your summary.
- **Every call you make becomes a rule.** A reading or ruling that isn't
  in `references/card-interpretations.md` goes there as a new keyed rule
  tagged "(for review)", and your summary names it (see that file's
  "Adding a rule"). That way the user can review each judgement once.
- **The player decides** (rule `player-decides`). No auto-picks; never
  offer a choice that can't finish.
- **Real cards only; stats from `cards.db`; labels are PSCT with "LP"**
  (rules `real-cards-only`, `stats-from-the-database`,
  `labels-are-psct`).
- **A card is a card, not a place or a code** (rule
  `targets-are-cards`). Two copies are two cards; a target that moves
  within the field is still the target.
- **Work in a worktree** (see the repo's `CLAUDE.md`). If the worktree
  has a `.keeptree` file, commit there and do not merge into `main`.
- **Run the test suite once, at the end** (step 5). It takes minutes;
  use `cargo check` while working.
- **Never run `cargo fmt`.** The repo isn't rustfmt-formatted; it would
  reformat everything.
- **Keep each file's line endings.** Some sources are CRLF
  (`compile.rs`, `script.rs`, `legal.rs`), some LF (`op.rs`,
  `effects.rs`, `stats.rs`). Edit in place; never rewrite a whole file
  with other line endings.
- **No `Co-Authored-By` or other Claude attribution in commits.**

---

## 1. List the set's cards

Start with `ygoc --check`. It lists a set's cards and says, for each,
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
24094653"`. A name no card has is marked `??`, a card listed twice
`(listed twice)`. If it finds no cards for a set code, the set isn't in
`cards.db` yet: `references/sources.md` says how to import it.

**Reprints.** A set often reprints cards scripted for an earlier one. A
card has one script whatever sets reprint it: leave a reprint out of the
new file. Scripting a card twice is a compile error naming both places.

- `unimplemented = 1` in `cards.db` marks a card that needs a script and
  has none: anything but a Normal Monster or a Token. A Fusion Monster
  needs one for its materials.
- The `effects` column holds old JSON. It isn't read any more, but it can
  hint at what an effect does.
- A card number missing from `set_cards` is a gap in the data import
  (`ygoc --check` lists the set short). Never skip the card for it: if it
  is in `cards.db` under another set, re-run
  `python tools/cards/import_ocg.py --code <SET>` (it links every card of
  the set's Yugipedia list that `cards.db` has, whatever set it was added
  under) and script it with the rest. Only a card truly absent from
  `cards.db` is reported; don't make that one up.

Sort the cards that need scripts into three groups:

1. **Expressible now.** Everything they need is in
   `references/ygoscript.md`.
2. **Need something new.** A function, event, field or engine rule:
   `references/engine-extension.md`.
3. **Fusion Monsters.** They only need `materials:`.

## 2. Get each card's text

Fetch the current text (PSCT) for every effect card and its ygopro Lua
script, for how it behaves on resolution. `references/sources.md` has
the URLs and what each is good for. Then read the text with section 2 of
`references/card-interpretations.md`. In short:

| In the text | In the script |
|---|---|
| Before `:` | `condition: [ ... ];` (rule `colon-is-the-condition`) |
| Between `:` and `;` | `cost: [ ... ];` (rule `semicolon-is-the-cost`) |
| After `;` | `resolve: [ ... ];` |
| "Target" | `target(...)` in `resolve:` (rule `target-means-target`) |
| "You can" on a trigger | `optional: true;` and `prompt: "...";` |
| "You can" mid-resolution | `if(ask("..."), [ ... ])` |
| "FLIP:" | `condition: [ when(flipped(this)) ];` |
| "When/If ... is Summoned" etc. | a `when(...)` event (`references/ygoscript.md` section 5) |
| "During your Standby Phase" | `during($user.standby_phase)` |
| "During your opponent's turn" | `condition: [ turn_of($opp) ];` |
| A Continuous Spell/Trap that only holds a rule | one effect with only `continuous:` (rule `continuous-trap-activation`) |
| "Once per turn:" | `limit: once_per_turn;` |
| "You can only activate 1 ... per turn" | `limit: once_per_turn_by_name;` |
| "... and if you do, ..." | a condition step (rule `and-if-you-do`) |
| Old text with no `:` | decide whether it starts a chain; add a rule |

ygopro is a reference for behaviour, not text, and not always the
ruling: its FLIP monsters activate with no target; ours don't, as the
official ruling says.

## 3. Write the script

One file per set, in a folder per series:
`core/scripts/<series>/<set>/<set>.ygo` (rule `scripts-by-series`), for
example `core/scripts/series1/booster5/booster5.ygo`. Promo sets get
their own folder too (`series1/g4/g4.ygo`). Start with a header comment
saying how many cards have effects, then group the cards by kind
(monsters, Spells, Traps, Fusion Monsters). Card names are the database
name in snake_case (`harpie_lady_sisters`); the compiler looks each up
in `cards.db`.

Copy the closest recipe in `references/ygoscript.md` section 10, or the
closest card in `core/scripts/**`. Use a `proc` or `template` from
`core/scripts/procs.ygo` where one fits (Equip Spells: `equip_only`,
`equip_spell`; floaters: `floater`).

A typical card, for orientation (Trap Hole, from
`core/scripts/series1/vol1/vol1.ygo`). Look up every function you use in
`references/ygoscript.md`; don't write from memory:

```
card trap_hole {
    effect {
        label: "When your opponent Normal or Flip Summons 1 monster with 1000 or more ATK: Target that monster; destroy that target.";
        condition: [
            when(summoned($opp, NORMAL | FLIP)),
            $event.card.atk >= 1000
        ];
        resolve: [
            target($event.card, 1),
            // Still face-up with 1000 or more ATK as it resolves.
            destroy(all(face_up & atk >= 1000, $target.1))
        ];
    }
}
```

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
  target stops all of it (a condition step, `count(...) == 3`). The
  engine itself only checks that a target is still the same card (rule
  `rechecks-on-resolution`).
- [ ] No `count(...) > 0` condition for what the resolution already needs
  (rule `requirements`); one for anything else it needs.
- [ ] `optional: true;` has a `prompt:`.
- [ ] `lists:` names the cards the effect mentions and what it does with
  them.
- [ ] It isn't a reprint: `ygoc --check` doesn't say "scripted at".

If a card needs something the language lacks, first make sure it is
missing (search `references/ygoscript.md` and `core/scripts/**`; most
"missing" things are a filter or an `if` away). Then follow
`references/engine-extension.md`: a new reading goes in the
interpretations file, a small addition is added, and a whole new
mechanic is a question for the user.

## 4. Compile

```sh
cargo run -p duel_core --example ygoc -- core/scripts -o assets/data/cards
cargo run -p duel_core --example ygoc -- --disasm <card_name>   # inspect
```

This rewrites `assets/data/cards/cards.dat` and `cards.idx`, and updates
`cards.db`'s `unimplemented` column. Commit all three; a test fails if
`cards.dat` doesn't match the sources. Check the set is clean with
`ygoc --check <SET>` again: `0 need a script`.

Compile errors give the file, line and column. A card scripted in two
places is one of them:

```
series1/vol6/vol6.ygo:3:6: `polymerization` is already scripted at series1/starter_box/starter_box.ygo:8: ...
```

Delete the new copy; if the old one is wrong, fix it where it is.

## 5. Test

Read `references/testing.md` before writing tests: it lists the helpers
to copy and the traps (zones fill from the centre, Decks are shuffled,
Traps must be Set the turn before, windows open only for a player with
something to activate, turn 1 has no Battle Phase, and more).

Add `core/tests/it/ygoscript_<set>.rs` with a `mod` line in
`core/tests/it/main.rs`. One test per card or mechanic, checking:

- the card loads (`db.get(id).effects.len()`, its trigger);
- it can't be activated when it shouldn't be (`options_at(...)` is
  empty), and can when it should;
- the exact target lists offered;
- the state after it resolves (zones, ATK, LP, hand, GY);
- for battle or turn effects, the turn they take effect on.

While working, catch compile errors with
`cargo check -p duel_core --tests`. At the end, run your file if you
like (`cargo test -p duel_core --test it -- ygoscript_<set>`), then the
full suite once, and again after fixing what failed:

```sh
cargo test --workspace -q --no-fail-fast
```

A test that breaks only because newly scripted cards changed what it
samples is fixed in the test, and your summary says so.

## 6. Make seeds

Two seed files per set in `seeds/`, so the user can try the set in the
game: `<set>_effects.json` (every effect card ready to use, with what it
needs) and `<set>_duel.json` (40 of the set's cards per side). Format,
rules and how to launch one: `references/seeds.md`.

## 7. Document and finish

1. **`references/card-interpretations.md`**: every reading or ruling you
   had to decide is a new rule there, tagged "(for review)".
2. **`references/ygoscript.md`**: any new field, function, event, test
   or `continuous:` effect goes in its section (with an example card),
   the set goes in "Scripted so far", and anything still missing in
   "What doesn't exist yet".
3. Recompile (step 4) and run the test suite once. Fix what fails.
4. Commit with a message like `YGOScript: Booster 5 (new things...);
   its seeds and tests`. No Claude attribution trailers.
5. Report back with this summary:

```
Scripted: <n> cards (<set code>), in <file>
Left unimplemented: <card> - <why>, ...
New rules (for review): `rule-key` - <one line>, ...
Language/engine additions: <function/event> - <card that needed it>, ...
Questions for the user: ...
Tests: <file>, <n> tests; full suite <passed/failed: details>
Seeds: <files>
```

Every unimplemented card, rule key and question must be in it: the user
reviews from this summary, not from the diff.
