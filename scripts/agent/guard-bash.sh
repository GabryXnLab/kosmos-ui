#!/usr/bin/env bash
# Hook PreToolUse su Bash: divieti di Kosmos (quelli comuni a tutta la macchina li dà l'hook globale
# guard-bash-comune.sh). Zero token quando non scatta; il motivo e l'alternativa tornano all'agente.
input="$(cat)"
cmd="$(jq -r '.tool_input.command // empty' <<<"$input")"
[ -z "$cmd" ] && exit 0
deny() {
  jq -n --arg r "⛔ guard-bash: $1" '{hookSpecificOutput:{hookEventName:"PreToolUse",permissionDecision:"deny",permissionDecisionReason:$r}}'
  exit 0
}
bare="$(python3 ~/.claude/skills/ottimizza-claude/kit/strip-shell-text.py <<<"$cmd" 2>/dev/null || printf '%s' "$cmd")"

# Un subagente che ha perso il cwd e si "ripara" con reset --hard sul checkout principale cancella il lavoro degli altri
# (Athena, sessione d56e1ada).
aid="$(jq -r '.agent_id // empty' <<<"$input")"
if [ -n "$aid" ] && grep -qE 'git[[:space:]]+(-C[[:space:]]+[^[:space:]]+[[:space:]]+)?reset[[:space:]]+.*--hard' <<<"$bare" &&
   [[ "$(git rev-parse --show-toplevel 2>/dev/null)" != */.claude/worktrees/* ]]; then
  deny "reset --hard sul repo principale da un subagente: fermati e riporta al principale cosa è finito sul main."
fi

# Formattatori su file interi: diff illeggibili (CLAUDE.md §Convenzioni).
grep -qE '(cargo[[:space:]]+fmt|rustfmt[[:space:]])' <<<"$bare" &&
  deny "niente formattatori su file interi (CLAUDE.md §Convenzioni): lo stile è quello del file che modifichi."

# Build e test senza timeout: il Bash chiude a 120 s e sposta il comando in background, poi seguono attese e rilanci
# (Riftgate, 2026-10-10: 16 spostamenti su 16 subagenti).
if grep -qE '(^|[;&|(])[[:space:]]*([A-Za-z_]+=[^[:space:]]+[[:space:]]+)*(time[[:space:]]+)?cargo[[:space:]]+(\+[a-z0-9.-]+[[:space:]]+)?(build|test|check|clippy|run|bench|nextest)\b|(^|[;&|(])[[:space:]]*tachys[[:space:]]+prova\b|(^|[;&|(])[[:space:]]*([A-Za-z_]+=[^[:space:]]+[[:space:]]+)*(\./)?scripts/(agent/verify|scatta)\.sh' <<<"$bare" &&
   ! grep -qE '(^|[;&|(][[:space:]]*)timeout[[:space:]]+[0-9]' <<<"$bare"; then
  t="$(jq -r '.tool_input.timeout // 0' <<<"$input")"
  bg="$(jq -r '.tool_input.run_in_background // false' <<<"$input")"
  [ "$bg" != true ] && [ "$t" -lt 300000 ] &&
    deny "cargo, tachys prova, verify.sh o scatta.sh senza timeout adeguato: rilancia lo stesso comando col parametro timeout: 600000 del Bash, in primo piano."
fi

# Una target nuova pesa decine di GB e ricompila gpui: solo quella di Kosmos, di Athena (worktree vecchie) o quella propria di
# Riftgate desktop-native per i bump e le catture dell'app (senza, la build va nella target di Athena ereditata: 14 GB, 2026-11-25).
grep -qE 'CARGO_TARGET_DIR=' <<<"$bare" && ! grep -qE 'CARGO_TARGET_DIR='"$HOME"'/repos/(kosmos|athena|Riftgate/desktop-native)/target([[:space:]/]|$)' <<<"$bare" &&
  deny "niente target cargo nuove: il disco è stretto, si usa ~/repos/kosmos/target (già in .cargo/config.toml; lo ricava scripts/agent/target.sh)."
exit 0
