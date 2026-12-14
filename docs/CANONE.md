# Canone di costruzione UI con Kosmos

Metodo per costruire schermate GPUI di alto livello, nato dall'handoff ui-v2 di Athena (2026-11-11). Ogni regola
indica il motivo e l'evidenza da cui viene. Una regola che si può imporre col codice diventa un default o un test, e qui si
cancella. Una regola senza evidenza non entra. Una regola che per tre voci non cambia nulla nelle tavole si toglie.
Il registro si aggiorna solo dentro la voce che produce la misura.

## 1. Procedura

1. **Mockup approvato**: HTML che usa solo effetti che GPUI sa rendere, quindi niente sfocatura dello sfondo.
2. **Tabella dei componenti**: per ogni blocco del mockup il componente Kosmos che lo rende, esistente o da creare
   (voce K-*). Un componente che manca si scrive in Kosmos, con la sua pagina nella vetrina, mai nell'app.
3. **Mappa** dei file dell'app da toccare, con `file:riga`, fatta da un esploratore.
4. **Porting** dell'impaginazione del mockup, non solo dei componenti: griglie, colonne, gerarchia dei titoli.
5. **Tavola di fedeltà**: `scripts/scatta.sh` più `scripts/fedelta.py`, nei due temi e a 1280 e 760 px.
6. **Revisione** con `agy-ui revisione`: i punti ALTA si correggono nella voce. Procedura completa in `CLAUDE.md`,
   §Fatto per una voce UI.

## 2. Regole di composizione

| Regola | Perché | Evidenza |
|---|---|---|
| Si porta l'impaginazione del mockup, non si ridipinge la schermata vecchia | ridipingere la vecchia lista a colonna l'ha resa «inguardabile» | Athena s9: `oggi` a colonna contro l'anteprima a griglia (ui-v2 README, diagnosi 1) |
| Sopra 1100 px mai una colonna sola | il contenuto deve usare la larghezza | stessa evidenza; cattura demo M-01 (Oggi a colonna, 1440 px) |
| Un titolo sta almeno due gradini sopra il testo che introduce | con titolo/testo = 1,07 voci e titoli non si distinguono | preset `athena` prima di v2: title 15 contro text 14 (diagnosi 4) |
| Un campo ha nome umano, ⓘ ed esempio | con nomi come `var`, `f*` o `ipotesi` l'utente non sa cosa scrivere | lamentela del proprietario sugli Strumenti (2026-11-11) |
| Un grafico ha titolo, unità e stato vuoto con l'azione; mai numeri inventati | un grafico senza dati mente | regola dell'ignoto di Kosmos («—» in `fg3`) |
| «Si apre» non vuol dire fatto | il collaudo s9 ha dato «ok» a uno Strumenti con un errore a schermo | `03-strumenti-simula.png`, «manca il campo params» (E-10) |
| Una card dentro una card sale di livello (`.level(Level::Raised)` su `Card`, `CardGrid`, `MetricTile`) | in chiaro bianco su bianco la card interna sparisce | revisione agy 2 di K-16, punto S2/M1 (`movimento-chiaro.png`) |
| Un grafico in un riquadro di misura fissa non porta la legenda dentro: `.show_legend(false)` e legenda fuori | la legenda ruba altezza e il valore centrale collide con l'anello | revisione agy 2 di K-16, punto D2 (doppio anello della Dashboard) |

## 3. Registro dei casi

| Voce | Funzionato | Non funzionato | Misura |
|---|---|---|---|
| K4 anteprima (2026-11-09) | moduli e componenti riproducono l'anteprima | margini e spaziature più larghi del mockup; barra del titolo senza sincronizzazione né avatar | Oggi: differenza 8,10 % (scuro), 8,04 % (chiaro); revisione non fatta (M-03) |
| Athena s9 (2026-11-10) | i componenti di Kosmos funzionano anche nell'app | porting fatto per schermata, senza l'impaginazione dell'anteprima | nessuna tavola: il criterio era «si apre» |
| K-16 prova d'uso A/B (2026-11-12) | con e senza canone, sonnet riproduce Oggi intero con soli componenti e token | il canone non riduce gli errori di compilazione (1 build fallita in entrambe) né aumenta la completezza: il valore viene da catalogo e vetrina | con: 6 errori, 16 chiamate; senza: 4 errori, 11 chiamate (`MISURE.md` §K-16); 1° caso su 3 della regola di rimozione |
| K-16 revisioni agy 1-2 (2026-11-12) | 16 → 7 → 3 → 0 punti ALTA in quattro giri, correzioni nella libreria (`level`, `show_legend`, virgola mono) | due regole nuove dalle revisioni: card annidate a `Level::Raised`; un grafico con legenda interna in un riquadro fisso perde spazio | `catture/collaudo-k05-k15/REVISIONE-agy.md`, `collaudo-k16/REVISIONE-agy.md`, `collaudo-k16-r3/REVISIONE-agy{,-chiusura}.md` |
| 2026-11-12 | Oggi / Strumenti (P-02, P-05) | tavola 11,2% / 5,3% a 1440 scuro; revisione 1 giro: Oggi 4 ALTA, Strumenti 3 ALTA, tutte limiti di Kosmos o dati del service (REVISIONE-oggi.md, REVISIONE-strumenti.md) |
| 2026-11-12 (v1.1.6) | Oggi / Strumenti / Materie / Calendario (P-02, P-05, P-03, P-04) | tavola a 1440 scuro 9,6% / 5,4% / 7,3% / 7,4%; Oggi 2° giro: 3 ALTA, tutte limiti di Kosmos (BarChart con media, legenda laterale di RadialBar, orari in week_grid); Calendario e dettaglio materia senza revisione; un implementatore che apre più di ~25 file prima di scrivere finisce il contesto senza codice (banco): il brief dà la mappa file:riga e «leggi poco» | REVISIONE-{oggi,strumenti,materie,calendario}.md |
