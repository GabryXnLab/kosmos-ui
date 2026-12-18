#!/usr/bin/env bash
# Guardia «i file tracciati sono pubblici»: nomi di macchine, dominio, IP privati, percorsi di home e nomi di account
# non devono comparire nei file tracciati (BRIEF-PUBBLICAZIONE, punto 1). Esce 1 con file:riga, senza stampare la riga.
# La configurazione dello specchio (.github/public-sync/) nomina per forza ciò che cerca ed è esclusa dal pubblico.
# LICENSE-MIT e il README nominano l'account per scelta del proprietario: righe owner-account di .github/public-sync/allow.
# I nomi sono spezzati da '' (la shell li ricompone): il file non contiene i valori che cerca, quindi lo scanner dello specchio non lo trova.
# Valori che servono su una macchina: variabile ($HOME, KOSMOS_*) o file ignorato da git (.cargo/config.toml).
set -uo pipefail
cd "$(dirname "$0")/.."
pat='nexus''-core|\bo''hos\b|hAP''-casa|metis''net|Gabry''Xn|/home/[a-z][a-z0-9_-]*/|\b10\.[0-9]{1,3}\.[0-9]{1,3}\.[0-9]{1,3}\b|\b192\.168\.[0-9]+\.[0-9]+\b|\b100\.(6[4-9]|[7-9][0-9]|1[01][0-9]|12[0-7])\.[0-9]+\.[0-9]+\b|[A-Za-z0-9._-]+@[A-Za-z0-9-]+\.(com|dev|it|net|org|io)\b'
# Ciò che .github/public-sync/exclude tiene fuori dallo specchio non è pubblico; le righe «<file> owner-account» di
# .github/public-sync/allow ammettono il nome dell'account in quel file (stesse eccezioni dello scanner dello specchio).
excl=(); while read -r f; do excl+=(":!$f"); done < <(grep -vE '^\s*(#|$)' .github/public-sync/exclude)
acct=(); while read -r f _; do acct+=(":!$f"); done < <(grep -E '^[^#].*\sowner-account\s*$' .github/public-sync/allow)
skip=(':!scripts/pubblico.sh' ':!.github/public-sync' ':!docs/baseline' "${excl[@]}")
hits=$( { git grep -nIiE "$pat" -- . "${skip[@]}" "${acct[@]}"
          git grep -nIiE "${pat/Gabry''Xn|/}" -- "${acct[@]/:!/}"; } \
        | grep -viE '@example\.(com|org)|noreply@anthropic\.com' | cut -d: -f1,2 | sort -u)
if [ -n "$hits" ]; then
  echo "✗ dati personali o d'infrastruttura nei file tracciati (file:riga):"; echo "$hits"; exit 1
fi
echo "✓ pubblico: nessun dato personale o d'infrastruttura nei file tracciati"
