# Cyberse Link

**Concept:** the UI is a duel-disk HUD. Black-teal space, cyan and magenta circuitry, hex grids, chamfered "plates" with corner brackets, and everything glitches in and out. Shadow Duels switch the HUD into a red **"boss protocol"** mode with tearing bands and a hazard marquee. A lost run reads "SIGNAL LOST".

**Palette:** ink `#02070d`, deep `#041320`, cyan `#19f0ff` / `#0aa6c2`, magenta `#ff2bd6`, lime `#b6ff3b` (bonuses, deck OK), gold `#ffd34d` (coins), red `#ff4567` (danger). Shadow mode: `#ff3b5c` + hazard amber `#ffb020`.

**Type:** Orbitron 700–900, uppercase and tracked, for labels, buttons and every big number (LP, coins, round). Share Tech Mono for readouts and body.

**Buttons:** chamfered plates (cut top-left and bottom-right corners), 1px cyan edge, dark teal body, and an icon in a small square socket. Hover adds a scan-line sweep. Gamepad focus fills the plate with a solid cyan gradient and dark text, adds a glow, breathing corner brackets and a ▶ cursor that nudges. Pressed flashes magenta; disabled is hatched. Primary uses a magenta→cyan edge.

**Motion:**
- Entrances: each element glitches in, clipping from the left, then a skew jitter, then it settles (staggered).
- Scorecard rows type in one by one.
- The grade stamps in.
- Damage numbers pop with chromatic aberration and a shake.
- "Your Turn" is a band that expands from a scan line, then the text glitches in.
- Page transition: the old screen glitch-burns out while 5 vertical "data-stream" strips drop in and sweep away.
- Idle: hex grid drift, travelling scan line, spinning rings behind the title cards.

## GPUI port feasibility
| Effect | Cost |
|---|---|
| Palette, Orbitron/Share Tech Mono fonts, big numerals | cheap (`add_fonts`, colours in `theme.rs`) |
| Chamfered plates / zones / hex nodes | canvas `PathBuilder` behind the content (one helper: `chamfer(bounds, cut)`); borders = stroke the same path |
| Corner brackets, ▶ cursor, pips, segmented LP bar | cheap: small divs / quads |
| Glow on focus | box-shadow on a rect approximates it; a true glow around the chamfered shape needs a pre-baked 9-slice image or a blurred path (costly) |
| Gradient fills (focus, primary, LP bar) | cheap: linear gradients |
| Hex grid / circuit background | pre-baked tiling image (cheap), scrolled with `with_animation` |
| Scan sweep on buttons | `with_animation` moving a gradient div; needs clipping to the chamfer (canvas) or accept a rect |
| Glitch entrances (clip + skew), chromatic text, gradient-clipped text | not possible on divs: approximate with opacity + offset + a duplicated text layer in magenta behind; text gradients need baked images |
| Data-stream wipe | cheap: 5 full-height rects animated with `with_animation` |
| Battle HUD (LP, damage pop, splash band) | wgpu HUD pass: textured quads + fontdue; colour/offset tricks are easy there |
| Shadow mode recolour | cheap if the palette is a theme struct swapped per round; tear bands = animated rects |

## Sigil fusion tags
Mockups: `round-info`, `round-fuse`, `shop-sigil`, `shop-sigil-fuse`, `character`, `sigil`, `path-sigil` / `shadow-duelist-sigil` (modal), and the *Fusion tags* row on Components (3).

