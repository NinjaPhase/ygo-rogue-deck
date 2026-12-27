# Spirit Mode's packs

Spirit Mode's shops sell these and its runs start with them, instead of the real sets and
the duelists' boosters, which Rogue Mode keeps (`core/src/halves.rs`).

To look at every half, pair two, roll a shop or open a pack, open
[packs.html](packs.html) in a browser. To open a Duel Spirit's starting packs and compare
them with what it started with before, open [starting_packs.html](starting_packs.html). Both need the art in
`assets/`.

## How a pack is made

A pack is made of **halves**. Each half is a fixed list of cards:

| Part | Cards | |
|---|---|---|
| **The 60** | 60 | What the half is about |
| **The share** | 30 of the 60 | What it gives when it comes second. Always the same 30 |
| **More that suit it** | 20 | More cards of its Type, Attribute or theme, 6 of them Rare or better. They come with the first half only. A Duel Spirit's has 10, 3 of them Rare or better |
| **Staples** | 10 | Duel Spirits' halves only: 5 Spells and 5 Traps any Deck can play, better for the first Spirits: [Staples](#staples) |
| **Normal Monsters** | 20 | Duel Spirits' halves only, so a pack isn't all support: common ones of the Spirit's Type first, then its Attribute. 4 are Level 5 or 6 where there are enough; the rest are Level 4 or lower with 1600 ATK at most |

- **Pure:** one half. Its 60 and its 20 more, 80 cards (a Duel Spirit's: 100).
- **Hybrid:** all of the first half, its 20 more, and the second half's share: 110
  cards (130), less any that both have (98 at the fewest in 3,000 tried).
- "Magical Sword + Armory" and "Armory + Magical Sword" are different packs, and
  each is the same every time.

Only the halves are stored, so any two can be paired and nothing else has to be fixed.

Of the 9 cards in a hybrid, about 5 come from the first half. A half's own cards (the
Red-Eyes family, the Toons) are drawn 2.5 times as often as the rest: about 5 of 9
in a Duel Spirit's pure pack, 4 in its hybrid.

## The halves

Every card has one **home**, so nothing is left out. The other places it appears borrow it.

| Kind | Halves | |
|---|---|---|
| **Two Types** | 24 | Magical Sword (Warrior and Spellcaster), Armored Undead (Warrior and Zombie)... Every other monster lives here, with its Type's Spells and Traps |
| **Spells** | 5 | Armory, Lay of the Land, Lost Knowledge, Scorched Earth, Sleight of Hand |
| **Traps** | 4 | Ambush, Veto, Slow Burn, Haunted Ground |
| **Archetypes and themes** | 20 | Toons, Gravekeeper's, Amazoness, Harpies, Archfiends, LV, other ways to win, Unions, coins and dice, thieves, Rituals and Fusions are homes. The Attributes, Flip, Normal and Effect Monsters only borrow |
| **Duel Spirits** | 10 | They only borrow. Each one's packs hold the Spirit's own card, except Command Knight's, where another copy would be too strong; it can still turn up in another pack (`NOT_OWN` in the recipes). Blue-Eyes starts with 2 copies: its packs hold the third, "Blue-Eyes Ultimate Dragon" and "Polymerization", all three as Secret Rares (`SECRET` in the recipes). Those three, and a Spirit's own card where it is Rare or better, are drawn 4 times as often as the half's other named cards (`CHASE`) |

**Whole sets only.** A half with an LV monster in its 60 has all of its levels and "Level
Up!"; one with a Toon has "Toon World". `check` fails otherwise. The two-Type halves are left out of the
Toon and LV rule, as those cards don't live there. Horus belongs to Blue-Eyes (and Curse of
Dragon), Armed Dragon to Red-Eyes (and Baby Dragon).

### The 20 more

They are other halves' cards, shared out to where they fit: each half takes one in turn, the
best match for its Types, Attributes and words (`MORE` in the recipes), and cards in the fewest
halves so far go first. A Spell or Trap half's are mostly monsters that go with it (burn
monsters in Slow Burn), as its 60 has none. A card that does nothing without another is only
there if a card it names is too; `check` fails otherwise.

