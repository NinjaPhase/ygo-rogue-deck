-- Declarative effects for the opponent cards first printed in Dragons of Legend (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/drlg.sql
-- Re-running is safe: each statement overwrites the card's effects.

UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"once_per_turn_by_name":true,"condition":[{"if":"free_zones","min":1}],"choose":[{"name":"target","prompt":"Choose monsters in your GY to Special Summon","filter":{"zone":["grave"],"controller":"you","kind":"monster"},"min":1,"max":5}],"cost":[{"op":"no_battle_phase","to":"you"}],"operation":[{"op":"special_summon","what":{"select":"targets"}},{"op":"pay_lp","amount":{"last_each":"you","each":1000}}]}]' WHERE id = 54447022; -- Soul Charge
