#!/usr/bin/env bash
# Prova di compatta.sh: stdin JSON del hook → JSON atteso. Esce 1 al primo caso sbagliato.
cd "$(dirname "$0")/../.." || exit 1
H=scripts/agent/compatta.sh; fail=0
run() { jq -nc --arg c "$1" '{tool_input:{command:$c}}' | $H | jq -r '.hookSpecificOutput.updatedInput.command // empty'; }
ok()   { [ -n "$(run "$1")" ] && echo "ok   riscritto: $1" || { echo "FAIL non riscritto: $1"; fail=1; }; }
keep() { [ -z "$(run "$1")" ] && echo "ok   intatto:   $1" || { echo "FAIL riscritto:     $1"; fail=1; }; }
ok 'git status'
ok 'git log'
ok 'git log --merges docs'
ok 'git log --author=Gabry -Sfoo'
keep 'git status -s'
keep 'git status docs'
keep 'git log -p'
keep 'git log --stat'
keep 'git log -n 5'
keep 'git log -5'
keep 'git log --oneline'
keep "git log --format=%H"
keep 'git log | head'
keep 'git log && ls'
keep 'KOSMOS_FULL=1 git log'
keep 'git show HEAD'
keep 'git blame README.md'
keep 'git diff'
keep 'git diff -U1'
keep 'rg foo'
keep 'cat CLAUDE.md'
keep 'git log --grep="a b"'
# stesso contenuto: ogni hash e soggetto dell'originale compare nel compattato (stessi commit, stesso ordine)
orig=$(git log -n 30 | awk '/^commit /{h=substr($2,1,7)} /^    /&&!s[h]{s[h]=1; sub(/^    /,""); print h" "$0}')
new=$(bash -c "$(run 'git log')" | grep -v '^…')
[ "$orig" = "$new" ] && echo "ok   log: 30 hash+soggetti identici" || { echo "FAIL log: hash/soggetti diversi"; diff <(echo "$orig") <(echo "$new") | head; fail=1; }
tail=$(bash -c "$(run 'git log')" | tail -1)
[[ "$tail" == …* ]] && echo "ok   riga di coda presente" || { echo "FAIL manca la riga di coda"; fail=1; }
exp=$(git status | wc -l); st=$(bash -c "$(run 'git status')")
grep -q '^## ' <<<"$st" && echo "ok   status -sb ha la riga di ramo" || { echo "FAIL status"; fail=1; }
exit $fail
