# F1 — architettura e contratti (piano di Fable, 2026-11-23)

Decisioni prese prima del codice. Una voce le esegue; se una misura ne smentisce una, la corregge **qui** nella stessa
voce, col numero, e lo dice nel rapporto. Le firme sono indicative: i vincoli (in grassetto) no.
Evidenze: `MAPPA.md` (parti K e S), `docs/analisi-2026-11-23/passive.md`, `docs/RENDERER.md`.

## Idea della fase: garantito per costruzione, non controllato sito per sito

Oggi ogni componente riscrive a mano clic, hover, disabilitato e (mai) focus e ruolo: 118 `.on_click(`, 33 `.hover(`
istantanei, 100 `opacity(0.`, 455 spaziature libere (92 `px(N)` e 363 utility numeriche). Correggerli uno per uno darebbe 118 siti da rifare al prossimo
componente. F1 fa il contrario: **quattro fondamenta da cui un componente non può uscire**, ciascuna con una guardia che
vieta la forma grezza fuori dal modulo che la possiede.

| Fondamenta | Modulo che la possiede | Forma grezza vietata altrove (guardia) | Voci |
|---|---|---|---|
| Spaziatura | `tokens/space.rs` | `px(<numero>)` e utility numeriche (`.gap_2()`, `.p_4()`) come spaziatura | P-02, P-02b |
| Colori di stato | `tokens/palette.rs` | `opacity(0.<n>)` letterale | P-03 |
| Interazione (clic, hover, pressione, focus, anello, ruolo, etichetta) | `components/interact/` | `.on_click(`, `.hover(`, `.cursor_pointer()`, `tab_index`, `.role(`, `aria_*` | P-04a/b/c, P-05, P-06, P-07 |
| Presenza (ingresso e uscita degli overlay) | `overlays/presence.rs` | `with_animation` e rimozione immediata negli overlay | P-08 |

Le guardie stanno in `crates/kosmos/tests/style_guard.rs` (gemello: i pattern `FORBIDDEN` alla riga 6) o in un file di
test accanto se supera le 800 righe. Durante la fase una guardia nasce **a cricchetto**: un elenco chiuso
`(file, occorrenze ammesse)` nel test, che fallisce se un numero sale **e** se un numero scende senza aggiornare
l'elenco. La voce che chiude l'ondata porta l'elenco a zero o alle sole eccezioni motivate (una riga di perché
ciascuna). `plot/` e `math_edit/` sono geometria di disegno: fuori dalla guardia di spaziatura, dentro le altre.

`scripts/kpi.py` misura oggi per file («file senza `tab_index`»): con le fondamenta la definizione cambia (un sito è a
posto se passa dal modulo che la possiede). La voce che introduce una fondamenta aggiorna la definizione in testa allo
script, rimisura la base con la definizione nuova e scrive le due cifre in `docs/MISURE.md` §KPI (nota datata).

## C1 — Scala di spaziatura (`Space`)

