-- Declarative effects for the opponent cards first printed in McDonald's Promotional Cards 2 (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/mdp2.sql
-- Re-running is safe: each statement overwrites the card's effects.

UPDATE cards SET effects = '[{"trigger":{"on":"fusion"},"materials":[{"ids":[20315854]},{"ids":[17968114]},{"ids":[86100785]}]}]' WHERE id = 86164529; -- Aqua Dragon
UPDATE cards SET effects = '[{"trigger":{"on":"fusion"},"materials":[{"ids":[87796900]},{"ids":[20315854]}]}]' WHERE id = 94566432; -- Kaiser Dragon
-- The monster is marked after damage calculation, if it is still on the field.
UPDATE cards SET effects = '[{"trigger":{"on":"after_damage_calc"},"condition":[{"if":"not","not":[{"if":"attack_target_is_self"}]},{"if":"trigger_card","filter":{"face_up":true}}],"operation":[{"op":"doom","what":{"select":"trigger_card"},"turns":5,"every_turn":true}]}]' WHERE id = 86100785; -- Zone Eater
UPDATE cards SET effects = '[{"trigger":{"on":"fusion"},"materials":[{"ids":[58314394]},{"ids":[85448931]}]}]' WHERE id = 40173854; -- Amphibious Bugroth
UPDATE cards SET effects = '[{"trigger":{"on":"fusion"},"materials":[{"ids":[42348802]},{"ids":[2830619]}]}]' WHERE id = 33691040; -- Pragtical
