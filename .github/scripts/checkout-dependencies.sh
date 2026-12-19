#!/usr/bin/env bash
set -euo pipefail

project="$(cd "$(dirname "$0")/../.." && pwd)"
while read -r dependency revision checkout_ref; do
    destination="$project/../$dependency"
    if [[ -e "$destination" ]]; then
        echo "Use um checkout isolado: $destination já existe." >&2
        exit 1
    fi
    git init --quiet "$destination"
    git -C "$destination" fetch --quiet --depth=1 \
        "https://github.com/Rats-Software-Nest/$dependency.git" "${checkout_ref:-$revision}"
    resolved_revision="$(git -C "$destination" rev-parse 'FETCH_HEAD^{commit}')"
    if [[ "$resolved_revision" != "$revision" ]]; then
        printf 'A referência %s de %s aponta para %s. A revisão fixada é %s.\n' \
            "${checkout_ref:-$revision}" "$dependency" "$resolved_revision" "$revision" >&2
        exit 1
    fi
    git -C "$destination" checkout --quiet --detach "$resolved_revision"
done < "$project/.github/dependencies.lock"
