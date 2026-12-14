Ecco la revisione completa di UI e UX per la voce **P-04b**, ordinata per impatto decrescente sull'utente e sullo sviluppatore.

---

# Revisione UI/UX — Kosmos (P-04b: Nucleo dell'Interazione)

Valutazione condotta sulle schermate `stati-scuro-1280.png`, `stati-chiaro-1280.png`, `stati-mono-1280.png`, `stati-scuro-760.png`, `elementi-scuro-1280-focus.png`, `elementi-scuro-1280-disabled.png`, `navigazione-scuro-1280-focus.png` e sui sorgenti in `crates/kosmos/src/components/`.

---

## 1. Disallineamento degli ID forzati in `stati.rs` per `Segmented`, `ChipGroup`, `Tabs`
* **Gravità:** **ALTA**
* **Dove:** `crates/kosmos/examples/vetrina/stati.rs:26-31` e schermate `stati-*-1280.png` (righe 7, 8, 9).
* **Problema osservato:**  
  Nelle righe *Segmento*, *Chip* e *Scheda*, le colonne **Hover**, **Pressione**, **Focus** e **Disabilitato** appaiono identiche alla colonna **Riposo**. L'anello di focus è completamente assente.  
  La causa è nel codice di `stati.rs`: `id_forzato(r, c)` genera una stringa `format!("{}-0", id(r, c))`, che `force_for` converte nella variante `ElementId::Name("stati-7-0-0")`. Tuttavia, i tre componenti generano l'ID dei loro elementi figli tramite `ElementId::NamedInteger(self.id.clone(), i as u64)`. In Rust le due varianti non sono mai uguali (`Name != NamedInteger`), quindi la ricerca in `BY_ID` fallisce sempre: nessuno stato forzato è mai stato applicato e le baseline attuali sono cieche su questi tre controlli.
* **Correzione concreta:**  
  Modificare `id_forzato` in `stati.rs` per restituire direttamente un `ElementId`: per le righe da 7 a 9 restituire `ElementId::NamedInteger(id(riga, col), 0)`, mentre per le altre righe `ElementId::Name(id(riga, col))`. Passare l'ID così tipizzato a `force_for`. Rigenerare quindi le catture di baseline.

---

## 2. Assenza dello stato Disabilitato nei componenti migrati e bypass in `ListRow`
* **Gravità:** **ALTA**
* **Dove:**  
  - `crates/kosmos/src/components/segmented.rs:69-90`
  - `crates/kosmos/src/components/chip_group.rs:90-106`
  - `crates/kosmos/src/panels/tabs.rs:68-89`
  - `crates/kosmos/src/components/badge.rs:123-130` (`Pill`)
  - `crates/kosmos/src/components/card.rs:180-192`
  - `crates/kosmos/src/components/nav.rs:61-100` (`NavItem`)
  - `crates/kosmos/src/components/list_row.rs:165-174`, `248-255`
* **Problema osservato:**  
  Nella colonna *Disabilitato* di `stati-scuro-1280.png`, `stati-chiaro-1280.png` e `stati-mono-1280.png`, i controlli *Segmento*, *Chip*, *Scheda*, *Riga*, *Pillola*, *Rail* e *Carta* appaiono visivamente attivi (testo e colori pieni al 100% di luminosità/saturazione).  
  - In `segmented.rs`, `chip_group.rs`, `tabs.rs`, `badge.rs`, `card.rs` e `nav.rs`, il valore `lv.disabled` passato dalla closure di `Control::build` non viene mai letto.
  - In `list_row.rs`, tutti i figli e i colori (`title_color`, `detail_color`, ecc.) vengono preparati fuori da `Control::build` basandosi solo su `self.disabled_reason.is_none()`. Quando lo stato disabilitato viene forzato dal nucleo o manca un motivo testuale, la riga ignora `lv.disabled` e mostra il titolo bianco brillante.
