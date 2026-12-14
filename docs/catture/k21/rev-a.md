# K-21 lotto A (grafici): esito

Revisione `agy-ui revisione` NON ottenuta: la chiamata è scaduta a 280 s senza risposta (macchina carica, coda del lock
delle catture di ~25 min). Da recuperare prima della chiusura dell'handoff. Verifica a occhio sulle catture `a-*.png`.

| Punto | Gravità (appunti) | Esito |
|---|---|---|
| BarChart, banda sopra la griglia e troppo bassa | ALTA | fatto: banda disegnata prima della griglia, finisce 6 px sopra il bordo (`band_extent`) |
| BarChart, tacca X sull'etichetta «oggi» | ALTA | fatto: margine basso 26 → 28 |
| BarChart con media che dirada le etichette | ALTA | fatto: margini come senza linea, il nome sta nel margine alto; 14 etichette su 14 a 760 px |
| AreaChart a 4 serie torbido, passo X | ALTA | fatto: `fill_alpha(n)` (oltre 2 serie riempimento FILL_TOP/(n-1), fondo 0), `x_step`, tacche vicine a `x_end` tolte |
| GraphMap, fondo del nodo e anello | ALTA | fatto: fondo opaco `mix(surface, tono)`, anello selezione 3 px |

Rimasto: con la media, il nome in alto a destra può toccare il valore della barra più alta se è l'ultima (non visto
nella vetrina). Catture a 760 px: `a-grafici`, `a-grafo` (scuro e chiaro; il chiaro di `grafici` va rivisto dopo l'ultimo commit).
