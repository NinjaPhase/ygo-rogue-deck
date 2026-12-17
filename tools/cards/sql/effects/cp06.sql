-- Declarative effects for the opponent cards first printed in Champion Pack: Game Six (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/cp06.sql
-- Re-running is safe: each statement overwrites the card's effects.

UPDATE cards SET effects = '[{"trigger":{"on":"flip"},"operation":[{"op":"pick","name":"a","prompt":"Choose a card to discard","filter":{"zone":["hand"],"controller":"you"}},{"op":"discard","what":{"select":"chosen","name":"a"}},{"op":"pick","name":"b","prompt":"Choose a card to discard","filter":{"zone":["hand"],"controller":"opponent"},"by":"opponent"},{"op":"discard","what":{"select":"chosen","name":"b"}}]},{"trigger":{"on":"destroyed_by_battle"},"operation":[{"op":"boost_until_end","what":{"select":"trigger_card"},"atk":-500,"lasts":"forever","def":-500}]}]' WHERE id = 39180960; -- Rigorous Reaver
UPDATE cards SET effects = '[{"trigger":{"on":"quick"},"statics":[{"static":"cant_activate","controller":"any","filter":{"ids":[83764718]}}]},{"trigger":{"on":"any_monster_summoned"},"condition":[{"if":"trigger_card","filter":{"summoned_by":[83764718]}}],"operation":[{"op":"send_to_grave","what":{"select":"trigger_card"}}]}]' WHERE id = 78637313; -- Call of Darkness
