-- Declarative effects for the opponent cards first printed in Battle Pack 3: Monster League (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/bp03.sql
-- Re-running is safe: each statement overwrites the card's effects.

-- The Type and Attribute are declared as the card resolves (EDOPro: as it is activated).
UPDATE cards SET effects = '[{"trigger":{"on":"quick"},"condition":[{"if":"free_zones","min":1}],"declare":[{"declare":"race"},{"declare":"attribute"}],"operation":[{"op":"trap_monster","atk":1800,"def":1000,"level":4,"race":"","attribute":"","declared":true}]}]' WHERE id = 50277973; -- Swamp Mirrorer
