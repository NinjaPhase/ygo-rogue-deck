-- Declarative effects for the opponent cards first printed in Tournament Pack 7 (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/tp7.sql
-- Re-running is safe: each statement overwrites the card's effects.

UPDATE cards SET effects = '[{"trigger":{"on":"after_damage_calc"},"operation":[{"op":"banish","what":{"select":"trigger_card"}},{"op":"banish","what":{"select":"this"}}]}]' WHERE id = 37043180; -- D.D. Warrior
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"choose":[{"name":"monster","prompt":"Choose Fortress Whale in your hand","filter":{"zone":["hand"],"controller":"you","ids":[62337487]},"min":1}],"operation":[{"op":"ritual_summon"}]}]' WHERE id = 77454922; -- Fortress Whale's Oath
-- A face-down monster has no Type: only face-up Warriors.
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"condition":[{"if":"count","filter":{"zone":["monster"],"race":"warrior","face_up":true},"min":1}],"operation":[{"op":"destroy","what":{"select":"all","filter":{"zone":["monster"],"race":"warrior","face_up":true}}}]}]' WHERE id = 90873992; -- Warrior Elimination
