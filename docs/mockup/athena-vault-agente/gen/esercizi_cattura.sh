#!/bin/bash
# uso: gen/esercizi_cattura.sh <stato> <tema chiaro|scuro> <larghezza> [altezza]
D="$(cd "$(dirname "$0")/.." && pwd)"
s=$1; th=$2; w=$3; h=${4:-900}
anc="$s,fermo"; [ "$th" = chiaro ] && anc="$s,chiaro,fermo"
timeout 90 /snap/bin/chromium --headless=new --hide-scrollbars --window-size=$w,$h --virtual-time-budget=4000 \
  --screenshot="$D/catture/esercizi-$s-$th-$w.png" "file://$D/esercizi.html#$anc" >/dev/null 2>&1
echo "$D/catture/esercizi-$s-$th-$w.png"
