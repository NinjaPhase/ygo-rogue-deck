"""Download the artwork of every card in assets/data/cards/cards.db into assets/img/cards_cropped/<id>.jpg.

The game draws each card's face from its artwork (the card_face crate).
Artworks come from YGOPRODeck's image CDN (images/cards_cropped/) and are
saved as JPEG at 512x512, quality 85: about 57 KB a card. Prints with their
own art (set_cards.art, e.g. 'SDK') are saved as <id>_<art>.jpg. The art_sources table says which YGOPRODeck image to use when
it isn't the one with the card's id (YGOPRODeck numbers alternate art with
nearby ids). Already-downloaded cards are skipped, so re-running only fetches new cards.
YGOPRODeck asks clients to download each image once and stay under
20 requests/second; this script waits between requests to respect that.

With --source yugipedia (needs --set) the art comes from the set's North
American card galleries on Yugipedia instead ("Set Card Galleries:<set>
(TCG-NA-1E)", "(TCG-NA-UE)", ...): for each print the largest scan across
the galleries is taken and saved the same way.

--full downloads whole card pictures instead (610x889, into
assets/img/cards/), as the game used before it drew faces; --source
yugipedia and --convert are for those.

--convert turns the PNGs already in --out (art from before JPEG) into the
same JPEGs, removing each PNG once its JPEG is written.

Usage (from the repo root; needs Pillow):
    python tools/cards/fetch_images.py [--db assets/data/cards/cards.db] [--out assets/img/cards_cropped] [--set vol1] [--card 89631139] [--force]
    python tools/cards/fetch_images.py --full [--out assets/img/cards]
    python tools/cards/fetch_images.py --full --set pgd --source yugipedia
    python tools/cards/fetch_images.py --convert
"""

import argparse
import io
import sqlite3
import sys
import time
import urllib.error
import urllib.request
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
URL = "https://images.ygoprodeck.com/images/cards/{id}.jpg"
CROPPED_URL = "https://images.ygoprodeck.com/images/cards_cropped/{id}.jpg"
DELAY = 0.1  # seconds between requests (10/s, under the 20/s limit)
USER_AGENT = "yugioh-duel-image-fetcher/1.0"
SIZE = (610, 889)  # every card image's size: 75% of YGOPRODeck's 813x1185
CROPPED_SIZE = (512, 512)  # a cropped artwork's size (YGOPRODeck's are 624x624)
QUALITY = 85


def save(img: Image.Image, dest: Path, size: tuple[int, int] = SIZE) -> None:
    """Save card art as the game's JPEG, never leaving a half-written file."""
    dest.parent.mkdir(parents=True, exist_ok=True)
    tmp = dest.with_suffix(".tmp")
    img.convert("RGB").resize(size, Image.LANCZOS).save(tmp, "JPEG", quality=QUALITY, optimize=True, progressive=True)
    tmp.replace(dest)


def convert(out: Path) -> int:
    """Every PNG in `out` as a JPEG, the PNG removed."""
    pngs = sorted(out.glob("*.png"))
    for i, png in enumerate(pngs, 1):
        save(Image.open(png), png.with_suffix(".jpg"))
        png.unlink()
        if i % 200 == 0:
            print(f"{i}/{len(pngs)}")
    print(f"{len(pngs)} converted")
    return 0


def fetch(image_id: int, url: str = URL) -> bytes:
    req = urllib.request.Request(url.format(id=image_id), headers={"User-Agent": USER_AGENT})
    with urllib.request.urlopen(req, timeout=30) as resp:
        return resp.read()


