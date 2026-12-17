-- Declarative effects for Tournament Pack 4 (see core/src/effects.rs).
-- Import the set first:
--   python tools/cards/import_set.py "Tournament Pack 4" --code TP4 --source yugipedia \
--       --image TP4-BoosterNA.png --price 100 --pack-size 3 --released 2003-10-01
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/tp4.sql
-- Re-running is safe: each statement overwrites the card's effects.
-- Only Royal Decree is new here.

-- A 3-card pack: 2 Commons and a Rare or better.
UPDATE sets SET short_print_chance = 0,
    rare_odds = '{"rare":75,"super":16,"ultra":8}' WHERE code = 'TP4';

-- Other Traps can still be activated; their effects are negated.
UPDATE cards SET effects = '[{"trigger":{"on":"quick"},"statics":[{"static":"negate","filter":{"kind":"trap"}}]}]' WHERE id = 51452091; -- Royal Decree
