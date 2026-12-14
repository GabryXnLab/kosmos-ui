# AD-01: mappa di adozione (2026-11-24)

Cosa succede alle app passando al Kosmos locale (main, 2.0.0-alpha.1, commit 3e39131) e a gpui-kit `=0.11.0`.
Misura con `cargo check`, sola lettura sui checkout (worktree `ad01` in ciascuna app, tolte a fine misura).

## Sintesi

| App | Errori | Meccanici (regola già in MIGRAZIONE-2 / S-02) | Da progettare |
|---|---|---|---|
| Athena (`athena-desktop`, Kosmos v1.10.2, gpui-kit 0.7.0) | 35 | 35 | 0 |
| Riftgate `desktop-native` (Kosmos v0.20.0, gpui-kit 0.7) | 108 | 107 | 1 (`keystroke_text_for`, ora documentato) |

Limite: `cargo check` si ferma alla fase di tipi; borrow checker e lint dopo i tipi compaiono solo quando questi sono a posto.
Il conteggio è un minimo, da rimisurare dopo le correzioni.

## Athena (35 errori, 14 file)

- Per codice: E0061 35.
- Per cartella: `graph/` 23 (view.rs 10, workspace/area3d/bar.rs 4, workspace/bar.rs 3, sim_bar 2, view_bar 2, gizmo 1, section 1), `screens/` 12 (study/message_actions 3, vault/header 2, study/scene_block 2, study/studio_panel 2, vault/left 1, study/canvas/sim_area 1, subjects/card 1).
- Tutti sono `IconButton::new(id, icona).tooltip(t)` (32) o `MessageAction::new(..).tooltip(t)` (3): riga P-04a. Una regex (in MIGRAZIONE-2, «AD-01») li trasforma tutti e 35, verificata sulle righe del log (non applicata né compilata).
- Avvisi, non errori: `on_scroll_wheel` 4, `ScrollWheelEvent` 8.
- Nessuna rottura gpui-kit 0.7 → 0.11 tocca Athena nel check dei tipi, né `Controls { .. }` (P-04a).
- Quota meccanica: 100 %.

Riproduzione (la patch di `collega.sh` non basta: Kosmos 2.0.0-alpha.1 è una prerelease e la dipendenza git senza versione `*` non la accetta, la patch resta inutilizzata e il lock chiede due gpui-pre; nella worktree si è messo il path diretto):

```bash
git -C ~/repos/athena worktree add .claude/worktrees/ad01 -b wt/ad01
cd ~/repos/athena/.claude/worktrees/ad01
sed -i 's|^gpui-kit = { version = "=0.7.0"|gpui-kit = { version = "=0.11.0"|; s|^kosmos = { git = .*|kosmos = { path = "~/repos/kosmos/crates/kosmos" }|' Cargo.toml
cp ../../../.cargo/config.toml .cargo/config.toml   # target-dir = ~/repos/athena/target
~/repos/athena/scripts/agent/bin/cargo check -p athena-desktop --message-format=short 2>&1 | tee /tmp/ad01-athena-check.log
python3 -I conta.py /tmp/ad01-athena-check.log   # lo script di conteggio: sotto
```

Durata: 3-4 minuti a target calda (condivisa). Un solo shim: lo shim della worktree dentro quello di Athena si blocca sul lock.

## Riftgate desktop-native (108 errori, 27 file)

