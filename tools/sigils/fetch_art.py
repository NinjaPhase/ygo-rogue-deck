"""Download sigil art into assets/img/sigils/<Name>.png.

Reads the catalog tools/sigils/import_relics.py writes (tools/sigils/relics.json): for each
relic, the picture ygo-rogue-duelist (CC0) shows for it ("image", in its assets/relics/:
a custom cutout, or a crop of the art card) and the name it gets here ("file": the relic's
name in title case, letters and digits only, e.g. Diamond Ankh -> DiamondAnkh.png).
Pictures are fetched at the catalog's commit, or read from a local checkout (--src), and
saved as PNG: JPEG crops as they are, PNG cutouts with their transparency, and the SVG ones
(the Transplants: two PNGs placed on a 256x256 canvas) composited onto one image.

Existing files are skipped, so re-running only fetches new relics; --force fetches them all
again. The folder also holds the game's own sigil icons in lower case (dragoncrest.png): a
relic whose file matches one in any case (DragonCrest.png) is always left alone, even with
--force, since Windows would otherwise overwrite the icon.

Usage (from the repo root; needs Pillow):
    python tools/sigils/fetch_art.py [--catalog tools/sigils/relics.json] [--src <checkout>] [--out assets/img/sigils] [--relic ankh] [--force]
"""

import argparse
import base64
import io
import json
import re
import sys
import time
import urllib.error
import urllib.parse
import urllib.request
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
RAW = "https://raw.githubusercontent.com/Thronior/ygo-rogue-duelist/{commit}/{path}"
DELAY = 0.05  # seconds between downloads
USER_AGENT = "yugioh-sigil-art/1.0"


def read(path: str, commit: str, src: Path | None) -> bytes:
    if src:
        return (src / path).read_bytes()
    url = RAW.format(commit=commit, path=urllib.parse.quote(path))
    req = urllib.request.Request(url, headers={"User-Agent": USER_AGENT})
    with urllib.request.urlopen(req, timeout=60) as resp:
        data = resp.read()
    time.sleep(DELAY)
    return data


def svg_to_image(svg: str) -> Image.Image:
    """The relic SVGs are only <image> elements with PNG data URIs on a fixed canvas: place them."""
    size = re.search(r'<svg[^>]*\bwidth="(\d+)"[^>]*\bheight="(\d+)"', svg)
    if not size:
        raise ValueError("SVG without width/height")
    canvas = Image.new("RGBA", (int(size[1]), int(size[2])), (0, 0, 0, 0))
    for tag in re.findall(r"<image\b[^>]*>", svg):
        attr = dict(re.findall(r'([\w:-]+)="([^"]*)"', tag))
        data = attr.get("href") or attr.get("xlink:href", "")
        if not data.startswith("data:image/"):
            raise ValueError("SVG image that isn't a data URI")
        img = Image.open(io.BytesIO(base64.b64decode(data.split(",", 1)[1]))).convert("RGBA")
        x, y = float(attr.get("x", 0)), float(attr.get("y", 0))
        w, h = float(attr.get("width", img.width)), float(attr.get("height", img.height))
        # preserveAspectRatio "<align> meet" (default xMidYMid): fit inside the box, then align.
        align = attr.get("preserveAspectRatio", "xMidYMid meet").split()[0]
        scale = min(w / img.width, h / img.height)
        iw, ih = round(img.width * scale), round(img.height * scale)
        dx = {"xMin": 0, "xMid": (w - iw) / 2, "xMax": w - iw}.get(align[:4], (w - iw) / 2)
        dy = {"YMin": 0, "YMid": (h - ih) / 2, "YMax": h - ih}.get(align[4:], (h - ih) / 2)
        img = img.resize((iw, ih), Image.Resampling.LANCZOS)
        canvas.alpha_composite(img, (round(x + dx), round(y + dy)))
    return canvas


def to_png(path: str, data: bytes) -> bytes:
    if path.lower().endswith(".svg"):
        img = svg_to_image(data.decode("utf-8"))
    else:
        img = Image.open(io.BytesIO(data))
        alpha = img.mode in ("RGBA", "LA") or (img.mode == "P" and "transparency" in img.info)
        img = img.convert("RGBA" if alpha else "RGB")
    buf = io.BytesIO()
    img.save(buf, "PNG", optimize=True)
    return buf.getvalue()


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--catalog", type=Path, default=ROOT / "tools" / "sigils" / "relics.json")
    ap.add_argument("--src", type=Path, help="a local ygo-rogue-duelist checkout to read instead of GitHub")
    ap.add_argument("--out", type=Path, default=ROOT / "assets" / "img" / "sigils")
    ap.add_argument("--relic", action="append", help="only this relic id (repeatable)")
    ap.add_argument("--force", action="store_true", help="re-download existing art")
    args = ap.parse_args()

    catalog = json.loads(args.catalog.read_text(encoding="utf-8"))
    relics = catalog["relics"]
    if args.relic:
        unknown = [r for r in args.relic if r not in relics]
        if unknown:
            ap.error(f"no such relic: {', '.join(unknown)}")
        relics = {k: relics[k] for k in args.relic}
    args.out.mkdir(parents=True, exist_ok=True)
    present = {f.name.lower(): f.name for f in args.out.iterdir()}

    done = skipped = kept = failed = 0
    for rid, relic in relics.items():
        dest = args.out / relic["file"]
        same = present.get(dest.name.lower())
        if same is not None and same != dest.name:
            kept += 1  # the game's own icon
            continue
        if same is not None and not args.force:
            skipped += 1
            continue
        try:
            dest.write_bytes(to_png(relic["image"], read(relic["image"], catalog["commit"], args.src)))
            print(f"  {dest.name}  ({rid})  <- {relic['image']}")
            done += 1
        except (urllib.error.URLError, OSError, ValueError) as e:
            print(f"  {rid}: {relic['image']}: {e}", file=sys.stderr)
            failed += 1
    print(f"{done} saved, {skipped} already there, {kept} left to the game's own icons, {failed} failed -> {args.out}")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
