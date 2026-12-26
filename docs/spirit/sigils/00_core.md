# Core

**Not in the game yet: neither group nor any of these sigils is implemented.**

For any Deck. Every Deck has a hand, and every Deck has columns: nothing here asks for a Type,
an Attribute or a Level. They fill a slot in any run, and each one leads to another group.

How the text reads, and every other group, is in [COMMON_SIGILS.md](../COMMON_SIGILS.md).

## Groups

### Swap Meet

The cards you draw. Pool: any Deck. Asks you to: trade the card you don't need.

| Rank | Effect |
|---|---|
| **Rank I** | Once per turn, you can shuffle 1 card from your hand into your Deck; draw 1 card. |
| **Rank II** | Instead of drawing 1 card, the Rank I effect can look at the top 3 cards of your Deck, add 1 of them to your hand, and shuffle the rest into your Deck. |
| **Rank III** | The Rank I effect can also be used during your opponent's turn. |

- It never gives you more cards, only better ones.

### Crossroads

Where your monsters stand. Pool: any Deck. Asks you to: choose who faces whom.

| Rank | Effect |
|---|---|
| **Rank I** | Once per turn, you can move 1 monster you control to another of your Monster Zones. |
| **Rank II** | The Rank I effect can move 1 monster your opponent controls to another of their Monster Zones instead. |
| **Rank III** | Once per turn, 1 monster you control with no monster directly across from it can attack directly. |

- **Directly across** is the opponent's Monster Zone in the same column.
- Two monsters can't trade places: the zone must be free.
- Backdraft looks at the same columns. Rank II puts a monster in front of the Set card you
  want to destroy.

## Sigils

| In game | Sigil | Effect | Tainted | Groups | Rarity |
|:-:|---|---|---|---|---|
|  | **Library Card** | At the start of the Duel: Look at the top 5 cards of your Deck, then place them on top of your Deck in any order. | **Overdue Card:** Look at the top 3 cards instead of 5. | Swap Meet, Manifest | Rare |
|  | **Egg Timer** | Once per turn, during your End Phase, if you did not Normal Summon or Set a monster this turn: Draw 1 card. | **Slow Timer:** You cannot use this effect if a monster you control attacked this turn. | Swap Meet, Manifest | Rare |
|  | **Rain Check** | Once per turn, instead of conducting your normal draw, you can add 1 monster from your GY to your hand. | **Expired Check:** Only Level 4 or lower monsters can be added. | Swap Meet, Reflection Mirror | Super |
|  | **Takeaway Box** | Once per Duel, after a Normal Spell Card you activated resolves, you can add that card to your hand instead of sending it to the GY. | **Soggy Box:** You cannot activate that card again this turn. | Swap Meet, Spelleater | Super |
|  | **Plumb Line** | Monsters you control gain 300 ATK while battling the monster directly across from them. | **Bent Line:** Monsters you control lose 200 ATK while battling any other monster. | Crossroads, Dojo | Common |
|  | **Paper Chain** | Monsters you control that are next to another monster you control gain 200 ATK/DEF. | **Torn Chain:** Each time one of those monsters is destroyed by battle, the monsters next to it lose 200 ATK until the end of the next turn. | Crossroads, Front Line | Common |
|  | **Garden Gate** | Battle damage you take from monsters with no monster of yours directly across from them is halved. | **Creaky Gate:** Battle damage you take from other monsters is increased by 200. | Crossroads, Little Army | Common |
|  | **Skipping Rope** | Once per turn, if a monster you control destroys a monster by battle: You can move your monster to another of your Monster Zones, then it can attack the monster directly across from it. | **Tangled Rope:** Your monster loses 500 ATK during that attack. | Crossroads, Lone Wolf | Super |

[Crosswind](12_dragons.md#sigils) is in Crossroads too.

## What they do together

| Build | Sigils | Ranks | How it plays |
|---|---|---|---|
| **The regular** | Library Card, Rain Check, Egg Timer | Swap Meet II, Manifest I | The card you need every turn, your Duel Spirit's card first |
| **The duel at dawn** | Plumb Line, Skipping Rope, Garden Gate | Crossroads II | Line up a monster you can beat, beat it, then step across to the next one |
| **The long way round** | Crosswind, Paper Chain, Chimney | Crossroads I, Backdraft I | Move the monster, or the card behind it, until both burn together |

## To settle

- **Too good in every Deck?** Sigils that fit anything can become the pick every time. If so,
  lower Swap Meet II to the top 2 cards first.
- **Choosing zones:** the game places cards from the center out. Crossroads is better if you
  can choose the zone when you Summon. (Suggested: only while Crossroads is active.)
- **The numbers** are first guesses, none measured.
