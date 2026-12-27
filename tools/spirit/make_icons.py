"""Bake the icons of Spirit Mode's groups and buffs: their glyph (the game's
icon font) in their colour, on a hexagon. The Duel's scene draws sigils from
pictures, so these are PNGs, kept in assets/img/icons/spirit/ (committed).

    python tools/spirit/make_icons.py [id ...]

With ids, only those: name the new ones, as worktrees share the files of the
others.

Needs Pillow. The glyphs' codepoints are ui/src/widgets/cy.rs's.
"""
import json
import re
import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "assets/img/icons/spirit"
SIZE, OVER = 128, 4
# A Spirit's own buffs, and any Spirit's.
OWN, ANY = "#b79bff", "#9fc6cf"


def codepoints():
    src = (ROOT / "ui/src/widgets/cy.rs").read_text(encoding="utf-8")
    out = {}
    for names, cp in re.findall(r'((?:"\w+"(?: \| )?)+) => 0x([0-9a-f]+),', src):
        for name in re.findall(r'"(\w+)"', names):
            out[name] = chr(int(cp, 16))
    return out


def icon(glyph, color):
    n = SIZE * OVER
    im = Image.new("RGBA", (n, n), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    rgb = tuple(int(color[i:i + 2], 16) for i in (1, 3, 5))
    corners = [(0.5, 0), (0.95, 0.25), (0.95, 0.75), (0.5, 1), (0.05, 0.75), (0.05, 0.25)]
    poly = lambda k: [((0.5 + (x - 0.5) * k) * n, (0.5 + (y - 0.5) * k) * n) for x, y in corners]
    d.polygon(poly(1.0), fill=rgb + (255,))
    d.polygon(poly(0.93), fill=tuple(round(4 + c * 0.16) for c in rgb) + (255,))
    font = ImageFont.truetype(str(ROOT / "assets/fonts/MaterialSymbolsRounded.ttf"), int(n * 0.56))
    try:
        # Filled and bold, as the game's.
        font.set_variation_by_axes([{"FILL": 1, "wght": 600}.get(a["name"].decode() if isinstance(a["name"], bytes) else a["name"], a["default"]) for a in font.get_variation_axes()])
    except OSError:
        pass
    d.text((n / 2, n / 2), glyph, font=font, fill=rgb + (255,), anchor="mm")
    return im.resize((SIZE, SIZE), Image.LANCZOS)


def main(only):
    OUT.mkdir(parents=True, exist_ok=True)
    cps = codepoints()
    for name in ("groups", "buffs"):
        for s in json.loads((ROOT / f"assets/data/spirit/{name}.json").read_text(encoding="utf-8")):
            if only and s["id"] not in only:
                continue
            color = s.get("color") or (OWN if s.get("spirit") else ANY)
            icon(cps[s["glyph"]], color).save(OUT / f"{s['id']}.png", optimize=True)
            print(s["id"])


if __name__ == "__main__":
    main(sys.argv[1:])
