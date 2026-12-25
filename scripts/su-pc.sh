#!/usr/bin/env bash
# Compila e prova sul PC con la GPU vera da un altro host: copia i file di questo albero (tracciati e nuovi, non gli
# ignorati) in ~/.cache/kosmos-pc/src ed esegue lì il comando, con target propria.
# Senza le immagini di docs/. Uso: scripts/su-pc.sh [-r file]... 'COMANDO'     -r  file (relativo alla radice) da riportare indietro, anche se il comando fallisce
# Macchina: KOSMOS_PC_HOST (utente@host) e, se la toolchain viene da un flake, KOSMOS_PC_NIX (percorso là, $HOME letterale),
# dall'ambiente o da ~/.config/kosmos/pc.env: mai qui, il file è pubblico. KOSMOS_PC_JOBS: lavori di cargo (4).
set -euo pipefail
cd "$(dirname "$0")/.."
conf="${XDG_CONFIG_HOME:-$HOME/.config}/kosmos/pc.env"
# Letto come testo, non con source: $HOME deve restare letterale (è quello dell'altra macchina).
valore() { [ -n "${!1:-}" ] && echo "${!1}" || sed -n "s/^$1=//p" "$conf" 2>/dev/null | tail -1; }
host=$(valore KOSMOS_PC_HOST) nix=$(valore KOSMOS_PC_NIX)
[ -n "$host" ] || { echo "manca KOSMOS_PC_HOST (ambiente o $conf)" >&2; exit 2; }
indietro=()
while [ $# -gt 1 ]; do
  case "$1" in
    -r) indietro+=("$2"); shift 2 ;;
    *) echo "opzione ignota: $1" >&2; exit 2 ;;
  esac
done
[ $# -eq 1 ] || { echo "uso: $0 [-r file]... 'COMANDO'" >&2; exit 2; }
lista=$(mktemp); trap 'rm -f "$lista"' EXIT
# Le immagini di docs/ sono il 98% dei byte e non servono a compilare.
git ls-files -co --exclude-standard -z -- . ':!docs/**/*.png' | while IFS= read -r -d '' f; do [ -e "$f" ] && printf '%s\0' "$f"; done >"$lista"
ssh -o ConnectTimeout=10 "$host" 'mkdir -p ~/.cache/kosmos-pc/src'
# -c senza -t: cargo decide cosa ricompilare dalla data, che cambia solo dove cambia il contenuto.
# I file tolti da qui restano là: con --files-from rsync non cancella. Per ripartire puliti: rm -rf ~/.cache/kosmos-pc/src.
rsync -rlpc --from0 --files-from="$lista" ./ "$host:.cache/kosmos-pc/src/"
guscio='bash -euo pipefail -s'
[ -z "$nix" ] || guscio="nix develop $nix -c $guscio"
esito=0
printf '%s\n' "export CARGO_TARGET_DIR=\$HOME/.cache/kosmos-pc/target CARGO_BUILD_JOBS=${KOSMOS_PC_JOBS:-4}; cd ~/.cache/kosmos-pc/src" "$1" |
  ssh "$host" "$guscio" || esito=$?
for f in "${indietro[@]}"; do rsync -a "$host:.cache/kosmos-pc/src/$f" "$f" || esito=1; done
exit "$esito"
