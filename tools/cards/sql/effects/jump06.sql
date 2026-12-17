-- Declarative effects for the Yami Yugi and Seto Kaiba booster cards first printed in Shonen Jump Vol. 4, Issue 11 promotional card (see core/src/effects.rs).
-- A partial set: import its cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/jump06.sql
-- Re-running is safe: each statement overwrites the card's effects.

UPDATE cards SET effects = '[{"trigger":{"on":"passive"},"statics":[{"static":"protect_from_attack","filter":{"face_up":true,"race":"spellcaster"}}]}]' WHERE id = 80304126; -- Magician's Valkyria
