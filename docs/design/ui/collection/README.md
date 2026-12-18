# Collection: Achievements

Mockups for a new **Collection** screen, reached from the title screen, whose
first tab is **Achievements**: what the player has done, across every save
slot and run. Open `index.html` in a browser (it loads duelist portraits and
UI art from `assets/img`, a separate download, and the game's fonts).
`python shoot.py` renders screenshots into `shots/` (needs Playwright; not
committed).

## The rules

- **Profile wide**: achievements read `saves/profile.dat` (`rogue::Profile`),
  not a save slot. So Collection sits on the title screen, under the modes.
- **Tabs** (LT/RT) along the top. Achievements is the only one for now.
- **Four sets** on the left rail (LB/RB), each one static page at 1280x800:
  - **Duelists** (35): win a run as each playable duelist. A 6x6 portrait
    grid: colour once won, dim once unlocked, a silhouette while locked;
    seven pips for the Challenge levels won as them.
  - **Feats** (15): the feats that unlock duelists (`core/src/rogue/feats.rs`),
    with the game's own `unlock` wording as the condition.
  - **Challenge** (7): win a run at each Challenge level, as anyone.
  - **Sigils** (6): sigils, fusions and curses seen (`Profile::seen_sigils`).
- **Tiles** show a hexagon medallion (grey locked, cyan under way, gold
  earned), the name and progress. The duelist an achievement unlocks is a
  small picture in the corner, a silhouette until unlocked.
- **The right pane** shows the full condition, progress and reward.
- **NEW**: earned and not yet focused. Shown on the tile, its set on the rail
  and the title-screen entry.
- **Earned mid-game**: a toast over the Victory scorecard or run end, top right.
  A duelist unlock still gets its own unlock screen after it.

## To build

- An achievement list in data: id, set, name, icon, condition text, and a rule
  in `unlock_by`'s shapes (`won_as`, `feat`, `level`) plus one for seen sigils.
- `Profile::achievements_seen` for NEW. Earned is worked out from the
  profile, never stored.
- Optional: when, and in which run, each achievement was earned (the "Earned in
  a Shadow Duel against Pegasus" line on board 03).
- Icons are drawn by codepoint from the game's subset font
  (`ui/src/widgets/cy.rs`). The board uses only icons already in it.

## Open

- Story Mode has nothing profile wide yet (wins, coins and the trunk are per
  slot), so it has no achievements here.
- No rewards beyond the duelist unlocks that already exist.
- Achievement names are placeholders.
