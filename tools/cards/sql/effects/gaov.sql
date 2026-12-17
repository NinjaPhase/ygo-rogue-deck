-- Declarative effects for the opponent cards first printed in Galactic Overlord (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/gaov.sql
-- Re-running is safe: each statement overwrites the card's effects.

UPDATE cards SET effects = '[{"trigger":{"on":"direct_damage"},"optional":true,"operation":[{"op":"level_up","what":{"select":"this"},"by":1},{"op":"boost_until_end","what":{"select":"this"},"atk":500,"lasts":"forever"}]}]' WHERE id = 38520918; -- Ancient Dragon
