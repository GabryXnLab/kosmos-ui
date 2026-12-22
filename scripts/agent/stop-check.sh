#!/usr/bin/env bash
# Hook Stop: se sono cambiati .rs/Cargo.toml dall'ultimo controllo, `cargo check --all-targets --features examples` con lo shim del lock
# della target condivisa con Athena; gli errori tornano a Claude (exit 2), che corregge prima di chiudere.
input=$(cat)
[ "$(jq -r '.stop_hook_active // false' <<<"$input")" = true ] && exit 0
cd "${CLAUDE_PROJECT_DIR:-.}" || exit 0
[ -f Cargo.toml ] || exit 0
changed=$( { git diff --name-only HEAD; git ls-files --others --exclude-standard; } 2>/dev/null | grep -E '\.rs$|Cargo\.toml$' | sort -u)
[ -z "$changed" ] && exit 0
mkdir -p .claude/.cache
state=$(for f in $changed; do [ -f "$f" ] && sha1sum "$f"; done | sha1sum | cut -d' ' -f1)
[ "$(cat .claude/.cache/check-state 2>/dev/null)" = "$state" ] && exit 0
echo "$state" > .claude/.cache/check-state
shim="$HOME/repos/athena/scripts/agent/bin/cargo"; [ -x "$shim" ] || shim=cargo
out=$(CARGO_TARGET_DIR=$("$(dirname "$0")/target.sh") timeout 180 "$shim" check --all-targets --features examples --quiet --message-format short 2>&1)
if [ $? -ne 0 ]; then
  errs=$(grep -E '^[^ ]+:[0-9]+:[0-9]+: error|^error' <<<"$out" | head -30)
  # Senza righe d'errore è il timeout dietro il lock della target (altri agenti che compilano), non il codice:
  # non si blocca e si ricontrolla al prossimo Stop (Athena 2026-11-12: due blocchi a vuoto con cargo check verde).
  [ -z "$errs" ] && { rm -f .claude/.cache/check-state; exit 0; }
  echo "cargo check trova errori nei file toccati (correggili prima di chiudere):" >&2
  echo "$errs" >&2
  exit 2
fi
exit 0
