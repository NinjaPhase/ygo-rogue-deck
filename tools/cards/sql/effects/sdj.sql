-- Declarative effects for Starter Deck: Joey (see core/src/effects.rs).
-- Import the deck first:
--   python tools/cards/import_set.py "Starter Deck: Joey" --code SDJ --kind deck --source yugipedia \
--       --released 2003-03-30
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/sdj.sql
-- Re-running is safe: each statement overwrites the card's effects.
-- Only Scapegoat and Penguin Soldier are new here; the rest of the deck came
-- with earlier sets.

-- Sheep Token (Scapegoat): a Token, never in packs or decks.
INSERT INTO cards (id, name, kind, subtypes, attribute, race, level, atk, def, text, effects, set_code)
VALUES (73915052, 'Sheep Token', 'monster', '["token", "normal"]', 'earth', 'beast', 1, 0, 0,
        'Special Summoned with the effect of "Scapegoat". It cannot be Tributed for a Tribute Summon.',
        '[{"trigger":{"on":"passive"},"statics":[{"static":"not_tribute_summon"}]}]', 'token')
ON CONFLICT (id) DO UPDATE SET subtypes = excluded.subtypes, effects = excluded.effects, set_code = excluded.set_code;

-- EDOPro: it needs 4 free Monster Zones and no Summon this turn.
UPDATE cards SET effects = '[{"trigger":{"on":"quick"},"condition":[{"if":"no_summons_this_turn"},{"if":"free_zones","min":4}],"operation":[{"op":"token","id":73915052,"count":4,"defense":true},{"op":"no_summon_this_turn"}]}]' WHERE id = 73915051; -- Scapegoat
UPDATE cards SET effects = '[{"trigger":{"on":"flip"},"optional":true,"choose":[{"name":"target","prompt":"Choose up to 2 monsters to return to the hand","filter":{"zone":["monster"]},"min":1,"max":2}],"operation":[{"op":"return_to_hand","what":{"select":"targets"}}]}]' WHERE id = 93920745; -- Penguin Soldier
