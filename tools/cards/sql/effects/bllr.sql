-- Declarative effects for the opponent cards first printed in Battles of Legend: Light's Revenge (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/bllr.sql
-- Re-running is safe: each statement overwrites the card's effects.

UPDATE cards SET effects = '[{"trigger":{"on":"passive"},"statics":[{"static":"no_direct_attack"}]},{"trigger":{"on":"banished"},"from":"banished","optional":true,"once_per_turn_by_name":true,"condition":[{"if":"free_zones","min":1}],"operation":[{"op":"special_summon","what":{"select":"this"}},{"op":"boost_until_end","what":{"select":"summoned"},"atk":200,"lasts":"forever","per":{"zone":["banished"],"controller":"you","race":"dinosaur"}}]}]' WHERE id = 80280944; -- Giant Rex
