-- Declarative effects for Tournament Pack: 1st Season (see core/src/effects.rs).
-- Import the set first:
--   python tools/cards/import_set.py "Tournament Pack: 1st Season" --code TP1 --source yugipedia \
--       --image TP1-BoosterNA.png --price 100 --pack-size 3 --released 2002-09-01
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/tp1.sql
-- Re-running is safe: each statement overwrites the card's effects.
-- The 18 Normal Monsters have no effects.

-- A 3-card pack: 2 Commons (no Short Prints in this set) and a Rare or better.
UPDATE sets SET short_print_chance = 0,
    rare_odds = '{"rare":75,"super":16,"ultra":8}' WHERE code = 'TP1';

-- Life Points.
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"player_target":true,"operation":[{"op":"recover","to":"you","amount":400}]}]' WHERE id = 20871001; -- Blue Medicine
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"player_target":true,"operation":[{"op":"damage","to":"opponent","amount":300}]}]' WHERE id = 56260110; -- Raimei

-- Attribute equips: +400 ATK, -200 DEF.
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"choose":[{"name":"target","prompt":"Choose a face-up LIGHT monster to equip","filter":{"zone":["monster"],"face_up":true,"attribute":"light"},"min":1}],"operation":[{"op":"equip","atk":400,"def":-200}]}]' WHERE id = 39897277; -- Elf's Light
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"choose":[{"name":"target","prompt":"Choose a face-up WATER monster to equip","filter":{"zone":["monster"],"face_up":true,"attribute":"water"},"min":1}],"operation":[{"op":"equip","atk":400,"def":-200}]}]' WHERE id = 2370081; -- Steel Shell
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"choose":[{"name":"target","prompt":"Choose a face-up FIRE monster to equip","filter":{"zone":["monster"],"face_up":true,"attribute":"fire"},"min":1}],"operation":[{"op":"equip","atk":400,"def":-200}]}]' WHERE id = 18937875; -- Burning Spear
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"choose":[{"name":"target","prompt":"Choose a face-up WIND monster to equip","filter":{"zone":["monster"],"face_up":true,"attribute":"wind"},"min":1}],"operation":[{"op":"equip","atk":400,"def":-200}]}]' WHERE id = 55321970; -- Gust Fan

-- Fusion substitutes.
UPDATE cards SET effects = '[{"trigger":{"on":"passive"},"statics":[{"static":"fusion_substitute"}]}]' WHERE id = 53493204; -- Goddess with the Third Eye
UPDATE cards SET effects = '[{"trigger":{"on":"passive"},"statics":[{"static":"fusion_substitute"}]}]' WHERE id = 99426834; -- Beastking of the Swamps
UPDATE cards SET effects = '[{"trigger":{"on":"passive"},"statics":[{"static":"fusion_substitute"}]}]' WHERE id = 50259460; -- Versago the Destroyer

-- White Hole: chained to the opponent's Dark Hole, it spares your monsters.
UPDATE cards SET effects = '[{"trigger":{"on":"opponent_activates"},"condition":[{"if":"chain_last_activation","filter":{"ids":[53129443]}}],"operation":[{"op":"spare_monsters"}]}]' WHERE id = 43487744; -- White Hole

-- Patrol Robo: in your Standby Phase, look at 1 of the opponent's Set cards.
UPDATE cards SET effects = '[{"trigger":{"on":"standby"},"optional":true,"choose":[{"name":"target","prompt":"Choose a Set card of your opponent''s to look at","filter":{"zone":["monster","spell_trap","field"],"controller":"opponent","face_up":false},"min":1}],"operation":[{"op":"reveal","what":{"select":"targets"}}]}]' WHERE id = 76775123; -- Patrol Robo

-- Wodan the Resident of the Forest: +100 ATK/DEF per face-up Plant.
UPDATE cards SET effects = '[{"trigger":{"on":"passive"},"statics":[{"static":"boost","this":true,"atk":100,"def":100,"per":{"zone":["monster"],"face_up":true,"race":"plant"}}]}]' WHERE id = 42883273; -- Wodan the Resident of the Forest

-- Cockroach Knight: back to the top of the Deck from the GY.
UPDATE cards SET effects = '[{"trigger":{"on":"sent_to_grave"},"operation":[{"op":"to_deck","what":{"select":"this"}}]}]' WHERE id = 33413638; -- Cockroach Knight
