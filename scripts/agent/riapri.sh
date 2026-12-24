#!/usr/bin/env bash
# Da cron: riporta a «continua» gli handoff di Kosmos in «attesa» quando ciò che aspettano è arrivato (modello: tachys riapri-leve.sh).
#   f3-agenti    motivo KS3-24   voce chiusa in Athena, oppure quell'handoff concluso o cancellato
#   scena-3d     motivo B-04     gpui-kit 1.x su origin/main (nella worktree della corsia 3D)
#   f4-chiusura  motivo S3       le righe S3 e F3 di docs/PIANO.md sono «**fatta**»
# Con l'albero sporco o su un altro ramo non fa nulla: riprova al giro dopo.
set -u
R=${REPO:-$HOME/repos/kosmos}
A=${ATHENA:-$HOME/repos/athena}/handoff/kosmos-2
S=$HOME/.claude/skills/ottimizza-claude/kit/stato.py
riapri() {  # cartella ramo handoff parola-del-motivo test testo
  cd "$1" 2>/dev/null && [ -d "handoff/$3" ] || return 0
  [ "$(python3 "$S" stato "handoff/$3")" = attesa ] && grep -q "\"motivo\": *\"[^\"]*$4" "handoff/$3/stato.json" || return 0
  "$5" || return 0
  [ "$(git branch --show-current)" = "$2" ] && [ -z "$(git status --porcelain --untracked-files=no)" ] || return 0
  python3 "$S" riapri "handoff/$3" "$6 (timer)" && git commit -qm "handoff $3: riparte, $6 (timer)" -- "handoff/$3" ||
    git checkout -q -- "handoff/$3"   # indice occupato da una sessione: si torna indietro e si riprova al giro dopo
}
athena() {
  [ -e "$A/voci.json" ] || return 0
  [ "$(python3 "$S" stato "$A")" != fatto ] || return 0
  python3 -c 'import json,sys; sys.exit(not any(v["id"]=="KS3-24" and v["passes"] for v in json.load(open(sys.argv[1]))))' "$A/voci.json"
}
base() { git fetch -q origin main && git show origin/main:Cargo.toml | grep -q '^gpui-kit = .*"=1\.'; }
fasi() { for f in S3 F3; do grep -q "^| $f .*\*\*fatta\*\*" docs/PIANO.md || return 1; done; }
riapri "$R" main f3-agenti KS3-24 athena "KS3-24 di Athena chiusa"
riapri "$R/.claude/worktrees/scena-3d" wt/scena-3d scena-3d B-04 base "B-04 è su main"
riapri "$R" main f4-chiusura S3 fasi "S3 e F3 fatte"
exit 0
