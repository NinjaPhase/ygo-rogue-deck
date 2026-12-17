-- Declarative effects for the opponent cards first printed in Cybernetic Revolution Sneak Peek Participation Card (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/sp1.sql
-- Re-running is safe: each statement overwrites the card's effects.

-- Summoned in Attack Position (EDOPro lets the player choose).
UPDATE cards SET effects = '[{"trigger":{"on":"quick"},"condition":[{"if":"phase","phases":["main1","main2"]},{"if":"free_zones","min":1}],"operation":[{"op":"trap_monster","atk":1600,"def":1800,"level":4,"race":"reptile","attribute":"earth"}]}]' WHERE id = 28649820; -- Embodiment of Apophis
