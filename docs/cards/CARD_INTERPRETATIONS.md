# Card interpretations

The rules for reading a card's text and turning it into a script, and the
rulings already made for particular cards. Each rule has a key, so code,
tests and commits can cite it: `` (rule `pick-by-default`) ``.

The three card docs go together:

| Doc | What it is |
|---|---|
| `docs/cards/IMPLEMENTING_CARDS.md` | The workflow: list a set, script it, compile, test, seed, commit |
| `docs/cards/YGOSCRIPT.md` | The language: every field and function, with examples |
| `docs/cards/CARD_INTERPRETATIONS.md` | This file: what the text means, and the rulings |

## How to use this file

**Who made each rule.** Every rule ends with a tag:

- **(user)**: the user's ruling. It is final. Never change or work around
  it; if a card seems to need something else, ask.
- **(for review)**: Claude's call. Follow it like any other rule. The user
  may still change it.
- **(game rule)**: the official Yu-Gi-Oh! rules, written here because
  scripts and tests trip on them.

`was D123` is the rule's number in the old decisions log
(`.claude/ideas/ygoscript/DECISIONS.md`, now replaced by this file).

**Which wins.** For any question about a card:

1. A rule in this file.
2. The card's current text (PSCT) and its official rulings.
3. ygopro's Lua script for how the effect behaves when it resolves
   (`ygopro-is-the-behaviour-reference`).
4. Still unsure: ask the user. Never guess, and never ship an
   approximation (`no-shortcuts`).

**Adding a rule.** When a card needs a reading or ruling that isn't here,
add a rule to the section it belongs to:

```
- `short-kebab-key` - What to do, in one or two sentences, with the card
  that needed it and the script that results. (for review)
```

Keys are lower-case words joined with `-`, and say what the rule is about
(`face-down-has-no-type`, not `rule-17`). Name the rule in your commit
message and summary, so the user can review it. A rule that replaces
another replaces its text: the file holds only rules in force.

---

## 1. Working rules

- `no-shortcuts` - A card is scripted to its full text and rulings, or it
  isn't done. Never ship an approximation: a check left out, a target not
  verified, a material rule skipped. Never call one a "known limitation".
  If a ruling can't be confirmed, ask the user instead of taking the easy
  reading. A card you can't finish stays `unimplemented`; say so in your
  summary. (user)
- `real-cards-only` - Script only real cards. Never invent cards,
  misprints or randomised cards. Custom sigil Tokens are the only
  exception. (user)
- `stats-from-the-database` - ATK, DEF, Level, Type, Attribute, name and
  text come from `cards.db`. A script holds only the effect. (user, was D4)
- `labels-are-psct` - An effect's `label:` is the card's current English
  text (Problem-Solving Card Text), word for word, with `\"` around quoted
  names. Write "LP", never "Life Points". A card never reprinted with PSCT
  keeps its database text (Vol.4's Electric Lizard, Steel Scorpion). (user)
- `one-script-per-card` - A card has one script, whatever sets reprint it.
  A reprint stays where it was first scripted; scripting it again is a
  compile error. Run `ygoc --check <SET>` first: it says which are done.
  (for review, was D90)
- `scripts-by-series` - One file per set, one folder per series:
  `core/scripts/<series>/<set>/<set>.ygo` (`series1/vol4/vol4.ygo`,
  `series2/magic_ruler/magic_ruler.ygo`). A promo set with no short name
  uses its set code in lower case (`series1/g4/g4.ygo`). The series are
  Yugipedia's Set chronology's: Series 4 starts with Soul of the Duelist
  (`series4/soul_of_the_duelist/`), and a set goes in the series of its
  OCG release. (user, was D105)
- `gx-cards-locked` - The game is Duel Monsters only for now: Yu-Gi-Oh! GX
  era cards are locked, never handed out (packs, picks, shops, decks), and
  not scripted until the user unlocks them. The GX era starts with The
  Lost Millennium (OCG, 24 February 2005); Premium Pack 8 and the V Jump
  February 2005 card are GX sets too. A GX set is imported with
  `"era": "gx"` (`sets.era`), and the cards it adds get `cards.era = 'gx'`
  (`CardDb::is_gx`). Cards the old engine already had stay unlocked though
  a GX set prints them: Overpowering Eye (Premium Pack 8, Bonz's card) and
  The Lost Millennium's Brain Control, Batteryman AA and the rest. (user)
- `printed-numbers-kept` - A set's card numbers come from its Yugipedia
  list (`MR-01`); never make numbers up. A number missing from `set_cards`
  is a gap in the import: report it, don't invent the card. (for review,
  was D122)
- `ygopro-is-the-behaviour-reference` - ygopro's Lua script
  (`https://raw.githubusercontent.com/Fluorohydride/ygopro-scripts/master/c<id>.lua`)
  is the reference for how an effect behaves on resolution: what it
  re-checks, what happens when a target is gone. Its `target` function is
  activation, `operation` is resolution, `IsRelateToEffect` means "still
  there". It is not the reference for text, and not always for rulings:
  where the official ruling differs, the ruling wins (see
  `flip-with-no-target-does-not-activate`). (for review, was Milestone 5b)
- `unimplemented-cards-play-without-effects` - `ygoc` marks every card
  that needs a script (anything but a Normal Monster or a Token; a Fusion
  Monster needs its `materials:`) and has none as `unimplemented` in
  `cards.db`. It plays as if it had no effect, and seeds can't hold it.
  (for review, was D66)
- `sigils-are-scripts-too` - A sigil or curse does in a Duel what its
  YGOScript says (`sigil` and `curse` blocks), and nothing without one: so one
  that needs a script and has none is never offered, given or fused. What it
  does in the run (coins, the shop, starting LP) is its JSON's. Its old JSON
  Duel effects stay as data, and do nothing. Text and behaviour follow
  ygo-rogue-duelist's current code. (user for upstream; the rest for review,
  was D67)

## 2. Reading the card text

PSCT punctuation says where each part of the text goes.

- `colon-is-the-condition` - The text before `:` is the activation
  condition: it goes in `condition:`. Only what the card prints there goes
  in it. (user, was D11, D18)
- `semicolon-is-the-cost` - The text between `:` and `;` is the cost: it
  goes in `cost:`, paid as the effect is activated. The text after `;`
  goes in `resolve:`. A card without `;` has no cost (unless
  `gale-dogra-pays-as-a-cost`). (user, was D13, D17)
- `steps-follow-the-text` - `cost:` and `resolve:` are ordered lists that
  follow the card's text, step by step. (user, was D13)
- `targets-are-cards` - A target, an equip, a link, and anything else that
  points at a card, points at that card, not at its zone and not at its
  card code: each card in a duel has its own identity (two Blue-Eyes are
  two cards). Moving within the field (a control change, a zone shuffle)
  keeps it; leaving the field, or being turned face-down, makes it a new
  card to whatever pointed at it. (user)
- `target-means-target` - "Target" means a `target(...)` step, written
  where the text says it inside `resolve:`. The engine picks targets as
  the effect is activated (after the cost) and checks them again as it
  resolves. Without "target", a pick is a `select(...)`, made as the
  effect resolves. (user, was D20)
- `you-can-is-optional` - "You can" on a trigger effect means `optional:
  true;` and a `prompt:` (the yes/no question the player sees). An
  ignition effect needs neither: the player chooses it from a menu.
  (user, was D9, D12)
- `you-can-mid-resolution` - "You can" in the middle of a resolution
  ("..., then you can Special Summon") is `if(ask("..."), [ ... ])`. Ask
  only when the yes can finish: check first, with an outer `if` (Giant
  Germ). (for review, was D123)
- `do-a-or-b` - "Pay 2000 LP or destroy this card" is `either(a, b,
  prompt = "...")`: the player is asked when A can be done, else B
  happens. (for review, was D211)
