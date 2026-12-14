# Costo in token di Kosmos per le UI GPUI di Athena: misure dai transcript (2026-10-24 → 2026-11-23)

## Metodo
- Script in `/tmp/claude-1001/-home-ubuntu-repos-kosmos/90a634f5-2e4b-47fc-9bc9-5536f1cec06e/scratchpad/token/`. `extract.py` legge in streaming tutti i transcript e scrive `out.jsonl`. `lib.py` ha costi e classificazione. Le analisi sono `an1b.py` (punto 1), `an2.py` e `an2b.py` (2), `an3.py` (3), `an4c.py` e `an4d.py` (4), `an5b.py` (5), `an6.py` (6). Dati intermedi: `units.csv` (una riga per sessione con i suoi subagenti), `matched.json`, `git*.txt`.
- Perimetro: 222 sessioni e 1594 subagenti di Athena, più i worktree di Athena, 3 cartelle Kosmos e Riftgate. Ogni `message.id` è contato una volta (massimo dei valori ripetuti).
- «Costo» è un costo relativo in $, con prezzi ipotizzati: opus 5/25, sonnet 3/15, haiku 1/5, **fable 10/50 (prezzo non noto, ipotesi)**, scrittura cache ×1,25 e lettura ×0,1 dell'input. Vale per i rapporti, non come fattura.
- **Classificazione per file toccati: Edit/Write da soli non bastano.** Gli agenti scrivono soprattutto via Bash (54.616 chiamate Bash contro 875 Edit/Write). Un'unità (sessione più i suoi subagenti) è «UI app» o «Kosmos» se ha almeno 3 segnali. I segnali sono: Edit/Write, comandi Bash di scrittura (sed -i, cat >, heredoc, git add/commit) o cargo che nominano `apps/athena-desktop` o `kosmos` (nel comando o nel cwd). È una stima per prossimità.
- L'attribuzione commit → transcript usa l'orario del `git commit` (±150 s) più una parola chiave del messaggio.

## 1. Totali Athena per classe (245 unità, 1855 file)
Totale: output 41,3 M, scrittura cache 178 M, lettura cache 5,47 G. Costo relativo $3664. Per componente: lettura cache 59%, scrittura cache 21%, output 20%.

| Classe | Unità | Output (M) | Scrittura cache (M) | Lettura cache (M) | $ rel. | Quota |
|---|---|---|---|---|---|---|
| UI app | 51 | 12,2 | 57,5 | 1759 | 1122 | 30,6% |
| UI+Kosmos | 47 | 16,4 | 69,0 | 2251 | 1530 | 41,7% |
| Kosmos | 11 | 2,4 | 8,5 | 261 | 166 | 4,5% |
| altro (CAS, agente, vault service, handoff) | 136 | 10,3 | 42,9 | 1201 | 846 | 23,1% |

Le sessioni UI (UI app più UI+Kosmos) sono il **72% del costo totale**. Con Kosmos in aggiunta si arriva al 77%. Le unità sono sessioni intere, quindi includono anche lavoro non UI.

Costo $ per settimana e classe:

| Settimana dal | UI app | UI+Kosmos | Kosmos | altro | Totale |
|---|---|---|---|---|---|
| 10-19 | 9 | 0 | 0 | 36 | 45 |
| 10-26 | 153 | 0 | 0 | 280 | 433 |
| 11-02 | 689 | 0 | 0 | 84 | 773 |
| 11-09 | 100 | 1132 | 133 | 207 | 1573 |
| 11-16 | 163 | 328 | 33 | 238 | 762 |
| 11-23 (parziale) | 9 | 70 | 0 | 1 | 79 |

Prima e dopo il 2026-11-09 (costo $): prima 1251 totali, di cui UI app 851. Dopo 2414 totali, di cui UI+Kosmos 1530, UI app 271 e Kosmos 166.

Per modello, $: sonnet 1798 (41.218 turni), opus 1424 (14.533), fable 393 (1402), haiku 49, deepseek 1.

