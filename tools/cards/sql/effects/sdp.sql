-- Declarative effects for Starter Deck: Pegasus (see core/src/effects.rs).
-- Import the deck first:
--   python tools/cards/import_set.py "Starter Deck: Pegasus" --code SDP --kind deck --source yugipedia \
--       --released 2003-03-30
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/sdp.sql
-- Re-running is safe: each statement overwrites the card's effects.
-- Graceful Charity, Toon Alligator and Gryphon Wing are new here; Toon
-- Alligator is a Normal Monster.

UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"player_target":true,"condition":[{"if":"count","filter":{"zone":["deck"],"controller":"you"},"min":3}],"operation":[{"op":"draw","count":3},{"op":"pick","name":"discard","by":"you","filter":{"zone":["hand"],"controller":"you"},"count":2,"prompt":"Graceful Charity: choose 2 cards to discard"},{"op":"discard","what":{"select":"chosen","name":"discard"}}]}]' WHERE id = 79571449; -- Graceful Charity
-- Answers the opponent's Harpie's Feather Duster.
UPDATE cards SET effects = '[{"trigger":{"on":"opponent_activates"},"condition":[{"if":"chain_last_activation","filter":{"ids":[18144506]}}],"operation":[{"op":"negate"},{"op":"if_done","then":[{"op":"destroy","what":{"select":"all","filter":{"zone":["spell_trap","field"],"controller":"opponent"}}}]}]}]' WHERE id = 55608151; -- Gryphon Wing
