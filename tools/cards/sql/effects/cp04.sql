-- Declarative effects for the opponent cards first printed in Champion Pack: Game Four (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/cp04.sql
-- Re-running is safe: each statement overwrites the card's effects.

UPDATE cards SET effects = '[{"trigger":{"on":"left_field_to_grave"},"from":"grave","condition":[{"if":"this","filter":{"grave":{"destroyed":true,"by_opponent":true,"not_battle":true,"from_monster_zone":true}}}],"operation":[{"op":"later","at":"next_standby","then":[{"op":"special_summon","what":{"select":"this"}}]}]}]' WHERE id = 77936940; -- Gernia
