-- Declarative effects for the opponent cards first printed in Hobby League 5 participation card B (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/hl05.sql
-- Re-running is safe: each statement overwrites the card's effects.

UPDATE cards SET effects = '[{"optional":true,"operation":[{"op":"pick","name":"card","good":true,"prompt":"Choose Red Gadget to add to your hand","filter":{"zone":["deck"],"controller":"you","ids":[86445415]}},{"op":"add_to_hand","what":{"select":"chosen","name":"card"}},{"op":"shuffle_deck"}],"trigger":{"on":"normal_summoned"}},{"optional":true,"operation":[{"op":"pick","name":"card","good":true,"prompt":"Choose Red Gadget to add to your hand","filter":{"zone":["deck"],"controller":"you","ids":[86445415]}},{"op":"add_to_hand","what":{"select":"chosen","name":"card"}},{"op":"shuffle_deck"}],"trigger":{"on":"special_summoned"}}]' WHERE id = 41172955; -- Green Gadget
