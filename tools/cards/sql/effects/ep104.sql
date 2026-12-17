-- Declarative effects for the Yami Yugi and Seto Kaiba booster cards first printed in Kids WB Duel of Destiny promotional card (see core/src/effects.rs).
-- A partial set: import its cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/ep104.sql
-- Re-running is safe: each statement overwrites the card's effects.

UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"player_target":true,"condition":[{"if":"count","filter":{"zone":["monster","spell_trap","field","hand"],"controller":"you"},"min":1}],"cost":[{"op":"banish","what":{"select":"all","filter":{"zone":["monster","spell_trap","field","hand"],"controller":"you"}}}],"operation":[{"op":"draw","count":2,"until":true}]}]' WHERE id = 42664989; -- Card of Sanctity
