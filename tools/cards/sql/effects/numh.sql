-- Declarative effects for the opponent cards first printed in Number Hunters (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/numh.sql
-- Re-running is safe: each statement overwrites the card's effects.

UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"choose":[{"name":"target","prompt":"Choose an Insect monster to equip","filter":{"zone":["monster"],"face_up":true,"race":"insect"},"min":1}],"operation":[{"op":"equip","atk":700,"def":0}]}]' WHERE id = 3492538; -- Insect Armor with Laser Cannon
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"choose":[{"name":"monster","prompt":"Choose Chakra in your hand","filter":{"zone":["hand"],"controller":"you","ids":[65393205]},"min":1}],"operation":[{"op":"ritual_summon"}]}]' WHERE id = 39399168; -- Resurrection of Chakra
