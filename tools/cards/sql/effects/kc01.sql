-- Declarative effects for the shop-pack cards first printed in 25th Anniversary Ultimate Kaiba Set (see core/src/effects.rs).
-- A partial set: import its cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/kc01.sql
-- Re-running is safe: each statement overwrites the card's effects.
-- Its second effect only picks a monster on the attacked player's field: attacks on a monster of the attacker's own aren't possible here.
UPDATE cards SET effects = '[{"trigger":{"on":"any_attack"},"once_per_turn_by_name":true,"operation":[{"op":"destroy","what":{"select":"trigger_card"}}]},{"trigger":{"on":"any_attack"},"once_per_turn_by_name":true,"condition":[{"if":"opponents_turn"}],"choose":[{"name":"target","prompt":"Choose a monster to be attacked instead","filter":{"zone":["monster"],"controller":"you","exclude_trigger":true},"min":1}],"operation":[{"op":"redirect_attack"}]},{"trigger":{"on":"any_attack"},"once_per_turn_by_name":true,"condition":[{"if":"your_turn"}],"choose":[{"name":"target","prompt":"Choose a monster to be attacked instead","filter":{"zone":["monster"],"controller":"opponent","exclude_trigger":true},"min":1}],"operation":[{"op":"redirect_attack"}]}]' WHERE id = 3103067; -- Attack Guidance Armor