### Staples

`STAPLES` in the recipes rates about 90 Spells and Traps, from Pot of Greed (100) down to
Fake Trap (21). Each Spirit has a target, and each of its 10 staples is the one nearest to that
target, give or take a random 12. Later Spirits are harder to win with:

| Target | Duel Spirits |
|---|---|
| **90** | Command Knight, Baby Dragon |
| **78** | Dark Magician, Red-Eyes Black Dragon |
| **66** | Blue-Eyes White Dragon |
| **56** | Gaia the Dragon Champion, Curse of Dragon |
| **45, 40, 35** | Vampire Lord, Pumpking, Skull Servant |

A card rated 90 or more that is out of a Spirit's reach is kept out of its 60 too, and none of
its 10 more is a rated card. The second half of a hybrid can still hold any of them.

**Covers.** Each half has a card on its wrapper (`COVER` in the recipes), always one of its
shared 30, so a hybrid never shows a card it can't give. A Duel Spirit's cover is the Spirit.

### Wrappers

`tools/spirit/make_wrappers.py make` draws them, from each half's colour (`COLOR`) and its
cover cut out of the card (`assets/img/pack_stars/`). Each half has up to three pictures in
`assets/img/packs/spirit/`:

| File | |
|---|---|
| `<half>_pure.webp` | The whole wrapper, with gold ends |
| `<half>_first.webp` | Its name and star, with silver ends, for when it comes first |
| `<half>_second.webp` | The part below the slash, see-through above it. Not for Duel Spirits |

A hybrid is the second's picture laid over the first's, so any two go together. To change a
cover: change `COVER`, `make_packs.py make`, `make_wrappers.py cut <half>`, look at the cutout,
`make_wrappers.py make <half>`, then `python tools/art.py upload`. A half with a new name or
colour only needs the last two.

**Pictures.** Monster Reborn, Dian Keto the Cure Master and Barrel Dragon have their TCG
pictures in these packs: `ART` in the recipes, `art` in the data. When the game reads these
packs, that has to reach the set's `arts`, which is how a print has its own picture.

## In the shop

After a Duel you win:

| Pack | First half |
|---|---|
| **1** | Random: any half, other Duel Spirits' too, all as likely |
| **2** | Random like pack 1, but about 30% of the time it follows the Deck you just won with |
| **3** | Always your Duel Spirit's |

- **Rerolls are random:** all three packs are drawn like pack 1, your own Spirit's no more
  likely than any other. Only a sigil changes that.
- **Second halves are always random,** never a Duel Spirit's. 10% of packs have none (pure).
- No two packs of a shop have the same first half.

### How pack 2 follows the Deck

| After Duel | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 |
|---|---|---|---|---|---|---|---|---|
| **Follows** | 40% | 37% | 34% | 31% | 29% | 26% | 23% | 20% |

About 30% over a run: a nudge, there but not obvious. The rest of the time it is random.

