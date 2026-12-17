-- Declarative effects for the opponent cards first printed in Light of Destruction: Special Edition (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/lodtse.sql
-- Re-running is safe: each statement overwrites the card's effects.

UPDATE cards SET effects = '[{"trigger":{"on":"when","event":"destroyed_by_effect","who":"you"},"condition":[{"if":"free_zones","min":1},{"if":"count","filter":{"zone":["deck"],"controller":"you","kind":"monster","level":4},"min":1}],"cost":[{"op":"pay_lp","amount":1000}],"operation":[{"op":"pick","name":"m","good":true,"prompt":"Choose a Level 4 monster to Special Summon","filter":{"zone":["deck"],"controller":"you","kind":"monster","level":4}},{"op":"special_summon","what":{"select":"chosen","name":"m"}}]}]' WHERE id = 37383714; -- Soul Rope
