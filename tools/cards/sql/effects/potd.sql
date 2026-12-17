-- Declarative effects for the opponent cards first printed in Power of the Duelist (see core/src/effects.rs).
-- A partial set: import the opponent cards first:
--   python tools/cards/import_promos.py --list tools/cards/partial_sets.json
-- then apply:  python tools/cards/apply_sql.py tools/cards/sql/effects/potd.sql
-- Re-running is safe: each statement overwrites the card's effects.

-- Not for the Wicked Gods (their 3 Tributes are a must); it is the turn player's Normal Summon/Set for the turn only if they haven't made one yet.
UPDATE cards SET effects = '[{"trigger":{"on":"activate"},"statics":[{"static":"lp_for_tributes","each":1000,"max":2000}]}]' WHERE id = 80921533; -- Mausoleum of the Emperor
-- Each player's coin: Heads, they gain 2000 LP; Tails, they take 2000 damage.
UPDATE cards SET effects = '[{"trigger":{"on":"quick"},"operation":[{"op":"coin","times":1,"then":[{"op":"recover","to":"you","amount":2000}],"else":[{"op":"damage","to":"you","amount":2000}]},{"op":"coin","times":1,"by":"opponent","then":[{"op":"recover","to":"opponent","amount":2000}],"else":[{"op":"damage","to":"opponent","amount":2000}]}]}]' WHERE id = 50470982; -- The Paths of Destiny
