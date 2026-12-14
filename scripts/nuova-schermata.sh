#!/usr/bin/env bash
# Parte da uno scheletro di schermata (CONTRATTI §C7): copia crates/kosmos/examples/scheletri/<ricetta>.rs nella
# cartella delle schermate di un'app, ne rinomina il tipo e stampa i passi che restano. Non sovrascrive mai.
#
#   scripts/nuova-schermata.sh <ricetta> <app> <nome>
#
#   ricetta: guscio | pagina-dashboard | master-detail | banco-strumenti | vista-dati | impostazioni | stati
#   app:     athena | riftgate (checkout principale di ~/repos) oppure il percorso della radice di una loro worktree
#   nome:    snake_case del modulo nuovo (`oggi`, `host_dettaglio`); il tipo diventa CamelCase (`Oggi`, `HostDettaglio`)
set -euo pipefail

kosmos=$(cd "$(dirname "$0")/.." && pwd)
sk="$kosmos/crates/kosmos/examples/scheletri"
[ $# -eq 3 ] || { sed -n '2,10p' "$0" | sed 's/^# \{0,1\}//' >&2; exit 2; }
ricetta=$1 app=$2 nome=${3//-/_}

file="$sk/${ricetta//-/_}.rs"
[ -f "$file" ] && [ "$ricetta" != viste ] && [ "$ricetta" != main ] || {
  echo "ricetta sconosciuta «$ricetta»: " "$(cd "$sk" && ls *.rs | grep -vE '^(viste|main)\.rs$' | sed 's/\.rs$//; s/_/-/g' | tr '\n' ' ')" >&2; exit 2; }
[[ "$nome" =~ ^[a-z][a-z0-9_]*$ ]] || { echo "nome «$nome»: solo minuscole, cifre e _ (è il nome del modulo)" >&2; exit 2; }

case "$app" in
  athena) radice="$HOME/repos/athena" ;;
  riftgate) radice="$HOME/repos/Riftgate" ;;
  *) radice=$(cd "$app" 2>/dev/null && pwd) || { echo "app «$app»: non è athena, riftgate né una cartella" >&2; exit 2; } ;;
esac
if [ -d "$radice/apps/athena-desktop/src/screens" ]; then
  schermate="$radice/apps/athena-desktop/src/screens" tipo=athena
elif [ -d "$radice/desktop-native/src/screens" ]; then
  schermate="$radice/desktop-native/src/screens" tipo=riftgate
else
  echo "nessuna cartella delle schermate in $radice (cerco apps/athena-desktop/src/screens e desktop-native/src/screens)" >&2; exit 2
fi

dest="$schermate/$nome.rs"
[ ! -e "$dest" ] && [ ! -e "$schermate/$nome" ] || { echo "esiste già: $dest (non si sovrascrive)" >&2; exit 1; }

camel=$(echo "$nome" | sed -E 's/(^|_)([a-z0-9])/\U\2/g')
# via i marcatori della ricetta, il nome del tipo è quello dell'app
sed -E '/^\/\/ --- (fine )?schermata$/d' "$file" | sed -E "s/\bScheletro\b/$camel/g" > "$dest"

echo "creato $dest (tipo $camel, da $ricetta)"
echo "restano:"
echo "  1. $schermate/mod.rs: aggiungi \`pub mod $nome;\`"
echo "  2. la route: una voce nella sezione o nel comando che apre $camel (vedi come lo fa una schermata vicina)"
if [ "$tipo" = athena ]; then
  echo "  3. variabile demo: ATHENA_DEV_SCREEN=<route> con ATHENA_DEV_DEMO=1 per le catture (scripts/regressione.sh --app ...)"
else
  echo "  3. schermata demo: la route che apre $camel nelle catture (scripts/regressione.sh --app ...)"
fi
echo "  4. i dati: ogni riga \`// DATI:\` è un dato finto da sostituire:"
grep -n '// DATI:' "$dest" | sed 's/^/       /' || true
echo "  5. cargo check dell'app, poi la guardia di Kosmos (kosmos::guard) sulle viste: il file nasce a zero"
echo "  Kosmos dell'app: serve una versione con kosmos::prelude (A-03); con la dipendenza ancora sul tag vecchio usa scripts/collega.sh"
