# Revisione di fedeltà: Banco degli strumenti (disequazione)

Data 2026-11-13, Kosmos v1.1.7 (campi in alto, `InspectorPlacement::Top`), ramo `wt/fed-banco` di Athena (P-06).
Mockup: `docs/mockup/athena-v2/banco.html#fermo` / `#fermo-chiaro`. Catture di scenario `ATHENA_DEV_DEMO=1 ATHENA_DEV_SCREEN=bench`.

## Tavole (% pixel diversi, soglia 0.2; prima → dopo)

| larghezza | scuro | chiaro |
|---|---|---|
| 1440 | 7.34 → 7.23 | 9.41 → 9.24 |
| 1024 | 6.04 → 6.01 | 8.07 → 8.06 |
| 760 | 6.46 → 6.28 | 7.91 → 7.79 |

La percentuale non vede i difetti corretti (retta e tabella tagliate, breadcrumb doppio): le differenze residue sono quelle di
contenuto (mockup con guida aperta, campi demo, legenda e chip nel grafico, formula grande). Conta di più la lettura delle tavole.

## Difetti trovati a schermo e corretti nell'app

- Retta reale larga 520 px fissi in un pannello di ~420: si vedeva la metà sinistra (manca il «2» e il tratto destro). Ora in frazioni.
- Tabella dei segni a celle di 64 px: la terza colonna di segni usciva dal pannello. Ora celle flessibili.
- Passaggi: titolo a 150 px e formula a fianco, tagliata a destra. Ora titolo sopra e formula sotto.
- Card dentro card nel «Risultato» (titolo «Insieme delle soluzioni» troncato): ora corpo piatto con solo «verificato».
- Tabella dei segni e passaggi spostati dal «Risultato» in un pannello «Passaggi» a parte, come il mockup.
- Breadcrumb ripetuto: la title bar mostrava «Strumenti», il banco ne aveva un altro sopra la barra. Ora la title bar mostra
  «Strumenti › Algebra › Disequazioni» (clic su «Strumenti» torna all'elenco) e il banco non ne ha.
- Sottotitolo della barra: troncato a metà frase («valore assolu…»). Ora è il sommario breve del catalogo.

## Revisione Antigravity (gemini-3.8-flash-high, Argon a quota 0) su 1440 scuro e chiaro, prima delle correzioni di Risultato/Passaggi

1. ALTA, Risultato sovraccarico e formula non in grande: **vero in parte**. Sovraccarico corretto (punto sopra); formula a 34 px con ∨ in
   accento e chip degli intervalli: **rimasto**, serve un tipo Display nel renderer delle formule (`screens/study/formula`), non fatto.
2. ALTA, «Considerazioni» sotto la piega: **vero in parte**. Con Risultato più corto ora è nella riga sotto; il mockup la mette sotto
   il Risultato accanto al Grafico (colonna a due righe): la griglia a 12 colonne di Kosmos non ha righe spanning, **rimasto** (K-23).
3. ALTA, titolo del grafico, legenda e chip dei punti di prova: **vero** (titolo è l'equazione, mancano legenda e chip, e il pulsante
   «Riadatta vista»). **Rimasto**: legenda e chip non sono prodotti dal motore per questa vista (D14: non si inventano); da decidere.
4. MEDIA, icona e sottotitolo: sottotitolo **corretto**; icona `<>` (chevrons-left-right) è nei metadati dello strumento in
   `crates/athena-agent/src/tools/engine/equazioni.rs:105`, fuori dal perimetro (mockup: sigma). **Rimasto**, riportato.
5. MEDIA, pillola «Algebra» a destra, vicino ai pulsanti, senza icona: **vero**, è di Kosmos (`workbench/bar.rs`), non toccato.
6. MEDIA, barra «Console» a piè di pagina assente nel mockup: **non verificato** sul mockup, è del Workbench (`render.rs`).

## Difetti attribuiti a Kosmos (proposta per K-23)

- `crates/kosmos/src/instruments/value_row.rs:214-217,226`: le righe Segmented/Select/Switch usano `title()` (corpo, fg2) invece di
  `LabeledField` come i campi di testo (r.189): «Notazione» ha tipografia diversa e niente ⓘ ed «esempio». Proposta: stessa
  intestazione di `LabeledField` per ogni tipo di riga.
- `crates/kosmos/src/modules/workbench/plan.rs:40-43` (`field_span`): con la guida aperta a lato la card dei campi scende sotto `bp_lg`
  (~770 px) e i campi vanno in una colonna sola, la pagina si allunga; il mockup tiene due colonne. Proposta: breakpoint sulla
  larghezza della card e soglia più bassa.
- `workbench/bar.rs`: la pillola di categoria sta a destra con i pulsanti invece che accanto al titolo (mockup).
- `workbench/panels.rs` (`grid`): nessuna riga spanning, quindi Risultato più corto del Grafico lascia vuoto nella card.
- `Panel` non ha uno slot per una pillola («Verificato») nell'intestazione: ora è nel corpo.

## Punti aperti della voce

- `matrice` / `integrale_multiplo` tagliati a 900 px, `simula` con `{modello}` senza params e cursori vicino al minimo: **non verificati** a
  schermo in questa sessione (contesto esaurito). Il canvas ha altezza fissa `CANVAS_H=440` in `result/mod.rs`, la pagina scorre.
- Retta numerica nel Risultato e pannello derivato omesso: confermato voluto. «Passaggi» per la disequazione: **c'è** (il motore li dà
  nel payload `insieme`, campo `passi`), la nota precedente era sbagliata.

