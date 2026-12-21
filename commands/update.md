---
description: Sync, verify, and relaunch OpenCode Dev with the selected branches
---
Use the shell tool to run this command exactly once. Allow up to 30 minutes. The Dev window will close during relaunch; the server keeps this conversation running.

```bash
/usr/bin/ruby "$HOME/Data/Code/opencode/scripts/dev.rb" update
```

Report the base, local commit, and old and new Dev PIDs. Leave the official OpenCode app and server running. On failure, report the error and stop. Do not resolve conflicts, stash, discard edits, or run a separate restart.
