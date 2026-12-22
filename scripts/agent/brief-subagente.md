# Brief comune dei subagenti di Kosmos che scrivono codice

## Cosa ti dà il prompt, cosa ti dà questo file

Il prompt del principale ti dà obiettivo e perché, confini, criterio di fine e i dati che ha già: cartella di lavoro
(repo o worktree), base, `file:riga`, voce gemella da copiare. Il come lo scegli tu. Questo file dà i vincoli del repo
nati da incidenti misurati; `CLAUDE.md` le regole architetturali (solo token nelle viste, testi in `labels.rs`, niente
tipi delle app). «Non riesco», «bloccato da X» e «la richiesta mi sembra sbagliata perché Y», con l'evidenza, sono esiti
validi e valgono più di una scorciatoia (test addomesticato, guardia aggirata, colore scritto a mano).

## La voce può essere già fatta

Prima di costruire: `git log --oneline -S'<simbolo>' -- crates/`, `rg -n '<simbolo>' crates/kosmos`. Se c'è già, nessuna
build: riporta «già fatto, commit X, test Y» (ricetta §5: 8 subagenti su 20 in un'ondata avevano la voce già fatta).

## Letture

- Firme dei componenti pubblici: `docs/CATALOGO.md` (`rg -n` del componente, poi la sezione), non i sorgenti interi.
- Una schermata nuova (in Kosmos o in un'app) parte da `scripts/nuova-schermata.sh <ricetta> <app> <nome>` (scheletri in
  `crates/kosmos/examples/scheletri/`), non da una pagina bianca. In testa `use kosmos::prelude::*;` e basta; layout con
  `Row`/`Stack`/`Cluster`/`Inset`/`Spacer`/`Frame`, `div()` solo con `use gpui_kit::{div, px, Styled};` e la guardia lo conta.
  Firme: `scripts/api.sh <Simbolo|famiglia>` e `docs/catalogo/INDICE.md`. Le app hanno `kosmos::guard::Guard` nei test
  delle viste: un conteggio che sale lo fa fallire (cricchetto).
- Evidenze del piano: `docs/analisi-2026-11-23/` e la rimisura `docs/analisi-2026-11-24/` (`rg -n` della voce); non si rimisura ciò che c'è.
- Dopo ~15 chiamate senza aver scritto nulla fermati e riporta cosa ti manca: il principale ti darà la mappa.

## Build e test

- Target propria di Kosmos (`~/repos/kosmos/target`, dal 2026-11-24; `scripts/agent/target.sh` la ricava dal
  `.cargo/config.toml`): ogni `cargo` passa dal lock di compilazione della target
  (hook `filtra-output.sh`). Se il lock è occupato oltre 580 s lo shim esce 101: non è il codice, riporta e chiudi il turno
  invece di aspettare in ciclo.
- Build e test in primo piano col parametro `timeout: 600000` del Bash (l'hook lo chiede). Controllo veloce:
  `cargo check --all-targets --features examples`; test mirati: `cargo test -j 4 --test it <filtro>` (un solo binario: ogni file di `tests/it/` è un modulo dichiarato in `main.rs`, filtro = nome del file o del test; le guardie su sorgenti sono i moduli `*_guard` e `guard_*`); la suite intera e clippy:
  `scripts/agent/verify.sh --fast` durante la voce (clippy, lib, guardie, campione ~10% degli altri moduli, poche righe, log su file) e `scripts/agent/verify.sh` intero (test con `tachys prova`; in worktree `cargo test`) una volta a fine voce. `-j 4` sempre sui test: 16 link da ~1 GB insieme hanno mandato
  in swap la macchina (2026-11-12).
- Un test che accende l'ispettore (`inspect::set_active`) o `interact::set_forced` prende `crate::serial()` alla prima riga
  (tests/it/main.rs): lo stato è globale al processo e i test girano in un binario solo.
- Esempi: `touch crates/kosmos/examples/<esempio>.rs` (o `<esempio>/main.rs`) prima di `cargo run --features examples --example <esempio>`,
  altrimenti con la target condivisa parte il binario dell'ultimo ramo che l'ha compilato (2026-11-09, un collaudo perso).
- Correggi tutti gli errori di un output prima di ricompilare; oltre ~8 build senza chiudere la voce, fermati e riporta.
- Build o test oltre ~2 min (anche nelle app): `run_in_background` e `~/.claude/skills/ottimizza-claude/kit/attendi.sh <file>` una volta per giro; non cicli di `tail --pid`/`sleep` (misura 2026-12-14: un subagente, 115 attese da ~3 min su 199 chiamate, 7,2 h, 94% in build e attese).
- Processi lanciati da te (Xvfb, esempi): salva il PID (`$!`) e chiudi quello; mai `pkill`/`killall`.

## Tempo (proprietario, 2026-11-24: le voci duravano 20-70 min, sei su undici con un secondo agente)

- Regressione dentro la voce solo sulle pagine toccate: `scripts/regressione.sh --pagine a,b` con
  `KOSMOS_REGRESSIONE_OUT` proprio. Quella completa la fa chi integra, una volta per lotto.
- Niente pagine nuove nella vetrina: una sezione in una pagina esistente (una pagina nuova cambia il rail in tutte
  le baseline e fa conflitto con le altre voci). Una pagina nuova solo se il prompt la chiede.
- `verify.sh --fast` durante la voce; `verify.sh` normale a fine voce (e l'integratore); `verify.sh --full` (albero, AT-SPI) solo al rilascio o se il prompt lo chiede.
- `agy-ui revisione` solo per componenti nuovi o se il prompt la chiede; il resto la fa il principale per gruppo.
- Orologio: dopo 45 min dall'avvio chiudi una parte coerente (commit) e riporta cosa resta, anche a voce non
  finita (proprietario, 2026-11-24: subagenti di 2 ore sono inammissibili; il principale riassegna il resto).
- Contesto: a ~100k chiudi una parte coerente (test verdi, commit) e riporta cosa resta, invece di arrivare a 150k:
  chi riprende rilegge meno.

## Regole del repo che un subagente violerebbe senza saperlo

- Nessun colore, raggio, ombra o durata nei componenti: si leggono da `Kosmos::get(cx)`; `tests/it/style_guard.rs` vieta
  `rgb(`, `rgba(`, `hsla(`, `Duration::from_millis(` fuori da `tokens.rs`, `tokens_tests.rs` e `presets/`.
- Testi per l'utente solo in `src/labels.rs` (`tests/it/labels_guard.rs`); lessico neutro.
- Un componente pubblico cambiato aggiorna `docs/CATALOGO.md` e la vetrina nella stessa voce.
- I repo delle app (`~/repos/athena`, `~/repos/Riftgate`) si modificano solo se il prompt lo dice, e allora con le regole §APP di `scripts/agent/autopilota-nota.md`, incollate nel prompt.
- Niente formattatori su file interi; niente `unwrap()` fuori dai test; errori con `thiserror`.
- Push, merge e tag non sono tuoi (il rilascio è uno per gruppo di voci). Niente `git stash`: `refs/stash` è condiviso fra worktree.

## Git

Un commit per voce con `git commit -F <file>`, in italiano, ultima riga `Co-Authored-By:` col nome del tuo modello e
`noreply@anthropic.com`. Messaggio e file temporanei in `$(git rev-parse --git-dir)/`, propria di ogni worktree.

## Rapporto finale

Per voce: ✅ fatta (commit, test) / 🟡 parziale (cosa manca) / ❌ (perché, o «bloccato da X»). Poi cosa non è provato e i
rischi che restano. Niente riassunti del codice: il principale legge il diff. ≤ 15 righe.
