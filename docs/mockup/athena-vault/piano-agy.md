# Piano Estetico ed Esecutivo — Athena Quaderno-Vault (`V-03`)

---

## 1. Direzione Estetica: «Archivio Cartesiano Vivente» *(Requisiti 1, a)*

Il **Quaderno-Vault** evolve in continuità diretta con il linguaggio **Studio Astronomico Tattile** di [`athena-v2/piano-agy.md`](docs/mockup/athena-v2/piano-agy.md) e con il **Laboratorio Cartesiano Tattile** di [`athena-grafici/piano-agy.md`](docs/mockup/athena-grafici/piano-agy.md):

1. **Un banco di oggetti scientifici vivi, non un editor di testo piatto**: a differenza di Obsidian o Notion — dove tutto è una pagina markdown indistinta e il grafo è un gomitolo decorativo — il Quaderno di Athena tratta **Equazioni, Grafici 2D/3D, Simulazioni fisiche, Formulari, Esercizi e Lavagne** come strumenti fisici tipizzati, ciascuno con una **sagoma geometrica**, un **colore semantico (`--k-*`)**, una **miniatura reale calcolata dal motore** e un **contratto di proprietà verificato dal CAS**.
2. **Profondità ottica senza sfocatura (100% compatibile GPUI Linux)**: in assenza di `backdrop-filter` e di gradienti radiali, la gerarchia spaziale fra albero (`--bg`), documento (`--surface`), blocchi incorporati (`--raised`) e schede d'anteprima/palette (`--float`) è scolpita tramite **salti costanti di luminosità OKLCH (+3,5% L per strato)**, **gradienti lineari zenitali a 180°**, **filetti speculari superiori da `1px` (`--hl`)** e **anelli concentrici a opacità discreta** sul canvas del grafo.
3. **Cartografia stabile della conoscenza**: il grafo non cambia forma a ogni apertura. I gruppi per materia (Analisi 1, Fisica 1, Geometria) agiscono da **costellazioni ancorate** con confini geometrici sobri, in cui gli archi tipizzati (`--r-*`) distinguono visivamente ciò che lo studente ha scritto, ciò che è incorporato strutturalmente e ciò che il **motore CAS ha dimostrato equivalente** (archi calcolati tratteggiati con prova ispezionabile).

---

## 2. Design Token, Sistema dei 15 Tipi (`--k-*`) e delle Relazioni (`--r-*`) *(Requisiti 2, b, c)*

