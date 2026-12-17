-- Declarative effects for the Yami Yugi and Seto Kaiba booster cards first printed in Shonen Jump Vol. 7, Issue 1 promotional card (see core/src/effects.rs).
-- A partial set: import its cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/jump09a.sql
-- Re-running is safe: each statement overwrites the card's effects.

UPDATE cards SET effects = '[{"trigger":{"on":"no_special"}},{"trigger":{"on":"ignition"},"condition":[{"if":"count","filter":{"zone":["monster","spell_trap","field"]},"min":1}],"cost":[{"op":"pay_lp","amount":{"half_lp":"you"}}],"operation":[{"op":"destroy","what":{"select":"all","filter":{"zone":["monster","spell_trap","field"]}},"banish":true},{"op":"boost_until_end","what":{"select":"this"},"atk":300,"per_done":true,"lasts":"forever"}]},{"trigger":{"on":"end_phase"},"once_per_turn":true,"condition":[{"if":"summoned_this_turn"}],"operation":[{"op":"send_to_grave","what":{"select":"this"}}]}]' WHERE id = 64681432; -- Gandora the Dragon of Destruction
