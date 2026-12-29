# Relics

Rogue Mode's relics are ygo-rogue-duelist's (CC0): 390 of them,
including 85 fusions and 56 cursed relics. Each has upstream's text and price, has been checked
against upstream's code, and has a test (`core/tests/it/sigils_*.rs`).
Where this game differs from upstream, the test has an
`// Upstream: ... Here: ...` comment. The cursed relics are in
[CURSED_RELICS.md](CURSED_RELICS.md).

Relic text follows Problem-Solving Card Text, and says "LP", never "Life Points".

## Relics and sigils

Rogue Mode has **relics**, Spirit Mode has **sigils**
([SPIRIT_MODE.md](../spirit/SPIRIT_MODE.md)). What a player reads must say the
right one. A relic was called a sigil until December 2026, and both are the same
thing to the engine, so the code they share still says `sigil` for either:
`SigilDef`, `RogueRun::sigils`, `sigils.dat`, a save's and a seed's `sigils`, the
art folder and the tests' names. A screen or message that both modes show takes
its word from `Mode::called`, `RogueRun::called` or, in a Duel,
`Battle::called` (`core/src/rogue/called.rs`).

## Where they live

- **Data:** `assets/data/rogue/relics/NN_<theme>.json`, one file per theme
  (`01_stats` ... `10_systems`, and `10_cursed`). Fused relics are in `00_core.json`, in
  upstream's FUSED order, which is the order fusions are tried.
- **Upstream's list:** `tools/relics/relics.json` has every relic's text,
  price, art and fusion pieces (`python tools/relics/import_relics.py`).
  The art is in `assets/img/sigils/` (`python tools/relics/fetch_art.py`).
- **Out-of-duel effects:** `RunEffect` (`core/src/rogue/sigil_run.rs`).
- **Duel effects:** `core/scripts/rogue/` (`relics/`, `fusions/`, `cursed/`,
  a file for each kind of effect), in YGOScript
  ([YGOSCRIPT.md](../cards/YGOSCRIPT.md), section 9b), compiled to
  `assets/data/cards/sigils.dat`. Their old JSON effects (`effects`,
  `start`) stay in the relic files as data and do nothing. `ygoc --check relics`
  lists what has no script yet. One whose duel half has none is never offered
  (`RogueData::gate`). To script one, follow
  [IMPLEMENTING_RELICS.md](../cards/IMPLEMENTING_RELICS.md).
- **In the Duel:** `apply_curses` puts the scripted ones in force in
  `DuelConfig::sigils`, less those Relic Seal seals, and each is in its
  holder's `Player::sigils` (`Location::Sigil`), which is no zone of cards.
- **Using one:** while a relic can be used, the Duel screen has a Relics
  button above Menu (RB on a controller, W on the keyboard). It lists those
  relics to pick from (`Battle::open_sigils`).

## Fusions

- **Recipes:** a fusion lists its `fusion` pieces. `fusion_needed` makes a
  partial recipe: Attribute Mutation takes any 3 of its 6 Surgeries.
  `fusion_required` names pieces that must be there: Unstable DNA needs DNA
  Rewrite, Kindred Bond and 1 Surgery. A piece gained after its fusion is
  owned is absorbed quietly.
- **Fusions of fusions:** Genetic Override fuses Attribute Mutation and
  Unstable DNA, in the same gain if both complete (`Fusion.then`). Owning a
  fusion counts as owning its pieces' pieces (`RogueData::have` / `absorbed`).
  A piece shared by several fusions stays on offer until all of them are
  owned (`obtainable`).
- **Shop weighting:** as upstream's FUSED_STOCK. A fusion that absorbed a
  shop-stock relic weighs that relic's cards ×4 among the shop's singles
  (at most 30, after the Deck's multipliers): the `fused_stock` run effect,
  read by `stock_multipliers` (`rogue/shop.rs`). The fusion gets no stock
  slot of its own. The exception is Oblivion Fusion Destruction, which keeps
  Fusion Chamber's slot as well as the weight, as upstream does.
- **Custom Tokens:** upstream has Tokens that the card database lacks (Moth
  Token, Dandelion Token, the Machine Clone Token). They live in `assets/data/rogue/tokens.json`,
  with their artwork in `assets/img/cards_cropped/`, never in cards.db. A
  relic's script names one like a card (`moth_token`), and every Duel with a relic or
  curse knows them all. Everywhere else the real Tokens are used: Sheep
  (Scapegoat Pasture, without Scapegoat's restrictions) and Lamb.

## Differences from upstream

Each is also an `// Upstream: ... Here: ...` comment on its test. Among them:

- Unstable DNA and Genetic Override declare when the Duel starts, not at the
  first Draw Phase. In play it is the same moment.
- Machine King's Coating and Machine Duplication use the card database's
  Clone Token (a DARK Fiend), where upstream has a custom DARK Machine Token.
  The copy makes it a Machine with the copied Level and Attribute, so only
  the printed Type differs.
- Effects upstream gives a monster as a summon procedure (Herald of Heaven,
  Dragon Lord's Decree, Silent Rite and others) are the relic's own effect
  here, most resolving at once with no chain.

Brought in line with upstream (December 2026): Almighty (halving gets
through), Spring Growth (ends face-down), Cold Blood (the Types count for
every effect), Waning Star (the Level stays low on the field), Jin Trio (one
negation per trio monster), My Pride and Soul (any destruction), Blue-Eyes
Radiance and Level Up Chain (continuous effects don't reach them), Chimera
Sphinx (ignores Summoning conditions), Parasite Infestation (the holder owns
Paracide), Court Audience (either order), Sun's Judgment (each payment
halved on its own) and Demonic Pact (only waived costs). Also Scorpion
Emblem, Ninja Scroll, Guardian Arsenal and Destiny Hourglass (their card
comes however they're acquired, by rarity, not as a starting relic), Tribute
Free (a God's 3 Tributes become 2) and Spell Sanctuary (Field Spells can be
Set, as they always can now).

## Not ported

- **Faulty Printer.** We don't port misprints, or any mechanic that makes
  custom or randomised cards. Don't port it, or anything like it.

## Base-game changes the relics brought

- **Prices:** each relic costs upstream's price, not a flat 50, so the
  early-price offer rule applies.
- **Shop rerolls:** a reroll gives general stock, as upstream does. The
  singles drop the guided card type, and the duelist's booster isn't
  restocked. The guided pack stays until it is bought. The guided relic stays
  only with Resupply (upstream: "Rerolls don't keep it").
- **Starter and Structure Decks** are sold in a new shop 2% of the time, plus
  1 point per 100 coins held on leaving the last shop, up to 20%
  (`RogueRun::coins_left_shop`). Structured Approach makes it at least 20%.
  A deck the coins can't pay for isn't offered, and Copycat is never offered
  one.