## 2. Costo del «leggere Kosmos» (dal 2026-11-09, token = caratteri/3,5)
Le letture avvengono quasi tutte via Bash (sed -n, head, rg), non con il tool Read. Il Read intero è raro.

| Fonte | Letture | Metodo | Token stimati | Token per lettura |
|---|---|---|---|---|
| `src/**` | 2155 | 1005 sed/cat, 1142 rg/grep, 8 Read | 2,35 M | 950-1230 |
| `CATALOGO.md` | 417 | 190 sed/cat, 226 rg, 1 Read intero (13k tok) | 0,71 M | 1700 |
| `examples/` | 97 | n.d. | 0,12 M | n.d. |
| `docs/ricette` | 42 | 1 Read intero | 0,09 M | 2400 |
| skill `usa-kosmos` | 61 | 33 chiamate Skill, 28 altre | 0,07 M | 1160 (da file) |
| `PIANO.md` | 27 | n.d. | 0,04 M | n.d. |
| altri docs | 36 | n.d. | 0,03 M | n.d. |
| `CANONE.md` | 12 | n.d. | 0,01 M | n.d. |

- **Totale: 2847 letture, 3,4 M di token letti.** Come costo è circa $57 (lettura + scrittura + trascinamento in contesto per i turni successivi, stimato), cioè **circa 2% di $2414**.
- Il catalogo non viene mai letto intero come 25k token. Sta in 185 file (173 subagenti e 12 sessioni principali), con media 2,3 letture a file e massimo 8. 125 file lo leggono più di una volta, per 232 letture in più.
- I sorgenti Kosmos sono letti da 340 file, di cui 308 subagenti: media 6,3 letture per file, massimo 34.
- Il 383 file su 1186 post-11-09 (32%) ha almeno una lettura di Kosmos.
- Sottoinsieme che modifica l'app senza Edit/Write in Kosmos: 1249 letture e 1,55 M di token, circa $28.
- `rg`/`grep` con «kosmos» nel comando o nel percorso: **5599 in 480 file**. Include comandi che cercano altro dentro la cartella Kosmos.
- Riftgate non ha letture di Kosmos (0), come atteso.

## 3. Attrito d'uso (cargo)
Conto solo i comandi cargo il cui output ha errori con `-->` in un file dell'app e «kosmos» nel testo del blocco. I conteggi sono per unità; le unità POST UI sono 64 (47 delle quali UI+Kosmos).

| Gruppo | Unità | Cargo | Falliti | Con errori di compilazione | Cmd con errore kosmos-in-app | Blocchi errore kosmos |
|---|---|---|---|---|---|---|
| PRE UI app (<11-09) | 34 | 2156 | 452 | 198 | 0 | 0 |
| POST UI app e UI+Kosmos | 64 | 4628 | 907 | 449 | **41** | **106** |

- I 41 comandi con errore kosmos sono il 9% dei comandi con errori di compilazione, in media 0,64 per unità.
- Codici nei 106 blocchi: E0599 37, E0425 27, E0308 14, E0433 9, E0004 3, E0609 4, E0432 2, E0502 2, altri 8. **E0061 è assente.**
- Fallimenti cargo su tutto Athena: prima 767 su 3271 (23%), dopo 1287 su 6244 (21%).
- Per unità POST UI: 72 comandi cargo (PRE: 63), 7 con errori di compilazione (PRE: 5,8). Solo UI+Kosmos: 85 comandi, 9,1 con errori.
- Turni e token per unità (sessione più subagenti): turni mediana 519 PRE e 419 POST, output mediana 274k PRE e 252k POST, costo mediano $25 PRE e $26 POST.
- Per «schermata» il dato più pulito è per commit di subagente sonnet: **~47 turni e ~32k token di output** POST (n=36), 52 turni e 31k PRE (n=6). Una voce di handoff non è delimitabile dai transcript, quindi la misura per voce è **non misurata**.

