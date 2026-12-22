# Engine extension: adding new effects or functionality

When a card needs something YGOScript doesn't have yet.

## Contents

- 1. Where each part lives
- 2. How the duel flows
- 3. Activation-order considerations
- 4. A new trigger (event)
- 5. UI considerations (`ui/`)
- 6. The AI
- 7. Before you finish

**First, make sure it is missing.** Search `references/ygoscript.md` and
`core/scripts/**` for a card that does the same thing; most "missing"
things are a filter or an `if` away. Then, in this order:

1. **It's a new reading of the text, not a new mechanic**: write it with
   what exists and add a rule to `references/card-interpretations.md`.
2. **It's a small addition** (a test, a property, a named argument, an
   event like the existing ones): add it, following sections 1 to 6.
3. **It's a whole new mechanic** (a new kind of summon, protection, a new
   phase): stop and ask the user, or, as a subagent, leave the card
   unimplemented and describe what it needs in your summary.

Pick the smallest addition that reads like the card's text (rule
`name-it-for-what-it-does`). One function and opcode per action (rule
`one-instruction-per-action`). Every addition goes in `references/ygoscript.md`, and
the reading behind it in `references/card-interpretations.md`.

## 1. Where each part lives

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

## 2. How the duel flows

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

## 3. Activation-order considerations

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

## 4. A new trigger (event)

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

## 5. UI considerations (`ui/`)

- **Events become animations** in `ui/src/fx.rs` `push_events`. Each
  `Event` maps to a `Cue`: a flight (`ToGrave`, `Draw` with
  `from: Some(ghost)` for any card flying into the hand), a `Showcase`
  (activate, summon, reveal), a turn, LP, or just a sound. A new event, or
  an old one from a new place, needs a cue there. Otherwise cards pop in
  or out with no motion. Cues read `before`/`after` player states. A card
  that leaves and moves in the same batch has no field state to animate,
  which is why engine order matters (section 2).
- **The duel log**: add a line for each new `Event` in
  `ui/src/battle/log.rs`.
- **Badges**: a turn countdown goes in `Marks` (`engine/marks.rs`:
  `timer` for lasting cards, `doom` for doomed monsters). The HUD draws
  and ticks them.
- **Picks**: every pick on the field, in a hand or a GY is shown, even
  with one option (rule `pick-by-default`); `Choice.select = true` (from
  `select = true`) shows a Deck pick too. `PromptKind::Pick` shows a `select`
  at resolution. `ChoosePosition` and `ChoosePlayer` have their own
  modals. `SummonOrSet` (`normal_summon_or_set`, Ultimate Offering) has no modal: it
  reuses the hand's Summon / Set menu and Tribute pick of an ordinary Normal Summon (the
  UI's `selectable` and card menus allow it), and the AI answers it in `ai/agent.rs`
  (`windbot::effect_summon`).
- **The UI waits for animations** (`fx.busy()`) before opening the
  human's next prompt, so animations play before the modal.
- **The seed card adder** (`ui/src/screens/duel/seed_search.rs`) hides
  unimplemented cards, and sets with any unimplemented card. A newly
  scripted set appears there once its last card is done.

## 6. The AI

`core/src/ai/`: the rules in `assets/data/ai/basic.json` pick among
effects by `category` (`op::category::*`, set in `compile.rs`
`categories()`). Give a new action a category if the AI should treat it
like an existing kind of effect, or add one and map it in
`ai/rules/mod.rs` (`EffectKind` → `cat::`). Effects with no category are still
legal; the AI just doesn't seek them out.

A card whose timing or target the rules get wrong gets a behaviour of its
own in `core/src/ai/cards/`: see `docs/AI.md`.

## 7. Before you finish

- [ ] `ygoc` compiles cleanly and the set has no unimplemented cards
- [ ] Tests cover the new mechanic's edges (can't activate, timing, wrong
  side)
- [ ] `references/ygoscript.md` and `references/card-interpretations.md` updated
- [ ] UI cue and log line for any new event
- [ ] Seeds in `seeds/` with a `desc` that says what to try
- [ ] Full suite run once, green; committed in the worktree
