#!/bin/bash
set -euo pipefail
exec /usr/bin/ruby "$(dirname "$0")/dev.rb" restart
