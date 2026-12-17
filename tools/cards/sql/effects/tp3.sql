-- Declarative effects for Tournament Pack: 3rd Season (see core/src/effects.rs).
-- Import the set first:
--   python tools/cards/import_set.py "Tournament Pack: 3rd Season" --code TP3 --source yugipedia \
--       --image TP3-BoosterNA.png --price 100 --pack-size 3 --released 2003-03-01
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/tp3.sql
-- Re-running is safe: each statement overwrites the card's effects.
-- Only Needle Worm and Anti Raigeki are new here.

-- A 3-card pack: 2 Commons and a Rare or better.
UPDATE sets SET short_print_chance = 0,
    rare_odds = '{"rare":75,"super":16,"ultra":8}' WHERE code = 'TP3';

UPDATE cards SET effects = '[{"trigger":{"on":"flip"},"operation":[{"op":"send_to_grave","what":{"select":"all","filter":{"zone":["deck"],"controller":"opponent","top":5}}}]}]' WHERE id = 81843628; -- Needle Worm
-- Answers the opponent's Raigeki: negated, and their monsters are destroyed.
UPDATE cards SET effects = '[{"trigger":{"on":"opponent_activates"},"condition":[{"if":"chain_last_activation","filter":{"ids":[12580477]}}],"operation":[{"op":"negate"},{"op":"if_done","then":[{"op":"destroy","what":{"select":"all","filter":{"zone":["monster"],"controller":"opponent"}}}]}]}]' WHERE id = 42364257; -- Anti Raigeki