- `if-condition-is-checked-on-activation` - An "If ...:" condition
  (Elegant Egotist's "If you control a Harpie Lady") is checked as the
  effect is activated only, not again on resolution. That is what PSCT
  means, and ygopro does the same. (for review, was D74)
- `if-there-are-any-is-an-if` - A step the text makes conditional ("if
  there are any ...") is `if(count(...) > 0, [ ... ])`, so the card can be
  activated with none (Burning Land with no other Field Spell). A plain
  `destroy(all(...))` makes the card need something to destroy (Dark
  Hole). (for review, was D214)
- `if-it-is-a-spell-is-a-filter` - "Reveal it; if it is a Spell, destroy
  it" filters the target: `reveal($target.1), destroy(all(spell,
  $target.1))`. No `if` is needed: a card that doesn't match is left
  alone. (for review, was D54)
- `and-if-you-do` - "Destroy it, and if you do, ..." checks that the first
  step happened before the rest: `destroy($target.1, 1), count(card,
  $out.1) > 0, ...` (a condition step, `condition-step-ends-resolution`).
  (for review, was D85, D100)
- `no-colon-in-old-text` - Old text with no `:` can read like a
  continuous effect. Decide whether it starts a chain, check ygopro, and
  add a rule. Electric Lizard and Steel Scorpion are mandatory triggers.
  (for review, was D69)
- `damage-is-not-lp-loss` - "Inflict damage" is `damage(...)`; "lose LP"
  or "your LP becomes" is `lose_lp(...)`. Only damage counts as damage for
  other cards (Numinous Healer). Mushroom Man #2's 300 is damage. (user,
  was D113)
- `face-down-has-no-type` - A face-down monster has no Type, Attribute,
  Level or name. "All Fiend monsters" means face-up ones: the filter says
  `face_up & race == FIEND` (Exile of the Wicked). (for review, was D225)
- `on-the-field` - "On the field" is the Monster Zones, Spell & Trap Zones
  and Field Zone: `($user | $opp).field`. A face-down Magical Hats
  Spell/Trap is a monster there, not a Spell/Trap, so "1 Spell/Trap on the
  field" can't take it. Another Spell/Trap in a Monster Zone is still one.
  (user, was D209)
- `played-means-activated` - "Cannot be played" means it can't be
  activated; it can still be Set. (user, was D218)
- `listed-cards` - A card the text names goes in `lists:` with what the
  effect does to it (`lists: { armed_dragon_lv5: special_summon };`),
  written by hand. (user, was D15, D19)
- `database-names` - A card's text may name a card by an old name. Use the
  database's name: Amphibious Bugroth's "Defender of the Sea" is
  `sentinel_of_the_seas`. Confirm with the passcode in ygopro's Lua (here
  85448931). (for review, was D226)

## 3. The player decides

- `player-decides` - Every choice on a card is the player's: which card,
  which target, which position, whether to use a "you can". The engine
  never picks for them, and never offers a choice that can't finish. Reuse
  the pick prompts that exist (toggle, Done, confirm) rather than making
  new flows. (user)
- `pick-by-default` - Any pick among cards on the field, in a hand or in a
  GY is shown to the player, even when there is only one choice: a
  `select` at resolution, an activation's targets. Only a forced pick from
  a Deck or Extra Deck (the one card there that can be drawn, added or
  summoned) goes ahead without asking. (user, was D205)
- `select-flag-for-deck-picks` - Write `select = true` only on a pick from
  a Deck or Extra Deck the player should still see with one choice
  (Thunder Dragon, the floaters, Cyber-Stein). Elsewhere it changes
  nothing (`pick-by-default`). (for review, was D213; replaces D50, D52b,
  D59a, D120)
- `equips-and-links-ask` - Every Equip Card and link asks which monster it
  goes on. A `target` from a Deck that an `equip(...)` or `link(...)`
  takes must have `select = true`; the compiler refuses it otherwise.
  (user, was D153; narrowed by D213)
- `choose-between-copies` - With a card to summon in the hand and another
  in the Deck, the player chooses which. Never pick one silently. (user,
  was D16)
- `summon-position-is-chosen` - `special_summon(...)` without `position =`
  lets the player choose face-up Attack or Defense. Write `position =`
  only when the card says so (Monster Reborn doesn't). (user, was D52a)
- `fusion-position-is-chosen` - A Fusion Summon, and "The Light - Hex-Sealed
  Fusion"'s Special Summon, lets the player choose face-up Attack or Defense,
  as the monster is Summoned. Scripts write nothing for it. (user)
- `confirm-ritual-tributes` - Ritual Tributes are always confirmed
  ("Tribute these cards?"), never automatic. (user, was D104)
- `offer-only-what-can-finish` - A choice the player can't finish isn't
  offered: Insect Imitation offers only Tributes with an Insect 1 Level
  higher in the Deck (`outer`); a negated card's effect isn't offered.
  (for review, was D163, D184)
- `opponent-picks-are-shown` - The opponent's picks (`select(..., by =
  $opp)`) are made as the effect resolves, always shown, and show them the
  cards they pick from (Painful Choice's 5 from the Deck). (for review,
  was D167)

## 4. Activation

- `smart-activation` - Three ways to answer windows. NO CHAIN (B held,
  or X) passes every window. FULL CHAIN (A held, or Z) stops at every
  window and offers every legal choice. Smart Activation, the default,
  stops only when there is something to activate, and a card marked
  `smart: opponent;` (Mystical Space Typhoon) counts only when it can
  target an opponent's card. That only decides whether to stop and ask:
  once the player is choosing, every legal target is offered, their own
  cards too, in any mode. A `smart: opponent;` effect with no targets (Magic
  Jammer, Solemn Judgment: every negator that answers either player's card
  or summon) counts only when what the window answers is the opponent's:
  the link just activated, or the monster being summoned. An effect whose only possible target is the
  monster the window answers (Trap Hole's summoned monster, Magic
  Cylinder's attacker) needs no pick: activating it chose it. (user)
- `no-condition-is-ignition` - An effect with no `condition:` and no
  `speed:` is a monster's ignition effect, or a Spell/Trap card's
  activation. A Trap's activation is Spell Speed 2. (user, was D21, D43)
- `spell-speeds` - `speed:` is written only where the card type doesn't
  give it: `speed: quick;` for a monster's Quick Effect or a Quick-Play
  Spell (loading refuses a Quick-Play Spell without it). Counter Traps are Spell Speed 3: once a chain's last link is a
  Counter Trap, only a Counter Trap can answer it. (user, was D26, D95)
- `requirements` - The compiler works out what a resolution needs to do
  anything, and the effect isn't offered without it. It covers exactly:
  the cards of `destroy(...)`, `send_to_graveyard(...)`, `discard(...)`
  and `tribute(...)`; every `select(...)`; `special_summon(filter, n,
  zones)`; `change_position(all(...))` when no condition step comes before
  it (Windstorm of Etaqua); and a free Monster Zone for any summon or
  control change. Also any action on a `select(...)` (`add_to_hand(select(
  ..., $user.deck))`: Reinforcement of the Army can't be activated with no
  Warrior to add) when it is the resolution's first step, not a `keep`, and
  no later step picks too (Good Goblin Housekeeping picks from a hand its
  draw fills). Only when the cards are known before the effect is used
  (no slot, no `declared()`), never from a `select(..., up_to = true)`, and
  none at all when each player picks their own (a `select(..., by = $opp)`
  with one of the user's: Rigorous Reaver's "Each player discards 1 card"
  resolves with either hand empty). Don't write `count(...) > 0` for
  those; write one for anything else the card needs. (user, was D18)
- `no-requirement-from-the-unknown` - A filter that reads a slot or
  `declared()` is known only as the effect resolves: the compiler makes no
  requirement from it (Earthshaker). (for review, was D215)
- `summons-need-a-free-zone` - An effect that Special Summons or takes
  control, anywhere in it (inside `equip(...)` or `link(...)` too), can't
  be activated without a free Monster Zone (Snatch Steal, Premature
  Burial, Call of the Haunted, Change of Heart). (user, was D52, D152)
- `a-cost-can-free-the-zone` - A cost that surely empties one of your
  Monster Zones counts as the free zone: only a fixed card
  (`tribute(this.equipped)`, Magical Labyrinth), not a pick. (for review,
  was D154)
- `spells-never-target-themselves` - A Spell or Trap never targets itself
  (De-Spell can't pick De-Spell). A monster may (Man-Eater Bug destroys
  itself). (for review, was D54, D57)
- `cost-picks-at-activation` - A `select` in `cost:` is picked as the
  effect is activated, before the targets, and paid as the link goes on
  the chain. It can't pick the Spell being activated, and a card a cost
  takes can't then be targeted (Blast Juggler can't target itself).
  (for review, was D80)
- `cost-results-reach-resolution` - What a cost took is in `$out.N` for
  `resolve:` (Catapult Turtle's `sum(atk, $out.1) / 2`), with its ATK as
  it was. A Tributed Set monster counts its ATK; `face_up = true` counts
  face-up ATK only. (for review, was D107)
- `flip-with-no-target-does-not-activate` - A FLIP effect with no valid
  target doesn't activate (Magician of Faith with no Spell in the GY). This
  is the official ruling; ygopro activates it to do nothing. (for review,
  was Milestone 5b)
- `traps-wait-a-turn` - A Trap is activated from the Spell & Trap Zone,
  face-down, from the turn after it was Set. (game rule)
- `phase-only-spells` - A Spell with `during($user.standby_phase)` can only
  be activated (from the hand, or Set) in that Standby Phase (Curse of
  Fiend). (for review, was D166)
- `negated-effects-are-not-offered` - A negated card's effects on the
  field aren't offered. (for review, was D163)
- `once-per-turn` - "Once per turn:" is `limit: once_per_turn;`, each copy
  on its own (reset when it leaves the field). "You can only use this
  effect of X once per turn" and "You can only activate 1 \"X\" per turn"
  are `limit: once_per_turn_by_name;`, shared by all copies of that
  player's, counted as it is activated (Sangan, Ring of Destruction).
  (for review, was D92, D101)
- `once-while-face-up` - `limit: once_while_face_up;`: used once, not again
  until it leaves the field. It holds for triggers too. (for review, was
  D81, D157)
- `effects-from-the-hand` - `from: hand;` is an effect activated from the
  hand (Cocoon of Evolution); the card stays there until it resolves. With
  `speed: quick;` it is a Quick Effect from the hand, offered in windows
  like a Set Trap, needing no Spell & Trap Zone (Kuriboh). (for review,
  was D71, D108)
- `effects-on-the-field` - `from: field;` is a face-up Spell/Trap's own
  effect used where it is, in your Main Phase (Type Zero Magic Crusher),
  not its activation. (for review, was D149)
- `continuous-from-resolution` - A Spell or Trap that stays on the field
  does nothing before its activation resolves: its lasting effects don't
  apply and its triggers don't start while that activation is on the chain.
  Mystical Space Typhoon chained to Imperial Order resolves and destroys it;
  Imperial Order chained to a Spell negates that Spell. The engine sees to
  it (`unresolved`), scripts need nothing. (user)
- `continuous-trap-activation` - A Continuous Spell/Trap whose face-up
  part is only lasting effects is one effect with only `continuous:` (it
  is activated and stays: Royal Decree, Call of Darkness, Anti-Spell
  Fragrance). One whose face-up part is a trigger or an effect to use is
  two effects: its activation (`label: "Activate this card."; resolve:
  [];`), then that effect (Robbin' Goblin). Keep that placeholder: the
  compiler can't tell it apart from a Trap whose first effect is its
  activation (Appropriate). One exception: a Trap whose activation at an
  attack declaration also applies its effect (Fairy Box, rule
  `fairy-box`) leads with that answer, then the placeholder, then its
  `from: field;` effect. (for review, was D112, Milestone 24)
- `summon-procedures` - A card's own Special Summon ("can be Special
  Summoned by ...") is a `summon { label; cost; }` field: from the hand in
  its owner's Main Phase, the cost paid and the card summoned at once,
  properly, with no chain. It may have a `condition:` that holds now (The
  Fiend Megacyber), not an event. (for review, was D88, D133)
- `deck-summon-procedures` - "Must first be Special Summoned (from your
  Deck) by Tributing ..." (Metalzoa, Red-Eyes Black Metal Dragon) is a
  `summon { from: deck; ... }`: in its player's Main Phase, with no
  chain, properly. The player uses it from the monster it Tributes (the
  duel screen offers "Special Summon <card>" on that monster); one Tribute
  each, and the Deck is shuffled after. Prohibition naming it stops it.
  (user: "activate on the Zoa or Red-Eyes Black Dragon")

## 5. Resolution

- `rechecks-on-resolution` - The engine's own check of a target at
  resolution is only that it is still the same card
  (`targets-are-cards`): followed if it moved within the field, lost if
  it left or was turned face-down.
  Anything else (still face-up, ATK still 1000 or more) the script must
  re-check by filtering the target again: Trap Hole's
  `destroy(all(face_up & atk >= 1000, $target.1))`. Compare each card
  with its ygopro script for what it re-checks. (for review, was D75)
- `condition-step-ends-resolution` - A comparison as a `resolve:` step
  (`count(monster, $target.1 | $target.2) == 3`) ends the resolution there
  unless it holds: Two-Pronged Attack destroys nothing unless all 3 targets
  are still there. Not allowed in `cost:`. Inside an `if` branch it still
  ends the whole resolution. (for review, was D75, D99)
- `if-branches` - `if(condition, [yes], [no])` runs one list or the other;
  the second may be left out. No `target` inside a branch (targets are
  picked on activation, before the branch is known). (for review, was D99)
- `slots` - `target(..., N)` fills `$target.N`; an action whose last
  argument is `N` fills `$out.N`. The two numberings are separate, and
  both last for the whole effect, `cost:` to `resolve:`. (user, was D22,
  D24, D25)
- `cards-that-left-still-answer` - For the rest of the step, a card an
  action just took from the field still answers through `$out` for its
  name, tests, ATK as it was there (0 if it was Set), and printed
  `original_atk`/`original_def`: Nobleman of Crossout's `count(flip,
  $out.1) > 0`, Ring of Destruction's `sum(original_atk, $out.1)`. Its
  Level and DEF there answer too (Metamorphosis, Mystik Wok). Any other
  stat of a card that left reads 0: add what a card needs to
  `Op::Sum`/`vm_prop` in `engine/script.rs`. (for review, was D100, D140)
- `slots-follow-their-cards` - A step that takes cards out of a hand,
  Deck, GY or banished pile moves the slots pointing further along it, so
  `$out.2` still names its card. (for review, was D168)
- `arithmetic` - `/` rounds down; dividing by 0 makes 0. (for review, was
  D100)
- `boost-per-card` - A `boost` step's numbers are worked out for each card
  (Limiter Removal doubles each Machine by its own ATK). (for review, was
  D138)

## 6. Triggers and events

- `summon-triggers` - `when(summoned(who, kinds))` answers a summon by
  those players (`$user`, `$opp`, `$user | $opp`) of those kinds. On a Set
  Trap it is answered in the summon's window (Trap Hole); on a face-up
  monster it is a trigger, the summoned monster's own included
  (Mysterious Puppeteer). `$event.card` is the summoned monster. (for
  review, was D48, D142, D228)
- `own-summon-triggers` - `when(summoned(this, kinds))`: this card's own
  summon (Senju, "If this card is Normal Summoned"). (for review, was D128)
- `flip-effects` - "FLIP:" is `when(flipped(this))`. (for review, was D56)
- `attacked-triggers` - `when(attacked(this))` triggers after damage
  calculation, from the field or the GY, while the attacker (`$event.card`)
  is still on the field. (for review, was D69)
- `battle-damage-triggers` - `when(battle_damage(this, $opp))`: this card
  inflicted battle damage, after damage calculation; mandatory unless
  `optional: true`. `battle_damage($user.monster_zone, $opp)` is for any of
  your monsters, on a face-up card (Robbin' Goblin). (for review, was D78,
  D112)
- `sent-to-the-gy` - `when(sent_to_graveyard(this))` is from anywhere
  (hand, Deck, field). `from = field` is from the field only, face-up or
  Set, by any means (Sangan); it triggers once the chain or summon under
  way is done. A Spell/Trap leaving the field counts as sent from the
  field. (for review, was D91, D106, Milestone 25)
- `battled` - `when(battled(this))`: after damage calculation, before the
  battle's destruction; `$event.card` is the other monster (D.D. Warrior
  banishes both). (for review, was D109)
- `destroyed-by-battle` - `when(destroyed_by_battle(this))` triggers in
  the GY (The Unhappy Maiden). `destroyed_by_battle(this)` as a value is
  what this monster destroyed by battle this turn, still in a GY (Sword
  Hunter). (for review, was D110, D173)
- `attack-declared` - `when(attack_declared($opp))` answers an attack
  declaration (Mirror Force); `$event.card` is the attacker. (for review,
  was D111)
- `phase-triggers` - `during($user.standby_phase)` (or `end_phase`,
  `battle_phase_end`) without `speed: quick` is a trigger as that phase
  starts; Spells and Traps on the field get them too. `($user |
  $opp).standby_phase` is each player's. "At the end of the Battle Phase"
  triggers as the Battle Phase is left. (for review, was D81, D134, D172,
  D210)
- `answering-an-activation` - `when(activated($opp))` answers the link
  just activated (Anti Raigeki), `when(card_activated(who))` a Spell/Trap
  Card's activation (Solemn Judgment), `when(would_be_summoned(who))` a
  summon before it succeeds. A summon by an effect's resolution (Monster
  Reborn, Polymerization) is part of that effect and can't be negated.
  (for review, was D85, D96, D97)
- `when-x-happens` - A Set Trap's "When X happens" (damage taken, a card
  sent to the GY, destroyed, a monster Set, a draw, a discard, a return to
  the hand) is answered in a window of its own once the chain is done,
  each player in turn. `$event.card` is the first card it happened to for
  which the `condition:` holds: filter there, not in the event (Michizure's
  `count(monster, $event.card) > 0`). (for review, was D155)
- `destroyed-by-an-effect` - A card is destroyed "by an effect" when an
  effect resolving destroys it; its player is whose effect it was (Gust:
  `by = $opp`). Battle is no effect. A card destroyed because its monster
  was (Spellbinding Circle) counts as destroyed by that effect. (for
  review, was D156)
- `spared-from-the-answered-link` - "Cannot be destroyed by that
  card's effect" (White Hole) protects whatever monsters its player
  controls when the answered link resolves, face-down ones too, not only
  those there as the protecting card resolved. It doesn't target, lasts
  for that link only, and the other player's monsters are destroyed as
  usual: `cannot_be_destroyed_by_answered($user)`. (OCG ruling)
- `draws-together-count-once` - "Each time you draw" is once for cards
  drawn together (Solemn Wishes: Pot of Greed gives 500, not 1000). A draw
  is "outside the Draw Phase" unless it is the Draw Phase's own draw.
  (for review, was D158, D169)
- `set-includes-face-down-summons` - "A monster is Set" includes a
  face-down Special Summon, not a monster turned face-down on the field
  (Shadow of Eyes). (for review, was D159)
- `every-discard-counts` - "Discard" triggers answer every discard from
  the hand: effects, costs, the End Phase hand limit (Magical Thorn,
  Forced Requisition). (for review, was D196, D224)

## 7. Summoning

- `summoned-together` - Monsters one action summons at the same time
  (Multiply's Tokens, Valkyrion's three, a Special Summon of several, the
  Standby Phase returns due together) are one summon, as ygopro's
  `SpecialSummonComplete`: one window for both players, so Torrential
  Tribute answers it once; a card watching summons triggers once (Card of
  Safe Return draws 1, Mysterious Puppeteer gains once); each monster's
  own "when this card is summoned" still triggers for it. A response
  answers the first of them its condition holds for (`$event.card`), and
  "target 1 of them" picks among all of them (`$event.cards`). Summons
  at different chain links stay separate summons. (OCG rulings, ygopro)
- `special-summon-forms` - `special_summon(cards)` summons cards already
  chosen (Monster Reborn's target). `special_summon(filter, count, zones)`
  picks as it resolves (Elegant Egotist). (for review, was D14, D52, D74)
- `summonable` - The `summonable` test: it could be Special Summoned now,
  by this card (not a Fusion Monster never properly summoned; a monster
  only a certain card may summon, when that card asks). (for review, was
  D53, D154)
- `special-only-summons` - `summon_condition: special_only(by = card);` can't
  be Normal Summoned or Set; that card's effect summons it properly, and
  only then can Monster Reborn bring it back. Without `by`, only its own
  `summon` procedure. Ritual Monsters with no effect have it, `by` their
  Ritual Spell. (for review, was D73, D88, D135)
- `fusion-summons` - `fusion_summon()` (Polymerization) uses the engine's
  Fusion choices. A Fusion Monster names its materials, one card each:
  `materials: [a, b];`. Without them it can't be Fusion Summoned. (for
  review, was D60, D65)
- `fusion-substitutes` - `substitute: fusion_material;` lets a card stand
  in for any 1 Fusion Material, from the hand or field; never for both of
  a 2-material Fusion. The player picks it among the offered sets.
  (for review, was D221)
- `extra-deck-without-fusion` - A Fusion Monster Special Summoned from the
  Extra Deck by anything but a Fusion Summon (Cyber-Stein) isn't properly
  summoned: it can't be revived from the GY later. (for review, was D222)
- `ritual-summons` - `ritual_summon(monster)`: activatable while that
  monster is in the hand, monsters in the hand or on the field (not Tokens)
  can make its Level, and a Monster Zone is free (not even when a field
  Tribute would free one: the user's call). Tributes are one pick as it
  resolves, offering only monsters that still leave a finishing set (the
  Levels make the Level or more, none more than needed); then the
  confirm, then the position. (user and for review, was D104)
- `summoned-by` - `summoned_by` is the card whose effect Special Summoned
  the monster, kept while it stays on the field (`summoned_by ==
  monster_reborn`; 0 for anything else). (for review, was D216)
- `toon-rules` - A Toon is a summon procedure needing a face-up Toon World
  in its controller's Spell & Trap Zones, plus `toon(toon_world)`. It may
  attack directly unless the opponent has a face-up Toon; then only Toons.
  It is destroyed only when a face-up Toon World on the field is
  destroyed, not when Toon World leaves otherwise. (for review, was D190,
  D191)
- `summon-conditions` - A card's `summon_condition:` is checked by every
  summon of it, by any card. `not_from_graveyard`: no card Special Summons
  it from the GY (Dark Ruler Ha Des). `tribute_from_graveyard(DRAGON)`: a
  card that Special Summons it from the GY also Tributes 1 Dragon its
  summoner controls as it resolves, the player picking; with none, the
  card can't be activated for it (Tyrant Dragon; ygopro c94568601).
  `no_normal_summon_while_controlling`: no Normal Summon while its
  controller controls a monster; a Set still can (Cave Dragon).
  `materials_only`: no substitute material (Dark Balter the Terrible).
  (card text, for review)
- `tribute-zone` - A Tribute Summoned or Set monster goes to the Monster
  Zone of the first monster Tributed for it, in the order the player picks
  them. An opponent's monster (Soul Exchange) has no zone to give: the next
  Tribute's, or else the first free zone. `NormalSummon { tributes }` is
  legal in any order. (user)
- `trap-monsters` - A Trap that Special Summons itself as a monster
  (Embodiment of Apophis) is a Normal Monster with the given Type,
  Attribute, Level, ATK and DEF while on the field, and still a Trap Card:
  monster effects, battle and "monster" filters see it as a monster, and
  cards that count Traps (Emergency Provisions) see it too. Off the field
  it is only a Trap. (official rulings, for review)

## 8. Lasting effects

- `lasting-cards` - `lasts: end_phases(3, $opp);` keeps a Spell on the
  field till that player's 3rd End Phase; `continuous: [ ... ]` holds its
  effects while it is face-up (Swords of Revealing Light). End Phases are
  counted from the turn after. (for review, was D55, D70)
- `continuous-filters` - A `continuous:` filter is run on each face-up
  monster on the field: `boost(race == A | race == B, atk, def)`,
  `cannot_attack(level >= 4)`. A `boost` filter can't read ATK or DEF (it
  would read itself). (for review, was D61, D93, D126)
- `negation` - A negated card is negated everywhere at once: its lasting
  effects stop, its triggers don't start, its effects on the field can't
  be activated, and a Spell/Trap that resolves negated does nothing. A
  Spell in the hand under Imperial Order can still be activated; it
  resolves negated. A negating card is never negated by its own rule (Royal
  Decree needs no `!this_card`); two Royal Decrees negate each other. (for
  review, was D162, D219)
- `equips-and-links` - An Equip Card and a link both tie a card to a
  monster (`equipped_to`). `equip`/`link` take `control = true` (Snatch
  Steal), `destroy_when = leaves` (Call of the Haunted) or `destroy_when =
  destroyed` (Premature Burial). A monster's destruction destroys the
  Spells/Traps linked to it. `equipped` and `linked` mean the same in
  `continuous:`. (for review, was D136, D137)
- `face-down-is-a-new-card` - A monster turned face-down is a new card to
  whatever was tied to it. Its Equip Cards let go first, then are
  destroyed: Snatch Steal's monster goes back to its owner, Premature
  Burial's stays. A linked card stays on the field linked to nothing (Call
  of the Haunted leaving later doesn't destroy the monster). (user, was
  D151)
- `rule-sends-to-the-gy` - `send_to_graveyard(filter)` in `continuous:`
  sends the monsters it holds for to the GY whenever the rules are checked,
  while the card is face-up and not negated. Sent, not destroyed. (for
  review, was D217)
- `cold-wave` - Cold Wave stops both players activating or Setting
  Spell/Trap Cards until the user's next turn; effects of face-up ones
  still work. (for review, was D165)
- `revealed-hands` - A hand kept revealed is a lasting effect the UI
  shows. (for review, was D170)
- `types-changed-on-the-field-only` - DNA Surgery's Type applies to
  face-up monsters on the field only. (for review, was D177)
- `unaffected-by-spells` - "Unaffected by Spells" hides the monster from a
  Spell's targets, picks and "all", and drops Equip and Field Spells'
  changes to it. A Trap's or monster's effect still sees it. (for review,
  was D178)

## 9. Battle

- `damage-calculation-effects` - `during($opp.damage_calculation)` with
  `speed: quick;` is usable only in damage calculation, and in damage
  calculation only such effects are (Sanga). `set_atk(cards, n, until =
  damage_calculation)` lasts for it. (for review, was D81, D82)
- `kuriboh-is-offered-only-when-it-matters` - `takes_battle_damage(p)`: the
  battle being fought would deal that player damage, as things stand.
  (for review, was D108)
- `attack-costs` - `attack_cost(this, n)` pays `n` LP as it declares an
  attack; it can't attack without it (Dark Elf). (for review, was D114,
  D127, D145)
- `ending-the-battle-phase` - `end_battle_phase()`: no more attacks that
  turn, on to Main Phase 2 once the chain is done. (for review, was D110)
- `damage-calculation-boosts` - "During damage calculation only" stat
  changes from a monster's own effect (The Hunter with 7 Weapons, Cipher
  Soldier) are a trigger at the start of damage calculation, resolved
  before either player's damage calculation window; the boost is added on
  top of any value set for that damage calculation (Fairy Box's 0 ATK
  becomes 1000 for The Hunter) and ends with it. (Fairy Box ruling, for
  review)
- `negated-in-the-graveyard` - A monster destroyed by battle with a
  monster a `negate_battle_destroyed` rule holds for has its effects
  negated from the moment it is destroyed: its FLIP effect doesn't
  activate, and its GY effects (Sangan) are negated there too, as long as
  it stays in the GY. The rule's filter is tested on the monster that
  destroyed it (Dark Ruler Ha Des: a face-up Fiend its controller
  controls; Twin-Headed Wolf: itself, a FLIP monster destroyed, with
  another face-up Fiend). (OCG rulings, for review)
- `negate-targeting-effects` - Freed the Matchless General (Spells) and
  Tyrant Dragon (Traps): an effect of that card type that targets the
  protected card is negated as it resolves and its card destroyed, with
  no chain. A Continuous Spell/Trap still targeting it on the field (a
  `link` such as Spellbinding Circle, or a card bound to it) is destroyed
  as soon as rules are checked, even one already there when the
  protection began; a plain Equip Spell's effect has resolved already and
  stays. (OCG rulings, for review)
- `tyrant-dragon-second-attack` - Tyrant Dragon's second attack exists
  only while the opponent controls a monster, and it is never a direct
  attack. (card text, for review)
- `gray-wing` - "During your Main Phase 1" is a turn in which its
  controller hasn't conducted a Battle Phase yet (`!had_battle_phase`).
  (card text, for review)
- `battle-step-window` - After an attack is declared, the attacking
  player also gets a window in the Battle Step, after the opponent's, if
  they have something to use there (Spirit Ryu). (game rule)

## 10. Moving cards and ownership

- `cards-go-to-their-owner` - A card leaving the field goes to its owner's
  GY, hand, Deck or banishment, whoever controls it. (for review, was D84,
  Milestone 25)
- `take-control-until-end-phase` - `take_control(cards, until =
  end_phase)` moves the monster to your free zone (none: nothing happens)
  with its equips; it goes back in this turn's End Phase (no zone: to its
  owner's GY). (for review, was D84)
- `cards-in-the-other-players-deck` - A card in another player's Deck or
  hand keeps its owner (Parasite Paracide, Graverobber's Spell). (for
  review, was D195)
- `monsters-as-equip-cards` - A monster equipped as a card goes to the
  equipping monster's controller's Spell & Trap Zone (none: its owner's
  GY), keeps its owner, and is an Equip Card. (for review, was D174)
- `deck-placement` - `to_deck_top` puts a card on its owner's Deck (an
  Extra Deck monster goes back there); `to_deck` shuffles it in. (for
  review, was D119, D132)
- `monsters-cant-equip-from-the-hand-without-a-place` - A monster equipping
  from the hand that can't (its monster gone, face-down or no longer
  yours, or no zone) goes to the GY. (for review, was D76)

## 11. Rulings for particular cards

Alphabetical.

- `amphibious-bugroth` - See `database-names`.
- `anti-spell-fragrance` - `continuous: [ set_spells_first() ]`. While it is
  face-up, a Spell Card (either player's) is activated only Set, and only
  once a turn of its controller's has begun since it was Set ("until their
  next turn after Setting them"). Then it is free, in either player's
  turn: a Quick-Play Spell Set in your turn can't answer in your
  opponent's next turn, but can from your next turn on. This holds for a
  Spell Set before it came face-up. Never from the hand. ygopro frees a
  Quick-Play the turn after it was Set, and limits only
  Spells Set while it is face-up; the text wins. (user)
- `safe-return-timing` - Card of Safe Return: `when(summoned_from_graveyard($user))`,
  an optional trigger of the face-up Spell, for a monster Special
  Summoned from its controller's GY by anyone's card. "When": a summon
  made while the chain still has links to resolve misses it (the summon
  wasn't the last thing to happen); a negated summon draws nothing. Not in
  the Damage Step. (OCG rulings)
- `fairy-box` - Its coin comes with the activation when it is activated
  at an opponent's attack declaration: one chain link (the OCG ruling), so
  the first effect is the Set card's answer to `attack_declared($opp)`.
  Activated any other time, it only goes face-up (`resolve: [];`). Face-up,
  `from: field;` makes each later attack declaration of the opponent's a
  trigger of the card (no target). The coin is the Fairy Box player's
  call; right, the attacker's ATK becomes 0 until the end of the Battle
  Phase (`until = battle_phase_end`). The 500 LP at each of its
  controller's Standby Phases is `either(pay_lp, destroy(this))`. (OCG
  rulings)
- `gains-burn-at-once` - Fire Princess: a lasting effect (`gain_damage(500)`),
  not a trigger: each gain of LP, however much, deals the opponent 500 at
  once, with no chain. (OCG rulings)
- `last-will` - Its activation only grants the summon (`grant_this_turn()`;
  no condition, so it may come before or after the monster goes). The
  summon is `from: granted;`: once, in the same turn, whenever its player
  acts freely in their turn (not during an attack: the Damage Step, or a
  chain), from the card wherever it is then, with no chain, and only if a
  monster on their field went to their GY this turn
  (`monster_sent_to_graveyard($user)`: destroyed, Tributed or sent; not a
  Token). The monster is any with 1500 or less ATK in the Deck that can
  be Special Summoned (`summonable`), in the position its player picks;
  then the Deck is shuffled. Two copies, two summons; Imperial Order
  after it resolves doesn't stop it. Its player is never made to use it.
  (rulings)
- `lord-of-d` - `cannot_be_targeted(monster & face_up & race == DRAGON)`:
  no card effect of either player's can choose a face-up Dragon in a
  Monster Zone as a target (`target(...)`, so Equip Spells too). It
  doesn't stop what doesn't target (Dark Hole, Bottomless Trap Hole,
  Tributes, `select`), and a target chosen before Lord of D. was face-up
  stays chosen. Face-down or negated, it does nothing. (rulings)
- `mask-of-dispel` - `link($target.1, destroyed_with = leaves)` to the
  face-up Spell targeted as it is activated; the damage goes to that
  Spell's controller at each of the Mask's controller's Standby Phases
  (`this.linked.controller`). The Mask is destroyed when the Spell leaves
  the field; the Mask leaving lets go of nothing.
- `mask-of-restrict` - `no_tributes()`: while it is face-up, nobody
  Tributes for anything: Tribute Summons and Sets, costs (Multiply), card
  effects, Ritual Summons, Panther Warrior's attack. Chained to a Ritual
  Spell, the Ritual Spell Tributes nothing; a cost Tributed before it was
  face-up stays paid. (OCG rulings)
- `mesmeric-control` - `no_position_changes($opp)`: a lock on the player
  for their next turn only (not the rest of this one, if it is theirs),
  not on the monsters there when it was activated, so monsters that
  arrive later are covered. It stops their controller changing positions
  and Flip Summoning (as `relinquished-and-thousand-eyes-restrict`); card
  effects still change them. (for review)
- `ring-of-destruction` - Its current text, not the 2000 printing (user).
  "During your opponent's turn" is `turn_of($opp)`. The target's ATK
  against their LP is checked on activation only (as ygopro and the OCG
  ruling): on resolution it needs only to be still there and face-up. The
  damage is the destroyed monster's printed ATK (`sum(original_atk,
  $out.1)`), to you, then the same to the opponent; if the first ends the
  duel, the second isn't dealt. `limit: once_per_turn_by_name` is per
  player. A target taken over by Enemy Controller before resolution is
  still destroyed (`targets-are-cards`). (for review)
- `shield-and-sword` - Swaps original ATK and DEF till the turn ends;
  changes on top apply to the swapped values. (for review, was D118)
- `shift-and-fairys-hand-mirror` - They target at activation, from the
  appropriate targets only, and re-check on resolution: Shift's new
  monster must be one the attacker could attack now; a retarget must be
  one the effect could target now. Shift answers Spell/Trap activations
  and attacks, not monster effects. The attack goes on with no replay.
  (for review, was D185, D186, D202)
- `solemn-wishes` - See `draws-together-count-once`.
- `tailor-of-the-fickle` - The new monster must be one the Equip Card
  could be equipped to now (its own target). A monster that is an Equip
  Card can't be moved. Moving an equip moves its tie (Snatch Steal gives
  its monster back and takes the new one). To confirm with the user.
  (for review, was D187, D201)
- `the-immortal-of-thunder` - Loses 5000 LP (`lose_lp`) only once its FLIP
  effect has resolved (`mark`). (for review, was D113, D117)
- `windstorm-of-etaqua` - Every face-up monster the opponent controls goes
  to the other position (`change_position(all(face_up, $opp.monster_zone),
  position = other)`); Set monsters are left alone. It isn't offered with
  none (`requirements`, which now covers a `change_position(all(...))`
  that nothing needs to happen before). (for review)
- `weather-report` - The second Battle Phase comes right after the first.
  (for review, was D194)
- `declarations` - `declare(...)` is its own prompt: Types and Attributes
  as an icon grid, a card's options as buttons, a card name through the
  card search. The card keeps what was declared (`declared()`). (for
  review, was D176, D198)
- `soul-exchange` - "You cannot conduct your Battle Phase" is an oath in
  its `cost:` (`no_battle_phase($user)`): a negated activation lifts it, a
  negated effect (Imperial Order) doesn't. `!had_battle_phase($user)`: not
  once past Main Phase 1. `tribute_as_own($target.1)`: that monster may be
  Tributed this turn as the user's own for a Tribute Summon or Set, a cost
  or an effect, and for a Ritual Summon only face-up; it needs no free zone
  of the user's for a cost. Whenever the user Tributes, the target must be
  among the Tributes. Under Mask of Restrict (rule `mask-of-restrict`) it
  can't be Tributed, and the Battle Phase is still given up. (OCG rulings)
- `the-flute-of-summoning-dragon` - "Lord of D." face-up on the field,
  either side's, to activate and again to resolve (`if(on_field(...))`);
  1 or 2 Dragons from the hand, the player's pick (`up_to = true`), with
  no Tribute whatever their Level; it needs at least 1 to activate.
  (rulings)
- `tornado-wall` - Activated only while "Umi" is face-up (`condition:
  [ on_field(name == umi) ]`). While it is, its controller takes no
  battle damage from the opponent's attacking monsters
  (`no_damage_from_attacks`); their monsters still take theirs, and it
  targets nothing. Without "Umi" it is destroyed as rules are checked
  (`destroy_unless`). (OCG rulings)
- `waboku` - Two steps for the rest of the turn, in either player's turn
  (not in the Damage Step): `no_battle_damage($user, until = end_of_turn)`
  (no battle damage to its player from any battle, so from the
  opponent's monsters) and `cannot_be_destroyed_by_battle($user, until =
  end_of_turn)` (each monster its player controls in a battle then,
  summoned later too). It targets nothing; the opponent's monsters are
  still destroyed by battle as usual (two equal monsters: only theirs).
  (OCG rulings)
- `wall-of-illusion` - `when(attacked(this))`, mandatory, from the field
  or the GY. The attacker goes back to its owner's hand if it is still on
  the field and wasn't destroyed by that battle (`all(on_field &
  !battle_destroyed, $event.card)`): Wall of Illusion in Attack Position
  destroying it leaves it destroyed; Wall of Illusion destroyed by it
  still returns it. (rulings)
- `archfiend-of-gilfer` - Sent to the GY from anywhere, optional. It
  targets a face-up monster on either side and becomes an Equip Card in
  its user's Spell & Trap Zone (none free: it stays in the GY); the 500
  ATK loss lasts while it stays equipped. (for review)
- `copycat` - Summoned any way, mandatory; it targets a face-up monster
  of the opponent's. As it resolves, both must still be face-up. Its ATK
  and DEF become the target's original ATK and DEF and override every
  other change while it stays face-up; negating Copycat ends that for
  good. (for review, ygopro c26376390)
- `goblin-fan` - A rule while it is face-up, with no chain: a Level 2 or
  lower monster Flip Summoned is destroyed at once by Goblin Fan's
  controller, before its FLIP and "when Flip Summoned" effects start (so
  they never do). A monster Flip Summoned as Goblin Fan is activated stays
  on the field. (for review)
- `insect-queen` - It counts every face-up Insect on the field, itself
  included. To declare an attack it Tributes 1 other monster its
  controller controls (`attack_tribute`, as Panther Warrior; ygopro
  c91512835). In either player's End Phase, once, if it destroyed a
  monster by battle that turn and is still on the field: 1 Insect Monster
  Token, mandatory. (for review)
- `makiu` - It targets a face-up "Summoned Skull" or Thunder monster in
  the user's Monster Zone and destroys every monster of the opponent's,
  face-down too, whose DEF is at most that monster's ATK as it resolves.
  Not activated after the user's Battle Phase; activating it gives up
  their Battle Phase, an oath as Soul Exchange's (rule `soul-exchange`).
  (for review)
- `perfectly-ultimate-great-moth` - Its summon procedure from the hand
  Tributes a face-up "Petit Moth" that has been equipped with "Cocoon of
  Evolution" for 6 or more of its controller's turns, counted as Great
  Moth's 4. (for review)
- `scapegoat` - A Quick-Play: only with 4 free Monster Zones and nothing
  Summoned by its user that turn. Activating it stops the user Summoning
  for the rest of the turn (Normal Sets are still allowed); the Sheep
  Tokens are its own summon and can't be Tributed for a Tribute Summon.
  (for review)
- `shadow-spell` - A Continuous Trap linked to a face-up monster of the
  opponent's: while it is linked, that monster loses 700 ATK and can't
  attack or change its battle position; this card is destroyed when the
  monster leaves the field. (for review)
- `sinister-serpent` - A trigger in the GY in its owner's Standby Phase,
  optional, once per turn by name. The banish is scheduled first, so it
  happens even if the return fails. At the start of the opponent's next
  End Phase, its user banishes 1 "Sinister Serpent" of their pick from
  their GY, with no chain; if there is none, nothing happens. (for
  review, ygopro c8131171)
- `total-defense-shogun` - Normal or Flip Summoned in Attack Position, it
  changes to Defense Position (mandatory, no target); Special Summoned,
  it doesn't. In face-up Defense Position it can attack, with its ATK for
  damage calculation, and it stays in Defense Position. (for review)
- `time-machine` - It answers a monster destroyed by battle and sent to
  the GY, when the battle destroyed only that one, either player's (a
  Set Trap, in the window after the Damage Step); not a target. The
  monster comes back to the field it was on, in the battle position it
  had as it was destroyed, face-down too (the user's call; ygopro's
  `GetPreviousPosition`). (user, for review)
- `kunai-with-chain` - "Activate 1 or both": its first target is the mode.
  The opponent's attacking monster, in Attack Position, can be picked only
  while that attack is on (the Battle Step after its declaration); with no
  attack, only the equip mode is offered (user). Picking the attacker, the
  player is asked whether to also equip, to a face-up monster they
  control. As it resolves, the attacker, still attacking face-up in Attack
  Position, goes to Defense Position (no replay); the monster, still
  face-up and theirs, is equipped (+500 ATK). Neither done, it goes to the
  GY. (user, for review)
- `metalmorph` - An Equip Trap for a face-up monster on either field, +300
  ATK/DEF. When its monster attacks a monster, it gains half that
  monster's ATK, rounded up, in damage calculation only; each copy adds
  its own, face-down targets too. Reverse Trap turns both into losses (the
  current OCG ruling). Like every Trap here, it isn't activated during the
  Damage Step. (for review, ygopro c68540058)
- `crush-card-virus` - Its cost Tributes a DARK monster with 1000 or less
  ATK, face-down too. It can be activated only if the look can find
  something: a card in the opponent's hand they can't already see, or a
  monster there with 1500 or more ATK (a hand shown by The Eye of Truth),
  or a monster of theirs face-down or with 1500 or more ATK. Resolving:
  the opponent takes no damage through the end of the next turn, even if
  nothing is destroyed; the user looks at the hand and monsters and
  destroys those with 1500 or more ATK at once; only if any were
  destroyed, the opponent may destroy up to 3 such monsters from their
  Deck (asked, then picks), and the Deck is shuffled. (OCG rulings, for
  review)
- `blast-sphere` - Flipped face-up by an opponent's attack, before damage
  calculation, its mandatory effect equips it to the attacker (in its
  controller's Spell & Trap Zone); no damage calculation follows. If the
  attacker has left or is face-down, or no zone is free, it is destroyed
  instead. At the opponent's next Standby Phase (the first Standby Phase
  of its monster's controller after it was equipped) it destroys its
  monster, still face-up, and deals the opponent the ATK it had on the
  field; if the monster isn't destroyed, Blast Sphere is destroyed
  instead and nothing is dealt. (user's text, ygopro c26302522, for
  review)
- `affects-one-player` - A Spell Card "that targets 1 player" (Mystical
  Refpanel) is one whose effect gives LP, deals damage, draws or
  discards, names only one of `$user` and `$opp`, and targets no card:
  Hinotama, Pot of Greed, Dian Keto, Delinquent Duo; not Card
  Destruction, Raigeki or Harpie's Feather Duster. Refpanel answers its
  activation only (not a face-up Spell's effect), and the whole effect
  resolves for the other player, `$user` and `$opp` swapped (Allure of
  Darkness: they draw, then banish or discard). (OCG rulings, for review)
- `ancient-lamp` - Its summon is an ignition effect, face-up as it is used
  and as it resolves. Flipped face-up by an opponent's attack, before
  damage calculation, it can target another monster of the attacker's
  controller's: the attacker battles that one instead and damage
  calculation goes on (Ancient Lamp stays face-up and out of it). The
  battle damage, either way, is that controller's; a monster can't be
  "the opponent's" there, so Tornado Wall doesn't spare it. (OCG rulings,
  ygopro c54912977, for review)
- `always-treated-as` - "(This card's name is always treated as "X".)"
  makes the card's name X, for deck building and in the duel, and
  nothing else: it keeps its own effects, stats and art. Every card that
  names X works with it (A Legendary Ocean is "Umi" to cards that need
  Umi; Cyber Harpie Lady is "Harpie Lady" to Harpie Lady Sisters, Elegant
  Egotist and Fusion Materials), and so does every rule by name (once per
  turn by name, Prohibition's declared name). It shares X's copy limit: 3
  in all of A Legendary Ocean and Umi together. "(This card is always
  treated as an "X" card.)" is an archetype: searches for "X" cards
  include it, and its name is still its own. (user)
- `swift-gaia` - Swift Gaia the Fierce Knight's tribute-free summon is a
  Normal Summon only, never a Set, and only while it is the sole card in
  the hand. (card text, for review)
- `jowgen` - "Special Summoned monsters" includes face-down ones (a
  Special Summoned monster turned face-down still is). The discard is a
  random card from the hand, as the cost. (ygopro c41855169, for review)
- `kycoo` - Kycoo's lock stops the opponent banishing from either GY, as
  a cost, an effect or a summon procedure (Spirit of Flames, Dark
  Necrofear). Its optional trigger targets up to 2 in the opponent's GY.
  (ygopro c88240808, for review)
- `bazoo-and-phantom` - Bazoo the Soul-Eater's gain lasts till the end of
  the opponent's next turn, from the cards banished as its cost. Deal of
  Phantom counts the monsters in the GY as it activates (a `keep` cost),
  not as it resolves. (ygopro c40133511 / c69122763, for review)
- `dark-necrofear` - "Destroyed by your opponent" is: destroyed in battle
  with the opponent's monster, or by a card effect the opponent controls,
  from its owner's Monster Zone, this turn. At that End Phase (either
  player's) it targets 1 face-up monster the opponent controls and equips
  to it; its user controls that monster while it is equipped this way.
  (ygopro c31829185, for review)
- `gilasaurus` - When it is Special Summoned by its own effect, its
  opponent may Special Summon 1 monster from their own GY to their own
  field; they decide. (card text, for review)
- `dreamsprite` - It answers its opponent's attack on itself, face-up or
  face-down, by moving the attack to another monster its controller
  controls. (ygopro c8687195, for review)
- `zombyra` - Each monster it destroys by battle takes 200 ATK from it for
  as long as it stays face-up on the field. (card text, for review)
- `maryokutai` - It answers a Spell Card's activation by the opponent in
  the opponent's turn; Tributing itself is the cost. (ygopro c71466592,
  for review)
- `last-warrior` - When Fusion Summoned it destroys every other monster
  on the field; while it is face-up neither player can Normal, Flip or
  Special Summon, but Sets still can. (ygopro c86099788, for review)
- `collected-power` - Every Equip Card on the field moves to the target;
  one that can't legally equip it is destroyed, and if the target is gone
  as it resolves, all of them stay where they are. (ygopro c7565547, for
  review)
- `dark-spirit-of-the-silent` - The other monster (Defense Position ones
  are changed to Attack Position first) becomes the attacker and the
  attack target stays. A monster that has already attacked this turn can
  still be chosen. (ygopro c93599951, for review)
- `skull-lair` - As its cost its user banishes exactly as many monsters
  from their GY as the Level of a face-up monster on the field (the count
  picked is the number ygopro announces), then it destroys 1 face-up
  monster with that Level. Once per chain. (ygopro c6733059, for review)
- `destruction-punch` - When the opponent's attacking monster has less
  ATK than the Defense Position monster's DEF in damage calculation, it
  is destroyed at the end of the Damage Step. (ygopro c5616412, for
  review)
- `destiny-board` - At each opponent End Phase, its controller places the
  next Spirit Message (I, N, A, L in order) face-up from their hand or
  Deck. The Board and the Messages are one group: if one leaves the
  field, the rest are sent to the GY. Its controller wins once the Board
  and all four Messages are face-up on their field. A Spirit Message
  can't be activated or Set on its own. (OCG rulings, for review)
- `de-fusion` - The Fusion Monster returns to the Extra Deck; its
  materials are Special Summoned only if all of them are still in the GY
  and there are enough Monster Zones, and the user decides. (OCG
  rulings, for review)
- `fusion-gate` - Its effect is a chain link: the turn player uses it in
  their own Main Phase, whoever controls Fusion Gate, banishing the
  materials from their hand or field. The Fusion Monster is properly
  Fusion Summoned. (TCG Judge Program ruling, for review)
- `ekibyo-drakmord` - The equipped monster can't attack. At the end of the
  equipped monster's controller's second End Phase since it was equipped
  (the activation turn counts if it is theirs, as ygopro), that monster is
  destroyed and Ekibyo returns to its owner's hand. (ygopro c69954399,
  for review)
- `spirit-elimination` - For the rest of the turn, every banish of
  monsters from a GY by its user (cost, effect or summon procedure) takes
  the same number of monsters from that user's field instead, meeting the
  same conditions (Dark Necrofear: 3 Fiends on the field). It does not
  touch the opponent's banishing. A targeted banish (Kycoo) targets the
  user's monsters instead. (OCG rulings, for review)
- `spiritualism` - A card that negates (Magic Jammer) can still be
  chained to Spiritualism; it negates nothing. (no ruling either way, for
  review)
- `bait-doll` - It targets 1 Set card in either player's Spell & Trap
  Zone. A Trap that could be activated now (free-chain, Set before this
  turn, with targets to choose, cost payable) is activated by its
  controller, who chooses its targets; no one may chain to it and it
  resolves right after Bait Doll, which is shuffled into the Deck first. A
  Trap that can't be activated is destroyed face-down; any other card
  stays Set. (OCG rulings, ygopro c7165085, for review)
- `mask-of-remnants` - Its activation shuffles itself into the Deck. Its
  control effect is Masked Beast Des Gardius's: Des Gardius equips it from
  the Deck (`equip_monster(..., control = true)`), and its user controls
  the equipped monster while it is equipped. (card text, for review)
- `des-gardius` - Its summon Tributes Grand Tiki Elder or Melchid the
  Four-Face Beast first, then any 1 other monster. When it is sent from
  the field to the GY, its trigger targets 1 face-up monster the opponent
  controls and equips The Mask of Remnants from its controller's Deck to
  it (no target: no activation; no Mask in the Deck: nothing). (card
  text, ygopro c48948935, for review)
- `possessed-dark-soul` - Tributed as a cost, it takes control of every
  face-up Level 3 or lower monster the opponent controls, for good.
  (card text, for review)
- `skull-knight-2` - It triggers when Tributed for the Tribute Summon or
  Set of a Fiend; the summon must succeed. A Set Fiend counts by its own
  Type. It Special Summons 1 "Skull Knight #2" from the Deck. (OCG
  rulings, for review)
- `bark-of-dark-ruler` - Activated in damage calculation (its Damage Step
  window) while a Fiend its user controls battles: the user declares an
  amount in multiples of 100, from 100 up to the first multiple at or
  above the higher of the opponent's battling monster's ATK and DEF, and no more than their LP, and pays it as the
  cost; that monster loses that much ATK and DEF until the end of the
  turn. (OCG rulings, for review)
- `fatal-abacus` - Each monster sent from a Monster Zone to a GY costs
  its owner 500 LP, whatever sent it. Two Fatal Abacus deal 500 each, and
  Skull Invitation copies now add up the same way. (card text, for
  review)
- `life-absorbing-machine` - In its controller's Standby Phase they gain
  half of each LP cost they paid during their own previous turn, each
  rounded up, added together. Costs only, not damage or lost LP. (OCG
  rulings, for review)
- `puppet-magic` - The Puppet Magic of Dark Ruler banishes monsters its
  user controls whose Levels add up to exactly the target's Level;
  face-down monsters may be banished, by their Levels (an earlier
  official ruling). (OCG rulings, for review)
- `soul-demolition` - Its user pays 500 LP and targets 1 monster in the
  opponent's GY; the opponent then targets 1 monster in the user's GY, as
  the card's second target, at activation. Both are banished. It is
  activated only while its user controls a face-up Fiend. (OCG rulings,
  for review)
- `double-snare` - "A card that has an effect that negates Traps" is a
  list of names: Jinzo, Royal Decree, Tyrant Dragon, Fiend Skull Dragon,
  The Dragon's Bead and Sorcerer of Dark Magic. (official list, for
  review)
- `freed-draw` - Freed the Matchless General's effect is offered in its
  controller's Draw Phase before the normal draw; once activated, the
  draw is given up even if the effect is negated. With two Freeds only the
  first to resolve searches. (OCG rulings, for review)
- `super-rejuvenation` - Activated in the End Phase, it draws as soon as
  the chain has resolved; activated earlier, at the start of this turn's
  End Phase. It counts Dragons discarded from the hand or Tributed this
  turn by any means, before or after it was activated. (OCG rulings, for
  review)
- `emergency-provisions` - It sends any number of its user's other
  Spell/Trap Cards on the field, including a Trap Monster (Embodiment of
  Apophis) and a monster used as an Equip Card. (OCG rulings, for review)
- `array-of-revealing-light` - The Type is declared as the card is
  activated (a cost), not as it resolves. (OCG rulings, for review)
- `stamping-destruction` - The 500 damage goes to the destroyed card's
  controller at the time it was destroyed. (card text, for review)
- `spear-dragon` - It changes to Defense Position at the end of the
  Damage Step if it attacked and is still on the field. (card text, for
  review)
- `rigorous-reaver` - When flipped by an attack, each player discards 1
  card of their own choice; a player with no hand discards nothing.
  (card text, for review)
- `virus-cannon` - The opponent chooses which Spells to send from their
  Deck, as many as monsters were Tributed. (OCG ruling, for review)
- `amazoness-chain-master` - Its trigger needs the opponent to have a
  card in hand: the user looks at the hand and takes 1 monster from it, if
  there is one. (OCG ruling, for review)
- `necrovalley` - While it is face-up no card is banished from a GY (an
  effect that only does that can't be activated; one that targets cards in
  several places doesn't offer the GY's), and an effect that would move a
  card in a GY is activated and then negated: Monster Reborn, Sinister
  Serpent, Premature Burial, Exchange of the Spirit. Whether it "would" is worked out as it
  resolves, from what it is about to do; an effect that can use another
  place instead (hand, Deck, field) uses that and isn't negated. A card
  that names an exception isn't touched: Rite of Spirit, and Mystical
  Knight of Jackal's return to the Deck. Costs aren't effects. (OCG
  rulings, for review)
- `gravekeepers-chief` - Its controller's GY is unaffected by any
  Necrovalley, for effects of either player. A second face-up "Gravekeeper's Chief" can't be Summoned; one turned
  face-up otherwise is destroyed, the one there first stays. Its second
  effect needs a Tribute Summon, not a Set. (OCG rulings, for review)
- `gravekeepers-watcher` - It answers a Spell/Trap Card or a monster's
  effect whose resolution would surely make the opponent discard, but not
  the effect of a Continuous, Field or Equip card. (OCG rulings, for
  review)
- `would-damage` - "Would inflict damage" (Barrel Behind the Door, Trap of
  Board Eraser, Spell of Pain) and "would discard" (Gravekeeper's Watcher)
  hold when every way the answered link could resolve does it, whatever is
  asked, tossed or rolled. The two Traps don't answer the effect of a
  Continuous, Field or Equip card; Spell of Pain, whose text says "a card
  or effect", does. Only the damage to the user is changed: with Barrel
  Behind the Door the opponent takes both halves of Tremendous Fire.
  (OCG rulings, for review)
- `helpoemer` - At the end of each Battle Phase of its controller's
  opponent while it is in the GY because battle destroyed it. No Battle
  Phase, no effect. Several Helpoemers each discard 1. It is never Special
  Summoned from the GY, however it got there. (OCG rulings, for review)
- `gravekeepers-vassal` - Its battle damage is effect damage: Dark Room of
  Nightmare answers it, and what stops or answers battle damage doesn't.
  (card text, for review)
- `gravekeepers-assailant` - Its trigger is its attack declaration, with a
  face-up Necrovalley on either side. (card text, for review)
- `charm-of-shabti` - It protects whatever "Gravekeeper's" monsters its
  user controls until the end of the turn, those that come later too;
  battle damage is still dealt. (card text, for review)
- `cobra-jar` - The Token's player chooses its position. When battle
  destroys the Token, the 500 damage goes at once, with no chain, to the
  opponent of the player who controlled it. (card text, for review)
- `spirit-reaper` - A face-up Spirit Reaper that was targeted is destroyed
  once that effect has resolved, if still face-up; not if the activation
  was negated. A card that keeps targeting it (an Equip Spell, Call of the
  Haunted) destroys it too. In damage calculation it goes at the end of the
  Damage Step. Its discard needs a direct attack. (OCG rulings, for
  review)
- `lava-golem` - It Tributes any 2 monsters the opponent controls,
  face-down too, and needs a zone there once they are gone. Its summoner
  can't have Normal Summoned or Set that turn and can't after. The 1000
  damage is to its controller. (card text, for review)
- `reasoning` - Level 1 to 12 is declared by the opponent, then cards are
  excavated down to the first monster that can be Normal Summoned or Set.
  Nothing is excavated if its player can't Special Summon then. A monster
  that can't be Special Summoned goes to the GY with the rest. (OCG
  rulings, for review)
- `dark-room` - Each time the opponent takes effect damage, from either
  player's card, a link of 300; never from a Dark Room of Nightmare, its
  own or another. (OCG rulings, for review)
- `different-dimension-capsule` - The card is banished face-down: only its
  owner may look at it. The Capsule stays on the field, counts its
  controller's Standby Phases from the next one, and in the 2nd is
  destroyed; only if that destroys it does the card go to the hand. Gone
  earlier, the card stays banished. (OCG rulings, for review)
- `buster-rancher` - The 2500 is for damage calculation only and doesn't
  count for its own "more than 1000 ATK". (OCG rulings, for review)
- `dark-snake-syndrome` - 200, 400, 800, ... by how many of its
  controller's Standby Phases it has been face-up for, its effects negated
  or not. (for review)
- `metamorphosis` - The Level is the one the monster had on the field. It
  isn't a Fusion Summon: a Fusion Monster that must be Fusion Summoned or
  has its own procedure isn't offered. It works with a full field. (OCG
  rulings, for review)
- `question` - The opponent can't look at that GY while they name the
  monster nearest its bottom; any Monster Card's name may be declared.
  (card text, for review)
- `reversal-quiz` - It needs another card in the hand or on the field to
  send, and a card in the Deck. The LP swap is neither damage nor a gain.
  (for review)
- `coffin-seller` - Once for the monsters sent to the opponent's GY at the
  same time, from anywhere, for a cost too. (OCG rulings, for review)
- `narrow-pass` - Each player's Normal Summons and Sets while it is
  face-up are counted, 2 each, whatever becomes of the monsters. Flip and
  Special Summons aren't. (official rulings, for review)
- `d-tribe` - The user's face-up monsters, those that arrive later that
  turn too. Of D. Tribe and DNA Surgery the later one holds. (for review)
- `rope-of-life` - It answers a monster of its user's destroyed by battle
  going to their GY; the whole hand, at least 1 card, is the cost. (card
  text, for review)
- `nightmare-wheel` - It is destroyed when its monster leaves the field.
  The damage is in its controller's Standby Phases. (OCG rulings, for
  review)
- `union-monsters` - "Once per turn, you can either" is one use for both
  halves, on the monster and as the Equip Card. Equipped by its own effect
  it is an Equip Spell on the field and gives its bonus; it is destroyed
  instead of its monster (the older ones in battle only; destroyed at the same time
  as it, it replaces nothing). The first ones go only on a monster with no
  Union Monster on it. If the monster is gone as the effect resolves, the
  Union Monster goes to the GY. (OCG rulings, for review)
- `union-rider` - A Union Monster it takes is an Equip Card with none of
  its own effects: no bonus, no unequipping, no protection. One at a time.
  It stays its owner's. (OCG rulings, for review)
- `union-fusions` - XY-Dragon Cannon and its kind are summoned from the
  Extra Deck by banishing their materials face-up from their player's
  field, no Fusion Spell and no substitute. A material that is an Equip
  Card counts (Y-Dragon Head on X-Head Cannon). They are never Special
  Summoned from the GY. (OCG rulings, for review)
- `kiryu` - Tributed from the Spell & Trap Zone, before the Battle Phase;
  the monster it equipped can then attack directly this turn. (OCG
  rulings, for review)
- `formation-union` - Its one target says which effect it is: a face-up
  Union Monster to equip (to what its own effect could target, chosen as it
  resolves), or an equipped one to Special Summon in Attack Position. It
  doesn't use up the Union Monster's own turn. (for review)
- `combination-attack` - Its target is a monster that attacked and has a
  Union Monster equipped by its own effect; it needs no free zone beyond
  the one for that Union Monster. (card text, for review)
- `burning-and-freezing-beast` - Their trigger may target a card of its
  own controller's too. (card text, for review)
- `dd-crazy-beast` - It banishes the monster it destroys, not when it is
  destroyed in the same battle. (official ruling, for review)
- `neko-mane-king` - During the opponent's turn, sent from its owner's
  possession to the GY by the opponent's card effect: once the chain has
  resolved, the game moves to the End Phase, whose effects still happen.
  (official rulings, for review)
- `dimension-jar` - Each player, the turn player first, chooses up to 3
  monsters in the other's GY, or none; all are banished together. (for
  review)
- `roulette-barrel` - Its player keeps one of the two results, one no
  monster matches too; if any face-up monster has that Level, 1 is
  destroyed, itself possibly. (official rulings, for review)
- `demotion` - A Level never goes below 1. (official ruling, for review)
- `ante` - A Spell or Trap counts as Level 0. Equal Levels: both cards go
  back to the hand. The loser's card goes to the GY and they take 1000. (OCG rulings, for review)
- `kaiser-colosseum` - The opponent can't place a monster (Summon or Set)
  that would leave them more than its controller has; Tributes are counted
  as gone. Flip Summons and taking control are allowed, monsters already
  there stay, and it does nothing while its controller has no monster.
  (OCG rulings, for review)
- `rivalry-of-warlords` - Each player with face-up monsters of several
  Types picks a monster of the Type to keep; the others go to the GY (not
  destroyed). Then a monster of another Type can't be Summoned or Flip
  Summoned face-up; it can be Set, and one that is turned face-up or taken
  goes to the GY. (rulings, for review)
- `metalsilver-and-raregold` - They protect their controller's other
  monsters only while they equip a monster that player controls. Raregold
  Armor: attacks can go only to that monster. Metalsilver Armor: an
  opponent's effect that targets exactly 1 monster, on the field or in a
  GY, can target only that one. (OCG rulings, for review)
- `spell-shield-type-8` - With exactly 1 monster targeted, sending a Spell
  is the player's choice: with none sent it is the first effect. Against
  any other Spell a Spell must be sent. (card text, for review)
- `adhesion-trap-hole` - The original ATK is halved while the monster stays
  face-up; Equip Spells and the like are added after. (for review)
- `physical-double` - The Token copies the target's Type, Attribute, Level,
  ATK and DEF as they are at that moment. (card text, for review)
- `wave-motion-cannon` - It counts its controller's Standby Phases since it
  was activated, its effects negated or not. (OCG rulings, for review)
- `meteorain` - It is activated in its user's own turn, up to the Battle
  Phase, and holds for monsters that arrive later that turn. (for review)
- `pineapple-blast` - Checked again as it resolves; the opponent chooses
  which of their monsters go. (for review)
- `coins` - `call_coin()` asks Heads or Tails as it resolves and is true if
  right; `toss_coins(n)` is the number of Heads. (for review, was D98,
  D116)
- `spirits` - A Spirit monster can't be Special Summoned by anything. Its
  return to the hand is a mandatory trigger in the End Phase of the turn it
  was Normal Summoned or flipped face-up (a Flip Summon, or flipped by an
  attack or effect), while it is still face-up there; a Spirit put on the
  field any other way stays. Spiritual Energy Settle Machine keeps them
  while it is face-up; when it leaves the field, every face-up Spirit
  returns at once, with no chain (Mythological Age; card text, for review)
- `maintenance-costs` - A card's upkeep ("discard 1 card during each of
  your End Phases", "pay 500 LP during each of your Standby Phases") is not
  a chain link: it applies at the start of the phase, the player choosing
  to pay or to let the card be destroyed, and nothing can respond to it
  (Spiritual Energy Settle Machine, Spirit's Invitation). Older
  maintenance cards scripted as triggers (Messenger of Peace) are not
  changed here; whether they should follow is a question for the user.
  (OCG rulings, for review)
- `patrician-of-darkness` - While Patrician of Darkness is face-up, its
  controller picks the target of each attack the opponent declares with a
  choice of targets: the attacker's player only says which monster
  attacks, and the Patrician's controller picks a monster or (Pass) a
  direct attack when one is possible. With one possible target there is
  nothing to pick. Replays are picked the same way. (OCG rulings, for
  review)
- `asura-priest` - Asura Priest can attack each monster the opponent
  controls once per Battle Phase. It can attack directly only if it hasn't
  attacked a monster this Battle Phase (and only once, as any monster);
  after it attacked directly it can't attack again. (ygopro c2134346, for
  review)
- `susa-soldier` - Halved battle damage rounds up (2000 - 1201 = 799
  becomes 400). (game convention, for review)
- `injection-fairy-lily` - "once per battle": in each battle Lily attacks
  or is attacked in, at most once, in either player's damage calculation
  window; the 3000 ATK lasts that damage calculation only. (card text, for
  review)
- `twin-headed-behemoth` - Its End Phase trigger checks that it was
  destroyed on the field and sent to the GY this turn (any End Phase, any
  player's turn). Once per Duel for every copy its player owns. It is
  summoned with original ATK/DEF 1000 while it stays on the field.
  (card text and OCG rulings, for review)
- `draw-phase-laters` - Maharaghi and Hino-Kagu-Tsuchi's effects resolve
  at the start of the named player's next Draw Phase, before the normal
  draw, with no chain. If that Draw Phase is skipped (Yata-Garasu), they
  are dropped. Maharaghi's controller looks at the top card and chooses
  top or bottom. (card text, for review)
- `secret-of-the-bandit` - The Secret of the Bandit selects (targets) a
  face-up monster on either side; for the rest of the turn, each time that
  monster inflicts battle damage to the user's opponent, the opponent
  discards 1 random card, as a trigger of the Bandit's player, wherever the
  Bandit card is. A second copy on the same monster adds a second discard.
  "Only during Main Phase 1" is the activation condition. (card text, for
  review)
- `after-the-struggle` - After the Struggle's "End Step" is the end of
  the Battle Phase. Every monster involved in damage calculation that turn
  after it resolved and still on the field then is destroyed by its
  user's effect (attacker and attacked; a direct attack involves only the
  attacker). (card text, for review)
- `magic-reflector` - The counter stops one destruction by any card's
  effect except the card's own (a Spell destroying itself still goes); it
  doesn't stop battle or a card being sent to the GY. (card text, for
  review)
- `heart-of-clear-water` - The monster isn't destroyed by battle, nor by
  an effect that targets it (an effect that destroys without targeting
  still does); Heart is destroyed as soon as the monster's ATK is 1300 or
  more. Fusion Sword Murasame Blade: not destroyed by any card effect
  while on the field (it is only on the field equipped). (card text, for
  review)
- `a-legendary-ocean` - The Level drop applies to WATER monsters in both
  hands and face-up on the field, never below 1: a Level 5 WATER monster
  is Normal Summoned without a Tribute. "Always treated as Umi" is its
  name only (rule `always-treated-as`). (card text, for review)
- `gradius-option` - Gradius' Option is summoned by its own procedure,
  selecting (not Tributing) 1 face-up "Gradius" its player controls; it is
  tied to that Gradius (`link`), copies its current ATK and DEF, and is
  destroyed as soon as that Gradius is gone. (card text, for review)
- `serpentine-princess` - Its trigger needs it to go face-up from the
  field to the Deck; it activates from the Deck once the card that
  returned it has resolved. The pick from the Deck is shown even with one
  choice. (card text, for review)
- `woodland-sprite` - An Ignition Effect usable as often as there are
  Equip Cards on it; sending the Equip Card is its cost. (OCG rulings, for
  review)
- `bubble-crash` - Each player with more than 5 cards in hand and on the
  field (Bubble Crash itself left out) picks the excess, and all are sent
  to the GY together; a player with 5 or fewer sends nothing. (card text,
  for review)
- `royal-oppression` - Either player can use Royal Oppression's effect,
  paying the 800 LP themself, whoever controls the card: against a
  monster being Special Summoned (the summon negated and the monster
  destroyed) or an effect activation that Special Summons (negated and
  its card destroyed). It is a face-up Continuous Trap's effect, not an
  activation. (OCG rulings, for review)
- `bad-reaction-to-simochi` - Only effects that would make the
  opponent gain LP become damage; a gain by other means (Fire Princess's
  burn is not a gain) is unchanged. (card text, for review)
- `second-coin-toss` - When any coin toss is performed (either player's,
  "call it" or not), the controller of a face-up Second Coin Toss is asked
  whether to toss all its coins again; once per turn for each player. With
  both players holding one, the turn player is asked first. (card text,
  for review)
- `drop-off` - Drop Off answers only the opponent's normal draw in their
  Draw Phase, and discards the card drawn if it is still in the hand.
  (card text, for review)
- `last-turn` - Last Turn's resolution only keeps the monster its player
  selects (not a target) and sends every other card on the field and in
  both hands to the GY. Once its chain is done and the duel is open again
  (what the sending set off resolved first), the turn player picks 1
  monster from their Deck that could be Normal Summoned or Set (no Ritual,
  Special-Summon-only or Spirit monster) and Special Summons it face-up in
  Attack Position, the Deck then shuffled; none to summon, nothing more
  happens until the End Phase. Then a Battle Phase of its own starts, in
  the middle of the phase (even the Draw Phase or the End Phase): the
  monster summoned attacks the monster kept, if both are still on their
  sides and a Battle Phase is allowed; only those two can battle (it
  attacks again only if it can attack twice), no battle damage is taken
  in it, and its End Step ends with it as any Battle Phase's. The phase
  it interrupted goes on after, and the turn's own Battle Phase is
  unaffected: monsters attack in it as if that battle hadn't happened.
  At the End Phase, once triggers there have resolved and the duel is
  open, the player who alone controls a monster wins; otherwise the duel
  is a draw. Activated only in the opponent's turn at 1000 LP or less,
  not in the Damage Step, with a monster to keep. (previously official
  rulings, TCG text for the battle damage, for review)
- `super-robo` - Super Robolady/Roboyarou's effect returns it to the
  Extra Deck as the cost and Special Summons the other from the Extra
  Deck: not a Fusion Summon, so the summoned monster is not properly
  summoned. Not usable the turn it was Special Summoned. (card text, for
  review)
- `turn-itself-face-down` - "Once per turn: You can change this card to
  face-down Defense Position" is an Ignition Effect. The use is remembered
  while the monster is face-down, so it can't be used twice in a turn.
  "When this card is Flip Summoned" needs a Flip Summon; "when it is
  flipped/turned face-up" also takes an attack (after damage calculation)
  or an effect, and is not a FLIP effect. (OCG rulings, for review)
- `newer-toons` - Toon Goblin Attack Force, Toon Cannon Soldier, Toon
  Gemini Elf and Toon Masked Sorcerer can be Normal Summoned without Toon
  World, can't attack the turn they are Summoned, attack directly only
  while their controller has Toon World and the opponent has no Toon
  monster, and pay no LP to attack. They are destroyed when Toon World on
  the field is destroyed. Toon Dark Magician Girl is Special Summoned by a
  Tribute, with Toon World, pays no LP and can attack at once. (card text,
  for review)
- `three-tributes` - Gilford the Lightning and Moisture Creature are
  Normal Summoned with 3 Tributes (not Set) only while the opponent
  controls a monster, or a Spell or Trap; else with 2 as usual, with no
  effect. The destruction is mandatory and doesn't target. Kaiser Sea
  Horse counted as 2 is still 1 monster Tributed. (OCG rulings, for
  review)
- `temple-of-the-kings` - Its controller can activate 1 Trap a turn the
  turn it was Set, counted once for all copies; the Trap is used up even if
  negated. Not while Temple's own activation is still on the chain. The
  monster its other effect summons isn't properly summoned; a monster only
  its own procedure summons can't be picked. (card text, for review)
- `exchange-of-the-spirit` - The 15 cards in each GY are needed only as it
  is activated. The Decks and GYs trade places: nothing is "sent to the
  GY", so nothing triggers; Fusion Monsters go to the Extra Deck, and the
  card itself goes to the new GY. Once per Duel. (OCG rulings, for review)
- `vampire-lord` - The declaration is mandatory; the opponent picks the
  card. It comes back in its owner's next Standby Phase (not one already
  under way) if an opponent's card effect destroyed it while its owner had
  it, on the field, in the hand or in the Deck, and it went to the GY; that
  is mandatory too. (OCG rulings, for review)
- `viser-des` - The target is mandatory and can be face-down. It is
  destroyed in the user's third Standby Phase, with no chain. It ends if
  either monster leaves the field or Viser Des changes control. (OCG
  rulings, for review)
- `toon-defense` - It can't be used when the attacking monster can't
  attack directly. Once per chain. (card text, for review)
- `wandering-mummy` - Its player puts all their face-down Defense Position
  monsters back in the zones they were in, in any order. Not a change of
  battle position for the others. (card text, for review)
- `great-dezard` - It counts the monsters it destroyed by battle, Tokens
  too, while it is face-up on the field; the count is lost when it leaves
  or is turned face-down. Its negation, and Fushioh Richie's, is mandatory
  and destroys the Spell or Trap that targets it. (OCG rulings, for review)
- `giant-axe-mummy` - "When it is attacked while face-down": at the end of
  the Damage Step the attacker is destroyed if its ATK is lower than Giant
  Axe Mummy's DEF. (OCG rulings, for review)
- `mirage-of-nightmare` - Each copy remembers how many cards it drew and
  discards that many at random in its controller's next Standby Phase, or
  the whole hand if there are fewer. If it left the field, there is no
  discard. (OCG rulings, for review)
- `timidity` - Neither player's Set Spells and Traps can be destroyed until
  the opponent's next End Phase, those Set later too. (card text, for
  review)
- `ordeal-of-a-traveler` - Optional, once per chain, only with a card in
  hand; it targets nothing. The opponent declares Monster, Spell or Trap
  before the card is shown. (card text, for review)
- `curse-of-royal` - It answers a Spell or Trap Card that would destroy
  exactly 1 Spell or Trap as it resolves (Mystical Space Typhoon, Dust
  Tornado, Magic Jammer), not one that destroys several or a number not
  known (Heavy Storm, Harpie's Feather Duster). (OCG rulings, for review)
- `destroyed-while-set` - Statue of the Wicked and Dark Coffin trigger
  when destroyed face-down and sent to the GY, by either player's card, the
  Damage Step too. The Statue's Token goes in the position its player
  chooses. (OCG rulings, for review)
- `needle-wall` - The roll is mandatory, even with no monster to destroy.
  Zone 1 is the opponent's zone on the user's right. (card text, for
  review)
- `pyro-clock-of-destiny` - It picks 1 card whose turns are being counted,
  either player's, and adds a turn to it: Swords of Revealing Light and the
  other cards that last some turns, and Lightforce Sword in the GY. With
  none it can't be activated. Counts of Standby Phases on a monster (Viser
  Des) are not turns. (card text, for review)
- `reckless-greed` - A second copy used before the next Draw Phase skips
  the same 2 Draw Phases, not 2 more. (OCG rulings, for review)
- `pharaohs-treasure` - It goes face-up into its controller's Deck. Drawn
  while face-up, its effect is mandatory: 1 card in the GY is targeted as
  it activates, the Treasure goes to the GY, and the target to the hand;
  with an empty GY it still goes there. If shuffled back or drawn from a
  Deck it entered face-down, it does nothing. (OCG rulings, for review)
- `gains-per-spell` - Des Volstgalph gains 200 ATK as each Normal or
  Quick-Play Spell resolves, either player's, with no chain. Its 500 damage
  needs the monster in the GY and Des Volstgalph still there. (OCG rulings,
  for review)
- `choose-as-it-activates` - "Activate 1 of these effects": the choice is
  made on activation, among those that can be done then (Don Zaloog,
  Pyramid Energy). (OCG rulings, for review)
- `skill-drain` - Skill Drain's `negate_effects` negates face-up monsters'
  effects on the field, continuous ones included, but doesn't stop their
  activation: an effect activated on the field resolves with no effect if
  its monster is still face-up there as it resolves. Effects that activate
  elsewhere (Sangan in the GY) aren't touched. (OCG rulings, for review)
- `spell-counters` - A card with `spell_counters(...)` takes 1 as each
  Spell Card's activation (either player's; not a Spell's other effects)
  resolves, if it was face-up on the field as that card was activated and
  still is, up to its maximum (as ygopro's `aux.chainreg`). A negated monster loses its counters; a negated face-up
  Spell/Trap keeps them (Pitch-Black Power Stone under Royal Decree).
  Counters go when the card leaves the field or is turned face-down. (OCG
  rulings, for review)
- `pitch-black-power-stone` - Its 3 Spell Counters go on as it is
  activated (in the cost), so it can't be chained to with 0. Moving a
  counter is its own once-per-turn Quick Effect, in its controller's turn.
  Moving one as the card is activated (old ygopro duel modes only) isn't
  done: EDOPro's current rules don't either. (card text, for review)
- `armor-exe` - In each Standby Phase, with no chain, its player removes 1
  Spell Counter from a face-up card they control or Armor Exe is destroyed;
  with counters they may still choose to let it go. (card text, for review)
- `magical-merchant` - Cards are excavated from the top until a Spell or
  Trap; with none in the Deck, the whole Deck is excavated (shown), then
  shuffled, and nothing is added or sent (as ygopro). Excavated monsters go to the GY, the Spell/Trap to the
  hand. (OCG rulings, for review)
- `cats-ear-tribe` - Only in the opponent's turn: an opponent's monster
  that battles it has original ATK 200 from the start of the Damage Step to
  the end of damage calculation; boosts still apply on top. (OCG rulings,
  for review)
- `continuous-destruction-punch` - When a Defense Position monster of its
  controller's with DEF higher than the attacker's ATK is attacked, the
  attacker is destroyed at the end of the Damage Step, after damage
  calculation, with no chain. (card text, for review)
- `my-body-as-a-shield` - It answers the opponent's Spell/Trap Card or
  monster effect whose link would destroy at least one monster on the
  field; the activation is negated and the card destroyed. A Set
  Quick-Play Spell, like a Set Trap, can answer a Spell/Trap Card's
  activation from the turn after it was Set. (card text, for review)
- `diffusion-wave-motion` - Its target must attack each of the opponent's
  monsters it can (the Battle Phase can't end before), no other monster of
  its controller's can attack, and monsters it destroys this turn have
  their effects negated and can't activate them. (card text, for review)
- `must-attack` - A monster that "must attack" keeps the Battle Phase from
  ending while it can still declare an attack; it isn't forced to attack
  if no attack is possible (Staunch Defender's target gone, the monster
  can't attack). (OCG rulings, for review)
- `negate-targeting-only` - Chaos Command Magician negates a monster effect
  whose link targets only this card (a single target); the effect resolves
  with no effect, and the monster isn't destroyed. (card text, for review)
- `battle-damage-redirect` - Battle damage a `battle_damage_to_opponent`
  card's controller would take from its battles goes to the opponent; this
  applies before the "becomes 0"/halving rules, which then apply to the
  opponent's damage. (OCG rulings, for review)
- `returned-to-the-field` - A monster banished "until" something (Different
  Dimension Gate, Interdimensional Matter Transporter) comes back to the
  field of the player who controlled it, in the position it had, and is
  not Summoned (no summon triggers, no Summon limits). With no free zone it
  goes to the GY. A Set monster banished this way comes back face-down.
  (OCG rulings, for review)
- `guardian-summons` - "Cannot be Summoned unless you control a face-up
  <card>" holds for Normal, Flip and Special Summons, not for a Set
  (召喚・反転召喚・特殊召喚, as ygopro): a Set Guardian can still be flipped
  face-up by an attack or an effect. It isn't an effect: negating the
  Guardian doesn't lift it. You must control the Equip Spell; it can be
  equipped to either player's monster. (OCG rulings, for review)
- `tribute-memory` - A monster remembers the monsters Tributed for its
  Tribute Summon while it stays face-up on the field and once it is in the
  GY: Maju Garzett's ATK is the sum of their printed ATK (0 if it wasn't
  Tribute Summoned, a Token's printed ATK counting), and Guardian Tryce
  brings back the one that is still in the GY when Tryce is destroyed and
  sent there. (OCG rulings, for review)
- `mirage-knight` - It gains the battled monster's original ATK in damage
  calculation only; in the End Phase of a turn it battled (attacked or was
  attacked and damage was calculated), it is banished, a trigger. (card
  text, for review)
- `thousand-needles` - After damage calculation, if it was in Defense
  Position and its DEF was higher than the attacker's ATK, the attacker is
  destroyed at the end of the Damage Step. (card text, for review)
- `dark-scorpion-modes` - A Dark Scorpion with "activate 1 of these
  effects" where one mode targets: its player either targets (that mode)
  or declines the target (the other mode), as it activates. (card text,
  for review)
- `morale-boost` - Any Equip Card counts, as in ygopro: Equip Spells,
  Union Monsters and monsters equipped by an effect. (user) Each
  equipping gives that card's controller 1000 LP. Equip Spells that were equipped and leave the field
  at the same time deal 1000 to each controller once. A Set Equip Spell
  leaving does nothing. Its triggers are mandatory. (card text, for review)
- `cost-down` - The monsters in its user's hand as it resolves are 2 Levels
  lower (not below 1) for the rest of the turn, in the hand and once
  Summoned; cards added to the hand later aren't. (OCG rulings, for review)
- `a-deal-with-dark-ruler` - It can be activated if a Level 8 or higher
  monster (its printed Level) went from its user's Monster Zone to a GY
  this turn, by any means. (OCG rulings, for review)
- `non-spellcasting-area` - Face-up non-Effect Monsters, both players', are
  unaffected by Spell effects except Non-Spellcasting Area's own; Effect
  Monsters and face-down monsters are affected. (card text, for review)
- `precious-cards-from-beyond` - A Tribute Summon or Tribute Set with 2 or
  more Tributes draws 2. (OCG rulings, for review)
- `ojama-trio` - The 3 Tokens go to the opponent's field in Defense
  Position, so it needs 3 free zones there. Destroyed by anything, a Token
  deals 300 to its controller at once, with no chain (rule `cobra-jar`;
  any Token's `when(destroyed(this))` works so). They can't be
  Tributed for a Tribute Summon. (card text, for review)
- `despair-from-the-dark` - Despair from the Dark and Fear from the Dark
  Special Summon themselves when sent from their owner's hand or Deck to
  the GY by an effect of the opponent's (discarded by Confiscation,
  milled), not by a cost. (OCG rulings, for review)
- `reflect-bounder` - At the start of damage calculation, if it is attacked
  while in Attack Position, its controller's opponent takes damage equal to
  the attacker's ATK; after damage calculation it is destroyed, if still on
  the field and only if that damage was dealt (its LP went down; as
  ygopro). (card text, for review)
- `metal-reflect-slime` - It is a Trap Monster that is an Effect Monster
  (rule `trap-monsters`), Special Summoned in Defense Position, and it
  can't attack. (card text, for review)
- `metal-fiend-token` - The Token's 1000 LP in its controller's Standby
  Phase is maintenance, with no chain; declined, the Token is destroyed.
  (card text, for review)
- `yu-jo-friendship` - The opponent answers yes or no; if its user reveals
  Unity from the hand, they must accept and aren't asked. Each player's LP
  become half the total, rounded down. (card text, for review)
- `unity` - The target's DEF becomes the combined original DEF of all
  face-up monsters its user controls (the target included) as it
  resolves, until the end of the turn. (card text, for review)
- `fairy-of-the-spring` - The Equip Spell added can't be activated this
  turn, wherever it goes. (card text, for review)
- `arsenal-robber` - It can be activated while the opponent has a card in
  their Deck, Equip Spell or not, as in ygopro: the activation reveals
  nothing. With no Equip Spell there, nothing happens. An exception to
  `requirements`. (user)
- `puppet-master` - Its effect needs 2 free Monster Zones to be activated
  (as ygopro). If only 1 is left as it resolves and both targets can come,
  its player chooses which one is Special Summoned. (card text, for review)
- `double-spell` - Its user discards 1 other Spell as the cost and targets
  1 Spell in the opponent's GY whose card activation they could make now
  (its conditions and targets), not another "Double Spell". An Equip or
  Continuous Spell needs a free Spell & Trap Zone besides Double Spell's
  own. As it resolves, an Equip, Continuous or Field Spell goes face-up to
  its user's field (with no zone left, nothing happens); the user then
  chooses that Spell's targets and pays its cost, and it resolves at once
  with no chain, as part of Double Spell's resolution (as ygopro and
  EDOPro, which run its cost too). An Equip Spell that equips nothing goes
  to the GY. Spells activated only in answer to an event (a Counter-like
  Quick-Play) can't be copied: there is no event to answer. (card text,
  for review)
- `guardian-elma` - When it is Normal or Special Summoned (not Flip
  Summoned), its player can target 1 Equip Spell in their GY that could be
  equipped to it, with a free Spell & Trap Zone; it is equipped without
  being activated, and its own equip resolution applies (its ATK/DEF
  change, its other effects). If Elma is gone as it resolves, nothing is
  equipped. (EDOPro, for review)

### Threat of the Dark Demon World, Controller of Chaos and their promos

- `archfiend-upkeep` - "The controller of this card pays 500 Life Points
  during each of his/her Standby Phases" is maintenance, with no chain. With
  less LP than that, the monster is destroyed and nothing is paid. With a
  face-up "Pandemonium" in either Field Zone its player is asked each time.
  "Battle-Scarred" on it makes the opponent of that Trap's player pay as much
  when it is paid, if they have the LP: a player who took control of the
  monster pays twice. (official ruling, for review)
- `archfiend-die` - An opponent's effect that targets the monster (monster
  effect, Spell or Trap) rolls the die as it resolves; negated, its card is
  destroyed. Two rules that hold (Darkbishop Archfiend's and the monster's
  own) are two dice, the second only if the first missed. (for review)
- `dice-re-roll` - Its player is asked about each roll for the rest of the
  turn, either player's, until they use it once: one die, or all the dice of
  that roll. Dice Jar's two dice are one roll, and each die of Needle Wall is
  one. (ygopro, for review)
- `pandemonium` - Monsters destroyed together are one use for each player who
  owns some of them, whoever controlled them: they add 1 of a lower Level than
  the highest of theirs. By battle it isn't used. (OCG ruling and EDOPro, for
  review)
- `desrook-archfiend` - Sent from the hand as the cost when a "Terrorking
  Archfiend" of yours is destroyed and sent to the GY, by battle (in the
  Damage Step) or by an effect. That Terrorking is the target. (for review)
- `terrorking-archfiend` - Without a face-up "Archfiend" monster it can't be
  Normal or Flip Summoned; it can be Set. (for review)
- `falling-down` - Resolving with no face-up "Archfiend" card it is destroyed
  and takes nothing. The 800 damage is in the opponent's Standby Phase. (for
  review)
- `great-maju-garzett` - Its ATK is gained on top of 0: twice the original ATK
  of the Tributed monster, the first if there were more. Special Summoned or
  Tribute Set: 0, and turned face-down it loses it for good. (as EDOPro, for
  review)
- `goblin-of-greed` - It stops costs that "discard". A cost that sends cards
  from the hand to the GY (Spell Reproduction) isn't one. (for review)
- `zolga` - The player who controlled it as it was Tributed gains the LP
  (their own with the opponent's Soul Exchange), for a Tribute Summon only,
  not a Tribute Set, as its text says; EDOPro's counts a Set. (official
  ruling, for review)
- `kelbek` - The attacker goes back after damage calculation, unless that
  battle destroys it. (for review)
- `agido` - A 6 is any Fairy of Level 6 or more. The die is rolled even with no
  Fairy in the GY. (for review)
- `both-choose` - "Each player chooses 1 card from the other's hand" (Dragged
  Down into the Grave): the turn player first, both discarded together. (for
  review)
- `final-countdown` - The turn it is activated in is the 1st; its player wins
  at the end of the 20th. A second one of the same player does nothing. Both
  players' ending together is a draw. Pyro Clock of Destiny moves it on a
  turn, though the Spell is in the GY. (for review)
- `altar-for-tribute` - The monster is the cost: sent to the GY as the Trap is
  activated, a face-down one too. Tokens can't be. (for review)
- `dark-scorpion-combination` - The five attack directly this turn and each
  deals 400 damage whatever its ATK. (for review)
- `choose-then-target` - "Activate 1 of these effects: ● Target ..." (Dark
  Scorpion - Gorg the Strong): the effect is chosen first, then its target.
  An effect with nothing to target isn't offered. (for review)
- `chaos-monsters-attack-or-banish` - Chaos Sorcerer and Black Luster Soldier
  - Envoy of the Beginning can banish only if they haven't attacked this turn.
  If the activation is negated they can attack again. (for review)
- `chaos-emperor-dragon` - Its effect is activated only if its player has
  activated nothing else this turn, and they activate nothing after it. The
  damage counts the cards that reached the opponent's GY. It is never brought
  back from the GY or from being banished. (for review)
- `fenrir` - The Draw Phase is skipped whatever became of the monster it
  destroyed, if Fenrir is still face-up. (for review)
- `freed-the-brave-wanderer` - It resolves though Freed has left the field;
  while it is there the target must still have more ATK. EDOPro's does nothing
  without Freed. (official ruling, for review)
- `d-d-scout-plane` - With no free Monster Zone it goes to the GY; if it can't
  be Special Summoned for another reason it stays banished. (as EDOPro, for
  review)
- `berserk-gorilla` - Its controller must enter the Battle Phase, even if it
  can't attack there, and can't end it while it can. Having declared its
  attack is enough: the attack may be given up in a replay. Face-up in Defense
  Position it is destroyed with no chain. EDOPro's needn't enter the Battle
  Phase if it can't attack. (official ruling, for review)
- `spirit-of-the-pot-of-greed` - Asked after "Pot of Greed" resolved, its
  effect negated or not, but not its activation. The player who activated it
  draws, whoever controls the Spirit; each Spirit is 1 card. EDOPro's chains to
  "Pot of Greed". (official ruling, for review)
- `heart-of-the-underdog` - Any draw in your own Draw Phase counts, its own
  too; revealing is optional and is the cost. (for review)
- `stumbling` - It isn't optional: monsters summoned face-up in Attack Position
  are turned as its effect resolves. (for review)
- `soul-absorption` - One use for cards banished together, 500 LP each, either
  player's. Tokens aren't banished; face-down cards count. (for review)
- `tower-of-babel` - The counter is put with no chain once a Spell Card's
  activation resolved, if the card that counts was face-up as that Spell was
  activated: not the Spell it was chained to. So for Legendary Flame Lord. The 4th that way starts its
  effect, and the damage is to that Spell's player. (as EDOPro, for review)
  The 4th put there by another effect (Conduit) destroys it too, but no
  Spell Card's player is there to take the damage. (for review)
- `cursed-seal` - Either player's Spell can be negated. "Your opponent" can't
  activate that name afterwards, whoever's Spell it was. (for review)
- `spatial-collapse` - Everything on a player's field counts, Tokens and the
  Field Spell too. A Spell or Trap being activated counts itself while it is
  there. With more than 5 a player chooses which are sent to the GY. (for
  review)
- `chain-disappearance` - The opponent of the Trap's player banishes the other
  copies from their hand and Deck, whoever summoned the monster. (for review)
- `reload` - It needs at least 1 other card in the hand. (for review)
- `judgment-of-the-pharaoh` - The effect is chosen as it is activated, and
  "Yu-Jo Friendship" or "Unity" must still be in the GY as it resolves. The
  second one negates their Spells and Traps for the whole turn, those
  activated or turned up later too. (for review) The first one also negates
  their monsters for the whole turn, and their monster effects already on the
  chain. **Unsure:** its text only says they can't activate monster effects;
  the negation follows ygopro and EDOPro, and no official ruling was found.
  (user: as EDOPro, unless a ruling says otherwise)
- `satellite-cannon` - Each End Phase is a counter of 1000 ATK; they go after
  damage calculation when it attacks. (for review)
- `gernia` - Only if an opponent's effect destroyed it face-up on the field;
  it comes back in your next Standby Phase. (for review)
- `hannibal-necromancer` - It holds 1 counter at most, and the target must be a
  face-up Trap. (for review)
- `dark-paladin` - It must still be face-up as its effect resolves. Fusion
  Substitute Monsters can take a material's place. (for review)
- `cloning` - The Token copies the original values, and is destroyed when the
  monster it copied is, by battle or effect; if that monster only leaves the
  field, it stays. (for review)
- `victory-dragon` - A Duel here is the whole Match, so its direct attack that
  wins the Duel is a win like any other. The other Match winners, Ulevo (3
  Winged Beasts) and Meteo the Matchless (3 Beast-Warriors), are scripted
  the same way: Tributes of that Type from their own field, Set or
  Summoned, never Special Summoned. (EDOPro doesn't let them be Set: "must
  be Tribute Summoned"; for review)
- `dimension-fusion` - It can be activated while either player has a face-up
  banished monster that can be Special Summoned and a zone for it. Each
  player chooses theirs when they have more than zones; every monster is
  Summoned at the same time, to its owner's field. A banished Fusion or
  Special-Summon-only monster counts only if it was properly summoned before
  it was banished. (OCG rulings, for review)
- `a-hero-emerges` - It needs a monster in the hand that can be Special
  Summoned. The opponent's pick is random. A card that isn't such a monster
  goes to the GY. If its player can't Special Summon at all by then, no card
  is picked. (OCG rulings, for review)
- `curse-of-darkness` - The player of a Spell Card takes 1000 damage right
  after it resolves (or its effect was negated), with no chain, from each
  Curse that was face-up both as the card was activated and then. None if the
  activation was negated. ygopro and EDOPro do the same; an old TCG ruling
  had the damage come right after the activation. (card text, for review)
- `begone-knave` - Any monster that inflicts battle damage to either player
  returns to its owner's hand, its controller's own too; mandatory. Not one
  destroyed by that battle. EDOPro returns a destroyed one; the Amazoness
  Swords Woman ruling says no. (card text, for review)
- `dna-transplant` - The Attribute is declared as it is activated, and every
  face-up monster on both sides is that Attribute once it has resolved. Of
  the DNA Transplants and the Scrolls of Bewitchment on a monster, the one
  that came last counts; DNA Surgery goes by the same rule. (EDOPro, OCG
  ruling on Genex Ally Changer, for review)
- `earth-chant` - Its Tributes' Levels make exactly the Ritual Monster's
  Level. The monster is picked as it resolves, among the EARTH Ritual
  Monsters that have such Tributes. (card text, for review)
- `damage-step-end-battled` - Hyper Hammerhead, Prickle Fairy, Getsu Fuhma,
  Ryu Kokki, Legendary Jujitsu Master and Two Thousand Needles: at the end of
  the Damage Step, if damage was calculated and the other monster is still on
  the field, even if this card was destroyed. Legendary Jujitsu Master and
  Two Thousand Needles only when attacked in Defense Position; the Needles
  compare the ATK and DEF as damage was calculated. EDOPro compares the
  Needles' figures at the end of the Damage Step. (OCG rulings, for review)
- `dark-magician-of-chaos` - Its first effect is used in the End Phase of the
  turn it was Normal or Special Summoned (not Flip Summoned), once per turn
  by name. A monster it destroys by battle never reaches the GY. It is
  banished instead of going anywhere else from the field face-up, its effects
  negated or not; not when its Summon was negated. (OCG rulings, for review)
- `gora-turtle-of-illusion` - A Spell or Trap of the opponent's that targets
  it resolves with no effect and isn't destroyed. An Equip Spell of theirs is
  equipped to it and stays, its effects negated while Gora's aren't: Snatch
  Steal takes no control until then. EDOPro destroys the card instead; the
  rulings say it stays. (OCG rulings, for review)
- `manticore-of-darkness` - Used from the GY in the End Phase of the turn it
  was sent there from anywhere, during that End Phase too (discarded for the
  hand size limit). The monster sent may be the hand's or the field's, not a
  Token. With no free Monster Zone it must be one from the field. (OCG
  rulings, for review)
- `balloon-lizard` - Its effect uses the counters it had as it was destroyed.
  The damage goes to the controller of the card whose effect destroyed it, or
  of the monster it battled; none if it had no counters. Atomic Firefly reads
  who destroyed it the same way, and does nothing if the attack flipped it
  face-up. (EDOPro burns for a flipped Firefly too; the ruling says it must
  be face-up before the attack.) (OCG rulings, for review)
- `prickle-fairy` - "Cannot attack Insect monsters" and "cannot be attacked"
  while another Zombie, Fiend, Pyro or Plant is there (Soul-Absorbing Bone
  Tower, Goblin King, Solar Flare Dragon, Arcane Archer of the Forest) leave
  the monster on the field: with only such monsters there, the opponent can't
  attack directly either. (OCG rulings, for review)
- `orca` - A monster with two effects its player starts by hand: when both
  can be used they say which first, then choose its targets. Neither is once
  per turn. (card text, for review)
- `mataza-the-zapper` - An effect that only takes control can't target it;
  one that does more can (Enemy Controller's first effect). A control change
  in progress does nothing. It isn't destroyed when it would have to go back.
  (card text, for review)
- `invader-of-darkness` - The opponent can't activate Quick-Play Spells from
  the hand or Set. One activated before Invader came still resolves. (card
  text, for review)
- `agent-saturn` - It can be activated only while its player's LP are higher
  and they control The Sanctuary in the Sky, in Main Phase 1 (its oath is
  that turn's Battle Phase). Both are checked again as it resolves; the
  damage is the difference then. (OCG rulings, for review)
- `agent-mercury` - The empty hand is looked at as the opponent's turn ends,
  while Mercury is face-up on that side; the draw is in the Standby Phase
  right after. EDOPro looks as the End Phase starts; the ruling says at its
  end. (card text, for review)
- `the-unhappy-girl` - A monster that battled her while she was in face-up
  Attack Position can't attack or be turned by its player while she stays
  there; card effects still turn it. If she is turned or leaves, it is free
  for good. (OCG rulings, for review)
- `bone-tower` - Its mill is for a Zombie other than itself Special Summoned
  to either side, once for those summoned together, not one summoned with it.
  (card text, for review)
- `the-kick-man` - The Equip Spell is targeted in its player's GY among those
  that could be equipped to The Kick Man; no cost of the Equip Spell is paid.
  (OCG rulings, for review)
- `the-sanctuary-in-the-sky` - The controller of a Fairy monster takes no
  battle damage from its battles, on either side of the field; the monster
  can still be destroyed. (OCG rulings, for review)
- `double-battle-damage` - Stone Statue of the Aztecs and Piranha Army double
  what the other player takes, after any halving. (card text, for review)
- `own-procedure-only` - "Cannot be Special Summoned by other ways" (Archlord
  Zerato, Mazera DeVille): never revived, even once properly summoned. (OCG
  rulings, for review)
- `disc-fighter` - The target must be in Defense Position with 2000 or more
  DEF once it is flipped face-up; it is destroyed before damage calculation,
  which then doesn't happen. The DEF is checked again as it resolves (Micro
  Ray), which EDOPro doesn't do. (OCG rulings, for review)
- `mystik-wok` - The Tribute is chosen, then which of the two effects, both
  as it is activated. An effect that would give 0 LP isn't offered. The ATK
  or DEF is the one the monster had on the field. (card text, for review)
- `enemy-controller` - Its player says first whether they Tribute a monster;
  without one it changes the target's position. The target must be face-up as
  it resolves. (OCG rulings, for review)
- `burst-stream` - No Blue-Eyes White Dragon of its player's can attack that
  turn, those Summoned later too, and it can't be activated once one of
  theirs has declared an attack that turn, wherever that one is now. An oath:
  a negated activation lifts it, a negated effect doesn't. (OCG rulings, for
  review)
- `amplifier` - While it is on Jinzo, Jinzo's controller can activate Traps
  and theirs aren't negated by that Jinzo; another Jinzo without one still
  stops them. Nothing negates Amplifier. Leaving the field, it destroys its
  Jinzo. (OCG rulings, for review)
- `weapon-change` - The monster's current ATK and DEF change places until the
  end of the opponent's next turn, while Weapon Change is face-up; what
  changes them afterwards is added on top (Axe of Despair, Limiter Removal's
  doubling). EDOPro keeps the switch when Weapon Change leaves; the OCG
  ruling ends it. (OCG rulings, for review)
- `light-of-judgment` - It doesn't target. Its player chooses which effect as
  it resolves, among those that can be done; The Sanctuary in the Sky is
  needed only as it is activated. (rulings, for review)
- `beckoning-light` - It can be activated only with at least as many LIGHT
  monsters in the GY as cards in the hand, counted again as it resolves. The
  discard is part of the effect, and only the cards that reached the GY
  count: none banished instead. What was discarded can be taken back. EDOPro
  discards even if the count fell short; the ruling on Disappear says nothing
  happens. (card text, rulings, for review)
- `backfire` - The monster must have been destroyed face-up on its player's
  side (flipped by the attack counts) and be FIRE in the GY: one that was
  FIRE only by an Equip Card isn't. Once for monsters destroyed together. A
  monster of the opponent's that its player controlled counts too; EDOPro
  leaves it out, the ruling doesn't. (OCG rulings, for review)
- `sixth-sense` - The two numbers are declared as it resolves, then the
  opponent rolls. It needs 6 cards in the Deck, so that any roll can be
  carried out. (card text, for review)

### Kaiba Volume 2, Premium Pack 6 and the promos of early 2004

- `shrink` - The monster's original ATK is halved (rounded up) until the end
  of the turn, after every other change to its original ATK (Adhesion Trap
  Hole, Hourglass of Courage), and is its original ATK for the rest: boosts
  are added after. A second Shrink halves it again. (OCG rulings, ygopro
  c55713623, for review)
- `marshmallon` - Its damage needs it attacked, flipped face-up by that
  attack, and still in the Monster Zone after damage calculation (Sasuke
  Samurai destroys it face-down: no damage). The attacking player is the
  turn player. (rulings, ygopro c31305911, for review)
- `marshmallon-glasses` - Only a face-up "Marshmallon" of its controller's
  turns it on; then the opponent can attack only a face-up "Marshmallon",
  and can't attack directly at all, even with a monster that can only
  attack directly (Inaba White Rabbit must attack "Marshmallon"). (rulings,
  ygopro c66865880, for review)
- `gemini-imps` - As `gravekeepers-watcher`, for an effect that would
  surely make its own player discard; it draws only if the card was
  destroyed. (ygopro c67688478, for review)
- `return-zombie` - An optional trigger in the GY at the start of its
  owner's Standby Phase, as `sinister-serpent`: the hand must be empty as
  it is activated and as it resolves. (ygopro c3072077, for review)
- `legacy-of-yata-garasu` - The effect is chosen as it is activated; the
  2-card effect needs the opponent's face-up Spirit then only, not as it
  resolves. (OCG rulings, for review)
- `d-d-assailant` - After damage calculation, if it was destroyed by that
  battle with an opponent's monster, both are banished, each only if still
  on the field. Mandatory. (ygopro c70074904, for review)
- `emes-the-infinity` - Each time it destroys a monster by battle that goes
  to the GY, while it is still on the field, it gains 700 ATK for as long as
  it stays face-up. (ygopro c43580269, for review)
- `soul-rope` - A Set Trap answering a monster its controller controlled
  that was destroyed by a card effect and sent to the GY: not by battle, and
  not a destruction in the Damage Step. The Level 4 monster is picked from
  the Deck as it resolves. (ygopro c37383714, for review)
- `tricky-spell-4` - It doesn't target. It summons exactly as many Tokens as
  the opponent controls monsters as it resolves, or none if the zones can't
  hold them all; it can be activated only with a monster on their side and
  room for that many once "The Tricky" has gone. The Tokens can't attack
  while they are on the field. (OCG rulings, ygopro c75622824, for review)
- `stronghold` - It gains 3000 ATK while its controller controls a face-up
  "Green Gadget", "Red Gadget" and "Yellow Gadget". (ygopro c13955608, for
  review)
### Pharaoh's Inheritance: the monsters

- `normal-monster-filter` - A "Normal Monster" in a filter is `monster &
  !effect & !ritual & !fusion`: a Ritual or Fusion Monster without an effect
  isn't one, a Token is (Emissary of the Oasis, Spirit Caller, Man-Thro'
  Tro': `& !token`). It must be face-up for its Level (a Set monster has
  none). (OCG rulings, for review)
- `targets-by-ruling` - A card whose text says no "Target" but whose rulings
  say it targets is scripted with `target(...)`: Spirit of the Pharaoh (1 to
  4 Zombies, no more than the free Monster Zones), Aswan Apparition and
  Nubian Guard (the card to return, which is why The End of Anubis negates
  them). Cards whose rulings say they don't (Legacy Hunter, Absorbing Kid,
  Emissary of the Afterlife, Desertapir: "select") use `select` or nothing.
  (rulings, user)
- `theban-nightmare-empty-board` - "No cards in your hand nor in your Spell &
  Trap Zones": the 5 Spell & Trap Zones only, not the Field Zone, but a Trap
  Monster in a Monster Zone (Embodiment of Apophis) is a Trap Card there and
  counts. The opponent's cards never do. (card text and ruling, for review)
- `legacy-hunter-flipped-by-the-attack` - Mandatory, after the Damage Step:
  the monster had to be face-down when the attack was declared and flipped by
  that very attack (Ceasefire flipping it first, Book of Moon after, doesn't
  count), and Legacy Hunter must still be there (a Man-Eater Bug that
  destroys it, or both destroyed, doesn't). The opponent returns a random
  card from their hand to their Deck, which is shuffled; with no card in the
  hand there is nothing to return. (OCG rulings, for review)
- `sand-gambler-one-toss` - The 3 coins are one toss: all Heads destroys the
  opponent's monsters, all Tails destroys the user's own (this card too),
  anything else nothing. It is an ignition effect and can be used with no
  monster on either side. (card text, for review)
- `ghost-knight-of-jackal` - It is a "you can" trigger, once the monster is in
  the GY, summoning that card (owned by the opponent) to the user's field in
  face-up Defense Position. Not offered for a monster the user owns, or one
  that can't be Special Summoned (`summonable`). (rulings, for review)
- `sent-from-the-hand-to-the-gy` - "Sent from your hand to your Graveyard by
  an opponent's card effect" (Elephant Statues, Regenerating Mummy:
  `sent_to_graveyard(this, from = hand, by = $opp)`) holds for a discard or
  any other way the opponent's effect moves it from its owner's hand to its
  GY, not for a cost the owner paid or for a discard by the hand limit.
  "Sent from the hand to the Graveyard" with no cause (Night Assailant:
  `from = hand`) holds for every way, costs and the hand limit too, and not
  for a card that went to the field first. (rulings, for review)
- `night-assailant-not-itself` - The Flip Effect Monster in its owner's GY it
  returns is not itself (`!this_card`), but may be another copy, even one sent
  at the same time. It targets. (rulings, for review)
- `emissary-of-the-afterlife-each-player` - Each player picks from their own
  Deck, the opponent shown their own cards; a player with no Level 3 or lower
  Normal Monster adds none and the other still does. The old ruling that both
  players look at the Decks first when neither has one isn't scripted (a Deck
  is hidden information; it changes no card). (rulings, for review)
- `grave-protector` - A monster destroyed by battle (any monster but Grave
  Protector itself) is shuffled into its owner's Deck, not sent to the GY: no
  effect of the GY (Sangan, Mystic Tomato) starts, an Extra Deck monster goes
  back to the Extra Deck, a Token is gone. The monster that destroyed it
  still counts as having destroyed it (Great Dezard). A banish by battle
  (Lesser Fiend) or Banisher of the Light wins over it. The old ruling that
  Slate Warrior's loss still applies isn't scripted. (OCG rulings, for
  review)
- `king-of-the-swamp` - Its discard needs "Polymerization" in the Deck, as a
  condition (the ruling: with no copy it can't be activated). Its Fusion
  substitute is `substitute: fusion_material`, as the other substitutes.
  (OCG rulings, for review)
- `emissary-of-the-oasis` - The first effect is a condition: a face-up Level 3
  or lower Normal Monster (a Token counts) on its side stops it being chosen
  as an attack target. The second: its controller takes no battle damage from
  any battle involving such a monster, on either side (`no_damage_from_battles_with`), and
  the other player takes theirs as usual. (rulings, for review)
- `the-end-of-anubis` - An effect that targets a card in a GY is negated as it
  resolves (the card still goes on the chain and is used up, a Spell or Trap
  goes to the GY); an effect that activates in a GY (Sangan's search, a GY
  monster's ignition effect) can't be activated or doesn't start, the same as
  a negated card on the field. Costs aren't effects: they are still paid.
  (rulings, for review)
- `protector-of-the-sanctuary` - Its controller's opponent can't draw outside
  the Draw Phase: such a draw doesn't happen (no Deck-out). A Spell, Trap or
  monster effect that player chooses to use can't be activated if it would
  surely make them draw (Pot of Greed, Card Destruction; Graceful Charity),
  whoever activates it; one that only may make them draw can. A mandatory
  trigger still activates and the draw is skipped (Morphing Jar: they
  discard and draw nothing). Its own controller draws as ever. (card text,
  OCG rulings, ygopro c24221739; user)
- `seven-checks-on-resolution` - "7" draws 3 and destroys its "7" cards
  only if 3 face-up "7" are on your side as it resolves; with fewer it does
  nothing but stay. Each "7" that goes from the field to the GY gains 700 LP
  (the 3 destroyed at once gain 2100). (card text, ygopro, for review)
- `normal-monster-filters-need-face-up` - A filter on "Normal Monster" or a
  Level (Order to Charge, Order to Smash, The Law of the Normal, Delta
  Attacker, Thousand Energy) reads face-up monsters only: a face-down
  monster has no Type or Level. (face-down-has-no-type, for review)
- `sarcophagus-timing` - The First Sarcophagus places the Second during the
  opponent's first End Phase after it was activated, the Third during the
  next one, and Summons Spirit of the Pharaoh in the one after that, when all
  three were already on the field as that phase began; the three go to the GY
  as its cost. If one leaves the field, the others go to the GY with it. The
  Second and Third can't be played any other way. (card text, ygopro, for
  review)
- `human-wave-all-or-nothing` - Human-Wave Tactics counts the Level 2 or lower
  Normal Monsters destroyed by battle while you controlled them this turn (any
  turn, once). In the End Phase it Special Summons that many from the Deck
  only if the Deck holds them and that many Monster Zones are free; otherwise
  nothing is summoned (current OCG ruling). The Deck is shuffled after.
  (OCG rulings, user)
- `enchanting-fitting-room-overflow` - Enchanting Fitting Room turns over the
  top 4 cards. With free zones for all the Normal Monsters of Level 3 or
  lower among them, they are all Special Summoned. With fewer free zones the
  player chooses which are summoned and the rest go to the GY; with none they
  all go to the GY. The Deck is shuffled after. 800 LP is its cost, and
  Spell Economics waives it. (OCG rulings, for review)
- `dora-of-fate` - It targets a face-up monster of Level 2 or higher (not
  Level 1), on the opponent's turn only, no Chain can be answered by it. Its
  Level is read as it resolves and held; the next time its controller Normal
  Summons (or Tribute Summons) a monster of exactly 1 Level lower during the
  next turn, the opponent takes 500 times the Level of the targeted monster.
  Once only; it is not checked that the target is still there. (card text,
  rulings, for review)
- `blessings-of-the-nile` - It answers once for each discard of your cards
  forced by an opponent's card effect; cards you discard as a cost, or by your
  own effects, or that don't reach the GY, give nothing. Each discarded card
  gains 1000 LP, as one answer. (card text, for review)
- `level-limit-area-b` - Level 4 or higher face-up Attack Position monsters
  are turned to Defense Position when it resolves and as they come out, and
  none can change position afterwards, by their controllers. (card text, for
  review)
- `original-stat-boosts` - Thousand Energy, Triangle Power and Curse of
  Anubis change the original ATK or DEF for the turn (what other boosts add
  to). Thousand Energy and Triangle Power destroy their monster in the End
  Phase; Curse of Anubis sets the original DEF to 0 for Effect Monsters on
  both sides and stops them changing position that turn. (card text, for
  review)
- `spell-economics` - It waives LP paid to activate any Spell Card by its
  controller (Enchanting Fitting Room, Premature Burial), not the cost of
  Traps or monster effects; it needn't be affordable. (card text, for review)
- `judgment-of-the-desert` - It marks each monster that is flipped face-up
  while it is on the field (a monster already face-up isn't marked); marked
  monsters can't have their position changed by their controller; card
  effects can still change it. The mark ends when it is face-down again or the
  card leaves. (card text, rulings, for review)
- `special-hurricane-and-reversal` - Special Hurricane's discard is its cost
  (the Spell is activated even if it destroys nothing it can see); Soul
  Reversal picks its monster as it resolves (it doesn't target) and can't be
  activated without a Flip Effect Monster in your GY. (card text, for review)
- `sword-of-the-soul-eater` - Its cost: as it is activated, once the monster
  is chosen, every other non-Token Normal Monster its player controls is
  Tributed, face-down ones too, Levels aside; it needs at least 1. The
  monster is a face-up Level 3 or lower Normal Monster of theirs (a Token
  can be). It gains 1000 ATK for each monster Tributed, kept from the cost
  for the resolution; still face-up and theirs then, or the Sword goes to the
  GY. (card text, ygopro c5371656, for review)

### Soul of the Duelist and Card of Sanctity

- `level-up-triggers` - An "LV" monster's level-up ("During your Standby
  Phase" / "During the End Phase, if this card destroyed a monster by battle
  this turn") is a Trigger Effect whose cost is sending the face-up monster
  itself; the new monster comes from the hand or Deck (`select = true`).
  "Destroyed a monster by battle this turn" counts a battle this turn only:
  a monster destroyed by its own effect (Mystic Swordsman LV2 against a
  face-down monster) doesn't count, and a monster that turns face-down or
  leaves the field forgets it. "Cannot activate this effect the turn this
  card is Normal Summoned, Special Summoned, or flipped face-up" (Ultimate
  Insect LV1) counts a Set monster flipped that turn too. (card text, OCG
  rulings, ygopro, for review)
- `dark-mimic-lv3` - Its draw is its owner's, from the GY. "Special Summoned
  by the effect of Dark Mimic LV1": by that effect, as it last came to the
  field face-up; if Level Up! or another card summoned it, it draws 1. (card
  text, OCG rulings, for review)
- `malice-doll-of-demise` - "Sent from the field to the Graveyard by the
  effect of a Continuous Spell Card": destroyed or sent by a face-up
  Continuous Spell's effect, Continuous Destruction Punch's included; a
  Continuous Spell's cost (a card sent to activate it) doesn't count. It is
  Special Summoned in its owner's next Standby Phase, a Trigger Effect from
  the GY, not if it left the GY first. (card text, OCG rulings, for review)
- `chain-attack` - Element Dragon's WIND effect: a Trigger Effect as the
  battle ends, when it destroyed the opponent's monster and a face-up WIND
  monster is on the field; it may attack once more at once (its next attack
  is that one: it can't wait for later in the Battle Phase), at most 2
  attacks in the turn. (card text, OCG rulings, ygopro, for review)
- `ojama-king` - Its zones are chosen as it becomes face-up (Summoned
  face-up, flipped), with no chain: up to 3, at least 1, of the opponent's
  unused Main Monster Zones, at the time chosen (none free: none). Those
  zones stay unusable while it stays face-up on the field, its controller
  changing included; face-down or gone, they are free, and chosen again when
  it is next face-up. (card text, ygopro c90140980, for review)
- `abyssal-designator` - Declared as it is activated: an Attribute, then a
  Type, DIVINE and Divine-Beast among them; then the 1000 LP is paid. As it
  resolves the opponent picks 1 monster with both from their hand or Deck
  (they show it); with none, nothing happens. (card text, OCG rulings, for
  review)
- `level-up` - Level Up! sends 1 face-up "LV" monster (a cost, so Horus LV6,
  unaffected by Spells, can be sent) that lists an "LV" monster in its text
  that is in the hand or Deck and could be Special Summoned; that monster is
  Special Summoned ignoring its Summoning conditions, and is then properly
  summoned (which matters only for those that can be revived: Horus LV8 and
  Silent Swordsman LV7 never can). (card text, OCG rulings, for review)
- `inferno-fire-blast` - Its "Red-Eyes Black Dragon cannot attack the turn
  you activate this card" is an oath on its player's Red-Eyes Black Dragons,
  kept even if Inferno Fire Blast is negated; it can't be activated after one
  of them attacked this turn. The damage is the target's original ATK, if it
  is still face-up as it resolves. (card text, OCG rulings, for review)
- `turn-player-effects` - Ectoplasmer and Two-Man Cell Battle work in both
  players' End Phases, for the turn player, whoever controls the card: the
  turn player Tributes (Ectoplasmer, once per End Phase; none: nothing) or
  may Special Summon (Two-Man Cell Battle). (card text, OCG rulings, for
  review)
- `taunt` - Taunt targets 1 of its player's monsters in the opponent's Main
  Phase 1. While that monster is on the field, the opponent's attacks this
  turn must target it; they may still choose not to attack, and can't attack
  directly. Several Taunts: any of their monsters. The monster gone from the
  field: attacks are free again. (card text, OCG rulings, ygopro, for
  review)
- `absolute-end` - From when it resolves, every attack of the opponent's
  monsters this turn is a direct attack, the one under way too. If Staunch
  Defender (or another card that fixes the attack target) resolves too, the
  last to resolve decides. (card text, OCG rulings, for review)
- `enervating-mist` - The opponent's hand size limit is 5 while it is
  face-up. With Infinite Cards face-up too, the one that resolved last
  decides; with Hieroglyph Lithograph (a limit of 7 for its own player), the
  Mist decides for its controller's opponent. (card text, guess on
  Lithograph; for review)
- `greed` - While Greed is face-up, it counts each card a player draws by a
  card effect (not the Draw Phase's draw); in the End Phase each player who
  drew takes 500 damage per card, both at once, and the count starts again.
  Cards drawn before it was face-up don't count. (card text, OCG rulings, for
  review)
- `mind-crush` - The name is declared as it is activated (ygopro), any card
  name. As it resolves: with the card in the opponent's hand they discard
  every copy; otherwise they show their hand and its player discards 1
  random card. It needs a card in each hand to be activated. (card text, OCG
  rulings, ygopro c15800838, for review)
- `muko` - Muko answers the activation of an effect that only draws (Pot of
  Greed; not Graceful Charity, which also discards, nor Card Destruction):
  the cards that effect draws go to the GY instead of the hand, shown to
  both players, and aren't drawn (Greed doesn't count them). Not in the
  Damage Step (OCG). (card text, OCG rulings, for review)
- `gorgons-eye` - Until the end of the turn, face-up Defense Position
  monsters' effects are negated while they are in Defense Position (one
  changed to Attack Position gets them back; a face-down one has none).
  Effects already resolved aren't undone. (card text, OCG rulings, for
  review)
- `hallowed-life-barrier` - Discarding is its cost. For the rest of the
  turn its player takes no damage from the opponent's cards (battle damage
  from their monsters, effect damage from their cards' effects; their own
  cards' still hurts), and their monsters can't be destroyed by battle.
  (card text, OCG rulings, for review)
- `spirit-barrier` - While Spirit Barrier is face-up and its player
  controls a monster, they take no battle damage. (card text, for review)
- `card-of-sanctity` - Card of Sanctity needs at least 1 other card in its
  player's hand and 1 card on their field ("Activate only if ... at least 1
  card in your hand and on your field", current text); its cost banishes
  every other card in the hand and on the field, then it draws until the
  hand has 2. (card text; question for the user: OCG and ygopro need only 1
  card in total)
- `nobleman-eater-bug` - Its FLIP targets exactly 2 monsters on the field
  (itself possible); with fewer than 2 it doesn't activate; with one target
  gone, the other is still destroyed. (OCG rulings, ygopro, for review)
- `hade-hane` - Hade-Hane targets up to 3 monsters (rule `targets-by-ruling`:
  the OCG text and ygopro). (OCG text, ygopro, for review)
- `armed-dragon-cost` - Armed Dragon LV5 and LV7 send a monster from the
  hand as a cost, and only one with ATK at least that of some face-up
  monster the opponent controls; the ATK compared as it resolves is the
  sent monster's ATK in the GY. (card text, ygopro, for review)
- `spell-cost-picks` - A Spell's cost may pick a monster unaffected by
  Spells (a cost isn't an effect: Level Up! sends Horus LV6); its effects
  still can't touch it. (OCG rulings, for review)

### Rise of Destiny, Premium Pack 7 and the Capsule Monster Coliseum promos

- `the-creator` - "Send 1 card from your hand to the Graveyard, and if you
  do, Special Summon that target": the hand card is sent as the effect
  resolves, not as a cost, so it is never the target. The target is picked
  first, and it is not summoned if no card could be sent. (card text, OCG
  rulings, for review)
- `thestalos-level` - The damage is worked out from the card chosen at random
  in the hand (original Level x 100 for a Monster Card, nothing for a Spell or
  Trap) and the card is discarded in the same resolution. (card text, for
  review)
- `fewer-tributes` - Fusilier Dragon (0 Tributes) and Behemoth the King of All
  Animals (1 Tribute) offer the cheaper Normal Summon/Set as another option next
  to the usual one; only when it is used does the original ATK/DEF halve
  (Fusilier) or the original ATK become 2000 (Behemoth). Tributing for Behemoth
  brings back as many Beast monsters from the GY as monsters were Tributed.
  The "either choice when properly Tributed" case isn't offered. (card text,
  OCG rulings, for review)
- `no-traps-on-summon` - Eagle Eye, Tactical Espionage Expert, Invasion of
  Flames and Creeping Doom Manta: while that Normal Summon and everything
  chained to it goes on, no Trap Card can be activated (a face-up Continuous
  Trap's effects other than its activation still work). Forced Ceasefire and
  Triangle Ecstasy Spark do the same until the end of the turn. (card text, OCG
  rulings, for review)
- `mokey-mokey-king-leaves` - "When this face-up card leaves the field" is
  answered as a Trigger Effect, optional, from the GY or wherever it went.
  (card text, for review)
- `rare-metalmorph` - The first Spell that targets the Machine is negated (its
  effect doesn't apply and the Spell goes on as usual, it isn't destroyed); an
  Equip Spell meant for it too. Once per Metalmorph. (card text, for review)
- `mystic-swordsman-lv6` - It asks first, as it resolves, whether the destroyed
  monster goes on top of the opponent's Deck; a monster not owned by its
  controller's opponent goes to its owner's GY instead. (card text, OCG rulings,
  for review)
- `harpie-lady-3` - The opponent's monster that battles it cannot attack in its
  controller's next 2 turns, counted from the turn after this one, whichever
  turn it battled. (card text, for review)
- `sasuke-samurai-4` - The coin is tossed at the start of the damage
  calculation, the user calls it, and the destruction happens in that effect.
  (card text, for review)
- `xing-zhen-hu` - The two selected Set cards cannot be activated while Xing
  Zhen Hu is face-up; they stay Set. (card text, for review)
- `fox-fire` - Face-up at the start of the Damage Step is remembered
  (`died_face_up`) when the monster is destroyed in battle; in either End Phase
  it comes back from the GY, and cannot be Tributed for a Tribute Summon.
  (card text, OCG rulings, for review)
- `pikerus-circle` - No effect damage this turn for the player who activated it,
  including damage by cards chained after it. (card text, for review)
- `chain-burst` - Each Trap Card activated by either player deals 1000 to the
  player who activated it right after the Trap resolves. (card text, for
  review)
- `andro-sphinx-teleia` - The Special Summon is a procedure (no chain). Their
  damage is half the ATK/DEF of the Defense Position monster they destroyed, from
  the end of the Damage Step. Theinen the Great Sphinx: rule `theinen`. (OCG
  rulings, for review)
- `serial-spell` - Only your own Normal Spell (not Quick-Play, Continuous,
  Equip, Field or Ritual) activated directly below it (no chain link between);
  the cost is discarding every other card in the hand, so it needs at least one.
  When it resolves the Normal Spell's effect is used again by Serial Spell's
  player with no chain: its cost is not paid again, its conditions are not looked
  at again, and its targets are chosen anew, after the hand was discarded (so a
  discarded monster can be the new Monster Reborn target); a target that can't
  be found leaves nothing to do. The copy is made from the Normal Spell Card
  still on the field: if it left the field before Serial Spell resolves the copy
  is not made. The Serial Spell itself targets nothing and goes to the GY as a
  Quick-Play Spell; effects that use "this card" (Bait Doll) apply to the
  Normal Spell Card alone. Spells whose resolution needs a cost's result (Level
  Up!, Metamorphosis) do nothing. (card text, OCG rulings, for review)
- `theinen` - Its summon is a Trigger Effect used from the hand or Deck (two
  effects, one each), in either player's turn, once for the pair destroyed
  together by one effect and answered once the chain is done; if a chain link
  still waits below the effect that destroyed them it misses the timing; one
  copy per event. It costs 500 LP, and the +3000 ATK (another 500 LP, until the
  end of the turn: the End Phase) is asked only as it is summoned. It can't be
  Special Summoned any other way. (card text, OCG rulings, for review)
- `homunculus` - The Attribute it declares replaces its own for as long as it
  is face-up, until declared again (`attribute_becomes(declared())` on itself).
  (card text, OCG rulings, for review)
- `roc-from-the-valley-of-haze` - "Sent from your hand to the Graveyard"
  includes a discard paid as a cost (Monster Reincarnation, Back to Square One,
  Lightning Vortex); its trigger waits for the chain and finds the card again in
  the GY if cards before it left meanwhile. (card text, OCG rulings, for
  review)

### Flaming Eternity and the late 2004 promos

- `mecha-dog-marron` - Its second effect, "destroyed on the field and sent to
  the GY except by battle", is `destroyed_to_graveyard(this, by = effect)`:
  only from a Monster Zone (a Marron destroyed in the hand or Deck doesn't
  count). (card text, for review)
- `maji-gire-panda` - Maji-Gire Panda (either side's Beasts) and Firebird
  (its controller's Winged Beasts) answer each destruction batch once, and
  only for monsters that were face-up as they were destroyed (a face-down
  one doesn't count); a Beast Token counts; the monster destroyed
  alongside them doesn't answer its own destruction. The 500 ATK stays for
  as long as the card is face-up (`boost(this, 500, 0, until = face_up)`).
  (card text, OCG rulings, for review)
- `sacred-phoenix-of-nephthys` - "During your next Standby Phase after this
  card was destroyed by card effect and sent to the GY" is its owner's first
  Standby Phase since a card effect (either player's) destroyed it, from any
  place (hand, Deck, field), and it went to the GY; destroyed in its owner's
  Standby Phase, the next one counts. "If you do: destroy all Spells and
  Traps on the field" needs the Special Summon to have happened. (OCG
  rulings, for review)
- `silent-swordsman-lv5` - "During your next Standby Phase after this card
  inflicts battle damage to your opponent by a direct attack" is the first
  Standby Phase of its controller since a direct attack of this monster
  dealt battle damage, as long as it is still face-up (like Mucus Yolk's
  `dealt_battle_damage`, but direct only). It is a "you can": optional.
  (card text, for review)
- `brain-jacker` - Its FLIP is a mandatory trigger (also when flipped by an
  attack), it doesn't target: its controller picks the monster as it
  resolves; it needs a free Spell and Trap Zone to be equipped. The 500 LP
  for the opponent is its own effect, from the Spell and Trap Zone, in each
  of the opponent's Standby Phases while it is an Equip Card (chain
  allowed, OCG rulings). (card text, OCG rulings, for review)
- `owners-seal` - Control of every monster on the field returns to its owner,
  face-up or face-down, once (as a step, not a lasting effect); one with no
  free zone on its owner's side is destroyed. (OCG rulings, for review)
- `rescue-cat` - The Special Summon of 2 monsters needs 2 free zones and the
  cost (sending itself) frees one, so it needs only 1 more free zone, and
  "once per turn" is by name. The summoned monsters are negated and
  destroyed in the End Phase. (card text, for review)
- `zoma-the-spirit` - Its damage is for Zoma Special Summoned by its own
  effect as a Trap Monster, destroyed by battle (in the GY): the ATK of the
  monster that destroyed it, to its controller's opponent. (card text, for
  review)
- `catnipped-kitty` - Its DEF effect targets 1 face-up monster (a
  face-down one can't be chosen) and works once per turn in any phase of
  its controller's turn. (OCG rulings, for review)
- `granmarg-the-rock-monarch` - It targets a Set card on the field, either
  side's; with none, its trigger isn't put on the chain. (OCG rulings, for
  review)
- `armed-samurai-ben-kei` - It can attack once more for each Equip Card on
  it as attacks are declared (the count of equips now, not when they were
  equipped). (OCG rulings, for review)
- `kangaroo-champ` - A monster that battled it still on the field in Attack
  Position is changed to Defense Position after damage calculation. (OCG
  rulings, for review)
- `penalty-game` - "Your opponent cannot draw during their next Draw Phase":
  the lock is set when it resolves and holds in that player's next Draw Phase
  only (also when it resolves in the opponent's own turn, the next one is
  the following turn's). "Cannot activate Spell/Trap Cards this turn" uses
  the existing lock. Needs exactly 4 cards in the opponent's hand when
  activated. (for review)
- `call-of-the-earthbound` - The new target is the user's pick among their
  monsters that can be attacked by that attacker; the attack stays declared
  (no replay of the attack declaration windows). (for review)
- `vampires-curse` - Its 500 LP is a cost paid on activation; "If you do" is
  the Special Summon at the next Standby Phase, whose 500 ATK is gained only
  if it was summoned by this effect. It is summoned to its owner's side.
  (for review)
- `cross-counter` - Activated in the damage calculation of an attack by an
  opponent's monster on the user's Defense Position monster whose DEF is
  higher than the attacker's ATK; the battle damage the attacker's controller
  takes is doubled, and the attacker is destroyed at the end of the Damage
  Step (not an effect that can be answered after). (for review)
- `swords-of-concealing-light` - Its destruction in the user's 2nd Standby
  Phase and the position lock are not chain links; a Token can't be turned
  face-down, so it goes to face-up Defense Position. (for review)
- `fulfillment-of-the-contract` - Also `re-fusion`: the equipped monster is
  banished (no chain, not "destroyed") when the equip card is destroyed; the
  target must have been properly Summoned (Ritual or Fusion Summoned) and
  still be in the GY. 800 LP is a cost. (for review)
- `centrifugal-field` - The owner of the destroyed Fusion Monster uses it,
  with the monster picked from their own GY, once however many were
  destroyed together; "listed" is a name in the Fusion Monster's materials.
  (for review)
- `hex-sealed-fusion` - The Tribute is the cost, picked as the effect is
  activated (the Fusion Monster, then the materials, this card among them);
  the summon is no Fusion Summon (the monster can't be revived, "Fusion
  Summoned" effects don't apply) and the Attribute is the card's own.
  A Fusion Monster that only a Fusion Summon, or only its own procedure,
  summons is not offered. (for review)
- `watapon` - Any Deck-to-hand by a card effect, drawing included, not the
  Draw Phase draw; the Special Summon is optional and asked when it happens.
  (for review)
- `union-attack` - The bonus is worked out at the start of the Battle Phase
  once, with no chain, from the ATK then; the other face-up Attack Position
  monsters can't attack for the whole turn, including ones that arrive later.
  It can't be activated in Main Phase 2. (for review)
- `blast-magician-counters` - The Spell Counters it removes are its cost,
  as many as the player says (1 or more, up to the counters on it), and the
  ATK a target may have is that number x 700. The target is picked first,
  then the number, among the numbers that still reach it; the player decides
  both. (user)
- `deck-devastation-virus` - "Until the end of their 3rd turn after this
  card resolves": if the Trap is activated in the opponent's own turn that
  turn counts as the 1st (as Crush Card Virus); in the activator's turn it
  is their next 3 turns. The monsters in their hand and on their field with
  1500 or less ATK, face-down ones by their printed ATK, are destroyed as
  it resolves, and each monster they draw with 1500 or less ATK is looked at
  and destroyed as it is drawn, whatever draws it. Its cost is Tributing 1
  DARK monster with 2000 or more ATK, picked by its player. (user)
- `pole-position` - It is as ygopro has it (c73578229): Pole Position
  protects the highest-ATK monster on the field from other Spell effects,
  and when it leaves the field the highest-ATK monsters are destroyed. A
  loop (a destroyed monster that brings it back) ends as the engine ends
  any repeating effect. Which monsters it has is looked at again after
  anything happens. If a Spell's gain is what makes one the highest, having
  it takes the gain away and another becomes the highest, and so on: at the
  4th change in a row Pole Position is sent to the GY by the game's rules,
  as ygopro's `Duel.Readjust` does. (user)

### Later cards Rogue Mode uses: Series 3 to 5

Cards from sets after the first GX Booster that Rogue Mode's duelists use,
and the cards they were made to support. They are scripted as
any card is: they aren't marked as GX (user, rule `later-cards-rogue-uses`).

- `later-cards-rogue-uses` - The Lost Millennium cards, the later promotional
  cards and the later Booster cards Rogue Mode's packs use are scripted, not
  locked as GX, and kept in the file of their set. Labels are the card's
  current text with "LP" for "Life Points". (user)
- `criosphinx` - Each player whose monster was returned from the field to
  their hand selects and sends 1 card from their hand to the GY, once for
  each: Criosphinx has one effect for its controller's side and one for the
  opponent's, so both are asked when both returned a monster together. The
  engine now runs every `monster_returned_to_hand` effect of a card, not the
  first. (for review)
- `batteryman-boosts` - "Gains 1000 ATK for each Batteryman AA you control"
  counts the copies in Attack Position when all are in Attack Position, and
  the ones in Defense Position (for DEF) when all are in Defense Position:
  with both, none. Batteryman C gives each of your Machines 500 ATK for each
  one the same way. (card text, for review)
- `prepare-to-strike-back-caller` - The coin is called by the Trap's
  controller ("toss a coin and call it", "if you call it right"), as the
  card text says; ygopro has the opponent call it. (for review)
- `summoner-monk` - "Cannot be Tributed" is a rule on the face-up card: it
  can't be Tributed for a Tribute Summon or Set, for a cost or by an effect.
  The monster its effect Special Summons can't attack that turn. (card
  text, for review)
- `des-wombat` - "Cannot take effect damage" holds while it is face-up, for
  its controller (not just for itself). (card text, for review)
- `dandylion-tokens` - "These Tokens cannot be Tributed for a Tribute Summon
  during the turn they are Special Summoned": they can be Tributed for other
  things that turn; it is a mark on those two Tokens for that turn. (card
  text, for review)
- `destroyed-while-set` - "Face-down Defense Position card destroyed and sent
  to the GY" (Sand Moth) works for a monster as it does for a Spell/Trap: a
  face-down monster destroyed by battle or effect. Sand Moth is face-up when
  an attack flips it, so that does not trigger it. Its original ATK/DEF
  become 2000 and 1000 (its printed DEF and ATK). (card text, for review)
- `gandora-banish` - The cards Gandora destroys are banished instead of
  going to the GY, and it gains 300 for each destroyed; with none it gains
  nothing. It is sent to the GY in the End Phase of the turn it was Normal
  or Flip Summoned. (card text, for review)
- `fiendish-engine-omega` - Its boost and its destruction in the End Phase
  are the one effect (a `from: later;` effect about itself, the monster
  found where it was), and the "Engine Token" of its other effect is
  still made in that End Phase before it is destroyed, as ygopro's two
  forced triggers are. (ygopro, for review)
- `doomcaliber-knight` - It can answer any monster effect's activation, its
  own side's too, as the text says "a monster effect". (card text, for
  review)
- `megarock-dragon` - The number of Rock monsters banished is the player's
  choice (1 or more of those in their GY) and its original ATK and DEF are
  that number x 700 from then on. (card text, for review)
- `level-conversion-lab` - It shows the monster, rolls a die: on a 1 the
  monster goes to the GY, otherwise its Level is the roll until the end of
  the turn, in the hand and on the field, and Tributes are needed for that
  Level. A Cost Down used after on it lowers that. The player picks the
  monster. (card text, for review)
- `exxod` - It is Special Summoned only by Tributing 1 "sphinx" monster (a
  monster with "sphinx" in its name, "Sphinx Teleia" and the Theinen too);
  the player picks it; it can't be Normal Summoned or Set. (card text, for
  review)
- `cyber-archfiend` - "At the beginning of your Draw Phase, if you have no
  cards in your hand, draw 1 more": checked as the Draw Phase begins, before
  the normal draw. Its End Phase destruction counts the cards in hand then.
  (card text, for review)
- `silent-magician-standby` - The level-up works at any of its controller's
  Standby Phases when it has 5 Spell Counters (the 5th can only have been
  placed in an earlier phase). The player may decline. LV8 is Special
  Summoned only by LV4. (card text, level-up-triggers, for review)
- `wicked-gods` - They are Normal Summoned or Set only by Tributing exactly
  3 monsters, and never Special Summoned. Their "?" ATK/DEF count as 0 plus
  what the card says. The Wicked Dreadroot halves (rounded up) the ATK and
  DEF of every other monster on the field after everything else, The Wicked
  Eraser and The Wicked Avatar included. The Wicked Avatar is 100 above the
  highest ATK of the other face-up monsters on the field, any The Wicked
  Avatar excepted; its lock covers the rest of the turn it is summoned in
  and their next 2 turns. The Wicked Eraser's effect "destroy all cards on
  the field" is mandatory, and its "you can destroy this card" a Main Phase
  ignition effect. (card text, ygopro, for review)
- `later-cards-unscripted` - None left: Arcana Knight Joker, Van'Dalgyon
  the Dark Dragon Lord, Gigaplant, Trap of Darkness, Mausoleum of the
  Emperor and Lucky Chance were scripted once the engine had what each
  needed (their own rules).
- `gold-sarcophagus` - As Lightforce Sword (`banish(..., back =
  standby($user, 2))`), from the Deck, face-up: back to the hand in its
  user's 2nd Standby Phase after it resolved, if still banished. (ygopro's
  c75500286, for review)
- `batteryman-micro-cell` - "After this card has been flipped face-up":
  flipped face-up while on the field by any means (Flip Summon, an attack, an
  effect, Ceasefire too), kept when it is turned face-down again; then
  destroyed by battle and in the GY, its controller draws (`died_flipped`).
  (ygopro's c56839613, Previously Official rulings, for review)
- `mist-archfiend` - Normal Summoned without Tributing (not Set: a summon
  procedure only), it is destroyed in either player's End Phase, once per
  turn, while it stays on the field as it was summoned; turned face-down in
  answer it is still destroyed (Previously Official ruling, where ygopro
  checks it is face-up), and its controller then takes the 1000 damage.
  (for review)
- `tour-of-doom` - A chain link in each of the opponent's Standby Phases;
  Heads: the opponent can't Normal Summon or Flip Summon for the rest of
  the turn (OCG 2014: "until the end of the turn"); Tails: its user can't in
  their next turn. Normal Sets and Special Summons are not stopped. (OCG
  rulings, ygopro's c62784717, for review)
- `cybernetic-zone` - "Select": picked as it resolves, not a target; the
  Machine Fusion Monster comes back at the start of the End Phase, not as a
  Summon, its ATK then doubled while it stays face-up (what it gains later
  isn't), and it is destroyed in its controller's next Standby Phase with no
  chain. (Previously Official rulings, for review)
- `arcana-knight-joker` - Three Quick Effects, one for each card type, with
  one use a turn between them (`once_per_turn_shared`): when a card or effect
  that targets this face-up card is activated, its controller may discard 1
  card of the same type (Monster, Spell or Trap) as a cost to negate that
  effect (the card isn't destroyed). It answers its controller's own
  activations too. Fusion Summoned only with the three named Knights, no
  substitutes. (ygopro's c6150044, for review)
- `window-effect-that-holds` - A card with several effects that answer the
  same window (Arcana Knight Joker's three) offers the first whose
  conditions hold then, not only the first that answers that kind of
  window. (engine, for review)
- `the-seal-of-orichalcos` - Activated even with no Special Summoned
  monster; as it resolves, every monster its user controls that was Special
  Summoned is destroyed. While it is face-up its user's monsters gain 500
  ATK, and its user can't Special Summon from the Extra Deck (no Fusion
  Summon either). "Once per turn, this card cannot be destroyed by card
  effects": the first card effect each turn that would destroy it doesn't,
  and that use is spent; battle never reaches it. While its user controls 2
  or more face-up Attack Position monsters, the opponent can't attack the
  face-up monster(s) with the lowest ATK among its user's face-up monsters:
  every one tied for it, so with all tied none can be attacked (OCG
  rulings). Once per Duel by name, its user's alone: the opponent's copy
  doesn't stop it (OCG ruling). (ygopro's c48179391, for review)
- `extra-tribute-summon` - Legion the Fiend Jester: while it is face-up, its
  controller can Tribute Summon 1 Spellcaster in face-up Attack Position (not
  Set) in addition to their Normal Summon/Set, once a turn however many
  copies they control. A Tribute Summon of a Spellcaster while both are
  unused counts as Legion's, so the Normal Summon/Set stays for anything
  else (never worse for the player than the other way). Legion itself may be
  one of the Tributes. Its second effect: sent from the field to the GY by
  any means, its controller may add 1 Spellcaster Normal Monster from their
  Deck or GY. (ygopro's c25280974, for review)
- `mausoleum-of-the-emperor` - The turn player's, whoever controls it, in
  their Main Phase. Each bullet is its own effect: pay 1000 LP for a monster
  that needs 1 Tribute (Level 5 and 6), 2000 for one that needs 2 (Level 7+),
  only while they have one in hand and their Normal Summon/Set is unused.
  Once the effect has resolved they Normal Summon it face-up, not Set (the
  current text says "Normal Summon"; older rulings and ygopro allow a Set),
  and that is their Normal Summon for the turn. It is not a Tribute Summon.
  A monster that needs a set way of Tributing (the Wicked Gods, Victory
  Dragon) can't (OCG ruling). (for review)
- `cybernetic-fusion-support` - Once it has resolved, its user's next
  Fusion Summon of a Machine Fusion Monster this turn (Polymerization's,
  Fusion Gate's; not a Special Summon from the Extra Deck by a card's own
  procedure) may use monsters from their GY as materials, with any from
  their hand or field; the Fusion Summon that takes one from the GY uses
  it, and then every material is banished. A Fusion Summon with materials
  from the hand and field only doesn't use it (the player chooses by the
  materials they pick; applying it with none from the GY would only banish
  them). Not under Necrovalley. (OCG rulings, ygopro's c58199906, for
  review)
- `lucky-chance` - Its effect is activated (not optional) in chain to a
  monster effect that tosses exactly 1 coin, right on top of it, whoever's,
  in the Damage Step too, once per Chain per copy, while it is face-up then.
  Activated in chain to such an effect, the card itself may call the toss
  too (its player is asked as it resolves; "Once per Chain" is the current
  text, which ygopro and EDOPro script without). Either way it calls as it
  resolves, and only if the link right below is still that effect (a 2nd
  Lucky Chance on top of the 1st calls nothing, as ygopro's c96012004); if
  the coin then matches, its player draws 1 right after that effect
  resolves, wherever Lucky Chance is by then. A coin tossed again (Second
  Coin Toss) keeps the call. (OCG rulings, for review)
- `ms-judge` - Before each effect of the opponent's resolves, activated
  while Ms. Judge was face-up and still face-up as it is about to resolve,
  its controller tosses 2 coins, with no chain, and 2 Heads negate that
  effect. Once per turn per player, spent on the toss whatever it shows. An
  activation negated already isn't tossed for; one that can't be negated
  is tossed for all the same (as ygopro; EDOPro skips it). (ygopro's
  c86767655, for review)
- `proton-blast` - Face-up as an activated effect that tosses coins
  (Spells, Traps and monsters, either player's) is activated, and still
  face-up after it resolves: right then, with no chain, it applies by the
  Heads that effect tossed (all its coins, tossed again ones as they ended):
  1+ 500 damage, 2+ its user destroys 1 card the opponent controls (picked,
  not targeted), 3+ they look at the opponent's hand and discard 1 of it.
  Once per turn per copy, spent only when it applies. Its GY effect answers
  the activation of an effect that tosses 2 or more coins, either player's;
  every coin of that effect is Heads. ygopro and EDOPro spend the once per
  turn on the first coin effect activated, even with no Heads; the text
  ("immediately after it resolves, apply") is followed instead. (ygopro's
  c49511705, for review)
- `trap-of-darkness` - Its activation targets a Normal Trap in its
  player's GY (not another Trap of Darkness) whose activation would be legal
  now, its conditions and what it answers included, but not its cost or its
  "once per turn" limits; that Trap's targets are chosen with it, as Trap of
  Darkness's targets. A Normal Trap whose resolution reads what its cost did
  (Burst Breath's Tributed monster, `$out`, a declaration) can't be chosen
  (OCG Q&A). As it resolves, if that Trap is still in the GY, its effect
  applies as Trap of Darkness's, then it is banished; if it left the GY,
  nothing applies (OCG Q&A, D.D. Crow). "This card" in that Trap's effect
  is Trap of Darkness (its effect "becomes" the Trap's; ygopro and EDOPro
  likewise). Not in the Damage Step. Under
  Necrovalley it is negated (it would banish from the GY), and it can't be
  activated while cards in the GY can't be banished. (ygopro's c79766336,
  for review)
- `egyptian-gods` - Obelisk the Tormentor, Slifer the Sky Dragon and The
  Winged Dragon of Ra are Normal Summoned only by Tributing exactly 3
  monsters (a summoning condition, not an effect; nothing lowers it, and
  Mausoleum of the Emperor can't) and never Set. Their Normal Summon can't
  be negated, and when it succeeds no card or effect can be activated: no
  Trap Hole, no trigger on summons, and the Tributed monsters' own effects
  that would start then don't (as ygopro's chain limit). Ra's "When this
  card is Normal Summoned" effect alone can be, and the chain it starts
  takes nothing else. "Once per turn, during the End Phase, if this card was
  Special Summoned" is a mandatory trigger while it is face-up then (not
  face-down), and it is sent to the GY even if it was turned face-down in
  answer (OCG ruling, kept over ygopro and EDOPro, which check it is still
  face-up). Obelisk: its Tributes are a cost, itself allowed; it
  can't be activated once it has declared an attack this turn, and it can't
  declare one after. Slifer: its ATK/DEF go up by 1000 for each card in its
  controller's hand; its trigger, for the monsters summoned in face-up
  Attack Position to the opponent's field at once (not Flip Summons), takes
  2000 ATK from each still face-up as it resolves (while it stays face-up)
  and destroys those that had more than 0 and now have 0 (OCG rulings).
  Ra: "?" ATK/DEF are 0; it pays all but 100 LP (with more than 100) and
  keeps the amount as ATK/DEF while face-up, lost for good once its effects
  are negated (`until = negated`, as ygopro and EDOPro); it can't be Special Summoned
  at all. (ygopro's c10000000, c10000020, c10000010, for review)
- `tiki-soul` - While it is a Trap Monster (Special Summoned by its own
  effect: as "Magical Hats"' it has no effects), when an opponent's card
  effect or an opponent's monster in battle would destroy its controller's
  other face-up Trap Monsters that are still Trap Cards and their own, and
  send them to the GY, they are asked once whether to Set them all in their
  Spell & Trap Zone instead (with a free zone for each; else it can't).
  Set, they are not destroyed (the battle damage still stands) and can be
  activated from the next turn. Not Tiki Soul itself, unless a 2nd Tiki
  Soul applies; not when the card would be banished or go elsewhere. No
  chain. ygopro and EDOPro check only the original type and the owner, so
  they save a Continuous Trap Tiki Peace summoned; the text ("another Trap
  Card you control", and Tiki Peace's "NOT treated as a Trap") is followed
  instead. (STOR rulings, ygopro's c49514333, for review)
- `tiki-peace` - Its Quick Effect is the Trap Monster's (Tiki Peace
  Special Summoned as an Effect Monster), once per turn by name. The
  Continuous Trap it Special Summons from the GY or banishment is a Normal
  Monster (Rock/EARTH/4/1000/1000) and not a Trap Card while in the Monster
  Zone: Trap filters and Continuous Trap filters miss it, and none of its own
  effects apply or can be used, Royal Decree's included. Its name is "Tiki
  Peace" while it is there, face-down too, and nothing negates that. Any
  Trap Card that is a Normal Monster (Embodiment of Apophis) likewise has
  no effects of its own while it is one. (ygopro's c14554127, for review)
- `gemini-monsters` - A Gemini monster (Gigaplant) is a Normal Monster
  while face-up on the field or in the GY: `normal` holds and `effect`
  doesn't, and its effects don't apply. In the hand and Deck, and face-down,
  it is an Effect Monster. While it is a face-up Normal Monster on the field
  its controller can Gemini Summon it in their Main Phase: their Normal
  Summon for the turn (not if it is used or they can't Normal Summon), no
  chain, answered as a Normal Summon (Solemn Judgment). It is then an Effect
  Monster with its effects until it leaves the field or is turned face-down.
  The Gemini Summon is a summon, not an effect, so negating its effects
  doesn't stop it. (game rules, for review)
- `van-dalgyon` - Its first effect answers a Counter Trap of its
  controller's that negated the activation of an opponent's Spell Card, Trap
  Card or monster effect (`negate_activation`; outside the Damage Step),
  activated from the hand once the chain has resolved, whatever link was
  negated. With several Counter Traps in the chain the last to negate
  counts, with every type it negated. Only one copy uses a negation, however
  many are in the hand (Previously Official ruling). Summoned this way, its
  second effect is mandatory and one effect: it targets 1 card the opponent
  controls only if a Trap was negated and 1 monster in its controller's GY
  only if a monster effect was, and resolves Spell, Trap, Monster in that
  order (OCG rulings); a part with nothing to target is skipped. A Special
  Summon that sends its own card to the field now keeps `this` on it.
  (OCG rulings, ygopro's c24857466, for review)
- `activate-once-negated` - "You can only activate ... once per Duel" or
  "... 1 ... per turn" on a Spell or Trap Card (The Seal of Orichalcos,
  Exchange of the Spirit, Cybernetic Fusion Support): when the card's
  activation is negated, the use isn't spent, and another copy can be
  activated. A monster's "you can only use this effect once per Duel"
  (Twin-Headed Behemoth) stays spent. (TCG Judge Program ruling,
  ygopro's EFFECT_COUNT_CODE_OATH, for review)

### The Structure Decks of late 2004 and their promos

- `summon-by-name-face-down` - A Special Summon procedure that Tributes or
  banishes "1 <named> monster you control" (Red-Eyes Darkness Dragon,
  Vampire Genesis, Ocean Dragon Lord - Neo-Daedalus) may take that monster
  face-down: the text doesn't say face-up, and the OCG ruling for
  Neo-Daedalus says a face-down Levia-Dragon - Daedalus can be Tributed
  (Blue-Eyes Shining Dragon's "face-up" is another matter: its text and
  script differ). A monster of the opponent's never counts. (OCG rulings,
  ygopro, for review)
- `vampire-genesis` - Its discard is a cost: the Zombie is discarded from the
  hand as the effect is activated, and the target is then chosen in the GY
  among Zombies with a Level (not 0) below the discarded Zombie's printed
  Level. Only discards that leave a Zombie to target are offered, and it
  can't be activated with no free Monster Zone. The Zombie discarded is not
  a target. Special Summon only through its own procedure, never from the GY
  (`own_procedure_only`). (OCG rulings, ygopro, for review)
- `silent-swordsman-lv7` - "Must be Special Summoned by Silent Swordsman LV5,
  and cannot be Special Summoned by other ways" is `special_only(by =
  silent_swordsman_lv5), no_revival`: LV5 and Level Up! summon it, and
  nothing brings it back from the GY, properly summoned or not, as Horus
  LV8 (same wording; ygopro and EDOPro script both so). "Negate
  all Spell effects on the field" is Imperial Order's `negate(spell)`, both
  players' Spells; the activation stands. (OCG rulings, for review)
- `mind-control` - The target may be face-down. "Cannot declare an attack or
  be Tributed" lasts until the End Phase of the turn it is activated, even
  if the monster is flipped face-down; it is lifted by the control going
  back (so the owner can Tribute it again from their turn). It can't be
  activated with no free Monster Zone. (OCG and TCG rulings, for review)
- `infernal-flame-emperor` - "When this card is Tribute Summoned" (not Set,
  Flip Summoned or Special Summoned). The number is chosen as the cost: 1 to
  5 FIRE monsters from your GY, never more than the Spells/Traps on the
  field, never 0; it can't be activated with none of either. It then
  destroys that many Spells/Traps on the field, of either player, the user
  picking which as it resolves; if fewer remain by then, those that remain.
  Face-down ones count; a face-down Magical Hats Spell/Trap, being a
  monster, doesn't (`on-the-field`). (OCG rulings, for review)
- `overpowering-eye` - The 2000 ATK limit and the Zombie are checked as it
  is activated (the target is a face-up Zombie you control with 2000 or less
  ATK); once chosen, the monster can attack directly this turn whatever its
  ATK becomes. It can only be activated when a Battle Phase is possible this
  turn (ygopro's `IsAbleToEnterBP`, as Secret Pass to the Treasures). Not a
  GX card: Premium Pack 8 as a set is, but this card was an old Duel
  Monsters card (the user's call). (card text, ygopro, for review)
- `neo-daedalus` - The "Umi" sent as the cost is the one you control, face-up
  in your Field Zone (an "always treated as Umi" card such as A Legendary
  Ocean counts); it is the only one sent. "All cards in both players' hands
  and on the field" includes Set cards, Field Spells and the opponent's
  Umi, and the effect needs at least 1 card besides this card and that Umi.
  The cards are sent, not destroyed. (OCG rulings, for review)
- `level-up-source` - A level-up effect that sends its own card as the cost
  (Silent Swordsman LV5, Horus LV6, Armed Dragon LV5) still names that card
  as the summoner when it picks the monster to Special Summon: the card it
  names in `special_only(by = ...)` is the effect's card, not whatever
  stands in the zone it left. (engine fix, for review)

### Later cards Rogue Mode uses: Series 6 to 12

Cards first printed in OCG Series 6 to 12 that Rogue Mode's packs and decks
use, scripted in the set that first printed them. Texts are the cards' current
text (PSCT); where the OCG and TCG texts differ the rule says which was used.

- `amazoness-trainee` - Its first effect is `bottom_battle_destroyed`: a
  monster destroyed by battle with it goes to the bottom of its owner's Deck,
  face-down, instead of the GY. The second effect (it gains 200 ATK) is
  `defeats(this)`, so it still works with the monster in the Deck. Known gap:
  with Grave Protector's shuffle also holding for the same monster, the
  engine picks the shuffle; the owner should choose. (card text, for review)
- `mirror-of-yata` - The "return it to the hand" of the equipped Spirit is the
  Spirit's own End Phase effect with a question added as it resolves
  (`optional_spirit_return`), not a second effect; "destroy this card instead
  of the monster" is `equip_destroyed_instead`: only for destruction by
  battle (the text's "by battle"). Its Equip Card is destroyed if the
  monster stops being a Spirit. (card text, for review)
- `orb-of-yasaka` - The LP gain is the original ATK of the monster the
  equipped Spirit destroyed by battle. "If the equipped monster returns to the
  hand, add this card to the hand" fires only while the host was face-up
  under its controller (`equipped_returned_to_hand`); the Orb goes to the GY
  with it and comes back from there. (card text, for review)
- `aegis-of-the-ocean-dragon-lord` - "Until the End Phase" lasts through the
  End Phase's effects, to the turn's end: the protection is `this_turn(...)`
  for the face-up Level 3 or lower WATER monsters you control as it resolves
  and any that arrive later. Battle and effect destruction are both covered.
  (card text, for review)
- `forgotten-temple-of-the-deep` - Its name is "Umi" while it is face-up on the
  field (`name_becomes(umi)`), so "Umi" cards (Torpedo Fish, Invader of
  Darkness) count it; only the name, not Umi's own boosts (the card says so).
  The monster it banishes comes back in the End Phase of that turn only if the
  monster is still banished then. (card text, for review)
- `water-hazard` - The ignition effect works from the Spell and Trap Zone, in
  your Main Phase, with no monsters on your side to activate and to resolve.
- `the-world-tree` - It is three effects, each paying 1, 2 or 3 Flower
  Counters (the text's "any number" is those three amounts, no more can be
  used at once); the player says which when more than one can be used
  (`prompt:` on each). The Counter is put on once for each destruction batch
  that destroyed face-up Plants, whatever their number (`left_as_race`):
  "each time a face-up Plant-Type monster(s) is destroyed" is one trigger for
  monsters destroyed together. The 400 ATK/DEF gain stays when the card
  leaves. (card text, for review)
- `gigantic-cephalotus` - "Each time a Plant-Type monster is sent from the
  field to the GY": once for those sent together (`monsters_left_field`),
  face-up as it left; Cephalotus's own departure doesn't count. The 200 ATK
  lasts while it is face-up. (card text, for review)
- `tytannial-princess-of-camellias` - Two effects: negating a Spell/Trap
  Card's activation (`card_activated`) and a monster effect's (`activated`);
  "targets a card(s) on the field" needs the activation to target a card
  there. The Tribute is the cost (any face-up Plant, itself too). (card
  text, for review)
- `dna-checkup` - The opponent declares the two Attributes, the second not the
  first; the face-down monster is then revealed: if its Attribute is one of
  them the opponent draws 2, if not you draw 2. (card text, for review)
- `fish-depth-charge` - Yugipedia's text (Tribute 1 Fish, target 1 card,
  destroy it, draw 1 if you did) is used: the Tribute is the cost, the card
  is targeted as it activates. (card text, for review)
- `red-eyes-wyvern` - The text is the PSCT one ("Red-Eyes" Normal Monster
  from the GY or Deck...). The exception for "Red-Eyes B. Chick" that some
  printings carry is left out: that card is not in the card pool. (card
  text, for review)
- `amazoness-scouts` - The text is the OCG Quick Effect one: it affects
  the "Amazoness" monsters you control as it resolves (`this_turn(..., current)`),
  and needs another one to Tribute itself for. (OCG text, for review)
- `card-of-demise` - Follows ygopro's script: it can't be activated if its
  player already Special Summoned this turn (the cost then forbids further
  Special Summons for the turn). The opponent takes no damage of any kind for
  the rest of the turn, and the End Phase sends the whole hand to the GY.
  (ygopro, for review)
- `giant-rex` - Its banished effect works from any zone it was banished from,
  and is "you can": the player is asked. It gains 200 ATK for each banished
  Dinosaur of its controller's at that moment, itself no longer banished.
  (card text, for review)
- `juragedo` - The Quick Effect "Special Summon from your hand during the
  Battle Step" works in either player's Battle Step (`battle_step()`); "gains
  1000 ATK until the end of the next turn" is until the end of the turn after
  this one (`end_of_next_turn`). (card text, for review)
- `ancient-dragon` - "By a direct attack": a battle against a monster doesn't
  count, nor damage from an effect; the Level and ATK rises stay while it is
  face-up. (card text, for review)
- `soul-charge` - Any number of monsters up to the free zones; it costs 1000 LP
  for each one that was Special Summoned; its player has no Battle Phase that
  turn (`no_battle_phase`, a cost) and can't activate it after having had
  one. (card text, for review)
- `dark-renewal` - The summoned monster and the Spellcaster are chosen as it
  activates; if either is gone as it resolves, nothing happens. The DARK
  Spellcaster is Special Summoned only if the player says yes and has room.
  (card text, for review)
- `half-or-nothing` - The attacker's controller chooses the mode as the effect
  resolves; the halving applies to every monster they control at that time
  until the end of the Battle Phase. (card text, for review)
- `roulette-spider` - A Quick-Play Spell answering an attack declaration (the
  engine now allows that, besides Traps): rolls 1 to 6; 3 and 4 change the
  attack target and calculate damage with the chosen monster; 5 negates the
  attack and deals damage equal to the attacker's ATK. (card text, for review)
- `attack-guidance-armor` - The mode is chosen by the optional target: choose a
  monster on either field to change the attack target to it (the attacker's
  controller's own monster is then a target the attack is aimed at, and
  damage calculation is performed); choose none to destroy the attacking
  monster. (card text, for review)
- `toon-cards` - A Toon monster in a hand, Deck or GY is recognised by its Type
  (`toon`); on the field it must be face-up. Comic Hand's controlled monster
  is "treated as a Toon" (`treated_as_toon`), so Toon World's rules apply
  to it. "Toon Dark Magician"'s discard is any "Toon" card (`archetype("Toon")`),
  the Special Summon excludes itself. (card text, for review)
- `swamp-mirrorer` - Declares any Type and any Attribute from the lists the
  game has, Divine-Beast and DIVINE included (as ygopro, RACE_ALL and
  ATTRIBUTE_ALL), as it is activated; it is a Normal Monster of that Type
  and Attribute while in the Monster Zone and still a Trap Card. It needs a
  free Monster Zone to be activated. (ygopro, for review)
- `tiki-curse` - The destroying works only if Tiki Curse Special Summoned
  itself (not by "Magical Hats"); another Trap Card that is a monster of the
  same controller battling an opponent's monster that is still on the field
  after damage calculation is what it answers. A Trap monster destroyed in
  that battle doesn't set it off (the engine needs it on the field). (OCG
  rulings, for review)
- `rogue-s6-unscripted` - None left: the Egyptian Gods, Tiki Soul, Tiki
  Peace, Ms. Judge, Proton Blast, Cybernetic Fusion Support, Legion the
  Fiend Jester and The Seal of Orichalcos are scripted (their own rules).

## 12. Language design

For anyone adding syntax (see IMPLEMENTING_CARDS.md, Addendum A).

- `structure-over-prose` - Blocks of `field: value;`, steps separated by
  `,`. Braces, `;` and `,` delimit everything; whitespace and newlines
  mean nothing. (user, was D1, D2, D7)
- `not-lua` - No general-purpose language: YGOScript stays a card
  language, compiled. (user, was D5, D27)
- `design-for-a-good-engine` - Design the syntax for a good Yu-Gi-Oh
  engine, not today's structs: the engine can change. (user, was D4)
- `card-names` - Cards are snake_case names (`armed_dragon_lv5`): lower
  case, each run of other characters one `_`, apostrophes dropped. The
  compiler looks them up in `cards.db`; unknown or ambiguous is an error.
  (user, was D6, D28)
- `name-it-for-what-it-does` - Name an effect or function for what the
  card does, not the concept (`level_up` was wrong for Armed Dragon LV3's
  Standby trigger). (user, was D8)
- `labels-are-text` - `label:` is free text, not an identifier. (user, was
  D10)
- `zones-belong-to-players` - `$user.graveyard`, `$opp.hand`. Players are a
  bit mask: `$user | $opp` is both, and there is no `$both`. Write a zone
  of both as `($user | $opp).monster_zone`. (user, was D3, D51)
- `and-or-not` - In filters and zones, `&` is and, `|` is or, `!` is not.
  (user, was D23)
- `constants-are-upper-case` - `race == WARRIOR`, `attribute == LIGHT`,
  summon kinds `NORMAL | FLIP | SPECIAL`. A monster with several Types
  matches each. (for review, was D47)
- `named-arguments` - Options are `name = value` after the positional
  arguments: `target(..., 1, select = true)`. (user, was D50)
- `one-instruction-per-action` - Each action is its own function and
  opcode (`destroy`, `send_to_graveyard`, `discard`, `tribute`, `banish`),
  each with its own event and animation; not one general `move`. (user,
  was D31, D58, D68, D79)
- `procs-and-templates` - `proc name(params) [ steps ];` for steps cards
  share, `template name(params) effect { ... }` for whole effects, both in
  `core/scripts/procs.ygo`. A template has no label. `label: same;` reuses
  the previous effect's label. They expand before compiling, so the
  bytecode is the same. (for review, was D206, D207, D208)
- `count-compiles-to-exists` - `count(f, z) > 0` (and `>= 1`, `!= 0`, `==
  0`, `< 1`) compiles to `exists`, which stops at the first match. (for
  review, was D212)
- `phases-belong-to-players` - `during($user.standby_phase)` is
  `during(phase($user, standby_phase))`. (for review, was D210)

## 13. Bytecode and files

- `everything-is-bytecode` - The whole card compiles to bytecode, header
  fields (label, speed, optional) included; strings are inline,
  length-prefixed UTF-8. (user, was D29, D33)
- `card-files` - `cards.dat` (entries, each starting with its length, and
  a source map in the header, shipped in release) and `cards.idx` (a
  sorted index, binary-searchable, keyed by card code; `.idx` headers say
  what their keys are). Sigils compile to `sigils.dat`/`sigils.idx`.
  (user, was D30, D32, D34, D36, D38)
- `file-version` - The files carry the game's version as 3 bytes; the game
  loads only its own version. A release compiles them for its tag
  (`docs/RELEASING.md`); recompile after raising `Cargo.toml`'s. (user, was
  D35)
- `the-compiler-ships` - The compiler is in the game (Pure Chaos compiles
  generated sigils on the spot); the build uses the same one. (user, was
  D37)
- `smart-shorts` - Opcodes and small operands are smart shorts: one byte
  under 128, else two. Card codes are fixed `u32`. Code addresses are fixed
  `u16`. (user, was D39, D41, D49)
- `rogue-opcodes` - Opcodes `0x4000..=0x7FFF` are kept for Rogue Mode:
  only a sigil or curse (`sigils.dat`) may use them, and a card that does is
  refused. (user, was
  D40, D42)
- `the-vm-runs-every-effect` - The old JSON effect engine is gone: every
  effect is a script run by the VM, and each VM action is the engine's own
  code. (user, was D64)

## 14. Relics, sigils and curses

How Rogue Mode's relics, Spirit Mode's sigils and curses behave in a Duel. "Sigil" below
means all three, as in the rules' keys.

- `sigil-effects-use-the-chain` - A sigil's effect that triggers or is
  activated starts a chain, and players can respond to it like any other
  effect. Its stat boosts and lasting rules just apply, with no chain.
  (user) The exceptions below don't.
- `sigils-without-a-chain` - These 11 (and Undying Legion's note of which
  Zombie fell, which does nothing by itself) use no chain, as in the old engine.
  Eight are a Summon you perform, like a monster's own summoning procedure,
  so the Summon itself can be negated: Spirit Sanctuary, Oblivion Fusion
  Destruction, Unbound Rite, Fusion Time, Spiritual Retribution, Silent Rite,
  Soul Fusion and Guardian's Call. The other two are Agents of Heaven (as you
  activate a Field Spell) and the curse Ojamagic (Standby Phase). (user)
  The eleventh is Seal of the Sun: it also applies to the Egyptian Gods, whose
  Normal Summon nothing can answer. As upstream. (for review)
  A declaration as the Duel starts uses none either (rule
  `sigils-declare-as-the-duel-starts`).
  Spirit Mode has its own rule: `spirit-mode-chain-links`.
- `sigil-trigger-order` - Effects that trigger at the same time, sigils' and
  cards' alike, go on the chain in the official order: the turn player's
  mandatory effects, the other player's mandatory effects, the turn player's
  optional ones, then the other player's. Nobody is asked to order sigils or
  curses: a player's go on in a fixed order, the curses first and then the
  sigils, each as `curses.json` and `relics/*.json` list them
  (`SigilCard::place`; for those in no list, their order in the sigil zone).
  (user) The last on resolves first, so a player's sigils work before what a
  curse does to them. (for review)
  Their cards' effects go on after their sigils'. The player is asked for an
  order only when two different cards of theirs have effects that can be
  used; copies of one go on in any order. Other effects than those that start
  the chain wait for it to resolve.
- `sigils-answer-cards` - "Activates a card or effect" means a card: sigils
  don't answer each other's activations, which could go on forever. Those
  that answer an activation go on that chain right above it, before the other
  player may respond. (user)
- `healing-echo-and-vampires-feast` - Neither adds its 200 LP to LP gained by
  any effect of the other, Vampire's Feast's battle healing included, nor by
  another copy: they would set each other off forever. Both texts say so. As
  upstream (one label for both). (user)
- `sigils-are-not-cards` - A sigil is not a card: not a Spell, Trap or
  monster, never on the field, never targeted, destroyed or counted. So no
  card's protection stops a sigil's effect, not even "unaffected by card
  effects" or "cannot be targeted by card effects". (user)
- `only-sigils-negate-sigils` - No card can negate a sigil's effect. Only
  another sigil or a curse can (Relic Seal), when its own text says so.
  (user)
- `sigil-boosts-add-up` - Several boosts to the same monster are added
  together, two copies of the same sigil's included (Magic Mirror). (user)
- `sigil-copies-have-their-own-uses` - Each copy of a sigil has its own "once
  per turn" and "once per Duel" (Magic Mirror, Copycat Mirror). (user)
- `limited-rules-are-used-when-needed` - A lasting rule with a limit is used
  only when it changes something, and after any unlimited one that does the
  same: Gaia Plate's protection when the monster would be destroyed by battle,
  Restless Stone when the monster came this turn, Court Audience's Jack's
  Knight when it is Summoned with no Tribute. A Knight uses Court Audience's
  additional Normal Summon before the turn's own, which stays for another
  monster (upstream asks which to use; the answer changes nothing). (user)
- `sigils-that-change-what-monsters-are` - The Transplants, Attribute
  Mutation, DNA Rewrite, Unstable DNA, Genetic Override and Name Changer
  change their player's monsters (by who controls them, on the field) in the
  hand, Deck, GY and face-up on the field, and all but the Transplants in the
  Extra Deck and banished. A face-down monster on the field is what is printed
  on it. What comes later replaces what came before, in this order: (user)
  1. What is printed. "Every Type" or "every Attribute" (Attribute Mutation,
     Genetic Override, Perfect Adaptation) and Cold Blood's Types add to it.
  2. DNA Rewrite's Type, and all the Transplants' Attributes together: with
     Attribute Mutation too, only the Transplants' are left.
  3. What was declared last as the Duel started (Unstable DNA, the opponent's
     Genetic Override).
  4. A card on the field, on face-up monsters (DNA Surgery, DNA Transplant,
     Scroll of Bewitchment). A Trap Monster's own Type and Attribute are added
     instead.

  An archetype is added, never replaced. A "Harpie Lady" card is a "Harpie"
  card. "Toon" also makes them Toon monsters: they are attacked like Toons,
  but gain no Toon's effects.
- `field-spell-types` - Cold Blood reads what is printed on the face-up Field
  Spells of both players, negated or not: the Types they give ATK/DEF to, not
  those they take it from. As upstream does. (user)
- `sigils-declare-as-the-duel-starts` - A sigil that declares a Type or an
  Attribute at the start of the Duel asks in the first turn's Draw Phase,
  after the opening hands, the turn player's sigils first. No chain, each copy
  its own declaration, kept all Duel. As upstream does. (user)
- `sigil-copies-that-share` - The exceptions: these apply once however many
  copies there are. Their text says so right after the effect, as "(This
  applies to all Stand Tall relics.)"; write that note for any new one. (user)
  The list is read from upstream's code and the old engine. (user)
  - One use between the copies: Restless Stone, Let's Go Gambling, Court
    Audience (both effects), Harpie Lady Sisters' Nest (the protection).
  - Spent together on the same activation: Solemn Relic, Royal Guard.
  - The named card is added once: Gadget Stronghold, Metal Coating, LEVEL UP,
    and the fusions Necrovalley Throne, Gadget Gadget, Machine King's Coating,
    Level Up Chain, Grandmaster's Scroll.
  - Not doubled: Stand Tall, Reversed Remedy, The Third Gate (one count) and
    Sword and Shield (two would switch back).
- `sigils-in-your-main-phase` - A sigil effect you activate is used in your
  own Main Phase, when nothing is on the chain, unless its text says
  otherwise. Its cost ("You can Tribute 1 ...;") is paid even if the effect
  is then stopped, and that uses it up.
- `unaffected-by-cards-not-sigils` - Blue-Eyes Radiance's Shining Dragon is
  unaffected by every other card's effects, its player's too: destruction,
  removal, ATK changes, position. It can still be targeted, Tributed, used as
  a material and beaten in battle. Sigils and curses still affect it (rule
  `sigils-are-not-cards`). "Your opponent's next turn" ends with that turn's
  End Phase.
- `treated-as-is-in-addition` - Tainted Goddess' Blessing: the two monsters
  keep their own names too, and the first one chosen is the first material
  listed. It lasts the turn, for any Fusion Summon.
- `copied-while-face-up` - Perfect Adaptation's copy (name, Level, original
  ATK/DEF) ends if the monster is turned face-down or leaves; Mimicry's ends
  with the turn. Only what the text lists is copied: no effects, Type or
  Attribute. Boosts go on top.
- `oblivion-gives-back-what-it-can` - Oblivion Fusion Destruction returns the
  leaving Fusion Monster's own materials, however it was Fusion Summoned, from
  your GY or banishment. With too few zones you pick which.
- `jin-trio-each-has-the-negate` - The negate is an effect each of "Sanga of
  the Thunder", "Kazejin" and "Suijin" gains, so it is once per turn for each
  one you control, and you pick whose is used. It answers a Trap Card or a
  monster effect (not a Spell since upstream's change of 2026-12-19), but not
  a Counter Trap: it is a Quick Effect there. As upstream. (user)
- `maelstrom-once-per-turn` - Maelstrom returns 1 card once per turn: your
  WATER monsters share the one use. As upstream. (user)
- `fused-sigils-replace-their-pieces` - A fusion's pieces are used up, so in
  the Duel only the fusion's own text and limits exist: it shares no "once
  per" use with a piece, and has a piece's effect only if its text says so.
  As upstream (ygo-rogue-duelist `relic_fusions.py`, `fuse`). (user)
- `order-of-the-start-of-the-duel` - The order is: (user)
  1. Each player draws their opening hand: 5, and what their sigils and
     curses add or take away, all added together (at least 0).
  2. The first turn's Draw Phase: effects "at the start of the Duel", the turn
     player's first, then the opponent's (rule `sigil-trigger-order`). They
     use the chain. Then the normal draw, if there is one.
  3. The first turn's Standby Phase: "during either player's Standby Phase"
     effects of both players, the turn player's first. "Your first Standby
     Phase" is turn 1 for one player and turn 2 for the other.
- `once-per-duel-from-the-deck` - "Once per Duel, during either player's
  Standby Phase, if you have "X" in your Deck" triggers at the first Standby
  Phase with that card in the Deck (and a free zone, if it is placed). With
  none it is skipped and the use is kept for a later one; no card is made up.
  It is mandatory. A card named or taken "at random" isn't chosen by the
  player; the Deck is then shuffled. As upstream. (user)
- `placed-is-not-activated` - A card a sigil places face-up isn't activated:
  no cost, no "when activated" effect, nothing can negate its activation.
  Heavenly Court's Field Spell **is** activated, on a chain of its own right
  after the sigil's effect; if it can't be activated it is only placed. (user)
- `sigil-hand-size-limit` - In this order: a limit a card on the field sets
  (Enervating Mist: 5) or the 6 of the rules; sigils' "Your hand size limit
  is N", when no card sets one: the lowest N below 6, plus what each N above
  6 adds to 6 (3 and 8 together: 5); then every "increased by" and "reduced
  by"; at least 0. "No limit" (Infinite Cards) beats them all. (user)
- `extra-normal-draw` - "Draw 1 additional card for your normal draw" doesn't
  add up between copies or sigils: the highest counts (2 cards). Only the
  normal draw, not effects that draw. As upstream. (user)
- `one-replacement-for-the-normal-draw` - Only one effect replaces a normal
  draw: once it is given up, Destiny Draw or Freed the Matchless General
  can't be used for it too. (user)
- `only-draws-from-the-deck` - Mulligan's Offer: an effect that would add a
  card from its player's Deck to the hand can't be activated, or adds nothing
  if it must be, the sigils' own too.
  Drawing, Summoning from the Deck and adding from the GY still work.
- `mulligan-any-number` - "Any number" is 1 or more; for none, decline the
  effect. As many are drawn as were returned.
- `ninjas-destroyed-together` - Grandmaster's Scroll Summons once for all the
  Ninjas one effect destroys, and the new one has none of their names. As
  upstream. (user)
- `sphinx-cards` - "Sphinx" cards are those with Sphinx in their name,
  Criosphinx and Hieracosphinx too. "Mentions "Sphinx" in its text": Pyramid
  of Light and Exxod, Master of The Guard. As upstream. (user)
- `order-of-damage-changes` - Damage is changed in this order.
  Effect damage: (1) turned into LP (`reversed-remedy-and-effect-reverser`);
  (2) stopped by a card (Des Wombat, Hallowed Life Barrier); (3) the sigils'
  multipliers, multiplied together, then rounded down once; (4) "reduce that
  damage by 400", each copy, never below 0; (5) "you take no damage instead"
  (Fire Extinguisher, Doomsday Clock), used only if damage is left; (6) the
  curses' multipliers, rounded down once. Battle damage: (1) all that cards do
  to it; (2) made effect damage (`scorching-strikes`); (3) the sigils'
  multipliers; (4) Straw Doll; (5) the curses'. Only then is damage taken, and
  only damage above 0 sets anything off. As upstream. (user)
- `scorching-strikes` - The opponent's battle damage is effect damage from the
  start: nothing that changes or answers battle damage applies, everything for
  effect damage does. It is halved once whatever the copies, and is never
  turned into LP. Damage a card makes effect damage already (Gravekeeper's
  Vassal) is not touched. As upstream. (user)
- `damage-echo-and-scorched-hourglass` - Neither answers damage from any effect
  of the other, nor of another copy, the Hourglass's own Standby Phase damage
  included: they would set each other off forever. For the same reason Dark
  Room of Nightmare doesn't answer them; they do answer Dark Room. (user)
- `retribution-ward` - What a Ward takes off is inflicted right after, with no
  chain, and is never reduced by a Ward. If the rest of the damage takes its
  player's last LP, they lose first and nothing is inflicted. As upstream.
  (user)
- `fire-extinguisher` - Only damage from a card's effect; a sigil's or curse's
  doesn't use it up. As its text says.
- `doomsday-clock` - It stops the first effect damage each turn, a sigil's
  too. What it stopped is added to its next strike only, and is spent by it
  even if that strike is stopped or turned into LP; such a strike doesn't
  raise it either. Each copy counts its own. As upstream. (user)
- `order-of-lp-gains` - A player who can't gain LP gains none, and it isn't
  turned into anything (Zombie's Bargain). Else a gain turned into damage
  (Bad Reaction to Simochi, Reversed Remedy, Effect Reverser) is effect damage
  from there on, never turned back. Else the sigils' multipliers, then the
  curses' (Withered Hope), each rounded down once. As upstream. (user)
- `reversed-remedy-and-effect-reverser` - Several Reversed Remedies are one;
  one with an Effect Reverser cancel out. The LP gained is the damage before
  anything changed it, and Withered Hope doesn't halve it (Zombie's Bargain
  does stop it). As upstream. (user)
- `order-of-lp-costs` - Each Jammer and Trapbound Idol is a payment of its own
  ("each time you pay LP" answers each), made as the card or effect is
  activated and before its own cost. Without the LP for all of it together it
  can't be activated; a mandatory monster effect then does nothing. A
  monster's upkeep and summon procedures aren't activated, so they cost
  nothing more. Spell Economics doesn't waive them. As upstream. (user)
- `reversed-remedy-costs` - LP costs can always be paid, whatever the
  player's LP, and are LP gained instead: nothing is paid, so nothing answers
  it. Effect Reverser leaves costs alone. As upstream. (user)
- `losing-lp` - "Each time you lose LP" (Heartstrings) is damage and LP costs,
  not an effect that says "lose LP". As upstream. (user)
- `fusion-fever` - A monster whose Level needs a Tribute (Level 5 or higher)
  can't be Normal Summoned or Set at all, even by a way without Tributes
  (Jack's Knight with Court Audience, Swift Gaia, Mausoleum of the Emperor) or
  by an effect. Level 4 or lower ones can, and Tributing for a Ritual Summon
  or a cost is allowed. As upstream. (user)
- `demonic-pact` - The cost prevented is one "Pandemonium" spared and the
  player chose not to pay. "For an Archfiend card" is the card whose cost it
  is, not Chain Energy's or a Jammer's LP. As upstream. (user)
- `coin-and-die-sigils` - They are for coins and dice tossed by an effect of
  their player's, any card's or sigil's: an "Archfiend"'s die is its
  controller's, and both of Dice Jar's dice are its user's. The order: Divine
  Gambler's player chooses the result (one for all the coins or dice tossed
  together, asked before the toss and after a call), else it is random with
  the weights; then each player who can have it tossed again is asked, the
  turn player first, Let's Go Gambling before Second Coin Toss or Dice
  Re-Roll. One tossed again is chosen or weighted again. Let's Go Gambling is
  one use a turn for all copies, and saying no uses nothing. In Dice Jar it
  rolls both dice again; Divine Gambler chooses only its user's own die, and
  the other is just random; Weighted Dice weighs each player's own die. As
  upstream. (user)
- `graceful-and-skull-dice` - It answers the first die of its player's effects
  whose result stands each turn, not one that is rolled again; of dice rolled
  together, the first (in their own Dice Jar their die, and nothing in the
  opponent's). As upstream, but it goes on the chain after the effect that
  rolled (rule `sigil-effects-use-the-chain`). (user)
- `jesters-coin` - The last toss applies to all monsters its player controls,
  whenever they came, until their next Standby Phase tosses again. Before the
  first toss there is no change. As upstream. (user)
- `phoenix-feather` - LP really become 0, then 1,000 at once: by battle,
  effect, cost or "lose LP", and by Self-Destruct Button, where only the other
  player then loses. The damage counts as inflicted. It isn't LP gained, so
  nothing changes or answers it. It doesn't save from any other loss (no card
  to draw, Exodia). With two such sigils the first one owned is used first,
  and only the one that saved its player is used up or pays its coins. As
  upstream. (user)
- `counts-across-duels` - Ritual Scar and Grand Ritual Altar share one count
  of the Ritual Summons made while the run has either; a Ritual Summon counts
  for the boost at once. Ominous Clock counts every turn of every Duel, both
  players', this turn included, while the run has it. A Duel that is lost or
  left counts nothing toward another. As upstream. (user)
- `given-tokens` - The ATK/DEF a sigil gives its Token are its original
  ATK/DEF, read from the field as the effect resolves; what changes ATK/DEF
  then adds to them. The Level, Type and Attribute it is given replace the
  printed ones and those a sigil gives its player's monsters (Attribute
  Transplants, DNA Rewrite), but a Type or Attribute declared later by a card
  (DNA Surgery) replaces them. They stay while the Token is face-up. A Token
  that copies a monster by a card (Cloning, Physical Double) is the same. As
  upstream. (user)
- `clone-token` - Machine Duplication and Machine King's Coating make their
  own "Clone Token", always a Machine; Cloning's is another. Level 1 when the
  monster has no Level. As upstream. (user)
- `moth-brood` - The Insect with the highest ATK is known without asking; if
  several share it, their player picks one. Half its ATK/DEF is rounded up,
  Machine Duplication's half is rounded down. The Token is EARTH. As upstream,
  which takes the first of a tie. (user)
- `eternal-garden` - Each face-up Plant destroyed, by battle or effect, gives
  its own LP and Token; a face-down one gives nothing, and neither does a
  Token (else the Dandelion Token would replace itself for ever). The LP are
  gained even with no free Monster Zone. As upstream. (user)
- `scapegoat-pasture` - Its Sheep Tokens have none of Scapegoat's
  restrictions: they can be Tributed for a Tribute Summon and change position.
  In its player's Standby Phase they must pick a monster if they control a
  face-up Token; it may be one of the Tokens. A Token Summoned later that turn
  isn't changed. As upstream. (user)
- `token-resonance` - Each gain counts again: Equip Cards, Field Spells, other
  sigils, this turn's and lasting gains. Losses, "becomes" and doubled ATK
  (Limiter Removal) count once. Two copies give the gains three times, not
  four. As upstream. (user)
- `reversed-might` - The ATK and DEF each face-up monster started with are
  swapped, a Token's and a Trap Monster's too. What a card later makes its
  original ATK/DEF stays as that card says, and gains come on top. Shield &
  Sword swaps them back for its turn. Face-down monsters keep theirs. As
  upstream. (user)
- `shield-breaker` - Only the Normal Set is stopped: a Special Summon in
  face-down Defense Position, or a card that turns a monster face-down, still
  works. Amplified, its player can't activate an effect that Special Summons
  only in Defense Position or lets the monster be face-down, on either field
  (Scapegoat, Ojama Trio, Spear Cretin, Cyber Jar, Magical Hats); one where
  they choose Attack or Defense Position can only be Attack. That is
  upstream's list of cards, and Dandylion, which its text covers but the list
  leaves out. A sigil's own Summon in Defense Position doesn't happen. (user)
- `time-limit` - It starts as the boss's first turn starts, with no chain and
  no cost: turn 1 if they go first, else turn 2, in the Standby Phase if the
  Draw Phase is skipped. That turn is the 1st; they win at the end of the 20th,
  or the 15th amplified. A Final Countdown they activate themselves later
  starts no second count. As upstream. (user)
- `tribute-payment` - Each copy adds 1 Tribute to a Tribute Summon or Tribute
  Set, a monster's own ways included (the Gods' 3, Behemoth's 1). A monster
  that needs none, or is Summoned without Tributing, and Tributes that are a
  cost or for a Ritual Summon don't change. A monster worth 2 Tributes (Kaiser
  Sea Horse) still is. Mausoleum of the Emperor asks for the LP of the usual
  number. Amplified, none can be done, but Summoning without Tributing still
  can. As upstream. (user)
- `ashen-droll` - From when the Duel has started: the opening hand and what
  sigils add as it starts are untouched. An effect that would add a card that
  can't be added isn't activated, unless it must be (Sangan), and then adds
  nothing; so for Mulligan's Offer. Amplified, the GY and banished cards are
  closed too, but cards still return from the field to the hand; the only draw
  is the normal one, 1 card whatever adds to it. As upstream. (user)
- `ojamagic` - The Tokens come with no chain, as many as there is room for.
  Each deals its controller 500 (amplified 1,000) once, whatever the number of
  copies, each time it leaves the field: destroyed, Tributed, returned or
  banished. A change of control doesn't count, and the new controller takes the
  damage later. They are upstream's own "Ojama Token", without the 300 of
  Ojama Trio's. As upstream. (user)
- `opponents-sigil` - From Challenge level 5 every opponent has the sigil of
  the Type most of their monsters are, and it gives those monsters only ATK:
  300, Demonic Sword's 200 to all, Divine Might's 1,000. It is a sigil as any
  other, after the copies Relic Mirror gives them. As upstream. (user)
- `pure-chaos` - Pure Chaos's effect is rolled for the run's Deck, from 31
  templates (`core/src/rogue/pure_chaos.rs`). Each writes its YGOScript as it
  is rolled. The script is kept in the run's save and in the Duel's record,
  and compiled as the Duel starts; its label is its text. It is rolled again
  after each won duel, and before one if no card of the Deck is one it is
  about any more, if a Transplant took the Attribute it is about, or if its
  script doesn't compile (a save from before scripts). A card it adds from the
  Deck to the hand is the player's choice, unless every one is the same card.
  What it Sets or Special Summons from the Deck, and the Spell it gets back,
  is random and says so. It triggers once for monsters Summoned at the same
  time, for all of them it is about. "Once per turn" and "once per Duel" are
  each copy's own. As upstream. (user)
- `dark-magician-sigils` - Magician's Bond, Immortal Dark Magic. A "Dark
  Magician" monster is one with that in its name; a card that mentions it has
  "Dark Magician" in quotes in its text, so Dark Magician itself doesn't.
  Magician's Bond adds either, Immortal Dark Magic only one that mentions it.
  Immortal Dark Magic's Normal Summon effect does the half it can when it can't
  do both, and has no limit; its other effect isn't optional, and is once for
  monsters destroyed together, whether by battle or an effect. As upstream.
  (for review)
- `one-less-tribute` - Tribute-Free, Titan's Covenant. Level 7 and higher take
  1 Tribute less, for each copy. A monster that takes 3 by its own text
  (Obelisk, Victory Dragon) takes 2, however many copies. Tribute Sets
  too. As upstream. (for review)
- `sigil-spell-trap-immunity` - Blessing of Mars, Agents of Heaven. "The
  Sanctuary in the Sky" may be on either side. Blessing of Mars stops their own
  player's Spells and Traps too, except the Sanctuary, whose protection from
  battle damage stays. A change to the player ("your monsters cannot
  attack": Swords of Revealing Light) doesn't stop them either. As upstream.
  (for review)
- `sigil-immunity-from-spell-traps` - Invincible and Loyalty cover face-down
  monsters too; Tenacity of the Weak doesn't. Loyalty is only for monsters you
  own: one you took still goes back. As upstream. (for review)
- `one-weakest-monster` - Protect the Weak, Sacrifice the Weak. One monster
  can't be attacked, the leftmost if several tie. With a single face-up
  monster and no other, it can be. With both sigils and only those two
  monsters, no attack can be declared, a direct one neither. As upstream.
  (for review)
- `no-more-spells-or-traps` - Spells No More, Traps No More. Both players' are
  negated: face-up ones and every one activated, even if it left the field
  before it resolves (chained Mystical Space Typhoon). They can still be
  activated. As upstream. (for review)
- `agents-of-heaven` - The Summon from the Deck comes as the Field Spell is
  activated, with no chain, before the opponent can respond; the Field Spell
  resolves after it. Declining doesn't use it up. The Sanctuary is added each
  time you Normal Summon an "Agent" monster and isn't optional. As upstream.
  (for review)
- `gaias-bulwark` - In the opponent's Battle Phase you may change one of their
  monsters, a face-down one too, to Attack Position; only their
  monsters must attack. As upstream. (for review)
- `iron-silence` - Your monsters' effects can still be activated, and their
  costs paid; they are negated as they resolve, from the hand, Deck and GY too
  (Sangan). As upstream. (for review)
- `shield-bash` - Only face-up Defense Position monsters attack. One that loses
  is destroyed, as an attacker is, and its player takes the difference.
  As upstream. (for review)
- `conscription-drum` - Two Normal Summons or Sets each turn; a second copy
  adds none. A Set monster you Flip Summon can attack. As upstream.
  (for review)
- `no-tributes-needed` - Anime Rule #3, Duelist Kingdom Rules. Tributes can't be
  given either. Monsters that take 3 by their own text (Obelisk, Victory
  Dragon) still take 3: unlike Tribute-Free, upstream leaves their own
  procedure as it is. Only a face-up Field Spell of your own counts.
  (for review)
- `berserkers-pact` - One attack more than the monster would have; copies don't
  add up. Every attack must be made if it can be. The Battle Phase must be
  conducted, a monster or not. As upstream. (for review)
- `stars-aligned` - Face-down monsters on your field count with their Level. As
  upstream. (for review)
- `echo-glass` - The copy comes from outside the Duel. A Level 5 or higher
  monster or a Token doesn't use it up; when several are Summoned at the same
  time you pick one. As upstream. (for review)
- `seal-of-the-sun` - For a Divine-Beast Summoned in your own Standby Phase or
  later in your turn, until the end of your next turn's Standby Phase. It
  ends when the monster leaves the field or is turned face-down. As upstream.
  (for review)
- `territory-and-apex-predator` - The loss stays while the monster is face-up,
  whatever becomes of the Beasts. The Beasts are counted as the monster is
  Summoned. Apex Predator's LP are only for the monsters it weakened, and only
  when a Beast destroys one, not a Beast-Warrior. As upstream. (for review)
- `cyclone-crown` - No limit: each Normal or Flip Summon of a WIND monster
  returns a card. The attack can be made direct only while your one monster is
  the WIND monster attacked, face-up. As upstream. (for review)
- `pack-of-tyrants` - The Special Summon has no limit; the second attack in a row
  is once per turn, and isn't optional to gain. As upstream. (for review)
- `union-buster` - Not optional: with a Union that lists the monster in your hand
  or Deck and a free Spell & Trap Zone, you pick one of them. It is
  equipped as by its own effect. As upstream. (for review)
- `almighty-and-stand-tall` - Losses are what effects subtract: Equip Cards,
  Field Spells, "loses ATK", sigils' and curses' too. All of a monster's losses
  are added up, then halved (rounded up: 501 becomes 251) by Stand Tall, whatever
  the copies, or ignored by Almighty; its gains are as ever. Under Reverse Trap
  what would have been a gain is the loss. Almighty also stops the opponent's
  effects that set, halve or switch ATK/DEF (Shrink, Mirror Wall), a rise too;
  its own player's still apply, as upstream. Upstream lets losses it works out
  anew each time through, to be faster; here the text holds for all. (for
  review)
- `field-amplifier` - The Field Spell must be its player's, face-up and not
  negated. What it adds to monsters on either field counts again, as upstream;
  what it subtracts doesn't. (for review)
- `the-third-gate` - One count for both players' cards, however many Gates and
  whoever has them. Cards sent together are counted one after the other. Tokens
  and cards already banished by another effect aren't counted. A cost that
  sends a card to the GY can still be paid. (for review)
- `normal-summon-in-defense` - Anime Rule #1, Labyrinth Bastion. The position is
  chosen as the Summon is made, before the Tributes; it can't be taken back.
  Not for a Set, a Flip Summon or a Special Summon.
- `labyrinth-bastion` - All battle damage the opponent took this turn, by any
  monster; from 2 up, half of it rounded down, in your own End Phase only.
- `dimensional-sovereign` - Every banished card counts, either player's, a
  Spell or a face-down one too. (as upstream)
- `undying-legion` - The first Zombie each turn that battle destroys and that is
  in your GY then is the one that comes back, in either player's Battle Phase,
  in the position you choose. No free zone or not summonable then: it stays.
  LP you gain are halved, rounded as every LP multiplier.
- `living-traps` - A Trap Monster is a Trap Card that is a face-up monster. The
  first time you Special Summon one uses up the Set, taken or not. The one Set
  has another name; it can't be activated that turn. (as upstream)
- `harpie-nest` - Once each turn, whatever the copies: all face-up "Harpie"
  monsters one effect would destroy stay, or the one in a battle (its battle
  damage is taken). Not a sigil's destruction (rule `sigils-are-not-cards`).
- `substitution-jutsu` - It goes on the chain of the activation. The monster
  is back in the hand before that effect resolves, so it doesn't apply to it.
  With no other "Ninja" to Summon, or no zone, it is still returned.
- `copycat-mirror` - A card of the same name, not a Token of it (a Token's copy
  is a Token), with nothing the monster gained; it is yours and goes to your GY.
  A Trap Monster can't be copied. Of monsters Summoned together you pick one.
  Its other half, the copy of a sigil, is made before the Duel. (for review)
- `royal-guard` - The lock is on every name the card had as it was activated,
  in the hand, on the field and in the GY; it can still be Set or Summoned.
  A mandatory effect of such a card doesn't activate. Copies negate once.
- `inherited-blade-and-legacy` - Any Equip Spell that monster had that is in
  *your* GY, whoever controlled the Spell. It is equipped, not activated, and
  only to a face-up monster it could be equipped to, with a free Spell & Trap
  Zone. Several: each goes where you choose, or stays. Declining keeps
  Inherited Blade's use for the turn. (for review)
- `ritual-sigils` - Ritual Archive: the Ritual Monster may come from the Deck
  (shuffled after). Corpse Ritual: material from the GY is banished, from the
  hand or field Tributed, in any mix; also for a sigil's Ritual Summon (Silent
  Rite, Unbound Rite). Thousand-Hand Rite: Ritual Monsters are moved to the
  Extra Deck before the opening hands and at every Draw Phase, so one shuffled
  back is only in the Deck till then; a Ritual Spell's material from the hand
  or GY is then banished, from the field still Tributed. A Ritual Monster in
  the hand is Summoned the usual way. Its 2 cards are for each time, not each
  monster of one time. (as upstream, for review)
- `fusion-gate-sigil` - Any monster counts as any material, but as many are
  needed as the Fusion Monster lists; also for one that takes only the named
  materials. The Standby Phase's Summon isn't optional, needs an empty field
  (a face-down monster counts) and can't bring one that can only be Summoned
  by its own procedure. It is a Fusion Summon with no materials: De-Fusion
  returns the monster and Summons nothing. (as upstream, for review)
- `illusionary-tribute` - Any Spells/Traps you control, face-up, Set or in the
  Field Zone, mixed with monsters. One Tribute Summon or Set, however many of
  them it takes, uses it up; one with monsters only doesn't. Each is worth 1
  Tribute. (as upstream)
- `gadget-call` - Not optional. The effect must add exactly 1 "Gadget" monster
  other than itself, from the Deck or GY; you choose the position. With no free
  zone, or if it can't be Special Summoned, it is added to the hand and the use
  is kept. The Summoned one's own search then follows. (as upstream)
- `set-spells-as-quick-play` - Such a Spell can answer an activation or a Summon
  as a Quick-Play one could, whatever its kind. Spell Sanctuary holds for Field
  and Quick-Play Spells too; effects of face-up Spells aren't activations of the
  card. Spell Ambush takes back only one that resolved: negated, or staying on
  the field (Equip, Continuous, Field), it isn't. (as upstream, for review)
- `narrow-gate` - The leftmost and rightmost zones of both players, whoever has
  it; copies close no more. Field Zones are open. (as upstream)
- `spirit-mode-chain-links` - In Spirit Mode a sigil's, group's, passive's or
  buff's effect starts a Chain Link only if its text has a colon, a semicolon
  or "Once per turn, you can" / "Once per Duel, you can". Any other just
  happens, with no response to it: "Each time you activate a Spell Card, place
  1 Spell Counter". Rogue Mode's keep the rules above. (user)
- `spirit-counters` - The Spell Counters on a Duel Spirit. It isn't on the
  field: cards that remove Spell Counters from your field, or count them, don't
  see its own, but for Ley Line (`ley-line`). It holds 3 at most, 6 while Arcana is Rank II or higher. If that
  falls back to 3, those it has over it stay, and none is placed until it has
  fewer than 3. (for review)
- `moving-spell-counters` - Conduit: the way and the number are chosen as it
  resolves, only among those that can be. A counter that doesn't fit isn't
  moved. Moving is removing from one and placing on the other: Mana Prism
  answers it once. (for review)
- `ley-line` - Taking any of the counters from your Duel Spirit removes 1 more
  there, once each time, not for each counter: a cost of 1 takes 2, a cost of
  3 takes 4. (user) How many come from it is said as the card is activated, for an effect as
  it resolves. A card can be activated with too few on your field, or none, if
  your Duel Spirit has the rest and 1 more. The number the card counts (Blast
  Magician's ATK limit) is without that 1. It is one removal, which Mana Prism
  answers once. Not for what a sigil or group removes (Conduit), nor for a
  card that only needs counters on it (Skilled Dark Magician). (for review)
- `inlaid-gem` - Each Spell Card you activate puts 1 on each Equip Card you
  control that is on a monster, either player's, as it is activated. An Equip
  Card being activated isn't on one yet. The ATK is the sigil's: an Equip Card
  whose effects are negated still holds them and gives it. (for review)
- `moonlit-basin` - Whatever way the card left, and however many there were, up
  to what your Duel Spirit can hold. A monster and its Equip Card that leave
  together each give theirs. Counters removed as a cost first are gone. (for review)
- `first-spell-of-the-turn` - The first Spell Card its player activates in a
  turn, either player's turn. One whose activation is negated still was the
  first; it never resolves, so Spellbook's Rank II and III miss it. With Arcana
  it places 2 counters, Arcana's and the passive's. Rank II's draw comes before
  Rank III's Set. (for review)
- `ranks-are-read-live` - A group's Rank is the one it has at that moment: True
  Form raises it while "Dark Magician" is face-up on your field and no longer.
  Arcana's draw or destruction and how much Reflection Mirror destroys go by
  the Rank as they resolve, and the choice is made then. A group that isn't
  active isn't raised. (for review)
- `sent-from-your-field` - Cracked Orb, Reflection Mirror: the monster is
  judged as the card it is in the GY, so one sent face-down counts. Reflection
  Mirror needs a card it could destroy. (for review)
- `knife-storm` - 400 damage for each card a group's effect itself destroys,
  whoever controls it. Cards destroyed because of that (its Equip Cards) don't
  count. (for review)
- `stand-together` - With two monsters with your Duel Spirit's name, each is
  the other's "other" monster: both gain the 500 ATK. (for review)
- `coins-in-a-duel` - "Coins you have", in a Duel, are the run's as it began,
  less those paid in it. Coins earned come after the Duel, so they don't count
  before. Coins paid are gone even if you lose. "If you win the Duel" (Prize
  Belt, Pawn Ticket, Wanted Poster) adds up during the Duel and is paid with
  the reward. (for review)
- `coins-for-battle-and-banishing` - Prize Belt, Wanted Poster and Trophy
  Shelf count a monster destroyed while yours was attacked, and one destroyed
  together with yours. Pawn Ticket counts each card, banished from your GY by
  you, as a cost or by an effect; not one your opponent banishes. (for review)
- `won-from-the-card-roulette` - A card you own with the name of one you won
  this run, whichever copy it is. A card that was rerolled or moved away from
  wasn't won. Your opponent's cards never count, a monster you took control
  of included. (for review)
- `weak-to-an-attribute` - EARTH is weak to WATER, FIRE to EARTH, WIND to
  FIRE, WATER to WIND; LIGHT and DARK to each other. DIVINE has no weakness
  and nothing is weak to it. The Attributes are those the monsters have on
  the field. (user; DIVINE for review)
- `second-spin-is-the-same-roulette` - Pot Luck III's second spin is part of
  the same card roulette: the same cards, with as many wheels. "Your first
  reroll" and "once per card roulette" count over both spins, and what is
  unused after the first is still there in the second. It never spins a third
  time. (for review)
- `ranks-outside-a-duel` - What a Rank does outside Duels goes by the sigils in
  slots: a Rank raised in the Duel (True Form) doesn't change the coins or the
  card roulette after it. (for review)
- `shop-sigils-after-a-duel` - A Spirit Mode sigil that changes the shop
  (Loyalty Card, Shop Sign) works for the shop after a Duel it was in a slot
  for, rerolls included. Put in at the shop, it does nothing until the next
  win; taken out after the win, that shop keeps it. A spare never counts.
  (user)
- `attacks-again-in-a-row` - Baby Dragon's passive. No Chain Link: the monster
  can just declare another attack, at a monster or directly, as long as no
  other has attacked since. Attacks it has of its own come first and don't use
  it up. An attack that was negated still was one. A replay is the same attack.
  Its Level is checked as it attacks again. (for review)
- `small-monsters-as-two-tributes` - Baby Dragon's passive counts for a Tribute
  Set too, as Kaiser Sea Horse. A face-down monster has no Level, so it is 1
  Tribute. Any number of them can be Tributed, each worth 2. (for review)
- `roll-call` - You choose the monster, and must add one if there is one. Both
  players' opening hands are drawn first. (user; the rest for review)
- `manifest-is-one-use` - Manifest's Ranks widen one effect. It is used once per
  Duel, whatever its Rank was then. "Your Duel Spirit's name" is its card's
  name. (user; one use at any Rank for review)
- `on-top-at-the-start` - Of the sigils that work at the start of the Duel, one
  that places a card on top of the Deck (Name Tag) resolves last, so another's
  shuffle (Roll Call) doesn't lose it. (for review)
- `the-only-monster` - Lone Wolf and Thrown Gauntlet count face-down
  monsters and Tokens as monsters you control. A face-down Warrior isn't known
  as one. Outnumbered counts them on both sides. (for review)
- `the-other-knights` - Round Table I counts face-up Warrior and focus monsters
  besides the one that gains ATK, 2 at most. (for review)
- `notched-blade-lasts` - Notched Blade's ATK stays while that monster is
  face-up on the field, 400 at most (user). It gains none if it was destroyed
  in that battle. That total is its own: it doesn't count towards Beanstalk's
  300, and Beanstalk doesn't pass it on. (for review)
- `destroyed-as-the-attack-is-declared` - Dojo II destroys the face-down monster
  before it is flipped, so its FLIP effect doesn't activate. The attack then
  has a replay. (for review)
- `one-direct-attack` - Dojo III is used by the first direct attack that needs
  it: not one at an open field, nor one by a monster that can attack directly
  anyway. A replay is the same attack. (for review)
- `defenders-in-battle` - Wooden Sword holds from the attack's declaration to
  the end of the battle, also against a face-down monster, and while a
  Defense Position monster attacks your Warrior. (for review)
- `after-it-attacks` - Smoke Pellet works at the end of the Damage Step, a
  direct attack included, if the Warrior is still on the field. Turned
  face-down that way, it can be Flip Summoned in Main Phase 2, as after "Book
  of Moon". (for review)
- `top-card-is-banished-face-up` - Straw Hat banishes the top card face-up, once
  each time damage is inflicted. An empty Deck loses nothing. (for review)
- `normal-monsters-and-sigils` - Old Guard, Storybook and their sigils. On the
  field a Normal Monster is a face-up one, a Token included; a Fusion Monster
  with no effect isn't one. A Token never goes to the GY. A Tribute Summon is a
  Normal Summon (Lunch Box); a Set isn't. Old Guard III holds against your own
  card effects too. (for review)
- `different-names-in-the-gy` - Storybook I counts a name once, however many
  copies or artworks of it are there. (for review)
- `storybook-shuffles-as-a-cost` - Storybook II's 3 monsters go back before
  anyone can respond, and the card drawn can be one of them. If the draw is
  negated they stay in the Deck. (for review)
- `judged-as-it-fell` - Tin Soldier looks at the Level the monster had on the
  field as it was destroyed. A Token counts. Without a monster to add, it isn't
  offered and its use is kept. (for review)
- `small-monsters-on-the-field` - Toy Drum, Overwhelming Numbers and the
  lasting effects like them go by the Level a face-up monster has now, so a
  Stepladder's Level 4 takes it out of them. A Token counts. (for review)
- `little-army-returns` - Little Army's Ranks are each once per turn, used in
  your Main Phase, and start a Chain Link. Rank II replaces Rank I; Rank III is
  one more Special Summon, whatever you control. Face-down monsters count as
  monsters you control; Ranks I and II work with none, too (Rank I: user).
  (for review)
- `hornet-nest-tribute` - Hornet Nest I has no limit per turn; the monster must
  be face-up. The damage is by its ATK (Rank II: or its DEF, if higher) as it
  was on the field, gains and losses included. A Token can be Tributed. (for
  review)
- `hornet-nest-in-battle` - Rank III, too, goes by the Level, ATK and DEF the
  monster had as it was destroyed, whichever monster attacked. (for review)
- `battling-a-big-monster` - Giant Slayers I and Tape Measure hold from the
  attack's declaration to the end of the battle, whichever monster attacks. A
  face-down monster counts once it is flipped, before damage calculation. (for
  review)
- `no-traps-against-small-monsters` - Giant Slayers II holds from the attack's
  declaration to the end of the Damage Step, whichever monster attacks: no
  Mirror Force, and no Michizure or Time Machine for a monster destroyed in that
  battle. Trap Cards already face-up keep their effects. While the monster
  attacked is face-down its Level isn't known, so Traps can still answer the
  declaration. (for review)
- `beanstalk-grows` - Beanstalk I works at the start of your Standby Phase, once
  each, on the face-up monsters there then: 300 ATK in all for each monster, the
  user's cap. The ATK stays while the monster is face-up on the field, even at
  another Level; turned face-down or gone, it starts again. (for review)
- `growth-is-passed-on` - Beanstalk II gives the Tribute Summoned monster the
  ATK of every monster Tributed for it, added up, while it is face-up; Rank III
  twice that. Only Rank I's ATK counts, not Watering Can's. Not for a Tribute
  Set. (for review)
- `flips-in-spirit-mode` - Jack-in-the-Box and Popcorn Box answer a Flip Summon,
  an attack and a card effect alike, but only a FLIP monster (user). For an
  attack that is after damage calculation, even if the monster is destroyed.
  Jack-in-the-Box I can't choose a Token. (for review)
- `spring-coil` - Any monster of yours flipped face-up, except in your
  opponent's Battle Phase (user), so not one flipped by their attack. No limit
  per turn; its FLIP effect still resolves. (for review)
- `flip-summoned-again` - Jack-in-the-Box III is only for a monster Flip
  Summoned this turn, once, as Rank I is once per turn. One Normal or Special
  Summoned this turn still can't be Flip Summoned until your next. (for review)
- `setting-a-monster` - Sleepover answers a Normal Set, a Tribute Set and a
  Special Summon in face-down Defense Position, as "Shadow of Eyes" does. A
  monster turned face-down on the field isn't Set. The monster it Special
  Summons can't be Flip Summoned that turn. (for review)
- `twice-in-a-row` - Overwhelming Numbers: 2 attacks in all, the second before
  any other monster attacks. A monster that can attack twice by itself gains
  none. A negated attack still was one; a replay is the same attack. With Baby
  Dragon's passive, one of them can attack a third time. (for review)
- `keen-eyes` - Only an opponent's Trap Card as it is activated, not a later
  effect of a face-up one, and only for a face-up Level 3 or lower monster of
  yours. It must be used on the first one each turn. One that targets other
  cards too is negated whole. (for review)
- `banana-peel` - Any Summon by your opponent, but not a monster Summoned in
  Defense Position: there is nothing to change. (for review)
- `firecracker` - Any effect damage your opponent takes, your own cards' and
  sigils' or theirs. (for review)
- `until-the-end-of-your-next-turn` - Dominoes: used in your turn, it lasts
  through your turn after that; in your opponent's, through the turn that
  follows. Only the monsters face-up as it resolves gain the ATK. (for review)
- `stepladder` - The monster is Level 4 until the turn ends, it leaves the field
  or it is turned face-down. (for review)
- `defenders-in-the-fort` - Pillow Fort's DEF is there for a face-down monster as
  soon as an attack flips it. (for review)
- `paper-mask` - Once per turn (user), your own effects included. All the
  face-down monsters an effect would destroy at the same time are saved by that
  one use, as with Harpie Lady Sisters' Nest. (for review)
- `dented-shield` - Any destruction, by battle or by either player's effect.
  Nothing is asked if something else already saves the monster, or if the
  Equip Card would be destroyed with it. Of several monsters destroyed
  together, one is saved. The Equip Card is sent, not destroyed. A monster
  with no zone to go back to can't be saved. (for review)
- `breath-is-instead-of-an-attack` - Breath: a monster that attacked this turn
  can't be used, nor one used that way attack. The monster (at Rank II,
  monsters) of its player's is chosen as it resolves, until their ATK is
  enough. At Rank III the targets' DEF is added up. If it can't be reached any
  more, nothing is destroyed. (for review)
- `second-wind` - Dragon's Second Wind: attack first or breathe first, one
  Dragon each turn. (for review)
- `held-breath-and-smoke-ring` - What a monster did in its controller's last
  turn is noted as that turn ends, and counts while that player controls it.
  One Summoned since then didn't rest. (for review)
- `behind-a-monster` - The Spell & Trap Zone in the same column, both players'
  (Backdraft, Chimney, Fire Blanket). (user)
- `backdraft` - Of monsters destroyed together, its player chooses one. At Rank
  II nothing need be right behind it if something is beside that. At Rank III
  only the opponent's zones close, those its effect emptied. A Spell Card
  applied by Spelleater is the group's effect too, for this and Scorch Mark.
  (for review)
- `zones-closed-for-a-while` - "Until the end of their next turn": from their
  own turn, that is the turn after it. (for review)
- `chimney` - The opponent's Spell and Trap Cards go behind one of their
  monsters first, if a zone there is free (user), in the usual order from the
  center out.
- `crosswind` - The card's zone is chosen as it resolves, by Crosswind's
  player. The card doesn't leave the field: what it is equipped to or linked
  with stays. (for review)
- `spelleater-swallows` - The Spell Card is offered after it resolved, before
  it goes to the GY, and not if it was negated. No is not a use. It is an Equip
  Spell Card then, still its owner's. With Magpie Feather the opponent's needs
  a free Spell & Trap Zone, and is offered only if its own player had no way to
  equip it. (for review)
- `spelleater-applies` - The whole Spell Card again: its conditions, then its
  cost (user), then its targets, as it is put on the chain. The 3 Spell
  Counters and sending the Equip Card to the GY are costs. It is a Spell
  effect, not a Spell Card being activated. In its player's turn it is used in
  the Main Phase as chain link 1, as the Spell Card would be, by a monster that
  hasn't attacked. (for review)
- `spelleater-instead-of-the-cost` - Rank III takes the place of the whole cost,
  not of the conditions, and not where the effect or its targets read what was
  paid (Metamorphosis). (user)
- `spelleater-counters` - A Dragon that can't hold Spell Counters by itself does
  only while equipped with the Spell Card: those left go with it. The Spell
  Card just equipped gives none for its own activation. (for review)
- `hiccup` - Costs, conditions and targets as `spelleater-applies` (user), no
  Spell Counters. The Spell Card is where it went, the GY or banished; back in
  the hand or Deck it isn't applied. (for review)
- `midnight-snack` - The Spell Card is equipped, not activated, and doesn't use
  Spelleater's once per turn. (for review)
- `dragonriders-who-rides` - The Dragon is picked first, then its rider: a
  face-up focus monster, not a Token, or at Rank II one in the hand. Levels are
  as they are then, and aren't checked again. (for review)
- `gaia-rides-his-dragon` - "Gaia The Fierce Knight" can ride "Curse of Dragon"
  whatever their Levels, alone on it, by Dragonriders and by Reins. A secret:
  only Gaia the Dragon Champion's own passive hints at it (user). Not "Swift Gaia the
  Fierce Knight". (for review)
- `dragonriders-gain-effects` - The Dragon has its rider's effects after its own,
  and "this card" in them is the Dragon (user). Both answer the same event. If
  its effects are negated, so are those. Not its effects for being Summoned or
  flipped, nor a Gemini monster's before its Gemini Summon, nor "Gearfried the
  Iron Knight"'s (user). What was used "once per turn" stays used while that
  rider stays. In the GY it is only the Dragon. (for review)
- `dragonriders-riders-are-equip-spells` - A rider is an Equip Spell Card to
  every card, as a Union Monster is ("Mystical Space Typhoon"). (for review)
- `dragonriders-dismount` - Rank III: by battle or an effect, whoever's. Its
  player is asked once the Dragon is gone, only if the monster can be Special
  Summoned: one that must first be Summoned properly has to have been. With two
  riders each is asked about. (for review)
- `reins-and-two-seats` - Reins moves only a rider Dragonriders equipped, and
  the Dragon it goes to must have a seat for it. With Two-Seat Saddle the second
  can come in a later turn; the Dragon's Level is compared with both together.
  (for review)
- `spirit-fewer-tributes` - Blue-Eyes White Dragon's passive and Curse of
  Dragon's are other ways to Tribute Summon, beside the usual ones: the player
  picks which. It is a Tribute Summon even with no monster Tributed. Neither
  works for a Set. One that must be Tribute Summoned with certain monsters can
  use 1 less, never Spell Counters. (for review)
- `black-flame-instead-of-attacking` - Red-Eyes Black Dragon's passive can't
  target a Dragon that attacked this turn, as Breath can't. (for review)
- `gaia-from-his-mount` - Gaia the Dragon Champion's passive sends "Curse of
  Dragon" and the "Gaia The Fierce Knight" that rides it to the GY as its cost:
  they aren't Fusion Materials. The zone they leave can be used. (for review)
- `gaia-counts-as-two-sigils` - His Duel Spirit counts as 2 Dragonriders sigils
  in the Rank, in no slot, and can't be taken out. (user)
- `warriors-only-ride` - His player can't Normal, Flip or Special Summon Warrior
  monsters, by any card, Tokens too. They can Set them (user), and an effect can
  turn them face-up. Dragonriders' Rank III still Special Summons them (user).
  What a monster's Type is printed as counts. (for review)
- `dragons-never-ride` - Gaia the Dragon Champion's player can't equip a Dragon
  monster by Dragonriders (user): what is a Dragon as it would be equipped.
- `riding-from-the-hand-tributes` - A Level 5 or higher Warrior takes 1 Tribute,
  as it is equipped: any other monster its player controls, a Set one too, but
  not the Dragon. A Tribute, not a Tribute Summon; the Normal Summon isn't used.
  With two riders, 1 for each. (for review)
- `ritual-and-fusion-riders` - A Warrior that would be Ritual or Fusion Summoned
  by his player is equipped instead: it isn't Summoned, needs no Monster Zone,
  and doesn't use Dragonriders' once per turn. The Dragon is their pick, of any
  Level, with a seat free and not one of the Tributes or materials; with none
  they can't start. It counts as Summoned properly for Rank III. (for review)
- `legendary-three-counts` - Every copy in the hand, on the field and in the GY
  counts, also Set ones and one that rides a Dragon. Not banished ones. (for
  review)
- `caged-fury` - They breathe with their original ATK, are shown, and stay in
  the hand. They can still be Set that turn. (for review)
- `hidden-potential-later-ones` - Counts every "Red-Eyes Black Dragon" of the
  player's destroyed since the Duel began. Those on the field already gain
  nothing. (for review)
- `born-to-ride` - A Level 5 or higher Warrior isn't counted when the Levels are
  compared, beside a second rider either. Reins follows it. (for review)
- `leap-clear` - The rider sent isn't Special Summoned by Dragonriders' Rank III:
  the Dragon wasn't destroyed. With Dented Shield, a rider goes by Leap Clear,
  which has no limit. (for review)
- `two-swallowed-spells` - Both share the monster's Spell Counters, and
  Spelleater still equips one card each turn. Applying one leaves the other.
  (for review)
- `never-full` - Its player is asked as the Spell Card is about to go to the GY;
  the Spell Counters are removed all the same. (for review)
- `loyal-return-fusion` - A Fusion Monster can't be in the hand: it returns to
  the Extra Deck. (for review)
- `fast-learner` - Counts for a Tribute Set too, as the passive does. One that
  must be Tribute Summoned with certain monsters still needs those. (for review)
- `a-thousand-years` - The Level 7 or higher monster isn't Summoned ignoring its
  conditions: not one only its own way can Special Summon. A Fusion Monster can
  be, if "Metamorphosis" could, and it isn't a Fusion Summon. (user; which
  monsters for review)
- `big-sibling` - By battle or by any effect, in either player's turn. (for
  review)
- `baby-steps` - Only the destruction is stopped: the battle damage is still
  taken. (for review)
- `graverise-banishes` - Banished wherever it would go: the hand, the Deck and as
  a Tribute too. Not once it was turned face-down. A monster that can't be
  Special Summoned isn't offered. (for review)
- `treated-as-a-zombie` - Outbreak's and Robber's Sack's monsters keep their own
  Type as well, until they leave the field or are turned face-down. (for review)
- `outbreak-needs-the-gy` - A Token, or a monster that was banished or returned
  instead, isn't offered. From Rank II its player chooses the position. (for
  review)
- `possession-battles` - A direct attack is a battle too, and so is being
  attacked. Asked at damage calculation; the banished monster's original ATK
  counts. (for review)
- `burial-ground-together` - Monsters destroyed together are judged as the effect
  began: those that fill the GY to 10 don't protect the others. The same goes for
  every "cannot be destroyed by card effects". (for review)
- `unmarked-grave-asks-first` - Its player is asked before the monster leaves, so
  its effects in the GY work as usual. Of several, it saves one. Declined, it
  isn't used. It can't help while something banishes everything sent to the GY.
  A monster "banished until" later stays in the GY. (for review)
- `unmarked-grave-and-costs` - A cost is paid as written: a monster banished to
  pay for Shovel can't be saved. A raised monster Tributed can be: it was
  Tributed all the same. (for review)
- `shovel-pays-with-any-card` - Any card its player controls can be banished, a
  Set one too, but not a Token. Only as many as leave a Zombie to send can be
  paid, and that monster is chosen as it resolves. (for review)
- `will-o-the-wisp-answers` - A Trap Card used on the Summon itself, or chained
  directly to an effect that could Special Summon from its player's GY, also one
  that could take it from elsewhere instead. (for review)
- `family-plot-tributes` - Monsters from the GY and the field can be mixed. It is
  a Tribute Summon; those from the GY are banished, not Tributed, so Beanstalk
  and effects of Tributed monsters don't count them. Not for a Set. With no free
  zone, one must come from the player's field. (for review)
- `bite-mark-focus` - Focus monsters only: a Zombie counts only when Zombies are
  the Duel Spirit's focus. (for review)
- `feeds-on-the-opponent` - Vampire Lord: "your GY" in the text of a sigil or
  group is the opponent's; for its player's cards, buffs and Duel Spirit's name
  it stays theirs. Spirit Board, Cold Spot and Pawn Ticket hear cards leave the
  opponent's GY. Family Plot banishes from there. A Zombie raised from there
  stays one while on the field. (for review)
- `feeds-on-shovel` - With Vampire Lord, Shovel sends the opponent's top card
  whatever is paid, so no payment is asked for. (for review)
- `drains-count-each` - Drain the Man answers each time damage is inflicted, by
  battle or effect, once however much it is. Drain the Monster counts each
  monster, also those destroyed together. Neither starts a chain. (for review)
- `summon-from-the-gy-as-from-the-hand` - Skull Servant: it is the turn's Normal
  Summon and needs its Tributes. No Set. What helps a monster in the hand
  (Family Plot, 2 Tributes) helps it too. Not while the GY is locked. It is
  banished wherever it would go. (for review)
- `empty-deck-refill` - Skull Servant: each card drawn on its own, so a draw of 2
  with 1 card left draws it, refills, then draws. A Spell Card still resolving
  isn't in the GY yet. Fusion Monsters go to the Extra Deck. With nothing to
  shuffle in, it isn't used and the Duel is lost. (for review)
- `beneath-notice-another` - "Another" is any Zombie besides the monster itself:
  two Skull Servants hide each other. With every monster hidden there is no
  direct attack. (for review)
- `skeleton-crew-needs-a-spell` - A Spell Card must be in the GY before the
  discard; the one discarded can then be added too. (for review)
- `plant-destroyed-or-tributed` - Pumpking: Tokens and Plants Tributed for a cost
  count too. The Level is the one it had on the field. The Zombie comes after a
  Tribute Summon is done. (for review)
- `plants-vs-zombies` - Both must be face-up as it resolves; the original ATK of
  the destroyed one counts. Equal: its player chooses. (user)
- `trick-or-treat-questions` - Its player is asked before the Special Summon and
  before the change of position; the ATK changes always apply. A Set monster is
  turned face-up. (for review)
- `haunted-castle-is-a-set` - The Castle is Set from the Deck: no Summon, and it
  can't be flipped that turn. (for review)
- `curses-follow-the-sigil-rules` - Curses follow every rule here. When both
  change the same number, the sigils apply first, then the curses. (user)
