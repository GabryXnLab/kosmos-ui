# Revisione della tavola area (G-01, area.html)

Fonte: sezione «Tavola area» di `REVISIONE-agy-grezza.md` (Antigravity, 8 punti). Modifiche fatte a mano su `area.html` (nessun generatore per questa tavola). Catture rifatte con chromium headless, stessi nomi in `catture/`. Esito: **C** corretto, **N** non accolto (motivo), **P** decisione del proprietario.

Matematica verificata prima di accogliere: f(x) = x³ − 3x, f′(2) = 9, tangente in (2, 2) y = 9x − 16, massimo (−1, 2), minimo (1, −2), zeri 0 e ±√3, f″(∓1) = ∓6/+6, g = 3/(x² + 1) con massimo 3 e g(−1) = 1,5: tutto esatto. Affermazione errata di agy: nel punto 4 dice che g passa a 1,5 vicino all'etichetta del massimo. In realtà g(−1) = 1,5 è 0,5 sotto il punto; ma g attraversa davvero l'etichetta (g(−0,6) ≈ 2,2) e Z₂ toccava la curva f. Il problema c'era, con un'altra causa. Punto 7: f′(2) usava già U+2032, agy sbaglia.

| Punto | Gravità | Esito |
|---|---|---|
| 1. Barra in alto: 96 px, toggle algebra mescolato agli strumenti, chip d'origine senza affordance | ALTA | **C** righe a 40 + 42 px (82 totali); separatore dopo il toggle algebra; il chip è ora un pulsante «← Analisi 1 › Studio» con hover (titolo: chiede di salvare se ci sono modifiche). **N** per il breadcrumb completo «← Studio › Analisi 1 › Area grafica»: l'area è uno strato a tutta finestra senza titlebar (README §Decisioni 2), il titolo resta nella riga; la ✕ resta, serve per Esc/uscita |
| 2. Cassetto a 760 px senza chiusura; hint troncato dal badge d'aggancio | ALTA | **C** pulsante ← nell'intestazione del cassetto, scrim cliccabile sul canvas (JS: chiude), badge d'aggancio ridotto a icona-bersaglio 22 px sotto 900 px (titolo con il testo intero) |
| 3. Tastiera che schiaccia la vista algebra; tasti comando stretti | ALTA | **C** tastiera in dock flottante in basso sul canvas (`absolute`, ombra float, max 880 px): l'algebra mantiene l'altezza piena; righe tasti a 46 px, nome 11,5 px mono e parametri 10 px. **C** in più: «interseca_vicino» a due colonne (non entrava), tolti π e √□ dalla scheda cmd (stanno in `123`), aggiunto il tasto `r` |
| 4. Collisioni attorno all'origine e al massimo | MEDIA | **C** etichetta del massimo a sinistra del punto (non più sulla campana g); Z₂ a destra dell'asse y (stava sulla curva f). **N** togliere lo «0» dell'asse: è la tacca di entrambi gli assi e non si sovrappone a Z₂ (resta se Z₂ è nascosto). **N** `.lbm` con alone: c'era già |
| 5. Dialog di uscita: «Salva» ambiguo; terzo punto dell'elenco diverso dagli altri | MEDIA | **C** la nota sull'effetto sul messaggio esce dall'elenco in una riga a parte con icona. **P** rinominare «Salva» in «Salva ed esci»: i nomi delle tre azioni li ha fissati il proprietario (README §Decisioni 2) |
| 6. Colonna di «⋯» sempre visibile | MEDIA | **C** a riposo nascosti, visibili con hover, focus nella riga, riga selezionata; sempre visibili sotto 900 px (touch, niente hover); la ✕ della riga in errore resta fissa |
| 7. Meno attaccato alla radice; apostrofo ASCII | BASSA | **C** margine di 3 px dopo il meno prima di √ (Z₁). **N** apostrofo: era già `′` |
| 8. Allineamento di «1:1»; toggle tema nel basso | BASSA | **C** «1:1» centrato (flex, +1 px). **N** spostare il tema in alto: l'area non ha titlebar e il toggle è solo del mockup (titolo «solo mockup») |

## Sintassi G-04 nella vista algebra

`punto_su(f, 2)`, `tangente(f, A)` già giusti. La riga «non definito» era `interseca(g, y = 4.2)`: ora c'è la retta `r : y = 4,2` (riga libera, tratteggiata sul canvas in alto) e `P: interseca_vicino(g, r, 0.5)` non definito (con a = 3 il massimo di g è 3 < 4,2). Contatori Algebra 7 → 8. Tastiera cmd: `interseca_vicino f, g, x₀`, `tangente f, A | x₀`.
