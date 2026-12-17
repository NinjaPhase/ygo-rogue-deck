-- Declarative effects for the opponent cards first printed in Spellcaster's Command Structure Deck (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/sdsc.sql
-- Re-running is safe: each statement overwrites the card's effects.

-- It can't be Tributed for a Tribute Summon, but it can still be Tributed for a cost.
UPDATE cards SET effects = '[{"trigger":{"on":"passive"},"statics":[{"static":"not_tribute_summon"}]},{"trigger":{"on":"summoned"},"operation":[{"op":"change_position","what":{"select":"this"},"to":"defense"}]},{"trigger":{"on":"ignition"},"once_per_turn":true,"condition":[{"if":"free_zones","min":1},{"if":"count","filter":{"zone":["deck"],"controller":"you","kind":"monster","level":4},"min":1}],"choose":[{"name":"cost","prompt":"Choose a Spell to discard","filter":{"zone":["hand"],"controller":"you","kind":"spell"},"min":1}],"cost":[{"op":"discard","what":{"select":"chosen","name":"cost"}}],"operation":[{"op":"pick","name":"m","good":true,"prompt":"Choose a Level 4 monster to Special Summon","filter":{"zone":["deck"],"controller":"you","kind":"monster","level":4}},{"op":"special_summon","what":{"select":"chosen","name":"m"}},{"op":"no_attack_this_turn","what":{"select":"summoned"}}]}]' WHERE id = 423585; -- Summoner Monk
