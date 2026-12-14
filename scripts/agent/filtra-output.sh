#!/usr/bin/env bash
# Hook PreToolUse su Bash (cargo build|check|clippy|test|run|bench|nextest). La target è quella del .cargo/config.toml
# della radice git (target.sh), quindi il lock di compilazione è di quella target: si mette in PATH lo shim
# ~/repos/athena/scripts/agent/bin/cargo (flock solo sulla compilazione, pulizia della target sotto lock; vedi lì).
# Due build pesanti insieme sulla stessa target hanno mandato in swap la macchina (2026-11-12, load 270): il lock comune
# le mette in coda fra le sessioni che condividono la target. Sui test CARGO_BUILD_JOBS=4 quando il comando non dà -j
# (16 link da ~1 GB insieme, stesso incidente). Solo cargo test: output intero su file, a Claude errori e coda.
CARGO_RE='(^|[;&|(][[:space:]]*)(cargo|[A-Za-z_]+=[^[:space:]]+[[:space:]]+cargo)[[:space:]]+(\+[a-z0-9.-]+[[:space:]]+)?(build|check|clippy|test|run|bench|nextest)\b'
RUNNER_RE='(^|[;&|(][[:space:]]*)cargo (test|nextest)\b'
ERR_RE='^error|error\[|panicked|FAILED|failures:|assertion|left:|right:|test result:'
SHIM="$HOME/repos/athena/scripts/agent/bin"
TARGET=$("$(dirname "$0")/target.sh")
input="$(cat)"
cmd="$(jq -r '.tool_input.command // empty' <<<"$input")"
grep -qE "$CARGO_RE" <<<"$cmd" || exit 0
grep -qE 'filtra-output|--full-output|kosmos-shim' <<<"$cmd" && exit 0   # già avvolto, o chiesto intero
[ -x "$SHIM/cargo" ] || exit 0   # senza lo shim di Athena il comando resta com'è (lock interno di cargo)
pre="export PATH=$(printf '%q' "$SHIM"):\$PATH CARGO_TARGET_DIR=$TARGET"
grep -qE "$RUNNER_RE" <<<"$cmd" && ! grep -qE '(^|[[:space:]])(-j|--jobs)([[:space:]=]|[0-9])' <<<"$cmd" && pre="$pre CARGO_BUILD_JOBS=4"
wrap='bash -c "$KOSMOS_CMD"'
if grep -qE "$RUNNER_RE" <<<"$cmd"; then
  root="$(git -C "$(jq -r '.cwd // empty' <<<"$input")" rev-parse --show-toplevel 2>/dev/null || pwd)"
  log="$root/.claude/.cache/out-$(date +%s%N).log"
  new="$pre; export KOSMOS_CMD=$(printf '%q' "$cmd"); mkdir -p $(dirname $log); $wrap > $log 2>&1; rc=\$?; grep -nE '$ERR_RE' $log | head -60; echo '── coda:'; tail -15 $log; echo \"── output intero: $log (exit \$rc) # filtra-output\"; exit \$rc"
else
  new="$pre; export KOSMOS_CMD=$(printf '%q' "$cmd"); $wrap # kosmos-shim"
fi
jq -c --arg c "$new" '{hookSpecificOutput:{hookEventName:"PreToolUse",permissionDecision:"allow",
  permissionDecisionReason:"cargo con lo shim del lock della target (scripts/agent/filtra-output.sh)",updatedInput:(.tool_input|.command=$c)}}' <<<"$input"
