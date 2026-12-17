-- Declarative effects for the opponent cards first printed in The Duelist Genesis (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/tdgs.sql
-- Re-running is safe: each statement overwrites the card's effects.

-- Tricky Token (Tricky Spell 4): a Token, never in packs or decks.
INSERT INTO cards (id, name, kind, subtypes, attribute, race, level, atk, def, text, effects, set_code)
VALUES (75622825, 'Tricky Token', 'monster', '["token", "normal"]', 'wind', 'spellcaster', 5, 2000, 1200,
        'Special Summoned with the effect of "Tricky Spell 4". It cannot declare an attack.', '[]', 'token')
ON CONFLICT (id) DO UPDATE SET subtypes = excluded.subtypes, text = excluded.text, effects = excluded.effects, set_code = excluded.set_code;

UPDATE cards SET effects = '[{"trigger":{"on":"quick"},"choose":[{"name":"cost","prompt":"Choose a Fish monster to Tribute","filter":{"zone":["monster"],"controller":"you","race":"fish"},"min":1},{"name":"target","prompt":"Choose a card on the field to destroy","filter":{"zone":["monster","spell_trap","field"]},"min":1}],"cost":[{"op":"tribute","what":{"select":"chosen","name":"cost"}}],"operation":[{"op":"destroy","what":{"select":"chosen","name":"target"}},{"op":"if_done","then":[{"op":"draw","count":1}]}]}]' WHERE id = 58873391; -- Fish Depth Charge
-- Activated for one of its effects, not both.
UPDATE cards SET effects = '[{"trigger":{"on":"opponent_attack"},"operation":[{"op":"change_position","what":{"select":"trigger_card"},"to":"defense"}]},{"trigger":{"on":"quick"},"choose":[{"name":"target","prompt":"Choose a face-up monster of yours to equip","filter":{"zone":["monster"],"controller":"you","face_up":true},"min":1}],"operation":[{"op":"equip","atk":500,"def":0}],"statics":[{"static":"binds_monster"}]}]' WHERE id = 37390589; -- Kunai with Chain
-- While it is face-up, every Spirit monster stays on the field, not only the equipped one.
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"choose":[{"name":"target","prompt":"Choose a Spirit monster to equip","filter":{"zone":["monster"],"face_up":true,"subtype":"spirit"},"min":1}],"operation":[{"op":"equip","atk":0,"def":0}],"statics":[{"static":"spirits_stay"},{"static":"destroy_instead"}]}]' WHERE id = 1200843; -- Mirror of Yata
-- It doesn't go back to the hand with the equipped monster.
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"choose":[{"name":"target","prompt":"Choose a Spirit monster to equip","filter":{"zone":["monster"],"face_up":true,"subtype":"spirit"},"min":1}],"operation":[{"op":"equip","atk":0,"def":0}]},{"trigger":{"on":"equipped_destroys_by_battle"},"operation":[{"op":"recover","to":"you","amount":{"base_atk_of":{"select":"trigger_card"}}}]},{"trigger":{"on":"left_field_to_grave"},"condition":[{"if":"equip_lost","own":true,"to_hand":true}],"operation":[{"op":"add_to_hand","what":{"select":"this"}}]}]' WHERE id = 74115234; -- Orb of Yasaka
-- Like Solemn Judgment, it answers Normal and Flip Summons and summoning procedures, not Special Summons by card effects.
UPDATE cards SET effects = '[{"trigger":{"on":"summoning"},"condition":[{"if":"trigger_card","filter":{"same_race_on_field":true}}],"cost":[{"op":"pay_lp","amount":1000}],"operation":[{"op":"negate"}]}]' WHERE id = 30888983; -- The Selection
UPDATE cards SET effects = '[{"choose":[{"name":"target","prompt":"Choose a card your opponent controls","filter":{"zone":["monster","spell_trap","field"],"controller":"opponent"},"min":1}],"operation":[{"op":"coin","times":2,"need":2,"then":[{"op":"destroy","what":{"select":"targets"}}]}],"trigger":{"on":"summoned"}},{"choose":[{"name":"target","prompt":"Choose a card your opponent controls","filter":{"zone":["monster","spell_trap","field"],"controller":"opponent"},"min":1}],"operation":[{"op":"coin","times":2,"need":2,"then":[{"op":"destroy","what":{"select":"targets"}}]}],"trigger":{"on":"special_summoned"}}]' WHERE id = 70050374; -- Twin-Barrel Dragon
-- It copies only a Normal Trap used in the open (no event to answer, no declarations) whose conditions hold now; that Trap's targets are chosen as this card resolves, and the target is banished before its effect is applied.
UPDATE cards SET effects = '[{"trigger":{"on":"quick"},"condition":[{"if":"lp_at_most","who":"you","lp":3000}],"choose":[{"name":"target","prompt":"Choose a Normal Trap in your GY whose effect this card becomes","filter":{"zone":["grave"],"controller":"you","kind":"trap","normal_card":true,"ids_not":[79766336],"trap_usable_now":true},"min":1}],"cost":[{"op":"pay_lp","amount":1000}],"operation":[{"op":"use_grave_trap","what":{"select":"targets"}}]}]' WHERE id = 79766336; -- Trap of Darkness





