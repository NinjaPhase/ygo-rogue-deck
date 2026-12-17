"""Apply a SQL script to the card database: python tools/cards/apply_sql.py <script.sql> [--db assets/data/cards/cards.db]"""
import argparse
import sqlite3
from pathlib import Path

from migrate import ROOT, migrate

ap = argparse.ArgumentParser()
ap.add_argument("script", type=Path)
ap.add_argument("--db", type=Path, default=ROOT / "assets" / "data" / "cards" / "cards.db")
args = ap.parse_args()
with sqlite3.connect(args.db) as db:
    migrate(db)
    db.executescript(args.script.read_text(encoding="utf-8"))
print(f"applied {args.script} to {args.db}")
