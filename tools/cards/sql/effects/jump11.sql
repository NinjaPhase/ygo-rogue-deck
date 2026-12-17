-- Declarative effects for the opponent cards first printed in Shonen Jump Vol. 9, Issue 1 promotional card (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/jump11.sql
-- Re-running is safe: each statement overwrites the card's effects.

-- The LP are paid as the effect resolves; Traps only can't be activated in response to its Normal Summon.
UPDATE cards SET effects = '[{"trigger":{"on":"no_special"}},{"trigger":{"on":"passive"},"statics":[{"static":"tributes_required","count":3},{"static":"no_traps_on_normal_summon"}]},{"trigger":{"on":"normal_summoned"},"optional":true,"condition":[{"if":"lp_at_least","lp":101}],"operation":[{"op":"set_base_stats","what":{"select":"this"},"atk":{"lp_above":100},"def":{"lp_above":100}},{"op":"pay_lp","amount":{"lp_above":100}}]},{"trigger":{"on":"ignition"},"cost":[{"op":"pay_lp","amount":1000}],"choose":[{"name":"target","prompt":"Choose a monster to destroy","filter":{"zone":["monster"]},"min":1}],"operation":[{"op":"destroy","what":{"select":"targets"}}]}]' WHERE id = 10000010; -- The Winged Dragon of Ra
