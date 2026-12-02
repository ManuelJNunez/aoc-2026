#!/usr/bin/env bash
# Usage: ./new-day.sh 3   -> creates src/bin/day03.rs and an empty input/day03.txt
set -euo pipefail
cd "$(dirname "$0")"

day=${1:?usage: ./new-day.sh <day>}
nn=$(printf '%02d' "$((10#$day))")
src="src/bin/day$nn.rs"

if [[ -e $src ]]; then
    echo "$src already exists" >&2
    exit 1
fi

sed "s/__DAY__/$((10#$day))/" template/day.rs > "$src"
touch "input/day$nn.txt"
echo "Created $src and input/day$nn.txt"
