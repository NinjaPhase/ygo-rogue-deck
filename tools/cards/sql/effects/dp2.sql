-- Declarative effects for the opponent cards first printed in Duelist Pack: Chazz Princeton (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/dp2.sql
-- Re-running is safe: each statement overwrites the card's effects.

UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"player_target":true,"condition":[{"if":"count","filter":{"zone":["hand"],"controller":"you"},"min":1}],"operation":[{"op":"pick","name":"m","up_to":true,"prompt":"Choose cards to shuffle into the Deck","filter":{"zone":["hand"],"controller":"you"},"count":{"per":{"zone":["hand"],"controller":"you"},"each":1}},{"op":"to_deck","what":{"select":"chosen","name":"m"},"shuffle":true},{"op":"draw","done":true}]}]' WHERE id = 85852291; -- Magical Mallet
