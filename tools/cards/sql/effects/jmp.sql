-- Declarative effects for the opponent cards first printed in Shonen Jump Vol. 4, Issue 1 promotional card (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/jmp.sql
-- Re-running is safe: each statement overwrites the card's effects.

UPDATE cards SET effects = '[{"trigger":{"on":"fusion"},"materials":[{"ids":[89631139]},{"ids":[89631139]},{"ids":[89631139]}]}]' WHERE id = 23995346; -- Blue-Eyes Ultimate Dragon
