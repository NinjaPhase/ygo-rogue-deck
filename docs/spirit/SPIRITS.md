# Duel Spirits

Every Duel Spirit of [Spirit Mode](SPIRIT_MODE.md), one file each: those in the game in `spirits/`,
in the order of the game's list, and the others in `spirits/_unimplemented/`. Command Knight and
Baby Dragon can be played from the start. The other eight are in the game but locked, shown blacked
out; those not in the game aren't shown. Names and numbers may change.

## What a Spirit has

| | |
|---|---|
| **Card** | A real monster of the game. The Spirit itself is never on the field: its card in your Deck is "a monster with your Duel Spirit's name" |
| **Focus** | The monsters that focus groups and sigils work for, such as Reflection Mirror, Barrier and Spellbook |
| **Passive** | Always on |
| **Starting sigil** | In its first slot as a run begins |
| **Own buffs** | 4 that only this Spirit is offered (03, 04, 06 and 07 have 3). One with none yet is offered 3 of those any Spirit can have |
| **Packs and staples** | What its run starts with, its card among them |

After each of the first two Shadow Duels you choose 1 of 3 buffs: 2 of the Spirit's own,
and 1 of the buffs any Spirit can have. How effects are worded is in
[COMMON_SIGILS.md](COMMON_SIGILS.md#how-the-text-reads).

## The Spirits

| | Spirit | Focus | Plays around | Designed |
|---|---|---|---|---|
| 00 | **[Command Knight](spirits/00_command_knight.md)** | Warrior monsters | Swarm: two Warriors a turn, each stronger | In the game, 4 buffs |
| 01 | **[Baby Dragon](spirits/01_baby_dragon.md)** | Level 3 or lower monsters | Growth: small monsters now, a giant later | In the game, 4 buffs |
| 02 | **[Dark Magician](spirits/02_dark_magician.md)** | Spellcaster monsters | Control: bank Spell Counters and spend them well | In the game; unlocked by winning a run with Command Knight |
| 03 | **[Red-Eyes Black Dragon](spirits/03_red_eyes_black_dragon.md)** | Dragon monsters | Potential: hatched early, and angrier each time it falls | In the game, 3 buffs; unlocked by winning a run with Baby Dragon |
| 04 | **[Blue-Eyes White Dragon](spirits/04_blue_eyes_white_dragon.md)** | Dragon monsters | Power: all 3 copies, and Breath | In the game, 3 buffs; unlocked by winning a run with Dark Magician |
| 05 | **[Skull Servant](spirits/05_skull_servant.md)** | Zombie monsters | Your GY as a second hand | In the game, 4 buffs; unlocked by winning a run with Red-Eyes Black Dragon |
| 06 | **[Gaia the Dragon Champion](spirits/06_gaia_the_dragon_champion.md)** | Warrior and Dragon monsters | Dragonriders: a rider and his mount | In the game, 3 buffs; how to unlock it is a riddle |
| 07 | **[Curse of Dragon](spirits/07_curse_of_dragon.md)** | Dragon monsters | Spelleater: Spell Counters Summon Dragons | In the game, 3 buffs; how to unlock it is a riddle |
| 08 | **[Vampire Lord](spirits/08_vampire_lord.md)** | Zombie monsters | Milling: empty your opponent's Deck, and feed on their GY | In the game, 4 buffs; how to unlock it is a riddle |
| 09 | **[Pumpking the King of Ghosts](spirits/09_pumpking_the_king_of_ghosts.md)** | Zombie and Plant monsters | Plants that fall bring back Zombies | In the game, 4 buffs; how to unlock it is a riddle |

### Not in the game yet

In `spirits/_unimplemented/`, with no number: they have no place in the game's list yet. When one is
built, its file moves up into `spirits/` with the number of its file in `assets/data/spirit/spirits/`.

| Spirit | Focus | Plays around | Designed |
|---|---|---|---|
| **[Dark Magician Girl](spirits/_unimplemented/dark_magician_girl.md)** | Spellcaster monsters | Swarm: small Spellcasters avenge each other | Passive and 4 buffs |
| **[Relinquished](spirits/_unimplemented/relinquished.md)** | Spellcaster monsters and Ritual Monsters | Rituals: steal their best monster | Passive and 4 buffs |
| **[Breaker the Magical Warrior](spirits/_unimplemented/breaker_the_magical_warrior.md)** | Spellcaster and Warrior monsters | Tempo: break their Spell/Trap Cards, then attack | Passive and 4 buffs |
| **[Buster Blader](spirits/_unimplemented/buster_blader.md)** | Warrior monsters | One armed champion | Passive and 4 buffs |
| **[D.D. Warrior Lady](spirits/_unimplemented/d_d_warrior_lady.md)** | Warrior monsters | Attrition: leave them nothing to bring back | Passive and 4 buffs |
| **[Marauding Captain](spirits/_unimplemented/marauding_captain.md)** | Warrior monsters | Swarm: a squad of small Warriors | Passive and 4 buffs |
| **[Black Luster Soldier](spirits/_unimplemented/black_luster_soldier.md)** | Warrior monsters and Ritual Monsters | Rituals and Equips: one giant | Passive and 4 buffs |
| **[Kuriboh](spirits/_unimplemented/kuriboh.md)** | Level 3 or lower monsters | Survive with a field of small monsters | Passive and 1 buff |
| **[Time Wizard](spirits/_unimplemented/time_wizard.md)** | All your monsters, after a toss of heads (its passive) | Luck: coin tosses and die rolls | Passive and 1 buff |
| **[Silent Swordsman](spirits/_unimplemented/silent_swordsman.md)** | "LV" monsters | Growth: the Spirit levels up during the run | Passives, no buffs |
| **[Jinzo](spirits/_unimplemented/jinzo.md)** | Machine monsters | Unions; coin tosses | Passive and 1 buff |
| **[Summoned Skull](spirits/_unimplemented/summoned_skull.md)** | Fiend monsters | Tributes; making your opponent discard | Focus only |
| **[Harpie Lady Sisters](spirits/_unimplemented/harpie_lady_sisters.md)** | Winged Beast monsters | Returning Spell/Trap Cards to the hand; open skies: attacking directly | Focus only |
| **[Great Moth](spirits/_unimplemented/great_moth.md)** | Insect monsters | Tokens on your opponent's field; cocoons: growing with time | Focus only |
| **[Berserk Gorilla](spirits/_unimplemented/berserk_gorilla.md)** | Beast monsters | Replacing the fallen; changing battle positions | Focus only |
| **[Panther Warrior](spirits/_unimplemented/panther_warrior.md)** | Beast-Warrior monsters | Attacking again; damage for each monster destroyed | Focus only |
| **[Black Tyranno](spirits/_unimplemented/black_tyranno.md)** | Dinosaur monsters | Piercing battle damage; evolving | Focus only |
| **[Guardian Angel Joan](spirits/_unimplemented/guardian_angel_joan.md)** | Fairy monsters | Gaining LP; "The Sanctuary in the Sky" | Focus only |
| **[Dandylion](spirits/_unimplemented/dandylion.md)** | Plant monsters | Your own Tokens; blooming: trading Tokens for Plants | Focus only |
| **[Solar Flare Dragon](spirits/_unimplemented/solar_flare_dragon.md)** | Pyro monsters | Effect damage; banishing from your GY | Focus only |
| **[Thunder Dragon](spirits/_unimplemented/thunder_dragon.md)** | Thunder monsters | Copies of the same monster; overloading: more ATK now, destroyed later | Focus only |
| **[Guardian Sphinx](spirits/_unimplemented/guardian_sphinx.md)** | Rock monsters | Face-down monsters and DEF; attacking with DEF | Focus only |
| **[Sinister Serpent](spirits/_unimplemented/sinister_serpent.md)** | Reptile monsters | Weakening your opponent's monsters; shedding skin: coming back to the hand | Focus only |
| **[Penguin Soldier](spirits/_unimplemented/penguin_soldier.md)** | Aqua monsters | Returning monsters to the hand; "Umi" | Focus only |
| **[Cure Mermaid](spirits/_unimplemented/cure_mermaid.md)** | Fish monsters | Normal Monsters; attacking directly | Focus only |
| **[Levia-Dragon - Daedalus](spirits/_unimplemented/levia_dragon_daedalus.md)** | Sea Serpent monsters | Field Spell Cards; sinking the field | Focus only |

## Buffs any Spirit can have

| Buff | Effect |
|---|---|
| **Wider Circuit** | You have 1 more sigil slot. (Offered only after the second Shadow Duel) |
| **Stand Together** | While you control a monster with your Duel Spirit's name, other focus monsters you control gain 500 ATK. |
| **Shared Strength** | Monsters you control with your Duel Spirit's name gain 200 ATK x the total Ranks of your active groups. |
| **Unbroken** | The first time per turn a monster you control with your Duel Spirit's name would be destroyed, that monster is not destroyed. |
| **Loyal Return** | Once per Duel, during your End Phase, you can add 1 monster with your Duel Spirit's name from your GY to your hand (a Fusion Monster returns to your Extra Deck instead). |
| **Always Ready** | At the start of the Duel: Draw 1 card. |
| **Lifeline** | Once per Duel, if your LP would become 0, your LP become 100 instead. |
| **Keen Focus** | Once per turn, if you Summon a focus monster: Gain 500 LP. |

## Still to decide

- **What unlocks the other Spirits.** In the game so far:

  | Spirit | Unlocked by | While locked, the game says |
  |---|---|---|
  | **Dark Magician** | Winning a run as Command Knight | How |
  | **Red-Eyes Black Dragon** | Winning a run as Baby Dragon | How |
  | **Blue-Eyes White Dragon** | Winning a run as Dark Magician | How |
  | **Skull Servant** | Winning a run as Red-Eyes Black Dragon | How |
  | **Gaia the Dragon Champion** | Equipping a Warrior monster to a Dragon monster with Dragonriders | "We don't need hooves where we're going" |
  | **Curse of Dragon** | Winning a Duel in which your Dragon swallowed a Spell Card | "Spell-induced Indigestion" |
  | **Vampire Lord** | Winning a Duel because the opponent cannot draw a card | "I will take every last one you have" |
  | **Pumpking the King of Ghosts** | Special Summoning the same Zombie monster from your GY 3 times in one Duel | "Once is luck. Twice is stubborn. Three times, and he wants a crown" |

  This is their order in the game too: a won run unlocks one Spirit at most, and those with a riddle
  come last. Players must work a riddle out; the screen after unlocking says how it was done.
- **Ritual Monsters and [Manifest](sigils/11_duel_spirit.md):** it ignores Summoning conditions so that Relinquished
  and Black Luster Soldier can use it. "Harpie Lady Sisters" and "Great Moth" gain the
  most from that.
