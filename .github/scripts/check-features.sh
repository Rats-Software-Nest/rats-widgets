#!/usr/bin/env bash
set -euo pipefail

check=(cargo check --locked --jobs 5 -p rats-widgets --all-targets)
"${check[@]}"
"${check[@]}" --no-default-features
for features in tui gui layout accessibility decode raster-layer gui,layout,accessibility; do
    "${check[@]}" --no-default-features --features "$features"
done

for selected in tui gui,layout,accessibility; do
    graph="$(cargo tree --locked -p rats-widgets --no-default-features --features "$selected" --edges normal --prefix none)"
    if grep -Eq '^(wgpu|rats-wgpu) v' <<< "$graph"; then
        echo "wgpu apareceu no grafo de $selected" >&2
        exit 1
    fi
    if [[ "$selected" != tui ]] && grep -Eq '^ratatui(-[^ ]+)? v' <<< "$graph"; then
        echo "Ratatui apareceu no grafo de $selected" >&2
        exit 1
    fi
done
