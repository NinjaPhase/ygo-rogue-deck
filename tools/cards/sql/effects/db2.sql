-- Declarative effects for the shop-pack cards first printed in Dark Beginning 2 (see core/src/effects.rs).
-- A partial set: import its cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/db2.sql
-- Re-running is safe: each statement overwrites the card's effects.
UPDATE cards SET effects = '[{"trigger":{"on":"passive"},"statics":[{"static":"no_attack_summon_turn"},{"static":"toon_attack"},{"static":"dies_with","ids":[15259703]}]},{"trigger":{"on":"battle_damage"},"operation":[{"op":"draw","count":1}]}]' WHERE id = 16392422; -- Toon Masked Sorcerer
UPDATE cards SET effects = '[{"trigger":{"on":"quick"}},{"trigger":{"on":"attack_announced"},"optional":true,"condition":[{"if":"attack_target","filter":{"zone":["monster"],"controller":"you","face_up":true,"subtype":"toon","level_max":4}}],"operation":[{"op":"direct_attack_now"}]}]' WHERE id = 43509019; -- Toon Defense
