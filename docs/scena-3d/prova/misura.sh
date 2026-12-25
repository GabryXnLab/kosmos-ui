#!/usr/bin/env bash
# Una serie di misure in un KWin virtuale con la GPU vera; non tocca la sessione grafica aperta.
# Uso: misura.sh SECONDI 'l1:l1 l2:l2 l1:vuota l2:vuota l1:atlante metro:kiss3d' '1280x720 2560x1440'
# Coppie binario:modo. Esiti in risultati/ (testo e PNG). Binari in $CARGO_TARGET_DIR/release.
set -u
cd "$(dirname "$0")"
secondi=$1 casi=$2 misure=$3
mkdir -p risultati
bin=${CARGO_TARGET_DIR:-$PWD/target}/release
# Cartella di runtime e bus propri: i portali avviati dalla finestra di prova non toccano quelli della sessione viva.
if [ -z "${PROVA_ISOLATA:-}" ]; then
  export XDG_RUNTIME_DIR=$(mktemp -d) PROVA_ISOLATA=1
  exec dbus-run-session -- "$PWD/misura.sh" "$@" </dev/null 2>>risultati/dbus.log
fi
sock=wayland-prova-3d-$$
env -u WAYLAND_DISPLAY -u DISPLAY KWIN_SCREENSHOT_NO_PERMISSION_CHECKS=1 kwin_wayland --virtual --width 2880 --height 1620 --socket "$sock" --no-lockscreen --no-global-shortcuts >risultati/kwin.log 2>&1 &
kwin=$!
trap 'kill $kwin 2>/dev/null; fusermount3 -u "$XDG_RUNTIME_DIR/doc" 2>/dev/null; rm -rf --one-file-system "$XDG_RUNTIME_DIR"' EXIT
for _ in $(seq 50); do [ -S "$XDG_RUNTIME_DIR/$sock" ] && break; sleep 0.2; done
# Aspetta la macchina libera: carico a 1 minuto sotto QUIETE (2) per al più ATTESA secondi (0 = subito).
libera() { local fine=$((SECONDS + ${ATTESA:-0})); while [ $SECONDS -lt $fine ] && awk -v q="${QUIETE:-2}" '{exit !($1 > q)}' /proc/loadavg; do sleep 5; done; }
for m in $misure; do for c in $casi; do
  libera
  nome=${c%%:*}-${c##*:}-$m${ETICHETTA:-}
  env -i HOME="$HOME" PATH="$PATH" LD_LIBRARY_PATH="${LD_LIBRARY_PATH:-}" XDG_RUNTIME_DIR="$XDG_RUNTIME_DIR" WAYLAND_DISPLAY="$sock" RUST_BACKTRACE=1 ${MEMORIA_AMPIA:+MEMORIA_AMPIA=1} OMBRA="${OMBRA:-2048}" MSAA="${MSAA:-4}" \
    timeout $((secondi + 60)) "$bin/${c%%:*}" "${c##*:}" "${m%x*}" "${m#*x}" "$secondi" "risultati/$nome" >"risultati/$nome.txt" 2>"risultati/$nome.err" &
  p=$!
  [ -z "${FOTO:-}" ] || { sleep 4; WAYLAND_DISPLAY=$sock QT_QPA_PLATFORM=wayland timeout 15 spectacle -b -n -f -o "$PWD/risultati/$nome-finestra.png" >/dev/null 2>&1; }
  wait $p || { echo "ESITO $? $nome"; tail -5 "risultati/$nome.err"; }
  cat "risultati/$nome.txt"
done; done
