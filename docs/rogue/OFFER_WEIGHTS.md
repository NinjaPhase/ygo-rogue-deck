# Rogue offer weighting

The shop, the guidance options and every sigil offer lean towards the run's
**Deck** and **duelist**. The system is a port of ygo-rogue-duelist's
(`relic_affinity.py`, `archetype_relics.py`, `shop_rewards.py`). The code is in
`core/src/rogue/affinity/`. Each constant there names its upstream original.

A run is weighed through `Affinity`, built by `SaveData::affinity(db, data)` from:
- the Deck (Main and Extra), which drives the weighting,
- the card pool (Deck and trunk), which only gates offers,
- the run's sigils, duelist and loadout, LP and round,
- the coins held.

`Affinity::none(data)` weighs nothing, so every offer is equally likely. Tests use it.

## The data

| File | What | Written by |
|---|---|---|
| `assets/data/rogue/weights.json` | Per sigil: its Deck `rules`, archetype card list (`themes`), `rarity`, cards it `needs`. LP-recovery and `economy` lists, theme `dampen`ing, each card's archetypes (`card_sets`), the `shop` and `family` sigils. | `tools/rogue/import_weights.py` |
| `assets/data/rogue/characters/*.json` `loadouts[].favored` | The loadout's hidden favourite sigils. | the same |
| `assets/data/rogue/packs.json` | How a run opens and prices packs: `opening` (`premium_starters`, upstream's, or `slots`, Story Mode's), `price` (35), `size`, `starters`, `starter_support`. Story Mode ignores it. | by hand |
| `assets/data/rogue/categories.json` | Upstream's 82 shop categories: each one's label, offer `weight`, cards, shelf `focus` weights, `deck_share`, `guarantee` and sigils in tiers (`strong`, `medium`, `light`); `retired` ids for old saves. | `tools/rogue/import_categories.py` |

Run `python tools/rogue/import_weights.py` and
`python tools/rogue/import_categories.py` again after adding sigils, cards or
playable duelists. Our sigils match upstream relics by name, through
`tools/sigils/relics.json`. A sigil the file doesn't mention gets no Deck rule.
Without any `weights.json`, sigils get rules from their own boost fields
(races, attributes, Levels, Normal).

## Card features

`card_tags` gives each card its features:
- **Monster features:** Type (`race:dragon`), Attribute (`attr:dark`), Level band
  (`level:low`, `level:4`, `level:high`, `level:7+`), `normal`, `spirit`, `union`, `flip`.
- **Card kind:** `fusion`, `ritual`, `equip`, `field`, `continuous`, `toon`.
- **Specific cards:** `gadget`, `guardian`, `gate_trio`, `chaos`, `destiny`.
- **Stat thresholds:** `wall` (DEF 1500+ above its ATK) and `high_def`.
- **Text features:** `graveyard`, `trap_monster`, `burn`, `heal`, `lp_cost`, `banish`,
  `spell_counter`, `token`, `coin`, `dice`.

A sigil's rule is a set of tags with a share:
- **broad:** Attributes and Types. Full gain at 24.5% of the Deck.
- **common:** Levels, walls, Normal. Full gain at 17.5% of the Deck.
- **narrow:** a card count. Half the gain at 2 cards and the full gain at 5 in a
  20-card Deck, scaled to the Deck minimum.

## Sigil offers

Each option has a **base** and a **boost**. Its weight is base × boost.

Boost:
- **Dead:** ×0.4 if the sigil has a rule but no Deck card matches it.
- **Favourite:** a loadout favourite is at least ×2, even with a dead Deck.
- **Picked guidance:** the category chosen before the duel lifts its sigils in
  the shop right after: strong ×5, medium ×3, light ×2. A reroll drops this lift.
- **Cap:** the boost never goes past ×10.

Base:
- **Rarity:** the sigil's `rarity`.
- **Named cards:** ×0.3 while the card pool lacks the cards the sigil `needs`.
  For example, Black Chaos Rite needs both Dark Magician and Dark Magician of Chaos.
- **LP recovery:** ×(1 + 2 × the share of the healing limit missing). That is ×1 at
  full LP and ×3 at 0. Between-duel healers skip this while Glass Shard fixes the
  starting LP.
- **Coin sigils:** ×3 in the first 3 shops.
- **Fusion piece:** ×2 for a missing piece of a sigil fusion the run has started,
  when the Deck doesn't already weigh that piece.
- **Unbought:** ×0.5 for the next 2 restocks after a shop offered it and nobody
  bought it (`RogueRun::sigil_skips`). A reroll counts as a restock.
- **Early price:** ×0.5 in the first 3 shops if the sigil costs more than the coins
  held + 50. Each sigil has upstream's price (`price` in `sigils/*.json`).
- **Last missing piece:** ×10 for a cursed sigil that is the only piece a
  fusion still lacks. Cursed sigils come only from boss offers.
- **Family sigils** (`family`: Toon World, Harpie's Feather, Scorpion Emblem
  and the other archetype sigils): 0.25 + 1 per matching Deck card, up to 10.
  They are never dead and skip the fusion-piece lift.
- **Broken Limiter:** ×(copies − 2) once the run owns 4 or more copies of one
  card (Deck and trunk together), up to ×10.

