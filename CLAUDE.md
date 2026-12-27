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
