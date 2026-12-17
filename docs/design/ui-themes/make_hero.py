"""Bake the three title-screen hero cards the way the Cyberse mockup draws them.

GPUI can't rotate images, blend them in screen mode or blur box shadows, so
each card's mockup look (`.title-hero .hero` in themes/cyberse.css: the light
sheen, the 1px cyan outline, the cyan glow, the drop shadow and the fan's
+-14 degree tilt) is rendered here once, at 2x for sharpness:

    python docs/design/ui-themes/make_hero.py

writes assets/img/ui/hero_0.png (left), hero_1.png (middle), hero_2.png (right).
Every image is CANVAS (at 1x) with the card's centre at the image's centre;
the game draws them CANVAS-sized, centred on the card, and floats them.
The rings behind them are drawn live by the game (ui/src/app.rs).
"""
from pathlib import Path

import numpy as np
from PIL import Image, ImageFilter

ROOT = Path(__file__).resolve().parents[3]
CARDS = ROOT / "assets" / "img" / "cards"
OUT = ROOT / "assets" / "img" / "ui"

S = 2  # bake scale
CARD_W, CARD_H = 250, 364  # 1x, as the mockup's .hero (width 250, card ratio)
CANVAS = (540, 620)  # 1x; fits the tilted card and its shadows
# (card id, tilt in degrees, clockwise) left to right: base.css .hero-0..2.
HEROES = [(46986414, -14), (89631139, 0), (74677422, 14)]
CYAN = np.array([25, 240, 255], np.float32)


def sheen(card):
    """linear-gradient(115deg, transparent 30%, white .25 45%, cyan .2 50%,
    transparent 60%) over the card, in screen mode."""
    h, w = card.shape[:2]
    a = np.radians(115)
    dx, dy = np.sin(a), -np.cos(a)  # CSS angles: 0 = up, clockwise
    length = abs(w * dx) + abs(h * dy)
    y, x = np.mgrid[0:h, 0:w].astype(np.float32)
    t = ((x - w / 2) * dx + (y - h / 2) * dy) / length + 0.5
    stops = [(0.30, (255, 255, 255), 0.0), (0.45, (255, 255, 255), 0.25), (0.50, (25, 240, 255), 0.20), (0.60, (25, 240, 255), 0.0)]
    col = np.zeros((h, w, 3), np.float32)
    alpha = np.zeros((h, w), np.float32)
    for (t0, c0, a0), (t1, c1, a1) in zip(stops, stops[1:]):
        m = (t >= t0) & (t < t1)
        k = ((t - t0) / (t1 - t0))[m]
        alpha[m] = a0 + (a1 - a0) * k
        col[m] = np.array(c0) + (np.array(c1) - np.array(c0)) * k[:, None]
    s = col * alpha[..., None]  # premultiplied layer
    return card + s * (1 - card / 255)  # screen


def shadow_layer(mask, color, alpha, blur, dy=0):
    """A box shadow: the card's mask, offset, blurred (CSS blur radius = 2 sigma)."""
    m = Image.fromarray(mask)
    if dy:
        shifted = Image.new("L", m.size, 0)
        shifted.paste(m, (0, dy))
        m = shifted
    m = m.filter(ImageFilter.GaussianBlur(blur / 2))
    a = np.asarray(m, np.float32) / 255 * alpha
    out = np.zeros(mask.shape + (4,), np.float32)
    out[..., :3] = color
    out[..., 3] = a * 255
    return out


def over(dst, src):
    """Straight-alpha source-over, both float RGBA 0..255."""
    sa, da = src[..., 3:] / 255, dst[..., 3:] / 255
    oa = sa + da * (1 - sa)
    rgb = (src[..., :3] * sa + dst[..., :3] * da * (1 - sa)) / np.maximum(oa, 1e-6)
    return np.concatenate([rgb, oa * 255], axis=-1)


def bake(card_id, tilt, name):
    cw, ch = CARD_W * S, CARD_H * S
    card = Image.open(CARDS / f"{card_id}.png").convert("RGB").resize((cw, ch), Image.LANCZOS)
    card = sheen(np.asarray(card, np.float32))
    # The card, flat and centred on a big transparent canvas, so rotating
    # and blurring never clip.
    big = max(CANVAS) * S
    ox, oy = (big - cw) // 2, (big - ch) // 2
    mask = np.zeros((big, big), np.uint8)
    mask[oy:oy + ch, ox:ox + cw] = 255
    ring = np.zeros((big, big), np.uint8)  # the 1px outline (box-shadow spread)
    ring[oy - S:oy + ch + S, ox - S:ox + cw + S] = 255
    layer = np.zeros((big, big, 4), np.float32)
    layer = over(layer, shadow_layer(mask, (0, 0, 0), 0.7, 60 * S, dy=30 * S))
    layer = over(layer, shadow_layer(mask, CYAN, 0.35, 30 * S))
    outline = np.zeros((big, big, 4), np.float32)
    outline[..., :3] = CYAN
    outline[..., 3] = ring.astype(np.float32) * 0.7
    layer = over(layer, outline)
    face = np.zeros((big, big, 4), np.float32)
    face[oy:oy + ch, ox:ox + cw, :3] = card
    face[oy:oy + ch, ox:ox + cw, 3] = 255
    layer = over(layer, face)
    img = Image.fromarray(layer.clip(0, 255).astype(np.uint8), "RGBA")
    # PIL turns counter-clockwise for positive angles; CSS rotate() is clockwise.
    img = img.rotate(-tilt, resample=Image.BICUBIC, center=(big / 2, big / 2))
    w, h = CANVAS[0] * S, CANVAS[1] * S
    img = img.crop(((big - w) // 2, (big - h) // 2, (big + w) // 2, (big + h) // 2))
    OUT.mkdir(parents=True, exist_ok=True)
    img.save(OUT / name, optimize=True)
    print("wrote", OUT / name, img.size)


for k, (card_id, tilt) in enumerate(HEROES):
    bake(card_id, tilt, f"hero_{k}.png")
