# The game in a browser

The whole game compiles to WebAssembly and runs in a page: the same code as
the desktop game, with stand-ins for what a page can't do. Nothing runs on a
server but a plain file server.

## Build and play

Once:

    rustup target add wasm32-unknown-unknown
    cargo install wasm-bindgen-cli --version <the version in Cargo.lock> --locked

Then, with the game's art and sounds in `assets/`:

    python tools/web.py build
    python tools/web.py serve --port 8080

and open <http://localhost:8080>. The build goes to `target/web`: a folder of
plain files any web server can serve (it needs no special headers, but
WebGPU needs `https` or `localhost`).

**The build holds the game's art and sounds, which aren't ours to give out.**
Keep it on this computer or behind a login.

## What differs from the desktop game

| | Desktop | Browser | Where |
|---|---|---|---|
| Files, clock | `std` | `duel_core::plat` | `core/src/plat/` |
| Cards | `cards.db` (SQLite) | `cards.cbor`, made from it at build time | `core/src/card.rs` |
| Card faces | drawn when first shown | drawn at build time (`faces/`) | `card_face/src/bin/web_assets.rs` |
| Pictures | read from disk | fetched by the page | `ui/src/files.rs` |
| Saves, settings | `saves/` | the page's `localStorage` (`ygo-rogue/...`) | `core/src/plat/web.rs` |
| The duel's field | read back from the GPU and drawn as a picture | drawn on a canvas under the game's | `ui/src/scene/readback.rs` |
| Other 3D pictures | read back at once | read back a frame or two later | `ui/src/scene/readback.rs` |
| Sound | rodio | the page's audio elements | `ui/src/sound/page.rs` |
| Threads | yes | one only | |
| Duel logs, run records | kept in `logs/`, and sent if the player said yes | sent if the player said yes, then forgotten; else never made | `core/src/log/upload/` |
| Duels as they are played | a thread with a socket | the page's `WebSocket` | `core/src/log/live/` |
| Updates, Quit | yes | no | |

Files the game reads as it starts are packed in `boot.bin`; the rest are
fetched as they are needed.

Saves belong to the address (and port) the game is played at, and clearing
the browser's site data deletes them.

## Rules for new code

- Read and write files with `duel_core::plat::fs`, ask whether one is there
  with `Files` (`on_disk`, `file_on_disk`, `dir_on_disk`), and take the time
  from `duel_core::plat::time`. `std`'s compile, but fail in a browser.
- Load pictures with `crate::files`: `img()` to show one, `open_image` to
  decode one, `image_size` for its size.
- No threads and no waiting: a page that waits for something stops for good.
- In the duel, nothing opaque may cover the whole screen behind the panels:
  the field is seen through the game there.