## Limiti di metodo

`scatta.sh` può eseguire il binario di un altro ramo: `debug/athena-desktop` della target condivisa non viene riscritto se un altro
worktree ha compilato dopo. Catture fatte con una copia dello script (`/tmp/fb/scatta-mio.sh`) che esegue l'eseguibile dato da
`cargo build --message-format json`. Proposta: farlo in `scripts/scatta.sh` di Kosmos.

## Sessione 11 (P-11 + P-06, worktree p11-banco, commit 44607c33 + seguente)

Diff 1440/1024/760 scuro 7,66 / 6,42 / 6,91 %, chiaro 9,52 / 8,43 / 8,43 % (Kosmos v1.1.8). Revisione `agy-ui` sulla tavola 1440 scuro
(il modello di ripiego inventa: ogni punto verificato sulla cattura).

- ALTA «formula del Risultato non in grande»: **corretto**. `Formulas::view_sized` + `DISPLAY_EM` = 30 px, usata solo dalla formula principale
  dell'`insieme`. Resta la notazione che il motore dà (intervalli di default): la forma `x < −2 ∨ x > 2` e i chip degli intervalli del mockup
  non sono nel payload di default → **omesso per dato (D14)** (con Notazione «relazione» il motore la dà).
- ALTA «Considerazioni sotto il Risultato invece che accanto al Grafico»: **corretto** (1440). Grafico `row_span(2)` solo se ci sono le
  Considerazioni; Passaggi a tutta riga (erano 5/12). A 1024 e 760 i pannelli si impilano: il mockup a 1024 tiene Risultato e Considerazioni
  affiancati (6+6) e il Grafico sotto; con `Span` e ordine di inserimento non si ottiene (Grafico viene prima delle Considerazioni) → **aperto**.
- ALTA agy «guida chiusa»: nel mockup la guida è aperta di default a 1440; nell'app si apre col «?» (`ATHENA_DEV_GUIDE=1` solo in sviluppo).
  Non è un difetto della schermata ma una scelta di prodotto (aprire la guida di default?) → **aperto, decisione del proprietario**.
- ALTA agy «legenda e chip dei punti di prova»: **omesso per dato (D14)** (il motore non li dà), come già deciso.
- MEDIA agy «badge Verificato»: **corretto** (`Panel::badge`, tono Ok/Warn dal campo `verificato`), non più nel corpo.
- MEDIA agy icona `<>` dello strumento: nei metadati, la corregge un altro agente.
- MEDIA «Usa l'esempio», «Titolo del Grafico», «Considerazioni ripetitive», retta, console, rail/avatar: **inventati o non toccati**
  (strutture di Kosmos o dati del motore; il testo delle Considerazioni è del motore).
