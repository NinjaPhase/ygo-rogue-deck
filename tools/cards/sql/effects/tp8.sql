-- Declarative effects for the shop-pack cards first printed in Tournament Pack 8 (see core/src/effects.rs).
-- A partial set: import its cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/tp8.sql
-- Re-running is safe: each statement overwrites the card's effects.
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"choose":[{"name":"monster","prompt":"Choose Garma Sword in your hand","filter":{"zone":["hand"],"controller":"you","ids":[90844184]},"min":1}],"operation":[{"op":"ritual_summon"}]}]' WHERE id = 78577570; -- Garma Sword Oath
UPDATE cards SET effects = '[{"trigger":{"on":"opponent_attack"},"condition":[{"if":"count","filter":{"zone":["monster"],"controller":"you"},"min":1},{"if":"free_zones","min":1}],"choose":[{"name":"target","prompt":"Choose a face-up monster your opponent controls to take until the end of the Battle Phase","filter":{"zone":["monster"],"controller":"opponent","face_up":true,"exclude_trigger":true},"min":1}],"operation":[{"op":"take_control","what":{"select":"targets"}},{"op":"if_done","then":[{"op":"redirect_attack"},{"op":"later","at":"end_battle_phase","then":[{"op":"give_control","what":{"select":"chosen","name":"target"}}]}]}]}]' WHERE id = 96008713; -- Magical Arm Shield