* **Correzione concreta:**  
  1. Per `Segmented`, `ChipGroup`, `Tabs`, `Pill`, `Card` e `NavItem`, leggere `lv.disabled` dentro la closure di `Control::build` e applicare la funzione `p.disabled_of(colore, p.surface)` a sfondi, testi e bordi, oppure impostare `.opacity(0.45)` sul contenitore radice quando `lv.disabled == true`.
  2. In `ListRow`, aggiungere il metodo pubblico `pub fn disabled(mut self, d: bool)` e, nella closure di `Control::build`, attenuare la visualizzazione con `lv.disabled`.

---

## 3. Collisione globale degli ID e barriere di accessibilità in `Breadcrumb`
* **Gravità:** **ALTA**
* **Dove:** `crates/kosmos/src/components/breadcrumb.rs:118-144` e schermata `navigazione-scuro-1280-focus.png`
* **Problema osservato:**  
  - Alla riga 136, ogni voce del breadcrumb riceve un ID cablato fisso: `Control::new(("kosmos-crumb", i).into(), ...)`.  
  - Nella schermata `navigazione-scuro-1280-focus.png`, dove sono presenti più breadcrumb a larghezze diverse (760px, 520px, 340px, 170px e barra della cronologia), **tutti i breadcrumb della schermata mostrano contemporaneamente l'anello di focus azzurro**. Anche l'hover colliderebbe tra percorsi diversi, e l'albero dell'ispettore (`Probe`) genera nodi con ID duplicati.  
  - Inoltre, l'omissione `Slot::Ellipsis` (`…`, riga 123) è un `div` passivo con tooltip al solo passaggio del mouse: un utente che naviga da tastiera o tramite screen reader non ha modo di focalizzare il `…` né di conoscere i rami intermedi accorciati.
* **Correzione concreta:**  
  1. Aggiungere a `Breadcrumb` un ID radice (es. `Breadcrumb::new(id, crumbs)` o `.id(id)`). Alla riga 136, comporre l'ID di ogni voce combinando l'ID radice con l'indice `i` (`ElementId::NamedInteger(self.id.clone(), i as u64)`).  
  2. Trasformare `Slot::Ellipsis` in un controllo interattivo focalizzabile tramite `Control::new(..., "Altre voci", Role::Button)` con tooltip visibile anche su `focus`.  
  3. Sull'ultimo crumb (corrente e non cliccabile), impostare esplicitamente il probe/ruolo di pagina corrente (`aria-current="page"`).

---

## 4. Incoerenza geometrica del raggio del focus ring in `NavItem` (Navigazione estesa)
* **Gravità:** **MEDIA**
* **Dove:** `crates/kosmos/src/components/nav.rs:61` e `71-72`
* **Problema osservato:**  
  Alla riga 61, `Control::build` riceve come raggio fisso `s.control_h` (36 px). L'anello di focus generato da `interact/mod.rs` assume quindi un raggio esterno di `s.control_h + ring_out` (~40 px, sagoma a pillola).  
  Tuttavia, quando `compact == false` (riga 72, rail estesa con etichetta), la voce viene disegnata con `.rounded(s.r_md)` (8 px). Quando la voce riceve il focus da tastiera, l'anello esterno è un'ellisse/pillola arrotondata da 40 px posta attorno a un riquadro rettangolare con angoli da 8 px: le curvature non sono concentriche e l'effetto visivo è sproporzionato. In `stati.rs` il difetto è mascherato dall'uso forzato di `compact(true)`.
* **Correzione concreta:**  
  In `nav.rs:61`, determinare il raggio in base alla modalità:  
  `let radius = if self.compact { s.control_h / 2. } else { s.r_md };`  
  e passare `radius` a `build`.

---

## 5. Anello di focus su `Checkbox` ingloba l'etichetta senza margini interni
* **Gravità:** **MEDIA**
* **Dove:** `crates/kosmos/src/components/checkbox.rs:58-91` e schermata `stati-scuro-1280.png` (riga 7, colonna Focus)
* **Problema osservato:**  
  Il raggio passato a `build` è `s.r_xs.max(px(4.))`. Poiché `Control::build` incapsula l'intero elemento radice `Base` (quadratino di spunta + etichetta testuale), nella schermata `stati-scuro-1280.png` l'anello di focus diventa un rettangolo allungato di ~75×20 px con angoli quasi vivi (6-7 px di raggio).  
  Dato che l'elemento non ha padding orizzontale (`px(0)`), l'anello di focus tocca quasi il bordo del quadratino a sinistra e l'ultima lettera del testo a destra (a soli 2 px), risultando visivamente soffocato.
