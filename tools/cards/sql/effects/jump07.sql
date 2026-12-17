-- Declarative effects for the opponent cards first printed in Shonen Jump Vol. 5, Issue 9 promotional card (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/jump07.sql
-- Re-running is safe: each statement overwrites the card's effects.

UPDATE cards SET effects = '[{"trigger":{"on":"no_special"}},{"trigger":{"on":"passive"},"statics":[{"static":"tributes_required","count":3},{"static":"stats_per","each":1000,"per":{"zone":["monster","spell_trap","field"],"controller":"opponent"}}]},{"trigger":{"on":"sent_to_grave"},"condition":[{"if":"this","filter":{"grave":{"destroyed":true,"from_monster_zone":true}}}],"operation":[{"op":"destroy","what":{"select":"all","filter":{"zone":["monster","spell_trap","field"]}}}]},{"trigger":{"on":"ignition"},"operation":[{"op":"destroy","what":{"select":"this"}}]}]' WHERE id = 57793869; -- The Wicked Eraser
