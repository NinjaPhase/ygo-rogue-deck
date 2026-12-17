-- Declarative effects for the opponent cards first printed in Legendary Collection 3: Yugi's World (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/lc03.sql
-- Re-running is safe: each statement overwrites the card's effects.

-- It can't be destroyed by card effects at all (EDOPro: once per turn).
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"once_per_duel":true,"operation":[{"op":"destroy","what":{"select":"all","filter":{"zone":["monster"],"controller":"you","special_summoned":true}}},{"op":"field_boost","filter":{"controller":"you"},"atk":500}],"statics":[{"static":"no_extra_deck_summons"},{"static":"no_effect_destruction"},{"static":"while","cond":[{"if":"count","filter":{"zone":["monster"],"controller":"you","face_up":true,"position":"attack"},"min":2}],"statics":[{"static":"protect_from_attack","filter":{"zone":["monster"],"controller":"you","lowest_atk":true}}]}]}]' WHERE id = 48179391; -- The Seal of Orichalcos
