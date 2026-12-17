"""Bake the Cyberse backdrops the game draws behind its menu screens.

GPUI has no radial gradients, masks or SVG backgrounds, so the mockup's
still `.bgfx` layers (two soft glows, circuit traces, a vignette and fine
scan lines) are rendered here once; the game draws the moving ones (the
drifting hex grid, the scan line) over them:

    python docs/design/ui-themes/make_bg.py

writes assets/img/ui/bg.png (cyan) and assets/img/ui/bg_shadow.png (Shadow Duel red),
and the backdrop behind duelist portraits (`.opp-card .face` in the mockup):
portrait_bg.png and portrait_bg_shadow.png.
"""
import math
import os
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

W, H = 1280, 800
OUT = Path(__file__).resolve().parents[3] / "assets" / "img" / "ui"


def radial(cx, cy, rx, ry, inner=0.0, outer=1.0):
    """0..1 falloff around (cx, cy): 1 inside `inner`, 0 past `outer` (in radii)."""
    y, x = np.mgrid[0:H, 0:W].astype(np.float32)
    d = np.sqrt(((x - cx) / rx) ** 2 + ((y - cy) / ry) ** 2)
    return np.clip((outer - d) / (outer - inner), 0, 1)


def hexgrid(color, alpha):
    img = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    cw, ch = 56, 97  # the mockup's tile: a hexagon and a stem
    for ty in range(-1, H // ch + 2):
        for tx in range(-1, W // cw + 2):
            ox, oy = tx * cw, ty * ch
            pts = [(28, 0), (56, 16), (56, 48), (28, 64), (0, 48), (0, 16), (28, 0)]
            d.line([(ox + x, oy + y) for x, y in pts], fill=color + (alpha,), width=1)
            d.line([(ox + 28, oy + 64), (ox + 28, oy + 97)], fill=color + (alpha,), width=1)
    return img


def traces(lead, accent):
    img = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    for path in [
        [(0, 140), (180, 140), (220, 180), (420, 180)],
        [(1280, 620), (1080, 620), (1040, 580), (900, 580), (870, 550)],
        [(1280, 90), (1150, 90), (1110, 130), (1110, 260)],
        [(0, 700), (120, 700), (160, 660), (300, 660)],
    ]:
        d.line(path, fill=lead + (56,), width=2)
    for cx, cy in [(420, 180), (870, 550), (1110, 260), (300, 660)]:
        d.ellipse([cx - 3, cy - 3, cx + 3, cy + 3], fill=lead + (128,))
    for path in [[(0, 420), (60, 420), (90, 450), (240, 450)], [(1280, 380), (1200, 380), (1170, 350), (1060, 350)]]:
        d.line(path, fill=accent + (64,), width=2)
    return img


def bake(name, ink, glow1, glow2, lead, accent, vignette):
    base = np.zeros((H, W, 3), np.float32) + np.array(ink, np.float32)
    g1 = radial(W * 0.70, H * 0.40, 1000, 600, 0.0, 0.6)[..., None]
    g2 = radial(W * 0.10, H * 0.90, 700, 500, 0.0, 0.6)[..., None]
    base = base * (1 - g1 * glow1[3]) + np.array(glow1[:3]) * g1 * glow1[3]
    base = base * (1 - g2 * glow2[3]) + np.array(glow2[:3]) * g2 * glow2[3]
    img = Image.fromarray(base.clip(0, 255).astype(np.uint8), "RGB").convert("RGBA")
    # The hex grid is drawn live, drifting, by the game (ui/src/backdrop.rs);
    # BAKE_GRID=1 bakes it in, still, as the backdrop once was.
    if os.environ.get("BAKE_GRID") == "1":
        grid = hexgrid(lead, 26)
        mask = (radial(W * 0.6, H * 0.45, 900, 600, 0.2, 0.8) * 255).astype(np.uint8)
        ga = np.array(grid)
        ga[..., 3] = (ga[..., 3].astype(np.float32) * mask / 255).astype(np.uint8)
        img = Image.alpha_composite(img, Image.fromarray(ga, "RGBA"))
    tr = traces(lead, accent)
    img = Image.alpha_composite(img, tr.filter(ImageFilter.GaussianBlur(3)))
    img = Image.alpha_composite(img, tr)
    # Vignette and fine scan lines.
    arr = np.array(img).astype(np.float32)
    v = 1 - radial(W / 2, H / 2, W * 0.62, H * 0.62, 0.55, 1.15)
    arr[..., :3] = arr[..., :3] * (1 - v[..., None] * vignette[3]) + np.array(vignette[:3]) * v[..., None] * vignette[3]
    arr[1::3, :, :3] *= 0.86
    OUT.mkdir(parents=True, exist_ok=True)
    Image.fromarray(arr.clip(0, 255).astype(np.uint8), "RGBA").convert("RGB").save(OUT / name, optimize=True)
    print("wrote", OUT / name)


bake("bg.png", (2, 7, 13), (10, 120, 150, 0.25), (255, 43, 214, 0.10), (25, 240, 255), (255, 43, 214), (0, 0, 0, 0.55))
bake("bg_shadow.png", (8, 1, 4), (150, 12, 40, 0.30), (255, 43, 214, 0.12), (255, 59, 92), (255, 176, 32), (60, 0, 10, 0.75))


def portrait_bg(name, ink, glow, lead):
    """Behind a duelist's portrait: a glow up behind the head, fine vertical
    scan lines, a faint hex grid, darkening to the card body at the bottom.
    Stretched to any portrait box (340x200 on the opponent cards)."""
    w, h = 680, 400  # 2x the opponent card's portrait
    y, x = np.mgrid[0:h, 0:w].astype(np.float32)
    base = np.zeros((h, w, 3), np.float32) + np.array(ink, np.float32)
    g = np.clip(1 - np.sqrt(((x - w * 0.5) / (w * 0.55)) ** 2 + ((y - h * 0.38) / (h * 0.75)) ** 2), 0, 1) ** 1.4
    base += np.array(glow, np.float32)[None, None, :] * g[..., None]
    # Vertical scan lines every 6px (at 1x).
    lines = ((x.astype(int) % 12) < 2).astype(np.float32)
    base += np.array(lead, np.float32) * 0.07 * lines[..., None] * (0.4 + 0.6 * g[..., None])
    img = Image.fromarray(base.clip(0, 255).astype(np.uint8), "RGB").convert("RGBA")
    grid = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    d = ImageDraw.Draw(grid)
    cw, ch = 112, 194  # the backdrop's hex tile, at 2x
    for ty in range(-1, h // ch + 2):
        for tx in range(-1, w // cw + 2):
            ox, oy = tx * cw, ty * ch
            pts = [(56, 0), (112, 32), (112, 96), (56, 128), (0, 96), (0, 32), (56, 0)]
            d.line([(ox + px_, oy + py_) for px_, py_ in pts], fill=lead + (30,), width=2)
            d.line([(ox + 56, oy + 128), (ox + 56, oy + 194)], fill=lead + (30,), width=2)
    img = Image.alpha_composite(img, grid)
    # Down to the card's body colour at the bottom.
    arr = np.array(img).astype(np.float32)
    fade = np.clip((y - h * 0.55) / (h * 0.45), 0, 1)[..., None] * 0.75
    arr[..., :3] = arr[..., :3] * (1 - fade) + np.array(ink, np.float32) * fade
    OUT.mkdir(parents=True, exist_ok=True)
    Image.fromarray(arr.clip(0, 255).astype(np.uint8), "RGBA").convert("RGB").save(OUT / name, optimize=True)
    print("wrote", OUT / name)


portrait_bg("portrait_bg.png", (4, 26, 36), (16, 120, 140), (25, 240, 255))
portrait_bg("portrait_bg_shadow.png", (30, 4, 12), (140, 16, 44), (255, 59, 92))
