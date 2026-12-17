-- Declarative effects for the opponent cards first printed in Absolute Powerforce (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/abpf.sql
-- Re-running is safe: each statement overwrites the card's effects.

-- Viser Des: the monster is destroyed in the End Phase of your third turn after (EDOPro: in your third Standby Phase); Viser Des can be destroyed by battle meanwhile.
UPDATE cards SET effects = '[{"trigger":{"on":"normal_summoned"},"choose":[{"name":"target","prompt":"Choose an opponent''s monster","filter":{"zone":["monster"],"controller":"opponent"},"min":1}],"operation":[{"op":"doom","what":{"select":"targets"},"turns":7,"every_turn":true}]}]' WHERE id = 56043446; -- Viser Des
-- It keeps its own name as well as being "Umi" (EDOPro: its name becomes "Umi"); the monster comes back in this turn's End Phase, whoever's turn it is.
UPDATE cards SET effects = '[{"trigger":{"on":"quick"},"statics":[{"static":"treated_as","id":22702055}]},{"trigger":{"on":"ignition"},"on_field":true,"once_per_turn":true,"choose":[{"name":"target","prompt":"Choose a Level 4 or lower Fish, Sea Serpent or Aqua monster to banish","filter":{"zone":["monster"],"controller":"you","face_up":true,"level_max":4,"any_of":[{"race":"fish"},{"race":"seaserpent"},{"race":"aqua"}]},"min":1}],"operation":[{"op":"remember","what":{"select":"targets"}},{"op":"banish","what":{"select":"targets"}},{"op":"later","at":"end_phase","then":[{"op":"special_summon","what":{"select":"materials","zone":"banished","controller":"you"}}]}]}]' WHERE id = 43889633; -- Forgotten Temple of the Deep





UPDATE cards SET effects = '[{"trigger":{"on":"summoned"},"optional":true,"condition":[{"if":"count","filter":{"zone":["deck"],"controller":"you","ids":[5818798]},"min":1}],"operation":[{"op":"pick","name":"card","good":true,"prompt":"Berfomet: choose Gazelle the King of Mythical Beasts to add to your hand","filter":{"zone":["deck"],"controller":"you","ids":[5818798]}},{"op":"add_to_hand","what":{"select":"chosen","name":"card"}},{"op":"shuffle_deck"}]}]' WHERE id = 77207191; -- Berfomet

-- Its "Phantom Beast" material tag (EDOPro's material_setcode) matters to no card in the game.
UPDATE cards SET effects = '[{"trigger":{"on":"fusion"},"materials":[{"ids":[5818798]},{"ids":[77207191]}]},{"trigger":{"on":"destroyed"},"optional":true,"condition":[{"if":"free_zones","min":1}],"choose":[{"name":"target","prompt":"Choose Berfomet or Gazelle the King of Mythical Beasts in your GY to Special Summon","filter":{"zone":["grave"],"controller":"you","ids":[77207191,5818798],"summonable":true},"min":1}],"operation":[{"op":"special_summon","what":{"select":"targets"}}]}]' WHERE id = 4796100; -- Chimera the Flying Mythical Beast
UPDATE cards SET effects = '[{"trigger":{"on":"ignition"},"condition":[{"if":"count","filter":{"zone":["extra"],"controller":"you"},"min":1}],"cost":[{"op":"pay_lp","amount":3000}],"operation":[{"op":"pick","name":"card","prompt":"Choose a monster in your Extra Deck to send to the GY","filter":{"zone":["extra"],"controller":"you"}},{"op":"send_to_grave","what":{"select":"chosen","name":"card"}}]}]' WHERE id = 16229315; -- Gale Dogra
