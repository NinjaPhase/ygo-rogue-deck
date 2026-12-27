"""Read set lists, galleries and files from Yugipedia's MediaWiki API.

Shared by tools/cards/import_set.py (--source yugipedia) and tools/cards/fetch_images.py
(--source yugipedia). Requests go out at most one every DELAY seconds with a
generic User-Agent.
"""

import html
import json
import re
import time
import urllib.parse
import urllib.request

API = "https://yugipedia.com/api.php"
USER_AGENT = "yugioh-set-importer/1.0"
DELAY = 1.5  # seconds between requests, well under 1 per second

_last = 0.0


def get(url: str) -> bytes:
    """GET a URL, waiting so requests stay at most one per DELAY seconds."""
    global _last
    wait = _last + DELAY - time.monotonic()
    if wait > 0:
        time.sleep(wait)
    req = urllib.request.Request(url, headers={"User-Agent": USER_AGENT})
    try:
        with urllib.request.urlopen(req, timeout=60) as resp:
            return resp.read()
    finally:
        _last = time.monotonic()


def api(**params) -> dict:
    params = {"format": "json", **params}
    return json.loads(get(API + "?" + urllib.parse.urlencode(params)))


def wikitext(title: str) -> str | None:
    """A page's wikitext, or None when the page doesn't exist."""
    data = api(action="query", prop="revisions", rvprop="content", rvslots="main",
               titles=title, redirects=1)
    page = next(iter(data["query"]["pages"].values()))
    revs = page.get("revisions")
    if not revs:
        return None
    return revs[0]["slots"]["main"]["*"]


def pages(titles: list[str]) -> dict[str, str]:
    """Each title's wikitext, the pages that exist only, in one request (at
    most 50 titles): keyed by the title asked for, through redirects."""
    data = api(action="query", prop="revisions", rvprop="content", rvslots="main",
               titles="|".join(titles), redirects=1)
    back = {t: t for t in titles}
    for key in ("normalized", "redirects"):
        for r in data["query"].get(key, []):
            back[r["to"]] = back.get(r["from"], r["from"])
    out = {}
    for page in data["query"]["pages"].values():
        revs = page.get("revisions")
        if revs:
            out[back.get(page["title"], page["title"])] = revs[0]["slots"]["main"]["*"]
    return out


def _entries(text: str) -> list[tuple[str, str, str | None]]:
    """(number, name, rarity or None) from a {{Set list}} / {{Set gallery}} body."""
    out = []
    for line in text.splitlines():
        line = line.split("//", 1)[0].strip()
        parts = [p.strip() for p in line.split(";")]
        if len(parts) < 2 or not re.match(r"^[A-Z0-9]+-[A-Z]*\d+$", parts[0]):
            continue
        out.append((parts[0], parts[1], parts[2] if len(parts) > 2 and parts[2] else None))
    return out


def set_list(set_name: str, region: str = "NA") -> list[tuple[str, str, str]]:
    """(number, name, rarity) for every card on the set's card list page."""
    title = f"Set Card Lists:{set_name} (TCG-{region})"
    text = wikitext(title)
    if text is None:
        raise SystemExit(f"Yugipedia has no page {title!r}")
    default = re.search(r"\|\s*rarities\s*=\s*([^|\n]+)", text)
    default = default.group(1).strip() if default else "Common"
    return [(n, name, r or default) for n, name, r in _entries(text)]


def galleries(set_name: str, region: str = "NA") -> list[str]:
    """Titles of the set's card galleries for one region (1st Edition, Unlimited...)."""
    prefix = f"Set Card Galleries:{set_name} (TCG-{region}"
    data = api(action="query", list="prefixsearch", pssearch=prefix, pslimit=50)
    return [p["title"] for p in data["query"]["prefixsearch"] if p["title"].startswith(prefix)]


def gallery_rarities(title: str) -> dict[str, str]:
    """number -> rarity written on a gallery page (only where one is written)."""
    text = wikitext(title) or ""
    return {n: r for n, _, r in _entries(text) if r}


def gallery_images(title: str) -> dict[str, list[tuple[str, int, int]]]:
    """number -> [(original image URL, width, height)] from a rendered gallery page."""
    data = api(action="parse", page=title, prop="text")
    page = data["parse"]["text"]["*"]
    out: dict[str, list[tuple[str, int, int]]] = {}
    for box in page.split('class="gallerybox"')[1:]:
        img = re.search(r'<img [^>]*src="([^"]+)"[^>]*data-file-width="(\d+)"[^>]*data-file-height="(\d+)"', box)
        num = re.search(r'class="gallerytext">\s*<a [^>]*>([A-Z0-9]+-[A-Z]*\d+)</a>', box)
        if not img or not num:
            continue
        src = html.unescape(img.group(1))
        # Thumbnails live at /thumb/a/ab/File.png/120px-File.png; the original at /a/ab/File.png.
        m = re.match(r"^(https://[^/]+)/thumb/(.+)/[^/]+$", src)
        url = f"{m.group(1)}/{m.group(2)}" if m else src
        out.setdefault(num.group(1), []).append((url, int(img.group(2)), int(img.group(3))))
    return out


def file_url(name: str) -> str:
    """The original upload's URL for File:<name>."""
    data = api(action="query", prop="imageinfo", iiprop="url", titles=f"File:{name}")
    page = next(iter(data["query"]["pages"].values()))
    info = page.get("imageinfo")
    if not info:
        raise SystemExit(f"Yugipedia has no file {name!r}")
    return info[0]["url"]


def card_tables(names: list[str]) -> dict[str, dict[str, str]]:
    """name -> the fields of its {{CardTable2}} (attribute, types, level, atk, def, password...)."""
    out: dict[str, dict[str, str]] = {}
    for i in range(0, len(names), 50):
        batch = names[i:i + 50]
        data = api(action="query", prop="revisions", rvprop="content", rvslots="main",
                   titles="|".join(batch), redirects=1)
        # Map normalized / redirected titles back to the names asked for.
        back = {n: n for n in batch}
        for key in ("normalized", "redirects"):
            for r in data["query"].get(key, []):
                back[r["to"]] = back.get(r["from"], r["from"])
        for page in data["query"]["pages"].values():
            revs = page.get("revisions")
            if not revs:
                continue
            fields = {}
            for m in re.finditer(r"^\|\s*(\w+)\s*=\s*(.*)$", revs[0]["slots"]["main"]["*"], re.M):
                fields.setdefault(m.group(1), m.group(2).strip())
            out[back.get(page["title"], page["title"])] = fields
    return out
