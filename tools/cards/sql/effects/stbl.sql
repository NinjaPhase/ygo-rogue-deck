-- Declarative effects for the shop-pack cards first printed in Starstrike Blast (see core/src/effects.rs).
-- A partial set: import its cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/stbl.sql
-- Re-running is safe: each statement overwrites the card's effects.
UPDATE cards SET effects = '[{"trigger":{"on":"after_damage_calc"},"condition":[{"if":"not","not":[{"if":"attack_target_is_self"}]},{"if":"trigger_card","filter":{"face_up":true,"attribute":"dark"}}],"operation":[{"op":"destroy","what":{"select":"trigger_card"}}]}]' WHERE id = 45688586; -- Karakuri Spider
