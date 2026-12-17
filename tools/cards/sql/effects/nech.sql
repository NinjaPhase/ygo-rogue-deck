-- Declarative effects for the opponent cards first printed in The New Challengers (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/nech.sql
-- Re-running is safe: each statement overwrites the card's effects.

-- It goes on the chain to answer the effect (EDOPro: it applies as the effect resolves).
UPDATE cards SET effects = '[{"trigger":{"on":"opponent_activates"},"once_per_turn_by_name":true,"condition":[{"if":"this","filter":{"face_up":true}}],"operation":[{"op":"coin","times":2,"need":2,"then":[{"op":"negate"}]}]}]' WHERE id = 86767655; -- Ms. Judge
