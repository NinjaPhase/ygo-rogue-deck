-- Declarative effects for the opponent cards first printed in Champion Pack: Game Five (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/cp05.sql
-- Re-running is safe: each statement overwrites the card's effects.

-- Metal Fiend Token (Fiend's Sanctuary): a Token, never in packs or decks.
INSERT INTO cards (id, name, kind, subtypes, attribute, race, level, atk, def, text, effects, set_code)
VALUES (24874631, 'Metal Fiend Token', 'monster', '["token", "normal"]', 'dark', 'fiend', 1, 0, 0,
        'Special Summoned with the effect of "Fiends Sanctuary". It cannot attack. Your opponent takes any battle damage you would have taken from battles involving it. Once per turn, during your Standby Phase, pay 1000 LP or destroy it.',
        '[{"trigger":{"on":"passive"},"statics":[{"static":"no_own_battle_damage","redirect":true}]},{"trigger":{"on":"standby"},"optional":true,"no_chain":true,"cost":[{"op":"pay_lp","amount":1000}],"if_declined":[{"op":"destroy","what":{"select":"this"}}]}]', 'token')
ON CONFLICT (id) DO UPDATE SET subtypes = excluded.subtypes, text = excluded.text, effects = excluded.effects, set_code = excluded.set_code;

UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"condition":[{"if":"free_zones","min":1}],"operation":[{"op":"token","id":24874631},{"op":"no_attack_for_good","what":{"select":"summoned"}}]}]' WHERE id = 24874630; -- Fiend's Sanctuary
