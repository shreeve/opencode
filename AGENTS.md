# OpenCode Dev workspace

Develop each change in its own worktree. Combine selected changes in `local/`
and build OpenCode Dev from there. See [README.md](README.md) for commands.
Read the target checkout's `AGENTS.md` and any package instructions before editing.

## Checkout roles

- Use at least one hyphen in every custom feature branch name, such as
  `sidebar-actions` or `light-appearance`. Keep `upstream/` and `local/` unchanged.
- `upstream/` owns the shared Git database. Keep its `dev` branch pristine.
  `upstream` is `anomalyco/opencode`; `origin` is the owner's fork. Fetch
  `upstream` explicitly. Advance `dev` only by fast-forward.
- `worktrees/<branch>/` holds one independently reviewable contribution per
  branch. Start new branches from the selected official base. Make fixes and
  commits here, including changes to `build-info`. Open PRs from these branches.
- `local/` is the daily driver on branch `local`. Keep durable development in
  contribution branches. Preserve any uncommitted or unique work found here.
- Keep workspace documentation, configuration, and automation outside the
  checkouts. Leave upstream's own instructions and README files intact.

## Integrating a new upstream revision

1. Inspect `git -C upstream worktree list` and the status of each affected
   checkout. Read [integration.yaml](integration.yaml) for the base and ordered
   branch list. An empty list means a base-only build.
2. Fetch upstream and resolve the selected base (`upstream/dev`, a release tag,
   or a commit) and each selected branch tip to exact commit IDs. Stop on missing
   refs or unsaved work that would be overwritten or omitted.
3. Start a temporary worktree at that base. Merge the selected commits in
   manifest order. This applies the contributions to newer upstream code
   without rebasing every branch. Rebase a contribution separately in its own
   worktree only when requested. Never fast-forward all branches blindly.
4. On conflict, stop and report the branch and affected files. Keep the current
   `local` checkout and running app intact. Resolve contribution-specific fixes
   on their owning branches and repeat the integration.
5. Build and verify the candidate before promoting it. Run Cargo and Rune
   scripts from `packages/desktop/` in the candidate. A clean Git merge alone
   does not establish that the app builds or works.
6. An explicit `/sync` or `/update` authorizes local integration. Preserve
   the previous working commit, recheck `local`
   for changes, and promote the verified candidate. Record the base, branch
   tips, and resulting `local` commit. Never discard work or force a reset.
   When a contribution lands upstream, verify the selected base includes it
   before removing it from the manifest.

## Checking, syncing, and restarting

- The footer checks GitHub at launch and every 10 minutes. Its comparison uses
  the running binary's embedded base. Checking leaves all checkouts unchanged.
- Global commands in `~/.config/opencode/commands/` run this workspace's
  `scripts/` from any project on this Mac.
- `/restart` builds the current `local/` files, including
  uncommitted edits. It skips fetching and merging. Restart only OpenCode Dev;
  leave the official app, shared backend, and active conversations running.
  Report the old and new Dev PIDs or the failure.
- `/sync` runs the integration above and leaves Dev running.
  `/update` does the same and relaunches Dev with the verified binary. Run the
  requested command once. On failure, report the error and stop.
- All three commands share `.integration/lock`. Find the resolved inputs in
  `.integration/<local-commit>.json` and prior tips in `refs/opencode/backups/`.
  Leave those recovery refs intact. No command pushes or rebases contributions.
