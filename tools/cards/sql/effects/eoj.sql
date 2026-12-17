-- Declarative effects for the shop-pack cards first printed in Enemy of Justice (see core/src/effects.rs).
-- A partial set: import its cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/eoj.sql
-- Re-running is safe: each statement overwrites the card's effects.
UPDATE cards SET effects = '[{"trigger":{"on":"passive"},"statics":[{"static":"unattackable","filter":{"zone":["monster"],"controller":"you","face_up":true,"race":"thunder"}}]}]' WHERE id = 55401221; -- Batteryman D
