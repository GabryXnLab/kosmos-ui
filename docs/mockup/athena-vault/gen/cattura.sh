#!/bin/sh
# uso: gen/cattura.sh <tavola> <ancore> <nome-stato> <tema> <W> [H]
D=$(cd "$(dirname "$0")/.." && pwd)
H=${6:-900}
/snap/bin/chromium --headless=new --hide-scrollbars --window-size=$5,$H --virtual-time-budget=4000 \
  --screenshot="$D/catture/$1-$3-$4-$5.png" "file://$D/$1.html#$2,fermo" 2>/dev/null
