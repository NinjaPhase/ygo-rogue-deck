// Made by make_data.py from assets/data/spirit.
window.SPIRIT_DATA = {
 "spirits": [
  {
   "id": "command_knight",
   "name": "Command Knight",
   "portrait": "command_knight.png",
   "focus": "Warrior monsters",
   "passive": "Warrior monsters you control gain 200 ATK. Once per turn, if you Normal Summon a Warrior monster: You can Special Summon 1 Level 4 or lower Warrior monster from your hand.",
   "relic": "roll_call"
  },
  {
   "id": "baby_dragon",
   "name": "Baby Dragon",
   "portrait": "baby_dragon.png",
   "focus": "Level 3 or lower monsters",
   "passive": "Level 3 or lower monsters you control can be treated as 2 Tributes each for the Tribute Summon of a Normal Monster. Once per turn, if a Level 3 or lower monster you control attacks, that monster can attack once again in a row.",
   "relic": "watering_can"
  },
  {
   "id": "dark_magician",
   "name": "Dark Magician",
   "portrait": "dark_magician.png",
   "unlock": "Win a run with Command Knight",
   "unlock_by": {
    "won_as": "command_knight"
   },
   "focus": "Spellcaster monsters",
   "passive": "Your first Spell Card activated per turn places 1 Spell Counter on your Duel Spirit. Once per turn, you can remove 3 Spell Counters from your Duel Spirit; add 1 Spell Card from your GY to your hand.",
   "relic": "violet_staff"
  },
  {
   "id": "blue_eyes_white_dragon",
   "name": "Blue-Eyes White Dragon",
   "portrait": "blue_eyes_white_dragon.png",
   "unlock": "Win a run with Dark Magician",
   "unlock_by": {
    "won_as": "dark_magician"
   },
   "focus": "Dragon monsters",
   "passive": "You can Tribute Summon Level 7 or higher monsters with 1 less Tribute.",
   "relic": "gold_dragon_whistle"
  },
  {
   "id": "red_eyes_black_dragon",
   "name": "Red-Eyes Black Dragon",
   "portrait": "red_eyes_black_dragon.png",
   "unlock": "Win a run with Baby Dragon",
   "unlock_by": {
    "won_as": "baby_dragon"
   },
   "focus": "Dragon monsters",
   "passive": "Once per turn, you can target 1 Dragon monster you control that has not attacked this turn; inflict damage to your opponent equal to half its original ATK. That monster cannot attack this turn.",
   "relic": "bronze_dragon_whistle"
  },
  {
   "id": "gaia_the_dragon_champion",
   "name": "Gaia the Dragon Champion",
   "portrait": "gaia_the_dragon_champion.png",
   "unlock": "???",
   "unlock_by": {
    "feat": {
     "metric": "warrior_rode_dragon",
     "target": 1
    }
   },
   "focus": "Warrior and Dragon monsters",
   "passive": "You can send 1 Dragon monster you control and 1 Warrior monster you control, or 1 equipped to that Dragon monster by Dragonriders, whose total Levels are 7 or more to the GY; Fusion Summon 1 \"Gaia the Dragon Champion\" from your Extra Deck.",
   "relic": "roll_call"
  },
  {
   "id": "curse_of_dragon",
   "name": "Curse of Dragon",
   "portrait": "curse_of_dragon.png",
   "unlock": "???",
   "unlock_by": {
    "feat": {
     "metric": "dragon_swallowed_spell",
     "target": 1
    }
   },
   "focus": "Dragon monsters",
   "passive": "Each time you activate a Normal Spell Card, place 1 Spell Counter on your Duel Spirit. When you Tribute Summon a Dragon monster, you can remove 2 Spell Counters from your Duel Spirit in place of each Tribute.",
   "relic": "silver_dragon_whistle"
  }
 ],
 "groups": [
  {
   "id": "arcana",
   "name": "Arcana",
   "glyph": "auto_awesome",
   "color": "#b79bff",
   "ranks": [
    "Each time you activate a Spell Card, place 1 Spell Counter on your Duel Spirit (max. 3). Spellcaster and focus monsters you control gain 100 ATK for each Spell Counter on your Duel Spirit.",
    "The maximum number of Spell Counters on your Duel Spirit becomes 6. Once per turn, you can remove 3 Spell Counters from your Duel Spirit; draw 1 card.",
    "The Rank II effect can destroy 1 card on the field instead of drawing 1 card."
   ]
  },
  {
   "id": "armory",
   "name": "Armory",
   "glyph": "swords",
   "color": "#ffa35c",
   "ranks": [
    "Warrior and focus monsters you control that are equipped with an Equip Card gain 300 ATK.",
    "Once per turn, during your End Phase, you can add 1 Equip Spell Card from your GY to your hand.",
    "Once per turn, you can equip 1 Equip Spell Card from your Deck to 1 Warrior or focus monster you control."
   ]
  },
  {
   "id": "spellbook",
   "name": "Spellbook",
   "glyph": "menu_book",
   "color": "#4dffb8",
   "ranks": [
    "Your first Spell Card activated per turn gives focus monsters you control 300 ATK until the end of this turn.",
    "After your first Spell Card activated per turn resolves, draw 1 card.",
    "After your first Spell Card activated per turn resolves, you can Set that Spell Card from your GY to your field."
   ]
  },
  {
   "id": "reflection_mirror",
   "name": "Reflection Mirror",
   "glyph": "replay",
   "color": "#ff7ab8",
   "ranks": [
    "Once per turn, if a focus monster you control is sent to the GY: You can destroy 1 Spell/Trap Card on the field.",
    "The Rank I effect can destroy up to 2 Spell/Trap Cards instead of 1.",
    "The Rank I effect can destroy any cards on the field instead of only Spell/Trap Cards."
   ]
  },
  {
   "id": "treasury",
   "name": "Treasury",
   "glyph": "monetization_on",
   "color": "#ffd84d",
   "ranks": [
    "Each time you win a Duel, earn 15 additional coins.",
    "Monsters you control gain 100 ATK for each 100 coins you have (max. 300).",
    "Once per Duel, you can pay 50 coins; draw 2 cards."
   ]
  },
  {
   "id": "pot_luck",
   "name": "Pot Luck",
   "glyph": "casino",
   "color": "#5cc8ff",
   "ranks": [
    "Once per card roulette, you can move 1 wheel left or right by 1 card.",
    "The card roulette also includes 5 random Super Rare or rarer cards.",
    "The card roulette has a 25% chance to spin a second time. You keep the cards from both spins."
   ]
  },
  {
   "id": "old_guard",
   "name": "Old Guard",
   "glyph": "military_tech",
   "color": "#c3ccd6",
   "ranks": [
    "Normal Monsters you control gain 200 ATK/DEF.",
    "Once per turn, during your Standby Phase, you can add 1 Normal Monster from your GY to your hand.",
    "Normal Monsters you control cannot be destroyed by card effects."
   ]
  },
  {
   "id": "storybook",
   "name": "Storybook",
   "glyph": "stacks",
   "color": "#a5e05c",
   "ranks": [
    "Monsters you control gain 100 ATK for each Normal Monster with a different name in your GY (max. 500).",
    "Once per turn, you can shuffle 3 Normal Monsters from your GY into your Deck; draw 1 card.",
    "Once per Duel, you can Special Summon 1 Normal Monster from your GY."
   ]
  },
  {
   "id": "manifest",
   "name": "Manifest",
   "glyph": "flare",
   "color": "#fff3a0",
   "ranks": [
    "Once per Duel, you can Special Summon 1 monster with your Duel Spirit's name from your hand or Extra Deck, ignoring its Summoning conditions.",
    "The Rank I effect can also Special Summon from your GY.",
    "The Rank I effect can also Special Summon from your Deck."
   ]
  },
  {
   "id": "lone_wolf",
   "name": "Lone Wolf",
   "glyph": "person",
   "color": "#8fb4ff",
   "ranks": [
    "While the only monster you control is a Warrior or focus monster, that monster gains 400 ATK.",
    "While the only monster you control is a Warrior or focus monster, that monster cannot be destroyed by your opponent's card effects.",
    "While the only monster you control is a Warrior or focus monster, that monster can attack all monsters your opponent controls, once each."
   ]
  },
  {
   "id": "round_table",
   "name": "Round Table",
   "glyph": "crown",
   "color": "#ff8f6b",
   "ranks": [
    "Each Warrior or focus monster you control gains 200 ATK for each other Warrior or focus monster you control (max. 400).",
    "Once per turn, if a Warrior or focus monster you control is destroyed by battle: You can add 1 Level 4 or lower Warrior monster from your Deck to your hand.",
    "Once per turn, if you Normal Summon a Warrior monster: You can Special Summon 1 Level 4 or lower Warrior monster from your hand or GY."
   ]
  },
  {
   "id": "rift",
   "name": "Rift",
   "glyph": "logout",
   "color": "#d27bff",
   "ranks": [
    "Once per turn, if a Warrior or focus monster you control destroys a monster by battle: You can banish up to 2 cards from your opponent's GY.",
    "Warrior and focus monsters you control gain 100 ATK for each of your opponent's banished cards (max. 500).",
    "Once per turn, if a Warrior or focus monster you control is destroyed by battle: You can banish 1 card your opponent controls."
   ]
  },
  {
   "id": "dojo",
   "name": "Dojo",
   "glyph": "back_hand",
   "color": "#5fe0d0",
   "ranks": [
    "If a Warrior or focus monster you control attacks a Defense Position monster, inflict piercing battle damage to your opponent.",
    "Once per turn, if a Warrior or focus monster you control attacks a face-down monster: Destroy that face-down monster.",
    "Once per turn, 1 Warrior or focus monster you control can attack directly."
   ]
  },
  {
   "id": "little_army",
   "name": "Little Army",
   "glyph": "group",
   "color": "#ff9d8a",
   "ranks": [
    "Once per turn, if you control 1 or fewer monsters, you can Special Summon 1 Level 3 or lower monster from your GY.",
    "Do not apply the Rank I effect. Once per turn, if you control 3 or fewer monsters, you can Special Summon 1 Level 3 or lower monster from your GY.",
    "Once per turn, you can Special Summon 1 Level 3 or lower monster from your hand or GY."
   ]
  },
  {
   "id": "giant_slayers",
   "name": "Giant Slayers",
   "glyph": "north_east",
   "color": "#ff6161",
   "ranks": [
    "Each Level 3 or lower monster you control gains 500 ATK while battling a Level 5 or higher monster.",
    "If a Level 3 or lower monster you control battles a Level 5 or higher monster, your opponent cannot activate Trap Cards until the end of the Damage Step.",
    "Once per turn, you can target 1 Spell/Trap Card your opponent controls; destroy it."
   ]
  },
  {
   "id": "hornet_nest",
   "name": "Hornet Nest",
   "glyph": "bolt",
   "color": "#ffc02e",
   "ranks": [
    "You can Tribute 1 Level 3 or lower monster you control; inflict damage to your opponent equal to that monster's ATK on the field.",
    "The Rank I damage is equal to that monster's ATK or DEF on the field, whichever is higher, instead of only its ATK.",
    "Each time a Level 3 or lower monster you control is destroyed by battle, inflict the Rank II damage for that monster to your opponent."
   ]
  },
  {
   "id": "beanstalk",
   "name": "Beanstalk",
   "glyph": "trending_up",
   "color": "#62d97a",
   "ranks": [
    "Each time your Standby Phase begins, each Level 3 or lower monster you control gains 100 ATK (max. 300).",
    "Each time you Tribute Summon a monster, that monster gains ATK equal to the total ATK that the monsters Tributed for its Tribute Summon had gained from the Rank I effect.",
    "The ATK gained from the Rank II effect is doubled."
   ]
  },
  {
   "id": "jack_in_the_box",
   "name": "Jack-in-the-Box",
   "glyph": "inventory_2",
   "color": "#e58bff",
   "ranks": [
    "Once per turn, you can target 1 Level 3 or lower monster you control; change that monster to face-down Defense Position.",
    "Each time a FLIP monster you control is flipped face-up, inflict 300 damage to your opponent.",
    "If the Rank I effect changes a monster that was Flip Summoned this turn to face-down Defense Position, that monster can be Flip Summoned again this turn."
   ]
  },
  {
   "id": "conduit",
   "name": "Conduit",
   "glyph": "sync",
   "color": "#4fd0ff",
   "ranks": [
    "Once per turn, you can target 1 face-up card you control that can hold a Spell Counter; move 1 Spell Counter between that target and your Duel Spirit.",
    "The Rank I effect can move up to 2 Spell Counters instead of 1.",
    "The Rank I effect can move up to 3 Spell Counters instead of 1."
   ]
  },
  {
   "id": "breath",
   "name": "Breath",
   "glyph": "local_fire_department",
   "color": "#ff7a3c",
   "ranks": [
    "Once per turn, you can target 1 face-up monster your opponent controls with DEF less than or equal to the ATK of 1 Dragon or focus monster you control; destroy that target. Your monster cannot attack this turn.",
    "The Rank I effect can use the combined ATK of any number of Dragon or focus monsters you control instead of 1. None of those monsters can attack this turn.",
    "The Rank I effect can target any number of face-up monsters your opponent controls whose combined DEF is less than or equal to that ATK, instead of 1."
   ]
  },
  {
   "id": "backdraft",
   "name": "Backdraft",
   "glyph": "whatshot",
   "color": "#ffb38a",
   "ranks": [
    "Once per turn, if a Dragon or focus monster you control destroys a monster by battle, or your group's effect destroys a monster: You can destroy the Spell/Trap Card behind that monster.",
    "The Rank I effect also destroys the Spell/Trap Cards directly to the left and right of that zone.",
    "Your opponent cannot use the Spell & Trap Zones emptied by the Rank I effect until the end of their next turn."
   ]
  },
  {
   "id": "dragonriders",
   "name": "Dragonriders",
   "glyph": "layers",
   "color": "#7fd6a8",
   "ranks": [
    "Once per turn, you can equip 1 focus monster you control to 1 other Dragon monster you control whose Level is equal to or up to 2 higher than its own (max. 1 for each monster). While equipped, that Dragon monster gains ATK equal to half that focus monster's original ATK, gains its effects, and is also treated as a focus monster and as that monster's Type.",
    "The Rank I effect can equip a focus monster from your hand or field instead of only your field.",
    "If a Dragon monster equipped with a focus monster by the Rank I effect would be destroyed, you can Special Summon that focus monster instead of sending it to the GY."
   ]
  },
  {
   "id": "spelleater",
   "name": "Spelleater",
   "glyph": "science",
   "color": "#9a8cff",
   "ranks": [
    "Once per turn, after a Normal Spell Card you activated resolves, you can equip that card to 1 Dragon monster you control instead of sending it to the GY (max. 1 for each monster). Each time you activate a Spell Card, place 1 Spell Counter on each monster equipped this way (max. 3). Once per turn, you can remove 3 Spell Counters from one of those monsters, send that Equip Card to the GY, and pay that Spell Card's cost; apply that Spell Card's effect. You must meet its conditions. That monster cannot attack this turn.",
    "The Rank I effect that applies the Spell Card's effect can also be used during your opponent's turn. If it is, that monster cannot attack during your next turn instead.",
    "The maximum number of Spell Counters the Rank I effect places on each monster becomes 4. When you use the Rank I effect to apply a Spell Card's effect, you can remove 1 additional Spell Counter instead of paying that Spell Card's cost."
   ]
  }
 ],
 "sigils": [
  {
   "id": "violet_staff",
   "name": "Violet Staff",
   "icon": "magicianstaff.png",
   "price": 70,
   "groups": [
    "arcana",
    "reflection_mirror"
   ],
   "effect_text": "Spellcaster monsters you control gain 200 ATK/DEF."
  },
  {
   "id": "endless_inkwell",
   "name": "Endless Inkwell",
   "icon": "GrimoireOfGreed.png",
   "price": 90,
   "groups": [
    "spellbook",
    "storybook"
   ],
   "effect_text": "At the start of the Duel: Add 1 random Spell Card from your Deck to your hand."
  },
  {
   "id": "mana_prism",
   "name": "Mana Prism",
   "icon": "StarsAligned.png",
   "price": 80,
   "groups": [
    "arcana",
    "hornet_nest"
   ],
   "effect_text": "Each time you remove 1 or more Spell Counters, inflict 300 damage to your opponent."
  },
  {
   "id": "cracked_orb",
   "name": "Cracked Orb",
   "icon": "darkorb.png",
   "price": 70,
   "groups": [
    "reflection_mirror",
    "hornet_nest"
   ],
   "effect_text": "Each time a Spellcaster monster you control is sent to the GY, inflict 300 damage to your opponent."
  },
  {
   "id": "chalk_circle",
   "name": "Chalk Circle",
   "icon": "RitualArchive.png",
   "price": 70,
   "groups": [
    "spellbook",
    "manifest"
   ],
   "effect_text": "At the start of the Duel: Add 1 random Ritual Spell Card from your Deck to your hand."
  },
  {
   "id": "ritual_bell",
   "name": "Ritual Bell",
   "icon": "SilentRite.png",
   "price": 80,
   "groups": [
    "arcana",
    "manifest"
   ],
   "effect_text": "Once per turn, if you Ritual Summon a monster: Draw 1 card."
  },
  {
   "id": "dented_shield",
   "name": "Dented Shield",
   "icon": "ShieldBash.png",
   "price": 65,
   "groups": [
    "armory"
   ],
   "effect_text": "Once per turn, if a monster you control would be destroyed, you can send 1 Equip Card equipped to that monster to the GY instead."
  },
  {
   "id": "quartermasters_crate",
   "name": "Quartermaster's Crate",
   "icon": "ArmoryAid.png",
   "price": 90,
   "groups": [
    "armory",
    "spellbook"
   ],
   "effect_text": "At the start of the Duel: Add 1 random Equip Spell Card from your Deck to your hand."
  },
  {
   "id": "whetstone",
   "name": "Whetstone",
   "icon": "MasterworkBlade.png",
   "price": 70,
   "groups": [
    "armory",
    "reflection_mirror"
   ],
   "effect_text": "Each time an Equip Card you control is sent to the GY, inflict 300 damage to your opponent."
  },
  {
   "id": "piggy_bank",
   "name": "Piggy Bank",
   "icon": "BottomlessPurse.png",
   "price": 50,
   "groups": [
    "treasury",
    "old_guard"
   ],
   "effect_text": "Each time you win a Duel, earn 20 additional coins."
  },
  {
   "id": "better_odds",
   "name": "Better Odds",
   "icon": "DuelistsWager.png",
   "price": 65,
   "groups": [
    "treasury",
    "pot_luck"
   ],
   "effect_text": "The card roulette has 1 additional wheel."
  },
  {
   "id": "free_spin",
   "name": "Free Spin",
   "icon": "LetsGoGambling.png",
   "price": 50,
   "groups": [
    "treasury",
    "pot_luck"
   ],
   "effect_text": "Your first reroll in each card roulette costs 0 coins."
  },
  {
   "id": "scrapbook",
   "name": "Scrapbook",
   "icon": "DuelistsCatalogue.png",
   "price": 50,
   "groups": [
    "pot_luck",
    "storybook"
   ],
   "effect_text": "Each time you win a Normal Monster from the card roulette, add 1 additional copy of that monster to your Trunk."
  },
  {
   "id": "trophy_shelf",
   "name": "Trophy Shelf",
   "icon": "ChampionTrophy.png",
   "price": 65,
   "groups": [
    "pot_luck"
   ],
   "effect_text": "Each time you win a Duel in which monsters you control destroyed 3 or more monsters by battle, the card roulette has 1 additional wheel."
  },
  {
   "id": "souvenir",
   "name": "Souvenir",
   "icon": "CollectorsStamp.png",
   "price": 50,
   "groups": [
    "pot_luck"
   ],
   "effect_text": "Monsters you control that you won from the card roulette gain 300 ATK."
  },
  {
   "id": "doggy_bag",
   "name": "Doggy Bag",
   "icon": "TravelSatchel.png",
   "price": 65,
   "groups": [
    "pot_luck",
    "giant_slayers"
   ],
   "effect_text": "At the start of the Duel: Add 1 random card that you won from the card roulette from your Deck to your hand."
  },
  {
   "id": "loyalty_card",
   "name": "Loyalty Card",
   "icon": "MerchantSigil.png",
   "price": 100,
   "groups": [
    "treasury"
   ],
   "effect_text": "Each time you win a Duel, cards, packs, and sigils in the next shop cost 20% less."
  },
  {
   "id": "prize_belt",
   "name": "Prize Belt",
   "icon": "BattleProficiency.png",
   "price": 50,
   "groups": [
    "treasury"
   ],
   "effect_text": "Each time a Level 4 monster you control destroys a monster by battle, earn 5 additional coins if you win the Duel (max. 25)."
  },
  {
   "id": "pocket_money",
   "name": "Pocket Money",
   "icon": "DeepPockets.png",
   "price": 50,
   "groups": [
    "treasury",
    "little_army"
   ],
   "effect_text": "Each time you win a Duel, earn 3 additional coins for each Level 3 or lower monster in your Deck."
  },
  {
   "id": "shop_sign",
   "name": "Shop Sign",
   "icon": "GrandBazaar.png",
   "price": 100,
   "groups": [
    "treasury",
    "jack_in_the_box"
   ],
   "effect_text": "Each time you win a Duel, the next shop sells 1 additional sigil."
  },
  {
   "id": "pawn_ticket",
   "name": "Pawn Ticket",
   "icon": "GoldenScale.png",
   "price": 50,
   "groups": [
    "treasury"
   ],
   "effect_text": "Each time you banish a card from your GY, earn 5 additional coins if you win the Duel (max. 25)."
  },
  {
   "id": "wanted_poster",
   "name": "Wanted Poster",
   "icon": "BountyList.png",
   "price": 50,
   "groups": [
    "treasury"
   ],
   "effect_text": "Each time a monster you control destroys a monster weak to its Attribute by battle, earn 5 additional coins if you win the Duel (max. 25)."
  },
  {
   "id": "plain_steel",
   "name": "Plain Steel",
   "icon": "MetalCoating.png",
   "price": 50,
   "groups": [
    "old_guard"
   ],
   "effect_text": "Normal Monsters you control gain 300 ATK."
  },
  {
   "id": "drill_manual",
   "name": "Drill Manual",
   "icon": "StructuredApproach.png",
   "price": 65,
   "groups": [
    "old_guard"
   ],
   "effect_text": "At the start of the Duel: Add 1 random Level 4 Normal Monster from your Deck to your hand."
  },
  {
   "id": "lunch_box",
   "name": "Lunch Box",
   "icon": "RedMedicine.png",
   "price": 50,
   "groups": [
    "old_guard"
   ],
   "effect_text": "Each time you Normal Summon a Normal Monster, gain 300 LP."
  },
  {
   "id": "tin_soldier",
   "name": "Tin Soldier",
   "icon": "graniteheart.png",
   "price": 65,
   "groups": [
    "old_guard",
    "hornet_nest"
   ],
   "effect_text": "Once per turn, if a Level 3 or lower monster you control is destroyed by battle: You can add 1 Level 3 or lower Normal Monster from your Deck to your hand."
  },
  {
   "id": "matching_scarves",
   "name": "Matching Scarves",
   "icon": "TwinBanner.png",
   "price": 65,
   "groups": [
    "old_guard"
   ],
   "effect_text": "Each Normal Monster you control gains 200 ATK for each other monster you control with the same Attribute."
  },
  {
   "id": "old_photograph",
   "name": "Old Photograph",
   "icon": "SunAndMoonDial.png",
   "price": 50,
   "groups": [
    "storybook"
   ],
   "effect_text": "LIGHT Normal Monsters and DARK Normal Monsters you control gain 400 ATK."
  },
  {
   "id": "bookmark",
   "name": "Bookmark",
   "icon": "GoldenCardSleeve.png",
   "price": 80,
   "groups": [
    "storybook"
   ],
   "effect_text": "Once per turn, you can send 1 Normal Monster from your Deck to the GY."
  },
  {
   "id": "bedtime_story",
   "name": "Bedtime Story",
   "icon": "SanctuaryHymn.png",
   "price": 50,
   "groups": [
    "storybook"
   ],
   "effect_text": "Each time a Normal Monster is sent to your GY, gain 300 LP."
  },
  {
   "id": "pressed_flower",
   "name": "Pressed Flower",
   "icon": "Pollinator.png",
   "price": 65,
   "groups": [
    "storybook",
    "beanstalk"
   ],
   "effect_text": "Once per turn, during your End Phase, you can add 1 Level 3 or lower Normal Monster from your GY to your hand."
  },
  {
   "id": "stamp_book",
   "name": "Stamp Book",
   "icon": "UnderdogsEmblem.png",
   "price": 65,
   "groups": [
    "storybook"
   ],
   "effect_text": "While there are Normal Monsters with 3 or more different Attributes in your GY, monsters you control gain 400 ATK."
  },
  {
   "id": "battle_standard",
   "name": "Battle Standard",
   "icon": "BannerOfTheVanguard.png",
   "price": 50,
   "groups": [
    "round_table",
    "little_army"
   ],
   "effect_text": "Warrior monsters you control gain 200 ATK/DEF."
  },
  {
   "id": "anvil",
   "name": "Anvil",
   "icon": "UltimateArmory.png",
   "price": 65,
   "groups": [
    "armory",
    "round_table"
   ],
   "effect_text": "Warrior monsters you control gain 200 ATK for each Equip Card you control (max. 600)."
  },
  {
   "id": "thrown_gauntlet",
   "name": "Thrown Gauntlet",
   "icon": "LoneChampion.png",
   "price": 65,
   "groups": [
    "armory",
    "lone_wolf"
   ],
   "effect_text": "While the only monster you control is a Warrior monster, that monster gains 600 ATK."
  },
  {
   "id": "rift_blade",
   "name": "Rift Blade",
   "icon": "DimensionalRift.png",
   "price": 50,
   "groups": [
    "rift",
    "armory"
   ],
   "effect_text": "Monsters destroyed by battle with Warrior monsters you control are banished."
  },
  {
   "id": "notched_blade",
   "name": "Notched Blade",
   "icon": "CrackedSword.png",
   "price": 50,
   "groups": [
    "lone_wolf",
    "beanstalk"
   ],
   "effect_text": "Each time a Warrior monster you control destroys a monster by battle, that Warrior monster gains 100 ATK (max. 400)."
  },
  {
   "id": "challenge_letter",
   "name": "Challenge Letter",
   "icon": "WarriorsVow.png",
   "price": 50,
   "groups": [
    "lone_wolf",
    "armory"
   ],
   "effect_text": "Once per turn, you can target 1 monster your opponent controls; change that monster to face-up Attack Position."
  },
  {
   "id": "straw_hat",
   "name": "Straw Hat",
   "icon": "StrawDoll.png",
   "price": 65,
   "groups": [
    "rift",
    "dojo"
   ],
   "effect_text": "Each time a Warrior monster you control inflicts battle damage to your opponent, banish the top card of your opponent's Deck."
  },
  {
   "id": "broom",
   "name": "Broom",
   "icon": "Tailwind.png",
   "price": 50,
   "groups": [
    "rift",
    "dojo"
   ],
   "effect_text": "Once per turn, during your Standby Phase: Banish 1 random card from your opponent's GY."
  },
  {
   "id": "signpost",
   "name": "Signpost",
   "icon": "RustedCompass.png",
   "price": 65,
   "groups": [
    "rift",
    "round_table"
   ],
   "effect_text": "Once per turn, during your End Phase, you can add 1 of your banished Warrior monsters to your hand."
  },
  {
   "id": "wooden_sword",
   "name": "Wooden Sword",
   "icon": "warriorblade.png",
   "price": 50,
   "groups": [
    "dojo",
    "round_table"
   ],
   "effect_text": "Warrior monsters you control gain 500 ATK while battling a Defense Position monster."
  },
  {
   "id": "smoke_pellet",
   "name": "Smoke Pellet",
   "icon": "SubstitutionJutsu.png",
   "price": 65,
   "groups": [
    "dojo",
    "jack_in_the_box"
   ],
   "effect_text": "Once per turn, after a Warrior monster you control attacks, you can change that monster to face-down Defense Position."
  },
  {
   "id": "name_tag",
   "name": "Name Tag",
   "icon": "NameChanger.png",
   "price": 65,
   "groups": [
    "manifest",
    "reflection_mirror"
   ],
   "effect_text": "At the start of the Duel: Place 1 monster with your Duel Spirit's name from your Deck on top of your Deck."
  },
  {
   "id": "lantern",
   "name": "Lantern",
   "icon": "GraveLantern.png",
   "price": 50,
   "groups": [
    "manifest",
    "spellbook"
   ],
   "effect_text": "Monsters you control with your Duel Spirit's name gain 300 ATK/DEF."
  },
  {
   "id": "locket",
   "name": "Locket",
   "icon": "EclipseLocket.png",
   "price": 50,
   "groups": [
    "manifest",
    "reflection_mirror"
   ],
   "effect_text": "Each time a monster with your Duel Spirit's name is sent to your GY, inflict 300 damage to your opponent."
  },
  {
   "id": "welcome_mat",
   "name": "Welcome Mat",
   "icon": "NarrowGate.png",
   "price": 50,
   "groups": [
    "manifest",
    "round_table"
   ],
   "effect_text": "Each time you Special Summon a monster, that monster gains 300 ATK until the end of this turn."
  },
  {
   "id": "marching_boots",
   "name": "Marching Boots",
   "icon": "Stampede.png",
   "price": 50,
   "groups": [
    "little_army",
    "breath"
   ],
   "effect_text": "Monsters you control gain 100 ATK for each monster you control."
  },
  {
   "id": "toy_drum",
   "name": "Toy Drum",
   "icon": "RallyingBanner.png",
   "price": 65,
   "groups": [
    "little_army",
    "giant_slayers"
   ],
   "effect_text": "Level 3 or lower monsters you control gain 200 ATK for each other Level 3 or lower monster you control."
  },
  {
   "id": "popcorn_box",
   "name": "Popcorn Box",
   "icon": "BoosterBox.png",
   "price": 80,
   "groups": [
    "little_army",
    "jack_in_the_box"
   ],
   "effect_text": "Once per turn, if a FLIP monster you control is flipped face-up: You can Special Summon 1 Level 3 or lower monster from your hand."
  },
  {
   "id": "keen_eyes",
   "name": "Keen Eyes",
   "icon": "MillenniumEye.png",
   "price": 65,
   "groups": [
    "giant_slayers"
   ],
   "effect_text": "Once per turn, if your opponent activates a Trap Card that targets a Level 3 or lower monster you control: Negate the activation, and if you do, destroy that card."
  },
  {
   "id": "overwhelming_numbers",
   "name": "Overwhelming Numbers",
   "icon": "InsectSwarm.png",
   "price": 65,
   "groups": [
    "giant_slayers"
   ],
   "effect_text": "Level 3 or lower monsters you control lose 200 ATK. Level 3 or lower monsters you control can attack twice in a row."
  },
  {
   "id": "tape_measure",
   "name": "Tape Measure",
   "icon": "Counterweight.png",
   "price": 80,
   "groups": [
    "giant_slayers"
   ],
   "effect_text": "While a Level 3 or lower monster you control battles, that monster gains ATK equal to the Level of your opponent's battling monster x 100."
  },
  {
   "id": "banana_peel",
   "name": "Banana Peel",
   "icon": "Territory.png",
   "price": 65,
   "groups": [
    "giant_slayers"
   ],
   "effect_text": "Once per turn, if your opponent Summons a Level 5 or higher monster: You can change that monster to Defense Position."
  },
  {
   "id": "trophy_tooth",
   "name": "Trophy Tooth",
   "icon": "beastfang.png",
   "price": 65,
   "groups": [
    "giant_slayers",
    "backdraft"
   ],
   "effect_text": "Once per turn, if a monster you control destroys a monster with a higher Level by battle: Draw 1 card."
  },
  {
   "id": "firecracker",
   "name": "Firecracker",
   "icon": "LightningFire.png",
   "price": 65,
   "groups": [
    "hornet_nest"
   ],
   "effect_text": "Once per turn, if your opponent takes effect damage: Inflict 300 damage to your opponent."
  },
  {
   "id": "honey_jar",
   "name": "Honey Jar",
   "icon": "HollowChalice.png",
   "price": 50,
   "groups": [
    "hornet_nest"
   ],
   "effect_text": "Each time a monster you control is destroyed, gain 300 LP."
  },
  {
   "id": "burr",
   "name": "Burr",
   "icon": "shellspikes.png",
   "price": 50,
   "groups": [
    "hornet_nest"
   ],
   "effect_text": "Each time a monster you control is destroyed by battle, the monster that destroyed that monster loses 500 ATK."
  },
  {
   "id": "black_ribbon",
   "name": "Black Ribbon",
   "icon": "VampiricContact.png",
   "price": 50,
   "groups": [
    "hornet_nest"
   ],
   "effect_text": "Monsters you control gain 100 ATK for each monster in your GY."
  },
  {
   "id": "dominoes",
   "name": "Dominoes",
   "icon": "Resupply.png",
   "price": 65,
   "groups": [
    "hornet_nest",
    "manifest"
   ],
   "effect_text": "Once per turn, if a monster you control is destroyed by battle: Monsters you control gain 400 ATK until the end of your next turn."
  },
  {
   "id": "stepladder",
   "name": "Stepladder",
   "icon": "LevelBonus.png",
   "price": 50,
   "groups": [
    "beanstalk",
    "dragonriders"
   ],
   "effect_text": "Once per turn, you can target 1 Level 3 or lower monster you control; that monster's Level becomes 4 until the end of this turn."
  },
  {
   "id": "growth_chart",
   "name": "Growth Chart",
   "icon": "EvolutionTablet.png",
   "price": 80,
   "groups": [
    "beanstalk"
   ],
   "effect_text": "Once per turn, if you Tribute Summon a monster: Draw 1 card."
  },
  {
   "id": "seed_packet",
   "name": "Seed Packet",
   "icon": "LevelOne.png",
   "price": 65,
   "groups": [
    "beanstalk",
    "jack_in_the_box"
   ],
   "effect_text": "At the start of the Duel: Add 1 random Level 2 or lower monster from your Deck to your hand."
  },
  {
   "id": "sunflower",
   "name": "Sunflower",
   "icon": "Photosynthesis.png",
   "price": 50,
   "groups": [
    "beanstalk"
   ],
   "effect_text": "Once per turn, during your Standby Phase: Gain 200 LP for each monster you control."
  },
  {
   "id": "pillow_fort",
   "name": "Pillow Fort",
   "icon": "NocturnalGuard.png",
   "price": 50,
   "groups": [
    "jack_in_the_box"
   ],
   "effect_text": "Defense Position monsters you control gain 500 DEF."
  },
  {
   "id": "sleepover",
   "name": "Sleepover",
   "icon": "DisturbedSleep.png",
   "price": 80,
   "groups": [
    "little_army",
    "jack_in_the_box"
   ],
   "effect_text": "Once per turn, if you Set a monster: You can Special Summon 1 Level 3 or lower monster from your hand in face-down Defense Position."
  },
  {
   "id": "paper_mask",
   "name": "Paper Mask",
   "icon": "DefenseProficiency.png",
   "price": 65,
   "groups": [
    "jack_in_the_box"
   ],
   "effect_text": "The first time each turn that one or more face-down monsters you control would be destroyed by a card effect, they are not destroyed."
  },
  {
   "id": "spring_coil",
   "name": "Spring Coil",
   "icon": "SecondWind.png",
   "price": 50,
   "groups": [
    "jack_in_the_box"
   ],
   "effect_text": "If a monster you control is flipped face-up, except during your opponent's Battle Phase: You can return that monster to the hand."
  },
  {
   "id": "roll_call",
   "name": "Roll Call",
   "icon": "VanguardCall.png",
   "price": 65,
   "groups": [
    "round_table",
    "dragonriders"
   ],
   "effect_text": "At the start of the Duel: Add 1 Level 4 or lower Warrior monster from your Deck to your hand."
  },
  {
   "id": "watering_can",
   "name": "Watering Can",
   "icon": "SpringGrowth.png",
   "price": 65,
   "groups": [
    "little_army",
    "beanstalk"
   ],
   "effect_text": "Once per turn, you can target 1 Level 3 or lower monster you control; that monster gains your choice of 500 ATK or 500 DEF until the end of your opponent's next turn."
  },
  {
   "id": "spare_battery",
   "name": "Spare Battery",
   "icon": "Overcharge.png",
   "price": 50,
   "groups": [
    "conduit",
    "arcana"
   ],
   "effect_text": "At the start of the Duel: Place 2 Spell Counters on your Duel Spirit."
  },
  {
   "id": "candelabra",
   "name": "Candelabra",
   "icon": "RitualIncense.png",
   "price": 50,
   "groups": [
    "conduit",
    "lone_wolf"
   ],
   "effect_text": "Monsters you control gain 200 ATK/DEF for each Spell Counter on them."
  },
  {
   "id": "inlaid_gem",
   "name": "Inlaid Gem",
   "icon": "zombiecrystal.png",
   "price": 80,
   "groups": [
    "conduit",
    "armory"
   ],
   "effect_text": "Each time you activate a Spell Card, place 1 Spell Counter on each Equip Card you control that is equipped to a monster (max. 2). A monster equipped with that Equip Card gains 100 ATK for each Spell Counter on that card."
  },
  {
   "id": "moonlit_basin",
   "name": "Moonlit Basin",
   "icon": "SpellSanctuary.png",
   "price": 80,
   "groups": [
    "conduit",
    "reflection_mirror"
   ],
   "effect_text": "Each time a card you control with a Spell Counter leaves the field, place the Spell Counters that were on that card on your Duel Spirit."
  },
  {
   "id": "ley_line",
   "name": "Ley Line",
   "icon": "SpellCounterEngine.png",
   "price": 100,
   "groups": [
    "conduit",
    "spellbook"
   ],
   "effect_text": "Each time a cost or effect of a card you control removes Spell Counters from your field, you can remove any of those Spell Counters from your Duel Spirit instead, plus 1 additional Spell Counter."
  },
  {
   "id": "midnight_ink",
   "name": "Midnight Ink",
   "icon": "ArcaneResonance.png",
   "price": 50,
   "groups": [
    "arcana"
   ],
   "effect_text": "DARK monsters you control gain 200 ATK/DEF."
  },
  {
   "id": "gilded_scale",
   "name": "Gilded Scale",
   "icon": "dragoncrest.png",
   "price": 50,
   "groups": [
    "breath",
    "spelleater"
   ],
   "effect_text": "Dragon monsters you control gain 200 ATK/DEF."
  },
  {
   "id": "bronze_dragon_whistle",
   "name": "Bronze Dragon Whistle",
   "icon": "HarpiesCall.png",
   "price": 65,
   "groups": [
    "dragonriders",
    "beanstalk"
   ],
   "effect_text": "At the start of the Duel: Add 1 Level 4 or lower Dragon monster from your Deck to your hand."
  },
  {
   "id": "silver_dragon_whistle",
   "name": "Silver Dragon Whistle",
   "icon": "GuardiansCall.png",
   "price": 65,
   "groups": [
    "dragonriders",
    "round_table"
   ],
   "effect_text": "At the start of the Duel: Add 1 Level 5 or 6 Dragon monster from your Deck to your hand."
  },
  {
   "id": "gold_dragon_whistle",
   "name": "Gold Dragon Whistle",
   "icon": "GateCalling.png",
   "price": 65,
   "groups": [
    "breath",
    "manifest"
   ],
   "effect_text": "At the start of the Duel: Add 1 Level 7 or higher Dragon monster from your Deck to your hand."
  },
  {
   "id": "smoke_ring",
   "name": "Smoke Ring",
   "icon": "ScorchingStrikes.png",
   "price": 65,
   "groups": [
    "breath",
    "jack_in_the_box"
   ],
   "effect_text": "Dragon monsters you control that did not attack during your turn cannot be destroyed by battle until your next turn."
  },
  {
   "id": "warm_nest",
   "name": "Warm Nest",
   "icon": "AshenNursery.png",
   "price": 80,
   "groups": [
    "backdraft",
    "hornet_nest"
   ],
   "effect_text": "Once per turn, if a Dragon monster you control is destroyed: You can add 1 Dragon monster with a lower Level from your Deck to your hand."
  },
  {
   "id": "magpie_feather",
   "name": "Magpie Feather",
   "icon": "HarpieFeather.png",
   "price": 80,
   "groups": [
    "spelleater",
    "reflection_mirror"
   ],
   "effect_text": "Spelleater's Rank I effect can also equip Normal Spell Cards your opponent activated, after they resolve."
  },
  {
   "id": "held_breath",
   "name": "Held Breath",
   "icon": "PatientGuardian.png",
   "price": 65,
   "groups": [
    "breath",
    "beanstalk"
   ],
   "effect_text": "If a Dragon monster you control did not attack or use Breath's Rank I effect during your turn, that monster's ATK is doubled for that effect during your next turn."
  },
  {
   "id": "dragons_second_wind",
   "name": "Second Wind",
   "icon": "windplume.png",
   "price": 80,
   "groups": [
    "breath",
    "lone_wolf"
   ],
   "effect_text": "Once per turn, 1 Dragon monster you control can attack during the turn it uses Breath's Rank I effect."
  },
  {
   "id": "searchlight",
   "name": "Searchlight",
   "icon": "TwinEyes.png",
   "price": 65,
   "groups": [
    "breath",
    "dojo"
   ],
   "effect_text": "Once per turn, you can target 1 face-down monster your opponent controls; change that monster to face-up Defense Position. FLIP effects are not activated at this time."
  },
  {
   "id": "scorch_mark",
   "name": "Scorch Mark",
   "icon": "ScorchedHourglass.png",
   "price": 65,
   "groups": [
    "breath",
    "backdraft"
   ],
   "effect_text": "Each time your group's effect destroys a monster, the zone that monster was in cannot be used until the end of your opponent's next turn."
  },
  {
   "id": "chimney",
   "name": "Chimney",
   "icon": "FuneralPyre.png",
   "price": 50,
   "groups": [
    "backdraft",
    "dojo"
   ],
   "effect_text": "Monsters your opponent controls with no Spell/Trap Card behind them lose 400 DEF."
  },
  {
   "id": "fire_blanket",
   "name": "Fire Blanket",
   "icon": "FireExtinguisher.png",
   "price": 65,
   "groups": [
    "backdraft",
    "giant_slayers"
   ],
   "effect_text": "If a Dragon monster you control attacks a monster, your opponent cannot activate the Set card behind that monster until the end of the Damage Step."
  },
  {
   "id": "crosswind",
   "name": "Crosswind",
   "icon": "Typhoon.png",
   "price": 50,
   "groups": [
    "backdraft"
   ],
   "effect_text": "Once per turn, you can target 1 Spell/Trap Card your opponent controls; move that card to another Spell & Trap Zone of theirs."
  },
  {
   "id": "stirrups",
   "name": "Stirrups",
   "icon": "ReturningTide.png",
   "price": 65,
   "groups": [
    "dragonriders",
    "round_table"
   ],
   "effect_text": "Dragonriders' Rank I effect can equip a focus monster whose Level is 1 higher than the Dragon monster's."
  },
  {
   "id": "reins",
   "name": "Reins",
   "icon": "LegendaryShackles.png",
   "price": 50,
   "groups": [
    "dragonriders",
    "armory"
   ],
   "effect_text": "Once per turn, you can target 1 focus monster equipped to a monster you control; equip that card to 1 other Dragon monster you control whose Level is equal to or up to 2 higher than its own."
  },
  {
   "id": "jousting_lance",
   "name": "Jousting Lance",
   "icon": "LancerSpear.png",
   "price": 50,
   "groups": [
    "dragonriders",
    "dojo"
   ],
   "effect_text": "If a Dragon monster you control that is equipped with an Equip Card attacks a Defense Position monster, inflict piercing battle damage to your opponent."
  },
  {
   "id": "two_seat_saddle",
   "name": "Two-Seat Saddle",
   "icon": "KindredBond.png",
   "price": 80,
   "groups": [
    "dragonriders",
    "little_army"
   ],
   "effect_text": "Dragonriders' Rank I effect can equip up to 2 focus monsters to the same Dragon monster, if its Level is equal to or up to 2 higher than their total Levels."
  },
  {
   "id": "aftertaste",
   "name": "Aftertaste",
   "icon": "Wildfire.png",
   "price": 50,
   "groups": [
    "spelleater",
    "breath"
   ],
   "effect_text": "A monster that uses Spelleater's Rank I effect can also use Breath's Rank I effect this turn."
  },
  {
   "id": "midnight_snack",
   "name": "Midnight Snack",
   "icon": "JarOfGreed.png",
   "price": 50,
   "groups": [
    "spelleater",
    "manifest"
   ],
   "effect_text": "Once per Duel, if you Summon a Dragon monster: You can equip 1 Normal Spell Card from your hand to that monster by Spelleater's Rank I effect."
  },
  {
   "id": "deep_gullet",
   "name": "Deep Gullet",
   "icon": "BottomlessDraw.png",
   "price": 65,
   "groups": [
    "spelleater",
    "conduit"
   ],
   "effect_text": "The Spell Counters Spelleater's Rank I effect removes can be from any cards you control and your Duel Spirit."
  },
  {
   "id": "hiccup",
   "name": "Hiccup",
   "icon": "EchoGlass.png",
   "price": 80,
   "groups": [
    "spelleater",
    "reflection_mirror"
   ],
   "effect_text": "Once per turn, if a monster equipped with a Normal Spell Card leaves the field: You can apply that Spell Card's effect."
  }
 ],
 "buffs": [
  {
   "id": "wider_circuit",
   "name": "Wider Circuit",
   "glyph": "add_circle",
   "effect_text": "You have 1 more sigil slot."
  },
  {
   "id": "stand_together",
   "name": "Stand Together",
   "glyph": "group",
   "effect_text": "While you control a monster with your Duel Spirit's name, other focus monsters you control gain 500 ATK."
  },
  {
   "id": "shared_strength",
   "name": "Shared Strength",
   "glyph": "trending_up",
   "effect_text": "Monsters you control with your Duel Spirit's name gain 200 ATK x the total Ranks of your active groups."
  },
  {
   "id": "unbroken",
   "name": "Unbroken",
   "glyph": "shield",
   "effect_text": "The first time per turn a monster you control with your Duel Spirit's name would be destroyed, that monster is not destroyed."
  },
  {
   "id": "loyal_return",
   "name": "Loyal Return",
   "glyph": "replay",
   "effect_text": "Once per Duel, during your End Phase, you can add 1 monster with your Duel Spirit's name from your GY to your hand (a Fusion Monster returns to your Extra Deck instead)."
  },
  {
   "id": "always_ready",
   "name": "Always Ready",
   "glyph": "style",
   "effect_text": "At the start of the Duel: Draw 1 card."
  },
  {
   "id": "lifeline",
   "name": "Lifeline",
   "glyph": "favorite",
   "effect_text": "Once per Duel, if your LP would become 0, your LP become 100 instead."
  },
  {
   "id": "keen_focus",
   "name": "Keen Focus",
   "glyph": "target",
   "effect_text": "Once per turn, if you Summon a focus monster: Gain 500 LP."
  },
  {
   "id": "second_order",
   "name": "Second Order",
   "glyph": "keyboard_double_arrow_right",
   "spirit": "command_knight",
   "effect_text": "Your Duel Spirit's passive effect can Special Summon from your hand or GY instead of only your hand."
  },
  {
   "id": "outnumbered",
   "name": "Outnumbered",
   "glyph": "whatshot",
   "spirit": "command_knight",
   "effect_text": "While your opponent controls more monsters than you do, Warrior monsters you control gain 500 ATK."
  },
  {
   "id": "reserves",
   "name": "Reserves",
   "glyph": "inventory_2",
   "spirit": "command_knight",
   "effect_text": "Once per turn, if a Warrior monster you control is destroyed by battle or card effect: You can Special Summon 1 Level 3 or lower Warrior monster from your Deck."
  },
  {
   "id": "victory_march",
   "name": "Victory March",
   "glyph": "flag",
   "spirit": "command_knight",
   "effect_text": "Once per turn, during your End Phase, if you control 2 or more Warrior monsters: Draw 1 card."
  },
  {
   "id": "true_form",
   "name": "True Form",
   "glyph": "workspace_premium",
   "spirit": "dark_magician",
   "effect_text": "While you control \"Dark Magician\", each of your active groups is 1 Rank higher (max. Rank III)."
  },
  {
   "id": "quick_recall",
   "name": "Quick Recall",
   "glyph": "menu_book",
   "spirit": "dark_magician",
   "effect_text": "Your Duel Spirit's passive effect removes 2 Spell Counters instead of 3."
  },
  {
   "id": "knife_storm",
   "name": "Knife Storm",
   "glyph": "bolt",
   "spirit": "dark_magician",
   "effect_text": "Each time a card is destroyed by your group effects, inflict 400 damage to your opponent."
  },
  {
   "id": "masters_lesson",
   "name": "Master's Lesson",
   "glyph": "emoji_events",
   "spirit": "dark_magician",
   "effect_text": "Level 4 or lower Spellcaster monsters you control gain 100 ATK for each Spell Counter on your Duel Spirit."
  },
  {
   "id": "the_legendary_three",
   "name": "The Legendary Three",
   "glyph": "trophy",
   "spirit": "blue_eyes_white_dragon",
   "effect_text": "Apply these effects, based on the total number of \"Blue-Eyes White Dragon\" in your hand, on your field and in your GY. ● 1 or more: Once per Duel, you can add 1 \"Blue-Eyes White Dragon\" from your Deck to your hand. ● 2 or more: Your opponent cannot target \"Blue-Eyes White Dragon\" you control with card effects. ● 3 or more: Once per Duel, you can destroy all monsters your opponent controls."
  },
  {
   "id": "ultimate_fusion",
   "name": "Ultimate Fusion",
   "glyph": "auto_awesome",
   "spirit": "blue_eyes_white_dragon",
   "effect_text": "Once per Duel, you can shuffle 3 \"Blue-Eyes White Dragon\" from your hand, field and/or GY into your Deck; Fusion Summon 1 \"Blue-Eyes Ultimate Dragon\" from your Extra Deck."
  },
  {
   "id": "caged_fury",
   "name": "Caged Fury",
   "glyph": "local_fire_department",
   "spirit": "blue_eyes_white_dragon",
   "effect_text": "When you use Breath's Rank I effect, you can also reveal \"Blue-Eyes White Dragon\" in your hand to use their ATK as if you controlled them. You cannot Summon the revealed monsters this turn."
  },
  {
   "id": "hatchery",
   "name": "Hatchery",
   "glyph": "flare",
   "spirit": "red_eyes_black_dragon",
   "effect_text": "At the start of the Duel: Add 1 \"Black Dragon's Chick\" from your Deck to your hand."
  },
  {
   "id": "last_ember",
   "name": "Last Ember",
   "glyph": "whatshot",
   "spirit": "red_eyes_black_dragon",
   "effect_text": "Once per turn, if a Dragon monster you control is destroyed: You can inflict damage to your opponent equal to half its original ATK."
  },
  {
   "id": "hidden_potential",
   "name": "Hidden Potential",
   "glyph": "trending_up",
   "spirit": "red_eyes_black_dragon",
   "effect_text": "Each time a \"Red-Eyes Black Dragon\" you control is destroyed, \"Red-Eyes Black Dragon\" you Summon for the rest of this Duel gain 500 ATK."
  },
  {
   "id": "born_to_ride",
   "name": "Born to Ride",
   "glyph": "layers",
   "spirit": "gaia_the_dragon_champion",
   "effect_text": "Dragonriders' Rank I effect can equip Level 5 or higher Warrior monsters to Dragon monsters of any Level."
  },
  {
   "id": "spiral_charge",
   "name": "Spiral Charge",
   "glyph": "swords",
   "spirit": "gaia_the_dragon_champion",
   "effect_text": "Once per turn, if \"Gaia the Dragon Champion\" you control, or a Dragon monster you control equipped with a Warrior monster, destroys a Defense Position monster by battle: That monster can attack once again in a row."
  },
  {
   "id": "leap_clear",
   "name": "Leap Clear",
   "glyph": "north_east",
   "spirit": "gaia_the_dragon_champion",
   "effect_text": "If a Dragon monster you control equipped with a focus monster by Dragonriders would be destroyed, you can send that focus monster to the GY instead."
  },
  {
   "id": "feeding_time",
   "name": "Feeding Time",
   "glyph": "science",
   "spirit": "curse_of_dragon",
   "effect_text": "If you Tribute Summon a Dragon monster by removing Spell Counters from your Duel Spirit: You can equip 1 Normal Spell Card from your GY to that monster by Spelleater's Rank I effect."
  },
  {
   "id": "second_stomach",
   "name": "Second Stomach",
   "glyph": "add_circle",
   "spirit": "curse_of_dragon",
   "effect_text": "Spelleater's Rank I effect can equip up to 2 Normal Spell Cards to each Dragon monster."
  },
  {
   "id": "never_full",
   "name": "Never Full",
   "glyph": "sync",
   "spirit": "curse_of_dragon",
   "effect_text": "Once per Duel, when you apply a Spell Card's effect with Spelleater's Rank I effect, you can keep that card equipped instead of sending it to the GY."
  },
  {
   "id": "fast_learner",
   "name": "Fast Learner",
   "glyph": "menu_book",
   "spirit": "baby_dragon",
   "effect_text": "Your Duel Spirit's passive effect can be used for the Tribute Summon of any monster instead of only a Normal Monster."
  },
  {
   "id": "a_thousand_years",
   "name": "A Thousand Years",
   "glyph": "hourglass_top",
   "spirit": "baby_dragon",
   "effect_text": "Once per Duel, you can send 1 \"Baby Dragon\" and 1 \"Time Wizard\" from your hand and/or field to the GY; Special Summon 1 Level 7 or higher monster from your hand, Deck or Extra Deck."
  },
  {
   "id": "big_sibling",
   "name": "Big Sibling",
   "glyph": "group",
   "spirit": "baby_dragon",
   "effect_text": "Once per turn, if a Level 3 or lower monster you control is destroyed: You can Special Summon 1 Level 5 or higher Normal Monster from your hand."
  },
  {
   "id": "baby_steps",
   "name": "Baby Steps",
   "glyph": "shield",
   "spirit": "baby_dragon",
   "effect_text": "The first time each turn a Level 3 or lower monster you control would be destroyed by battle, that monster is not destroyed."
  }
 ]
};