UPDATE cards SET effects = '[{"trigger":{"on":"ignition"},"from":"hand","no_chain":true,"condition":[{"if":"free_zones","min":1}],"choose":[{"name":"cost","prompt":"The Tricky: choose a card to discard","filter":{"zone":["hand"],"controller":"you"},"min":1}],"cost":[{"op":"discard","what":{"select":"chosen","name":"cost"}}],"operation":[{"op":"special_summon","what":{"select":"this"},"proper":true}]}]' WHERE id = 14778250; -- The Tricky

-- As many Tricky Tokens as fit.
UPDATE cards SET effects = '[{"trigger":{"on":"quick"},"condition":[{"if":"count","filter":{"zone":["monster"],"controller":"opponent"},"min":1}],"choose":[{"name":"cost","prompt":"Choose a face-up The Tricky you control to send to the GY","filter":{"zone":["monster"],"controller":"you","face_up":true,"ids":[14778250]},"min":1}],"cost":[{"op":"send_to_grave","what":{"select":"chosen","name":"cost"}}],"operation":[{"op":"token","id":75622825,"defense":true,"per":{"zone":["monster"],"controller":"opponent"}},{"op":"no_attack_for_good","what":{"select":"summoned"}}]}]' WHERE id = 75622824; -- Tricky Spell 4
-- Its two End Phase effects are one: the Token, then its destruction if it gained ATK this turn.
UPDATE cards SET effects = '[{"trigger":{"on":"end_phase"},"condition":[{"if":"your_turn"}],"operation":[{"op":"if","cond":[{"if":"free_zones","min":1}],"then":[{"op":"token","id":82556059,"count":1,"to":"you"}]},{"op":"if","cond":[{"if":"not","not":[{"if":"not_used_this_turn"}]}],"then":[{"op":"destroy","what":{"select":"this"}}]}]},{"trigger":{"on":"ignition"},"once_per_turn":true,"operation":[{"op":"boost_until_end","what":{"select":"this"},"atk":1000}]}]' WHERE id = 82556058; -- Fiendish Engine Omega

-- Tokens: never in packs or decks.
INSERT INTO cards (id, name, kind, subtypes, attribute, race, level, atk, def, text, effects, set_code)
VALUES (82556059, 'Engine Token', 'monster', '["token", "normal"]', 'earth', 'machine', 1, 200, 200,
        'Special Summoned with the effect of "Fiendish Engine Ω".', '[]', 'token')
ON CONFLICT (id) DO UPDATE SET subtypes = excluded.subtypes, set_code = excluded.set_code;
