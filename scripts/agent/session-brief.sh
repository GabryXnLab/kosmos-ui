#!/usr/bin/env bash
# Hook SessionStart: lo stato del repo in poche righe, al posto di git status + ls + indici a mano.
in="$(cat 2>/dev/null)"
cd "${CLAUDE_PROJECT_DIR:-$(dirname "${BASH_SOURCE[0]}")/../..}" || exit 0
echo "## Stato del repo all'avvio (scripts/agent/session-brief.sh)"
echo "ramo: $(git status -sb | head -1 | sed 's/^## //')"
dirty=$(git status --porcelain --ignore-submodules | wc -l)
[ "$dirty" -gt 0 ] && { echo "file modificati: $dirty"; git status --porcelain --ignore-submodules | head -8 | sed 's/^/  /'; }
wt=$(git worktree list | tail -n +2)
[ -n "$wt" ] && { echo "worktree aperte (altri agenti?):"; echo "$wt" | awk '{print "  " $1 " " $3}'; }
h=''
for r in handoff/*/README.md; do
  [ -e "$r" ] || continue
  [ -z "$h" ] && { echo "handoff attivi:"; h=1; }
  st=$(grep -m1 -E '^\*\*Stato' "$r" | sed 's/\*\*//g' | cut -c1-140)
  # voci aperte di handoff/<x>/voci.json (Iris: 05a9dbda, controlli ripetuti per sapere cosa resta)
  n=$(jq '[.[]|select(.passes==false)]|length' "${r%README.md}voci.json" 2>/dev/null)
  echo "  ${r%/README.md} — ${st:-vedi README}${n:+ — voci aperte: $n}"
done
echo "ultimi commit:"; git log --oneline -5 | sed 's/^/  /'
# Target di cargo (100+ GB il 2026-11-23): sotto 20 GB liberi si toglie ciò che si rigenera, col suo pulitore.
libero=$(df -BG --output=avail / 2>/dev/null | tail -1 | tr -dc '0-9')
p="$HOME/repos/athena/scripts/agent/pulisci-target.sh"
if [ -n "$libero" ] && [ "$libero" -lt 20 ] && [ -x "$p" ]; then
  echo "disco: ${libero} GB liberi (<20) — $(timeout 60 "$p" --target "$("$(dirname "$0")/target.sh")" 2>&1 | tail -1)"
fi
cargo_in_corso=$(pgrep -fc 'cargo (build|test|clippy|check|run)' 2>/dev/null)
[ "${cargo_in_corso:-0}" -gt 0 ] && echo "cargo in corso sulla macchina: $cargo_in_corso (target condivisa: le build si mettono in coda)"
echo "→ aree: tabella in CLAUDE.md · verifica: scripts/agent/verify.sh"
# Dopo una compattazione il riassunto perde i vincoli: si ristampano qui (matcher «compact»).
if grep -q '"source":"compact"\|"source": "compact"' <<<"$in"; then
  echo "## Dopo la compattazione: vincoli da rispettare"
  sed -n "/^## Note architetturali importanti/,/^## /p" CLAUDE.md | head -25
fi
