# Revisione K-22 (banco: campi in alto, guida, letture) — agy-ui revisione, gemini-3.8-flash-high

Catture: `b1280-scuro`, `guida1280`, `guida1440`, `w700`, `w700-guida`, `chiaro`; tavola `tavola-scuro`.
Verificato dall'occhio e dalla revisione: card dei campi in alto su 2 colonne come nel mockup, guida accanto a 1280 e 1440 senza
sovrapposizione, a 700 pannello a tutta altezza con velo che chiude al clic, pannelli a schede sotto `compact_below`.

ALTA del Workbench
1. Campi a 700 tagliati da `max_h(340)` con errore di «Vincolo aggiuntivo» nascosto: corretto, tetto a 520 px (4 campi in colonna
   entrano; oltre scorre dentro la card). Non rimosso del tutto: senza tetto i risultati verrebbero schiacciati a 0.

ALTA fuori dal Workbench (non toccata, area plot/vetrina)
2. Il grafico non ha aree ombreggiate f > g, retta y = 0 dorata e fasce delle soluzioni (`plot/`, dati della pagina).

MEDIA
3. Pillola della categoria a destra accanto ai pulsanti invece che vicino al titolo (`bar.rs`): non fatto; nel mockup sta
   accanto al titolo ma `flex_1` del titolo è voluto per `Esegui` a destra. Da decidere.
4. «verificato» come nota grigia invece di pillola verde con scudo; 5. «Passaggi» su 7 colonne e 3 passaggi di 5; 6. chip dei
   tre valori di prova sotto il grafico: dati e pannelli della demo (`banco_v2.rs`/Athena), non API del Workbench.

BASSA
7. Asse della NumberLine debole nel chiaro; 8. padding della card dei campi 12 px contro 20 del mockup (`s.r_sm` come la
   barra: lasciato uguale alla barra).
