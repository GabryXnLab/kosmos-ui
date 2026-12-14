#!/usr/bin/env bash
# Regressione visiva delle schermate demo di un'app (C-02, CONTRATTI §C6). Si lancia da `scripts/regressione.sh --app`.
#
#   scripts/regressione.sh --app <repo>:<pacchetto> --schermate a,b:VAR=v;VAR2=w --etichetta <nome> [--contro <nome>]
#                          [--larghezza N (default 1280, altezza 900 di scatta.sh: come le catture di riferimento in tema scuro)] [--chiaro] [--soglia 0]
#
# Una schermata è `nome` oppure `nome:VAR=v;VAR2=w` (variabili d'ambiente di quella schermata). Senza variabili, per
# `athena-desktop` vale ATHENA_DEV_DEMO=1 ATHENA_DEV_SCREEN=<nome>; per le altre app le variabili sono obbligatorie.
# Cattura con scatta.sh --app (KOSMOS_REDUCED_MOTION=1) in ~/.cache/kosmos-regressione/<app>/<etichetta>/<nome>.png,
# mai nei repo delle app. Con --contro confronta con quell'etichetta (tavole della vetrina; soglia 0 = ogni pixel oltre la
# distanza colore 0,05, perché le catture a movimento ridotto sono identiche al pixel: misurato) ed esce 1
# se una schermata cambia o manca. Le build di un'app con target propria vanno con CARGO_TARGET_DIR nel comando.
#
# Schermate instabili (misurate 2026-11-25, due giri a un minuto di distanza), da non mettere nei confronti:
#   athena today      orologio reale (ore del piano, «tempo trascorso», saluto): cambia a ogni minuto, nessuna variabile lo ferma;
#   riftgate mono2    (RIFTGATE_DEV_MONO2=1) indicatore «adesso» sulla linea del tempo: 3×20 px che si sposta con l'orologio.
# Stabili al pixel: athena subjects, study, settings; riftgate galleria (RIFTGATE_DEV_GALLERY=still), mk-review, mk-firewall,
# mk-form (RIFTGATE_DEV_MIKROTIK_EDIT=review|firewall|form). Per rendere stabile una schermata serve un orologio fisso
# nell'app (non c'è in nessuna delle due).
set -euo pipefail

kosmos=$(cd "$(dirname "$0")/.." && pwd)
app='' schermate='' etichetta='' contro='' w=1280 soglia=0 chiaro=() a_secco=''
while [ $# -gt 0 ]; do
  case $1 in
    --app) app=$2; shift 2 ;;
    --schermate) schermate=$2; shift 2 ;;
    --etichetta) etichetta=$2; shift 2 ;;
    --contro) contro=$2; shift 2 ;;
    --larghezza) w=$2; shift 2 ;;
    --soglia) soglia=$2; shift 2 ;;
    --chiaro) chiaro=(--chiaro); shift ;;
    --a-secco) a_secco=1; shift ;;
    *) echo "opzione sconosciuta: $1" >&2; exit 2 ;;
  esac
done
[ -n "$app" ] && [ -n "$schermate" ] && [ -n "$etichetta" ] || { echo "servono --app <repo>:<pacchetto>, --schermate e --etichetta" >&2; exit 2; }
repo=${app%%:*} pkg=${app#*:}
# Il nome viene dal repo principale: una worktree dell'app (.claude/worktrees/<n>) condivide le catture con il checkout principale.
comune=$(git -C "$repo" rev-parse --path-format=absolute --git-common-dir 2>/dev/null) || comune=''
if [ -n "$comune" ]; then nome_repo=$(basename "$(dirname "$comune")"); else nome_repo=$(basename "$repo"); fi
radice=${KOSMOS_REGRESSIONE_CACHE:-$HOME/.cache/kosmos-regressione}/$nome_repo-$pkg
[ -z "$a_secco" ] || { echo "$radice"; exit 0; }
dir=$radice/$etichetta
rm -rf "$dir"; mkdir -p "$dir"

IFS=',' read -ra voci <<<"$schermate"
for v in "${voci[@]}"; do
  nome=${v%%:*} vars=()
  if [ "$v" != "$nome" ]; then IFS=';' read -ra vars <<<"${v#*:}"
  elif [ "$pkg" = athena-desktop ]; then vars=(ATHENA_DEV_DEMO=1 "ATHENA_DEV_SCREEN=$nome")
  else echo "schermata $nome: per $pkg indica le variabili (nome:VAR=v;VAR2=w)" >&2; exit 2; fi
  "$kosmos/scripts/scatta.sh" --app "$app" --larghezza "$w" ${chiaro[@]+"${chiaro[@]}"} KOSMOS_REDUCED_MOTION=1 \
    "${vars[@]}" -o "$dir/$nome.png" | tail -1
  rm -f "$dir/$nome.png.log"
done
echo "catture in $dir"
[ -n "$contro" ] || exit 0
[ -d "$radice/$contro" ] || { echo "manca l'etichetta $contro in $radice" >&2; exit 2; }
rm -rf "$dir/tavole"
rc=0
python3 "$kosmos/scripts/regressione.py" confronta "$radice/$contro" "$dir" "$dir/tavole" "$soglia" || rc=1
if [ $rc != 0 ]; then echo "REGRESSIONE: tavole in $dir/tavole" >&2; exit 1; fi
echo "nessuna differenza oltre ${soglia}% ($etichetta contro $contro)"
