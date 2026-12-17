-- Declarative effects for the opponent cards first printed in Limited Edition 1 (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/le1.sql
-- Re-running is safe: each statement overwrites the card's effects.

-- The damage comes just before the destruction (EDOPro: after it).
UPDATE cards SET effects = '[{"trigger":{"on":"attacked_face_down"},"operation":[{"op":"become_equip","what":{"select":"this"},"to":{"select":"trigger_card"}}]},{"trigger":{"on":"opponent_standby"},"from":"spell_trap","operation":[{"op":"damage","to":"opponent","amount":{"atk_of":{"select":"equipped"}}},{"op":"destroy","what":{"select":"equipped"}}]}]' WHERE id = 26302522; -- Blast Sphere
-- Clone Token (Cloning): a Token, never in packs or decks.
INSERT INTO cards (id, name, kind, subtypes, attribute, race, level, atk, def, text, effects, set_code)
VALUES (86871615, 'Clone Token', 'monster', '["token", "normal"]', 'dark', 'fiend', 1, 0, 0,
        'Special Summoned with the effect of "Cloning", with the original Type, Attribute, Level, ATK and DEF of the monster it copies.',
        '[]', 'token')
ON CONFLICT (id) DO UPDATE SET subtypes = excluded.subtypes, text = excluded.text, effects = excluded.effects, set_code = excluded.set_code;

-- The Clone Token takes the monster's current stats, and stays if that monster is destroyed.
UPDATE cards SET effects = '[{"trigger":{"on":"opponent_summon"},"condition":[{"if":"free_zones","min":1},{"if":"trigger_card","filter":{"face_up":true,"level_min":1}}],"operation":[{"op":"token","id":86871615,"copy":{"select":"trigger_card"}}]}]' WHERE id = 86871614; -- Cloning
UPDATE cards SET effects = '[{"choose":[{"name":"target","prompt":"Choose an opponent''s face-up monster to copy","filter":{"zone":["monster"],"controller":"opponent","face_up":true},"min":1}],"operation":[{"op":"set_base_stats","what":{"select":"this"},"atk":{"base_atk_of":{"select":"targets"}},"def":{"base_def_of":{"select":"targets"}}}],"trigger":{"on":"summoned"}},{"choose":[{"name":"target","prompt":"Choose an opponent''s face-up monster to copy","filter":{"zone":["monster"],"controller":"opponent","face_up":true},"min":1}],"operation":[{"op":"set_base_stats","what":{"select":"this"},"atk":{"base_atk_of":{"select":"targets"}},"def":{"base_def_of":{"select":"targets"}}}],"trigger":{"on":"special_summoned"}}]' WHERE id = 26376390; -- Copycat
UPDATE cards SET effects = '[{"trigger":{"on":"opponent_attack"},"choose":[{"name":"target","prompt":"Choose a monster you control to return to the hand","filter":{"zone":["monster"],"controller":"you"},"min":1}],"operation":[{"op":"return_to_hand","what":{"select":"targets"}},{"op":"pick","name":"card","good":true,"prompt":"Choose a Level 4 monster to Special Summon","filter":{"zone":["hand"],"controller":"you","kind":"monster","level":4,"summonable":true}},{"op":"special_summon","what":{"select":"chosen","name":"card"}}]}]' WHERE id = 37507488; -- Relieve Monster
