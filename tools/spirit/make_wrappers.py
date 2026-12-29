"""Draw the wrappers of Spirit Mode's packs (docs/spirit/PACKS.md, "Wrappers").

    python tools/spirit/make_wrappers.py make             # every half's
    python tools/spirit/make_wrappers.py make armory veto # only these
    python tools/spirit/make_wrappers.py cut armory       # a new cutout, for a new COVER
    python tools/spirit/make_wrappers.py sheet out.png    # all of them, pure and as hybrids

A half's star is its cutout, assets/img/pack_stars/<half>.png (a Duel Spirit's:
assets/img/spirits/<half>.png). `make` writes to assets/img/packs/spirit/:
    <half>_pure.webp    the whole wrapper, gold ends
    <half>_first.webp   when it comes first: its name and star, silver ends
    <half>_second.webp  when it comes second: see-through above the slash
A hybrid is the second's picture laid over the first's, so any two go together.

All of it is art: `python tools/art.py upload` after a change. Needs Pillow, and
`cut` needs OpenCV (pip install opencv-python-headless). Look at a new cutout
before keeping it: card art on a busy background can lose a part.
"""
import itertools
import json
import random
import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter, ImageFont

sys.path.insert(0, str(Path(__file__).parent))
import make_pack_image as pack  # noqa: E402
import pack_recipes as recipes  # noqa: E402

ROOT, W, H = pack.ROOT, pack.W, pack.H
PACKS = ROOT / "assets/data/spirit/packs.json"
STARS = ROOT / "assets/img/pack_stars"
OUT = ROOT / "assets/img/packs/spirit"
END = 22  # the crimped ends' height
LEFT, RIGHT = 455, 345  # where the slash meets the wrapper's sides
FONT = str(pack.FONTS / "Orbitron-Black.ttf")


def halves():
    return json.loads(PACKS.read_text(encoding="utf8"))["halves"]


def rgb(half):
    c = recipes.COLOR[half["id"]]
    return tuple(int(c[i:i + 2], 16) for i in (1, 3, 5))


def files(half):
    """The pictures a half has. A Duel Spirit's never comes second."""
    return [OUT / f"{half['id']}_{part}.webp" for part in ("pure", "first", "second")[: 2 if half["kind"] == "spirit" else 3]]


def star(half):
    folder = ROOT / "assets/img/spirits" if (ROOT / f"assets/img/spirits/{half['id']}.png").exists() else STARS
    a = Image.open(folder / f"{half['id']}.png").convert("RGBA")
    return a.crop(a.getchannel("A").point(lambda v: 255 * (v > 40)).getbbox())


def lines(name):
    """The name in as few lines as fit, as even as they can be."""
    w = name.upper().split()
    best = [" ".join(w)]
    for k in (2, 3):
        if len(w) < k or (k == 3 and max(map(len, best)) <= 13):
            break
        best = min(([" ".join(w[i:j]) for i, j in zip((0,) + c, c + (len(w),))] for c in itertools.combinations(range(1, len(w)), k - 1)), key=lambda x: max(map(len, x)))
    return best


