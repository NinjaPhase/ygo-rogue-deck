# Controls

YGO Rogue plays with the mouse, the keyboard or a controller, and you can
switch at any time: move the mouse and it takes over; press a key and the
highlight comes back. The bar along the bottom of the screen always shows
what the buttons do right now.

- [Mouse](#mouse)
- [Keyboard](#keyboard)

## Mouse

### Everywhere

| | |
|---|---|
| Left-click | Press a button, pick a card or an option |
| Hover over a card | Show its details |
| Scroll wheel | Scroll lists and card text |
| Click outside a pop-up, or right-click | Close it |

### Duels

| | |
|---|---|
| Hover over a card | Show its details (and its sigils) |
| Left-click one of your cards | Open its commands (Summon, Set, Activate, Attack...) |
| Left-click a Graveyard, or your Extra Deck | See the cards in it |
| Left-click your Deck | Surrender |
| Left-click cards, when an effect asks you to pick | Pick them |
| Right-click | Cancel a menu, a pick, a pile or the surrender question; with none open, the phase menu |
| Left-click the answer buttons | Answer a question (chain, activate, Yes / No) |

### Trunk (deck building)

| | |
|---|---|
| Hover over a card | Show its details |
| Left-click a card in the trunk | Add it to your deck |
| Left-click a card in your deck | Put it back in the trunk |
| Right-click a card | See it full size |

### Opening packs

| | |
|---|---|
| Hold the left button | Speed up |
| Left-click | Close a pop-up; when every card is out, pick one |

## Keyboard

### The keys

| Key | Does | Controller |
|---|---|---|
| Arrow keys | Move the highlight; change a slider | D-pad |
| Z | Select, confirm | A |
| X | Back, cancel, close | B |
| A | The screen's extra action (see below) | X |
| S | The screen's second extra action (see below) | Y |
| Q / W | Previous / next (tabs, levels, piles) | LB / RB |
| Enter | Continue (outside duels); sigils (in duels) | Start / Select |
| Escape | Details (outside duels); the pause menu (in duels) | Select / Start |

Letters type a search when a sigil asks you to name a card; Enter then
chooses.

### Menus and saves

| | |
|---|---|
| Arrow keys | Move |
| Z | Open, select |
| A | Delete the save slot highlighted |
| X | Back |
| Arrow keys, on a slider in Settings | Change it |

### Duels

| | |
|---|---|
| Arrow keys | Move between cards and options |
| Z | Select (a card's commands, a pick, an answer) |
| Hold Z | Full chain: stop for every chance to respond |
| X | Cancel a menu or pick; "No" to a question |
| Hold X | No chain: don't stop to respond |
| A | The phase menu |
| S | Show / hide the duel log |
| Q | Change pile, in a pile of cards; previous place, when picking from several |
| W | Next place, when picking from several |
| Enter | Open / close the sigils of the card shown |
| Escape | The pause menu (X resumes) |

### Rogue Mode

| | |
|---|---|
| Choosing a duelist | Arrows move, Z starts the run, A changes loadout, Q / W lower / raise the level, X goes back |
| The path | Z challenges the duelist highlighted, S reveals a hidden one (or shows their deck), A shows a sigil's info, X goes back |
| Shadow Duels | Z duels, S rerolls, A shows the sigil's info, X goes back |
| Sigil choices | Arrows move, Z chooses, S rerolls |
| Cursed sigils | Z takes the sigil, S rerolls (with Dice Jar) |
| Card roulette | Arrows move, Z spins, A rerolls, S spins all, Enter continues |
| The shop | Z buys, S rerolls, X goes back |
| A sigil's info | W steps through its fusions |
| Between duels | S shows your sigils' info |

### Trunk (deck building)

| | |
|---|---|
| Arrow keys | Move between cards |
| Z | Add the card to your deck; on a deck card, put it back |
| Q | The card's Related cards (on a deck card: back to the trunk) |
| W | Jump to your deck (on a deck card: back to the trunk) |
| A | The filters (A or X again: back to the cards) |
| S | Sort (hold: the list of sorts) |
| Escape | The card full size (left / right: previous / next) |
| X | Back |

In Related cards, Z adds the card, A switches between owned and unowned,
and X closes.

### Opening packs

| | |
|---|---|
| Hold Space or Z | Speed up |
| A or Enter | Open them all |
| Once every card is out | Arrows move, Z selects, X, Enter or Escape closes |

### Profiler

| | |
|---|---|
| F3 | Show the profiler (and start timing): where each frame's time goes, by span |
| F4 | Save its full report (every span, and the slowest frames with what took their time) to `logs/profiles/` beside the saves folder |

`YGO_PROFILE=1` starts the game with it on. The spans are timed by
`duel_core::prof` (`let _s = duel_core::prof::span("name");`); add one
around anything worth watching.
