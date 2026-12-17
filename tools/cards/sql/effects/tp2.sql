-- Declarative effects for Tournament Pack: 2nd Season (see core/src/effects.rs).
-- Import the set first:
--   python tools/cards/import_set.py "Tournament Pack: 2nd Season" --code TP2 --source yugipedia \
--       --image TP2-BoosterNA.png --price 100 --pack-size 3 --released 2002-10-01
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/tp2.sql
-- Re-running is safe: each statement overwrites the card's effects.
-- The 19 Normal Monsters and the Ritual Monsters Dokurorider and Skull
-- Guardian have no effects.

-- A 3-card pack: 2 Commons (no Short Prints in this set) and a Rare or better.
UPDATE sets SET short_print_chance = 0,
    rare_odds = '{"rare":75,"super":16,"ultra":8}' WHERE code = 'TP2';

UPDATE cards SET effects = '[{"trigger":{"on":"flip"},"operation":[{"op":"discard","what":{"select":"all","filter":{"zone":["hand"],"controller":"any"}}},{"op":"draw","count":5,"to":"any"}]}]' WHERE id = 33508719; -- Morphing Jar
UPDATE cards SET effects = '[{"trigger":{"on":"summoned"},"choose":[{"name":"target","prompt":"Choose a face-up Dragon monster to destroy","filter":{"zone":["monster"],"face_up":true,"race":"dragon"},"min":1}],"operation":[{"op":"destroy","what":{"select":"targets"}}]}]' WHERE id = 28563545; -- Dragon Seeker
UPDATE cards SET effects = '[{"trigger":{"on":"passive"},"statics":[{"static":"fusion_substitute"}]}]' WHERE id = 30451366; -- Mystical Sheep #1
UPDATE cards SET effects = '[{"trigger":{"on":"fusion"},"materials":[{"ids":[38942059]},{"ids":[16899564]}]}]' WHERE id = 56413937; -- Warrior of Tradition

UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"player_target":true,"operation":[{"op":"recover","to":"you","amount":800}]}]' WHERE id = 47852924; -- Soul of the Pure
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"condition":[{"if":"count","filter":{"zone":["monster"],"face_up":true,"race":"fiend"},"min":1}],"operation":[{"op":"destroy","what":{"select":"all","filter":{"zone":["monster"],"face_up":true,"race":"fiend"}}}]}]' WHERE id = 26725158; -- Exile of the Wicked

-- Rituals.
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"choose":[{"name":"monster","prompt":"Choose Dokurorider in your hand","filter":{"zone":["hand"],"controller":"you","ids":[99721536]},"min":1}],"operation":[{"op":"ritual_summon"}]}]' WHERE id = 31066283; -- Revival of Dokurorider
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"choose":[{"name":"monster","prompt":"Choose Skull Guardian in your hand","filter":{"zone":["hand"],"controller":"you","ids":[3627449]},"min":1}],"operation":[{"op":"ritual_summon"}]}]' WHERE id = 43694075; -- Novox's Prayer

-- Answers the opponent's Monster Reborn: its effect is negated.
UPDATE cards SET effects = '[{"trigger":{"on":"opponent_activates"},"condition":[{"if":"chain_last_activation","filter":{"ids":[83764718]}}],"operation":[{"op":"negate"}]}]' WHERE id = 16970158; -- Call of the Grave
