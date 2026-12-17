-- Declarative effects for the opponent cards first printed in Structure Deck: Invincible Fortress (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/sd7.sql
-- Re-running is safe: each statement overwrites the card's effects.

UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"statics":[{"static":"double_battle_damage","defender":{"zone":["monster"],"controller":"any","include_self":true,"race":"rock","position":"defense"}}]}]' WHERE id = 28120197; -- Canyon
-- Switches its current ATK and DEF for the turn ("original" in the text).
UPDATE cards SET effects = '[{"trigger":{"on":"ignition"},"once_per_turn":true,"operation":[{"op":"set_face_down","what":{"select":"this"}}]},{"trigger":{"on":"flip_summoned"},"optional":true,"choose":[{"name":"target","prompt":"Choose a face-up EARTH monster to switch its ATK and DEF","filter":{"zone":["monster"],"face_up":true,"attribute":"earth","include_self":true},"min":1}],"operation":[{"op":"swap_atk_def_for","what":{"select":"targets"},"lasts":"turn"}]}]' WHERE id = 92736188; -- Great Spirit
UPDATE cards SET effects = '[{"trigger":{"on":"special_only"}},{"trigger":{"on":"ignition"},"from":"hand","no_chain":true,"choose":[{"name":"cost","prompt":"Choose a \"sphinx\" monster to Tribute","filter":{"zone":["monster"],"controller":"you","face_up":true,"name_has":"sphinx"},"min":1}],"cost":[{"op":"tribute","what":{"select":"chosen","name":"cost"}}],"operation":[{"op":"special_summon","what":{"select":"this"},"proper":true}]},{"trigger":{"on":"passive"},"statics":[{"static":"only_summoned_by","ids":[]}]},{"trigger":{"on":"monster_flip_summoned"},"condition":[{"if":"trigger_card","filter":{"attribute":"earth"}}],"operation":[{"op":"damage","to":"opponent","amount":1000}]}]' WHERE id = 55737443; -- Exxod, Master of The Guard
