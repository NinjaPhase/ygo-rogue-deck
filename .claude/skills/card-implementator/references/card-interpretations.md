# Card interpretations

The rules for reading a card's text and turning it into a script, and the
rulings already made for particular cards. Each rule has a key, so code,
tests and commits can cite it: `` (rule `pick-by-default`) ``.

The skill's files go together:

| File | What it is |
|---|---|
| `SKILL.md` | The workflow: list a set, script it, compile, test, seed, commit |
| `references/ygoscript.md` | The language: every field and function, with examples and recipes |
| `references/card-interpretations.md` | What card text means, and the rulings, as keyed rules (`pick-by-default`) |
| `references/sources.md` | Where card lists, text, rulings and ygopro scripts come from |
| `references/testing.md` | Test helpers, and the traps that have broken tests before |
| `references/seeds.md` | Seed files to try a set in the game |
| `references/engine-extension.md` | Adding to the language or the engine when a card needs it |

## Contents

- 1. Working rules
- 2. Reading the card text
- 3. The player decides
- 4. Activation
- 5. Resolution
- 6. Triggers and events
- 7. Summoning
- 8. Lasting effects
- 9. Battle
- 10. Moving cards and ownership
- 11. Rulings for particular cards
- 12. Language design
- 13. Bytecode and files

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
  uses its set code in lower case (`series1/g4/g4.ygo`). (user, was D105)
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
- `decrease-lp-is-damage` - Old text "Decrease your opponent's Life Points by N points" (Raimei) is damage, as ygopro's script and the card's current wording ("Inflict 300 damage to your opponent") have it: `damage($opp, 300)`, labelled with the current text. (for review)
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

- `no-condition-is-ignition` - An effect with no `condition:` and no
  `speed:` is a monster's ignition effect, or a Spell/Trap card's
  activation. A Trap's activation is Spell Speed 2. (user, was D21, D43)
- `spell-speeds` - `speed:` is written only where the card type doesn't
  give it: `speed: quick;` for a monster's Quick Effect or a Quick-Play
  Spell. Counter Traps are Spell Speed 3: once a chain's last link is a
  Counter Trap, only a Counter Trap can answer it. (user, was D26, D95)
