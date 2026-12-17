# Cursed sigils

Cursed sigils have a boon and a curse, and last the whole run. They are a
port of [ygo-rogue-duelist](https://github.com/Thronior/ygo-rogue-duelist)'s
shadow relics (CC0, at f8db079; `cursed_*` keys in `approved_relics.py`,
`relics_dec9b.py`, `cursed_relics.py` and `data/cursed-relics.json`). The
game follows upstream's **base level**. Their "relics" are our sigils.

- Data: `assets/data/rogue/sigils/10_cursed.json`, the entries with `cursed: true`.
  Each has `boon` and `curse` texts. An entry with `implemented: false` is
  never offered.
- Imported once from upstream, in upstream's order (the script is in git
  history: `tools/sigils/import_cursed.py`). The boon and curse came from upstream's
  `CURSED_PARTS` where it has one. Otherwise the text is split at ", but " or
  after its first sentence, as upstream's `cursedParts` does.
- Code: the offer is in `core/src/rogue/run.rs` (`offer_cursed`,
  `reroll_cursed`, `choose_cursed`, `cursed_choices`) and
  `core/src/save.rs` (`record_rogue_result`, `choose_cursed`,
  `reroll_cursed`). Its weights are in `core/src/rogue/affinity/offer.rs`.
- Screen: `ui/src/screens/rogue/choose.rs` (`choose_cursed_screen`). The hub
  rows and SIGIL INFO are in `ui/src/screens/rogue/sigils.rs`.
- Tests: `core/tests/it/cursed_sigils.rs`.

## The offer (as upstream)

- **When:** after a won Shadow Duel, if the run goes on. Our Shadow Duels are
  rounds 3, 5 and 9, so the offers come after rounds 3 and 5.
  The boss's normal rewards stay. The shop waits until a sigil is taken, and
  is then rolled with it, so a sigil that changes the shop counts at once.
  The Duel and the shop can't be used before the pick.
- **Choices:** 3 different cursed sigils, implemented and not owned. With
  fewer than 6 to choose from (`CURSED_MIN_POOL`), there is no offer.
- **The pick** is free, and one must be taken: there is no skip.
- **Champion Trophy** (a shop sigil, 60): one more pick from the same offer,
  from the 2 left (less any the first pick made ineligible). It is optional:
  Skip leaves it. The shop waits until it is made or skipped. Counted at the
  first pick, so a fusion that eats the trophy still gives it
  (`RunEffect::CursedPick`; `CursedOffer::picked`, `extra_picks`).
- **Reroll:** once (`CURSED_REROLLS`, Y), twice with Dice Jar
  (`RunEffect::CursedReroll`). It draws 3 others, none of those on offer,
  also on Champion Trophy's second pick.
- **Weights:** `Affinity::sample`, as the starting sigils.
  - Reversed Remedy and Berserker's Pact weigh half (`weights.json`
    `rarity`).
  - The deck-theme rules from `tools/rogue/import_weights.py` apply, as do
    the ×2 for a piece of a started fusion and the ×0.4 for a dead sigil.
  - A cursed sigil that is the last missing piece of a fusion weighs ×10
    more (`LAST_PIECE_BOOST`).
- **Never together:** Blind Fortune and Premature Triumph; Zombie's Bargain
  and Reversed Remedy.
- **Collector's Burden:** offered only from the 2nd boss on. It needs a card
  pool (Deck, Extra Deck and trunk) of at least the Deck minimum + 10
  copies, and is never offered with Singleton Pact.
- **Singleton Pact:** offered only with 20 or more different cards, and
  never with Collector's Burden or Broken Limiter.
- **Never** in the shop or among the starting sigils. They can't be sold,
  and there is no limit to how many a run holds. They are fusion pieces like
  any sigil.

## Glass Shard

Glass Shard is cursed here, as upstream: it is out of the shop, and its coins
are tripled (they were doubled). Saves that own it keep it.

## Warding curses

Protection Charm lifts 1 random curse of the run for each Shadow Duel, and
Royal Guard (a fusion of Loyalty, Solemn Relic and Protection Charm) lifts
2 (`RunEffect::WardCurses`; `RogueRun::warded_curses`, `duel_curses`).
Their counts add up. Nothing is lifted while Relic Seal is among the curses.
The fused sigils made from cursed pieces are all in (see
[SIGILS.md](SIGILS.md)).

## Not here yet

- Relic Mirror's copies for the boss (Magic Mirror is in; challenge level 5
  gives the opponent a stat boost only, no sigil cards).
- Copycat and Dueling Engine's offer rules (waits on those duelists).
- **Trapbound Idol:** the card pool has no Trap Monsters, so its boon never
  happens in play (its test puts a Trap card in a Monster Zone).
