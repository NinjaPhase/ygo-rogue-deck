-- Declarative effects for the shop-pack cards first printed in Raging Battle (see core/src/effects.rs).
-- A partial set: import its cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/rgbt.sql
-- Re-running is safe: each statement overwrites the card's effects.
UPDATE cards SET effects = '[{"trigger":{"on":"opponent_activates"},"condition":[{"if":"chain_last_damages","who":"you"}],"operation":[{"op":"change_damage","reflect":true}]}]' WHERE id = 76714458; -- Spell of Pain
