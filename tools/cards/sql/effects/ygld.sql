-- Declarative effects for the opponent cards first printed in Yugi's Legendary Decks (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/ygld.sql
-- Re-running is safe: each statement overwrites the card's effects.

UPDATE cards SET effects = '[{"trigger":{"on":"opponent_summon"},"condition":[{"if":"trigger_card","filter":{"zone":["monster"]}}],"choose":[{"name":"mine","prompt":"Choose a Spellcaster monster of yours to send to the GY","filter":{"zone":["monster"],"controller":"you","race":"spellcaster"},"min":1}],"operation":[{"op":"send_to_grave","what":{"select":"trigger_card"}},{"op":"send_to_grave","what":{"select":"chosen","name":"mine"}},{"op":"pick","name":"dark","good":true,"up_to":true,"prompt":"You can Special Summon a DARK Spellcaster monster","filter":{"zone":["deck","grave"],"controller":"you","kind":"monster","race":"spellcaster","attribute":"dark"}},{"op":"special_summon","what":{"select":"chosen","name":"dark"}}]}]' WHERE id = 9287078; -- Dark Renewal
