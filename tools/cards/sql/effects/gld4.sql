-- Declarative effects for the shop-pack cards first printed in Gold Series 4: Pyramids Edition (see core/src/effects.rs).
-- A partial set: import its cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/gld4.sql
-- Re-running is safe: each statement overwrites the card's effects.
-- A face-down monster has no Type: only face-up Insects.
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"condition":[{"if":"count","filter":{"zone":["monster"],"race":"insect","face_up":true},"min":1}],"operation":[{"op":"destroy","what":{"select":"all","filter":{"zone":["monster"],"race":"insect","face_up":true}}}]}]' WHERE id = 94716515; -- Eradicating Aerosol
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"condition":[{"if":"count","filter":{"zone":["monster"],"race":"fish","face_up":true},"min":1}],"operation":[{"op":"destroy","what":{"select":"all","filter":{"zone":["monster"],"race":"fish","face_up":true}}}]}]' WHERE id = 56606928; -- Eternal Drought
