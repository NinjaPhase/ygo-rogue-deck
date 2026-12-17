-- Declarative effects for Starter Deck: Yugi (SDY) and Starter Deck: Kaiba
-- (SDK) (see core/src/effects.rs). Cards reprinted from earlier sets already
-- have their effects; Normal Monsters need none.
-- Apply after importing the sets:  python tools/cards/apply_sql.py tools/cards/sql/effects/sd.sql
-- Re-running is safe: each statement overwrites the card's effects.

-- Attribute-restricted equips: +400 ATK / -200 DEF. Destroyed if the monster
-- stops being DARK/EARTH (the engine's equip limit, from the target filter).
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"choose":[{"name":"target","prompt":"Choose a face-up DARK monster to equip","filter":{"zone":["monster"],"face_up":true,"attribute":"dark"},"min":1}],"operation":[{"op":"equip","atk":400,"def":-200}]}]' WHERE id = 37120512; -- Sword of Dark Destruction
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"choose":[{"name":"target","prompt":"Choose a face-up EARTH monster to equip","filter":{"zone":["monster"],"face_up":true,"attribute":"earth"},"min":1}],"operation":[{"op":"equip","atk":400,"def":-200}]}]' WHERE id = 98374133; -- Invigoration

-- Burn and Life Point gain.
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"player_target":true,"operation":[{"op":"recover","to":"you","amount":1000}]}]' WHERE id = 84257639; -- Dian Keto the Cure Master
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"player_target":true,"operation":[{"op":"damage","to":"opponent","amount":800}]}]' WHERE id = 19523799; -- Ookazi
UPDATE cards SET effects = '[{"trigger":{"on":"quick"},"condition":[{"if":"count","filter":{"zone":["monster"],"controller":"opponent"},"min":1}],"operation":[{"op":"damage","to":"opponent","amount":{"per":{"zone":["monster"],"controller":"opponent"},"each":500}}]}]' WHERE id = 24068492; -- Just Desserts

-- Spell/Trap removal: a Set card of the wrong kind is revealed and stays Set.
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"choose":[{"name":"target","prompt":"Choose a face-up Spell, or a Set Spell/Trap, to destroy if it is a Spell","filter":{"zone":["spell_trap","field"],"any_of":[{"kind":"spell"},{"face_up":false}]},"min":1}],"operation":[{"op":"destroy","what":{"select":"targets"},"only":{"kind":"spell"}}]}]' WHERE id = 19159413; -- De-Spell
UPDATE cards SET effects = '[{"trigger":{"on":"flip"},"choose":[{"name":"target","prompt":"Choose a Trap (or a Set card) to destroy if it is a Trap","filter":{"zone":["spell_trap"],"any_of":[{"kind":"trap"},{"face_up":false}]},"min":1}],"operation":[{"op":"destroy","what":{"select":"targets"},"only":{"kind":"trap"}}]}]' WHERE id = 46461247; -- Trap Master

-- Stat boosts until the end of the turn (they target).
UPDATE cards SET effects = '[{"trigger":{"on":"quick"},"choose":[{"name":"target","prompt":"Choose a face-up monster to gain 500 DEF","filter":{"zone":["monster"],"face_up":true},"min":1}],"operation":[{"op":"boost_until_end","what":{"select":"targets"},"def":500}]}]' WHERE id = 44209392; -- Castle Walls
UPDATE cards SET effects = '[{"trigger":{"on":"quick"},"choose":[{"name":"target","prompt":"Choose a face-up monster to gain 500 ATK","filter":{"zone":["monster"],"face_up":true},"min":1}],"operation":[{"op":"boost_until_end","what":{"select":"targets"},"atk":500}]}]' WHERE id = 17814387; -- Reinforcements

-- Looking at hidden cards. The Inexperienced Spy picks 1 card in the
-- opponent's hand without seeing it, sees it, and their hand is shuffled.
-- Ancient Telescope declares 1 to 5 (no more than the Deck holds) and sees
-- that many from the top.
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"player_target":true,"condition":[{"if":"count","filter":{"zone":["hand"],"controller":"opponent"},"min":1}],"operation":[{"op":"pick","name":"seen","by":"you","filter":{"zone":["hand"],"controller":"opponent"},"prompt":"The Inexperienced Spy: choose a card in your opponent''s hand to look at"},{"op":"reveal","what":{"select":"chosen","name":"seen"}},{"op":"shuffle_hand","of":"opponent"}]}]' WHERE id = 81820689; -- The Inexperienced Spy
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"condition":[{"if":"count","filter":{"zone":["deck"],"controller":"opponent"},"min":1}],"declare":[{"by":"you","declare":"number","max":5,"deck_of":"opponent"}],"operation":[{"op":"reveal","what":{"select":"all","filter":{"zone":["deck"],"controller":"opponent","declared_top":0}}}]}]' WHERE id = 17092736; -- Ancient Telescope
-- EDOPro: the user sees the opponent's face-down cards (no flip effects); it
-- needs one to activate.
UPDATE cards SET effects = '[{"trigger":{"on":"flip"},"condition":[{"if":"count","filter":{"zone":["monster","spell_trap","field"],"controller":"opponent","face_up":false},"min":1}],"operation":[{"op":"reveal","what":{"select":"all","filter":{"zone":["monster","spell_trap","field"],"controller":"opponent","face_up":false}}}]}]' WHERE id = 87557188; -- The Stern Mystic