- **Where:** the top right of every sigil info box: the hub's SIGIL INFO (in its header line), the shop's info panel, the duelist's starting relic, the starting-sigil text box and the sigil-info modal.
- **One tag per fusion** the sigil is a material of, in data order. Most sigils have one; Ember Orb has three (Four Elements, Wildfire, Inferno Crown). A sigil that is in no fusion shows no tags.
- **Icon:** the fusion's own sigil icon. It is **blacked out** (a silhouette with a thin cyan rim) until that fusion has been made once in any run, and **in colour** after that.
- **Badge:** a parallelogram on the icon's top-right corner, `owned/needed` materials. The sigil counts if the run owns it. In the hub it can never be full (owning them all fuses them).
- **Ready** (shop, shop boost): if buying the sigil would complete a fusion, that tag turns lime and pulses. The shop's info panel also shows a note under the text: `material + material = result`. A fusion never made shows **"Fuses into ???"** with the result as a silhouette.
- **Needs a game-wide save:** "made before" is per player, not per run. It needs a profile save outside the run slots, e.g. `fused: Vec<String>` (sigil ids). A fusion is added when it happens (`state.fusion`). It survives the run ending, losing and deleting the slot.
- **Asset note:** 54 of the 391 sigil icons have no transparency (Inferno Crown, Immortal Dark Magic, Dark Ruler's Court, Eye of the Typhoon...), so their silhouette is a black square. They need cut-out PNGs, or a per-icon mask, before silhouettes read.

## Shop (matches `ui/src/screens/rogue/shop.rs`)
- It sits under the run's status bar (`with_status`).
- **Header:** icon, title and kicker, then Reroll (price, Y) and Back. No coin chip; coins are on the status bar.
- **Stock** (core `SHOP_CARDS` 10, `GUIDED_CARDS` 5, `SHOP_PACKS` 3, `SHOP_SIGILS` 3): the guided category's 5 cards, then "Cards" with 5 more. Each row has room for 6. Packs: 3 (room for 4). Sigils: 3 (room for 4).
- **Info panel:**
  - Card: card, rarity bar, name, meta, text, "You own ×N", Buy.
  - Pack: hero, BOOSTER PACK bar, name, code · year, facts, rare-slot odds, chase cards, Buy.
  - Sigil: hex hero, lime SIGIL bar, name, text, "You own N sigils", Buy. No race or ATK/DEF lines.

## Card roulette (post-duel reward reels)
Lab: `roulette.html` (with `roulette.css`, `roulette.js`; shots via `roulette_shoot.py` into `shots/roulette/`). This is ygo-rogue-duelist's reward reel (`android/web/reward-slots.js`).

- **Chosen (2026-12-17): style C, Data carousel, in the grid layout.** Styles A (reel), B (slot machine) and D (shuffle & deal) stay in the lab for comparison only.
- **Layouts by count:** 1 and 2 cards side by side and centred. 5 and 6 go in a 3-wide grid (3 + 2 staggered, or 3 × 2), not one row.
- **Carousel:** the cards ride a ring at 30° per card with a radius of 2.1 card widths, tilted back by 8°. Cards further from the front dim and fade. Corner brackets mark the front slot, over a cyan grid floor. The ring eases out (cubic) over 3.2 s, plus 80 ms per slot further along, then snaps: it overshoots by 0.14 of a card and settles back.
- **Reel contents:** a card back first, then 14 of the beaten Deck's other cards (never the same card twice in a row, never the prize), the prize, and 2 more after it. The prize is decided in core before the spin; the reel only shows it.
- **Landing:** the brackets fade out. Common gets a cyan frame, Rare the blue edge trace, Super the violet holo and a ring, and Ultra gold rays plus a screen flash, shake, gold beams, sparks and an ULTRA RARE banner. Under the card are its name, a rarity tag and ⟳ 15 to reroll it.
- **Controls:** tap a slot or Spin All. Continue stays disabled until every slot has landed. With reduced motion on, the spin takes 180 ms and has no rays or shake.
- **In the game:** `ui/src/screens/rogue/spoils.rs`. It shows after the duel's own choices (a sigil's, then the cursed sigil after a Shadow Duel), and again if a save with spoils pending is loaded. The cards are already in the trunk; Continue (Start) accepts them.
- **Roulette Mode** (Settings → Display) picks how the reels are drawn:
  - **3D** (default): the ring on the scene renderer's clear layer, as the pack opening's cards are, each card cut to its window. Landings reuse the pack opening's effects (halo, rare trace, holo and gold foils, sparks), plus the Ultra's turning rays.
  - **2.5D**: the lab's C2. Plain GPUI images, narrowed by cos(angle) and shrunk by depth, with no renderer and no foils (a sweeping sheen instead). It's for machines where 3D is too heavy.
  - **SLOT**: the lab's style B. A vertical reel with pay lines and chasing bulbs, overshooting 0.32, the reels stopping 0.35 s apart under Spin All.
