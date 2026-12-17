-- Declarative effects for the opponent cards first printed in Structure Deck: Warrior's Triumph (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/sd5.sql
-- Re-running is safe: each statement overwrites the card's effects.

UPDATE cards SET effects = '[{"trigger":{"on":"destroyed_by_battle"},"optional":true,"choose":[{"name":"target","prompt":"Choose an EARTH Warrior monster with 1500 or less ATK to Special Summon","filter":{"zone":["deck"],"controller":"you","kind":"monster","race":"warrior","attribute":"earth","atk_max":1500},"min":1}],"operation":[{"op":"special_summon","what":{"select":"targets"},"position":"attack"}]}]' WHERE id = 5438492; -- Warrior Lady of the Wasteland
