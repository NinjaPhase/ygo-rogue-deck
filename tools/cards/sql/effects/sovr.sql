-- Declarative effects for the shop-pack cards first printed in Stardust Overdrive (see core/src/effects.rs).
-- A partial set: import its cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/sovr.sql
-- Re-running is safe: each statement overwrites the card's effects.
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"choose":[{"name":"target","prompt":"Choose a face-up LIGHT monster to equip","filter":{"zone":["monster"],"face_up":true,"attribute":"light"},"min":1}],"operation":[{"op":"equip","atk":700,"def":0}]}]' WHERE id = 82878489; -- Shine Palace
