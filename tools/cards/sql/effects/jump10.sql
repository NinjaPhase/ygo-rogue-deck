-- Declarative effects for the opponent cards first printed in Shonen Jump Vol. 8, Issue 1 promotional card (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/jump10.sql
-- Re-running is safe: each statement overwrites the card's effects.

-- Only Traps can't be activated in response to its Normal Summon; it can be Normal Set.
UPDATE cards SET effects = '[{"trigger":{"on":"passive"},"statics":[{"static":"tributes_required","count":3},{"static":"no_traps_on_normal_summon"},{"static":"no_target","filter":{"zone":["monster"],"ids":[10000000]}}]},{"trigger":{"on":"end_phase"},"once_per_turn":true,"condition":[{"if":"this","filter":{"special_summoned":true}}],"operation":[{"op":"send_to_grave","what":{"select":"this"}}]},{"trigger":{"on":"ignition"},"choose":[{"name":"cost","prompt":"Choose 2 monsters to Tribute","filter":{"zone":["monster"],"controller":"you"},"min":2,"max":2}],"cost":[{"op":"tribute","what":{"select":"chosen","name":"cost"}}],"operation":[{"op":"destroy","what":{"select":"all","filter":{"zone":["monster"],"controller":"opponent"}}},{"op":"no_attack_this_turn","what":{"select":"this"}}]}]' WHERE id = 10000000; -- Obelisk the Tormentor
