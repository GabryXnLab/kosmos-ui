# Revisione UI / UX — Kosmos (P-04a: Nucleo dell'interazione)

**Ambito:** `crates/kosmos/src/components/interact/`, `button.rs`, `icon_button.rs`, pagina «Stati» della vetrina (`stati.rs`).  
**Materiale analizzato:** sorgenti Rust del nucleo, token e preset (`athena`, `mono`), catture a 1280 e 760 px nei temi scuro, chiaro e mono (`stati-*.png`, `elementi-*.png`).

---

## 1. Valutazione complessiva

L'architettura introdotta con **P-04a** per centralizzare l'interazione è concettualmente solida e rispetta il contratto architetturale di Kosmos: separazione netta tra logica di stato e resa visuale, supporto nativo a `:focus-visible` da tastiera, astrazione per l'accessibilità (`Role`, `Probe`), e l'eccellente meccanismo di `ForcedState` per la verifica visiva deterministica.

Tuttavia, all'esame visivo e d'uso reale emergono **tre criticità ad alto impatto** che compromettono l'usabilità e l'accessibilità:
1. **Contrasto nullo sul pulsante primario e pericolo disabilitato nel tema chiaro** (testo bianco puro su azzurro/rosa pastello, WCAG fallito a ~1.7:1).
2. **Hover (0,06) e Pressione (0,10 / `button_press_dim`) inadeguati:** il passaggio del mouse è sotto la soglia di percettibilità umana su sfondi pieni; la pressione con attenuazione d'opacità all'80% fa sbiadire il controllo dando un feedback di disattivazione anziché di compressione fisica.
3. **Tabella della vetrina troncata a 760 px:** due colonne su sei (`DISABILITATO` e `SELEZIONATO`) scompaiono senza barre né affordance di scorrimento a causa di celle a larghezza fissa (128 px) e allineamenti dispersivi.

---

## 2. Elenco dei problemi rilevati (ordinato per impatto)

