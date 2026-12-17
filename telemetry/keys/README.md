# telemetry/keys/

Secrets that builds use. This folder is committed but its contents are not; only this README is.

## `telemetry.key`

This is the telemetry server's **bootstrap key**. `core/build.rs` builds it into the game, so a build from this checkout with the `telemetry` feature and a server (`DUEL_TELEMETRY_URL`, see `.env.example`) can send duel logs. The game uses it for one thing only: it trades its player id (a random UUID, `player_id` in `saves/settings.txt`) for an app token at `POST $DUEL_TELEMETRY_URL/v1/token`. That app token sends the logs, and only that player's logs. See `telemetry/README.md`.

Anyone with a game binary can read this key back out of it. That's why the key can't send or read logs itself, and why the server rate-limits the tokens it hands out. If it leaks, change `BOOTSTRAP_TOKEN` on the server and put the new key here.

It is the server's `BOOTSTRAP_TOKEN`: copy it into `telemetry/keys/telemetry.key` (or `DUEL_TELEMETRY_KEY` in `.env`).

Without the file, builds have no key. They still log duels to `logs/duels/`, but don't send them. `DUEL_TELEMETRY_KEY` overrides it, at build time (environment or `.env`) or at run time.
