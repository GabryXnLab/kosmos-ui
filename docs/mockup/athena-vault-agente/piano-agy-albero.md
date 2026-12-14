# Piano Estetico e Architettura UI — Tavola «Albero delle conoscenze» (`docs/mockup/athena-vault-agente/albero.html`)

---

## 1. Direzione Estetica e Motivazione

**«Cartografia Accademica di Precisione» (Strumento Tecnico ad Alta Densità)**  
L'Albero delle conoscenze non è un widget gamificato a "skill-tree" da videogioco, né una mappa mentale decorativa: è uno **strumento diagnostico e operativo per uno studente di Ingegneria** (Marco Rossi, Analisi 1 e Fisica 1) che prepara un esame reale con scadenza fissa (*12 gennaio · Fisica 1*).  

1. **Separazione visiva tra Codice Deterministico e Sintesi IA**: tutto ciò che è misurato dal modello bayesiano o calcolato dal motore simbolico (padronanza, incertezza, catena dei prerequisiti, verdetto della verifica, validazione CAS) usa geometrie nette, bordi continui, cifre tabulari `Geist Mono` (`tnum`) e tinte semantiche piene (`--ok`, `--gold`, `--err`, `--accent`). Tutto ciò che è provvisorio o generato su richiesta dall'assistente («Vault temporaneo» di *Spiegamelo*) usa **bordi tratteggiati in oro (`--gold`)**, superfici a bassa saturazione e fasce di stato esplicite («BOZZA NON SALVATA»).
2. **Profondità GPUI-Nativa senza artifici**: in conformità totale con il renderer GPUI (`docs/RENDERER.md`), la gerarchia spaziale è costruita **esclusivamente** con i 5 gradini di luminanza delle superfici (`--desk` < `--bg` < `--surface` < `--raised` < `--float`), gradienti lineari verticali a 180° (`--card-bg`), filetti di luce superiori da `1px` (`inset 0 1px 0 var(--hl)`) e ombre portate stratificate (`--sh-card`, `--sh-float`). Nessun `backdrop-filter: blur()`, nessun gradiente radiale o conico, nessuna animazione decorativa continua.
3. **Densità da banco di lavoro**: ogni pixel comunica stato. Il grafo mostra simultaneamente ~40 concetti divisi per livello di prerequisito e corsia disciplinare (Analisi 1 a sinistra, Fisica 1 a destra), permettendo di leggere a colpo d'occhio: *cosa so già* (anello di padronanza + spunta di verifica), *cosa posso sbloccare oggi* (frontiera a doppio anello `--accent`), e *quali passi mi separano dall'obiettivo d'esame* (cammino numerato `1..N` verso *Oscillatore armonico*).

---

## 2. Design Token (Linguaggio Visivo v2 + Estensioni Coerenti)

