-- Declarative effects for Structure Deck: Blaze of Destruction (see core/src/effects.rs).
-- Import the deck first:
--   python tools/cards/import_set.py "Structure Deck: Blaze of Destruction" --code SD3 --kind deck \
--       --source yugipedia --region EN --released 2005-05-09
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/sd3.sql
-- Re-running is safe: each statement overwrites the card's effects.
-- Only Infernal Flame Emperor is new here.

-- Banish FIRE monsters as the cost, at most as many as the Spell/Trap Cards
-- on the field (max 5); as many Spell/Trap Cards are picked and destroyed as
-- it resolves (not targeted, as in EDOPro).
UPDATE cards SET effects = '[{"trigger":{"on":"no_special"}},{"trigger":{"on":"normal_summoned"},"optional":true,"condition":[{"if":"this","filter":{"tributes_min":1}},{"if":"count","filter":{"zone":["spell_trap","field"]},"min":1}],"choose":[{"name":"cost","prompt":"Choose FIRE monsters in your GY to banish (up to the Spells/Traps on the field, max 5)","filter":{"zone":["grave"],"controller":"you","kind":"monster","attribute":"fire","sp_elim":true},"min":1,"max":5,"max_count":{"zone":["spell_trap","field"]}}],"cost":[{"op":"banish","what":{"select":"chosen","name":"cost"}}],"operation":[{"op":"pick","name":"st","by":"you","prompt":"Infernal Flame Emperor: choose Spell/Trap Cards to destroy","filter":{"zone":["spell_trap","field"]},"count":{"chosen":"cost","each":1}},{"op":"destroy","what":{"select":"chosen","name":"st"}}]}]' WHERE id = 19847532; -- Infernal Flame Emperor
