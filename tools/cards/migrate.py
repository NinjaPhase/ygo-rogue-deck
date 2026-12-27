"""Bring an existing assets/data/cards/cards.db up to tools/cards/schema.sql."""
import sqlite3
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]

# Columns added after the first card files were made.
MIGRATIONS = [
    ("sets", "short_print_chance", "REAL"),
    ("sets", "rare_odds", "TEXT"),
    ("sets", "kind", "TEXT NOT NULL DEFAULT 'pack'"),
    ("sets", "released", "TEXT"),
    ("set_cards", "art", "TEXT"),
    ("sets", "region", "TEXT NOT NULL DEFAULT 'tcg' CHECK (region IN ('tcg', 'ocg'))"),
    ("sets", "complete", "INTEGER NOT NULL DEFAULT 1"),
    ("sets", "era", "TEXT CHECK (era IN ('gx'))"),
    ("cards", "era", "TEXT CHECK (era IN ('gx'))"),
]


def migrate(db: sqlite3.Connection) -> None:
    """Add missing columns, then create any missing tables."""
    for table, column, kind in MIGRATIONS:
        have = {r[1] for r in db.execute(f"PRAGMA table_info({table})")}
        if have and column not in have:
            db.execute(f"ALTER TABLE {table} ADD COLUMN {column} {kind}")
    db.executescript((ROOT / "tools" / "cards" / "schema.sql").read_text(encoding="utf-8"))
