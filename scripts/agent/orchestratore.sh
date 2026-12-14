#!/usr/bin/env bash
# Apre dal vivo la sessione dell'orchestratore dell'autopilota di Kosmos (`claude attach`); fra due sessioni mostra il
# log e aspetta la successiva. Opzioni (--elenco, --n N, --no-aspetta): kit/orchestratore.sh della ricetta.
root=$(cd "$(dirname "$(readlink -f "$0")")/../.." && pwd -P)
exec "$HOME/.claude/skills/ottimizza-claude/kit/orchestratore.sh" "$root" "$HOME/.cache/kosmos-autopilota" "$@"
