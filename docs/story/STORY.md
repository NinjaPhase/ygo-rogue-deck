# Story Mode

After *Yu-Gi-Oh! The Eternal Duelist Soul* (EDS). Built with the `story`
feature (`cargo run -p duel_ui --features story`); without it the title
offers Rogue Mode only.

- **New game**: pick the Initial Deck, Black, Red or Green, and start with
  1000 coins. Each is 40 cards rolled from EDS's eleven pools; the colour
  decides how many come from Pools 6, 7 and 8 (Red leans on Pool 6, Green
  on Pool 7, Black on Pool 8). Pools 1 and 5 are dealt whole.
- **Duel** (the hub) opens the character select: Tristan Taylor, Tea
  Gardner, Yugi Muto, Bakura Ryou and Joey Wheeler, each with their EDS
  Deck, their record against you and any of their cards not in the game
  yet. Then the VS screen and the duel.
- **After a duel**: a win pays 500 coins and spins the card roulette (one
  card of the beaten Deck, already in the trunk; a reroll costs 15 coins),
  then back to the select. A loss pays 100.
- **Shop** and **Trunk** are the hub's, as before.

## Data

`assets/data/story/`, written by `tools/story/import_eds.py` from
Yugipedia: `starters.json` (the pools and each colour's picks) and
`opponents/<nn>_<id>.json` (one duelist each, in the select's order).
Cards not in `cards.db` are kept under `pending` and never dealt;
[STORY_CARDS_MISSING.md](STORY_CARDS_MISSING.md) lists them, and the ones
without a YGOScript. Re-run the tool once a missing card is imported.

The save keeps the colour picked, the record against each duelist and a
won duel's roulette until it is taken (`SaveData::story`).
