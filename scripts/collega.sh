#!/usr/bin/env bash
# Fa risolvere a un'app il Kosmos locale invece del tag git, riscrivendo la riga `kosmos = { git = … }` in ogni
# Cargo.toml dell'app (anche in sottocartelle, es. riftgate/desktop-native) con `path`. Un [patch] non basta:
# Kosmos locale è una prerelease (2.0.0-alpha.1) e la dipendenza senza requisito di versione non l'accetta.
# Uso: scripts/collega.sh <repo-app> [--da <kosmos>] [--scollega]
# Le copie originali di Cargo.toml e Cargo.lock stanno in <gitdir>/kosmos-collega/ e --scollega le ripristina:
# nessun file ignorato da git viene toccato, ma finché è collegata l'app ha il diff di quei file (non committarli).
set -euo pipefail

da="$(cd "$(dirname "$0")/.." && pwd)"; app=""; scollega=0
while [ $# -gt 0 ]; do
  case "$1" in
    --scollega) scollega=1 ;;
    --da) shift; da="$(cd "${1:?--da vuole un percorso}" && pwd)" ;;
    -*) echo "opzione sconosciuta: $1" >&2; exit 2 ;;
    *) app="$1" ;;
  esac
  shift
done
[ -n "$app" ] || { echo "uso: $0 <repo-app> [--da <kosmos>] [--scollega]" >&2; exit 2; }
app="$(cd "$app" && pwd)"
gitdir="$(git -C "$app" rev-parse --absolute-git-dir)"
copie="$gitdir/kosmos-collega"
ccfg() { :; }

if [ "$scollega" = 1 ]; then
  if [ -d "$copie" ]; then
    for f in "$copie"/*; do
      [ -e "$f" ] || continue
      rel="$(basename "$f")"; rel="${rel//%//}"
      cp "$f" "$app/$rel"
    done
    rm -r "$copie"
  fi
  echo "scollegato: $app torna al Kosmos del suo Cargo.toml"
  exit 0
fi

[ -f "$da/crates/kosmos/Cargo.toml" ] || { echo "errore: $da non è un checkout di Kosmos" >&2; exit 1; }
mapfile -t tomli < <(git -C "$app" ls-files --cached --others --exclude-standard -- '*Cargo.toml' \
  | xargs -r -I{} grep -lE '^kosmos *= *\{[^}]*git *=' "$app/{}" 2>/dev/null | sed "s|^$app/||")
[ "${#tomli[@]}" -gt 0 ] || { echo "errore: nessuna dipendenza git di kosmos nei Cargo.toml di $app" >&2; exit 1; }

mkdir -p "$copie"
salva() { # salva l'originale una volta sola (un secondo `collega` non sovrascrive la copia)
  local rel="$1"; local dst="$copie/${rel//\//%}"
  [ -f "$dst" ] || { [ ! -f "$app/$rel" ] || cp "$app/$rel" "$dst"; }
}
salva Cargo.lock
for rel in "${tomli[@]}"; do
  salva "$rel"
  sed -i -E "s|^(kosmos *= *)\{[^}]*git *=[^}]*\}|\1{ path = \"$da/crates/kosmos\" }|" "$app/$rel"
done
echo "collegato: $app -> $da/crates/kosmos (riscritti: ${tomli[*]})"