- **Griglia fissa di 4 px con mezzi passi, nomi numerici come le utility di GPUI** (decisione B del proprietario,
  2026-11-24, `PIANO-SCALA.md` §1.1; prima: 0,25 rem del body, D1 bis): `s0_5`=2, `s1`=4, `s1_5`=6, `s2`=8, `s2_5`=10,
  `s3`=12, `s3_5`=14, `s4`=16, `s5`=20, `s6`=24, `s8`=32, `s10`=40, `s12`=48 px in ogni tema, non legati a
  `type_scale.body.size`; solo `Theme::scaled(k)` (scala del testo dell'utente) li moltiplica. Motivo: il mockup approvato
  è in px interi e un passo deve valere lo stesso in Athena e Mono. `.gap_2()` → `.gap(sp.s2)` resta meccanico, ma non è
  più identico al pixel (le utility rem seguono il body). `page_pad` e `gutter` di `Shape` restano pixel del preset.
- Si legge come gli altri token (`let sp = Kosmos::get(cx).space;`), tipo `Pixels` come in `Shape` (il passaggio a `Px`
  di `kosmos-core` è R-02, non di questa fase). Nessun trait nuovo: `.gap(sp.s2)`, `.p(sp.s4)`, `.px(sp.s3)` sono API di
  GPUI. Entra in `dev_tokens.rs` (TOML a caldo) come gli altri.
- **Densità**: `Space::comfortable()` (i valori sopra) e `Space::compact()` (fino a `s2_5` uguale, da `s3` in su il
  passo precedente; monotòna e mai sopra la comoda, provata da un test). È un campo del preset, non una manopola dei
  componenti. Athena è comoda, **Riftgate Mono compatta** (PIANO-SCALA, lotto L0; da confermare dal proprietario sulle
  tavole): `KOSMOS_DENSITY=comoda|compatta` forza l'una o l'altra in vetrina e galleria.
- **Misure che non seguono la densità**: sei token di `Shape` (L0): `hairline` 1, `stroke` 2, `bar` 3 (spessori, non
  scalano), `icon_xs` 12, `icon_sm` 14, `control_h_xs` 24/22 (scalano col testo). Solo L0 li aggiunge.
- I 25 valori fuori griglia (1, 3, 5, 7, 9, 11, 13, 18): caso per caso, in quest'ordine: (1) è un filetto o un bordo →
  non è spaziatura, va col token di `Shape` o nell'elenco delle misure; (2) è un aggiustamento ottico accanto a un
  bordo o a un'icona → campo con nome in `Controls` (ce ne sono già: `kbd_pad_*`); (3) altrimenti si arrotonda al passo
  vicino, e la pagina che cambia entra nell'elenco delle differenze volute.
- **Guardia**: in `components/`, `modules/`, `panels/`, `overlays/`, `data/`, `instruments/` zero spaziature libere,
  senza eccezioni. Gli altri `px(<numero>)` (misure: `.size(px(`, `.h(px(`, `.w(px(`… MAPPA §K2) hanno l'elenco chiuso a
  cricchetto: non possono crescere. Portarli nei token è lavoro di P-15, non di P-02.

## C2 — Colori di stato derivati

- `Palette::hover_of(c, on)`, `press_of(c, on)`, `soft_of(c, on)`, `disabled_of(c, on)`: **restituiscono un colore
  opaco**, miscelando `c` verso `on` (il livello su cui l'elemento poggia) con `mix` (`tokens/mod.rs`). Le quantità
  stanno in un token per preset (`StateScale { hover, press, soft, disabled }`), non nei componenti.
- Perché opaco: il renderer non ha l'opacità di gruppo (`docs/RENDERER.md`, riga «Opacità di gruppo»). Un controllo
  disabilitato con `.opacity(0.45)` sull'elemento lascia vedere i figli sovrapposti uno attraverso l'altro; con i colori
  derivati lo stato fisso non ha bisogno del renderer. **Niente `.opacity(` di stato sull'elemento radice.**
- Test di contrasto in `presets/tests.rs` (gemello: righe 24-45): testo su `hover_of`/`press_of` del primario e
  dell'accento ≥ 4,5; testo disabilitato ≥ 3 sul suo fondo, o il valore di oggi se è più basso, scritto nel test come
  soglia da non peggiorare.
- Guardia: `opacity(0.` vietato fuori da `tokens/`, `presets/`, `component_colors.rs`; le animazioni che interpolano
  (`opacity(t)`) non sono letterali e restano.
- I pixel cambiano dove il fondo vero non è il livello assunto: ogni pagina cambiata va nell'elenco con la causa.

## C3 — Interazione: `components/interact/`

- **Poggia su `gpui-base`** (`gpui_kit::base`), che è senza stile e dà già focus, `tab_index`/`tab_stop`, ruolo,
  `aria_*`, attivazione da tastiera (MAPPA §S2, §S3): `Button` (GB/button.rs:23), `Checkbox`, `Switch` con
  `SwitchTrack`/`SwitchThumb`, `Toggle`, `Tab`/`Tabs`, `Radio`/`RadioGroup`, `Slider`. Kosmos passa lo stile dai token
  nella closure `.styles(..)`. Dove GB non ha un primitivo (riga di lista, carta, pillola, voce di rail) si usa il suo
  `Button` con il ruolo giusto (`RoleOverride`, GB/styled.rs:8). Gemello già in casa: `components/slider.rs`.
- **Un solo posto** dove compaiono `.on_click(`, `.hover(`, `.cursor_pointer()`, `track_focus`, `tab_index`, `.role(`,
  `aria_*`. Eccezioni chiuse e motivate nella guardia: i campi di testo (sono di `gpui-component`), i gestori del
  mouse di `plot/` e dei trascinamenti (`on_mouse_*`, `on_drag`: non sono clic).
- Ciò che la fondamenta **chiede** a ogni controllo, per tipo e non per disciplina:
  - un `ElementId` (chiude il limite «id assente» dell'ispettore, `docs/CATALOGO.md` §S-05);
  - un'**etichetta accessibile**: il testo visibile, o un argomento obbligatorio dove il testo non c'è (`IconButton`:
    oggi l'etichetta è il tooltip facoltativo). I testi impliciti («Chiudi», «Espandi») stanno in `Labels`;
  - ruolo e stato (`selected`, `checked`, `disabled`, `expanded`, valore).
- Ciò che la fondamenta **dà**, senza che il componente lo scriva:
  - livelli animati di hover e pressione (i `Tween` di `components/motion.rs:52,72`, interrompibili) passati alla
    closure di stile: nessun hover istantaneo è più scrivibile;
  - **anello di focus** dai token, solo per focus da tastiera, disegnato fuori dal layout (non sposta nulla), con
    raggio concentrico; il token `ring` del tema di GB si allinea in `sync_component_theme` (`theme.rs:91`);
  - disabilitato con i colori di C2, niente clic, fuori dall'ordine di tabulazione ma annunciato;
  - gli stessi dati all'ispettore (`inspect::Probe`: ruolo, testo, `focusable`, stato): **il dump di S-05 è l'oracolo**
    di focus e accessibilità su Xvfb, dove l'adapter AccessKit resta spento.
- **Stato forzato per il collaudo** (solo sviluppo, costo nullo da spento come `inspect::set_active`): un globale letto
  dalla fondamenta e `KOSMOS_FORCE_STATE=hover|press|focus|disabled` in `vetrina` e `galleria`. Serve a catturare e a
  far rivedere gli stati che la regressione a riposo non vede (residuo di S-02). Le catture di stato entrano in
  `docs/baseline/` solo per le pagine dei controlli (Stati, Elementi, Base, Campi, Navigazione) a 1280: ogni stato
  intero costerebbe 32 MB.
- **API pubbliche senza manopole in più.** Le firme dei componenti cambiano solo dove serve all'accessibilità
  (etichetta obbligatoria). Ogni rottura di firma si scrive subito in `docs/MIGRAZIONE-2.md` (vecchio → nuovo, una
  riga; il file nasce in P-04a e F4 lo completa).
- Ordine dentro la corsia: P-04a nucleo + `Button` e `IconButton` + pagina «Stati»; P-04b gli altri controlli sul
  gemello; P-04c tutti gli altri `.on_click(` della libreria; poi P-05 (gruppi con le frecce, trappole, ordine), P-06
  (ruoli di ciò che non è cliccabile, etichette, controllo dell'albero), P-07 (ciò che resta delle transizioni).

## C4 — Focus e tastiera

- Ordine di tabulazione = ordine del documento (`tab_index(0)` di GB); nessun indice positivo.
- **Un gruppo, una fermata**: schede, segmenti, chip, voci di rail, righe di lista, menu hanno una sola fermata di Tab
  e si percorrono con le frecce, Home e Fine. `Tabs` di GB lo fa già (GB/tabs.rs:371, :496): da lì viene il
  comportamento di `Tabs` e `Segmented`; per gli altri un helper unico in `components/interact/`, non uno per componente.
- Overlay: trappola (`FocusTrapContainer`, GB/focus_trap.rs:122) e **ritorno del focus** a chi ha aperto, per palette,
  popover, menu, dialog, sheet.
- Prova: test headless (`tests/navigation_keys.rs` è il gemello) che con Tab e Maiusc+Tab visita ogni controllo di una
  pagina campione nell'ordine atteso e torna al punto di partenza; trappola e ritorno per ogni overlay.

## C5 — Accessibilità

- Ruolo ed etichetta arrivano da C3 per tutto ciò che è cliccabile. P-06 aggiunge ciò che non lo è: titoli (livello),
  liste e tabelle (righe, colonne, intestazioni), stati vivi (toast e `Callout` come avviso), immagini e grafici
  (etichetta testuale), campi (etichetta collegata, errore).
- `scripts/albero.py`: legge i dump di `scatta.sh --albero` di ogni pagina della vetrina ed esce 1 se un nodo
  cliccabile non è `focusable`, non ha testo, o misura meno del bersaglio minimo del token. È il comando del criterio
  di fine, come `regressione.sh`.
- AccessKit vero: P-01 dice se esiste un modo di leggere l'albero in un test headless; se c'è, un test lo usa su una
  pagina campione. Un lettore di schermo vero (Orca) chiede una sessione grafica: è «non provato» finché non lo prova il
  proprietario o una voce su desktop-pc (README §Domande).

## C6 — Movimento

- Hover e pressione: da C3. Restano a P-07 la manopola dello `Switch` (posizione animata; GC usa `spring` di GB,
  GC/switch.rs:10), la transizione di ombra e livello, e il ritardo dei suggerimenti: **un solo token** per tooltip e
  hover card (oggi 500 ms fissi di GPUI contro 700 di `hover_open`); `TooltipDefaults` di GB è configurabile
  (GB/tooltip.rs:58).
- **Presenza** (`overlays/presence.rs`, sopra `Presence` di GB, GB/motion/presence.rs:28): l'overlay resta montato per
  la durata dell'uscita e poi si toglie; durate e curve da `Motion`; con movimento ridotto è immediata. L'uscita è
  breve (`fast`): senza opacità di gruppo la dissolvenza è per primitiva, e l'errore su ombre e figli sovrapposti si
  misura in R-09, non qui. Dialog e sheet oggi vengono da `gpui-component` con 0,25 s scritti nel suo sorgente: P-08
  li porta sui primitivi di GB (GB/dialog.rs:124, GB/sheet.rs:32) con lo stile di Kosmos, oppure dimostra con una
  misura che la durata di GC si può governare dai token.
- Toast: pausa in hover e uscita; `ToastManager` di GB ha già `advance(now, paused)` (GB/toast.rs:112).

## C7 — Regressione e catture, per ogni voce che tocca i pixel

1. `scripts/regressione.sh` prima di chiudere. Una voce che dichiara «nessun cambio visivo» deve dare 0 differenze.
2. Le differenze volute si elencano pagina per pagina con la causa nel messaggio di commit, poi `--aggiorna` **nella
   stessa voce**. Una differenza non spiegata è un difetto della voce.
3. Voce UI (componente o pagina nuovi, o aspetto cambiato apposta): `CLAUDE.md` §«Fatto per una voce UI» per intero.
   Mockup HTML in `docs/mockup/kosmos/<pagina>.html` da `agy-ui piano` (e `mockup` se la forma non è fissata da
   `docs/anteprima.html`); catture nei tre temi a 1280 e 760; tavola in `docs/fedelta/kosmos/<pagina>-<tema>.png`;
   `agy-ui revisione` su catture e codice, punti ALTA corretti nella voce. Quota esaurita: si annota in `PROSSIMO.md`
   e si recupera prima di P-17.
4. Componente pubblico nuovo o cambiato: `docs/CATALOGO.md` e pagina della vetrina nella stessa voce.

## Corsie (cosa può andare in parallelo)

I punti caldi sono `lib.rs`, `docs/CATALOGO.md`, `examples/vetrina/pagine.rs` e, in questa fase, tutti i file dei
controlli. Due voci nella stessa corsia vanno in serie; corsie diverse possono andare in parallelo in worktree
(`scripts/agent/worktree.sh`), una sola build pesante per volta.

| Corsia | File | Voci in ordine |
|---|---|---|
| Token e ondate (da sole: toccano tutto) | `tokens/`, `presets/`, poi ogni cartella | P-01 → P-02 → P-02b → P-03 |
| Controlli | `components/` dei controlli, `panels/tabs.rs`, `panels/menu*.rs` | P-04a → P-04b → P-04c → P-05 → P-06 → P-07 → P-15 → P-16 |
| Overlay | `overlays/`, `panels/popover.rs`, `panels/hover_card.rs` | P-08 (prima di P-05, che ci mette trappola e ritorno) |
| Scorrimento e contenitore | `modules/page.rs`, `modules/measure.rs`, `modules/master_detail.rs`, `instruments/console.rs`, `data/` | P-14 → P-09 |
| Sistema | `theme.rs`, `presets/`, modulo nuovo | P-10 |
| Testo | `components/text.rs`, file nuovi | P-11 |
| Componenti nuovi | file nuovi, una pagina di vetrina per lotto | P-12 → P-13e; P-13a, P-13b, P-13c, P-13d, P-13f fra loro in parallelo |

P-02b e P-04c sono ondate su file disgiunti: si dividono per cartella fra più esecutori.