## 4. Confronto prima/dopo (campione limitato)
Unità: commit di feature UI scritti da subagenti sonnet e attribuiti a un unico transcript (51 su 119 commit con almeno 150 righe, orario più parola chiave). Escludo refactor, migrazioni e macro i18n. Il costo dell'orchestratore non è attribuibile ed è **non misurato**.

| Gruppo | Commit | Righe app + | Righe nette | Output/riga netta | Token totali/riga netta | $/100 righe | Turni/commit |
|---|---|---|---|---|---|---|---|
| PRE 11-05 (ds locale: Programma, Cestino, rinomina chat, spesa, scenari dev) | 6 | 2083 | 2043 | 92 | 14.110 | 0,67 | 52 |
| POST 11-12/14 (Kosmos v1.1-1.4: Oggi, Calendario, Strumenti, Flashcard) | 13 | 4525 | n.d. | n.d. | 15.988 (per riga +) | 0,73 | 57 |
| POST 11-20/21 (grafici/area G-23) | 16 | 6831 | n.d. | n.d. | 8.667 (per riga +) | 0,46 | 41 |
| POST 11-23 (vault V-40..V-48) | 7 | 4638 | n.d. | n.d. | 6.786 (per riga +) | 0,35 | 45 |
| POST complessivo | 36 | 15.994 | 14.210 | 81 | 11.472 | 0,51 | 47 |

- Mediana output/riga per commit: PRE 95 (min 61, max 135), POST 74 (min 29, max 180).
- Con questo campione: -12% di output per riga netta (92 → 81), -19% di token totali per riga netta (14.110 → 11.472). Il campione PRE è di 6 commit di una sola giornata.
- I primi giorni di Kosmos (11-12/14, v1.1-1.4) non sono più economici del PRE: +13% di token per riga, +9% di $/100 righe. Il miglioramento compare dal 11-20 in poi, quando il catalogo è più ricco.
- Righe Kosmos per lo stesso lavoro: **non misurate**. Il match commit Kosmos → transcript è fallito, cioè 0 su 500 commit.
- Totali per periodo da git, desktop app (+/- righe): prima del 11-09 +23.119/-3.979, dal 11-09 in poi +41.416/-11.095. Kosmos dal 11-09: righe aggiunte `src` 48.495, test/esempi 11.549, docs 27.488, altro 9.837 (totale +97.369/-5.177 in 500 commit).
- Costo UI per riga netta di app (grossolano, unità intere): PRE $851/19.140 = $0,044. POST $1967 (UI app + UI+Kosmos + Kosmos) / 30.321 = $0,065. Se si contano anche le 48,5k righe di `src` Kosmos nel denominatore, $0,025 per riga.
- Riftgate (senza Kosmos): 1 solo commit attribuibile (200 righe, 93 token output per riga, $0,72/100 righe). **Campione insufficiente, non misurato.**

## 5. Costo dentro Kosmos e cicli di rilascio
Attribuisco ogni turno assistant per tipo di comando (release: git tag/cargo update/bump; cattura: scatta.sh, fedelta.py, agy-ui; cargo o altro con kosmos nel comando o nel cwd; app; resto). **Il 50-60% dei turni è «altro»** (ragionamento puro, Agent, comandi generici) e non è attribuibile. Dal 11-09 in poi, file per tipo ($ relativi, % sul totale del gruppo):

| Gruppo di file | N | $ | release | cattura | Kosmos cargo | Kosmos altro | app cargo | app altro | non attribuito |
|---|---|---|---|---|---|---|---|---|---|
| Sviluppano Kosmos (Edit o commit in kosmos) | 292 (235 sub) | 1071 | 2% | 6% | 6% | 24% | 3% | 9% | 50% |
| UI app senza sviluppo Kosmos | 174 | 346 | 0% | 2% | 0% | 4% | 12% | 29% | 54% |
| Altri file | 719 | 997 | 0% | 1% | 0% | 2% | 0% | 3% | 94% |

