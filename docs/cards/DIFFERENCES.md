# Card differences from EDOPro

Cards that work, but not quite as their EDOPro scripts do, and the few that
can't do everything yet because something they need isn't in the database.
Grouped by the set each card came in with; effects live in
`tools/cards/sql/effects/<set>.sql` (see [EFFECTS.md](EFFECTS.md)).

When one is fixed, delete its line.

## Deck building

- **Names always treated as another card's** (Harpie Lady 1/2/3 and Cyber
  Harpie Lady as "Harpie Lady"; A Legendary Ocean and Forgotten Temple of
  the Deep as "Umi"): the copy limit counts them under that name, so a deck
  holds at most 3 cards named Harpie Lady across all of them. The official
  rule, and EDOPro, count each by its printed name. `CardDb::name_key`.

## Flaming Eternity (FET)
- Maji-Gire Panda and Firebird gain 500 per destroyed monster (EDOPro: once per batch of monsters destroyed at the same time).
- A Feather of the Phoenix can't target the card discarded for its cost.
- Spell Absorption and Blast Magician count every Spell that resolves, without checking they were face-up when it was activated.

## The Lost Millennium (TLM)
- Megarock Dragon's original ATK/DEF are set as its own procedure summons it; summoned another way it keeps "?" (0).

## Cybernetic Revolution Sneak Peek Participation Card (SP1)
- Embodiment of Apophis is Special Summoned in Attack Position (EDOPro: the player chooses face-up Attack or Defense).

## Yu-Gi-Oh! Nightmare Troubadour promotional cards (NTR)
- Silent Magician LV4 levels up in any of your Standby Phases once it has 5 counters, not only the one after the 5th counter.

## Collectible Tins 2005 (CT2)
- Gilford the Lightning can also be Set with 3 Tributes (it does nothing then).

## Structure Deck: Spellcaster's Judgment (SD6)
- Magical Dimension's last destruction only offers the opponent's monsters.

## Shadow of Infinity Sneak Peek Participation Card (SP2)
- Ancient Lamp: only the Special Summon of La Jinn. The redirect, onto another of the attacker's own monsters, isn't done (the engine can't battle a player's own monster).

## Shonen Jump May 2006 subscription bonus (JUMP)
- Judgment of the Pharaoh's Spell/Trap effect doesn't stop the opponent Setting Spells and Traps.
- Yu-Jo Friendship: the opponent decides on the handshake as the card is activated (the AI accepts only while behind on LP).

## Power of the Duelist (POTD)
- Mausoleum of the Emperor: not for the Wicked Gods (their 3 Tributes are a must).

## McDonald's Promotional Cards 2 (MDP2)
- Zone Eater marks the monster after damage calculation, if it is still on the field.

## Shonen Jump Championship 2007 Prize Card A (SJCS)
- Crush Card Virus: the opponent takes no damage for the rest of this turn only (EDOPro: to the end of the next turn).

## Premium Pack (TCG) (PP01)
- Marshmallon's 1000 damage comes as it is attacked face-down, before damage calculation (EDOPro: after it).

## Tactical Evolution: Special Edition (TAEV)
- Masked Beast Des Gardius equips The Mask of Remnants only to a face-up monster the opponent controls (EDOPro: any face-up monster).

## Limited Edition 1 (LE1)
- Blast Sphere deals its damage just before destroying the monster (EDOPro: after it).
- Cloning's Clone Token takes the monster's current stats, and stays if that monster is destroyed.

## Shonen Jump Vol. 6, Issue 3 promotional card (JUMP08B)
- Van'Dalgyon the Dark Dragon Lord: its effects for what was negated resolve as part of its summon (not as a chain of their own), their targets chosen as they resolve.

## Phantom Darkness (PTDN)
- Gigaplant's second Normal Summon is an ignition effect that uses the turn's Normal Summon; it isn't a Normal Monster before that.
- Castle Gate's damage is the Tribute's ATK as it was Tributed, not its original ATK.
- Vampire's Curse brings it back in your next Standby Phase (EDOPro: the next turn's, whoever's it is).

