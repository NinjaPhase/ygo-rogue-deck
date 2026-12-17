-- Declarative effects for the opponent cards first printed in Abyss Rising (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/abyr.sql
-- Re-running is safe: each statement overwrites the card's effects.

-- Flipped in your own turn, it keeps the monster until the End Phase of your next turn.
UPDATE cards SET effects = '[{"trigger":{"on":"flip"},"choose":[{"name":"target","prompt":"Choose an opponent''s Machine monster to take control of","filter":{"zone":["monster"],"controller":"opponent","face_up":true,"race":"machine"},"min":1}],"operation":[{"op":"take_control","what":{"select":"targets"}},{"op":"later","at":"own_end","then":[{"op":"give_control","what":{"select":"targets"}}]}]},{"trigger":{"on":"destroyed_by_battle"},"operation":[{"op":"boost_until_end","what":{"select":"trigger_card"},"atk":-500,"lasts":"forever","def":-500}]}]' WHERE id = 7914843; -- Electromagnetic Bagworm