When it follows, each half (Duel Spirits' aside) is scored against every card in the Deck:

- **What the card is:** its Type and Attribute, an LV monster, a Toon, a Flip or Union
  monster, an Equip, Continuous, Field or Counter card... counts for a half that has more of
  those than the game does. LV and Toons count most. Normal Monsters and ordinary Spells and
  Traps count little, as every Deck has some. Type and Attribute count less for an archetype's
  half: Warriors alone don't lead to Amazoness.
- **The card itself:** more if it is in the half's 60, less the more halves have it.

The better the fit the likelier the half (the score cubed), but none is over 35%, so a
focused Deck still sees others. For example:

| Deck | Pack 2, when it follows |
|---|---|
| LV monsters, some Warriors | Level Up 35%, Dragon Riders 35%, Magical Sword 12%, Iron Legion 6% |
| Dragons | Dragon Sorcery 35%, Sky Lords 35%, Dragon Riders 18%, Gale 5% |
| Zombies | Armored Undead 35%, Grave Pact 35%, Special Talents 12%, Forbidden Arts 8% |
| Warriors | Dragon Riders 35%, Magical Sword 27%, Iron Legion 15%, Amazoness 7% |
| Mai Valentine: Thunder over the Nest | Gale 35%, Hunting Ground 34%, Sky Lords 13%, Special Talents 3% |
| Mako Tsunami: Umi Beatdown GOAT | Deep Blue 35%, Sunken City 19%, Ironclads 18%, Swamp Things 12% |

`SHOP` and `TAGS` in the recipes set all of this; `make` writes it to the data as `shop` and
each half's `fits`. `make_packs.py shop weevil` lists the chances for a Deck, and
[packs.html](packs.html) rolls shops for one.

**In the game:** the shop is rolled as the Duel is won, before the Deck can be changed, so the
Deck at that moment is the last Duel's.

**A path's pack:** each path before a Duel still promises one. It is any but your own
Spirit's, drawn like pack 1, and it is that shop's pack 1. A reroll doesn't keep it.

**More than three packs** (a sigil's): the others are drawn like pack 1.

## At the start of a run

Four packs: two of the Duel Spirit's own, then two of halves that suit it. The first is pure.
The other three each have a random second half, never a Duel Spirit's and none twice, picked
as the run starts.

| Duel Spirit | Its other two |
|---|---|
| **Command Knight** | Warpath, Warpath |
| **Baby Dragon** | High Roller, High Roller |
| **Dark Magician** | Magical Sword, Dragon Sorcery |
| **Blue-Eyes White Dragon** | Sky Lords, Melting Pot |
| **Red-Eyes Black Dragon** | Sky Lords, Special Talents |
| **Gaia the Dragon Champion** | Dragon Riders, Melting Pot |
| **Curse of Dragon** | Dragon Sorcery, Sky Lords |
| **Vampire Lord** | Grave Pact, Thieves' Den |
| **Skull Servant** | Armored Undead, Grave Pact |
| **Pumpking the King of Ghosts** | Grave Pact, Deep Forest |

Each Spirit's file in `assets/data/spirit/spirits/` names them, and `START` in the recipes
says the same (`check` compares the two).

## In the code

A pack's code names its halves: `spirit:armory` is pure, `spirit:armory+veto` has Veto second,
and `spirit:armory+?` any second half (starting packs only). `CardDb::set` builds the set a code
names when it is asked for. They are not among `CardDb::sets`: there are over 3,000.

## Changing them

`tools/spirit/pack_recipes.py` says what each half is about, and
`tools/spirit/make_packs.py` turns that into lists:

    python tools/spirit/make_packs.py make --try          # what would change
    python tools/spirit/make_packs.py make                # all of them
    python tools/spirit/make_packs.py make armory veto    # only these
    python tools/spirit/make_packs.py make armory --reroll
    python tools/spirit/make_packs.py check
    python tools/spirit/make_packs.py shop weevil
    python tools/spirit/make_packs.py page

`make` lists the cards that came and went in each half, and what a pack of it gives before
and after. `--reroll` picks other cards for the 20 more and another share; the 60 come from the recipe.
If remaking only some halves would leave a card with no home or two, it stops and says so.

The same recipes always give the same lists. `check` fails if a half isn't 60, 30 and
20, or a card doesn't have exactly one home. When the lists are settled, set
`"fixed": true` in `assets/data/spirit/packs.json`: `make` then only touches halves it is
given by name, and any other change is made there by hand.

## To settle

- **Rarities** are each card's lowest in a real pack, so a strong card that was once a
  Common is a Common here, except in Blue-Eyes' packs (`SECRET`).
- **Hybrids with a Duel Spirit second:** possible on the page, never rolled in a shop.
- **Sigils that change rerolls:** none yet. Two that fit: pack 2 still follows your Deck, or
  pack 3 stays your Spirit's.
