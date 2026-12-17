-- Declarative effects for the opponent cards first printed in Duelist Revolution (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/drev.sql
-- Re-running is safe: each statement overwrites the card's effects.

UPDATE cards SET effects = '[{"trigger":{"on":"attack_end"},"choose":[{"name":"target","prompt":"Choose a Spell/Trap your opponent controls to destroy","filter":{"zone":["spell_trap","field"],"kind_not":"monster","controller":"opponent"},"min":1}],"operation":[{"op":"destroy","what":{"select":"targets"}}]}]' WHERE id = 53162898; -- Amazoness Sage
-- The monsters it destroys by battle go to the GY (EDOPro: to the bottom of the Deck).
UPDATE cards SET effects = '[{"trigger":{"on":"passive"},"statics":[{"static":"battle_kills_to_deck_bottom"}]},{"trigger":{"on":"destroys_by_battle"},"operation":[{"op":"boost_until_end","what":{"select":"this"},"atk":200,"lasts":"forever"}]}]' WHERE id = 89567993; -- Amazoness Trainee
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"operation":[{"op":"field_boost","filter":{"name_contains":"Amazoness"},"atk":200}]},{"trigger":{"on":"whenever","event":"monster_destroyed","who":"you"},"on_field":true,"once_per_turn":true,"optional":true,"condition":[{"if":"trigger_card","filter":{"name_contains":"Amazoness"}},{"if":"free_zones","min":1}],"operation":[{"op":"pick","name":"m","good":true,"prompt":"Choose an Amazoness monster to Special Summon","filter":{"zone":["deck"],"controller":"you","kind":"monster","name_contains":"Amazoness","level_max_trigger":true}},{"op":"special_summon","what":{"select":"chosen","name":"m"}}]}]' WHERE id = 712559; -- Amazoness Village

-- A Spell that targets 1 player: one choosing no cards whose effect only inflicts damage, gives LP, draws or discards at random, for one player (Ookazi, Dian Keto, Pot of Greed).
UPDATE cards SET effects = '[{"trigger":{"on":"chaining"},"condition":[{"if":"chain_last_targets_player"}],"operation":[{"op":"reflect_player"}]}]' WHERE id = 35563539; -- Mystical Refpanel
UPDATE cards SET effects = '[{"trigger":{"on":"quick"},"cost":[{"op":"tribute","what":{"select":"this"}}],"operation":[{"op":"shield_until_end","what":{"select":"all","filter":{"zone":["monster"],"controller":"you","face_up":true,"name_has":"Amazoness"}}}]}]' WHERE id = 71209500; -- Amazoness Scouts
