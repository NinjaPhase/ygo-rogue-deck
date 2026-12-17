-- Declarative effects for the opponent cards first printed in The Dark Emperor Structure Deck (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/sdde.sql
-- Re-running is safe: each statement overwrites the card's effects.

UPDATE cards SET effects = '[{"trigger":{"on":"normal_summoned"},"condition":[{"if":"this","filter":{"tributes_min":1}}],"choose":[{"name":"target","prompt":"Choose a card on the field to banish","filter":{"zone":["monster","spell_trap","field"]},"min":1}],"operation":[{"op":"banish","what":{"select":"targets"}},{"op":"if","cond":[{"if":"last_is","filter":{"kind":"monster","attribute":"dark"}}],"then":[{"op":"damage","to":"opponent","amount":1000}]}]}]' WHERE id = 9748752; -- Caius the Shadow Monarch
