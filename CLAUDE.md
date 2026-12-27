# Working Practice

- Make every change, small fixes included, in a new worktree on its own
  branch from an up-to-date `main`. Never commit to `main` directly.
- Commit in the worktree as work is finished, then stop and leave it open, so
  the user can try it and ask for more. Follow-up changes go in the same
  worktree. Do NOT push, open a PR, merge or remove the worktree yet.
- Only when the user says to create a PR and merge:
  1. Commit what is left, merge the latest `origin/main` into the worktree's
     branch and fix any conflicts there.
  2. Push the branch and open a PR into `main` with `gh pr create`.
  3. Wait for the PR's checks (`gh pr checks --watch`). If one fails, fix it in
     the worktree and push again. Never merge with a check failing or unfinished.
  4. Merge with `gh pr merge --merge`.
  5. Bring local `main` up to date (`git pull --ff-only`), then remove the
     worktree and its branch, here and on GitHub.
- If the user asks only for a PR, stop after step 3 and keep the worktree.
- When `.keeptree` is in the worktree, commit there, but do NOT open a PR, merge
  it or remove it.
