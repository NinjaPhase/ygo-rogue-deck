-- Declarative effects for the shop-pack cards first printed in OTS Tournament Pack 2 (see core/src/effects.rs).
-- A partial set: import its cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/op02.sql
-- Re-running is safe: each statement overwrites the card's effects.
UPDATE cards SET effects = '[{"trigger":{"on":"fusion"},"materials":[{"ids":[3170832]},{"ids":[732302]}]}]' WHERE id = 8327462; -- Skullbird
