-- Declarative effects for the opponent cards first printed in Shonen Jump Championship 2007 Prize Card B (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/sjcs07.sql
-- Re-running is safe: each statement overwrites the card's effects.

UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"choose":[{"name":"target","prompt":"Choose a card in your Deck to banish","filter":{"zone":["deck"],"controller":"you"},"min":1}],"operation":[{"op":"banish_for","what":{"select":"targets"},"standbys":2,"of":"you"},{"op":"shuffle_deck"}]}]' WHERE id = 75500286; -- Gold Sarcophagus
