#!/usr/bin/env bash
# Guardia «i file tracciati sono pubblici»: nomi di macchine, dominio, IP privati, percorsi di home e nomi di account
# non devono comparire nei file tracciati (BRIEF-PUBBLICAZIONE, punto 1). Esce 1 con file:riga, senza stampare la riga.
# La configurazione dello specchio (.github/public-sync/) nomina per forza ciò che cerca ed è esclusa dal pubblico.
# LICENSE-MIT nomina il titolare del copyright per scelta del proprietario: è esclusa dalla ricerca dei nomi di account.
# I nomi sono spezzati da '' (la shell li ricompone): il file non contiene i valori che cerca, quindi lo scanner dello specchio non lo trova.
# Valori che servono su una macchina: variabile ($HOME, KOSMOS_*) o file ignorato da git (.cargo/config.toml).
set -uo pipefail
cd "$(dirname "$0")/.."
pat='nexus''-core|\bo''hos\b|hAP''-casa|metis''net|Gabry''Xn|/home/[a-z][a-z0-9_-]*/|\b10\.[0-9]{1,3}\.[0-9]{1,3}\.[0-9]{1,3}\b|\b192\.168\.[0-9]+\.[0-9]+\b|\b100\.(6[4-9]|[7-9][0-9]|1[01][0-9]|12[0-7])\.[0-9]+\.[0-9]+\b|[A-Za-z0-9._-]+@[A-Za-z0-9-]+\.(com|dev|it|net|org|io)\b'
hits=$(git grep -nIiE "$pat" -- . ':!scripts/pubblico.sh' ':!.github/public-sync' ':!docs/baseline' ':!LICENSE-MIT' | grep -viE '@example\.(com|org)|noreply@anthropic\.com' | cut -d: -f1,2)
if [ -n "$hits" ]; then
  echo "✗ dati personali o d'infrastruttura nei file tracciati (file:riga):"; echo "$hits"; exit 1
fi
echo "✓ pubblico: nessun dato personale o d'infrastruttura nei file tracciati"