- `requirements` - The compiler works out what a resolution needs to do
  anything, and the effect isn't offered without it. It covers exactly:
  the cards of `destroy(...)`, `send_to_graveyard(...)`, `discard(...)`
  and `tribute(...)`; every `select(...)`; `special_summon(filter, n,
  zones)`; `change_position(all(...))` when no condition step comes before
  it (Windstorm of Etaqua); and a free Monster Zone for any summon or
  control change. Only when the cards are known before the effect is used
  (no slot, no `declared()`). Don't write `count(...) > 0` for those; write
  one for anything else the card needs. (user, was D18)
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
- `continuous-trap-activation` - A Continuous Spell/Trap whose face-up
  part is only lasting effects is one effect with only `continuous:` (it
  is activated and stays: Royal Decree, Call of Darkness, Anti-Spell
  Fragrance). One whose face-up part is a trigger or an effect to use is
  two effects: its activation (`label: "Activate this card."; resolve:
  [];`), then that effect (Robbin' Goblin). Keep that placeholder: the
  compiler can't tell it apart from a Trap whose first effect is its
  activation (Appropriate). (for review, was D112, Milestone 24)
- `summon-procedures` - A card's own Special Summon ("can be Special
  Summoned by ...") is a `summon { label; cost; }` field: from the hand in
  its owner's Main Phase, the cost paid and the card summoned at once,
  properly, with no chain. It may have a `condition:` that holds now (The
  Fiend Megacyber), not an event. (for review, was D88, D133)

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
  $out.1) > 0`, Ring of Destruction's `sum(original_atk, $out.1)`. Other
  stats of a card that left (DEF, Level) read 0: add what a card needs to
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
- `old-equip-text-is-equip-only` - An old Equip Spell worded "A LIGHT monster equipped with this card increases its ATK by 400 points and decreases its DEF by 200 points." (Elf's Light, Steel Shell, Invigoration, Burning Spear, Gust Fan; Booster 2) is "Equip only to a LIGHT monster. It gains 400 ATK and loses 200 DEF.", as its Japanese text and Sword of Dark Destruction's PSCT have it: `equip_only(attribute == LIGHT, 400, -200)`. (for review)
- `the-inexperienced-spy` - "Select and see 1 card in your opponent's hand": the player picks 1 (shown even with one choice, `pick-by-default`) and only they see it: `select(card, 1, $opp.hand, 1), look($out.1)` (rule `look-at-cards-is-private`). Needs a card in their hand (`requirements`). ygopro also shuffles their hand afterwards; hand order isn't kept here, so nothing is done. (for review)
- `look-at-cards-is-private` - "Look at / see / confirm" cards is `look(...)`, ygopro's `Duel.ConfirmCards(tp, cards)`: only the player using the effect is shown the cards (the `Looked` event: the UI shows a showcase and the log names the card to them; the other player's log only says that a card in that hand or Deck was looked at, never which). Cards on the field (a Set card Patrol Robo or Trap Master looks at) are shown to both, as ygopro's server sends confirms of field cards to both players: `look` there emits `Revealed`. A text that says both players look or reveal (Hiro's Shadow Scout, Painful Choice, Cyber Jar, Morphing Jar #2, De-Spell, Armed Ninja, Reaper of the Cards, whose text says "reveal") stays `reveal(...)`. Scripts: Patrol Robo, Ancient Telescope, The Inexperienced Spy, Trap Master, Bombardment Beetle, Inspection (random card of their hand), Confiscation, The Forceful Sentry. The engine keeps no memory of looked-at cards, and the AI does not use what it looked at. Patrol Robo's old text has no "target", so it is a `select(face_down, 1, $opp.field, 1)` as its Standby trigger resolves, optional, with any face-down card of theirs (monster, Spell/Trap or Field Spell); ygopro's modern version targets and is once per turn. Ancient Telescope is the old text: the top 5, always (ygopro's modern one lets the player name 1 to 5); nothing is moved, so "the same order" holds. (for review)
- `reverse-trap` - `reverse_atk_def()`: till the end of the turn, End Phase included (ygopro's `EFFECT_REVERSE_UPDATE` with `RESET_PHASE+PHASE_END`), every effect that adds or subtracts ATK/DEF is reversed, for both players and for effects applied later too (Equip Spells, `continuous:` boosts and `per` counts, a `boost(...)` till the end of the turn). A Reverse Trap activated in the End Phase reverses for the rest of it. What sets or multiplies is not: original ATK/DEF equips (Cocoon of Evolution), Megamorph, Mirror Wall's halving, Goddess of Whim's `set_atk`, and a `boost` whose number reads the card's own `atk`/`def` (Limiter Removal's doubling, which the compiler turns into `boost_scaled`). A second Reverse Trap doesn't undo the first (ygopro's `EFFECT_REVERSE_UPDATE` is a yes/no). Follows ygopro over the old text's "until the End Phase". (for review)
- `booster-4-old-texts` - The Wicked Worm Beast ("returned to the owner's hand during the End Phase of your turn") is a mandatory trigger in its controller's End Phase, as ygopro has it, and only while face-up: `condition: [ during($user.end_phase) ]`, `return_to_hand(all(face_up, this))`. Cockroach Knight ("When this card is sent to the Graveyard, it is returned to the top of the Deck") is a mandatory `when(sent_to_graveyard(this))` from anywhere (hand, Deck, field), as ygopro's `EVENT_TO_GRAVE` is, with `to_deck_top(this)`. Call of the Grave answers `when(activated($opp))` with `$event.card.name == monster_reborn`, like Anti Raigeki, and negates that link (`negate_effect`). Graceful Charity is `draw($user, 3), discard(select(card, 2, $user.hand))`. (for review)
- `the-immortal-of-thunder` - Loses 5000 LP (`lose_lp`) only once its FLIP
  effect has resolved (`mark`). (for review, was D113, D117)
- `windstorm-of-etaqua` - Every face-up monster the opponent controls goes
  to the other position (`change_position(all(face_up, $opp.monster_zone),
  position = other)`); Set monsters are left alone. It isn't offered with
  none (`requirements`, which now covers a `change_position(all(...))`
  that nothing needs to happen before). (for review)
- `weather-report` - The second Battle Phase comes right after the first.
  (for review, was D194)
- `booster-4-type-spells` - Warrior Elimination, Acid Rain, Eradicating Aerosol, Breath of Light and Eternal Drought are `destroy(all(face_up & race == X, ($user | $opp).monster_zone))`, whatever their old text says about "face-up": a face-down monster has no Type (`face-down-has-no-type`), so Set monsters are left alone, as ygopro's `IsFaceup` filter has it. Each needs a monster of its Type face-up (`requirements`), as ygopro's activation check does. (for review)
- `dark-artist` - "If this card is being attacked by a LIGHT monster, its DEF is halved during damage calculation only" is a lasting rule, not a chain link: `continuous: [ halve_def_against(attribute == LIGHT) ]`. While the attack's damage calculation runs, a Dark Artist that is the attack target of a monster of that Attribute has its DEF (as it stands, equips included) halved, rounded up, as ygopro's `math.ceil`. It isn't a Quick Effect, so nothing is offered or answered. (for review)
- `dark-piercing-light` - Needs at least 1 face-down monster on their side to be activated (ygopro's `IsExistingMatchingCard`), written as `condition: [ count(face_down, $opp.monster_zone) > 0 ]` although the old text has no `:` (Swords of Revealing Light's flip is an "if", so there it is left in the resolution). The flip is `flip(...)` as Swords of Revealing Light's: FLIP effects start (ygopro's `ChangePosition` does the same); each monster goes face-up in the position it was in. (for review)
- `hourglass-of-courage` - A mandatory `when(summoned(this, NORMAL | FLIP))` effect (ygopro's `TRIGGER_F`): its original ATK and DEF are halved (rounded up) until the End Phase of its controller's next turn (the End Phase itself is already doubled), then doubled for as long as it stays on the field: `halve_then_double_original(all(face_up, this))`. It replaces the printed values, so equips and boosts are added on top. (for review)
- `zone-eater-and-swordsman` - "A monster attacked by this card will be destroyed during the End Phase of the 5th turn after the attack" and "Destroy that monster during the 5th End Phase after the attack" are the same: `when(attacked_monster(this))` (after damage calculation, this card attacking a monster, not a direct attack, not when it is attacked), then `destroy_at(all(face_up, $event.card), end_phases(5, $user | $opp))`. Every End Phase of either player counts, and the attack turn's own End Phase is the 1st (ygopro counts the monster's End Phases from the attack on), so the monster is destroyed in the End Phase of the 4th turn after the attack turn. A face-down monster it attacked is flipped by the attack first, so it counts. It isn't a target, only the same card counts (`targets-are-cards`): a monster turned face-down or back in a hand is no longer it. (for review)
- `karakuri-spider` - "If this card attacks a DARK monster, destroy the attack target after damage calculation" is a mandatory `when(attacked_monster(this))` with `$event.card.attribute == DARK` (a face-down monster is flipped by then), `destroy($event.card)`; it resolves before the battle's own destruction, so the Spider's effect still destroys the target when the Spider itself is destroyed by the battle (ygopro's `EVENT_BATTLED`). (for review)
- `ultimate-offering` - A Continuous Trap: "Activate this card." (`resolve: [];`) and a Quick Effect of the face-up card (`from: field; speed: quick;`, a Spell Speed 2 effect that is not the card's activation, so Magic Jammer can't answer it and Cold Wave doesn't stop it), as ygopro's `c80604091` (`EFFECT_TYPE_QUICK_O`, range S&T Zone, `EVENT_FREE_CHAIN`). Usable in your own Main Phase 1 or 2 (also while answering something in it) or in the Battle Phase of your opponent's turn (`main_phase($user) | battle_phase($opp)`), whenever a window or your free action allows it, any number of times a turn. Cost: pay 500 LP. It can't be activated unless `can_normal_summon($user)`: a monster in hand that could be Normal Summoned or Set now (a free Monster Zone, or Tributes for a Level 5 or higher), the turn's Normal Summon not counted, and, as ygopro's flag effect on the chain counts, more than the links of this kind your side already has on the chain. Resolving, `normal_summon_or_set($user)` has the player Normal Summon or Set 1 monster from their hand once the whole chain has resolved (ygopro's `Duel.SummonOrSet(tp, tc, true, nil)` queues the summon behind the chain): the monster is picked, Summon or Set chosen, and Tributes chosen with the ordinary Summon/Set actions in the hand (a `PromptKind::SummonOrSet`, no `Pass`: ygopro's `SelectMatchingCard` isn't optional), in either player's turn, with the Summon's own windows (Solemn Judgment, Trap Hole, ...). The summon is made with `ignore_count = true`: it doesn't use up the turn's Normal Summon and doesn't need it unused. If nothing can be summoned by then (the hand changed), nothing happens, as ygopro's `if tc`. Not Gemini monsters on the field (the game has none). (for review)
- `declarations` - `declare(...)` is its own prompt: Types and Attributes
  as an icon grid, a card's options as buttons, a card name through the
  card search. The card keeps what was declared (`declared()`). (for
  review, was D176, D198)
- `coins` - `call_coin()` asks Heads or Tails as it resolves and is true if
  right; `toss_coins(n)` is the number of Heads. (for review, was D98,
  D116)
- `dice` - `roll_die()` rolls 1 to 6 with the duel's RNG as it resolves (a seed rolls the same way) and `rolled()` is the last result. Graceful Dice and Skull Dice need a face-up monster to change to be activated, as ygopro's `c74137509`/`c126218`; with none left as they resolve, the die isn't rolled. "Currently control": the monsters face-up as it resolves, not ones that arrive later in the turn. The AI rolls when the average roll (3.5, so 350) would win the battle it answers. (for review)
- `counters` - A counter is kept on a face-up card on the field (`add_counter(...)`, `counters(...)`); a card that leaves the field or turns face-down loses its counters. `keep_counters_while(<condition>)` on a monster drops them as soon as the condition fails (Pumpking without Castle of Dark Illusions), unless the monster is negated. The game shows no counters on the card yet. (for review)
- `castle-of-dark-illusions` - The FLIP effect puts a counter on the Castle, and each of its controller's next 4 Standby Phases another (a mandatory trigger while it has 1 to 4); while the Castle is face-up, every face-up Zombie on the field, either side's and ones that arrive later, gains 200 ATK/DEF per counter (ygopro's `c62121` boosts all Zombies, not only "those" at the flip). Pumpking, a Zombie, gets it too. (for review)
- `pumpking-the-king-of-ghosts` - +100 ATK/DEF while a face-up Castle of Dark Illusions is on either field. Its Standby trigger (its controller's) needs the Castle as it activates and again as it resolves, and adds a counter, up to 4 (the first Standby Phase counts as the first): +100 per counter. Without the Castle the counters are gone ("this effect resets"), so a new Castle starts it from 0. (for review)
- `position-change-triggers` - `position_changed(this, to = attack)` is "changed from Defense Position to Attack Position": by its controller's change or by an effect, a face-down Defense monster flipped to Attack by an effect too; a Flip Summon isn't (it is a summon). `to = defense` is "from Attack Position to face-up Defense Position". Crass Clown, Dream Clown and Tainted Wisdom are mandatory, Yado Karu optional ("you can"); Crass Clown and Dream Clown need a monster of the opponent's, Yado Karu a card in the hand (`requirements`). (for review)
- `jirai-gumo` - A mandatory trigger as it declares an attack, before the attack's window: `call_coin()`, and if wrong its controller loses half their LP, rounded down (7001 keeps 3501). The attack goes on. (for review)
- `insect-soldiers-of-the-sky` - A lasting rule, not a chain link: from the start of the Damage Step through damage calculation, while it is the attacker and the attack target is a face-up WIND monster (a Set one counts once the attack flips it), it has +1000 ATK. Not when it is attacked. (for review)
- `yado-karu` - Optional, as it changes from Attack to Defense Position: the player picks any number of cards in their hand (up to 10, in order) and they go to the bottom of the Deck, the first picked lowest; "any order" is the pick order. Not targets. (for review)
- `ring-of-magnetism` - Targets a face-up monster its user controls and equips it (-500/-500). While it is equipped, the opponent's monsters can attack only that monster: no other target and no direct attack. (for review)
- `stim-pack` - `equip_spell(700, 0)`; a mandatory trigger in each of its controller's Standby Phases puts a counter on Stim-Pack, and the equipped monster has -200 ATK per counter. The counters stay with Stim-Pack, so moving it (or a new Stim-Pack) starts again. (for review)
- `attack-tribute` - Panther Warrior ("cannot declare an attack unless you Tribute 1 monster"): `continuous: [ attack_tribute(this) ]`. The Tribute is another monster its controller controls, picked as the attack is declared, before the attack's window; it isn't a chain link and the attack can't be taken back once declared. It can't declare an attack with no other monster to Tribute. (for review)
- `sebeks-blessing` - A Quick-Play Spell answered once the battle is over (the happening window, as Numinous Healer's damage), in the turn of the player whose monster attacked directly: `when(direct_damage($opp))`, `gain_lp($user, last_battle_damage($opp))`, the battle damage that attack did. Set earlier, it can be used then too. (for review)
- `sword-of-dragons-soul` - `equip_only(race == WARRIOR, 700, 0)`. After damage calculation, if the equipped monster battled a Dragon (`battled(equipped)`, either attacking or attacked; a Set monster is flipped by then), a mandatory trigger marks it, and it is destroyed as that Battle Phase ends if it is still that card on the field (`targets-are-cards`). (for review)
- `negate-attack` - Targets the attacking monster: `negate_attack()` (the attack doesn't happen, as `AttackNegated`), then `end_battle_phase()` (`battle_ended`). (for review)
- `magical-arm-shield` - Needs a monster of its user's and a face-up monster of the opponent's other than the attacker. It targets that monster, takes control of it until the Battle Phase ends (control comes back as the Battle Phase ends, or in the End Phase if the Battle Phase was skipped), and if it was taken, the attack is redirected to it and goes on to damage calculation: the battle damage is its new controller's. (for review)
- `alligators-sword-dragon` - Attacks directly while the opponent has at least 1 face-up monster and every one of them is EARTH, WATER or FIRE; face-down ones aren't looked at (ygopro's `c3366982`). With no face-up monster there, only the normal rule applies. (for review)
- `dark-sage` - Summoned only by Time Wizard: as Time Wizard resolves with a right call, after their monsters are destroyed, its user is asked whether to Tribute a face-up Dark Magician (either art) they control to Special Summon Dark Sage from their hand or Deck; no separate activation. Dark Sage's search triggers when it is summoned this way (`summoned_by == time_wizard`) and adds a Spell from the Deck, picked. (for review)
- `big-shield-gardna` - Its negation is a Quick Effect of the face-down monster, offered when a Spell is activated that targets it and nothing else; as it resolves it flips to face-up Defense Position, and if it did, the activation is negated. Attacked in face-up Defense Position, it changes to Attack Position once damage calculation's effects are done (a trigger after the battle), if it is still on the field. (for review)
- `exchange` - Needs another card in its user's hand and a card in the opponent's. Both hands are revealed, its user picks 1 of the opponent's cards and the opponent picks 1 of its user's, and both move at once (`to_other_hand`). A card taken this way is still its owner's (it goes to its owner's GY later). (for review)

## 12. Language design

For anyone adding syntax (see `references/engine-extension.md`).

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
  loads only its own version. Recompile after a version bump. (user, was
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