* **Correzione concreta:**  
  Adottare il pattern raccomandato per i form desktop: applicare `Control` (e il conseguente focus ring concentrico) **esclusivamente al quadratino di spunta** (18×18 px con raggio `s.r_xs`), lasciando l'etichetta all'esterno come elemento adiacente e delegando l'attivazione della riga al contenitore. In alternativa, se si mantiene l'anello sull'intera riga, assegnare a `d` un padding orizzontale di `sp.s1` (4 px) e un raggio `s.r_sm` (6 px).

---

## 6. Mancanza di etichetta visibile in `Switch` e asimmetria API con `Checkbox`
* **Gravità:** **MEDIA**
* **Dove:** `crates/kosmos/src/components/switch.rs:17-31`, `56-68` e schermata `stati-scuro-1280.png`
* **Problema osservato:**  
  Mentre in `Checkbox` il metodo `.label("Testo")` disegna il testo visibile a schermo ed espande l'area d'interazione, in `Switch` il metodo `.label("Interruttore")` registra solo l'etichetta di accessibilità per il lettore di schermo senza mostrare alcun testo.  
  In `stati-scuro-1280.png`, la riga "Casella" mostra la casella con la parola affiancata, mentre la riga "Interruttore" mostra solo la minuscola levetta solitaria (36×22 px in Athena, 34×20 px in Mono). L'area di mira e tocco è inferiore ai 44×44 px raccomandati e non c'è coerenza visiva con la casella di controllo.
* **Correzione concreta:**  
  Supportare in `Switch` la visualizzazione dell'etichetta testuale affiancata (es. con gap di `sp.s2_5`, stile `type_scale.body`), rendendo l'intera riga cliccabile come avviene per `Checkbox`.

---

## 7. Taglio dell'anello di focus su `Card` con `aura` (`overflow_hidden`) ed etichetta a11y non semantica
* **Gravità:** **MEDIA**
* **Dove:** `crates/kosmos/src/components/card.rs:174-192`, `229`
* **Problema osservato:**  
  - Quando una card ha un'aura (`aura.is_some()`), `card_frame` imposta `.overflow_hidden()`. Poiché l'anello di focus è posizionato con coordinate negative esterne (`top(-ring_out)` con `ring_out = 4px`), il ritaglio di GPUI taglia via l'anello sui quattro lati.  
  - Alla riga 179: `let label = SharedString::from(id.to_string()); Control::new(id, label, Role::Card)`. L'etichetta accessibile della card cliccabile viene forzata alla stringa del suo ID interno (es. `"el-card"` o `"stati-14-3"`), che viene annunciata letteralmente dallo screen reader senza dare alcuna informazione sul contenuto della card.
* **Correzione concreta:**  
  1. Spostare il ritaglio `overflow_hidden()` sul solo layer interno che ospita l'aura sfumata, lasciando la cornice esterna della card priva di clip per non troncare il focus ring.  
  2. Introdurre il metodo `pub fn accessibility_label(mut self, l: impl Into<SharedString>)` in `Card` e utilizzarlo in `Control::new` con fallback controllato.

---

## 8. Sovrapposizione degli anelli di focus su righe adiacenti (`ListRow`)
* **Gravità:** **BASSA**
* **Dove:** `crates/kosmos/src/components/interact/mod.rs:97`, `124-136` e schermata `elementi-scuro-1280-focus.png`
* **Problema osservato:**  
  L'anello di focus si espande all'esterno del controllo di `ring_out = c.focus_ring_gap + c.focus_ring_w` = 2 px + 2 px = 4 px su ogni lato.  
  Nelle liste dense con spaziatura minima (come in `elementi.rs:83` con `gap_1()`, pari a 4 px), se due elementi ricevono o mostrano il focus (es. durante test con stato forzato o transizioni veloci), i rispettivi anelli collidono e si sovrappongono di 4 px nello spazio intermedio.
