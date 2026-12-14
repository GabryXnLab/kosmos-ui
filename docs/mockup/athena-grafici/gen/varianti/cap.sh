#!/bin/bash
D="$(cd "$(dirname "$0")/../.." && pwd)"
cap(){ /snap/bin/chromium --headless=new --hide-scrollbars --window-size=$4,$5 --screenshot=$D/catture/varianti-$1-$3-$4.png "file://$D/varianti.html#$2,$3,fermo" >/dev/null 2>&1; }
H=${H:-860}
cap spazio spazio scuro 1280 $H; cap spazio spazio chiaro 1280 $H
cap simulazione simulazione scuro 1280 $H; cap simulazione simulazione chiaro 1280 $H
cap spazio-menu spazio,menu scuro 1280 $H
cap spazio spazio scuro 760 $H; cap simulazione simulazione scuro 760 $H
cap cassetto spazio,cassetto scuro 760 $H
cap affiancati simulazione,affiancati scuro 760 $H
