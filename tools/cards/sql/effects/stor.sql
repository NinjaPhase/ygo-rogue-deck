-- Declarative effects for the opponent cards first printed in Storm of Ragnarok (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/stor.sql
-- Re-running is safe: each statement overwrites the card's effects.

UPDATE cards SET effects = '[{"trigger":{"on":"summoned"},"operation":[{"op":"set_base_stats","what":{"select":"this"},"atk":550,"def":600},{"op":"later","at":"next_end","then":[{"op":"set_base_stats","what":{"select":"this"},"atk":2200,"def":2400}]}]}]' WHERE id = 43530283; -- Hourglass of Courage
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"choose":[{"name":"target","prompt":"Choose a Zombie monster with 2000 or less ATK","filter":{"zone":["monster"],"controller":"you","face_up":true,"race":"zombie","atk_max":2000},"min":1}],"operation":[{"op":"direct_attack_this_turn","what":{"select":"targets"}}]}]' WHERE id = 60577362; -- Overpowering Eye
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"choose":[{"name":"target","prompt":"Choose a Harpie Lady or Harpie Lady Sisters to equip","filter":{"zone":["monster"],"face_up":true,"ids":[76812113,12206212,91932350,27927359,54415063,80316585]},"min":1}],"operation":[{"op":"equip","atk":500,"def":0}]}]' WHERE id = 63224564; -- Cyber Shield
-- The opponent's monster is destroyed at the end of the battle (EDOPro: after damage calculation).
UPDATE cards SET effects = '[{"trigger":{"on":"quick"},"condition":[{"if":"free_zones","min":1}],"operation":[{"op":"trap_monster","atk":1800,"def":1000,"level":4,"race":"rock","attribute":"dark"}]},{"trigger":{"on":"passive"},"statics":[{"static":"trap_monsters_destroy_foes"}]}]' WHERE id = 3129635; -- Tiki Curse
-- Simplified: the Set replaces the GY without asking (EDOPro: "you can"), and it is Summoned as a Normal Monster with that static (EDOPro: an Effect Monster); it watches only Trap Monsters destroyed while it is still on the field.
UPDATE cards SET effects = '[{"trigger":{"on":"quick"},"condition":[{"if":"free_zones","min":1}],"operation":[{"op":"trap_monster","atk":1000,"def":1800,"level":4,"race":"rock","attribute":"light"}]},{"trigger":{"on":"passive"},"statics":[{"static":"sets_destroyed_trap_monsters"}]}]' WHERE id = 49514333; -- Tiki Soul
UPDATE cards SET effects = '[{"trigger":{"on":"flip"},"optional":true,"condition":[{"if":"lp_at_least","lp":2000}],"operation":[{"op":"pay_lp","amount":2000},{"op":"damage","to":"opponent","amount":1000}]}]' WHERE id = 94230224; -- Needle Ball
