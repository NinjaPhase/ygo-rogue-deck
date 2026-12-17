-- Declarative effects for the shop-pack cards first printed in Duelist League Series 9 participation card (see core/src/effects.rs).
-- A partial set: import its cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/dl9.sql
-- Re-running is safe: each statement overwrites the card's effects.
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"condition":[{"if":"count","filter":{"zone":["monster"],"race":"spellcaster","face_up":true},"min":1}],"operation":[{"op":"destroy","what":{"select":"all","filter":{"zone":["monster"],"race":"spellcaster","face_up":true}}}]}]' WHERE id = 90330453; -- Last Day of Witch
