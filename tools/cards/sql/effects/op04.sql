-- Declarative effects for the opponent cards first printed in OTS Tournament Pack 4 (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/op04.sql
-- Re-running is safe: each statement overwrites the card's effects.

UPDATE cards SET effects = '[{"trigger":{"on":"fusion"},"materials":[{"ids":[93343894]},{"ids":[94022093]}]}]' WHERE id = 29929832; -- Marine Beast
