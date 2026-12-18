"""Draw the card faces the mockups show.

The game draws each card's face from its artwork as it's shown; the
mockups (mock.html, packs.html, roulette.html, flow.html) need them as
pictures. This draws every card they name with `card-sample` (the game's
own face drawing), at half size, into `cards/` here:

    python docs/design/ui-themes/make_cards.py

It needs the art (assets/img/cards_cropped and assets/img/card_face: see
the README). `cards/` is Konami's art, so it stays out of git.
"""
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

from PIL import Image

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
OUT = HERE / "cards"
ART = ROOT / "assets" / "img" / "cards_cropped"
WIDTH = 406  # half the drawn face (813 x 1185); the mockups show cards smaller


def ids() -> list[str]:
    """Every card the mockups' scripts and pages name: each number of four
    to nine digits that has an artwork (not prices or coins)."""
    found = set()
    for f in list(HERE.glob("*.js")) + list(HERE.glob("*.html")):
        found |= set(re.findall(r"\b\d{4,9}\b", f.read_text(encoding="utf-8")))
    return sorted((i for i in found if (ART / f"{int(i)}.jpg").exists()), key=int)


def main() -> int:
    want = ids()
    OUT.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory() as tmp:
        cmd = ["cargo", "run", "--quiet", "--release", "-p", "card_face", "--bin", "card-sample", "--", "--out", tmp, *want]
        subprocess.run(cmd, cwd=ROOT, check=True)
        drawn = 0
        for f in Path(tmp).glob("*.png"):
            if f.stem == "sheet":
                continue
            img = Image.open(f)
            img.resize((WIDTH, round(img.height * WIDTH / img.width)), Image.LANCZOS).save(OUT / f.name, optimize=True)
            drawn += 1
    missing = [i for i in want if not (OUT / f"{i}.png").exists()]
    print(f"{drawn} faces in {OUT}")
    if missing:
        print(f"{len(missing)} cards weren't drawn: {' '.join(missing)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
