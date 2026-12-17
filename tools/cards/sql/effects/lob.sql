-- Declarative effects for Legend of Blue Eyes White Dragon (see core/src/effects.rs).
-- Apply after importing the set:  python tools/cards/apply_sql.py tools/cards/sql/effects/lob.sql
-- Re-running is safe: each statement overwrites the card's effects.

-- Race-restricted equips: +300 ATK/DEF to a face-up monster of that race.
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"choose":[{"name":"target","prompt":"Choose a face-up Fiend monster to equip","filter":{"zone":["monster"],"face_up":true,"race":"fiend"},"min":1}],"operation":[{"op":"equip","atk":300,"def":300}]}]' WHERE id = 4614116; -- Dark Energy
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"choose":[{"name":"target","prompt":"Choose a face-up Insect monster to equip","filter":{"zone":["monster"],"face_up":true,"race":"insect"},"min":1}],"operation":[{"op":"equip","atk":300,"def":300}]}]' WHERE id = 77007920; -- Laser Cannon Armor
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"choose":[{"name":"target","prompt":"Choose a face-up Plant monster to equip","filter":{"zone":["monster"],"face_up":true,"race":"plant"},"min":1}],"operation":[{"op":"equip","atk":300,"def":300}]}]' WHERE id = 39774685; -- Vile Germs
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"choose":[{"name":"target","prompt":"Choose a face-up Fairy monster to equip","filter":{"zone":["monster"],"face_up":true,"race":"fairy"},"min":1}],"operation":[{"op":"equip","atk":300,"def":300}]}]' WHERE id = 1557499; -- Silver Bow and Arrow
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"choose":[{"name":"target","prompt":"Choose a face-up Dragon monster to equip","filter":{"zone":["monster"],"face_up":true,"race":"dragon"},"min":1}],"operation":[{"op":"equip","atk":300,"def":300}]}]' WHERE id = 1435851; -- Dragon Treasure
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"choose":[{"name":"target","prompt":"Choose a face-up Thunder monster to equip","filter":{"zone":["monster"],"face_up":true,"race":"thunder"},"min":1}],"operation":[{"op":"equip","atk":300,"def":300}]}]' WHERE id = 37820550; -- Electro-Whip
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"choose":[{"name":"target","prompt":"Choose a face-up Beast-Warrior monster to equip","filter":{"zone":["monster"],"face_up":true,"race":"beast-warrior"},"min":1}],"operation":[{"op":"equip","atk":300,"def":300}]}]' WHERE id = 36607978; -- Mystical Moon
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"choose":[{"name":"target","prompt":"Choose a face-up Machine monster to equip","filter":{"zone":["monster"],"face_up":true,"race":"machine"},"min":1}],"operation":[{"op":"equip","atk":300,"def":300}]}]' WHERE id = 25769732; -- Machine Conversion Factory
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"choose":[{"name":"target","prompt":"Choose a face-up Dinosaur monster to equip","filter":{"zone":["monster"],"face_up":true,"race":"dinosaur"},"min":1}],"operation":[{"op":"equip","atk":300,"def":300}]}]' WHERE id = 51267887; -- Raise Body Heat
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"choose":[{"name":"target","prompt":"Choose a face-up Winged monster to equip","filter":{"zone":["monster"],"face_up":true,"race":"winged"},"min":1}],"operation":[{"op":"equip","atk":300,"def":300}]}]' WHERE id = 98252586; -- Follow Wind

-- Burn and life point gain.
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"player_target":true,"operation":[{"op":"damage","to":"opponent","amount":500}]}]' WHERE id = 46130346; -- Hinotama
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"player_target":true,"operation":[{"op":"damage","to":"opponent","amount":600}]}]' WHERE id = 73134081; -- Final Flame
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"player_target":true,"operation":[{"op":"recover","to":"you","amount":600}]}]' WHERE id = 11868825; -- Goblin's Secret Remedy

-- Raigeki and Pot of Greed.
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"operation":[{"op":"destroy","what":{"select":"all","filter":{"zone":["monster"],"controller":"opponent"}}}]}]' WHERE id = 12580477; -- Raigeki
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"player_target":true,"operation":[{"op":"draw","count":2}]}]' WHERE id = 55144522; -- Pot of Greed

