#!/usr/bin/env bash
set -euo pipefail

destination="${1:?Informe o diretório de saída.}"
export RATS_WIDGETS_DOC_VERSION="${2:-desenvolvimento}"
scratch="$(mktemp -d)"
trap 'rm -rf "$scratch"' EXIT

export CARGO_TARGET_DIR="$(cargo metadata --locked --no-deps --format-version 1 | python -c 'import json, sys; print(json.load(sys.stdin)["target_directory"])')"
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --all-features --no-deps --locked --jobs 5
python -m sphinx -b html -W --keep-going -d "$scratch/doctrees" docs "$destination"
mkdir -p "$destination/rustdoc"
cp -R "$CARGO_TARGET_DIR/doc/." "$destination/rustdoc"
test -s "$destination/rustdoc/rats_widgets/index.html"
grep -Fq 'href="rustdoc/rats_widgets/index.html"' "$destination/index.html"
