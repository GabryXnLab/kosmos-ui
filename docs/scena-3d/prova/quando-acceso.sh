#!/usr/bin/env bash
# Da cron (riga in PROVA.md) o a mano: lancia completa.sh una volta sola, appena il PC con la GPU risponde. Al più 3 tentativi; uscita e marcatore
# in risultati/ (ignorata da git). Finita la misura la riga di crontab va tolta.
set -u
cd "$(dirname "$0")" || exit 1
mkdir -p risultati
exec 9>risultati/.lock; flock -n 9 || exit 0
[ ! -e risultati/fatto ] && [ "$(cat risultati/tentativi 2>/dev/null | wc -l)" -lt 3 ] || exit 0
conf="${XDG_CONFIG_HOME:-$HOME/.config}/kosmos/pc.env"
host=${KOSMOS_PC_HOST:-$(sed -n 's/^KOSMOS_PC_HOST=//p' "$conf" 2>/dev/null | tail -1)}
[ -n "$host" ] && ssh -o BatchMode=yes -o ConnectTimeout=10 "$host" true 2>/dev/null </dev/null || exit 0
date -Is >>risultati/tentativi
./completa.sh </dev/null >>risultati/completa.log 2>&1 && date -Is >risultati/fatto
