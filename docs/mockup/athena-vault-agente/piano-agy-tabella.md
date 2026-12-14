# Piano Estetico e Funzionale: Tavola «Tabella calcolata» del Vault di Athena

Questo documento definisce la direzione estetica, i design token, la grammatica visiva delle celle, il layout responsivo (1440 px e 760 px), i 7 stati operativi e il microcopy italiano per la nuova tavola **«Tabella calcolata»** del Quaderno di Athena (prima come mockup HTML in `docs/mockup/athena-vault/`, poi come componente GPUI in Kosmos/Athena).

Il progetto si innesta senza attriti sul linguaggio v2 già approvato in [formulario-viste.html](docs/mockup/athena-vault/formulario-viste.html), [quaderno.html](docs/mockup/athena-vault/quaderno.html), [studio-v3.html](docs/mockup/athena-v2/studio-v3.html) e sui token ufficiali di [athena.rs](crates/kosmos/src/presets/athena.rs).

---

## 1. Direzione Estetica e Filosofia del Prodotto

**Direzione: «Quaderno di laboratorio computazionale» (Computational Study Sheet).**
La Tabella calcolata di Athena non è un foglio elettronico da ufficio (niente griglie sconfinate `A..Z`, niente toolbar di formattazione estetica), ma uno **strumento scientifico tascabile incorporato nella nota**, a metà fra una tabella di laboratorio di Fisica e un blocco live di Mathematica/Maple.

**Perché questa direzione:**
1. **Doppia verità (Simbolo matematico + Valore fisico tipizzato):** uno studente di Fisica 1 o Analisi non ragiona per coordinate cieche (`=B1*COS(B2)`), ma per grandezze nominate (`v0 := 20 m/s`, `=v0*cos(theta)`). La cella deve quindi far convivere il **nome algebrico** (reso in serif matematico corsivo: $v_0, \theta, g, T, R$) e il **risultato numerico con unità SI** in `Geist Mono` tabulare (`14,142 m/s`), mantenendo l'indirizzo di griglia (`B7`) come coordinata strutturale discreta.
2. **Gerarchia tra ciò che scrive lo studente e ciò che genera il motore (CAS):** tutto ciò che è scritto dall'utente poggia su `--surface`; tutto ciò che è **generato o derivato dal CAS** (`=tabula(...)`, `=inverse(...)`, prove d'identità) espone la firma d'oro `--gold` (barra laterale `3 px` + sfondo `--raised` + connettore a gomito `.elb`, già validati in [formulario-viste.html](docs/mockup/athena-vault/formulario-viste.html#L274-L276)) e il sigillo verde `--ok` di verifica formale.
3. **Onestà epistemica (regola del motore):** i conti li fa il motore e ogni risultato dichiara se è **verificato** (esatto o numerico) o **non verificato**; un riferimento esterno non letto è esplicitamente **«— non disponibile»** o **«— oggetto mancante»**, mai `0` né cella muta; un ciclo evidenzia in rosso solo l'anello colpevole e mette «in attesa» la coda a valle.

---

## 2. Design Token, Contrasti WCAG AA, Tipografia e Movimento

Tutti gli effetti rispettano il vincolo stretto del renderer GPUI: solo **gradienti lineari a 180°**, bordi `1 px`, raggi concentrici e ombre a livelli (`--sh-card`, `--sh-float`, `--sh-win`). Nessun `backdrop-filter`, nessun gradiente radiale o conico.

### 2.1 Palette esistente e soli 2 token nuovi derivati

