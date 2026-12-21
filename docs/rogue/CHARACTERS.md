# Starting characters

A Rogue run starts on **Choose a duelist** (`ui/src/screens/rogue/character.rs`;
the design is "Starting character" in `docs/design/ui-themes`). The duelist's
loadout gives the run:

- its **first sigil** (the loadout's relic),
- its **staple cards** (straight into the trunk),
- its **starting packs** (opened free on the next screen; often the duelist's own
  booster, a custom pack),
- what the run is offered: the duelist's own booster is sold in the last pack slot
  of every shop, and the loadout's hidden favourite sigils weigh at least ×2 in every
  offer (see [OFFER_WEIGHTS.md](OFFER_WEIGHTS.md)).

Characters and their boosters are data. Nothing about a duelist is in code.
Where they stand, and what is left to add, is in the "Starting characters"
section of [ROADMAP.md](../ROADMAP.md) (generated, see below).
The duelists a run meets as opponents, with a deck for each tier, are in
[OPPONENTS.md](OPPONENTS.md). A run is never against its own duelist.

## The files

### A duelist: `assets/data/rogue/characters/NN_<id>.json`

One file per duelist. `NN` orders the grid (6 to a row).

```json
{
  "id": "joey_wheeler",
  "name": "Joey Wheeler",
  "portrait": "JoeyWheeler.png",
  "status": "playable",
  "unlock": "Win a run with Yami Yugi",
  "unlock_by": {"won_as": "yami_yugi"},
  "loadouts": [
    { "name": "Brooklyn Bladers",
      "packs": ["JOEY-WHEELER", "JOEY-WHEELER", "MRD", "LOD"],
      "staples": [74677422, 99597615, 71625222],
      "relic": "warrior_blade" }
  ],
  "source_pack": "DRAFT-JOEY-WHEELER",
  "relic_hint": "Warrior Blade",
  "todo": ["Work left on them, listed on the roadmap"]
}
```

| Field | |
|---|---|
| `id` | Unique, snake_case. Saved in the run (`RogueRun.character`): don't rename one that has shipped. |
| `name` | Shown on the grid and kit panel. |
| `portrait` | A file in `assets/img/duelists/`. |
| `status` | `playable`: in the game (a run can start as them once unlocked), as long as a loadout of theirs is ready: its packs and staples all scripted and its relic working (`RogueData::gate`); none is: "Under Construction". `soon` (default): on the grid, locked, "Coming soon". |
| `unlock` | What unlocks them, as the screen words it: shown beside LOCKED (and under a `soon` duelist). |
| `unlock_by` | The rule behind `unlock`, checked against the Rogue profile (`profile.dat`). `{"won_as": "<id>"}`: a run won as that duelist, at any Challenge level. `{"feat": {"metric": "max_gold", "target": 300}}`: a feat's count in the profile (see "Feats" below). `{"level": 5}`: a run won at that Challenge level or above, as anyone (Copycat). None: open from the start (Yami Yugi, Seto Kaiba). |
| `loadouts` | At least one for a playable duelist. Only the first is offered; Loadout II is drawn locked. |
| `loadouts[].packs` | Set codes opened at the start, in order (a code may repeat). Any set in the card database, or a custom pack. Usually 4. Empty only with `random_packs` or `copies_deck`. |
| `loadouts[].random_packs` | Ryou Bakura: the start opens 4 different random sets instead: any booster on sale or any duelist's booster, never a pack only some shops sell. |
| `loadouts[].copies_deck` | Copycat: no starting packs. Each duel is played with the opponent's Deck plus one Copycat (one of three replaced); the run's own Deck is ignored, the shop sells it sigils only, and a won duel gives no card spoils. |
| `loadouts[].staples` | Card ids (passcodes) given at the start. Each must be in `cards.db`. |
| `loadouts[].relic` | A sigil id from `assets/data/rogue/sigils/*.json` (or one of its `aliases`). |
| `loadouts[].favored` | Sigil ids this loadout favours: at least ×2 in every sigil offer. Hidden from players. Written by `tools/rogue/import_weights.py` from ygo-rogue-duelist's `data/loadout-relics.json`. |
| `source_pack` | For a `soon` duelist: their booster in ygo-rogue-duelist's `data/packs.json`, for importing. |
| `relic_hint` | The relic the design gives them, for a `soon` duelist (may not be a sigil yet). |
| `todo` | Work left on the duelist, for the roadmap; the game ignores them. |

`RogueData::load` (`core/src/rogue/data.rs`) reads the folder. It fails on a
duplicate id, a playable duelist without a loadout, a loadout without packs, or
a relic or favourite that isn't a sigil.

### A duelist's booster: `assets/data/cards/packs/<CODE>.json`

A custom pack: a set that exists only as JSON next to `cards.db`. The game adds
these to the card database when it loads it (`CardDb::load_custom_packs`).

```json
{
  "code": "YAMI-YUGI", "name": "Yami Yugi", "kind": "character",
  "pack_image": "YAMI-YUGI.jpg", "pack_size": 9, "short_print_chance": 0,
  "rare_odds": {"rare": 80, "ultra": 20},
  "source": {"repo": "Thronior/ygo-rogue-duelist", "commit": "f8db079…", "pack": "DRAFT-YAMI-YUGI"},
  "cards":   [ {"id": 24094653, "name": "Polymerization", "rarity": "common", "weight": 2}, … ],
  "pending": [ {"id": 10000000, "name": "Obelisk the Tormentor", "rarity": "ultra", "first_print": "…"}, … ]
}
```

- `kind: "character"` keeps it out of the random shop slots, guidance and random
  starting packs. It opens from a loadout, and its own duelist's shops sell it in
  their last pack slot.
- A pack is `pack_size` cards: the first `pack_size - 1` from the commons (a Short
  Print instead `short_print_chance` of the time), the last from the rare slot,
  rolled by `rare_odds`. A rarity the pack lacks falls back to the nearest one
  it has.
- `weight` (default 1): drawn that many times as often as the other cards of its rarity.
- `cards`: every id must be in `cards.db`, or the game refuses to load.
- `pending`: cards the booster should have, but which aren't in the database yet.
  They are never drawn. Once a set import brings one in, the `custom_packs_draw_only_cards_in_the_database`
  test fails until you run `--refresh`, which moves it into `cards`.
- Pack art: `assets/img/packs/<pack_image>`.

Rarities from ygo-rogue-duelist: their `common` list is `common`. Their `rare` list
is `ultra` when the card's `rarities` name Ultra Rare, else `rare`. Their
`rarity_weights` become `weight`.

## Loadout II

`loadouts[1]`: upstream's alternate loadout (`data/character-variants.json`), written by
`python tools/rogue/import_variants.py [--only ID ...]`. It opens once a run is won as that
duelist at Challenge Lv. 2 (`LOADOUT_II_LEVEL`, upstream's `unlock_level`); until then the
duelist screen shows it (X, or a click on its tab) but Start run is off. Its packs are the
duelist's own booster twice and the variant's two supporting packs; three of those are
upstream's themed packs (Stone and Steel, Storm Tide, Savage Wilds), imported like a booster.
The script also applies upstream's two later changes to main loadouts: Pegasus's Ritual build
(his Toon build is his Loadout II) and Marik's Burn Proficiency. Loadout II has no `favored`
sigils yet.

Ryou Bakura's Loadout II, Fortune's Favorite, has `booster_relics` (booster code → sigil ids)
in place of packs and a relic: when the packs open, one booster is drawn from it and opened
4 times, and the run gains one of its relics. The table is upstream's `pack_main_relics` (the
archetype relics with at least 2 of the booster's cards, near the best fit), written by
`python tools/rogue/import_fortune.py --src CLONE`, which runs upstream's own code on a checkout
at the pinned commit.

## Feats

A duelist with `unlock_by: {"feat": ...}` opens once the profile's count for
that feat reaches `target` (upstream's `character_progression.py`, ported in
`core/src/rogue/feats.rs`). A run keeps its own progress
(`RogueRun.feats`); after every Rogue duel the UI credits it to the profile
(`Profile::observe`) and the reward notice names the duelists that opens.

| Feat | Duelist | Counted |
|---|---|---|
| `dice_and_coins` | Duke Devlin (10) | the fewer of dice rolled and coins tossed for your effects, across all duels |
| `six_attributes` | Noah Kaiba | a won duel with LIGHT, DARK, FIRE, WATER, WIND and EARTH monsters in the Main Deck |
| `tribute_roster` | Paradox Brothers | a won duel with 6+ Level 5+ monsters in the Main Deck |
| `ten_thousand_lp` | Tea Gardner | a duel won with 10,000+ LP |
| `singles_bought` | Solomon Muto (50) | singles bought, across runs |
| `max_gold` | Mokuba Kaiba (300) | the most coins held after a duel |
| `singleton_win` | Rebecca Hawkins | a won duel with no card twice in the Main Deck |
| `clutch_boss` | Serenity Wheeler | a Shadow Duel won at 500 LP or less, before healing |
| `two_rituals` | Marik Ishtar | 2+ Ritual Summons in one duel, won or lost |
| `five_banished` | Anubis | a won duel in which your effects banished 5+ cards |
| `fusion_win` | Shadi | a won duel with a Fusion Summon |
| `sixty_win` | PaniK | a duel won with a 60-card Main Deck |
| `relic_variety` | Dartz (6) | the most different sigils held after a duel |
| `relicless_shop` | Rafael | a run won without buying a sigil |
| `normal_win` | Ryou Bakura | a won duel with only monsters in the Main Deck |

Copycat's upstream unlock is "Beat the World Champion". The World Champion
isn't built yet (see the [roadmap](../ROADMAP.md)), so for now a run won at
Challenge Lv. 5 opens it.

## Adding a duelist

1. **Import their booster** (skip if they use only existing sets):
   ```
   python tools/rogue/import_character_pack.py --pack DRAFT-SETO-KAIBA --code SETO-KAIBA --where
   ```
   This writes `assets/data/cards/packs/SETO-KAIBA.json` and downloads the pack art.
   `--where` notes each pending card's first print, so you can see which sets to import.
   A card stored here under another passcode (their `card-aliases.json`, or the
   same name: Tiger Axe is 49791927 there, 49791928 here) is matched, not pending.
2. **Check the pending cards.** A booster with most of its cards pending isn't
   worth shipping yet. Import the sets they come from first (see
   `tools/README.md`), then
   `python tools/rogue/import_character_pack.py --refresh`.
3. **Make sure the relic exists** as a sigil in `assets/data/rogue/sigils/*.json`. If
   it doesn't, add the sigil first (ygo-rogue-duelist's relics are in `tools/sigils/relics.json`).
4. **Write the loadout.** For an upstream duelist, run
   `python tools/rogue/import_loadouts.py --only <id>`: it writes their loadout
   (name, packs, staples, relic) and unlock from upstream's data, by the
   duelist's upstream index in `tools/rogue/upstream_roster.py`. By hand: name,
   `packs`, `staples` (passcodes in `cards.db`) and `relic`, `"status": "playable"`,
   and their `unlock_by`. Then run `python tools/rogue/import_weights.py` to give it
   its `favored` sigils (it also refreshes `weights.json` and every loadout's
   favourites: keep only what you meant to change).
5. **Check the booster's cards:** `python tools/rogue/characters_report.py --audit <CODE>`
   lists the cards with no effect or no test. Check each against its text, and test it
   in `core/tests/it/<duelist>_pack_effects.rs`.
6. **Test:** `cargo test -p duel_core --test it -- characters`. It checks the portrait,
   every pack code, pack art, staples and relic.
7. **Regenerate the roadmap's character section:** `python tools/rogue/characters_report.py --write`.
8. **Look at it:** start a Rogue save and check the kit panel, the 4 packs and the run's first sigil.

A new duelist not in the mockup's roster also needs a portrait in
`assets/img/duelists/` and a file name number that puts them where they belong on the grid.

## Not built yet

These are drawn on the screen as the design has them, but do nothing.
Challenge levels (LB/RB) are built: see [CHALLENGE_LEVELS.md](CHALLENGE_LEVELS.md).

- **Copycat's Loadout II.** Its Randomizer makes randomised cards, so it is never built here.
- **Dueling Engine:** upstream starts it with a random starter deck and has it pick opponent
  decks after wins (`engine_deck`). Not built: it stays "Coming soon".
