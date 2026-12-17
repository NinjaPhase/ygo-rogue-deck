-- Declarative effects for the opponent cards first printed in Starter Deck 2006 (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/ysd.sql
-- Re-running is safe: each statement overwrites the card's effects.

UPDATE cards SET effects = '[{"trigger":{"on":"flip"},"operation":[{"op":"draw","count":1}]}]' WHERE id = 60694662; -- Skelengel