- Riga del suggerimento tagliata (matrice, integrale_multiplo, simula): causa = `Workbench::fields_top` ha `max_h(520)` fisso
  (render.rs:99) e l'area dei risultati è `flex_1 min_h_0`: con un ispettore lungo l'esito (es. «Calcolo non riuscito» con
  «Suggerimento: …») veniva schiacciato sotto la console. **Mitigato nell'app**: `BENCH_MIN_H` 520 → 760, la pagina scorre.
  Difetto di Kosmos: il tetto andrebbe in proporzione all'altezza disponibile.
- Ingranaggio: lettura fallita = messaggio + Riprova (tre stati), test `a_failed_calc_read_is_an_error_state_that_retry_clears`.
- Pillola di categoria: la libreria v1.1.8 la mette già accanto al titolo (`bar.rs:78`); la nota «a destra» della sessione 10 è superata.

## Sessione 12 (P-06, worktree rev-banco)

Tavole su athena 506ff2db / Kosmos v1.1.9, diff 1440/1024/760 scuro 7,66 / 6,64 / 7,18 %, chiaro 9,52 / 8,67 / 8,66 %. Un giro `agy-ui` (gemini-3.8-flash-high, Argon a quota 0 fino al 16/11: il modello inventa, ogni punto verificato sulla tavola 1440 scuro; letta anche la 1024 scuro, che mostra il Grafico). Guida confrontata solo a parole: non cambiata (decisione del proprietario).

| Punto | Esito |
|---|---|
| ALTA fasce del grafico a tutta altezza, retta y=0 piena, niente etichette f(x)/g(x), pallini sulle radici, vertice | **difetto di Kosmos** (`plot/chart`) e dati (D14: vertice e radici non sono nella scena del motore); non toccato |
| ALTA retta reale senza tacca dello 0 | **difetto di Kosmos** (`plot/number_line.rs`), il motore dà solo gli estremi -2 e 2 |
| ALTA titolo del Grafico = equazione, toolbar «Trascina…» + «Riadatta vista» | il titolo è il testo del motore, il resto è il canvas di Kosmos: **non toccato** |
| ALTA nota «Estremi esclusi…» sotto la retta, 4 Considerazioni (Dominio, Segno, Zeri, Vertice) invece di 2 | **omesso per dato (D14)**: il motore dà solo la soluzione e i punti di cambio segno |
| MEDIA icona del pannello Considerazioni | **corretto**: lampadina come nel mockup (`bench/panels.rs`) |
| MEDIA badge «verificato» minuscolo e senza scudo | **corretto in parte**: «Verificato» / «Non verificato» maiuscolo (`strings/tools.rs`); lo scudo è di `Panel::badge` (**proposta Kosmos**: icona opzionale) |
| MEDIA icona `<>` dello strumento | metadati (`equazioni.rs:105`), non toccato (regola 5) |
| MEDIA pulsanti della barra senza riquadro `.ib.sq`, «Usa l'esempio» sui campi facoltativi, icona prefisso del campo, pillola categoria | **difetti di Kosmos** (`workbench/bar.rs`, `labeled_field`); la pillola è già accanto al titolo |
| MEDIA etichetta «Retta reale» | **tenuta**: titola un grafico, il mockup non ha la retta nel Risultato con titolo ma non è un dato inventato |
| MEDIA «Considerazioni ripetitive», tiles senza tinta per tipo | **omesso per dato (D14)**: testo e tipo sono del motore |
| BASSA console a fondo pagina, padding in alto, luna/«Attività 2»/avatar nella title bar | guscio e Workbench (Kosmos / altro agente), non toccati |
| Grafico a 1024 | **corretto**: «Passaggi» stava prima del Grafico (Grafico dopo la tabella dei segni, fuori vista); ora `order_at(Base, 4)` lo mette dopo, come il mockup (Risultato + Considerazioni, poi Grafico). Non ricatturato (vedi sotto) |

Difetti e proposte per Kosmos: `Panel::badge` senza icona; `plot/number_line.rs` senza tacca dello 0; `plot/chart` senza campitura tra le curve, etichette e punti notevoli; `workbench/bar.rs` pulsanti ghost senza riquadro.
Non provato a schermo dopo le correzioni (ordine dei pannelli a 1024, lampadina, maiuscola): da collaudare.
