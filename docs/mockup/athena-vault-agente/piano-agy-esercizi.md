# Piano Estetico ed Esecutivo — Tavola «esercizi.html» (Athena, voce `VA-04`)

---

## 1. Direzione Estetica: «Banco di Prova Verificato»
La tavola `esercizi.html` innesta la pratica attiva nel **Quaderno-Vault** mantenendo intatto il linguaggio **Studio Astronomico Tattile v2** (`studio-v3.html`, `ripasso.html`, `quaderno.html`):
1. **Doppia natura senza duplicazione**: un esercizio è un oggetto tipizzato del vault (`DocKind::Exercise`, `--k-esercizio`, blocco `Task` in `order[0]`) e insieme una riga viva nella rotta **Esercizi**. Le raccolte (`DocKind::ExerciseSet`) sono contenitori puri di soli `Embed` con scopo esplicito (`foglio | verifica | libera`).
2. **Epistemologia visiva (Motore vs LLM vs Fonte)**: il design distingue al primo sguardo ciò che il **motore CAS/numerico ha dimostrato** (bordo continuo, `.pill.cas` smeraldo, icona `shield-check`), ciò che **proviene dalla fonte senza conferma del motore** (bordo tratteggiato, `.pill.unv` ambra, `"Chiave non verificata"`) e ciò che il **valutatore cita dalla trascrizione dell'utente** (marcatori gemelli `[§1]..[§3]` in oro `--gold`).
3. **Rigore sugli stati incerti**: un errore di lettura dello store (`Unknown` → `"— Non disponibile"`) o un **OCR fallito** (nessun tentativo registrato) non vengono mai degradati a `"Nuovo"` o a `"Risposta errata"`.

---

## 2. Design Token (Riuso Linguaggio v2 + Estensioni Minime)

