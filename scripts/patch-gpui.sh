#!/usr/bin/env bash
# La copia patchata di gpui_platform_linux (patches/README.md): crate pubblicato + patches/gpui_platform_linux.patch.
#   scripts/patch-gpui.sh --controlla   esce 1 se la copia non è esattamente crate pubblicato + patch
#   scripts/patch-gpui.sh --rigenera    riscrive la patch dalla copia, dopo averla modificata
# Il crate si prende dalla cache di cargo (o da crates.io) e vale solo con lo sha256 scritto qui.
set -euo pipefail
cd "$(dirname "$0")/.."
crate=gpui_platform_linux version=0.3.0
sha=661f1ddbc3dd778f083f4bdffc931dfc13ad02c6d4c1b6b434c4b85dbcf12f51
copia=patches/$crate patch=$PWD/patches/$crate.patch
modo=${1:-}
[[ $modo == --controlla || $modo == --rigenera ]] || { sed -n '2,5s/^# \{0,1\}//p' "$0"; exit 64; }

tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT
file=$(find "${CARGO_HOME:-$HOME/.cargo}/registry/cache" -name "$crate-$version.crate" -print -quit 2>/dev/null || true)
if [[ -z $file ]]; then
  file=$tmp/$crate.crate
  curl -fsSL -o "$file" "https://static.crates.io/crates/$crate/$crate-$version.crate"
fi
echo "$sha  $file" | sha256sum --check --quiet || { echo "✗ $file non è il $crate $version pubblicato"; exit 1; }
mkdir "$tmp/a" "$tmp/b"
tar xzf "$file" -C "$tmp/a" --strip-components=1

# Solo i file tracciati: un Cargo.lock o una target locali non contano.
git ls-files -z --cached --others --exclude-standard -- "$copia" | tar c --null -T - | tar x -C "$tmp/b" --strip-components=2

if [[ $modo == --rigenera ]]; then
  (cd "$tmp" && git -c core.quotepath=off diff --no-index --no-color --no-renames --no-prefix a b >"$patch") || [[ $? == 1 ]]
  echo "✓ $(git diff --no-index --shortstat "$tmp/a" "$tmp/b" || true)"
  exit 0
fi
(cd "$tmp/a" && GIT_CEILING_DIRECTORIES=$tmp git apply --whitespace=nowarn "$patch")
if diff -r "$tmp/a" "$tmp/b"; then
  echo "✓ $copia = $crate $version pubblicato + patch"
else
  echo "✗ $copia diverge: modifica voluta → scripts/patch-gpui.sh --rigenera"; exit 1
fi