### [ALTA] Contrasto nullo sui pulsanti disabilitati in tema chiaro e collasso in tema scuro
* **Dove:** [button.rs:124-126](crates/kosmos/src/components/button.rs#L124-L126), [button.rs:154-156](crates/kosmos/src/components/button.rs#L154-L156) — visibile in [stati-chiaro-1280.png](docs/fedelta/kosmos/p04a/stati-chiaro-1280.png) (Primario e Pericolo) e [stati-scuro-1280.png](docs/fedelta/kosmos/p04a/stati-scuro-1280.png) (Secondario e Pericolo).
* **Problema osservato:**  
  * Nel tema chiaro, il testo «Primario» disabilitato è **bianco puro su azzurro pastello** (`#FFFFFF` su `#8BB3EC`). Il rapporto di contrasto è di appena **1.7:1**, rendendo la scritta illeggibile. Lo stesso accade su «Pericolo» (bianco su rosa chiaro, **1.8:1**).  
    *Causa nel codice:* `spent_fg()` per `Primary` mantiene `p.on_primary` (`#FFFFFF`). Successivamente `off(fg)` calcola `disabled_of(white, surface)`: poiché nel tema chiaro `surface` è `#FFFFFF`, il mix al 55% di bianco con bianco resta bianco puro! Lo sfondo blu, invece, viene schiarito verso la superficie bianca, azzerando il contrasto.
  * Nel tema scuro, per Secondario, Fantasma e Pericolo, il colore del testo subisce una **doppia attenuazione**: prima `spent_fg()` seleziona `p.fg3` (già grigio medio-scuro), poi `off()` vi applica `disabled_of(fg3, surface)` con attenuazione al 55%. Il testo sprofonda a `#484F5C` su fondo `#1C222E`, risultando quasi invisibile.
* **Correzione proposta:**  
  * Nel tema chiaro, il testo dei pulsanti pieni disabilitati (Primary e Danger filled) deve passare a un inchiostro scuro o neutro attenuato: usare `p.fg3` o `mix(p.primary, p.fg, 0.50)` garantendo un contrasto minimo di almeno **3:1** o **4.5:1** rispetto allo sfondo del pulsante. In alternativa, se il pulsante è disabilitato, lo sfondo passa a `p.raised` e il testo a `p.fg3`.
  * Rimuovere la doppia attenuazione per i bottoni neutri: se si usa `p.fg3`, non applicare nuovamente `disabled_of(fg3, surface)`; oppure partire da `fg` e applicare `disabled_of(fg, surface)` una volta sola.

---

### [ALTA] Hover 0,06 e Pressione 0,10 impercettibili; `button_press_dim` distruttivo per il contrasto
* **Dove:** [tokens/palette.rs:47,79](crates/kosmos/src/tokens/palette.rs#L47), [presets/athena.rs:47,79](crates/kosmos/src/presets/athena.rs#L47), [presets/mono.rs:47,79](crates/kosmos/src/presets/mono.rs#L47), [button.rs:165,170](crates/kosmos/src/components/button.rs#L165).
* **Problema osservato:**  
  * **Hover 0,06:** Nelle catture a 1280 px nei tre temi (`stati-scuro`, `stati-chiaro`, `stati-mono`), le colonne RIPOSO e HOVER dei pulsanti Primario e Secondario appaiono identiche all'occhio umano. Una miscelazione del 6% verso la superficie sposta la luminosità HSL di appena 3,5–4% (~8 livelli RGB su 255). Su schermi standard, l'interfaccia sembra congelata e non dà conferma dell'interattività.
  * **Pressione:** In Athena è abilitato `button_press_dim: true` ([athena.rs:154](crates/kosmos/src/presets/athena.rs#L154)). Di conseguenza, il colore `pressed_bg` viene azzerato e il pulsante riceve un'opacità globale dell'80% (`opacity(1. - 0.2 * lv.press)`). Questo provoca lo "sbiadimento" del pulsante (il testo scurito/schiarito perde contrasto con lo sfondo). L'opacità comunica de-enfatizzazione o caricamento in sospeso, non compressione fisica.
  * **Incoerenza interna:** Mentre `Button` usa l'opacità dell'80%, `IconButton` nello stesso tema usa `p.press` come sfondo.
* **Correzione proposta:**  
  * Aumentare il token `state.hover` da `0.06` a **`0.12` - `0.14`** (12–14%) in entrambi i temi per garantire un feedback evidente al passaggio del cursore.
  * Disattivare `button_press_dim` in Athena (`button_press_dim: false`, come in Mono) e ripristinare il rendering cromatico con `pressed_bg`. Aumentare `state.press` da `0.10` a **`0.18` - `0.20`** (18–20% verso il fondo o tinta scura) in modo che il pulsante premuto risulti visibilmente più solido e incassato, allineando `Button` e `IconButton`.

---

### [ALTA] Layout della pagina «Stati» a 760 px troncato senza affordance di scorrimento
* **Dove:** [examples/vetrina/stati.rs:57-73,84](crates/kosmos/examples/vetrina/stati.rs#L57-L73) — visibile in [stati-scuro-760.png](docs/fedelta/kosmos/p04a/stati-scuro-760.png).
* **Problema osservato:**  
  * Al breakpoint standard di 760 px (`bp_lg`), le colonne `DISABILITATO` e `SELEZIONATO` sono completamente invisibili e la colonna `FOCUS` tocca il margine destro della finestra.
  * La tabella richiede una larghezza minima rigida di **1040 px** (7 celle × 128 px = 896 px, più 6 gap da 16 px = 96 px, più 48 px di padding). Nello spazio disponibile di 712 px a 760 px, mancano oltre 320 px.
  * Nonostante sia presente `.overflow_x_scroll()`, in GPUI non c'è una barra di scorrimento orizzontale permanente né un gradiente/ombra di sfumatura sul bordo destro. L'utente o il collaudatore percepisce la pagina come rotta o incompleta.
  * Inoltre, una larghezza fissa di 128 px per colonna è sovradimensionata: un'icona o un trattino di 38 px lasciano ben 90 px di spazio vuoto a destra in ogni riga.
* **Correzione proposta:**  
  * Ottimizzare le dimensioni della tabella:
    * Ridurre la larghezza delle celle da `px(128.)` a **`px(96.)`** (o `px(100.)`).
    * Ridurre il gap tra colonne da `sp.s4` (16 px) a `sp.s2` o `sp.s3` (**8 px - 12 px**).
    * Ridurre il padding orizzontale della pagina a 760 px da `sp.s6` (24 px) a `sp.s4` (16 px).
    * Con 7 colonne da 96 px (672 px) + 6 gap da 8 px (48 px) + 32 px di padding = **752 px**, l'intera matrice rientra perfettamente nella vista a 760 px senza alcun troncamento.
  * Se si mantiene lo scorrimento orizzontale per schermi sotto i 760 px, aggiungere un indicatore visivo (es. bordo destro con sfumatura o nota testuale «scorri orizzontalmente»).

---

### [MEDIA] Mancato feedback visivo di pressione da tastiera (Spazio / Invio)
* **Dove:** [crates/kosmos/src/components/interact/mod.rs:69-79, 98-105](crates/kosmos/src/components/interact/mod.rs#L69-L79).
* **Problema osservato:**  
  * L'interazione da tastiera gestisce correttamente il focus ring (`keyboard_focus = handle.is_focused(window) && window.last_input_was_keyboard()`).
  * Tuttavia, `set_press` è agganciato esclusivamente a `on_mouse_down`, `on_mouse_up` e `on_mouse_up_out` (eventi mouse).
  * Quando l'utente naviga con il tasto Tab su un pulsante e preme la barra spaziatrice o Invio, l'azione `on_click` si attiva, ma `lv.press` resta a `0.0`. L'utente da tastiera non riceve alcuna conferma visiva istantanea del tasto premuto.
* **Correzione proposta:**  
  * Nel nodo `Base` del nucleo, intercettare la pressione e il rilascio dei tasti di attivazione (`Space`, `Enter`): agganciare `on_key_down` per impostare `set_press(true)` e `on_key_up` per ripristinare `set_press(false)`.

---

### [MEDIA] Focus ring vuoto e fluttuante su Ghost e IconButton; contrasto su Danger
* **Dove:** [crates/kosmos/src/components/interact/mod.rs:108-120](crates/kosmos/src/components/interact/mod.rs#L108-L120), [stati-scuro-1280.png](docs/fedelta/kosmos/p04a/stati-scuro-1280.png) (righe Fantasma, Pericolo, Icona).
* **Problema osservato:**  
  * Su `ButtonVariant::Ghost` e `IconButton`, a riposo non c'è sfondo. Quando il controllo riceve il focus, il nucleo disegna un anello esterno a distanza `ring_out` (4 px), ma l'area interna rimane trasparente. Visivamente, l'anello appare come una cornice staccata e vuota attorno a un'icona o a una parola (particolarmente evidente nell'ingranaggio dell'IconButton, che sembra fluttuare dentro un cerchio troppo grande).
  * Sul pulsante `Pericolo` (Danger), l'anello di focus è colorato con l'accento blu/glauco (`#86B8FF` in Athena scuro, ciano in Mono) attorno a un pulsante rosso vivo/corallo. L'accostamento cromatico simultaneo produce una spiacevole vibrazione visiva.
* **Correzione proposta:**  
  * Quando `lv.focus` è attivo su un controllo con sfondo trasparente (`Ghost`, `IconButton`), assegnare un fondo di superficie minimo (es. `p.surface` o `mix(transparent, p.hover, 0.4)`) per unificare l'area focale e rendere il bersaglio compatto.
  * Per varianti distruttive/pericolo, valutare un anello di focus che riprenda il tono del pericolo (es. `mix(p.accent, p.err, 0.5)` o `p.err` attenuato), oppure aumentare il contrasto del gap per separare nettamente i due colori contrastanti.

---

### [BASSA] Allineamento asimmetrico e dispersivo nella matrice della pagina «Stati»
* **Dove:** [examples/vetrina/stati.rs:57, 69-72](crates/kosmos/examples/vetrina/stati.rs#L57).
* **Problema osservato:**  
  * La closure `cella` impone `items_center()` (centratura verticale), ma non definisce l'allineamento orizzontale (`justify_start` implicito).
  * Di conseguenza, sia le etichette di testata («RIPOSO», «HOVER»...) sia i controlli sono allineati a sinistra in una cella larga 128 px.
  * Nella riga «Icona», l'icona da 38 px è incollata a sinistra, lasciando 90 px di vuoto a destra. Nella colonna «SELEZIONATO», i trattini `—` sono tutti a sinistra anziché centrati rispetto all'icona sottostante.
* **Correzione proposta:**  
  * Impostare `justify_start()` per la colonna descrittiva `CONTROLLO`, e `justify_center()` per tutte le colonne degli stati (da colonna 1 a 5), centrando sia l'overline della colonna, sia i bottoni/icone, sia il placeholder `—`.

---

### [BASSA] Allocazione heap `id.to_string()` in `forced()` nel ciclo di rendering
* **Dove:** [crates/kosmos/src/components/interact/force.rs:76](crates/kosmos/src/components/interact/force.rs#L76).
* **Problema osservato:**  
  * `let key = id.to_string();` alloca una nuova `String` a ogni invocazione di `forced(&self.id)` quando `SCOPED` è true.
  * Sebbene limitato alle sessioni con stati forzati (collaudo e pagina Stati), questo viola la linea guida prestazionale di Kosmos ("nessuna allocazione per fotogramma nei percorsi caldi") e rallenta il profiling dei frame in test.
* **Correzione proposta:**  
  * Confrontare direttamente l'identificatore senza allocare stringhe (es. memorizzando l'`ElementId` nella tabella o sfruttando un identificatore numerico/hash).

---

## 3. I 3 interventi che cambiano di più

1. **Risoluzione del contrasto sul disabilitato chiaro (WCAG):** sostituire il testo bianco sui pulsanti primario e pericolo disabilitati con un inchiostro a contrasto controllato (`p.fg3` o `mix(p.primary, p.fg, 0.50)`), eliminando la cecità visiva della UI chiara.
2. **Calibrazione di Hover e Pressione (`hover = 0.12`, `button_press_dim: false`):** dare una risposta visiva tangibile all'hover e sostituire lo sbiadimento a opacità 0.8 con un vero colore di pressione (`pressed_bg`), restituendo solidità al tocco.
3. **Ottimizzazione geometrica della pagina «Stati» a 760 px:** ridurre le celle da 128 px a 96 px con gap da 8 px e centratura del contenuto, permettendo alla matrice completa di entrare nei 760 px senza troncamenti e migliorando la leggibilità complessiva.

---

## 4. Ciò che funziona già e va preservato

* **Architettura `:focus-visible` nativa:** La combinazione `handle.is_focused(window) && window.last_input_was_keyboard()` è una delle implementazioni più pulite per evitare anelli di focus indesiderati al clic del mouse, mantenendoli precisi per la tastiera.
* **Geometria concentrica dell'anello di focus:** Il calcolo `radius + ring_out` per l'arrotondamento del bordo esterno rispetta perfettamente la regola degli angoli concentrici del design system di Kosmos.
* **Integrazione con l'ispettore:** Il nodo di `Probe` agganciato nel nucleo arricchisce in modo trasparente l'albero di accessibilità e di collaudo con ruoli, stati e identificatori senza appesantire la firma dei singoli componenti.
* **Coerenza semantica dei placeholder:** L'uso del trattino `—` in colore `fg3` nella colonna «SELEZIONATO» per i controlli che non supportano tale stato (Button) rispetta rigorosamente la convenzione di non inventare stati inesistenti.
