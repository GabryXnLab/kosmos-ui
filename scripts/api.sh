#!/usr/bin/env bash
# Firme pubbliche, doc `///` ed esempio d'uso di un simbolo o di una famiglia di Kosmos, dal sorgente.
# Uso: scripts/api.sh [Simbolo|famiglia]   (senza argomenti: elenco delle famiglie)
exec python3 -I "$(dirname "$0")/api.py" "$@"
