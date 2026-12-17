-- Declarative effects for Structure Deck: Zombie Madness (see core/src/effects.rs).
-- Import the deck first:
--   python tools/cards/import_set.py "Structure Deck: Zombie Madness" --code SD2 --kind deck \
--       --source yugipedia --region EN --released 2005-01-01
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/sd2.sql
-- Re-running is safe: each statement overwrites the card's effects.
-- Only Vampire Genesis is new here.

-- Summoned only by banishing a Vampire Lord you control. Its effect targets
-- a Zombie in the GY with a lower Level than the one discarded.
UPDATE cards SET effects = '[{"trigger":{"on":"special_only"}},{"trigger":{"on":"passive"},"statics":[{"static":"only_summoned_by"}]},{"trigger":{"on":"ignition"},"from":"hand","no_chain":true,"choose":[{"name":"cost","prompt":"Choose a face-up Vampire Lord you control to banish","filter":{"zone":["monster"],"controller":"you","face_up":true,"ids":[53839837]},"min":1}],"cost":[{"op":"banish","what":{"select":"chosen","name":"cost"}}],"operation":[{"op":"special_summon","what":{"select":"this"},"proper":true}]},{"trigger":{"on":"ignition"},"once_per_turn":true,"condition":[{"if":"free_zones","min":1}],"choose":[{"name":"cost","prompt":"Choose a Zombie monster in your hand to discard","filter":{"zone":["hand"],"controller":"you","kind":"monster","race":"zombie"},"min":1},{"name":"target","prompt":"Choose a lower-Level Zombie monster in your GY to Special Summon","filter":{"zone":["grave"],"controller":"you","kind":"monster","race":"zombie","summonable":true},"min":1,"level_below_of":"cost"}],"cost":[{"op":"discard","what":{"select":"chosen","name":"cost"}}],"operation":[{"op":"special_summon","what":{"select":"chosen","name":"target"}}]}]' WHERE id = 22056710; -- Vampire Genesis
