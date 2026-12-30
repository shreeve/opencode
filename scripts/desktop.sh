#!/bin/bash
set -euo pipefail
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$HOME/.bun/bin:/opt/homebrew/bin:/usr/local/bin:$PATH"
# Use the version pinned in rust-toolchain.toml; mise exports an override.
unset RUSTUP_TOOLCHAIN
export CARGO_TARGET_DIR="$HOME/Data/Code/opencode/local/packages/desktop/target"
export OPENCODE_RUNE_APP_NAME="OpenCode Dev"
export OPENCODE_RUNE_BUNDLE_ID=ai.opencode.desktop.local

if [[ "$1" == build ]]; then
    # A candidate's source tree is removed before the installed app launches.
    if [[ "$PWD" != "$HOME/Data/Code/opencode/local/packages/desktop" ]]; then
        export OPENCODE_RUNE_EMBED_PLUGINS=1
    fi
    OPENCODE_RUNE_DEV_INFO=$(/usr/bin/ruby "$(dirname "$0")/build-info.rb" "$2")
    export OPENCODE_RUNE_DEV_INFO
    log=$(mktemp "${TMPDIR:-/tmp}/opencode-dev-build.XXXXXX")
    if ! ripsaw run -l opencode:restart -t 20m -- cargo build --locked --profile dev-fast -p opencode-desktop --quiet >"$log" 2>&1; then
        echo "Build failed. OpenCode Dev was left running. Build log: $log"
        tail -60 "$log"
        exit 1
    fi
    rm -f "$log"
    exit 0
fi
[[ "$1" == install && "$PWD" == "$HOME/Data/Code/opencode/local/packages/desktop" ]] || exit 2

# Match the installed Dev executable only. The official app may also be running.
dev_pid() {
    ps -axo pid=,comm= | awk -v exe="$HOME/Applications/$OPENCODE_RUNE_APP_NAME.app/Contents/MacOS/opencode-desktop" '
        substr($0, index($0, "/")) == exe { print $1 }
    '
}

before=$(dev_pid)
if ! apps/desktop/scripts/bundle.sh "$CARGO_TARGET_DIR/dev-fast/opencode-desktop"; then
    echo "OpenCode Dev built, but installation or relaunch failed."
    exit 1
fi
after=$(dev_pid)
if [[ -z "$after" || "$after" == "$before" ]]; then
    echo "Could not verify a new OpenCode Dev process (before: ${before:-none}, after: ${after:-none})."
    exit 1
fi
echo "OpenCode Dev rebuilt and ready (PID ${before:-none} -> $after)."
