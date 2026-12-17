-- Declarative effects for the opponent cards first printed in Structure Deck: Marik (TCG) (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/sdma.sql
-- Re-running is safe: each statement overwrites the card's effects.

UPDATE cards SET effects = '[{"trigger":{"on":"passive"},"statics":[{"static":"destroyed_if","unless":true,"needs":{"zone":["spell_trap"],"controller":"you","face_up":true,"ids":[29762407]}},{"static":"banish_battle_kills"}]},{"trigger":{"on":"destroys_by_battle"},"operation":[{"op":"boost_until_end","what":{"select":"this"},"atk":500,"lasts":"forever"}]}]' WHERE id = 89194033; -- Mystical Beast of Serket
-- Every Trap can be activated the turn it was Set, not only one per turn.
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"statics":[{"static":"traps_the_turn_set"}]},{"trigger":{"on":"ignition"},"on_field":true,"once_per_turn":true,"choose":[{"name":"cost","prompt":"Choose Mystical Beast of Serket to send to the GY","filter":{"zone":["monster"],"controller":"you","face_up":true,"ids":[89194033]},"min":1}],"cost":[{"op":"send_to_grave","what":{"select":"chosen","name":"cost"}},{"op":"send_to_grave","what":{"select":"this"}}],"operation":[{"op":"pick","name":"m","good":true,"prompt":"Choose a monster to Special Summon","filter":{"zone":["hand","deck","extra"],"controller":"you","kind":"monster"}},{"op":"special_summon","what":{"select":"chosen","name":"m"}}]}]' WHERE id = 29762407; -- Temple of the Kings
