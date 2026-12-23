"""Screenshot the card or sigil effects lab (card-fx.html) with headless Chrome.

    python card_fx_shoot.py                  storyboard sheets for every group
    python card_fx_shoot.py -f chain -f flip only these effects
    python card_fx_shoot.py --chosen         only the chosen ideas
    python card_fx_shoot.py --bright         on the bright field
    python card_fx_shoot.py --sigils         the sigil effects lab (sigil-fx.html)

Shots: <group>-<n>.png in shots/card-fx/ (or shots/sigil-fx/), a row per idea and case, six frames
spread evenly over it.
"""
import argparse
import asyncio
import io
import re
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

HERE = Path(__file__).resolve().parent
LAB = 'card-fx'  # the page, and the folder in shots/
W, H, N = 512, 320, 6


async def open_lab(browser, errors):
    page = await browser.new_page(viewport={'width': 688, 'height': 1300})
    page.on('pageerror', lambda e: errors.append(str(e)))
    await page.goto((HERE / f'{LAB}.html').as_uri() + '?sound=off&freeze=0')
    await page.wait_for_selector('html[data-ready]', state='attached', timeout=20000)
    return page


async def sheet(browser, limit, name, rows, bg):
    async with limit:
        errors = []
        page = await open_lab(browser, errors)
        img = Image.new('RGB', (W * N, (H + 24) * len(rows)), '#0c0c10')
        d, font = ImageDraw.Draw(img), ImageFont.truetype(str(HERE / 'fonts' / 'Inter.ttf'), 15)
        for r, (fx, v, c, label) in enumerate(rows):
            end = await page.evaluate('o => LAB.set(o)', {'fx': fx, 'v': v, 'c': c, 'bg': bg})
            for i in range(N):
                ms = end * (i + .6) / N
                await page.evaluate('ms => LAB.seek(ms)', ms)
                s = Image.open(io.BytesIO(await page.locator('#stage').screenshot(type='jpeg', quality=92))).resize((W, H))
                d.text((i * W + 6, r * (H + 24) + 3), f'{label} · {ms:.0f} ms' if i == 0 else f'{ms:.0f} ms', fill='#e8e8ee', font=font)
                img.paste(s, (i * W, r * (H + 24) + 24))
        img.save(HERE / 'shots' / LAB / f'{name}.png')
        await page.close()
        print(name, *errors, sep='\n  ' if errors else '')
        return errors


async def run(only, bg, chosen_only):
    from playwright.async_api import async_playwright
    async with async_playwright() as p:
        browser = await p.chromium.launch(args=['--allow-file-access-from-files'])
        page = await open_lab(browser, [])
        sheets = {}
        for fx, group, name, ideas, cases, chosen in await page.evaluate('LAB.all()'):
            if only and fx not in only:
                continue
            key = 'picked' if only else 'chosen' if chosen_only else re.sub(r'\W+', '-', group.lower())
            rows = [(fx, v, c, f'{name}: {n}{", " + m if m else ""}') for v, n in ideas.items() if v in chosen or not chosen_only for c, m in cases[v].items()]
            sheets.setdefault(key, []).extend(rows)
        # At most ten rows a sheet, so they can be read.
        sheets = {f'{k}-{i // 10 + 1}': r[i:i + 10] for k, r in sheets.items() for i in range(0, len(r), 10)}
        await page.close()
        limit, tail = asyncio.Semaphore(6), '-bright' if bg == 'bright' else ''
        bad = await asyncio.gather(*(sheet(browser, limit, k + tail, rows, bg) for k, rows in sheets.items()))
        await browser.close()
    return any(bad)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('-f', '--fx', action='append')
    ap.add_argument('--bright', action='store_true')
    ap.add_argument('--chosen', action='store_true')
    ap.add_argument('--sigils', action='store_true')
    a = ap.parse_args()
    if a.sigils:
        global LAB
        LAB = 'sigil-fx'
    (HERE / 'shots' / LAB).mkdir(parents=True, exist_ok=True)
    raise SystemExit(1 if asyncio.run(run(a.fx, 'bright' if a.bright else 'dark', a.chosen)) else 0)


if __name__ == '__main__':
    main()
