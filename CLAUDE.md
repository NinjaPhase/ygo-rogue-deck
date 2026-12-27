# Working Practice

- Make every change, small fixes included, in a new worktree on its own
  branch from an up-to-date `main`. Never commit to `main` directly.
- Commit in the worktree as work is finished, then stop and leave it open, so
  the user can try it and ask for more. Follow-up changes go in the same
  worktree. Do NOT push, open a PR or remove the worktree yet.
- Only when the user says to create a PR:
  1. Commit what is left, merge the latest `origin/main` into the worktree's
     branch and fix any conflicts there.
  2. Push the branch, open a PR into `main` with `gh pr create`, and give the
     user its link. Then stop: do NOT wait for its checks.
- NEVER merge a PR, or turn on auto-merge: a developer reviews and merges it
  by hand on GitHub. Keep the worktree until then, for fixes to the PR.
- When the user says it is merged, check that it is (`gh pr view`), bring local
  `main` up to date (`git pull --ff-only`), then remove the worktree and its
  branch, here and on GitHub.
- When `.keeptree` is in the worktree, commit there, but do NOT open a PR or
  remove it.

# Art

The art isn't in this repo (`tools/art.py` explains where it is). It is never
committed here, only `art.lock`.

- When a change adds or edits art, put it in the worktree's `assets/`, run
  `python tools/art.py upload -m "what changed"` and commit `art.lock` with it.
  Replace a picture with a new file; never edit it in place: worktrees share
  their files with the main checkout.
- If merging `origin/main` leaves a conflict in `art.lock`, run
  `python tools/art.py merge`. Never settle it by hand: that loses art.
- After a PR that changed `art.lock` is merged and local `main` is up to date,
  run `python tools/art.py tag`, then `download` in the main checkout.
