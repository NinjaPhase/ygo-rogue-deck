-- Declarative effects for the opponent cards first printed in Elemental Energy Sneak Peek Participation Card (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/sp1een.sql
-- Re-running is safe: each statement overwrites the card's effects.

UPDATE cards SET effects = '[{"trigger":{"on":"quick"},"once_per_duel":true,"condition":[{"if":"count","filter":{"zone":["grave"],"controller":"you"},"min":15},{"if":"count","filter":{"zone":["grave"],"controller":"opponent"},"min":15}],"cost":[{"op":"pay_lp","amount":1000}],"operation":[{"op":"swap_deck_and_grave"}]}]' WHERE id = 17484499; -- Exchange of the Spirit
