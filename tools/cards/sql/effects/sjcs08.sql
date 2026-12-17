-- Declarative effects for the opponent cards first printed in Shonen Jump Championship 2008 Prize Card (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/sjcs08.sql
-- Re-running is safe: each statement overwrites the card's effects.

-- It answers the opponent's monster effects only.
UPDATE cards SET effects = '[{"trigger":{"on":"no_special"}},{"trigger":{"on":"chaining"},"condition":[{"if":"chain_last","filter":{"kind":"monster"}}],"cost":[{"op":"tribute","what":{"select":"this"}}],"operation":[{"op":"negate"}]}]' WHERE id = 78700060; -- Doomcaliber Knight
