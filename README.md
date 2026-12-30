# OpenCode Dev workspace

**Edit in `worktrees/`, commit each contribution, and run `/update` from any project on this Mac.**

| Command | Behavior |
| --- | --- |
| `/sync` | Fetch upstream, combine selected commits in a temporary checkout, build and render a preview, then promote the verified result to `local/`. The running app stays open. |
| `/restart` | Build the current files in `local/`, including uncommitted edits, and relaunch only OpenCode Dev. Skip fetching and merging. |
| `/update` | Run the same integration as `/sync`, then install and relaunch Dev using the verified binary. One build. |

This directory holds one Git repository with several checkouts. The checkouts
share commits and branches. Each has its own files and staging area. This guide,
the [agent instructions](AGENTS.md), and [integration.yaml](integration.yaml)
live outside the checkouts so they survive a rebuild of `local/` and stay out
of upstream pull requests.

```text
~/Data/Code/opencode/
├── AGENTS.md                    Workflow and safeguards for agents
├── README.md
├── .integration/                Command lock and per-commit integration records
├── integration.yaml             Base and selected branches, in merge order
├── scripts/                     Dev integration, build, and relaunch scripts
├── upstream/                    Main checkout: dev, including the shared .git/
├── local/                       Integration checkout: local, used by OpenCode Dev
└── worktrees/                   One checkout per contribution
    ├── build-info/              Desktop build details and update checks
    ├── light-appearance/        Typography, colors, and zoom
    ├── sidebar-actions/         Sidebar actions, sorting, and draft management
    └── split-sessions/          Resizable chat panes
```

## Everyday workflow

Run the Git examples from `~/Data/Code/opencode/`. Use `git -C upstream worktree list`
to see every checkout and its current commit.

1. **Choose a base in `integration.yaml`.** Use `upstream/dev` for development,
   `upstream/production` for production, or pin a release tag or commit ID.
   `upstream` is `anomalyco/opencode`; `origin` is the `shreeve/opencode` fork.
   Sync fetches the official remote and leaves the checkout on `dev` alone.

2. **Develop each contribution separately.** Use `worktrees/sidebar-actions/`
   for sidebar actions, sorting, and draft management. For a new contribution, create a branch
   from the chosen base. For example:

   ```sh
   git -C upstream worktree add --no-track -b sidebar-tabs ../worktrees/sidebar-tabs upstream/dev
   ```

   Commit changes in that worktree. Open each PR from its own branch against
   `anomalyco/opencode:dev`. Keep durable edits off the integration branch.

3. **Select contributions.** List branch names in dependency order under
   `branches`. Use `branches: []` for a base-only build. `/sync` and `/update`
   include committed changes only. They stop if `local/` or a selected
   contribution has uncommitted changes. A branch already included in the
   base adds nothing. A contribution requiring newer upstream changes than
   a pinned base stops integration.

4. **Run `/update`** to integrate and launch, or `/sync` to inspect `local/`
   first. `/restart` runs the current integration. The commands share Cargo's
   `dev-fast` cache and leave the official app and shared server running.
   Candidate builds embed built-in plugins so they remain available after
   the temporary checkout is removed.
   The global commands in `~/.config/opencode/commands/` call this workspace's
   scripts. A project can override a command with the same name. Terminal equivalents:

   ```sh
   scripts="$HOME/Data/Code/opencode/scripts"
   /usr/bin/ruby "$scripts/dev.rb" sync     # /sync
   /bin/bash "$scripts/restart-dev.sh"      # /restart
   /usr/bin/ruby "$scripts/dev.rb" update   # /update
   ```

   Each build runs `scripts/build-info.rb` to embed `OPENCODE_RUNE_DEV_INFO`
   at compile time. Builds without this variable omit the footer.

## Moving to another Mac

1. Keep the same home path if possible. Copy `~/Data/Code/opencode/` with
   hidden files and symlinks, including `upstream/.git/` and `.integration/`.
   You can skip `packages/desktop/target/` and `node_modules/`.
2. Copy `~/.config/opencode/` for settings and commands. For conversation
   history, quit both apps and stop the OpenCode service before copying
   `~/.local/share/opencode/`. Restore it before opening OpenCode on the new
   Mac. Recreate project folders at their original paths.