Il file importa **esattamente** il blocco `:root` (scuro, chiaro, `mono` e `--k-*` / `--r-*`) di [`quaderno.html`](docs/mockup/athena-vault/quaderno.html#L9-L20) e [`studio-v3.html`](docs/mockup/athena-v2/studio-v3.html#L10-L20). Zero gradienti radiali/conici, zero `backdrop-filter`.

### 2.1 Superfici, Testi, Contrasti WCAG AA e Nuovi Token Indispensabili
| Token CSS | Scuro (Hex) | Chiaro (Hex) | Contrasto su `surface` (S / C) | Ruolo nella Tavola `esercizi.html` |
| :--- | :--- | :--- | :--- | :--- |
| `--desk` / `--bg` | `#090B10` / `#0E1117` | `#DCE1EA` / `#F5F7FA` | — | Sfondo pagina (`.page`) / Scafo `.win`, `.titlebar` (`46px`), `.rail` (`64px`), Albero (`240px`), fondo miniatura `Scan`. |
| `--surface` / `--raised` | `#151922` / `#1C222E` | `#FFFFFF` / `#EEF1F6` | `1.0:1` / — | Card principali (`.pane`, `.card`) / Riquadri interni (`.inset`), cornice `Embed`, opzioni di risposta, barra passi. |
| `--float` / `--hover` / `--press` | `#212836` / `#262E3E` / `#2D3648` | `#FFFFFF` / `#E6EAF2` / `#DCE2ED` | — | Segmento attivo, popover correzione dubbio OCR / Hover righe (`44px`) e opzioni / Stato premuto (`scale(.97)`). |
| `--fg` / `--fg2` / `--fg3` | `#EEF1F7` / `#A7AEBD` / `#7E8698` | `#111520` / `#4B5465` / `#6B7384` | `15.8`/`18.1` · `7.9`/`7.6` · `4.5`/`4.7` | Consegna e formule / Metadati, passaggi, opzioni / Occhielli, contatori, **stato ignoto (`— Non disponibile`)**. |
| `--accent` / `--gold` | `#86B8FF` / `#E2BC63` | `#2F6BDB` / `#A87A16` | `8.7:1`/`5.1:1` · `9.5:1`/`4.7:1` | CTA primaria unica, focus ring, selezione / Citazioni fonte (`CitePill`) e **citazioni incrociate trascrizione↔criterio**. |
| `--ok` / `--warn` / `--err` | `#5DD6A2` / `#F2B65A` / `#FF8080` | `#14935F` / `#B9740B` / `#D33A3A` | `9.8`/`4.6` · `9.2`/`4.6` · `8.0`/`4.9` | Stato *Riuscito* e verifica CAS / Stato *Aiutato*, dubbi OCR e chiave *Non verificata* / Stato *Da rifare* ed errore OCR. |
| `--k-esercizio` *(esistente)* | `#5DD6A2` | `#14935F` | `9.8:1` / `4.6:1` | Tinta tipo `DocKind::Exercise` (icona `check-square`, sagoma grafo `8` esagono verticale). |
| **`--k-raccolta`** *(nuovo)* | **`#9AD66C`** | **`#367A1E`** | **`10.0:1` / `5.2:1`** | **Nuovo token tipo `DocKind::ExerciseSet` (`raccolta`)**: mappato su `Palette::series[7]` (Salvia), icona `list-checks`, `--k-raccolta-soft: color-mix(in srgb,var(--k-raccolta) var(--soft),transparent)`. |
| **`--ocr-doubt-bg`** *(nuovo)* | `color-mix(in srgb,var(--warn) 18%,transparent)` | `color-mix(in srgb,var(--warn) 15%,transparent)` | Testo `--fg` `>11:1` | Evidenziazione parole incerte nella trascrizione OCR (con bordo inferiore `2px solid var(--warn)`). |
| **`--cite-match-bg`** *(nuovo)* | `color-mix(in srgb,var(--gold) 16%,transparent)` | `color-mix(in srgb,var(--gold) 14%,transparent)` | Testo `--fg` `>12:1` | Sfondo comune del segmento citato nella trascrizione OCR e del badge `[§n]` nel criterio di valutazione. |

### 2.2 Tipografia, Spaziature, Raggi, Ombre e Motion
* **Font**: `Geist` (`400..700`, `tabular-nums` su tutti i punteggi, avanzamenti `5/8`, `grader_conf` e pagine), `Geist Mono` (`400..600` per formule DSL, marcatori `[§1]`, scorciatoie `<kbd>`), `"STIX Two Math", Georgia, serif` corsivo `1.08em` per variabili matematiche (`.math i`).
* **Scala tipografica**: `--eyebrow` `11.5px/16px` (`+0.06em` uppercase), `--small` `13px/18px`, `--body` `14.5px/22px`, `--lead` `16.5px/26px` (testo consegna `Task`), `--title` `19px/26px` (titolo carta esercizio), `--heading` `24px/30px` (titolo documento nel vault), `--display` `30px/36px`.
* **Spaziature e Raggi concentrici (`Shape::inner`)**: passo `4px`; `.win` `--r-win: 30px`; `.pane`/`.card` `--r-xl: 24px` (`padding: 20px`); `.embed`/`.task-box` `--r-lg: 20px`; `.inset`/criteri `--r-md: 16px`; bottoni/input `--r-sm: 12px`; righe albero (`28px`) e `<kbd>` `--r-xs: 9px`; chip/pill `999px`.
* **Ombre e Motion**: `--sh-card`, `--sh-float`, `--sh-win`, `--sh-glow` + filetto speculare `inset 0 1px 0 var(--hl)`. Durate `--d-fast: 120ms`, `--d-base: 220ms`, `--d-slow: 360ms` con `--ease: cubic-bezier(.16,1,.3,1)`; **`0ms`** con `#fermo` o `prefers-reduced-motion: reduce`.

---

## 3. Architettura della Tavola e Layout a `1440 px` e `760 px`

La tavola è un singolo file HTML autonomo (`docs/mockup/athena-vault-agente/esercizi.html`) con barra di commutazione vista in alto o via hash (`#libreria`, `#carte`, `#vault`, `#stati`, `#confronto`, combinabili con `#chiaro`, `#scuro`, `#fermo`).
* **Guscio comune (`AppShell`)**: `.titlebar` `46px` (marchio `.owl` + `Athena`, frecce `← →`, breadcrumb contestuale, pillola salute `.hbd`, ricerca `.srch` `264×32px`, toggle `#theme`, avatar `"MR"` `28px`).
* **Rail e Assistente Persistente (`D74`, `FASE-3.md`)**: `.rail` sinistra compatta da `64px` (voce **Esercizi** con icona `check-square` attiva in `#libreria` e `#carte`; voce **Quaderno** attiva in `#vault`). A destra, in tutte le viste della rotta Esercizi, è ancorato il dock **`AssistantPanel` (`width: 340px`)** con chip di contesto `"Sta guardando: Es. 4.2 Tiro del cannone"`.

### 3.1 Sezione 1 (`#libreria`) — Libreria nella Tab Esercizi + Cartella «Dalle fonti» + Pratica Generata
```
1440 px: Rail 64px │ AREA PRINCIPALE LIBRERIA (flex: 1 = 980px, padding 20px, gap 16px)           │ DOCK ASSISTENTE (340px)
                   │ [Fisica 1 ● ▾] [Analisi 1] [Geometria]   [🔍 Filtra esercizi...] [Stato ▾]   │ [✨ Sta guardando: Libreria Fisica 1]
                   │ ── RACCOLTE (DocKind::ExerciseSet · 3 card in griglia 3 col) ─────────────── │ ─────────────────────────
                   │ ┌─ [📋 Foglio] Halliday cap. 4 ─┐ ┌─ [🛡 Verifica] Cinematica 2D┐ ┌─ [✨ Pratica generata] ─┐
                   │ │ Moto nel piano · 5/8 █████░░░ │ │ Pre-esame · 2/5 ██░░░      │ │ Sessione adattiva (10)  │
                   │ │ [▶ Riprendi (Es. 4.6)] [Vault]│ │ [▶ Inizia verifica]        │ │ [⚡ Genera su misura]    │
                   │ └───────────────────────────────┘ └────────────────────────────┘ └─────────────────────────┘
                   │ ── ESERCIZI SCIOLTI E DALLE FONTI (Filtro cartella: [Tutti 24] [📁 Dalle fonti/Halliday cap. 4 (14)])
                   │ Riga 44px: [Icona Tipo] Titolo esercizio        │ Concetto          │ Origine + Fonte:p. │ Stato (Tripla cod.) │ Azione
```
* **A `760 px`**: la rail resta a `64px` (o bottom bar sotto `820px`), il dock `AssistantPanel` (`340px`) diventa un **cassetto destro (`Sheet` `320px` su `--scrim` `#090B108C`)** apribile dal bottone `[💬 Tutor]` nella testata; le 3 card delle Raccolte passano a `1 colonna` (o `2+1`); nella tabella degli esercizi sciolti le colonne *Concetto* e *Origine* si fondono in una sottoriga `12px fg3` sotto il titolo, mantenendo visibili *Titolo*, *Fonte+Pagina*, *Stato* e pulsante `[Risolvi]`.

### 3.2 Sezione 2 (`#carte`) — Carte di Esercizio (V/F, Scelta, Teoria, Svolgimento in Foto 4 Passi, Passo Passo)
* **Layout a `1440 px`**: Colonna centrale (`980px`) organizzata in **2 fasce impilate** (o selezionabili per ancora `#carte-foto` e `#carte-passi`) affiancate al **Dock Assistente (`340px`)** che mostra in cima al `Composer` l'**avviso preventivo obbligatorio**:
  * **Fascia superiore (3 carte compatte in griglia `4+4+4` col)**: **(A) Vero/Falso** (*«Nel moto parabolico senza attrito l'accelerazione nel vertice è nulla»*, 2 grandi pulsanti `min-height: 44px` `[V] Vero` / `[F] Falso`, esito con chiave verificata dal CAS); **(B) Scelta multipla** (4 opzioni `A..D` `min-height: 44px` con formula `.math`, badge `.pill.cas` sull'opzione coincidente con il motore); **(C) Teoria / Domanda aperta** (campo testo multi-riga + rubrica concettuale).
  * **Fascia centrale (`#carte-foto`, 12 col) — Svolgimento in Foto in 4 Passi**:
    * **Stepper orizzontale in testata (`height: 36px`)**: `① Carica foto (✓)` → `② Trascrizione e dubbi (attivo)` → `③ Conferma utente` → `④ Esito per criterio`.
    * **Corpo diviso in 2 colonne (`5fr + 7fr`, a `760px` impilate `1fr`)**:
      * *Sinistra (`5fr`)*: **Componente `Scan` (`K-21`)** con miniatura vettoriale SVG realistica di foglio quadrettato manoscritto (calcolo di $v_0$ e $x_G$ con cancellatura) + barra metadati foto (`IMG_2048.jpg · 1,4 MB · Locale`) + riquadro **Trascrizione OCR editabile** con **2 parole incerte evidenziate** (`v₀²` vs `v₀·2` e `cos² 45°`) e i **3 segmenti citati marcati `[§1]`, `[§2]`, `[§3]`** + bottone secondario `.btn.soft` `[✓ Conferma trascrizione e valuta]` (nessun `.btn.pri` duplicato nei dubbi OCR, come da `REVISIONE.md`).
      * *Destra (`7fr`)*: **Esito `judge_worked` per criterio** + pillola confidenza `Confidenza valutazione: 0,80 (1 dubbio OCR: −0,10)`. Elenca i **4 criteri**:
        1. **Impostazione** (`✓ Corretto` + citazione `[§1] «y(x) = x tan θ − g x² / (2 v₀² cos² θ)»` ritrovata alla riga 1).
        2. **Passaggi algebrici** (`✓ Corretto` + citazione `[§2] «v₀ = x / (cos θ · √(2(x tan θ − y)/g))»` ritrovata alla riga 3).
        3. **Unità di misura** (`⚠ Impreciso` + citazione `[§3] «v₀ = 19,8 m»` — manca `/s` nel passaggio intermedio).
        4. **Risultato finale** (`✓ 19,8 m/s = chiave 19,81 m/s (±0,5%)` — **deciso dal motore** `numeric_matches`, badge `.pill.cas` `[✓ Verificato dal motore]`). Accanto, un esempio di **Chiave dalla fonte non verificata** (`.pill.unv`).
  * **Fascia inferiore (`#carte-passi`, 12 col) — Risoluzione Passo Passo (`SolveSteps` / `RevealStep`)**:
    * Mostra i passi del risolutore (`Passo 1 di 3`, `Passo 2 di 3` rivelati; `Passo 3 di 3` chiuso dietro bottone `.btn.soft` `[👁 Mostra passo 3 · vale come aiuto]`). Ogni passo rivelato ha a destra il badge `.pill.cas` `[✓ Confrontato dal motore col passo precedente]` e sotto una **barra di risposta immediata** (`"Hai capito da qui? Scrivi la risposta finale prima di aprire il prossimo passo…"` + `.btn.pri` `[Invia risposta]`).

### 3.3 Sezione 3 (`#vault`) — Oggetto `Exercise` e `ExerciseSet` («Raccolta») nella Schermata Quaderno
Stessa griglia a 3 pannelli di [`quaderno.html`](docs/mockup/athena-vault/quaderno.html#L163-L167) (`Albero 240px` | `Documento flex: 1 = 716px` | `Pannello destro 340px`; a `760px` Albero e Pannello destro in cassetti `.d-tree` / `.d-right`):
* **Albero (`240px`)**: sotto `Fisica 1` mostra la cartella speciale **`📁 Dalle fonti / Halliday cap. 4 (14)`**, la raccolta **`[📋] Foglio 4 · Moto 2D`** (`--k-raccolta`) e l'esercizio selezionato **`[☑] Es. 4.2 Tiro del cannone`** (`--k-esercizio`).
* **Colonna centrale (`716px`, divisa in vista `Exercise` sopra e vista `ExerciseSet` sotto)**:
  1. **Oggetto `DocKind::Exercise` («Es. 4.2 Tiro del cannone»)**: barra `.obar` con `.kchip.kd-esercizio`, proprietà (`concetto: Moto del proiettile`, `fonte: Halliday cap. 4 p. 87`, `stato: Aiutato · 2 tentativi`), pulsante primario `.btn.s.pri` **`[▶ Risolvi nella tab Esercizi]`**. In `order[0]` il blocco **`Task`** (cornice `--raised` con bordo sinistro `3px solid var(--k-esercizio)`, testo ritagliato dalla fonte, badge `[Vedi figura a p. 87 ↗]`); sotto, lo spazio **`Svolgimento salvato (FillSlot)`** con il testo confermato dall'utente e il bottone `[💾 Salva lo svolgimento dal tentativo delle 14:22]`; in piede la **Storia dei tentativi** (tabella compatta: data, modo `Foto`/`Tastiera`, esito, passi usati).
  2. **Oggetto `DocKind::ExerciseSet` («Foglio 4 · Moto nel piano»)**: `.kchip` in `--k-raccolta`, proprietà `scopo = foglio`, `fonte = Halliday cap. 4`, `concetto = Moto del proiettile`, barra avanzamento `5/8 completati` + bottone `[▶ Avvia raccolta (3 rimasti)]`. Corpo composto **esclusivamente da blocchi `.embed.kd-esercizio`** compatti (ciascuno con titolo, stato tripla codifica e `[↗ Apri]`).

---

## 4. Componenti Chiave, Tripla Codifica degli Stati e Segni Semantici

### 4.1 Tripla Codifica Obbligatoria degli Stati dell'Esercizio (`ExerciseState`)
Nessuno stato si affida al solo colore. Ogni badge di stato (`.st-pill`, `height: 24px`, `padding: 0 9px 0 7px`, `border-radius: 999px`, `font: 600 12px/1 var(--font)`) combina **Colore + Icona Lucide `13px` + Testo esplicito**:

| Stato (`ExerciseState`) | Stile CSS (`.st-pill`) | Icona Lucide | Testo UI Esatto | Regola Semantica |
| :--- | :--- | :--- | :--- | :--- |
| **`New`** | `background: var(--raised); color: var(--fg2); border: 1px solid var(--line2)` | `circle` (vuoto) | **`Nuovo`** | Mai tentato (`0` righe in `interaction`). |
| **`Solved { at }`** | `background: color-mix(in srgb,var(--ok) 14%,transparent); color: var(--ok)` | `check-circle-2` | **`Riuscito · 14 nov`** | Risolto senza aiuti né passi rivelati. |
| **`Helped { at }`** | `background: color-mix(in srgb,var(--warn) 14%,transparent); color: var(--warn)` | `life-buoy` | **`Aiutato · 1 passo`** | Risolto dopo aver rivelato $\ge 1$ passo o chiesto al tutor (`D13`). |
| **`Failed { at }`** | `background: color-mix(in srgb,var(--err) 14%,transparent); color: var(--err)` | `rotate-ccw` | **`Da rifare`** | Ultimo tentativo errato o incompleto. |
| **`Unknown`** | `background: transparent; color: var(--fg3); border: 1px dashed var(--line2)` | `cloud-off` | **`— Non disponibile`** | **Lettura di `interaction` fallita**: mai confuso con `Nuovo` (regola Riftgate/Athena). |

### 4.2 Tripla Codifica di Tipo (`ExerciseKind`), Origine (`ItemOrigin`) e Scopo Raccolta
* **Tipo (`ExerciseKind`)**: chip neutro `height: 22px` con icona `13px` in `--k-esercizio`: `[⊙ Scelta]` (`list-todo`), `[◐ Vero/Falso]` (`toggle-left`), `[# Numerico]` (`hash`), `[Σ Formula]` (`sigma`), `[¶ Teoria]` (`align-left`), `[📷 Svolgimento]` (`camera`).
* **Origine (`ItemOrigin`) + Fonte**: `[📖 Dalla fonte · Halliday cap. 4, p. 87]` (`.cite` in `--gold` cliccabile → apre `SourceView`), `[✨ Dal tutor]` (`--accent`), `[✎ Scritto da me]` (`--fg2`).
* **Scopo della Raccolta (`purpose`)**: `[📋 Foglio]` (`--k-fonte` oro), `[🛡 Verifica]` (`--s1` corallo), `[🧭 Libera]` (`--k-concetto` giada).

### 4.3 Dubbi OCR e Citazioni Ritrovate (Stesso Segno in Trascrizione e Criterio)
1. **Dubbio OCR (`OcrHint`)**: nella trascrizione ogni token incerto è avvolto in `<span class="ocr-d" tabindex="0">v₀²<sup class="q">?</sup></span>` (`background: var(--ocr-doubt-bg); border-bottom: 2px solid var(--warn); border-radius: 4px; padding: 1px 4px`). Sotto la trascrizione, una riga `.ocr-fix` per dubbio mostra il confronto rapido: `Dubbio 1: letto «v₀²»` → chip cliccabili `[✓ È v₀²]` `[Sostituisci con v₀·2]` `[Modifica…]`.
2. **Citazione Ritrovata (`CriterionResult.quote`)**: quando il codice ritrova la sottostringa citata dal valutatore dentro la trascrizione confermata, **assegna un indice progressivo `[§1]`, `[§2]`, `[§3]`**:
   * **Nella trascrizione (a sinistra)**: il brano citato è racchiuso in `<mark class="cite-m"><b class="c-id">§1</b> y(x) = x tan θ − …</mark>` (`background: var(--cite-match-bg); border-bottom: 1.5px solid var(--gold); color: var(--fg); border-radius: 4px; padding: 1px 5px`).
   * **Nel criterio (a destra)**: la riga del criterio riporta **lo stesso badge `.c-id` (`§1`)** seguito dall'estratto tra caporali `«y(x) = x tan θ − …»` su fondo `--cite-match-bg`. Una citazione scartata dal codice (non sottostringa) non mostra alcun badge e appare come `"Citazione scartata (non presente nella trascrizione)"` in `--fg3`.

### 4.4 «Verificato dal motore» vs «Chiave non verificata»
* **Verificato dal motore (`verified: true`)**: `.pill.cas` — fondo `color-mix(in srgb,var(--ok) 14%,transparent)`, **bordo continuo** `1px solid color-mix(in srgb,var(--ok) 32%,transparent)`, testo `--ok`, icona `shield-check` + testo **`✓ Verificato dal motore`** (o `✓ Equivalenza CAS confermata`).
* **Non verificata (`verified: false`)**: `.pill.unv` — fondo `color-mix(in srgb,var(--warn) 10%,transparent)`, **bordo tratteggiato** `1px dashed var(--warn)`, testo `--warn`, icona `triangle-alert` + testo **`⚠ Chiave dalla fonte · non verificata dal motore`**.

### 4.5 Tutti gli Stati Operativi (Sezione 4 `#stati` o integrati nelle viste)
* **Hover / Focus visibile / Attivo / Disabilitato**: `:hover` → `--hover` + `translateY(-2px)` sulle card; `:focus-visible` → `outline: 2px solid var(--accent); outline-offset: 2px`; `:active` → `--press` + `scale(.97)`; `:disabled` → `opacity: .45`.
* **Vuoto**: card `.empty-st` con bordo tratteggiato `--line2`, icona `check-square` `28px` in `--fg3`, titolo *"Nessun esercizio per questo filtro"* e 2 azioni (`[📖 Estrai esercizi da Halliday cap. 4]` e `[✨ Chiedi al tutor di proporne 3]`).
* **In corso**: (1) **Estrazione dalla fonte in corso**: banner `.job-bar` in cima alla libreria con barra lineare `.bar` `8/14 esercizi ritagliati da Halliday cap. 4` + dubbio residuo `"2 esercizi numerati non letti: Es. 4.7, 4.12"`; (2) **OCR in corso**: skeleton geometrico sulle righe della trascrizione con stato `"Lettura del manoscritto in corso…"`.
* **Errore OCR (`Failed` ≠ risposta vuota)**: callout `.err-box` (`border-left: 3px solid var(--err)`, fondo `color-mix(in srgb,var(--err) 10%,var(--raised))`): **"Lettura della foto non riuscita (immagine sfocata o servizio OCR irraggiungibile)"** + sottotitolo esplicito **`Nessun tentativo è stato registrato: l'esercizio resta aperto`** + azioni `[📷 Riprova con un'altra foto]` e `[⌨ Scrivi la risposta a tastiera]`.
* **Non disponibile**: riga esercizio con `.st-pill` `— Non disponibile` e carta con chiave `— Chiave non disponibile (errore di lettura dello store)` + bottone `[↻ Riprova lettura]`.

---

## 5. Confronto Onesto delle Opzioni per il Proprietario (Sezione 5 `#confronto`)

Due griglie `.g12` affiancate (`6 col + 6 col` a `1440px`, impilate a `760px`), **stessa altezza, stessi caratteri, stesso dataset (`Halliday cap. 4 · 14 esercizi estratti` e `Tentativo Es. 4.2 · IMG_2048.jpg`)**, senza colori promozionali sbilanciati:

| Confronto | Colonna Sinistra (`c6`) — Opzione 1 *(Raccomandata dal README)* | Colonna Destra (`c6`) — Opzione 2 | Differenza Visiva Resa Evidente |
| :--- | :--- | :--- | :--- |
| **A · Ingestione esercizi dalle fonti** | **A1 · Ingresso diretto in `Dalle fonti/<fonte>`** `[Raccomandata]`: appena `import_exercises` termina, l'albero del vault mostra già la cartella `📁 Dalle fonti / Halliday cap. 4 (14)` e la raccolta `Foglio · Halliday cap. 4` pronte all'uso, con badge informativo `"14 esercizi ritagliati dal codice · 0 testo LLM"`. | **A2 · Proposta nel vassoio (1 clic per fonte)**: l'albero non cambia finché l'utente non apre la fascia superiore **`Vassoio proposte (1)`** e clicca `[✓ Accetta 14 esercizi da Halliday cap. 4]` o `[✕ Scarta]`. | In **A1** zero attrito (il testo è già verificato per costruzione dal codice sulle àncore); in **A2** compare la barra intermedia del vassoio con un clic obbligatorio per ogni PDF ingerito. |
| **C · Foto degli svolgimenti** | **C1 · Conservate in locale accanto al tentativo** `[Raccomandata]`: nella *Storia dei tentativi* dell'esercizio, la riga del tentativo mostra la miniatura `48×36px` del manoscritto con pulsante `[🔍 Rivedi foto originale]` e badge `[🔒 Solo in locale · 1,4 MB · mai sincronizzata]`. | **C2 · Scartate dopo la conferma della trascrizione**: nella *Storia dei tentativi* resta solo la trascrizione testuale confermata con il badge `[🗑 Foto eliminata dopo la conferma · 0 MB su disco]` e nessun modo di riaprire il manoscritto. | In **C1** lo studente può contestare o ricontrollare un dubbio OCR giorni dopo confrontando foto e testo; in **C2** risparmia spazio disco ma perde per sempre l'originale scritto a mano. |

---

## 6. Dati in Primo Piano, Flussi, Scorciatoie e Accessibilità

* **Rappresentazioni dati (nessun grafico decorativo)**:
  1. **Avanzamento Raccolta (`SetRow.done/total`)**: barra segmentata a 8 tacche (`.seg-bar`, `height: 7px`, ogni tacca colorata col token dello stato: `--ok` riuscito, `--warn` aiutato, `--err` da rifare, `--raised` nuovo) + frazione `5/8` in `Geist Mono`.
  2. **Confidenza valutazione foto (`grader_conf`)**: indicatore numerico `0,80` in `Geist Mono` + barra lineare `4px` con scomposizione in tooltip/sottotitolo (`Base 0,90 concordanza motore/valutatore − 0,10 per 1 dubbio OCR`).
* **Avviso preventivo aiuto del tutor (`D13`, `FASE-3.md`)**: quando un esercizio è aperto, sopra il campo di input del dock `AssistantPanel` compare una fascia fissa (`background: color-mix(in srgb,var(--warn) 12%,var(--raised)); border: 1px solid color-mix(in srgb,var(--warn) 30%,transparent); border-radius: var(--r-sm); padding: 7px 10px`): icona `lightbulb` `--warn` + **"Chiedere al tutor durante l'esercizio vale come aiuto (stato «Aiutato»)"**, e il placeholder del composer recita *"Chiedere aiuto qui non fa contare l'esercizio…"*.
* **Scorciatoie e Accessibilità**: `<kbd>1</kbd>..<kbd>4</kbd>` opzioni scelta multipla, `<kbd>V</kbd>/<kbd>F</kbd>` vero/falso, `<kbd>Alt+P</kbd>` rivela passo successivo, `<kbd>Ctrl+Invio</kbd>` conferma trascrizione/risposta, `<kbd>Ctrl+J</kbd>` apre/chiude il dock assistente. Tutti i bottoni d'opzione, upload foto e chip di correzione OCR hanno **target minimo $\ge 44\times 44\text{ px}$** (o `min-height: 38px` con `6px` di gap esclusivo su desktop), attributi `aria-pressed` / `aria-current`, e annunci `aria-live="polite"` al cambio passo o stato OCR.

---

## 7. Errori Tipici da Evitare (Checklist di Revisione)

1. **Mai confondere `Unknown` con `New`**: se la lettura di `interaction` fallisce, non disegnare il pallino vuoto `"Nuovo"`, ma sempre `"— Non disponibile"` in `--fg3` con bordo tratteggiato.
2. **Mai registrare un tentativo su errore OCR**: lo stato d'errore della foto deve dichiarare esplicitamente che l'esercizio è ancora aperto e che nessun fallimento è stato salvato.
3. **Mai doppie CTA primarie `.btn.pri` nella stessa carta**: nel flusso foto, `"Conferma trascrizione"` nei dubbi OCR usa `.btn.soft`; una sola `.btn.pri` è attiva per vista.
4. **Mai font corsivi CSS (`Caveat`) o righe CSS per il manoscritto**: come stabilito in `REVISIONE.md` (`K-21`), il componente `Scan` deve mostrare un'immagine/SVG realistica del foglio scritto a mano accanto alla trascrizione tipografica.
5. **Mai nascondere l'avviso sul tutor dentro un tooltip**: lo studente deve leggere *prima* di inviare un messaggio in chat che l'aiuto riduce il credito dell'esercizio aperto.
