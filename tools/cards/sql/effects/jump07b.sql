-- Declarative effects for the shop-pack cards first printed in Shonen Jump Vol. 5, Issue 1 promotional card (see core/src/effects.rs).
-- A partial set: import its cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/jump07b.sql
-- Re-running is safe: each statement overwrites the card's effects.
-- A duel here is the Match: winning it is winning the Match.
UPDATE cards SET effects = '[{"trigger":{"on":"no_special"}},{"trigger":{"on":"passive"},"statics":[{"static":"tributes_required","count":3,"filter":{"race":"dragon"}}]}]' WHERE id = 44910027; -- Victory Dragon
