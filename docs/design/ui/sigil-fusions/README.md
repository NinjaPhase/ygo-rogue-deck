# Sigil fusions on the sigil info panes

Mockups for showing, on every sigil info pane, the fusions a sigil is a
material of. Open `index.html` in a browser (it loads sigil art from
`assets/img/sigils` and the game's fonts). `python shoot.py` renders
screenshots into `shots/` (needs Playwright; not committed).

## The rules

- **Fusion tile**: one per fusion the sigil is a material of. The fusion's
  icon, **blacked out** until the profile has seen it, **in colour** after.
- **Badge, top left: X/Y**: materials held this run / materials needed.
  Grey at 0, cyan when some are held, lime (pulsing) when the sigil on offer
  would finish the fusion.
- **Seen is profile wide**: a `seen_sigils` set on `rogue::Profile`
  (`rogue/profile.json`, beside the save slots), not on `SaveData`.
- A sigil becomes seen when its face is shown: owned, made, in shop stock,
  in an offer or cursed pick, a starting relic, an opponent's sigil.
- **Focus a tile** (RS / hover): the pane's text box shows its recipe:
  every material (blacked out until seen, ticked if held). An unseen fusion
  shows "???" and no effect.

## How many to plan for

From upstream's 85 fusions (`tools/sigils/relics.json`):

| | Max | Where |
|---|---|---|
| Fusions one sigil feeds | 3 | Ember Orb. Rows hold 3; a 4th would show "+N". |
| Materials in one fusion | 8 | Unstable DNA. Recipes fit 8 S tiles on one row. |
| Fusions made of fusions | 1 | Genetic Override (Attribute Mutation + Unstable DNA). |

22 of the 85 fusion icons have no transparency (square art), so a plain
black silhouette would just be a square: they get a darkened image with a "?".

## Panes covered

Run hub SIGIL INFO (`rogue/sigils.rs`), shop sigil inspect (`rogue/shop.rs`),
character select starting relic (`rogue/character.rs`), path SIGIL INFO
modal: shop boost and Shadow Duelist (`rogue/path.rs`), cursed sigil pick
(`rogue/choose.rs`), sigil offers such as Relic Picker (`rogue/choice.rs`).
The shop stacks its tiles in the panel's top-right corner, beside the
sigil's picture, so the description keeps its size. The duel sigil drawer, Trunk card detail and the
run end's sigil icons get no tiles (see section 9 of the board).

This supersedes the earlier fusion tags in `docs/design/ui-themes`
(`round-fuse`, `shop-sigil-fuse`): badge moved to the top left, and colour
now means *seen*, not *made*.

## As built

`ui/src/screens/rogue/fusions.rs` (tiles, silhouettes, recipes, the seen
set), `Profile::seen_sigils` and `RogueData::fusions_of` in the core.
Differences from the board:

- **RB, not RS**, steps through a pane's fusion recipes (the right stick
  already scrolls text). The controls bar shows "RB Fusions" when there are
  some. On duelist select (LB/RB change the level) only the mouse focuses.
- **Tiles only, everywhere**: the path's SIGIL INFO puts them in its head,
  as the run screen does, rather than named rows.
- **Silhouettes have a cyan edge**, drawn into the picture, so black reads
  on the dark tile.
- A sigil is marked seen whenever `sigil_icon` draws it; scenario runs
  don't write the profile.