- **Spell Sanctuary and Field Spells:** the engine never Sets a Field Spell,
  so with Spell Sanctuary a Field Spell can't be activated at all (as with
  Anti-Spell Fragrance).

## The cursed sigils

In the data's order: Glass Shard, then the rest in upstream's order.

| Sigil | Boon | Curse | Implemented |
|---|---|---|---|
| Glass Shard | Coin rewards are tripled. | You start every duel with 2000 LP. | yes |
| Blood Crown | Monsters you control gain 500 ATK. | Once per turn, at the start of your End Phase, take 300 damage. | yes |
| Hollow Chalice | Once per turn, at the start of your Standby Phase, gain 600 LP. | Increase all damage you receive by 50% (rounded down). | yes |
| Loaded Purse | Earn 60 additional coins after each victory. | Your opponent starts each Duel with 4000 additional LP. | yes |
| Brittle Armor | Monsters you control gain 900 DEF. | Monsters you control lose 300 ATK. | yes |
| Cracked Sword | Monsters you control gain 300 ATK. | Monsters you control lose 1000 DEF. | yes |
| Starving Library | Draw 1 additional card for your normal draw during your Draw Phase. | Your hand size limit is 3. | yes |
| Ashen Nursery | Level 3 or lower monsters you control gain 700 ATK. | Level 5 or higher monsters you control lose 700 ATK. | yes |
| Giant's Oath | Level 5 or higher monsters you control gain 800 ATK. | Level 4 or lower monsters you control lose 300 ATK. | yes |
| Commoner's Chain | Normal Monsters you control gain 300 ATK/DEF. | Effect Monsters you control lose 200 ATK/DEF. | yes |
| Zombie's Bargain | Monsters you control gain 800 ATK. | You cannot gain LP. | yes |
| Warrior's Vow | Monsters you control gain 200 ATK. | You cannot manually change your monsters from Attack Position to Defense Position. | yes |
| Ritual Scar | Monsters you control gain 100 ATK for each time you Ritual Summon a monster after getting this sigil, across all Duels. | Monsters you control lose 300 ATK. | yes |
| Fusion Fever | Fusion Monsters you control gain 1000 ATK and inflict piercing battle damage. | You cannot Tribute Summon or Tribute Set monsters. | yes |
| Empty-Hand Pact | While your hand is empty, monsters you control gain 1000 ATK. | Your hand size limit is reduced by 2 (min. 0). | yes |
| Solitary Tyrant | While you control exactly 1 monster, it gains 600 ATK. | While you control 2 or more monsters, they lose 400 ATK. | yes |
| Crowded Crypt | Monsters you control gain 75 ATK for each monster in your GY (max. 750). | Your hand size limit is reduced by 4 (min. 0). | yes |
| Glass Treasury | Earn 25% more victory coins (rounded down). | You cannot recover LP between Duels. | yes |
| Wounded Merchant | Shop prices are reduced by 50%. | You start each Duel with 1000 fewer LP (min. 1). | yes |
| Rusted Compass | Each shop offers 2 additional regular sigils. | All shop prices are increased by 15%. | yes |
| Cursed Refund | After buying a booster pack, receive a refund of 20 coins (up to its price minus 1). | Single-card prices are increased by 50%. | yes |
| Collector's Burden | After each victory, add 2 additional random cards from the defeated opponent's Deck to your card pool. | Your Main Deck minimum is 10 cards higher. | yes |
| Golden Grave | After each victory, earn 6 additional coins for each monster in your GY. | Monsters you control lose 400 DEF. | yes |
| Scorched Clock | Once per turn, at the start of your Standby Phase, inflict 400 damage to your opponent. | Once per turn, at the start of your End Phase, take 300 damage. | yes |
| Duelist's Wager | Battle damage you inflict is increased by 50%. | Battle damage you take is increased by 50%. | yes |
| Reckless Spear | Monsters you control can attack directly. | Monsters you control lose 700 ATK. | yes |
| Nocturnal Guard | During your opponent's turn, monsters you control gain 600 DEF. | During your turn, monsters you control lose 300 ATK. | yes |
| Narrow Gate | Your opponent has only 3 Main Monster Zones and 3 Spell & Trap Zones. | You also have only 3 of each. Field Zones are unaffected. | yes |
| Trapbound Idol | Your Trap Monsters cannot be destroyed by battle. | You pay 300 LP to activate each Spell Card. | yes |
| Iron Silence | Monsters you control gain 600 ATK/DEF. | Their effects are negated. Negate all your monsters' activated effects everywhere. | yes |
| Blind Fortune | Earn 20 additional coins after each victory. | You always go second. | yes |
| Premature Triumph | You always go first. | Your opening hand contains 1 fewer card (min. 0). | yes |
| Black Market Seal | Single-card prices are reduced by 40%. | Booster-pack prices are increased by 40%. | yes |
| Jester's Coin | At the start of your Standby Phase, toss a coin. Heads: monsters you control gain 300 ATK/DEF until your next Standby Phase. | Tails: they lose 300 ATK/DEF until then. | yes |
| Defense Proficiency | Halve all damage you take (rounded down). | Halve all battle damage your opponent takes (rounded down). | yes |
| Singleton Pact | Your Main Deck minimum is always 20 cards. | Your Deck can contain only 1 copy of each card. | yes |
| Blood Toll | You pay with LP instead of coins: 10 LP for every coin a purchase or reroll costs, after discounts and refunds. | You cannot pay if it would leave you below 1 LP. | yes |
| Berserker's Pact | Monsters you control can make 1 more attack during each Battle Phase than they otherwise could. | You cannot Set monsters or Special Summon them in Defense Position. Monsters you control must attack, if able. You must conduct your Battle Phase, if able. | yes |
| Shield Bash | Defense Position monsters you control can attack, using their DEF for damage calculation. | Attack Position monsters you control cannot attack. | yes |
| Reversed Remedy | Each time either player would take effect damage or pay LP, they gain that much LP instead. | Each time either player would gain LP during a Duel, they take that much damage instead. | yes |
| Conscription Drum | You can Normal Summon or Set 1 additional monster each turn. | Monsters you control cannot attack the turn they are Normal Summoned. | yes |
| Ominous Clock | At the start of your opponent's Standby Phase, inflict 600 damage to them. | Every 10 turns, across all your duels, this drops by 100. Below 0, it heals them instead. | yes |
| Anime Rule #2 | Each time you destroy an opponent's monster by card effect, inflict damage to your opponent equal to half its ATK. | Monsters you control cannot attack directly. | yes |
| Anime Rule #3 | You can Normal Summon or Set Level 5 or higher monsters without Tributing. | Monsters you control lose 1000 ATK and DEF unless you control a face-up Field Spell. | yes |
| Cursed Restock | You get 2 free rerolls per shop. | You can only buy 1 item from each shop stock: the first stock, and each new stock after a reroll. | yes |
| Vampiric Contact | Each time you destroy a monster by battle, gain 500 LP. | Each time a monster you control is destroyed by battle, you lose LP equal to its ATK. | yes |
| Poison of the Old Man | Once per turn, during your End Phase: Toss a coin. Heads: Gain 500 LP. | Tails: Lose 500 LP. | yes |
| Mulligan's Offer | Once per Duel, at the start of your first Standby Phase: you can return any number of cards from your hand to the Deck, shuffle it, then draw that many cards. | You cannot add cards from your Deck to your hand except by drawing them. | yes |
| Graceful & Skull Dice | The first time you roll a die each turn: gain LP equal to the result x100. | Your face-up monsters lose ATK equal to the result x100 until the end of this turn. | yes |
| Spell Sanctuary | You can activate Spell Cards during your opponent's turn. | You cannot activate Spell Cards unless they are Set first. You cannot activate a Set Spell Card the turn it was Set. | yes |
| Scorching Strikes | Battle damage your opponent would take is inflicted as effect damage instead. | Halve that damage (rounded down). Effects that change damage into LP gain do not apply to that damage. | yes |
| Sands of Time | At the start of your opponent's End Phase, they send the top 2 cards of their Deck to the GY. | At the start of your End Phase, send the top 2 cards of your Deck to the GY. | yes |
| Barbarian's Rage | Attack Position monsters your opponent controls must attack, if able. | Attack Position monsters you control must also attack, if able. | yes |
| Heartstrings | Each time you gain LP, monsters you control gain ATK/DEF equal to half the LP you gained. | Each time you lose LP, monsters you control lose ATK/DEF equal to half the LP you lost. At the start of your End Phase, take 500 damage. | yes |
| Set It Up | When you gain this sigil, choose 1 card in your Deck. At the start of each Duel, add that card from your Deck to your hand (if it is not in your Deck, nothing happens). | Your starting hand is 3 cards smaller. | yes |
| Speed Duelist | If you win a Duel by turn 8, double that Duel's victory coins. | If you win a Duel after turn 12, halve that Duel's victory coins. | yes |

## Testing

`cargo test -p duel_core --test it cursed` (never `cargo fmt`). The engine
tests walk duels with `settle`, which stops once `NextPhase` is legal: with
Berserker's Pact it isn't while an attack is possible, so its test uses
`settle_attack`.
