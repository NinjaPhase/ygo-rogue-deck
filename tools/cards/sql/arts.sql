-- Prints with their own art, and where fetch_images.py gets each art.
-- A card keeps one id; a print with set_cards.art = 'X' shows
-- assets/img/cards/<id>_X.png, every other print the standard <id>.png.
-- Apply after the imports:  python tools/cards/apply_sql.py tools/cards/sql/arts.sql

-- Blue-Eyes White Dragon: LOB art is standard; Starter Deck: Kaiba has its own.
UPDATE set_cards SET art = 'SDK' WHERE set_code = 'SDK' AND card_id = 89631139;
INSERT OR REPLACE INTO art_sources (card_id, art, image_id) VALUES (89631139, '', 89631140);
INSERT OR REPLACE INTO art_sources (card_id, art, image_id) VALUES (89631139, 'SDK', 89631139);
