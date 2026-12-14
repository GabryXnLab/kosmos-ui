#!/bin/bash
# uso: t78_cattura.sh <file.html> <tavola> <stato> <tema:scuro|chiaro> <W> [H]
D="$(cd "$(dirname "$0")/.." && pwd)"; f=$1; t=$2; s=$3; th=$4; w=$5; h=${6:-900}
a="$s,fermo"; [ "$th" = chiaro ] && a="$s,chiaro,fermo"
timeout 60 /snap/bin/chromium --headless=new --hide-scrollbars --virtual-time-budget=3000 --window-size=$w,$h --screenshot="$D/catture/$t-$s-$th-$w.png" "file://$D/$f#$a" >/dev/null 2>&1