-- Field Spells: stay in the field zone, boosting (or weakening) races on both sides.
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"operation":[{"op":"field_boost","races":["insect","beast","plant","beast-warrior"],"atk":200,"def":200}]}]' WHERE id = 87430998; -- Forest
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"operation":[{"op":"field_boost","races":["dinosaur","zombie","rock"],"atk":200,"def":200}]}]' WHERE id = 23424603; -- Wasteland
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"operation":[{"op":"field_boost","races":["dragon","winged","thunder"],"atk":200,"def":200}]}]' WHERE id = 50913601; -- Mountain
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"operation":[{"op":"field_boost","races":["warrior","beast-warrior"],"atk":200,"def":200}]}]' WHERE id = 86318356; -- Sogen
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"operation":[{"op":"field_boost","races":["fish","sea serpent","thunder","aqua"],"atk":200,"def":200},{"op":"field_boost","races":["machine","pyro"],"atk":-200,"def":-200}]}]' WHERE id = 22702055; -- Umi
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"operation":[{"op":"field_boost","races":["fiend","spellcaster"],"atk":200,"def":200},{"op":"field_boost","races":["fairy"],"atk":-200,"def":-200}]}]' WHERE id = 59197169; -- Yami

-- Targeted spells.
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"choose":[{"name":"target","prompt":"Choose an opponent''s Defense Position monster","filter":{"zone":["monster"],"controller":"opponent","position":"defense"},"min":1}],"operation":[{"op":"change_position","what":{"select":"targets"},"to":"attack"}]}]' WHERE id = 63102017; -- Stop Defense
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"choose":[{"name":"target","prompt":"Choose a face-up Trap","filter":{"zone":["spell_trap"],"face_up":true,"kind":"trap"},"min":1}],"operation":[{"op":"destroy","what":{"select":"targets"}}]}]' WHERE id = 51482758; -- Remove Trap
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"choose":[{"name":"target","prompt":"Choose a monster in either GY","filter":{"zone":["grave"],"kind":"monster","summonable":true},"min":1}],"operation":[{"op":"special_summon","what":{"select":"targets"}}]}]' WHERE id = 83764718; -- Monster Reborn
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"choose":[{"name":"target","prompt":"Choose up to 2 monsters in your opponent''s GY","filter":{"zone":["grave"],"controller":"opponent","kind":"monster","sp_elim":false},"min":1,"max":2}],"operation":[{"op":"banish","what":{"select":"targets"}}]}]' WHERE id = 82542267; -- Gravedigger Ghoul

-- Lasting spells and traps.
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"operation":[{"op":"flip","what":{"select":"all","filter":{"zone":["monster"],"controller":"opponent","face_up":false}}}],"statics":[{"static":"no_attack","controller":"opponent"}],"lasts":{"end_phases":3,"of":"opponent"}}]' WHERE id = 72302403; -- Swords of Revealing Light
UPDATE cards SET effects = '[{"trigger":{"on":"quick"},"statics":[{"static":"lock_position","filter":{"race":"dragon","face_up":true},"to":"defense"}]}]' WHERE id = 50045299; -- Dragon Capture Jar

-- Traps.
UPDATE cards SET effects = '[{"trigger":{"on":"opponent_summon"},"condition":[{"if":"trigger_card","filter":{"atk_min":1000,"special_summoned":false}}],"operation":[{"op":"destroy","what":{"select":"trigger_card"}}]}]' WHERE id = 4206964; -- Trap Hole
UPDATE cards SET effects = '[{"trigger":{"on":"quick"},"choose":[{"name":"mine","prompt":"Choose 2 of your monsters to destroy","filter":{"zone":["monster"],"controller":"you"},"min":2},{"name":"theirs","prompt":"Choose 1 of your opponent''s monsters to destroy","filter":{"zone":["monster"],"controller":"opponent"},"min":1}],"operation":[{"op":"destroy","what":{"select":"chosen","name":"mine"}},{"op":"destroy","what":{"select":"chosen","name":"theirs"}}]}]' WHERE id = 83887306; -- Two-Pronged Attack

