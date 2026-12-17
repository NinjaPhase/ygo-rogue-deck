-- Declarative effects for the shop-pack cards first printed in Cosmo Blazer (see core/src/effects.rs).
-- A partial set: import its cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/cblz.sql
-- Re-running is safe: each statement overwrites the card's effects.
UPDATE cards SET effects = '[{"trigger":{"on":"fusion"},"materials":[{"ids":[75582395]},{"ids":[10202894]}]}]' WHERE id = 46696593; -- Crimson Sunbird