- In every mode, an Ultra flashes the screen, shakes the window and shows the ULTRA RARE banner.

## Battle effects (not chosen yet)
Lab: `battle-fx.html` (with `battle-fx.css`, `battle-fx.js`; storyboards via `battle_fx_shoot.py` into `shots/battle-fx/`). **Chosen: A, Card clash**, and in the game (`ui/src/scene/clash.rs`, timed by `Clash` in `ui/src/fx.rs`; `seeds/battle_clash.json` to try it). Differences: a face-down target turns over before the clash, an attack that is answered shows the arrow first, and there is no push in on the hit.

- **Styles:** A Card clash (the card slams its target), B Showdown (a cut-in with both artworks), C Elemental strike (a shot for each attribute), D Solid Vision (the artwork as a hologram), beside today's.
- **Results:** target, attacker or both destroyed, DEF broken, DEF holds, a face-down target, a direct attack, the final blow; attacked by you or the opponent.
- What the styles share, and what each needs in the game, is written under the lab's stage.

## Card effects (chosen)
Lab: `card-fx.html`, which opens on the chosen ideas (★); Show: All ideas has the rest. Sheets via `card_fx_shoot.py` (`--chosen` for only these) into `shots/card-fx/`. It and the battle lab draw with `fx-core.js`. **In the game: the activations, and the eight Summons and Sets** (`ui/src/scene/clash/summon.rs`, timed by `Summon` in `ui/src/fx.rs`; `seeds/summons.json` to try them). Differences: an opponent's monster is held up 280 ms longer so it can be read, monsters Special Summoned together overlap in one cue, stars over the Ritual Monster's Level fly off past the row, a Set drops like a Normal Summon (lighter, face down) before it is locked on. A Tribute Summon lands in the zone of the first Tribute picked. A Tribute that isn't for a Tribute or Ritual Summon still slides to the Graveyard.

**Activations in the game** (`ui/src/fx/cast.rs` times them, `ui/src/scene/clash/cast.rs` draws them; `seeds/activations.json` to try them): Spell, Trap, Monster effect, Chain, Negated, Targeting, Field Spell. An opponent's card is held 280 ms longer. An effect activated in the Graveyard (Sangan) opens it in violet, the card climbs out, does its Burst or Bolt over the pile and sinks back (`Event::Activate`'s `from` says where it is). A chain of one shows neither number nor chain. A negated card that leaves the field breaks under its stamp and its lights run to the Graveyard; a negated monster effect whose monster stays is only stamped. A targeted Set card stays face-down till it leaves. Every Spell played from the hand activates straight from it: up over its zone, then dropped into it (landing in the zone first was tried, and looked odd). A monster discarded for its own effect (Kuriboh, Thunder Dragon) rises from the hand, bursts, and flies to the Graveyard from there. Every card that rises from its zone is dropped back into it; nothing slides in from the hand. A Field Spell's wave runs when it resolves, not when it is activated (`FieldTurn`): the old field stays till the wave passes it, and if the new one is negated or gone the old one only fades. Sigils and curses keep the old showcase.

**Changes to a monster in the game** (`ui/src/fx/alter.rs` times them, `ui/src/scene/clash/alter.rs` draws them; `seeds/monster_changes.json` to try them): Equip, ATK/DEF, Change position, Take control. The numbers wait for their own moment: with the Equip Card that changes them, before a battle that counts them, before the turn banner when a boost runs out, else once the rest has played; plates read as before until then. A die's result is read first, then the numbers change. An Equip Card that goes snaps its cord back. A monster under another player's control keeps short, faint strings; going home, they let go. Monsters turning together turn at once. Turned face-down, or flipped by an attack: only the turn, no shield.

**Destroyed by effects in the game** (`ui/src/fx/ruin.rs` times them, `ui/src/scene/clash/ruin.rs` draws them; `seeds/destroyed.json` to try them): Shatter, Dark Hole's Swallow, Raigeki's One bolt, Mirror Force's White-out, Cross cut, Twister and Pop. Everything one effect destroys plays together, one card just after another. A Set card turns over first, so you see what it was. An equipped monster's badge splits in two as it breaks, then its Equip Cards dull and come apart (after a battle too). A Token pops whenever it leaves, Tributed or destroyed, except into the hole; it goes to no pile.

