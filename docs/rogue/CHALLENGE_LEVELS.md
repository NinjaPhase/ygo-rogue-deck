# Challenge levels

A run can be started at a Challenge level, picked with LB / RB on the
Choose-a-duelist screen. Each level adds a modifier and keeps those below
it. They are a port of
[ygo-rogue-duelist](https://github.com/Thronior/ygo-rogue-duelist)'s
(CC0; `challenge_levels.py` and the call sites listed below). Their "relics"
are our sigils.

- Code: `core/src/rogue/challenge.rs` (the levels, the profile, level 5's
  sigil). The run keeps its level in `RogueRun::challenge`.
- Profile: `<saves>/profile.dat`, beside the save slots. It holds each
  duelist's highest level beaten (`character_levels`) and outlives runs.
- UI: the Challenge panel in `ui/src/screens/rogue/character.rs`.

## The levels

| Lv | Modifier | Here | Upstream |
|---|---|---|---|
| 0 | No modifiers | | |
| 1 | All enemies start with 8000 LP | `RogueRun::enemy_lp` (Broken Seal and Loaded Purse still apply after it) | `campaign_expansion.py` `enemy_lp` |
| 2 | Amplified Boss Curses | `CurseDef::at`, the `amplified` entries of `curses.json`; see [CURSES.md](CURSES.md) | `curse_scale`, `nonstackable_curses`, `ritual_curse_block`, `seal_pick` |
| 3 | Duel coin rewards reduced by 25% | The last line of `RogueRun::sigil_coins_with`: the total × 3 ÷ 4 (floored), after every sigil's coins | `campaign_expansion.py` "Challenge level penalty" |
| 4 | Start with 4000 LP; between-duel healing capped at 4000 LP | `RogueRun::set_challenge`, `RogueRun::heal_cap` (Diamond Ankh still raises the cap) | `archetype_relics.py` `healing_limit` |
| 5 | Opponents receive a thematic combat relic | `opponent_sigil` / `apply_challenge` | `feedback_update.py` `opponent_relic`, `opponent_script` |
| 6 | Start with a chosen curse. Curses persist through every duel; each boss adds one. | `RogueRun::roll_persistent_curses` | `campaign_expansion.py`, `boss_preview.py` |

### Level 5: the opponent's sigil

The opponent gets the combat sigil of the most common Type among the monsters
of their Deck (Main and Extra; each copy counts; a tie goes to the first seen).
It gives only ATK to monsters of its Types, as upstream's `opponent_script`
does: 300, or `OPPONENT_ATK`'s number (`challenge.rs`). Where that isn't what
the sigil gives the player, its script has an `opponents` version (rule
`opponents-sigil`). It applies in every duel. The path and Shadow Duel
cards show it.

| Type | Sigil |
|---|---|
| Warrior, Beast-Warrior | Warrior Blade |
| Spellcaster | Magician Staff |
| Dragon | Dragon Crest |
| Winged Beast | Wind Plume |
| Machine | Ancient Gear |
| Aqua, Fish, Sea Serpent | Shell Spikes |
| Dinosaur, Reptile | Scales and Claws |
| Insect, Plant | Wildwood Charm |
| Zombie | Zombie Crystal |
| Fairy | Silver Halo |
| Beast | Beast Fang |
| Fiend | Fiend Horn |
| Pyro, Thunder | Lightning Fire |
| Divine-Beast | Divine Might |
| any other, or no monsters | Demonic Sword |

The sigils keep this game's values (Dragon Crest is +400 here, Demonic Sword
+100).

### Level 6: persistent curses

- In the first round, each opponent on offer brings one curse, all of them
  different. The path cards show it. The one you duel is kept.
- Each Shadow Duel draws **one** new curse (not a unique one already held).
  Beating the boss keeps it.
- The kept curses apply to every duel, ordinary ones too
  (`RogueRun::persistent_curses`; `RogueRun::curses` is the next duel's).
- A boss reroll redraws only the new curse, never the last one drawn.

## Unlocking

- A run won at level L marks the duelist as having beaten L
  (`Profile::award`, called when the run reaches `Stage::Won`). The reward
  screen says so.
- A duelist may start at one above their highest level beaten (level 0 with
  none).
- **Shared start:** once 3 different duelists have beaten level X, every
  duelist may start at X + 1, up to level 5. Level 6 is never shared.

## Not ported

- LVL −1 (no sigils or curses), easy mode, mod levels.
- Endless loops: planned, see the [roadmap](../ROADMAP.md).
- Level 6's card sleeve and other cosmetic unlocks.
