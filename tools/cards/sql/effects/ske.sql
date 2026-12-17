-- Declarative effects for Starter Deck: Kaiba Evolution (see core/src/effects.rs).
-- Import the deck first:
--   python tools/cards/import_set.py "Starter Deck: Kaiba Evolution" --code SKE --kind deck \
--       --source yugipedia --region EN --released 2004-03-01
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/ske.sql
-- Re-running is safe: each statement overwrites the card's effects.
-- Only Kaiser Sea Horse and Shadow Spell are new here.

UPDATE cards SET effects = '[{"trigger":{"on":"passive"},"statics":[{"static":"double_tribute","filter":{"attribute":"light"}}]}]' WHERE id = 17444133; -- Kaiser Sea Horse
-- Bound to its monster: destroyed when it leaves the field.
UPDATE cards SET effects = '[{"trigger":{"on":"quick"},"choose":[{"name":"target","prompt":"Choose a face-up monster your opponent controls","filter":{"zone":["monster"],"controller":"opponent","face_up":true},"min":1}],"operation":[{"op":"bind"},{"op":"no_attack_while","what":{"select":"targets"},"lock_position":true}],"statics":[{"static":"boost","filter":{"zone":["monster"],"controller":"any","bound_by_this":true},"atk":-700}]}]' WHERE id = 29267084; -- Shadow Spell
