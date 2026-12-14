# Revisione della tavola tastiera (T-03)

Fonte: sezione «Tavola tastiera» di `REVISIONE-agy-grezza.md` (17 punti), più due verifiche richieste: tasti disabilitati in profilo «motore» contro `handoff/grafici/SINTASSI.md` §«Non accettato dal parser», e comandi della scheda `cmd` contro `crates/athena-scene/src/dsl/aliases.rs`. Generatore: `gen/tastiera.py`; catture rifatte con gli stessi nomi in `catture/`.

Esito: **C** corretto, **N** non accolto (motivo), **P** decisione del proprietario.

| Punto | Gravità | Esito |
|---|---|---|
| 1. Operatori di confronto spariti a 760 px (Pad B nascosto) | ALTA | C: Pad B resta a due colonne, gap fra i pad 6 px, `<` `>` `≤` `≥` sempre visibili (cattura banco 760) |
| 2. Banco senza barra v2 né «Esegui» | ALTA | C: `.wbar` copiata da `banco.html` (indietro, tile, titolo, badge Algebra, `?`, impostazioni, «Esegui Ctrl ↵»). Chiamata `.wbar` perché `.bar` in v2 è la barra di avanzamento. La card Soluzione piena resta (N, vedi sotto) |
| 2b. Soluzione già compilata a riposo | parte di 2 | N: lo stato `banco` è dopo «Esegui»; lo stato a riposo è `errore`, dove la card mostra «—» in `fg3` |
| 3. Limite superiore dell'integrale tagliato nel composer | ALTA | C: `.medit` con padding 6 px, `.cmp` alto 68 px quando ha una formula, `.lim` con più aria. Visibili 0 e 1 |
| 4. Tasto «apice e pedice» uguale all'apice | ALTA | C: `.m-scripts` con slot apice sopra e pedice sotto |
| 5. A 760 px la card Soluzione sparisce sotto il dock | ALTA | C in parte: sotto 640 px Variabile e Intervallo stanno affiancati (5/7), i suggerimenti dei campi 2-4 si nascondono, e la Soluzione resta sopra il dock. N sul dock collassato a barra: il README §E vuole il dock aperto dal tasto tastiera e fisso finché non si chiude |
| 6. Controlli di vista assenti nella barra dell'area a 1280 | MEDIA | C: Griglia, Assi, 1:1, Adatta e «Esporta» come in `area.html`. `⋯` solo sotto 860 px |
| 7. Algebra senza «+»; spunta verde con slot vuoto | MEDIA | C: `+` nell'header, riga «Aggiungi un oggetto» tratteggiata, spunta tolta e badge neutro «Campo 2/2». La riga attiva ora è `B = estremo(f, ▢)` (la vecchia `interseca(f, ▢)` non era una firma valida) |
| 8. Composer e dock di larghezza diversa dal dialogo | MEDIA | C: entrambi `max-width:720px`, la stessa colonna di `.dw`. Non 760 px come proposto, per allinearli davvero a `.dw` |
| 9. Template matrice e vettore illeggibili | MEDIA | C: sui tasti micro-punti pieni 4×4 px. Gli slot veri compaiono nell'editor dopo l'inserimento |
| 10. Anteprima d'errore tronca | MEDIA | C: `x^▢ − 4 > 0` intero, in rosso solo lo slot mancante. Corretto anche un `.err{display:flex}` globale che spezzava lo slot su più righe |
| 11. Freccia «›» isolata nelle schede | MEDIA | C: nascosta oltre 720 px di dock, resta dove le schede scorrono |
| 12. Notazione delle coordinate, etichette degli zeri | BASSA | N: il `;` con decimali in virgola è la convenzione italiana scelta in tutte le tavole. Le etichette degli zeri sono rinviate al porting |
| 13. Contrasto dei tasti disabilitati in chiaro | BASSA | C: bordo pieno attenuato, `opacity .4` |
| 14. Parentesi lontane dalle cifre | BASSA | N: la griglia 4+2+4 è simmetrica con `Invio` a destra. Spostarle rompe la scheda; è una prova d'uso per il collaudo |
| 15. «Campo succ.» | BASSA | C: «Avanti» con tooltip «Passa al segnaposto successivo (Tab)». Non ho aggiunto il glifo ⇥ perché l'icona c'è già |
| 16. Etichette `f(x)` e `t` sovrapposte | BASSA | C: `f(x)` sul ramo sinistro, a destra solo `t : y = 9x − 16` |
| 17. `transform: scale()` sul tasto premuto | BASSA | C: tolto (GPUI non lo rende). Il riscontro è superficie `--press`, bordo accento e ombra interna |

## Tasti disabilitati in profilo «motore» (campo Disequazioni)

Non più scelti a mano: la tabella `DIS_MOTORE` in `gen/tastiera.py` riporta la ragione di SINTASSI.md nel tooltip di ogni tasto.

- Disabilitati: `∞`; `=` `≠` `≈` (una relazione non è un'espressione); tutta la scheda `∈ ⇒` tranne `< > ≤ ≥` e `ℕ ℤ ℚ ℝ ℂ`; `ceil`, `mod`, `gcd` (assenti da `FUNC_NAMES`); `∇ ∮ ∬ ∂`; i quattro `lim` (il parser non ha nodo limite); `f′` `f″`; `dx` `dt` (si leggono d·x); `v⃗` e `‖v‖`; unità di più lettere (`kg Pa Hz mol cd rad kg/m³`), `°`, `°C`.
- Restano attivi, perché accettati: pedice `x_▢`, `ⁿ√` (inserisce `^(1/▢)`), `i` (un simbolo), `floor`, `!`, `max`, `min`, `sgn`, i template `Derivative`, `Integral`, `Sum`, `Product`, `Matrix(Vector(…))`.
- `< > ≤ ≥` sono attivi solo qui: il parser li rifiuta fuori da `piecewise`, ma lo strumento Disequazioni separa la relazione prima (`ineq.rs`). In un campo di espressione pura andrebbero disabilitati. Il profilo è per campo, non per strumento.

## Scheda `cmd`

Rifatta con le firme di `aliases.rs`: `interseca_vicino(f, g, x0)`, `zero(f, x0)`, `estremo(f, x0)`, `punto_su(f, x)`, `tangente(f, x0|P)`, `derivata(f)`, `slider(min, max, passo)`, `punto(x, y)`, `retta(A, B)`, `cerchio(centro, raggio)`. Aggiunti `segmento` e `interseca(oggetto, oggetto, indice)`, che esistono nella DSL. Tolti `integrale` e `asintoto`: `rg` non li trova in `aliases.rs`. Ogni tasto ha la firma nel tooltip.

## Dubbi per il proprietario

Il dock collassato a barra a 760 px (punto 5) è rinviato al collaudo in app. Il profilo `<` `>` per campo, descritto sopra, va deciso in T-06/T-07.
