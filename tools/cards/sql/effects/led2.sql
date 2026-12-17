-- Declarative effects for the opponent cards first printed in Legendary Duelists: Ancient Millennium (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/led2.sql
-- Re-running is safe: each statement overwrites the card's effects.

-- Proton Blast's effect resolves as a chain link of its own right after the coin-tossing effect. The GY effect is used by itself (not optional), only for its owner's own effects, as the coins are tossed.
UPDATE cards SET effects = '[{"trigger":{"on":"quick"},"statics":[{"static":"all_heads_from_grave"}]},{"trigger":{"on":"coins_resolved"},"operation":[{"op":"if_heads","min":1,"then":[{"op":"damage","to":"opponent","amount":500}]},{"op":"if_heads","min":2,"then":[{"op":"pick","name":"d","prompt":"Proton Blast: choose a card your opponent controls to destroy","filter":{"zone":["monster","spell_trap","field"],"controller":"opponent"}},{"op":"destroy","what":{"select":"chosen","name":"d"}}]},{"op":"if_heads","min":3,"then":[{"op":"reveal_hand","of":"opponent"},{"op":"pick","name":"h","by":"you","prompt":"Proton Blast: choose a card in your opponent''s hand to discard","filter":{"zone":["hand"],"controller":"opponent"},"good":true},{"op":"discard","what":{"select":"chosen","name":"h"}}]}]}]' WHERE id = 49511705; -- Proton Blast
