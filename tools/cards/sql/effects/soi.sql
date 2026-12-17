-- Declarative effects for the opponent cards first printed in Shadow of Infinity (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/soi.sql
-- Re-running is safe: each statement overwrites the card's effects.

UPDATE cards SET effects = '[{"trigger":{"on":"when","event":"battle_damage","who":"you"},"condition":[{"if":"free_zones","min":1},{"if":"count","filter":{"zone":["deck"],"controller":"you","kind":"monster","atk_max_damage_taken":true},"min":1}],"choose":[{"name":"cost","prompt":"Choose a card to discard","filter":{"zone":["hand"],"controller":"you"},"min":1}],"cost":[{"op":"discard","what":{"select":"chosen","name":"cost"}}],"operation":[{"op":"pick","name":"m","good":true,"prompt":"Choose a monster to Special Summon","filter":{"zone":["deck"],"controller":"you","kind":"monster","atk_max_damage_taken":true}},{"op":"special_summon","what":{"select":"chosen","name":"m"},"position":"attack"}]}]' WHERE id = 28378427; -- Damage Condenser
UPDATE cards SET effects = '[{"trigger":{"on":"destroyed_face_down"},"from":"grave","condition":[{"if":"this","filter":{"grave":{"not_battle":true}}},{"if":"free_zones","min":1}],"operation":[{"op":"special_summon","what":{"select":"this"}},{"op":"set_base_stats","what":{"select":"summoned"},"atk":2000,"def":1000}]}]' WHERE id = 73648243; -- Sand Moth
