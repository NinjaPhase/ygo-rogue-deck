-- Declarative effects for the opponent cards first printed in World Championship 2010 Card Pack (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/wcpp.sql
-- Re-running is safe: each statement overwrites the card's effects.

UPDATE cards SET effects = '[{"trigger":{"on":"fusion"},"materials":[{"ids":[88819587]},{"ids":[64428736]}]},{"trigger":{"on":"passive"},"statics":[{"static":"direct_attack_while","needs":{"zone":["monster"],"controller":"opponent","face_up":true},"unless":[{"zone":["monster"],"controller":"opponent","face_up":true,"any_of":[{"attribute":"dark"},{"attribute":"light"},{"attribute":"wind"},{"attribute":"divine"}]}]}]}]' WHERE id = 3366982; -- Alligator's Sword Dragon
-- The user always gains the LP (EDOPro: either player).
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"player_target":true,"operation":[{"op":"recover","to":"you","amount":200}]}]' WHERE id = 58074572; -- Mooyan Curry
UPDATE cards SET effects = '[{"trigger":{"on":"ignition"},"cost":[{"op":"pay_lp","amount":1000}],"choose":[{"name":"target","prompt":"Choose Polymerization in your GY","filter":{"zone":["grave"],"controller":"you","ids":[24094653]},"min":1}],"operation":[{"op":"add_to_hand","what":{"select":"targets"}}]}]' WHERE id = 84133008; -- Monster Eye
