#!/usr/bin/env bash
# Chiude la worktree di un subagente già unita.
#   scripts/agent/worktree-done.sh <nome>
set -euo pipefail
name=${1:?uso: scripts/agent/worktree-done.sh <nome>}
root=$(git -C "$(dirname "$0")/../.." rev-parse --show-toplevel)
git -C "$root" worktree remove "$root/.claude/worktrees/$name"
for b in "wt/$name" "worktree-$name"; do
  git -C "$root" rev-parse -q --verify "refs/heads/$b" >/dev/null && git -C "$root" branch -d "$b"
done
# Le rlib e i binari di test della worktree (hash proprio) restano nella target condivisa: il pulitore di Athena toglie
# i kosmos* non usati da ore e i test vecchi (ui-kosmos s5: 4 GB di rlib di kosmos di rami chiusi). Niente `cargo clean
# -p kosmos`: toglierebbe anche il kosmos che Athena compila come dipendenza.
p="$HOME/repos/athena/scripts/agent/pulisci-target.sh"
[ -x "$p" ] && { "$p" --target "$("$(dirname "$0")/target.sh" "$root")" --attesa 30 || true; }
echo "worktree $name chiusa"