## Shonen Jump Championship 2008 Prize Card (SJCS08)
- Doomcaliber Knight answers monster effects only.

## Light of Destruction (LODT)
- Tour of Doom: heads also stops the opponent Setting and Special Summoning that turn; tails stops your Sets and Special Summons in your next turn too.
- Lucky Chance's call is made as the monster effect resolves (not as it is activated); one Lucky Chance per monster effect.

## The Duelist Genesis (TDGS)
- Kunai with Chain is activated for one of its effects, not both.
- Mirror of Yata: while it is face-up, every Spirit monster stays on the field, not only the equipped one.
- Orb of Yasaka doesn't go back to the hand with the equipped monster.
- The Selection, like Solemn Judgment, answers Normal and Flip Summons and summoning procedures, not Special Summons by card effects.
- Trap of Darkness copies only a Normal Trap used in an open window (no event to answer, no declarations) whose conditions hold now; its targets are chosen as Trap of Darkness resolves, and it is banished first.

## Crossroads of Chaos (CSOC)
- The World Tree's Flower Counters are Spell Counters.
- Time Machine brings the monster back in Attack Position (EDOPro: in the position it was destroyed in).
- Tytannial answers Spells and Traps that target one card, not monster effects.

## Crimson Crisis (CRMS)
- Half or Nothing: the opponent's ATK is halved as it is now; a monster that gains ATK later keeps it.

## Spellcaster's Command Structure Deck (SDSC)
- Summoner Monk: it can't be Tributed for a Tribute Summon, but it can still be Tributed for a cost.

## Ancient Prophecy (ANPR)
- Arcana Knight Joker: it answers the opponent's Spells and Traps that target only it, not monster effects; each kind once per turn.

## Shonen Jump Vol. 8, Issue 1 promotional card (JUMP10)
- Obelisk the Tormentor: only Traps can't be activated in response to its Normal Summon; it can be Normal Set.

## Absolute Powerforce (ABPF)
- Viser Des: the monster is destroyed in the End Phase of your third turn after (EDOPro: in your third Standby Phase); Viser Des can be destroyed by battle meanwhile.
- Forgotten Temple of the Deep keeps its own name as well as being "Umi" (EDOPro: its name becomes "Umi"); the monster comes back in this turn's End Phase, whoever's turn it is.

## World Championship 2010 Card Pack (WCPP)
- Mooyan Curry: the user always gains the LP (EDOPro: either player).

## Duelist Revolution (DREV)
- Amazoness Trainee: the monsters it destroys by battle go to the GY (EDOPro: to the bottom of the Deck).

## Structure Deck: Marik (TCG) (SDMA)
- Temple of the Kings: every Trap can be activated the turn it was Set, not only one per turn.

## Shonen Jump Vol. 9, Issue 1 promotional card (JUMP11)
- The Winged Dragon of Ra: the LP are paid as the effect resolves; Traps only can't be activated in response to its Normal Summon.

## Storm of Ragnarok (STOR)
- Tiki Curse: the opponent's monster is destroyed at the end of the battle (EDOPro: after damage calculation).
- Tiki Soul re-Sets the Trap Monster without asking (EDOPro: "you can") and only while it is still on the field.

## Weekly Shonen Jump Alpha July 2012 membership promotional card (JUMP12)
- Slifer the Sky Dragon: only Traps can't be activated in response to its Normal Summon; it can be Normal Set.

## Legendary Collection 3: Yugi's World (LC03)
- The Seal of Orichalcos: it can't be destroyed by card effects at all (EDOPro: once per turn).

## Abyss Rising (ABYR)
- Electromagnetic Bagworm: flipped in your own turn, it keeps the monster until the End Phase of your next turn.

## Battle Pack 3: Monster League (BP03)
- Swamp Mirrorer: the Type and Attribute are declared as the card resolves (EDOPro: as it is activated).

## The New Challengers (NECH)
- Ms. Judge: it goes on the chain to answer the effect (EDOPro: it applies as the effect resolves).

