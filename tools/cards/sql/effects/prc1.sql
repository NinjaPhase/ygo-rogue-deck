-- Declarative effects for the opponent cards first printed in Premium Collection Tin (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/prc1.sql
-- Re-running is safe: each statement overwrites the card's effects.

UPDATE cards SET effects = '[{"trigger":{"on":"fusion"},"materials":[{"ids":[74677422]},{"ids":[64271667]}]}]' WHERE id = 90660762; -- Meteor Black Dragon
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"choose":[{"name":"monster","prompt":"Choose Fiend''s Mirror in your hand","filter":{"zone":["hand"],"controller":"you","ids":[31890399]},"min":1}],"operation":[{"op":"ritual_summon"}]}]' WHERE id = 81933259; -- Beastly Mirror Ritual
