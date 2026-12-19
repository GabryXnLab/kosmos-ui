# Scheda: base/virtual_list, focus_trap, reduce_motion (live_region assente)

Fonte: `crates/base/src/` di gpui-kit-component@370ff11, Apache-2.0 (copiabile). `live_region.rs` non esiste: nessun
file né simbolo con quel nome (grep `live`/`announce` trova solo doc e callback di popover, toolbar, table). Non c'è scheda per lei.

## 1. VirtualList (`virtual_list.rs:236`)

**Cosa fa.** Lista virtualizzata con righe di altezza (o larghezza) diversa, verticale o orizzontale. Disegna solo le righe
nel viewport più una di sovrapposizione (`virtual_list.rs:428-460`). Il costruttore prende le misure di ogni riga
(`virtual_list.rs:194`, varianti `v_virtual_list` :156 e `h_virtual_list` :180); la closure di render riceve solo l'intervallo visibile.
Kosmos usa `uniform_list` (altezza fissa) in `data/rows.rs:202`, `components/tree/render.rs:48`, `modules/calendar/agenda.rs:27`.
**Stati.** Vuota (nessun elemento chiesto, test :1267), scorsa, in attesa di `scroll_to_item`/`scroll_to_bottom` (applicati al prepaint successivo, :116-139, :685-700).
**API pubblica.** `v_virtual_list`, `h_virtual_list`, `virtual_list`; builder `track_scroll`, `with_sizing_behavior`,
`with_item_to_measure_index`, `with_scroll_handle`; `VirtualListScrollHandle` con `scroll_to_item(ix, strategia)`, `scroll_to_bottom`, `base_handle`, `offset`.
**Focus/tastiera/a11y.** Nessuna gestione di frecce o selezione: è solo geometria; la riga è responsabilità del chiamante.
**Prestazioni.** (a) Somme prefisse di dimensioni e origini in `Rc<[Pixels]>`, ricalcolate solo se cambiano misure, asse, gap o
scala (:383, :500-545); passarle fra fotogrammi costa un conteggio di riferimenti. (b) Intervallo visibile con due ricerche
binarie (:428). (c) Dimensioni agganciate ai pixel del dispositivo, niente cuciture da frazioni (:520-535). (d) `SmallVec<[_;32]>` per le righe disegnate (:370).
(e) Misura una sola riga campione alla larghezza nota dell'ultimo fotogramma, per evitare scorrimento orizzontale fantasma (:476-490).
Costo ancora O(n) alla ricostruzione delle somme quando le misure cambiano.
**Rotella.** `paint_scroll_claim` (:837) tiene la rotella alla lista finché può scorrere e la lascia alla pagina a fine corsa; ci sono 7 test (:1368-1453).
**Test.** 20 circa: intervallo visibile e scorrimento differito su entrambi gli assi (:997, :1039), `scroll_to_bottom` con elementi aggiunti prima del disegno (:1002), gap e asse che cambiano (:1126, :1145), allineamento all'elemento e non al gap (:1195), altezza dedotta (:1229), lista vuota (:1267).
**Metodologia.** Pattern utile: stato della geometria in element state con chiave di invalidazione; scroll differito risolto al prepaint, non al momento della chiamata.
**In Kosmos.** Nuovo `components/virtual_list.rs` (o `scroll_area`): righe con altezze variabili per chat, `OutputList`, diff. Lo spazio fra righe da `Space`, mai px; l'altezza minima della riga dal tema di densità. `Labels` non serve. Il focus di riga passa da `interact::FocusGroup`.
Prima va misurato il caso (domanda): finché le liste di Kosmos sono a riga fissa `uniform_list` basta; la proposta ha valore per chat e log con righe a altezza variabile (`chat_panel`, `output_list`).
**Licenza e strada.** Copia con attribuzione: porta `virtual_list.rs:97-290, 370-460, 500-640` (geometria, visible_range, scroll differito); lascia `paint_scroll_claim` e `scroll_bounce` (dipendono da `ScrollBounce`, altro modulo non portato). Serve: riga di copyright Apache-2.0 nell'intestazione del file, copia della licenza, eventuale `NOTICE` (non verificato che la fonte ne abbia uno), riga in `THIRD-PARTY.md`. Dipendenze: `smallvec`, API gpui-kit 0.11 (compatibilità da verificare con gpui-pre usato da Kosmos).

## 2. FocusTrap (`focus_trap.rs`, 284 righe)

