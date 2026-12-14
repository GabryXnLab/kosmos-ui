#!/bin/bash
# uso: qa_cattura.sh <tavola> <stato|-> <tema> <larghezza> <altezza> [ancore extra]
D="$(cd "$(dirname "$0")/.." && pwd)"
t=$1; s=$2; th=$3; w=$4; h=$5
anc="fermo"; [ "$th" = chiaro ] && anc="chiaro,fermo"; [ "$s" != "-" ] && anc="$s,$anc"
out="$D/catture/$t-${s/#-/principale}-$th-$w.png"
timeout 90 /snap/bin/chromium --headless=new --hide-scrollbars --window-size=$w,$h --virtual-time-budget=4000 --screenshot="$out" "file://$D/$t.html#$anc" 2>&1 | grep -v -i 'dbus\|gpu\|ERROR:\|WARNING' | head -3
echo "$out"
