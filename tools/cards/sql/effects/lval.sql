-- Declarative effects for the opponent cards first printed in Legacy of the Valiant (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/lval.sql
-- Re-running is safe: each statement overwrites the card's effects.

UPDATE cards SET effects = '[{"trigger":{"on":"passive"},"statics":[{"static":"double_tribute","filter":{"race":"plant"}}]}]' WHERE id = 23087070; -- Rose Witch
UPDATE cards SET effects = '[{"trigger":{"on":"after_damage_calc"},"condition":[{"if":"not","not":[{"if":"attack_target_is_self"}]},{"if":"trigger_card","filter":{"face_up":true}}],"operation":[{"op":"doom","what":{"select":"trigger_card"},"turns":5,"every_turn":true}]}]' WHERE id = 85255550; -- Swordsman from a Distant Land
UPDATE cards SET effects = '[{"trigger":{"on":"passive"},"statics":[{"static":"battle_boost","vs":{"attribute":"light"},"atk":0,"defending":true,"halve_def":true}]}]' WHERE id = 72520073; -- Dark Artist
