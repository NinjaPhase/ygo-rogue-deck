-- Declarative effects for the shop-pack cards first printed in Structure Deck: Dragon's Roar (see core/src/effects.rs).
-- A partial set: import its cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/sd1.sql
-- Re-running is safe: each statement overwrites the card's effects.
UPDATE cards SET effects = '[{"trigger":{"on":"special_only"}},{"trigger":{"on":"ignition"},"from":"hand","no_chain":true,"choose":[{"name":"cost","prompt":"Choose a Red-Eyes Black Dragon to Tribute","filter":{"zone":["monster"],"controller":"you","face_up":true,"ids":[74677422]},"min":1}],"cost":[{"op":"tribute","what":{"select":"chosen","name":"cost"}}],"operation":[{"op":"special_summon","what":{"select":"this"},"proper":true}]},{"trigger":{"on":"passive"},"statics":[{"static":"only_summoned_by","ids":[]},{"static":"boost","this":true,"atk":300,"per":{"zone":["grave"],"controller":"you","kind":"monster","race":"dragon"}}]}]' WHERE id = 96561011; -- Red-Eyes Darkness Dragon
