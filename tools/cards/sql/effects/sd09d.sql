-- Declarative effects for the shop-pack cards first printed in Structure Deck: Dinosaur's Rage (see core/src/effects.rs).
-- A partial set: import its cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/sd09d.sql
-- Re-running is safe: each statement overwrites the card's effects.
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"operation":[{"op":"field_boost","races":["dinosaur"],"atk":300,"def":300}]}]' WHERE id = 10080320; -- Jurassic World
