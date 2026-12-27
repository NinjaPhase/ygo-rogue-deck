# Spirit Mode's packs

**Draft, being refined: the game doesn't use them yet.** It still sells the real
sets and the duelists' boosters.

To look at every half, pair two, roll a shop or open a pack, open
[packs.html](packs.html) in a browser. It needs the art in `assets/`.

## How a pack is made

A pack is made of **halves**. Each half is a fixed list of cards:

| Part | Cards | |
|---|---|---|
| **The 60** | 60 | What the half is about |
| **The share** | 30 of the 60 | What it gives when it comes second. Always the same 30 |
| **Odd ones** | 20 | Cards from anywhere, 6 of them Rare or better. They come with the first half only. A Duel Spirit's has 10, 3 of them Rare or better |
| **Staples** | 10 | Duel Spirits' halves only: 5 Spells and 5 Traps any Deck can play, better for the first Spirits: [Staples](#staples) |
| **Normal Monsters** | 20 | Duel Spirits' halves only, so a pack isn't all support: common ones of the Spirit's Type first, then its Attribute. 4 are Level 5 or 6 where there are enough; the rest are Level 4 or lower with 1600 ATK at most |

- **Pure:** one half. Its 60 and its odd ones, 80 cards (a Duel Spirit's: 100).
- **Hybrid:** all of the first half, its odd ones, and the second half's share: 110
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
| **Duel Spirits** | 10 | The 7 in the game, and drafts for Skull Servant, Vampire Lord and Pumpking. They only borrow. The Spirit's own card isn't in its pack, as it starts with it, except Skull Servant's |

**Whole sets only.** A half with an LV monster in its 60 has all of its levels and "Level
Up!"; one with a Toon has "Toon World". `check` fails otherwise. The two-Type halves are left out of the
Toon and LV rule, as those cards don't live there. Horus belongs to Blue-Eyes (and Curse of
Dragon), Armed Dragon to Red-Eyes (and Baby Dragon).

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
| **45, 40, 35** | Vampire Lord, Pumpking, Skull Servant (drafts) |

A card rated 90 or more that is out of a Spirit's reach is kept out of its 60 too, and none of
its odd ones is a rated card. The second half of a hybrid can still hold any of them.

**Covers.** Each half has a card on its wrapper (`COVER` in the recipes), always one of its
shared 30, so a hybrid never shows a card it can't give. A Duel Spirit's cover is the Spirit.

**Pictures.** Monster Reborn, Dian Keto the Cure Master and Barrel Dragon have their TCG
pictures in these packs: `ART` in the recipes, `art` in the data. When the game reads these
packs, that has to reach the set's `arts`, which is how a print has its own picture.

## In the shop

| Pack | |
|---|---|
| **1 and 2** | 10% are another Duel Spirit's, the rest any other half's |
| **3** | Always your Duel Spirit's |
| **Pure** | Rare: 10% of any of the three. The rest are hybrids |

## Changing them

`tools/spirit/pack_recipes.py` says what each half is about, and
`tools/spirit/make_packs.py` turns that into lists:

    python tools/spirit/make_packs.py make --try          # what would change
    python tools/spirit/make_packs.py make                # all of them
    python tools/spirit/make_packs.py make armory veto    # only these
    python tools/spirit/make_packs.py make armory --reroll
    python tools/spirit/make_packs.py check
    python tools/spirit/make_packs.py page

`make` lists the cards that came and went in each half, and what a pack of it gives before
and after. `--reroll` picks other odd ones and another share; the 60 come from the recipe.
If remaking only some halves would leave a card with no home or two, it stops and says so.

The same recipes always give the same lists. `check` fails if a half isn't 60, 30 and
20, or a card doesn't have exactly one home. When the lists are settled, set
`"fixed": true` in `assets/data/spirit/packs.json`: `make` then only touches halves it is
given by name, and any other change is made there by hand.

## To settle

- **Rarities** are each card's lowest in a real pack, so a strong card that was once a
  Common is a Common here.
- **Hybrids with a Duel Spirit second:** possible on the page, never rolled in a shop.
- **Starting packs:** which halves each Duel Spirit starts with.
- **Pack pictures.** One idea: each half has a picture, and a hybrid is cut diagonally between two.
