-- Declarative effects for the opponent cards first printed in Order of Chaos (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/orcs.sql
-- Re-running is safe: each statement overwrites the card's effects.

UPDATE cards SET effects = '[{"trigger":{"on":"quick"},"operation":[{"op":"roll_die","cases":[{"on":[2,3,4],"then":[{"op":"pick","name":"st","count":1,"prompt":"Choose a Spell/Trap to destroy","filter":{"zone":["spell_trap","field"],"kind_not":"monster"}},{"op":"destroy","what":{"select":"chosen","name":"st"}}]},{"on":[5],"then":[{"op":"pick","name":"st","count":2,"prompt":"Choose 2 Spells/Traps to destroy","filter":{"zone":["spell_trap","field"],"kind_not":"monster"}},{"op":"destroy","what":{"select":"chosen","name":"st"}}]},{"on":[1,6],"then":[{"op":"damage","to":"you","amount":1000}]}]}]}]' WHERE id = 3493058; -- Dicephoon
