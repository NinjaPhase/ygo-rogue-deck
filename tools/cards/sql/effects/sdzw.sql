-- Declarative effects for the Yami Yugi and Seto Kaiba booster cards first printed in Zombie World Structure Deck (see core/src/effects.rs).
-- A partial set: import its cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/sdzw.sql
-- Re-running is safe: each statement overwrites the card's effects.

UPDATE cards SET effects = '[{"trigger":{"on":"quick"},"condition":[{"if":"count","filter":{"zone":["spell_trap","field"],"controller":"opponent","kind":"spell","face_up":true},"min":1}],"operation":[{"op":"destroy","what":{"select":"all","filter":{"zone":["spell_trap","field"],"controller":"opponent","kind":"spell","face_up":true}}},{"op":"damage","to":"opponent","amount":{"last_each":"opponent","each":500}}]}]' WHERE id = 93260132; -- Spell Shattering Arrow
