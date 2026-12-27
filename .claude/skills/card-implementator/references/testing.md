# Testing a set

Add `core/tests/it/ygoscript_<set>.rs` and a `mod` line for it in
`core/tests/it/main.rs`. Copy the helpers from the top of
`core/tests/it/ygoscript_booster5.rs`, and `next_turn` and
`into_their_turn` from `core/tests/it/ygoscript_g4.rs`:

| Helper | What it does |
|---|---|
| `db()` | Loads `cards.db` and the compiled scripts |
| `duel(hand)` | Player 0 in Main Phase 1 of turn 1 holding `hand`; both Decks are 40 Silver Fang; player 1's hand empty |
| `place(d, p, zone, id, pos)` | Puts a monster straight into a Monster Zone (no summon, no triggers) |
| `set_st(d, p, zone, id)`, `face_up_st(...)` | Puts a card in a Spell & Trap Zone, Set or face-up |
| `monster(d, p, zone)` | The card in a Monster Zone |
| `options_at(d, source)` | Every target list the card at `source` can be activated with now; empty: it can't be |
| `activate(d, id, targets)` | Activates a card from player 0's hand |
| `run(d)` | Passes windows, answers Asks yes, takes the first Pick; stops at anything else |
| `use_trigger(d)` | Activates a trigger waiting for its targets (`PromptKind::ChooseTargets`) |
| `next_turn(d)` (g4) | Ends the turn and goes to the next player's Main Phase 1 |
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
  after it was Set. To test a Trap now, `set_st` it on the field: it is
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
