# Scenarios

Lua scripts that set up a board, play scripted actions for both players and
check what happened. They run three ways:

| how | command | pictures |
|---|---|---|
| engine only | `cargo test -p duel_core --test it -- scenarios` | none |
| duel screen, no window | `cargo run -p duel_ui --features scenario -- scenario core/scenarios` | board + HUD, offscreen |
| game window | `cargo run -p duel_ui --features capture -- scenario core/scenarios/edge/x.lua --headed` | the whole window |

`cargo test -p duel_ui runner` also runs every scenario on the duel screen, 4
at once. It checks each picture as it is drawn (right size, opaque, not blank)
and writes nothing. When it fails, run the second command on that script to
get its pictures and report. It works without the art too, with plain
pictures standing in for the field's.

Lua is only compiled into tests and builds with the `scenario` (or
`capture`) feature, never into the game itself.

Runner options: `--out DIR` (default `target/scenario-shots`), `--open`
(open the report), and for `--headed`: `--step-ms N` (pause between steps,
default 600) and `--hold` (keep the window open at the end).

Every run writes `DIR/report.html`: one card per scenario with its status,
the failure (script line, message, the legal actions then, a picture), the
pictures in order and every step with its events and LP. Pictures are in
`DIR/<folder>-<script>/NN-<name>.png`.

## Status

- **PASS** / **FAIL**
- **XFAIL**: the script has `known_bug = "..."` and fails, as expected. Use
  it when the engine is wrong: keep the correct expectation, mark the bug,
  and add a line to "Rule bugs found by scenarios" in `docs/ROADMAP.md`.
- **XPASS**: marked `known_bug` but passes: the bug is fixed, remove the mark.

FAIL and XPASS make the run fail.

## A script

```lua
scenario {
  name = "Swords flips a set Man-Eater Bug: its flip effect activates",
  desc = "Shown in the report.",
  -- known_bug = "what the engine gets wrong",
  -- shadow = true,  -- shown as a Shadow Duel (the red HUD)
  turn = 2,          -- default 2 (turn 1 has no Battle Phase)
  active = 0,        -- whose turn; default 0
  phase = "Main1",   -- Draw, Standby, Main1, Battle, Main2, End
  p0 = { hand = { "Swords of Revealing Light" }, monsters = { { "Celtic Guardian" } } },
  p1 = { monsters = { { "Man-Eater Bug", "set" } } },
}
shot "before"
activate "Swords of Revealing Light"
pass_until(1, "ChooseTargets")
choose { mon(0, 0) }
pass_until(0, "Idle")
shot "after"
expect(grave(0):has "Celtic Guardian", "the flip effect destroyed it")
```

### Sides (`p0`, `p1`)

Cards are names (case ignored) or ids, for names shared by several cards.

- `lp = 4000`
- `hand = { ... }`
- `deck = { ... }`: top card first. Left out: 10 Silver Fang. `{}` is empty.
- `extra = { ... }`, `banished = { ... }`
- `grave = { "X", { "Fusion", proper = true } }`: bottom first; `proper`: a
  properly summoned Fusion Monster (Monster Reborn can revive it).
- `monsters = { { "X" }, { "Y", "set", zone = 3, this_turn = true } }`:
  position `"atk"` (default), `"def"` or `"set"`; `zone` defaults to the
  next free one; `this_turn`: summoned this turn.
- `spell_traps = { { "Trap Hole" }, { "Swords of Revealing Light", "up" } }`:
  `"set"` (default) or `"up"`; `this_turn`: set this turn (a Trap can't be
  activated yet).
- `field = "Yami"`

Everything on the board was placed before this turn unless `this_turn`.

### Acting

Each act is matched against the legal actions of the player prompted now.
When it matches none, the script stops with its line and the legal actions.

| | |
|---|---|
| `summon(name, {tribute zones})` | Normal Summon, to the first Tribute's zone |
| `set(name, {tribute zones})` | Normal Set |
| `set_spell(name)` | Set a Spell/Trap |
| `activate(name_or_ref, {targets})` | from hand or field; targets optional |
| `attack(zone, target_zone or "direct")` | |
| `flip(zone)`, `change_position(zone)` | |
| `choose({refs})` | a flip effect's targets, or a pick |
| `pick(ref)`, `call("heads")`, `declare(value_or_label)` | |
| `pass()`, `next_phase()`, `battle_again()` | one step (`battle_again`: a second Battle Phase from Main 2) |
| `pass_until(player [, kind])` | pass until `player` is prompted (for `kind`: Idle, Window, ChooseTargets, Pick, ...) |
| `phase(name)` | move on to that phase this turn, passing any window |
| `end_turn()` | end the turn, passing any window; stops at a choice |
| `ai_until(player)` | let the rule AI play until `player` is prompted |
| `act(json)` | a raw `Action`, e.g. `act('{"FlipSummon":{"zone":0}}')` |
| `full_chain(player, true)` | stop at every response window for `player` |

### Looking

- `lp(p)`, `turn()`, `turn_player()`, `current_phase()`
- `card(ref)`: `{ name, id, pos = "atk"|"def"|"set", atk, def }` or `nil`;
  `name_at(ref)`
- `hand(p)`, `grave(p)`, `deck(p)` (top first), `banished(p)`, `extra(p)`:
  lists of names with `:has(name)`, `:count(name)` and `#`
- `prompt()`: `{ player, kind, detail }`; `result()`: `nil`,
  `{ winner, reason }` or `{ draw = true }`
- `events()`: events since the last call, as tables (`name` is the kind;
  card ids are names)
- `legal()`: the legal actions, readable; `can(kind, ...)`: whether an act
  would match
- Refs: `mon(p, z)`, `st(p, z)`, `field_zone(p)`, `hand_ref(p, i)`, `gy(p, i)`

### Checking

- `expect(cond, msg)`, `expect_eq(got, want, msg)`, `expect_lp(p0, p1)`
- `expect_card(ref, name_or_nil)`, `expect_prompt { player = 1, kind = "Pick" }`
- `expect_can(kind, ...)`, `expect_cannot(kind, ...)`
- `expect_event { name = "Destroyed", card = "Sangan", battle = true }`:
  some event since the last match has all these fields; consecutive calls
  match events in order.
- Plain Lua `assert` and `error` work too.

### Pictures

`shot(name)` waits for effects and cards to stop moving first;
`shot(name, { settle = false })` takes it mid-effect, 300 ms after the
last step or picture (`ms = 100` for another wait);
`hover = mon(0, 1)` points at a card. A failing script
always gets a last picture. The engine-only run takes none.
