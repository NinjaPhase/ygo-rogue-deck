-- Declarative effects for the shop-pack cards first printed in Yu-Gi-Oh! GX Tag Force 3 promotional cards (see core/src/effects.rs).
-- A partial set: import its cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/gx06.sql
-- Re-running is safe: each statement overwrites the card's effects.
-- It doesn't target. Banished, it no longer holds its GY slot: include_self.
UPDATE cards SET effects = '[{"trigger":{"on":"end_phase"},"from":"grave","optional":true,"condition":[{"if":"your_turn"},{"if":"normal_summon_unused"},{"if":"free_zones","min":1},{"if":"count","filter":{"zone":["grave"],"controller":"you","kind":"monster","name_has":"Red-Eyes","ids_not":[36262024,67300516],"summonable":true},"min":1}],"cost":[{"op":"banish","what":{"select":"this"}}],"operation":[{"op":"pick","name":"card","good":true,"prompt":"Choose a \"Red-Eyes\" monster in your GY to Special Summon","filter":{"zone":["grave"],"controller":"you","kind":"monster","name_has":"Red-Eyes","ids_not":[36262024,67300516],"summonable":true,"include_self":true}},{"op":"special_summon","what":{"select":"chosen","name":"card"}}]}]' WHERE id = 67300516; -- Red-Eyes Wyvern
