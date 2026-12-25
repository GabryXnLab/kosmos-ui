# CLAUDE.md — Kosmos

## Cos'è

Design system e componenti **GPUI** comuni a tutte le app desktop del proprietario: Athena, Riftgate
desktop-native, Iris (`iris-desktop`, F33, e le sue viste in Riftgate), app future. Stessi componenti, stesso movimento, stessa qualità;
ogni app dà il suo **tema** (token di colore, forma, movimento, font). Nato il 2026-11-09 dall'anteprima di
Athena approvata dal proprietario (https://claude.ai/artifact/MRDzgLM1b9R1ATj6cm3Lgs, «moderna e professionale»):
quella è il riferimento visivo, il preset `athena` ne riporta i valori esatti.

## Stack

Rust 2024, solo **cargo**. `gpui-kit` a versione **esatta** (`=1.1.0` con la GPUI ufficiale 0.3.0 dal 2026-12-24, B-04; un'app su un tag precedente ha tipi diversi e non combacia: sale insieme a Kosmos e a Rust 1.100, `docs/MIGRAZIONE-2.md`), icone Lucide di `gpui-kit-assets`, font Geist/Geist Mono (li registra l'app).

**I file tracciati sono pubblici** (README in inglese, `LICENSE-*`): niente nomi di macchine, dominio, IP, percorsi di home o nomi di account; usa `$HOME`, `~` o un file ignorato (`.cargo/config.toml`). `scripts/pubblico.sh` lo controlla ed è la prima riga di `verify.sh`.

**Anche Windows** (requisito del proprietario, 2026-12-23): oggi **compila**, non è provato su Windows vero; stato e prove in
`docs/WINDOWS.md`. Negli script Python i percorsi generati usano `/` e le scritture LF.

## Cosa leggere

| Area | Dove |
|---|---|
| componenti pubblici, firme, esempi compilati (`examples/catalogo.rs`) | `docs/CATALOGO.md`: **leggilo prima di scrivere UI** |
| ogni simbolo pubblico in una riga, firme e metodi per famiglia, icone, `llms.txt` | `docs/catalogo/INDICE.md` (generato da `scripts/catalogo.py`; il test `catalogo_guard` fallisce se è indietro: rigenera e committa); versioni in `CHANGELOG.md` |
| schemi di schermata (guscio, pagina-dashboard, master-detail, banco-strumenti, vista-dati, impostazioni, stati) | `docs/ricette/`; **una schermata nuova parte dallo scheletro** (`scripts/nuova-schermata.sh <ricetta> <app> <nome>`, file in `crates/kosmos/examples/scheletri/`, la ricetta ne include il codice e un test fallisce se divergono). In testa `use kosmos::prelude::*;`; layout con le primitive `Row`/`Stack`/`Cluster`/`Inset`/`Spacer`/`Frame`, non con `div()`; l'app lancia `kosmos::guard::Guard` sulle sue viste (cricchetto) |
| piano v3 (direttive, traguardi per asse, fasi F2 → F5 → F6 → F7 → F8 → F4 con `scena-3d` in parallelo, adozione nelle app) | `docs/PIANO.md`; evidenze e matrice dei concorrenti in `docs/analisi-2026-12-23/` (indice: README) |
| ricognizione di progetti GPUI altrui (gpui-kit, Zed `ui`/`picker`, gpui): schede, proposte, licenze | skill `ricognizione`; esiti in `docs/ricognizioni/<nome>/` (`PROPOSTE.md`, `MISURA.md`); fonti GPL solo clean-room (`barriera.py`, `somiglianza.py`); `scripts/ricognizione/vigila.sh` → `docs/ricognizioni/DELTA.md` (cron mensile) |
| decisione sul renderer (A `kosmos::fx` per lo statico, B solo upstream/GPUI Fast, C riferimento) | `docs/RENDERER.md` |
| valori di stile (Palette, Shape, Motion, Elevation, Fonts) | `crates/kosmos/src/tokens.rs`; preset in `src/presets/` (athena, riftgate_mono) con test di contrasto |
| tutti i componenti con i due preset | `cargo run --features examples --example vetrina` (`KOSMOS_THEME=mono`, `KOSMOS_LIGHT=1`, `KOSMOS_SMOKE_SECS=n`) |

`component_colors.rs` assegna i 140 colori di gpui-component dai token, campo per campo (`ThemeColor` è `#[non_exhaustive]` da 0.9; un test fallisce se ne manca uno). Il test `tests/it/style_guard.rs` vieta `rgb(`, `rgba(`,
`hsla(` e `Duration::from_millis(` fuori da `tokens.rs`, `tokens_tests.rs` e `presets/`.

## Comandi

```bash
tachys prova                    # suite intera: riesegue solo ciò che è cambiato (tachys.toml); in una worktree usare cargo test -j 4
cargo test -j 4 --test it <filtro>   # test mirati; su build-server col timeout 600000 del Bash; target propria. -j 4: ogni binario di
                                # test/esempio linka con ~1 GB, 16 link insieme hanno mandato in swap la macchina (2026-11-12, load 270, iowait 88%)
cargo clippy --all-targets --features examples -- -D warnings   # gli esempi si compilano solo con --features examples (`pagina`: --features pagina)
scripts/api.sh [Simbolo|famiglia]   # firme pub, doc e un esempio dal sorgente in ≤ 60 righe (senza argomenti: le famiglie); al posto dei rg esplorativi
python3 scripts/catalogo.py [--controlla|--changelog]   # rigenera docs/catalogo/ e llms.txt dopo un cambio di API pubblica o di doc `///`; --changelog al rilascio
scripts/scatta.sh <esempio> [--tema mono] [--chiaro] [--larghezza N] [VAR=v …] -o <png>   # cattura Xvfb, < 10 s a build calda
scripts/fedelta.py docs/anteprima.html#oggi <cattura.png> -o <tavola.png> [--chiaro]   # tavola mockup | GPUI | differenze, % pixel diversi
scripts/regressione.sh --app ~/repos/athena:athena-desktop --schermate subjects,study,settings --etichetta prima [--contro <altra>]   # schermate demo di un'app (C-02, C6): catture in ~/.cache/kosmos-regressione/<repo>-<pacchetto>/<etichetta>/, mai nei repo delle app; con --contro esce 1 su ogni pixel diverso. Altre app: nome:VAR=v;VAR2=w (Riftgate con CARGO_TARGET_DIR=<sua target> nel comando). Instabili (orologio): athena today, riftgate mono2, vedi l'intestazione di regressione-app.sh
scripts/regressione.sh [--aggiorna] [--pagine a,b] [--tema scuro,chiaro,mono] [--larghezza 1280,760]   # 38 pagine × 3 temi × 2 larghezze contro docs/baseline, esce 1 oltre la soglia; tavole delle cambiate in $TMPDIR/kosmos-regressione/tavole; --aggiorna dopo un cambio voluto
KOSMOS_TOKENS=/tmp/t.toml cargo run --features examples --example vetrina   # token a caldo: crea il file dal preset, poi lo rilegge a ogni modifica (<0,5 s); valore scelto → a mano nel .rs del preset
KOSMOS_REDUCED_MOTION=1 cargo run --features examples --example vetrina   # movimento ridotto: ogni transizione al valore finale (K-05)
KOSMOS_FORCE_STATE=hover|press|focus|disabled|drop KOSMOS_DENSITY=compatta|comoda cargo run --features examples --example vetrina   # stato forzato su ogni controllo (catture degli stati) e densità della scala Space
python3 scripts/albero.py [--tema athena,mono] [--pagine …]   # accessibilità sui dump dell'ispettore: nome, focus, bersaglio minimo; esce 1 sui difetti
python3 scripts/albero.py --app ~/repos/athena:athena-desktop --schermate subjects,study   # lo stesso sulle schermate demo di un'app (scatta.sh --albero; l'app chiama inspect::dump_on_env); difetti nel suo handoff
KOSMOS_FRAME_STATS=1 KOSMOS_MOTION_LOOP=1 KOSMOS_PAGE=Movimento KOSMOS_SMOKE_SECS=8 cargo run --release --features examples --example vetrina   # tempi CPU dei fotogrammi (docs/MISURE.md)
KOSMOS_TOKENS_DUMP=/tmp/t.toml cargo run --features examples --example vetrina   # scrive il preset corrente in TOML e chiude
scripts/tokens-web.py --out <cartella> [--preset mono | --toml <dump>]   # dal dump: kosmos-tokens.css (--k-*, chiaro/scuro) e kosmos-tokens.json (grafici) con rev e SHA-256 in testa, per le dashboard web (Iris); prova: python3 scripts/test_tokens_web.py
scripts/scatta.sh galleria KOSMOS_PAGE=elementi --albero <json> -o <png>   # albero dei controlli in JSON (id, rettangolo, ruolo, testo, stato) con la cattura: kosmos::inspect, limiti in CATALOGO §S-05
KOSMOS_PAGE=elementi cargo run --features examples --example galleria   # una sola pagina della vetrina (nome o indice) a finestra piena, senza rail
scripts/pagina.sh campi   # ciclo corto (~3 s a ogni modifica): compila solo quella pagina (modulo o titolo) come esempio `pagina`, poi `cargo run --features pagina --example pagina` o `scatta.sh pagina`
scripts/scatta.sh --app ~/repos/athena:athena-desktop ATHENA_DEV_DEMO=1 ATHENA_DEV_SCREEN=today -o <png>   # schermata di un'app con dati demo
scripts/kpi.py [--data AAAA-MM-GG] [--etichetta nota]   # misura i traguardi di docs/PIANO.md e aggiunge una riga a docs/MISURE.md §KPI
scripts/nuova-schermata.sh <ricetta> athena|riftgate|<radice-worktree> <nome>   # parte da uno scheletro di docs/ricette (examples/scheletri/): copia nelle schermate dell'app, rinomina il tipo, non sovrascrive, stampa i passi (mod, route, demo, `// DATI:`)
scripts/collega.sh ~/repos/athena [--da <kosmos>] [--scollega]   # l'app usa il Kosmos locale (path al posto della riga git in ogni suo Cargo.toml, anche in sottocartelle; originali e Cargo.lock salvati in <gitdir>/kosmos-collega e ripristinati) invece del tag git
```

Su build-server la target è propria (`~/repos/kosmos/target`, dal 2026-11-24: il lock comune con Athena fermava le
voci per minuti, un check 33 min). La indica il `.cargo/config.toml` locale (ignorato) e `scripts/agent/target.sh` la ricava
dalla radice git (le worktree vecchie puntano ancora a quella di Athena). Worktree dei subagenti in `.claude/worktrees/<n>` con lo stesso
`.cargo/config.toml` più `[profile.dev.package.kosmos] codegen-units = <n>` diverso. Non `[profile.dev] codegen-units`:
vale per tutte le dipendenze, gpui e gpui-component si ricompilano per worktree (misurato 2026-11-10: disco da 22 GB a 0
in un'ora).

Con la target condivisa `target/debug/examples/vetrina` è sovrascritto dall'ultimo ramo che compila. Per collaudare:
`touch crates/kosmos/examples/<esempio>` e `cargo run --features examples --example <esempio>` dal checkout giusto, non il binario diretto.
Senza il `touch`, se il ramo è già compilato, `cargo run` esegue il binario dell'altro ramo (misurato 2026-11-09 con
`prova_esame` in due worktree: un collaudo intero sprecato).

## Fatto per una voce UI

1. Componente o pagina di vetrina nuovi creati da agy con `agy-ui costruisci` dentro Kosmos (o, se la voce era già fatta da Claude, nessuna revisione agy richiesta), con l'elenco dei componenti che usa.
2. Catture con `scripts/scatta.sh` nei due temi (e `--tema mono` se il componente vale per Riftgate), negli stati principali, a 1280 e 760 px.
3. Tavola di fedeltà con `scripts/fedelta.py <mockup.html#schermata> <cattura> -o docs/fedelta/<app>/<schermata>-<tema>.png`. La percentuale è un indizio: il verdetto viene dalla revisione e dall'occhio.
4. Correzioni di Claude coi token di Kosmos sulle differenze viste nella tavola e nelle catture, senza stili inventati; un elemento visivo nuovo e sostanziale torna ad agy (`costruisci --continua <id>`). Con la quota esaurita si annota e si prosegue.
5. «Si apre senza errori» non è fatto (Athena, sessione 9). Al collaudatore si dà l'attesa «come il mockup X».

## Note architetturali importanti

- **Centralizzazione** (proprietario, 2026-11-09): ogni componente o pattern UI generico nato o modificato in un'app
  si porta qui; le app tengono solo ciò che dipende dai loro dati. Un cambio qui si verifica con tutti i preset.
- **Obiettivo**: UI belle e complesse facili da costruire anche per Sonnet o DeepSeek. Tre livelli (token → componenti →
  moduli di schermata), default già belli, API senza manopole di stile, catalogo per agenti (`docs/PIANO.md` §Direttive).

- **Solo token nelle viste**: un componente non scrive colori, raggi, ombre o durate; li legge da `Kosmos::get(cx)`.
  Un'app cambia aspetto cambiando `Theme`, mai i componenti. Un test di guardia (voce K1) lo impone: un colore scritto in un componente romperebbe i temi delle altre app.
- **Il vincolo è Rust, non GPUI** (proprietario, 2026-11-23): «GPUI non lo fa» non chiude una voce. Per ogni limite del
  renderer (sfocatura di sfondo per elemento, gradienti radiali e conici, tracking, opacità di gruppo) la strada è
  decisa in `docs/RENDERER.md`: **A** `kosmos::fx` (effetti calcolati in Rust, anche vetro su sfondo noto) per tutto ciò
  che è statico, **B** solo via upstream e su GPUI Fast (nessun fork di `gpui-pre` in F2), **C** (Rune) come riferimento.
  Aperti con una strada in prova: sfocatura sotto gli overlay e opacità di gruppo (R-08). Intanto la profondità viene
  da superfici a livelli (`desk < bg < surface < raised < float`) e dalle ombre di `Palette::shadow`. Le query sul
  contenitore esistono (`container_query` nativo in GPUI; `Grid` e `Dashboard` usano la larghezza del contenitore).
- **Quattro fondamenta di F1, ognuna in un modulo con la sua guardia**: spaziatura solo da `Space` (passo fisso di 4 px,
  densità per preset; `style_guard` vieta `px(N)` e utility numeriche), colori di stato derivati da `Palette`, interazione
  (focus, anello, ruolo, etichetta, hover e pressione animati) solo da `components/interact` (`interact_guard`),
  presenza degli overlay con uscita animata (`presence_guard`). Un componente nuovo le usa, non le riscrive.
- **Angoli concentrici**: annidato = raggio del contenitore meno il margine (`Shape::inner`).
- **Testi per l'utente solo in `src/labels.rs`** (`Labels`, `set_labels`; guardia `tests/it/labels_guard.rs`): lessico neutro di default («elemento», non «strumento» o «materia»), italiano e inglese; l'app mette il suo lessico, mai un testo scritto nel componente. Audit e correzioni: `docs/GENERICITA.md`.
- **Componenti generici**: niente tipi di Athena o Riftgate qui; ciò che serve a una sola app resta nell'app.
- **Prestazioni**: tabelle e grafici virtualizzati, nessuna allocazione per fotogramma nei percorsi caldi (le app
  che li usano devono restare fluide); ogni ottimizzazione con la misura prima/dopo (stessa regola D32 di Athena).
- Il valore **ignoto** (non misurato) si disegna `fg3` con «—», mai zero né colore di stato (regola di Riftgate).

## Strumenti per gli agenti

Workflow degli agenti: ricetta `ottimizza-claude` rev. 2026-12-13.1 (`~/.claude/skills/ottimizza-claude/RICETTA.md`; §7 host remoti non applicabile: l'autopilota gira solo qui). Il cargo dello shim passa poi dal semaforo di compilazione di build-kit (`~/.local/bin/cargo` = `gx-cargo`, al più 3 insieme) e il link dal `gx-cc-lld` globale con lo slot di link (2): nessun override in `.cargo/config.toml`, non aggiungerlo.
Kosmos si sviluppa da qui (prima da sessioni aperte in Athena); l'autopilota modifica anche Athena e Riftgate (direttiva 2026-11-24), regole in `autopilota-nota.md` §APP; le regole dell'autopilota stanno in `scripts/agent/autopilota-nota.md`.

| Cosa | Dove |
|---|---|
| verifica (criterio di fine degli handoff) | `scripts/agent/verify.sh [--full]`: clippy `-D warnings` e `tachys prova` con le guardie (worktree: `cargo test -j 4`; `--full`: nextest, albero, AT-SPI); salta se il diff tocca solo documenti o script. `--fast` (durante la voce): clippy più lib, guardie e un campione deterministico (~10%) degli altri moduli del binario `it` (`tests/it/`), poche righe e log su file; il verify intero resta a fine voce |
| hook | `session-brief.sh` (avvio), `guard-bash.sh` e `filtra-output.sh` (ogni `cargo` passa dallo shim di Athena `~/repos/athena/scripts/agent/bin/cargo`: lock di compilazione della target, `-j 4` sui test), `stop-check.sh` (`cargo check` sui `.rs` toccati) |
| worktree dei subagenti | `scripts/agent/worktree.sh <n>` / `worktree-done.sh <n>` (codegen-units proprio solo per `kosmos`; la pulizia della target la fa `pulisci-target.sh` di Athena con `--target`) |
| subagenti | `.claude/agents/` (implementatore, correttore, integratore sonnet; collaudatore haiku con `scatta.sh` e `fedelta.py`); esploratore globale; brief comune `scripts/agent/brief-subagente.md` |
| continuità | skill `riprendi`, `chiudi-sessione`, `piano`; handoff in `handoff/<fase>/` (README, `voci.json`, `PROSSIMO.md`, `MAPPA.md`) dalle fasi di `docs/PIANO.md` |
| autopilota | `scripts/agent/autopilota.sh handoff/<fase> --tutte-le-fasi` in `tmux -L claude` (conf, nota e transizione accanto); dal vivo `orchestratore-kosmos` (`scripts/agent/orchestratore.sh`, `--elenco`, `--n N`); fermarlo: `touch .claude/autopilota.stop` |
| esecutori esterni | `antigravity` (`~/.claude/skills/antigravity/bin/agy-ui`, skill `antigravity`): **per ogni voce con componenti o pagine di vetrina nuove** (scelta del proprietario, commit d17f37d). Agy crea il componente o la pagina con `agy-ui costruisci` dentro Kosmos (`--componente` per un singolo componente; `mockup` solo per scegliere fra direzioni); Claude poi corregge errori, dati, logica e rifiniture riusando stili, token e componenti di agy (`DESIGN.md`), senza inventare stili, e controlla le catture Xvfb della vetrina (entrambi i temi, stati principali); un elemento visivo nuovo e sostanziale torna ad agy (`costruisci --continua <id>`). Non si chiedono revisioni ad agy su UI scritte da Claude. Se `agy-ui quota` dice esaurito, si annota nel handoff e si prosegue. `deepseek` (`ds lavora`) solo per compiti chiusi (test di componenti esistenti, rinomine, log): i componenti nuovi no. Ruoli: ricetta §5, Esecutori |

## Convenzioni

Codice e identificatori in inglese. Niente formattatori su file interi (diff illeggibili). `.rs` sotto 500 righe (test 800).
Errori con `thiserror`, niente `unwrap()` fuori dai test.

# Compact instructions

Conserva: handoff e voce in corso (id di `voci.json`), file modificati e commit della sessione, esito dell'ultimo
`scripts/agent/verify.sh`, catture e costruzioni `agy-ui` fatte o da recuperare, worktree aperte.
