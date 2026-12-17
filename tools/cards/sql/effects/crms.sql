-- Declarative effects for the opponent cards first printed in Crimson Crisis (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/crms.sql
-- Re-running is safe: each statement overwrites the card's effects.

-- Kuriboh Token (Multiply): a Token, never in packs or decks.
INSERT INTO cards (id, name, kind, subtypes, attribute, race, level, atk, def, text, effects, set_code)
VALUES (40703223, 'Kuriboh Token', 'monster', '["token", "normal"]', 'dark', 'fiend', 1, 300, 200,
        'Special Summoned with the effect of "Multiply". It cannot be Tributed for a Tribute Summon.',
        '[{"trigger":{"on":"passive"},"statics":[{"static":"not_tribute_summon"}]}]', 'token')
ON CONFLICT (id) DO UPDATE SET subtypes = excluded.subtypes, text = excluded.text, effects = excluded.effects, set_code = excluded.set_code;

UPDATE cards SET effects = '[{"trigger":{"on":"quick"},"choose":[{"name":"cost","prompt":"Choose a face-up Kuriboh to Tribute","filter":{"zone":["monster"],"controller":"you","face_up":true,"ids":[40640057]},"min":1}],"cost":[{"op":"tribute","what":{"select":"chosen","name":"cost"}}],"operation":[{"op":"token","id":40703223,"count":5,"defense":true}]}]' WHERE id = 40703222; -- Multiply
-- The opponent's ATK is halved as it is now; a monster that gains ATK later keeps it.
UPDATE cards SET effects = '[{"trigger":{"on":"quick"},"condition":[{"if":"opponents_turn"},{"if":"phase","phases":["battle"]}],"declare":[{"declare":"option","by":"opponent","options":[{"label":"Halve the ATK of your monsters"},{"label":"End the Battle Phase","ai_when_behind":true}]}],"operation":[{"op":"if","cond":[{"if":"declared","decision":0,"value":0}],"then":[{"op":"boost_until_end","what":{"select":"all","filter":{"zone":["monster"],"controller":"opponent"}},"half":true,"lasts":"battle_phase"}],"else":[{"op":"end_battle_phase"}]}]}]' WHERE id = 15552258; -- Half or Nothing

-- Activated only in Main Phase 1, as its cost is not conducting the Battle Phase (as Soul Exchange).
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"condition":[{"if":"phase","phases":["main1"]}],"choose":[{"name":"target","prompt":"Choose a face-up Summoned Skull or Thunder monster you control","filter":{"zone":["monster"],"controller":"you","face_up":true,"any_of":[{"ids":[70781052]},{"race":"thunder"}]},"min":1}],"cost":[{"op":"no_battle_phase"}],"operation":[{"op":"destroy","what":{"select":"all","filter":{"zone":["monster"],"controller":"opponent","def_max_target_atk":true}}}]}]' WHERE id = 27827272; -- Makiu, the Magical Mist
