-- Declarative effects for the opponent cards first printed in Tactical Evolution (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/taev.sql
-- Re-running is safe: each statement overwrites the card's effects.

-- The Mask of Remnants is equipped only to a face-up monster the opponent controls (EDOPro: any face-up monster on the field).
UPDATE cards SET effects = '[{"trigger":{"on":"special_only"}},{"trigger":{"on":"ignition"},"from":"hand","no_chain":true,"choose":[{"name":"mask","prompt":"Choose Grand Tiki Elder or Melchid the Four-Face Beast to tribute","filter":{"zone":["monster"],"controller":"you","ids":[13676474,86569121]},"min":1},{"name":"other","prompt":"Choose another monster to tribute","filter":{"zone":["monster"],"controller":"you"},"min":1}],"cost":[{"op":"tribute","what":{"select":"targets"}}],"operation":[{"op":"special_summon","what":{"select":"this"},"proper":true}]},{"trigger":{"on":"left_field_to_grave"},"operation":[{"op":"pick","name":"mask","prompt":"Choose The Mask of Remnants to equip","filter":{"zone":["deck"],"controller":"you","ids":[22610082]},"good":true},{"op":"pick","name":"to","prompt":"Choose a monster to equip The Mask of Remnants to","filter":{"zone":["monster"],"controller":"opponent","face_up":true},"good":true},{"op":"equip_taking","what":{"select":"chosen","name":"mask"},"to":{"select":"chosen","name":"to"}}]}]' WHERE id = 48948935; -- Masked Beast Des Gardius
-- Activated from the hand (or Set), it only shuffles itself into the Deck; as an Equip Card it comes only from Masked Beast Des Gardius (equip_taking).
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"operation":[{"op":"to_deck","what":{"select":"this"},"shuffle":true}]}]' WHERE id = 22610082; -- The Mask of Remnants
