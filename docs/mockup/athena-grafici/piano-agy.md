# Piano Estetico ed Esecutivo: Grafici Unificati, Area di Lavoro 2D/3D/Fisica e Tastiera Matematica (Athena)

---

## 1. Direzione Estetica: «Laboratorio Cartesiano Tattile»

Estendiamo la direzione **Studio Astronomico Tattile** già approvata in [`piano-agy.md`](docs/mockup/athena-v2/piano-agy.md#L3-L5) e nei mockup di [`docs/mockup/athena-v2/`](docs/mockup/athena-v2/linguaggio.html) al dominio dell'esplorazione matematica e fisica interattiva:

* **Precisione strumentale e calore accademico**: l'area grafica non deve sembrare una vecchia applicazione Java/Swing né un foglio bianco sterile da browser, ma un **banco ottico ad alto contrasto** in cui il piano cartesiano (`--bg` `#0E1117` nello scuro, `#F5F7FA` nel chiaro) è incorniciato da pannelli stratificati in spazio OKLCH (`--surface` → `--raised` → `--float`) con filetti superiori speculari da `1px` (`--hl`) e bordi nitidi (`--line`, `--line2`).
* **Le formule come tipografia editoriale viva**: l'editor algebrico strutturato rifiuta l'aspetto da "campo di testo monospace da programmazione" e adotta la resa tipografica di un manuale universitario moderno (**Bramanti-Pagani-Salsa** incontrano **Desmos** e **Linear**): variabili in **serif matematico corsivo** (`1.08em`), operatori e funzioni in tondo proporzionale, cifre tabulari (`tnum`) per coordinate ed esiti, frazioni e radici composte bidimensionalmente sul posto.
* **Continuità senza cuciture dal messaggio al tutto schermo**: lo stesso componente `GraphView` vive incorporato nella chat di [`studio-v3.html`](docs/mockup/athena-v2/studio-v3.html#L502-L509) e nella griglia risultati di [`banco.html`](docs/mockup/athena-v2/banco.html#L424-L427), e si espande nell'Area di lavoro a tutto schermo mantenendo colori delle serie (`--s0..--s7`), punti notevoli e stato del motore.

---

## 2. Design Token, Palette delle Curve e Tipografia Matematica

Tutti i file in `docs/mockup/athena-grafici/` devono importare **esattamente** il blocco `:root` di [`linguaggio.html`](docs/mockup/athena-v2/linguaggio.html#L10-L20), speculare a [`crates/kosmos/src/presets/athena.rs`](crates/kosmos/src/presets/athena.rs#L12-L125).

### 2.1 Superfici, Testi, Accenti e Contrasti WCAG AA

| Token CSS / Kosmos | Scuro (Hex) | Chiaro (Hex) | Contrasto su `surface` (Scuro / Chiaro) | Ruolo nel Sistema Grafici e Tastiera |
| :--- | :--- | :--- | :--- | :--- |
| **`--desk`** (`p.desk`) | `#090B10` | `#DCE1EA` | — | Cornice esterna fuori dalla finestra `.win`; sfondo profondo del canvas 3D. |
| **`--bg`** (`p.bg`) | `#0E1117` | `#F5F7FA` | — | **Sfondo del canvas 2D e Fisico**, scafo della finestra, slot disabilitati, barra anteprima CAS. |
| **`--surface`** (`p.surface`) | `#151922` | `#FFFFFF` | `1.0:1` | Card della Vista Algebra, righe algebriche libere, barra di stato inferiore, tasti operatore della tastiera. |
| **`--raised`** (`p.raised`) | `#1C222E` | `#EEF1F6` | — | Righe algebriche dipendenti, barra legenda sotto `GraphView`, tasti numerici/variabile della tastiera, tracce slider. |
| **`--float`** (`p.float`) | `#212836` | `#FFFFFF` | — | Barra flottante sul `GraphView`, menu a tendina degli strumenti, dock della tastiera matematica, dialog modifiche non salvate. |
| **`--hover`** (`p.hover`) | `#262E3E` | `#E6EAF2` | — | Hover su righe algebra, tasti tastiera e strumenti della barra. |
| **`--press`** (`p.press`) | `#2D3648` | `#DCE2ED` | — | Stato premuto di tasti tastiera (`scale(0.96)`) e bottoni barra. |
| **`--line`** (`p.line`) | `#FFFFFF12` | `#10182814` | — | **Griglia cartesiana secondaria (minor grid)** `1px`, divisori tra righe algebra. |
| **`--line2`** (`p.line_strong`) | `#FFFFFF22` | `#10182824` | — | **Griglia cartesiana principale (major grid)** `1px`, contorno tasti tastiera, bordo popover/dock. |
| **`--fg`** (`p.fg`) | `#EEF1F7` | `#111520` | **15.5:1** / **18.2:1** (AAA) | Formule nell'editor strutturato, etichette punti sul canvas (`A`, `Min`), simboli sui tasti principali. |
| **`--fg2`** (`p.fg2`) | `#A7AEBD` | `#4B5465` | **7.9:1** / **7.6:1** (AAA) | **Assi cartesiani X/Y (`1.2px`)**, numeri delle tacche, valori calcolati in riga (`≈ 1,732`), icone barra a riposo. |
| **`--fg3`** (`p.fg3`) | `#7E8698` | `#6B7384` | **4.8:1** / **4.8:1** (AA) | Occhielli (`PUNTI NOTEVOLI`), unità di misura, coordinate in barra di stato, valore ignoto/non definito (`—`). |
| **`--accent`** (`p.accent`) | `#86B8FF` | `#2F6BDB` | **8.6:1** / **4.9:1** (AA) | Glauco Athena (`--onacc`: `#0B1730` scuro / `#FFFFFF` chiaro). Strumento attivo, cursore matematico, tasto `Invio`, bottone `Salva`. |
| **`--gold`** (`p.highlight`) | `#E2BC63` | `#A87A16` | **9.5:1** / **4.7:1** (AA) | Badge di verifica simbolica del CAS, punti notevoli agganciati, citazioni. |
| **`--ok`** (`p.ok`) | `#5DD6A2` | `#14935F` | **9.8:1** / **4.6:1** (AA) | Badge «Verificato dal motore», valore esatto simbolico confermato. |
| **`--warn`** (`p.warn`) | `#F2B65A` | `#B9740B` | **9.2:1** / **4.5:1** (AA) | Pallino «Modifiche non salvate», oggetto **non definito** (es. intersezione sparita). |
| **`--err`** (`p.err`) | `#FF8080` | `#D33A3A` | **7.4:1** / **5.1:1** (AA) | Errore di sintassi/parse in riga algebra e nella barra della tastiera, azione «Scarta modifiche». |

### 2.2 Palette Categorica delle Curve (`--s0..--s7` / `Palette::series[0..8]`)

Le 8 tinte iso-luminose in OKLCH (`L ≈ 0.77` scuro, `L ≈ 0.55` chiaro) garantiscono contrasto `≥ 4.6:1` sia su `--bg` (canvas) sia su `--surface` (vista algebra). L'assegnazione cromatica segue un ordine semantico deterministico:

| Token | Nome Tinta | Scuro (Pieno) | Chiaro (Pieno) | Fondo `soft` (14% S / 11% C) | Assegnazione Semantica nei Grafici 2D / 3D / Fisica | Stile Tratto Predefinito |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **`--s0`** | **Glauco** | `#86B8FF` | `#2F6BDB` | `#86B8FF24` / `#2F6BDB1C` | **Funzione primaria $f(x)$**, superficie primaria $z=f(x,y)$, traiettoria $x(t)$ in Fisica. | Continuo `2.5px` (`stroke-linecap: round`) |
| **`--s1`** | **Corallo** | `#FF9F70` | `#C8501A` | `#FF9F7024` / `#C8501A1C` | **Seconda funzione $g(x)$** o **derivata prima $f'(x)$**, vettore accelerazione $\vec{a}$, asse $X$ nella triade 3D. | Continuo `2.5px` (o tratteggiato `6 4` se derivata automatica) |
| **`--s2`** | **Giada** | `#6FD8C6` | `#0C7F6D` | `#6FD8C624` / `#0C7F6D1C` | **Costruzioni geometriche**: retta tangente $t$, piano tangente 3D, vettore velocità $\vec{v}(t)$, asse $Y$ 3D. | Continuo `2.0px` |
| **`--s3`** | **Orchidea** | `#E596DA` | `#B03E97` | `#E596DA24` / `#B03E971C` | **Terza curva $h(x)$**, luogo geometrico / traccia, punti d'intersezione o estremi vincolati. | Continuo `2.2px` |
| **`--s4`** | **Oro antico** | `#E2BC63` | `#966C10` | `#E2BC6324` / `#966C101C` | **Asintoti** (verticali, orizzontali, obliqui), **curve di livello** $f(x,y)=k$, energia potenziale $U(t)$. | Tratteggiato `7 5`, spessore `1.8px` |
| **`--s5`** | **Indaco** | `#A99BFF` | `#6350DF` | `#A99BFF24` / `#6350DF1C` | **Rette di test / Piani secanti** (es. $y = c$ in [`studio-v3.html`](docs/mockup/athena-v2/studio-v3.html#L505)), normale alla superficie $\vec{n}$. | Tratteggiato `6 4`, spessore `1.8px` |
| **`--s6`** | **Rubino** | `#FF8DA1` | `#CF365A` | `#FF8DA124` / `#CF365A1C` | **Vettori forza $\vec{F}$**, punti di discontinuità / singolarità, vincoli fisici. | Continuo `2.2px` con freccia terminale |
| **`--s7`** | **Salvia** | `#9AD66C` | `#3C8722` | `#9AD66C24` / `#367A1E1C` | **Aree integrali $\int_a^b f(x)\,dx$**, regioni di soluzione di disequazioni, famiglia parametrica. | Riempimento `opacity: 0.22` + bordo `1.8px` |

### 2.3 Scala Tipografica UI e Tipografia Matematica Strutturata (`.math-editor`)

La scala UI mantiene gli 8 gradini di [`linguaggio.html`](docs/mockup/athena-v2/linguaggio.html#L11-L13) (`eyebrow: 11.5px/16px 600`, `small: 13px/18px 400`, `body: 14.5px/22px 400`, `lead: 16.5px/26px 400`, `title: 19px/26px 600`, `heading: 24px/30px 600`, `display: 30px/36px 600`, `hero: 38px/44px 700`) con **Geist** (`--font`) e **Geist Mono** (`--mono`).

#### Come far sembrare l'Editor Strutturato tipografia matematica vera (e non un `<input>` di testo)
Per ottenere la qualità tipografica già visibile nelle formule statiche di [`studio-v3.html`](docs/mockup/athena-v2/studio-v3.html#L234-L236), ogni formula nell'editor strutturato della Vista Algebra, della barra di anteprima della tastiera e delle legende deve seguire queste **7 regole tipografiche esecutive**:

1. **Separazione dei font per ruolo grammaticale**:
   * **Variabili e costanti letterali** ($x, y, z, t, a, b, f, g, \alpha, \theta$): font serif matematico in corsivo:
     ```css
     .m-var { font-family: "STIX Two Math", "Cambria Math", "Latin Modern Math", Georgia, "Times New Roman", serif; font-style: italic; font-size: 1.12em; letter-spacing: 0.01em; color: var(--fg); }
     ```
   * **Funzioni nominative e operatori testuali** ($\sin, \cos, \tan, \ln, \log, \lim, \max, \det$): font UI o serif **in tondo** (`font-style: normal; font-weight: 500; font-size: 0.98em`), seguito da uno spazio sottile (`margin-right: 2px`).
   * **Cifre e coefficienti numerici** ($2, 3,14, -5$): `var(--font)` in tondo `font-weight: 400; font-variant-numeric: tabular-nums`.
   * **Segno meno reale**: usare sempre il glifo matematico `−` (`U+2212`), mai il trattino corto ASCII `-`.
2. **Spaziatura orizzontale contestuale (kerning matematico)**:
   * Relazioni binarie (`=`, `<`, `>`, `≤`, `≥`, `≠`, `∈`, `⇒`): `margin: 0 5px; color: var(--fg2)`.
   * Operatori binari (`+`, `−`, `±`): `margin: 0 3.5px; color: var(--fg)`.
   * Moltiplicazione implicita ($3x^2$, $2\sin x$): `margin-left: 1px` tra coefficiente e variabile; punto mediano `·` (`U+00B7`) con `margin: 0 2px`.
3. **Frazioni impilate vere (`.m-frac`)**:
   * Contenitore `display: inline-flex; flex-direction: column; align-items: center; vertical-align: middle; margin: 0 3px`.
   * Numeratore e denominatore a `font-size: 0.86em; line-height: 1.15; padding: 0 4px`.
   * Filetto di frazione (vinculum): `width: 100%; height: 1.25px; background: var(--fg); margin: 2px 0; border-radius: 1px`.
4. **Radici con cielo elastico (`.m-sqrt`)**:
   * `display: inline-flex; align-items: stretch; vertical-align: middle; margin: 0 2px`.
   * Glifo radicale SVG a sinistra (`width: 9px`, tratto `1.3px` che si raccorda in alto) + contenuto radicando con `border-top: 1.25px solid var(--fg); padding: 1px 4px 0 2px`.
5. **Esponenti e pedici strutturati (`.m-sup`, `.m-sub`)**:
   * `.m-sup`: `font-size: 0.74em; line-height: 1; vertical-align: 0.52em; margin-left: 1px`.
   * `.m-sub`: `font-size: 0.72em; line-height: 1; vertical-align: -0.24em; margin-left: 1px`.
6. **Parentesi elastiche (`.m-delim`)**:
   * Quando racchiudono una frazione o una matrice, le parentesi `( )`, `[ ]`, `| |` usano `align-self: stretch; display: inline-flex; align-items: center; font-size: 1.35em; font-weight: 300; color: var(--fg2)`.
   * La coppia di parentesi che contiene il cursore attivo si illumina in `color: var(--accent); background: color-mix(in srgb, var(--accent) 10%, transparent); border-radius: 3px`.
7. **Cursore strutturale e segnaposto vuoti (`⬚` `.m-slot`)**:
   * Il cursore non è una barretta browser grigia, ma un filetto verticale `width: 2px; height: 1.15em; background: var(--accent); border-radius: 1px; box-shadow: 0 0 6px var(--accent)` posizionato esattamente nel nodo dell'albero della formula (es. dentro il denominatore).
   * Il sotto-blocco attivo (es. l'esponente in cui si sta scrivendo) ha un tenue alone di contesto: `background: color-mix(in srgb, var(--accent) 12%, transparent); border-radius: 4px; padding: 0 2px`.
   * Un argomento ancora vuoto (es. appena premuto il tasto frazione `a/b` o integrale $\int_\square^\square$) è un rettangolo `.m-slot`: `display: inline-block; width: 14px; height: 17px; border-radius: 4px; border: 1.5px dashed var(--fg3); background: color-mix(in srgb, var(--raised) 80%, transparent); vertical-align: middle`. Se il cursore è dentro lo slot vuoto: `border-color: var(--accent); border-style: solid; background: var(--accent-soft)`.

### 2.4 Spaziature, Raggi Concentrici (`Shape::inner`), Ombre e Motion

* **Spaziature**: multipli di `4px` (`4, 8, 10, 12, 14, 16, 20, 24px`). `--ctl-h: 38px`, `--row-h: 44px`, `--pad: 20px`, `--gutter: 16px`.
* **Raggi concentrici**:
  * Finestra `.win`: `--r-win: 30px`
  * Pannelli principali / Card / Dock tastiera flottante: `--r-xl: 24px`
  * Barra strumenti tutto schermo / Contenitore `GraphView` (`.fig`): `--r-lg: 20px`
  * Righe della Vista Algebra / Canvas interno / Popover menu: `--r-md: 16px`
  * Campi input / Pill di gruppo strumenti: `--r-sm: 12px`
  * Tasti della tastiera matematica / Bottoni icona quadrati: `--r-xs: 9px`
* **Ombre**:
  * `--sh-card`: `0 1px 1px #00000040, 0 6px 14px -6px #00000073` (scuro) / `0 1px 1px #1E28460D, 0 6px 14px -6px #1E28461F` (chiaro) + `inset 0 1px 0 var(--hl)`.
  * `--sh-float`: `0 24px 64px -12px #000000A0` (scuro) / `0 24px 60px -14px #1E284659` (chiaro) per popover strumenti, dock tastiera e dialog.
  * `--sh-glow`: `0 8px 20px -6px color-mix(in srgb, var(--accent) 38%, transparent)` su `Salva` attivo, `Play` simulazione e tasto `Invio`.
* **Motion**:
  * `--d-fast: 120ms` (`cubic-bezier(.16,1,.3,1)`): hover di tasti, pillole legenda, comparsa barra sul grafico.
  * `--d-base: 220ms` (`--ease`): apertura/chiusura della Vista Algebra (`width: 320px ↔ 0px`), cambio scheda della tastiera, apertura menu famiglia strumenti.
  * `--d-slow: 360ms` (`--spring: cubic-bezier(.34,1.45,.5,1)`): salita del dock della tastiera matematica (`translateY(16px) → 0`), apertura dialog modifiche non salvate.
  * **`0ms` (presa diretta a 60/120 fps)**: trascinamento di slider in Vista Algebra, pan/zoom del canvas 2D/3D, scrub della barra temporale della simulazione fisica.

---

## 3. Punti di Riuso Tassativo dai Mockup v2 Esistenti

Non reinventare alcuno dei seguenti blocchi: vanno copiati tali e quali dai mockup in [`docs/mockup/athena-v2/`](docs/mockup/athena-v2/):

1. **Guscio della finestra (`AppShell`)**: `.win` (`border-radius: var(--r-win)`, `border: 1px solid var(--line2)`), `.titlebar` (`height: 46px`, `.tb-brand` con `.owl` `26×26px`, `.tb-nav` con frecce indietro/avanti `30×30px`, `.crumb`, `.srch` `264×32px` con `Ctrl K`, toggle tema `#theme`, `.avatar` `28×28px` `"MR"`) e `.rail` (`204px` in Banco, `64px` compatta a sole icone in Studio e nell'Area di lavoro a tutto schermo), identici a [`studio-v3.html`](docs/mockup/athena-v2/studio-v3.html#L433-L438) e [`banco.html`](docs/mockup/athena-v2/banco.html#L355-L370).
2. **Architettura a 3 pannelli dello Studio (`ThreePane` / `.nb`)**: `.p-src` (`288px`), `.p-chat` (`flex: 1`, colonna `.dw` `max-width: 720px`), `.p-stu` (`312px`), comprimibili a strisce `.mini` da `56px`, più la barra `.lez` della lezione guidata e il `.cmp` (composer `min-height: 52px`, `border-radius: var(--r-xl)`), identici a [`studio-v3.html`](docs/mockup/athena-v2/studio-v3.html#L164-L182).
3. **Intestazione e piede di `FigureCard` (`.fig`, `.fig-h`, `.fig-f`)**: l'header della figura in chat (`.tile.xs.t0` `24×24px` + titolo `13px semibold` + `.chip.ok` «Calcolato dal motore» + bottone `.fadd` «Aggiungi al quaderno» / «Nel quaderno») e la didascalia `.fig-f` con icona `lightbulb` in `--accent`, identici a [`studio-v3.html`](docs/mockup/athena-v2/studio-v3.html#L258-L274).
4. **Layout del Banco Strumenti (`Workbench v2`)**: la barra superiore `.bar` (`min-height: 56px`, `.r-xl`, bottone indietro `.ib.sq`, `.tile.md`, titolo + sottotitolo, `.chip.acc.cat`, bottoni `?`, `settings-2` col popover impostazioni di calcolo e CTA `.btn.pri` `Esegui Ctrl ↵`), la card `.fields` a 12 colonne con `.fld`, `.inp`, `.hc` (`HoverCard` dell'icona `ⓘ`) e la griglia `.res` (`5+7` colonne: `.r-ris` `span 5`, `.r-graf` `span 7; grid-row: span 2`, `.r-con` `span 5`, `.r-pas` `span 12`) più la `.guide` laterale da `300px`, identici a [`banco.html`](docs/mockup/athena-v2/banco.html#L266-L340).

---

## 4. Specifica dei Componenti e delle Schermate (`docs/mockup/athena-grafici/`)

### 4.1 `GraphView` Incorporato (Chat dello Studio, Banco Strumenti, Esito Strumento)

Il componente `GraphView` sostituisce gli `<svg>` statici dentro `.fig` in [`studio-v3.html`](docs/mockup/athena-v2/studio-v3.html#L502-L509) e `.plot` dentro `.r-graf` in [`banco.html`](docs/mockup/athena-v2/banco.html#L424-L427) (es. per lo **Studio di funzione** $f(x) = x^3 - 3x$ con dominio, zeri $(\pm\sqrt{3}, 0)$, massimo $(-1, 2)$, minimo $(1, -2)$, flesso $(0, 0)$ e tangente).

```
┌────────────────────────────────────────────────────────────────────────────┐
│ [📈] Studio di f(x) = x³ − 3x            [✓ Calcolato dal motore] [+ Quad.]│ ← .fig-h (42px, surface)
├────────────────────────────────────────────────────────────────────────────┤
│      y ↑                                  ┌──────────────────────────────┐ │
│      2 ┼───────● Max(−1, 2)               │ [⊡] [−] [+] [≡] │ [⧉] [↓] [⤢]│ │ ← Barra flottante (top:10px, right:10px)
│        │      ╱ ╲                         └──────────────────────────────┘ │
│  ──────┼─────●───●──────●──────→ x                                         │
│    −√3 │        (0,0)   │  √3                                              │ ← Canvas (--bg, h: 280px in Chat,
│     −2 ┼────────────────● Min(1, −2)                                       │   360px nel Banco)
│        │                                                                   │
├────────────────────────────────────────────────────────────────────────────┤
│  [━━ f(x) = x³ − 3x]   [╌╌ f'(x) = 3x² − 3]   [● Punti notevoli (5)]       │ ← Legenda compatta (min-h: 38px)
└────────────────────────────────────────────────────────────────────────────┘
```

#### Misure, Posizionamento della Barra e Discrezione
* **Altezza del Canvas (`.gv-canvas`)**:
  * In un messaggio della Chat dello Studio: `height: 280px` (o `230px` quando due grafici sono affiancati in `.pair`).
  * Nella card `.r-graf` (`span 7`) del Banco Strumenti: `height: 360px` (`max-height: 400px` sotto `1100px`).
  * Sfondo `--bg` (`#0E1117` scuro / `#F5F7FA` chiaro), griglia secondaria `--line` (`1px`, passo 1 unità), griglia principale `--line2` (`1px`, passo 5 unità), assi X/Y `--fg2` (`1.2px`), etichette tacche `11px Geist Mono tabular-nums` in `--fg2`.
* **Dove sta la barra minima e quanto è discreta (`.gv-bar`)**:
  * **Posizione**: sovrapposta **in alto a destra dentro il canvas** (`position: absolute; top: 10px; right: 10px; z-index: 4`). Non ruba spazio verticale fuori dal grafico.
  * **Aspetto e discrezione**: pillola compatta `height: 32px; padding: 2px; gap: 2px; border-radius: var(--r-sm)` (`12px`), `background: var(--float)`, `border: 1px solid var(--line2)`, `box-shadow: inset 0 1px 0 var(--hl), var(--sh-card)`.
  * **Regola di visibilità**: **sempre visibile a riposo con peso visivo ridotto (`opacity: 0.86`)**, e passa a **`opacity: 1.0`** con bordo `--line2` pieno al passaggio del mouse sul grafico (`.gv-wrap:hover .gv-bar`) o con focus da tastiera (`.gv-wrap:focus-within .gv-bar`).
    * *Perché non nasconderla a `opacity: 0` a riposo?* Perché in uno screenshot di verifica (`scatta.sh`), su schermo touch o al primo sguardo lo studente deve percepire immediatamente che il grafico è vivo e apribile a tutto schermo (`⤢`), mentre l'altezza contenuta a `32px` nell'angolo superiore destro non copre mai l'origine né i punti notevoli centrali.
  * **Bottoni della barra** (7 `IconButton` da `28×28px`, `border-radius: 9px`, icona Lucide `15×15px`, `stroke-width: 1.75`, colore `--fg2` → `--fg` in hover, `--accent` su `--accent-soft` se attivo), divisi in due gruppi da un filetto verticale `1px × 16px` (`background: var(--line2)`):
    1. `Adatta vista` (icona `maximize-2` o `scan`, tooltip `"Adatta vista (0)"`)
    2. `Zoom −` (icona `minus`, tooltip `"Riduci zoom (−)"`)
    3. `Zoom +` (icona `plus`, tooltip `"Ingrandisci (+)"`)
    4. `Mostra/nascondi legenda` (icona `list`, `aria-pressed="true"`, tooltip `"Legenda"`)
    5. *Filetto divisore `1px`*
    6. `Stacca in finestra` (icona `external-link` o `picture-in-picture-2`, tooltip `"Stacca in finestra"`)
    7. `Esporta` (icona `download`, apre piccolo menu `SVG` / `PNG` / `Copia scena` / `Aggiungi al quaderno`)
    8. **`Apri area a tutto schermo`** (icona `expand`, colore `--accent`, `background: var(--accent-soft)`, tooltip `"Apri nell'area di lavoro (F)"`).
* **Legenda compatta sotto il canvas (`.gv-leg`)**:
  * Fascia inferiore `min-height: 38px; padding: 6px 12px; background: var(--surface); border-top: 1px solid var(--line); display: flex; flex-wrap: wrap; align-items: center; gap: 6px 8px`.
  * Ogni voce è un bottone-chip interattivo (`.gv-chip`): `height: 26px; padding: 0 10px 0 8px; border-radius: 999px; background: var(--raised); border: 1px solid var(--line); display: inline-flex; align-items: center; gap: 7px; font: var(--small); color: var(--fg); transition: opacity var(--d-fast), background var(--d-fast)`.
  * Contenuto del chip:
    * **Pastiglia colore**: per una curva continua è una barretta `width: 14px; height: 3.5px; border-radius: 2px; background: var(--c)`; per una curva tratteggiata (es. $f'(x)$ o asintoto) sono due segmenti `6px + 4px`; per il gruppo «Punti notevoli» è un pallino `width: 8px; height: 8px; border-radius: 50%; background: var(--gold)`.
    * **Nome + Espressione tipografata**: `<span class="math"><i>f</i>(<i>x</i>) = <i>x</i><sup>3</sup> − 3<i>x</i></span>`.
  * **Stato nascosto (clic sulla voce, `aria-pressed="false"`)**: `opacity: 0.42; background: transparent; border-style: dashed`, la pastiglia colore diventa vuota (`background: transparent; box-shadow: inset 0 0 0 1.5px var(--c)`), e la curva corrispondente scompare dal canvas.
* **Marcatori sul canvas ed Hover (Tooltip di punto)**:
  * I punti notevoli sul canvas hanno `r="5"`, riempimento nel colore della serie (o `--gold` per estremi/flessi), bordo esterno `2px solid var(--bg)` per staccarli dalla curva.
  * Al passaggio del mouse su un punto o lungo la curva (mirino magnetico): compare un `OverlayCard` compatto (`padding: 6px 10px; border-radius: var(--r-xs) 9px; background: var(--float); border: 1px solid var(--line2); box-shadow: var(--sh-card); font: 500 12px/1.3 var(--mono)`) con etichetta e valore esatto: `Minimo locale · (1 , −2)`.

---

### 4.2 Area di Lavoro a Tutto Schermo 2D (Stile GeoGebra Moderno)

Si apre cliccando `[⤢]` su qualsiasi `GraphView`. Mantiene la `.titlebar` di `46px` (con breadcrumb `Studio › Analisi 1 › Area grafica · f(x) = x³ − 3x` e bottone `← Torna allo Studio`) e la `.rail` compatta da `64px` (o occupa l'intera `.main` con `padding: 10px; gap: 10px; display: flex; flex-direction: column; overflow: hidden`).

```
┌──────────────────────────────────────────────────────────────────────────────────────────────────┐
│ [✨] Athena  [←][→]  Strumenti › Studio di funzione › Area grafica      [🔍 Cerca Ctrl K] [☀] [MR]│ ← Titlebar (46px)
├────┬─────────────────────────────────────────────────────────────────────────────────────────────┤
│Rail│ [◧ Algebra] [↶][↷] │ [↖ Sposta] [● Punto ▾] [📈 Analisi ▾] [📐 Costruisci ▾] [📏 Misura ▾] │
│64px│                    │                     [#] [十] [1:1] [⊡]  [Esporta ▾]  ● Non salvate [Salva]│ ← Barra Strumenti (48px)
│    ├────────────────────┼────────────────────────────────────────────────────────────────────────┤
│ ☀  │ ALGEBRA (6)   [⌨]  │                                                                        │
│ 📚 │────────────────────│                        y ↑                                             │
│ 🎓 │ [●] f(x) = x³ − 3x │                        2 ┼───────● Max(−1, 2)                          │
│ Layers  derivabile su ℝ │                          │      ╱ ╲                                    │
│ 📅 │────────────────────│                          │     ╱   ╲        t : y = 9x − 16            │
│ 🔧 │ [●] a = 2,0   [▶]  │                    ──────┼────●─────●──────●──────→ x                  │
│ ── │     −5 ●━━━━━─── 5 │                     −√3  │        (0,0)   ╱   √3                       │
│ 👤 │────────────────────│                       −2 ┼────────────────● Min(1, −2)                 │
│ ⚙  │ [●] t : y = 9x−16  │                          │               ╱● A(2, 2)                    │
│    │     tangente(f, A) │                                                                        │
│    │────────────────────│                                                                        │
│    │ [⚠] g(x) = sin(x²█ │                                                                        │
│    │     ▲ pos 7: manca)│                                                                        │
│    │────────────────────│                                                                        │
│    │ [○] P = — (Non def)│                                                                        │
│    │────────────────────│                                                                        │
│    │ 🔒 PUNTI NOTEVOLI  │                                                                        │
│    │  • Max = (−1, 2)   │                                                                        │
│    │  • Min = (1, −2)   │                                                                        │
│    │────────────────────├────────────────────────────────────────────────────────────────────────┤
│    │ [+ Aggiungi...]    │ [📐 Tangente] Tocca un punto e poi la curva  │  x = 2,000 · y = 2,000  │ ← Barra Stato (32px)
└────┴────────────────────┴────────────────────────────────────────────────────────────────────────┘
```

#### 1. Come rendere leggibile la Barra degli Strumenti Superiore con ~15 strumenti (`.ws-toolbar`)
Mostrare 15 bottoni-icona muti in fila (il difetto classico di GeoGebra Classic) costringe l'utente a indovinare le icone e manda in overflow la barra già a `1280px`.
**La soluzione**: raggruppare i 15 strumenti in **5 Famiglie Funzionali (Split-Pill con Icona + Etichetta dello strumento corrente + freccia `▾`)**.

* **Misure della barra**: `height: 48px; padding: 0 10px; background: var(--card-bg); border: 1px solid var(--line); border-radius: var(--r-lg)` (`20px`), `box-shadow: inset 0 1px 0 var(--hl), var(--sh-card); display: flex; align-items: center; gap: 6px`.
* **Zona Sinistra (Pannello e Cronologia)**:
  * Toggle Vista Algebra `[◧]` (`34×34px`, `border-radius: var(--r-xs)`, `aria-pressed="true"`, colore `--accent` su `--accent-soft` quando aperta).
  * `[↶ Annulla]` (`Ctrl+Z`) e `[↷ Ripeti]` (`Ctrl+Shift+Z`): due `IconButton` `32×32px` (`opacity: 0.4` quando lo stack è vuoto).
  * Filetto divisore verticale `1px × 22px` (`var(--line)`).
* **Zona Centrale: Le 5 Famiglie di Strumenti (Split-Pill da `height: 34px`)**:
  Ogni famiglia è una pillola `.tool-fam` (`height: 34px; border-radius: var(--r-xs)` `9px`, `background: var(--raised); border: 1px solid var(--line); display: inline-flex; align-items: center; overflow: hidden`).
  * **Bottone principale della pillola** (`padding: 0 9px; gap: 6px; height: 100%`): mostra l'**icona (`16×16px`) + il nome breve (`13px`, peso `500`) dello strumento attivo o usato per ultimo** in quella famiglia. Un clic attiva subito quello strumento.
  * **Innesco tendina `▾`** (`width: 22px; height: 100%; border-left: 1px solid var(--line); display: grid; place-items: center`): apre il `Popover` della famiglia (`width: 248px; padding: 6px; border-radius: var(--r-md)` `16px`, `background: var(--float); border: 1px solid var(--line2); box-shadow: inset 0 1px 0 var(--hl), var(--sh-float)`).
  * **Stato famiglia attiva** (`[data-active="true"]`): `background: var(--accent-soft); color: var(--accent); border-color: color-mix(in srgb, var(--accent) 42%, transparent); box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--accent) 20%, transparent)`.

| # | Famiglia (Etichetta predefinita) | Strumenti nel Menu a Tendina (`Popover`) | Icona Lucide | Scorciatoia | Suggerimento nel Menu (`11.5px fg3`) |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **1** | **Sposta** *(singolo, senza `▾`)* | **Sposta e seleziona** | `mouse-pointer` | `V` / `Esc` | Trascina il piano, i punti liberi o le etichette |
| **2** | **Punti** | • **Punto libero**<br>• **Punto su curva**<br>• **Intersezione**<br>• **Slider (Parametro)** | `circle-dot`<br>`git-commit-horizontal`<br>`crosshair`<br>`sliders-horizontal` | `P`<br>`O`<br>`I`<br>`S` | Clicca sul piano o inserisci coordinate<br>Vincola un punto a scorrere su $f(x)$<br>Clicca due curve o vicino al loro incrocio<br>Crea un parametro dinamico $a \in [\min, \max]$ |
| **3** | **Analisi** | • **Zero / Estremo**<br>• **Punti notevoli (tutti)**<br>• **Derivata $f'(x)$**<br>• **Area $\int_a^b$** | `target`<br>`sparkles`<br>`trending-up`<br>`chart-area` | `Z`<br>`N`<br>`D`<br>`A` | Trova radice, massimo o minimo vicino al clic<br>Calcola dominio, zeri, estremi, flessi e asintoti<br>Traccia la funzione derivata simbolica<br>Seleziona curva e due estremi sull'asse $x$ |
| **4** | **Costruisci** | • **Tangente**<br>• **Retta per due punti**<br>• **Perpendicolare / Parallela** | `spline`<br>`minus`<br>`move-diagonal` | `T`<br>`L`<br>`K` | Tocca una curva e un punto di tangenza<br>Tocca due punti nel piano<br>Tocca un punto e una retta di riferimento |
| **5** | **Misura** | • **Distanza / Lunghezza**<br>• **Pendenza**<br>• **Traccia (Luogo)** | `ruler`<br>`triangle-right`<br>`waypoints` | `M`<br>`G`<br>`U` | Misura $\overline{AB}$ o la distanza punto-retta<br>Mostra il triangolo $\Delta y / \Delta x$ su una retta<br>Lascia la scia di un punto al variare dello slider |

* **Zona Destra (Vista Canvas, Esportazione e Salvataggio)**:
  * 4 `IconButton` di vista (`32×32px`, `border-radius: var(--r-xs)`):
    * `[#]` **Griglia** (`grid-3x3`, `aria-pressed="true"`)
    * `[十]` **Assi** (`move`, `aria-pressed="true"`)
    * `[1:1]` **Scala uguale** (`equal`, badge `"1:1"` in `11px Geist Mono 600`, `aria-pressed="true"`)
    * `[⊡]` **Adatta** (`maximize-2`)
  * Bottone `[Esporta ▾]` (`height: 34px; padding: 0 10px; border-radius: var(--r-xs); background: var(--raised); border: 1px solid var(--line); font: 500 12.5px/1 var(--font); color: var(--fg2)`): apre menu con *Esporta SVG*, *Copia scena negli appunti*, *Aggiungi al quaderno*.
  * **Indicatore «Modifiche non salvate» + Bottone `Salva`**:
    * Quando lo stato è sporco (`dirty = true`): pillola discreta `display: inline-flex; align-items: center; gap: 6px; font: 500 12px/1 var(--font); color: var(--warn)` con pallino `7×7px` `background: var(--warn); border-radius: 50%` e testo `"Non salvate"`, affiancata dal bottone primario **`.btn.pri.sm` `[Salva]`** (`height: 34px; padding: 0 14px; border-radius: 999px; background: var(--accent); color: var(--onacc); box-shadow: var(--sh-glow)`).
    * Clic su **`[Salva]`**: apre un popover di conferma rapida ancorato sotto il bottone (`width: 280px`, `"Aggiornare il grafico nel messaggio dello Studio?"` → `[Annulla]` `[Conferma e sovrascrivi]`).
    * Quando lo stato è pulito (`dirty = false`): il pallino arancione scompare e il bottone diventa `.btn.ghost.sm` disabilitato con spunta verde `[✓ Salvato]`.

---

#### 2. Vista Algebra a Sinistra: Misure e Distinzione Visiva dei 5 Tipi di Riga (`.alg-pane`)

* **Dimensioni del pannello**: `width: 320px` (ridimensionabile trascinando il bordo destro `.splitter` `width: 5px; cursor: col-resize`, tra `min-width: 260px` e `max-width: 460px`). Richiudibile con `[◧]` (`width: 0px`, transizione `220ms var(--ease)`).
* **Superficie**: `background: var(--card-bg); border: 1px solid var(--line); border-radius: var(--r-xl)` (`24px`), `box-shadow: inset 0 1px 0 var(--hl), var(--sh-card); display: flex; flex-direction: column; overflow: hidden`.
* **Header del pannello (`.alg-h`)**: `height: 44px; padding: 0 12px 0 16px; border-bottom: 1px solid var(--line); display: flex; align-items: center; gap: 8px`. Titolo `Algebra` (`15px semibold`), contatore `.chip` (`"6"`), spacer, bottone tastiera `[⌨]` (`28×28px`, `aria-pressed`), bottone `+` (`28×28px`, aggiunge riga libera).
* **Corpo scorrevole (`.alg-list`)**: `padding: 8px; display: flex; flex-direction: column; gap: 6px; overflow-y: auto`.

##### Come distinguere a colpo d'occhio i 5 tipi di riga nella Vista Algebra

Ogni riga (`.alg-row`) ha `border-radius: var(--r-md)` (`16px`), `padding: 8px 10px`, e una colonna sinistra fissa con la **pastiglia colore-visibilità** (`.vis-dot`: bottone `22×22px`, cerchio interno `12×12px` nel colore della serie `--c`; pieno = visibile, anello vuoto `2px solid var(--c)` = nascosto sul grafico). Ecco la matrice visiva esatta per distinguere i 5 stati:

| Tipo di Riga | Sfondo e Bordo della Riga | Indicatore Laterale / Pastiglia | Riga 1: Formula (`.math-editor`) | Riga 2: Valore / Esito /Controlli | Azioni a Destra |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **1. Riga Libera**<br>*(Funzione, Punto libero, Parametro)* | `background: var(--surface)`<br>`border: 1px solid var(--line)`<br>*(In focus: `border-color: var(--accent); box-shadow: 0 0 0 3px var(--accent-soft)`)* | `.vis-dot` pieno `12×12px` in `--s0..--s7`. Nessuna barra a sinistra (o barra `3px` solo in focus). | **Editabile** col cursore strutturale.<br>Es. `f(x) = x³ − 3x` oppure `A = (2, 2)` oppure `a = 2`. | • Per funzioni: nota dominio `12px fg3` (`"derivabile su ℝ"`).<br>• Per **parametri**: **Slider inline** (`height: 24px`, estremi `-5` e `5` in `11px Geist Mono fg3`, traccia `4px` `--raised`, riempimento `--c`, cursore `14×14px`) + bottone `[▶]` animazione oscillante (`24×24px`). | `[⌨]` (in focus) + menu `[⋯]` (`26×26px`: *Duplica, Tabella valori, Stile tratto, Elimina*). |
| **2. Riga Dipendente**<br>*(Creata da strumento: Tangente, Intersezione, Derivata, Area)* | `background: var(--raised)`<br>`border: 1px solid var(--line)`<br>**`border-left: 3px solid var(--c)`** | `.vis-dot` pieno + **chip comando DSL** in alto (`11px Geist Mono`, `color: var(--fg2)`, `background: var(--surface)`, `padding: 1px 6px`, `border-radius: 5px`): es. `tangente(f, A)` o `interseca(f, g)`. | Definizione editabile cliccando sul chip comando; risultato formale in `.math` `14.5px fg`:<br>es. `t : y = 9x − 16` | **Riga del valore calcolato**:<br>• Se verificato esatto dal CAS: `<span class="m-exact">= (√3 , 0)</span>` con pillola `≈ 1,732` in `Geist Mono 12px fg2`.<br>• Se solo numerico: `≈ (1,414 , 2,000)` in `Geist Mono 12px fg2`. | Menu `[⋯]` (*Converti in oggetto libero, Mostra etichetta sul grafico, Elimina*). |
| **3. Sola Lettura (Gruppo «Punti notevoli»)**<br>*(Calcolati dallo Studio di funzione)* | Raggruppate in un contenitore `.alg-grp` con header collassabile (`eyebrow 11.5px uppercase fg3`: `🔒 PUNTI NOTEVOLI · 5`).<br>Ogni sottoriga: `background: color-mix(in srgb, var(--raised) 50%, var(--bg))`<br>**`border: 1px dashed var(--line2)`** | Pallino `.vis-dot` piccolo (`10×10px`, `--gold` per estremi/flessi, `--s0` per zeri) + icona lucchetto/motore `12px fg3`. | **Non editabile** (`cursor: default`).<br>Etichetta ruolo + nome punto:<br>`Max` `M₁`, `Min` `M₂`, `Flesso` `F`, `Zero` `Z₁, Z₂`. | Valore esatto + approssimato su una sola riga compatta (`height: 32px`):<br>`M₁ = (−1 , 2)` · `<span class="fg3">f''(−1) = −6 &lt; 0</span>`<br>`Z₁ = (−√3 , 0)` · `<span class="mono fg2">≈ −1,732</span>` | Bottone `[📌]` (`24×24px`, mostra/fissa il fumetto delle coordinate sul canvas). Nessun tasto elimina. |
| **4. Errore di Parse**<br>*(Sintassi incompleta o errata)* | `background: color-mix(in srgb, var(--err) 7%, var(--surface))`<br>`border: 1px solid color-mix(in srgb, var(--err) 45%, transparent)`<br>**`border-left: 3px solid var(--err)`** | Al posto del `.vis-dot`: icona **`triangle-alert`** (`16×16px`, `color: var(--err)`). | Il token errato o il punto d'interruzione ha sottolineatura `border-bottom: 2px solid var(--err)` e sfondo `color-mix(in srgb, var(--err) 20%, transparent)`: es. `g(x) = sin(x²`<span style="color:#FF8080">`_`</span> | **Banner d'errore in riga** (`font: 12px/1.35 var(--font); color: var(--err); display: flex; flex-direction: column; gap: 4px`):<br>• Posizione e motivo: `"Pos. 11: manca «)» per chiudere sin(…"`<br>• **Chip di correzione rapida cliccabile**: `[✨ Correggi in sin(x²)]` (`height: 22px; padding: 0 8px; border-radius: 6px; background: color-mix(in srgb, var(--err) 16%, transparent); color: var(--fg)`). | Bottone `[✕]` per annullare la modifica o svuotare la riga. |
| **5. Oggetto Non Definito**<br>*(Es. intersezione sparita muovendo lo slider $a$)* | `background: var(--surface)`<br>**`border: 1px dashed color-mix(in srgb, var(--warn) 45%, var(--line2))`**<br>**`border-left: 3px solid var(--warn)`** | `.vis-dot` tratteggiato vuoto (`border: 1.5px dashed var(--fg3)`). | Comando d'origine conservato in `--fg2`:<br>`P = interseca(f, y = a)` | **Valore ignoto Kosmos** (`fg3` con `—`):<br>`<span class="mono fg3">P = —</span>` + **Motivo esplicito in `--warn`** (`12px`):<br>`"Non definito: la retta y = 4,2 non interseca l'arco selezionato"` | Menu `[⋯]` (*Riporta lo slider a un valore valido `a = 1,5`, Elimina*). |

* **Riga finale «+ Aggiungi» (`.alg-add`)**:
  * In fondo alla lista: `height: 40px; padding: 0 12px; border-radius: var(--r-md)` (`16px`), `border: 1px dashed var(--line2); background: transparent; color: var(--fg2); display: flex; align-items: center; gap: 8px; font: var(--small)`.
  * Cliccandola si trasforma immediatamente in una nuova **Riga Libera** col cursore `.math-editor` attivo e apre (se era chiusa su touch o se premuto `[⌨]`) la tastiera matematica.

#### 3. Barra di Stato in Basso (`.ws-status`)
* **Misure**: `height: 32px; padding: 0 14px; border-radius: var(--r-md)` (`16px`), `background: var(--surface); border: 1px solid var(--line); display: flex; align-items: center; gap: 12px; font: var(--small)`.
* **Sinistra (Strumento attivo + Suggerimento contestuale)**:
  * Pillola strumento: `IconTile::Xs` (`20×20px`, tinta `--accent`) + nome strumento in `600 12.5px var(--font); color: var(--fg)` (es. `"Tangente"`).
  * Suggerimento: `color: var(--fg2)` (es. `"Passo 1/2: seleziona un punto o clicca direttamente sulla curva f(x) · Esc per tornare a Sposta"`).
* **Destra (Aggancio magnetico + Coordinate puntatore + Scala)**:
  * Quando il puntatore è entro `10px` da un punto notevole o intersezione: pillola `height: 20px; padding: 0 8px; border-radius: 999px; background: color-mix(in srgb, var(--gold) 18%, transparent); color: var(--gold); font: 600 11.5px/1 var(--font)` → `"Aggancio: Zero (√3 , 0)"`.
  * Coordinate del puntatore in **`Geist Mono 12px tabular-nums`** (`color: var(--fg2)`): `x = 1,732   y = 0,000`.
  * Rapporto assi in `11.5px Geist Mono fg3`: `1:1 · Δ = 1`.

---

### 4.3 Finestra di Uscita con Modifiche Non Salvate (`Confirm` / `DialogCard`)

Compare se l'utente preme `← Indietro`, cambia sezione nella `.rail` o chiude l'Area di lavoro mentre `dirty == true`.

```
┌──────────────────────────────────────────────────────────┐
│  [⚠]  Salvare le modifiche al grafico?                   │
│       Hai modificato il grafico aperto dallo Studio.     │
│       ┌────────────────────────────────────────────────┐ │
│       │ • Aggiunta retta tangente t : y = 9x − 16      │ │
│       │ • Aggiunto parametro a = 2,0                   │ │
│       │ • Il grafico nel messaggio verrà aggiornato    │ │
│       └────────────────────────────────────────────────┘ │
│                                                          │
│  [Scarta modifiche]            [Annulla]  [Salva e esci] │
└──────────────────────────────────────────────────────────┘
```

* **Misure e Superficie**: `width: 448px; max-width: calc(100vw - 32px); padding: 20px; border-radius: var(--r-xl)` (`24px`), `background: var(--float); border: 1px solid var(--line2); box-shadow: inset 0 1px 0 var(--hl), var(--sh-float)`, centrata sopra un velo `.scrim` (`background: #090B108C` nello scuro, `#DCE1EA8C` nel chiaro; **niente `backdrop-filter: blur()`**).
* **Intestazione**: `IconTile::Md` (`40×40px`, `border-radius: 12px`, tono `--warn` con icona `triangle-alert` `20×20px`) + titolo `19px/26px semibold fg` (`"Salvare le modifiche al grafico?"`) + sottotitolo `14.5px/22px fg2` (`"Se esci senza salvare, le costruzioni aggiunte in questa sessione andranno perse."`).
* **Riquadro Conseguenze (`ConsequencesStyle::Boxed`)**: `background: var(--raised); border: 1px solid var(--line); border-radius: var(--r-md)` (`16px`), `padding: 10px 14px; font: var(--small); color: var(--fg2)` con elenco puntato delle modifiche effettuate e del bersaglio di salvataggio (`"Messaggio del tutor in Studio · Analisi 1"`).
* **Barra Azioni** (`display: flex; align-items: center; gap: 8px; margin-top: 4px`):
  * A sinistra: **`[Scarta modifiche]`** (`.btn` distruttivo sobrio: `height: 38px; padding: 0 14px; border-radius: 999px; background: color-mix(in srgb, var(--err) 14%, transparent); color: var(--err); border: 1px solid color-mix(in srgb, var(--err) 35%, transparent)`).
  * Spaziatore `flex: 1`.
  * A destra: **`[Annulla]`** (`.btn` secondario: `background: var(--raised); color: var(--fg); border: 1px solid var(--line2)`) + **`[Salva]`** (`.btn.pri`: `background: var(--accent); color: var(--onacc); box-shadow: var(--sh-glow)`).
  * Scorciatoie da tastiera nel dialog: `Esc` = Annulla (resta nell'area grafica), `Invio` = Salva.

---

### 4.4 Varianti dell'Area di Lavoro: Scena 3D e Simulazione di Fisica 1

#### Variante A: Area di Lavoro 3D (`z = f(x, y)`, Geometria nello Spazio e Analisi 2)

```
┌──────────────────────────────────────────────────────────────────────────────────────────┐
│ [◧ Algebra] [↶][↷] │ [🌐 Orbita] [● Punto 3D ▾] [🔪 Sezione & Livelli ▾] [📐 Tangenza ▾] │
│                    │                                  [Griglia XY] [Box] [⊡] [Salva]     │
├────────────────────┼─────────────────────────────────────────────────────────────────────┤
│ ALGEBRA 3D (4) [⌨] │                                                     ┌─────────────┐ │
│────────────────────│                         Z ↑                         │     Z       │ │
│ [●] z = x² − y²    │                           │    ╱╲                   │     │  Y    │ │
│     [🌈 Quota] 78% │                           │  ╱    ╲                 │     └─── X  │ │
│────────────────────│                        ───┼╱────────╲───→ Y         │ [XY][XZ][3D]│ │
│ [●] P₀ = (1, 1, 0) │                          ╱│          ╲              └─────────────┘ │
│     punto di sella │                        ╱  │   ● P₀(1,1,0)                           │
│────────────────────│                      ↙    │                                         │
│ [●] π : z = 2x−2y  │                    X      └── Piano tangente π                      │
│     piano_tg(f, P₀)│                                                                     │
│────────────────────│                                                                     │
│ [●] c_k : livelli  │                                                                     │
│     k ∈ [−2, 2]    │                                                                     │
└────────────────────┴─────────────────────────────────────────────────────────────────────┘
```

* **Barra degli Strumenti 3D (5 famiglie)**:
  1. **`Orbita`** (icona `rotate-3d`, attivo di default: clic sinistro = orbita azimut/elevazione, clic destro o `Shift+trascina` = trasla, rotella = zoom).
  2. **`Punto 3D ▾`**: *Punto nello spazio $(x,y,z)$*, *Punto vincolato su superficie*.
  3. **`Tangenza & Normale ▾`**: *Piano tangente in $P_0$*, *Retta normale $\vec{n}$*, *Gradiente $\nabla f(x_0, y_0)$*.
  4. **`Sezioni & Livelli ▾`**: *Sezione con un piano* ($x=c$, $y=c$ o piano libero, che evidenzia la curva sezione 2D), *Curve di livello $f(x,y)=k$* (proiettate sia sulla superficie sia sul piano di base $z = z_{\min}$), *Intersezione superficie-retta/piano*.
  5. **`Analisi 3D ▾`**: *Estremi locali e Punti di sella* (calcolati con gradiente nullo e determinante Hessiano $H$).
* **Righe specifiche nella Vista Algebra 3D**:
  * La riga di una **Superficie $z = f(x,y)$** include una sotto-riga di stile 3D compatta (`height: 26px`): chip mappa colore (`Quota Z` / `Tinta unita --s0` / `Curvatura`), slider di opacità della maglia (`78%`), toggle reticolo wireframe (`[#]`).
  * La riga **Sezione con piano** (es. `y = 1`) mostra un bottone `[Mostra curva 2D]` che apre in un riquadro flottante `220×160px` nell'angolo inferiore destro del canvas la parabola sezione $z = x^2 - 1$ vista frontalmente.
* **Controlli Camera Sovrapposti sul Canvas 3D** (angolo in alto a destra, `top: 12px; right: 12px`):
  * ** Bussola / Triade Orientamento XYZ (`.gizmo-3d`)**: card quadrata `width: 88px; padding: 8px; border-radius: var(--r-md)` (`16px`), `background: var(--float); border: 1px solid var(--line2); box-shadow: var(--sh-card)`. Contiene gli assi vettoriali interattivi ($X$ in `--s1` Corallo, $Y$ in `--s2` Giada, $Z$ in `--s0` Glauco), l'angolo corrente in `10.5px Geist Mono fg3` (`θ 35° · φ 25°`) e 3 mini-bottoni pillola (`[XY]`, `[XZ]`, `[3D]`) per passare istantaneamente alla vista ortografica dall'alto (curve di livello), frontale o assonometrica/prospettica.

---

#### Variante B: Area di Lavoro con Simulazione di Fisica 1 (Moto Parabolico / Oscillatore)

Unifica il canvas fisico vettoriale, i controlli di trasporto (`Transport` di Kosmos) e i **grafici temporali sincronizzati $x(t), y(t)$ e $v(t)$ nel dock inferiore**.

```
┌──────────────────────────────────────────────────────────────────────────────────────────┐
│ [◧ Parametri] [↶] │ [↖ Seleziona] [↗ Vettori: v⃗, a⃗, F⃗] [📏 Righello] [⏱ Cronometro] [Salva]│
├───────────────────┼──────────────────────────────────────────────────────────────────────┤
│ PARAMETRI FISICI  │  ┌─────────────────────────────────────────────┐                     │
│───────────────────│  │ t = 1,44 s  │ x = 20,36 m │ y = 10,18 m │ v = 14,14 m/s │ ← HUD   │
│ v₀ = 20,0 m/s     │  └─────────────────────────────────────────────┘                     │
│ 0 ●━━━━━━──── 50  │       y (m) ↑                                                        │
│───────────────────│          10 ┼───────────────●──────→ v⃗_x                             │
│ θ = 45,0°         │             │          ╱    │ ↘ v⃗                                    │
│ 0 ●━━━━━───── 90  │           5 │      ╱        ↓ a⃗ = g⃗                                  │
│───────────────────│             │   ╱                      ╲                             │
│ g = 9,81 m/s²     │           0 ┼●───────────────────────────●────→ x (m)                │
│ [Terra ▾]         │             0              20           40,77                        │
│───────────────────├──────────────────────────────────────────────────────────────────────┤
│ VETTORI & TRACCE  │  [⟲] [⏮] [ ▶ Pausa ] [⏭]   0,00 ●━━━━━━━─────── 2,88 s   [0,5×][1×][2×]│ ← Transport (46px)
│ [✓] Velocità v⃗    ├──────────────────────────────────┬───────────────────────────────────┤
│ [✓] Acceleraz. a⃗  │  POSIZIONE y(t) e x(t)       (m) │  VELOCITÀ v_y(t) e |v(t)|   (m/s) │
│ [✓] Scia strobosc.│  20 ┼──────╱──●─────────         │  15 ┼╲                            │ ← Dock Grafici (210px)
│ [ ] Resistenza c  │  10 ┼────╱────│───╲─────         │   0 ┼──╲───●─────────             │   con cursore t=1,44s
│                   │   0 ┼──╱──────│─────╲───         │ −15 ┼──────│───╲─────             │
└───────────────────┴───────────────┴──────────────────┴────────────┴──────────────────────┘
```

* **Pannello Sinistro («Parametri & Vettori», `width: 300px`)**:
  * **Sezione 1 — Condizioni iniziali e costanti**: righe con nome grandezza in serif matematico (`v₀`, `θ`, `m`, `k`, `g`), valore con unità in `Geist Mono 13px fg` (`20,0 m/s`), `ControlledSlider` fluido a 60 fps e preset rapidi (es. per `g`: `Terra 9,81`, `Luna 1,62`, `Marte 3,71`).
  * **Sezione 2 — Vettori e Tracce sul Canvas**: lista di `Checkbox` con pastiglia colore della serie:
    * `[✓]` Vettore velocità $\vec{v}$ (`--s2` Giada) + componenti $v_x, v_y$ tratteggiate
    * `[✓]` Vettore accelerazione $\vec{a}$ (`--s1` Corallo)
    * `[✓]` Vettori forza $\vec{F}$ (`--s6` Rubino)
    * `[✓]` Scia stroboscopica ogni $\Delta t = 0,2\text{ s}$ (pallini lungo la parabola)
    * `[ ]]` Attrito viscoso dell'aria ($c = 0,15\text{ kg/s}$, che mostra in `--fg3` tratteggiato la parabola ideale nel vuoto a confronto con quella reale in `--s0`).
* **Canvas di Simulazione Superiore (`flex: 1`, `min-height: 280px`)**:
  * **HUD Strip di Lettura Istantanea** (`top: 10px; left: 10px`): pillola orizzontale `height: 34px; padding: 0 14px; border-radius: var(--r-sm)` (`12px`), `background: var(--float); border: 1px solid var(--line2); box-shadow: var(--sh-card); display: inline-flex; align-items: center; gap: 14px; font: 500 12.5px/1 var(--mono); font-variant-numeric: tabular-nums`. Mostra `t = 1,44 s`, `x = 20,36 m`, `y = 10,18 m (h_max)`, `|v| = 14,14 m/s`, `E = 200,0 J`.
* **Barra di Trasporto Centrale (`Transport`, `height: 46px`)**:
  * Posta tra il canvas fisico e il dock dei grafici temporali (`background: var(--surface); border-top: 1px solid var(--line); border-bottom: 1px solid var(--line); padding: 0 14px; display: flex; align-items: center; gap: 10px`).
  * Controlli a sinistra: `[⟲ Azzera]` (`32×32px`), `[⏮ Passo −Δt]` (`32×32px`), **`[▶ Avvia / ⏸ Pausa]`** (`height: 34px; padding: 0 14px; border-radius: 999px; background: var(--accent); color: var(--onacc); font: 600 13px/1 var(--font)`), `[⏭ Passo +Δt]` (`32×32px`).
  * Centro (`flex: 1`): barra temporale trascinabile (scrubbing diretto avanti/indietro nel tempo) con lettura `t = 1,44 / 2,88 s` in `Geist Mono 12.5px tabular-nums`.
  * Destra: selettore velocità `.seg` (`0,25×`, `0,5×`, `1×`, `2×`).
* **Dock Inferiore con i Grafici Temporali Sincronizzati (`height: 210px`, ridimensionabile col divisore `Split::vertical`)**:
  * Griglia a 2 colonne (`display: grid; grid-template-columns: 1fr 1fr; gap: 10px`):
    * **Pannello Sinistro**: **Legge oraria $x(t)$ e $y(t)$** (due curve in `--s0` Glauco e `--s3` Orchidea).
    * **Pannello Destro**: **Velocità $v_y(t)$ e $|v(t)|$** (o Energia Cinetica $K(t)$ e Potenziale $U(t)$ selezionabile da un piccolo `.seg` nell'header del grafico).
  * **Cursore temporale sincronizzato**: una linea verticale continua `1.5px solid var(--gold)` con pallino d'intersezione su ciascuna curva scorre in tempo reale all'istante $t = 1,44\text{ s}$. Trascinando il cursore direttamente dentro il grafico di $y(t)$ o $v(t)$, il corpo nel canvas superiore si sposta istantaneamente a quell'istante $t$.

---

### 4.5 Tastiera Matematica a Schermo (Dock Inferiore Unificato)

Si apre cliccando il tasto **`[⌨]`** (`28×28px`, icona `keyboard`, `border-radius: 7px`) presente a destra di ogni campo matematico (Composer dello Studio, campi del Banco, riga attiva della Vista Algebra). **Cambiando campo con un clic o con `Tab`, la tastiera resta aperta** e aggancia il cursore del nuovo campo senza lampeggiare né chiudersi.

```
┌────────────────────────────────────────────────────────────────────────────────────────────┐
│  MOTORE CAS │  ∫₀^π sin(x²) dx − √(a² + 1)                        [✓ Sintassi valida]     │ ← Riga Anteprima (solo profilo «motore», 36px)
├────────────────────────────────────────────────────────────────────────────────────────────┤
│  ( 123 )  [ f(x) ]  [ αβγ ]  [ ∈ ⇒ ]  [ ∫ Σ ]  [ unità ]  [ cmd ]               [Chiudi ✕] │ ← Barra Schede (34px)
├───────────────────────────────────────────────────────────────────┬────────────────────────┤
│  [ x ]   [ y ]   [ a/b ]  [ x² ]  │  [ ( ]   [ ) ]   [ 7 ]  [ 8 ] │   [ ← ]       [ → ]    │
│  [ z ]   [ t ]   [ xⁿ ]   [ √□ ]  │  [ |□| ] [ ! ]   [ 4 ]  [ 5 ] │   [ ⇥ Campo succ.  ]   │ ← Griglia Tasti
│  [ π ]   [ e ]   [ ⁿ√□ ]  [ x_n ] │  [ < ]   [ > ]   [ 1 ]  [ 2 ] │   [ ⌫ Cancella     ]   │   4 righe × 40px
│  [ i ]   [ ∞ ]   [ ≤ ]    [ ≥ ]   │  [ = ]   [ , ]   [ 0 ]  [ + ] │   [ ↵ Invio        ]   │   (gap 6px)
└───────────────────────────────────────────────────────────────────┴────────────────────────┘
  *(Nota: colonne 9-10 del pad principale contengono [9][÷], [6][×], [3][−], [=][+] nella griglia a 10+2 colonne)*
```

#### 1. Dimensioni, Griglia e Geometria dei Tasti
* **Posizionamento nei 3 contesti**:
  1. **Sotto il Composer della Chat (`studio-v3.html`)**: inserita dentro `.foot` immediatamente sotto `.cmp` (`margin-top: 8px; border-radius: var(--r-lg)` `20px`), alzando l'area `.doc` sopra senza coprire il campo di scrittura.
  2. **Nel Banco Strumenti (`banco.html`)**: agganciata come **dock sticky in fondo a `.main`** (`position: sticky; bottom: 0; z-index: 25; margin-top: 12px; border-radius: var(--r-xl)` `24px`), subito visibile sotto la card `.fields`.
  3. **Nell'Area Grafici a tutto schermo**: ancorata in basso a tutta larghezza o centrata (`max-width: 960px; margin: 0 auto`) sopra la barra di stato.
* **Altezza totale del Dock (`.mkb`)**:
  * Profilo standard (Chat / Editor strutturato): **`242px`** (`padding: 10px 12px 12px`).
  * Profilo **«motore»** (con riga di anteprima tipografata sopra i tasti): **`286px`**.
* **Superficie del Dock**: `background: var(--float); border: 1px solid var(--line2); border-radius: var(--r-xl)` (`24px`), `box-shadow: inset 0 1px 0 var(--hl), var(--sh-float)`.
* **Riga di Anteprima in Profilo «Motore» (`.mkb-prev`, `height: 36px; margin-bottom: 8px`)**:
  * Compare quando il campo attivo è un input testuale del motore (es. nel Banco `x^2 - 4 > 0`).
  * Sfondo `background: var(--bg); border: 1px solid var(--line); border-radius: var(--r-xs)` (`9px`), `padding: 0 12px; display: flex; align-items: center; justify-content: space-between; gap: 12px`.
  * **Stato valido**: a sinistra mostra la formula tipografata in tempo reale (`.math` `16px fg`), a destra il chip `✓ Sintassi valida` (`11.5px var(--ok)`).
  * **Stato errore di parse**: bordo `border-color: color-mix(in srgb, var(--err) 50%, transparent)`, a sinistra mostra la formula fino al punto d'errore e a destra il messaggio in `12px var(--err)` con icona `triangle-alert` (`"Pos. 6: atteso esponente dopo «^»"`).
* **Barra delle Schede (`.mkb-tabs`, `height: 34px; margin-bottom: 8px`)**:
  * A sinistra: contenitore `.seg` (`padding: 3px; gap: 2px; border-radius: 999px; background: var(--raised); border: 1px solid var(--line)`) con le 7 schede:
    1. **`123`** (Numeri, variabili principali, frazione, potenza, radice, operatori, $\pi, e$)
    2. **`f(x)`** ($\sin, \cos, \tan, \arcsin, \arccos, \arctan, \sinh, \cosh, \ln, \log_{10}, \log_b, e^x, |x|, \lfloor x\rfloor$)
    3. **`αβγ`** (Minuscolo $\alpha, \beta, \gamma, \delta, \varepsilon, \theta, \lambda, \mu, \nu, \xi, \pi, \rho, \sigma, \tau, \varphi, \omega$ + Maiuscolo $\Delta, \Gamma, \Lambda, \Sigma, \Phi, \Psi, \Omega$)
    4. **`∈ ⇒`** ($=, \neq, \approx, \equiv, \in, \notin, \subset, \subseteq, \cup, \cap, \setminus, \emptyset, \mathbb{N}, \mathbb{Z}, \mathbb{Q}, \mathbb{R}, \mathbb{C}, \forall, \exists, \implies, \iff, \land, \lor, \neg$)
    5. **`∫ Σ`** ($\frac{d}{dx}, \frac{\partial}{\partial x}, f'(x), \int \square\,dx, \int_a^b \square\,dx, \sum_{n=a}^b, \prod, \lim_{x\to a}, \text{matrice } 2\times 2, \text{vettore}, \vec{v}, x_n$)
    6. **`unità`** ($\text{m}, \text{s}, \text{kg}, \text{N}, \text{J}, \text{W}, \text{Pa}, \text{Hz}, \text{C}, \text{V}, \Omega, \text{rad}, ^\circ\text{C}, \text{K}$ + prefissi $\mu, \text{m}, \text{k}, \text{M}$)
    7. **`cmd`** *(visibile nell'Area Grafici)*: comandi della DSL con argomenti segnaposto (`interseca(⬚, ⬚)`, `tangente(⬚, ⬚)`, `zero(⬚)`, `estremo(⬚)`, `punto_su(⬚, ⬚)`, `derivata(⬚)`, `integrale(⬚, a, b)`, `asintoto(⬚)`, `piano_tg(⬚, ⬚)`, `livelli(⬚)`).
  * A destra: bottone `[Chiudi ✕]` (`height: 30px; padding: 0 10px; border-radius: 999px; color: var(--fg2)`).
* **Griglia dei Tasti (`.mkb-grid`)**:
  * Layout in 2 blocchi affiancati separati da un filetto verticale `1px` (`var(--line)` con `margin: 0 6px`):
    1. **Pad Principale a Sinistra (`flex: 1`)**: **4 righe × 10 colonne** nella scheda `123` (4 colonne di variabili/strutture a sinistra + gap `10px` + 2 colonne di parentesi/relazioni + 4 colonne di tastierino numerico `7 8 9 ÷ / 4 5 6 × / 1 2 3 − / 0 , = +`); **4 righe × 8 colonne** nelle schede `f(x)`, `αβγ`, `∈ ⇒`, `∫ Σ`, `unità`; **4 righe × 4 colonne** di tasti larghi con firma mono nella scheda `cmd`.
    2. **Pad Azioni Fisso a Destra (`width: 118px`, 2 colonne × 4 righe, identico in tutte le schede)**:
       * Riga 1: `[←]` (`56×40px`, sposta cursore a sinistra nella struttura) e `[→]` (`56×40px`, sposta cursore a destra)
       * Riga 2: **`[⇥ Campo succ.]`** (`span 2`, `118×40px`, salta al prossimo segnaposto `⬚` o esce dal denominatore/esponente)
       * Riga 3: **`[⌫ Cancella]`** (`span 2`, `118×40px`, cancella l'elemento o svuota la struttura)
       * Riga 4: **`[↵ Invio]`** (`span 2`, `118×40px`, primario in `--accent` con testo `--onacc` e `--sh-glow`).
  * **Misure esatte del singolo tasto (`.kkey`)**:
    * Altezza: **`40px`** (`44px` su schermi touch / a `760px`), gap orizzontale e verticale **`6px`** (passo centro-centro `46px`, pienamente conforme al requisito ergonomico `≥ 44px`).
    * Raggio: **`var(--r-xs)` (`9px`)** in Athena (`4px` in `riftgate_mono`).
    * Tipografia sul tasto: variabili in `.m-var` (`16.5px` serif corsivo), cifre in `15.5px Geist 500`, funzioni (`sin`, `ln`) in `13.5px Geist 500`, comandi DSL nella scheda `cmd` in `12.5px Geist Mono 500`.

#### 2. I 5 Stati dei Tasti della Tastiera Matematica

| Stato | Sfondo (`background`) | Bordo (`border`) | Testo / Icona (`color`) | Ombra / Trasformazione |
| :--- | :--- | :--- | :--- | :--- |
| **Riposo — Cifre, Variabili, Strutture** | `var(--raised)` | `1px solid var(--line2)` | `var(--fg)` (segnaposto `⬚` in `var(--accent)`) | `inset 0 1px 0 var(--hl), 0 1px 2px #00000033` |
| **Riposo — Operatori e Funzioni** | `var(--surface)` | `1px solid var(--line)` | `var(--fg2)` | `inset 0 1px 0 var(--hl)` |
| **Hover** | `var(--hover)` | `1px solid var(--line2)` | `var(--fg)` | `inset 0 1px 0 var(--hl)` |
| **Premuto (`:active`)** | `var(--press)` | `1px solid var(--accent)` | `var(--fg)` | `transform: scale(0.96)` (`90ms`) |
| **Disabilitato (Profilo «Motore»)**<br>*(es. quantificatori $\forall, \exists, \implies$ o matrici in un campo scalare)* | `var(--bg)` | `1px dashed var(--line)` | `var(--fg3)` (`opacity: 0.38`) | Nessuna ombra, `cursor: not-allowed`, tooltip col motivo (`"Non valido in questo campo del motore"`) |
| **Scheda Attiva (`[aria-selected="true"]`)** | `var(--float)` dentro `.seg` (o `var(--accent-soft)`) | `1px solid var(--line2)` | `var(--fg)` (o `var(--accent)`) | `inset 0 1px 0 var(--hl)` |

---

## 5. Layout e Adattamento Responsive: `1280 px` (Desktop) vs `760 px` (Stretta)

| Elemento / Schermata | A `1280 px` (Desktop Ampio) | A `760 px` (Finestra Stretta / Split-Screen) |
| :--- | :--- | :--- |
| **Guscio (`AppShell`)** | `.titlebar` `46px` completa (`search` `264px`); `.rail` `204px` in Banco, `64px` a icone in Studio e Area Grafici. | `.rail` sempre a `64px` (o dock inferiore sotto `720px`); `.srch` ridotto a bottone icona `32×32px`; `.crumb` accorciato all'ultima voce. |
| **`GraphView` Incorporato** | In Studio: dentro la colonna `.dw` (`max-width: 720px`), canvas `280px`.<br>In Banco: cella `.r-graf` `span 7` (`row-span 2`) a destra di Risultato e Considerazioni (`span 5`). | In Studio: pannelli Fonti e Studio compressi a strisce `.mini` (`56px`), chat al centro.<br>In Banco: `.r-graf` scende a **`span 12` (`order: 3`)** sotto Risultato (`span 6`) e Considerazioni (`span 6`), come già in [`banco.html`](docs/mockup/athena-v2/banco.html#L305). |
| **Barra Strumenti Area Grafici (`.ws-toolbar`)** | Tutte le 5 famiglie (`Sposta`, `Punti ▾`, `Analisi ▾`, `Costruisci ▾`, `Misura ▾`) mostrano **Icona + Etichetta + `▾`**; a destra i 4 toggle vista (`#`, `十`, `1:1`, `⊡`), `Esporta ▾`, stato e `Salva`. | • Le 5 famiglie restano tutte visibili ma le 3 non attive compattano l'etichetta mostrando **Icona + `▾`** (`48×34px`), mentre **lo strumento attivo mantiene sempre Icona + Etichetta**.<br>• I 4 toggle di vista (`Griglia`, `Assi`, `Scala 1:1`, `Adatta`) e `Esporta` confluiscono nel menu di overflow **`[⋯]`** (`34×34px`).<br>• Restano sempre fuori da `⋯`: `[◧ Algebra]`, `[↶][↷]`, le 5 famiglie e `[Salva]`. |
| **Vista Algebra (`.alg-pane`)** | Colonna fissa a sinistra del canvas (`width: 320px`, ridimensionabile `260..460px`), affiancata al canvas (`~870px`). | **Richiusa a cassetto (`Sheet` / Drawer sovrapposto a sinistra)**: di serie parte chiusa per lasciare tutti i `676px` netti al canvas. Sul bordo superiore sinistro del canvas fluttua la pillola `[◧ Algebra · 6]`; cliccandola, `.alg-pane` (`width: 300px`, `background: var(--float)`, `box-shadow: var(--sh-float)`) scorre sopra il lato sinistro del canvas. |
| **Area Simulazione Fisica** | Pannello parametri a sinistra (`300px`) + stage destro diviso in Canvas superiore (`60%`) e 2 grafici $x(t)$ e $v(t)$ affiancati sotto (`40%`). | Pannello parametri richiuso a cassetto (`[◧ Parametri]`); i 2 grafici temporali $x(t)$ e $v(t)$ nel dock inferiore usano un selettore `.seg` compatto (`[Posizione x(t)] [Velocità v(t)] [Affiancati]`) per evitare grafici più stretti di `300px`. |
| **Tastiera Matematica (`.mkb`)** | Padding `10px 12px`, nella scheda `123` tutte le 10+2 colonne visibili (`min-width: 52px` per tasto). | Padding `8px`, altezza tasti **`44px`** (target touch pieno), gap `5px`; nella scheda `123` le 2 colonne secondarie (`i, ∞, !, |□|`) scorrono o passano a `f(x)`, lasciando **8 colonne principali + 2 colonne azioni** (`min-width: 58px` per tasto, zero affollamento). |

---

## 6. Dati in Primo Piano, Densità e Scelta dei Grafici (Banco & Simulazioni)

Per mantenere il rigore didattico e una densità leggibile (mai più di **3 livelli informativi per card** e **massimo 4 serie attive contemporaneamente** nello stesso `GraphView`):

1. **Studio di Funzione ($f(x) = x^3 - 3x$) nel Banco e nello Studio**:
   * **Dati in primo piano**: la curva $f(x)$ (`--s0`, `2.5px` continua) e i suoi **5 punti notevoli verificati** ($Z_1(-\sqrt{3}, 0)$, $\text{Max}(-1, 2)$, $\text{Flesso}(0, 0)$, $\text{Min}(1, -2)$, $Z_2(\sqrt{3}, 0)$).
   * **Perché**: lo studente deve collegare visivamente l'azzerarsi della derivata prima $f'(x) = 3x^2 - 3$ (`--s1`, tratteggiata `1.8px`, attivabile con un clic nella legenda) con le ascisse $x = \pm 1$ degli estremi locali, senza essere sommerso da 10 etichette sovrapposte. Le coordinate sul canvas compaiono per intero solo sui punti principali (`Max(−1, 2)`, `Min(1, −2)`) o in hover.
2. **Disequazioni ($x^2 - 4 > 0$) nel Banco**:
   * **Combinazione di 2 viste coordinate**: `NumberLine` sintetico nella card **Risultato** (`span 5`, altezza `46px`, intervalli $(-\infty, -2) \cup (2, +\infty)$ con pallini vuoti `r=6`) + `GraphView` nella card **Grafico** (`span 7`, parabola $f(x)$ con **regioni ombreggiate `--accent` al `22%`** dove $f(x) > 0$ e proiezione tratteggiata degli zeri sull'asse $x$).
   * **Perché**: la retta reale dà la risposta algebrica immediata; il grafico cartesiano spiega *perché* la soluzione è esterna alle radici (la parabola sta sopra la retta $y = 0$).
3. **Simulazione di Fisica 1 (Moto Parabolico / Oscillatore)**:
   * **Combinazione Spazio geometrico $(x, y)$ + Serie temporali sincronizzate $y(t), v_y(t)$**:
   * **Perché**: l'errore cognitivo più frequente degli studenti di Fisica 1 è confondere la traiettoria nello spazio $y(x)$ con il grafico orario $y(t)$. Separare lo stage spaziale superiore (con griglia in metri e vettori $\vec{v}, \vec{a}$) dal dock inferiore dei `LineChart` temporali (con asse orizzontale $t\text{ (s)}$ e cursore verticale sincronizzato) risolve visivamente l'equivoco.

---

## 7. Usabilità, Flussi Principali, Scorciatoie e Accessibilità

### 7.1 Flussi Principali
1. **Dalla Chat / Banco all'Esplorazione a Tutto Schermo e Ritorno con Salvataggio**:
   * L'utente clicca `[⤢]` sul `GraphView` di $f(x) = x^3 - 3x$ → si apre l'Area di lavoro 2D con la curva e i punti notevoli già caricati.
   * Clicca la famiglia `[Costruisci ▾]` → sceglie `Tangente` (`T`) → la barra di stato guida: *"Tocca un punto e poi la curva"* → clicca $(2, 2)$ su $f(x)$ → compare la retta $t : y = 9x - 16$ in `--s2` Giada e la relativa riga dipendente nella Vista Algebra.
   * Compare il pallino arancione `● Non salvate` accanto a `[Salva]`. L'utente clicca `[Salva]` (o `Ctrl+S`), conferma nel popover, e tornando alla Chat trova il `GraphView` incorporato aggiornato con la tangente $t$ nella legenda.
2. **Scrittura di una Formula Strutturata con Tastiera a Schermo**:
   * L'utente clicca `+ Aggiungi` nella Vista Algebra → digita `g(x) = ` → clicca `a/b` sulla tastiera matematica → il cursore è già nel numeratore `⬚` → preme `sin`, `x`, poi `[⇥ Campo succ.]` (o `Tab` / `↓`) per scendere al denominatore → preme `x²`, `+`, `1`, poi `[↵ Invio]` → la curva $g(x) = \frac{\sin x}{x^2+1}$ viene tracciata istantaneamente in `--s1` Corallo.

### 7.2 Mappa delle Scorciatoie da Tastiera
| Scorciatoia | Azione nell'Area Grafici e Tastiera Matematica |
| :--- | :--- |
| **`V`** oppure **`Esc`** | Torna sempre allo strumento neutro **Sposta** (se un menu/dialog è aperto, `Esc` chiude prima quello). |
| **`P` / `I` / `T` / `Z` / `A`** | Attiva direttamente: **P**unto, **I**ntersezione, **T**angente, **Z**ero/Estremo, **A**rea $\int$. |
| **`Ctrl + Z` / `Ctrl + Shift + Z`** | **Annulla** / **Ripeti** ogni azione geometrica o modifica algebrica. |
| **`Ctrl + S`** | **Salva** le modifiche nel grafico originale (messaggio/esito/quaderno). |
| **`0`** / **`+`** / **`−`** *(sul canvas)* | **Adatta vista** all'origine / **Zoom +** / **Zoom −**. |
| **`Spazio`** *(in Simulazione Fisica)* | **Avvia / Pausa** la simulazione fisica; **`←` / `→`** avanza/arretra di un passo $\Delta t$. |
| **`Tab` / `Shift + Tab`** *(nell'editor)* | Salta al **campo strutturale successivo** (`⬚` numeratore → denominatore → fuori dalla frazione). |
| **`/` · `^` · `_` · `sqrt`** *(da tastiera fisica)* | Trasforma al volo in frazione impilata, esponente `.m-sup`, pedice `.m-sub` o radice `.m-sqrt` senza dover usare il mouse. |

### 7.3 Accessibilità
* **Navigazione da tastiera e Focus Visibile**: ogni bottone della barra, riga algebra, punto notevole e tasto della tastiera matematica ha `:focus-visible { outline: 2px solid var(--accent); outline-offset: 2px; border-radius: var(--r-xs) }`. Sul canvas, con `Tab` si può ciclare sui punti notevoli e muovere un punto libero o uno slider con le frecce direzionali (`±0.1` unità, `±0.01` con `Shift`).
* **Lettori di schermo (ARIA)**: ogni `<svg>` del grafico ha `role="img"` e un `aria-label` generato dal motore (es. `"Grafico di f(x) = x³ − 3x su [−4, 4]: massimo locale in (−1, 2), minimo locale in (1, −2), zeri in −1,732, 0 e 1,732"`). Le righe d'errore della Vista Algebra hanno `role="alert"`.
* **Target Touch `≥ 44px`**: righe della Vista Algebra `min-height: 44px`; i controlli da `32–34px` e le caselle `.vis-dot` da `22px` espandono l'area di hit con `::before { content: ""; position: absolute; inset: -6px }`; i tasti della tastiera hanno passo `46px` (`40px + 6px` gap) e salgono a `44px` di altezza a `760px`.
* **Riduzione del movimento (`prefers-reduced-motion: reduce` / `KOSMOS_REDUCED_MOTION=1`)**: azzera tutte le transizioni di apertura di Vista Algebra, dock tastiera e cascata d'ingresso; il cambio delle curve e degli slider è già a `0ms`.

---

## 8. Cinque Riferimenti Negativi: Cosa Evitare Tassativamente

1. **MAI la "barra-muro" da 15 icone mute stile GeoGebra Classic 5**: una fila di 15 quadratini `32×32px` con disegnini geometrici criptici senza testo rende l'interfaccia datata e intimidatoria. Usare sempre le **5 famiglie con Icona + Etichetta dello strumento attivo + tendina `▾`**.
2. **MAI il canvas bianco abbagliante `#FFFFFF` dentro il tema scuro**: alcuni cloni di GeoGebra/Desmos lasciano il grafico bianco anche in dark mode per pigrizia sui colori delle curve. Il canvas usa **sempre `--bg`** (`#0E1117` nello scuro, `#F5F7FA` nel chiaro), perché le 8 tinte `--s0..--s7` sono già calibrate in OKLCH per brillare su entrambi i temi.
3. **MAI formule scritte come codice ASCII piatto nell'editor (`(x^2-1)/sqrt(x+3)`)**: nella Vista Algebra l'espressione non deve mai apparire come una stringa monospace con parentesi di servizio e caret `^`. Deve comporsi sul posto con frazioni verticali, esponenti rialzati e variabili in serif corsivo `.m-var`.
4. **MAI una griglia cartesiana pesante che compete con le curve**: evitare linee di griglia grigio medio o tratteggiate spesse. La griglia secondaria deve essere un sussurro (`--line`, alpha `7%`), la principale `--line2` (alpha `13%`), gli assi `--fg2` (`1.2px`), lasciando tutta la saturazione cromatica alle curve (`2.5px`).
5. **MAI tasti della tastiera matematica piatti o tutti dello stesso colore**: se cifre, variabili, funzioni trigonometriche e tasti d'azione (`⌫`, `↵`) hanno tutti lo stesso sfondo, lo studente perde tempo a cercare i tasti. Separare sempre il blocco principale dal blocco azioni a destra e differenziare `--raised` (cifre/variabili), `--surface` (operatori/funzioni) e `--accent` (`Invio`).

---

## 9. Rischi di Fedeltà nel Porting in GPUI (Rust / Linux) e Contromisure

Quando i mockup HTML in `docs/mockup/athena-grafici/` verranno tradotti in componenti Rust/GPUI dentro Kosmos e Athena (`athena-scene`, `athena-typeset`), attenzione a questi **6 rischi tecnici di fedeltà**:

1. **Font matematici e corsivo serif in GPUI (`STIX Two Math` / `Georgia`)**:
   * *Rischio*: come annotato in [`REVISIONE.md`](docs/mockup/athena-v2/REVISIONE.md#L46), GPUI non carica automaticamente i fallback di sistema CSS (`Georgia, serif`) se il font non è registrato in `kosmos::register_fonts(cx)`, e Geist disegna `∨` simile a una `V`.
   * *Contromisura*: nel mockup HTML usare `.math` con serif corsivo per le variabili latine e `Geist` per cifre/funzioni; nel porting Rust il componente dell'editor strutturato deve usare `athena-typeset` (con un font serif italic incorporato negli asset o il posizionamento glifo di `athena-typeset`) e disegnare come primitive vettoriali (`canvas` / `div` bordati) il filetto di frazione, il simbolo di radice $\sqrt{\phantom{x}}$ e le parentesi elastiche.
2. **Spessore e giunzioni delle curve su `canvas` GPUI (`plot::paint::stroke`)**:
   * *Rischio*: in SVG `stroke-linecap="round"` e `stroke-linejoin="round"` ammorbidiscono automaticamente i picchi ad alta curvatura; in GPUI `PathBuilder` o `plot::paint::stroke` con campioni troppo radi può mostrare spigoli o interruzioni sugli asintoti verticali.
   * *Contromisura*: usare campionamento adattivo con taglio sui salti di discontinuità (`NaN` tra i rami, già supportato da `Series` in [`crates/kosmos/src/plot/series.rs`](crates/kosmos/src/plot/mod.rs#L27)) e mantenere lo spessore delle curve a `2.5px` (`2.0px` per costruzioni).
3. **Divieto di `rgb(`, `hsla(` e `text_size(` fuori dai token (`tests/style_guard.rs` e `tests/labels_guard.rs`)**:
   * *Rischio*: i colori semitrasparenti usati nel mockup HTML con `color-mix(in srgb, var(--c) 14%, transparent)` o le dimensioni del testo matematico (`0.85em` per numeratore/denominatore) non possono essere scritti con `rgb(...)` o `.text_size(px(...))` nei componenti di Kosmos.
   * *Contromisura*: usare `p.soft(c)` e `tokens::mix(a, b, t)` per ogni tinta attenuata; per gli esponenti e le frazioni usare i ruoli di `TypeScale` (`TypeRole::Body` → `TypeRole::Small` per frazioni → `TypeRole::Eyebrow` per apici/pedici) oppure confinare le taglie tipografiche matematiche dentro `athena-typeset` / `components/text.rs`. Tutte le stringhe visibili («Punti notevoli», «Non definito», «Modifiche non salvate», nomi degli strumenti) devono risiedere in `src/labels.rs` (o nel lessico dell'app).
4. **Menu a tendina e Popover sopra un Canvas interattivo (Z-index e cattura eventi in GPUI)**:
   * *Rischio*: i menu delle 5 famiglie di strumenti e la barra flottante sul `GraphView` si aprono sopra l'elemento `canvas` che ascolta `on_mouse_down` e `on_scroll_wheel`.
   * *Contromisura*: usare `Popover::new(id)` e `menu_dropdown` di Kosmos (che poggiano su `gpui::anchored` / `deferred` sopra il layer del canvas) e fermare la propagazione (`cx.stop_propagation()`) sui bottoni della barra `.gv-bar`.
5. **Trasformazioni CSS assenti sui `div` GPUI (`transform: scale(0.96)` sui tasti della tastiera)**:
   * *Rischio*: GPUI 0.7 non supporta `transform: scale()` sui `div` (come documentato in [`CATALOGO.md`](docs/CATALOGO.md#L141)).
   * *Contromisura*: nello stato `:active` dei tasti della tastiera matematica, affidare il feedback tattile primario al salto di superficie `var(--raised) → var(--press)` + bordo `1px solid var(--accent)`, così che la resa tra mockup HTML (`#fermo`) e cattura Xvfb di GPUI coincida al pixel in `scripts/fedelta.py`.
6. **Fluidità a 60 fps durante lo scrubbing della Simulazione Fisica e degli Slider Algebrici**:
   * *Rischio*: ricostruire l'albero degli elementi della Vista Algebra e i path dei due `LineChart` ($x(t)$, $v(t)$) a ogni fotogramma durante la riproduzione della simulazione può causare allocazioni nel percorso caldo.
   * *Contromisura*: in `LineChart` i tracciati statici di $x(t)$ e $v(t)$ sull'intervallo $[0, T]$ vanno pre-calcolati e messi in cache una sola volta al cambio dei parametri ($v_0, \theta, g$); durante il `Play` a 60 fps si ridisegna **soltanto la linea verticale del cursore temporale $t$** e la posizione della particella nel canvas superiore.
