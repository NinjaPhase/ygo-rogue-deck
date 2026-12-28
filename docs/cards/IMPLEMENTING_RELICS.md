# Implementing relics and curses: step by step

From a Trello card to a relic that works in the game. What to write is in
[YGOSCRIPT.md](YGOSCRIPT.md), section 9b; this file is the order to do things in. A relic **is not a
card**: read section 14 of [CARD_INTERPRETATIONS.md](CARD_INTERPRETATIONS.md) before your first one.

The rules for cards hold here too: script the whole text or nothing (rule
`no-shortcuts`), every choice is the player's (rule `player-decides`), PSCT with
"LP", and no made-up cards.

## 1. Pick one

Take the top `[Sigil]`, `[Fusion Sigil]`, `[Cursed Sigil]` or `[Curse]` card (Trello's
titles still have the relics' old name) of
the board's Backlog whose Status is "Effect must be written in YGOScript". Its
last line, **Data**, gives the id and the JSON file. Then:

```sh
cargo run -p duel_core --example ygoc -- --check relics   # or curses
```

| It says | Meaning |
|---|---|
| `!! needs a script` | do it |
| `ok scripted at ...` | done already: only its Trello card is left (step 8) |
| `-- nothing to script` | all it does is outside the Duel |

A fusion is offered only once it has a script itself, and its pieces only fuse
then. Doing the pieces and their fusion together is easiest: they share filters
and tests.

## 2. Read what upstream does now

Relics come from ygo-rogue-duelist, and are matched to its **current** text
and code. Our JSON is an older import and may be out of date. With a clone of
https://github.com/Thronior/ygo-rogue-duelist (never change it):

- **Its text:** `mod-maker/data/game-data.json`, by `"key"`. That is our id, but
  some differ (Magician Staff is `mage`): search by name if there is none.
- **Its code:** search `game/relics/*.py` for the key, or for the `"effect"`
  the JSON names. It is Lua inside Python; fusions are also in
  `relic_fusions.py`, cursed ones in `cursed_relics.py`. The comments above it
  say why it is so.

Write down, from the code: the event it answers; whether it asks
(`SelectYesNo`) or just happens; how often (`used`); every filter; what happens
when only half of it can be done; whether it counts once for cards that move
together (`eg:IsExists`) or for each.

**When text and code differ, or our text differs from upstream's**, follow
upstream's code, and correct `effect_text` (`boon` and `curse` for a cursed
relic, `text` for a curse) in the JSON so the label says what happens. ATK/DEF
in the text is written from `atk`, `def`, `races`...: leave those alone unless
they are wrong. If upstream can't be right for this game, stop and ask.

The old engine's version is another reference. Its tests have "Upstream / Here"
comments:

```sh
git grep -n <id> c1fd789^ -- core/tests/it
```

## 3. Check it can be said

Look up each part in [YGOSCRIPT.md](YGOSCRIPT.md), section 9b: its recipes, then its tables. Search
the scripts for one that does nearly the same:

```sh
grep -rn "when(monster_left_field" core/scripts/rogue
```

If a part is missing, add it to the language (IMPLEMENTING_CARDS.md, Addendum A) in the same change, with
its line in section 9b. If that is too much, leave the relic without a script
and say which part is missing on its Trello card. Never script the rest of it:
a relic with a script is offered in the game.

## 4. Write it

In `core/scripts/rogue/<relics|fusions|cursed|curses>/<group>.ygo`, the group
by what its main effect does (the table at the top of section 9b), at the end of
the file.

- [ ] The name after `relic` or `curse` is its id.
- [ ] Each `label:` is a whole part of its text, word for word, and together
  they are all of it that acts in a Duel. What the run does (coins, the shop)
  is left out.
- [ ] `optional: true;` only where the text says "You can", with a `prompt:`.
- [ ] The conditions hold only when it can do something: something to add
  (`addable`), to Summon (`summonable`), a zone for it.
- [ ] A curse whose amplified version does something else has `amplified`; a
  relic opponents have in another version has `opponents`.

```sh
cargo run -p duel_core --example ygoc                        # compiles everything
cargo run -p duel_core --example ygoc -- --disasm <id>       # to look at one
```

Commit `sigils.dat` and `sigils.idx` with the script. They are only read from
there, so tests see a change after this step, not before.

## 5. Test it

In the `core/tests/it/sigils_*.rs` file of its kind (`sigils_triggered.rs`,
`sigils_activated.rs`, `sigils_damage.rs`...), or a new one for a family of its
own (`sigils_dark_magician.rs`; add its `mod` line to `main.rs`).
`common::sigil_duel(&["mine"], &["theirs"])` starts turn 3 with them in play.

Test: what it does, to the exact cards offered; what it must **not** answer (the
other player's, another Type); that it isn't asked when it can do nothing; its
limit; and each point where upstream's code decided something the text doesn't
say, with an `// Upstream:` comment.

These tests check every relic, and yours is now one of them:

| Test | If it fails |
|---|---|
| `sigils::labels_are_the_sigils_text` | a label isn't in its text, word for word |
| `sigils::every_plain_boost_sigil_gives_what_its_data_says` | the boost differs from the JSON's `atk`, `def`; if only its count is off, raise it |
| `sigils_activated::the_ai_finishes_duels_with_all_of_them` | the count of relics in `activated.ygo`: raise it |
| `sigils_triggered::the_ai_plays_...` | the AI's Duels with every relic: an error or an endless loop |
| `sigils_docs::...` | a word your script uses isn't in [YGOSCRIPT.md](YGOSCRIPT.md) |
| `ai_sigils::it_knows_every_sigil_that_fusion_summons` | add it to `FUSES` in `core/src/ai/sigils.rs` |

While working run only yours (`cargo test -p duel_core --test it -- <name>`);
the whole suite once, at the end.

## 6. The AI and the screens

- **The AI** (`docs/AI.md`, "Relics, sigils and curses"): nothing to do for most. An
  effect you activate is tried out by itself; one whose worth shows only later
  needs a line in `core/src/ai/sigils.rs`.
- **The Duel screen:** nothing, unless you added a rule to the engine ("What the
  Duel screen shows" in section 9b).

## 7. Try it in the game

A seed opens the game with it (`docs/SEEDS.md`): `"sigils": ["<id>"]`, and a
`board` with what it needs. `seeds/relic_triggers.json` is one to copy. For a
fusion, `"screen": "shop"` with its last piece in `shop_sigils`
(`seeds/dark_magician_relics.json`).

```sh
cargo run -p duel_ui --features seed -- seed seeds/<file>.json
```

Commit a seed only when it shows something the others don't.

## 8. Finish

1. A ruling you had to make goes in section 14 of [CARD_INTERPRETATIONS.md](CARD_INTERPRETATIONS.md), as a keyed rule
   tagged "(for review)".
2. `python tools/rogue/parity_path.py` updates `docs/rogue/PARITY_PATH.md`.
3. Run the whole suite, then commit. In a worktree with `.keeptree`, don't merge.
4. On Trello, for each relic done:
   - in its description, **Status** becomes `Works`, and the text on top is
     corrected if you changed it;
   - move it to **Done**;
   - open each card under its "Fuses into" and tick this relic in the checklist
     (its items are links to the pieces' cards).
5. When that was a fusion's last piece, the fusion is next.