def main() -> int:
    # Card names aren't all in the console's code page ("Stardust Dragon/Assault Mode", "α").
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    sys.stderr.reconfigure(encoding="utf-8", errors="replace")
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--db", type=Path, default=ROOT / "assets" / "data" / "cards" / "cards.db")
    ap.add_argument("--out", type=Path, help="default assets/img/cards_cropped (cards with --full)")
    ap.add_argument("--full", action="store_true", help="fetch whole card pictures (610x889), not the artworks faces are drawn from")
    ap.add_argument("--set", dest="set_code", help="only fetch cards from this set")
    ap.add_argument("--card", type=int, help="only fetch this card's art (every variant)")
    ap.add_argument("--force", action="store_true", help="re-download existing images")
    ap.add_argument("--source", choices=["ygoprodeck", "yugipedia"], default="ygoprodeck")
    ap.add_argument("--region", default="NA", help="Yugipedia gallery region (TCG-<region>-...)")
    ap.add_argument("--convert", action="store_true", help="turn the PNGs in --out into JPEGs")
    args = ap.parse_args()
    if args.source == "yugipedia" or args.convert:
        args.full = True  # card scans
    args.cropped = not args.full
    if args.out is None:
        args.out = ROOT / "assets" / "img" / ("cards" if args.full else "cards_cropped")
    if args.convert:
        return convert(args.out)
    if args.source == "yugipedia":
        if not args.set_code:
            ap.error("--source yugipedia needs --set")
        return from_yugipedia(args)

    with sqlite3.connect(f"file:{args.db}?mode=ro", uri=True) as db:
        query = "SELECT id, name, set_code FROM cards"
        where, params = [], []
        if args.set_code:
            # A set's own cards, and cards it reprints with its own art.
            where.append("(set_code = ? OR id IN (SELECT card_id FROM set_cards WHERE lower(set_code) = ? AND art IS NOT NULL))")
            params += [args.set_code, args.set_code.lower()]
        if args.card:
            where.append("id = ?")
            params.append(args.card)
        if where:
            query += " WHERE " + " AND ".join(where)
        cards = db.execute(query + " ORDER BY set_code, id", params).fetchall()
        has_arts = db.execute("SELECT 1 FROM sqlite_master WHERE name = 'art_sources'").fetchone() is not None
        sources = dict(((c, a), i) for c, a, i in db.execute("SELECT card_id, art, image_id FROM art_sources")) if has_arts else {}
        variants: dict[int, set[str]] = {}
        cols = {r[1] for r in db.execute("PRAGMA table_info(set_cards)")}
        if "art" in cols:
            for card_id, art in db.execute("SELECT card_id, art FROM set_cards WHERE art IS NOT NULL"):
                variants.setdefault(card_id, set()).add(art)

    jobs = []  # (file stem, image id, name)
    for card_id, name, _ in cards:
        jobs.append((str(card_id), sources.get((card_id, ""), card_id), name))
        for art in sorted(variants.get(card_id, ())):
            jobs.append((f"{card_id}_{art}", sources.get((card_id, art), card_id), f"{name} ({art})"))

    fetched = skipped = 0
    failed: list[str] = []
    for stem, image_id, name in jobs:
        dest = args.out / f"{stem}.jpg"
        if dest.exists() and not args.force:
            skipped += 1
            continue
        try:
            if args.cropped:
                save(Image.open(io.BytesIO(fetch(image_id, CROPPED_URL))), dest, CROPPED_SIZE)
            else:
                save(Image.open(io.BytesIO(fetch(image_id))), dest)
            fetched += 1
            print(f"ok    {stem}.jpg  {name}")
        except (urllib.error.URLError, OSError) as e:
            failed.append(f"{stem} {name}: {e}")
            print(f"FAIL  {stem}  {name}: {e}", file=sys.stderr)
        time.sleep(DELAY)

    print(f"\n{fetched} fetched, {skipped} already present, {len(failed)} failed")
    return 1 if failed else 0


def from_yugipedia(args) -> int:
    import yugipedia

    with sqlite3.connect(f"file:{args.db}?mode=ro", uri=True) as db:
        row = db.execute("SELECT code, name FROM sets WHERE lower(code) = ?", (args.set_code.lower(),)).fetchone()
        if row is None:
            raise SystemExit(f"no set {args.set_code} in {args.db}")
        code, set_name = row
        query = """SELECT s.number, c.id, c.name FROM set_cards s JOIN cards c ON c.id = s.card_id
                   WHERE s.set_code = ? AND c.set_code = ?"""
        params = [code, code.lower()]
        if args.card:
            query += " AND c.id = ?"
            params.append(args.card)
        prints = db.execute(query + " ORDER BY s.number", params).fetchall()

    todo = [p for p in prints if args.force or not (args.out / f"{p[1]}.jpg").exists()]
    skipped = len(prints) - len(todo)
    scans: dict[str, list[tuple[str, int, int]]] = {}
    if todo:
        for title in yugipedia.galleries(set_name, args.region):
            for number, imgs in yugipedia.gallery_images(title).items():
                scans.setdefault(number, []).extend(imgs)
    fetched = 0
    failed: list[str] = []
    for number, card_id, name in todo:
        if number not in scans:
            failed.append(f"{card_id} {name}: no {number} in the galleries")
            print(f"FAIL  {card_id}  {name}: no {number} in the galleries", file=sys.stderr)
            continue
        url = max(scans[number], key=lambda s: s[1] * s[2])[0]
        dest = args.out / f"{card_id}.jpg"
        try:
            save(Image.open(io.BytesIO(yugipedia.get(url))), dest)
            fetched += 1
            print(f"ok    {card_id}.jpg  {number} {name}")
        except (urllib.error.URLError, OSError) as e:
            failed.append(f"{card_id} {name}: {e}")
            print(f"FAIL  {card_id}  {name}: {e}", file=sys.stderr)

    print(f"\n{fetched} fetched, {skipped} already present, {len(failed)} failed")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
