-- Declarative effects for the opponent cards first printed in Rise of the Dragon Lords Structure Deck (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/sdrl.sql
-- Re-running is safe: each statement overwrites the card's effects.

UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"condition":[{"if":"count","filter":{"zone":["deck"],"controller":"you","kind":"monster"},"min":1}],"operation":[{"op":"pick","name":"m","good":true,"prompt":"Choose a monster to send to the GY","filter":{"zone":["deck"],"controller":"you","kind":"monster"}},{"op":"send_to_grave","what":{"select":"chosen","name":"m"}},{"op":"shuffle_deck"}]}]' WHERE id = 81439173; -- Foolish Burial
UPDATE cards SET effects = '[{"trigger":{"on":"opponent_attack"},"operation":[{"op":"destroy","what":{"select":"all","filter":{"zone":["spell_trap","field"]}}}]}]' WHERE id = 1224927; -- Malevolent Catastrophe
