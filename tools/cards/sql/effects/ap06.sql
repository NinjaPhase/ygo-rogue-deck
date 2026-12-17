-- Declarative effects for the opponent cards first printed in Astral Pack Six (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/ap06.sql
-- Re-running is safe: each statement overwrites the card's effects.

UPDATE cards SET effects = '[{"trigger":{"on":"fusion"},"materials":[{"ids":[71746462]},{"ids":[65623423]},{"ids":[17968114]}]}]' WHERE id = 80727036; -- Man-Eating Black Shark
