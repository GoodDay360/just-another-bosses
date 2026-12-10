#!/usr/bin/env bash
# Reset the "Just Another Bosses Dev" instance's mod config: move the generated
# config/just_another_bosses/ (and any per-world serverconfig one) aside, so the next
# start writes the mod's current defaults.
#
# The mod only writes defaults into a missing file: an old config keeps its old values
# (health scales, phase shares, per-player scaling...) even after a rebuild. Run this,
# then ./build.sh (install the new .hmod) and ./play.sh (regenerate the files).
#
# The old folder is kept as just_another_bosses.bak-<timestamp>; delete it when you no
# longer want it. Stop the instance before resetting: a running game holds its config.
set -euo pipefail
cd "$(dirname "$0")"

INSTANCE_ID=just-another-bosses-dev

home=$(easy-horizon instance list --json | python3 -c '
import json, sys
for i in json.load(sys.stdin):
    if i["id"] == sys.argv[1]:
        print(i["home"])' "$INSTANCE_ID")
if [ -z "$home" ]; then
    echo "No \"$INSTANCE_ID\" instance: run ./build.sh first." >&2
    exit 1
fi

stamp=$(date +%Y%m%d-%H%M%S)
moved=0
while IFS= read -r -d '' dir; do
    mv "$dir" "$dir.bak-$stamp"
    echo "Moved $dir -> $dir.bak-$stamp"
    moved=$((moved + 1))
done < <(find "$home" -type d \
    \( -path '*/config/just_another_bosses' -o -path '*/serverconfig/just_another_bosses' \) \
    -print0)

if [ "$moved" -eq 0 ]; then
    echo "Nothing to reset in $home: no config/just_another_bosses."
else
    echo "Reset $moved config folder(s). Now run ./build.sh, then ./play.sh."
fi
