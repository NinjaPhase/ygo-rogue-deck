"""Record flow.html (a scripted run through the screens with each theme's page
transitions) to shots/<theme>/flow.mp4.

The page runs on a virtual clock: each frame we advance it 40 ms, pin every
CSS animation to that time and screenshot, then encode at 25 fps. Slow
software rendering can't drop or stretch frames this way.

    python record.py              every theme
    python record.py -t cyberse   one theme
"""
import argparse
import asyncio
import shutil
import subprocess
from pathlib import Path

import imageio_ffmpeg
from playwright.async_api import async_playwright

HERE = Path(__file__).resolve().parent
SHOTS = HERE / 'shots'
THEMES = ['cyberse']
W, H, FPS = 1280, 800, 25


async def record(browser, theme):
    frames = SHOTS / theme / '_frames'
    shutil.rmtree(frames, ignore_errors=True)
    frames.mkdir(parents=True)
    page = await browser.new_page(viewport={'width': W, 'height': H})
    await page.goto((HERE / 'flow.html').as_uri() + f'?theme={theme}&vt=1')
    await page.wait_for_function('window.__idle && window.__idle()', timeout=30000)
    n = 0
    while True:
        await page.evaluate(f'window.__advance({1000 // FPS})')
        await page.screenshot(path=str(frames / f'{n:05d}.jpg'), type='jpeg', quality=92)
        n += 1
        if await page.evaluate('!!window.FLOW_DONE') or n > FPS * 90:
            break
    await page.close()
    out = SHOTS / theme / 'flow.mp4'
    subprocess.run([imageio_ffmpeg.get_ffmpeg_exe(), '-loglevel', 'error', '-y', '-framerate', str(FPS), '-i', str(frames / '%05d.jpg'),
                    '-c:v', 'libx264', '-pix_fmt', 'yuv420p', '-crf', '18', '-movflags', '+faststart', str(out)], check=True)
    shutil.rmtree(frames, ignore_errors=True)
    print(f'{theme}: {n} frames ({n / FPS:.1f}s) -> {out}')


async def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('-t', '--theme', action='append')
    a = ap.parse_args()
    async with async_playwright() as p:
        browser = await p.chromium.launch(args=['--allow-file-access-from-files'])
        await asyncio.gather(*(record(browser, t) for t in (a.theme or THEMES)))
        await browser.close()


asyncio.run(main())
