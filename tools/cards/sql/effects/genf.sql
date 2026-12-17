-- Declarative effects for the opponent cards first printed in Generation Force (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/genf.sql
-- Re-running is safe: each statement overwrites the card's effects.

UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"condition":[{"if":"free_zones","min":1}],"choose":[{"name":"target","prompt":"Choose a Level 3 or lower Fish, Sea Serpent or Aqua monster in your GY","filter":{"zone":["grave"],"controller":"you","kind":"monster","level_max":3,"any_of":[{"race":"fish"},{"race":"seaserpent"},{"race":"aqua"}]},"min":1}],"operation":[{"op":"special_summon","what":{"select":"targets"},"position":"defense"}]}]' WHERE id = 33057951; -- Surface
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"condition":[{"if":"count","filter":{"zone":["banished"],"controller":"you","kind":"monster","any_of":[{"race":"fish"},{"race":"seaserpent"},{"race":"aqua"}]},"min":3}],"choose":[{"name":"target","prompt":"Choose a card on the field to banish","filter":{"zone":["monster","spell_trap","field"]},"min":1}],"operation":[{"op":"banish","what":{"select":"targets"}}]}]' WHERE id = 32703716; -- Fish and Kicks
