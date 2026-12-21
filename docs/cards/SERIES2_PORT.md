# Series 2 port

The four OCG Series 2 sets are scripted together, in waves. Each wave
took the cards the language could say with a few general additions. All
160 effect cards are scripted now (13 waves).

| Set | Code | Released | Script |
|---|---|---|---|
| Magic Ruler | MR | 2000-04-20 | `core/scripts/series2/magic_ruler/magic_ruler.ygo` |
| Pharaoh's Servant | PS | 2000-07-13 | `core/scripts/series2/pharaohs_servant/pharaohs_servant.ygo` |
| Curse of Anubis | CA | 2000-09-28 | `core/scripts/series2/curse_of_anubis/curse_of_anubis.ygo` |
| Thousand Eyes Bible | TB | 2000-12-14 | `core/scripts/series2/thousand_eyes_bible/thousand_eyes_bible.ygo` |

`cargo run -p duel_core --example ygoc -- core/scripts -o assets/data/cards --check MR`
(or `PS`, `CA`, `TB`) prints where each set stands. The sets keep their
printed numbers (`MR-01`), which `tools/cards/import_ocg.py` reads from
Yugipedia's lists.

Tests: `core/tests/it/ygoscript_series2.rs`. Seeds: `seeds/series2_spells.json`
(Equips and Spells), `seeds/series2_monsters.json` (monsters and Traps),
`seeds/series2_wave2.json` (wave 2's cards), `seeds/series2_wave3.json`
(wave 3's), `seeds/series2_wave4.json` (wave 4's), `seeds/series2_wave5.json` (wave
5's), `seeds/series2_wave6.json` (wave 6's), `seeds/series2_wave7.json` (wave
7's), `seeds/series2_wave8.json` (wave 8's), `seeds/series2_wave9.json` (wave
9's), `seeds/series2_wave10.json` (the Toons), `seeds/series2_wave11.json`
(wave 11's), `seeds/series2_wave12.json` (wave 12's),
`seeds/series2_wave13.json` (Magical Hats and Prohibition),
`seeds/series2_fixes.json` (correct targets, Prohibition's materials) and `seeds/series2_duel.json`
(a duel on the cards that are in).

## Scripted (wave 1)

- **Magic Ruler (17 of 35):** Axe of Despair, Black Pendant, Horn of Light,
  Malevolent Nuzzler, Maha Vailo, Upstart Goblin, Toll, Final Destiny,
  Chorus of Sanctuary, Confiscation, Darkness Approaches, Rush Recklessly,
  The Reliable Guardian, The Forceful Sentry, Mystical Space Typhoon,
  Giant Trunade, Snake Fang.
- **Pharaoh's Servant (29 of 45):** Horn of the Unicorn, Eternal Rest,
  Commencement Dance and Performance of Sword, Hamburger Recipe and Hungry
  Burger, Turtle Oath and Crab Turtle, House of Adhesive Tape, Eatgaboon,
  Giant Rat, UFO Turtle, Shining Angel, Mother Grizzly, Flying Kamakiri
  #1, Mystic Tomato, Senju of the Thousand Hands, Sonic Bird, Flash
  Assailant, Giant Germ, Nimble Momonga, Boar Soldier, Gaia Power,
  Umiiruka, Molten Destruction, Rising Air Current, Luminous Spark, Mystic
  Plasma Zone, Messenger of Peace.
- **Curse of Anubis (4 of 42):** Gift of The Mystical Elf, Enchanted
  Javelin, Backup Soldier, Buster Blader.
- **Thousand Eyes Bible (10 of 38):** Minor Goblin Official, Bubonic
  Vermin, Fairy Meteor Crush, Rain of Mercy, Gravity Bind, Bite Shoes,
  4-Starred Ladybug of Doom, Mad Sword Beast, The Fiend Megacyber, Insect
  Barrier.

## Scripted (wave 2)

Cards tied to one monster (`link`, `equip(..., control = true,
destroy_when = ...)`), skipped phases, every copy of a name destroyed or
banished, and effects a face-up Spell/Trap uses (`from: field;`).

- **Magic Ruler (+3, 20 of 35):** Snatch Steal, Spellbinding Circle,
  Gravekeeper's Servant.
- **Pharaoh's Servant (+3, 32 of 45):** Magical Labyrinth and Wall Shadow,
  Karate Man.
- **Curse of Anubis (+9, 13 of 42):** Call of the Haunted, Premature
  Burial, Time Seal, Solomon's Lawbook, Chain Destruction, Nobleman of
  Crossout, Nobleman of Extermination, Dust Tornado, Ceasefire.
- **Thousand Eyes Bible (+7, 17 of 38):** Bombardment Beetle, Hayabusa
  Knight, Invitation to a Dark Sleep, Limiter Removal, Burning Land,
  Monster Recovery, Type Zero Magic Crusher.

## Scripted (wave 3)

Traps that answer what just happened (damage taken, a card sent to the
GY, a card destroyed by the opponent's effect, a monster Set), and cards
that answer a discard, a draw, an equip, control taken, or a summon this
turn.

- **Magic Ruler (+4, 24 of 35):** Electric Snake, Minar, Ameba, Griggle.
- **Pharaoh's Servant (+1, 33 of 45):** Dark Zebra.
- **Curse of Anubis (+3, 16 of 42):** Gust, Driving Snow, Numinous Healer.
- **Thousand Eyes Bible (+6, 23 of 38):** Michizure, Attack and Receive,
  Solemn Wishes, Infinite Dismissal, Shadow of Eyes, Gearfried the Iron
  Knight.

## Scripted (wave 4)

Lasting rules on the duel: cards whose effects are negated (`negate(trap)`
while face-up, or `negate(cards, until = end_of_turn)` for the turn), cards
that can't be activated, no Sets, banished instead of sent to the GY, no
Spells/Traps till your next turn, and a Spell only for your Standby Phase.

- **Magic Ruler (+1, 25 of 35):** Curse of Fiend.
- **Pharaoh's Servant (+1, 34 of 45):** Banisher of the Light.
- **Curse of Anubis (+7, 23 of 42):** Jinzo, Imperial Order, Light of
  Intervention, Mystic Probe, Metal Detector, World Suppression, Armored
  Glass.
- **Thousand Eyes Bible (+1, 24 of 38):** Cold Wave.

## Scripted (wave 5)

The opponent picks (`select(..., by = $opp)`), hands kept revealed, the
cards a draw brings, draws outside the Draw Phase, control switched, and
a skipped turn.

- **Magic Ruler (+4, 29 of 35):** Hiro's Shadow Scout, Invader of the
  Throne, Delinquent Duo, Painful Choice.
- **Pharaoh's Servant (+1, 35 of 45):** Ceremonial Bell.
- **Curse of Anubis (+5, 28 of 42):** The Eye of Truth, Respect Play, The
  Shallow Grave, Inspection, Appropriate.
- **Thousand Eyes Bible (+2, 26 of 38):** Gamble, Drill Bug.

## Scripted (wave 6)

The end of the Battle Phase, the monsters a monster destroyed by battle,
and monsters equipped to a monster as cards.

- **Magic Ruler (+1, 30 of 35):** Relinquished (and Black Illusion
  Ritual, from outside the four sets, to summon it).
- **Thousand Eyes Bible (+4, 30 of 38):** Thousand-Eyes Restrict, Goblin
  Attack Force, Vampire Baby, Sword Hunter.

## Scripted (wave 7)

Declarations (a Type, an Attribute, or one of the card's options), a
declared Type for every face-up monster, Spell immunity while "Umi" is
face-up, ATK by LP, and damage for each card sent to a GY.

- **Pharaoh's Servant (+1, 36 of 45):** Megamorph.
- **Curse of Anubis (+3, 31 of 42):** DNA Surgery, The Regulation of
  Tribe, 7 Completed.
- **Thousand Eyes Bible (+3, 33 of 38):** Skull Invitation, Deepsea
  Warrior, The Legendary Fisherman.

## Scripted (wave 8)

Timed returns from banishment (with the zone kept free), the opponent
answering and picking a declaration, Mirror Wall's halving, the top of
the Deck, and face-up Attack or face-down Defense summons.

- **Magic Ruler (+1, 31 of 35):** Penguin Knight.
- **Pharaoh's Servant (+2, 38 of 45):** Spear Cretin, Cyber Jar.
- **Curse of Anubis (+3, 34 of 42):** Earthshaker, Lightforce Sword,
  Mirror Wall.
- **Thousand Eyes Bible (+3, 36 of 38):** Insect Imitation,
  Dimensionhole, Magic Drain.

## Scripted (wave 9)

New targets for a link or an attack, Equip Cards moved, LP for cards
played from the hand, monsters with one name, and a bounce answered.

- **Magic Ruler (+3, 34 of 35):** Fairy's Hand Mirror, Tailor of the
  Fickle, Chain Energy.
- **Pharaoh's Servant (+2, 40 of 45):** Jigen Bakudan, Kotodama.
- **Curse of Anubis (+1, 35 of 42):** Major Riot.
- **Thousand Eyes Bible (+1, 37 of 38):** Shift.

## Scripted (wave 10): the Toons

- **Pharaoh's Servant (+5, 45 of 45):** Toon World, Toon Mermaid, Toon
  Summoned Skull, Manga Ryu-Ran, Blue-Eyes Toon Dragon.

A Toon is Special Summoned by its own procedure from the hand (Tributes
as printed) while its controller has a face-up Toon World; it can't
attack that turn, pays 500 LP to attack, attacks directly unless the
opponent has a face-up Toon (then only Toons), and is destroyed when a
face-up Toon World on the field is.

## Scripted (wave 11)

- **Magic Ruler (+1, 35 of 35):** Weather Report.
- **Curse of Anubis (+2, 37 of 42):** Kiseitai, Morphing Jar #2.
- **Thousand Eyes Bible (+1, 38 of 38):** Ground Collapse.

Kiseitai, attacked face-down, becomes an Equip Card on the attacker with
no damage calculation. Morphing Jar #2 excavates down to as many
monsters as each player shuffled away. Weather Report's second Battle
Phase follows the first (Next Phase). Ground Collapse's 2 zones are
chosen from a list of the empty ones.

## Scripted (wave 12)

- **Curse of Anubis (+3, 40 of 42):** Parasite Paracide, Forced
  Requisition, Graverobber.

Parasite Paracide goes into the opponent's Deck, still its owner's; drawn,
it is Special Summoned to the drawer's side, deals them 1000, and their
monsters are Insect-Type while it is face-up. Forced Requisition answers
a discard from its controller's hand (the opponent picks as many from
theirs), then does it again each time they discard. Graverobber's Spell
is used from its controller's hand that turn: activating it deals them
2000, and it goes back to its owner's GY then, or at the end of the turn
if it wasn't used.

## Scripted (wave 13): the last two

- **Curse of Anubis (+2, 42 of 42):** Prohibition, Magical Hats.

Prohibition's name is declared in the card search (the seeds' "Add a
Card" search, in declare mode: type to filter, click to declare; it
can't be closed). Cards with that name can't be summoned, Set, activated,
attack or change position, and their effects don't trigger; the ones on
the field when it was declared (face-down too) can. Magical Hats is
activated in the opponent's Battle Phase: 2 Spells/Traps from the Deck
become face-down 0/0 Normal Monsters with no effects, the chosen monster
is Set, the 3 are shuffled among their zones, and the 2 are destroyed
when the Battle Phase ends.

## Correct targets and materials

No card here takes a shortcut on its rulings: one that would is fixed,
not listed.

- **Tailor of the Fickle** moves an Equip Card only to another correct
  target: an Equip Spell's own target, for its controller (Legendary
  Sword only to a Warrior; Snatch Steal only to a monster the opponent
  controls, giving back the one it held and taking the new one). A
  monster that is an Equip Card (Relinquished's, Kiseitai) has no other
  correct target. It can't be activated with nothing to move.
- **Shift and Fairy's Hand Mirror** target the new monster at activation,
  only one that would be an appropriate target (Shift: one the attacker
  could attack now; for a Spell/Trap, one its effect could target now),
  and check it again when they resolve. Shift's second effect answers
  Spells and Traps only.
- **Prohibition** also stops the name being Fusion Material and its
  Fusion Monster being summoned (Polymerization can't be activated for
  it, and does nothing if Prohibition comes first in the chain).
- **Magical Hats** Sets a face-up monster, which unlinks Call of the
  Haunted and the like; the shuffle carries whatever still points at a
  card with it.
- Morphing Jar #2 counts Fusion Monsters returned to the Extra Deck (as
  the rules do).
- Ground Collapse's zones are picked from buttons, not on the board.
