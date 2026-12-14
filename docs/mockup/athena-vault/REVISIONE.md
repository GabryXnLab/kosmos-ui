# Revisione V-03, seconda passata (risposta a `REVISIONE-agy-grezza.md`)

Tutto è corretto nei generatori di `gen/` e rigenerato (8 HTML, 104 catture con i nomi del BRIEF). Nuovo modulo
`gen/guscio.py`: rail, pillola «da sistemare», conteggi canonici e piè dell'albero, usati dai quattro gruppi di
generatori (`qa_*`, `vault_common`/`t5`/`t6`, `grafo*`, `t78_*`), così le tavole non possono più divergere.

1. **Corretto.** Rail da `studio-v3.html` con «Quaderno» attiva (icona `i-notebook`, dopo Studio), Studio non più
   attiva, identica nelle 8 tavole. Il contatore di Ripasso resta quello di v2 (puntino `--warn` a rail compatta).
   Catture: ogni tavola, es. `quaderno-collegamenti-scuro-1440.png`, `grafo-globale-padronanza-scuro-1440.png`.
2. **Corretto.** Etichette con rettangolo opaco e bordo `--line2`; ora stanno dentro la cartella del loro nodo,
   sotto l'intestazione (11 etichette, tutte dentro i riquadri; prima 18 ma a cavallo di bordi); gli archi
   inter-materia girano attorno ai super-nodi (campionamento della curva su 8 curvature, margine 14 px). Chiaro: nodi
   con contorno scuro opaco. Catture: `grafo-globale-padronanza-scuro-1440.png`, `…-chiaro-1440.png`.
   Non fatto alla lettera: le etichette di Formulario Dinamica e Derivata prima non compaiono più (non c'è posto
   libero dentro la cartella senza coprire nodi).
3. **Corretto** (globale e locale). Scheda scostata di 22 px dal bordo del nodo, centrata in verticale su di esso,
   con freccia verso il nodo e ribaltamento a sinistra al bordo destro. Catture: `grafo-globale-hover-scuro-1440.png`,
   `grafo-locale-hover-scuro-1440.png`. Le etichette dei vicini a destra restano in parte coperte dalla scheda.
4. **Corretto.** Breadcrumb sempre `Quaderno › Materia › Cartella › oggetto` (via `Studio ›`; ripristinata
   «Cinematica» in palette-salva). Pillola `♡ 7 da sistemare` in tutte e 8 (non 4: la Tavola 8 mostra 7 proposte,
   e anche i piè dell'albero dicono 7; a 760 px resta la sola icona). Catture: `stati-salute-salute-scuro-1440.png`,
   `palette-salva-apri-veloce-scuro-1440.png`.
5. **Corretto.** A 1440 px il foglio dell'Equazione ha una fascia «Usata in 6 oggetti…» invece delle liste; a 760 px
   (pannello a cassetto) la lista completa è sincronizzata a 6 (3 incorporamenti, 2 CAS, 1 citata) come nel pannello.
   Catture: `atomici-equazione-scuro-1440.png`, `atomici-equazione-scuro-760.png`.
6. **Corretto in parte.** Spotlight con nodi non connessi a opacità .32 (era .14), etichette anello 3 in `--fg`,
   etichette di profondità in `--fg2` 11 px; pillole di relazione spostate al 62 % dell'arco (erano già al 50 %,
   ~57 px, non 35: la diagnosi sulla distanza era imprecisa). Catture: `grafo-locale-hover-scuro-1440.png`,
   `grafo-locale-profondita-3-scuro-1440.png`.
7. **Corretto.** La simulazione ha due slider (L, θ₀) come il grafico, m e g in chip e «Reimposta». Non
   `<input type=number>`: nei mockup i controlli sono disegnati come nell'oggetto Grafico, per coerenza.
   Cattura: `atomici-simulazione-scuro-1440.png`.
8. **Scartato (il pulsante c'era).** «Ripassa ora · 3 min» era già nella card 5, tagliato dal fondo della cattura a
   900 px. La cattura `stati-salute-salute-*-1440.png` ora è alta 1180 px e mostra tutte le card con le azioni.
9. **Corretto.** Tema chiaro della lavagna: tela `#E8EDF5`, `--r-applica` `#7D5705`, `--r-vedi` `#4B5465`, connettori
   a 1,9 px opachi, pillole con testo `--fg` e fondo `--surface`, gruppo con bordo più netto. Catture:
   `lavagna-lavagna-chiaro-1440.png`, `lavagna-connettore-chiaro-1440.png`. Gli override valgono solo nella lavagna,
   i token globali sono invariati.
10. **Corretto.** Piè dell'albero uguale ovunque: Segnalibri 4, Da sistemare 7, Cestino 3 (formulario e lavagna
    perdono la riga «300 oggetti · 4 gruppi»). Catture: `formulario-viste-formulario-scuro-1440.png`,
    `lavagna-lavagna-scuro-1440.png`, `stati-salute-salute-scuro-1440.png`.
11. **Corretto.** Il titolo dell'incorporamento dell'Equazione non è più troncato («Fisica 1 / Cinematica»; tolto
    «incorporato da», ridondante). Cattura: `quaderno-collegamenti-scuro-1440.png`.
12. **Corretto.** Con l'ancora `#fermo` la barra demo delle tavole 7 e 8 è nascosta e la finestra torna a 100vh − 32.
    Catture: tutte `palette-salva-*` e `stati-salute-*`.
13. **Corretto.** Conteggi canonici 118 / 112 / 74 (totale 304) in tutte le tavole con albero.
    Resta fuori dal punto il conteggio per cartella (Cinematica 24 in alcune, 14 in `vault_common`).
14. **Corretto.** «Caso particolare del [[Moto parabolico]]…». Cattura: `quaderno-collegamenti-scuro-1440.png`.

Non verificato: apertura dei link della rail (puntano ai file di `../athena-v2/`, non toccati) e resa in GPUI
(solo gradienti lineari, ombre, bordi: nessun nuovo effetto introdotto).
