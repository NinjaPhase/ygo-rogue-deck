-- Declarative effects for the opponent cards first printed in Astral Pack Seven (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/ap07.sql
-- Re-running is safe: each statement overwrites the card's effects.

UPDATE cards SET effects = '[{"trigger":{"on":"fusion"},"materials":[{"ids":[99510761]},{"ids":[28450915]}]}]' WHERE id = 72869010; -- Soul Hunter
