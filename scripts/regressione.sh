#!/usr/bin/env bash
# Regressione visiva della vetrina (S-04): cattura ogni pagina in athena scuro, athena chiaro e mono, a 1280 e 760 px,
# a rendering fermo (KOSMOS_REDUCED_MOTION=1; la vetrina ha già ora e dati fissi: due corse sono identiche al pixel),
# e confronta con docs/baseline/<tema>-<larghezza>/<NN-pagina>.png. Esce 1 se una pagina supera la soglia.
#
#   scripts/regressione.sh [--aggiorna] [--pagine 01,grafici,…] [--tema scuro,chiaro,mono] [--larghezza 1280,760]
#                          [--soglia 0.005] [--paralleli 3]
#   scripts/regressione.sh --app <repo>:<pacchetto> --schermate a,b --etichetta <nome> [--contro <nome>]   (schermate di un'app)
#
# --pagine: indici o nomi (come in docs/baseline); --aggiorna riscrive la baseline invece di confrontare.
# Soglia = % di pixel (distanza colore > 0,05) per pagina. Il rumore misurato fra due corse è 0 (S-02, S-04), quindi la
# soglia serve solo a ignorare differenze sotto ~60 pixel su 1280×900 (un cursore, un bordo antialias isolato);
# una modifica a un token o a un componente ne sposta migliaia.
# Una build sola all'inizio (lock di compilazione comune, copia del binario), poi solo esecuzioni: un Xvfb per
# (tema, larghezza) su un display libero, `--paralleli` gruppi alla volta. Catture e tavole delle pagine cambiate
# (prima | dopo | differenze) in ${KOSMOS_REGRESSIONE_OUT:-${TMPDIR:-/tmp}/kosmos-regressione}, fuori da git.
set -euo pipefail

# Schermate delle app (C-02): --app <repo>:<pacchetto> --schermate … --etichetta … [--contro …], vedi regressione-app.sh
case " $* " in *" --app "*) exec "$(dirname "$0")/regressione-app.sh" "$@" ;; esac

kosmos=$(cd "$(dirname "$0")/.." && pwd)
aggiorna=0 pagine='' temi=scuro,chiaro,mono larghezze=1280,760 soglia=0.005 par=3 altezza=900
while [ $# -gt 0 ]; do
  case $1 in
    --aggiorna) aggiorna=1; shift ;;
    --pagine) pagine=$2; shift 2 ;;
    --tema) temi=$2; shift 2 ;;
    --larghezza) larghezze=$2; shift 2 ;;
    --soglia) soglia=$2; shift 2 ;;
    --paralleli) par=$2; shift 2 ;;
    *) echo "opzione sconosciuta: $1" >&2; exit 2 ;;
  esac
done

out=${KOSMOS_REGRESSIONE_OUT:-${TMPDIR:-/tmp}/kosmos-regressione}
rm -rf "$out"; mkdir -p "$out/cattura" "$out/tavole"
base=$kosmos/docs/baseline
t0=$(date +%s)

