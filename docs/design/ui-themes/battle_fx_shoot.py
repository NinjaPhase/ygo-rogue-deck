"""Screenshot the battle effects lab (battle-fx.html) with headless Chrome.

    python battle_fx_shoot.py                a storyboard of every style and result
    python battle_fx_shoot.py -s C -a fire   one style, one attacker
    python battle_fx_shoot.py --elements     style C with each attribute

Shots: shots/battle-fx/<style>-<attacker>.png, a row per result: before the
hit, the hit, just after, the break-up, the LP.
"""
import argparse
import asyncio
import io
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

HERE = Path(__file__).resolve().parent
OUT = HERE / 'shots' / 'battle-fx'
STYLES = {'0': 'Today', 'A': 'Card clash', 'B': 'Showdown', 'C': 'Elemental strike', 'D': 'Solid Vision'}
RESULTS = ['win', 'lose', 'tie', 'def', 'wall', 'flip', 'direct', 'final']
ATTACKERS = ['dark', 'light', 'fire', 'water', 'wind', 'earth']
W, H = 512, 320


def frames(i):
    after = i['hit'] + i['stop']
    return [i['hit'] * .45, i['hit'] - 60, i['hit'] + 30, after + 90, (i['kill'] or after) + 220, (i['lpAt'] or i['end']) + 120]


async def sheet(browser, name, rows, extra):
    """`rows`: (label, options) each; one strip of frames per row."""
    page = await browser.new_page(viewport={'width': 688, 'height': 1000})
    errors = []
    page.on('pageerror', lambda e: errors.append(str(e)))
    await page.goto((HERE / 'battle-fx.html').as_uri() + '?sound=off&freeze=0')
    await page.wait_for_selector('html[data-ready]', state='attached', timeout=20000)
    stage, strips = page.locator('#stage'), []
    for label, o in rows:
        await page.evaluate('o => LAB.set(o)', {**extra, **o})
        shots = []
        for ms in frames(await page.evaluate('LAB.info()')):
            await page.evaluate('ms => LAB.seek(ms)', ms)
            shots.append((round(ms), Image.open(io.BytesIO(await stage.screenshot(type='jpeg', quality=92))).resize((W, H))))
        strips.append((label, shots))
    await page.close()
    img = Image.new('RGB', (W * 6, (H + 24) * len(strips)), '#0c0c10')
    d, font = ImageDraw.Draw(img), ImageFont.truetype(str(HERE / 'fonts' / 'Inter.ttf'), 15)
    for r, (label, shots) in enumerate(strips):
        for c, (ms, s) in enumerate(shots):
            d.text((c * W + 6, r * (H + 24) + 3), f'{label} · {ms} ms' if c == 0 else f'{ms} ms', fill='#e8e8ee', font=font)
            img.paste(s, (c * W, r * (H + 24) + 24))
    img.save(OUT / f'{name}.png')
    print(name, *errors, sep='\n  ' if errors else '')
    return errors


async def run(jobs):
    from playwright.async_api import async_playwright
    async with async_playwright() as p:
        browser = await p.chromium.launch(args=['--allow-file-access-from-files'])
        limit = asyncio.Semaphore(3)

        async def one(j):
            async with limit:
                return await sheet(browser, *j)
        bad = [e for r in await asyncio.gather(*map(one, jobs)) for e in r]
        await browser.close()
    return bad


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('-s', '--style', choices=list(STYLES))
    ap.add_argument('-a', '--attacker', choices=ATTACKERS, default='dark')
    ap.add_argument('--by', choices=['you', 'opp'], default='you')
    ap.add_argument('--bright', action='store_true')
    ap.add_argument('--elements', action='store_true')
    a = ap.parse_args()
    OUT.mkdir(parents=True, exist_ok=True)
    extra = {'from': a.by, 'bg': 'bright' if a.bright else 'dark'}
    tail = ('-opp' if a.by == 'opp' else '') + ('-bright' if a.bright else '')
    if a.elements:
        jobs = [(f'C-elements{tail}', [(x.upper(), {'style': 'C', 'atk': x, 'res': 'win'}) for x in ATTACKERS], extra)]
    else:
        jobs = [(f'{s}-{a.attacker}{tail}', [(f'{STYLES[s]}: {r}', {'style': s, 'atk': a.attacker, 'res': r}) for r in RESULTS], extra) for s in ([a.style] if a.style else STYLES)]
    raise SystemExit(1 if asyncio.run(run(jobs)) else 0)


if __name__ == '__main__':
    main()
