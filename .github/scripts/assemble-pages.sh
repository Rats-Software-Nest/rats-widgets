#!/usr/bin/env bash
set -euo pipefail

destination="$(realpath -m "${1:?Informe o diretório de saída.}")"
scratch="$(mktemp -d)"
trap 'rm -rf "$scratch"' EXIT
mkdir -p "$destination"
published_tags="${RATS_WIDGETS_RELEASE_TAGS?Informe as tags das releases publicadas.}"

build_version() {
    local revision="$1" version="$2" checkout
    checkout="$scratch/$version/rats-widgets"
    mkdir -p "$checkout"
    git archive "$revision" | tar -x -C "$checkout"
    (
        cd "$checkout"
        # Revisões antigas ainda dependiam de checkouts irmãos.
        if [[ -f .github/scripts/checkout-dependencies.sh ]]; then
            bash .github/scripts/checkout-dependencies.sh
        fi
        python3 -m venv "$scratch/$version/venv"
        source "$scratch/$version/venv/bin/activate"
        python -m pip install -r docs/requirements.txt
        bash .github/scripts/build-docs.sh "$destination/$version" "$version"
    )
}

build_version origin/develop develop
versions=()
while IFS= read -r tag; do
    if [[ "$tag" =~ ^v[0-9]+\.[0-9]+\.[0-9]+$ ]] &&
        grep -Fxq "$tag" <<< "$published_tags" &&
        git merge-base --is-ancestor "$tag" origin/main &&
        git cat-file -e "$tag:.github/scripts/build-docs.sh" 2>/dev/null; then
        build_version "$tag" "$tag"
        versions+=("$tag")
    fi
done < <(git tag --sort=-version:refname)

{
    printf '%s\n' '<!doctype html><html lang="pt-BR"><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><title>rats-widgets</title>'
    printf '%s\n' '<style>body{max-width:50rem;margin:3rem auto;padding:0 1rem;background:#28211c;color:#ebdbb2;font-family:"Monaspice Xe Nerd Font Mono",monospace}h1{color:#d79921}a{color:#83a598}</style>'
    printf '%s\n' '<h1>rats-widgets</h1><ul><li><a href="develop/">Documentação de desenvolvimento</a></li>'
    for version in "${versions[@]}"; do
        printf '<li><a href="%s/">%s</a></li>\n' "$version" "$version"
    done
    printf '%s\n' '</ul></html>'
} > "$destination/index.html"
