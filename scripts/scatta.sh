#!/usr/bin/env bash
# Cattura di una schermata GPUI con un comando (handoff ui-v2 di Athena, M-01): compila (incrementale), apre su
# Xvfb + lavapipe una finestra grande quanto lo schermo, aspetta il primo frame stabile e salva il PNG.
#
#   scripts/scatta.sh <esempio> [opzioni] [VAR=valore ...] -o <png>        esempio di Kosmos (anteprima, vetrina…)
#   scripts/scatta.sh --app <repo>:<pacchetto> [opzioni] [VAR=valore ...] -o <png>   binario di un'app (debug)
#
# Opzioni: --tema athena|mono (KOSMOS_THEME), --chiaro (KOSMOS_LIGHT=1), --larghezza N (default 1440),
# --altezza N (default 900), --attesa S (tetto dell'attesa del frame stabile, default 15),
# --albero <json> (KOSMOS_DUMP_TREE: l'albero dei controlli in JSON, kosmos::inspect; solo esempi e app che chiamano dump_on_env).
# Esempi:
#   scripts/scatta.sh anteprima KOSMOS_SCREEN=oggi -o /tmp/oggi.png
#   scripts/scatta.sh --app ~/repos/athena:athena-desktop ATHENA_DEV_DEMO=1 ATHENA_DEV_SCREEN=today --chiaro -o oggi.png
# La finestra riceve KOSMOS_WINDOW=<L>x<A> (kosmos::window_size; Athena lo legge in debug).
# Frame stabile = due catture consecutive identiche a 400 ms (le animazioni d'ingresso durano meno).
# Con la target condivisa il binario di un esempio è dell'ultimo ramo che l'ha compilato: il `touch` lo ricompila da qui.
# Robustezza (K-23): build → copia dell'eseguibile in $tmp avvengono sotto un lock fra tutte le worktree
# (/tmp/kosmos-scatta-build.lock, flock) e si avvia la COPIA: un altro cargo che rimpiazza `debug/<pkg>` subito dopo non può
# più far partire il binario di un altro ramo (misurato 2026-11-13). Il lock si rilascia appena la copia è fatta.
set -euo pipefail

kosmos=$(cd "$(dirname "$0")/.." && pwd)
out='' tree='' app='' example='' w=1440 h=900 wait_max=15
envs=()
while [ $# -gt 0 ]; do
  case $1 in
    -o) out=$2; shift 2 ;;
    --app) app=$2; shift 2 ;;
    --tema) [ "$2" = mono ] && envs+=(KOSMOS_THEME=mono); shift 2 ;;
    --chiaro) envs+=(KOSMOS_LIGHT=1); shift ;;
    --larghezza) w=$2; shift 2 ;;
    --altezza) h=$2; shift 2 ;;
    --attesa) wait_max=$2; shift 2 ;;
    --albero) tree=$(realpath -m "$2"); rm -f "$tree"; envs+=("KOSMOS_DUMP_TREE=$tree"); shift 2 ;;
    *=*) envs+=("$1"); shift ;;
    -*) echo "opzione sconosciuta: $1" >&2; exit 2 ;;
    *) example=$1; shift ;;
  esac
done
[ -n "$out" ] || { echo "manca -o <png>" >&2; exit 2; }
[ -n "$app$example" ] || { echo "manca l'esempio o --app <repo>:<pacchetto>" >&2; exit 2; }
# Senza Cargo.toml proprio, cargo risalirebbe a quello di una cartella sopra (per una worktree: un altro ramo).
if [ -n "$app" ] && [ ! -f "${app%%:*}/Cargo.toml" ]; then
  echo "--app: in ${app%%:*} non c'è un Cargo.toml: passa la cartella che lo contiene (<cartella>:<pacchetto>), non la radice del repo" >&2
  exit 2
fi
out=$(realpath -m "$out")
mkdir -p "$(dirname "$out")"
t0=$(date +%s.%N)
tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT
exec 8>/tmp/kosmos-scatta-build.lock
flock 8

# Un `cargo build | grep && exit 1` con pipefail non esce mai: la build fallita proseguiva col binario di prima.
build() {
  local log
  log=$(cargo build -q "$@" 2>&1) && return
  grep -E '^error' -A5 <<<"$log" >&2 || printf '%s\n' "$log" >&2
  exit 1
}