**Cosa fa.** Trasforma un contenitore in trappola: Tab e Maiusc-Tab ciclano dentro e non escono verso lo sfondo. Per dialoghi, sheet, overlay.
**Stati.** Attiva (il fuoco è dentro il contenitore), inattiva (non cattura nulla, test `root.rs:527`), senza tab stop (il fuoco resta sul contenitore, `root.rs:481`), annidata (la più interna vince, `focus_trap.rs:78-95`).
**API pubblica.** `init`, trait `FocusTrapElement::focus_trap(id, focus_handle)`, `FocusTrapContainer`, `active_focus_trap` (nascosta per i documenti).
**Focus/tastiera/a11y.** Il registro globale tiene maniglie deboli per id globale, ripulite a ogni registrazione (:55-60, :100). Il contenitore esporta ruolo, etichetta e descrizione del contenuto interno (:195-215, test :260). Tab è legata a un contesto `Root` (`root.rs:50-58`); `advance_focus` (`root.rs:15-38`) avanza e, se esce, continua fino a rientrare, ma si ferma al primo stop ripetuto e riporta il fuoco al contenitore: un solo giro, anche con più di 100 stop dietro (test `root.rs:451-466`).
**Prestazioni.** Scansione sincrona per tasto, al più un ciclo; registrazione a ogni layout con pulizia lineare nel numero di trappole (poche).
**Test.** Avanti e indietro oltre 100 stop sullo sfondo, senza stop, ciclo corto, trappola inattiva, trappole annidate (`root.rs:451-614`); semantica esportata (`focus_trap.rs:240`).
**Metodologia.** Trappola = registro debole + intercetta Tab alla radice; il test fissa il caso limite del ciclo che non passa dal contenitore.
**In Kosmos.** Oggi mancante (confronto.md:61). `interact/group.rs` ha `FocusGroup` per le frecce, non per Tab. Servono: `interact::FocusTrap` come estensione di `interact` (interact_guard), applicato a overlay con `presence` (modal, tour, drawer di `three_pane_drawer`). Nessun testo; nessun colore.
**Licenza e strada.** Copia con attribuzione di `focus_trap.rs:1-230` e `root.rs:15-38` (la funzione di avanzamento); il resto di `root.rs` non serve. Dipende dalle azioni Tab/TabPrev: Kosmos deve legarle al proprio contesto radice. Stessa attribuzione del punto 1.

## 3. reduce_motion (`reduce_motion.rs`, 425 righe)

**Cosa fa.** Legge la preferenza di sistema "riduci movimento" e la scrive nel flag `App::reduce_motion` (gpui non lo fa).
**Stati.** Preferenza Sistema, Ridurre, Permettere (:82-93); lettura nota o ignota.
**API pubblica.** `apply_system_reduce_motion`, `set_reduce_motion_preference`, enum `ReduceMotionPreference`.
**Focus/a11y.** macOS: `accessibilityDisplayShouldReduceMotion`; Windows: `SPI_GETCLIENTAREAANIMATION` (negato); Linux: chiave `reduced-motion` del portale XDG via D-Bus con ascolto continuo (:160-235). Altrove il flag non cambia.
**Prestazioni.** Una lettura all'avvio; su Linux un ascoltatore asincrono per tutta la vita dell'app; nulla per fotogramma.
**Test.** 13 test gpui (:247-425): override con valore uguale, ritorno a Sistema, lettura prima dell'override, lettura ignota, scheduler di test mai interrogato.
**Metodologia.** Distingue chi possiede il flag (sistema, app, chiamata diretta) con tre campi di stato; non si sovrascrive una scelta dell'app.
**In Kosmos.** Kosmos legge già `cx.reduce_motion()` (`components/motion.rs:55,73`, `plot/chart/view.rs:65`) ma in `src` non trovo chi lo imposta dal sistema: solo test e `KOSMOS_REDUCED_MOTION` in `scripts/`. Proposta: una voce piccola in `components/` o `kosmos::init` che porta `reduce_motion.rs` e lega a `KOSMOS_REDUCED_MOTION` la preferenza `Reduce`. Nessun valore di durata: i valori restano in `Motion`.
**Licenza e strada.** Copia con attribuzione di `reduce_motion.rs:1-425`; nuove dipendenze `ashpd` e `futures` (Linux), `objc2-app-kit` (macOS), `windows` (Windows): da pesare contro il costo di compilazione. Alternativa a costo zero: clean-room con la sola lettura Linux.

## Cosa non è verificato
Compilazione contro la versione di gpui di Kosmos; esistenza di un `NOTICE` nella fonte; chi imposti il flag in Kosmos al di fuori di `src`/`examples`; assenza di `live_region` in altri crate della fonte (cercato solo in `crates/base`).