# Pagine da catturare: «indice nome» da pagine.rs, filtrate da --pagine.
mapfile -t tutte < <(python3 "$kosmos/scripts/regressione.py" pagine)
sel=()
for p in "${tutte[@]}"; do
  if [ -z "$pagine" ]; then sel+=("$p"); continue; fi
  for q in ${pagine//,/ }; do
    if [ "${p#*-}" = "$q" ] || { [[ $q =~ ^[0-9]+$ ]] && [ "${p%%-*}" = "$(printf %02d "$((10#$q))")" ]; }; then sel+=("$p"); break; fi
  done
done
[ ${#sel[@]} -gt 0 ] || { echo "nessuna pagina corrisponde a --pagine $pagine" >&2; exit 2; }

# Build e copia del binario sotto il lock comune (come scatta.sh): un altro ramo non può sostituirlo.
exec 8>/tmp/kosmos-scatta-build.lock
flock 8
cd "$kosmos/crates/kosmos"
touch examples/vetrina/main.rs
cargo build -q --features examples --example vetrina 2>&1 | grep -E '^error' -A5 && exit 1
bin=$(cargo metadata --format-version 1 --no-deps | python3 -I -c 'import json,sys; print(json.load(sys.stdin)["target_directory"])')/debug/examples/vetrina
[ -x "$bin" ] || { echo "manca il binario $bin" >&2; exit 1; }
cp "$bin" "$out/vetrina"
exec 8>&-
echo "build: $(( $(date +%s) - t0 )) s"

# Un gruppo = un tema a una larghezza: Xvfb proprio, le pagine una dopo l'altra.
gruppo() {
  local tema=$1 w=$2 dir=$out/cattura/$1-$2
  local envs=(KOSMOS_REDUCED_MOTION=1)
  case $tema in
    scuro) dir=$out/cattura/athena-scuro-$w ;;
    chiaro) dir=$out/cattura/athena-chiaro-$w; envs+=(KOSMOS_LIGHT=1) ;;
    mono) dir=$out/cattura/mono-$w; envs+=(KOSMOS_THEME=mono) ;;
    *) echo "tema sconosciuto: $tema" >&2; return 2 ;;
  esac
  mkdir -p "$dir"
  local disp=91
  # flock su un lock di display: due gruppi non scelgono lo stesso numero
  exec 7>/tmp/kosmos-regressione-display.lock; flock 7
  while [ -e "/tmp/.X11-unix/X$disp" ] || [ -e "/tmp/.X$disp-lock" ]; do disp=$((disp + 1)); done
  Xvfb ":$disp" -nocursor -screen 0 "${w}x${altezza}x24" >/dev/null 2>&1 3>&- 4>&- 5>&- 6>&- 7>&- 8>&- 9>&- &
  local xpid=$!
  for _ in $(seq 50); do [ -e "/tmp/.X11-unix/X$disp" ] && break; sleep 0.1; done
  exec 7>&-
  local apid=''
  trap '[ -n "$apid" ] && kill $apid 2>/dev/null; kill $xpid 2>/dev/null' RETURN
  local p idx
  for p in "${sel[@]}"; do
    idx=$((10#${p%%-*}))
    env DISPLAY=":$disp" VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json KOSMOS_WINDOW="${w}x${altezza}" \
      "${envs[@]}" KOSMOS_PAGE=$idx "$out/vetrina" >"$dir/$p.log" 2>&1 3>&- 4>&- 5>&- 6>&- 7>&- 8>&- 9>&- &
    apid=$!
    local prev='' ok=0 t
    sleep 0.8
    for _ in $(seq 40); do
      kill -0 $apid 2>/dev/null || break
      ffmpeg -loglevel error -y -f x11grab -draw_mouse 0 -video_size "${w}x${altezza}" -i ":$disp" -frames:v 1 "$dir/$p.png"
      t=$(md5sum <"$dir/$p.png")
      if [ "$t" = "$prev" ] && [ "$(stat -c %s "$dir/$p.png")" -gt 20000 ]; then ok=1; break; fi
      prev=$t; sleep 0.3
    done
    kill $apid 2>/dev/null || true; wait $apid 2>/dev/null || true; apid=''
    if [ $ok = 0 ]; then echo "FALLITA la cattura $tema-$w/$p (log: $dir/$p.log)" >&2; rm -f "$dir/$p.png"; return 1; fi
    rm -f "$dir/$p.log"
  done
}

fallite=0
jobs_list=()
for t in ${temi//,/ }; do for w in ${larghezze//,/ }; do jobs_list+=("$t:$w"); done; done
pids=()
for j in "${jobs_list[@]}"; do
  while [ "$(jobs -rp | wc -l)" -ge "$par" ]; do wait -n || fallite=1; done
  gruppo "${j%%:*}" "${j##*:}" &
done
while [ "$(jobs -rp | wc -l)" -gt 0 ]; do wait -n || fallite=1; done
[ $fallite = 0 ] || { echo "catture fallite: niente confronto" >&2; exit 3; }
echo "catture: $(( $(date +%s) - t0 )) s ($(find "$out/cattura" -name '*.png' | wc -l) PNG)"

rc=0
for d in "$out"/cattura/*/; do
  n=$(basename "$d")
  python3 "$kosmos/scripts/regressione.py" confronta "$base/$n" "$d" "$out/tavole" "$soglia" $([ $aggiorna = 1 ] && echo --aggiorna) || rc=1
done
if [ $aggiorna = 1 ]; then echo "baseline aggiornata in docs/baseline ($(( $(date +%s) - t0 )) s)"; exit 0; fi
echo "totale: $(( $(date +%s) - t0 )) s"
if [ $rc != 0 ]; then echo "REGRESSIONE: tavole in $out/tavole" >&2; exit 1; fi
echo "nessuna differenza oltre ${soglia}%"
