-- Declarative effects for the Yami Yugi and Seto Kaiba booster cards first printed in Enemy of Justice Sneak Peek Participation Card (see core/src/effects.rs).
-- A partial set: import its cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/sp206.sql
-- Re-running is safe: each statement overwrites the card's effects.

UPDATE cards SET effects = '[{"trigger":{"on":"special_only"}},{"trigger":{"on":"ignition"},"from":"hand","no_chain":true,"condition":[{"if":"count","filter":{"zone":["spell_trap"],"controller":"you","face_up":true,"ids":[15259703]},"min":1}],"choose":[{"name":"tributes","prompt":"Choose 1 monster to tribute","filter":{"zone":["monster"],"controller":"you"},"min":1}],"cost":[{"op":"tribute","what":{"select":"chosen","name":"tributes"}}],"operation":[{"op":"special_summon","what":{"select":"this"},"proper":true}]},{"trigger":{"on":"passive"},"statics":[{"static":"toon_attack"},{"static":"dies_with","ids":[15259703]},{"static":"boost","this":true,"atk":300,"per":{"zone":["grave"],"ids":[46986414,36996508,30208479]}}]}]' WHERE id = 90960358; -- Toon Dark Magician Girl