Si mantengono **inalterati** tutti i token di `:root` (scuro) e `:root[data-theme=light]` (chiaro) definiti in [grafo-locale.html](docs/mockup/athena-vault/grafo-locale.html#L10-L20) e [grafo-globale.html](docs/mockup/athena-vault/grafo-globale.html#L167-L172), aggiungendo **solo 4 token derivati** con naming coerente per gli stati specifici dell'albero e del vault temporaneo.

### 2.1 Palette Superfici, Testi e Semantica (Scuro / Chiaro)

| Token CSS | Hex Scuro (`:root`) | Hex Chiaro (`[data-theme=light]`) | Ruolo Architetturale |
| :--- | :--- | :--- | :--- |
| `--desk` | `#090B10` | `#DCE1EA` | Sfondo esterno finestra e **tela SVG del DAG** (massimo contrasto per nodi e archi) |
| `--bg` | `#0E1117` | `#F5F7FA` | Guscio finestra (`.win`), sfondo pillole etichette nodo (`.lb rect`), mini-box formule |
| `--surface` | `#151922` | `#FFFFFF` | Base inferiore delle card, cassetti laterali a 760 px |
| `--raised` | `#1C222E` | `#EEF1F6` | Controlli, chip, input di ricerca, traccia di fondo degli anelli (`.rg .trk`), riquadri `.inset` |
| `--float` | `#212836` | `#FFFFFF` | Menu contestuale nodo, popover, segmenti attivi, pillola obiettivo, dialoghi flottanti |
| `--hover` / `--press` | `#262E3E` / `#2D3648` | `#E6EAF2` / `#DCE2ED` | Stati interattivi di righe, pulsanti e voci del menu contestuale |
| `--fg` | `#EEF1F7` | `#111520` | Testo primario, titoli concetti, cifre di padronanza, nodo in fuoco |
| `--fg2` | `#A7AEBD` | `#4B5465` | Testo secondario, metadati, relazioni, spiegazioni del verdetto |
| `--fg3` | `#7E8698` | `#6B7384` | Eyebrow, contatori secondari, stato «Non visto» / valore ignoto («—») |
| `--line` / `--line2` | `#FFFFFF12` / `#FFFFFF22` | `#10182814` / `#10182824` | Bordi strutturali `1px` (`--line`) e bordi ad alto stacco per card/float (`--line2`) |
| `--accent` / `--onacc` | `#86B8FF` / `#0B1730` | `#2F6BDB` / `#FFFFFF` | Focus ring, **Frontiera** (doppio anello), CTA primarie, selezione nodo |
| `--ok` | `#5DD6A2` | `#14935F` | Padronanza **Superato** ($\ge 0{,}80$), spunta nodo verificato, badge «Valutata dal motore», Verdetto Superato |
| `--gold` | `#E2BC63` | `#A87A16` | Padronanza **Quasi** ($0{,}50\text{–}0{,}79$), **Cammino verso l'obiettivo**, cornice **Vault temporaneo non salvato** |
| `--warn` | `#F2B65A` | `#B9740B` | Avviso prerequisiti non superati, avviso aiuto nella chat durante la verifica, verdetto Non conclusivo |
| `--err` | `#FF8080` | `#D33A3A` | Padronanza **Fragile** ($< 0{,}50$), prerequisito bloccante mancante, stato di errore lettura modello |

### 2.2 Token Disciplinari, Oggetti del Vault (`--k-*`), Relazioni (`--r-*`) ed Estensioni

- **Materie nell'Albero**:
  - `--s-analisi: var(--s0)` (`#86B8FF` scuro / `#2F6BDB` chiaro) — Corsia sinistra: Analisi 1 (19 concetti).
  - `--s-fisica: var(--s1)` (`#FF9F70` scuro / `#C8501A` chiaro) — Corsia destra: Fisica 1 (21 concetti).
- **Oggetti del Vault e Bozze di «Spiegamelo»** (già in `:root`):
  - `--k-concetto` (`#6FD8C6` / `#0C7F6D`), `--k-nota` (`#86B8FF` / `#2F6BDB`), `--k-eq` (`#F0C975` / `#8F6408`), `--k-grafico` (`#38D9FF` / `#0E7490`), `--k-formulario` (`#E2BC63` / `#966C10`), `--k-esercizio` (`#5DD6A2` / `#14935F`), `--k-schema` (`#6FD8C6` / `#0C7F6D`), `--k-fonte` (`#E2BC63` / `#A87A16`).
- **Relazioni usate nel DAG**:
  - `--r-richiede` (`#FF9F70` / `#C8501A`) per gli archi di prerequisito diretto; `--r-applica` (`#E2BC63` / `#966C10`) per i ponti trasversali Analisi 1 $\to$ Fisica 1.
- **Estensioni coerenti (solo 4 variabili CSS derivate da token esistenti)**:
  ```css
  :root {
    --k-unseen: var(--fg3); /* Nodo non visto: #7E8698 scuro / #6B7384 chiaro */
    --path-c: var(--gold);  /* Cammino verso obiettivo: #E2BC63 scuro / #A87A16 chiaro */
    --path-soft: color-mix(in srgb, var(--gold) 16%, transparent);
    --draft-bg: linear-gradient(180deg, color-mix(in srgb, var(--gold) 8%, var(--surface)), var(--surface));
  }
  ```

### 2.3 Coppie Testo/Sfondo e Verifica Contrasto WCAG AA

| Coppia Testo / Sfondo | Scuro (Hex su Hex) | Rapporto Scuro | Chiaro (Hex su Hex) | Rapporto Chiaro | Esito WCAG AA |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `--fg` su `--desk` (etichette su tela DAG) | `#EEF1F7` su `#090B10` | **16.8 : 1** | `#111520` su `#DCE1EA` | **13.4 : 1** | AAA ($\ge 7:1$) |
| `--fg` su `--surface` (card, pannelli) | `#EEF1F7` su `#151922` | **14.2 : 1** | `#111520` su `#FFFFFF` | **18.1 : 1** | AAA ($\ge 7:1$) |
| `--fg2` su `--surface` (metadati, spiegazioni) | `#A7AEBD` su `#151922` | **7.3 : 1** | `#4B5465` su `#FFFFFF` | **7.6 : 1** | AAA ($\ge 7:1$) |
| `--fg3` su `--surface` (eyebrow, ignoto «—») | `#7E8698` su `#151922` | **4.6 : 1** | `#6B7384` su `#FFFFFF` | **4.8 : 1** | AA ($\ge 4.5:1$) |
| `--onacc` su `--accent` (CTA primaria `.btn.pri`) | `#0B1730` su `#86B8FF` | **9.1 : 1** | `#FFFFFF` su `#2F6BDB` | **5.1 : 1** | AA ($\ge 4.5:1$) |
| `--ok` su `--raised` (chip Superato / CAS) | `#5DD6A2` su `#1C222E` | **8.4 : 1** | `#14935F` su `#EEF1F6` | **4.6 : 1** | AA ($\ge 4.5:1$) |
| `--gold` su `--raised` (chip Quasi / Bozza) | `#E2BC63` su `#1C222E` | **8.1 : 1** | `#A87A16` su `#EEF1F6` | **4.6 : 1** | AA ($\ge 4.5:1$) |
| `--err` su `--raised` (chip Fragile / Errore) | `#FF8080` su `#1C222E` | **6.2 : 1** | `#D33A3A` su `#EEF1F6` | **4.9 : 1** | AA ($\ge 4.5:1$) |

### 2.4 Scala Tipografica (`Geist`, `Geist Mono`, `STIX Two Math`)

- **Font primari**: `--font: "Geist", ui-sans-serif, system-ui, sans-serif`; `--mono: "Geist Mono", ui-monospace, monospace`; `.math: "STIX Two Math", "Cambria Math", Georgia, serif` (`1.08em`).
- **Ruoli**:
  - `--eyebrow`: `600 11.5px/16px var(--font)`, `letter-spacing: 0.06em`, `UPPERCASE` (intestazioni di livello `LIVELLO 3 · DERIVATE E DINAMICA`, sezioni pannello, badge «DECISO DAL CODICE»).
  - `--small`: `400 13px/18px var(--font)` (controlli barra, voci menu contestuale, storia verifiche).
  - `--body`: `400 14.5px/22px var(--font)`, `letter-spacing: -0.005em` (testo domande di verifica, bozze di *Spiegamelo*, messaggi chat).
  - `--title`: `600 19px/26px var(--font)`, `letter-spacing: -0.015em` (titolo del nodo nel pannello dettaglio, esito del Verdetto).
  - `--heading`: `600 24px/30px var(--font)`, `letter-spacing: -0.02em` (titolo modale/vista Verifica e Vault Temporaneo).
  - **Numeri e metriche (`.tnum .mono`)**: `font-variant-numeric: tabular-nums` obbligatorio su tutte le percentuali di padronanza (`86% ± 6%`), crediti pesati (`0,86 / 0,80`), date (`21 nov`), passi (`Passo 3 di 6`) e badge del cammino (`1..6`).

### 2.5 Spaziature, Raggi, Ombre e Motion

- **Spaziature (passo di 4 px)**: padding esterno pagina `16px`; padding interno `.gmain` `12px` (`8px` a 760 px); gap tra pannelli `12px`; padding card `--pad: 20px` (`.card.tight: 16px`); altezza controlli `--ctl-h: 38px` (variante compatta barra `.btn.sm: 30px`, `.mc: 28px`); altezza riga interattiva minima `--row-h: 44px` per opzioni di risposta e righe prerequisiti.
- **Raggi concentrici (`Shape::inner`)**: finestra `--r-win: 30px`; pannelli e tela DAG `--r-xl: 24px`; barra superiore e card interne `--r-lg: 20px`; riquadri `.inset` e menu contestuale `--r-md: 16px`; pulsanti e input `--r-sm: 12px`; pillole e tag `--r-xs: 9px` (o `999px` per `.chip` e `.seg` nel preset `athena`).
- **Ombre (solo box-shadow nativi GPUI)**:
  - `--sh-card`: `0 1px 1px #00000040, 0 6px 14px -6px #00000073` + `inset 0 1px 0 var(--hl)`
  - `--sh-float`: `0 24px 64px -12px #000000A0` (menu contestuale, cassetti a 760 px, hover card)
  - `--sh-glow`: `0 8px 20px -6px color-mix(in srgb, var(--accent) 38%, transparent)` (solo su `.btn.pri`)
- **Motion**:
  - `--d-fast: 120ms`, `--d-base: 220ms`, `--d-slow: 360ms`; `--ease: cubic-bezier(.16, 1, .3, 1)`, `--spring: cubic-bezier(.34, 1.45, .5, 1)`.
  - Usato **solo** per transizioni di stato (hover/press `90ms`, apertura cassetti a 760 px `360ms var(--spring)`, cambio scheda nel pannello destro `120ms`). Nessun loop CSS infinito; pieno supporto a `@media (prefers-reduced-motion: reduce)` e classe `.still` per catture deterministiche `scatta.sh`.

---

## 3. Layout della Schermata (1440 px e 760 px) e Architettura del DAG

### 3.1 Scelta Motivata: Livelli Orizzontali (Flusso Top-to-Bottom) vs Verticali (Left-to-Right)

**Proposta: Livelli Orizzontali impilati dall'alto verso il basso (Flusso Verticale Top $\to$ Bottom, $L_0 \to L_7$), divisi in 2 corsie verticali affiancate (Analisi 1 a sinistra | Fisica 1 a destra).**

**Perché questa scelta batte il flusso Left-to-Right (specialmente a 760 px):**
1. **Geometria delle etichette in italiano**: i nomi dei 40 concetti (*«Scomposizione vettoriale»*, *«Equazioni differenziali 2° ord.»*, *«Teorema fondamentale del calcolo»*) sono stringhe orizzontali larghe `115–168 px` e alte `18 px`. In un layout Left-to-Right (8 colonne verticali), 8 colonne richiederebbero `8 × 190 px = 1520 px` di larghezza minima, rendendo il grafo illeggibile sia a 1440 px (dove la tela centrale è larga `620–940 px`) sia a 760 px (`672 px`).
2. **Invarianza tra 1440 px e 760 px**: disponendo ciascun livello di prerequisito come una **fascia orizzontale** (da 4 a 6 nodi per riga: 2–3 in Analisi 1 a sinistra, 2–3 in Fisica 1 a destra), l'intera larghezza del DAG occupa esattamente **`860 px` di coordinate SVG** (`viewBox="0 0 880 1120"`), che entra **senza alcuno scroll orizzontale** sia nella tela di 1440 px sia nella tela di 760 px! Lo scorrimento avviene solo lungo l'asse verticale (rotella/trackpad), naturale come leggere una pagina.
3. **Ponti interdisciplinari puliti**: con **Analisi 1** nella metà sinistra (`x: 24..420`) e **Fisica 1** nella metà destra (`x: 456..856`), i prerequisiti matematici della fisica (*Derivata prima $\to$ Velocità istantanea*, *Integrale definito $\to$ Lavoro di una forza*, *EDO 2° ordine $\to$ Oscillatore armonico*) attraversano la linea mediana verticale (`x = 438`) con archi diagonali corti e ordinati dal livello $L_k$ al livello $L_{k+1}$, senza mai incrociare gli archi interni della materia.

### 3.2 I ~40 Concetti strutturati in 8 Livelli ($L_0 \dots L_7$)

| Fascia Livello (`y` SVG) | Corsia Sinistra: **Analisi 1** (`--s-analisi`, 19 nodi) | Corsia Destra: **Fisica 1** (`--s-fisica`, 21 nodi) |
| :--- | :--- | :--- |
| **L0 · Fondamenta** (`y: 76`) | 1. Insiemi numerici ($\mathbb{R}$) · 2. Trigonometria · 3. Funzioni elementari | 20. Grandezze e dimensioni · 21. Vettori nel piano · 22. Sistemi di riferimento |
| **L1 · Limiti e Cinematica 1D** (`y: 210`) | 4. Successioni · 5. Limiti di funzione · 6. Infinitesimi e asintoti | 23. Scomposizione vettoriale · 24. Cinematica del punto · 25. Moto rettilineo uniforme |
| **L2 · Continuità e Moti 2D** (`y: 344`) | 7. Funzioni continue · 8. Teoremi sulle continue · 9. Rapporto incrementale | 26. Moto uniformemente accelerato · 27. **Moto parabolico** · 28. Moto circolare uniforme |
| **L3 · Derivate e Dinamica** (`y: 478`) | 10. **Derivata prima** · 11. Regole di derivazione · 12. Teoremi di Rolle e Lagrange | 29. Moto relativo · 30. **Leggi di Newton** · 31. Forze d'attrito e vincoli |
| **L4 · Studio e Lavoro/Energia** (`y: 612`) | 13. Derivate successive e convessità · 14. Studio di funzione · 15. Formula di Taylor | 32. Dinamica circolare · 33. **Lavoro ed energia cinetica** · 34. **Forze conservative e potenziale** |
| **L5 · Integrali e Conservazione** (`y: 746`) | 16. Primitiva e integrale indefinito · 17. **Integrale definito (Riemann)** | 35. Conservazione dell'energia · 36. Impulso e quantità di moto · 37. Urti elastici e anelastici |
| **L6 · Teorema Fond. ed EDO 1°** (`y: 880`) | 18. **Teorema fondamentale del calcolo** · 19a. EDO del 1° ordine | 38. Momento angolare · 39. **Forza elastica (Legge di Hooke)** |
| **L7 · EDO 2° e Oscillazioni** (`y: 1014`) | 19b. **EDO lineari del 2° ordine** *(Frontiera)* | 40. **Oscillatore armonico** *(Obiettivo · 12 gen)* · 41. Pendolo semplice · 42. Oscillazioni smorzate |

*(Totale: 42 nodi concettuali, densità calibrata con passo orizzontale `136 px` e passo verticale tra livelli `134 px`).*

### 3.3 Disposizione dei Pannelli a 1440 px (Desktop) e 760 px (Compatto/Cassetti)

```
+--------------------------------------------------------------------------------------------------+
| TITLEBAR (46px): Logo Athena | Back/Fwd | Quaderno > Albero delle conoscenze | Salute | Cerca |MR|
+------+---------------------------------------------------------+---------------------------------+
| RAIL | COLONNA CENTRALE: ALBERO DELLE CONOSCENZE (flex: 1)     | COLONNA DESTRA (384px)          |
| 64px | +-----------------------------------------------------+ | +-----------------------------+ |
|      | | BARRA COMANDI (.gbar, 48px):                        | | | SELETTORE VISTA (.rtabs):   | |
| Oggi | | [Cerca concetto...] | [Fisica 1][Analisi 1] | [Stato]| | | [Dettaglio nodo] [Verifica] | |
| Mat. | | [Obiettivo: 🎯 Oscillatore armonico (12 gen) v]     | | | [Spiegamelo (6)] [B1 vs B2] | |
| Stu. | +-----------------------------------------------------+ | +-----------------------------+ |
| [Qua]| | BARRA STRATI (.sbar, 40px):                         | | | CORPO ISPETTORE / FLUSSO    | |
| Rip. | | Strato: (• Padronanza | ◎ Frontiera 5 | ↝ Cammino 6)| | | (flex: 1, scrollabile):     | |
| Cal. | | Legenda contestuale + [Adatta] [Espandi vista]      | | | - Dettaglio + Prerequisiti  | |
| Str. | +-----------------------------------------------------+ | |   + Storia verifiche        | |
| ---  | | TELA DAG (.cv, sfondo --desk, flex: 1):             | | | - oppure Flusso Verifica 1/5| |
| Pro. | | +-----------------------+-------------------------+ | | |   + Verdetto Codice         | |
| Imp. | | | CORSIA ANALISI 1      | CORSIA FISICA 1         | | | | - oppure Vault Temporaneo   | |
|      | | | L0..L7 + Nodi + Archi | L0..L7 + Cammino 1..6   | | | +-----------------------------+ |
|      | | | + Menu contestuale    | + Controlli Zoom        | | | | DOCK ASSISTENTE (Chat,236px)| |
|      | | +-----------------------+-------------------------+ | | | Chip: 👁 Oscillatore · albero| |
|      | +-----------------------------------------------------+ | | [Avviso aiuto in verifica]  | |
+------+---------------------------------------------------------+---------------------------------+
```

#### Misure Esatte a `1440 × 860 px`:
- **Guscio**: `.page` (`padding: 16px`), `.win` (`1408 × 828 px`, `border-radius: 30px`), `.titlebar` (`height: 46px`), `.rail` a icone fissa (`width: 64px`, come in `grafo-globale.html` e `quaderno.html` per massimizzare lo spazio di lavoro).
- **Area principale (`.main.amain`)**: `1344 × 782 px`, `padding: 12px`, `gap: 12px`, `display: flex`.
- **Colonna Sinistra/Centrale — Tela Albero (`.apanel`)**: `flex: 1` (`width: 924 px`), composta da:
  1. **Barra primaria (`.gbar`, `height: 48px`, `border-radius: 20px`)**: Ricerca (`width: 210px`) + divisore `.vs` + chip Materie (`.mc.m-analisi`, `.mc.m-fisica`) + filtro Stato dropdown/pillola (`Tutti · 42`, `Fragili · 5`, `Da verificare · 8`) + spazio `.sp` + **Selettore Obiettivo** (`.goal-pill`, `height: 32px`, `background: var(--float)`, icona bersaglio `--gold`, testo `Obiettivo: Oscillatore armonico · 12 gen`, contatore `6 passi`).
  2. **Barra degli strati e stato (`.sbar`, `height: 42px`, `border-radius: 16px`)**: `Strato` con segmented control `.seg` (`Padronanza`, `Frontiera (5)`, `Cammino (6)`, `Tutti combinati`) + legenda sintetica contestuale `.slg.on` + pulsanti rapidi di simulazione stato per la tavola (`Pieno`, `Vuoto`, `Errore`, `Motore off`, `Calcolo…`).
  3. **Tela SVG del DAG (`.cv`, `flex: 1`, `height: 644px`, `background: var(--desk)`, `border-radius: 24px`)**: contiene il DAG a 8 livelli, il **Menu contestuale del nodo** ancorato al nodo cliccato, i controlli zoom in basso a destra (`.zoom`) e, quando attiva la modalità *Vault Temporaneo / Confronto B1-B2*, un cassetto/foglio sovrapposto o espandibile.
- **Colonna Destra — Ispettore Multi-Stato + Dock Assistente (`.aside-col`, `width: 384px`, `flex: none`, `display: flex; flex-direction: column; gap: 12px`)**:
  1. **Pannello Superiore — Ispettore del Nodo & Flussi (`.pane.p-insp`, `flex: 1`, `min-height: 460px`, `border-radius: 24px`)**:
     - Testata `.rtabs` (`height: 46px`) con `.seg` a 4 schede ispezionabili nel mockup:
       - **`Dettaglio`** (stato predefinito: ispettore completo del nodo selezionato *Oscillatore armonico* o *EDO 2° ordine*);
       - **`Verifica (5)`** (flusso «Verifica conoscenza» con switch tra *Domanda 3/5* e *Verdetto del codice*);
       - **`B1 vs B2`** (apre il confronto affiancato delle due politiche per il proprietario);
       - **`Spiegamelo`** (mostra il *Vault temporaneo non salvato* al passo 3 di 6).
     - *(Nota: quando si clicca «B1 vs B2» o «Spiegamelo», oppure il pulsante «Espandi» `i-maximize-2`, il pannello può allargarsi a `680px` sopra il margine destro della tela così da mostrare i due pannelli di verdetto B1 e B2 perfettamente affiancati `320px + 320px` o il foglio di lettura del Vault temporaneo).*
  2. **Pannello Inferiore — Dock dell'Assistente (`.pane.p-dock`, `height: 256px` espandibile a `380px`, `border-radius: 24px`)**:
     - Sempre visibile in basso a destra, così lo studente vede in tempo reale che Athena lo segue mentre esplora l'albero o sostiene una verifica.

#### Misure Esatte e Comportamento a `760 × 860 px` (Compatto / Cassetti):
- A `@media (max-width: 900px)` (testato a `760 px` con `scripts/scatta.sh --larghezza 760`):
  - `.rail` resta a `64px` (solo icone); `.titlebar .tb-brand b` e il testo della searchbar globale si comprimono (`width: 32px`).
  - La colonna centrale `.apanel` occupa **tutta la larghezza disponibile (`760 - 32 - 64 - 16 = 648 px`)**.
  - `.gbar` va su due righe ordinate (`flex-wrap: wrap; padding: 8px 10px; gap: 8px`):
    - Riga 1: Input cerca (`flex: 1`) + Pulsante cassetto destro **`.dr-btn`** (`height: 32px`, `background: var(--accent-soft)`, `color: var(--accent)`, testo `Dettaglio & Chat`).
    - Riga 2: Chip materie (`Fisica 1`, `Analisi 1`) + Selettore Obiettivo (`🎯 Oscillatore · 6 passi`).
  - **La colonna destra `.aside-col` diventa un Cassetto Laterale Destro (`.aside-col` con `position: absolute; top: 8px; right: 8px; bottom: 8px; width: 364px; z-index: 30; box-shadow: var(--sh-float); transform: translateX(calc(100% + 24px)); transition: transform var(--d-slow) var(--spring)`)**, accompagnato da `.scrim` (`background: #090B108C` in scuro, `#DCE1EA8C` in chiaro).
  - Quando la classe `.d-right` è attiva (es. ancora `#cassetto`, `#verifica`, `#spiegamelo`), il cassetto scorre dentro la vista (`transform: none`). Per il confronto `#b1-b2` a 760 px, il cassetto usa `width: calc(100% - 16px)` (`632 px`) mantenendo i due pannelli B1 e B2 affiancati (`302px + 302px`).

---

## 4. Componenti Chiave, Geometria SVG e Tutti gli Stati

### 4.1 Forma dei Nodi, Anelli di Padronanza e Segno «Verificato il …»

Ogni nodo concettuale nel DAG deve avere una **gerarchia radiale dal centro verso l'esterno** che non confonda mai *materia*, *padronanza*, *verifica*, *frontiera* e *cammino*.

```
             [Badge Passo Cammino: "4" (pillola --gold in alto a sx)]
                         \
                  . - ~ ~ ~ - .       <-- Anello esterno Frontiera (doppio filetto --accent, r=24/27)
              . '   _ - - - _   ' .   <-- Anello di Padronanza (.rg, r=20, stroke-width=3.5px:
             /    /           \    \      verde --ok / oro --gold / rosso --err / grigio --fg3)
            |    |   NUCLEO    |    | <-- Nucleo del concetto (.sh, r=14, fill: --surface,
             \    \  (Icona)  /    /      bordo 2px tinta materia --s-analisi o --s-fisica)
              ' .   - _ _ _ -   . '
                  ' - . _ . - ' [✓]   <-- Badge Verificato (cerchio --ok r=6.5 a ore 4 + data)
              +--------------------+
              | Moto parabolico    |  <-- Pillola etichetta (.lb, h=20px, rx=5px, fill=--bg)
              | ✓ 18 nov · 84%     |  <-- Riga secondaria: spunta + data verifica + % mono
              +--------------------+
```

1. **Nucleo del nodo (`.n .sh`)**:
   - Cerchio centrale `r="14"` (`28 × 28 px`), `fill: var(--raised)`, `stroke: var(--m)` (dove `--m` è `--s-analisi` `#86B8FF` o `--s-fisica` `#FF9F70`), `stroke-width: 2px`. Al centro, un glifo o punto identificativo della materia (`r="4"`, `fill: var(--m)`).
2. **Anello di Padronanza (`.n .rg`, concentrico a `r="19.5"`, `stroke-width="3.2px"`, circonferenza `122.5`)**:
   - Traccia di fondo `.trk`: `stroke: var(--raised)`, `stroke-width: 3.2px`.
   - Arco di valore `.arc` (`transform="rotate(-90 cx cy)"`, `stroke-linecap: round`):
     - **Superato ($\ge 0{,}80$)**: classe `.b-ok`, `stroke: var(--ok)` (`#5DD6A2` / `#14935F`), arco proporzionale (es. `0,88` $\to$ `stroke-dasharray="107.8 122.5"`).
     - **Quasi ($0{,}50\text{–}0{,}79$)**: classe `.b-mid`, `stroke: var(--gold)` (`#E2BC63` / `#A87A16`), arco proporzionale (es. `0,68` $\to$ `stroke-dasharray="83.3 122.5"`).
     - **Fragile ($< 0{,}50$, già visto)**: classe `.b-lo`, `stroke: var(--err)` (`#FF8080` / `#D33A3A`), arco proporzionale (es. `0,35` $\to$ `stroke-dasharray="42.9 122.5"`).
     - **Non visto ($0$ evidenze)**: classe `.b-unseen`, nessun `.arc` colorato; `.trk` diventa **tratteggiata grigia** (`stroke: var(--fg3); stroke-width: 1.8px; stroke-dasharray: 3 3`), nucleo `.sh` con `fill: var(--desk); opacity: 0.75`.
3. **Segno «Verificato il …» (`.n .vbadge`)**:
   - Un nodo con padronanza $\ge 0{,}80$ **superata tramite Verifica formale** (decisa dal codice) espone a **ore 4** (`cx + 14, cy + 14`) un sigillo circolare `r="6.5"` con `fill: var(--ok)`, `stroke: var(--desk)`, `stroke-width: 1.5px` e una spunta bianca/scura (`path d="m-3 0 2 2 4-4"`).
   - Sotto la pillola del nome (`.lb`), oppure integrata nella seconda riga della pillola per i nodi verificati, appare la micro-etichetta `✓ ver. 18 nov` in `500 10.5px/1 var(--mono)` colore `var(--ok)`. In questo modo lo studente distingue immediatamente una padronanza **stimata passivamente** (solo anello verde/oro senza sigillo) da una padronanza **certificata dal motore di verifica** (anello verde + sigillo `✓ ver. GG mmm`).

### 4.2 Come Distinguere Frontiera e Cammino senza Confusione con la Padronanza

Per evitare qualsiasi collisione cromatica o geometrica tra **Padronanza** (`--ok` verde, `--gold` oro, `--err` rosso, `--fg3` grigio), **Frontiera** e **Cammino verso l'obiettivo**, ciascuno strato usa un **canale visivo ortogonale**:

| Strato | Canale Visivo | Raggio / Posizione | Colore & Tratto | Perché non si confonde |
| :--- | :--- | :--- | :--- | :--- |
| **1. Padronanza** | **Arco di progresso interno** (`.rg .arc`) + **Sigillo a ore 4** | `r = 19.5 px` (aderente al nucleo) | `--ok` (verde), `--gold` (oro), `--err` (rosso), `--fg3` (tratteggio grigio) | È l'unico anello parziale (`stroke-dasharray` proporzionale a $0\text{–}100\%$) e non usa mai il blu `--accent`. |
| **2. Frontiera** *(pronti da imparare: prerequisiti tutti superati)* | **Doppio anello concentrico esterno + Pillola «PRONTO»** | `r1 = 24.5 px` (continuo `1.8px`) + `r2 = 28 px` (tratteggiato `1.2px`, `4 3`) | **`--accent`** (`#86B8FF` scuro / `#2F6BDB` chiaro) | Il blu `--accent` non è **mai** un colore di padronanza. Il doppio binario esterno incornicia l'anello di padronanza senza toccarlo. |
| **3. Cammino verso l'obiettivo** *(es. verso Oscillatore armonico)* | **Archi dorsali spessi + Medaglia numerata del passo a ore 10 + Traguardo sul nodo meta** | Archi tra livelli + Medaglia `20×20 px` a `cx - 16, cy - 16` | Archi: `--gold` `stroke-width: 2.8px` con doppia freccia `#m-deriva`. Medaglia: `fill: var(--gold)`, testo `var(--onacc)` `700 11px var(--mono)` (`1`, `2` … `6`) | Il cammino agisce sulla **topologia (archi + numeri d'ordine 1..6)** anziché sull'anello del nodo. I nodi fuori dal cammino scendono a `opacity: 0.22` quando lo strato *Cammino* è isolato. |

