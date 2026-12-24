# duel_telemetry

The duel log server. A game built with the `telemetry` feature (on by default) sends each finished duel's log to the game's own server (`BUILT_IN_URL` in `core/src/log/telemetry.rs`), or the one in `DUEL_TELEMETRY_URL` when it was built (see `.env.example`). It sends each Duel as it is played too, so it can be watched ([Live Duels](#live-duels)). Without the feature, without the server's key, or with Settings → Duel Logs turned off, duels are only logged locally. It sends a record of each run too (`duel_core::log::RunRecord`): after each of its Duels, and as its save is deleted. The dashboard at `/` says what ends runs and what wins them, by mode; the viewer (`/logs`, `/duel/<id>`) shows single Duels. For the log format see `duel_core::log` (`core/src/log/mod.rs`).

## Asking the player

Nothing is sent until the player says yes: not a log, not a run, not even a request for a token. The game asks once, over the title screen (`ui/src/screens/consent.rs`), and keeps the answer in `saves/settings.txt` as `send_logs=on|off` with `telemetry_consent=1`.

- Settings from v0.3.0, where it was on without asking, have no `telemetry_consent`: those players are asked. One who had turned it off isn't.
- When the game sends more than the question says, change the question and raise `CONSENT` in `core/src/log/telemetry.rs`: everyone who said yes is asked again.

Sending never gets in the player's way. It has its own thread (in a browser, the page's timers), the game never waits for it, and nothing about it is shown when it fails. What went wrong is in `logs/telemetry.log` (a browser's console).

## Live Duels

The game opens a WebSocket to `/v1/live/send` as a Duel begins (`core/src/log/live.rs`) and sends its log's lines as they are written. The dashboard's Live page lists the Duels being played, and `/duel/<id>` follows one.

- **Kept in memory** (`telemetry/src/live.rs`): at most 100 Duels, 4 MB each, 64 MB in all. A Duel over the limits can't be watched; its log still comes when it ends.
- **Dropped connections** are made again, and the whole log sent again. The server skips what it has.
- **Away:** the player quit, or nothing has come for 60 seconds. After 10 minutes, or as the server stops, the Duel is stored as unfinished (`outcome=open`). Unfinished Duels don't count towards win rates.
- **Over:** stored at once. The `POST` that follows replaces it with the same log.

Browsers can't set headers on a WebSocket, so the token is the first message on it, never in the address.

## Tokens

Every `/v1` route needs `Authorization: Bearer <token>`.

| token | what it is | can |
|---|---|---|
| bootstrap key (`BOOTSTRAP_TOKEN`) | built into the game from `telemetry/keys/telemetry.key` | only `POST /v1/token` |
| app token | a JWT (HS256, signed with `JWT_SECRET`, lasts `TOKEN_TTL_DAYS`, default 30) for one player id | only `POST /v1/duels`, `/v1/runs` and `/v1/live/send`, with that player's logs |
| read token (`READ_TOKEN`) | yours | everything |

How the game gets its app token:
1. On first run it makes a random UUID as its player id and keeps it in `saves/settings.txt` (`player_id=`, beside the game's settings).
2. It sends `POST /v1/token` with the bootstrap key as the bearer token and `{"player_id": "<uuid>"}` as the body. The reply is `{"token": "<jwt>", "token_type": "Bearer", "expires_at": <unix>}`.
3. It keeps the app token in `settings.txt` (`telemetry_token=`) and sends logs with it. When the server answers 401 (expired, or the secret changed), it gets a new token and tries once more.

App tokens are stateless; the server keeps no record of them. The server refuses a log whose header `player_id` isn't the token's player (403).

Anyone with a game binary can pull the bootstrap key out of it, so it is effectively public. All it can do is make app tokens (`TOKENS_PER_MINUTE`, 60), and those can only add logs (`INGEST_PER_MINUTE`, 120; 8 MB a request). Never give out `READ_TOKEN` or `JWT_SECRET`.

To rotate a secret, change it in the server's environment and restart it:
- **New `JWT_SECRET`:** every app token stops working, and each game quietly gets a new one.
- **New `BOOTSTRAP_TOKEN`:** builds with the old key can't get new tokens. Put the new key in `telemetry/keys/telemetry.key` and rebuild.
- **New `READ_TOKEN`:** enter it in the viewer again.

Make each with `openssl rand -hex 32`.

## API

| route | token | |
|---|---|---|
| `POST /v1/token` | bootstrap | Body: `{"player_id": "<uuid>"}`. Returns an app token for that player. |
| `POST /v1/duels` | app (or read) | Body: the `.jsonl` log, optionally gzipped (`Content-Encoding: gzip`). Stored by `duel_id`; sending it again replaces it. Returns 201 if new, 200 if replaced. |
| `POST /v1/runs` | app (or read) | Body: a run's record (`duel_core::log::RunRecord`) as JSON, optionally gzipped. Stored by `run_id`; sending it again replaces it. |
| `GET /v1/live/send` | app, as the first message | WebSocket: a Duel's log lines, one a message, answered `ok` once the token is taken. An empty message every 20 seconds keeps it. Closes with 4401 (token), 4403 (not this log), 4409 (sent from elsewhere) or 4429 (too many). |
| `GET /v1/live` | read, in the first message | WebSocket: `{"token": "..."}` for the list of live Duels as it changes; with `"duel": "<id>"`, that Duel's lines as they come. |
| `GET /v1/analytics?mode=spirit&character=&version=&challenge=&since=&who=human\|ai` | read | All the dashboard's numbers (`telemetry/src/analytics.rs`). |
| `GET /v1/catalog` | read | The names, texts, groups and colours of sigils, buffs, duelists and Duel Spirits. |
| `GET /v1/duels?player=&opponent=&mode=&outcome=win\|loss\|draw\|open&since=2026-12-01&limit=200` | read | The duels, newest first. |
| `GET /v1/duels/{id}` | read | One log as JSONL. |
| `GET /v1/players/{player_id}` | read | That player's totals and recent duels. |
| `GET /v1/stats?<same filters>` | read | Totals across the matching logs (up to 500): results, AI rule use, fallbacks, opponents. |
| `GET /v1/slowdowns?opponent=&mode=&since=&duels=500&limit=50&think_ms=&apply_ms=&log_ms=&stall_ms=&wall_ms=` | read | Where the game held things up, across the matching duels: hotspots (alike slow steps grouped, worst first) and the slowest steps. It names no player or duel, has no decks or hands, and gives times to the hour. Thresholds default to 1000 / 250 / 250 / 1000 / 5000 ms. See `duel_core::log::Slowdowns`. |
| `GET /logs`, `GET /duel/{id}` | none | The viewer page. It holds no data. |
| `GET /` and any other address | none | The dashboard. It holds no data. |
| `GET /healthz` | none | Returns `ok`. |

```sh
curl -H "Authorization: Bearer $READ_TOKEN" "$DUEL_TELEMETRY_URL/v1/duels?outcome=loss&limit=20"
curl -H "Authorization: Bearer $READ_TOKEN" "$DUEL_TELEMETRY_URL/v1/duels/<id>" > duel.jsonl
```

## Dashboard

`telemetry/web`: SolidJS 2, Solid Router, Solid Meta, Tailwind CSS and Chart.js. Its built files go into the server's binary, so build it first; without it the server says so at `/`.

```sh
cd telemetry/web && npm ci && npm run build
```

`npm run dev` serves it with a server run locally on port 8088 (`TELEMETRY` for another). To have something to look at, `cargo run --release -p duel_telemetry --example demo -- target/demo.db 300` fills a new database with made-up runs. Never send those to a real server.

How it counts:
- **Facts:** each log is read once as it comes in (`telemetry/src/facts.rs`) and what it says is kept beside it. Raise `facts::VERSION` after changing that, and every log is read again as the server starts.
- **Against average:** points of win rate above or below the average Duel of the same rounds, so nothing is blamed for being met late. The line is its 95% range. Under 30 Duels is greyed and sorted last.
- **Unfair losses:** lost within the player's first 3 turns, from 4000 LP or more to 0 in one turn, or outclassed with 2 plays or fewer. Beginning at 4000 LP or less is shown but doesn't count.
- **What wins runs:** what was in force as Duel 4 began, among runs that got there. A long run owns more of everything, so its last build proves nothing.

Boxes keep their size and place whatever is in them: pages must not shift as they load, or as a tab, filter or row is chosen. Keep it so. Card and sigil pictures aren't ours to share, so they aren't used.

## Run locally

```sh
BOOTSTRAP_TOKEN=local-bootstrap-key-0123456789 READ_TOKEN=local-read-token-0123456789 \
  JWT_SECRET=local-jwt-secret-0123456789abcdef012345 \
  BIND=127.0.0.1:8088 DB_PATH=target/duels.db cargo run -p duel_telemetry

# Self-play into it:
DUEL_TELEMETRY_URL=http://127.0.0.1:8088 DUEL_TELEMETRY_KEY=local-bootstrap-key-0123456789 \
  cargo run -p duel_core --release --features upload --example selfplay -- --games 20 --upload
```

Then open http://127.0.0.1:8088/ and enter the read token.

## Deploy

`telemetry/Dockerfile` builds the server image from the repository root:

```sh
docker build -f telemetry/Dockerfile -t duel-telemetry .
docker run -d --name duel-telemetry -p 8080:8080 -v duel-telemetry-data:/data \
  -e BOOTSTRAP_TOKEN=... -e READ_TOKEN=... -e JWT_SECRET=... duel-telemetry
```

Its settings are environment variables (see `telemetry/src/main.rs`):

| Variable | |
|---|---|
| `BOOTSTRAP_TOKEN`, `READ_TOKEN`, `JWT_SECRET` | Required, all different: at least 24, 24 and 32 characters. Each can be read from a file instead: `<NAME>_FILE`. |
| `BIND` | Default `0.0.0.0:8080`. |
| `DB_PATH` | The SQLite database. Default `/data/duels.db` (the image's volume). |
| `TOKEN_TTL_DAYS`, `INGEST_PER_MINUTE`, `TOKENS_PER_MINUTE` | Defaults 30, 120, 60. |

Serve it over HTTPS behind a reverse proxy that passes WebSockets on, and build the game with that
address in `DUEL_TELEMETRY_URL` and `BOOTSTRAP_TOKEN` as its key.

Check it:

```sh
curl "$DUEL_TELEMETRY_URL/healthz"                                                # ok
curl -s -o /dev/null -w '%{http_code}\n' -X POST "$DUEL_TELEMETRY_URL/v1/duels"   # 401
```
