-- Declarative effects for the Vol. 1 spells and traps (see core/src/effects.rs).
-- Apply once:  python tools/cards/apply_sql.py tools/cards/sql/effects/vol1.sql
-- Re-running is safe: each statement overwrites the card's effects.

-- Race-restricted equips: +300 ATK/DEF to a face-up monster of that race.
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"choose":[{"name":"target","prompt":"Choose a face-up Zombie monster to equip","filter":{"zone":["monster"],"face_up":true,"race":"zombie"},"min":1}],"operation":[{"op":"equip","atk":300,"def":300}]}]' WHERE id = 15052462; -- Violet Crystal
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"choose":[{"name":"target","prompt":"Choose a face-up Beast monster to equip","filter":{"zone":["monster"],"face_up":true,"race":"beast"},"min":1}],"operation":[{"op":"equip","atk":300,"def":300}]}]' WHERE id = 46009906; -- Beast Fangs
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"choose":[{"name":"target","prompt":"Choose a face-up Warrior monster to equip","filter":{"zone":["monster"],"face_up":true,"race":"warrior"},"min":1}],"operation":[{"op":"equip","atk":300,"def":300}]}]' WHERE id = 61854111; -- Legendary Sword
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"choose":[{"name":"target","prompt":"Choose a face-up Aqua monster to equip","filter":{"zone":["monster"],"face_up":true,"race":"aqua"},"min":1}],"operation":[{"op":"equip","atk":300,"def":300}]}]' WHERE id = 77027445; -- Power of Kaishin
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"choose":[{"name":"target","prompt":"Choose a face-up Spellcaster monster to equip","filter":{"zone":["monster"],"face_up":true,"race":"spellcaster"},"min":1}],"operation":[{"op":"equip","atk":300,"def":300}]}]' WHERE id = 91595718; -- Book of Secret Arts

-- Life point effects.
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"player_target":true,"operation":[{"op":"recover","to":"you","amount":500}]}]' WHERE id = 38199696; -- Red Medicine
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"player_target":true,"operation":[{"op":"damage","to":"opponent","amount":200}]}]' WHERE id = 76103675; -- Sparks

-- Destruction.
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"operation":[{"op":"destroy","what":{"select":"all","filter":{"zone":["monster"]}}}]}]' WHERE id = 53129443; -- Dark Hole
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"operation":[{"op":"destroy","what":{"select":"lowest_atk","filter":{"zone":["monster"],"controller":"opponent"}}}]}]' WHERE id = 66788016; -- Fissure

-- Trap: respond to the opponent's summon of a 1000+ ATK monster.
UPDATE cards SET effects = '[{"trigger":{"on":"opponent_summon"},"condition":[{"if":"trigger_card","filter":{"atk_min":1000}}],"operation":[{"op":"destroy","what":{"select":"trigger_card"}}]}]' WHERE id = 4206964; -- Trap Hole
