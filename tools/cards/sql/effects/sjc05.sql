-- Declarative effects for the shop-pack cards first printed in Shonen Jump Championship 2005 Prize Card (see core/src/effects.rs).
-- A partial set: import its cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/sjc05.sql
-- Re-running is safe: each statement overwrites the card's effects.
UPDATE cards SET effects = '[{"trigger":{"on":"destroys_by_battle"},"condition":[{"if":"count","filter":{"zone":["grave"],"kind":"monster","killed_by_this":true},"min":1}],"operation":[{"op":"damage","to":"opponent","amount":500}]},{"trigger":{"on":"spell_resolved"},"condition":[{"if":"trigger_card","filter":{"kind":"spell","any_of":[{"normal_card":true},{"subtype":"quickplay"}]}}],"operation":[{"op":"boost_until_end","what":{"select":"this"},"atk":200}]}]' WHERE id = 81059524; -- Des Volstgalph
