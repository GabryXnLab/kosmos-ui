#!/bin/sh
# uso: gen/tabella_cattura.sh  — tutte le catture di tabella.html (stati × temi × larghezze)
D=$(cd "$(dirname "$0")/.." && pwd)
shot(){ # stato tema W [H]
  t=$2; a="$1"; [ "$t" = chiaro ] && a="$a,chiaro"
  /snap/bin/chromium --headless=new --hide-scrollbars --window-size=$3,${4:-1400} --virtual-time-budget=3000 \
    --screenshot="$D/catture/tabella-$1-$t-$3.png" "file://$D/tabella.html#$a,fermo" 2>/dev/null
}
for s in pieno modifica errore non-disponibile in-corso vuoto formulario; do
  shot $s scuro 1440 & shot $s chiaro 1440 & wait
done
for s in pieno errore formulario non-disponibile; do shot $s scuro 760 & done; wait
shot pieno,ispettore scuro 760; mv "$D/catture/tabella-pieno,ispettore-scuro-760.png" "$D/catture/tabella-ispettore-scuro-760.png"
ls "$D/catture" | grep -c '^tabella-'
