-- Declarative effects for the Yami Yugi and Seto Kaiba booster cards first printed in Millennium Pack (see core/src/effects.rs).
-- A partial set: import its cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/mil1.sql
-- Re-running is safe: each statement overwrites the card's effects.

-- "Your opponent takes no damage": none from your cards and effects (Hallowed Life Barrier's).
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"once_per_turn_by_name":true,"condition":[{"if":"no_special_summons_this_turn"}],"operation":[{"op":"draw","count":3,"until":true},{"op":"no_damage_this_turn","to":"opponent"},{"op":"no_special_summon_this_turn"},{"op":"later","at":"end_phase","then":[{"op":"send_to_grave","what":{"select":"all","filter":{"zone":["hand"],"controller":"you"}}}]}]}]' WHERE id = 59750328; -- Card of Demise
