# Linguaggio Visivo Kosmos v2 — Specifica Esecutiva per `athena` e `riftgate_mono`

## 0. Direzione Estetica: «Studio Astronomico Tattile»
Athena abbandona l'estetica piatta da "form di sistema" per adottare una direzione **Studio Astronomico Tattile**: il rigore geometrico e la stratificazione luminosa in spazio OKLCH di **Linear** e **Raycast**, uniti al calore accademico dell'oro antico (`highlight`) e del blu glauco (`accent`). Poiché GPUI su Linux non dispone di `backdrop-filter`, la profondità è costruita con **salti regolari di luminosità (+3% L per livello)**, **gradienti lineari zenitali al 4%**, **bordi superiori speculari da 1 px** e **ombre colorate sull'accento**. L'interfaccia tratta formule, grafici e concetti come oggetti fisici manipolabili su un banco di lavoro ad alto contrasto.

---

## 1. Tipografia: Scala Musicale 1,25 (`Major Third`) e Ruoli Semantici
Sostituire i campi piatti di [`Shape`](crates/kosmos/src/tokens.rs#L110-L146) in [`tokens.rs`](crates/kosmos/src/tokens.rs) con una struct `TypeScale` a **8 gradini** (progressione ~1,25 da `caption` a `hero`). Font UI: **Geist**; Font codice/numeri/CAS: **Geist Mono**.

| Ruolo (`TypeRole`) | Size | Line-Height | Peso (`FontWeight`) | Tracking (`em` / `px`) | Uso esclusivo |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`eyebrow` / `caption`** | `11.5px` | `16px` (1.39) | `600` (`SEMIBOLD`) | `+0.06em` (`+0.7px`) | Occhielli `UPPERCASE`, intestazioni di [`DataTable`](crates/kosmos/src/lib.rs#L23), unità di misura, badge [`Kbd`](crates/kosmos/src/components/mod.rs#L55). |
| **`small`** | `13.0px` | `18px` (1.38) | `400` (`NORMAL`) | `0.00em` (`0px`) | Metadati secondari, note di [`LabeledField`](crates/kosmos/src/components/mod.rs#L48), dettagli di [`ListRow`](crates/kosmos/src/components/mod.rs#L56), assi dei grafici. |
| **`body`** | `14.5px` | `22px` (1.52) | `400` (`NORMAL`) | `-0.005em` (`-0.07px`) | Corpo standard, input, voci di navigazione in [`Rail`](crates/kosmos/src/components/mod.rs#L59), testo delle card. |
| **`lead`** | `16.5px` | `26px` (1.58) | `400` (`NORMAL`) | `-0.01em` (`-0.16px`) | Risposte del tutor in [`ChatMessage`](crates/kosmos/src/components/mod.rs#L43) (`max-width: 65ch`), retro flashcard, sottotitolo pagina. |
| **`title`** | `19.0px` | `26px` (1.37) | `600` (`SEMIBOLD`) | `-0.015em` (`-0.28px`) | Titolo di [`Card`](crates/kosmos/src/components/card.rs#L9), intestazione di [`SectionHeader`](crates/kosmos/src/components/mod.rs#L61) e modali. |
| **`heading`** | `24.0px` | `30px` (1.25) | `600` (`SEMIBOLD`) | `-0.02em` (`-0.48px`) | Domanda sul fronte flashcard, titolo del blocco Hero («Riprendi»), titolo sezione maggiore. |
| **`display`** | `30.0px` | `36px` (1.20) | `650` (` SEMIBOLD+`) | `-0.025em` (`-0.75px`) | Titolo principale in [`PageHeader`](crates/kosmos/src/modules/mod.rs#L18), valori numerici primari nelle `MetricTile`. |
| **`hero`** | `38.0px` | `44px` (1.16) | `700` (`BOLD`) | `-0.03em` (`-1.14px`) | Saluto temporale in «Oggi» + conto alla rovescia esame, punteggio finale sessione di ripasso. |

* **Cifre tabulari (`tnum`)**: obbligatorie (feature OpenType `tnum` su Geist o fallback diretto a `Geist Mono`) su ogni percentuale, timer, contatore badge, cella numerica di [`DataTable`](crates/kosmos/src/lib.rs#L23), `Readout` di [`Workbench`](crates/kosmos/src/modules/mod.rs#L21) e `MetricTile`.
* **Gerarchia rigorosa dei 3 toni di testo ([`TextTone`](crates/kosmos/src/components/mod.rs#L69))**:
  * **`fg` (Primario)**: titoli (`title`, `heading`, `display`, `hero`), corpo delle risposte del tutor, valori numerici delle metriche, voce di navigazione attiva, input compilato. **Mai** usare `fg` per etichette sopra i valori.
  * **`fg2` (Secondario)**: descrizioni sotto i titoli di card, etichette di `MetricTile` e [`LabeledField`](crates/kosmos/src/components/mod.rs#L48), voci di [`Rail`](crates/kosmos/src/components/mod.rs#L59) a riposo, testo dei bottoni `Ghost`/`Secondary`.
  * **`fg3` (Terziario / Ignoto)**: occhielli (`eyebrow`), timestamp/orari, unità di misura accanto ai numeri (`min`, `m/s`, `%`), placeholder dei campi, scorciatoie in [`Kbd`](crates/kosmos/src/components/mod.rs#L55) e stati **non misurati/ignoti** (`Status::Unknown`).

---

## 2. Colore: Superfici Stratificate, Luce Speculare e Palette Categorica a 8 Tinte

### 2.1 Superfici, Testi e Accenti (`athena` in [`athena.rs`](crates/kosmos/src/presets/athena.rs))
Separazione netta fra [`raised`](crates/kosmos/src/presets/athena.rs#L20) e [`float`](crates/kosmos/src/presets/athena.rs#L21) (oggi identici a `#1B202B`). Tutte le coppie testo/superficie superano il cancello automatico in [`presets/tests.rs`](crates/kosmos/src/presets/tests.rs#L24-L36) (`fg`/`fg2` ≥ 4.5:1, `fg3` ≥ 3.0:1 su `bg`, `surface`, `raised`, `float`).

| Token [`Palette`](crates/kosmos/src/tokens.rs#L27) | Scuro (Hex / OKLCH) | Chiaro (Hex / OKLCH) | Ruolo e contrasto WCAG AA verificato |
| :--- | :--- | :--- | :--- |
| **`desk`** | `#090B10` (`0.14 0.015 260`) | `#DCE1EA` (`0.91 0.012 260`) | Sfondo sotto i canvas 2D/3D, spazio fuori finestra. |
| **`bg`** (Liv. 0) | `#0E1117` (`0.17 0.016 260`) | `#F5F7FA` (`0.97 0.006 260`) | Scafo della finestra, titlebar, [`Rail`](crates/kosmos/src/components/mod.rs#L59) laterale. |
| **`surface`** (Liv. 1) | `#151922` (`0.21 0.018 260`) | `#FFFFFF` (`1.00 0.000 0`) | [`Card`](crates/kosmos/src/components/card.rs#L9), bolle chat AI, righe di tabella. |
| **`raised`** (Liv. 2) | `#1C222E` (`0.25 0.020 260`) | `#EEF1F6` (`0.95 0.008 260`) | Campi [`Field`](crates/kosmos/src/components/mod.rs#L47), slot timeline, riquadri formula, fondo [`Segmented`](crates/kosmos/src/components/mod.rs#L64). |
| **`float`** (Liv. 3) | `#212836` (`0.28 0.022 260`) | `#FFFFFF` (`1.00 0.000 0`) | Palette `Ctrl+K`, [`Dock`](crates/kosmos/src/components/mod.rs#L59), popover, grafici staccati (con `Elevation::Float`/`Modal`). |
| **`hover`** | `#262E3E` (`0.30 0.024 260`) | `#E6EAF2` (`0.93 0.010 260`) | Stato hover su righe, bottoni secondari e tile interattive. |
| **`press`** | `#2D3648` (`0.33 0.025 260`) | `#DCE2ED` (`0.91 0.013 260`) | Stato attivo/premuto. |
| **`line`** | `#FFFFFF12` (alpha 7%) | `#10182814` (alpha 8%) | Filetti divisori 1 px, contorno esterno standard delle card. |
| **`line_strong`** | `#FFFFFF22` (alpha 13%) | `#10182824` (alpha 14%) | Bordo superiore speculare (`top_highlight`), contorno input e [`Kbd`](crates/kosmos/src/components/mod.rs#L55). |
| **`fg`** | `#EEF1F7` (`0.96 0.008 260`) | `#111520` (`0.19 0.022 265`) | Contrasto su `surface`: **15.8:1** (scuro) / **18.1:1** (chiaro). Su `float`: **12.6:1**. |
| **`fg2`** | `#A7AEBD` (`0.75 0.018 262`) | `#4B5465` (`0.44 0.026 262`) | Contrasto su `surface`: **7.9:1** (scuro) / **7.6:1** (chiaro). Su `float`: **6.3:1**. |
| **`fg3`** | `#7E8698` (`0.61 0.022 262`) | `#6B7384` (`0.55 0.022 262`) | Contrasto su `surface`: **4.5:1** (scuro) / **4.7:1** (chiaro). Su `float`: **3.6:1** (≥ 3.0). |
| **`primary` / `accent`** | `#86B8FF` (`on`: `#0B1730`) | `#2F6BDB` (`on`: `#FFFFFF`) | Glauco Athena. Contrasto `on_primary`: **9.6:1** (scuro) / **5.1:1** (chiaro). |
| **`highlight`** | `#E2BC63` (`0.80 0.12 85`) | `#A87A16` (`0.60 0.13 82`) | Oro antico per citazioni bibliografiche, streak e traguardi. |
| **`ok` / `warn` / `err`** | `#5DD6A2` / `#F2B65A` / `#FF8080` | `#14935F` / `#B9740B` / `#D33A3A` | Semantici di stato (contrasto ≥ 4.5:1 su `surface`). |

* **Gradiente leggero di superficie (`surface_gradient`)**: ogni [`Card`](crates/kosmos/src/components/card.rs#L9) e pannello `float` applica un `linear_gradient(180deg)` dal bordo superiore (`mix(surface, #FFFFFF, 0.035)` nello scuro; `mix(surface, #FFFFFF, 0.6)` su `#F9FAFC` nel chiaro) a `surface` puro in basso.
* **Bordo luminoso superiore 1 px (`top_highlight`)**: `border_t_1()` con colore `hexa(0xFFFFFF1E)` (12% bianco nello scuro) e `hexa(0xFFFFFFCC)` (nel chiaro su superfici non bianche) o `inset` superiore. Simula una fonte di luce a 90° zenitale senza shader costosi.
* **Ombre strutturali e colorate ([`Palette::shadow`](crates/kosmos/src/tokens.rs#L76-L93))**:
  * `Elevation::Card`: `[BoxShadow { y: 1px, blur: 1px, spread: 0px, color: #00000040 }, BoxShadow { y: 6px, blur: 14px, spread: -6px, color: #00000073 }]` (scuro) / alpha `0.05` e `0.12` su `#1E2846` (chiaro).
  * `Elevation::AccentGlow` (nuovo variante per CTA primaria, Hero card e bolla utente): `[BoxShadow { y: 8px, blur: 20px, spread: -6px, color: accent.opacity(0.32) }]`.

### 2.2 Palette Categorica a 8 Tinte (`series: [Hsla; 8]`)
Espandere `Palette::series` da 6 a **8 tinte** iso-luminose in OKLCH (`L ≈ 0.77` nello scuro, `L ≈ 0.55` nel chiaro), tutte con contrasto **≥ 4.5:1** (ben oltre la soglia 3:1) su `surface` e `raised` in entrambi i temi. Fondo `soft(c)` = `c.opacity(0.14)` nello scuro, `c.opacity(0.11)` nel chiaro.

| Indice | Materia / Dominio | Scuro (Pieno) | Scuro (`soft` 14%) | Chiaro (Pieno) | Chiaro (`soft` 11%) | Contrasto su `surface` (S / C) |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **`series[0]`** | **Analisi** (Glauco) | `#86B8FF` | `#86B8FF24` | `#2F6BDB` | `#2F6BDB1C` | `8.7:1` / `5.1:1` |
| **`series[1]`** | **Fisica** (Corallo) | `#FF9F70` | `#FF9F7024` | `#D95B24` | `#D95B241C` | `8.8:1` / `4.6:1` |
| **`series[2]`** | **Geometria** (Giada) | `#6FD8C6` | `#6FD8C624` | `#0F8A77` | `#0F8A771C` | `10.2:1` / `4.9:1` |
| **`series[3]`** | **Chimica** (Orchidea) | `#E596DA` | `#E596DA24` | `#B03E97` | `#B03E971C` | `8.2:1` / `6.5:1` |
| **`series[4]`** | **Meccanica / Oro** | `#E2BC63` | `#E2BC6324` | `#A87A16` | `#A87A161C` | `9.5:1` / `4.7:1` |
| **`series[5]`** | **Elettromagn.** (Indaco) | `#A99BFF` | `#A99BFF24` | `#6350DF` | `#6350DF1C` | `7.5:1` / `6.7:1` |
| **`series[6]`** | **Termodinamica** (Rubino) | `#FF8DA1` | `#FF8DA124` | `#CF365A` | `#CF365A1C` | `7.8:1` / `6.0:1` |
| **`series[7]`** | **Statistica** (Salvia) | `#9AD66C` | `#9AD66C24` | `#3C8722` | `#3C87221C` | `10.0:1` / `5.0:1` |

---

## 3. Iconografia: [`IconTile`](crates/kosmos/src/components/icon_tile.rs#L24) a 4 Taglie Semantiche
Sostituire il calcolo libero in [`IconTile`](crates/kosmos/src/components/icon_tile.rs#L58-L67) con un enum `TileSize { Xs, Sm, Md, Lg }`. Ogni tile ha sfondo `p.soft(c)`, bordo interno `1px` `c.opacity(0.20)` e icona Lucide centrata in colore pieno `c` (`stroke-width: 1.75px`).

| Taglia (`TileSize`) | Lato Tile | Raggio (`rounded`) | Lato Icona | Quando usarla (Regola tassativa) |
| :--- | :--- | :--- | :--- | :--- |
| **`Xs`** | `24px` | `7px` | `14px` | Inline dentro breadcrumb, chip di citazione, intestazioni di blocchi secondari («Prova tu»), righe compatte. |
| **`Sm`** | `32px` | `10px` (`r_xs`) | `16px` | Accanto all'etichetta delle `MetricTile` («Ripassi dovuti», «Giorni di fila»), voci della Command Palette (`Ctrl+K`). |
| **`Md`** | `40px` | `12px` (`r_sm`) | `20px` | Default: righe di [`ListRow`](crates/kosmos/src/components/mod.rs#L56) (fonti PDF/appunti), card del catalogo **Strumenti**, intestazione card di [`Workbench`](crates/kosmos/src/modules/mod.rs#L21). |
| **`Lg`** | `52px` | `16px` (`r_md`) | `26px` | Card principale di una **Materia** (`scard`) e stati vuoti/errore ([`EmptyState`](crates/kosmos/src/components/mod.rs#L66), [`ErrorState`](crates/kosmos/src/components/mod.rs#L66)). |

---

## 4. Movimento: Molle Analitiche, Cascata e Numeri Dinamici
Estendere [`Motion`](crates/kosmos/src/tokens.rs#L447-L469) con un generatore `Easing::spring(visual_duration_ms, bounce)` basato sulla soluzione analitica dell'oscillatore armonico sottosmorzato/critico.

* **Durate e Molle**:
  * **`fast` (`120ms`, `EaseOut`)**: hover di colore/sfondo, comparsa azioni di riga, pressione bottoni (`scale(0.97)`).
  * **`base` (`220ms`, `Spring { duration: 220ms, bounce: 0.0 }`)**: smorzamento critico senza rimbalzo per transizioni di selezione in [`Segmented`](crates/kosmos/src/components/mod.rs#L64), apertura menu/tooltip, avanzamento barre.
  * **`slow` (`360ms`, `Spring { duration: 360ms, bounce: 0.14 }`)**: ingresso di dialog, Command Palette (`translateY(-8px) scale(0.97) → 0`), finestre flottanti, toast e flip 3D delle flashcard (`520ms`, `bounce: 0.18`).
* **Hover e Pressione Card**: le card cliccabili (`Card` con `.on_click`, `.tool`, `.scard`, `.ringc`) salgono di `translateY(-2px)` in `180ms EaseOut` pasando il bordo superiore a `line_strong`; al clic tornano a `translateY(0) scale(0.985)` in `90ms`.
* **Cascata d'ingresso (`stagger`)**: al cambio schermata, i figli diretti di `Grid12` / [`CardGrid`](crates/kosmos/src/modules/mod.rs#L14) entrano con `opacity: 0 → 1` e `translateY(8px → 0)` in `320ms`, ritardati di **`35ms × min(index, 6)`** (tetto massimo `210ms`: dall'elemento 7 in poi appaiono insieme al 6°).
* **Numeri che contano (`CountUp`) e Anelli**: all'apertura di «Oggi» o al ricalcolo di una metrica, i valori in `display`/`hero` e gli archi di [`ProgressRing`](crates/kosmos/src/components/mod.rs#L60) interpolano da `0` (o dal valore precedente) al target in **`650ms`** con `ease_out_expo` (`1 - 2^(-10t)`).
* **Cosa NON animare mai**:
  1. Il cambio di tema Scuro/Chiaro (`set_dark` deve essere istantaneo a 0 ms su tutta la finestra).
  2. Lo scorrimento e il filtraggio delle righe di [`DataTable`](crates/kosmos/src/lib.rs#L23) e della Command Palette durante la digitazione.
  3. I tracciati di [`plot::`](crates/kosmos/src/lib.rs#L14) mentre l'utente trascina uno [`Slider`](crates/kosmos/src/components/mod.rs#L65) (60/120 fps in presa diretta, zero latenza).
  4. Qualsiasi animazione spaziale se `cx.reduce_motion()` è attivo (ridurre a solo cross-fade di opacità ≤ `100ms`).

---

## 5. Griglia a 12 Colonne, Densità e Layout per Contenitore

### 5.1 Griglia, Spaziature e Breakpoint del Contenitore (non della finestra)
* **Scala spaziature (base 4 px)**: `s1 = 4px`, `s2 = 8px`, `s3 = 12px`, `s4 = 16px`, `s5 = 20px`, `s6 = 24px`, `s8 = 32px`, `s10 = 40px`.
* **Parametri in [`Shape`](crates/kosmos/src/tokens.rs#L110)**:
  * `content_max_w`: alzare da `1080px` a **`1600px`** (centrato con `mx_auto`).
  * `page_pad`: **`24px`** (`16px` quando il contenitore è `Compact`).
  * **Padding di [`Card`](crates/kosmos/src/components/card.rs#L84)**: **`20px`** (`s5`) per card standard; **`24px`** (`s6`) per Hero card e Dialog; **`14px`** per card compatte (`.tool`, `.ringc`).
  * **Gutter della griglia (`Grid12`)**: **`16px`** (`s4`) orizzontale e verticale (`20px` sopra `1200px` di contenitore).
* **Breakpoint del CONTENITORE (`ContainerClass` misurata sui bounds dell'area `main`, al netto di `Rail` 236 px e `Inspector` 320 px)**:
  * **`Compact` (`W < 640px`)**: 1 colonna (`span 12`); [`AppShell`](crates/kosmos/src/modules/mod.rs#L20) passa a [`Dock`](crates/kosmos/src/components/mod.rs#L59) flottante inferiore sotto `820px` di finestra.
  * **`Medium` (`640px ≤ W < 1100px`)**: griglia attiva con affiancamenti `6+6`, `7+5` e griglie di 2–3 card (`span 6` o `span 4`).
  * **`Wide` (`W ≥ 1100px`)**: **VIETATA la colonna singola a tutta larghezza**. Ogni vista deve articolarsi su almeno 2 o 3 blocchi affiancati nella `Grid12`. Il testo di lettura è sempre vincolato a `max-w: 68ch`.

### 5.2 Architettura delle Schermate e Dashboard sulla `Grid12`
1. **Dashboard «Oggi» (Dati in primo piano e grafici)**:
   * *Riga 1*: **Hero Banner (`span 8` in Wide, `span 12` in Medium)** + **Card Costanza & Ritmo (`span 4` in Wide, `span 12` in Medium)** con una `CalendarHeatmap` (ultime 12 settimane × 7 giorni, quadratini `10px`, raggio `3px`, 5 livelli `soft(accent)`) per mostrare a colpo d'occhio la continuità di studio.
   * *Riga 2 (KPI strip)*: **3 `MetricTile` (`span 4` ciascuna)**: (a) *Ripassi dovuti* con mini `BarList` per materia; (b) *Giorni di fila* con `Tracker` a strisce degli ultimi 14 giorni; (c) *Accuratezza esercizi* con `Sparkline` a 7 giorni (`28px` di altezza, area sfumata `ok.opacity(0.18) → 0`, pallino finale `4px`) perché mostra il trend oltre al dato puntuale.
   * *Riga 3*: **Piano di oggi (`span 7`)** (timeline verticale con slot orari in `Geist Mono`) + **Dubbi OCR sugli appunti (`span 5`)** (diff inline tra formula letta e formula attesa).
   * *Riga 4*: **Padronanza Materie (`span 12`)**: 4 card affiancate (`span 3` ciascuna) con [`ProgressRing`](crates/kosmos/src/components/mod.rs#L60) da `52px` (stroke `5px`, colore `series[i]`) perché l'anello codifica il completamento verso l'esame in uno spazio quadrato compatto.
2. **«Studio» (Chat + Grafico interattivo + Contesto)**:
   * Layout asimmetrico **`span 8` (Flusso Socratico + Composer sticky)** + **`span 4` (Ispettore Contestuale sticky: `320px` min)**. Nell'ispettore: anello di padronanza del concetto, lista prerequisiti con `Pill` di stato (`solido` / `incerto`) e fonti cliccabili con pagina esatta.
3. **«Strumenti» (`Workbench`)**:
   * Selettore superiore a griglia **`span 3 × 4`** (4 strumenti per riga); sotto, banco di lavoro diviso **`span 5` (CAS simbolico passo-passo)** + **`span 7` (Canvas di simulazione/grafico interattivo + 3 `Readout` numerici in riga)**.

---

## 6. Componenti Chiave, Stati e Accessibilità
Ogni componente interattivo deve implementare tutti i **7 stati canonici** (verificati nella vetrina Xvfb):
* **Riposo**: fondo di livello (`surface` o `raised`), bordo `1px` `line`, `top_highlight` `line_strong`.
* **Hover**: fondo `hover` (o `primary` +3% L sul bottone primario), cursore `pointer`, testo `Ghost` da `fg2` a `fg`.
* **Focus visibile (Tastiera)**: anello esterno nitido `2px solid accent` con `offset: 2px` (mai rimuovere l'outline).
* **Attivo / Premuto**: fondo `press`, `scale(0.97)` per bottoni, `inset 0 0 0 2px accent` per card selezionabili (`.tool`).
* **Disabilitato**: `opacity: 0.45`, sfondo congelato al livello di riposo, nessun hover/clic.
* **Caricamento**: [`Skeleton`](crates/kosmos/src/components/mod.rs#L66) con pulsazione sinusoidale (`opacity 0.4 ↔ 0.85` in `1400ms`) o spinner circolare `14px` (`stroke 2px accent`) accanto alla percentuale in `Geist Mono`.
* **Vuoto / Errore**: [`EmptyState`](crates/kosmos/src/components/mod.rs#L66) / [`ErrorState`](crates/kosmos/src/components/mod.rs#L66) centrati con `IconTile::Lg` (`Tone::Neutral` per vuoto, `Tone::Err` per errore), titolo `title` (`19px`), descrizione `body` (`max-w: 42ch`, `fg2`) e bottone di recupero diretto.
* **Usabilità, Scorciatoie e Touch Target**:
  * Target minimo **`44×44px`** per righe (`row_h: 44px`), voci [`Dock`](crates/kosmos/src/components/mod.rs#L59) e bottoni `lg`; area di hit espansa a `44px` sugli slider.
  * Scorciatoie globali: `Ctrl+K` (Command Palette), `Ctrl+1..6` (Sezioni della Rail), `Spazio` (Gira flashcard in Ripasso), `1..4` (Valuta flashcard: *Di nuovo, Difficile, Bene, Facile*), `Ctrl+Invio` (Verifica esercizio / Calcola nel CAS), `Esc` (Chiude overlay/finestra flottante).

---

## 7. Le 4 «Firme» Visive di Athena (Zero Effetti Vietati)
1. **Bordo Speculare Zenitale + Luce d'Angolo (`Corner Aura`)**: senza `backdrop-filter`, ogni [`Card`](crates/kosmos/src/components/card.rs#L9) combina un filetto superiore `1px` `line_strong` con, nelle Hero card e nelle card Materia (`scard`), una banda superiore di `88px` sfumata con `linear_gradient(135deg, c.opacity(0.22), transparent 65%)`.
2. **Geometria Concentrica Rigorosa ([`Shape::inner`](crates/kosmos/src/tokens.rs#L154-L157))**: finestra `r_win = 30px` → card esterna `r_xl = 24px` (con padding `20px` o `12px`) → blocco interno/grafico `r_lg = 16px` → slot/input `r_sm = 12px` → bottoni e chip a pillola (`999px`). Nessun angolo interno collide mai visivamente col padre.
3. **Anelli di Padronanza con Valore Tabulare Centrale**: i [`ProgressRing`](crates/kosmos/src/components/mod.rs#L60) usano `stroke-linecap: round`, traccia di fondo `raised` e arco attivo nel colore della materia `series[i]`, con la percentuale in `Geist` `600` (`tnum`) iscritta al centro.
4. **Badge di Citazione Verificata in Oro Antico (`CitePill`)**: ogni riferimento alle fonti dell'utente («Bramanti, p. 212», «Mazzoldi, cap. 4») e ogni verifica del motore CAS appare come pillola cliccabile in tinta `highlight` (`#E2BC63` su fondo `#E2BC6324`) che apre una `HoverCard` (ritardo `500ms` in apertura, `250ms` in chiusura) con l'estratto della pagina originale.

---

## 8. Traduzione per `riftgate_mono` ([`mono.rs`](crates/kosmos/src/presets/mono.rs)): Denso, Tecnico, Zero Decorazione
`riftgate_mono` condivide l'architettura `Grid12`, `ContainerClass` e `TypeScale`, ma applica questi override netti:

| Dimensione | `athena` (Accademico & Tattile) | `riftgate_mono` (Strumentale & Denso) |
| :--- | :--- | :--- |
| **Scala Tipografica (`TypeScale`)** | `11.5 / 13 / 14.5 / 16.5 / 19 / 24 / 30 / 38 px` | Compressa (~1,18): `10.5 / 12 / 13 / 14.5 / 16 / 19 / 22 / 28 px`. |
| **Superfici e Bordi** | Gradiente zenitale + `top_highlight` + `card_shadow: true`. | Tinta piatta pura (`#111111` / `#FAFAFA`), **zero gradienti decorativi**, `card_shadow: false`, bordo perimetrale `1px solid line` (`#FFFFFF13`). |
| **Raggi (`r_xs..r_win`) e Controlli** | Morbidi (`9 / 12 / 16 / 20 / 24 / 30 px`), `pill_controls: true`. | Tecnici e taglienti (`4 / 6 / 8 / 10 / 12 / 14 px`), `pill_controls: false`. |
| **Densità e Spaziature** | `control_h: 38px`, `row_h: 44px`, card pad `20px`, gap `16px`. | `control_h: 30px`, `row_h: 36px`, card pad `14px`, gap `12px`, `list_row_divider: true`. |
| **Palette Serie (`series[0..8]`)** | 8 tinte cromatiche equipotenti in OKLCH. | Monocromatica + Ciano tecnico: `[#38D9FF, #E5E5E5, #A3A3A3, #5AA2FF, #3ECF6E, #E5A50A, #737373, #38D9FF8C]`. |
| **Movimento (`Motion`)** | `120 / 220 / 360 ms`, `appear: Spring (bounce 0.14)`. | Scattante e secco: `90 / 150 / 240 ms`, `appear: EaseOut (bounce 0.0)`, `list_row_hover_instant: true`. |

---

## 9. Cosa Evitare Tassativamente
* **Mai** usare `title` (`15px`) quasi indistinguibile da `body` (`14px`): il salto tra corpo e titolo di card deve essere di almeno `+4.5px` (`14.5px` → `19px`) più il cambio di peso (`400` → `600`).
* **Mai** lasciare card o testo spalmati su 1 colonna sopra `1100px` di contenitore, né righe di prosa oltre `70ch`.
* **Mai** usare bianco puro (`#FFFFFF`) per il testo su sfondo scuro o nero puro (`#000000`) per le superfici, né ombre nere sul bottone primario (usare `AccentGlow`).
* **Mai** affidarsi a funzionalità CSS assenti in GPUI Linux (`backdrop-filter`, `filter: blur()`, `mix-blend-mode`, `text-shadow`).
