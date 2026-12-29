# Collection

The title menu's **Collection**: the Duel Spirits, Spirit Mode's sigils, and
both modes' achievements, for the whole profile (`saves/profile.dat`), whatever
the save slot. Its mockup is `docs/design/ui/collection/`.

| Tab | What it shows |
|---|---|
| **Spirits** | Every Duel Spirit in the game: its picture, passive, starting sigil and buffs. A locked one is a black shape with how to unlock it, or a riddle. A buff never offered is "???" |
| **Sigils** | Spirit Mode's groups in one scrolling list, their sigils, and the best Rank reached. A sigil never seen is a black shape; a group is named once one of its sigils was seen or it reached a Rank |
| **Achievements** | Spirit Mode's (Spirits, In Person, Mastery, Groups, Feats, Discoveries, Hidden) and Rogue Mode's (Duelists, Feats, Challenge, Relics), with what each unlocks |

Every tab works the same way. At the left is a list (Spirits, groups or sets),
and the D-pad moves in it only. **A** chooses an entry: it turns green, and the
D-pad moves in what it holds (buffs, sigils or achievements). **B** goes back to
the list, and from the list leaves the screen. A click on an entry chooses it.

The details at the right never move from one entry to the next: each part has a
fixed height, and a text too long for its box scrolls (the right stick, the
wheel).

LB / RB (keys Q / W) change tab, and X the mode. The groups' list scrolls once
the highlight is 3 from its top or bottom; LT / RT (1 / 2) jump a page.

**NEW** marks an achievement earned and not highlighted yet; the title counts
them. One earned while playing gets a toast. What a profile had earned before
the Collection existed is not NEW.

## Where it is

| Path | What |
|---|---|
| `core/src/rogue/achievements.rs` | Every achievement, worked out from the profile and the data. Nothing is stored as "earned" |
| `core/src/rogue/challenge.rs` | `Profile`: `spirit_ranks`, `buffs_offered`, `buffs_taken`, `sigils_won`, `groups_won`, `achievements_looked`; `note_spirit_duel` and `note_buffs` fill them |
| `core/src/rogue/feats.rs` | `HIDDEN`: each hidden achievement's deed, and the Duel Spirit it needs (`None`: any) |
| `core/src/rogue/feats.rs` | `MASTERY`: each Spirit's own achievements, their deed, and whether the run must be won with it |
| `core/src/rogue/stats.rs` | What `DuelStats` notes of a Spirit Duel: Ranks, groups active at once, its own monster on the field |
| `Duel::spirit_deeds` | The deeds of a Duel, noted by the engine (`Duel::deed`) as they happen. A resumed Duel replays its actions, so they are kept |
| `ui/src/screens/collection/` | The screen, a file a tab |
| `AppView::note_earned` | The toasts: what is earned now and wasn't before. Call it after changing the profile |
| `core/tests/it/achievements.rs`, `deed_*` in `spirit_champions.rs` | The tests |

## Rules

- Hidden achievements count in a won or lost Duel, once it ends. Until earned
  they are "???", with no hint, and they count in the totals.
- Some hidden achievements are secrets of the game. No other text the player can
  see may give one away.
- A Spirit run's feats and deeds have names of their own in `Profile::feats`:
  Rogue Mode's duelists are never unlocked by one.
- Drawing a sigil with `sigil_icon` marks it seen. The Collection uses
  `fusions::art` and `sigil_picture`, so looking changes nothing.
- Ranks, buffs and Spirit feats count from the version that added this screen.

- **In Person** and **Mastery** count only as that Spirit. A locked Spirit's are
  "???" (they may answer a riddle), but unlike hidden ones they say whose they are.
- "Battle damage" means the last LP went to the monster's battle damage, in a
  direct attack or not, attacking or attacked. Damage by an effect doesn't count.
- Small but Mighty is about the run: the Duel that wins it must be won so.
- A sigil or group is *won with* if it was in a slot, or active at any Rank at any
  time, in a won Duel. They add up across runs. Spares don't count.
- From the Top took the place of Second Wind: who had that one has it.
- You Are What You Eat needs Spelleater's Rank I effect to apply "Polymerization";
  "Curse of Dragon" can hold it and be a Fusion Material. Heartburn needs that
  effect too: Hiccup's copy doesn't count.

## Adding to it

- **A Duel Spirit, group, sigil, buff or duelist** gets its achievement, or adds
  to a total, from the data alone. More than 28 groups need a second page
  (`it_all_fits_on_its_page` fails then).
- **A Duel Spirit** also needs a name in `IN_PERSON_NAMES`, and at least one row in
  `MASTERY` with its name, icon and text in `MASTERY_NAMES` (tests check). Mastery
  holds 28.
- **A hidden achievement:** `self.deed(player, "name")` in the engine where it
  happens, its row in `HIDDEN`, its name, icon and text in `achievements.rs`, and
  a `deed_*` test with its near misses.
- **A Spirit feat:** note it in `Profile::note_spirit_duel`, and add its row in
  `achievements.rs`. One whose count is named as a Spirit's `unlock_by` feat shows
  that Spirit as its reward: never add one for a Spirit with a riddle. A hidden
  achievement may be for one (Out of Cards), as it shows its reward only once
  earned.
- Every icon must be in `cy::glyph` (a test checks).
