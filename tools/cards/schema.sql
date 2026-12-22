-- Card database schema (assets/data/cards/cards.db).
-- subtypes and effects hold JSON arrays, matching CardData in core/src/card.rs.
CREATE TABLE IF NOT EXISTS cards (
    id        INTEGER PRIMARY KEY,          -- Konami passcode
    name      TEXT    NOT NULL,
    kind      TEXT    NOT NULL CHECK (kind IN ('monster', 'spell', 'trap')),
    subtypes  TEXT    NOT NULL DEFAULT '[]',
    attribute TEXT,
    race      TEXT,
    level     INTEGER NOT NULL DEFAULT 0,
    atk       INTEGER NOT NULL DEFAULT 0,
    def       INTEGER NOT NULL DEFAULT 0,
    text      TEXT    NOT NULL DEFAULT '',
    effects   TEXT    NOT NULL DEFAULT '[]',   -- the old JSON effects: data only, not run
    -- 1: it has effects (or Fusion Materials) the game doesn't run yet (no
    -- YGOScript). Kept up to date by `ygoc` (core/examples/ygoc.rs).
    unimplemented INTEGER NOT NULL DEFAULT 0,
    set_code  TEXT    NOT NULL,              -- e.g. 'vol1'; also the assets/img subfolder
    -- 'gx': a Yu-Gi-Oh! GX era card (its own set is a GX era set). The game
    -- is Duel Monsters only for now: it never hands one out. NULL otherwise.
    era       TEXT CHECK (era IN ('gx'))
);
CREATE INDEX IF NOT EXISTS cards_by_set ON cards (set_code, kind);

-- Booster sets the shop sells. pack_image is a file in assets/img/packs.
CREATE TABLE IF NOT EXISTS sets (
    code       TEXT    PRIMARY KEY,      -- e.g. 'LOB'
    name       TEXT    NOT NULL,
    pack_image TEXT    NOT NULL,
    price      INTEGER NOT NULL,
    pack_size  INTEGER NOT NULL,
    -- Pack odds; NULL uses the game's defaults (1/6 and Secret 1, Ultra 8,
    -- Super 16, Rare 75). rare_odds is JSON: {"rare": 75, "super": 16, ...}.
    short_print_chance REAL,
    rare_odds          TEXT,
    -- 'pack': a booster the shops sell; 'deck': a fixed deck list (a starter
    -- deck) that is never sold as packs.
    kind               TEXT    NOT NULL DEFAULT 'pack' CHECK (kind IN ('pack', 'deck', 'promo')),
    -- First North American release, YYYY-MM-DD (an OCG set's first Japanese
    -- one). Sets are listed in this order.
    released           TEXT,
    -- 'tcg': a TCG product; 'ocg': an OCG one (Vol.1, Booster 1...), listed
    -- with the sets but never sold. A card is OCG-only when every set
    -- holding it is 'ocg'.
    region             TEXT    NOT NULL DEFAULT 'tcg' CHECK (region IN ('tcg', 'ocg')),
    -- 0: set_cards holds only part of the set's real card list (the rest
    -- isn't imported yet).
    complete           INTEGER NOT NULL DEFAULT 1,
    -- 'gx': a Yu-Gi-Oh! GX era set (Premium Pack 8, The Lost Millennium
    -- on): listed, its own cards locked (cards.era). NULL otherwise.
    era                TEXT CHECK (era IN ('gx'))
);

-- Which cards a set contains, and at what rarity. A card can be in many sets.
CREATE TABLE IF NOT EXISTS set_cards (
    set_code TEXT    NOT NULL REFERENCES sets (code),
    number   TEXT    NOT NULL,            -- e.g. 'LOB-001'
    card_id  INTEGER NOT NULL REFERENCES cards (id),
    rarity   TEXT    NOT NULL CHECK (rarity IN ('common', 'short_print', 'rare', 'super', 'ultra', 'secret')),
    -- NULL: the card's standard art (assets/img/cards/<id>.png). Otherwise this
    -- print has its own art, assets/img/cards/<id>_<art>.png (e.g. 'SDK').
    art      TEXT,
    PRIMARY KEY (set_code, number)
);

-- Where fetch_images.py downloads art from, when it isn't YGOPRODeck's image
-- of the same id. art '' is the standard art.
CREATE TABLE IF NOT EXISTS art_sources (
    card_id  INTEGER NOT NULL REFERENCES cards (id),
    art      TEXT    NOT NULL DEFAULT '',
    image_id INTEGER NOT NULL,           -- YGOPRODeck image id
    PRIMARY KEY (card_id, art)
);

-- The trunk's Related slideout: for card_id, the cards related to it, each
-- under the most specific way it relates (link, most specific first: name,
-- archetype, race, attribute, level, normal, kind, spell_trap, any_spell,
-- any_trap, any_monster). Built from the cards' effects by
-- tools/cards/relations.py; hand fixes in tools/cards/sql/relations.sql.
CREATE TABLE IF NOT EXISTS card_relations (
    card_id    INTEGER NOT NULL REFERENCES cards (id),
    related_id INTEGER NOT NULL REFERENCES cards (id),
    link       TEXT    NOT NULL CHECK (link IN ('name', 'archetype', 'race', 'attribute', 'level', 'normal', 'kind', 'spell_trap', 'any_spell', 'any_trap', 'any_monster')),
    -- What the link is about: the name, 'spellcaster', 'dark', '7', 'field'.
    param      TEXT,
    -- Order inside the link: lower first (more constrained picks).
    rank       INTEGER NOT NULL DEFAULT 0,
    -- The words in related_id's text that made the match, '|'-separated.
    match      TEXT,
    PRIMARY KEY (card_id, related_id)
);
CREATE INDEX IF NOT EXISTS card_relations_by_card ON card_relations (card_id, link, rank);
