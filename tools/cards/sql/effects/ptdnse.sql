-- Declarative effects for the opponent cards first printed in Phantom Darkness: Special Edition (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/ptdnse.sql
-- Re-running is safe: each statement overwrites the card's effects.

UPDATE cards SET effects = '[{"trigger":{"on":"passive"},"statics":[{"static":"spell_counter","max":1}]},{"trigger":{"on":"normal_summoned"},"operation":[{"op":"add_counters","what":{"select":"this"}}]},{"trigger":{"on":"ignition"},"choose":[{"name":"target","prompt":"Choose a face-up Trap Card to destroy","filter":{"zone":["spell_trap","monster"],"kind":"trap","face_up":true},"min":1}],"cost":[{"op":"remove_counters","what":{"select":"this"},"count":1}],"operation":[{"op":"destroy","what":{"select":"targets"}}]}]' WHERE id = 5640330; -- Hannibal Necromancer
