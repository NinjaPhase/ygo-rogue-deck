-- Declarative effects for the opponent cards first printed in Structure Deck: Spellcaster's Judgment (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/sd6.sql
-- Re-running is safe: each statement overwrites the card's effects.

-- The last destruction only offers the opponent's monsters.
UPDATE cards SET effects = '[{"trigger":{"on":"quick"},"condition":[{"if":"count","filter":{"zone":["monster"],"controller":"you","face_up":true,"race":"spellcaster"},"min":1},{"if":"count","filter":{"zone":["hand"],"controller":"you","kind":"monster","race":"spellcaster"},"min":1}],"choose":[{"name":"target","prompt":"Choose a monster of yours to Tribute","filter":{"zone":["monster"],"controller":"you"},"min":1}],"operation":[{"op":"tribute","what":{"select":"targets"}},{"op":"pick","name":"sc","good":true,"prompt":"Choose a Spellcaster monster to Special Summon","filter":{"zone":["hand"],"controller":"you","kind":"monster","race":"spellcaster"}},{"op":"special_summon","what":{"select":"chosen","name":"sc"}},{"op":"if_done","then":[{"op":"pick","name":"d","up_to":true,"prompt":"You can choose a monster to destroy","filter":{"zone":["monster"],"controller":"opponent"}},{"op":"destroy","what":{"select":"chosen","name":"d"}}]}]}]' WHERE id = 28553439; -- Magical Dimension
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"statics":[{"static":"no_attack","controller":"any"}],"lasts":{"end_phases":2,"of":"opponent"}}]' WHERE id = 58775978; -- Nightmare's Steelcage

-- Control is given only if the first target was destroyed.
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"choose":[{"name":"theirs","prompt":"Choose a monster your opponent controls to destroy","filter":{"zone":["monster"],"controller":"opponent"},"min":1},{"name":"mine","prompt":"Choose a monster you control to give to your opponent","filter":{"zone":["monster"],"controller":"you"},"min":1}],"operation":[{"op":"destroy","what":{"select":"chosen","name":"theirs"}},{"op":"if_done","then":[{"op":"give_control","what":{"select":"chosen","name":"mine"}}]}]}]' WHERE id = 25774450; -- Mystic Box
