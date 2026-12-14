#!/usr/bin/env bash
# Stampa la target di cargo della radice git corrente (worktree o principale): `target-dir` del suo
# .cargo/config.toml, altrimenti la target propria di Kosmos. Non si impone: le worktree vecchie puntano ancora a quella
# di Athena (2026-11-24: la target comune faceva perdere minuti sul lock, ora Kosmos ha la sua).
root=$(git -C "${1:-.}" rev-parse --show-toplevel 2>/dev/null || pwd)
t=$(sed -n 's/^target-dir *= *"\(.*\)"/\1/p' "$root/.cargo/config.toml" 2>/dev/null | head -1)
echo "${t:-$HOME/repos/kosmos/target}"
