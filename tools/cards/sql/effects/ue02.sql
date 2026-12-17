-- Declarative effects for the opponent cards first printed in Ultimate Edition 2 (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/ue02.sql
-- Re-running is safe: each statement overwrites the card's effects.

UPDATE cards SET effects = '[{"trigger":{"on":"fusion"},"materials":[{"ids":[5405694]},{"ids":[23995346]}]},{"trigger":{"on":"passive"},"statics":[{"static":"boost","this":true,"atk":500,"per":{"zone":["monster"],"controller":"you","face_up":true,"race":"dragon"}}]}]' WHERE id = 62873545; -- Dragon Master Knight
