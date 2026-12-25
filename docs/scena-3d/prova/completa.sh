#!/usr/bin/env bash
# Tutta la prova in un comando, da un altro host: copia, compila sul PC con la GPU, aspetta la macchina libera, misura,
# riporta gli esiti in risultati/ (testo e PNG). Con 60 s dura circa un'ora a macchina libera, più la compilazione. Host e flake come scripts/su-pc.sh (ambiente o ~/.config/kosmos/pc.env).
# Uso: completa.sh [SECONDI (60)]      SOLO=1 salta la compilazione
set -euo pipefail
cd "$(dirname "$0")"
s=${1:-60}
conf="${XDG_CONFIG_HOME:-$HOME/.config}/kosmos/pc.env"
valore() { [ -n "${!1:-}" ] && echo "${!1}" || sed -n "s/^$1=//p" "$conf" 2>/dev/null | tail -1; }
host=$(valore KOSMOS_PC_HOST) nix=$(valore KOSMOS_PC_NIX)
[ -n "$host" ] || { echo "manca KOSMOS_PC_HOST" >&2; exit 2; }
ssh "$host" 'mkdir -p ~/.cache/kosmos-pc/prova'
rsync -rlpc --exclude=/risultati --exclude=/gpui-fast-toppa --exclude=/target ./ "$host:.cache/kosmos-pc/prova/"
guscio='bash -euo pipefail -s'
[ -z "$nix" ] || guscio="nix develop $nix -c $guscio"
esito=0
ssh "$host" "$guscio" <<R || esito=$?
export CARGO_TARGET_DIR=\$HOME/.cache/kosmos-pc/target-prova CARGO_BUILD_JOBS=6 RUSTC_WRAPPER= CARGO_INCREMENTAL=0
cd ~/.cache/kosmos-pc/prova
if [ -z "${SOLO:-}" ]; then
  [ -d gpui-fast-toppa ] || ./toppa.sh
  cargo build --release -p l1; cargo build --release -p l2
  cargo build --release -p metro || echo 'ESITO: metro (kiss3d) non compila, si misura il resto'
fi
export ATTESA=1800
FOTO=1 ./misura.sh 5 'l1:l1 l2:l2' 1280x720
./misura.sh $s 'l1:vuota l1:atlante l1:l1 l2:vuota l2:l2' '1280x720 2560x1440'
[ ! -x "\$CARGO_TARGET_DIR/release/metro" ] || ./misura.sh $s metro:kiss3d '1280x720 2560x1440'
OMBRA=1024 ETICHETTA=-ombra1024 ./misura.sh $s 'l1:l1 l2:l2' 1280x720
OMBRA=1024 MSAA=1 ETICHETTA=-ombra1024-msaa1 ./misura.sh $s 'l1:l1 l2:l2' 1280x720
# Tempo GPU di L2: device con TIMESTAMP_QUERY, binario a parte.
cargo build --release -p l2 --features tempi
ETICHETTA=-tempi ./misura.sh 20 l2:l2 '1280x720 2560x1440'
cargo build --release -p l2
ETICHETTA=-10min ./misura.sh 600 'l1:l1 l2:l2' 1280x720
R
rsync -a "$host:.cache/kosmos-pc/prova/risultati" ./
exit $esito
