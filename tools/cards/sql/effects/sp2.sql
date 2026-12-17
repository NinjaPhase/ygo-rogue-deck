-- Declarative effects for the opponent cards first printed in Shadow of Infinity Sneak Peek Participation Card (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/sp2.sql
-- Re-running is safe: each statement overwrites the card's effects.

-- Only the Special Summon: the redirect, onto another of the attacker's own monsters, isn't done (the engine can't battle a player's own monster).
UPDATE cards SET effects = '[{"trigger":{"on":"ignition"},"condition":[{"if":"free_zones","min":1}],"choose":[{"name":"target","prompt":"Choose La Jinn the Mystical Genie of the Lamp to Special Summon","filter":{"zone":["hand"],"controller":"you","ids":[97590747]},"min":1}],"operation":[{"op":"if","cond":[{"if":"this","filter":{"zone":["monster"],"face_up":true}}],"then":[{"op":"special_summon","what":{"select":"targets"}}]}]}]' WHERE id = 54912977; -- Ancient Lamp
