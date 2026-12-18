"""Screenshot the mockups with headless Chrome.

    python shoot.py                      every theme x screen, storyboards, compare sheets
    python shoot.py -t cyberse           one theme
    python shoot.py -t cyberse -s title  one shot
    python shoot.py --no-story --no-sheets

Shots: shots/<theme>/<NN>-<screen>.png, storyboards shots/<theme>/story-<name>.png,
compare sheets shots/compare-<screen>.png.
"""
import argparse
import asyncio
import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

HERE = Path(__file__).resolve().parent
SHOTS = HERE / 'shots'

THEMES = ['cyberse']
NAMES = {'cyberse': 'Cyberse Link'}
SCREENS = ['title', 'slots', 'slots-delete', 'path', 'round', 'round-normal', 'trunk', 'shop', 'vs', 'vs-normal', 'battle', 'battle-shadow', 'turn', 'victory', 'sigil', 'runend', 'runend-lost', 'components', 'battle-prompt', 'shop-pack', 'shop-sigil', 'round-many', 'round-info', 'shadow-duelist', 'components-2', 'components-3', 'trunk-attr', 'trunk-type', 'trunk-level', 'trunk-sort', 'character', 'character-loadout', 'character-locked', 'trunk-detail', 'trunk-detail-many', 'character-soon', 'trunk-related', 'trunk-related-unowned', 'trunk-related-added', 'trunk-related-list', 'trunk-related-list-unowned', 'trunk-related-field', 'trunk-related-trap', 'trunk-related-end', 'battle-sigils', 'path-sigil', 'shadow-duelist-sigil', 'sigil-cursed', 'round-cursed', 'round-cursed-info', 'round-cursed-long', 'sigil-cursed-long', 'battle-phases', 'vs-card', 'slots-many', 'vs-long',
           'bp-chain', 'bp-target', 'bp-deck', 'bp-gy', 'bp-gy-pick', 'bp-hand', 'bp-hand-confirm', 'bp-summon', 'bp-option', 'bp-type', 'bp-attr', 'bp-name', 'bp-number', 'bp-lp', 'bp-coin',
           'sigil-overflow', 'sigil-closed', 'sigil-a-drawer', 'sigil-a-scrolled', 'sigil-b-ledger', 'sigil-c-flip',
           'battle-sigil-ask', 'battle-sigil-pick', 'battle-sigil-pick-multi', 'battle-sigil-pick-hand', 'battle-sigil-pick-many', 'battle-sigil-pick-many-scrolled', 'battle-sigil-pick-many-tab', 'round-fuse', 'shop-sigil-fuse',
           'ca-show-boss', 'ca-show-you', 'ca-show-sigil', 'ca-chain', 'ca-faces',
           'bp-hand-limit', 'bp-hand-limit-confirm',
           'ct-field', 'ct-tick-down', 'ct-drakmord', 'ct-tick-up', 'ct-info-counters', 'ct-info-counters-one', 'ct-info-timer', 'ct-tokens', 'ct-token-gone', 'ct-sheet',
           'unlock', 'unlock-feat', 'unlock-two']
# Settled state for stills: long after every entrance animation.
STILL_MS = 6000
# Storyboards: (name, screen, frame times in ms).
STORIES = [
    ('enter', 'round', [0, 120, 260, 420, 700, 1200]),
    ('score', 'victory', [0, 300, 700, 1100, 1600, 2600]),
    ('turn', 'turn', [0, 150, 350, 600, 1000, 1600]),
    ('vs', 'vs', [0, 250, 550, 900, 1300, 2000]),
    ('unlock', 'unlock', [0, 600, 1000, 1250, 1600, 2600]),
]
W, H = 1280, 800


async def shoot_all(jobs, conc):
    """Every (theme, screen, out, freeze) job in one headless Chromium, `conc` pages at a time."""
    from playwright.async_api import async_playwright
    sem = asyncio.Semaphore(conc)
    ok = 0
    async with async_playwright() as p:
        browser = await p.chromium.launch(args=['--allow-file-access-from-files'])

        async def one(theme, screen, out, freeze):
            nonlocal ok
            async with sem:
                out.parent.mkdir(parents=True, exist_ok=True)
                page = await browser.new_page(viewport={'width': W, 'height': H}, device_scale_factor=1)
                try:
                    url = (HERE / 'mock.html').as_uri() + f'?theme={theme}&screen={screen}&freeze={freeze}'
                    await page.goto(url)
                    await page.wait_for_selector('html[data-ready]', state='attached', timeout=20000)
                    await page.wait_for_timeout(120)
                    await page.screenshot(path=str(out))
                    ok += 1
                except Exception as e:
                    print('FAIL', theme, screen, freeze, e)
                finally:
                    await page.close()

        await asyncio.gather(*(one(*j) for j in jobs))
        await browser.close()
    return ok


def font(size):
    for f in ['fonts/Rajdhani-Bold.ttf', 'C:/Windows/Fonts/segoeuib.ttf']:
        p = HERE / f if not f.startswith('C:') else Path(f)
        if p.exists():
            return ImageFont.truetype(str(p), size)
    return ImageFont.load_default()


def sheet(tiles, cols, scale, title, out, labels):
    tw, th = int(W * scale), int(H * scale)
    pad, head, lab = 16, 56, 30
    rows = (len(tiles) + cols - 1) // cols
    img = Image.new('RGB', (pad + cols * (tw + pad), head + rows * (th + lab + pad)), (14, 14, 18))
    d = ImageDraw.Draw(img)
    d.text((pad, 12), title, font=font(34), fill=(240, 240, 240))
    for k, (path, label) in enumerate(zip(tiles, labels)):
        x = pad + (k % cols) * (tw + pad)
        y = head + (k // cols) * (th + lab + pad)
        d.text((x, y), label, font=font(22), fill=(200, 200, 210))
        if path and Path(path).exists():
            img.paste(Image.open(path).convert('RGB').resize((tw, th), Image.LANCZOS), (x, y + lab))
    img.save(out)
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('-t', '--theme', action='append')
    ap.add_argument('-s', '--screen', action='append')
    ap.add_argument('--no-story', action='store_true')
    ap.add_argument('--no-sheets', action='store_true')
    ap.add_argument('-j', type=int, default=6)
    a = ap.parse_args()
    themes = a.theme or THEMES
    screens = a.screen or SCREENS

    jobs = []
    for t in themes:
        for s in screens:
            jobs.append((t, s, SHOTS / t / f'{SCREENS.index(s) + 1:02d}-{s}.png', STILL_MS))
        if not a.no_story and not a.screen:
            for name, s, times in STORIES:
                for k, ms in enumerate(times):
                    jobs.append((t, s, SHOTS / t / 'frames' / f'{name}-{k}.png', ms))
    ok = asyncio.run(shoot_all(jobs, a.j))
    print(f'{ok}/{len(jobs)} shots')

    if not a.no_story and not a.screen:
        for t in themes:
            for name, s, times in STORIES:
                frames = [SHOTS / t / 'frames' / f'{name}-{k}.png' for k in range(len(times))]
                sheet(frames, 3, 0.4, f'{NAMES[t]} · {name} transition', SHOTS / t / f'story-{name}.png',
                      [f'{ms} ms' for ms in times])


if __name__ == '__main__':
    sys.exit(main())
