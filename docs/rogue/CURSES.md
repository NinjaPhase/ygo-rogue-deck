# Shadow Duel curses

Each Shadow Duel boss comes with curses: handicaps for the duel, rolled with
the boss and shown on the Shadow Duel screen before it. They are a port of
[ygo-rogue-duelist](https://github.com/Thronior/ygo-rogue-duelist)'s curses
(CC0; `content.py` `CURSES`, `feedback_update.py` `draw_curses`, the duel
rules in `passives.py` and `approved_relic_effects.py`). From Challenge
level 2 they are amplified, and from level 6 they persist; see
[CHALLENGE_LEVELS.md](CHALLENGE_LEVELS.md). Their "relics" are our sigils.

- Data: `assets/data/rogue/curses.json`. It lists all 28 curses in upstream's
  order. The draw goes through them in that order. All 28 are implemented;
  one marked `implemented: false` would never be drawn.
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

- **Cracked Blade, Empty Scabbard, Brittle Guard and Empowered Rival** add a
  `StatBoost` with no condition to that side's `DuelConfig.boosts`, one per
  copy (the `atk`/`def` of the curse's entry).
- **Shadow Toll, Miller, No Specials Allowed, Rain of Mercy and Time Limit**
  are cards in a sigil zone (`effects` in the entry): the player's, or the
  boss's when `seat` is `boss`. Shadow Toll and Rain of Mercy get one card
  per copy.
  - A sigil card's statics hold for the whole duel (`raw_statics`).
  - Time Limit is Final Countdown's `win_after_turns 20` on a
    once-per-duel boss Standby trigger.
- **Withering Soul** sets `starting_lp`.
- **Thin Ranks** sets `DuelConfig.opening_hand`.
- **Hand Limiter** sets `DuelConfig.hand_limit`.
- **Relic Seal** leaves the sealed sigils out of the player's boosts and sigil
  cards. Upstream orders the relics by an FNV-1a 32 hash of
  `seal:{started_at}:{loop}:{round}:{i}`. Here the hash is
  `seal:{curse_seed}:{round}:{i}`.
- **Junk** samples from `junk.json` with the run's `curse_seed`, without
  repeats, and appends the cards to the player's Main Deck before the duel
  shuffles it.

- **Dulled Edge, Open Wound and Fireproof Vest** are a `damage_scale` static
  (`num`/`den` on battle or effect damage of one side) on a player curse
  card, one per copy. As upstream registers them after the relics, they
  come after the sigils' changes (`Duel::curse_damage`): battle damage
  after `damage_taken` and Straw Doll, effect damage after Burn Proficiency
  and Damage Echo. Each curse's copies multiply, rounded down once. Dulled
  Edge is ÷2 (÷3), Open Wound ×3/2 (×2), Fireproof Vest ×1/2 (×0).
- **Withered Hope** is a `recover_scale` static (×1/2 per copy, rounded
  down; amplified ×0). Like upstream's `Duel.Recover` wrapper it scales
  only LP gained by an effect (`recover` ops and sigil rules), not LP from
  reversed effect damage or Reversed Remedy's costs.
- **Reversed Might** is `swap_base_stats` (Sword and Shield's); amplified,
  `swap_base_stats_of` the player's own monsters.
- **The Jammers** are an `activation_lp_cost` static (`spell`, `trap` or
  `monster`). `Duel::activation_lp_cost` adds it to Trapbound Idol's Spell
  cost: a Spell or Trap activated from the hand or Set, or any monster
  effect (mandatory ones too). It is paid as the card or effect activates;
  without the LP it can't be activated (a mandatory monster effect does
  nothing). Spell Economics doesn't waive it: upstream's cost is paid by a
  rule effect, not a Spell.
- **Effect Reverser** is a `reverse_effects` static: effect damage to the
  `to` side heals, and their LP gains by effects hurt, when the effect is
  the `by` side's (base: anyone's, both sides; amplified: the player's, to
  the boss). LP costs are left alone. With Reversed Remedy the two cancel
  out (upstream's `RogueRemedyUndo`).
- **Shield Breaker** is `no_monster_set` (Berserker's Pact's, upstream's
  `EFFECT_CANNOT_MSET`). Amplified, also `defense_summon_ban` with
  upstream's `DEFENSE_SUMMON_EFFECTS` list: the player can't activate those
  cards' effects that Special Summon (Scapegoat, Cyber Jar, the Trap
  Monsters...), and none of their Special Summons in Defense Position
  happen (`special_summon` in Defense or face-down, `token` with `defense`,
  `trap_monster`, `summon_equip`); face-down by choice (Spear Cretin) is
  face-up Attack instead. Summons that could go either way are already in
  Attack Position here.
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
- **Tribute Payment** is an `extra_tributes` static: each Tribute Summon or
  Tribute Set option that needs Tributes needs that many more
  (`hand_summon_actions`, Spiritual Retribution's GY Tributes). Double
  Coston still counts as 2 towards them (Summoned Skull: Coston alone).
  Amplified, `no_tribute_summon` (Fusion Fever's).
- **Ashen Droll** is `no_deck_to_hand` (Mulligan's Offer's). Amplified:
  `no_add_to_hand` (no `add_to_hand` or `add_copy_to_hand` effect reaches
  the player's hand) and `only_normal_draw`: no draws by effects, and the
  normal draw is 1 whatever Starving Library adds.
- **Ojamagic** is a player curse card with a `no_chain` Standby trigger
  that makes 1 Ojama Token (29843092) in Defense Position per copy, as many
  as fit. The `token` op's `leave_damage` marks it (`FieldCard.leave_damage`):
  when it leaves the field for any reason (`Duel::take`), its controller
  takes 500 effect damage, and the Token's own 300 on destruction is
  skipped. Amplified, the card has a `token` start op instead
  (`StartOp::Token`): 2 Tokens per copy after the opening hands, 1000
  damage each.

## Future work

- **Challenge Levels** are built ([CHALLENGE_LEVELS.md](CHALLENGE_LEVELS.md)):
  amplified curses from LVL 2, persistent ones at LVL 6. LVL −1 / easy
  mode (no curses) is not ported.
- **Endless loops.** Each loop adds 3 curses to every boss
  (`CURSES_PER_LOOP`): loop 1 gives 4/5/6, loop 2 gives 7/8/9. A boss reroll
  avoids the last curses only in the first loop.
- **Curse-removing relics.** Protection Charm removes 1 random curse for the
  duel; Royal Guard removes 2. Neither works while Relic Seal is among the
  curses. We have no such sigils yet.
- **Next-boss preview.** Upstream rolls the next boss and its curses when a
  stretch starts and shows them on the run's progress strip. Here they are
  rolled with the Shadow Duel's round.
- **Junk's pool** has only the Stinkers cards in our database (listed below).

## Junk cards not in the database

<!-- junk-missing:begin -->

217 of the 373 Stinkers cards are not in cards.db yet:

- 11714098 30,000-Year White Turtle
- 40387124 Abyss Flower
- 77568553 Acid Crawler
- 38035986 Akakieisu
- 36904469 Akihiron
- 70924884 Alinsection
- 81492226 Ancient Jar
- 36821538 Ancient Sorcerer
- 49587396 Ancient Tool
- 86421986 Ancient Tree of Enlightenment
- 89904598 Anthrosaurus
- 12436646 Aqua Snake
- 14708569 Arlownay
- 36151751 Arma Knight
- 16246527 Armored Rat
- 67841515 Barrel Lily
- 10476868 Barrel Rock
- 72076281 Bat
- 6103114 Beaked Snake
- 29616941 Beautiful Beast Trainer
- 53606874 Big Insect
- 8058240 Binding Chain
- 7670542 Bio Plant
- 34743446 Blocker
- 35282433 Blue-Eyed Silver Zombie
- 12146024 Bolt Escargot
- 21239280 Bone Mouse
- 68963107 Boo Koo
- 9540040 Boulder Tortoise
- 74277583 Brave Scizzar
- 6297941 Burglar
- 18914778 Change Slime
- 92667214 Clown Zombie
- 77998771 Crow Goblin
- 6400512 Cyber Commander
- 44865098 Cyber Soldier
- 59983499 Dancing Elf
- 32344688 Dark Chimera
- 13193642 Dark Plant
- 89558090 Dark Prisoner
- 99261403 Dark Rabbit
- 40196604 Dark Shade
- 96967123 Dharma Cannon
- 69893315 Dice Armadillo
- 29948642 Dig Beak
- 97843505 Djinn the Watcher of the Wind
- 25882881 Dokuroizo the Grim Reaper
- 84916669 Doriado
- 756652 Doron
- 24194033 Dorover
- 9197735 Dragon Statue
- 97973387 Droll Bird
- 51228280 Dungeon Worm
- 6367785 Eldeen
- 64154377 Embryonic Beast
- 11250655 Emperor of the Land and Sea
- 68401546 Fairy's Gift
- 37160778 Fairywitch
- 77456781 Fiend Kraken
- 68870276 Fiend Reflection #1
- 22855882 Fiend Sword
- 88435542 Fire Eye
- 53830602 Fungi of the Musk
- 34536276 Ganigumo
- 14977074 Garoozis
- 49258578 Gate Deeg
- 19737320 Gatekeeper
- 49370026 Genin
- 72299832 Giant Mech-Soldier
- 41403766 Giant Scorpion of the Tundra
- 33621868 Giganto
- 15367030 Gokibore
- 7526150 Golgoil
- 11793047 Gorgon Egg
- 2906250 Grappler
- 27094595 Graveyard and the Hand of Invitation
- 55691901 Great Bill
- 53829412 Griffore
- 99030164 Happy Lover
- 89987208 Hero of the East
- 10859908 Holograh
- 69669405 Horn Imp
- 15042735 Hurricail
- 38982356 Hyo
- 20848593 Ice Water
- 81686058 Ill Witch
- 90876561 Jack's Knight
- 55337339 Job-Change Mirror
- 80600490 Kageningen
- 76634149 Kairyu-Shin
- 68928540 Kamakiriman
- 12829151 Kanan the Swordmistress
- 84103702 Kanikabuto
- 48109103 Kappa Avenger
- 81179446 Kattapillar
- 1929294 Key Mace
- 20541432 Key Mace #2
- 32569498 Korogashi
- 76512652 Krokodilus
- 75850803 LaMoon
- 42591472 Laughing Flower
- 4392470 Leo Wizard
- 55210709 Lisark
- 42625254 Little D
- 34320307 Living Vase
- 81618817 Lord of Zemia
- 3985011 Lucky Trinket
- 62210247 Lunar Queen Elzaim
- 98795934 Mabarrel
- 38116136 Machine Attacker
- 43905751 Madjinn Gunn
- 49127943 Man-Eating Plant
- 77581312 Masked Clown
- 50176820 Mech Bass
- 63545455 Mech Mole Zombie
- 94412545 Mechaleon
- 7562372 Megasonic Eye
- 75390004 Megazowler
- 23032273 Megirus Light
- 68339286 Metal Guardian
- 64271667 Meteor Dragon
- 83678433 Midnight Fiend
- 38277918 Mikazukinoyaiba
- 32012841 Millennium Shield
- 46864967 Minomushi Warrior
- 7225792 Mon Larvas
- 97612389 Monster Tamer
- 15820147 Monsturtle
- 45909477 Moon Envoy
- 4931562 Mountain Warrior
- 69992868 Muse-A
- 14181608 Mushroom Man
- 62793020 Mystery Hand
- 63515678 Mystical Capture Chain
- 70084224 Neck Hunter
- 61454890 Necrolancer the Time-lord
- 1761063 Nekogal #1
- 43352213 Nekogal #2
- 78402798 Night Lizard
- 88643173 Nightmare Scorpion
- 56713552 Obese Marmot of Nefariousness
- 3606209 One Who Hunts Souls
- 2971090 Orion the Battle King
- 24433920 Pendulum Machine
- 77603950 Phantom Dewan
- 61201220 Phantom Ghost
- 55567161 Pot the Trick
- 80234301 Prisman
- 4179849 Queen of Autumn Leaves
- 29402771 Rainbow Marine Mermaid
- 62193699 Rock Ogre Grotto #2
- 82818645 Rock Spirit
- 39239728 Royal Guard
- 85448931 Sentinel of the Seas
- 82742611 Serpent Marauder
- 40575313 Shadow Specter
- 71950093 Shovel Crusher
- 54844990 Skull Stalker
- 95288024 Sky Dragon
- 40200834 Sleeping Lion
- 68638985 Slime Toad
- 84794011 Solitude
- 98075147 Spiked Snail
- 14037717 Spirit of the Books
- 34690519 Spirit of the Mountain
- 54615781 Spirit of the Winds
- 63432835 Stone Armadiller
- 68171737 Stone Dragon
- 72269672 Stone Ghost
- 71068263 Stuffed Animal
- 41422426 Supporter in the Shadows
- 13069066 Sword Arm of Dragon
- 73911410 Sword Slasher
- 75646173 Synchar
- 46247516 Tao the Chanter
- 47922711 Tatsunootoshigo
- 57935140 Tenderness
- 60715406 Tentacle Plant
- 52367652 That Which Feeds on Life
- 24348204 The Bewitching Phantom Thief
- 98898173 The Melting Red Shadow
- 63125616 The Shadow Who Controls the Dark
- 18180762 The Thing That Hides in the Mud
- 93788854 The Wandering Doomed
- 33734439 Three-Legged Zombies
- 49791927 Tiger Axe
- 62671448 Toad Master
- 33878931 Togex
- 80813021 Torike
- 72929454 Turtle Bird
- 17441953 Turtle Raccoon
- 59053232 Turu-Purun
- 60589682 Twin Long Rods #1
- 78556320 Vishwar Randi
- 3732747 Water Element
- 55014050 Water Girl
- 66836598 Waterdragon Fairy
- 37243151 Weather Control
- 96643568 Wetha
- 92409659 White Dolphin
- 2957055 Wicked Dragon with the Ersatz Head
- 92391084 Wilmee
- 47319141 Wing Eagle
- 98582704 Wing Egg Elf
- 42418084 Winged Egg of New Life
- 49417509 Wolf
- 17511156 Wood Clown
- 17733394 Wood Remains
- 17238333 Wretched Ghost of the Attic
- 10315429 Yaiba Robo
- 70345785 Yamadron
- 76704943 Yamatano Dragon Scroll
- 71280811 Yaranzo
- 41061625 Yashinoki
- 17115745 Yormungarde
- 30090452 Zanki
- 10598400 Zarigun

<!-- junk-missing:end -->