* **Correzione concreta:**  
  Garantire che i gruppi verticali di righe prevedano un margine interno o un gap di almeno `sp.s2` (8 px), oppure per componenti a tutta larghezza come `ListRow` considerare un anello di focus interno (`inset` flush con il raggio della riga).

---

## 9. Compressione della tabella a 760 px in `stati.rs`
* **Gravità:** **BASSA**
* **Dove:** `crates/kosmos/examples/vetrina/stati.rs:77-94` e schermata `stati-scuro-760.png`
* **Problema osservato:**  
  A 760 px di larghezza, la matrice è impaginata con celle larghe rigidamente 96 px. Mentre per bottoni e interruttori lo spazio è adeguato, per componenti come `ListRow` ("Riga") o `Card` ("Carta") 96 px comprimono la visualizzazione in modo innaturale (la carta è ridotta a un rettangolino di 40×16 px e la riga non può mostrare dettagli o chevron).
* **Correzione concreta:**  
  Aumentare la larghezza minima delle colonne della tabella (es. `w(px(120.))`) lasciando attivo lo scorrimento orizzontale nativo (`overflow_x_scroll()`) già predisposto sul contenitore `stati-tavola`.

---

## 10. Caduta silenziosa del click handler in `Pill` e `Card` se manca `.id(...)`
* **Gravità:** **BASSA**
* **Dove:** `crates/kosmos/src/components/badge.rs:122-139` e `crates/kosmos/src/components/card.rs:177-198`
* **Problema osservato:**  
  Se uno sviluppatore definisce `Pill::new("Etichetta").on_click(...)` o `Card::new().on_click(...)` omettendo la chiamata a `.id(...)`, il pattern matching scivola nel ramo di fallback non interattivo: la closure `on_click` viene scartata senza generare alcun errore o avvertimento a compilazione o runtime.
* **Correzione concreta:**  
  Se `on_click.is_some()` e `id.is_none()`, generare un `ElementId` automatico basato sull'etichetta (oppure emettere un `debug_assert!` esplicito).

---

## I 3 interventi che cambiano di più

1. **Correggere la generazione degli ID in `stati.rs`:** consentirà di sbloccare e verificare per la prima volta su baseline reali il comportamento di *Segmented*, *ChipGroup* e *Tabs* negli stati di hover, pressione, focus e disabilitato.
2. **Implementare uniformemente `lv.disabled`:** spegnere coerentemente testi, sfondi e bordi tramite `p.disabled_of(...)` in tutti i componenti migrati che attualmente rimangono accesi al 100%.
3. **Isolare gli ID in `Breadcrumb` e correggere il raggio di focus in `NavItem`:** eliminare la propagazione del focus ring multiplo su tutti i breadcrumb della schermata e sincronizzare la curvatura dell'anello di focus da 40 px a 8 px nella navigazione estesa.

---

## Cosa funziona già bene e va preservato

- **Il nucleo di interazione centralizzato (`Control::build`):** la gestione unificata di accessibilità, ordine di tabulazione, hover animato, pressione da mouse/tastiera e coordinate dell'anello di focus è un'eccellente astrazione architetturale che semplifica radicalmente i componenti.
- **Resa e contrasto dello stato "Selezionato":**
  - L'interruttore (`Switch`) ha geometrie, proporzioni del cursore e contrasti impeccabili in tutti i temi.
  - Il gruppo di chip (`ChipGroup`) con fondo tenue accentato e icona di spunta `✓` offre un feedback visivo immediato e leggibile.
  - Le schede (`Tabs`) con indicatore inferiore ad accento pieno sono nette e pulite, e il supporto da tastiera per il pulsante di chiusura documento ("X") integrato è un tocco di accessibilità di alto livello.
- **Accento dell'anello di focus (`p.accent`):** la scelta cromatica dell'anello (azzurro in Athena Scuro, blu saturo in Athena Chiaro, ciano elettrico brillante in Riftgate Mono) garantisce una visibilità esemplare da tastiera senza sporcare la composizione a riposo.
