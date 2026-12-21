---
description: Fetch upstream, integrate the selected branches, and verify local without restarting Dev
---
Use the shell tool to run this command exactly once. Allow up to 30 minutes:

```bash
/usr/bin/ruby "$HOME/Data/Code/opencode/scripts/dev.rb" sync
```

Report the base, included branches, resulting local commit, and backup if printed. Leave the running apps and server alone. On failure, report the error and stop. Do not resolve conflicts, stash, discard edits, or retry automatically.
