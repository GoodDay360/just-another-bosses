#!/usr/bin/env bash
# Start the "Just Another Bosses Dev" instance in Easy Horizon. Extra arguments go to `play`,
# such as `--world Test --creative` or `--server 127.0.0.1:25565`.
set -euo pipefail
easy-horizon play --instance just-another-bosses-dev "$@"
