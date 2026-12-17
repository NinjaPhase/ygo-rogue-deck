-- Declarative effects for the opponent cards first printed in Shonen Jump Vol. 6, Issue 1 promotional card (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/jump08.sql
-- Re-running is safe: each statement overwrites the card's effects.

UPDATE cards SET effects = '[{"trigger":{"on":"no_special"}},{"trigger":{"on":"passive"},"statics":[{"static":"tributes_required","count":3},{"static":"halve_others"}]}]' WHERE id = 62180201; -- The Wicked Dreadroot
