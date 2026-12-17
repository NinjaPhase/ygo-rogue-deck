-- Declarative effects for the opponent cards first printed in Shonen Jump Championship 2007 Prize Card A (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/sjcs.sql
-- Re-running is safe: each statement overwrites the card's effects.

-- The opponent takes no damage for the rest of this turn only (EDOPro: to the end of the next turn); the cards picked from their Deck are sent to the GY.
UPDATE cards SET effects = '[{"trigger":{"on":"quick"},"choose":[{"name":"cost","prompt":"Choose a DARK monster with 1000 or less ATK to Tribute","filter":{"zone":["monster"],"controller":"you","attribute":"dark","atk_max":1000},"min":1}],"cost":[{"op":"tribute","what":{"select":"chosen","name":"cost"}}],"operation":[{"op":"no_damage_this_turn","to":"opponent"},{"op":"reveal_hand","of":"opponent"},{"op":"destroy","what":{"select":"all","filter":{"zone":["monster","hand"],"controller":"opponent","kind":"monster","atk_min":1500}}},{"op":"shuffle_hand","of":"opponent"},{"op":"pick","name":"deck","by":"opponent","up_to":true,"count":3,"prompt":"Crush Card Virus: you can destroy up to 3 monsters with 1500 or more ATK in your Deck","filter":{"zone":["deck"],"controller":"opponent","kind":"monster","atk_min":1500}},{"op":"send_to_grave","what":{"select":"chosen","name":"deck"}}]}]' WHERE id = 57728570; -- Crush Card Virus
