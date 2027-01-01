#!/usr/bin/env bash
# Le copie patchate dei crate GPUI (patches/README.md): ognuna è crate pubblicato + patches/<crate>.patch.
#   scripts/patch-gpui.sh --controlla   esce 1 se una copia non è esattamente crate pubblicato + patch
#   scripts/patch-gpui.sh --rigenera    riscrive le patch dalle copie, dopo averle modificate
# Il crate si prende dalla cache di cargo (o da crates.io) e vale solo con lo sha256 scritto qui.
set -euo pipefail
cd "$(dirname "$0")/.."
version=0.3.0
crates=(
  gpui_platform_linux:661f1ddbc3dd778f083f4bdffc931dfc13ad02c6d4c1b6b434c4b85dbcf12f51
  gpui_renderer_wgpu:4e18c61ed6fc8c58788a14d847138a601f80e35298c7a51c03e5063624ab1a60
)
modo=${1:-}
[[ $modo == --controlla || $modo == --rigenera ]] || { sed -n '2,5s/^# \{0,1\}//p' "$0"; exit 64; }

tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT
# Sottoshell con `set -e` proprio: un crate che diverge non deve nascondere l'altro.
uno() (
  set -e
  crate=$1 sha=$2 tmp=$tmp/$1
  copia=patches/$crate patch=$PWD/patches/$crate.patch
  mkdir "$tmp"
  file=$(find "${CARGO_HOME:-$HOME/.cargo}/registry/cache" -name "$crate-$version.crate" -print -quit 2>/dev/null || true)
  if [[ -z $file ]]; then
    file=$tmp/$crate.crate
    curl -fsSL -o "$file" "https://static.crates.io/crates/$crate/$crate-$version.crate"
  fi
  echo "$sha  $file" | sha256sum --check --quiet || { echo "✗ $file non è il $crate $version pubblicato"; return 1; }
  mkdir "$tmp/a" "$tmp/b"
  tar xzf "$file" -C "$tmp/a" --strip-components=1

  # Solo i file tracciati: un Cargo.lock o una target locali non contano.
  git ls-files -z --cached --others --exclude-standard -- "$copia" | tar c --null -T - | tar x -C "$tmp/b" --strip-components=2

  if [[ $modo == --rigenera ]]; then
    (cd "$tmp" && git -c core.quotepath=off diff --no-index --no-color --no-renames --no-prefix a b >"$patch") || [[ $? == 1 ]]
    echo "✓ $(git diff --no-index --shortstat "$tmp/a" "$tmp/b" || true)"
    return 0
  fi
  (cd "$tmp/a" && GIT_CEILING_DIRECTORIES=$tmp git apply --whitespace=nowarn "$patch")
  if diff -r "$tmp/a" "$tmp/b"; then
    echo "✓ $copia = $crate $version pubblicato + patch"
  else
    echo "✗ $copia diverge: modifica voluta → scripts/patch-gpui.sh --rigenera"; return 1
  fi
)
esito=0
for voce in "${crates[@]}"; do
  set +e; uno "${voce%:*}" "${voce#*:}"; [[ $? == 0 ]] || esito=1; set -e
done
exit $esito
