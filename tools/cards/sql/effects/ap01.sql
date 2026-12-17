-- Declarative effects for the shop-pack cards first printed in Astral Pack One (see core/src/effects.rs).
-- A partial set: import its cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/ap01.sql
-- Re-running is safe: each statement overwrites the card's effects.
UPDATE cards SET effects = '[{"trigger":{"on":"fusion"},"materials":[{"ids":[13039848]},{"ids":[93221206]}]}]' WHERE id = 32751480; -- Mystical Sand
