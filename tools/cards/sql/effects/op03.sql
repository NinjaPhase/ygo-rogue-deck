-- Declarative effects for the opponent cards first printed in OTS Tournament Pack 3 (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/op03.sql
-- Re-running is safe: each statement overwrites the card's effects.

UPDATE cards SET effects = '[{"trigger":{"on":"fusion"},"materials":[{"ids":[1641882]},{"ids":[75376965]}]}]' WHERE id = 80516007; -- Rare Fish
