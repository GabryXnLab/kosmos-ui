#!/usr/bin/env bash
# Ricognizione di un progetto GPUI altrui, fasi 0-1 a costo zero (docs/ricognizioni/METODO.md).
#   scripts/ricognizione.sh <url-git|cartella> [--rev R] [--percorso P] [--nome N] [--fino-a estrai|confronta]
set -euo pipefail
aqui="$(cd "$(dirname "$0")" && pwd)"
fino=confronta
args=()
while [ $# -gt 0 ]; do
  case "$1" in
    --fino-a) fino="$2"; shift 2 ;;
    *) args+=("$1"); shift ;;
  esac
done
[ ${#args[@]} -gt 0 ] || { sed -n '2,3p' "$0"; exit 2; }
python3 "$aqui/ricognizione/estrai.py" "${args[@]}"
if [ "$fino" = confronta ]; then
  if [ -f "$aqui/ricognizione/confronta.py" ]; then python3 "$aqui/ricognizione/confronta.py" "${args[@]}"; else echo "confronta.py non c'è ancora (voce RC-01)"; fi
fi
