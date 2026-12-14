# Rivalutazione di Kosmos (2026-12-10)

Stessi assi delle analisi del 23/11 e del 24/11 (`docs/analisi-2026-11-23/`, `docs/analisi-2026-11-24/`), rifatti a
`1b0451b` (alpha.12; F0 e F1 fatte, F3 20/32 in attesa di Riftgate, F2 e F4 da fare) da tre subagenti in sola lettura.
Fotografie del giorno: non si aggiornano.

| File | Cosa contiene | Limiti |
|---|---|---|
| `passive.md` | righe A-I con stato e freccia rispetto al 24/11, 15 lacune, guardie «sulla carta» ricontrollate, traguardi 1 e 2 | lettura statica, nessuna build né test eseguiti, nessun lettore di schermo |
| `riuso-token.md` | versioni nelle app, simboli usati, catene, primitive, K/100, token e errori dai transcript dal 25/11, traguardi 3-5 | nessun transcript Kosmos 27/11-04/12; simboli in due letture (con/senza prelude); A-09 non eseguita |
| `stack.md` | novità degli stack dal 24/11 con fonti, matrice 0-3 su 10 capacità, classifica, «10 cose da copiare» rifatte | voti dei concorrenti in gran parte inferiti; ±0,5 sui voti di Kosmos |

## Numeri

- Classifica (0-3 × 10 capacità): Web 28, Rune 24, **Kosmos 23,5** (24/11: 20; 23/11: 11,5), Slint 21,5, gpui-kit 21,
  egui 15, Iced 10.
- Feature passive di default: 39 → 53 → **69/103** (D pieni 43 → 55). Nessuna peggiorata. Ferme D (luce), E
  (tipografia), G (tema): dipendono da F2 o da prove sul sistema.
- KPI: px di spaziatura 0, senza focus/ruolo 0/0, hover istantanei 0; indice del catalogo 5.998 token.
- App: Athena `alpha.10` (catene 5,5 → 4,05 ogni 100 righe), Riftgate `alpha.12` (7,95 → 4,16), Iris su rev (0 catene).
  Primitive: 33 → ~390 usi in Athena, ~2.350 in Riftgate.
- Agenti: errori su nomi Kosmos 42,6 → 5,9 ogni 1.000 `cargo`; `api.sh` 0 → 166 usi; costo ~165 → ~93 $ al giorno
  (Athena + Riftgate + Kosmos); rilettura del contesto ferma al 58%.

## Traguardi del PIANO

| # | Esito | Perché |
|---|---|---|
| 1 Passive | raggiunto nella libreria, non dichiarabile | manca la misura sulle app (`albero.py --app`); due eccezioni: `FloatingPanel` esce senza animazione, popover solo col mouse |
| 2 Resa | **non raggiunto** | F2 non iniziata: niente `fx`, sfocatura, gradienti radiali/conici, tracking, pagina «Resa» |
| 3 Agenti | in parte | indice ≤ 6k raggiunto; A-09 non eseguita; errori, stile a mano e `rg` non a zero |
| 4 Riuso | in parte | K/100 26 dal 25/11 (con riserva: gonfiato dal codemod di Riftgate); catene 4 volte la soglia; 32/64 tipi nuovi senza uso |
| 5 Ciclo | in parte | catture a occhio sostituite dalla regressione; 11 tag dal 24/11 (non per gruppo); build della pagina 3,21 s non rimisurata |

## Cosa manca, in ordine d'impatto

1. **Chiudere l'adozione**: Athena a alpha.12 con il codemod AD-11b (atteso ~1,7 catene ogni 100), componenti per le
   ~2.030 catene «superficie», poi la prova d'uso A-09. È l'unica misura che dimostra la facilità d'uso per un agente.
2. **F2 (resa)**: lettura di Rune, soglia dei fotogrammi su GPU vera, `kosmos-core`, `fx`, vetro e tracking. È la
   capacità più bassa (effetti 1/3) e vale 2 punti sul web.
3. **gpui-kit 0.13 / gpui-pre 0.3.16 / gpui 0.3.0 ufficiale (Rust 1.100)**: il pin `=0.11.0` è ora un debito.
4. **Accessibilità oltre i controlli**: ruoli per titoli, avvisi, tabelle, immagini e liste; `atspi.py` su tutte le
   pagine; prova con Orca; contributi upstream (issue `gpui` #224, #200).
5. **Errori residui degli agenti**: alias veri per i nomi inventati più frequenti (`w_full`, `Trash2`), la riga di
   `api.sh` al primo E0599, hook anti-`rg` anche in Iris; colonna «uso» nel catalogo e destino dei 32 tipi senza uso.
6. Piccoli: popover con Invio, menu contestuale con Maiusc+F10, uscita animata di `FloatingPanel`, 13 contenitori a
   `ScrollArea` sotto cricchetto; rilasci raccolti per gruppo.