-- Flip effects. Armed Ninja and Reaper can pick a set card: the wrong kind is revealed and stays.
UPDATE cards SET effects = '[{"trigger":{"on":"flip"},"choose":[{"name":"target","prompt":"Choose a monster to destroy","filter":{"zone":["monster"]},"min":1}],"operation":[{"op":"destroy","what":{"select":"targets"}}]}]' WHERE id = 54652250; -- Man-Eater Bug
UPDATE cards SET effects = '[{"trigger":{"on":"flip"},"choose":[{"name":"target","prompt":"Choose a monster to return to the hand","filter":{"zone":["monster"]},"min":1}],"operation":[{"op":"return_to_hand","what":{"select":"targets"}}]}]' WHERE id = 7089711; -- Hane-Hane
UPDATE cards SET effects = '[{"trigger":{"on":"flip"},"choose":[{"name":"target","prompt":"Choose a Spell to destroy","filter":{"zone":["spell_trap","field"]},"min":1}],"operation":[{"op":"destroy","what":{"select":"targets"},"only":{"kind":"spell"}}]}]' WHERE id = 9076207; -- Armed Ninja
UPDATE cards SET effects = '[{"trigger":{"on":"flip"},"choose":[{"name":"target","prompt":"Choose a face-up Trap, or a Set Spell/Trap, to destroy if it is a Trap","filter":{"zone":["spell_trap"],"any_of":[{"kind":"trap"},{"face_up":false}]},"min":1}],"operation":[{"op":"destroy","what":{"select":"targets"},"only":{"kind":"trap"}}]}]' WHERE id = 33066139; -- Reaper of the Cards

-- Fusion: Polymerization and each Fusion Monster's materials.
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"operation":[{"op":"fusion_summon"}]}]' WHERE id = 24094653; -- Polymerization
UPDATE cards SET effects = '[{"trigger":{"on":"fusion"},"materials":[{"ids":[38142739]},{"ids":[83464209]}]}]' WHERE id = 1641882; -- Fusionist
UPDATE cards SET effects = '[{"trigger":{"on":"fusion"},"materials":[{"ids":[29172562]},{"ids":[55444629]}]}]' WHERE id = 9293977; -- Metal Dragon
UPDATE cards SET effects = '[{"trigger":{"on":"fusion"},"materials":[{"ids":[53293545]},{"ids":[75356564]}]}]' WHERE id = 17881964; -- Darkfire Dragon
UPDATE cards SET effects = '[{"trigger":{"on":"fusion"},"materials":[{"ids":[36121917]},{"ids":[96851799]}]}]' WHERE id = 37421579; -- Charubin the Fire Knight
UPDATE cards SET effects = '[{"trigger":{"on":"fusion"},"materials":[{"ids":[34460851]},{"ids":[44287299]}]}]' WHERE id = 45231177; -- Flame Swordsman
UPDATE cards SET effects = '[{"trigger":{"on":"fusion"},"materials":[{"ids":[56342351]},{"ids":[92731455]}]}]' WHERE id = 54541900; -- Karbonala Warrior
UPDATE cards SET effects = '[{"trigger":{"on":"fusion"},"materials":[{"ids":[32274490]},{"ids":[40826495]}]}]' WHERE id = 58528964; -- Flame Ghost
UPDATE cards SET effects = '[{"trigger":{"on":"fusion"},"materials":[{"ids":[6368038]},{"ids":[28279543]}]}]' WHERE id = 66889139; -- Gaia the Dragon Champion
UPDATE cards SET effects = '[{"trigger":{"on":"fusion"},"materials":[{"ids":[53153481]},{"ids":[33064647]}]}]' WHERE id = 70681994; -- Dragoness the Wicked Knight
UPDATE cards SET effects = '[{"trigger":{"on":"fusion"},"materials":[{"ids":[90357090]},{"ids":[43500484]}]}]' WHERE id = 95952802; -- Flower Wolf

-- Exodia: all five pieces in hand wins the duel.
UPDATE cards SET effects = '[{"trigger":{"on":"in_hand"},"condition":[{"if":"hand_has","cards":[33396948,8124921,44519536,70903634,7902349]}],"operation":[{"op":"win"}]}]' WHERE id = 33396948; -- Exodia the Forbidden One

-- Pack odds for LOB: 1 in 6 common slots is a Short Print; the rare slot is
-- Rare 75, Super 16, Ultra 8, Secret 1 (weights). apply_sql.py adds the
-- columns to older databases.
UPDATE sets SET short_print_chance = 1.0 / 6.0,
    rare_odds = '{"rare":75,"super":16,"ultra":8,"secret":1}' WHERE code = 'LOB';