**Shop sigils** (`shop`: Treasure Map, Golden Receipt, Collector's Stamp,
Dice Jar, the two Pickers and the others that work on the shop) weigh a flat
×2 in every offer, with no boost. Only the coin sigils' ×3 in the first 3
shops applies on top; rarity, skips, prices and the Deck don't change them.

**Archetype sigils** (Dark Magician, Harpie, Gravekeeper's, Amazoness, Ojama) are
offered only once the card pool holds a card of their archetype.

### Themes

Sigils that suit the same kind of Deck form a theme. Narrow rules sharing a tag
merge into one theme, and so do archetype lists sharing half their cards. On every
stock, each theme the Deck fits rolls a chance to have one of its sigils offered:
- Up to 25% for a Deck the theme fills, and up to 48% past that.
- A theme sharing a strong sigil with the picked guidance rises to 88%; a medium
  sigil lifts it to 70%.
- The chance the stock would give the theme anyway is taken off first, so the total
  stays on target.

Themes roll in order: archetypes first, then narrow themes, then broad ones.
Themes almost every Deck fits (Level 4, Normal, LIGHT-or-DARK) are dampened.

### The shop's sigil slots

After the themed picks:
- The first 2 slots use the full weight.
- The rest are random: only the base counts, and a sigil the Deck boosts counts ×0.8.
- The guided sigil, when there is one, takes a weighted slot.

## Shop cards

The random rows pick a set and a rarity as before. The card within them is then
weighted by the Deck's features:
- Each feature lifts a card up to its ceiling. The ceiling comes from how common the
  feature is: ×2 at 30% of the game's cards, +1 for each halving, up to ×8.
  Archetypes have a ceiling of ×7.5.
- A card with features, none of them in the Deck, gets ×0.4.
- A card with no features takes the average of the boosted cards (each counted at
  most ×2).
- A card that names a Deck card, or is named by one, gets a further ×2.
- The multiplier is capped at ×10.

Every single, the category shelf included, also weighs:
- **Printed rarity** (`shop.json`'s `card_weights`): Ultra Rares ×0.65,
  Exodia's pieces ×1.5.
- **Polymerization:** ×3 when the Deck holds at least 2 Fusion Monsters and
  5 fusion cards in all (Fusion Monsters, and cards whose name or text says
  Fusion or Polymerization, not Polymerization itself).

The last single is always Spell and Trap removal (`shop.json`'s `removal`).
No single is a card the run already owns at its copy limit, unless that would
leave none (Broken Limiter lifts the limit).

## The category shelf

The first 5 cards are the guided category's shelf (upstream's featured stock):
- They are drawn from the category's cards without repeats. Each card weighs
  its `focus`: an archetype's own cards ×6 (Harpie ×12, Exodia ×14, Jars ×9,
  Dark Scorpion ×8, Ojama ×12), a Type's or Attribute's support ×1.5, the
  Stinkers' Normal Monsters ×0.5 (except on the Normal Monsters shelf).
- Broad categories also follow the Deck on some slots (`deck_share`): all 5
  for Types, Attributes, Levels, Normal, Effect, Flip, Fusion, Equip,
  Continuous, Banish, Discard, Graveyard, Destruction and Monster Removal; 3 of
  5 for Spells and Traps; none for the rest.
- A category with fewer than 5 cards shows them all, then fills the shelf from
  the rest of the stock.
- Exodia's shelf always shows a Forbidden One piece, even in general stock.
  A Spirit or Union shelf always shows a monster of its kind.

Old saves name our earlier guidance card types (`warrior`, `yugi`...) or
upstream's retired keys (`sword`, `goblin`...); `retired` maps them to a
category.

## Packs

- The first slot holds the guided pack.
- The last slot holds the **duelist's own booster** (a `kind: "character"` pack
  from their loadout). It is sold in their shops only.
- The other slots are random, without repeats.

A run opens its packs as upstream's `open_pack` does (`packs.json`
`premium_starters`; `core/src/rogue/packs.rs`). Each pack has 9 cards:
- **The premium card** comes last. It is drawn from the set's rare list, by
  card weight.
- **Up to 3 starters**, with the premium card counted among them. A starter
  is a Level 1 to 4 Main Deck monster that can be Normal Summoned, and isn't
  a Ritual Monster. A character pack draws its starters from its commons.
- **Commons** fill the rest of the pack.
- **No repeats:** no card appears twice in a pack, judged by name.

Story Mode opens every pack by rarity slots.

## Guidance options

- **Categories:** each weighs its `weight` (DIVINE 0.12, the rest 1). The
  first 3 options' categories also follow the Deck, up to their ceiling
  (Types and Attributes from their share of the monsters, archetypes ×7.5,
  the rest from their share of all cards), with ×0.4 for one the Deck lacks;
  the two removal categories weigh a flat ×2 there. The rest are random.
- **Sigils:** those 3 options also get a sigil sampled like a shop slot, with
  their category's tiers. The others get a sigil weighed by its base alone.
- **Order:** the Deck-weighted options are shuffled among the paths.
- **Packs:** each option's pack is weighed by the Deck's cards in it:
  (hits / Deck)² × (100 / (100 + pack size))^0.75, without repeats.

## Not ported

- **Card marks, mods and Name Changer**: none of these exist here.
- **Tag Duels**: planned (see the [roadmap](../ROADMAP.md)); their offer rules
  (each Deck adding half its weight) come with them.