def put(im, a, w, h, cx, bottom):
    """`a` as large as fits `w` by `h`, over its shadow. `im` is RGBA."""
    k = min(w / a.width, h / a.height)
    a = a.resize((round(a.width * k), round(a.height * k)), Image.LANCZOS)
    x, y = round(cx - a.width / 2), bottom - a.height
    shade = Image.new("RGBA", a.size)
    shade.putalpha(a.getchannel("A").point(lambda v: v // 2))
    for layer, at in ((shade, (x + 6, y + 6)), (a, (x, y))):
        full = Image.new("RGBA", im.size)
        full.paste(layer, at)
        im.alpha_composite(full)


def text(im, words, y, size, color, width, right=False):
    d = ImageDraw.Draw(im)
    while max(d.textlength(w, font=ImageFont.truetype(FONT, size)) for w in words) > width:
        size -= 1
    font = ImageFont.truetype(FONT, size)
    if right:  # `y` is the last line's
        y -= round((len(words) - 1) * size * 1.05)
    for i, w in enumerate(words):
        d.text((W - 16 if right else W / 2, y + i * size * 1.05), w, font=font, anchor="rm" if right else "mm", fill="white", stroke_width=4, stroke_fill=pack.mix((0, 0, 0), color, 0.3))


def ends(gold):
    im = Image.new("RGB", (W, H))
    pack.foil(im)
    return Image.blend(im, Image.new("RGB", im.size, (255, 190, 40)), 0.5) if gold else im


def first(half, pure):
    color, words, whole = rgb(half), lines(half["name"]), half["id"] in recipes.WHOLE
    im = pack.background(color).convert("RGBA")
    if pure:
        put(im, star(half), W + (-6 if whole else 40), H * 0.64, W / 2, H - END)
    else:
        put(im, star(half), W + (-6 if whole else 20), 290, W / 2 + (0 if whole else 6), 440)
    text(im, words, {1: 80, 2: 72, 3: 58}[len(words)], 52 if len(words) < 3 else 38, color, W - 40)
    for y in (0, H - END):
        im.paste(ends(pure).crop((0, y, W, y + END)), (0, y))
    return im.convert("RGB")


def second(half):
    color = rgb(half)
    im = Image.new("RGBA", (W, H))
    slash = (-9, LEFT + 3, W + 9, RIGHT - 3)
    below = Image.new("L", (W, H))
    ImageDraw.Draw(below).polygon([(0, LEFT), (W, RIGHT), (W, H), (0, H)], fill=255)
    im.paste(pack.background(color), mask=below)
    glow = Image.new("L", (W, H))
    ImageDraw.Draw(glow).line(slash, fill=200, width=16)
    light = Image.new("RGBA", (W, H), pack.mix(color, (255, 255, 255), 0.5))
    light.putalpha(glow.filter(ImageFilter.GaussianBlur(7)))
    im.alpha_composite(light)
    ImageDraw.Draw(im).line(slash, fill="white", width=5)
    put(im, star(half), 205, 205, 98, H - END)
    text(im, lines(half["name"]), H - 44, 30, color, 190, True)
    im.paste(ends(False).crop((0, H - END, W, H)), (0, H - END))
    return im


def draw(half):
    OUT.mkdir(parents=True, exist_ok=True)
    for path, im in zip(files(half), (first(half, True), first(half, False), None if half["kind"] == "spirit" else second(half))):
        # A new file each time: worktrees share theirs with the main checkout.
        path.unlink(missing_ok=True)
        im.save(path, quality=92, method=5, alpha_quality=100)


def named(ids):
    hs = halves()
    if gone := set(ids) - {h["id"] for h in hs}:
        sys.exit(f"no such half: {', '.join(sorted(gone))}")
    return [h for h in hs if not ids or h["id"] in ids]


def make(*ids):
    from multiprocessing import Pool

    hs = named(ids)
    with Pool(min(6, len(hs))) as p:
        p.map(draw, hs)
    made = [f for h in hs for f in files(h)]
    print(f"{len(hs)} halves, {len(made)} pictures, {sum(f.stat().st_size for f in made) / 1e6:.1f} MB in {OUT}")


def cut(*ids):
    """Cut a half's COVER out of its card art, with OpenCV's GrabCut."""
    import cv2
    import numpy as np

    if not ids:
        sys.exit("cut needs the halves")
    for h in named(ids):
        c = next(c for c in h["cards"] if c["name"] == recipes.COVER[h["id"]])
        name = f"{c['id']}_{c['art']}" if c.get("art") else c["id"]
        im = cv2.imread(str(ROOT / f"assets/img/cards_cropped/{name}.jpg"))
        m, b, f = np.zeros(im.shape[:2], np.uint8), np.zeros((1, 65)), np.zeros((1, 65))
        cv2.setRNGSeed(1)
        cv2.grabCut(im, m, (5, 5, 502, 505), b, f, 8, cv2.GC_INIT_WITH_RECT)
        a = np.isin(m, (1, 3)).astype(np.uint8)
        _, l, st, _ = cv2.connectedComponentsWithStats(a)  # no loose bits
        a = np.isin(l, [i for i in range(1, len(st)) if st[i, 4] > 2500]).astype(np.uint8)
        _, l, st, _ = cv2.connectedComponentsWithStats(1 - a)  # no pinholes
        a[np.isin(l, [i for i in range(1, len(st)) if st[i, 4] < 500])] = 1
        a = cv2.GaussianBlur(cv2.erode(a, np.ones((3, 3))) * 255, (3, 3), 0)
        STARS.mkdir(parents=True, exist_ok=True)
        path = STARS / f"{h['id']}.png"
        path.unlink(missing_ok=True)
        Image.fromarray(np.dstack([im[:, :, ::-1], a])).save(path)
        print(f"{path}: look at it, then `make {h['id']}`")


def hybrid(a, b):
    im = Image.open(files(a)[1]).convert("RGBA")
    im.alpha_composite(Image.open(files(b)[2]).convert("RGBA"))
    return im


def sheet(out):
    hs = halves()
    seconds = [h for h in hs if h["kind"] != "spirit"]
    random.Random(4).shuffle(seconds)
    ims = [Image.open(files(h)[0]) for h in hs] + [hybrid(h, next(s for s in seconds[i % len(seconds):] + seconds if s is not h)) for i, h in enumerate(hs)]
    page = Image.new("RGB", (14 * 160 + 10, 9 * 320 + 10), (11, 17, 24))
    for i, im in enumerate(ims):
        page.paste(im.convert("RGB").resize((150, 300), Image.LANCZOS), (10 + i % 14 * 160, 10 + i // 14 * 320))
    page.save(out)
    print(out)


if __name__ == "__main__":
    commands = {"make": make, "cut": cut, "sheet": sheet}
    if len(sys.argv) < 2 or sys.argv[1] not in commands or (sys.argv[1] == "sheet" and len(sys.argv) != 3):
        sys.exit(__doc__)
    commands[sys.argv[1]](*sys.argv[2:])
