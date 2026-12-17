"""Screenshot the card roulette lab (roulette.html) with headless Chrome.

    python roulette_shoot.py            every style x count: mid-spin and landed
    python roulette_shoot.py --sheet    also a contact sheet per style

Shots: shots/roulette/<style>-<count>[-row]-<spin|land>.png
"""
import argparse
import asyncio
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

HERE = Path(__file__).resolve().parent
OUT = HERE / 'shots' / 'roulette'
STYLES = {'A': 'Reel', 'B': 'Slot machine', 'C': 'Data carousel', 'C2': 'Data carousel, 2.5D (GPUI)', 'D': 'Shuffle & deal'}
COUNTS = [('1', 'grid'), ('2', 'grid'), ('5', 'grid'), ('5', 'row'), ('6', 'grid'), ('6', 'row')]
# Mid-spin (the reels still moving) and long after landing.
FRAMES = {'idle': None, 'spin': 1500, 'land': 9000}


def name(style, count, layout, frame):
    return f"{style}-{count}{'-row' if layout == 'row' else ''}-{frame}.png"


async def shoot(jobs):
    from playwright.async_api import async_playwright
    async with async_playwright() as p:
        browser = await p.chromium.launch(args=['--allow-file-access-from-files'])
        page = await browser.new_page(viewport={'width': 1340, 'height': 1100})
        for style, count, layout, frame, rar in jobs:
            q = f'style={style}&count={count}&layout={layout}&rar={rar}&seed=7&sound=off'
            if FRAMES[frame] is not None:
                q += f'&freeze={FRAMES[frame]}'
            await page.goto((HERE / 'roulette.html').as_uri() + '?' + q)
            await page.wait_for_selector('html[data-ready]', state='attached', timeout=20000)
            await page.wait_for_timeout(250)
            out = OUT / name(style, count, layout, frame)
            await page.locator('#stage').screenshot(path=str(out))
            print(out.name)
        await browser.close()


def sheet(style):
    """Every count of one style, landed, on one image."""
    tiles = [Image.open(OUT / name(style, c, l, 'land')) for c, l in COUNTS]
    w, h = tiles[0].size
    tw, th = w // 2, h // 2
    img = Image.new('RGB', (tw * 3, (th + 30) * 2), '#0c0c10')
    d = ImageDraw.Draw(img)
    try:
        font = ImageFont.truetype(str(HERE / 'fonts' / 'Inter.ttf'), 18)
    except OSError:
        font = ImageFont.load_default()
    for n, ((c, l), t) in enumerate(zip(COUNTS, tiles)):
        x, y = (n % 3) * tw, (n // 3) * (th + 30)
        d.text((x + 10, y + 5), f'{style} · {STYLES[style]} · {c} card{"s" if c != "1" else ""}{" (one row)" if l == "row" else ""}', fill='#e8e8ee', font=font)
        img.paste(t.resize((tw, th)), (x, y + 30))
    img.save(OUT / f'sheet-{style}.png')


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--sheet', action='store_true')
    ap.add_argument('-s', '--style', choices=list(STYLES))
    a = ap.parse_args()
    OUT.mkdir(parents=True, exist_ok=True)
    styles = [a.style] if a.style else list(STYLES)
    jobs = []
    for s in styles:
        for c, l in COUNTS:
            # Mixed results for the many-card layouts; an Ultra Rare for one card, a Rare and a Super for two.
            rar = 'ultra' if c == '1' else 'mixed'
            for f in FRAMES:
                if f == 'idle' and (c, l) not in (('2', 'grid'),):
                    continue
                jobs.append((s, c, l, f, rar))
    asyncio.run(shoot(jobs))
    if a.sheet:
        for s in styles:
            sheet(s)


if __name__ == '__main__':
    main()


async def record(styles, counts=(('5', 'grid'), ('1', 'grid'))):
    """A short video per style and count: Spin All, then hold on the result."""
    from playwright.async_api import async_playwright
    async with async_playwright() as p:
        browser = await p.chromium.launch(args=['--allow-file-access-from-files', '--autoplay-policy=no-user-gesture-required'])
        for style in styles:
            for count, layout in counts:
                ctx = await browser.new_context(viewport={'width': 1280, 'height': 800}, record_video_dir=str(OUT / 'video-tmp'), record_video_size={'width': 1280, 'height': 800})
                page = await ctx.new_page()
                await page.goto((HERE / 'roulette.html').as_uri() + f'?style={style}&count={count}&layout={layout}&rar={"ultra" if count == "1" else "mixed"}&seed=7&sound=off')
                await page.wait_for_selector('html[data-ready]', state='attached', timeout=20000)
                # Just the stage, full-window.
                await page.add_style_tag(content='body.lab>*:not(.stage){display:none!important} body.lab{padding:0} .stage{border-radius:0}')
                await page.evaluate('dispatchEvent(new Event("resize"))')
                await page.wait_for_timeout(700)
                await page.click('#spin-all')
                await page.wait_for_timeout(6500)
                path = await page.video.path()
                await ctx.close()
                dest = OUT / f'{style}-{count}.webm'
                Path(path).replace(dest)
                print(dest.name)
        await browser.close()
