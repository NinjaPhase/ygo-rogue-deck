# Writing card effects

Card effects (and sigil effects) are JSON written in a small DSL. The
types are in `core/src/effects.rs`; the engine that runs them is in
`core/src/engine/`. This guide covers how to write an effect and where to
copy from. To look a word up, use the generated reference.

- **[EFFECTS_REFERENCE.md](EFFECTS_REFERENCE.md)** lists every trigger,
  condition, operation, static, selector and filter field, with its doc
  comment, its fields and the cards that already use it (the shortest
  effects first). Regenerate it with
  `python tools/cards/effects_reference.py --write`.
- **To see a card's whole effect:**
  `grep -h -- "-- Card Name$" tools/cards/sql/effects/*.sql`.
- **To check for typos:** `python tools/cards/effects_reference.py --check`.
  serde ignores keys it doesn't know (there is no `deny_unknown_fields`), so
  `"atk_mx": 1500` silently drops that limit. Run it after writing effects.

## Where effects live

| What | Where |
|---|---|
| A card's effects | The `effects` column of `assets/data/cards/cards.db`: a JSON list, one object per effect. |
| Their source | `tools/cards/sql/effects/<set>.sql`, one file per set: the set the card was first imported with (`cards.set_code`), e.g. `lob.sql`, `tdgs.sql`. |
| Sigils | The `effects` list of each sigil in `assets/data/rogue/sigils/*.json`, in the same DSL. |
| Tests | `core/tests/it/<set>_effects.rs` (`lob_effects.rs`); the partial sets' cards are tested in `partial_2005_effects.rs`, `partial_2007_effects.rs` and `partial_2009_effects.rs`, by first-print date; the cards upstream's shop packs brought in (`docs/rogue/SHOP_PACK_CARDS_MISSING.md`) in `shop_pack_effects.rs`, while each era's `every_…_card_has_effects` still counts them. |

One statement per card, with the card's name in a trailing comment (the
grep above and the reference rely on it). If the card's behaviour differs
from its text, say how in a comment line above:

```sql
-- Activated for one of its effects, not both.
UPDATE cards SET effects = '[...]' WHERE id = 37390589; -- Kunai with Chain
```

The JSON sits in a SQL string literal, so double every apostrophe
(`your opponent''s hand`). The card's database loads its effects with
serde (`CardDb`): a wrong type or an unknown tag fails the load and every
test that opens it. An unknown key does not fail, which is what `--check`
is for.

## Other engines' scripts

For how a card should behave, and how others implement it, look at the
EDOPro / YGOPro scripts. Keep effects fairly generic, and copy the shape of
existing effects here rather than porting a script line by line.

- https://github.com/ProjectIgnis/CardScripts (EDOPro's card scripts)
- https://github.com/edo9300/edopro
- https://github.com/Fluorohydride/ygopro
- https://github.com/Fluorohydride/ygopro-core

## The workflow

1. **Import the card** if it isn't in `cards.db`: `tools/cards/import_set.py`
   for a whole set, `import_promos.py` (`--list tools/cards/partial_sets.json`)
   for a promo or a partial set. Then `python tools/cards/fetch_images.py --card <id>` (it needs Pillow, so not `python -I`).
2. **Read its text** in `cards.db` (`SELECT text FROM cards WHERE id = ...`).
   We implement that text, as written there.
