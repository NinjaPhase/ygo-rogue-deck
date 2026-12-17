-- Declarative effects for the opponent cards first printed in Elemental Energy (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/een.sql
-- Re-running is safe: each statement overwrites the card's effects.

UPDATE cards SET effects = '[{"trigger":{"on":"destroys_by_battle"},"optional":true,"choose":[{"name":"target","prompt":"Choose a Hydrogeddon to Special Summon","filter":{"zone":["deck"],"controller":"you","ids":[22587018]},"min":1}],"operation":[{"op":"special_summon","what":{"select":"targets"}}]}]' WHERE id = 22587018; -- Hydrogeddon
UPDATE cards SET effects = '[{"trigger":{"on":"normal_summoned"},"optional":true,"condition":[{"if":"count","filter":{"zone":["monster"],"controller":"you","face_up":true,"ids":[25652259]},"min":1}],"choose":[{"name":"target","prompt":"Choose Jack''s Knight to Special Summon","filter":{"zone":["deck"],"controller":"you","ids":[90876561]},"min":1}],"operation":[{"op":"special_summon","what":{"select":"targets"}}]}]' WHERE id = 64788463; -- King's Knight
UPDATE cards SET effects = '[{"trigger":{"on":"destroyed_by_battle"},"condition":[{"if":"trigger_card","filter":{"race":"pyro"}},{"if":"this","filter":{"zone":["grave"]}}],"operation":[{"op":"damage","to":"you","amount":800},{"op":"damage","to":"opponent","amount":800}]}]' WHERE id = 58071123; -- Oxygeddon
