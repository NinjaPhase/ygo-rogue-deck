-- Declarative effects for the shop-pack cards first printed in OTS Tournament Pack 5 (see core/src/effects.rs).
-- A partial set: import its cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/op05.sql
-- Re-running is safe: each statement overwrites the card's effects.
UPDATE cards SET effects = '[{"trigger":{"on":"fusion"},"materials":[{"ids":[41392891]},{"ids":[29802344]}]}]' WHERE id = 32485271; -- Rose Spectre of Dunn
