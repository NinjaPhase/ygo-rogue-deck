# Spirit Mode

A run played as a **Duel Spirit**. It is Rogue Mode's run (nine Duels, its
opponents, shop, LP, card roulette and Shadow Duel curses) with sigils
of its own that go in a few **slots**, form **groups**, and **buffs** for the
Spirit in place of cursed sigils. Command Knight and Baby Dragon can be played;
Dark Magician, Blue-Eyes White Dragon, Red-Eyes Black Dragon and Skull Servant are unlocked by
winning a run with another Spirit, Gaia the Dragon Champion, Curse of Dragon, Vampire Lord and
Pumpking by something done in a Duel, for which the game gives only a riddle.

Its packs are its own too, each made of two halves: [PACKS.md](PACKS.md).

It is on the title menu only in a build with the `spirit` feature, on by
default: the browser version and releases (`tools/release.py`) have it. To
leave it out: `cargo run -p duel_ui --no-default-features --features telemetry`.
Its saves are kept either way.

## How it plays

| | |
|---|---|
| **Duel Spirit** | A monster, its **focus** (Dark Magician's: Spellcaster monsters), a **passive** effect, its starting sigil, packs and staple cards. It isn't on the field |
| **Slots** | 3 at the start, 4 and 5 after the first two Shadow Duels, 6 with the buff Wider Circuit. Only sigils in a slot do anything |
| **Spares** | A sigil bought with every slot full, or taken out, waits as a spare. They are changed between Duels, in the Loadout: its list has every slot, then the spares. Press a sigil in a slot to take it out, a spare to put it in the first empty slot |
| **Groups** | Each sigil belongs to one or two of those built. 2 sigils of a group in slots: Rank I; 3: Rank II; 4 or more: Rank III. A Rank adds to the ones before it |
| **Buffs** | After each of the first two Shadow Duels, 1 of 3 (2 of the Spirit's own, 1 any Spirit can have), with 1 reroll. Wider Circuit is offered only after the second |
| **Checking the build** | Y, between Duels and in the Loadout, moves to the sigils, groups and buffs at the right; Y or B goes back. The circuit in the middle is only a picture |
| **Spell Counters** | On the Spirit, by your name plate in the Duel: 3 at most, 6 from Arcana's Rank II. Shown only with a passive or group that places them |
| **Coins** | Some sigils and Treasury count or pay the run's coins in a Duel. The Duel then shows them by your name plate, with those promised for a win |
| **Card roulette** | Pot Luck and its sigils change it: more wheels, a move to the card at the left or right, a free reroll, rarer cards, a second spin |

A won run is noted in the profile (`Profile::spirits_won`), which can unlock
another Spirit: `unlock` (the text) and `unlock_by` in its file, as for Rogue's
duelists. So can what is done in a Duel (`DEEDS` in `core/src/rogue/feats.rs`,
`Duel::spirit_deeds`): `unlock_by: {"feat": ...}`, whose screen comes after that Duel. A Spirit whose `unlock` is
a riddle has `unlocked` too, what its unlock screen says: the riddle is then shown in quotation marks. After a won run the screen comes after Finish run (`ui/src/screens/unlock.rs`, with
`spirit/unlock.rs`); `seeds/spirit_unlock.json` is one attack away from it.

What every run adds up to, and its achievements: [COLLECTION.md](COLLECTION.md).

A Spirit run has no Challenge levels, Rogue feats, sigil fusions or cursed sigils
([Tainted sigils](COMMON_SIGILS.md#tainted-sigils) are planned), and unlocks
nothing of Rogue Mode's. The curses Relic Seal and Relic Mirror
are left out: what they would do to groups isn't ruled yet.

## Where it is

| Path | What |
|---|---|
| `assets/data/spirit/` | `sigils.json`, `groups.json`, `buffs.json`, `passives.json`, `spirits/*.json` (one file a Spirit), `soon.json` (those not in the game yet, which aren't shown), `weights.json` (sigils sold less often). The rest of the data is Rogue's (`RogueData::load_spirit`) |
| `core/scripts/spirit/*.ygo` | What each of them does in a Duel (YGOSCRIPT.md, section 9b) |
| `core/src/rogue/spirit.rs` | Slots, spares, Ranks, the buff offer. A Spirit run is a `RogueRun` with `spirit: Some(SpiritRun)`; `RogueRun::sigils` are those in slots |
| `core/src/engine/champions.rs` | What the Dragon Spirits' passives and buffs need |
| `core/src/engine/spirit.rs` | The Spirit in a Duel: its Spell Counters, the live Ranks, coins, and the cards won from the card roulette |
| `core/src/rogue/sigil_run.rs` | What sigils and Ranks do outside Duels (`RunEffect`) |
| `core/src/rogue/spoils.rs` | The card roulette; its screen is `ui/src/screens/rogue/spoils.rs` |
| `ui/src/screens/spirit/` | Its screens. The shop, packs, roulette and Duel are Rogue's |
| `assets/data/spirit/packs.json` | What Spirit Mode's own packs are made of (`core/src/halves.rs`): [PACKS.md](PACKS.md) |
| `tools/spirit/make_icons.py` | Bakes the icons of groups and buffs (`assets/img/icons/spirit/`) from the icon font: run it after changing a `glyph` or `color`, with the ids of new ones |
| `tools/spirit/make_pack_image.py` | Bakes the picture of a Spirit's own booster from its cutout, beside those icons |
| `core/tests/it/spirit_effects.rs`, `spirit_run.rs` | Every effect; the run, with whole runs played by the AI (`SPIRIT_RUNS=30` for more) |
| `assets/data/spirit/spirits/` | Each Spirit, in the list's order: `focus` in words, `races` and `max_level` for the engine, `relic` (its starting sigil), `locked` |
| `assets/img/spirits/` | The Spirits' cutouts (`portrait`). A locked one is blacked out by the game (`ui/src/screens/spirit/cutout.rs`) |
| `seeds/spirit_*.json` | Between Duels, the shop, a buff to choose, a Duel, a Duel with coins, the card roulette, Old Guard, Storybook, Round Table, Lone Wolf, Manifest, Little Army, Giant Slayers, Hornet Nest, Jack-in-the-Box, Breath with Backdraft, Dragonriders, Spelleater, Graverise, Burial Ground, Possession, Outbreak, and a Duel as Command Knight, Baby Dragon, Blue-Eyes White Dragon, Red-Eyes Black Dragon, Gaia the Dragon Champion and Curse of Dragon |

Saves are its own (`spirit-1.dat`...), beside Rogue Mode's.

## Adding to it

Every sigil and group, built or not: [COMMON_SIGILS.md](COMMON_SIGILS.md),
one file for each theme in `sigils/`. Every Duel Spirit: [SPIRITS.md](SPIRITS.md),
one file each in `spirits/`.

- **A sigil:** its row in [`sigils/`](sigils/) with a ✅ (a test checks that it and the text match) and its Tainted form, its entry in `sigils.json` (`groups`: its ids in
  `groups.json`, only the groups that are built: add the other one with its group; `effect_text`; `icon`, from `assets/img/sigils/`), its script
  in `sigils.ygo` with the same text, a test in `spirit_effects.rs`. One that
  works outside Duels has `run` instead of a script, and its test in
  `spirit_run.rs`.
- **A group:** its entry in `groups.json` (`ranks`: three texts), a script
  whose effects check `rank()`, then the icon tool. What a Rank does outside
  Duels is `rank_run`, a list for each Rank. When two of its Ranks are used from
  the Sigils button, each needs a short `prompt:` (about 30 characters): the
  player picks between them by it (Storybook). Then add the group to the
  `groups` of the sigils in the game that belong to it.
- **A Spirit:** its file in [`spirits/`](spirits/) with a passive and 4 own
  buffs, the same text in the data below; move it from `soon.json` to a file in `spirits/`, with its
  loadout; its passive in `passives.json` and `spirits.ygo`; its own buffs in
  `buffs.json` (`"spirit": "<its id>"`) and `buffs.ygo`.
- **Taking a sigil out of the game:** its id and price go in `RETIRED`
  (`core/src/rogue/spirit.rs`), so a run that has it gets a free slot and its coins back.
  A buff that is none any more is chosen again.
- **Its text** says when a Chain Link starts: only a colon, a semicolon or
  "Once per turn/Duel, you can" does (rule `spirit-mode-chain-links`).
