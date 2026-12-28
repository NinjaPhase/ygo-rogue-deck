# Releasing

The git tag is the version. Push one, and `.github/workflows/release.yml` does
the rest:

```sh
git tag v0.4.0 origin/main
git push origin v0.4.0
```

It builds the game for Windows and Linux with the tag in it, compiles the card
scripts for that version, packs both with the art `art.lock` names, runs every
test, and publishes the release with the zip, the manifest and the patch.
**Players' games then update to it by themselves**, so a tag is not something
to try things with. Nothing is published if any step fails.

- The tag has to be `vX.Y.Z`, on a commit that is on `main`.
- `vX.Y.Z-beta.1` makes a pre-release. Players get those too, unless they
  turned them off in Settings.
- Write what is new in `docs/releases/vX.Y.Z.md` first; without it, GitHub
  lists the pull requests.
- To rehearse: GitHub → Actions → Release → Run workflow (or
  `gh workflow run release.yml`). It does all but publish, and keeps the files
  in the run for a day.
- If it fails for a passing reason, run the failed jobs again. If the code has
  to change, delete the tag, merge the fix and tag again: nobody has the
  version until it is published.

## Where the version shows

`core/src/version.rs` has it. A release is built with `DUEL_VERSION` set to its
tag, which the title screen shows at the top right, and the updater, duel logs
and compiled scripts go by. Any other build shows its short commit there, or
"Version Error" if there was no git to ask.

`Cargo.toml`'s version doesn't change for a release. It only stands in for the
tag in other builds, and has to match the compiled scripts in the repo:
raising it means compiling them again.

## Secrets

In the repo's Settings → Secrets and variables → Actions:

| | |
|---|---|
| `ART_DEPLOY_KEY` | The private half of a read-only deploy key of the art repo (`ygo-rogue-art`). |
| `DUEL_TELEMETRY_KEY` | What `telemetry/keys/telemetry.key` holds. |

There is no `DUEL_SAVE_KEY`, on purpose: every release so far signs saves with
the development key, and with another one players' saves wouldn't load.
