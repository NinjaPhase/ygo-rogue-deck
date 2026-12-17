-- Declarative effects for the opponent cards first printed in Strike of Neos (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/ston.sql
-- Re-running is safe: each statement overwrites the card's effects.

UPDATE cards SET effects = '[{"trigger":{"on":"ignition"},"from":"hand","choose":[{"name":"target","prompt":"Choose an opponent''s Machine or Dragon monster to take control of","filter":{"zone":["monster"],"controller":"opponent","face_up":true,"any_of":[{"race":"machine"},{"race":"dragon"}]},"min":1}],"cost":[{"op":"discard","what":{"select":"this"}}],"operation":[{"op":"take_control","what":{"select":"targets"},"until_end":true}]}]' WHERE id = 24725825; -- Electric Virus
