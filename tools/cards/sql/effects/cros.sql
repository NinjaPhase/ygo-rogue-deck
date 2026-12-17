-- Declarative effects for the shop-pack cards first printed in Crossed Souls (see core/src/effects.rs).
-- A partial set: import its cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/cros.sql
-- Re-running is safe: each statement overwrites the card's effects.
-- Used by the next Machine Fusion Summon this turn that takes a material from the GY.
UPDATE cards SET effects = '[{"trigger":{"on":"quick"},"once_per_turn_by_name":true,"cost":[{"op":"pay_lp","amount":{"half_lp":"you"}}],"operation":[{"op":"fusion_banish_this_turn","fusion":{"race":"machine","subtype":"fusion"}}]}]' WHERE id = 58199906; -- Cybernetic Fusion Support