3. **Find a card that does the same thing.** Look the operation or static up
   in [EFFECTS_REFERENCE.md](EFFECTS_REFERENCE.md) and copy from the users it
   lists. Most new cards are a known pattern with different numbers or
   filters (see [Recipes](#recipes)).
4. **Write the `UPDATE`** in the set's `.sql` file and apply it:
   `python tools/cards/apply_sql.py tools/cards/sql/effects/<set>.sql`.
5. **Lint:** `python tools/cards/effects_reference.py --check`.
6. **Test it** (see [Testing](#testing)):
   `cargo test -p duel_core --test it -- <set>_effects`.
7. **If the DSL can't say it,** extend the engine (see
   [Adding to the DSL](#adding-to-the-dsl)).
8. **Regenerate the reference:** `python tools/cards/effects_reference.py --write`.

## The shape of an effect

```json
{ "trigger":   {"on": "activate"},
  "condition": [{"if": "count", "filter": {...}, "min": 1}],
  "choose":    [{"name": "target", "prompt": "...", "filter": {...}, "min": 1}],
  "cost":      [{"op": "pay_lp", "amount": 1000}],
  "operation": [{"op": "destroy", "what": {"select": "targets"}}],
  "statics":   [{"static": "no_attack", "controller": "opponent"}] }
```

In the order the engine uses them:

| Field | What it is |
|---|---|
| `trigger` | When it can be used. `activate` is a Spell at Spell Speed 1; `quick` is a set Trap or Quick-Play; `ignition` is a monster's own effect started in an open state; the rest are events (`flip`, `left_field_to_grave`, `opponent_summon`, ...). Some aren't effects but markers (see below). |
| `condition` | Must all hold for the effect to be usable. |
| `choose` | **Targets**, picked as it is activated, in order. They are what `{"select": "targets"}` means, and what `{"select": "chosen", "name": ...}` names. A choice named `"cost"` isn't a target (it can be picked under Lord of D. and the like). |
| `cost` | Paid on activation, before anyone can respond: `tribute`, `discard`, `pay_lp` ... |
| `operation` | What happens as it resolves. |
| `statics` | What a face-up card keeps doing (with `passive` on a monster, or on an activated Continuous/Equip/Field card). |

Flags on the effect object: `optional` ("you can"), `once_per_turn`,
`once_per_turn_by_name` ("you can only use this effect of X once per turn"),
`from` (`hand`, `grave`, `deck`, `extra`: where it's used from), `no_chain` (a
summoning procedure: from the Extra Deck as XYZ-Dragon Cannon, from the Deck
as Red-Eyes Black Metal Dragon), `lasts` (destroys itself after some End
Phases), `if_declined`, `player_target` (EDOPro's EFFECT_FLAG_PLAYER_TARGET on
a Spell's activation: Pot of Greed, Ookazi; what Mystical Refpanel answers).
They are all in the reference's first table.

**Choose or pick.** `choose` is targeting, done on activation. The
`pick` operation chooses as the effect resolves, without targeting ("send
1 monster from your Deck", "your opponent chooses"). Use `pick` when the text
doesn't say "target". It names its choice like `choose` does, `by` says who
picks, and `good: true` tells the AI the picks are good for the picker.

**Controllers are relative** to the player using the effect: `you`,
`opponent`, `any`. For `statics` they are relative to the card's controller.

**Selectors** say which cards an operation acts on: `targets`,
`{"select": "chosen", "name": "x"}`, `this`, `trigger_card` (the monster that
set off the trigger), `all` with a filter, `summoned` (what the last
operation summoned), `equipped`, ...

**Filters** pick cards out: `zone` (`monster`, `spell_trap`, `field`,
`hand`, `grave`, `deck`, `extra`, `banished`), `controller`, `kind`
(`monster`, `spell`, `trap`), `race`, `attribute`, `ids` (by passcode),
`face_up`, `atk_min`/`atk_max`, `level_max` ... about a hundred fields; see the
reference. A filter in a choice looks at the Monster Zones unless it names
`zone`. The card using the effect never matches unless `include_self` is set.

**Markers** aren't effects; they describe the card:

| Marker | Example |
|---|---|
| `{"on": "fusion"}` with `materials` | Gaia the Dragon Champion: `"materials":[{"ids":[6368038]},{"ids":[28279543]}]` |
| `{"on": "special_only"}` | can't be Normal Summoned or Set (Toon Summoned Skull) |
| `{"on": "passive"}` with `statics` | a monster's continuous effects (Jinzo, Dark Magician Girl) |
| `summon_condition`, `normal_condition`, `no_special` | summoning restrictions (the Guardians, Terrorking Archfiend, Tsukuyomi) |

## Recipes

Real cards to copy, each a common pattern. Grep them for the full JSON.

| The text says | Copy | The words |
|---|---|---|
| Inflict damage | Ookazi | `damage` |
| Draw | Pot of Greed; Graceful Charity (draw, then discard 2) | `draw`, `pick` + `discard` |
| Destroy a targeted card | Mystical Space Typhoon | `choose` + `destroy` with `targets` |
| Destroy every card that matches | Dark Hole, Raigeki, Dark Magic Attack (only if Dark Magician is out) | `destroy` with `{"select": "all", "filter": ...}` |
| Pay a cost, then do it | Tribute to the Doomed (discard), Fish Depth Charge (tribute), Dark Magic Curtain (half your LP: `{"half_lp": "you"}`) | `cost` |
| Search the Deck | Sangan, Witch of the Black Forest | `add_to_hand` + `shuffle_deck` |
| Special Summon from the GY | Monster Reborn | `special_summon` with a `summonable` filter |
| Answer the opponent's summon | Trap Hole | `opponent_summon` + `trigger_card` |
| Answer an attack | Magic Cylinder | `opponent_attack`, `negate_attack`, `if_done` |
| Do B only if A happened | Magic Cylinder, Last Will | `if_done`, `if` with `cond` |
| An Equip Spell | Book of Secret Arts (any filter), Axe of Despair (plus a GY effect) | `equip` |
| ATK up for each card | Dark Magician Girl (per Dark Magician in the GYs), Insect Queen | `boost` with `per` |
| A monster summoned by its own procedure | Toon Summoned Skull | `special_only` marker + `ignition` `from: hand`, `no_chain`, `special_summon` with `"proper": true` |
| A Trap that becomes a monster | Embodiment of Apophis, Metal Reflect Slime | `trap_monster` |
| A card that lasts some turns | Swords of Revealing Light | `lasts` + `statics` |
| A Fusion Monster | Gaia the Dragon Champion | `fusion` + `materials` |
| Tokens | Scapegoat | `token` (the token is its own card id in `cards.db`) |
| A second part someone else chooses | Gilasaurus | `follow_up` op + `follow_up` trigger |
| "for the rest of this turn, when..." | Last Will | `watch` |
| Coin tosses | Twin-Barrel Dragon; Proton Blast | `coin`, `if_heads` |
| A GY effect at the End Phase | Twin-Headed Behemoth | `end_phase` `from: grave`, `once_per_duel` |

## Testing

Tests run against the real `cards.db` with helpers from
`core/tests/it/effect_helpers.rs`:

```rust
#[test]
fn fusion_sage_adds_polymerization() {
    let mut d = duel_with(&[FUSION_SAGE], &[POLYMERIZATION]); // hand, then Deck
    activate(&mut d, FUSION_SAGE, vec![]);                    // targets
    resolve(&mut d);                                          // pass windows, take first picks
    assert!(hand(&d, 0).contains(&POLYMERIZATION));
}
```

| Helper | Does |
|---|---|
| `duel(hand)`, `duel_with(hand, deck)` | Player 0 in Main Phase 1 of turn 1 |
| `up(d, p, zone, id)`, `place(..., pos)`, `set_card`, `face_up` | Put cards on the field |
| `activate(d, id, targets)`, `activate_at(d, source, targets)`, `use_at` | Use a card |
| `options(d, source)`, `has_activation(d, source)` | What it could target / whether it can be used |
| `settle`, `resolve`, `picks`, `declare` | Move the duel on, answer what it asks |
| `to(d, turn, phase)`, `to_battle`, `attack`, `summon` | Move through the turn |
| `monsters`, `hand`, `d.atk(r)`, `d.players[p].lp` | Look at the result |

Each set's test file has an `every_<set>_card_has_effects` test (it calls
`every_card_has_effects(code, normals)`): every card first imported with the
set has effects, except the Normal and Ritual Monsters it lists. Adding cards
to a set changes its count, so update the count, and the list if one of
them is a Normal Monster.

## Adding to the DSL

When no word says what the card does:

1. **Add the word** to `core/src/effects.rs`: a `Trigger`, `Condition`,
   `Operation` or `Static` variant, or a `CardFilter` field. Give it a doc
   comment that says what it does and names the card it's for (the
   reference shows that comment). Struct variants with `#[serde(default)]`
   for anything optional. A new trigger goes in `is_mandatory` (or
   `is_response`) too.
2. **Make it work** in the engine. The set-specific rules live in their own
   modules, which the rest of the engine calls through hooks:
   `engine/dcr.rs`, `ioc.rs`, `fet.rs`, `rds.rs`, `sod.rs`, and `tlm.rs`
   (The Lost Millennium on, and the later partial sets). Each keeps its own
   state struct (`TlmState`, ...). A new operation is dispatched from the big
   `match` in `engine/ops/mod.rs` to the module's `*_op` function; statics
   are read where the rule applies (`engine/statics.rs`, `stats.rs`,
   `battle.rs`, `legal.rs` ...). Look at how the last similar card was done:
   `git log --oneline -- core/src/engine/tlm.rs`, e.g. f9e64c8 (Proton
   Blast: a trigger, an operation and two statics), 1f0cc55 (Van'Dalgyon,
   Trap of Darkness, Union Attack).
3. **Test it** like any card, then run the whole suite: hooks reach far.
4. **Regenerate the reference** (`effects_reference.py --write`).

Keep a new word general when it costs nothing (`no_battle_damage_from`, not
`union_attack_no_damage`), but don't build a framework for one card.

The AI (`core/src/ai/`) reads effects generically; it names few operations
or statics. A pick's `good` flag and a choice's filter are what it goes by.
