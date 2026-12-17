-- Declarative effects for Starter Deck: Yugi Evolution (see core/src/effects.rs).
-- Import the deck first:
--   python tools/cards/import_set.py "Starter Deck: Yugi Evolution" --code SYE --kind deck \
--       --source yugipedia --region EN --released 2004-03-01
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/sye.sql
-- Re-running is safe: each statement overwrites the card's effects.
-- Only Black Luster Soldier (a Ritual Monster, no effect) and its Ritual
-- are new here.

UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"choose":[{"name":"monster","prompt":"Choose Black Luster Soldier in your hand","filter":{"zone":["hand"],"controller":"you","ids":[5405694]},"min":1}],"operation":[{"op":"ritual_summon"}]}]' WHERE id = 55761792; -- Black Luster Ritual
