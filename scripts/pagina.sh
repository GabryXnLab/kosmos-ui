#!/bin/bash
# Una sola pagina della vetrina in un esempio proprio (`pagina`, generato, ignorato da git): compila e rilinka solo
# quella pagina, non le 38 (S-07, docs/MISURE.md §S-07). Come `galleria` (finestra piena, stesse variabili KOSMOS_*),
# ma la pagina si sceglie alla generazione, non a runtime.
#   scripts/pagina.sh <modulo|titolo> [run|build]    (default run; modulo = nome del file in examples/vetrina, es. campi)
# Poi `cargo run --features pagina --example pagina` o `scripts/scatta.sh pagina …` rifanno solo quella pagina finché non si cambia scelta.
set -euo pipefail
cd "$(dirname "$0")/../crates/kosmos/examples"
want=${1:?uso: pagina.sh <modulo|titolo> [run|build]}; mode=${2:-run}
pg=vetrina/pagine.rs
rows=$(grep -E '^\s+Page \{' "$pg")
line=$(echo "$rows" | grep -iF "title: \"$want\"" | head -1 || true)
[ -n "$line" ] || line=$(echo "$rows" | grep -E "[^a-z_]${want}::" | head -1 || true)
[ -n "$line" ] || { echo "nessuna pagina «$want» in $pg" >&2; exit 2; }
# Moduli della pagina: quelli citati nella riga, più i `super::x` che usano (ricorsivo).
mods=$(echo "$line" | grep -oE '[a-z_0-9]+::' | tr -d ':' | sort -u | while read -r m; do grep -qE "pub mod $m;" "$pg" && echo "$m"; done)
while :; do
  more=$(for m in $mods; do { grep -ohE 'super::[a-z_0-9]+' "vetrina/$m.rs" || true; } | sed 's/super:://'; done | sort -u)
  new=$(printf '%s\n%s\n' "$mods" "$more" | sort -u | grep -v '^$')
  [ "$new" = "$(echo "$mods" | sort -u)" ] && break
  mods=$new
done
tmp=$(mktemp)
{
  echo "// GENERATO da scripts/pagina.sh ($want): non modificare, non committare."
  echo '#![allow(dead_code, unused_imports)]'
  for m in $mods; do echo "#[path = \"vetrina/$m.rs\"]"; echo "pub mod $m;"; done
  echo 'mod pagine {'
  echo "    pub use super::{$(echo $mods | sed 's/ /, /g')};"
  echo '    use gpui_kit::prelude::*;'
  echo '    use gpui_kit::*;'
  echo '    use kosmos::*;'
  echo '    pub struct Page { pub title: &'"'"'static str, pub icon: IconName, pub view: AnyView }'
  echo '    pub fn all(window: &mut Window, cx: &mut App) -> Vec<Page> {'
  echo "        vec![$(echo "$line" | sed 's/^ *//; s/,$//')]"
  echo '    }'
  echo '}'
  sed -e '/^#\[path = "vetrina\/pagine.rs"\]/,/^mod pagine;/d' -e '/^\/\/!/d' \
      -e 's/pagine::launcher::tool_lexicon()/Labels::italian()/' galleria.rs
} >"$tmp"
cmp -s "$tmp" pagina.rs 2>/dev/null && rm "$tmp" || mv "$tmp" pagina.rs
cd ../../..
case $mode in run) exec cargo run --features pagina --example pagina ;; build) exec cargo build --features pagina --example pagina ;; esac