if [ -n "$app" ]; then
  repo=${app%%:*} pkg=${app#*:}
  cd "$repo"
  build -p "$pkg"
  bin=$(cargo metadata --format-version 1 --no-deps | python3 -I -c 'import json,sys; print(json.load(sys.stdin)["target_directory"])')/debug/$pkg
else
  cd "$kosmos/crates/kosmos"
  src=examples/$example.rs
  [ -e "$src" ] || src=examples/$example/main.rs
  [ -e "$src" ] || { echo "esempio sconosciuto: $example" >&2; exit 2; }
  touch "$src"
  feat=examples; [ "$example" = pagina ] && feat=pagina
  build --features "$feat" --example "$example"
  bin=$(cargo metadata --format-version 1 --no-deps | python3 -I -c 'import json,sys; print(json.load(sys.stdin)["target_directory"])')/debug/examples/$example
fi
[ -x "$bin" ] || { echo "manca il binario $bin" >&2; exit 1; }
cp "$bin" "$tmp/app"
bin=$tmp/app
exec 8>&-
t_build=$(date +%s.%N)

disp=91
while [ -e "/tmp/.X11-unix/X$disp" ] || [ -e "/tmp/.X$disp-lock" ]; do disp=$((disp + 1)); done
# I descrittori 3-9 si chiudono: sotto `flock <lock> scatta.sh` Xvfb e l'app erediterebbero quello del lock, e se lo
# script viene ucciso (timeout del chiamante) l'orfano lo terrebbe occupato (2026-11-12: catture ferme 22 minuti).
Xvfb ":$disp" -nocursor -screen 0 "${w}x${h}x24" >/dev/null 2>&1 3>&- 4>&- 5>&- 6>&- 7>&- 8>&- 9>&- &
xpid=$!
apid=''
trap '[ -n "$apid" ] && kill $apid 2>/dev/null; kill $xpid 2>/dev/null; rm -rf "$tmp"' EXIT
for _ in $(seq 50); do [ -e "/tmp/.X11-unix/X$disp" ] && break; sleep 0.1; done

env DISPLAY=":$disp" VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json KOSMOS_WINDOW="${w}x${h}" ${envs[@]+"${envs[@]}"} \
  "$bin" >"$out.log" 2>&1 3>&- 4>&- 5>&- 6>&- 7>&- 8>&- 9>&- &
apid=$!

grab() { ffmpeg -loglevel error -y -f x11grab -draw_mouse 0 -video_size "${w}x${h}" -i ":$disp" -frames:v 1 "$1"; }
prev='' stable=0 deadline=$(( $(date +%s) + wait_max ))
sleep 1
while [ "$(date +%s)" -lt "$deadline" ]; do
  kill -0 $apid 2>/dev/null || { echo "FALLITO: il processo è uscito (log: $out.log)" >&2; tail -15 "$out.log" >&2; exit 1; }
  grab "$tmp/f.png"
  sum=$(md5sum <"$tmp/f.png")
  # Uno schermo nero uniforme (finestra non ancora disegnata) non conta come stabile.
  if [ "$sum" = "$prev" ] && [ "$(stat -c %s "$tmp/f.png")" -gt 20000 ]; then stable=1; break; fi
  prev=$sum
  sleep 0.4
done
cp "$tmp/f.png" "$out"
if [ -n "$tree" ]; then
  # L'app scrive l'albero 1 s dopo l'apertura: di solito è già lì quando la cattura è stabile.
  for _ in $(seq 50); do [ -s "$tree" ] && break; sleep 0.1; done
  [ -s "$tree" ] || echo "ATTENZIONE: albero non scritto in $tree (log: $out.log)" >&2
fi
t_end=$(date +%s.%N)
printf '%s: build %.1f s, cattura %.1f s, totale %.1f s%s\n' "$out" \
  "$(echo "$t_build - $t0" | bc)" "$(echo "$t_end - $t_build" | bc)" "$(echo "$t_end - $t0" | bc)" \
  "$([ $stable = 1 ] || echo ' (ATTENZIONE: frame non stabile entro il tetto)')"
