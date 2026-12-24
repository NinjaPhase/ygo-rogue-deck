# YGO Rogue - Deck Edition

A Yu-Gi-Oh! roguelike for the Steam Deck, written in Rust. Pick a duelist,
open their starting packs, build a deck from what you pull, and duel your
way through nine rounds of opponents. Win and you earn coins, cards and
sigils that bend the rules in your favour; lose once and the run is over.

It plays with a controller or mouse and keyboard. The UI is laid out for
the Deck's 1280 × 800 screen and scales to bigger ones (1080p, 1440p and up). See
[CONTROLS.md](CONTROLS.md) for the mouse and keyboard.

- **Rogue Mode:** 35 playable duelists, each with their own loadouts and
  boosters; nine rounds with a shop between duels; Shadow Duels; Challenge
  Levels that unlock as you win; hundreds of sigils, sigil fusions and
  cursed sigils.
- **Spirit Mode** (unfinished): the same run as
  a Duel Spirit, with a few sigil slots, groups that grow in Rank, and buffs won
  in Shadow Duels.
- **The duel:** a rules engine of its own (`core/`) with the cards'
  effects, an AI opponent, and a 3D field laid out like EDOPro's.
- **Your collection:** a trunk to build your deck from, with filters,
  sorting and each card's related cards.

## Thanks

Rogue Mode is a port of
**[ygo-rogue-duelist](https://github.com/Thronior/ygo-rogue-duelist)**:
its duelists, loadouts, boosters, shop, relics (here, sigils), curses and
much of its balance come from there, and how the AI plays many of its
cards, released by its author as CC0. A big
thank you: this game wouldn't exist without it.

Other credits (EDOPro's field layout, the controller glyphs, the card
icons) are in [NOTICE](NOTICE).

## Screenshots

![Title screen](docs/screenshots/title.png)

![Choosing a duelist](docs/screenshots/choose-duelist.png)

![Building a deck in the trunk](docs/screenshots/trunk.png)

![A card's related cards](docs/screenshots/trunk-related.png)

![A duel](docs/screenshots/duel.png)

## Building

You need [Rust](https://rustup.rs) (stable) and the art.

**The art** (card artwork, the card frames and fonts, duelist portraits,
booster packs, sigils, the field, music and sounds) isn't in this
repository: it belongs to Konami and others, not to this project. The game
draws each card's face from its artwork as it's shown. Download
`ygo-rogue.zip` from the releases and copy the `assets/` folder
inside it into the repository's root, which fills in `assets/img/`,
`assets/sound/` and `assets/textures/`. The game runs without it, but you
won't see much.

Then, from the repository root:

```sh
cargo run --release -p duel_ui
```

Run it from the repository root: the game reads its cards, art, sounds
and Rogue Mode data from `assets/`, and keeps saves in `saves/` and duel
logs in `logs/`.

To make the release, one file for Windows and Linux (run it on Windows):

```sh
python tools/release.py
```

It builds the game for Windows, and for Linux in WSL (whose Ubuntu needs
Rust and the game's build libraries: see `tools/release.py`), without any
path from your machine in either (your user name included), and packs both
with their assets into `dist/ygo-rogue.zip`. Players unzip it and start
`YGO Rogue.exe` on Windows, `run.sh` on Linux.

Releases update themselves. The version is the workspace's in `Cargo.toml`
(semver, tagged `vX.Y.Z`): raise it before each release, and compile the
card scripts again (`cargo run -p duel_core --example ygoc -- core/scripts -o assets/data/cards`):
the game only reads its own version's. Next to the zip
the script writes `manifest.json` (every file's sha256) and `vX.Y.Z.patch`
(the files changed since the last release on GitHub, both games included),
and prints the `gh release create` line that publishes all three. On boot,
the game finds the newest release above its own version, downloads the
patches (or the zip, when that's smaller), installs them and starts again.
Pre-releases count unless the player turns them off in Settings → Updates.
`DUEL_NO_UPDATE=1` turns updating off; `DUEL_UPDATE_REPO=owner/repo` when
building points the game at another repo's releases, to try an update.

Optional features of the game (`-p duel_ui --features ...`):

| Feature | |
|---|---|
| `story` | Story Mode on the title menu (unfinished). |
| `spirit` | Spirit Mode on the title menu (unfinished). On by default, but not in a release. |
| `updater` | Update on boot from the GitHub releases (see above). Always on in `tools/release.py`; a debug build updates only with `DUEL_UPDATE=1`. |
| `telemetry` | Send duels (as they are played, and whole once over) and runs' records to the developer's telemetry server, under a random player id (see `telemetry/README.md`). Built in by default, but nothing is sent until the player says yes to the question on the title screen; they can change it in Settings → Duel Logs. A build without the server's key sends nothing. |

`--no-default-features` turns off the ones on by default.

Build-time settings go in a `.env` file at the repository root (see
[.env.example](.env.example)). For a release, set `DUEL_SAVE_KEY`: save
files are signed with it, so keep it the same from one release to the next.

To run the tests:

```sh
cargo test --workspace
```

The workspace:

| Folder | |
|---|---|
| `core/` | The rules engine, card effects, AI and Rogue Mode (`duel_core`). |
| `ui/` | The game (`duel_ui`), on GPUI. |
| `telemetry/` | An optional server that collects duel logs. |
| `assets/` | Cards and Rogue Mode's data; the art goes here too (see above). |
| `tools/` | Scripts that make that data ([tools/README.md](tools/README.md)). |
| `docs/` | Notes on the cards and Rogue Mode ([docs/README.md](docs/README.md)). |

## AI disclaimer

AI was used to help make this project: writing and reviewing code, porting
data and writing documentation, alongside a human developer who directs,
tests and decides what goes in.