Tutti gli 8 file HTML in `docs/mockup/athena-vault/` devono includere **esattamente** il blocco `:root` (scuro, chiaro e preset `mono`) di [`studio-v3.html`](docs/mockup/athena-v2/studio-v3.html#L10-L20), speculare a [`crates/kosmos/src/presets/athena.rs`](crates/kosmos/src/presets/athena.rs), esteso unicamente con i token semantici `--k-*` (tipi di oggetto) e `--r-*` (relazioni del grafo).

### 2.1 Superfici, Testi e Contrasti WCAG AA Base

| Token CSS / Campo `Palette` | Scuro (Hex) | Chiaro (Hex) | Contrasto su `surface` (Scuro / Chiaro) | Ruolo nel Quaderno-Vault |
| :--- | :--- | :--- | :--- | :--- |
| **`--desk`** (`p.desk`) | `#090B10` | `#DCE1EA` | — | Sfondo fuori dalla finestra `.win`; sfondo profondo del canvas del **Grafo globale** e della **Lavagna**. |
| **`--bg`** (`p.bg`) | `#0E1117` | `#F5F7FA` | — | Scafo `.win`, `.titlebar` (`46px`), `.rail` (`64px`/`204px`), fondo dell'**Albero del vault (`240px`)** e del **Grafo locale**. |
| **`--surface`** (`p.surface`) | `#151922` | `#FFFFFF` | `1.0:1` | Foglio centrale della Nota/Oggetto, pannello destro (`Chat / Collegamenti / Grafo`), righe base del Formulario, card sulla Lavagna. |
| **`--raised`** (`p.raised`) | `#1C222E` | `#EEF1F6` | — | Cornice degli **oggetti incorporati (`Embed` / `Place`)**, barre di filtro del grafo, righe figlie (forme inverse) nel Formulario, chip di proprietà. |
| **`--float`** (`p.float`) | `#212836` | `#FFFFFF` | — | `HoverCard` d'anteprima nodo sul grafo, palette **Apri veloce (`Ctrl+K`)**, dialogo **«Salva come…»**, menu contestuali. |
| **`--hover`** / **`--press`** | `#262E3E` / `#2D3648` | `#E6EAF2` / `#DCE2ED` | — | Hover e pressione su righe dell'albero (`28px`), righe tabella e bottoni. |
| **`--line`** / **`--line2`** | `#FFFFFF12` / `#FFFFFF22` | `#10182814` / `#10182824` | — | Divisori `1px` tra colonne, guide verticali di indentazione nell'albero (`--line`), bordo speculare e contorni attivi (`--line2`). |
| **`--fg`** (`p.fg`) | `#EEF1F7` | `#111520` | **15.8:1** / **18.1:1** (AAA) | Titolo oggetto, prosa della nota, formule matematiche, etichette dei nodi primari e in focus nel grafo. |
| **`--fg2`** (`p.fg2`) | `#A7AEBD` | `#4B5465` | **7.9:1** / **7.6:1** (AAA) | Voci d'albero non selezionate, nomi delle proprietà, etichette dei nodi di livello 2, assi cartesiani (`1.2px`). |
| **`--fg3`** (`p.fg3`) | `#7E8698` | `#6B7384` | **4.5:1** / **4.7:1** (AA) | Occhielli (`MATERIA`, `USATA IN`), contatori cartella, percorsi briciole secondari, unità di misura, **valore ignoto (`—`)**, nodi fantasma. |
| **`--accent`** (`p.accent`) | `#86B8FF` | `#2F6BDB` | **8.7:1** / **5.1:1** (AA) | Selezione attiva nell'albero, anello di focus nodo, link `[[…]]` standard nel testo, cursore di profondità del grafo. |
| **`--gold`** (`p.highlight`) | `#E2BC63` | `#A87A16` | **9.5:1** / **4.7:1** (AA) | Relazioni e prove **calcolate dal CAS**, citazioni a fonti (`CitePill`), frontiera di studio consigliata. |
| **`--ok` / `--warn` / `--err`** | `#5DD6A2` / `#F2B65A` / `#FF8080` | `#14935F` / `#B9740B` / `#D33A3A` | **≥ 4.5:1** su `surface` | `ok`: formula verificata / padronanza ≥ 80%; `warn`: blocco sbiadito / oggetto «da aggiornare»; `err`: ciclo di embed / relazione `contraddice`. |

---

### 2.2 Sistema dei 15 Tipi di Oggetto (`DocKind`) + Entità di Sola Lettura *(Requisito b)*

Per mantenere la piena conformità con `tests/style_guard.rs` in Kosmos (che vieta colori fuori dai token di `Palette`), i 15 tipi di oggetto (`DocKind`) sono raggruppati in **5 Famiglie Semantiche** mappate sulle 8 tinte iso-luminose di `Palette::series[0..8]` e sui toni semantici, ma esposti nei mockup CSS con **token dedicati `--k-<tipo>`** (e `--k-<tipo>-soft` = `color-mix(in srgb, var(--k-<tipo>) var(--soft), transparent)`).

> **Regola di tripla codifica (Accessibilità e Leggibilità nel Grafo)**: nessun tipo si distingue *solo* per il colore. Ogni tipo combina **(1) Tinta `--k-*`**, **(2) Sagoma geometrica del nodo nel grafo (`NetNode.shape: u8`, `0..16`)** disegnabile in GPUI con `PathBuilder` senza bitmap, e **(3) Icona vettoriale Lucide `1.75px`** nell'albero, nei chip `[[…]]` e nelle testate.

| # | Tipo Oggetto (`DocKind`) | Famiglia | Token `--k-*` | Scuro (Hex) | Chiaro (Hex) | Contrasto su `bg` / `surface` (S / C) | Mapping Kosmos (`Palette`) | Forma Nodo nel Grafo (`shape: u8` e Geometria GPUI) | Icona Lucide (`viewBox 0 0 24 24`, `stroke 1.75`) — Descrizione Geometrica SVG |
| :- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **1** | **Nota** (`Note`) | Prosa & Studio | `--k-nota` | `#86B8FF` | `#2F6BDB` | `9.6:1` / `5.1:1` | `series[0]` (Glauco) | **`0` · Cerchio** (`r = 8..14px`) | **`file-text`**: foglio verticale `16×20` con angolo piegato in alto a dx e 3 righe orizzontali (`M15 2H6… M10 9H8 M16 13H8 M16 17H8`). |
| **2** | **Schema** (`Outline`) | Prosa & Studio | `--k-schema` | `#6FD8C6` | `#0C7F6D` | `10.2:1` / `4.9:1` | `series[2]` (Giada) | **`1` · Quadrato stondato** (`18×18px`, `r = 5px`) | **`list-tree`** (o `network`): 3 nodi gerarchici collegati da una spina verticale a L (`M21 12h-8 M21 6H8 M21 18h-8 M3 6v4c0 1.1.9 2 2 2h3 M3 10v6c0 1.1.9 2 2 2h3`). |
| **3** | **Glossario** (`Glossary`) | Prosa & Studio | `--k-glossario` | `#A99BFF` | `#6350DF` | `7.5:1` / `6.7:1` | `series[5]` (Indaco) | **`2` · Ottagono regolare** (`lato 18px`, 8 vertici) | **`book-a`**: libro chiuso con dorso a sx e lettera «A» incisa sulla copertina (`M4 19.5v-15A2.5 2.5 0 0 1 6.5 2H20v20H6.5… m10 13 2-5 2 5 M10.5 11.5h3`). |
| **4** | **Esercizi svolti** (`SolvedExercises`) | Pratica & Verifica | `--k-svolti` | `#9AD66C` | `#367A1E` | `10.0:1` / `5.2:1` | `series[7]` (Salvia) | **`3` · Scudo / Pentagono orientato in basso** (`18×20px`) | **`list-checks`**: 3 righe orizzontali precedute a sx da due segni di spunta `✓` (`m3 17 2 2 4-4 m3 7 2 2 4-4 M13 6h8 M13 12h8 M13 18h8`). |
| **5** | **Errori miei** (`Mistakes`) | Pratica & Verifica | `--k-errori` | `#FF8DA1` | `#CF365A` | `7.8:1` / `6.0:1` | `series[6]` (Rubino) | **`4` · Triangolo equispazio smussato** (`20×18px`, punta in alto) | **`triangle-alert`**: triangolo d'allerta con punto esclamativo centrale (`m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16… M12 9v4 M12 17h.01`). |
| **6** | **Mappa** (`ConceptMap`) | Sintesi & Struttura | `--k-mappa` | `#E596DA` | `#B03E97` | `8.2:1` / `6.5:1` | `series[3]` (Orchidea) | **`5` · Losanga / Rombo a 45°** (`20×20px`) | **`git-fork`** (o `waypoints`): nodo superiore che si biforca in due nodi inferiori tramite archi curvi (`circle(12,18,3) circle(6,6,3) circle(18,6,3) path`). |
| **7** | **Linea del tempo** (`Timeline`) | Sintesi & Struttura | `--k-tempo` | `#F2B65A` | `#B9740B` | `9.2:1` / `4.6:1` | `p.warn` (Ambra) | **`6` · Capsula / Pillola orizzontale** (`24×13px`, `r = 6.5px`) | **`git-commit-horizontal`**: asse orizzontale continuo con cerchio vuoto centrale di tappa (`circle cx="12" cy="12" r="3" M3 12h6 M15 12h6`). |
| **8** | **Formulario** (`Formulary`) | Matematica & CAS | `--k-formulario` | `#E2BC63` | `#966C10` | `9.5:1` / `4.8:1` | `series[4]` (Oro antico) | **`7` · Rettangolo con tacca laterale (schedario)** (`22×16px`, doppio bordo sx) | **`table-properties`** (o `scroll-text`): tabella rettangolare con colonna indice a sx e 2 fasce orizzontali (`rect(3,3,18,18,rx=2) M9 3v18 M3 9h18 M3 15h18`). |
| **9** | **Esercizio** (`Exercise`) | Pratica & Verifica | `--k-esercizio` | `#5DD6A2` | `#14935F` | `9.8:1` / `4.6:1` | `p.ok` (Smeraldo) | **`8` · Esagono verticale** (`20×22px`, punta su/giù) | **`dumbbell`** (o `pen-tool` / `check-square`): bersaglio/quadrato di verifica con matita o spunta interna (`rect(3,3,18,18,rx=2) path(m9 12 2 2 4-4)`). |
| **10** | **Grafico** (`Plot`) | Atomici & Motore | `--k-grafico` | `#38D9FF` | `#0E7490` | `10.8:1` / `5.4:1` | `mix(series[0], series[2], 0.5)` (Ciano) | **`9` · Quadrato tecnico con croce interna** (`19×19px`, `r = 4px`) | **`line-chart`**: assi cartesiani a L con spezzata ascendente a 3 vertici (`M3 3v18h18 m19 9-5 5-4-4-3 3`). |
| **11** | **Simulazione** (`Simulation`) | Atomici & Motore | `--k-sim` | `#FF9F70` | `#C8501A` | `8.8:1` / `4.7:1` | `series[1]` (Corallo) | **`10` · Esagono orizzontale (cella fisica)** (`22×19px`, lati piatti su/giù) | **`orbit`** (o `atom` / `activity`): traiettoria ellittica inclinata con nucleo centrale e satellite sull'orbita (`circle(12,12,3) ellipse/path + circle(19,5,2)`). |
| **12** | **Equazione** (`Equation`) | Matematica & CAS | `--k-eq` | `#F0C975` | `#8F6408` | `10.6:1` / `5.3:1` | `p.highlight` (Oro chiaro) | **`11` · Cerchio a doppio anello concentrico** (`r_ext = 11px`, `r_int = 7px`) | **`sigma`**: lettera greca Sigma maiuscola $\Sigma$ netta (`M18 7V4H6l6 8-6 8h12v-3`). |
| **13** | **Disegno** (`Sketch`) | Atomici & Motore | `--k-disegno` | `#D4A5FF` | `#7E3AF2` | `8.1:1` / `5.7:1` | `mix(series[3], series[5], 0.5)` (Lavanda) | **`12` · Goccia / Quadrato con 2 angoli opposti tondi** (`18×18px`, `r = 9px 3px`) | **`pen-line`**: stilografica inclinata a 45° che traccia una linea di base (`M12 20h9 M16.5 3.5a2.12 2.12 0 0 1 3 3L7 19l-4 1 1-4Z`). |
| **14** | **Lavagna** (`Board`) | Sintesi & Struttura | `--k-lavagna` | `#7CC4FF` | `#1D58C8` | `9.9:1` / `6.4:1` | `p.info` / `series[0]` | **`13` · Cornice rettangolare larga 4:3** (`22×16px`, punto interno) | **`layout-dashboard`**: 4 riquadri asimmetrici di bacheca spaziale (`rect(3,3,7,9) rect(14,3,7,5) rect(14,12,7,9) rect(3,16,7,5)`). |
| **15** | **Vista** (`View`) | Sintesi & Struttura | `--k-vista` | `#A7AEBD` | `#4B5465` | `7.9:1` / `7.6:1` | `p.fg2` (Ardesia) | **`14` · Rombo allungato / Lente** (`22×14px`) | **`Sliders-horizontal`** (o `filter`): 3 cursori orizzontali con tacche di filtro sfalsate (`M21 4h-7 M10 4H3 M21 12h-9 M8 12H3 M21 20h-5 M12 20H3…`). |
| **16** | *(Sola lettura)* **Concetto** (`Target::Concept`) | Grafo Conoscenza | `--k-concetto` | `#6FD8C6` | `#0C7F6D` | `10.2:1` / `4.9:1` | `series[2]` | **`15` · Anello tratteggiato se mancante**, pieno con aureola se presidiato | **`compass`** (o `lightbulb`): bussola/lampadina della scaletta ideale della materia. |
| **17** | *(Sola lettura)* **Fonte** (`Target::Source`) | Bibliografia | `--k-fonte` | `#E2BC63` | `#A87A16` | `9.5:1` / `4.7:1` | `p.highlight` | **`16` · Pagina con segnalibro** (`16×20px`, tacca in basso) | **`book-open`**: libro aperto a doppia pagina (`M2 3h6a4 4 0 0 1 4 4v14… M22 3h-6a4 4 0 0 0-4 4v14…`). |
| **18** | *(Stato)* **Nodo Fantasma** (`Unresolved [[…]]`) | Salute Vault | `--k-fantasma` | `#7E8698` | `#6B7384` | `4.5:1` / `4.7:1` | `p.fg3` | **Cerchio a bordo tratteggiato `3 3`**, riempimento trasparente (`opacity: 0.75`) | **`file-question`** (o `plus-circle`): documento con punto interrogativo o `+` centrale («Clicca per creare»). |

---

### 2.3 Sistema delle Relazioni (`LinkRel`) e dell'Origine (`LinkOrigin`) *(Requisito c)*

Ogni collegamento nel grafo (`NetEdge`), nella scheda **Collegamenti** del pannello destro e sulle frecce della **Lavagna** codifica due dimensioni ortogonali:
1. **Il significato semantico (`LinkRel`)** → determina il **colore `--r-*`**, lo **spessore** e la **geometria della punta di freccia**.
2. **L'origine (`LinkOrigin`: `Written` | `Structural` | `Computed`)** → determina il **pattern del tratto (`stroke-dasharray`)** e il **badge di prova**.

#### Tabella A — Le 9 Relazioni Semantiche (`LinkRel`)

| Relazione (`LinkRel`) | Etichetta UI (Attiva / Passiva in Backlink) | Token `--r-*` | Scuro (Hex) | Chiaro (Hex) | Contrasto su `bg` (S / C) | Spessore Base | Tratto Predefinito (se `Written` / `Structural`) | Punta di Freccia (Geometria SVG / GPUI `PathBuilder`) | Quando si usa |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **`cita`** (`Cites`) | *cita* / *citato da* | `--r-cita` | `#A7AEBD` | `#4B5465` | `8.5:1` / `7.1:1` | `1.4px` | Continuo | **Freccia aperta a V** (`6×5px`, `stroke 1.4px`, non riempita) | Link discorsivo standard `[[Oggetto]]` o riferimento a una fonte PDF. |
| **`incorpora`** / **`trasclude`** (`Embeds`) | *incorpora* / *incorporato in* | `--r-incorpora` | `#86B8FF` | `#2F6BDB` | `9.6:1` / `4.8:1` | `2.0px` | Continuo pieno (`Structural`) | **Losanga piena alla sorgente + Freccia piena al bersaglio** (`7×6px`) | Oggetto o sezione incorporata con `![[…]]` (`Op::Place` o blocco `Embed`). |
| **`richiede`** (`Requires`) | *richiede* / *prerequisito di* | `--r-richiede` | `#FF9F70` | `#C8501A` | `9.5:1` / `4.5:1` | `2.2px` | Continuo direzionale forte | **Triangolo pieno chiuso + barra d'arresto** (`8×6px`) | Dipendenza propedeutica (es. *Moto parabolico* `richiede` *Scomposizione vettoriale*). |
| **`applica`** (`Applies`) | *applica* / *usata in* | `--r-applica` | `#E2BC63` | `#966C10` | `10.2:1` / `4.6:1` | `1.8px` | Continuo (o **Tratteggiato `6 4`** se `Computed` dal CAS) | **Triangolo pieno acuto** (`7×5px`) | Un esercizio o una nota applica un'equazione/teorema (spesso calcolato via chiave canonica CAS). |
| **`deriva-da`** (`DerivesFrom`) | *deriva da* / *genera* | `--r-deriva` | `#6FD8C6` | `#0C7F6D` | `10.9:1` / `4.7:1` | `1.8px` | Continuo | **Doppia freccia in serie `⟫`** (`8×5px`) | Dimostrazione o passaggio algebrico (es. *Equazione della traiettoria* `deriva-da` *Leggi orarie $x(t), y(t)$*). |
| **`caso-di`** (`CaseOf`) | *caso particolare di* / *generalizza* | `--r-caso` | `#A99BFF` | `#6350DF` | `8.1:1` / `6.3:1` | `1.6px` | Continuo | **Triangolo vuoto chiuso (stile ereditarietà UML)** (`7×6px`, fondo `--bg`) | Specializzazione (es. *Caduta grave* `caso-di` *Moto uniformemente accelerato*). |
| **`esempio-di`** (`ExampleOf`) | *esempio di* / *illustrato da* | `--r-esempio` | `#9AD66C` | `#367A1E` | `10.7:1` / `4.9:1` | `1.5px` | Punteggiato largo `3 4` (`stroke-linecap: round`) | **Cerchio pieno terminale** (`r = 3px`) | Un esercizio svolto o una simulazione (`Pendolo L=1,2m`) illustra una nota teorica. |
| **`contraddice`** (`Contradicts`) | *contraddice* / *in conflitto con* | `--r-contraddice` | `#FF8080` | `#D33A3A` | `8.0:1` / `4.9:1` | `2.2px` | Tratteggiato corto d'allerta `4 3` | **Freccia opposta a entrambe le estremità + `✕` centrale** | Disaccordo tra appunti e fonte o errore concettuale in *Errori miei*. |
| **`vedi`** (`SeeAlso`) | *vedi anche* / *correlato a* | `--r-vedi` | `#7E8698` | `#6B7384` | `4.8:1` / `4.5:1` | `1.2px` | Punteggiato fine `2 4` | **Nessuna punta** (arco simmetrico non orientato) | Associazione libera di ripasso o affinità tematica. |

#### Tabella B — Modificatore Visivo per l'Origine dell'Arco (`LinkOrigin`)

| Origine (`LinkOrigin`) | Regola del Tratto sul Grafo (`NetEdge`) | Segno nel Pannello «Collegamenti» e nell'Hover sull'Arco |
| :--- | :--- | :--- |
| **`Written`** *(Scritto dall'utente con `[[rif]]{rel=…}`)* | **Linea continua** (`stroke-dasharray: none`) nel colore `--r-*` della relazione (`opacity: 0.72` a riposo, `1.0` in hover). | Chip relazione in tinta `--r-*` + estratto del paragrafo con la riga esatta in cui appare il wikilink. |
| **`Structural`** *(Generato da `Op::Place` o blocco `Embed`)* | **Linea continua spessa (`2.0px`)** in `--r-incorpora` con **losanga alla radice** (`opacity: 0.85`). | Badge `[⧉ Incorporato]` (`--accent-soft`) + indicazione se è a parametro fisso (`L = 1,2 m`) o sincronizzato. |
| **`Computed`** *(Calcolato dal motore CAS o da `Provenance`)* | ** Sempre Tratteggiato Cadenzato `stroke-dasharray: 6 4`** nel colore della relazione (di norma `--r-applica` `#E2BC63` per formule o `--k-concetto` `#6FD8C6` per concetti) con un **pallino centrale `r = 2.5px`** a metà arco. | Badge in oro antico **`[✨ Calcolato dal CAS]`** (`--gold`). Al passaggio del mouse sull'arco o sulla voce nel pannello compare la **Prova Matematica**: es. *«Chiave canonica coincidente: $y - x\tan\theta + \frac{g x^2}{2 v_0^2 \cos^2\theta} = 0$ usata nel Passo 2 dell'esercizio»*. |

---

### 2.4 Scala Tipografica, Spaziature, Raggi Concentrici, Ombre e Motion

* **Font**:
  * UI e prosa: **`Geist`** (`400`, `500`, `600`, `700`), cifre tabulari (`font-variant-numeric: tabular-nums`) obbligatorie su tutti i contatori d'albero, percentuali di padronanza, slider di profondità e coordinate.
  * Codice, DSL grafica, prefissi di palette (`g:`, `f:`), scorciatoie `<kbd>` e chiavi canoniche CAS: **`Geist Mono`** (`400`, `500`, `600`).
  * Variabili nelle formule (`.math i`): **`"STIX Two Math", "Cambria Math", "Latin Modern Math", Georgia, "Times New Roman", serif`** in corsivo a `1.08em` (nel porting GPUI reso da `athena-typeset`).
* **Scala Tipografica (`TypeScale`, 8 gradini)**:
  * `eyebrow`: `11.5px / 16px`, peso `600`, tracking `+0.06em`, `UPPERCASE` (intestazioni sezioni albero `FISICA 1`, colonne del Formulario, gruppi dei backlink).
  * `small`: `13.0px / 18px`, peso `400` (voci dell'albero `TreeView`, etichette dei nodi sul grafo, metadati proprietà, brani di contesto nei backlink).
  * `body`: `14.5px / 22px`, peso `400`, tracking `-0.005em` (corpo della nota, celle del formulario, chat nel pannello destro).
  * `lead`: `16.5px / 26px`, peso `400`, tracking `-0.01em` (incipit/sommario della nota, formula nelle schede di vista).
  * `title`: `19.0px / 26px`, peso `600`, tracking `-0.015em` (titolo di finestra modale «Salva come…», titoli di sezione `h2` dentro la nota, titolo della `HoverCard` del grafo).
  * `heading`: `24.0px / 30px`, peso `600`, tracking `-0.02em` (titolo degli oggetti atomici e delle viste, formula primaria nella pagina Equazione).
  * `display`: `30.0px / 36px`, peso `600`, tracking `-0.025em` (titolo principale `h1` della Nota aperta nel Quaderno: es. «Moto parabolico»).
  * `hero`: `38.0px / 44px`, peso `700`, tracking `-0.03em` (punteggio globale di salute del vault o contatore esame).
* **Spaziature e Raggi Concentrici (`Shape::inner`)**:
  * Finestra `.win`: `--r-win: 30px` (`14px` in `mono`).
  * Pannelli principali (Albero, Foglio Oggetto, Pannello Destro, Tela Grafo, Modale Palette/Salva): `--r-xl: 24px`.
  * Cornice di blocco incorporato (`.embed-card`, dentro il foglio con padding `24px`): `--r-lg: 20px`.
  * Riquadri interni (`inset`, anteprima grafo, card sulla lavagna, gruppi legenda): `--r-md: 16px`.
  * Campi input, bottoni barra, righe della Vista Algebra: `--r-sm: 12px`.
  * Righe dell'albero (`28px`), tasti `<kbd>`, chip di relazione quadrati: `--r-xs: 9px`.
  * Pillole di tag (`#fisica/cinematica`), chip di filtro e bottoni primari in Athena: `999px`.
* **Motion**:
  * `--d-fast: 120ms` (`cubic-bezier(.16,1,.3,1)`): hover sulle righe dell'albero, attenuazione degli archi non connessi nel grafo al passaggio su un nodo.
  * `--d-base: 220ms`: apertura/chiusura di una cartella nell'albero o di un gruppo-materia nel grafo globale, cambio scheda nel pannello destro (`Chat / Collegamenti / Grafo`).
  * `--d-slow: 360ms` (`cubic-bezier(.34,1.45,.5,1)`): comparsa di `QuickOpen` (`Ctrl+K`) e del dialogo `Salva come…`, apertura dei cassetti laterali a `760px`.
  * **Zero animazione (`0ms`)**: pan e zoom del grafo (`NetGraph`) e della lavagna (`CanvasWorkspace`), digitazione e filtro nell'albero e nella palette, cambio tema Scuro/Chiaro, e qualsiasi stato con `#fermo` o `KOSMOS_REDUCED_MOTION=1`.

---

## 3. Architettura e Layout delle 8 Tavole (`1440 px` e `760 px`) *(Requisiti 3, 5, d)*

In tutte le 8 tavole il **guscio esterno (`AppShell`)** è rigorosamente identico a [`studio-v3.html`](docs/mockup/athena-v2/studio-v3.html) e a [`REVISIONE.md`](docs/mockup/athena-v2/REVISIONE.md):
* **Finestra `.win`**: a `1440×900px` occupa `1408×868px` (con `16px` di margine `.page` su `--desk`); a `760×900px` occupa `736×868px` (`12px` di margine).
* **`.titlebar` (`height: 46px`)**: marchio `.owl` `26×26px` con `sparkles` + `Athena`, frecce navigazione `←` `→` (`30×30px`), percorso `.crumb` (`Quaderno › Fisica 1 › Cinematica › Moto parabolico`), barra `.srch` (`264×32px`, `"Cerca o apri nel quaderno…"` + `<kbd>Ctrl K</kbd>`), pulsante stato salute del vault `[🩺 4 da sistemare]` (pillola `--warn` cliccabile), toggle tema `#theme` (`30×30px`) e avatar `.avatar` `28×28px` `"MR"`.
* **`.rail` sinistra**: **compatta a sole icone da `64px`** (`Shape::rail_w_compact`) in tutte le tavole del Quaderno-Vault per massimizzare lo spazio orizzontale delle 3 colonne e dei grafi (come già approvato per `studio-v3.html`), con la voce **Quaderno** (`icon: notebook` o `library`) attiva (`aria-current="page"`, fondo `--accent-soft`, bordo interno `1px` `--accent` al 28%, icona `--accent`) e puntino `--warn` su Ripasso.

---

### Tavola 1 — Quaderno: Albero · Nota «Moto parabolico» con 3 Incorporamenti · Pannello Destro (`quaderno.html`)

#### Griglia e Misure a `1440 px`
Contenitore `.main.vault-main`: `padding: 12px; gap: 12px; display: flex; overflow: hidden` (larghezza utile al netto della rail da `64px` = `1344px`; al netto dei padding e dei 2 gap da `12px` = **`1296px`** divisi in 3 pannelli `.pane` con `border-radius: var(--r-xl)` `24px`):

```
┌──────────────────────────────────────────────────────────────────────────────────────────────────────────────┐
│ [✨] Athena  [←][→]  Quaderno › Fisica 1 › Cinematica › Moto parabolico   [🔍 Cerca Ctrl K] [🩺 4] [☀] [MR] │ 46px
├────┬──────────────────────┬────────────────────────────────────────────────────┬─────────────────────────────┤
│Rail│ ALBERO (240px)       │ NOTA: MOTO PARABOLICO (flex: 1 = 716px)            │ PANNELLO DESTRO (340px)     │
│64px│ [🔍 Filtra...] [+▾][⇅]│ [📄 Nota] Fisica 1 / Cinematica    [⋯] [⤢ Grafo]   │ (Chat│Collegam. 7│Grafo loc)│
│    ├──────────────────────┤ ────────────────────────────────────────────────── │─────────────────────────────│
│ ☀  │ ▾ ● FISICA 1    (118)│ # Moto parabolico                                  │ ▾ IN ENTRATA (BACKLINK · 4) │
│ 📓 │   ▾ 📁 Cinematica(24)│   #fisica/cinematica #vettori · Padronanza: ● 78%  │  [🎯] Lancio dal balcone     │
│ 🎓 │     [📄] Moto rett.  │                                                    │       applica · "...usando  │
│ Layers   [📄] Moto parab.●│ Il moto di un proiettile lanciato con velocità v₀  │       la [[Moto parabolico]]│
│ 📅 │     [📈] Traiettoria │ si scompone lungo gli assi (vedi [[Scomposizione]] │  [🗺] Mappa Cinematica      │
│ 🔧 │     [Σ]  Eq. traiett.│ {rel=richiede}):                                   │       include · nodo centr. │
│ ── │     [📋] Form. Cinem.│ ┌─ INCORPORATO · SEZIONE DI NOTA ────────── [↗] ─┐ │─────────────────────────────│
│ 👤 │   ▸ 📁 Dinamica  (31)│ │ [📄] Scomposizione vettoriale › § Componenti   │ │ ▾ IN USCITA (5)             │
│ ⚙  │   ▾ 📁 Oscillaz. (19)│ │ vₓ(t) = v₀ cos θ = cost.                       │ │  [📄] Scomposizione   rich. │
│    │     [⚛] Pendolo semp.│ │ vᵧ(t) = v₀ sin θ − g t                         │ │  [📈] Traiettoria    incorp.│
│    │ ▸ ● ANALISI 1   (112)│ └────────────────────────────────────────────────┘ │  [Σ]  Eq. traiett.   incorp.│
│    │ ▸ ● GEOMETRIA    (74)│ Eliminando il tempo t si ottiene:                  │─────────────────────────────│
│    ├──────────────────────┤ ┌─ INCORPORATO · EQUAZIONE · [✓ CAS] ────── [↗] ─┐ │ ▾ ✨ CALCOLATI DAL CAS (2)  │
│    │ 📌 Segnalibri (4)    │ │ [Σ] Equazione della traiettoria                │ │  [🏋] Es. 4.2 Cannone  appl.│
│    │ 🩺 Da sistemare  [4] │ │     y = x tan θ − [ g x² / (2 v₀² cos² θ) ]    │ │       Prova: chiave eq. =   │
│    │ 🗑 Cestino       (3) │ └────────────────────────────────────────────────┘ │─────────────────────────────│
│    │                      │ ┌─ INCORPORATO · GRAFICO · v₀=20 m/s, θ=45° [↗] ─┐ │ ▾ NON RISOLTI / FANTASMA (1)│
│    │                      │ │ [📈] Traiettoria del proiettile (SVG curva+v⃗)  │ │  [?] [[Resistenza dell'aria]│
│    │                      │ └────────────────────────────────────────────────┘ │      [+ Crea nota]          │
└────┴──────────────────────┴────────────────────────────────────────────────────┴─────────────────────────────┘
```

1. **Colonna 1 — Albero del Vault (`TreeView`, `width: 240px` fisso, ridimensionabile `200..340px`, fondo `--bg` con cornice `.pane` `--surface`)**:
   * **Testata albero (`height: 44px`, padding `8px 10px`)**: campo filtro compatto `height: 28px` (`"Filtra 304 oggetti…"` con lente `14px` e tasto `/` per focus), bottone `[+ ▾]` (`28×28px`, apre menu rapido «Nuova Nota, Nuova Equazione, Nuovo Grafico, Nuova Cartella…») e bottone ordinamento `[⇅]` (`28×28px`: *Manuale, Nome, Modificato, Tipo*).
   * **Sezioni Materia**: intestazione collassabile `height: 28px`, `eyebrow 11.5px uppercase`, pallino pieno `8×8px` nella tinta della materia (`--s1` Corallo per **Fisica 1**, `--s0` Glauco per **Analisi 1**, `--s2` Giada per **Geometria**), conteggio oggetti a destra in `Geist Mono 11.5px fg3` (`118`, `112`, `74`).
   * **Righe dell'albero (`.tree-row`, `height: 28px` tassativo come da `FASE-3.md` §1)**:
     * Indentazione: **`14px` per livello di profondità** con filetto verticale guida da `1px solid var(--line)` che si illumina in `--line2` al passaggio sul ramo genitore.
     * Contenuto riga: freccia `chevron-right`/`down` (`12×12px`, `fg3`) per le cartelle + **icona del tipo (`15×15px` nel colore `--k-<tipo>`)** + etichetta in `13px/18px Geist` (`white-space: nowrap; overflow: hidden; text-overflow: ellipsis`, con `title` tooltip per i nomi lunghi) + **segno a destra (`trailing`)**:
       * Per le cartelle: numero di oggetti (`24`) in `11.5px Geist Mono fg3`.
       * Per la nota aperta («Moto parabolico»): fondo `--accent-soft`, bordo sinistro `2.5px solid var(--accent)`, testo `--fg` peso `500`.
       * Per oggetti con avvisi di salute: pallino `6×6px` `--warn` (se ha blocchi sbiaditi o è «da aggiornare») o micro-anello di padronanza `14×14px` (`stroke 2px`).
   * **Piede dell'albero (`border-top: 1px solid var(--line)`, padding `6px 8px`)**: 3 righe fisse da `28px` per **Segnalibri (4)**, **Da sistemare** (con badge `.rbd` `4` in `--warn`), e **Cestino (3)**.

2. **Colonna 2 — Foglio dell'Oggetto: Nota «Moto parabolico» (`flex: 1`, `716px` a `1440px`, contenitore di lettura `.note-wrap` centrato con `max-width: 680px`, `padding: 20px 28px`)**:
   * **Barra superiore dell'oggetto (`height: 44px`, `border-bottom: 1px solid var(--line)`)**:
     * Sinistra: chip del tipo `[📄 Nota]` (fondo `--k-nota-soft`, testo `--k-nota`, `height: 24px`) + percorso cartella cliccabile `Fisica 1 › Cinematica` + stato salvataggio `Salvato · 3 blocchi incorporati`.
     * Destra: bottone `[⤢ Apri nel grafo]` (`height: 28px`), bottone `[🎴 Crea carte (4)]`, toggle pannelli laterali `[◧]` `[◨]` e menu `[⋯]` (*Esporta pacchetto `.qdn`, Esporta PDF, Estrai sezione, Sposta nel cestino*).
   * **Testata Metadati (`DocMeta`)**:
     * Titolo editabile `h1` in `display` (`30px/36px`, peso `600`, `--fg`): **«Moto parabolico»**.
     * Fascia proprietà compatta (`display: flex; flex-wrap: wrap; gap: 6px; padding: 10px 0 14px; border-bottom: 1px solid var(--line)`):
       * Tag annidati: pillole `#fisica/cinematica` e `#fisica/vettori` (`height: 24px`, `background: var(--raised)`, simbolo `#` in `--accent`).
       * Concetto collegato: pillola `[🧭 Moto del proiettile · 78%]` con micro-anello `ProgressRing` da `16px` in `--s1`.
       * Alias: `Alias: Traiettoria balistica, Lancio obliquo` (`12.5px fg3`).
       * Bottone `[+ Proprietà]` (`height: 24px`, tratteggiato `--line2`).
   * **Corpo della Nota e Cornice Unificata per i 3 Incorporamenti (`Op::Place` ed `Embed`, voce V-44)**:
     * Il testo usa wikilink tipizzati inline: ogni `[[Scomposizione vettoriale]]{rel=richiede}` è reso come **chip inline cliccabile** (`height: 22px; padding: 0 7px; border-radius: 6px; background: color-mix(in srgb, var(--k-nota) 12%, transparent); border: 1px solid color-mix(in srgb, var(--k-nota) 28%, transparent); color: var(--fg)`) preceduto dall'icona `12px` del tipo bersaglio e da un micro-tag relazione `richiede` in `10.5px Geist Mono` `--r-richiede`.
     * **Cornice Unificata d'Incorporamento (`.embed-frame`)** — *identica in UI sia per `Op::Place` (stessa materia senza parametri) sia per `BlockKind::Embed` (altra nota o parametri propri)*:
       * Superficie: `background: var(--raised); border: 1px solid var(--line2); border-left: 3px solid var(--k-target); border-radius: var(--r-lg)` (`20px`); `overflow: hidden; margin: 14px 0`.
       * **Header della cornice (`.embed-h`, `height: 36px`, `padding: 0 10px 0 12px`, `background: color-mix(in srgb, var(--surface) 65%, var(--raised))`, `border-bottom: 1px solid var(--line)`)**:
         * Icona tipo `15×15px` in `--k-target` + titolo dell'oggetto sorgente in `600 13px Geist fg` + etichetta `"incorporato da Fisica 1 / Cinematica"` in `12px fg3`.
         * Se ha **parametri propri** (V-54): pillole editabili in `Geist Mono 11.5px` (`v₀ = 20 m/s`, `θ = 45°`, bordo `--accent` al 35%) con bottone `[↺ Reset]`.
         * Azioni a destra: `[✎ Modifica parametri]`, **`[↗ Apri originale]`** (`height: 24px`, porta direttamente all'oggetto atomico).
       * **I 3 Incorporamenti mostrati nella nota «Moto parabolico»**:
         1. **Sezione di un'altra nota (`Embed` di blocco/sezione)**: `Scomposizione vettoriale › § Componenti della velocità` (`--k-nota`). Mostra il callout con il sistema $\begin{cases} v_x(t) = v_0 \cos\theta \\ v_y(t) = v_0 \sin\theta - g t \end{cases}$ e la nota che l'accelerazione orizzontale è nulla ($a_x = 0$).
         2. **Oggetto Equazione (`Op::Place` del blocco `Formula`)**: **`[Σ] Equazione della traiettoria`** (`--k-eq`). Mostra la formula centrata a `20px`:
            $$y(x) = x \tan\theta - \frac{g}{2 v_0^2 \cos^2\theta}\,x^2$$
            con badge `[✓ Verificata dal CAS]` in `--ok` e barra legenda compatta (`x: gittata [m]`, `v₀: velocità iniziale [m/s]`, `θ: angolo di alzo [rad]`).
         3. **Oggetto Grafico (`Embed` con parametri propri `v₀ = 20 m/s`, `θ = 45°`)**: **`[📈] Traiettoria del proiettile`** (`--k-grafico`). Mostra il componente `GraphView` (`height: 240px`, fondo `--bg`) con la parabola calcolata $y(x) = x - 0{,}0245\,x^2$ (vertice $H(20{,}4\text{ m},\; 10{,}2\text{ m})$, gittata $G(40{,}8\text{ m},\; 0)$), il vettore velocità $\vec{v}$ decomposto in $\vec{v}_x$ e $\vec{v}_y$ in `--s2`, e la parabola di confronto a $\theta = 60^\circ$ tratteggiata in `--s1`.

3. **Colonna 3 — Pannello Destro a 3 Schede (`width: 340px`, ridimensionabile `280..440px`)**:
   * **Testata con `Segmented` a 3 schede (`height: 48px`, `padding: 0 12px`)**:
     * `[💬 Chat]` · **`[🔗 Collegamenti (12)]`** · `[🕸 Grafo locale]`.
   * **Stato 1 (Principale nella Tavola 1) — Scheda `Collegamenti` (voce V-45)**:
     Divisa in 4 gruppi collassabili con contatore tabulare:
     1. **`IN ENTRATA (BACKLINK · 4)`**: raggruppati per relazione (`applica`, `include`, `cita`). Ogni scheda backlink (`.link-card`, `padding: 10px 12px`, `border-radius: var(--r-md)` `16px`, `background: var(--raised)`, `border: 1px solid var(--line)`) mostra:
        * Riga 1: icona tipo (`15px` `--k-*`) + titolo oggetto cliccabile (`13.5px semibold fg`, es. *«Esercizio: Lancio dal balcone»*) + pillola relazione a destra (`applica` in `--r-applica`).
        * Riga 2 (**Brano di contesto con `MarkedText`**): `12.5px/17px fg2`, fino a 2 righe, con il riferimento `[[Moto parabolico]]` evidenziato in `--accent-soft`.
     2. **`IN USCITA (5)`**: *Scomposizione vettoriale* (`richiede`), *Traiettoria del proiettile* (`incorpora`), *Equazione della traiettoria* (`incorpora`), *Mazzoldi, cap. 2 p. 41* (`cita` fonte in `--gold`).
     3. **`✨ CALCOLATI DAL MOTORE (2)`** (`border: 1px dashed color-mix(in srgb, var(--gold) 45%, transparent)`):
        * *«Es. 4.2 — Tiro del cannone»* (`applica`, origine `Computed`): sotto il titolo mostra la **riga della prova CAS** (`11.5px Geist Mono fg2`): `✓ Chiave eq. coincidente nel Passo 3: y = x·tan(θ) − g·x²/(2·v₀²·cos²(θ))`.
        * *«Concetto: Cinematica bidimensionale»* (`Provenance.concept`).
     4. **`NON RISOLTI / FANTASMA (1)`**:
        * `[?] [[Resistenza dell'aria]]` (citato nel paragrafo 4, bordo tratteggiato `--fg3`) con bottone rapido a destra **`[+ Crea nota]`** (`height: 24px`).
   * **Stato 2 (Ancora `#chat`) — Scheda `Chat` («Scrivi con me» nel vault)**:
     * Mostra il tutor contestualizzato sulla nota aperta (pillola in cima: `Contesto: Moto parabolico + 3 oggetti incorporati`), un messaggio del tutor che propone un blocco callout sulla *Parabola di sicurezza* con bottone **`[+ Inserisci nella nota al cursore]`** (`D27` proposta), e il `Composer` in basso (`min-height: 48px`).
   * **Stato 3 (Ancora `#grafo-mini`) — Scheda `Grafo locale` compatta**:
     * Mini-vista radiale (`height: 280px`) a profondità 1 con pulsante `[⤢ Espandi a tutto pannello]` (che porta alla Tavola 3) e lista rapida dei vicini sotto.

#### Comportamento a `760 px` (Tavola 1)
* A `760px` di finestra (`ContainerClass::Compact` / sotto `dock_below: 820px`), l'albero (`240px`) e il pannello destro (`340px`) si chiudono in **cassetti laterali (`Sheet` / drawer)** attivabili da due pillole nella barra superiore dell'oggetto: **`[☰ Albero · Fisica 1]`** a sinistra e **`[🔗 Collegamenti (12) · 💬 Chat]`** a destra. Il foglio della nota «Moto parabolico» prende tutta la larghezza utile (`712px`), mantenendo leggibili formula e grafico incorporato. Uno stato `#cassetto-albero` mostra il cassetto sinistro aperto (`280px`) sopra il velo `--scrim` (`#090B108C`, zero blur).

---

### Tavola 2 — Grafo Globale: ~300 Nodi Leggibili, Gruppi per Materia, Legenda che Filtra e Strato di Padronanza (`grafo-globale.html`)

#### Griglia e Misure a `1440 px`
Tela a tutto spazio dentro `.main` (`1320×800px` utili), con **Barra di controllo superiore (`height: 48px`)**, **Tela SVG deterministica del grafo (`flex: 1`)**, **Legenda interattiva flottante a sinistra (`width: 256px`)** e **Selettore Strati di Studio + Controlli Zoom in basso**:

```
┌──────────────────────────────────────────────────────────────────────────────────────────────────────────────┐
│ [✨] Athena  [←][→]  Quaderno › Grafo globale (304 oggetti · 612 collegamenti)     [🔍 Cerca Ctrl K] [☀] [MR]│ 46px
├────┬─────────────────────────────────────────────────────────────────────────────────────────────────────────┤
│Rail│ [🔍 Cerca nodo o formula...] │ Materie: [● Fisica 1 118] [● Analisi 1 112] [● Geometria 74] │ [Stabile▾]│ 48px
│64px├───────────────────────────┬─────────────────────────────────────────────────────────────────────────────┤
│    │ LEGENDA E FILTRI (256px)  │                    TELA DEL GRAFO GLOBALE (~300 NODI)                       │
│ ☀  │ [Tutti] [Solo attivi] [↺] │                                                                             │
│ 📓 │ ───────────────────────── │   ╭─── FISICA 1 (118) ──────────────────── [− Comprimi] ──╮                 │
│ 🎓 │ TIPI DI OGGETTO (15)      │   │  ╭─ Cinematica (24) ────────╮   ╭─ Dinamica (31) ───╮ │                 │
│    │ [● Nota 94]   [■ Schema 22│   │  │   [📈 Traiett.]          │   │   (● 2° Principio)│ │                 │
│    │ [◆ Mappa 11]  [⬡ Eserc. 48│   │  │        ▲                 │   │         ▲         │ │                 │
│    │ [◎ Equaz. 39] [⊞ Graf. 27]│   │  │   (● MOTO PARAB.) ═══════╪═══╪► (● Forza peso)   │ │                 │
│    │ [⬢ Simul. 14] [▤ Form. 9] │   │  │     ▼        ┆calcolato  │   ╰───────────────────╯ │                 │
│    │ [⬠ Svolti 18] [▲ Errori 8]│   │  │ [Σ Eq.tr.]  [⬡ Es.4.2]   │   ╭─▸ [📦 Termodin. (16)]│← Gruppo chiuso│
│    │ [⯃ Gloss. 6]  [▭ Lavag. 4]│   │  ╰──────────────────────────╯                         │                 │
│    │ [ капсула Tempo 2] [◇ Vista 2]│   ╰───────────────────────────┬───────────────────────────╯                 │
│    │ [◌ Fantasma 7] [🧭 Conc.18│                               │ richiede / applica                          │
│    │ ───────────────────────── │   ╭─── ANALISI 1 (112) ───────▼───────────────────────────╮                 │
│    │ RELAZIONI (9 + Origine)   │   │  (● Derivata) ──► (● Studio di funz.)   (◌ Int.curv.) │← Nodo mancante  │
│    │ [━━ incorpora 84]         │   ╰───────────────────────────────────────────────────────╯                 │
│    │ [━━► richiede 142]        │   ╭─── GEOMETRIA (74) ───────────────────── [+ Espandi] ──╮                 │
│    │ [━━► applica  119]        │   │  (● Vettori in ℝ³) ──► (● Prodotto scalare) ...       │                 │
│    │ [╌╌► ✨ calcolati CAS 96] │   ╰───────────────────────────────────────────────────────╯                 │
│    │ [┈┈• esempio-di 64]       ├─────────────────────────────────────────────────────────────────────────────┤
│    │ [──► cita 107]            │ STRATO STUDIO: (Nessuno│● Padronanza│Prerequisiti│In scadenza│Ciò che manca)│ 42px
│    │                           │ ● ≥80% Solido (184) · ● 45-79% In corso (76) · ● <45% Debole (26) · ◌ Manc(18)│
└────┴───────────────────────────┴─────────────────────────────────────────────────────────────────────────────┘
```

1. **Barra Superiore dei Filtri (`.graph-bar`, `height: 48px`, `background: var(--card-bg)`, `border-radius: var(--r-lg)` `20px`)**:
   * Campo ricerca nel grafo (`width: 240px`, `height: 32px`, `"Cerca nodo o formula (es. v₀ cos θ)…"`): mentre si digita, i nodi che corrispondono restano al `100%` e il resto scende a `opacity: 0.15`.
   * **Chip di Materia Con Contatore (`LegendChip` / `Pill`)**: `[● Fisica 1 · 118]`, `[● Analisi 1 · 112]`, `[● Geometria · 74]`, `[● Generale · 8]`. Un clic spegne/accende l'intera costellazione (`opacity: 0.42` sul chip spento).
   * Destra: selettore modalità layout `Segmented` (`[Costellazioni stabili]` · `[Gerarchico prerequisiti]` · `[Cronologico]`), bottone `[💬 Chiedi al tutor sulla selezione]` (voce V-59) e `[⊡ Adatta (0)]`.
2. **Legenda Interattiva dei Tipi e delle Relazioni che Filtra (`.graph-legend`, `width: 256px`, agganciata a sinistra a `top: 60px, left: 12px`, collassabile a `40px`)**:
   * **Sezione `TIPI DI OGGETTO`**: griglia a 2 colonne di chip compatti (`height: 26px`, `padding: 0 8px`, `border-radius: 7px`, `background: var(--raised)`). Ogni chip disegna in SVG (`12×12px`) **la sagoma esatta del nodo (`shape`) nel colore `--k-<tipo>`**, il nome breve e il conteggio in `Geist Mono 11px fg3`.
     * **Interazione filtro**: clic su un tipo (es. `[◎ Equazione 39]`) lo mette in stato filtrato (`aria-pressed="false"`, `opacity: 0.38`, bordo tratteggiato) e nasconde o attenua al `10%` i nodi di quel tipo sul canvas; `Alt+Clic` isola **solo** quel tipo.
   * **Sezione `RELAZIONI E ORIGINE`**: elenco verticale di 7 righe cliccabili (`height: 24px`). Ogni riga mostra un campione SVG di `28×10px` dell'arco (tratto continuo, tratteggiato `6 4` per `✨ Calcolati dal CAS`, punteggiato `3 4`, con la rispettiva punta di freccia nel colore `--r-*`), il nome della relazione e il numero di archi. Cliccando `[╌╌► ✨ Calcolati dal CAS (96)]` si possono accendere/spegnere istantaneamente tutti gli archi dedotti dal motore.
3. **Barra Inferiore: Strato di Padronanza e Studio (`.study-layer-bar`, `height: 42px`)**:
   * Selettore `Segmented`: `Nessuno` · **`Padronanza ( Attivo )`** · `Prerequisiti` · `Ripasso in scadenza (14)` · `Ciò che manca (18)`.
   * A destra del selettore, legenda contestuale dello strato attivo (es. per **Padronanza**: `● ≥ 80% Solido (184)` in `--ok`, `● 50–79% In corso (76)` in `--gold`, `● < 50% Fragile (26)` in `--err`, `◌ Concetto senza appunti (18)` tratteggiato, `◎ Frontiera consigliata oggi (5)` con doppio anello `--accent`).

#### Comportamento a `760 px` (Tavola 2)
* La legenda sinistra (`256px`) si comprime in un bottone flottante **`[☷ Legenda & Filtri (25) ▾]`** in alto a sinistra sul canvas (`Popover` / `Sheet` al clic); i chip delle 3 materie e il selettore dello **Strato di Padronanza** si dispongono su due righe compatte da `38px`, lasciando alla tela del grafo un'area libera di `712×710px`.

---

###Strategia Esecutiva per Rendere Leggibile un Grafo da ~300 Nodi (e Scalabile a 2.000+) *(Requisito e)*

Un grafo force-directed grezzo di 300 nodi e 600 archi diventa illeggibile per due motivi: **sovrapposizione delle etichette testuali** e **incrocio degli archi inter-materia ("hairball")**. Ecco le **6 regole geometriche e visive tassative** per `NetGraph` (FASE-3 §2) e per l'SVG di `grafo-globale.html`:

1. **Partizione in Costellazioni di Materia e Sottogruppi Cartella Collassabili**:
   * I 300 nodi non fluttuano in un unico spazio indifferenziato: i 3 gruppi materia (**Fisica 1** in alto a sinistra, **Analisi 1** in basso a sinistra, **Geometria** a destra) hanno baricentri separati da almeno `120px` di corridoio vuoto (`--desk`).
   * Ogni gruppo materia è racchiuso in un **involucro geometrico (`GroupHull`)**: un rettangolo stondato (`border-radius: 28px`) con riempimento piatto `color-mix(in srgb, var(--s-materia) 4%, transparent)` e bordo `1px solid color-mix(in srgb, var(--s-materia) 22%, transparent)`, più una pillola d'intestazione in alto a sinistra (`[● FISICA 1 · 118 oggetti] [− Comprimi]`).
   * **Sottogruppi Cartella Chiusi (Super-Nodi)**: una cartella non rilevante al momento (es. *Fisica 1 / Termodinamica · 16* o *Analisi 1 / Serie numeriche · 22*) può essere mostrata **chiusa come Super-Nodo** (`rettangolo a doppia pila 128×36px`, sfondo `--raised`, bordo `1.5px solid var(--s-materia)`, contatore `16` e archi aggregati con spessore proporzionale al `ln(peso)`). Nella cattura a 300 nodi, tenere **85% dei nodi espansi (~255 nodi individuali visibili)** e **2–3 cartelle chiuse come super-nodi (~49 nodi aggregati)** per dimostrare entrambi gli stati nella stessa tavola.
2. **Gerarchia delle Dimensioni dei Nodi in base al Grado (`size` in `4..14px` di raggio)**:
   * **Nodi Hub / Pilastro** (grado $\ge 10$, es. *Moto parabolico*, *Derivata prima*, *Secondo principio*, *Formulario Cinematica*): raggio **`11..14px`**, icona interna `13×13px` disegnata dentro la sagoma del nodo.
   * **Nodi Standard** (grado $3..9$, ~90 nodi): raggio **`6..8px`**, sagoma geometrica distintiva del tipo (`shape: 0..14`) piena in `--k-<tipo>` con bordo `1.5px solid var(--desk)`.
   * **Nodi Foglia** (grado $1..2$, ~180 nodi: singoli esercizi, voci di glossario, equazioni secondarie): raggio **`3.5..4.5px`**, sagoma semplificata in `--k-<tipo>` a `opacity: 0.82`.
3. **Budget Tassativo delle Etichette per Livello di Zoom (LOD Semantico con Quadtree anti-collisione)**:
   * **Mai mostrare 300 etichette contemporaneamente**. Le etichette seguono 3 soglie di zoom (`z`):
     * **Vista Globale (`z = 1.0`, la cattura principale della Tavola 2)**: sono visibili **al massimo 28–35 etichette** in tutto il canvas: (a) le intestazioni delle 3 Materie e delle ~10 Cartelle; (b) i **Top 18 nodi per centralità/grado** (in `12.5px Geist 600 fg`, su pillola di fondo `background: color-mix(in srgb, var(--bg) 88%, transparent); padding: 1px 6px; border-radius: 4px`); (c) il **nodo sotto il mouse e tutti i suoi vicini diretti a distanza 1** (in `13px Geist 600 fg` con bordo `--accent`). Il quadtree scarta qualsiasi etichetta di rango inferiore il cui bounding-box intersechi un'etichetta già piazzata.
     * **Zoom Medio (`z = 1.8`, fuoco su una materia)**: compaiono le etichette di tutti i nodi con grado $\ge 3$ (~80 etichette) più il tipo in `11px fg3`.
     * **Zoom Ravvicinato (`z ≥ 2.8`)**: compaiono tutte le etichette del settore visibile più una micro-formula o valore di padronanza (`78%`) sotto il titolo.
4. **Potatura Visiva degli Archi (Edge Bundling & Opacità Differenziale)**:
   * A riposo nella vista da 300 nodi, gli archi intra-cartella hanno `opacity: 0.32` (`stroke-width: 1.1px`), gli archi strutturali principali (`richiede`, `incorpora`) hanno `opacity: 0.55` (`stroke-width: 1.6px`), e gli archi inter-materia (es. *Fisica 1 → Analisi 1: Moto parabolico richiede Derivata*) sono tracciati come **curve quadratiche di Bézier morbide** (`opacity: 0.65`, `stroke-width: 1.8px`).
   * **Spotlight in Hover (`NetEvent::Hover(Some(id))`)**: appena il puntatore tocca un nodo (es. *«Moto parabolico»*), tutti i nodi e gli archi **non** appartenenti al suo vicinato a 1 salto scendono a **`opacity: 0.14`**, mentre il nodo scelto e i suoi 12 collegamenti diretti passano a **`opacity: 1.0`** con spessore raddoppiato (`2.5px`) e frecce nitide.
5. **Come si disegna lo Strato di Padronanza (`NetNode.ring: Option<f32>`) senza sporcare il colore del tipo**:
   * Quando lo strato **Padronanza** è attivo, il cuore interno del nodo conserva la sagoma e il colore del suo tipo (`--k-<tipo>`), e attorno al nodo si accende un **anello circolare/concentrico esterno (`offset: +3px`, `stroke-width: 2.5px`)**:
     * Arco pieno proporzionale a `0.0..1.0` (es. `280°` per `78%`) colorato per fascia di padronanza (`--ok` $\ge 80\%$, `--gold` $50..79\%$, `--err` $< 50\%$) sopra una traccia `--raised`.
     * **Nodi della «Frontiera di studio»** (prerequisiti soddisfatti, pronti da studiare oggi): doppio anello esterno continuo in `--accent` (`#86B8FF`).
     * **«Ciò che manca» (Concetti della scaletta del corso privi di oggetti nel vault)**: sagoma vuota (`fill: var(--bg)`) con contorno tratteggiato `4 3` in `--warn` e targhetta superiore in stile `GraphNode::flag` (`[DA CREARE · Teorema di König]`).

---

### Tavola 3 — Grafo Locale a Tutto Pannello: Disposizione Radiale, Profondità 1–3 e Scheda d'Anteprima (`grafo-locale.html`)

#### Griglia e Misure a `1440 px`
Mostra la schermata del Quaderno quando lo studente espande il **Grafo locale** a vista primaria (`NetMode::Radial { focus: "moto-parabolico" }` — `FASE-3.md` §2.6):
* **Albero a sinistra (`240px`)** sempre visibile per trascinare o cambiare oggetto centrale.
* **Area Centrale + Destra unificata (`1044px × 800px`)**: tela radiale ad alta leggibilità.

```
┌──────────────────────────────────────────────────────────────────────────────────────────────────────────────┐
│ [✨] Athena  [←][→]  Quaderno › Fisica 1 › Cinematica › Moto parabolico · Grafo locale   [🔍 Ctrl K] [☀] [MR]│ 46px
├────┬──────────────────────┬──────────────────────────────────────────────────────────────────────────────────┤
│Rail│ ALBERO (240px)       │ [← Torna alla nota]  Fuoco: [📄 Moto parabolico]  │ Profondità: (1)─(2)─●(3)     │ 46px
│64px│                      │ Relazioni: [Tutte] [richiede] [incorpora] [✨ CAS]│ [◎ Anelli] [🔍−][100%][🔍+]  │
│    │ ▾ ● FISICA 1         ├──────────────────────────────────────────────────────────────────────────────────┤
│ ☀  │   ▾ 📁 Cinematica    │                        · · · ANELLO PROFONDITÀ 3 (r = 310px) · · ·               │
│ 📓 │     [📄] Moto parab.●│              [📄 Limite rap. incr.]          [📖 Mazzoldi p.41]                  │
│ 🎓 │     [📈] Traiettoria │                    · · · ANELLO PROFONDITÀ 2 (r = 205px) · · ·                   │
│    │     [Σ]  Eq. traiett.│         [📄 Derivata prima] ◄─────── [📄 Legge oraria x(t),y(t)]                 │
│    │     [📋] Form. Cinem.│                  ▲       ANELLO PROFONDITÀ 1 (r = 105px)  ▲                      │
│    │                      │                  │                                        │deriva-da             │
│    │                      │     [📄 Scomposizione vett.] ◄──richiede── ( ● MOTO PARABOLICO ) ──inc.──► [📈]  │
│    │                      │                                               │         ┆                        │
│    │                      │                                       incorpora│         ┆applica (✨ CAS)        │
│    │                      │                                               ▼         ▼                        │
│    │                      │                                    [Σ Eq. traiett.]●   [⬡ Es. 4.2 Cannone]       │
│    │                      │                                         │                                        │
│    │                      │                              ┌──────────┴───────────────────────────────┐        │
│    │                      │                              │ [Σ] Equazione della traiettoria   [78%]  │        │
│    │                      │                              │ Fisica 1 › Cinematica · Verificata CAS   │        │
│    │                      │                              │ ┌──────────────────────────────────────┐ │        │
│    │                      │                              │ │ y = x tan θ − g x² / (2 v₀² cos² θ)  │ │        │
│    │                      │                              │ └──────────────────────────────────────┘ │        │
│    │                      │                              │ Usata in 4 oggetti · 2 forme inverse     │        │
│    │                      │                              │ [↗ Apri oggetto]  [⧉ Incorpora]  [🎯 Fuoco]│      │
│    │                      │                              └──────────────────────────────────────────┘        │
└────┴──────────────────────┴──────────────────────────────────────────────────────────────────────────────────┘
```

1. **Geometria Radiale Deterministica (`NetMode::Radial`)**:
   * **Centro (`(0, 0)`)**: nodo fuoco **«Moto parabolico»** (`r = 22px`, fondo `--k-nota-soft`, bordo `2.5px solid var(--k-nota)`, anello esterno di padronanza `78%` in `--ok`, icona `file-text` `18px`, pillola titolo `14px semibold fg` subito sotto).
   * **3 Cerchi Guida Concentrici** disegnati sul canvas `--bg`:
     * **Anello 1 (`r = 115px`, `1px dashed var(--line2)`)**: etichetta sull'arco superiore `DISTANZA 1 · DIRETTI (8)`. I nodi di distanza 1 (`r = 13px`) hanno tutti l'etichetta completa e il chip della relazione sull'arco (`richiede`, `incorpora`, `✨ applica`).
     * **Anello 2 (`r = 225px`, `1px dashed var(--line)`)**: `DISTANZA 2 · INDIRETTI (11)`. Nodi `r = 9px`, posizionati nel settore angolare del proprio genitore di livello 1 (così **zero archi d'albero si incrociano** e cambiare profondità da 2 a 3 non ruota gli anelli interni — `FASE-3.md` §2.6).
     * **Anello 3 (`r = 325px`, `1px dotted var(--line)`)**: `DISTANZA 3 · CONTESTO (9)`. Nodi `r = 6.5px`, etichetta a `12px fg2`.
2. **Controllo Cursore di Profondità (`DepthSlider` `1 · 2 · 3`)**:
   * Nella barra in alto a destra: controllo a 3 tacche discrete (`width: 148px`, `height: 32px`, `background: var(--raised)`, `border-radius: 999px`) con pallini `1`, `2`, `3` e traccia attiva in `--accent`. Nello stato principale della Tavola 3 è posizionato su **`3`** (tutti e 3 gli anelli visibili); un secondo stato `#profondita-1` mostra il grafo contratto al solo Anello 1 (`r = 160px`) per lo studio focalizzato.
3. **Scheda d'Anteprima al Passaggio (`HoverCard` / `OverlayCard` su un nodo, `FASE-3.md` §4)**:
   * Mostrata aperta sul nodo **`[Σ] Equazione della traiettoria`** (o in uno stato alternativo sul nodo **`[📈] Traiettoria del proiettile`** con la miniatura SVG della parabola).
   * **Misure**: `width: 348px`, `padding: 14px`, `border-radius: var(--r-lg)` (`20px`), `background: var(--float)`, `border: 1px solid var(--line2)`, `box-shadow: inset 0 1px 0 var(--hl), var(--sh-float)`.
   * **Contenuto della scheda**:
     * *Header*: `IconTile::Sm` (`32×32px` in `--k-eq`) + titolo `14.5px semibold fg` + percorso `Fisica 1 › Cinematica` (`12px fg3`) + `ProgressRing` `32×32px` (`84%`).
     * *Miniatura Viva del Motore (`height: 84px`, `background: var(--bg)`, `border: 1px solid var(--line)`, `border-radius: var(--r-sm)` `12px`)*: disegna la formula tipografata da `athena-typeset` (o, se il nodo è un Grafico/Simulazione, l'SVG reale della curva `athena_export::scene_svg`, **mai un'icona generica**).
     * *Riga Prova Relazione*: `Relazione col fuoco: incorporata in Moto parabolico · ✓ Verificata dal CAS`.
     * *Azioni rapide in fondo (`height: 28px`)*: `[↗ Apri]` · `[🎯 Centra qui]` · `[⧉ Copia link]`.

#### Comportamento a `760 px` (Tavola 3)
* L'albero sinistro collassa nel cassetto `[☰ Albero]`; la tela radiale occupa `712×740px` centrando l'origine a `(356, 350)` e scalando i 3 raggi a `90px`, `175px` e `255px` così che anche l'Anello 3 resti interamente dentro la vista senza tagli.

---

### Tavola 4 — Oggetti Atomici: Grafico, Simulazione, Equazione (`atomici.html`)

Poiché i 3 tipi atomici condividono lo stesso impianto di schermata del Quaderno (Albero `240px` + Oggetto Centrale `716px` + Pannello Destro `340px`), `atomici.html` presenta i **3 oggetti completi** navigabili tramite ancore (`#equazione`, `#grafico`, `#simulazione`) e visibili anche in una vista comparativa a 3 schede per la cattura d'insieme:

```
┌──────────────────────────────────────────────────────────────────────────────────────────────────────────────┐
│ [✨] Athena  [←][→]  Quaderno › Fisica 1 › Oggetti atomici (Equazione · Grafico · Simulazione)   [☀] [MR]    │ 46px
├────┬──────────────────────┬────────────────────────────────────────────────────┬─────────────────────────────┤
│Rail│ ALBERO (240px)       │ OGGETTO ATOMICO APERTO (716px)                     │ PANNELLO DESTRO (340px)     │
│64px│ ▾ ● FISICA 1         │ ── A. EQUAZIONE (#equazione) ───────────────────── │ (Proprietà│Usata in 6│Grafo)│
│    │   ▾ 📁 Cinematica    │ [Σ Equazione] Equazione della traiettoria  [✓ CAS] │─────────────────────────────│
│    │     [📈] Traiettoria │ ┌────────────────────────────────────────────────┐ │ ▾ USATA IN (6 OGGETTI)      │
│    │     [Σ]  Eq. traiett.│ │    y(x) = x tan θ − [ g x² / (2 v₀² cos² θ) ]  │ │  1. [📄] Moto parabolico    │
│    │   ▾ 📁 Oscillazioni  │ └────────────────────────────────────────────────┘ │     ⧉ Incorporata (§2)      │
│    │     [⚛] Pendolo semp.│ LEGENDA SIMBOLI (5)            FORME INVERSE (CAS) │  2. [📋] Formulario Cinemat.│
│    │                      │ • y : quota verticale [m]      • v₀ = x/cosθ √(...)│     ⧉ Riga #4 della tabella │
│    │                      │ • x : distanza orizz. [m]      • tan θ = ...       │  3. [⬡] Es. 4.2 Cannone     │
│    │                      │ • θ : angolo d'alzo [rad]      VALIDITÀ: v₀>0, ... │     ✨ Applica (Passo 3 CAS)│
│    │                      │ ── B. GRAFICO (#grafico) ───────────────────────── │  4. [⹠] Es. svolto: Balcone │
│    │                      │ [📈 Grafico] Traiettoria del proiettile [⤢ Area]   │     ✨ Applica (forma inv.) │
│    │                      │ [Tela SVG 2D: parabole θ=45°, 60° + vettori v⃗ + H] │─────────────────────────────│
│    │                      │ Cursori vivi: v₀ = 20,0 m/s ●━━─ · θ = 45° ●━━─    │ ▾ PROPRIETÀ SCHEMA (.eq)    │
│    │                      │ ── C. SIMULAZIONE (#simulazione) ───────────────── │  • Dominio: Cinematica 2D   │
│    │                      │ [⚛ Simulazione] Pendolo semplice (L = 1,2 m)       │  • Chiave CAS: y-x*tan(th)+…│
│    │                      │ [Tela Fisica: asta L=1,2m, massa m, F⃗g, T⃗, arco θ]│  • Padronanza: [● 84%]      │
│    │                      │ [▶ Play] [⏮][⏭] t = 1,25 s / 4,00 s ━━●── [1× ▾]  │  • Carte generate: 3 attive │
│    │                      │ Readout: T = 2,198 s │ ω = 2,859 rad/s │ E = 0,40 J│  [🎴 Genera carta "Isola v₀"]│
└────┴──────────────────────┴────────────────────────────────────────────────────┴─────────────────────────────┘
```

#### Specifica Dettagliata dei 3 Oggetti Atomici (Voce V-43)

1. **Oggetto Equazione (`.eq` — «Equazione della traiettoria»)**:
   * **Testata**: chip `[◎ Equazione]` in `--k-eq` (`#F0C975` / `#8F6408`), titolo `heading` (`24px`), badge **`[✓ Verificata simbolicamente dal CAS]`** (`--ok`), bottoni `[✎ Modifica nell'editor matematico]`, `[🎴 Crea carta "Isola variabile"]` e `[⧉ Copia link [[…]]]`.
   * **Palco della Formula (`.eq-stage`, `min-height: 116px`, `background: var(--bg)`, `border: 1px solid var(--line2)`, `border-radius: var(--r-lg)` `20px`)**: formula resa a `26px` centrata, con bottone `[LaTeX / DSL]` in alto a destra.*(Nota: se una formula non è ancora stata verificata o contiene un simbolo ambiguo, il badge in alto diventa `--warn` `[⚠ Risultato non verificato dal motore]` con il motivo esplicito).*
   * **Griglia Inferiore a 2 Colonne (`span 7 + span 5`, `gap: 14px`)**:
     * **Colonna Sinistra (`span 7`) — Legenda Tipizzata dei Simboli (`5 righe`, `height: 36px` ciascuna)**:
       * Simbolo in `.math` `16px` su tile `28×28px` `--raised` (`y`, `x`, `\theta`, `v_0`, `g`) + Nome descrittivo (`13.5px fg`) + **Unità SI** in pillola `Geist Mono 12px` (`m`, `m`, `rad`, `m/s`, `m/s²`) + Ruolo (`Dipendente`, `Indipendente`, `Parametro`, `Costante = 9,81`).
     * **Colonna Destra (`span 5`) — Forme Inverse dal CAS e Condizioni di Validità**:
       * **Condizioni di validità (`conditions`)**: riquadro `--raised` con chip matematici: $v_0 > 0$, $\cos\theta \neq 0 \;\Leftrightarrow\; \theta \in (-\frac{\pi}{2}, \frac{\pi}{2})$, $a_{\text{attrito}} = 0$.
       * **Forme inverse calcolate dal CAS (3 righe)**:
         1. Isola $v_0$: $v_0 = \frac{x}{\cos\theta}\sqrt{\frac{g}{2(x\tan\theta - y)}}$ (`[⧉ Incorpora questa forma]`).
         2. Gittata ($y=0$): $x_G = \frac{v_0^2 \sin(2\theta)}{g}$.
         3. Quota massima ($y_{\max}$): $H = \frac{v_0^2 \sin^2\theta}{2g}$.
   * **Sezione «Usata in» (in fondo all'oggetto e nel pannello destro, 6 riferimenti)**: divide chiaramente tra **Incorporamenti strutturali** (*Nota: Moto parabolico*, *Formulario: Cinematica*) e **Applicazioni calcolate dal CAS (`LinkOrigin::Computed`)** (*Esercizio 4.2: Tiro del cannone*, *Esercizi svolti: Lancio dal balcone*, con la formula esatta trovata nel passaggio dell'esercizio).

2. **Oggetto Grafico (`.grafico` — «Traiettoria del proiettile»)**:
   * **Testata**: chip `[⊞ Grafico 2D]` in `--k-grafico` (`#38D9FF` / `#0E7490`), titolo `heading`, badge `[✓ Calcolato dal motore]`, CTA primaria **`[⤢ Apri nell'area grafica]`** (porta all'Area di lavoro a tutto schermo di `athena-grafici`).
   * **Tela `GraphView` (`height: 340px`, `border-radius: var(--r-lg)` `20px`)**: curva primaria $y(x)$ in `--s0` (`2.5px`), curva inviluppo (parabola di sicurezza) tratteggiata in `--s4` (`#E2BC63`), punti notevoli agganciati $O(0,0)$, Vertice $H(20{,}4;\; 10{,}2)$, Gittata $G(40{,}8;\; 0)$ con coordinate in `Geist Mono`.
   * **Pannello Parametri Vivi (`ParamSpec` di V-54, sotto la tela)**: 2 slider `ControlledSlider` in riga (`v₀ = 20,0 m/s` in `[5..50]`, `θ = 45,0°` in `[5°..85°]`) + nota `"I documenti che incorporano questo grafico possono sovrascrivere v₀ e θ senza alterare questo file"` + blocco **Note e Osservazioni** sotto.

3. **Oggetto Simulazione (`.sim` — «Pendolo semplice», $L = 1{,}2\text{ m}$)**:
   * **Testata**: chip `[⬢ Simulazione fisica]` in `--k-sim` (`#FF9F70` / `#C8501A`), titolo `heading` **«Pendolo semplice»**, sottotitolo `Oscillazioni armoniche e grandi angoli`, bottone `[⤢ Apri nel laboratorio fisico]`.
   * **Tela Fisica (`height: 300px`, fondo `--bg`)**: supporto fisso in alto, filo di lunghezza $L = 1{,}20\text{ m}$, sfera a $\theta(t) = 11{,}4^\circ$, arco graduato dell'angolo, vettori disegnati dal motore: tensione $\vec{T}$ in `--s0`, forza peso $m\vec{g}$ scomposta in componente radiale e tangenziale $-mg\sin\theta$ in `--s6` (`#FF8DA1`), vettore velocità $\vec{v}$ in `--s2` (`#6FD8C6`), più mini-grafico in angolo $\theta(t)$ vs tempo.
   * **Barra di Riproduzione `Transport` (`height: 44px`, `background: var(--raised)`, `border-radius: var(--r-md)` `16px`)**: bottone circolare `[▶ Play / ⏸ Pausa]` (`34×34px` in `--accent`), `[⏮ Passo −]`, `[⏭ Passo +]`, `[↺ Azzera]`, scrubber temporale con lettura in `Geist Mono tabular-nums` **`t = 1,25 s / 5,00 s`**, selettore velocità `[0.5× | 1× | 2×]`.
   * **Striscia `Readout` Numerici (4 `MetricTile` compatte in riga)** + **Parametri (`L = 1,20 m`, `θ₀ = 15,0°`, `m = 0,50 kg`, `g = 9,81 m/s²`)**:
     * `Periodo T = 2,198 s` · `Pulsazione ω = 2,859 rad/s` · `Velocità v(t) = 0,412 m/s` · `Energia E_tot = 0,201 J (conservata)`.

#### Comportamento a `760 px` (Tavola 4)
* Albero e pannello «Usata in / Proprietà» passano a cassetti; i 2 blocchi sotto l'Equazione (Legenda Simboli + Forme Inverse) si impilano a 1 colonna (`span 12`); i 4 `Readout` della Simulazione vanno in griglia `2×2`.

---

### Tavola 5 — Formulario come Tabella Tipizzata e Oggetto Vista a Schede e Bacheca (`formulario-viste.html`)

La Tavola 5 mostra come il vault struttura collezioni di formule e query dinamiche sugli oggetti (V-48 e V-51). Presenta due sezioni complete (raggiungibili anche via `#formulario`, `#vista-schede`, `#vista-bacheca`):

```
┌──────────────────────────────────────────────────────────────────────────────────────────────────────────────┐
│ [✨] Athena  [←][→]  Quaderno › Fisica 1 › Formulario «Cinematica» & Viste         [🔍 Cerca Ctrl K] [☀] [MR]│ 46px
├────┬──────────────────────┬──────────────────────────────────────────────────────────────────────────────────┤
│Rail│ ALBERO (240px)       │ A. FORMULARIO TIPIZZATO: «CINEMATICA» (1092px)                                   │
│64px│ ▾ ● FISICA 1         │ [▤ Formulario] Cinematica · 12 formule · 28 forme inverse [🔍 Equivalenza: a²+b²]│
│    │   ▾ 📁 Cinematica    │ ──────────────────────────────────────────────────────────────────────────────── │
│    │     [📋] Form. Cinem.●│ # │ NOME & FORMULA (CAS)        │ VARIABILI & UNITÀ │ VALIDITÀ      │ USATA IN   │
│    │     [◇] Vista Esame  │ ──┼─────────────────────────────┼───────────────────┼───────────────┼─────────── │
│    │                      │ ▾1│ Legge oraria moto unif. acc.│ x,x₀ [m] · v₀[m/s]│ a = cost.     │ [📄 3][⬡ 5]│
│    │                      │   │ x(t) = x₀ + v₀ t + ½ a t²   │ a [m/s²] · t [s]  │ vettori 1D    │ [✓ CAS]    │
│    │                      │   ├─► Forma inv. 1: a = 2(x − x₀ − v₀t) / t²        │ t ≠ 0         │ [⧉ Incorp.]│
│    │                      │   └─► Forma inv. 2: v₀ = (x − x₀)/t − ½ a t         │ t ≠ 0         │ [⧉ Incorp.]│
│    │                      │ ▸2│ Relazione senza tempo       │ v,v₀ [m/s] · a    │ a = cost.     │ [📄 2][⬡ 4]│
│    │                      │   │ v² = v₀² + 2 a (x − x₀)     │ Δx [m]            │               │ [✓ CAS]    │
│    │                      │ ▾3│ Equazione della traiettoria │ x,y [m] · v₀[m/s] │ v₀>0, θ≠±π/2  │ [📄 2][⬡ 4]│
│    │                      │   │ y = x tanθ − gx²/(2v₀²cos²θ)│ θ [rad] · g [m/s²]│ attrito nullo │ [↗ Oggetto]│
│    │                      ├──────────────────────────────────────────────────────────────────────────────────┤
│    │                      │ B. OGGETTO VISTA (.vista): «RIPASSO FISICA 1 — ESAME» (Tabella│●Schede│●Bacheca) │
│    │                      │ Filtro: [Materia = Fisica 1] [Padronanza < 85%] · Raggruppa: [Stato padronanza ▾]│
│    │                      │ ┌─ SCHEDE CON MINIATURE VIVE ────────────────┐ ┌─ BACHECA PER PADRONANZA ──────┐ │
│    │                      │ │ [📈 Traiettoria] [⚛ Pendolo]  [Σ Eq.traiet]│ │ <50% Fragile│50-79% In c.│≥80%│ │
│    │                      │ │  (curva SVG)      (asta SVG)   (formula)   │ │ [▲ Errori]  │[📄 Moto p.]│[Σ] │ │
│    │                      │ └────────────────────────────────────────────┘ └───────────────────────────────┘ │
└────┴──────────────────────┴──────────────────────────────────────────────────────────────────────────────────┘
```

#### 1. Formulario «Cinematica» come Tabella Tipizzata (`.formulario`, Voce V-51)
* **Barra di Ricerca Algebrica del Formulario (`height: 44px`)**:
  * Campo di ricerca con icona `sigma` (`"Cerca per nome, simbolo o formula equivalente (es. v0^2 + 2*a*dx)…"`): mostra un chip attivo **`[✨ Match per equivalenza CAS: v² − v₀² = 2aΔx ≡ v² = v₀² + 2a(x − x₀)]`** in `--gold`, dimostrando la Feature Inedita #5 del README (`a^2+b^2` trova `b^2+a^2`).
  * Azioni a destra: `[+ Aggiungi formula]`, `[⇕ Espandi tutte le forme inverse (28)]`, `[📄 Condensa per l'esame]`.
* **Struttura a 5 Colonne Tipizzate (`DataTable` estesa con righe figlie espandibili)**:
  1. **`#` + Freccia Espansione (`44px`)**: indice tabulare + chevron `▸`/`▾` che apre le **Forme inverse generate dal CAS** (con contatore badge `3 inv.`).
  2. **`NOME & FORMULA` (`340px`)**: titolo della legge in `13.5px semibold fg` (con link `[↗]` se la formula è anche un oggetto `.eq` autonomo trascluso) + formula tipografata a `16.5px` con badge `[✓ CAS]`.
  3. **`VARIABILI & UNITÀ SI` (`240px`)**: griglia di pillole compatte `simbolo : unità` (`x, x₀ [m]`, `v₀ [m/s]`, `a [m/s²]`, `t [s]`). Al passaggio su un simbolo si illumina lo stesso simbolo in tutte le righe del formulario.
  4. **`VALIDITÀ / CONDIZIONI` (`210px`)**: vincoli fisici e matematici in `12.5px fg2` ($a = \text{cost.}$, $\vec{a} \parallel \vec{v}_0$, resistenza dell'aria nulla, $t > 0$).
  5. **`USATA IN & STUDIO` (`220px`)**: pillole cliccabili raggruppate per tipo (`[📄 2 note]`, `[⬡ 5 esercizi]`) che aprono un popover con l'elenco degli oggetti, più `ProgressRing` `28×28px` di padronanza della formula e bottone `[🎴]` per generare una flashcard «Isola variabile».
* **Righe Figlie — Forme Inverse dal CAS (`.inv-row`, `background: var(--raised)`, `border-left: 3px solid var(--gold)`)**:
  * Indentate di `32px`. Mostrano la variabile isolata in evidenza (es. **`a =`** $\frac{2(x - x_0 - v_0 t)}{t^2}$ e **`t =`** $\frac{-v_0 \pm \sqrt{v_0^2 + 2a(x - x_0)}}{a}$), la condizione aggiuntiva dedotta dal CAS ($t \neq 0$, $a \neq 0$) e il bottone `[⧉ Incorpora]`.

#### 2. Oggetto Vista (`.vista`, stile Obsidian Bases + Campi di Studio — Voce V-48)
* **Barra della Query (`QueryBar`, `height: 44px`, `background: var(--raised)`, `border-radius: var(--r-md)` `16px`)**:
  * Chip di filtro attivi: `[Materia: Fisica 1 ✕]`, `[Cartella: Cinematica, Oscillazioni ✕]`, `[Padronanza: < 85% ✕]`, `[+ Filtro]`.
  * Controlli a destra: `Ordina: [Prossimo ripasso ↑ ▾]` · `Raggruppa: [Fascia padronanza ▾]` · Commutatore `Segmented`: `[▤ Tabella]` · **`[▦ Schede]`** · **`[▥ Bacheca]`** · `[─●─ Linea del tempo]`.
* **Resa a Schede (`CardGrid`, 3 colonne da `~340px`, gap `14px`)**:
  * Ogni scheda (`.obj-card`, `border-radius: var(--r-lg)` `20px`, `background: var(--card-bg)`) ha in cima una **Miniatura Viva da `110px` di altezza** su fondo `--bg` disegnata dal motore:
    * Per `[📈] Traiettoria del proiettile`: il tracciato SVG reale della parabola.
    * Per `[⚛] Pendolo semplice`: il diagramma vettoriale dell'oscillatore a $L = 1{,}2\text{ m}$.
    * Per `[Σ] Equazione della traiettoria`: la formula centrata.
    * Per `[📄] Moto parabolico`: un estratto tipografato con i badge dei 3 oggetti incorporati.
  * Sotto la miniatura: chip del tipo `--k-*`, titolo `15px semibold`, tag `#cinematica`, e piede con **Anello di padronanza (`78%`)**, data **Prossimo ripasso (`Domani` / `In scadenza` in `--warn`)** e stato blocchi (`1 blocco sbiadito`).
* **Resa a Bacheca (`KanbanBoard`, 3 colonne affiancate da `350px`)**:
  * Colonne raggruppate per **Fascia di Padronanza** (un campo che né Obsidian né Notion possiedono):
    1. **`● Fragile / Da rivedere (< 50%) · 3`** (filetto superiore `--err`): contiene *Errori miei: Segni dell'accelerazione g* (`38%`), *Esercizio: Piano inclinato con attrito* (`42%`).
    2. **`● In consolidamento (50–79%) · 5`** (filetto `--gold`): contiene *Nota: Moto parabolico* (`78%`), *Simulazione: Pendolo semplice* (`65%`).
    3. **`● Solido per l'esame (≥ 80%) · 8`** (filetto `--ok`): contiene *Equazione della traiettoria* (`84%`), *Grafico: Traiettoria* (`91%`), *Formulario Cinematica* (`88%`).

#### Comportamento a `760 px` (Tavola 5)
* Nel Formulario, le colonne `VALIDITÀ` e `VARIABILI` si compattano in una seconda riga dentro la cella principale della formula così che non serva scorrimento orizzontale; la Vista a Schede passa da 3 a **2 colonne** (`348px` ciascuna); la Bacheca scorre orizzontalmente con snap per colonna o si impila per gruppo collassabile.

---

### Tavola 6 — Lavagna di Studio con Card Vive e Frecce Tipizzate (`lavagna.html`)

#### Griglia e Misure a `1440 px`
Oggetto `.lavagna.canvas` (JSON Canvas 1.0 esteso, voce V-55) aperto su `CanvasWorkspace`:
* **Albero a sinistra (`240px`)** (comprimibile a `0px` con `[◧]`) per trascinare qualsiasi oggetto del vault direttamente sulla lavagna.
* **Tela Spaziale (`1092×800px` con albero aperto, `1332×800px` a tutta larghezza)**: fondo `--desk` (`#090B10` scuro / `#DCE1EA` chiaro) con **griglia di punti discreta** (passo `24px`, raggio punto `1px`, colore `--line2`).

```
┌──────────────────────────────────────────────────────────────────────────────────────────────────────────────┐
│ [✨] Athena  [←][→]  Quaderno › Fisica 1 › Lavagna «Sintesi Moto del Proiettile»    [🔍 Ctrl K] [☀] [MR]    │ 46px
├────┬──────────────────────┬──────────────────────────────────────────────────────────────────────────────────┤
│Rail│ ALBERO (240px)       │ [◧] [↖ Selez.] [➕ Oggetto] [▭ Gruppo] [↗ Freccia ▾] │ [📐 Disponi per prereq.]  │ 46px
│64px│ (Trascina sulla      │                                                      │ [💬 Chiedi su selez. (3)] │
│    │  lavagna)            ├──────────────────────────────────────────────────────────────────────────────────┤
│    │ ▾ ● FISICA 1         │  ╭── GRUPPO 1: PREREQUISITI VETTORIALI ──────────╮                               │
│    │   ▾ 📁 Cinematica    │  │ ┌─ [📄 Nota] Scomposizione vettoriale ── [↗] ─┐│        richiede              │
│    │     [📄] Moto parab. │  │ │ vₓ = v₀ cos θ · vᵧ = v₀ sin θ − g t        │├───────────────────────┐       │
│    │     [📈] Traiettoria │  │ │ Padronanza: ● 92% · 2 blocchi              ││                       ▼       │
│    │     [Σ]  Eq. traiett.│  │ └────────────────────────────────────────────┘│  ┌─ [📄 Nota] Moto parabolico ┐│
│    │     [▭] Sintesi Lav.●│  ╰───────────────────────────────────────────────╯  │ #cinematica · ● 78%        ││
│    │                      │                                                     │ Il moto si scompone in un  ││
│    │                      │  ┌─ [Σ Equazione] Eq. della traiettoria ─── [↗] ─┐  │ moto uniforme lungo x e... ││
│    │                      │  │   y = x tan θ − g x² / (2 v₀² cos² θ)         │◄─┤ Incorpora: Traiett., Eq.   ││
│    │                      │  │   [✓ CAS] · 2 forme inverse · ● 84%           │  └─────────────┬──────────────┘│
│    │                      │  └──────────────────────┬────────────────────────┘                │incorpora      │
│    │                      │                         │ ✨ applica (CAS)                        ▼               │
│    │                      │                         ▼                           ┌─ [📈 Grafico] Traiettoria ─┐│
│    │                      │  ┌─ [⬡ Esercizio] Es. 4.2 Tiro del cannone [↗] ─┐  │ [Curva SVG viva: v₀=20,45°] ││
│    │                      │  │ Dati: v₀ = 50 m/s, θ = 30°, h = 40 m          │  │ Vertice H(20,4 ; 10,2 m)   ││
│    │                      │  │ [✓ Svolgimento verificato · 4 passi]          │◄─┤ v₀: 20 m/s ●━━─ θ: 45° ●━━─││
│    │                      │  └───────────────────────────────────────────────┘  └────────────────────────────┘│
│    │                      │                                          esempio-di ┘                             │
│    │                      │  ┌─ [⚛ Simulazione] Pendolo semplice (L=1,2m) ──┐   ┌─ Minimappa 136×88px ──────┐│
│    │                      │  │ [SVG Pendolo + ▶ Play inline · T = 2,198 s]  │   │ [■] [■]   75% [−][+][⊡]   ││
│    │                      │  └──────────────────────────────────────────────┘   └───────────────────────────┘│
└────┴──────────────────────┴──────────────────────────────────────────────────────────────────────────────────┘
```

1. **Barra Strumenti della Lavagna (`height: 46px`, `background: var(--card-bg)`, `border-radius: var(--r-lg)` `20px`)**:
   * Sinistra: toggle albero `[◧]`, strumenti `[↖ Seleziona (V)]`, `[➕ Inserisci oggetto dal vault (O)]`, `[▭ Nuovo gruppo (G)]`, `[↗ Connettore tipizzato ▾ (C)]` (con scelta della relazione predefinita: `richiede`, `applica`, `deriva-da`, `esempio-di`), `[📝 Nota adesiva]`.
   * Destra (**Feature Inedite #10 e #11 del README**):
     * Bottone **`[📐 Disponi per prerequisiti]`** (`height: 32px`, `background: var(--raised)`, icona `git-merge`): riordina automaticamente le card selezionate da sinistra a destra secondo il grafo dei prerequisiti (`NetMode::Layered`).
     * Bottone primario contestuale **`[💬 Chiedi al tutor sulla selezione (3)]`** (`height: 32px`, `background: var(--accent-soft)`, `color: var(--accent)`, `border: 1px solid var(--accent)`): invia al tutor il sottografo selezionato perché verifichi o proponga nuovi collegamenti con prova.
2. **Anatomia delle «Card Vive» sulla Lavagna (`BoardCard` = riferimento `Target`, mai copia morta)**:
   * Ogni card ha `border-radius: var(--r-lg)` (`20px`), `background: var(--surface)`, `border: 1px solid var(--line2)`, `border-top: 3px solid var(--k-<tipo>)`, `box-shadow: var(--sh-card)`.
   * **Card Selezionata** (es. *Moto parabolico* e *Traiettoria del proiettile*): contorno `2px solid var(--accent)`, `box-shadow: 0 0 0 4px var(--accent-soft), var(--sh-card)`, e 4 punti d'aggancio (`8×8px` sui lati N/S/E/O) per tirare nuove frecce tipizzate.
   * **Contenuto Vivo per Tipo**:
     * **Card Grafico (`320×230px`)**: renderizza l'SVG della parabola **e i 2 micro-slider vivi (`v₀`, `θ`) direttamente dentro la card** sulla lavagna.
     * **Card Equazione (`300×136px`)**: renderizza la formula tipografata + il badge `[✓ CAS]` + la prima forma inversa.
     * **Card Simulazione (`300×190px`)**: renderizza il pendolo con il bottone `[▶ Play]` e il periodo `T = 2,198 s` direttamente ispezionabili sulla lavagna.
     * **Card Nota / Esercizio (`290×156px`)**: mostra i blocchi chiave, l'anello di padronanza `78%` e il pulsante `[↗ Apri]` in angolo.
3. **Frecce Tipizzate tra le Card (`BoardEdge`)**:
   * Curva cubica ortogonale smussata nel colore `--r-*` della relazione (`--r-richiede` Corallo, `--r-incorpora` Glauco, `--r-applica` Oro tratteggiato `6 4` per i collegamenti calcolati dal CAS, `--r-esempio` Salvia punteggiato).
   * A metà freccia: **pillola etichetta relazione** (`height: 20px; padding: 0 8px; border-radius: 999px; background: var(--float); border: 1px solid var(--r-col); color: var(--r-col); font: 600 11px/1 var(--mono)`), es. `richiede`, `✨ applica (CAS)`, `esempio-di`.

#### Comportamento a `760 px` (Tavola 6)
* L'albero parte chiuso in cassetto; la barra superiore raggruppa gli strumenti di creazione in `[➕ Aggiungi ▾]` e mantiene visibili `[📐 Disponi]` e `[💬 Chiedi (3)]`; la minimappa in basso a destra si riduce a una barra compatta `[75% · ⊡ Adatta]`.

---

### Tavola 7 — Apri Veloce (Palette con Prefissi e Ricerca Formula) e Dialogo «Salva come…» (`palette-salva.html`)

Questa tavola documenta i due flussi trasversali di accesso e cattura nel vault (Voce V-47 e V-58). Nello stato principale mostra entrambe le modali affiancate o commutabili con ancore `#apri-veloce`, `#ricerca-formula` e `#salva-come`:

```
┌───────────────────────────────────────────────────────────┐  ┌──────────────────────────────────────────────┐
│ APRI VELOCE / PALETTE (Ctrl+K · width: 620px, float)      │  │ DIALOGO «SALVA COME OGGETTO…» (width: 480px) │
├───────────────────────────────────────────────────────────┤  ├──────────────────────────────────────────────┤
│ 🔍 [f: v0*t - 1/2*g*t^2█                        ] [Esc]   │  │ [⊞] Salva nel Quaderno                   [✕] │
│ Prefissi: [Tutti] [n: Note] [f: Formule●] [g: Graf.] [#] │  │     Dallo Studio · Grafico 2D calcolato      │
├──────────────────────────────────┬────────────────────────┤  ├──────────────────────────────────────────────┤
│ RISULTATI (4)                    │ ANTEPRIMA VIVA         │  │ TIPO DI OGGETTO (nativo bloccato su scena 2D)│
│ ● [Σ] Legge oraria y(t)          │ [Σ] Legge oraria y(t)  │  │ (● ⊞ Grafico) (○ ⬢ Simul.) (○ ◎ Equaz.) (○ 📄)│
│   ✨ Equivalente CAS a:          │ Fisica 1 › Cinematica  │  │ TITOLO DELL'OGGETTO                          │
│   y(t) = y₀ + v₀ᵧ t − ½ g t²     │ ┌────────────────────┐ │  │ [Traiettoria del proiettile (v₀ = 20 m/s)  ] │
│ ──────────────────────────────── │ │ y = y₀+v₀t − ½gt²  │ │  │ MATERIA               CARTELLA               │
│   [📋] Formulario «Cinematica»   │ └────────────────────┘ │  │ [● Fisica 1        ▾] [📁 Cinematica ▾] [+📁]│
│   Riga #1: x(t) = x₀ + v₀t + ½at²│ ✓ Verificata dal CAS   │  │ ┌─ Albero cartelle (Fisica 1) ─────────────┐ │
│ ──────────────────────────────── │ Usata in 5 oggetti     │  │ │ ▾ 📁 Cinematica (24)                   ✓ │ │
│   [Σ] Equazione della traiettoria│ Padronanza: ● 90%      │  │ │   📁 Moti piani (6)                      │ │
│   Deriva da y(t) eliminando t    │                        │  │ │ ▸ 📁 Dinamica (31)                       │ │
│ ────────────────────────────────┼────────────────────────┤  │ └──────────────────────────────────────────┘ │
│ ➕ Crea nuova equazione:          │ [↵ Apri]  [⧉ Incorpora]│  │ TAG ANNIDATI                                 │
│   «y = v₀ t − ½ g t²» (verifica) │ [Ctrl+↵ Apri a fianco] │  │ [#fisica/cinematica ✕] [#balistica ✕] [+Tag] │
├──────────────────────────────────┴────────────────────────┤  │ [✓] Incorpora subito nella nota aperta       │
│ [↑↓] Naviga · [↵] Apri · [Tab] Prefisso · [Alt+↵] Crea    │  │     («Moto parabolico», al cursore)          │
└───────────────────────────────────────────────────────────┘  │                        [Annulla] [Salva ↵]   │
                                                               └──────────────────────────────────────────────┘
```

#### 1. Apri Veloce (`QuickOpen` / Palette di Kosmos estesa — `width: 620px`, `max-height: 460px`, superficie `--float`, `--r-xl: 24px`)
* **Campo di Input (`height: 52px`, `padding: 0 16px`, `border-bottom: 1px solid var(--line)`)**:
  * Lente `20×20px` in `--accent` + badge prefisso attivo (es. pillola `f: Formule` in `--k-eq-soft` quando l'utente digita `f:`) + testo query in `16px Geist / Geist Mono`.
* **Striscia dei Prefissi Rapidi (`height: 34px`, `padding: 0 14px`, `background: var(--raised)`)**:
  * Pillole cliccabili: `Tutti (304)` · `n: Note (94)` · `f: Formule & Eq. (48)` · `g: Grafici (27)` · `s: Simulazioni (14)` · `e: Esercizi (66)` · `#: Tag (38)`.
* **Corpo Bipartito (`Lista risultati 360px` | `Anteprima viva 260px`)**:
  * **Ricerca per Equivalenza di Formula (Feature Inedita #5, V-58)**: quando la query è un'espressione matematica valida (es. `v0*t - 1/2*g*t^2` o `a^2 + b^2`), il motore CAS calcola la chiave canonica e mette in cima i risultati equivalenti con il badge **`[✨ Equivalente CAS]`** in `--gold`, anche se nel vault la formula è scritta come $y(t) = y_0 + v_{0y}t - \frac{1}{2}gt^2$ o $b^2 + a^2 = c^2$.
  * **Cattura Rapida dalla Palette («Crea se non esiste», Feature Inedita #12)**: l'ultima riga della lista è sempre un'azione generativa con bordo tratteggiato `--accent`:
    * **`[➕ Crea nuova equazione «y = v₀ t − ½ g t²» in Fisica 1 › Cinematica]`** (con anteprima immediata della formula letta e verificata dal motore).
  * **Colonna Anteprima a Destra (`260px`, fondo `--surface`)**: mostra la miniatura disegnata dal motore (SVG del grafico o formula tipografata), il percorso cartella, l'anello di padronanza e le 3 scorciatoie d'azione (`↵ Apri`, `Ctrl+↵ Incorpora nella nota aperta`, `Alt+↵ Mostra nel grafo`).

#### 2. Dialogo «Salva come oggetto…» (`SaveAsDialog` — `width: 480px`, `padding: 20px`, superficie `--float`, `--r-xl: 24px`)
Si apre quando lo studente clicca `[+ Quaderno]` su un grafico nello Studio, `[Salva come oggetto]` nel Banco Strumenti o nell'Area Grafica (`FASE-0.md` §1.B):
1. **Selettore Tipo di Oggetto (4 tile in griglia `4×1`, `height: 54px`)**:
   * Mostra il tipo nativo preselezionato (`[⊞ Grafico]`, `[⬢ Simulazione]`, `[◎ Equazione]`, `[📄 Nota]`). I tipi incompatibili col blocco sorgente sono disabilitati (`opacity: 0.4`, tooltip `"Una scena grafica 2D si salva come Grafico o dentro una Nota"`).
2. **Campo Titolo (`LabeledField`, `height: 40px`)**: precompilato col titolo generato dallo strumento (`"Traiettoria del proiettile (v₀ = 20 m/s)"`), accompagnato da una mini-anteprima `64×44px` dell'SVG a destra.
3. **Selettore Materia (`Select` con pallino `--s0..--s7`) + Selettore Cartella ad Albero Compatto (`height: 128px`, fondo `--raised`, `--r-md: 16px`)**:
   * Permette di scegliere la cartella con un clic nell'albero scorrevole o di crearne una sul posto col bottone **`[+ Nuova cartella]`** in linea.
4. **Campo Tag Annidati con Autocompletamento (`TagInput`)**:
   * Mostra i tag già assegnati come chip `#fisica/cinematica ✕` e, sotto il cursore che digita `#bal…`, un menu a tendina compatto con i tag esistenti (`#fisica/balistica (4)`, `#fisica/vettori (19)`) o `[+ Crea tag #fisica/balistica]`.
5. **Opzione Contestuale (`Checkbox`)**: `[✓] Incorpora subito nella nota aperta («Moto parabolico»)` + bottoni `[Annulla]` e **`[Salva nel quaderno ↵]`** (`.btn.pri`).

#### Comportamento a `760 px` (Tavola 7)
* La palette `QuickOpen` si adatta a `width: 700px` mantenendo l'anteprima a destra (`420px + 280px`), o sotto `640px` sposta la miniatura d'anteprima in una fascia inferiore di `96px` sopra la barra dei tasti. Il dialogo `Salva come…` (`480px`) resta centrato con `20px` di margine per lato.

---

### Tavola 8 — Stati del Vault e Vassoio «Da Sistemare» con la Salute del Vault (`stati-salute.html`)

La Tavola 8 raccoglie in un layout strutturato a **4 quadranti / stati completi** (ciascuno ispezionabile anche a pieno schermo via `#vuoto`, `#da-aggiornare`, `#cestino`, `#salute`) tutti gli stati critici e diagnostici richiesti da `README.md` §5.7, §7.3, §8 e `FASE-4.md` §2:

```
┌──────────────────────────────────────────────────────────────────────────────────────────────────────────────┐
│ [✨] Athena  [←][→]  Quaderno › Salute del Vault & Stati di Sistema               [🔍 Ctrl K] [🩺 7] [☀] [MR]│ 46px
├────┬───────────────────────────────────────────────────┬─────────────────────────────────────────────────────┤
│Rail│ 1. VASSOIO «DA SISTEMARE» · SALUTE VAULT (#salute)│ 2. OGGETTO «DA AGGIORNARE» & CICLI (#da-aggiornare) │
│64px│ Salute del quaderno: [● 94% Ottima] · 7 proposte  │ ┌─ BANNER V-21: OGGETTO DA VERSIONE PIÙ NUOVA ────┐ │
│    │ (Tutte 7│Fantasmi 2│Doppie 2│Orfani 1│Sbiaditi 2) │ │ [⚠] Formato più recente (sincronizzato da iPad) │ │
│    │ ───────────────────────────────────────────────── │ │ Questo oggetto usa un blocco «Dati» non ancora  │ │
│    │ [✨ FORMULA DOPPIA · Chiave CAS coincidente]      │ │ supportato qui. È in sola lettura protetta:     │ │
│    │  «y = x tanθ − gx²/(2v₀²cos²θ)» compare sia in    │ │ aggiorna Athena per modificarlo.   [Aggiorna…] │ │
│    │  [📄 Moto parabolico] sia in [Σ Eq. traiettoria]. │ └─────────────────────────────────────────────────┘ │
│    │  Proposta: sostituisci la copia con ![[Eq.traiet]]│ ┌─ SEGNAPOSTO INCORPORAMENTO: CICLO RILEVATO ─────┐ │
│    │                        [Ignora] [✓ Trascludi ora] │ │ [⛔] Ciclo di incorporamento bloccato            │ │
│    │ ───────────────────────────────────────────────── │ │ «Moto parabolico» incorpora «Cinematica 2D» che │ │
│    │ [◌ NODO FANTASMA · Citato in 3 oggetti]           │ │ a sua volta incorpora «Moto parabolico».        │ │
│    │  [[Resistenza dell'aria]] non esiste ancora.      │ │                   [Rimuovi blocco] [Apri nota]  │ │
│    │         [+ Crea come Nota] [+ Crea come Equazione]│ └─────────────────────────────────────────────────┘ │
│    ├───────────────────────────────────────────────────┼─────────────────────────────────────────────────────┤
│    │ 3. PRIMO AVVIO VUOTO DEL QUADERNO (#vuoto)        │ 4. CESTINO DEL VAULT (#cestino · DocMeta.trashed)   │
│    │            ┌──────────────────────┐               │ [🗑 Cestino (3 oggetti)]  "Nulla viene cancellato   │
│    │            │  [📓]  [📈]  [Σ]     │               │  definitivamente: puoi ripristinare in ogni momento"│
│    │            └──────────────────────┘               │ ─────────────────────────────────────────────────── │
│    │        Il tuo Quaderno è pronto                   │ • [📄] Appunti provvisori urti   Fisica 1 › Dinamica│
│    │   Organizza note, grafici, simulazioni e formule  │   Eliminato 2 ore fa            [↺ Ripristina]      │
│    │   in cartelle collegate da un grafo intelligente. │ • [📈] Test parabola errata      Fisica 1 › Cinemat.│
│    │   [+ Crea la prima nota] [📥 Importa da Obsidian] │   Eliminato ieri                [↺ Ripristina]      │
│    │   [✨ Genera dagli appunti nello Studio]          │ • [Σ]  Formula inversa bozza     Analisi 1 › Limiti │
│    │                                                   │   Eliminato il 18 nov           [↺ Ripristina]      │
└────┴───────────────────────────────────────────────────┴─────────────────────────────────────────────────────┘
```

#### Specifica dei 4 Stati della Tavola 8

1. **Vassoio «Da sistemare» — Salute del Vault (`HealthTray`, Voce V-53)**:
   * **Testata Diagnostica**: anello `ProgressRing` `52×52px` (`94%`, `--ok`) + 4 micro-contatori KPI (`2 Fantasmi`, `2 Formule doppie`, `1 Orfano`, `2 Sbiaditi`, `0 Disaccordi`) + filtro `Segmented`.
   * **5 Tipi di Schede Proposta (`HealthProposalCard`, regola 4 / D27: *l'agente/motore propone, lo studente accetta con un clic*)**:
     1. **Formula Doppia (stessa chiave canonica CAS in due oggetti)**: mostra il confronto fianco a fianco tra la formula scritta a mano dentro la nota *Moto parabolico* e l'oggetto autonomo `[Σ] Equazione della traiettoria`, il badge `[✓ Equivalenza CAS verificata]` e la CTA **`[✓ Sostituisci con incorporamento ![[…]]]`**.
     2. **Nodo Fantasma (`Unresolved [[Resistenza dell'aria]]`)**: elenca le 3 note che lo citano e offre due bottoni diretti: **`[+ Crea Nota in Fisica 1 › Dinamica]`** o **`[🔗 Collega a oggetto esistente…]`**.
     3. **Oggetto Orfano (nessun collegamento entrante né uscente)**: es. `[📈] Grafico oscillazione smorzata` creato 5 giorni fa; propone **`[🔗 Collega a «Pendolo semplice» (rel: caso-di)]`** (suggerito dal tutor con prova) o `[📁 Sposta in Oscillazioni]`.
     4. **Blocchi Sbiaditi (decadimento FSRS / non ripassati da > 21 giorni)**: es. `2 dimostrazioni in «Teorema di Gauss»` con barra di freschezza al `32%` in `--warn` e bottone **`[🎓 Ripassa ora (3 min)]`**.
     5. **Disaccordo Aperto (`rel = contraddice` o dubbio OCR non risolto)**: es. segno del potenziale elettrico tra appunti di lezione e *Mazzoldi p. 112*, con bottone `[⚖ Risolvi confronto]`.

2. **Oggetto «Da aggiornare» (V-21, Lettura Tollerante) e Segnaposto di Incorporamento Fallito (V-44)**:
   * **Stato «Da aggiornare» (`DocState::NeedsUpgrade`)**: quando la sync Hestia porta un `Doc` o un `Block` con una versione di schema futura o un JSON non deserializzabile, l'albero mostra un badge ambra `[⚠ Da aggiornare]` accanto all'oggetto. Aprendolo, compare un `Callout::warning` (`--warn`) in cima che spiega **esattamente il motivo del blocco di scrittura** (*«Sincronizzato da un'installazione più recente di Athena (schema v4). I dati originali sono intatti e protetti: le modifiche a questo oggetto sono bloccate finché non aggiorni l'app»*), mostrando sotto i blocchi leggibili in sola lettura e un segnaposto protetto per il blocco ignoto.
   * **3 Segnaposto d'Incorporamento (`EmbedPlaceholder`)**:
     * *Ciclo rilevato (`A  incorporata in B incorporata in A`)*: cornice `--err` tratteggiata con traccia della catena ciclica e bottone `[✕ Rimuovi questo incorporamento]`.
     * *Oggetto spostato nel Cestino o mancante*: cornice `--warn` tratteggiata con `[↺ Ripristina «Traiettoria» dal cestino]` o `[🔗 Scegli un altro oggetto]`.
     * *Parametro fuori dominio (`with_params` V-54, es. `L = -0,5 m` sul Pendolo)*: cornice `--err` sul blocco `Embed` con messaggio azionabile dal motore: `"Parametro L = −0,5 m non valido: la lunghezza del pendolo deve essere > 0 (intervallo [0,1 ; 10,0] m)"` e bottone `[↺ Ripristina L = 1,2 m]`.

3. **Primo Avvio Vuoto del Quaderno (`EmptyVaultState`)**:
   * Composizione sartoriale su `--surface` centrata (`max-width: 520px`): illustrazione geometrica SVG composta da 3 `IconTile::Lg` (`52×52px`) collegate da due archi tratteggiati in oro (`Nota` `--k-nota` → `Equazione` `--k-eq` → `Grafico` `--k-grafico`), titolo `heading` (`24px`) **«Il tuo Quaderno è pronto»**, descrizione `body` in `--fg2` e 3 card d'azione (`ActionTile`):
     1. **`[+ Crea la prima nota o equazione]`** (primaria).
     2. **`[📥 Importa un vault Obsidian (.md, [[wikilink]], .canvas)]`** (Feature Inedita #14, V-62).
     3. **`[✨ Genera automaticamente dalle tue fonti nello Studio]`**.

4. **Cestino (`TrashView`, `DocMeta.trashed = true`)**:
   * Intestazione rassicurante (`Callout::info` compatto: *«In Athena nulla viene cancellato in modo distruttivo. Gli oggetti nel cestino sono esclusi dal grafo e dalle viste ma conservano tutti i loro blocchi e collegamenti»*).
   * Barra di filtro per materia/tipo + lista di `ListRow` (`height: 48px`) con icona del tipo `--k-*`, titolo, percorso della cartella originaria (`Fisica 1 › Cinematica`), timestamp relativo (`Eliminato 2 ore fa`), bottone `[👁 Anteprima]` e bottone **`[↺ Ripristina]`** (che riporta l'oggetto nella sua cartella e riattiva i suoi archi nel grafo).

#### Comportamento a `760 px` (Tavola 8)
* I 4 quadranti della tavola dimostrativa si dispongono in una singola colonna verticale (`span 12`, larghezza `712px`); nel Vassoio «Da sistemare» i bottoni `[Ignora]` e `[✓ Trascludi ora]` si allineano a destra sotto il testo della proposta con altezza touch-friendly `38px`.

---

## 4. Componenti Chiave e Matrice dei 7 Stati Canonici *(Requisito 4)*

Ogni componente nuovo di Kosmos (`TreeView`, `NetGraph`) e di Athena Desktop (`EmbedFrame`, `FormulaRow`, `HealthProposalCard`, `QuickOpenPalette`) deve implementare tutti i **7 stati canonici**:

| Componente | 1. Riposo (`Default`) | 2. Passaggio (`Hover`) | 3. Focus Tastiera (`:focus-visible`) | 4. Attivo / Selezionato (`Active` / `Selected`) | 5. Disabilitato (`Disabled`) | 6. Caricamento (`Loading`) | 7. Vuoto / Errore (`Empty` / `Error`) |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **`TreeView` (Riga `28px`)** | Fondo trasparente su `--bg`, icona `15px` in `--k-<tipo>`, testo `13px fg2`, contatore `fg3`. | Fondo `--hover` (`#262E3E` / `#E6EAF2`), testo passa a `--fg`, compare pulsante rapido `[⋯]` o `[+]` a dx. | Anello interno `inset 0 0 0 2px var(--accent)`, `border-radius: 7px`. | Fondo `--accent-soft`, barra sx `2.5px solid var(--accent)`, testo `500 fg`. In drag-and-drop: linea orizzontale `--accent` `2px` con pallino tra righe, o bordo `2px solid var(--accent)` sulla cartella bersaglio. | `opacity: 0.45`, cursore `not-allowed` (es. cartella non destinazione valida durante uno spostamento). | `SkeletonRows::new(8)` con altezze `20px` e rientri sfalsati (`0, 14, 28, 14px`) che pulsano `0.4 ↔ 0.85`. | **Filtro senza esito**: `EmptyState` compatto a `240px` (`"Nessun oggetto per «…»"`, bottone `[Azzera filtro]`). |
| **`NetGraph` (Nodo & Arco)** | Sagoma `shape` piena in `--k-<tipo>`, bordo `1.5px var(--desk)`, archi a `opacity: 0.45`. | Nodo scala `+15%` di raggio con alone esterno `4px` `--k-<tipo>-soft`; **vicinato a 1 salto al `100%`**, resto del grafo a `opacity: 0.14`; dopo `400ms` apre `HoverCard` d'anteprima. | Quando si naviga il grafo con `Tab` / `Frecce`: anello esterno `2.5px solid var(--accent)` + `offset 3px` attorno al nodo focale. | Contorno `2.5px solid var(--fg)` + alone `--accent-soft` `6px`; in trascinamento (`pinned = true`) mostra spillo `📌` nell'angolo superiore destro del nodo. | Nodo escluso dal filtro legenda: `opacity: 0.10`, non interattivo (`pointer-events: none`). | Tela con reticolo concentrico tenue e badge centrale `[⟳ Calcolo disposizione stabile… 42 ms]`. | **Grafo senza nodi (o filtro troppo stretto)**: `EmptyState` al centro della tela con `[Ripristina tutti i filtri]`. |
| **`EmbedFrame` (Cornice `Place` / `Embed`)** | Fondo `--raised`, bordo `1px var(--line2)`, barra sx `3px solid var(--k-target)`, header `36px`. | Il bordo perimetrale passa a `color-mix(in srgb, var(--k-target) 45%, var(--line2))`, i bottoni `[✎ Parametri]` e `[↗ Apri originale]` passano a `opacity: 1`. | `outline: 2px solid var(--accent); outline-offset: 2px`. | Clic dentro il blocco: l'header mostra i controlli vivi (es. slider di `v₀` e `θ` o selettore forma inversa). | Oggetto sorgente in stato «Da aggiornare» (V-21): header ambra `[🔒 Sola lettura]`, modifica parametri disabilitata. | `Skeleton` rettangolare (`height: 180px` per grafico, `64px` per equazione) dentro la cornice con titolo già visibile nell'header. | **Ciclo / Mancante / Parametro invalido**: cornice tratteggiata `--err` o `--warn` con spiegazione esatta e bottone di riparazione. |
| **`FormulaRow` (Riga Formulario)** | Fondo `--surface`, bordo inf. `1px var(--line)`, formula `16.5px fg`, chip unità `--raised`. | Fondo `--hover`, compare a dx `[⧉ Incorpora]`, `[🎴 Carta]` e `[↗]`; simbolo sotto il mouse evidenziato in `--gold-soft`. | Outline `2px solid var(--accent)` sulla riga o sulla singola forma inversa espansa. | Riga espansa (`▾`): barra sx `3px solid var(--k-formulario)` e sotto-righe `.inv-row` visibili su fondo `--raised`. | Forma inversa non calcolabile in forma chiusa dal CAS: riga figlia in `--fg3` `"Nessuna forma chiusa elementare per θ"`. | Pillola `[⟳ Calcolo forme inverse CAS…]` con spinner `14px` `--accent`. | **Errore di parse formula**: riga con bordo sx `3px solid var(--err)`, token sottolineato e chip `[✨ Correggi]`. |

---

## 5. Usabilità, Flussi Principali, Scorciatoie e Accessibilità *(Requisito 6)*

### 5.1 I 4 Flussi Principali Senza Attrito
1. **Dallo Studio / Banco Strumenti → Oggetto del Vault → Incorporato in una Nota**:
   * Lo studente calcola la parabola nello Studio o nel Banco → clicca `[+ Quaderno]` sulla figura → si apre **«Salva come oggetto…»** (Tavola 7) già impostato su `Tipo: Grafico`, `Materia: Fisica 1`, `Cartella: Cinematica` con `[✓] Incorpora nella nota aperta` → preme `Invio` → l'oggetto `[📈] Traiettoria del proiettile` compare nell'albero, nella nota «Moto parabolico» e nel grafo.
2. **Dalla Prosa di una Nota → Estrazione di un Oggetto Atomico («Estrai come oggetto», README §4)**:
   * Lo studente scrive una formula dentro «Moto parabolico» → clicca `[⋯ › Estrai come oggetto Equazione]` → Athena crea il `Doc` autonomo `[Σ] Equazione della traiettoria` che punta allo stesso blocco `Formula` (`Op::Place`), senza alterare l'aspetto della nota, e il CAS indicizza subito i collegamenti calcolati verso gli esercizi che usano quella formula.
3. **Scoperta dei Collegamenti Calcolati e Risoluzione dei Fantasmi**:
   * Nel pannello destro `Collegamenti` (Tavola 1) o nel vassoio `Da sistemare` (Tavola 8), lo studente vede che *Es. 4.2 Cannone* è collegato automaticamente (`✨ Calcolato dal CAS`) all'equazione della traiettoria con la prova del Passo 3, e clicca `[+ Crea nota]` accanto al nodo fantasma `[[Resistenza dell'aria]]` per trasformarlo in un oggetto reale senza che nessun link si rompa (D63: link per ID).
4. **Esplorazione dal Grafo Globale → Grafo Locale → Studio Mirato**:
   * Nella Tavola 2 lo studente attiva lo strato **Padronanza**, individua nella costellazione *Fisica 1* un nodo della **Frontiera** o con padronanza `< 50%`, vi passa sopra per vedere la `HoverCard` con la miniatura viva, fa doppio clic per centrarlo nel **Grafo locale radiale** (Tavola 3) o preme `[🎴 Genera carte]` per ripassarlo subito.

### 5.2 Mappa Completa delle Scorciatoie da Tastiera

| Contesto | Scorciatoia | Azione Esatta |
| :--- | :--- | :--- |
| **Globale Vault** | `Ctrl+K` / `Ctrl+O` | Apre la palette **Apri veloce** (`QuickOpen`). Digitando `f:`, `g:`, `s:`, `n:`, `#` filtra per tipo o cerca per equivalenza di formula. |
| **Globale Vault** | `Alt+←` / `Alt+→` | Naviga indietro / avanti nella cronologia degli oggetti aperti (`NavHistory`). |
| **Globale Vault** | `Ctrl+\` / `Ctrl+Shift+\` | Mostra / nasconde l'Albero a sinistra (`240px`) o il Pannello Destro (`340px`). |
| **Globale Vault** | `Ctrl+G` / `Alt+G` | Passa al **Grafo globale** (`Ctrl+G`) o apre il **Grafo locale** dell'oggetto corrente (`Alt+G`). |
| **Albero (`TreeView`)** | `↑` `↓` `←` `→` | `↑`/`↓` scorre le righe; `→` espande la cartella (o scende al primo figlio); `←` chiude la cartella (o sale al padre). |
| **Albero (`TreeView`)** | `Invio` / `F2` / `Canc` | `Invio` apre l'oggetto; `F2` attiva la rinomina inline sicura (D63: aggiorna le etichette derivate ovunque); `Canc` sposta nel **Cestino** con toast `[Annulla]`. |
| **Albero (`TreeView`)** | `/` o digitazione diretta | Porta il fuoco al campo filtro dell'albero conservando visibili gli antenati dei risultati (`FASE-3.md` §1). |
| **Editor Nota** | `[[` / `![[` | `[[` apre l'autocompletamento di collegamento (con scelta relazione `{rel=…}` tramite `Tab`); `![[` apre l'autocompletamento di **incorporamento** (`Place`/`Embed`). |
| **Grafo & Lavagna** | `0` / `+` / `−` / `1..3` | `0` adatta l'intero grafo alla vista; `+`/`−` regola lo zoom; `1`, `2`, `3` imposta il **cursore di profondità** nel grafo locale radiale. |

### 5.3 Accessibilità (Tastiera, Screen Reader, Touch Target, Riduzione del Movimento)
* **Dimensioni di Tocco e Puntamento**:
  * Tutti i bottoni della barra strumenti, le schede del pannello destro, le voci di `QuickOpen`, le righe delle viste e i chip di filtro rispettano `min-height: 38px` con **area di hit espansa a `44×44px`** su schermi touch.
  * Nell'albero `TreeView`, le righe sono alte **`28px`** su desktop con mouse/tastiera (per garantire la densità da strumento di lavoro richiesta da `FASE-3.md` §1: ~24 voci visibili senza scorrere in `240px` di larghezza), ma passano automaticamente a **`38px` (hit target `44px`)** su input touch o nella modalità cassetto a `760px`.
* **Navigazione del Grafo senza Mouse (Screen Reader & Tastiera)**:
  * Il componente `NetGraph` espone una struttura semantica ad albero/lista adiacente per i lettori di schermo (`role="region"`, `aria-label="Grafo delle connessioni di Moto parabolico"`): premendo `Tab` dentro il grafo, il focus si posiziona sul nodo centrale e con le frecce `←`/`→` scorre i nodi dell'anello corrente, mentre `↑`/`↓` cambia anello di profondità, annunciando `"Equazione della traiettoria, tipo Equazione, padronanza 84%, collegata tramite incorpora"`.
* **Riduzione del Movimento (`prefers-reduced-motion: reduce` / `KOSMOS_REDUCED_MOTION=1` / `#fermo`)**:
  * L'assestamento fisico del grafo (`300` passi a freddo o `30` incrementali) viene calcolato interamente prima del primo paint, mostrando direttamente la disposizione finale ferma a `0ms`. Tutte le aperture di cassetti, popover e palette avvengono istantaneamente senza traslazioni spaziali.

---

## 6. Rischi di Resa in GPUI Linux e Cosa Evitare Tassativamente *(Requisiti 7, f)*

GPUI su Linux non dispone di shader CSS avanzati da browser. Ogni effetto nei mockup HTML di `docs/mockup/athena-vault/` deve usare **solo** primitive che hanno una traduzione 1:1 immediata in `gpui` / `kosmos`:

| Effetto Vietato (NON supportato in GPUI Linux) | Perché è un Rischio nel Vault / Grafo | Soluzione Geometrica Esatta (HTML Mockup & Porting GPUI) |
| :--- | :--- | :--- |
| **`backdrop-filter: blur()` / `filter: blur()`** | Usato spesso nei temi Obsidian per la palette `Ctrl+K`, la legenda sopra il grafo o i cassetti a `760px`. In GPUI produrrebbe un rettangolo trasparente illeggibile sopra gli archi del grafo. | Usare **superfici opache stratificate** (`--float` `#212836` nello scuro / `#FFFFFF` nel chiaro) con bordo perimetrale `1px solid var(--line2)`, filetto superiore `inset 0 1px 0 var(--hl)` e ombra `Elevation::Float` (`--sh-float`). Per il velo sotto i dialoghi/cassetti usare `--scrim` (`#090B108C` / `#DCE1EA8C`) piatto. |
| **`radial-gradient(...)` e `conic-gradient(...)`** | Usati di frequente per fare "aloni luminosi" dietro i gruppi di nodi nel grafo o per disegnare gli anelli di padronanza (`ring`) attorno ai nodi in CSS. | 1. **Per i gruppi Materia nel grafo**: usare un **rettangolo stondato (`border-radius: 28px`) a tinta piatta tenue** (`color-mix(in srgb, var(--s-materia) 4%, transparent)`) con bordo `1px solid` al `22%`.<br>2. **Per l'alone di un nodo selezionato/hover**: disegnare **2 cerchi concentrici a tinta piatta** con opacità decrescente (`r + 4px` al `22%`, `r + 8px` al `9%`).<br>3. **Per l'anello di padronanza (`NetNode.ring`)**: usare un `<circle>` SVG con `stroke-dasharray` e `stroke-dashoffset` (in GPUI: polilinea d'arco tramite `PathBuilder`, come `ProgressRing` in Kosmos). |
| **`filter: drop-shadow(...)` su nodi e archi SVG** | Rallenta drasticamente il frame rate sopra ~100 nodi e non esiste su `PathBuilder` in GPUI. | Staccare i nodi dagli archi sottostanti dando a ogni nodo un **bordo esterno solido `1.5px` o `2px` nel colore dello sfondo della tela (`var(--desk)` o `var(--bg)`)**. L'interruzione ottica attorno al nodo è più nitida di qualsiasi ombra sfocata e costa zero GPU. |
| **300 elementi DOM/GPUI con testo misurato a ogni fotogramma** | Nel grafo globale, misurare e disegnare 300 stringhe e 600 archi individuali a ogni pan/zoom farebbe sforare il budget D32 di `≤ 4 ms` per fotogramma (`FASE-3.md` §3). | 1. **Archi in batch per stile**: raggruppare i 600 archi in un unico tracciato (`<path d="M… L… M… L…">` / un solo `PathBuilder` per ciascuno dei 9 stili `--r-*`).<br>2. **Potatura delle etichette a monte**: calcolare la visibilità delle ≤ 35 etichette tramite il quadtree spaziale in `layout.rs` e istanziare elementi testuali **solo** per i nodi che superano il filtro LOD. |
| **Trasformazioni CSS 3D, `mix-blend-mode`, `text-shadow`** | Inesistenti in GPUI; falsano le tavole di fedeltà `scripts/fedelta.py`. | Usare esclusivamente `linear-gradient(180deg, …)` a 2 stop, bordi `1px` e contrasto cromatico diretto verificato in OKLCH. |

### Cosa Evitare Tassativamente nel Design del Vault (Anti-Pattern)
1. **Mai creare un grafo globale "a palla di pelo" (hairball)**: nella Tavola 2 i ~300 nodi devono essere visibilmente organizzati nelle **3 costellazioni di materia** (Fisica 1, Analisi 1, Geometria) con corridoi liberi fra i gruppi, 2–3 sottocartelle mostrate chiuse come **Super-Nodi** e non più di **~32 etichette testuali accese** nella vista d'insieme.
2. **Mai usare miniature finte o icone giganti al posto delle anteprime del motore**: nella `HoverCard` del grafo (Tavola 3), nelle schede della Vista (Tavola 5), sulle card della Lavagna (Tavola 6) e nell'anteprima di `QuickOpen` (Tavola 7), un Grafico mostra il **tracciato SVG vero della curva**, una Simulazione mostra il **diagramma fisico vero**, un'Equazione mostra la **formula tipografata vera**.
3. **Mai distinguere i due meccanismi interni d'incorporamento (`Op::Place` vs `BlockKind::Embed`) con due UI diverse**: per lo studente esiste **un solo verbo («Incorpora» `![[…]]`) e una sola cornice `.embed-frame`** coerente (Tavola 1).
4. **Mai mostrare azioni distruttive senza rete**: nessun bottone `"Elimina definitivamente"`. L'azione si chiama sempre **«Sposta nel cestino»**, e nel Cestino (Tavola 8) l'azione primaria è **«Ripristina nella cartella d'origine»**.
5. **Mai alterare il guscio approvato di `athena-v2`**: `.titlebar` di `46px`, `.rail` compatta di `64px` con le stesse icone Lucide, avatar `"MR"` `28×28px`, campo ricerca `264×32px` e blocco `:root` devono restare bit-per-bit compatibili con [`studio-v3.html`](docs/mockup/athena-v2/studio-v3.html).
