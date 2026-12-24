"""Bake the picture of a Duel Spirit's own booster: its cutout before a
burst in one colour, in a foil wrapper with its name.

    python tools/spirit/make_pack_image.py command_knight "Command Knight" "#ff8f6b"

Reads assets/img/spirits/<id>.png and writes
assets/img/icons/spirit/pack_<id>.jpg (committed: assets/img/packs/ isn't).
Needs Pillow.
"""
import math
import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter, ImageFont

ROOT = Path(__file__).resolve().parents[2]
W, H = 300, 600
FONTS = ROOT / "assets/fonts"


def mix(a, b, t):
    return tuple(round(x + (y - x) * t) for x, y in zip(a, b))


def background(rgb):
    dark, k = mix((8, 10, 18), rgb, 0.12), 2
    im = Image.new("RGB", (W * k, H * k), dark)
    d = ImageDraw.Draw(im)
    cx, cy, far = W * k / 2, H * k * 0.6, H * k
    rays = 28
    for i in range(rays):
        a, b = (2 * math.pi * (i + s) / rays for s in (0, 0.5))
        d.polygon([(cx, cy)] + [(cx + far * math.cos(t), cy + far * math.sin(t)) for t in (a, b)], fill=mix(dark, rgb, 0.28))
    glow = Image.new("L", im.size, 0)
    r = W * k * 0.42
    ImageDraw.Draw(glow).ellipse((cx - r, cy - r, cx + r, cy + r), fill=170)
    im.paste(Image.new("RGB", im.size, mix(rgb, (255, 255, 255), 0.35)), mask=glow.filter(ImageFilter.GaussianBlur(W * k * 0.16)))
    return im.resize((W, H), Image.LANCZOS)


def title(im, words, rgb):
    d = ImageDraw.Draw(im)
    face = FONTS / "Orbitron-Black.ttf"
    size = 64
    while max(d.textlength(w, font=ImageFont.truetype(str(face), size)) for w in words) > W - 44:
        size -= 1
    font = ImageFont.truetype(str(face), size)
    for i, w in enumerate(words):
        d.text((W / 2, 78 + i * size * 1.02), w, font=font, anchor="mm", fill=(255, 255, 255), stroke_width=4, stroke_fill=mix((0, 0, 0), rgb, 0.3))


def foil(im):
    # The crimped ends of the wrapper.
    d = ImageDraw.Draw(im)
    for top in (0, H - 22):
        for y in range(22):
            d.line((0, top + y, W, top + y), fill=(int(150 + 80 * math.sin(math.pi * y / 21)),) * 3)
        for x in range(0, W, 6):
            d.line((x, top, x, top + 21), fill=(140, 140, 146))


def main(who, name, color):
    rgb = tuple(int(color[i:i + 2], 16) for i in (1, 3, 5))
    im = background(rgb)
    art = Image.open(ROOT / f"assets/img/spirits/{who}.png").convert("RGBA")
    art = art.crop(art.getbbox())
    k = min((W + 40) / art.width, H * 0.66 / art.height)
    art = art.resize((round(art.width * k), round(art.height * k)), Image.LANCZOS)
    at = ((W - art.width) // 2, H - 22 - art.height)
    shade = Image.new("RGBA", art.size, (0, 0, 0, 0))
    shade.putalpha(art.getchannel("A").point(lambda a: a * 5 // 10))
    im.paste(shade, (at[0] + 6, at[1] + 6), shade)
    im.paste(art, at, art)
    title(im, name.upper().split(), rgb)
    foil(im)
    out = ROOT / f"assets/img/icons/spirit/pack_{who}.jpg"
    im.save(out, quality=90)
    print(out)


if __name__ == "__main__":
    main(*sys.argv[1:])
