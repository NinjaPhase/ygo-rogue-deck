-- Declarative effects for the shop-pack cards first printed in Premium Pack 2 (TCG) (see core/src/effects.rs).
-- A partial set: import its cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/pp02.sql
-- Re-running is safe: each statement overwrites the card's effects.
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"choose":[{"name":"monster","prompt":"Choose Super War-Lion in your hand","filter":{"zone":["hand"],"controller":"you","ids":[33951077]},"min":1}],"operation":[{"op":"ritual_summon"}]}]' WHERE id = 54539105; -- War-Lion Ritual