## Duelist Pack: Battle City (DPBC)
- Legion the Fiend Jester: its extra summon is any Normal Summon or Set (EDOPro: a Tribute Summon of a Spellcaster in Attack Position).

## Dragons of Legend 2 (DRL2)
- Roulette Spider: a 4 does nothing (EDOPro: the attack moves to another of the opponent's own monsters).

## Legendary Duelists: Ancient Millennium (LED2)
- Proton Blast's effect resolves as a chain link of its own right after the coin-tossing effect; from the GY it is banished by itself (not a choice), only for its owner's own effects.

## Alliance Insight (ALIN)
- Tiki Peace's effect is also offered in its controller's Main Phase as an ignition effect (the engine offers monsters' Quick Effects only in response windows); the Continuous Trap is Summoned in Attack Position.

## Pre-TLM opponent cards
- Metalmorph doesn't lead to Red-Eyes Black Metal Dragon (not imported yet).

## Metal Raiders
- Rabid Horseman (Battle Ox) and Cyber Saurus (Two-Headed King Rex) need materials from sets not in the database yet.

## Dark Crisis
- Chick the Yellow: the top card of the Deck isn't chosen; it is the top card as it stands.
- Reflect Bounder's damage happens at the attack declaration, not in damage calculation.
- D.D. Warrior Lady isn't banished itself if it was destroyed by the battle.
- Desrook Archfiend's revival is an ignition effect from the hand.
- Staunch Defender: the attack-target limit holds, but the opponent's monsters aren't forced to attack.
- Ojama Trio gives as many Ojama Tokens as fit.
- Battle-Scarred: the opponent "pays" as damage, and it attaches as an Equip Card.
- Contract with the Abyss: the tributes' Levels need only add up to at least the Ritual Monster's.
- Dice Re-Roll re-rolls the next die automatically.
- Archfiend's Roar has no tribute lock on the revived monster.
- Metallizing Parasite - Lunatite: no battle substitute and no one-Union limit; the equipped monster is unaffected by all Spells.
- Different Dimension Gate returns the monsters in Attack Position.
- Precious Cards from Beyond ignores a tribute Set.
- Morale Boost's LP go to the monster's controller.
- Mirage Knight, Berserk Dragon and Exodia Necross can never be revived.
- Skill Drain stops monsters' triggers from activating at all.
- Cyber Raider picks the Equip Card without targeting.
- Legendary Flame Lord gets its Spell Counter as the Spell is activated.

## Invasion of Chaos
- Strike Ninja's Quick Effect is offered only in response windows (a chain, a summon, an attack), not in an open game state.
- Spirit of the Pot of Greed: its controller decides whether the player who activated Pot of Greed draws (after Pot resolves).
- Orca Mega-Fortress of Darkness: its two effects are one ignition effect with a declared option; the Tribute is made as it resolves.
- Multiplication of Ants: the Army Ant Tokens can be Tributed for a Tribute Summon.
- Spatial Collapse stops Normal Summons, Sets and activations from the hand past 5 cards, but not Special Summons by effects.
- Black Luster Soldier's second attack doesn't have to be "in a row".
- Dark Magician of Chaos is banished instead of going to the GY or hand (not instead of the Deck).
- Fuhma Shuriken equips Armed Ninja, Crimson Ninja and Strike Ninja (the "Ninja" monsters in the database so far).
- Big Burn answers only a Spell/Trap targeting one monster in a GY.
- Ojama Delta Hurricane!! needs Ojama Green, which isn't in the database yet.
- Balloon Lizard's damage goes to its controller's opponent (not "the controller of the card that destroyed it").
- A Hero Emerges summons any monster but Fusion, Ritual or Special-Summon-only ones (their summon conditions aren't checked).

## Starter Deck: Yugi / Kaiba
- Duels still show every copy with the standard art (the duel tracks cards by id only).
- Last Will checks the flag as it resolves (EDOPro: when activated); the outcome is the same, as its delayed effect summons at once whenever the flag holds.
