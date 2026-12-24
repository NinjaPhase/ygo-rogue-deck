# Spirit Mode

A run played as a **Duel Spirit**. It is Rogue Mode's run (nine Duels, its
opponents, packs, shop, LP, card roulette and Shadow Duel curses) with sigils
of its own that go in a few **slots**, form **groups**, and **buffs** for the
Spirit in place of cursed sigils. Dark Magician is the only Spirit so far.

## How it plays

| | |
|---|---|
| **Duel Spirit** | A monster, its **focus** (Dark Magician's: Spellcaster monsters), a **passive** effect, its starting packs and staple cards. It isn't on the field |
| **Slots** | 3 at the start, 4 and 5 after the first two Shadow Duels, 6 with the buff Wider Circuit. Only sigils in a slot do anything |
| **Spares** | A sigil bought with every slot full, or taken out, waits as a spare. They are changed between Duels, in the Loadout |
| **Groups** | Each sigil belongs to two. 2 sigils of a group in slots: Rank I; 3: Rank II; 4 or more: Rank III. A Rank adds to the ones before it |
| **Buffs** | After each of the first two Shadow Duels, 1 of 3 (2 of the Spirit's own, 1 any Spirit can have), with 1 reroll. Wider Circuit is offered only after the second |
| **Spell Counters** | On the Spirit, by your name plate in the Duel: 3 at most, 6 from Arcana's Rank II |

A Spirit run has no Challenge levels, unlocks, feats, sigil fusions or cursed
sigils, and doesn't touch the profile. The curses Relic Seal and Relic Mirror
are left out: what they would do to groups isn't ruled yet.

## Where it is

| Path | What |
|---|---|
| `assets/data/spirit/` | `sigils.json`, `groups.json`, `buffs.json`, `passives.json`, `spirits/*.json` (one file a Spirit), `soon.json` (those shown as Coming soon). The rest of the data is Rogue's (`RogueData::load_spirit`) |
| `core/scripts/spirit/*.ygo` | What each of them does in a Duel (YGOSCRIPT.md, section 9b) |
| `core/src/rogue/spirit.rs` | Slots, spares, Ranks, the buff offer. A Spirit run is a `RogueRun` with `spirit: Some(SpiritRun)`; `RogueRun::sigils` are those in slots |
| `core/src/engine/spirit.rs` | The Spirit in a Duel: its Spell Counters and the live Ranks |
| `ui/src/screens/spirit/` | Its screens. The shop, packs, roulette and Duel are Rogue's |
| `tools/spirit/make_icons.py` | Bakes the icons of groups and buffs (`assets/img/icons/spirit/`) from the icon font: run it after changing a `glyph` or `color` |
| `core/tests/it/spirit_effects.rs`, `spirit_run.rs` | Every effect; the run, with whole runs played by the AI (`SPIRIT_RUNS=30` for more) |
| `seeds/spirit_*.json` | Between Duels, the shop, a buff to choose, a Duel |

Saves are its own (`spirit-1.dat`...), beside Rogue Mode's.

## Adding to it

Every sigil and group, built or not: [COMMON_SIGILS.md](COMMON_SIGILS.md),
one file for each theme in `sigils/`.

- **A sigil:** its row in [`sigils/`](sigils/), its entry in `sigils.json` (`groups`: two ids of
  `groups.json`; `effect_text`; `icon`, from `assets/img/sigils/`), its script
  in `sigils.ygo` with the same text, a test in `spirit_effects.rs`.
- **A group:** its entry in `groups.json` (`ranks`: three texts), a script
  whose effects check `rank()`, then the icon tool.
- **A Spirit:** move it from `soon.json` to a file in `spirits/`, with its
  loadout; its passive in `passives.json` and `spirits.ygo`; its own buffs in
  `buffs.json` (`"spirit": "<its id>"`) and `buffs.ygo`.
- **Its text** says when a Chain Link starts: only a colon, a semicolon or
  "Once per turn/Duel, you can" does (rule `spirit-mode-chain-links`).
