-- Declarative effects for the opponent cards first printed in Yu-Gi-Oh! Nightmare Troubadour promotional cards (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/ntr.sql
-- Re-running is safe: each statement overwrites the card's effects.

-- Levels up in any of your Standby Phases with 5 counters, not only the one after the 5th counter.
UPDATE cards SET effects = '[{"trigger":{"on":"passive"},"statics":[{"static":"spell_counter","max":5},{"static":"boost","this":true,"atk":500,"per_counter":true}]},{"trigger":{"on":"whenever","event":"draw","who":"opponent"},"operation":[{"op":"add_counters","what":{"select":"this"}}]},{"trigger":{"on":"passive"},"statics":[{"static":"levels_up_to","ids":[72443568]}]},{"trigger":{"on":"standby"},"optional":true,"condition":[{"if":"this","filter":{"counters_min":5}},{"if":"count","filter":{"zone":["hand","deck"],"controller":"you","ids":[72443568]},"min":1}],"cost":[{"op":"send_to_grave","what":{"select":"this"}}],"operation":[{"op":"pick","name":"lv","good":true,"prompt":"Choose Silent Magician LV8 to Special Summon","filter":{"zone":["hand","deck"],"controller":"you","ids":[72443568]}},{"op":"special_summon","what":{"select":"chosen","name":"lv"},"proper":true}]}]' WHERE id = 73665146; -- Silent Magician LV4
UPDATE cards SET effects = '[{"trigger":{"on":"special_only"}},{"trigger":{"on":"passive"},"statics":[{"static":"only_summoned_by","ids":[73665146]},{"static":"spell_immune","opponent":true,"filter":{"zone":["monster"],"controller":"you","ids":[72443568],"include_self":true}}]}]' WHERE id = 72443568; -- Silent Magician LV8
