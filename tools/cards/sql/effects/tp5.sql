-- Declarative effects for Tournament Pack 5 (see core/src/effects.rs).
-- Import the set first:
--   python tools/cards/import_set.py "Tournament Pack 5" --code TP5 --source yugipedia --region EN \
--       --image TP5-BoosterEN.png --price 100 --pack-size 3 --released 2004-11-01
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/tp5.sql
-- Re-running is safe: each statement overwrites the card's effects.
-- Only Luminous Soldier and Magical Thorn are new here.

-- A 3-card pack: 2 Commons and a Rare or better.
UPDATE sets SET short_print_chance = 0,
    rare_odds = '{"rare":75,"super":16,"ultra":8}' WHERE code = 'TP5';

UPDATE cards SET effects = '[{"trigger":{"on":"passive"},"statics":[{"static":"battle_boost","vs":{"attribute":"dark"},"atk":500,"defending":true}]}]' WHERE id = 57482479; -- Luminous Soldier
-- 500 for each card discarded from the opponent's hand.
UPDATE cards SET effects = '[{"trigger":{"on":"quick"}},{"trigger":{"on":"whenever","event":"discard","who":"opponent"},"operation":[{"op":"damage","to":"opponent","amount":{"event_count":500}}]}]' WHERE id = 53119267; -- Magical Thorn