Non si introduce alcun nuovo colore primario: per distinguere i **precedenti** (le celle lette dalla formula selezionata) e i **dipendenti** (le celle che leggono la cella selezionata) senza collidere con `--accent` (selezione/focus) né con `--gold` (righe derivate CAS), si usano due tinte già presenti in `Palette::series` ([athena.rs](crates/kosmos/src/presets/athena.rs#L40)): `--s2` (ottanio/teal) e `--s5` (indaco/viola).

| Token CSS / Ruolo | Tema Scuro (`dark`) | Tema Chiaro (`light`) | Ruolo nella Tabella calcolata |
| :--- | :--- | :--- | :--- |
| `--desk` | `#090B10` | `#DCE1EA` | Sfondo esterno alla finestra `.win` |
| `--bg` | `#0E1117` | `#F5F7FA` | Sfondo finestra, barra formula `.fbar`, ispettore cella |
| `--surface` | `#151922` | `#FFFFFF` | Sfondo celle normali (valori scritti), corpo tabella |
| `--raised` | `#1C222E` | `#EEF1F6` | Intestazioni `A B C` e `#`, righe derivate `.inv` / `.drow`, chip |
| `--float` | `#212836` | `#FFFFFF` | Popover autocompletamento funzioni, tooltip errore |
| `--hover` / `--press` | `#262E3E` / `#2D3648` | `#E6EAF2` / `#DCE2ED` | Hover di riga/cella e pressione bottoni |
| `--line` / `--line2` | `#FFFFFF12` / `#FFFFFF22` | `#10182814` / `#10182824` | Griglia interna celle (`--line`) e cornice blocco/header (`--line2`) |
| `--fg` | `#EEF1F7` | `#111520` | Valori calcolati o scritti, simboli matematici, nomi grandezze |
| `--fg2` | `#A7AEBD` | `#4B5465` | Unità di misura SI (`m/s`, `m`, `s`), testo colonna Note, firme funzioni |
| `--fg3` | `#7E8698` | `#6B7384` | Coordinate `A..C` / `1..12`, simbolo `—` (non disp.), stato «in attesa» |
| `--accent` | `#86B8FF` | `#2F6BDB` | Cella selezionata/in modifica (`2 px`), glifo `=`, operatore `:=`, spinner |
| `--gold` | `#E2BC63` | `#A87A16` | Barra sinistra `3 px` righe derivate, badge `CAS` derivato, bottone «Correggi» |
| `--ok` | `#5DD6A2` | `#14935F` | Badge `✓ Verificato` (esatto/numerico), esito `vero` di `=verifica(...)` |
| `--warn` | `#F2B65A` | `#B9740B` | Stato «Non disponibile» (`=rif(...)` fallito), avvisi dimensionali non bloccanti |
| `--err` | `#FF8080` | `#D33A3A` | Errori `#RIF!`, `#CICLO!`, `#UNITÀ!`, `#NOME?`, sottolineatura token errato |
| `--k-formulario` | `#E2BC63` | `#966C10` | Tinta dell'oggetto Formulario e bordo sinistro del blocco Tabella calcolata |
| `--k-fantasma` | `#7E8698` | `#6B7384` | Riferimento a oggetto del vault eliminato («oggetto mancante») |
| **`--cell-prec`** *(nuovo, `= --s2`)* | `#6FD8C6` | `#0C7F6D` | **Cella precedente** (es. `B4`, `B6` quando `B7` è selezionata): bordo e badge |
| **`--cell-prec-soft`** *(nuovo)* | `color-mix(--s2 14%, transparent)` | `color-mix(--s2 11%, transparent)` | Sfondo cella precedente evidenziata e token corrispondente nella barra formula |
| **`--cell-dep`** *(nuovo, `= --s5`)* | `#A99BFF` | `#6350DF` | **Cella dipendente** (es. `B10`, `B11` che usano `B7`): traccia nell'ispettore |
| **`--cell-dep-soft`** *(nuovo)* | `color-mix(--s5 12%, transparent)` | `color-mix(--s5 10%, transparent)` | Sfondo pillola cella dipendente nell'ispettore e nel cono di ricalcolo |

### 2.2 Coppie Testo/Sfondo e Contrasto WCAG AA

| Coppia (Primo piano su Sfondo) | Scuro (Hex su Hex) | Ratio Scuro | Chiaro (Hex su Hex) | Ratio Chiaro | Esito WCAG |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Valore primario `--fg` su cella `--surface` | `#EEF1F7` su `#151922` | **14.3 : 1** | `#111520` su `#FFFFFF` | **18.1 : 1** | AAA |
| Unità SI / Note `--fg2` su cella `--surface` | `#A7AEBD` su `#151922` | **7.4 : 1** | `#4B5465` su `#FFFFFF` | **7.7 : 1** | AAA |
| Coordinate `--fg3` su header `--raised` | `#7E8698` su `#1C222E` | **4.6 : 1** | `#6B7384` su `#EEF1F6` | **4.5 : 1** | AA |
| Formula attiva `--accent` su `--bg` (barra formula) | `#86B8FF` su `#0E1117` | **9.6 : 1** | `#2F6BDB` su `#F5F7FA` | **4.9 : 1** | AA / AAA |
| Derivata CAS `--gold` su `--raised` | `#E2BC63` su `#1C222E` | **8.8 : 1** | `#A87A16` su `#EEF1F6` | **4.6 : 1** | AA / AAA |
| Verifica `--ok` su `--surface` (e chip soft 14%) | `#5DD6A2` su `#151922` | **9.7 : 1** | `#14935F` su `#FFFFFF` | **4.6 : 1** | AA / AAA |
|Precedente `--cell-prec` (`--s2`) su `--surface` | `#6FD8C6` su `#151922` | **10.2 : 1** | `#0C7F6D` su `#FFFFFF` | **5.0 : 1** | AA / AAA |
| Errore `--err` su `--surface` (e fondo 10% `--err`) | `#FF8080` su `#151922` | **7.1 : 1** | `#D33A3A` su `#FFFFFF` | **5.1 : 1** | AA |
| Non disponibile `--warn` su `--surface` | `#F2B65A` su `#151922` | **9.4 : 1** | `#B9740B` su `#FFFFFF` | **4.6 : 1** | AA / AAA |

### 2.3 Scala Tipografica

Tre famiglie complementari, ognuna con un compito semantico invariante:
1. **UI e Testo concettuale (`--font`):** `"Geist", ui-sans-serif, system-ui, sans-serif`
2. **Codice formula, numeri tabulari, coordinate e unità SI (`--mono`):** `"Geist Mono", ui-monospace, monospace` con `font-variant-numeric: tabular-nums` (`.tnum`) obbligatorio su ogni numero e coordinata.
3. **Simboli fisici ed equazioni rese (`--math` / `.math`):** `"STIX Two Math", "Cambria Math", "Latin Modern Math", Georgia, serif` (che nel porting GPUI corrisponde al motore nativo `athena-typeset`).

| Ruolo nel componente | Font e Peso | Taglia / Interlinea | Tracking | Uso specifico |
| :--- | :--- | :--- | :--- | :--- |
| **Header Colonne / Coordinate** | `Geist Mono` 600 | `11px / 16px` | `+0.04em` | Intestazioni `A`, `B`, `C`, numeri di riga `1..12`, chip indirizzo `B7` |
| **Nome Grandezza (Col. A)** | `Geist` 500 | `13.5px / 18px` | `-0.005em` | «Velocità iniziale», «Componente orizzontale», «Tempo di volo» |
| **Badge Nome Simbolo (`v₀ :=`)** | `.math` italic + `Geist Mono` 600 | `13.5px` (simbolo) / `10.5px` (`:=`) | `0` | Parte sinistra della cella B: `v₀ :=`, `θ :=`, `g :=`, `T :=`, `R :=` |
| **Valore Numerico Calcolato/Scritto** | `Geist Mono` 600 (formula) / 500 (input) | `13.5px / 18px` (`tnum`) | `0` | `20`, `14,142`, `2,883`, `40,775`, `72`, `vero` |
| **Unità di Misura SI** | `Geist Mono` 400 | `12px / 16px` | `0` | `m/s`, `deg`, `m/s²`, `s`, `m`, `km/h` (colore `--fg2`, staccato di `5px`) |
| **Espressione in Barra Formula / Editing** | `Geist Mono` 500 | `13px / 20px` | `0` | `=B4*T`, `=tabula(rif("o:eq-traiettoria"), x, 0, R, 6)` |
| **Riga Derivata (`tabula` / `inverse`)** | `Geist Mono` 400 (tabula) / `.math` `15px` (inverse) | `12.5px / 18px` | `0` | Punti `(x, y)` tabulati o forme inverse algebriche sotto la riga madre |
| **Sigla Errore (`#UNITÀ!`)** | `Geist Mono` 600 | `11.5px / 1` | `+0.02em` | Chip diagnostico dentro la cella in errore e nel riepilogo errori |

### 2.4 Spaziature, Raggi, Ombre e Motion

* **Spaziature (passo 4 px di Kosmos `Space`):**
  * Padding interno cella standard: `0 12px` (altezza riga `38 px`).
  * Padding interno riga derivata: `0 12px` (altezza riga `32 px`).
  * Gap interno cella B (tra badge `R :=`, valore `40,775 m` e spunta `✓`): `8px`.
* **Raggi concentrici (`Shape::inner`):**
  * Pannello documento `.pane`: `--r-xl` (`24 px`).
  * Contenitore blocco Tabella `.calc-block`: `--r-lg` (`20 px`).
  * Popover autocompletamento e card ispettore: `--r-md` (`16 px`).
  * Barra formula / Input inline / Bottoni piccoli: `--r-xs` (`9 px`).
  * Badge indirizzo `B7` e badge nome `R :=`: `6 px`.
* **Ombre:**
  * Blocco tabella: `inset 0 1px 0 var(--hl)` + bordo `1px solid var(--line2)`.
  * Popover autocompletamento funzioni: `inset 0 1px 0 var(--hl), var(--sh-float)`.
* **Motion:**
  * Selezione cella e highlight precedenti: `120ms cubic-bezier(.16, 1, .3, 1)` (`--d-fast`).
  * Apertura/chiusura righe derivate e ispettore cella: `220ms cubic-bezier(.16, 1, .3, 1)` (`--d-base`).
  * Rotazione spinner `.spin` (stato *in corso*): `900ms linear infinite` (disattivata con `#fermo` o `prefers-reduced-motion: reduce`).

---

## 3. Architettura, Layout e Anatomia (1440 px e 760 px)

### 3.1 Guscio e Navigazione della Tavola
Il guscio è **identico al pixel** a [formulario-viste.html](docs/mockup/athena-vault/formulario-viste.html#L416-L417):
* **Titlebar (`46 px`):** marchio Athena con gufo gradiente (`--accent` → `--gold`), pulsante cassetto albero `#tbtree` (visibile $\le 900\text{ px}$), frecce indietro/avanti, breadcrumb `Quaderno › Fisica 1 › Cinematica › Moto parabolico (Tabella calcolata)`, badge salute `7 da sistemare`, ricerca `264×32 px` (`Ctrl K`), switch tema scuro/chiaro, avatar `MR`.
* **Rail sinistra (`64 px`):** solo icone con `Quaderno` attivo (`aria-current="page"`) e pallino `--warn` su `Ripasso`.
* **Albero del vault (`240 px` a 1440 px, cassetto a 760 px):** mostra `Fisica 1 › Cinematica` espansa con `Moto parabolico` selezionata (nella Scheda 1) o `Formulario «Cinematica»` selezionato (nella Scheda 2).
* **Barra delle schede sopra `.pane` (`.maintabs`):** permette di commutare fra:
  1. **Nota «Moto parabolico» · Tabella «Lancio a 45°»** (con barra selettore rapido dei 6 stati della vista: `1. Pieno (B7)` · `2. In modifica (=con…)` · `3. Errori (4)` · `4. Non disponibile` · `5. In corso` · `6. Vuoto`).
  2. **Formulario calcolato «Cinematica»** (`7. Formulario calcolato`).

### 3.2 Decisione Architetturale: Barra Formula vs Editing Inline → Entrambi in sincrono

Un foglio di calcolo scientifico dentro una nota ha due esigenze opposte: **leggere risultati puliti in colonna** senza che il codice della formula rompa i numeri, e **scrivere formule complesse** con autocompletamento contestuale. La soluzione adotta **entrambi i componenti con una divisione netta dei compiti**:

```
┌──────────────────────────────────────────────────────────────────────────────────────────────────┐
│ [Icona Tabella] Lancio a 45° · 12 righe · 10 calcolate · ✓ 10 verificate CAS   [+ Riga] [Ispett.]│ ← Header Blocco (40px)
├──────────────────────────────────────────────────────────────────────────────────────────────────┤
│ [ B7 ] [ R := ]  fx  = B4 * T                  → 40,775 m  [✓ Verificato CAS]  [Dipendenze (4) ▾]│ ← Barra Formula (40px)
├────┬─────────────────────────┬───────────────────────────────┬───────────────────────────────────┤
│ #  │ A · GRANDEZZA           │ B · VALORE                    │ C · NOTE                          │ ← Header Griglia (28px)
├────┼─────────────────────────┼───────────────────────────────┼───────────────────────────────────┤
│ 1  │ Velocità iniziale       │ [v₀ :=]               20 m/s  │ Modulo al lancio                  │
│ ...│ ...                     │ ...                           │ ...                               │
│ 4  │ Componente orizzontale  │ =                 14,142 m/s ✓│ ◄ Evidenziata in --cell-prec (B4) │
│ 6  │ Tempo di volo           │ [T :=] =           2,883 s   ✓│ ◄ Evidenziata in --cell-prec (B6) │
│ 7  │ Gittata                 │ [R :=] =          40,775 m   ✓│ ◄ Cella attiva (anello 2px accent)│
└────┴─────────────────────────┴───────────────────────────────┴───────────────────────────────────┘
```

1. **In lettura (stato *Pieno*, cella `B7` selezionata):**
   * **Dentro la cella `B7`:** si vede il risultato formattato (`40,775 m`) con il badge del nome a sinistra (`R :=`), il micro-indicatore `=` che segnala che è una formula e la spunta `✓` (`--ok`).
   * **Nella Barra Formula (`.fbar`, sopra le intestazioni `A | B | C`):** si legge l'anatomia completa della cella selezionata:
     1. **Indirizzo (`[B7]`):** pillola `Geist Mono 600 11.5px`, fondo `--raised`, bordo `--line2`.
     2. **Nome simbolico (`[R :=]`):** pillola modificabile (clic per rinominare il simbolo esportato dalla cella).
     3. **Campo Espressione (`fx`):** `=B4*T` in `Geist Mono 13px`, dove `B4` e `T` sono colorati con la tinta `--cell-prec` (`#6FD8C6` scuro / `#0C7F6D` chiaro), identica al bordo che si accende attorno alle celle `B4` e `B6` nella griglia!
     4. **Anteprima risultato & Verifica (a destra nella barra formula):** `→ 40,775 m` + chip `.cas` `✓ Verificato · numerico` + pulsante `Ispettore (4)` che apre/chiude l'ispettore della cella.
2. **In modifica (stato *In modifica*, doppio clic o `Invio`/`F2` su `B9`):**
   * **Dentro la cella `B9`:** la cella passa in modalità input inline (`outline: 2px solid var(--accent)`, fondo `var(--bg)`), mostra il testo sorgente `=con|` col cursore e **ancora direttamente sotto il proprio bordo inferiore il popover di autocompletamento** (`width: 380px`). Così l'occhio dello studente non deve mai fare ping-pong fra la tabella e la cima del blocco.
   * **Nella Barra Formula:** il campo `fx` rispecchia in tempo reale i caratteri digitati (`=con|`) e mostra a destra l'anteprima live del risultato (`→ 72 km/h`) non appena l'espressione o il suggerimento attivo è valutabile. Se la formula è molto lunga (es. riga 11 `=tabula(...)`), la barra formula offre l'intera larghezza del blocco (`~650–900 px`) senza troncare nulla.

### 3.3 Dove sta l'Ispettore della Cella (Dipendenze, Verifica CAS, Dimensioni SI)

L'ispettore della cella selezionata (`B7 · R`) **appartiene al blocco Tabella**, non al pannello destro globale del vault (che resta dedicato a Chat / Backlink / Grafo della nota intera, oppure è assente nella vista a foglio pieno):
* **A 1440 px (Desktop ampio):** nel pannello `.pane` (larghezza netta `1080 px`), il contenitore della nota con tabella calcolata usa `max-width: 980px`. Il blocco `.calc-block` affianca alla griglia `A | B | C` (a sinistra, `flex: 1`, `~680 px`) una **colonna Ispettore Cella a destra (`width: 268 px`, sfondo `var(--bg)`, separata da `border-left: 1px solid var(--line2)`)**, attivabile col bottone `Ispettore` nella barra formula (aperto nello stato 1 *Pieno*).
* **Contenuto dell'Ispettore Cella (`268 px`):**
  1. **Testata Cella:** `B7` · Simbolo $\mathit{R}$ («Gittata») · Chip `✓ Verificato CAS`.
  2. **Analisi Dimensionale SI:** `[L] · Metro (m)` derivato da `[L·T⁻¹] (B4) × [T] (B6) = [L]`. Mostra `✓ Dimensioni coerenti`.
  3. **Forma Simbolica Espansa (Provenance CAS):**
     $$\mathit{R} = \mathit{v}_0 \cos\mathit{\theta} \cdot \frac{2 \mathit{v}_0 \sin\mathit{\theta}}{\mathit{g}} = \frac{40000}{981}\,\text{m}$$
  4. **Precedenti (Dipende da · 2 diretti):**
     * Pillola cliccabile `[B4]` `14,142 m/s` (`=v0*cos(theta)`) — bordo `--cell-prec`.
     * Pillola cliccabile `[B6 · T]` `2,883 s` (`=2*B5/g`) — bordo `--cell-prec` (con sotto-albero `← B5, B3·g`).
  5. **Dipendenti (Usata in · 2):**
     * Pillola cliccabile `[B10]` `=verifica(R = …) → vero` — bordo `--cell-dep`.
     * Pillola cliccabile `[B11]` `=tabula(…, 0, R, 6) → 6 righe` — bordo `--cell-dep`.

### 3.4 Misure Esatte della Griglia e Comportamento a 760 px

| Elemento | Misura a 1440 px | Misura a 760 px | Note costruttive |
| :--- | :--- | :--- | :--- |
| **Finestra `.win` / Guscio** | `1440 × 860 px` (rail `64px` + albero `240px`) | `760 × 860 px` (rail `64px`, albero in cassetto) | Identico a `formulario-viste.html` |
| **Larghezza utile `.pane`** | `1080 px` (blocco tabella `948 px`) | `640 px` (blocco tabella `608 px`) | Padding vista: `20px 22px` (1440) / `14px 12px` (760) |
| **Header Blocco + Barra Formula** | `40 px` + `40 px` | `38 px` + `auto` (2 righe: `36px + 30px`) | A 760 px la barra formula va su 2 righe: riga 1 `[B7][R:=] fx =B4*T`, riga 2 `→ 40,775 m [✓ CAS] [Dip: B4, T → B10, B11]` |
| **Ispettore Cella** | Colonna destra `268 px` dentro `.calc-block` | **Striscia a fisarmonica sotto `.fbar`** (`padding: 10px 12px`) | A 760 px non ruba mai larghezza orizzontale alle colonne `A | B | C` |
| **Colonna `#` (Indice riga)** | `42 px` fissa | `36 px` fissa | Numero `1..12` in `Geist Mono` + chevron su righe 11–12; connettore `.elb` sulle righe derivate |
| **Colonna `A · Grandezza`** | `minmax(175px, 1.1fr)` | `minmax(140px, 0.95fr)` | Testo in `Geist 500 13.5px` (`13px` a 760 px) |
| **Colonna `B · Valore`** | `minmax(240px, 1.45fr)` | `minmax(230px, 1.55fr)` | Sempre prioritaria: non tronca mai numeri, unità o sigle d'errore |
| **Colonna `C · Note`** | `minmax(180px, 1.05fr)` | **Sottoriga compatta sotto A+B** (`grid-column: 2 / 4`) | A 760 px ($\le 820\text{ px}$ container query `@container doc`), `C` scende come riga secondaria `12px --fg3` sotto `A` e `B`, evitando lo scroll orizzontale! |
| **Altezza righe** | Riga standard `38 px` · Riga derivata `32 px` | Riga standard `48 px` (con sottoriga C) · Derivata `32 px` | Target touch/clic $\ge 38\text{ px}$ su desktop, $\ge 44\text{ px}$ a 760 px |

---

## 4. Grammatica Visiva: Distinguere a Colpo d'Occhio i 7 Tipi di Cella/Riga

Ogni cella della colonna **B (Valore)** comunica la propria natura attraverso **4 segnali ortogonali** (sfondo, prefisso a sinistra, tipografia del valore a destra, sigillo a margine destro), senza mai dipendere dal solo colore:

| Tipo di cella / riga | 1. Sfondo e Bordo sinistro | 2. Prefisso sinistro (in cella B) | 3. Valore centrale/destro | 4. Sigillo destro (Stato CAS) |
| :--- | :--- | :--- | :--- | :--- |
| **A. Valore scritto** (`20 m/s`) | Sfondo `--surface`, bordo `1px --line` | *(nessuno, o badge nome `v₀ :=` se nominata)* | `20` in `Geist Mono 500 --fg` + `m/s` in `--fg2` | Pallino neutro o vuoto (è un input manuale) |
| **B. Nome assegnato** (`v0 :=`) | Badge `.cname` (`h: 20px`, raggio `5px`, fondo `--accent-soft`, bordo `--accent 28%`) | Simbolo in `.math` corsivo (`v₀`, `θ`, `g`, `T`, `R`) + `:=` in `Geist Mono --accent` | Seguito dal valore scritto o calcolato | Il nome è esportato nello scope della tabella |
| **C. Formula calcolata** (`=v0*cos(theta)`) | Sfondo `color-mix(--raised 45%, --surface)` | Glifo `=` in `Geist Mono 600 11.5px --accent` (subito dopo eventuale `T :=`) | `14,142` in `Geist Mono 600 --fg` + `m/s` in `--fg2` | Spunta `✓` (`--ok`) per numerico/esatto, o chip `non verif.` (`--fg3` tratteggiato) |
| **D. Riga derivata** (`tabula` / `inverse`) | Sfondo `--raised`, **barra sinistra `3px solid --gold`**, **nessun numero riga** (connettore `.elb` `↳`) | Etichetta parametro/variabile isolata (es. `x = 0,000 m` oppure `isola y(x)`) | Valore `y = 0,000 m` o formula inversa in `.math` serif corsivo | Chip `.cas.gold` `✨ CAS` sulla riga madre; sola lettura (lucchetto/no edit) |
| **E. Errore** (`#RIF!`, `#CICLO!`, `#UNITÀ!`, `#NOME?`) | Sfondo `color-mix(--err 10%, --surface)`, **barra sinistra `3px solid --err`** | Pillola `.err-pill` rossa: icona `triangle-alert` + sigla `#UNITÀ!` in `Geist Mono 600` | Microcopy spiegazione breve in `--fg` (`m/s + m/s²: dim. diverse`) | Bottone azione `.mb.gold` `✨ Correggi` o `.mb` `Vai a B6` |
| **F. Non disponibile / Mancante** (`=rif(...)`) | **Non disp.:** fondo `--warn 8%`, barra `3px --warn`<br>**Mancante:** bordo `1px dashed --k-fantasma`, barra `3px --k-fantasma` | Trattino lungo regolamentare `—` (`--fg3`) + pillola `non disponibile` (`--warn`) o `oggetto mancante` (`--k-fantasma`) | Motivo esplicito: `«Pendolo semplice»: L non letto` (mai `0`!) | Bottone `.mb` `↻ Riprova` (non disp.) o `Ricollega…` (mancante) |
| **G. In corso** (Ricalcolo cono) | Sfondo `--surface` con bordo `1px dashed color-mix(--accent 45%, transparent)` | Glifo `=` / nome `R :=` conservato | Valore precedente a `opacity: 0.42` (`40,775 m`) | Pillola `.spin-pill` con `.spin` `12px`: `calcolo…` o `in coda (B4)` |

---

## 5. Specifiche Complete dei 7 Stati della Tavola (Tutti Raggiungibili)

Ogni stato deve essere una vista raggiungibile tramite tab/selettore in testa alla tavola e tramite hash URL (`#pieno`, `#modifica`, `#errore`, `#non-disponibile`, `#in-corso`, `#vuoto`, `#formulario`) per le catture automatiche con `scripts/scatta.sh`.

### Stato 1 · `pieno` — Nota «Moto parabolico», Tabella «Lancio a 45°» con cella `B7` selezionata
La nota «Moto parabolico» mostra il titolo, i tag `#fisica/cinematica`, un breve paragrafo introduttivo e il blocco **Tabella calcolata «Lancio a 45°»** con l'Ispettore Cella aperto a destra (a 1440 px) o sotto la barra formula (a 760 px).

* **Barra Formula:** Indirizzo `[B7]` · Nome `[R :=]` · Formula `=B4*T` (con `B4` e `T` evidenziati in `--cell-prec`) · Risultato `→ 40,775 m` · Chip `✓ Verificato · numerico`.
* **Contenuto esatto delle 12 righe (e righe derivate espanse sotto la 11 e la 12):**

| # | Colonna A · Grandezza | Colonna B · Valore (visibile in cella) | Formula sorgente (in B) | Colonna C · Note | Stato visivo in Stato 1 |
| :-: | :--- | :--- | :--- | :--- | :--- |
| **1** | Velocità iniziale | `[v₀ :=]` **`20`** `m/s` | `v0 := 20 m/s` | Modulo al lancio | Input scritto con nome |
| **2** | Angolo di alzo | `[θ :=]` **`45`** `deg` | `theta := 45 deg` | Conversione auto in $\pi/4\text{ rad}$ | Input scritto con nome |
| **3** | Accelerazione di gravità | `[g :=]` **`9,81`** `m/s²` | `g := 9.81 m/s^2` | Costante locale | Input scritto con nome |
| **4** | Componente orizzontale | `=` **`14,142`** `m/s` `✓` | `=v0*cos(theta)` | $v_{0x} = 10\sqrt{2}\text{ m/s}$ | **Evidenziata `--cell-prec`** (bordo teal + badge `B4` per `B7`) |
| **5** | Componente verticale | `=` **`14,142`** `m/s` `✓` | `=v0*sin(theta)` | $v_{0y} = 10\sqrt{2}\text{ m/s}$ | Formula calcolata verificata |
| **6** | Tempo di volo | `[T :=] =` **`2,883`** `s` `✓` | `T := =2*B5/g` | Ritorno a quota $y = 0$ | **Evidenziata `--cell-prec`** (bordo teal + badge `T` per `B7`) |
| **7** | **Gittata** | `[R :=] =` **`40,775`** `m` `✓` | `R := =B4*T` | Impatto a terra ($y = 0$) | **Cella selezionata** (`outline: 2px solid var(--accent)`, fondo `--accent-soft`) |
| **8** | Quota massima | `=` **`10,194`** `m` `✓` | `=B5^2/(2*g)` | Vertice a $x = R/2 = 20,387\text{ m}$ | Formula calcolata verificata |
| **9** | Velocità iniziale in km/h | `=` **`72`** `km/h` `✓ esatto` | `=converti(v0, "km/h")` | Fattore esatto $\times 3,6$ | Formula conversione SI verificata |
| **10** | Verifica formula gittata | `=` **`✓ vero`** *(chip `--ok`)* | `=verifica(R = v0^2*sin(2*theta)/g)` | Identità trigonometrica $\sin 2\theta = 2\sin\theta\cos\theta$ | Chip verde `✓ vero · identità CAS` |
| **11** | `[▾]` Traiettoria campionata | `=tabula(…)` → **`6 punti (x, y)`** `[✨ CAS]` | `=tabula(rif("o:eq-traiettoria"), x, 0, R, 6)` | Da `o:eq-traiettoria` per $x \in [0, R]$ | Riga madre espansa (dipendente da `R` con puntino `--cell-dep`) |
| `↳` | *Righe derivate di 11 (griglia compatta a 6 punti su 2 colonne o 6 sottorighe `32px`, barra oro `3px --gold`, fondo `--raised`):* | $(x_0 = 0,000\text{ m} \rightarrow y = 0,000\text{ m})$ · $(x_1 = 8,155\text{ m} \rightarrow y = 6,524\text{ m})$ · $(x_2 = 16,310\text{ m} \rightarrow y = 9,786\text{ m})$ · $(x_3 = 24,465\text{ m} \rightarrow y = 9,786\text{ m})$ · $(x_4 = 32,620\text{ m} \rightarrow y = 6,524\text{ m})$ · $(x_5 = 40,775\text{ m} \rightarrow y = 0,000\text{ m})$ | *(sola lettura, nessun indirizzo A1)* | Simmetria parabolica attorno a $R/2$ | Righe derivate sola lettura |
| **12** | `[▾]` Forme inverse traiettoria | `=inverse(…)` → **`2 forme isolate`** `[✨ CAS]` | `=inverse(rif("o:eq-traiettoria"))` | Isolate rispetto a $g$ e $v_0$ | Riga madre espansa |
| `↳` | *Riga derivata 12.a (`32px`, barra `--gold`, `.elb`):* | Col A: `isola` $\mathit{g}$ | Col B (`.math`): $g = \dfrac{2 v_0^2 \cos^2\theta\,(x\tan\theta - y)}{x^2}$ | Col C: Condizione $x \neq 0$ · `[✨ CAS]` | Riga derivata algebrica sola lettura |
| `↳` | *Riga derivata 12.b (`32px`, barra `--gold`, `.elb`):* | Col A: `isola` $\mathit{v}_0$ | Col B (`.math`): $v_0 = \dfrac{x}{\cos\theta}\sqrt{\dfrac{g}{2(x\tan\theta - y)}}$ | Col C: Condizione $x\tan\theta > y$ · `[✨ CAS]` | Riga derivata algebrica sola lettura |

---

### Stato 2 · `in modifica` — Editing inline di `B9` con autocompletamento e anteprima live
Lo studente sta modificando la cella `B9` («Velocità iniziale in km/h»):
* **Cella `B9` in editing inline:** sfondo `var(--bg)`, anello `2px solid var(--accent)`, mostra in `Geist Mono 13px`: `=con` + cursore verticale `|` (`--accent`) + completamento fantasma `verti(v0, "km/h")` in `--fg3`.
* **Barra formula in sincrono:** mostra `[B9]` · `fx` `=con|verti(v0, "km/h")` · a destra pillola anteprima live: `Anteprima → 72 km/h` (`--ok`).
* **Popover di Autocompletamento (`.ac-pop`, ancorato sotto `B9`, `width: 396px`, sfondo `var(--float)`, bordo `var(--line2)`, ombra `var(--sh-float)`):**
  * **Lista candidati (parte superiore):**
    1. *(Selezionato, fondo `--accent-soft`, barra sinistra `2.5px --accent`)*: **`converti`** `(valore, "unità")` — *Converte una grandezza fisica in un'unità SI compatibile* · Badge alias a destra: `alias: convert` (`Geist Mono 11px --fg3`).
    2. *(Secondo candidato)*: **`conta`** `(intervallo)` — *Conta le celle numeriche o le righe derivate non vuote* · `alias: count`.
  * **Scheda di dettaglio della funzione selezionata `converti` (parte inferiore del popover, sfondo `var(--raised)`, raggio `10px`, padding `10px 12px`):**
    * **Firma:** `converti(grandezza: Unità, bersaglio: Testo) → Unità`
    * **Aiuto:** Verifica l'omogeneità dimensionale `[L·T⁻¹]` e applica il fattore esatto del motore SI.
    * **Esempio contestuale (con i simboli della tabella corrente):** `=converti(v0, "km/h")` → **`72 km/h`** (`✓ esatto`).
    * **Footer tasti:** `<kbd>Tab</kbd> Completa` · `<kbd>↑↓</kbd> Scegli` · `<kbd>Invio</kbd> Conferma` · `<kbd>Esc</kbd> Annulla`.

---

### Stato 3 · `errore` — Diagnostica chirurgica dei 4 tipi d'errore e distinzione ciclo vs coda
Mostra la stessa tabella «Lancio a 45°» durante una sessione di stesura in cui lo studente ha commesso i **4 errori tipici**.
* **Banner di Riepilogo nella Barra Formula / Header Tabella (`.err-bar`):**
  * Pillola rossa **`4 errori nella tabella`** (`1 riferimento · 1 ciclo (2 celle) · 1 unità · 1 nome`) + controlli di navigazione `[↑ Prec]` `[↓ Succ (1/4)]` + pulsante `Mostra solo righe con problemi`.
* **I 4 errori progettati nel dettaglio (con microcopy, suggerimento e azione):**

| Riga / Cella | Sigla Errore | Formula errata scritta | Microcopy in cella (Diagnosi + Suggerimento) | Azione inline in cella |
| :--- | :--- | :--- | :--- | :--- |
| **Riga 4 (`B4`)** | **`#RIF!`** | `=F1*cos(theta)` | **«`F1` è una cella vuota: per il simbolo forza scrivi `F_1` o `v0`»** | `[✨ Correggi in v0]` (oro) · `[Vai a F1]` |
| **Riga 5 (`B5`)** e **Riga 6 (`B6 · T`)** | **`#CICLO!`** *(solo sulle 2 celle dell'anello!)* | In `B5`: `=g*T/2`<br>In `B6`: `T := =2*B5/g` | In `B5`: **«Ciclo chiuso `B5 ↔ B6 (T)`: `B5` usa `T` che dipende da `B5`»**<br>In `B6`: **«Ciclo chiuso `B6 (T) ↔ B5`: spezza l'anello in una delle due celle»** | `[Vai a B6]` (in B5)<br>`[Ripristina =v0*sin(theta) in B5]` (in B6) |
| **Riga 7 (`B7 · R`)** e **Riga 11 (`B11`)** *(Dipendenti dal ciclo)* | **`⋯ in attesa di B6`** *(NON è un errore rosso!)* | `R := =B4*T` | Sfondo neutro `--surface`, bordo tratteggiato `--line2`, testo `--fg3`: **«In attesa di `B6 (T)` (bloccata da `#CICLO!`)»** | `[Vai a B6]` (neutro) |
| **Riga 8 (`B8`)** | **`#UNITÀ!`** | `=B5 + g` | **«`m/s + m/s²`: dimensioni incompatibili (`[L·T⁻¹]` vs `[L·T⁻²]`)»** | `[✨ Moltiplica g per T (g*T)]` |
| **Riga 10 (`B10`)** | **`#NOME?`** | `=semplfica(R - v0^2/g)` | **«Funzione `semplfica` sconosciuta · Forse intendevi `semplifica`?»** | `[✨ Correggi in semplifica]` |

---

### Stato 4 · `non disponibile` — Riferimenti esterni al Vault (`=rif(...)`): Non disponibile vs Mancante vs Propagazione
Per studiare l'urto tra il proiettile e un pendolo, la tabella legge parametri da altri oggetti del vault tramite `=rif("id-oggetto", "simbolo")`.
* **Regola ferrea:** mai mostrare `0`, `NaN` o cella vuota. Il carattere primario è sempre la lineetta lunga **`—`** in `--fg3` accompagnata dal badge di motivo.
* **Tre casi distinti visivamente nella tabella:**
  1. **Cella `B3` — Stato «Non disponibile» (ambra `--warn`):**
     * Formula: `L := =rif("o:pendolo-semplice", "L")`
     * Visualizzazione in cella B: `—` · Chip `--warn` **`non disponibile`** · Testo: *«Simulazione "Pendolo semplice" non ancora eseguita (parametro $L$ non in cache)»*.
     * Azioni inline: **`[↻ Riprova lettura]`** · `[↗ Apri Pendolo semplice]`.
  2. **Cella `B6` (dipendente da `B3`) — Stato «Propagazione di non disponibile» (`--fg3` neutro):**
     * Formula: `T_p := =2*pi*radice(L/g)`
     * Visualizzazione in cella B: `—` · Pillola tratteggiata `--fg3` **`in attesa di L (B3)`** · Testo: *«Dipende da `B3` (non disponibile)»*. Non suona un falso allarme rosso: dice esattamente quale monte è fermo.
  3. **Cella `B9` — Stato «Oggetto mancante» (grigio tratteggiato `--k-fantasma`):**
     * Formula: `=rif("o:tabella-attrito-aria", "c_d")`
     * Visualizzazione in cella B: `—` · Chip tratteggiato `--k-fantasma` con icona `circle-help` **`oggetto mancante`** · Testo: *«L'oggetto `o:tabella-attrito-aria` è stato spostato nel Cestino o eliminato»*.
     * Azioni inline: **`[Ricollega oggetto…]`** · `[Ripristina dal Cestino]`.

---

### Stato 5 · `in corso` — Ricalcolo del cono di dipendenze dopo una modifica
Lo studente ha appena cambiato `B1` da `v0 := 20 m/s` a **`v0 := 25 m/s`** e premuto `Invio`.
* **Cella modificata `B1`:** mostra un flash/bordo `--ok` (`v₀ := 25 m/s · appena aggiornata`).
* **Celle fuori dal cono (`B2 · θ`, `B3 · g`):** restano immobili e nitide (`45 deg`, `9,81 m/s²`), a dimostrare che il motore ricalcola **solo il cono di dipendenze** (DAG).
* **Livello 1 del cono (`B4`, `B5`, `B9` — in calcolo attivo sul thread CAS):**
  * Mostrano il vecchio valore attenuato (`14,142 m/s` a `opacity: 0.4`) + pillola `.spin-pill` (`--accent`) con rotellina `.spin`: **`calcolo CAS…`**.
* **Livello 2 del cono (`B6 · T`, `B7 · R`, `B8`, `B10` — in coda nel DAG):**
  * Mostrano il vecchio valore attenuato + badge compatto `⋯ in coda (B4, B5)`.
* **Righe derivate (`B11 · tabula` e `B12 · inverse`):**
  * La riga madre `11` mostra `.spin-pill` **`ricalcolo 6 righe derivate (0..R)…`**; le 6 sottorighe derivate restano visibili senza collassare (zero layout shift!) con opacità `0.45` e barra sinistra oro/accento finché i nuovi punti non sostituiscono i precedenti.

---

### Stato 6 · `vuoto` — Blocco Tabella nuovo appena inserito con `/tabella`
Quando lo studente inserisce un nuovo blocco Tabella nella nota, non vede una griglia muta e intimidatoria, ma una **tabella pronta a 3 colonne (`A Grandezza | B Valore | C Note`) e 3 righe vuote** con la cella `B1` focalizzata e una **Guida contestuale integrata (Onboarding Card)** subito sotto le 3 righe:
* **Placeholder fantasma nella riga 1 (non scritti, spariscono al primo tasto):**
  * `A1`: *es. Velocità iniziale*
  * `B1` (focalizzata): *es. `v0 := 20 m/s` oppure `=2*B1/g`*
  * `C1`: *es. Nota o condizione*
* **Fascia di benvenuto sotto la riga 3 (`.tbl-onboarding`, sfondo `var(--raised)`, bordo `1px dashed var(--line2)`, raggio `--r-md`, padding `14px 16px`):**
  * Titolo: **«Cosa puoi scrivere in una cella»** (3 schede affiancate con pulsante `[Prova]` che popola la cella):
    1. **Valore con unità SI e nome:** `v0 := 20 m/s`, `g := 9.81 m/s^2`, `theta := 45 deg`. Il motore verifica e converte le dimensioni automaticamente.
    2. **Formula o verifica CAS:** `=v0*cos(theta)`, `=converti(v0, "km/h")`, `=verifica(R = v0^2*sin(2*theta)/g)`. Puoi usare sia coordinate (`B1`) sia nomi (`v0`).
    3. **Generatori di righe derivate:** `=tabula(rif("o:eq"), x, 0, R, 6)` o `=inverse(rif("o:eq"))` generano righe di sola lettura aggiornate dal CAS.

---

### Stato 7 · `formulario calcolato` — Seconda Scheda: Formulario «Cinematica» calcolato
Commutando sulla scheda **Formulario «Cinematica»**, il design evolve la tabella statica di [formulario-viste.html](docs/mockup/athena-vault/formulario-viste.html#L245-L276) in una **tabella interamente governata da formule del motore** con colonne `A · Formula` | `B · Variabili` | `C · Forme inverse` | `D · Usata in`:

* **Intestazione barra formula (con cella `C3` selezionata, corrispondente all'Equazione della traiettoria):**
  * Indirizzo `[C3]` · Formula `=inverse(A3)` · Risultato `→ 2 righe derivate (g, v₀)` · Chip `✓ Verificato CAS · simbolico`.
* **Struttura di ogni riga madre (`1..6`: Legge oraria MUA, Relazione senza tempo, Equazione della traiettoria, Velocità MUA, Gittata, Quota massima):**
  * **Colonna `#` (`52 px`):** pulsante chevron `[▾]` + numero riga (`1`, `2`, `3`…) + contatore derivate (`4 inv.`, `2 inv.`).
  * **Colonna `A · Formula` (`minmax(250px, 1.5fr)`):** Nome formula (**Equazione della traiettoria**) + espressione simbolica in `.math` serif corsivo ($y = x\tan\theta - \frac{g x^2}{2 v_0^2 \cos^2\theta}$) + badge `.cas` `✓ CAS`. (Sorgente cella `A3`: `eq_traiettoria := y = x*tan(theta) - g*x^2/(2*v0^2*cos(theta)^2)`).
  * **Colonna `B · Variabili` (`minmax(195px, 1.05fr)`):** Cella calcolata con **`=variabili(A3)`** → rende automaticamente i chip `.vp` con simbolo e unità SI dedotta dal motore: `[x, y · m]`, `[v₀ · m/s]`, `[θ · rad]`, `[g · m/s²]` + piccolo indicatore `=` in angolo che mostra che i chip non sono scritti a mano ma estratti da `A3`.
  * **Colonna `C · Forme inverse` (`minmax(155px, 0.85fr)`):** Cella calcolata con **`=inverse(A3)`** → mostra il riepilogo calcolato `= 2 forme isolate (g, v₀)` + condizioni di esistenza `v₀ > 0 · θ ≠ ±π/2` e **genera sotto la riga madre le righe derivate `.inv`** (barra sinistra `3px --gold`, sfondo `--raised`, connettore `.elb`), una per ogni variabile isolata dal CAS con formula inversa, condizione ($x \neq 0$, $x\tan\theta > y$), bottone `Incorpora` e sigillo `✨ CAS`.
  * **Colonna `D · Usata in` (`210 px`):** Cella calcolata con **`=usata_in(A3)`** → interroga il grafo di Provenance del vault e rende i pill cliccabili `[2 note]` (`--k-nota`), `[4 esercizi]` (`--k-esercizio`) e l'anello SVG di padronanza (`84%` in `--ok`).

---

## 6. Usabilità, Flussi, Scorciatoie e Accessibilità

### 6.1 Flussi Principali e Scorciatoie da Tastiera
* **Navigazione in griglia:** Frecce `↑ ↓ ← →` spostano la selezione tra le celle `A1..C12`; `Tab` / `Shift+Tab` scorrono orizzontalmente; sulle righe derivate (`.drow` / `.inv`) le frecce `↑ ↓` permettono di ispezionare e copiare il valore (`Ctrl+C`), mentre un tentativo di digitazione mostra un discreto shake/hint nella barra formula: *«Riga derivata da B11: premi Invio per modificare la formula madre in B11»*.
* **Ingresso e uscita dall'editing:**
  * `Invio` o `F2` (o doppio clic) sulla cella selezionata → apre l'editing inline nella cella e sincronizza la barra formula.
  * Digitare `=` in una cella vuota → apre direttamente l'editing in modalità formula con autocompletamento attivo.
  * Durante l'editing di una formula (`=B4*`), cliccare su un'altra cella (es. `B6`) inserisce automaticamente il suo **nome simbolico** `T` (se la cella ha un nome `T :=`) oppure il suo **indirizzo** `B6`!
  * `Invio` conferma e scende alla riga sotto; `Shift+Invio` conferma e sale; `Esc` annulla e ripristina il valore precedente.
* **Espansione righe derivate e ispettore:**
  * `Alt+↓` / `Alt+↑` su una riga con `tabula` o `inverse` espande/comprime le righe derivate.
  * `Ctrl+I` apre/chiude l'Ispettore della cella selezionata.

### 6.2 Accessibilità (Tastiera, Screen Reader, Target Touch, Movimento Ridotto)
* **Ruoli ARIA e Screen Reader (e `kosmos::inspect` in GPUI):**
  * La tabella usa `role="grid"` con `aria-label="Tabella calcolata Lancio a 45°"`.
  * Ogni cella calcolata espone nella propria etichetta accessibile **sia il valore sia la formula e lo stato di verifica**, es.: `aria-label="B7, nome R, valore 40,775 metri, calcolato da formula =B4*T, verificato dal CAS"`.
  * Le righe derivate usano `aria-readonly="true"` e dichiarano la riga madre: `aria-label="Riga derivata 2 di 6 da B11: x = 8,155 metri, y = 6,524 metri, sola lettura"`.
  * Gli errori usano `aria-invalid="true"` e collegano il messaggio diagnostico tramite `aria-errormessage`.
* **Focus visibile e bersagli minimi:**
  * Ogni cella, bottone d'azione (`Correggi`, `Riprova`, `Incorpora`) e chevron ha focus ring esplicito `2px solid var(--accent)`.
  * Tutte le righe della tabella hanno altezza $\ge 38\text{ px}$ su desktop (compatibile con `--ctl-h: 38px` di Kosmos) e $\ge 44\text{ px}$ per le righe interattive a `760 px`.
* **Riduzione del movimento (`prefers-reduced-motion: reduce` / `KOSMOS_REDUCED_MOTION=1` / `#fermo`):**
  * Tutte le transizioni di apertura righe derivate, popover e lo spinner `.spin` dello stato *In corso* si fermano istantaneamente (nello stato *In corso* con `#fermo`, lo spinner mostra un'icona statica `refresh-cw` in `--accent` così le catture `scatta.sh` e `regressione.sh` sono 100% deterministiche al pixel).

---

## 7. Microcopy Italiano Ufficiale (Errori, Stati, Suggerimenti)

Tutti i testi rispettano la regola di `src/labels.rs` (italiano preciso, tecnico ma mai criptico, orientato all'azione):

* **Barra Formula e Verifica CAS:**
  * `✓ Verificato · esatto` *(per identità algebriche e fattori razionali esatti)*
  * `✓ Verificato · numerico` *(per valutazioni in virgola mobile con unità SI)*
  * `Non verificato` *(con tooltip: «Il motore non ha potuto dimostrare l'equivalenza simbolica»)*
  * `Riga derivata da B11 (sola lettura) · Modifica la formula in B11`
* **Errori (`#...`):**
  * `#RIF!` → **«`F1` è una cella vuota: per il simbolo scrivi `F_1` o usa `v0`»** · Azione: `Correggi in v0`
  * `#CICLO!` → **«Ciclo chiuso `B5 ↔ B6 (T)`: le due celle dipendono l'una dall'altra»** · Azione: `Vai a B6`
  * *Dipendente da ciclo* → **«In attesa di `B6 (T)`»** *(in `--fg3`, senza sigla `#` rossa)*
  * `#UNITÀ!` → **«`m/s + m/s²`: dimensioni diverse (`[L·T⁻¹]` e `[L·T⁻²]`)»** · Azione: `Correggi`
  * `#NOME?` → **«`semplfica`: funzione o simbolo sconosciuto · Forse `semplifica`?»** · Azione: `Correggi in semplifica`
  * *Riepilogo errori* → **`4 errori nella tabella`** · `1 riferimento · 1 ciclo · 1 unità · 1 nome`
* **Riferimenti esterni (`=rif(...)`):**
  * *Non disponibile* → **`— non disponibile`** · *«"Pendolo semplice": parametro `L` non potuto leggere»* · Azione: `Riprova`
  * *Mancante* → **`— oggetto mancante`** · *«L'oggetto `o:tabella-attrito-aria` non esiste più nel vault»* · Azione: `Ricollega…`
  * *Propagato a valle* → **`— in attesa di B3 (non disp.)`**

---

## 8. Cosa Evitare (Anti-Pattern Espliciti)

1. **Evitare l'effetto «Clone di Excel»:** niente barre degli strumenti con scelte di font, allineamento testo, bordi cella o secchielli colore; niente colonne vuote `D, E, F, G…` a destra della tabella. La tabella ha esattamente le colonne semantiche che servono al problema (`Grandezza | Valore | Note` oppure `Formula | Variabili | Forme inverse | Usata in`).
2. **Evitare di mostrare il codice grezzo della formula al posto del valore nelle celle in lettura:** se la colonna `B` mostrasse `=v0*cos(theta)` invece di `14,142 m/s`, la tabella perderebbe la sua funzione di quadro quantitativo del fenomeno fisico. Il codice vive nella Barra Formula (e nella cella solo quando è in stato *In modifica*).
3. **Evitare il rosso `#CICLO!` a cascata sull'intera tabella:** se un ciclo tra `B5` e `B6` colorasse di rosso anche `B7`, `B8`, `B10` e `B11`, lo studente non capirebbe dove si trova l'anello da spezzare. Solo i nodi del ciclo sono rossi; i nodi a valle sono grigi tratteggiati (`⋯ in attesa di B6`).
4. **Evitare `0`, `0,000` o cella vuota quando `=rif(...)` fallisce:** uno zero silenzioso in una tabella di fisica falsifica tutte le formule a valle senza che lo studente se ne accorga. Usare sempre `— non disponibile` (`--warn`) o `— oggetto mancante` (`--k-fantasma`) e arrestare la valutazione del ramo dipendente in stato `in attesa`.
5. **Evitare coordinate di cella (`A13`, `A14`…) sulle righe derivate:** le righe generate da `=tabula(...)` e `=inverse(...)` sono figlie dinamiche della formula madre; dare loro un numero di riga sposterebbe gli indirizzi delle righe successive a ogni cambio del parametro `N` di `tabula`. Usare sempre il connettore `.elb` (`↳`) e la barra laterale `3 px solid var(--gold)`.
6. **Evitare effetti non supportati da GPUI:** nessun `backdrop-filter: blur()` sul popover di autocompletamento, nessuna animazione CSS necessaria per leggere i dati, nessun colore hex cablato fuori dalle variabili del tema.