-- Effect monsters.
UPDATE cards SET effects = '[{"trigger":{"on":"monster_summoned"},"condition":[{"if":"trigger_card","filter":{"zone":["monster"]}}],"operation":[{"op":"recover","to":"you","amount":500}]}]' WHERE id = 54098121; -- Mysterious Puppeteer
UPDATE cards SET effects = '[{"trigger":{"on":"attacked"},"operation":[{"op":"return_to_hand","what":{"select":"trigger_card"}}]}]' WHERE id = 13945283; -- Wall of Illusion
UPDATE cards SET effects = '[{"trigger":{"on":"end_phase"},"condition":[{"if":"your_turn"}],"operation":[{"op":"return_to_hand","what":{"select":"this"}}]}]' WHERE id = 6285791; -- The Wicked Worm Beast
UPDATE cards SET effects = '[{"trigger":{"on":"passive"},"statics":[{"static":"no_target","filter":{"zone":["monster"],"race":"dragon"}}]}]' WHERE id = 17985575; -- Lord of D.

-- Summoning. Last Will: if a monster went from your Monster Zone to your GY
-- this turn, you may summon now; if not (or not yet), the first time it
-- holds this turn you summon one then (EDOPro's delayed FREE_CHAIN effect).
-- Ultimate Offering summons as each link resolves, one link per monster.
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"condition":[{"if":"free_zones","min":1},{"if":"count","filter":{"zone":["monster"],"ids":[17985575],"face_up":true},"min":1},{"if":"count","filter":{"zone":["hand"],"controller":"you","kind":"monster","race":"dragon","summonable":true},"min":1}],"operation":[{"op":"if","cond":[{"if":"count","filter":{"zone":["monster"],"ids":[17985575],"face_up":true},"min":1}],"then":[{"op":"pick","name":"dragons","by":"you","filter":{"zone":["hand"],"controller":"you","kind":"monster","race":"dragon","summonable":true},"count":{"least":[2,{"free_zones":"you"}]},"prompt":"The Flute of Summoning Dragon: Special Summon up to 2 Dragon monsters from your hand","good":true,"up_to":true,"at_least":1},{"op":"special_summon","what":{"select":"chosen","name":"dragons"}}]}]}]' WHERE id = 43973174; -- The Flute of Summoning Dragon
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"operation":[{"op":"if","cond":[{"if":"monster_to_grave_this_turn"},{"if":"free_zones","min":1},{"if":"count","filter":{"zone":["deck"],"controller":"you","kind":"monster","atk_max":1500,"summonable":true},"min":1}],"then":[{"op":"pick","name":"monster","by":"you","filter":{"zone":["deck"],"controller":"you","kind":"monster","atk_max":1500,"summonable":true},"prompt":"Last Will: Special Summon a monster with 1500 or less ATK from your Deck? (Done: wait for one of yours to go to the GY this turn)","good":true,"up_to":true},{"op":"special_summon","what":{"select":"chosen","name":"monster"}},{"op":"if_done","else":[{"op":"watch","cond":[{"if":"monster_to_grave_this_turn"},{"if":"free_zones","min":1},{"if":"count","filter":{"zone":["deck"],"controller":"you","kind":"monster","atk_max":1500,"summonable":true},"min":1}],"then":[{"op":"follow_up","player":"you"}]}]}],"else":[{"op":"watch","cond":[{"if":"monster_to_grave_this_turn"},{"if":"free_zones","min":1},{"if":"count","filter":{"zone":["deck"],"controller":"you","kind":"monster","atk_max":1500,"summonable":true},"min":1}],"then":[{"op":"follow_up","player":"you"}]}]}]},{"trigger":{"on":"follow_up"},"choose":[{"name":"target","prompt":"Last Will: choose a monster with 1500 or less ATK in your Deck to Special Summon","filter":{"zone":["deck"],"controller":"you","kind":"monster","atk_max":1500,"summonable":true},"min":1}],"operation":[{"op":"special_summon","what":{"select":"targets"}}]}]' WHERE id = 85602018; -- Last Will
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"condition":[{"if":"phase","phases":["main1"]}],"choose":[{"name":"target","prompt":"Choose an opponent''s monster you may Tribute this turn","filter":{"zone":["monster"],"controller":"opponent"},"min":1}],"cost":[{"op":"no_battle_phase"}],"operation":[{"op":"tribute_as_own","what":{"select":"targets"}}]}]' WHERE id = 68005187; -- Soul Exchange
UPDATE cards SET effects = '[{"trigger":{"on":"quick"}},{"trigger":{"on":"quick"},"on_field":true,"condition":[{"if":"any","any":[{"if":"all","all":[{"if":"your_turn"},{"if":"phase","phases":["main1","main2"]}]},{"if":"all","all":[{"if":"opponents_turn"},{"if":"phase","phases":["battle"]}]}]}],"cost":[{"op":"pay_lp","amount":500}],"operation":[{"op":"extra_summon"}]}]' WHERE id = 80604091; -- Ultimate Offering

-- Hands.
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"condition":[{"if":"count","filter":{"zone":["hand"]},"min":1}],"operation":[{"op":"discard","what":{"select":"all","filter":{"zone":["hand"]}}},{"op":"draw","to":"any","per_last":true}]}]' WHERE id = 72892473; -- Card Destruction

-- Battle and stat tricks until the end of the turn.
UPDATE cards SET effects = '[{"trigger":{"on":"quick"},"operation":[{"op":"no_battle_damage","to":"you","this_turn":true},{"op":"no_battle_destruction","to":"you"}]}]' WHERE id = 12607053; -- Waboku
UPDATE cards SET effects = '[{"trigger":{"on":"quick"},"operation":[{"op":"reverse_boosts"}]}]' WHERE id = 77622396; -- Reverse Trap
