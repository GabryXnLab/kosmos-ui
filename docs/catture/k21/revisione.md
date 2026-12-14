# K-21: revisione e chiusura

Catture pulite del 2026-11-13 (binario di `main` copiato in /tmp, `galleria` a 1280 px salvo dove indicato), nomi in questa cartella.
Revisione: `agy-ui revisione` con **gemini-3.8-flash-high** (`--rapido`): la quota del modello di default (Gemini 4 Argon) è a 0 % fino al 16/11
20:21. 4 chiamate (grafici; settimana/calendario col mockup `calendario.html`; campi/launcher con `strumenti.html`; elementi/banco con `banco.html`),
una per gruppo, 1 giro. Il modello leggero ha detto anche cose false (es. «mese della tessera in fg3», «Fisica 1 invade Martedì»): ogni punto
è stato controllato sulla cattura o misurato in pixel prima di accettarlo. Da rifare con Argon dopo il reset, se si vuole il secondo parere.

## I 20 punti di K-21
| # | Punto | Esito | Gravità revisione |
|---|---|---|---|
| 1 | Anello di focus del Field (anche invalido) | fatto, visto (`c-campi-*`) | ALTA nel lotto C, corretta |
| 2 | Riga `hints` in fondo a ToolGrid | fatto, visto (`d-launcher-*`, in fondo) | MEDIA: testo `fg3` ~4,4:1 in chiaro, non cambiato |
| 3 | Anello marcato sulla card attiva | fatto, non visibile (serve ↑↓ nel launcher) | collaudatore |
| 4 | Kbd su fondo raised, testo `fg2` | fatto, visto nei 3 temi | nessuna |
| 5 | Slot tratteggiato dei Preferiti | fatto, visto (`d-launcher-*`) | «largo 1 colonna, raggio r_lg» segnalato ALTA dal modello: scelta del lotto D, non cambiato |
| 6 | Banda di BarChart sopra la griglia, bassa | fatto, visto (`a-grafici-*`) | nessuna |
| 7 | Tacca X su «oggi» | fatto, visto | nessuna |
| 8 | AreaChart a 4 serie torbido | fatto, visto nei due temi | nessuna |
| 9 | Tessera data in scuro | fatto, visto e misurato: mese 6,75:1 (scuro), 6,12:1 (chiaro) | ALTA del modello falsa (misura) |
| 10 | Forma dei Field (non più pillola) | fatto, visto (`c-campi-*`) | nessuna |
| 11 | Barra del Workbench a 760 | fatto, visto a 700 (`d-banco-700-*`) | ALTA del modello («form nascosto»): il pannello dei campi sta dietro l'icona laterale per progetto del lotto D, non cambiato; da confermare col collaudatore |
| 12 | GraphMap: fondo del nodo, anello | fatto, visto (`a-grafo-*`) | nessuna |
| 13 | BarChart con media: etichette X non diradate | fatto, visto, 14 su 14 | ALTA trovata: nome «media» in ambra sotto 4,5:1 in chiaro → corretto (713141d); nome a sinistra se l'ultima barra è la più alta → corretto (6804b98, test) |
| 14 | RadialBar: legenda laterale col nome lungo, `legend_below` | fatto, visto (`b-radiali-*`) | MEDIA: titoli della card troncati, è la larghezza di 240 px della vetrina |
| 15 | week_grid: orari interi, vuoto «—», lista sotto soglia | fatto, visto a 1280 e 760 (`b-settimana-*`) | BASSA: «—» in alto a sinistra |
| 16 | Chip di SectionHeader a capo uno alla volta | fatto, visto (`c-campi-*`) | MEDIA: l'ultima chip isolata a destra (`justify_end`), non cambiato |
| 17 | Field::tall: discendenti integri | fatto, visto | nessuna |
| 18 | Slot ad hover nel piede della card (`footer_swap`) | fatto; a riposo visto (`d-elementi-*`), l'hover no | collaudatore |
| 19 | Calendar: Canc/Esc e barra di selezione | fatto, test; barra non visibile in cattura (serve il clic) | collaudatore |
| 20 | Traccia di ProgressRing più marcata | fatto, visto nei due temi (`b-settimana-1280-*`) | nessuna |

## ALTA corrette in questa revisione
- Titolo della card di ToolGrid a filo della stella («Distribuzioni di probabilità»): `STAR_CLEAR` 20 → 34 px, test (745cbd8). Visto a capo con respiro.
- «media» del BarChart: contrasto in chiaro e sovrapposizione con l'ultima barra (sopra).

## Non corretti (MEDIA/BASSA e fuori da K-21)
- `BandChart` («Andamento per materia»): la curva e il punto finale coprono «obiettivo»; stessa soluzione di `reference_side` (MEDIA).
- Calendar: eventi sovrapposti larghi ~45 px («Grupp…»), `10:42` vicino a `11:00`, legenda senza «Ripasso» (MEDIA).
- Vetrina a 760 px: le card sopra `week_grid` non si riadattano (la pagina, non il componente).
- GraphMap, pillola «selezionato: ser»: nella vetrina mostra l'id (BASSA).
- Banco: l'icona delle impostazioni nella vetrina è «sliders», non l'ingranaggio del mockup (BASSA, la passa l'app).
- Mono: alone di focus a 3 px sfumato in un tema piatto (BASSA).

## Da dare al collaudatore (vetrina `cargo run --example vetrina`)
- Pagina Launcher: ↑↓ → anello della card attiva; clic sulla stella; hover su una card (slot nel piede: pagina Elementi, «Passa il mouse sul piede»).
- Pagina Calendario: clic su un evento → barra di selezione fluttuante con «Esc» e «Canc»; Canc elimina (evento `Delete`), Esc deseleziona.
- Pagina Banco v2 con finestra stretta (< 760 px di contenitore): barra ridotta, menu ⋯, pannello campi dietro l'icona laterale.
