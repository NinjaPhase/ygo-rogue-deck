-- Declarative effects for the opponent cards first printed in Shonen Jump Championship 2006 Prize Card (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/sjc.sql
-- Re-running is safe: each statement overwrites the card's effects.

UPDATE cards SET effects = '[{"trigger":{"on":"quick"},"choose":[{"name":"target","prompt":"Choose a face-up monster to halve its original ATK","filter":{"zone":["monster"],"face_up":true},"min":1}],"operation":[{"op":"halve_base_atk","what":{"select":"targets"},"until_end":true}]}]' WHERE id = 55713623; -- Shrink
