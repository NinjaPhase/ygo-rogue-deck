# tools/

Scripts that make the game's data and help work on it. Nothing here runs
when the game is built or played: the game reads what they write
(`assets/data/cards/cards.db`, `assets/data/rogue/`, `assets/data/cards/packs/`,
`assets/img/`), and that output is committed, all but the art in
`assets/img/`, which is a separate download (see the README). Run them from the repo root;
each script's header has its full usage.

- `cards/` is how cards get in. Its `sql/effects/*.sql` files hold the old
  JSON effects, kept in `cards.db` as data: duels run only YGOScript
  (`docs/cards/YGOSCRIPT.md`).
- `rogue/` and `sigils/` import Rogue Mode's content from
  [ygo-rogue-duelist](https://github.com/Thronior/ygo-rogue-duelist) (CC0).
  They are re-run when upstream changes or a missing card arrives.
- `dev/` drives a running game, for checking changes by hand or by script.
- `art.py` keeps the art in a private repo of its own; `art.lock` names the commit there that goes with this
  one. `check` compares yours with it, `upload` saves yours, `download` fetches it, `merge` puts two branches'
  new art together, and `tag` makes it the next version (`art-v2`, ...) once its pull request is merged.
- `release.py` builds the release, `dist/ygo-rogue.zip`, for Windows and Linux; GitHub runs it for each version tag (`docs/RELEASING.md`).

## cards/: the card database (`assets/data/cards/cards.db`)

| | |
|---|---|
| `import_set.py` | Import a booster set or starter deck from YGOPRODeck (or Yugipedia): its cards, card list, rarities and shop entry. |
| `import_promos.py` | Import promotional cards (`promos.json`: a video game's promos, tins, sneak peeks, prizes) as never-sold `promo` sets, with only the cards listed. `--list partial_sets.json` imports the partial sets the same way. |
| `import_ocg.py` | Import the early OCG sets (`ocg_sets.json`: Vol.1–7, Booster 1–7, the Starter Boxes) from Yugipedia's OCG-JP lists, as `region = 'ocg'` sets: listed, never sold. Only their Normal Monsters are added for now; a set missing some of its cards is stored with `complete = 0`. |
| `fetch_images.py` | Download every card's artwork into `assets/img/cards_cropped/` (the game draws the faces from it; `--full` for whole card pictures). |
| `relations.py` | Rebuild `card_relations` (the trunk's Related cards) from every card's effects; hand fixes in `sql/relations.sql`. |
| `apply_sql.py` | Apply a SQL script to the database: `python tools/cards/apply_sql.py <script.sql>`. |
| `migrate.py` | Bring an older database up to `schema.sql`. |
| `schema.sql` | The database's schema. |
| `card_info.py` | What Yugipedia says about cards (names or ids): text and stats, TCG and OCG prints (each marked with our set code if `cards.db` has the set; `--dates` orders them by release), rulings by section with their sources, and tips. `--only basic tcg ocg rulings tips`, `--all-regions`, `--json`. |
| `set_info.py` | What Yugipedia says about a whole set (name or our code), read-only: its type, size, release dates and card lists; one list's cards (OCG-JP by default; `--game tcg`, `--list TCG-NA`) with number, rarity and New/Reprint; each card's status with us (not in `cards.db`, needs a script, needs none, scripted in which file, stats that differ) and a summary of what's left; and every card's `card_info.py` information, fetched in batches. `--list-only`, `--only`, `--dates`, `--json`, `--out <file>`. |
| `yugipedia.py` | Yugipedia API helpers, used by `import_set.py`, `fetch_images.py`, `card_info.py` and `set_info.py`. |
| `sql/effects/<set>.sql` | Each set's old JSON card effects, applied with `apply_sql.py`: data only, not run. |
| `ocg_sets.json` | The OCG sets `import_ocg.py` reads: our set code, Yugipedia's set name and the first Japanese release date. |
| `promos.json` | The promo products `import_promos.py` reads: our set code, YGOPRODeck's set name, release date and the cards we carry. |
| `partial_sets.json` | The products the Rogue opponents' cards from The Lost Millennium on were first printed in, with only those cards; also each product's `kind` (`pack`, `deck`, `promo`) and `size` (every card in it). Written by `tools/rogue/import_opponents.py --partial-sets` (codes and kinds edited by hand are kept); `import_promos.py --list` stores a product holding fewer cards than its size with `complete = 0`. |
| `sql/set_dates.sql` | Each set's first North American release date. |
| `sql/arts.sql` | Prints with their own art. |

Adding a set: `import_set.py`, then `fetch_images.py`, then its effects in
YGOScript (`docs/cards/YGOSCRIPT.md`; `ygoc` marks the cards still without
one Unimplemented), then `relations.py`.

TCG and OCG: every set has a `region`, `tcg` (the default) or `ocg`. A card
is OCG-only when every set holding it is an OCG one (`CardDb::is_ocg_only`);
the trunk's detail names a TCG print first and tags an OCG one "(OCG)".
OCG sets are never sold (`CardSet::on_sale`), but their cards play anywhere,
mixed with TCG cards. `complete = 0` marks a set whose card list is only partly
imported: the OCG sets' Fusions, Effect Monsters, Spells and Traps wait for
their effects, and the partial TCG sets (`partial_sets.json`) hold only the
opponents' cards. A partial set is listed but never sold (`CardSet::on_sale`).

## story/: Story Mode's decks

`import_eds.py` imports The Eternal Duelist Soul's Initial Deck pools and
the character select's duelists from Yugipedia into `assets/data/story/`,
and lists their missing cards in `docs/story/STORY_CARDS_MISSING.md`.
`--cache DIR` keeps the pages; `--offline` reads only them. See
`docs/story/STORY.md`.

## rogue/: starting characters and opponents

See `docs/rogue/CHARACTERS.md` and `docs/rogue/OPPONENTS.md`.

| | |
|---|---|
| `import_character_pack.py` | Import a duelist's booster from ygo-rogue-duelist (`--pack DRAFT-SETO-KAIBA --code SETO-KAIBA [--where]`) as `assets/data/cards/packs/<CODE>.json`, with its art. Cards not in `cards.db` go to `pending`. `--refresh` moves pending cards that have since been imported into the pack. |
| `import_opponents.py` | Import ygo-rogue-duelist's Rogue opponents: one file per duelist in `assets/data/rogue/opponents/` with a deck per tier, plus their portraits. Cards not in `cards.db` go to each deck's `pending`, listed in `docs/rogue/OPPONENT_CARDS_MISSING.md`. `--where` notes first prints; `--refresh` moves newly imported cards in; `--partial-sets` writes `tools/cards/partial_sets.json` from the pending cards. See `docs/rogue/OPPONENTS.md`. |
| `import_weights.py` | Import ygo-rogue-duelist's offer weighting for our sigils (matched by name through `tools/sigils/relics.json`): `assets/data/rogue/weights.json` (Deck rules, archetype lists, rarity, named cards, LP and coin flags, each card's archetypes) and each loadout's hidden `favored` sigils. Reads their Python without running it. `--src` reads a local clone. See `docs/rogue/OFFER_WEIGHTS.md`. |
| `import_loadouts.py` | Write each duelist's Loadout I and unlock from ygo-rogue-duelist's data (`--only ID`, `--dry-run`); playable duelists are left alone, with any difference printed. |
| `import_variants.py` | Write each duelist's Loadout II from their alternate loadouts (`data/character-variants.json`), and upstream's later Pegasus and Marik main-loadout changes. See `docs/rogue/CHARACTERS.md`. |
| `import_fortune.py` | Write Ryou Bakura's Fortune's Favorite (his Loadout II): which archetype relics fit each duelist's booster, from upstream's `pack_main_relics`, run on a checkout (`--src CLONE`). |
| `upstream_roster.py` | Our duelist ids → upstream's character indexes, and their pack ids → our set codes. |
| `import_categories.py` | Import ygo-rogue-duelist's 82 shop categories (`shop_rewards.py`) as `assets/data/rogue/categories.json`: labels, offer weights, each category's cards (upstream's matching rules over upstream's card texts), shelf focus weights, Deck share, guaranteed cards, sigil tiers and retired ids. Reads their Python without running it. `--src` reads a local clone. See `docs/rogue/OFFER_WEIGHTS.md`. |
| `import_shop_packs.py` | Import ygo-rogue-duelist's shop boosters as custom packs (`assets/data/cards/packs/<CODE>.json`, kind `pack`) and their single-card weights (`assets/data/rogue/shop.json`). Cards not in `cards.db` go to `pending`, listed in `docs/rogue/SHOP_PACK_CARDS_MISSING.md`; `--refresh` moves newly imported ones in. |
| `import_stinkers.py` | Import the cards the Junk curse draws from (their Stinkers pack) into `assets/data/rogue/junk.json`; the ones `cards.db` lacks are listed in `docs/rogue/CURSES.md`. |
| `characters_report.py` | Print each duelist's status, loadout and missing content. `--write` regenerates the "Starting characters" section of `docs/ROADMAP.md` (what is still open). |

## sigils/: sigil data

| | |
|---|---|
| `import_relics.py` | Build `relics.json`, the catalog of ygo-rogue-duelist's relics (our sigils): name, kind (regular, shadow, fused), price, text, art, fusion pieces. Reads their Python without running it. |
| `relics.json` | That catalog, at the commit it was read from. |
| `fetch_art.py` | Download each relic's picture from their `assets/relics/` into `assets/img/sigils/<Name>.png` (e.g. `DiamondAnkh.png`), leaving the game's own icons there alone. |

## dev/: development helpers

| | |
|---|---|
| `control.py` | Keep one game running (`duel_ui control --listen`) and stream JSON commands to it, answers passed straight back: `control.py start --from <saves>` (`--deck-up` puts each Rogue run's trunk in its deck, so its Duel opens), then `control.py '{"cmd":"press","button":"lb"}'` (or JSON lines on stdin; `--brief` to shorten states), `control.py stop`. |
