#!/usr/bin/env bash
# Worktree di un subagente dall'HEAD corrente (l'isolamento automatico dell'Agent tool parte da basi stantie e non ha
# la .cargo/config.toml, che è ignorata da git).
#   scripts/agent/worktree.sh <nome>   → .claude/worktrees/<nome>, branch wt/<nome>
# Target propria di Kosmos (come il principale); codegen-units proprio solo per il pacchetto kosmos, così l'hash della worktree è diverso
# da quello del main e delle altre (rlib prese per fresche da un altro ramo, Athena ott 2026). Mai [profile.dev]
# codegen-units: vale per tutte le dipendenze e gpui si ricompila per worktree (2026-11-10: disco da 22 GB a 0 in un'ora).
set -euo pipefail
name=${1:?uso: scripts/agent/worktree.sh <nome>}
root=$(git -C "$(dirname "$0")/../.." rev-parse --show-toplevel)
wt="$root/.claude/worktrees/$name"
[ -e "$wt" ] && { echo "esiste già: $wt" >&2; exit 1; }
git -C "$root" worktree add -q -b "wt/$name" "$wt" HEAD
cgu=$(( 17 + $(printf '%s' "$name" | cksum | cut -d' ' -f1) % 200 ))
mkdir -p "$wt/.cargo"
printf '[build]\ntarget-dir = "%s/repos/kosmos/target"\n' "$HOME" > "$wt/.cargo/config.toml"
# Ogni crate del workspace, non solo kosmos: due corsie con lo stesso crate e lo stesso hash si scambiano le rlib (2026-12-23).
for prof in dev release; do for c in "$root"/crates/*/; do printf '\n[profile.%s.package.%s]\ncodegen-units = %d\n' "$prof" "$(basename "$c")" "$cgu"; done; done >> "$wt/.cargo/config.toml"
echo "worktree: $wt"; echo "base:     $(git -C "$root" rev-parse HEAD)"
