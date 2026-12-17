-- Declarative effects for the opponent cards first printed in Duelist Pack: Battle City (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/dpbc.sql
-- Re-running is safe: each statement overwrites the card's effects.

-- Its extra summon is any Normal Summon or Set (EDOPro: a Tribute Summon of a Spellcaster in Attack Position).
UPDATE cards SET effects = '[{"trigger":{"on":"ignition"},"once_per_turn":true,"operation":[{"op":"extra_summon"}]},{"trigger":{"on":"left_field_to_grave"},"optional":true,"once_per_turn_by_name":true,"operation":[{"op":"pick","name":"m","good":true,"prompt":"Choose a Spellcaster Normal Monster to add to your hand","filter":{"zone":["deck","grave"],"controller":"you","kind":"monster","race":"spellcaster","subtype":"normal"}},{"op":"add_to_hand","what":{"select":"chosen","name":"m"}},{"op":"shuffle_deck"}]}]' WHERE id = 25280974; -- Legion the Fiend Jester
UPDATE cards SET effects = '[{"trigger":{"on":"quick"},"from":"hand","once_per_turn_by_name":true,"condition":[{"if":"phase","phases":["battle"]},{"if":"free_zones","min":1}],"operation":[{"op":"special_summon","what":{"select":"this"}},{"op":"recover","to":"you","amount":1000}]},{"trigger":{"on":"quick"},"choose":[{"name":"target","prompt":"Choose a face-up monster of yours to gain 1000 ATK","filter":{"zone":["monster"],"controller":"you","face_up":true},"min":1}],"cost":[{"op":"tribute","what":{"select":"this"}}],"operation":[{"op":"boost_until_end","what":{"select":"targets"},"atk":1000,"lasts":"next_turn"}]}]' WHERE id = 59546797; -- Juragedo
