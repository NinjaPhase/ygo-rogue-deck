# Sigils and groups

Every sigil and group of [Spirit Mode](SPIRIT_MODE.md). The game has 71 so far
(`assets/data/spirit/sigils.json`): Dark Magician's first 9, Roll Call, all of
[Coins and shops](sigils/00_coins_and_shops.md),
[Normal Monsters](sigils/01_normal_monsters.md),
[Level 3 or lower monsters](sigils/02_level_3_or_lower.md) and
[Your Duel Spirit's own card](sigils/11_duel_spirit.md), and most of
[Warriors](sigils/09_warriors_and_equips.md). Names and numbers may change.

- **Common** (files 00 to 07, and 11) helps any run, whatever its Duel Spirit. It is what a run
  finds first.
- **Theme** (files 08 and 09) is for one kind of Deck, comes later and is stronger.
  Replacing a common pair with a theme pair is a choice to make in the middle of a run.

## How the text reads

Every effect in the tables is its exact text, in Spirit Mode's wording:

| Text | Meaning |
|---|---|
| A colon, a semicolon, or "Once per turn/Duel, you can" | The effect starts a Chain Link. Any other just applies |
| "You can" | You choose. Without it, the effect must happen |
| Before a semicolon | The cost or the target |
| "Each time" | No limit |
| "per turn" | Each player's turn counts |

A group is active with 2 of its sigils in slots (Rank I), and rises with 3
(Rank II) and 4 or more (Rank III). Each Rank adds to the ones before it.

## The sigils and groups

117 sigils in 30 groups, and Ambush with none yet: 52 Common, 42 Rare,
15 Super, 8 Ultra. Each can become
[Tainted](#tainted-sigils). Each theme has a file in `sigils/`, with its groups and sigils. A sigil
is in the file of its first group, but the [wildcards](sigils/10_wildcards.md) have
their own. ✅ marks those in the game. [MIXING.md](MIXING.md) says which groups go together.

Pool is the share of the game's scripted Main Deck monsters.

| Group | Built on | Pool | Asks you to | Sigils | File |
|---|---|---|---|---|---|
| **Treasury** | Coins and shops | Any Deck | Save or spend | 9 | [00_coins_and_shops](sigils/00_coins_and_shops.md) |
| **Pot Luck** | The card roulette after a win | Any Deck | Play with the cards you win | 6 | [00_coins_and_shops](sigils/00_coins_and_shops.md) |
| **Old Guard** | Normal Monsters on the field | 45% | Play plain cards | 6 | [01_normal_monsters](sigils/01_normal_monsters.md) |
| **Storybook** | Normal Monsters in your GY | 45% | Fill the GY with different ones | 7 | [01_normal_monsters](sigils/01_normal_monsters.md) |
| **Little Army** | Level 3 or lower monsters, many at once | 38% | Fill the field | 8 | [02_level_3_or_lower](sigils/02_level_3_or_lower.md) |
| **Giant Slayers** | Level 3 or lower monsters against big ones | 38% | Attack upwards | 7 | [02_level_3_or_lower](sigils/02_level_3_or_lower.md) |
| **Hornet Nest** | Level 3 or lower monsters that are destroyed | 38% | Let them die | 6 | [02_level_3_or_lower](sigils/02_level_3_or_lower.md) |
| **Beanstalk** | Level 3 or lower monsters that grow, then are Tributed | 38% | Keep them alive | 7 | [02_level_3_or_lower](sigils/02_level_3_or_lower.md) |
| **Jack-in-the-Box** | Face-down monsters. 54 of the 75 FLIP monsters are Level 3 or lower | 6% (FLIP) | Set them, then flip them | 8 | [02_level_3_or_lower](sigils/02_level_3_or_lower.md) |
| **Front Line** | Level 4 monsters side by side | 36% | Keep 2 on the field | 8 | [03_level_4](sigils/03_level_4.md) |
| **Tag Team** | Level 4 monsters attacking in turn | 36% | Attack in the right order | 8 | [03_level_4](sigils/03_level_4.md) |
| **Twilight** | LIGHT and DARK monsters together | 42% | Mix the two, and fill the GY | 6 | [04_light_and_dark](sigils/04_light_and_dark.md) |
| **Daylight** | LIGHT monsters and gaining LP | 13% | Gain LP often | 10 | [04_light_and_dark](sigils/04_light_and_dark.md) |
| **Nightfall** | DARK monsters and your GY | 29% | Fill the GY with DARK monsters | 7 | [04_light_and_dark](sigils/04_light_and_dark.md) |
| **Yugimon Rules** | Attribute weaknesses | Any Deck | Pick your battles | 7 | [05_elements](sigils/05_elements.md) |
| **Brushfire** | FIRE and WIND monsters, and effect damage | 15% | Attack with everything | 7 | [05_elements](sigils/05_elements.md) |
| **Mudslide** | EARTH and WATER monsters, and battle positions | 43% | Hold, and bog your opponent down | 6 | [05_elements](sigils/05_elements.md) |
| **Spectrum** | Many Attributes | Any Deck | Control one of each | 8 | [06_any_attribute](sigils/06_any_attribute.md) |
| **Monochrome** | One Attribute | Any Deck | Control only one | 8 | [06_any_attribute](sigils/06_any_attribute.md) |
| **Ambush** | Trap Cards | Any Deck | Set Trap Cards | 0 | [07_traps_and_protection](sigils/07_traps_and_protection.md) |
| **Barrier** | Focus monsters | Any Deck | Protect your focus monsters | 5 | [07_traps_and_protection](sigils/07_traps_and_protection.md) |
| **Arcana** | Spellcaster monsters and Spell Counters | 10% | Activate Spell Cards | 8 | [08_spellcasters_and_spells](sigils/08_spellcasters_and_spells.md) |
| **Spellbook** | Your first Spell Card per turn | Any Deck | Activate one every turn | 11 | [08_spellcasters_and_spells](sigils/08_spellcasters_and_spells.md) |
| **Reflection Mirror** | Focus monsters sent to the GY | Any Deck | Trade your focus monsters | 11 | [08_spellcasters_and_spells](sigils/08_spellcasters_and_spells.md) |
| **Conduit** | Spell Counters on your Duel Spirit and your cards | Any Deck | Keep a card that can hold them | 9 | [08_spellcasters_and_spells](sigils/08_spellcasters_and_spells.md) |
| **Armory** | Warrior monsters and Equip Cards | 12% | Equip your monsters | 10 | [09_warriors_and_equips](sigils/09_warriors_and_equips.md) |
| **Lone Wolf** | One Warrior monster, alone | 12% | Control only one | 5 | [09_warriors_and_equips](sigils/09_warriors_and_equips.md) |
| **Round Table** | Many Warrior monsters | 12% | Keep the knights coming | 6 | [09_warriors_and_equips](sigils/09_warriors_and_equips.md) |
| **Rift** | Banishing what Warrior monsters defeat | 12% | Leave nothing to bring back | 5 | [09_warriors_and_equips](sigils/09_warriors_and_equips.md) |
| **Dojo** | Warrior monsters against defenders | 12% | Attack what hides | 5 | [09_warriors_and_equips](sigils/09_warriors_and_equips.md) |
| **Manifest** | Monsters with your Duel Spirit's name | Any Deck | Play your Duel Spirit's card | 4 | [11_duel_spirit](sigils/11_duel_spirit.md) |

## Rarity

Rarity sets how often a sigil is sold and what it costs:

| Rarity | For | Price |
|---|---|---|
| **Common** | A plain boost, LP or a little damage | 50 |
| **Rare** | A search, a condition worth building on | 65 |
| **Super** | Cards or a free Special Summon every turn | 80 |
| **Ultra** | Changes how a group or the shop works | 100 |

## Tainted sigils

**Planned: none is in the game yet.** During a run, 1 of your sigils becomes **Tainted**:
the same sigil, made worse. Roll Call becomes Draft Notice. Every sigil has a Tainted form,
in the "Tainted" column of its table: its new name, and the **Taint** added to its effect.

- **When:** after you win the first Shadow Duel, before you choose a buff. You must choose
  1 of the sigils that were in your slots in that Duel. One bought just to be tainted has
  to take up a slot in the Shadow Duel first.
- **Never better:** it keeps its effect, its icon and its groups, and gains nothing. The
  Taint is only a cost.
- **Locked:** it stays Tainted and in its slot for the rest of the run. It can't be taken
  out, made a spare or sold.
- **A second one:** a challenge mode may taint a second sigil later.

To write one: the Taint limits the sigil's own effect, or costs something in the builds
that use it. It must cost something in all of them, and still leave the sigil better than
an empty slot.

To settle:

- **Draft Notice:** does "can only be Set" follow the monster out of the hand? (Suggested:
  yes, wherever it goes, so it can't be Special Summoned from the GY either. It can still
  be Flip Summoned, Tributed or discarded.)
- **Wildcards:** can Spare Key swap a Tainted sigil out, or Tracing Paper copy one?
  (Suggested: it can't be swapped, and a copy has the Taint too.)
- **The numbers** are first guesses, none measured.

## What they make together

| Sigils | Ranks | What you get |
|---|---|---|
| **Weather Vane**, Eclipse Lens, Wanted Poster | Yugimon Rules II | Turn every opposing monster into what your main Attribute beats: 400 more ATK in those battles, and coins for winning them |
| **Overwhelming Numbers**, Toy Drum, Tape Measure | Giant Slayers II | Small monsters attack twice each, stronger for each other one and for the Level of what they fight |
| **Bookmark**, Old Photograph, Stamp Book | Storybook II | Send Normal Monsters to the GY for ATK. With 5 different ones there, "Dark Magician" gains 900 |
| **Popcorn Box**, Paper Mask, Spring Coil | Jack-in-the-Box II | Turn a FLIP monster face-down again every turn and use its effect again |
| **Seed Packet**, Watering Can, Growth Chart | Beanstalk II | Start with a small monster, grow it, then Tribute it as 2 for a Level 7 and draw |
| **Burr**, Pillow Fort, Banana Peel | Mudslide II | Big monsters are put in Defense Position, and lose ATK for attacking |
| **Sunflower**, Honey Jar, Moth Lantern | Daylight II | LP from everywhere, and each gain gives LIGHT monsters ATK |
| **Half Mask**, Raven Feather, Black Ribbon | Nightfall II | LIGHT monsters count as DARK too, so Nightfall's ATK is for them as well |

## In the shop

The shop draws from every sigil in the game alike, common or theme. To bring themes in
later on purpose:

| | Today | Change to |
|---|---|---|
| **First shop** | 3 of any | 3 common |
| **Later shops** | 3 of any | 2 common, 1 theme. A reroll keeps the split |
| **Price** | 50 to 100 by rarity (Dark Magician's first 9: 70 to 90) | About 110 for a theme sigil |
| **Twice as likely to match your groups** | From your first sigil | After the first Shadow Duel |

## Still to decide

- **Pot Luck only works between Duels.** Souvenir and Doggy Bag are what it gives you
  in one. If it still loses its slots to other groups, a Rank needs a Duel effect.
- **Too many groups for 3 slots?** 3 random common sigils give a Rank I 46% of the time.
  It was 86% with 8 groups, which made groups too easy to get. If it is now too
  rare, the shop should lean towards your groups sooner.
- **The Rarity odds:** how often each is sold (so far only Loyalty Card and Shop
  Sign are rarer: a tenth as often, in `weights.json`), and whether later shops sell more
  Super and Ultra sigils.
- **FLIP monsters every turn:** Jack-in-the-Box II may be too strong with some of
  them ("Man-Eater Bug").
- **Half Mask** gives Twilight's Rank I to a single monster. That may be too easy.
- **Weather Vane** answers every match-up. If it is always the pick, it could
  change 1 monster instead of all.
- **Which opponent** you face is chosen after the Loadout. Yugimon Rules is better
  if you can see their main Attribute there and go back to change sigils.
- Whether Reflection Mirror and Spellbook, which work for any Duel Spirit, count
  as common in the shop.
