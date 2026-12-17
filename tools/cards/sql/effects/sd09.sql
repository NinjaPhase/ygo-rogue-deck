-- Declarative effects for the opponent cards first printed in Structure Deck: Dinosaur's Rage Special Set (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/sd09.sql
-- Re-running is safe: each statement overwrites the card's effects.

UPDATE cards SET effects = '[{"trigger":{"on":"fusion"},"materials":[{"race":"dragon"},{"race":"dragon"},{"race":"dragon"},{"race":"dragon"},{"race":"dragon"}]},{"trigger":{"on":"passive"},"statics":[{"static":"indestructible","battle":true,"vs":{"any_of":[{"attribute":"dark"},{"attribute":"earth"},{"attribute":"water"},{"attribute":"fire"},{"attribute":"wind"}]}}]}]' WHERE id = 99267150; -- Five-Headed Dragon
