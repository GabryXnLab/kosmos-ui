#!/bin/bash
# Catture di albero.html: gen/albero-catture.sh [stato...]  (chromium headless, 1440x980 e 760x980)
cd "$(dirname "$0")/.." || exit 1
F="file://$PWD/albero.html"
cap(){ /snap/bin/chromium --headless=new --hide-scrollbars --virtual-time-budget=3000 --window-size=$3,980 --screenshot="catture/albero-$1-$2-$3.png" "$F#$1,$2,fermo" >/dev/null 2>&1; }
for s in "${@:-pieno}"; do cap $s chiaro 1440 & cap $s scuro 1440 & cap $s scuro 760 & wait; done
