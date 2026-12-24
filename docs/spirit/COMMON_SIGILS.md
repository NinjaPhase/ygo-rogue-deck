# Common sigils and groups

Sigils and groups for [Spirit Mode](SPIRIT_MODE.md) that help any run, whatever
its Duel Spirit. **Designed, not built yet.** Names and numbers may change.

They are what a run finds first. **Theme** groups (Arcana, Armory) come later and
are stronger, so replacing a common pair with a theme pair is a choice to make in
the middle of a run.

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

They are in [sigils/](sigils/README.md), one `.json` file for each theme, with a
page of tables. To change one, edit its file, then run
`python tools/spirit/sigil_tables.py`: it checks the files and writes the tables.

| File | Groups |
|---|---|
| [00_coins_and_shops.json](sigils/00_coins_and_shops.json) | Treasury |
| [01_normal_monsters.json](sigils/01_normal_monsters.json) | Old Guard, Storybook |
| [02_level_3_or_lower.json](sigils/02_level_3_or_lower.json) | Little Army, Giant Slayers, Hornet Nest, Beanstalk, Jack-in-the-Box |
| [03_level_4.json](sigils/03_level_4.json) | Front Line, Tag Team |
| [04_light_and_dark.json](sigils/04_light_and_dark.json) | Twilight, Daylight, Nightfall |
| [05_elements.json](sigils/05_elements.json) | Element Wheel, Brushfire, Mudslide |
| [06_any_attribute.json](sigils/06_any_attribute.json) | Spectrum, Monochrome |
| [07_traps_and_protection.json](sigils/07_traps_and_protection.json) | Ambush, Barrier |

The fields are the game's own (`assets/data/spirit/`), but for these:

| Field | What it is |
|---|---|
| `theme`, `about` | The file's heading in the tables |
| `built_on`, `pool`, `asks` | A group's row in the overview |
| `rarity` | `common`, `rare`, `super` or `ultra`, as for cards. New: the game's sigils have none yet |

A sigil still needs an `icon` and a `price` to go in the game, and a group an
`icon`, a `glyph` and a `color`.

## The wheel

Attribute weaknesses. Each Attribute is **weak to** one other:

| Attribute | Beats | Because | Opponents' monsters it beats |
|---|---|---|---|
| **LIGHT** | DARK | Light drives out the dark | 34% |
| **WATER** | EARTH | Water wears down earth | 26% |
| **DARK** | LIGHT | Dark swallows light | 18% |
| **WIND** | WATER | Wind whips up water | 9% |
| **FIRE** | WIND | Fire feeds on wind | 8% |
| **EARTH** | FIRE | Earth smothers fire | 5% |

EARTH has the most monsters to choose from (31%), so it gets the rarest target;
WATER, with 11%, gets a common one. DIVINE is outside the wheel.

## Rarity

Any run can use all of these, whatever their rarity. Rarity sets how often one is
sold and what it costs:

| Rarity | For | Price |
|---|---|---|
| **Common** | A plain boost, LP or a little damage | 50 |
| **Rare** | A search, a condition worth building on | 65 |
| **Super** | Cards or a free Special Summon every turn | 80 |
| **Ultra** | Changes how a group works | 100 |

## What they make together

| Sigils | Ranks | What you get |
|---|---|---|
| **Weather Vane**, Eclipse Lens, Wanted Poster | Element Wheel II | Turn every opposing monster into what your main Attribute beats: 600 more ATK in those battles, and coins for winning them |
| **Slingshot**, Firecracker, Kindling | Brushfire II | Small attackers burn, FIRE and WIND ones twice, and every burn gives your FIRE and WIND monsters ATK |
| **Bookmark**, Old Photograph, Stamp Book | Storybook II | Send Normal Monsters to the GY for ATK. With 5 different ones there, "Dark Magician" gains 900 |
| **Popcorn Box**, Paper Mask, Spring Coil | Jack-in-the-Box II | Turn a FLIP monster face-down again every turn and use its effect again |
| **Seed Packet**, Watering Can, Growth Chart | Beanstalk II | Start with a small monster, grow it, then Tribute it as 2 for a Level 7 and draw |
| **Burr**, Pillow Fort, Banana Peel | Mudslide II | Big monsters are put in Defense Position, and lose ATK for attacking |
| **Sunflower**, Honey Jar, Moth Lantern | Daylight II | LP from everywhere, and each gain gives LIGHT monsters ATK |
| **Half Mask**, Raven Feather, Black Ribbon | Nightfall II | LIGHT monsters count as DARK too, so Nightfall's ATK is for them as well |

## In the shop

7 of today's 10 sigils are in Arcana, so 82% of first shops hold 2 or more of
them. With these 59 added, and nothing else changed, that is 3%. To bring themes
in later on purpose:

| | Today | Planned |
|---|---|---|
| **First shop** | 3 of any | 3 from these files |
| **Later shops** | 3 of any | 2 from these files, 1 theme. A reroll keeps the split |
| **Price** | 70 to 90 coins | 50 to 100 by rarity, about 110 for a theme sigil |
| **Twice as likely to match your groups** | From your first sigil | After the first Shadow Duel |

## Still to decide

- **Too many groups for 3 slots?** 3 random sigils give a Rank I 49% of the time.
  It was 86% with 8 groups, which made groups too easy to get. If it is now too
  rare, the shop should lean towards your groups sooner.
- **The Rarity odds:** how often each is sold, and whether later shops sell more
  Super and Ultra sigils.
- **FLIP monsters every turn:** Jack-in-the-Box II may be too strong with some of
  them ("Man-Eater Bug").
- **Half Mask** gives Twilight's Rank I to a single monster. That may be too easy.
- **Weather Vane** answers every match-up. If it is always the pick, it could
  change 1 monster instead of all.
- **Which opponent** you face is chosen after the Loadout. Element Wheel is better
  if you can see their main Attribute there and go back to change sigils.
- Whether common sigils only ever have common groups, as here, or a few also have
  a theme group.
- Whether Reflection Mirror and Spellbook, which work for any Duel Spirit, count
  as common in the shop.
