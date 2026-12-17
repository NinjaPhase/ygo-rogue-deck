-- Declarative effects for the opponent cards first printed in Shonen Jump Vol. 5, Issue 11 promotional card (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/jump07a.sql
-- Re-running is safe: each statement overwrites the card's effects.

UPDATE cards SET effects = '[{"trigger":{"on":"no_special"}},{"trigger":{"on":"passive"},"statics":[{"static":"tributes_required","count":3},{"static":"above_top_atk","by":100}]},{"trigger":{"on":"normal_summoned"},"operation":[{"op":"activation_lock","to":"opponent","cards":"spell_traps","their_turns":2}]}]' WHERE id = 21208154; -- The Wicked Avatar