- Per codice: E0061 104, E0277 3, E0639 1.
- Per file: terminal/mod.rs 11, hosts/inspector.rs 9, hosts/mod.rs 9, recordings/mod.rs 9, files/mod.rs 8, terminal/view.rs 8, terminal/quick_panel.rs 7, components/mod.rs 5, files/panes.rs 5, terminal/tree_panel.rs 4, dashboard/widgets.rs 4, hosts/table.rs 4, altri 25 in 15 file (≤ 3 ciascuno). Per cartella: `screens/terminal` 38, `screens/hosts` 24, `screens/files` 15, `screens/recordings` 9, `screens/components` 5, `screens/dashboard` 4, resto 13.
- Classificazione:
  - 98 `IconButton::new("k", icona)` senza `.tooltip` sul pulsante: il suggerimento sta nel `div` che lo avvolge, e il testo diventa il nuovo terzo argomento (riga P-04a «senza tooltip prima: dare un'etichetta»). Meccanico guidato, non cieco.
  - 1 `menu_dropdown` a 3 argomenti (`inspector.rs:132`, riga P-04c-B) e 3 E0277 sullo stesso sito (`Anchor` finisce nel posto del nome): spariscono con il fix.
  - 4 `Modifiers::secondary()` senza `cx` (riga S-02; `terminal/view.rs` 3, `ds/net/graph_view.rs` 1).
  - 1 `ThemeColor { .. }` letterale (E0639, riga S-02; `theme.rs:251`).
  - 1 `window.keystroke_text_for(azione)` senza `cx` (`app/palette.rs:108`): gpui-pre 0.3.14, non era in S-02; aggiunto a MIGRAZIONE-2.
- Rotture Kosmos v0.20.0 → v1.10.2 distinguibili: nessuna. Tutti gli errori hanno la voce in MIGRAZIONE-2 o S-02 (v2 e gpui-kit 0.11); non esiste un MIGRAZIONE per la 1.x e nessun errore ne indica una.
- Avvisi: `on_scroll_wheel` 7, `ScrollWheelEvent` 6.
- Quota meccanica: 107/108 prima delle regole aggiunte da AD-01 (99 %), 108/108 dopo.

Riproduzione: il blocco `[patch]` nel `.cargo/config.toml` della radice della worktree non basta, per la stessa ragione della prerelease; serve il path diretto nella riga `kosmos = ` di `desktop-native/Cargo.toml`.

```bash
git -C ~/repos/Riftgate worktree add .claude/worktrees/ad01 -b wt/ad01   # o scripts/agent/worktree.sh ad01
cd ~/repos/Riftgate/.claude/worktrees/ad01/desktop-native
sed -i 's|^gpui-kit = { version = "0.7"|gpui-kit = { version = "=0.11.0"|; s|^kosmos = { git = .*|kosmos = { path = "~/repos/kosmos/crates/kosmos" }|' Cargo.toml
cargo check --message-format=short 2>&1 | tee /tmp/ad01-riftgate-check.log   # target condivisa da .cargo/config.toml della worktree
```

Durata: ~4-5 minuti.

## Conteggio

`/tmp/ad01/conta.py <log> [prefisso-da-togliere] [x]` (regex su `file:riga:col: error[E…]`, per codice, cartella, file, messaggio; con un terzo argomento elenca ogni sito). Copia in `scripts/` se serve riusarlo: non fatto, la voce chiede solo documentazione.

## Costo e stato

- Disco `/`: prima 296 G usati, 91 G liberi; dopo la pulizia 303 G, 84 G (la target condivisa di Athena e di Riftgate ha compilato per Kosmos 2 e gpui-kit 0.11: +7 G circa, si rigenera con `target-janitor.sh`/`pulisci-target.sh` se serve spazio).
- `git status` delle app dopo: identico a prima (Athena `?? .claude/collaudi/` e `?? home/`, Riftgate pulito). Worktree `ad01` e rami `wt/ad01` rimossi in entrambe (`worktree remove --force`: contenevano solo le modifiche di misura a Cargo.toml e Cargo.lock).
- Non provato: nessuna correzione applicata, la regex e le sostituzioni guidate sono verificate sulle righe, non sulla compilazione; le dimensioni dell'errore dopo i fix sono una stima minima.

# AD-05: collaudo d'adozione (2026-11-25, tag v2.0.0-alpha.4)

Le catture stanno in `~/.claude/jobs/ca243d51/tmp/ad05/`: sono temporanee, i percorsi servono solo come traccia. Sono fatte con `scripts/scatta.sh --app` e dati demo, a 1280 px.

| App | Schermata | Tema | Esito | Differenze col prima |
|---|---|---|---|---|
| Athena | today | scuro, chiaro | ok | struttura uguale a `docs/fedelta/athena-v2/` (1440 px, 13/11); cambiano solo i dati |
| Athena | subjects (Materie) | scuro, chiaro | ok; «+ Fonte» arriva al bordo della card | struttura uguale |
| Athena | study | scuro, chiaro | difforme lieve: titoli delle fonti tagliati a metà parola, barra azioni fuori a destra | **difetti di Kosmos**: `CheckRow` (`check_list.rs:188`, `line_clamp(2)` senza ellissi) e `MessageActions` (`message_actions.rs:88-106`, riga senza a capo); corretti nel ramo wt/ad05 |
| Athena | settings | scuro, chiaro | ok | — |
| Riftgate | Host master-detail | mono | ok; c'è il dialogo di primo avvio sopra la lista | nessuna cattura precedente |
| Riftgate | Mono2 gallery | mono | ok | nessuna cattura precedente |
| Riftgate | MikroTik, modifica DNS | mono | ok | nessuna cattura precedente |
| Riftgate | Flotte, Iris, Impostazioni | — | non verificabile: nessuna variabile sceglie la route (`root.rs` apre Host) | — |

**KPI** (riga «chiusura F1 (alpha.4)» in `docs/MISURE.md`): px 0, 0/0 senza focus o ruolo, hover 0, catene di Athena 1299 (erano 1308).

**Uso**, finestra 24-25/11, contro la base di A-12 (Athena 23/11). Per Athena: rg 47 (erano 289), sed 11 (98), api.sh 15 (0), E0599/E0425 0/0 (28/3), cargo falliti 2 su 24 (72 su 423). Riftgate: rg 10, api.sh 9, nessun errore di API. La differenza dalla base viene dal catalogo con `api.sh` e dalle firme rese stabili.

**Limiti**: le catture di Riftgate prima del bump non esistono (AD-03 non le aveva fatte), quindi per Riftgate il confronto è solo «nessun difetto visibile». Il vault di Athena non è nei nomi di `ATHENA_DEV_SCREEN` (board): al suo posto c'è subjects.
