"""Render the pack lab's synth stingers to the game's sound folder.

The lab (packs.html) synthesizes its rarity and ace stingers with Web Audio;
this renders each offline (window.LAB.exportStinger) to assets/sound/pack_*.wav,
and copies the Blue-Eyes thunder recordings beside them. The files a stinger
layers in the lab (reveal.wav, summon.wav, ...) the game plays itself.

    python docs/design/ui-themes/export_sounds.py
"""

import base64
import shutil
from pathlib import Path

from playwright.sync_api import sync_playwright

HERE = Path(__file__).resolve().parent
OUT = HERE.parents[2] / "assets" / "sound"

# (file, SFX name in packs.js, seconds, arguments)
STINGERS = [
    ("pack_sp", "sp", 0.3, []),
    ("pack_rare", "rare", 1.2, []),
    ("pack_super", "super", 1.5, []),
    ("pack_ultra", "ultraHit", 2.0, []),
    ("pack_secret", "secretHit", 1.5, []),
    ("pack_rise", "rise", 1.3, [1.1]),
    ("pack_swell", "swell", 1.6, [1.4]),
    ("pack_roar", "bewd", 2.2, []),
    ("pack_fire", "rebd", 2.5, []),
    ("pack_arcane", "dm", 3.0, []),
    ("pack_pad", "exodiaPad", 3.8, []),
    ("pack_clank", "clank", 0.6, []),
    ("pack_boom", "boom", 1.2, []),
]

THUNDER = {
    "pack_thunder_clap.mp3": "u_q2hb2391vb-thunder-clap-521194.mp3",
    "pack_thunder_dry.mp3": "dragon-studio-dry-thunder-443132.mp3",
    "pack_thunder_loud.mp3": "universfield-loud-thunder-192165.mp3",
}


def main():
    with sync_playwright() as p:
        browser = p.chromium.launch()
        page = browser.new_page()
        page.goto((HERE / "packs.html").as_uri())
        page.wait_for_function("() => !!(window.LAB && window.LAB.exportStinger)")
        for out, name, secs, args in STINGERS:
            wav = page.evaluate(
                "([name, secs, args]) => window.LAB.exportStinger(name, secs, ...args)",
                [name, secs, args],
            )
            data = base64.b64decode(wav)
            (OUT / f"{out}.wav").write_bytes(data)
            print(f"{out}.wav  {len(data) // 1024} KB")
        browser.close()
    for out, src in THUNDER.items():
        shutil.copyfile(HERE / "sounds" / src, OUT / out)
        print(out)


if __name__ == "__main__":
    main()
