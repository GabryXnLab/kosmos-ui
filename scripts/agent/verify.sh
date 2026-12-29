#!/usr/bin/env bash
# Verifica di Kosmos, output filtrato agli errori: clippy -D warnings e `tachys prova` (un binario d'integrazione, `it`,
# con le guardie tests/it/*_guard.rs e guard_*.rs). È il comando che i criteri di fine degli handoff nominano.
# --full: cargo nextest (tutti i test, senza riuso di esiti) più albero e AT-SPI.
#   scripts/agent/verify.sh [--full|--fast] [<base>]   (base: merge-base con main per i rami wt/*, altrimenti con origin/main)
# --fast (durante la voce): clippy invariato; test = lib + tutte le guardie + campione deterministico (~10%, seme = ramo o
# worktree) degli altri moduli di `it`, più quelli i cui file di tests/it/ sono nel diff; output di poche righe, log completo
# su file (ultima riga). A fine voce serve il verify intero.
# Senza --full salta tutto se il diff tocca solo documenti o script (Kosmos è un crate solo: o tutto o niente).
set -uo pipefail
cd "$(dirname "$0")/../.."
# I file tracciati sono pubblici: nessun dato personale o d'infrastruttura (scripts/pubblico.sh).
scripts/pubblico.sh || exit 1
full=0; fast=0
[ "${1:-}" = --full ] && { full=1; shift; }
[ "${1:-}" = --fast ] && { fast=1; shift; }
if [ -n "${1:-}" ]; then base=$1
# Ramo di worktree: il diff è dal main locale da cui è nato (con origin/main un commit non pushato rifà tutto: Athena ui-v2 s11).
elif [[ $(git branch --show-current) == wt/* ]] && git rev-parse -q --verify main >/dev/null; then base=$(git merge-base HEAD main)
elif git rev-parse -q --verify origin/main >/dev/null; then base=$(git merge-base HEAD origin/main)
else base=HEAD; fi
files=$( { git diff --name-only "$base" 2>/dev/null; git ls-files --others --exclude-standard; } | sort -u)
if [ $full = 0 ] && ! grep -qE '^(crates/|patches/|Cargo\.(toml|lock)$|rust-toolchain\.toml$)' <<<"$files"; then
  echo "✓ verify: nessun file del crate cambiato rispetto a ${base:0:10} (solo documenti/script)"; exit 0
fi
# Moduli coesi (CLAUDE.md §Convenzioni, metodo e non tetto): avviso, mai blocco, quando un .rs toccato oltre 500 righe (800 i test) cresce.
while read -r f; do
  [ -f "$f" ] || continue
  max=500; [[ $f == */tests/* ]] && max=800
  n=$(wc -l <"$f"); [ "$n" -le $max ] && continue
  was=$(git show "$base:$f" 2>/dev/null | wc -l); [ "$n" -le "$was" ] && continue
  echo "ℹ $f: $n righe (prima $was): se mescola più responsabilità, separale in moduli; se no, va bene"
done < <(grep -E '\.rs$' <<<"$files")
# Target condivisa: un mtime nuovo sui .rs toccati forza la ricompilazione invece di una rlib fresca di un altro ramo.
grep -E '^crates/.*\.rs$' <<<"$files" | while read -r f; do [ -f "$f" ] && touch "$f"; done

# Shim di Athena: lock di compilazione comune alla target condivisa, test eseguiti fuori lock (scripts/agent/filtra-output.sh).
export CARGO_TARGET_DIR=$("$(dirname "$0")/target.sh")
shim="$HOME/repos/athena/scripts/agent/bin/cargo"
cargo() { if [ -x "$shim" ]; then "$shim" "$@"; else command cargo "$@"; fi; }
rc=0
run() {
  local name=$1; shift
  local out; out=$("$@" 2>&1); local r=$?
  if [ $r = 0 ]; then echo "✓ $name"
  else rc=1; echo "✗ $name ($*)"
    # Se il filtro non trova nulla mostra la coda: mai un errore muto.
    local f; f=$(grep -E '^(error|warning)|^\s+--> |panicked|FAILED|^\s+FAIL |failures:|test result: FAILED|assertion' <<<"$out" | head -50)
    echo "${f:-$(tail -25 <<<"$out")}"
  fi
}
run clippy cargo clippy --all-targets --features examples --quiet -- -D warnings
if [ $fast = 1 ]; then
  seed=$(git branch --show-current); [ -n "$seed" ] || seed=$(basename "$PWD")
  log="${TMPDIR:-/tmp}/verify-fast-${seed//\//_}.log"; : >"$log"
  all=$(sed -nE 's/^mod ([a-z0-9_]+);.*/\1/p' crates/kosmos/tests/it/main.rs | sort -u)
  guards=$(grep -E '_guard$|^guard_' <<<"$all")
  mods=$(grep -vE '_guard$|^guard_' <<<"$all")
  n=$(wc -l <<<"$mods"); k=$(( (n + 9) / 10 ))
  pick=$( { while read -r m; do echo "$(printf %s "$seed:$m" | cksum | cut -d' ' -f1) $m"; done <<<"$mods" | sort -n | head -n "$k" | cut -d' ' -f2
            grep -E '^crates/kosmos/tests/it/' <<<"$files" | sed -E 's|.*/tests/it/([a-z0-9_]+)(\.rs\|/.*)|\1|' | grep -Fxf <(echo "$mods"); } | sort -u)
  filt=(); while read -r m; do [ -n "$m" ] && filt+=("$m::"); done <<<"$guards"$'\n'"$pick"
  p=0; f=0; ft=0
  for args in "--lib" "--test it -- ${filt[*]}"; do
    out=$(cargo test -j 4 --quiet $args 2>&1); r=$?
    { echo "=== cargo test $args"; echo "$out"; } >>"$log"
    [ $r = 0 ] || { rc=1; ft=1; }
    while read -r a b; do p=$((p+a)); f=$((f+b)); done < <(sed -nE 's/^test result: [A-Za-z]+\. ([0-9]+) passed; ([0-9]+) failed.*/\1 \2/p' <<<"$out")
  done
  if [ $ft = 0 ]; then echo "✓ test --fast: $p test eseguiti, $f falliti; campione ${k}/${n} moduli oltre alle guardie (seme $seed)"
  else echo "✗ test --fast: $p ok, $f falliti, campione ${k}/${n} (seme $seed)"; grep -E 'panicked|FAILED|^error' "$log" | head -30; fi
  echo "log completo: $log"
  [ $rc = 0 ] && echo "✓ verify --fast: ok (campione, non sostituisce il verify intero)" || echo "✗ verify --fast: errori sopra"
  exit $rc
fi
# -j 4: ogni binario di test/esempio linka con ~1 GB; 16 link insieme hanno mandato in swap la macchina (2026-11-12).
# tachys prova riesegue solo i test il cui binario o input è cambiato (e lancia `tachys controlla`). In una worktree con
# la target condivisa userebbe <worktree>/target, cioè una build intera da ~5 GB: lì, e dove tachys manca, cargo test.
if [ $full = 1 ]; then run test cargo nextest run --workspace --build-jobs 4
elif command -v tachys >/dev/null && [ "$CARGO_TARGET_DIR" = "$PWD/target" ]; then run test tachys prova
else run test cargo test -j 4 --quiet; fi
# Le feature di kosmos-shell che vogliono la copia patchata (patches/README.md): i passi sopra non le compilano.
# Il patch da riga di comando riscrive Cargo.lock, che poi torna com'era.
patched() {
  local lock; lock=$(mktemp); cp Cargo.lock "$lock"
  cargo "$1" -j 4 -p kosmos-shell --features session-lock,raw-touch,text-content,movable \
    --config 'patch.crates-io.gpui_platform_linux.path="patches/gpui_platform_linux"' "${@:2}"
  local r=$?; cp "$lock" Cargo.lock; rm "$lock"; return $r
}
run 'clippy shell patchata' patched clippy --all-targets --quiet -- -D warnings
run 'test shell patchata' patched test --quiet --test esterni
# Solo --full (~95 s di albero + 6 s di AT-SPI): ogni pagina della vetrina in athena e mono, nodi con ruolo e nome, e l'albero AccessKit vero (P-21).
if [ $full = 1 ]; then
  run albero scripts/albero.py
  run atspi  scripts/atspi.py
fi
[ $rc = 0 ] && echo "✓ verify: ok (clippy, test, guardie)" || echo "✗ verify: errori sopra"
exit $rc