**Cards on their way in the game** (`ui/src/fx/travel.rs` times them, `ui/src/scene/clash/travel.rs` draws them; `seeds/travel.json` to try them): Sink, Flick and sink, Ankh, Spring, Erased, Shuffle and Arc. Cards that go one after another share one cue, and one opening of the Graveyard for each player. The Graveyard shows what it took as it closes. Sink is also for cards sent from the Deck (they turn over on the way), and the ankh stands over whichever Graveyard the monster comes from. A card from a Graveyard to the hand comes up out of it first; a searched card is drawn like any other. What was Set goes back to the hand face-down. The Deck shuffles whenever the engine says so (`Event::DeckShuffled`).

**Effects with no activation in the game**: what applies with no chain (Fire Princess, Skull Invitation, Goblin Fan, Des Volstgalph, what a card does later) is shown activating first all the same; the engine tells it with `Event::Applies`. Damage for each of many cards is shown once, added up. Not shown: a card's upkeep, a card destroying itself by its own condition, and what is simply true while a card is face-up (boosts, locks).

**LP in the game** (`ui/src/fx/life.rs` times them, `ui/src/scene/clash/life.rs` draws them over the HUD; `seeds/life.json` to try them): Fireballs for effect damage, Stream for gained LP, both from the card to the plate the LP are on, which burns or glows green as it counts. The more damage, the more fireballs (2 to 7). One effect on both players plays once for both. LP paid or lost otherwise stay a plain number: the engine says which is damage (`Event::LpChanged`'s `burn`).

| Effect | Chosen | Effect | Chosen |
|---|---|---|---|
| Normal Summon | Drop | Take control | Strings |
| Tribute Summon | Pedestal | Destroyed by an effect | Shatter |
| Special Summon | Gate | Dark Hole | Swallow |
| Flip Summon | Snap | Raigeki | One bolt |
| Set | Lock on | Mirror Force | White-out |
| Fusion Summon | Vortex | Spell / Trap destroyed | Cross cut (Twister for Mystical Space Typhoon and the sigil Typhoon only) |
| Ritual Summon | Level stars | Token leaves | Pop |
| Tokens | Pop | Sent to the Graveyard | Sink |
| Ace entrance | Cut-in and meteor | Discard | Flick and sink |
| Spell | Stand up | Revived | Ankh |
| Trap | Snap | To the hand | Spring |
| Monster effect | Bolt; Burst with no target | Banished | Erased |
| Chain | Chained cards | Back to the Deck | Shuffle |
| Negated | Stamp, then it breaks | Draw | Arc |
| Targeting | Reticle | Effect damage | Fireballs |
| Equip | Cord and badge | Gain LP | Stream |
| Field Spell | Wave | Change position | Shield and swing |
| ATK / DEF change | Big numbers | | |

- **Files:** the choices and the four scenes made from them are in `card-fx-picks.js`, the aces in `card-fx-aces.js`; the first idea of each effect is in `card-fx.js`, the other ideas in `card-fx-ideas.js`.
- **Ace entrance:** the cut-in first (about a second), then the monster's own kind of Summon, then a meteor out of that, landing in its zone by its attribute (fire, water, wind, earth, light, dark, and lightning for the gods).
  - Tribute: the Tributes stack in the zone (one for Levels 5 and 6, two above, three for a god), the meteor leaves the stack and comes back down on it. Lava Golem does it with the opponent's monsters, on their field.
  - Special: the gate opens where the monster comes from (hand, Deck or Graveyard). Fusion: out of the vortex, with its real materials. Ritual: out of the Ritual Monster's card once its stars are full. Flip: only the cut-in and the flip.
  - The same monster again in that Duel skips the cut-in.
  - The cut-in is on the **overlayer** (`scene::Frame::over`, `over_layer` in `ui/src/screens/duel/scene.rs`): a clear frame over the card info and the other panels, under prompts' windows and menus. Anything that takes the whole screen goes there; the field's own effects stay under the panels.
  - **In the game** (`ui/src/fx/ace.rs`: the list and the timing; `ui/src/scene/clash/ace.rs` draws it; `seeds/aces.json` to try it), whoever Summons it, 78 monsters. Man-Eater Bug, Morphing Jar, Penguin Soldier and Magician of Faith were dropped. How it's shown follows how it was really Summoned, not the list. A Normal Summon with no Tribute leaves from over its zone; from the hand, the gate opens on the field's near edge; Set or Special Summoned face-down, nothing is shown.
  - Who: `card-fx-aces.js`, by duelist and deck, from their loadouts and opponent decks. Not the usual monsters of a deck: an ace should stay rare.
- **ATK / DEF:** only what changed is shown, each number in its own colour; with both, ATK first. Swapped values trade places; many monsters at once get smaller numbers. Every change uses these, equips included.
- **Equips:** one badge a monster, however many it has. One Equip Card: its artwork. More: the count, in a ring with a piece for each, green for yours down the left, red for the opponent's down the right. Equip Cards carry no mark at rest. Pointing at the monster wires it to every Equip Card, with what each does and the total. One lost: its piece breaks off and the count drops. Monster gone: the badge breaks and all its Equip Cards go together.
- **Discard:** several cards share one opening of the Graveyard.
- **Rituals** take their Tributes from the hand or field, never the Deck. Fusion materials too: one from each here.
- **Colours:** green Spell, magenta Trap, amber monster effect, gold Tribute, purple Fusion and Special Summon, blue Ritual, violet Graveyard, white and black banished, lime gains, red losses, targets and negation.

## Sigil effects (all in the game but Beacon)
Lab: `sigil-fx.html`; the generic effects are in `sigil-fx.js`, the sigils with their own in `sigil-fx-special.js`. It runs on `card-fx.js` (`window.FX_LAB`) with the same field, cards and colours. ★ is a suggestion, not a choice, except where the page says Chosen. Sheets: `python card_fx_shoot.py --sigils` into `shots/sigil-fx/`.

- **A sigil never looks like a card:** a hexagonal medal with its icon, out from behind its owner's LP box and back. Cyan rim yours, magenta the opponent's, red and cracked a cursed sigil, red with a skull a curse.
- **Three sizes:** Dock (half a second, beside the LP box, for every turn), Rise (a second, over the owner's side), Brand (on the mat, once per Duel).
- **What it does ends in the effect chosen for cards:** Gate, Pop, Fireballs, Stream, Stamp, Shatter, Cross cut.
- **Generic:** activates, curse, several at once, Duel start, targets, used up; ATK / DEF, Special Summon, Tokens, Deck to hand, destroys, damage, gain LP; damage stopped, damage cut down, negates, a monster saved.
- **Their own:** Phoenix Feather (and Sacred Phoenix), Retribution Ward, Straw Doll, Doomsday Clock, Chaos Orb, Four Elements, Immortal Dark Magic, Reversed Remedy, The Third Gate, Narrow Gate, Fusion Gate, Inferno Crown, Eye of the Typhoon, Solemn Relic, Undying Legion.
- **Relic Seal** (the curse that negates half of your sigils, or all when amplified), at the start of the Duel: **Chained up, chosen 2026-12-23** (over Blackout and Wax seals). A sealed sigil is grey with a chain and padlock, its icon still in sight. `curse::sealed_now` says which are sealed; they never go in the Duel, so the UI has to ask the run.
- **In the game (2026-12-23):** the whole Activations group and Chained up. What plays: `ui/src/fx/sigil.rs` (`SigilShow`); how it is drawn: `ui/src/scene/clash/sigil.rs`; how a sigil last worked and whether it is used up: `Duel::sigil_use`. Dock is for what happens in a phase, Brand for once per Duel, Rise for the rest; a curse seeps in from the edges in a phase and cracks otherwise. Three or more of a player's in one phase line up, numbered when they are a chain. Used up: turns to stone after the chain. Duel Information greys a sealed or used-up sigil and says which. Seeds: `seeds/sigil_activations.json`, `seeds/relic_seal.json`. A sigil that is negated still has the old big card.
- **In play (2026-12-23, the user's):** nobody is asked to order sigils on a chain (rule `sigil-trigger-order`). A sigil asks its own question (`prompt:` in its script), and goes in the info panel as it asks: its name, its icon in a hexagon as the lab has it, its effect in the text box. The Extra Deck's menu has Sigil for those that Summon from it (`EXTRA_DECK_SIGILS`); Fusion Time is there only, not in the Sigils list (RB). Its Fusion Monster is marked in the pick grid, then Done, even alone; its materials wait for Done too.
- **What it does, in the game (2026-12-23, the user's picks):** ATK/DEF Imprint, Special Summon Becomes it, Tokens Split, Deck to hand Scan, destroys a card Strike, damage Medal fires, gain LP Medal pours. What plays: `ui/src/fx/work.rs`, with `fx/life.rs` and `fx/ruin.rs`; how it is drawn: `ui/src/scene/clash/sigil/work.rs`. The effect is the activation too when it follows directly; with a chain or a choice in between, the medal comes out for both. Imprint shows each sigil's own part (`Duel::sigil_stats`); a card's own change keeps Big numbers. Typhoon keeps the Twister. A pick window waits for the effects before it. Seed: `seeds/sigil_works.json`.
- **Ready to use** (`sigil-fx-ready.js`): the Extra Deck saying a sigil can be used from it. **Beacon, chosen 2026-12-23, not in the game yet** (over Swirl wakes, medal, top card lifts, branded, hexagon on the mat, fed from the LP box, and yellow dashes to compare). It stays all Main Phase, so it wakes once and then repeats every 2.4 s with no seam.
- **Blocks, in the game (2026-12-23):** damage stopped Shield, damage cut down Shaved off, negates Clamped, a card is saved Shell. The engine says so with `Event::DamageCut` and `Event::Saved` (only when a sigil or curse did it, not a card), and `Event::Negated` names the sigil. What plays: `ui/src/fx/block.rs`, in the battle (`Clash`), the damage (`Life`) or the stamp (`Stamp`) it belongs to, or alone (`Guard`: cards saved from an effect); how it is drawn: `ui/src/scene/clash/sigil/block.rs`. A direct attack goes for the shield at the LP box; in other battles the damage number does. Several medals stand side by side, three at most. A curse's are red, at the LP it spares. Seed: `seeds/sigil_blocks.json`.
- **One sigil each, in the game (2026-12-23):** the 15 sigils above, one design each. A sigil's own way is `Own`, in `ui/src/fx/own.rs` with what plays; how it is drawn: `ui/src/scene/clash/sigil/own.rs`. Most are part of the effect they belong to (the LP change, the battle, the Summon), not one more after it. The engine says what the events did not: `Event::ClockStruck`, `TurnedAround` and `Counted`. Two stay on the field all Duel: Narrow Gate's shutters (a closed zone shakes when selected) and The Third Gate's count by the GY. Straw Doll shows whatever else cut the damage before it. Seeds: `seeds/sigil_own.json`, `sigil_own_2.json`, `sigil_own_3.json`.

## Duelist unlocked
Mockups: `unlock`, `unlock-feat`, `unlock-two` (unlock.js / unlock.css).

- **When:** after the run-end scorecard (a chain unlock, `unlock_by.won_as`) or after a duel's Victory scorecard (a feat, `unlock_by.feat`). One screen per duelist; two at once show `Unlock 1 / 2` and Continue goes to the next.
- **Colour:** lime is the good-news colour here (bloom, rays, sparks, the tick, the name), over the usual cyan.
- **Reveal (~2 s):** the frame glitches in holding a black silhouette and a lock; the lock shakes, then bursts (shackle up, body down, shards, white-lime flash, shockwave rings); a scan line sweeps down leaving the portrait in colour; the name stamps in; the right column types in. Idle: rays turn, sparks rise.
- **Right column:** the title with the roster count to its right (the new one a lime segment); what unlocked them (ticked, the reason only); their Loadout I kit: packs and staple cards, then the starting relic in the relic box Choose a duelist uses.
- **GPUI:** the silhouette is the portrait drawn black (a tint); the reveal a clip that grows; rings, shards and sparks are quads with `with_animation`. The gradient name text needs a baked image or a flat lime.
