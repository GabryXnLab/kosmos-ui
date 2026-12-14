# Revisione K-23 (Kosmos v1.2.2, 13 nov 2026)

Catture in `docs/catture/k23/lotto-{a,b,c}-{scuro,chiaro}.png` (vetrina, 1440 px, mai `--tema mono`: non provato su Riftgate Mono).
Le catture di (a) e (b) sono fatte sull'albero di lavoro di v1.2.2: (b) usa l'anello con legenda a lato e il calendario con le correzioni (c).

## 1. Giro `agy-ui` sui pezzi già pubblicati (gemini-3.8-flash-high: Argon è a quota 0 fino al 16/11, ripiego inventa)

Pagina (a), 8 punti, ognuno verificato sulla cattura:
- **ALTA «chip scorrevoli tagliati a destra, nessun indizio di scorrimento»**: vero, ma è un `SectionNav` orizzontale scorrevole in una card di 300 px (il taglio è il comportamento). Un indizio (sfumatura) sarebbe miglioria, non difetto: **aperto**, BASSA.
- **ALTA «Nessuna selezione» fuori da ogni card**: è un `Text::caption` della pagina di vetrina, non del componente: **inventato come difetto di libreria**.
- **MEDIA barra 4 senza estremi, ritmo verticale diverso**: vero ma voluto dalla pagina («solo punto»): **non è un difetto**.
- **MEDIA riga «Esporta i dati» impilata a sinistra**: è la variante `stacked(true)` mostrata di proposito: **non è un difetto**.
- Gli altri punti (contrasto, raggi) elogi o BASSA senza riscontro: **inventati**.
Nessun ALTA vero, nessuna correzione necessaria.

Pagina (b): **giro agy non concluso** (il comando è scaduto a 590 s senza risposta; da rifare con Argon dopo il 16/11). Letta a mano la cattura 1440×1500 scura: KPI nella card, `order_at`, percentuali sopra le barre, `week_grid` con icone corretti; nessun difetto ALTA visto. Resta: la legenda dell'anello «Copertura» a destra del disegno lascia vuota la metà inferiore della card (la card è alta quanto la vicina: non è del componente).
Pagina (c): giro agy **non fatto** (contesto esaurito), letta a mano.

## 2. Lotto (c): stato dei punti
| | Esito |
|---|---|
| a SectionHeader | **corretto**: base = contenuto dell'azione. «Vedi tutto» sta sulla riga del titolo a 375 e 640 px (a 260 scende: il titolo da solo ne occupa 220). 5 chip e pillola+selettore: accanto al titolo se ci stanno, altrimenti sotto a tutta larghezza, mai fuori dalla card. Costo: a ~550 px le 5 chip vanno sotto il titolo in due righe invece di accanto in tre (pagina b). Non coperto da test (solo layout GPUI), provato a schermo. |
| b legenda del calendario | **corretto**: con 8 chip su una riga la legenda scende sotto (cattura c). Non provato: legenda a destra con poche chip (il caso lo copre la pagina «Calendario»). |
| c GraphMap | **corretto**: `preferred_node_w` (test), «Serie numeriche e successioni» intera in 200 px. Stima per carattere (6,8 px), non misura del testo. |
| d Panel::badge_icon | **fatto**, test sul builder; **non provato a schermo** (usato in «Banco v2», non catturata). |
| e NumberLine | **corretto**: test e cattura (tacca e 0 su `[−2,6]`, `(−∞,5)`, `[−4,+∞)`). |
| f subtitle_end | **corretto**, cattura. |
| g RadialBar | **parziale**: disegno 156→~130 px in card da 375, legenda più larga; «Geometria e algebra lineare» (27 caratteri) resta troncata. Aperto: serve il testo su due righe o `legend_below`. |