- **Dettaglio del Cammino verso «Oscillatore armonico» (Esame 12 gen)**:
  - **Passi già superati** nel cammino (es. Passo `1` *Derivata prima* 90%, Passo `2` *Leggi di Newton* 88%, Passo `3` *Integrale definito* 84%): medaglia `20×20 px` con bordo `--ok`, sfondo `--raised`, numero seguito da `✓` (`1✓`, `2✓`, `3✓`) e arco uscente pieno.
  - **Passo sulla Frontiera (prossimo da studiare oggi)** (es. Passo `4` *Forza elastica / Hooke* 64% o Passo `5` *EDO lineari 2° ordine* 52%): combina il **doppio anello blu `--accent` della Frontiera** con la **medaglia oro piena `4`** in alto a sinistra! È il punto esatto dove il cammino incontra la frontiera.
  - **Nodo Obiettivo finale** (Passo `6` *Oscillatore armonico*): incorniciato da una capsula rettangolare arrotondata (`rx="18"`, `stroke: var(--gold)`, `stroke-width: 2px`) con bandierina superiore `🎯 OBIETTIVO · 12 GEN`.

### 4.3 Menu Contestuale del Nodo (con Avviso Prerequisiti Non Superati)

Aprendo il menu contestuale su un nodo (clic destro, tasto `Invio`/`Spazio`+`M`, o pulsante `⋯` sull'etichetta; nel mockup mostrato aperto di default o tramite ancora `#menu` sul nodo *Oscillatore armonico*):

- **Contenitore (`.ctx-menu`)**: `width: 268px`, `padding: 6px`, `border-radius: var(--r-md)` (`16px`), `background: var(--float)`, `border: 1px solid var(--line2)`, `box-shadow: inset 0 1px 0 var(--hl), var(--sh-float)`, `z-index: 15`.
- **Intestazione compatta del nodo (`.ctx-hd`)**: `padding: 6px 10px 8px`, `border-bottom: 1px solid var(--line)`. Mostra nome del nodo (`600 13.5px var(--font)`), materia e padronanza (`38% ± 14% · Fragile`).
- **Avviso NON bloccante se ci sono prerequisiti non superati (`.ctx-warn`)**:
  - Posizionato subito sotto l'intestazione (`margin: 6px 4px`, `padding: 8px 10px`, `border-radius: var(--r-xs)` `9px`, `background: color-mix(in srgb, var(--warn) 14%, transparent)`, `border: 1px solid color-mix(in srgb, var(--warn) 32%, transparent)`).
  - Icona `#i-triangle-alert` (`15×15 px`, `color: var(--warn)`) + testo in `12px/1.35 var(--font)`:  
    **«2 prerequisiti non ancora superati:»** seguito da due chip cliccabili `EDO 2° ordine (52%)` e `Forza elastica (64%)`.  
    *Nota UX: L'avviso non disabilita nessuna voce del menu; informa Marco che può comunque avviare la verifica o la spiegazione, ma consiglia di consolidare prima la frontiera.*
- **Le 5 Voci d'Azione (`.ctx-item`, `height: 36px`, `padding: 0 10px`, `border-radius: 9px`, `display: flex; align-items: center; gap: 10px`)**:
  1. **`#i-shield-check` Verifica conoscenza** — *primaria evidenziata* (`color: var(--fg)`, badge a destra `5 dom.` in `var(--mono)` + scorciatoia `<kbd>V</kbd>`).
  2. **`#i-sparkles` Spiegamelo** — (`color: var(--fg)`, sottotitolo/badge `bozza 6 oggetti`, `<kbd>S</kbd>`).
  3. **`#i-square-check` Esercizi su questo** — (badge contatore `7`, `<kbd>E</kbd>`).
  4. **`#i-book-open` Apri le fonti** — (badge `Mazzoldi §8.1 · 3`, `<kbd>F</kbd>`).
  5. *(Separatore `<hr>` `1px solid var(--line)`)*  
     **`#i-network` Apri nel grafo** — (rimanda a `grafo-locale.html#oscillatore`, `<kbd>G</kbd>`).

### 4.4 Pannello Dettaglio del Nodo (Ispettore a Destra — Scheda `Dettaglio`)

Quando un nodo è selezionato (es. **Oscillatore armonico** o **Moto parabolico**), la scheda `Dettaglio` (`padding: 16px`, `gap: 14px`) mostra dall'alto in basso:

1. **Testata e Padronanza con Incertezza (`.insp-hero`)**:
   - A sinistra: chip materia (`.mc.m-fisica` `Fisica 1 › Oscillazioni`), titolo concetto `t-title` (`19px`), stato di verifica (`✓ Verificato il 18 nov` in `--ok` oppure `Non ancora verificato` in `--fg3`).
   - A destra: anello `.ring.lgr` (`64 × 64 px`, `stroke-width: 5`) con valore centrale `68%`.
   - **Barra di Padronanza con Fascia d'Incertezza (`.unc-bar`)**:
     - Sotto il titolo, un box `.inset` (`padding: 10px 12px`) riporta:  
       `Padronanza stimata: ` **`0,68 ± 0,09`** ` (intervallo 59%–77% · soglia superamento 0,80)`
     - Grafico lineare orizzontale alto `10px` (`border-radius: 999px`, `background: var(--bg)`):
       - Fascia d'incertezza $[\mu - \sigma, \mu + \sigma]$ (`left: 59%; width: 18%`): rettangolo `background: color-mix(in srgb, var(--gold) 32%, transparent); border: 1px dashed var(--gold)`.
       - Tacca centrale del valore atteso $\mu = 0{,}68$ (`left: 68%`): cursore verticale `width: 3px; height: 14px; background: var(--gold); border-radius: 2px`.
       - Tacca fissa della **Soglia di superamento $0{,}80$** (`left: 80%`): linea verticale `width: 1.5px; height: 16px; background: var(--ok)` con micro-etichetta `0,80` in `10px var(--mono) var(--ok)`.
2. **Prerequisiti con Stato (`.prereq-list`)**:
   - Intestazione `t-eyebrow` `PREREQUISITI DIRETTI (3) · 1 DA CONSOLIDARE`.
   - Lista di righe cliccabili (`.pr-row`, `min-height: 40px`, `padding: 6px 10px`, `border-radius: 10px`, `background: var(--raised)`):
     - Icona stato (`✓` `--ok` per *Leggi di Newton · 88%* e *Conservazione dell'energia · 82%*; `!` `--gold` per *EDO lineari 2° ordine · 52%* con pillola `Frontiera`).
     - Mini-anello `.mr` (`14×14 px`) + percentuale in `var(--mono)` + pulsante rapido `Verifica →`.
3. **Storia delle Verifiche (`.ver-hist`)**:
   - Intestazione `t-eyebrow` `STORIA DELLE VERIFICHE (2)`.
   - Tabella/timeline compatta (`.tbl`):
     - `24 nov · 18:10` | Pillola `Non ancora` (`--gold`) | `Credito 0,72 (< 0,80)` | `Debole: Trasferimento (0/1)`
     - `14 nov · 11:05` | Pillola `Non conclusivo` (`--warn`) | `1 aiuto usato in chat` | `2/5 completate`
4. **Contatori Oggetti del Vault ed Esercizi (`.vault-counts`)**:
   - Griglia a 4 riquadri compatti (`display: grid; grid-template-columns: repeat(4, 1fr); gap: 6px`):
     - `3` **Note/Schemi** (`--k-nota`) · `4` **Equazioni** (`--k-eq`) · `2` **Grafici/Sim** (`--k-grafico`) · `7` **Esercizi** (`--k-esercizio`, di cui `5 svolti`).
5. **Barra delle Azioni Primarie (`.insp-acts`)**:
   - Pulsante primario a tutta larghezza `.btn.pri` (`height: 38px`): `#i-shield-check` **Verifica conoscenza (5 domande)**.
   - Seconda riga a 2 colonne (`display: grid; grid-template-columns: 1fr 1fr; gap: 8px`):
     - `.btn`: `#i-sparkles` **Spiegamelo**
     - `.btn`: `#i-square-check` **Esercizi (7)**

### 4.5 Flusso «Verifica conoscenza» (5 Domande + Valutazione del Motore + Verdetto del Codice)

Il flusso di verifica si svolge **una domanda alla volta** (zero sovraccarico cognitivo) seguito dal **Verdetto deterministico**. Nel mockup HTML, un sotto-selettore in testa alla scheda `Verifica` permette di ispezionare:
1. **`Domanda 3 di 5 (Applicazione)`** (in corso, valutata dal motore CAS);
2. **`Verdetto: Superato`** (credito `0,86 ≥ 0,80`);
3. **`Verdetto: Non ancora`** (livelli deboli: trasferimento) / **`Non conclusivo`**.

#### A. Vista Domanda Singola (es. Passo 3 di 5 · Applicazione):
- **Barra di Avanzamento a 5 Segmenti Tipizzati (`.v-prog`)**:
  - 5 segmenti orizzontali (`display: grid; grid-template-columns: repeat(5, 1fr); gap: 6px`), ciascuno con barra alta `6px` (`border-radius: 999px`) e micro-etichetta `10px var(--mono)` sotto:
    - Seg 1 (`Richiamo 1`): `background: var(--ok)` (`✓ 1,00`)
    - Seg 2 (`Richiamo 2`): `background: var(--ok)` (`✓ 1,00`)
    - Seg 3 (`Applicazione 1` — **attivo**): `background: var(--accent)`, `box-shadow: 0 0 0 2px var(--accent-soft)` (`● in corso`)
    - Seg 4 (`Applicazione 2`): `background: var(--raised)` (`○`)
    - Seg 5 (`Trasferimento`): `background: var(--raised)` (`○ peso 1,5×`)
- **Card della Domanda (`.q-card`, `background: var(--raised)`, `border-radius: 16px`, `padding: 14px`)**:
  - Header della domanda: chip livello `3/5 · APPLICAZIONE (PESO 1,2×)` + **Badge Motore**:
    - `.pill.cas` (`background: color-mix(in srgb, var(--ok) 14%, transparent)`, `color: var(--ok)`, `border: 1px solid color-mix(in srgb, var(--ok) 30%, transparent)`): icona `#i-shield-check` + testo **`Valutata dal motore simbolico (CAS)`**.
  - Testo del quesito con formula `.math`:  
    *«Una massa $m = 0{,}5\text{ kg}$ collegata a una molla di costante $k = 200\text{ N/m}$ oscilla senza attrito con ampiezza $A = 0{,}10\text{ m}$. Scrivi la pulsazione $\omega$ e la velocità massima $v_{\max}$.»*
  - Campo di risposta matematica strutturata (`height: 42px`, `font-family: var(--mono)`, `background: var(--bg)`, `border: 1px solid var(--accent)`): `ω = 20 rad/s ; v_max = 2,0 m/s` + anteprima resa dal parser CAS a destra (`✓ Unità coerenti: rad/s, m/s`).
  - Azioni: `.btn.ghost` `Salta (credito 0)` a sinistra, `.btn.pri` `Conferma risposta →` a destra.

#### B. Come Presentare il VERDETTO (Fiducia: «Deciso dal codice, non dall'LLM»):
Per generare **fiducia assoluta** nello studente d'Ingegneria (che diffida dei voti arbitrari dati da un LLM), il pannello del Verdetto ha l'estetica di un **certificato di collaudo metrologico**:

```
+-----------------------------------------------------------------------+
| [✓ SUPERATO]                    [⚙️ VERDETTO DECISO DAL CODICE · v2.4] |
| Credito pesato: 0,86 ≥ soglia 0,80 · Nessun aiuto · 02 dic 2026       |
+-----------------------------------------------------------------------+
| PERCHÉ QUESTO VERDETTO (calcolo deterministico):                      |
| • Richiamo (2/2):      1,00 × peso 0,25 = 0,25                        |
| • Applicazione (2/2):  0,92 × peso 0,45 = 0,41  [✓ Valutata dal CAS]  |
| • Trasferimento (1/1): 0,67 × peso 0,30 = 0,20                        |
| --------------------------------------------------------------------- |
| Totale credito pesato: 0,86 / 1,00  (Soglia: 0,80) · Aiuti usati: 0   |
| Aggiornamento modello: Padronanza 0,68 → 0,84 (±0,05) · Stato: SOLIDO |
+-----------------------------------------------------------------------+
| [Continua sul cammino →]                   [⚑ Non sono d'accordo...]  |
+-----------------------------------------------------------------------+
```

- **Distintivo di Fiducia («Deciso dal codice»)**:
  - In alto a destra nella testata del verdetto: pillola tecnica `.code-badge` (`height: 24px`, `padding: 0 9px`, `border-radius: 6px`, `background: var(--bg)`, `border: 1px solid var(--line2)`, `font: 600 11px/1 var(--mono)`, `color: var(--fg2)`): icona `#i-terminal` / `#i-shield-check` + testo **`DECISO DAL CODICE (NON DALL'LLM)`**.
- **I 3 Esiti possibili del Verdetto**:
  1. **`SUPERATO`** (bordo sinistro `3px solid var(--ok)`, sfondo `color-mix(in srgb, var(--ok) 8%, var(--raised))`, titolo in `--ok`): mostra la formula del credito pesato (`0,86 ≥ 0,80`), conferma `0 aiuti richiesti in chat`, `2 conti verificati dal motore CAS`, e mostra il delta del modello bayesiano (`Padronanza nodo: 0,68 → 0,84 ± 0,05 · Verificato oggi`).
  2. **`NON ANCORA`** (bordo sinistro `3px solid var(--gold)`, titolo in `--gold`): evidenzia esplicitamente i **livelli cognitivi deboli** (es. *«Richiamo 2/2 superato, ma Applicazione 0,5/2 e Trasferimento 0/1 sotto soglia: credito 0,54 < 0,80»*) e propone l'azione mirata (`Ripassa Equazione del moto armonico` o `Fai 2 esercizi di applicazione`).
  3. **`NON CONCLUSIVO`** (bordo sinistro `3px solid var(--warn)`, titolo in `--warn`): usato quando lo studente ha chiesto un aiuto nella chat dell'assistente durante la verifica o ha interrotto a metà (*«Hai usato 1 aiuto in chat alla domanda 3: il punteggio (0,82) registra il progresso nel modello ma non assegna il sigillo di Verifica superata»*).
- **Pulsante «Non sono d'accordo» (`.btn.ghost.disagree`)**:
  - Sempre presente nel piede del verdetto (`height: 32px`, `border: 1px solid var(--line2)`, icona `#i-flag` o `#i-message-square-warning`, testo **`Non sono d'accordo`**). Al clic apre un micro-cassetto inline con 3 opzioni rapide (`Il motore CAS non ha riconosciuto una forma algebrica equivalente`, `La domanda di trasferimento era ambigua`, `Rivaluta il passaggio intermedio`) che allega la traccia matematica per revisione senza alterare silenziosamente la regola del codice.

### 4.6 Confronto Politiche B1 vs B2 per il Proprietario («Opzione per il proprietario»)

Quando una verifica viene **superata** sul singolo test (es. credito della sessione `0,84 ≥ 0,80`), ma la **stima a posteriori del modello bayesiano** (che pesa anche gli errori dei giorni precedenti) sale ad esempio da `0,48` a **`0,74`** (quindi ancora **sotto la soglia globale `0,80`**), il proprietario deve scegliere tra due politiche: **B1** vs **B2**.

**Come metterle a confronto nella tavola senza confonderle con la UI finale dello studente:**
- **Cornice Meta-Design (`.owner-frame`)**:
  - Un contenitore dedicato (attivabile dalla scheda `B1 vs B2` o dall'ancora `#b1-b2`, largo `680px` su desktop / `632px` a 760px) avvolto da una cornice **viola/indaco di meta-annotazione** (`border: 2px dashed var(--s5)` `#A99BFF` scuro / `#6350DF` chiaro, `border-radius: var(--r-xl)`, `background: color-mix(in srgb, var(--s5) 6%, var(--bg))`, `padding: 14px`).
  - **Fascia superiore di avviso architetturale (`.owner-banner`)**:
    - Pillola piena `background: var(--s5); color: var(--onacc); font: 700 11px/1 var(--mono); padding: 4px 8px; border-radius: 6px`: **`DECISIONE DI POLITICA PER IL PROPRIETARIO · NON È UI FINALE`**.
    - Sottotitolo esplicativo: *«Caso limite: Verifica appena superata (credito 0,84 ≥ 0,80), ma modello storico aggiornato a 0,74 (< 0,80 per 3 errori ieri). Confronta come risponde il pannello Verdetto nelle due opzioni:»*
- **Griglia Affiancata 1:1 (`.b-grid`, `display: grid; grid-template-columns: 1fr 1fr; gap: 12px`)**:

| Elemento a Confronto | Pannello Sinistro: **Opzione B1 (Raccomandata)** | Pannello Destro: **Opzione B2 (Alternativa)** |
| :--- | :--- | :--- |
| **Intestazione Opzione** | Badge **`B1 · RACCOMANDATA (Onestà bayesiana)`** (`--ok` + `--s5`) | Badge **`B2 · ALTERNATIVA (Promozione d'ufficio)`** (`--fg2`) |
| **Titolo Verdetto** | **`Prova superata (0,84) · Nodo quasi solido (74%)`** | **`Superato (forzato a 80%)`** |
| **Anello del Nodo risultante** | Anello **Oro (`--gold`, 74%)** + spunta parziale `✓ Prova ok · serve +6%` | Anello **Verde (`--ok`, 80%)** + sigillo `✓ Verificato` |
| **Spiegazione mostrata a Marco** | *«Ottima prova oggi (0,84/1,00): la tua padronanza sale da 48% a **74%**. Poiché ieri avevi 3 errori sugli esercizi, il modello chiede **1 sola conferma rapida domani** (o 1 esercizio svolto) per superare l'80% e sbloccare i successivi.»* | *«Prova superata (0,84/1,00). La padronanza storica era 74%, ma il superamento della verifica promuove d'ufficio il nodo a **80% (Superato)** e sblocca subito i concetti successivi.»* |
| **Impatto sulla Frontiera** | I nodi dipendenti mostrano *«Quasi sbloccato (74%/80%)»* senza nascondere la fragilità residua. | I nodi dipendenti diventano subito *Frontiera* (rischio di avanzare su basi ancora instabili). |
| **CTA nel Verdetto** | `[Fai 1 esercizio conclusivo (+6%)]` | `[Passa al concetto successivo →]` |

### 4.7 «Spiegamelo» e Presentazione del «Vault Temporaneo Non Salvato»

Quando Marco clicca **«Spiegamelo»** su un concetto (es. *Oscillatore armonico*), Athena non risponde con un muro di testo volatile in chat, ma genera un **Vault Temporaneo** (pacchetto strutturato di 6 bozze interconnesse: 1. Nota *«Oscillatore armonico da zero»*, 2. Equazioni *Legge oraria e pulsazione*, 3. Grafico *Legge oraria $x(t)$ e sfasamento $v(t)$*, 4. Formulario *Periodo, frequenza, energia*, 5. Raccolta esercizi *3 problemi graduati*, 6. Indice/Mappa del pacchetto).

**Come presentare il Vault Temporaneo «Non salvato» in modo inconfondibile:**
1. **Cornice e Fascia «Bozza Non Salvata» (`.tmp-vault`)**:
   - Contenitore con **bordo perimetrale tratteggiato in oro** (`border: 1.5px dashed var(--gold)`, `border-radius: var(--r-xl)`, `background: var(--draft-bg)`).
   - **Fascia superiore d'avviso (`.tmp-bar`, `height: 44px`, `padding: 0 14px`, `background: color-mix(in srgb, var(--gold) 14%, var(--raised))`, `border-bottom: 1px dashed color-mix(in srgb, var(--gold) 45%, transparent)`)**:
     - A sinistra: pillola `.pill.gold` con icona `#i-sparkles` + **`VAULT TEMPORANEO · NON SALVATO`** + badge `Sola lettura`.
     - Al centro: indicatore di generazione in corso **`Passo 3 di 6 · Generazione grafico x(t)…`** con mini-barra a 6 tacche (`3` piene `--gold`, `1` pulsante `--accent`, `2` vuote `--raised`).
     - A destra: le due azioni decisive sempre accessibili:
       - **`.btn.sm.pri`** (o `.btn.sm` con fondo `--gold` e testo `--onacc`): `#i-folder-Input` / `#i-bookmark` **`Rendi permanente in…`** (con chevron dropdown: *`Fisica 1 › Oscillazioni`* oppure *`Scegli solo alcuni oggetti…`*).
       - **`.btn.sm.ghost`** (`color: var(--err)` all'hover): `#i-trash-2` **`Scarta`**.
2. **Indice dei 6 Oggetti del Pacchetto con Stato di Generazione (`.tmp-grid`)**:
   - Barra/lista orizzontale o colonna sinistra di 6 schede-oggetto (`.tmp-item`, `height: 36px`, `padding: 0 10px`, `border-radius: 10px`, `border: 1px dashed var(--line2)`):
     1. `✓` `.k-nota` **Oscillatore armonico da zero** *(Pronta · selezionata)*
     2. `✓` `.k-eq` **Equazione differenziale e soluzione $x(t)$** *(Pronta · verificata CAS)*
     3. `⟳` `.k-grafico` **Grafico $x(t), v(t), a(t)$** *(Passo 3 di 6 · in scrittura…)*
     4. `○` `.k-formulario` **Formulario rapido oscillazioni** *(In coda · passo 4)*
     5. `○` `.k-esercizio` **Raccolta 3 esercizi guidati** *(In coda · passo 5)*
     6. `○` `.k-schema` **Indice e collegamenti al tuo vault** *(In coda · passo 6)*
3. **Foglio in Sola Lettura della Bozza e Dichiarazione Parti Mancanti (`.tmp-sheet`)**:
   - Mostra l'anteprima della nota *«Oscillatore armonico da zero»* con equazione incorporata $m\ddot{x} + kx = 0 \implies x(t) = A\cos(\omega t + \varphi)$ e il grafico in costruzione.
   - **Riquadro «Parti mancanti dichiarate» (`.tmp-missing`)**:
     - Box esplicito in fondo al foglio (`border: 1px dashed var(--warn)`, `background: color-mix(in srgb, var(--warn) 8%, transparent)`, `border-radius: 12px`, `padding: 10px 12px`):
     - Intestazione `t-eyebrow` in `--warn`: **`! PARTI MANCANTI DICHIARATE (2)`**:
       1. *«**Dimostrazione con i numeri complessi ($e^{i\omega t}$)**: omessa perché il nodo `Numeri complessi` non è presente nelle fonti del tuo corso di Analisi 1.»*
       2. *«**Esercizi 2 e 3 + Formulario**: in attesa del completamento dei passi 4–6 della generazione (12 s rimanenti).»*

### 4.8 Dock dell'Assistente (Chat) e Avviso durante la Verifica

Posizionato nella parte inferiore della colonna destra (`.pane.p-dock`, `height: 256px`):
1. **Header e Chip di Contesto Visivo (`.dock-hd`, `height: 38px`, `padding: 0 12px`, `border-bottom: 1px solid var(--line)`)**:
   - Icona gufo `.owl` (`20×20 px`) + titolo `Athena` + **Chip di consapevolezza contestuale (`.look-chip`)**:
     - `height: 22px`, `padding: 0 9px`, `border-radius: 999px`, `background: var(--accent-soft)`, `border: 1px solid color-mix(in srgb, var(--accent) 28%, transparent)`, `font: 500 11.5px/1 var(--font)`, `color: var(--accent)`:
     - Punto vivo (`6×6 px`, `background: var(--accent)`) + **`sta guardando: Oscillatore armonico · albero`**.
2. **Corpo Chat (`.chat-b`, `flex: 1`, `padding: 10px 12px`)**:
   - Mostra un breve scambio contestuale (es. Marco: *«Qual è il passo più urgente per arrivare all'oscillatore armonico entro il 12 gennaio?»* $\to$ Athena indica il nodo di Frontiera *Passo 4 · Forza elastica* e *Passo 5 · EDO 2° ordine*).
3. **Campo di Scrittura con Avviso Anti-Aiuto durante la Verifica (`.comp.in-verify`)**:
   - **Stato Normale (fuori dalla verifica)**: `.comp` (`min-height: 42px`, `background: var(--raised)`, `border: 1px solid var(--line2)`, `border-radius: 14px`), placeholder `Chiedi ad Athena sull'albero o su Oscillatore armonico…`.
   - **Stato Durante una Verifica attiva (`.in-verify`)**:
     - Sopra o integrato nella testata del campo di scrittura `.comp`, appare una **fascia d'avviso ambra ad alta visibilità (`.verify-guard`)**:
       - `background: color-mix(in srgb, var(--warn) 16%, var(--raised))`, `border: 1px solid color-mix(in srgb, var(--warn) 45%, transparent)`, `border-left: 3px solid var(--warn)`, `border-radius: 12px`, `padding: 7px 10px`.
       - Icona `#i-triangle-alert` (`14×14 px`, `color: var(--warn)`) + testo `600 11.5px/1.35 var(--font)` `color: var(--warn)`:  
         **«Chiedere qui vale come aiuto: la verifica non potrà essere superata»** (sottotitolo in `--fg2`: *l'esito diventerà «Non conclusivo»*).
       - Il pulsante d'invio `.go` cambia da blu `--accent` ad ambra `--warn` con tooltip `Invia e registra 1 aiuto`.

### 4.9 Tabella Completa degli Stati Interattivi e dei 5 Stati Globali della Schermata

#### Stati Micro dei Controlli e Nodi:
- **Default**: nodo `.n .sh` con bordo `2px var(--m)`; pulsanti `.btn` con `background: var(--raised); border: 1px solid var(--line2)`.
- **Hover**: sul nodo `.n:hover`, compaiono i due aloni `.halo.h1` (`opacity: 0.22`) e `.halo.h2` (`opacity: 0.09`), `.sh` passa a `stroke: var(--fg); stroke-width: 2.2px`, e il DAG attiva lo **spotlight** (`.sp`: nodi non adiacenti a `opacity: 0.18`, archi incidenti a `stroke-width: 2.4px; opacity: 1`). Sui pulsanti `.btn:hover`, `background: var(--hover)`.
- **Focus Visibile (`:focus-visible`)**: anello `outline: 2px solid var(--accent); outline-offset: 2px`; sui nodi SVG `.n:focus-visible .sh`, `stroke: var(--accent); stroke-width: 2.8px`.
- **Attivo / Premuto (`:active` / `.fc` / `[aria-pressed=true]`)**: sui pulsanti `transform: scale(0.97); background: var(--press)`. Sul nodo selezionato `.n.fc`, la pillola etichetta `.lb rect` diventa `fill: var(--float); stroke: var(--accent); stroke-width: 1.6px`.
- **Disabilitato (`:disabled`)**: `opacity: 0.45; pointer-events: none`.

#### I 5 Stati Globali della Schermata (selezionabili nel mockup anche via hash `#pieno`, `#vuoto`, `#errore`, `#non-disponibile`, `#in-corso`):

| Stato Globale | Ancora Hash | Dove e Come si Manifesta | Elementi, Testi Esatti e Azioni |
| :--- | :--- | :--- | :--- |
| **1. Pieno (Default)** | `#pieno` | Tela DAG con 42 concetti su 8 livelli + Ispettore a destra + Dock chat | Cammino di 6 passi verso *Oscillatore armonico* attivo, 5 nodi sulla Frontiera evidenziati, menu contestuale ispezionabile. |
| **2. Vuoto** *(nessun concetto ancora)* | `#vuoto` | Overlay centrato sulla tela `.cv` (`.state-overlay.empty`, `background: var(--desk)`) | Icona `.tile.lg` (`52×52 px`, `--c: var(--accent)`, `#i-book-plus`), titolo `t-title`: **«Nessun concetto nell'albero»**, testo `t-body fg2` (`max-width: 380px`): *«L'albero dei prerequisiti viene costruito dalle tue fonti e dalle note del quaderno. Carica il programma o le dispense di Analisi 1 e Fisica 1 per estrarre i concetti.»*, CTA `.btn.pri`: **`+ Carica fonti o programma del corso`**. |
| **3. Errore** *(lettura fallita $\neq$ vuoto!)* | `#errore` | Card di allerta sulla tela `.cv` (`.state-overlay.err`, bordo `1px solid color-mix(in srgb, var(--err) 40%, transparent)`) | Icona `.tile.lg` (`--c: var(--err)`, `#i-triangle-alert`), titolo `t-title`: **«Non ho potuto leggere il modello delle conoscenze»**, sottotitolo che distingue chiaramente l'errore dal vuoto: *«I tuoi appunti nel vault sono intatti (304 oggetti), ma l'indice bayesiano di padronanza (`knowledge_model.db`) non risponde o è bloccato.»*, dettaglio tecnico in `.mono` (`SQLITE_BUSY · timeout 1500 ms`), CTA primaria `.btn.pri`: **`#i-refresh-cw` Riprova lettura**, secondaria `.btn`: **`Apri il Quaderno senza modello`**. |
| **4. Non disponibile** *(motore CAS spento)* | `#non-disponibile` | Banner non bloccante nel flusso Verifica e nel Dettaglio (`.cas-off-banner`) | Il grafo e la navigazione **restano pienamente operativi**, ma nella scheda `Verifica` e sugli esercizi appare il callout `--warn`: **«Motore simbolico (CAS) non disponibile»** — *«Le domande di richiamo e concettuali sono attive, ma la valutazione automatica dei conti simbolici è sospesa. Puoi rimandare le domande di calcolo o riavviare il motore locale.»* + pulsante `.btn.sm`: **`Riavvia motore CAS`**. |
| **5. In corso** *(calcolo layout / generazione)* | `#in-corso` | Tela `.cv.calc` (`#wrap` a `opacity: 0.18`) + pillola flottante `.boot.on` + Vault Temporaneo al Passo 3 di 6 | Sulla tela DAG: reticolo delle 8 fasce di livello tratteggiate (`stroke: var(--line2); stroke-dasharray: 4 6`) + pillola centrale `.bd` (`height: 34px`, `background: var(--float)`, icona `#i-refresh-cw` in `--accent`): **«Ordinamento topologico DAG (42 concetti, 68 archi)… 38 ms»**. Nel pannello destro: avanzamento `Passo 3 di 6` del Vault Temporaneo. |

---

## 5. Dati in Primo Piano, Rappresentazioni Visive e Densità

In quanto **strumento di lavoro quotidiano** (non pagina marketing), l'interfaccia adotta una densità informativa alta ma rigorosamente gerarchizzata:

1. **Topologia dei Prerequisiti e Cammino d'Esame (Primo Piano — 70% dell'area visiva)**:
   - **Tipo di grafico**: **DAG stratificato a livelli orizzontali (Sugiyama / Coffman-Graham layered DAG)** con corsie disciplinari affiancate (*Analisi 1* | *Fisica 1*).
   - **Perché**: a differenza di un grafo force-directed (usato in `grafo-globale.html` per esplorare cluster liberi), lo studio per prerequisiti ha una direzione causale stretta ($A \text{ richiede } B$). I livelli orizzontali rendono immediata la distanza dall'obiettivo: ogni riga è un gradino propedeutico.
2. **Padronanza Stimata vs Incertezza ($\mu \pm \sigma$)**:
   - **Tipo di grafico**: **Sul nodo**, anello circolare radiale `.rg` (4 colori discreti di fascia per lettura istantanea a distanza + angolo d'arco continuo per la percentuale); **nel pannello Dettaglio**, **Bullet Graph lineare con banda d'incertezza** (`[59%..77%]` attorno a `68%` contro la linea di soglia `80%`).
   - **Perché**: sul grafo serve riconoscere in `< 150 ms` i nodi verdi/oro/rossi/grigi; nell'ispettore serve capire *quanto è sicura la stima* (un `68% ± 18%` richiede una verifica molto più urgentemente di un `68% ± 4%`).
3. **Scomposizione del Verdetto per Livello Cognitivo**:
   - **Tipo di grafico**: **Barra segmentata a 5 blocchi pesati + Tabella di audit monospazio (`.tbl`)** che mostra i 3 livelli tassonomici (*Richiamo 25%*, *Applicazione 45%*, *Trasferimento 30%*).
   - **Perché**: mostra matematicamente come si ottiene `0,86 ≥ 0,80` e quale livello ha fatto fallire una prova `Non ancora`, eliminando ogni percezione di "scatola nera".

---

## 6. Usabilità, Flussi Principali, Scorciatoie e Accessibilità

### 6.1 Flussi Principali
1. **Pianificazione del cammino d'esame**: Marco seleziona nella `.gbar` l'obiettivo `🎯 Oscillatore armonico (12 gen)` $\to$ lo strato `Cammino (6)` numera i 6 passi da $L_3$ a $L_7$ e mostra che il **Passo 4 (*Forza elastica*)** e il **Passo 5 (*EDO 2° ordine*)** sono sulla **Frontiera** (doppio anello `--accent`).
2. **Verifica senza attrito**: Clic sul nodo di Frontiera $\to$ menu contestuale (o tasto `V`) $\to$ `Verifica conoscenza` $\to$ 5 domande una alla volta nella colonna destra $\to$ Verdetto del codice aggiorna l'anello da oro (`--gold`) a verde (`--ok`) con sigillo `✓ ver. 02 dic` e fa avanzare la Frontiera sul nodo *Oscillatore armonico*.
3. **Studio da zero con Vault Temporaneo**: Su un nodo con avviso di prerequisiti o padronanza bassa, Marco clicca `Spiegamelo` (`S`) $\to$ scorre le 6 bozze nel *Vault Temporaneo non salvato*, legge le *Parti mancanti dichiarate*, e sceglie `Rendi permanente in Fisica 1 › Oscillazioni` (o `Scarta`).

### 6.2 Scorciatoie da Tastiera (esposte con `<kbd>`)
- `Ctrl K`: Ricerca globale / comando rapido; `/` oppure `Ctrl F`: focalizza il campo `Cerca concetto…` nella barra dell'albero.
- `Frecce ↑ / ↓`: salgono o scendono lungo i livelli di prerequisito ($L_0 \leftrightarrow L_7$) seguendo gli archi `richiede`; `Frecce ← / →`: scorrono i concetti dello stesso livello $L_k$.
- `1`, `2`, `3`: attivano/combinano gli strati `Padronanza`, `Frontiera`, `Cammino`.
- `V`: avvia `Verifica conoscenza` sul nodo focalizzato; `S`: avvia `Spiegamelo`; `E`: apre `Esercizi`; `G`: `Apri nel grafo locale`; `Esc`: chiude il menu contestuale o il cassetto a 760 px.

### 6.3 Accessibilità (Tastiera, Screen Reader, Touch Target $\ge 44\text{ px}$, Reduced Motion)
- **Navigazione SVG via tastiera e Screen Reader**: ogni nodo `<g class="n" tabindex="0" role="treeitem">` possiede un `<title>` e un `aria-label` completo con tutti i metadati non solo cromatici:  
  `aria-label="Oscillatore armonico, Fisica 1, Livello 7, Padronanza 38% Fragile, non verificato, Obiettivo d'esame Passo 6 di 6, 2 prerequisiti non superati"`.
- **Indipendenza dal solo colore**: i 4 stati di padronanza e i 2 strati extra sono ridondati da forma e testo:
  - *Superato*: arco $\ge 80\%$ + sigillo `✓` + testo `Solido`;
  - *Quasi*: arco medio + testo `In corso`;
  - *Fragile*: arco corto + punto esclamativo `!`;
  - *Non visto*: anello tratteggiato `stroke-dasharray: 3 3` + simbolo `—`;
  - *Frontiera*: doppio anello esterno; *Cammino*: numero arabo `1..6` in medaglia.
- **Target Touch e Hit-Area $\ge 44\text{ px}$**: anche se il nucleo visivo del nodo ha raggio `14 px` e l'anello esterno `28 px` (`diametro 56 px ≥ 44 px`), ogni nodo include un cerchio trasparente `<circle class="hit" r="24" fill="transparent"/>` (`48 × 48 px`). Le righe dei prerequisiti e le opzioni delle domande rispettano `--row-h: 44px`.
- **Riduzione del movimento**: `@media (prefers-reduced-motion: reduce)` e la classe `.still` su `<html>` azzerano tutte le transizioni (`0.01ms`) per accessibilità vestibolare e per catture `scripts/scatta.sh` identiche al pixel.

---

## 7. Cosa Evitare (Anti-Pattern Visivi, Tecnici e Concettuali)

1. **VIETATO usare effetti non supportati da GPUI**: nessun `backdrop-filter: blur()` su menu contestuali, barre o cassetti; nessun `radial-gradient` o `conic-gradient` (gli anelli di padronanza devono essere tracciati in SVG con `<circle stroke-dasharray="...">`, mai con `conic-gradient` CSS); nessun `filter: drop-shadow()` o `<feGaussianBlur>` dentro l'SVG (gli aloni dei nodi si fanno con cerchi concentrici `.halo.h1` e `.halo.h2` a opacità `0.22` e `0.09`, come in `grafo-globale.html`).
2. **VIETATO inventare nuovi token colore o scrivere hex fuori da `:root`**: ogni superficie, testo, bordo o tinta d'oggetto deve riferirsi ai token `--desk..--float`, `--fg..--fg3`, `--ok/--gold/--warn/--err/--accent`, `--k-*`, `--r-*`, `--s0..--s7`.
3. **VIETATO usare il colore della padronanza (`--ok` verde, `--err` rosso) per la Frontiera o usare `--accent` blu per la padronanza**: il blu `--accent` appartiene **solo** alla Frontiera e alla selezione/focus; verde/oro/rosso/grigio appartengono **solo** alla padronanza e agli esiti di verifica.
4. **VIETATO mostrare `0%` o anello rosso sui nodi «Non visti»**: in applicazione della regola sul valore ignoto/non misurato, un concetto mai affrontato non è «Fragile (0%)», ma **«Non visto (`—`)»** in `--fg3` con traccia tratteggiata.
5. **VIETATO confondere lo stato «Errore di lettura del modello» con lo stato «Vuoto»**: lo stato *Vuoto* invita a caricare le fonti; lo stato *Errore* rassicura lo studente che i suoi appunti nel vault sono salvi ma che il database del modello non ha risposto, offrendo il pulsante `Riprova`.
6. **VIETATO presentare il confronto B1 vs B2 come se fosse un controllo per lo studente**: i due pannelli affiancati B1/B2 devono essere racchiusi nella cornice di meta-design `.owner-frame` con l'etichetta esplicita **«OPZIONE PER IL PROPRIETARIO · NON È UI FINALE»**.
7. **VIETATO far sembrare già salvato il «Vault temporaneo» di *Spiegamelo***: senza il bordo tratteggiato oro `1.5px dashed var(--gold)`, la fascia `NON SALVATO · SOLA LETTURA`, l'indicatore `Passo 3 di 6`, la lista delle `Parti mancanti dichiarate` e la coppia `Rendi permanente in…` / `Scarta`, lo studente non capirebbe cosa è già nel suo quaderno e cosa è una bozza effimera.
