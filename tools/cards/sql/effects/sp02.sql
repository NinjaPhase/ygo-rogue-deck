-- Declarative effects for the shop-pack cards first printed in Power of the Duelist Sneak Peek Participation Card (see core/src/effects.rs).
-- A partial set: import its cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/sp02.sql
-- Re-running is safe: each statement overwrites the card's effects.
UPDATE cards SET effects = '[{"trigger":{"on":"opponent_summon"},"condition":[{"if":"trigger_card","filter":{"special_summoned":false}},{"if":"count","filter":{"zone":["hand"],"controller":"you","kind":"monster","attribute":"dark","level_max":4,"summonable":true},"min":1}],"operation":[{"op":"pick","name":"card","good":true,"prompt":"Choose a Level 4 or lower DARK monster to Special Summon","filter":{"zone":["hand"],"controller":"you","kind":"monster","attribute":"dark","level_max":4,"summonable":true}},{"op":"special_summon","what":{"select":"chosen","name":"card"}}]}]' WHERE id = 2047519; -- Hidden Soldiers
