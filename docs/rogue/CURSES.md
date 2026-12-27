# Shadow Duel curses

Each Shadow Duel boss comes with curses: handicaps for the duel, rolled with
the boss and shown on the Shadow Duel screen before it. They are a port of
[ygo-rogue-duelist](https://github.com/Thronior/ygo-rogue-duelist)'s curses
(CC0; `content.py` `CURSES`, `feedback_update.py` `draw_curses`, the duel
rules in `passives.py` and `approved_relic_effects.py`). From Challenge
level 2 they are amplified, and from level 6 they persist; see
[CHALLENGE_LEVELS.md](CHALLENGE_LEVELS.md). Their "relics" are our sigils.

- Data: `assets/data/rogue/curses.json`. It lists all 28 curses in upstream's
  order. The draw goes through them in that order.
- What each does in a Duel: `core/scripts/rogue/curses/`
  ([YGOSCRIPT.md](../cards/YGOSCRIPT.md), section 9b). Every curse that
  does something in a Duel is scripted, its amplified version too (`ygoc
  --check curses`); one that wasn't would never be drawn (`RogueData::gate`).
- Code: `core/src/rogue/curse.rs`. It holds the draw and `apply_curses`,
  which puts the curses on a duel's config. The run keeps the rolled curses in
  `RogueRun::curses` / `curse_seed` (`core/src/rogue/run.rs`).
- Junk's cards: `assets/data/rogue/junk.json`, written by
  `tools/rogue/import_stinkers.py`.

## How curses are rolled (base level, as upstream)

- **Count:** the 1st, 2nd and 3rd boss of a run (our 3rd, 5th and 9th duels)
  get 1, 2 and 3 curses. Upstream uses `min(3, boss_number)`.
- **When:** with the boss, when the round's opponents are rolled. They are
  kept in the save, so reloading does not change them.
- **Weights:** every curse weighs 1, except Relic Seal and Time Limit, which
  weigh 0.5 (`RARE_CURSES`).
- **Non-stackable** (`unique`): Relic Seal, Reversed Might, Effect Reverser,
  Shield Breaker, Relic Mirror, No Specials Allowed, Miller, Time Limit and
  Ashen Droll are never drawn twice for one boss.
  - Dulled Edge is never drawn twice for one boss either (`once_per_boss`,
    upstream's `per_encounter`).
  - Any other curse may be drawn again. Its copies **stack**: the shown name
    gets "×N" and each copy applies.
  - When only non-stackable curses already drawn are left, the draw falls back
    to the stackable ones.
- **Clashes** (never drawn together): Rain of Mercy and Effect Reverser;
  Ojamagic and No Specials Allowed; Ojamagic and Shield Breaker.
- **Ritual block:** a boss whose deck holds a Ritual Spell never draws No
  Specials Allowed (`ritual_curse_block`, below LVL 2).
- **Boss reroll:** the new boss's curses never include one the last boss had
  (`boss_selection.reroll_avoided_curses`).
- No reward depends on the curses (upstream neither).

## The curses

Amplified values are upstream's numbers from Challenge Level 2 on (`scale =
2`). `CurseDef::at` applies a curse's `amplified` entry in `curses.json`
(its text, ATK/DEF, effects, start ops or uniqueness), and `apply_curses`
uses the amplified Withering Soul, Thin Ranks, Hand Limiter, Junk and Relic
Mirror numbers. Amplified Relic Seal seals every sigil, and amplified Miller
mills `half_deck` (a new `Amount`).

| Curse | Key | Status | Base (this game) | Amplified (LVL 2+) |
|---|---|---|---|---|
| Relic Seal | `relic_seal` | ✅ | Half your sigils (rounded up) give nothing this duel, boosts and effects alike. Rare, unique. | Seals every sigil. |
| Cracked Blade | `frailty` | ✅ | Your monsters −200 ATK per copy. | −400 per copy. |
| Shadow Toll | `tax` | ✅ | 200 damage to you in each of your End Phases, per copy. | 500 per copy. |
| Dulled Edge | `mercy` | ✅ | Your battle damage to the boss ÷2 per copy (floored). | ÷3 per copy. |
| Empty Scabbard | `hunger` | ✅ | Your monsters −300 DEF per copy. | −600 per copy. |
| Empowered Rival | `enemy_power` | ✅ | The boss's monsters +200 ATK per copy. | +400 per copy. |
| Withering Soul | `drain` | ✅ | Your starting LP −1000 per copy, not below 2000 (LP already below 2000 stay). | −2000 per copy, not below 1000. |
| Brittle Guard | `brittle` | ✅ | Your monsters −100 ATK and −200 DEF per copy. | −200 / −400 per copy. |
| Thin Ranks | `short_handed` | ✅ | Opening hand −2 per copy (min. 0). | −3 per copy. |
| Open Wound | `exposed` | ✅ | Battle damage you take ×1.5 per copy (floored). | ×2 per copy. |
| Withered Hope | `no_recovery` | ✅ | LP you gain by effects ×0.5 per copy (floored). | You gain no LP by effects; unique. |
| Reversed Might | `mirror_stats` | ✅ | Swap the original ATK and DEF of every monster on the field (both sides). Unique. | Only your monsters. |
| Fireproof Vest | `fireproof_vest` | ✅ | Effect damage to the boss ×0.5 per copy (floored). | No effect damage to the boss; unique. |
| Spell Jammer | `spell_jammer` | ✅ | Activating a Spell Card costs you 300 LP per copy; you can't activate one without the LP. | 600 per copy. |
| Trap Jammer | `trap_jammer` | ✅ | As Spell Jammer, for Trap Cards. | 600 per copy. |
| Monster Jammer | `monster_jammer` | ✅ | As Spell Jammer, for activated monster effects. | 600 per copy. |
| Effect Reverser | `effect_reverser` | ✅ | For both players, effect damage heals and LP gains damage. Unique; clashes with Rain of Mercy. | Only what you do to the boss is reversed. |
| Shield Breaker | `shield_breaker` | ✅ | You cannot Normal Set monsters; face-down Special Summons are allowed. Unique; clashes with Ojamagic. | Also: you can't Special Summon in Defense Position, nor activate the listed cards' effects that would (Scapegoat, Cyber Jar...). |
| Relic Mirror | `relic_mirror` | ✅ | The boss gets 2 random sigils of yours (that work in a duel) this duel. Unique. | 4 sigils, repeats allowed. |
| Hand Limiter | `hand_limiter` | ✅ | Your hand size limit −2 per copy (min. 0). | −3 per copy. |
| No Specials Allowed | `no_specials` | ✅ | Neither player can Special Summon. Unique; clashes with Ojamagic; never against a Ritual deck. | Only you can't, and it can roll against Ritual decks. |
| Miller | `miller` | ✅ | In your first Standby Phase, send the top 10 cards of your Deck to the GY (all of them if fewer). Unique. | Half your Deck (rounded down). |
| Rain of Mercy | `rain_of_mercy` | ✅ | The boss gains 400 LP at the start of each of their Standby Phases, per copy. Clashes with Effect Reverser. | 800 per copy. |
| Time Limit | `time_limit` | ✅ | In the boss's first turn they apply "Final Countdown" without its cost: they win when 20 turns have passed, counting that turn as the 1st. Rare, unique. | Starts with 5 turns passed (15 left). |
| Junk | `junk` | ✅ | At the start of the duel, 5 random Stinkers cards per copy are shuffled into your Deck, for that duel only. | 10 per copy. |
| Tribute Payment | `tribute_payment` | ✅ | Your Tribute Summons and Sets need 1 more Tribute per copy. Monsters needing none are unaffected, and so are Tributes paid as costs (Ritual Summons, Cannon Soldier). | You can't Tribute Summon or Tribute Set. |
| Ashen Droll | `ashen_droll` | ✅ | You can't add cards from your Deck to your hand except by drawing. Unique. | You can't add cards to your hand except from the field, and draw only your normal draw (1 card). |
| Ojamagic | `ojamagic` | ✅ | In each of your Standby Phases, Special Summon 1 "Ojama Token" per copy (as many as fit) in Defense Position. It can't be Tributed for a Tribute Summon. When it leaves the field, its controller takes 500 damage. Clashes with No Specials Allowed and Shield Breaker. | Only at the start of the duel: 2 Tokens per copy, 1000 damage each. |

From LVL 2, Withered Hope and Fireproof Vest are non-stackable too
(`nonstackable_curses`).

### How each works here

- Each curse with a script is put in the Duel like a sigil, on its `seat`'s
  side (the player's, or the boss's), once per copy. The JSON's `effects` are
  the old engine's and aren't run.
- **Cracked Blade, Empty Scabbard, Brittle Guard and Empowered Rival** are
  `boost(controlled, ...)` (`curses/boosts.ygo`).
- **Shadow Toll, Miller and Rain of Mercy** trigger in a phase
  (`curses/phases.ygo`).
- **No Specials Allowed** is `no_special_summons()`; amplified,
  `cannot_special_summon()`, only its player.
- **Time Limit** is `final_countdown_after($user, 20)` (amplified 15) as the
  boss's first turn starts (rule `time-limit`).
- **Withering Soul** sets `starting_lp`. The LP the boss's copy of Loaded Purse
  gives the player (Relic Mirror) come after it.
- **Thin Ranks** is `opening_hand(-2)` in its script (amplified −3).
- **Hand Limiter** is `hand_limit_change(-2)` in its script (amplified −3).
- **Relic Seal** leaves the sealed sigils out of the player's boosts and sigil
  cards. Upstream orders the relics by an FNV-1a 32 hash of
  `seal:{started_at}:{loop}:{round}:{i}`. Here the hash is
  `seal:{curse_seed}:{round}:{i}`.
- **Junk** samples from `junk.json` with the run's `curse_seed`, without
  repeats, and appends the cards to the player's Main Deck before the duel
  shuffles it.

- **Dulled Edge, Open Wound and Fireproof Vest** are `battle_damage_taken`
  and `effect_damage_taken` in their scripts (`curses/damage.ygo`), one per
  copy: ÷2 (÷3), ×3/2 (×2), ×1/2 (×0). They come after the sigils' changes and
  are rounded down once (rule `order-of-damage-changes`).
- **Withered Hope** is `lp_gains($user, 1 / 2)` (amplified ×0): only LP gained
  by an effect, not LP from reversed effect damage or Reversed Remedy's costs
  (rule `order-of-lp-gains`).
- **Reversed Might** is `original_stats_swapped(card)`; amplified,
  `original_stats_swapped(controlled)` (rule `reversed-might`).
- **The Jammers** are `activation_cost(spell | trap | monster, 300)`
  (amplified 600), added to Trapbound Idol's Spell cost (rule
  `order-of-lp-costs`).
- **Effect Reverser** is `effects_reversed($user | $opp)`; amplified,
  `effects_reversed($opp, by = $user)`: only what the player does to the boss.
  With Reversed Remedy the two cancel out (rule
  `reversed-remedy-and-effect-reverser`).
- **Shield Breaker** is `cannot_set_monsters()`; amplified, also
  `cannot_summon_in_defense()` (rule `shield-breaker`).
- **Relic Mirror**: `apply_curses` gives the boss copies of some of the
  player's sigils in force, after Relic Seal (`curse::mirrored`, then
  `curse::mirror_onto`, upstream's `mirror_view`). Base: 2 different ones;
  amplified: 4, a sigil held twice may come twice. Only sigils that act in a
  duel (`curse::acts_in_duel`); never Ring of Defense, nor Defense
  Proficiency with Dulled Edge. Picked with `curse_seed` and the round. The
  copies act for the boss as they would for the player: boosts, duel cards,
  choices (DNA Rewrite's Type, Weighted Coins), the hand size limit and the
  opening hand. Broken Seal's and Loaded Purse's copies change the
  player's starting LP; Glass Shard's and Wounded Merchant's the boss's.
- **Tribute Payment** is `more_tributes(1)`; amplified,
  `cannot_tribute_to_summon()` (rule `tribute-payment`).
- **Ashen Droll** is `cannot_add_from_deck()`; amplified,
  `only_normal_draws()` (rule `ashen-droll`).
- **Ojamagic** Special Summons its own Tokens (190000060 and 190000061 in
  `tokens.json`) with `leave_damage` (rule `ojamagic`).

## Future work

- **Blindfold** (`blindfold`) is a curse upstream added since: the opponent's
  monsters are shown face-down (half of them, or all amplified) until they
  attack or use an effect. It changes only what is shown.
- **Challenge Levels** are built ([CHALLENGE_LEVELS.md](CHALLENGE_LEVELS.md)):
  amplified curses from LVL 2, persistent ones at LVL 6. LVL −1 / easy
  mode (no curses) is not ported.
- **Endless loops.** Each loop adds 3 curses to every boss
  (`CURSES_PER_LOOP`): loop 1 gives 4/5/6, loop 2 gives 7/8/9. A boss reroll
  avoids the last curses only in the first loop.
- **Next-boss preview.** Upstream rolls the next boss and its curses when a
  stretch starts and shows them on the run's progress strip. Here they are
  rolled with the Shadow Duel's round.

## Junk cards not in the database

<!-- junk-missing:begin -->

All 373 Stinkers cards are in cards.db.

<!-- junk-missing:end -->
