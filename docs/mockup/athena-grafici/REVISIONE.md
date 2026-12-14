# Revisione dei mockup athena-grafici (G-01, T-03)

Tavole: `incorporato.html` (GraphView in chat, banco, esito), `area.html` (area di lavoro 2D a tutto schermo, Salva,
finestra d'uscita, tastiera nell'area, 760 px a cassetto), `varianti.html` (area 3D con strumenti di analisi, area con
simulazione di Fisica 1), `tastiera.html` (tutte le schede, composer, banco, area, errore di parse, stati dei tasti).
Piano estetico: `piano-agy.md` (Antigravity, gemini-4-argon-high). Regole comuni: `BRIEF.md`. Catture: `catture/`
(1280 nei due temi, 760 scuro). Generatori: `gen/` (incorporato e area modificati a mano).

## Giri

1. **Primo giro** (gemini-3.8-flash-high, 4 chiamate, 6-7 catture ciascuna): 16 punti ALTA in tutto. Esiti per tavola,
   con C corretto / N non accolto col motivo / P al proprietario: `REVISIONE-incorporato.md`, `REVISIONE-area.md`,
   `REVISIONE-varianti.md`, `REVISIONE-tastiera.md`. Ogni affermazione matematica della revisione verificata a mano
   (cubica, tangenti, sella, piano tangente, Hessiana, gittata e quota del moto parabolico).
2. **Secondo giro** (`--rapido`, catture rifatte): **NESSUN ALTA** su tutte e quattro le tavole.
Testo integrale dei due giri: `REVISIONE-agy-grezza.md`.

## Al proprietario (Q-01)

- Approvare le quattro tavole.
- **P** (area): nella finestra d'uscita il pulsante «Salva» potrebbe diventare «Salva ed esci» (Antigravity: più
  chiaro); i nomi «Scarta modifiche / Annulla / Salva» sono quelli fissati nel README §Decisioni 2, quindi restano
  finché il proprietario non decide.
- Da decidere in T-06/T-07 (non bloccante): `< >` sono attivi nella tastiera del banco perché lo strumento
  Disequazioni separa la relazione prima del parser; in un campo d'espressione pura andrebbero disabilitati.

## Limiti noti

- Geist non si carica offline: le catture usano il ripiego di sistema; il font matematico è il serif di sistema
  (nel porting il tipografico è `athena-typeset`).
- Gli strumenti 3D sono disegnati prima del progetto del motore 3D (G-25/G-26): forma e nomi possono cambiare.
