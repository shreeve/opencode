---
description: Rebuild and relaunch Dev from local, including uncommitted edits, without syncing
---
Use the shell tool to run the following command exactly once. Allow up to 21 minutes for the build. The Dev window will close during the restart; the server will keep this session running.

```bash
/bin/bash "$HOME/Data/Code/opencode/scripts/restart-dev.sh"
```

Report the script's result briefly, including the process IDs. If it failed, report the error and stop. Leave the official OpenCode app and server running.
