-- Declarative effects for the opponent cards first printed in Shonen Jump February 2009 subscription bonus (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/jump09.sql
-- Re-running is safe: each statement overwrites the card's effects.

-- Fluff Token (Dandylion): a Token, never in packs or decks.
INSERT INTO cards (id, name, kind, subtypes, attribute, race, level, atk, def, text, effects, set_code)
VALUES (15341822, 'Fluff Token', 'monster', '["token", "normal"]', 'wind', 'plant', 1, 0, 0,
        'Special Summoned with the effect of "Dandylion". It cannot be Tributed for a Tribute Summon during the turn it is Special Summoned.',
        '[{"trigger":{"on":"passive"},"statics":[{"static":"while","cond":[{"if":"this","filter":{"summoned_this_turn":true}}],"statics":[{"static":"not_tribute_summon"}]}]}]', 'token')
ON CONFLICT (id) DO UPDATE SET subtypes = excluded.subtypes, text = excluded.text, effects = excluded.effects, set_code = excluded.set_code;

UPDATE cards SET effects = '[{"trigger":{"on":"sent_to_grave"},"condition":[{"if":"free_zones","min":1}],"operation":[{"op":"token","id":15341822,"count":2,"defense":true}]}]' WHERE id = 15341821; -- Dandylion
