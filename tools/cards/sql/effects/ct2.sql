-- Declarative effects for the opponent cards first printed in Collectible Tins 2005 (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/ct2.sql
-- Re-running is safe: each statement overwrites the card's effects.

-- Can also be Set with 3 Tributes (it does nothing then).
UPDATE cards SET effects = '[{"trigger":{"on":"normal_summoned"},"condition":[{"if":"tribute_summoned","min":3}],"operation":[{"op":"destroy","what":{"select":"all","filter":{"zone":["monster"],"controller":"opponent"}}}]}]' WHERE id = 36354007; -- Gilford the Lightning
UPDATE cards SET effects = '[{"trigger":{"on":"passive"},"statics":[{"static":"attack_cost","tribute":true}]},{"trigger":{"on":"follow_up"},"choose":[{"name":"cost","prompt":"Panther Warrior: choose a monster to Tribute to attack","filter":{"zone":["monster"],"controller":"you"},"min":1}],"cost":[{"op":"tribute","what":{"select":"chosen","name":"cost"}}]}]' WHERE id = 42035044; -- Panther Warrior
UPDATE cards SET effects = '[{"trigger":{"on":"passive"},"statics":[{"static":"while","cond":[{"if":"your_turn"},{"if":"phase","phases":["battle"]}],"statics":[{"static":"battle_indestructible"},{"static":"no_own_battle_damage"}]}]},{"trigger":{"on":"after_damage_calc"},"condition":[{"if":"not","not":[{"if":"attack_target_is_self"}]},{"if":"trigger_card","filter":{"face_up":true}}],"operation":[{"op":"boost_until_end","what":{"select":"trigger_card"},"atk":-500}]}]' WHERE id = 30860696; -- Rocket Warrior
-- At the attack declaration: the Battle Step.
UPDATE cards SET effects = '[{"trigger":{"on":"attack_declared"},"optional":true,"condition":[{"if":"attack_target","filter":{"zone":["monster"],"position":"defense"}},{"if":"this","filter":{"atk_min":400}}],"operation":[{"op":"boost_until_end","what":{"select":"this"},"atk":-400},{"op":"piercing_until_end","what":{"select":"this"}}]}]' WHERE id = 63749102; -- Exarion Universe
