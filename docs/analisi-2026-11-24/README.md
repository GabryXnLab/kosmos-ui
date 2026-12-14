# Rivalutazione di Kosmos (2026-11-24)

Stessi assi dell'analisi del 23/11 (`docs/analisi-2026-11-23/`), rifatti a `b0dfef5` (F0 fatta, F1 a 11 voci su 26) da
tre subagenti in sola lettura. Fotografie del giorno: non si aggiornano.

| File | Cosa contiene | Limiti |
|---|---|---|
| `passive.md` | righe A-I di `passive.md` del 23/11 con stato di oggi e freccia, 15 lacune rifatte, guardie soddisfatte solo sulla carta | lettura statica, nessuna build, nessun lettore di schermo |
| `riuso-token.md` | simboli usati dalle app, doppioni, tendenza per fase, token dai transcript dal 23/11 | Athena: mezza giornata di transcript; costi relativi |
| `stack.md` | novità degli stack dal 23/11 con fonti, matrice 0-3 su 10 capacità, classifica, «10 cose da copiare» | voti dei concorrenti in gran parte inferiti |

## Numeri

- Classifica (0-3 × 10 capacità): Web 28, Rune 22,5, Slint 20,5, **Kosmos 20** (23/11: 11,5), gpui-kit 19,5, egui 14,5, Iced 10.
- Feature passive di default: 39/103 → 53/103 (43 senza le 10 righe con riserva). Nessuna peggiorata.
- KPI (`scripts/kpi.py --stampa`): px 704 → 268, senza focus/ruolo 118/118 → 0/0, hover istantanei 33 → 5, catene in
  Athena 5,5 → 5,5, K/100 121 → 133 (229 nel solo 23-24/11), catalogo 21,1k → 23,7k token.

## Cosa emerge

1. **Il collo di bottiglia è l'adozione, non la qualità.** Athena è su `v1.10.2`, Riftgate su `v0.20.0`: i traguardi 3 e
   4 non possono muoversi. Il 45% dei tipi pubblici non è usato da nessuna app; i 9 tipi nuovi di F1 nemmeno.
2. **Il costo in token per gli implementatori non scende.** In mezza giornata Athena ha fatto 283 `rg` e 100 `sed` nei
   sorgenti di Kosmos, 0 usi di `scripts/api.sh`, 14 errori da API inventata (`IconName::Trash2` ×3, `Text::caption`).
3. **Guardie soddisfatte sulla carta.** Pressione disegnata da 4 componenti su 49; il ruolo arriva ad AccessKit solo per
   i controlli attivabili e nessun test legge l'albero; niente roving in `Tabs`/`Segmented`; `Switch`/`Checkbox` senza
   etichetta in 3 punti; la guardia non vede `on_mouse_down`/`on_key_down`; `px(COSTANTE)` sfugge (24 siti).
4. **Lo sviluppo di Kosmos costa quanto prima**: ~3,1 $rel ogni 100 righe, 57% rilettura del contesto, 16% di turni
   meccanici su opus (era 1,9%), rapporto fix/feat 0,82 (0,17 la settimana prima).

## Proposte (in ordine d'impatto)

1. **Adozione continua**: un `alpha.N` per gruppo di voci, Athena e Riftgate portati alla v2 subito e poi a ogni
   rilascio; una voce di componente si chiude solo se usata in una schermata vera di un'app.
2. **API che assorbono le invenzioni**: i nomi inventati più frequenti nei transcript diventano alias o
   `#[deprecated(note = "usa X")]`; elenco delle icone generato.
3. **A-01 anticipata**: indice generato ≤ 6k token e `llms.txt`; nelle app un hook che davanti a `rg`/`sed` nei
   sorgenti di Kosmos risponde «usa `api.sh`».
4. **Scheletri di schermata**: `scripts/nuova-schermata.sh <ricetta>` genera una schermata compilata da riempire coi dati,
   al posto dei moduli che nessun agente sceglie (`MasterDetail`, `CardGrid`, `SettingsForm`, `DataView` a zero usi).
5. **P-15 e `kosmos-core`** per estendere senza toccare 127 campi di `Controls`.
6. **Guardie sul comportamento**: dump dell'albero AccessKit/ispettore per pagina (ruolo ed etichetta obbligatori),
   pressione e roving nel nucleo, guardia estesa a `on_mouse_down`/`on_key_down`.
7. **F2 dopo aver letto come Rune fa `Backdrop` e i gradienti** (strada A resta per lo statico).
8. **R-10 prima degli effetti**: `fotogrammi.sh` con soglia, misura su GPU vera (desktop-pc); rimisura alla prossima gpui-kit
   (cache dei nodi di layout, zed #67222, fusa il 23/11).
9. **Instradamento**: cargo e catture a haiku/sonnet; `agy-ui revisione` per gruppo di voci.
