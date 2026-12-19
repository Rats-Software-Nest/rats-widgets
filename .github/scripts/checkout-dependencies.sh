#!/usr/bin/env bash
set -euo pipefail

project="$(cd "$(dirname "$0")/../.." && pwd)"
while read -r dependency revision; do
    destination="$project/../$dependency"
    if [[ -e "$destination" ]]; then
        echo "Use um checkout isolado: $destination já existe." >&2
        exit 1
    fi
    git init --quiet "$destination"
    git -C "$destination" fetch --quiet --depth=1 \
        "https://github.com/Rats-Software-Nest/$dependency.git" "$revision"
    git -C "$destination" checkout --quiet --detach FETCH_HEAD
    test "$(git -C "$destination" rev-parse HEAD)" = "$revision"
done < "$project/.github/dependencies.lock"
