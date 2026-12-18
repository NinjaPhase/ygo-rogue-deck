"""Screenshot the Collection mockup board with headless Chromium.

    python shoot.py        shots/board.png (the whole page), shots/NN-<section>.png
                           and shots/screen-NN.png (each 1280x800 screen alone)
"""
import asyncio
from pathlib import Path

HERE = Path(__file__).resolve().parent
SHOTS = HERE / 'shots'


async def main():
    from playwright.async_api import async_playwright
    SHOTS.mkdir(exist_ok=True)
    async with async_playwright() as p:
        browser = await p.chromium.launch(args=['--allow-file-access-from-files'])
        page = await browser.new_page(viewport={'width': 1500, 'height': 900}, device_scale_factor=1)
        await page.goto((HERE / 'index.html').as_uri())
        await page.wait_for_selector('html[data-ready]', state='attached', timeout=20000)
        await page.wait_for_timeout(300)
        await page.screenshot(path=str(SHOTS / 'board.png'), full_page=True)
        for sec in await page.query_selector_all('section.sec'):
            sid = await sec.get_attribute('id')
            title = (await sec.eval_on_selector('h2', 'h => h.childNodes[1].textContent')).strip().lower()
            slug = ''.join(c if c.isalnum() else '-' for c in title).strip('-')
            while '--' in slug:
                slug = slug.replace('--', '-')
            await sec.screenshot(path=str(SHOTS / f'{sid[1:].zfill(2)}-{slug}.png'))
        for i, scr in enumerate(await page.query_selector_all('.scr'), 1):
            await scr.screenshot(path=str(SHOTS / f'screen-{i:02}.png'))
        await browser.close()


asyncio.run(main())
