-- Declarative effects for the opponent cards first printed in Weekly Shonen Jump Alpha July 2012 membership promotional card (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/jump12.sql
-- Re-running is safe: each statement overwrites the card's effects.

-- Only Traps can't be activated in response to its Normal Summon; it can be Normal Set.
UPDATE cards SET effects = '[{"trigger":{"on":"passive"},"statics":[{"static":"tributes_required","count":3},{"static":"no_traps_on_normal_summon"},{"static":"stats_per","each":1000,"per":{"zone":["hand"],"controller":"you"}}]},{"trigger":{"on":"end_phase"},"once_per_turn":true,"condition":[{"if":"this","filter":{"special_summoned":true}}],"operation":[{"op":"send_to_grave","what":{"select":"this"}}]},{"trigger":{"on":"any_monster_summoned"},"condition":[{"if":"trigger_card","filter":{"controller":"opponent","position":"attack"}}],"operation":[{"op":"boost_until_end","what":{"select":"trigger_card"},"atk":-2000,"lasts":"forever"},{"op":"if","cond":[{"if":"trigger_card","filter":{"atk_max":0}}],"then":[{"op":"destroy","what":{"select":"trigger_card"}}]}]}]' WHERE id = 10000020; -- Slifer the Sky Dragon
