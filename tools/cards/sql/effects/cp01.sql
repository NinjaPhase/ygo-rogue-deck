-- Declarative effects for the opponent cards first printed in Champion Pack: Game One (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/cp01.sql
-- Re-running is safe: each statement overwrites the card's effects.

UPDATE cards SET effects = '[{"trigger":{"on":"passive"},"statics":[{"static":"indestructible","battle":true,"vs":{"level_max":7}}]},{"trigger":{"on":"end_phase"},"condition":[{"if":"your_turn"}],"operation":[{"op":"boost_until_end","what":{"select":"this"},"atk":1000,"lasts":"forever"}]},{"trigger":{"on":"after_damage_calc"},"condition":[{"if":"not","not":[{"if":"attack_target_is_self"}]}],"operation":[{"op":"reset_boosts","what":{"select":"this"}}]}]' WHERE id = 50400231; -- Satellite Cannon