- Il 44% del costo dopo il 11-09 ($1071 su $2414) sta in file che sviluppano Kosmos.
- Tra i turni attribuibili in quei file, il lavoro Kosmos (release, cargo, altro) pesa 32% del loro costo contro il 12% per l'app. Le catture/revisioni sono il 6%.
- **Cautela:** «Kosmos altro» include anche le letture di Kosmos fatte da file che poi scrivono solo l'app, come quelle del punto 2. Per questo non è «solo sviluppo».
- Nei file UI senza sviluppo Kosmos, il lavoro Kosmos pesa solo il 4%.
- Bump di versione di Kosmos in Athena: **43** commit che cambiano il `tag` in `Cargo.toml`. Altri 17 tag sono stati creati senza bump in Athena (60 tag totali). Distribuzione: v1.1.x 9, v1.2.x 5, v1.3.x 4, v1.9.x 4, v0.5.x 3.
- Latenza tra la creazione del tag e il commit di bump in Athena: mediana 8 min, media 17, p90 35, massimo 179.
- Comandi `git tag` nei transcript dopo il 11-09: 137. Il costo in token per ciclo non è misurato: non ho segmentato per ciclo i turni modifica → tag → bump → ricompilazione.

## 6. I 10 sprechi più grossi (conteggi dal 2026-11-09, salvo dove detto)
1. **Lettura cache = 59% del costo totale** ($2152 su $3664): contesto grande riletto a ogni turno. 5492 turni hanno contesto >150k. Dati: `an6.py` W1 e W6.
2. **Subagenti che riscoprono Kosmos**: 308 subagenti leggono i `src` di Kosmos (media 6,3 letture, massimo 34) e 173 il catalogo. Totale 2847 letture, 3,4 M di token.
3. **5599 `rg`/`grep` con «kosmos»** in 480 file: ricerca delle firme per esplorazione.
4. **Catalogo riletto**: 232 letture in più in 125 file (417 letture in 185 file), a fette di circa 1700 token.
5. **Cargo fallito**: 1287 su 6244 comandi falliti (21%), di cui 449 con errori di compilazione. 41 comandi (106 blocchi) citano tipi o metodi di kosmos. 17 comandi identici ripetuti oltre la quarta volta nello stesso file.
6. **Catture**: `scatta.sh` 640 volte in 112 file, di cui 5 file con almeno 15 catture. `fedelta.py` 119 volte. `agy-ui` 206 volte in 65 file. In totale 965 catture/revisioni.
7. **Subagenti senza esito**: 66 subagenti con 20 o più turni, senza scritture né commit, costano $87 su 1018 subagenti.
8. **Contesto vicino al limite**: 89 file con contesto massimo ≥180k, di cui 27 subagenti. Compattazioni: 2 dal 11-09, 6 in tutto.
9. **Subagenti sulla stessa cartella**: 1018 subagenti dal 11-09 per 1024 chiamate Agent. Il costo di avvio (cache write) non l'ho isolato: **non misurato**.
10. **Fable/opus su turni meccanici** (cargo e catture): $45 su opus e fable contro $153 su sonnet. Per i soli turni cargo/cattura è minore del 30% del costo di quei turni, ma sono turni dell'orchestratore, i più costosi per turno.

## Limiti
- Prezzi ipotizzati, fable inventato. Classificazione per prossimità, non per file. Orchestratori non attribuibili per voce. Il confronto PRE/POST confronta lavori diversi (11-05: sprint di schermate nuove; POST: rifiniture su mockup) e modelli quasi uguali (sonnet) ma tarature diverse. Il PRE è una sola giornata, 6 commit.
- Non misurati: token per ciclo bump, righe Kosmos per voce, token di un'intera «voce», Riftgate (campione 1).
- Rischio residuo: i conteggi di `kgrep` includono comandi che solo nominano «kosmos» nel cwd.
