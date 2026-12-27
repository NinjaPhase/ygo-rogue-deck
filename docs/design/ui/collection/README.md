# Collection

Mockups for a **Collection** screen, reached from the title screen: the Duel
Spirits, Spirit Mode's sigils, and both modes' achievements, across every save
slot and run. Built: `docs/spirit/COLLECTION.md` is how the game does it. Open `index.html` in a browser (it loads art from
`assets/img`, a separate download).

- `python shoot.py`: screenshots into `shots/` (needs Playwright; not
  committed), and a list of anything cut off or missing.
- `python make_data.py <checkout>`: `spirit-data.js` again, from that
  checkout's `assets/data/spirit`. It was made from the `spirit-sigils`
  worktree (98 sigils, 23 groups), to draw the screen at a later size.

Names, texts and unlocks are the game's. The progress shown, the achievements'
names and Spirit Mode's feats are made up.

## The rules

- **Profile wide**: it reads `saves/profile.dat` (`rogue::Profile`), not a save slot.
- **Three tabs** (LT/RT): Spirits, Sigils, Achievements.
- **Unseen things stay hidden**: a silhouette and "???". A group is named once
  one of its sigils has been seen. Nothing says what goes well together.
- **Duel Spirits not in the game yet** aren't shown.
- **Spirits**: tiles, the chosen one's cutout, then its passive, starting sigil
  and buffs. One box describes whichever is in focus (Y moves to the buffs).
- **Sigils**: groups on the left, 16 to a page (LB/RB; 31 are planned), up to
  12 sigils, and the group's Ranks with the best one reached.
- **Achievements**: X switches between the modes, LB/RB goes through the sets.
  - Spirit Mode: Spirits (win with each), Groups (Rank III in each), Feats, Discoveries, Hidden.
  - Hidden: most are done as one Duel Spirit, The Proper Champion as any. "???"
    until earned, then its name and condition. They count in the totals.
  - Rogue Mode: Duelists, Feats, Challenge, Sigils.
- **Rewards**: only the unlocks the game already has.
- **Rogue Mode's sigils** aren't browsable, only counted.
- **NEW**: earned and not yet focused. **Earned mid-game**: a toast; unlock
  screens follow as now.

## Where the game differs

- LB / RB change tab. A goes into the list's entry, shown green, and B back; Y does nothing.
- The groups are one scrolling list, and LT / RT jump a page.
- Several achievements earned at once are toasts one under another, not "+1 more".
- The totals come from the game's data, so they grow with it.
- A group that reached a Rank is named, even if none of its sigils was seen.

## Notes from before it was built

Already in the profile: `spirits_won`, `character_levels`, `feats`, `seen_sigils`.

- `seen_sigils` has both modes' ids. No id is in both, so count each mode by its own `RogueData`.
- New in `Profile`: the best Rank reached in each group, buffs offered, buffs
  taken, Spirit Mode's feats, achievements looked at. These count only from the
  update that adds them.
- Hidden achievements need new deeds from the engine, like `spirit_deeds`
  (`core/src/engine/champions.rs`), each but The Proper Champion checked against the run's Duel Spirit.
  The Proper Champion is the secret pair of `core/src/engine/riders.rs`: Gaia
  rides Curse of Dragon whatever their Levels, with no buff needed. No other text
  in the game may give it away.
- A Spirit run credits no feats today (`ui/src/app/duel.rs`): its own must stay
  apart from Rogue Mode's, which unlock duelists.
- Drawing a sigil marks it seen (`sigil_icon`): this screen needs a way to draw
  one that doesn't.
- A sigil with no group built yet (Watering Can on main) needs a row of its own
  at the end of the groups.
- More than 24 groups need a second page of achievements.
