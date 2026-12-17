-- Declarative effects for the shop-pack cards first printed in Champion Pack: Game Two (see core/src/effects.rs).
-- A partial set: import its cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/cp02.sql
-- Re-running is safe: each statement overwrites the card's effects.
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"choose":[{"name":"cost","prompt":"Choose 2 cards to discard","filter":{"zone":["hand"],"controller":"you"},"min":2},{"name":"target","prompt":"Choose a Spell in your GY to add to your hand","filter":{"zone":["grave"],"controller":"you","kind":"spell"},"min":1}],"cost":[{"op":"discard","what":{"select":"chosen","name":"cost"}}],"operation":[{"op":"add_to_hand","what":{"select":"chosen","name":"target"}}]}]' WHERE id = 98494543; -- Magical Stone Excavation
