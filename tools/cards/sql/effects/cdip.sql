-- Declarative effects for the opponent cards first printed in Cyberdark Impact (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/cdip.sql
-- Re-running is safe: each statement overwrites the card's effects.

UPDATE cards SET effects = '[{"trigger":{"on":"ignition"},"choose":[{"name":"cost","prompt":"Choose a card to discard","filter":{"zone":["hand"],"controller":"you"},"min":1},{"name":"target","prompt":"Choose a card on the field to destroy","filter":{"zone":["monster","spell_trap","field"]},"min":1}],"cost":[{"op":"discard","what":{"select":"chosen","name":"cost"}}],"operation":[{"op":"roll_die","cases":[{"on":[2,3,4,5],"then":[{"op":"destroy","what":{"select":"chosen","name":"target"}}]}]}]}]' WHERE id = 84290642; -- Snipe Hunter
