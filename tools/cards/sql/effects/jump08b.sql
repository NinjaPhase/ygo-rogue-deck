-- Declarative effects for the opponent cards first printed in Shonen Jump Vol. 6, Issue 3 promotional card (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/jump08b.sql
-- Re-running is safe: each statement overwrites the card's effects.

-- Its effects for what the Counter Trap negated resolve as part of its summon (not as a chain of their own), and their targets are chosen as they resolve.
UPDATE cards SET effects = '[{"trigger":{"on":"counter_negated"},"from":"hand","optional":true,"operation":[{"op":"special_summon","what":{"select":"this"},"proper":true},{"op":"if_done","then":[{"op":"per_negated_kind","spell":[{"op":"damage","to":"opponent","amount":1500}],"trap":[{"op":"pick","name":"trap_target","good":true,"prompt":"Van''Dalgyon: choose a card your opponent controls to destroy","filter":{"zone":["monster","spell_trap","field"],"controller":"opponent"}},{"op":"destroy","what":{"select":"chosen","name":"trap_target"}}],"monster":[{"op":"pick","name":"monster_target","good":true,"prompt":"Van''Dalgyon: choose a monster in your GY to Special Summon","filter":{"zone":["grave"],"controller":"you","kind":"monster"}},{"op":"special_summon","what":{"select":"chosen","name":"monster_target"}}]}]}]}]' WHERE id = 24857466; -- Van'Dalgyon the Dark Dragon Lord