3. To keep unsent drafts, tabs, and desktop preferences, also copy
   `rune-opencode.debug/` and `rune-opencode.stable/` under
   `~/Library/Application Support/`. Otherwise the apps start with defaults.
   Skipping `co.anomaly.opencode/` gives you a fresh embedded browser profile.
4. Install official OpenCode, Xcode Command Line Tools, Git, Rust via rustup,
   Bun, and Ripsaw (`~/.local/bin/ripsaw`, with `~/.config/ripsaw/`).
   Check `git -C "$HOME/Data/Code/opencode/upstream" worktree list` and
   confirm the paths point to this Mac. If the home path changed, repair
   the worktree links before building.
5. Run `/restart` to rebuild the transferred `local` revision. Confirm the
   build footer and conversation history before running `/update` or erasing
   the old Mac.

### Restoring the source from GitHub

The public `shreeve/opencode` fork stores the workspace on `dev-workspace`.
Its `scripts/`, `integration.yaml`, and `.integration/` belong at the workspace
root. Copy the three files in `commands/` to `~/.config/opencode/commands/`.
Personal configuration, conversation history, and browser data stay off GitHub.

For a fresh clone, use these branch names when recreating the checkouts:

| Fork branch | Local branch | Checkout |
| --- | --- | --- |
| `upstream` | `dev` | `upstream/` |
| `local` | `local` | `local/` |
| `build-info` | `build-info` | `worktrees/build-info/` |
| `light-appearance` | `light-appearance` | `worktrees/light-appearance/` |
| `sidebar-actions` | `sidebar-actions` | `worktrees/sidebar-actions/` |
| `split-sessions` | `split-sessions` | `worktrees/split-sessions/` |

`origin/upstream` is the saved baseline on the fork. Keep `origin` pointed
at the fork. Add `https://github.com/anomalyco/opencode.git`
as `upstream` and fetch its `dev` and `production` branches before building.
The fork's `split-sessions` branch is the head of both
[fork PR #1](https://github.com/shreeve/opencode/pull/1) and
[upstream PR #74751](https://github.com/anomalyco/opencode/pull/74751).
Dev uses that same local branch. Keep personal composer colors in `light-appearance`.

## Reading the build footer

- The first line shows the source version, upstream base, and local commit
  count. `+2 local` means two commits beyond the base, not counting merge
  commits. `*` marks uncommitted edits. Click to see the build time, copy the
  local commit ID, and see which manifest branches contributed changes.
- The second line compares the base with `dev`. Click it to open the GitHub
  comparison between those two exact commits. When they match, it opens the
  commit itself.
- The initial comparison uses Git's cached refs. Dev checks GitHub at launch
  and every 10 minutes for `dev`, the production branch, and the latest published
  release. All windows share one timer. **Check for updates** runs an extra
  check on demand. Reopen the popover to see the check time or retry a failed
  request. The last known count stays visible if GitHub is unavailable.
  Checking leaves the Git checkouts and running binary unchanged.

Synced builds use the recorded base and branch names, even when the manifest
changes later. For manual integrations, the base defaults to `git merge-base
HEAD upstream/dev` unless an applicable pin is present. The source version
comes from the root `package.json`; it can differ from the shared server version.

## Safety and recovery

One command runs at a time. On merge conflicts, build errors, or a failed
preview, the temporary checkout is discarded and `local/` stays in place.
Fix problems in the owning worktree, commit, and retry. A failed installation
after promotion leaves the verified source in `local/` for `/restart`.

The resolved base, ordered branch tips, and verified commit are stored in
`.integration/<commit>.json`. Each replaced `local` tip is kept under
`refs/opencode/backups/<old-commit>`. Inspect them with
`git -C upstream for-each-ref refs/opencode/backups/`. To inspect a previous
version without changing `local`, create a detached worktree from the printed
backup ref. No command pushes, rebases, or deletes contribution branches.

To verify the split-pane revision before updating, fetch `origin` and run
`git -C upstream rev-list --left-right --count origin/split-sessions...split-sessions`.
Two zeroes mean the local contribution matches both PRs. The local
`split-sessions-dev` branch preserves the older combined implementation for recovery.

Once upstream accepts a PR, check that the chosen base includes its changes,
then remove that branch from the manifest for the next integration. Keep any
unmerged work until it has been reviewed or backed up.
