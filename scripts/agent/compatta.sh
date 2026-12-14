#!/usr/bin/env bash
# Hook PreToolUse su Bash: riscrive SOLO letture git semplici (senza pipe, redirect, &&, virgolette) in forma compatta,
# senza perdere hash, soggetti, file o righe di diff. Misure e regole scartate: docs/MISURE.md §OPT-3 e OPT-4.
#   git log            → git log --format='%h %s' -n 31 …, tagliato a 30 con una riga di coda che dice come avere tutto
#   git status         → git status -sb
# Bypass: prefisso `KOSMOS_FULL=1 ` nel comando, o qualunque flag fuori dalla lista sicura (-p, --stat, --format, -n, …).
# git diff, git show, git blame, rg, cat, sed, ls, find: mai toccati (misure: -U1 solo -15%, nessuna perdita utile altrove).
input="$(cat)"
cmd="$(jq -r '.tool_input.command // empty' <<<"$input")"
cmd="${cmd#"${cmd%%[![:space:]]*}"}"; cmd="${cmd%"${cmd##*[![:space:]]}"}"
[ -z "$cmd" ] && exit 0
# solo comandi semplici: qualunque metacarattere della shell, virgoletta o a capo lascia il comando com'è
case "$cmd" in *[\|\;\&\<\>\$\`\(\)\"\'\\\*\?\{\}\!]* | *$'\n'*) exit 0 ;; esac
read -ra w <<<"$cmd"
[ "${w[0]}" = git ] || exit 0
emit() {
  jq -c --arg c "$1" --arg r "$2" '{hookSpecificOutput:{hookEventName:"PreToolUse",permissionDecision:"allow",
    permissionDecisionReason:$r,updatedInput:(.tool_input|.command=$c)}}' <<<"$input"
  exit 0
}
case "${w[1]}" in
  status)
    [ "${#w[@]}" -eq 2 ] && emit "git status -sb" "git status compatto (scripts/agent/compatta.sh; KOSMOS_FULL=1 per l'originale)"
    ;;
  log)
    rest=("${w[@]:2}")
    for a in "${rest[@]}"; do
      case "$a" in
        --all|--merges|--no-merges|--first-parent|--follow|--author=*|--since=*|--until=*|--grep=*|-S?*|--) ;;
        -*) exit 0 ;;   # -p, --stat, --format, --oneline, -n, -3, --graph… : l'utente ha scelto la forma
      esac
    done
    new="git log --format='%h %s' -n 31 ${rest[*]} | awk 'NR<=30{print} NR==31{print \"… più vecchi omessi (limite 30): KOSMOS_FULL=1 git log ${rest[*]} (o -n N)\"}'"
    emit "$new" "git log compatto (scripts/agent/compatta.sh; KOSMOS_FULL=1 per l'originale)"
    ;;
esac
exit 0
