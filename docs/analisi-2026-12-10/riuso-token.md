# Rimisura riuso e costo in token di Kosmos (2026-12-10)

Sola lettura, nessuna build, nessun file toccato nei repo (script lanciati con `python3 -B`; `kpi.py --stampa`, `catene.py --totale/--copertura/--import`, `catalogo.py --controlla`). Basi di confronto: `docs/analisi-2026-11-23/{riuso,token}.md` («23/11») e `docs/analisi-2026-11-24/riuso-token.md` («24/11»).
Script e dati grezzi: `/tmp/claude-1001/s/238408545203/scratchpad/analisi/riuso-dati/` (`statico.py`, `simboli.py`, `simboli_esp.py`, `nuovo.py`, `transcript.py`, `aggrega.py`, `negati*.py`; `*.json`). Gli script di 24/11 erano spariti: `transcript.py` riusa le definizioni di `scripts/uso.py` e le estende.

**Premessa: dove sono le app oggi.**

| App | Versione Kosmos dichiarata | Stato |
|---|---|---|
| Athena | tag `v2.0.0-alpha.10` (23/11: `v1.10.2`) | 2 tag indietro; nessun lavoro UI dal 30/11 (solo handoff); `kosmos-2` 36/39, aperte KS2-14, KS3-04, KS3-24 |
| Riftgate `desktop-native` | tag `v2.0.0-alpha.12` (23/11: `v0.20.0`) | allineata; migrazione in corso (MIG-03, MIG-09) |
| Iris `iris-desktop` | `rev d646c3c` = alpha.7 + 5 commit (non esisteva il 24/11) | app nuova, scritta su v2 dall'inizio |
| Kosmos | `v2.0.0-alpha.12` (12 tag dal 23/11) | F3: 20/32 voci, `STATO: decisione` (attesa deliberata di Riftgate); REL-6, A-09, A-13, A-16 aperte |

Diversamente dal 24/11 le app sono state toccate: Athena fino al 30/11 (5.796 righe nette aggiunte dal 25/11, ma solo 0 dal 01/12), Riftgate fino a oggi (13.235), Iris (3.969). Quindi gli indicatori statici si muovono davvero. Attenzione: in Riftgate e in parte in Athena le «righe aggiunte» sono in gran parte riscritture del codemod (AD-11/AD-12), non codice nuovo.

---------------------------------------------------------------------

## Parte 1 — Riuso

### 1.1 Indicatori statici (stesso script su un albero estratto dal commit del 23/11 sera e sul checkout di oggi)

Ricalcolati con la stessa regex su entrambi gli alberi (Athena `apps/athena-desktop/src` senza `backend/`, `strings/`; Riftgate `desktop-native/src`; Iris `desktop/iris-desktop/src`). I numeri del 24/11 di `kpi.py` coincidono (1.308 catene, 5,52 ogni 100).

| Indicatore | 23/11 | 24/11 (rapporto) | Oggi |
|---|---|---|---|
| Versione Kosmos Athena / Riftgate / Iris | v1.10.2 / v0.20.0 / – | invariato | alpha.10 / alpha.12 / alpha.7+5 |
| Catene `div()/h_flex()/v_flex()` Athena (nei file con Kosmos) | 1.308 | 1.308 | **1.003** (-23%) |
| … per 100 righe di vista Athena (righe di vista) | 5,5 (23.676) | 5,5 | **4,05** (24.746) |
| Catene Riftgate | 5.627 | 5.627 | **3.162** (-44%) |
| … per 100 righe di vista Riftgate | 7,95 (70.765) | 7,9 | **4,16** (75.973) |
| Catene Iris (1.569 righe di vista) | – | – | **0** |
| Primitive Col+Stack+Cluster+Grid, Athena (`kpi.py` «prim.») | 33 | 33 | **129** |
| Row / Stack / Cluster / Inset / Frame / Spacer, Athena | 2 / 1 / 12 / 0 / 0 / 0 | idem | **88 / 66 / 43 / 85 / 44 / 42** |
| Row / Stack / Cluster / Inset / Frame / Spacer, Riftgate | 0 / 0 / 0 / 0 / 3 / 0 | idem | **1.308 / 354 / 99 / 295 / 71 / 226** |
| Row / Stack / Inset / Spacer, Iris | – | – | 22 / 32 / 3 / 3 |
| `px(<numero>)` Athena / Riftgate | 222 / 4.157 (183 / 4.168 nel rapporto 23/11) | – | **193 / 2.896** |
| … ogni 100 righe di vista | 0,9 / 5,9 | – | 0,78 / 3,81 |
| Spaziature utility `.p_N/.gap_N/.m_N` Athena | 666 | 633 (rapporto) | 629 (non scende) |
| Stile a mano (`.px(`, `.gap`, `.rounded`, `.bg(`, `.border`, `.text_color(`…) ogni 100 righe di vista Athena / Riftgate | 4,33 / 9,0 | 3,8 / 6,6 (regex più stretta) | **4,04 / 7,67** |
| File di vista con `use gpui_kit` Athena / Riftgate | 146 / 169 | 148 / 171 (25/11) | 149 / 173 (non scende) |
| File con `use kosmos::prelude` Athena / Riftgate / Iris | – | – | 36 / 158 / 14 |
| `gpui_component::` nelle app | 0 | 0 | 0 |
| `px` di spaziatura in Kosmos (def. P-02) | 704 (base) | 268 | **0** |
| `on_click` senza focus / senza ruolo; hover istantanei | 118 / 118; 33 | 0 / 0; 5 | 0 / 0; 0 |

Cosa resta nelle catene (`catene.py --copertura`):
- Athena: 1.003 catene = 372 «superficie» (37%, di cui 332 con solo testo), 631 non «superficie» di cui le primitive ne coprono già **590 (93,5%)**: sono codemod non ancora applicato.
- Riftgate: 3.162 catene = 1.656 «superficie» (52%, di cui 1.228 solo testo), 1.506 non «superficie» di cui coperte 1.358 (90,2%).
- Le catene «superficie solo testo» (332 + 1.228 = 1.560, il 37% di quel che resta) non sono impaginazione: sono testi con tono o contenitori; vanno a `Text`/`TextTone` e ai componenti, non alle primitive.

### 1.2 Simboli di Kosmos usati e mai usati

Stesso schema del 24/11 (`pub struct/enum/trait` di primo livello nelle otto famiglie, plot senza `net`), ma a `HEAD`: **389 tipi** (v1.10.2: 328; i nuovi sono 64). Differenza di metodo: oggi le app usano `kosmos::prelude::*` e il rapporto del 24/11 non lo copriva. Do quindi due letture. La A (prelude contato: un tipo è usato se il suo nome compare nel codice di un file che importa il prelude o lo nomina in un `use kosmos`) può **sovrastimare** l'uso per le collisioni di nome (`Row`, `Text`, `Center`…); la B (solo nomi dentro un `use kosmos::…`) lo **sottostima**. La verità sta in mezzo.

| | 24/11 (v1.10.2) | Oggi, lettura A (prelude) | Oggi, lettura B (solo import espliciti) |
|---|---|---|---|
| Tipi non usati da nessuna app | 141 su 328 (43%); 150/337 (45%) a HEAD | **142 su 389 (36,5%)** | 193 su 389 (49,6%) |
| Usati da Athena / Riftgate / Iris | 176 / 42 / – | 209 / 126 / 39 | 191 / 36 / 0 |
| Tipi nuovi dal v1.10.2 (64) senza uso | (9 nuovi, 0 usati) | **32 su 64 (50%)** | – |
| Tipi vecchi (326) senza uso | 141 | 110 (34%) | – |

Per famiglia (lettura A; tipi, senza uso da nessuna app): components 162/49, modules 111/49, plot 47/22, math_edit 17/5, panels 18/8, instruments 11/3, data 13/5, overlays 10/1.
- Moduli di schermata mai usati, **invariato**: `MasterDetail`, `SettingsForm`/`SettingRow`/`SettingValue`/`SettingSpec`, `DataView`, `Switcher`, `Sidebar`, `MetricRow`, `Coach`, `OverlayRoot`, `HoverCard`, `FloatingPanel`, `MenuTrigger`, `Rail`. `CardGrid` ha 1 uso (Iris), `CommandPalette` 6 (Riftgate), `Tabs` 2, `ThreePane` 1 (Athena).
- I nuovi senza uso comprendono tipi già richiesti da RQ (`BoardPos`, `ReorderList`, `Accordion`, `Collapsible`, `ScrollArea`, `MasterRowState`).
- Più usati: Athena Tone 406, Button 358, Card 233, Pill 231, Text 181, Row 111; Riftgate Tone 2.195, Row 1.322, Button 1.149, IconSource 955, Stack 399; Iris Text 44, Tone 42, Stack 38, Card 27.
- «Morti del tutto»: 0 con il conteggio di oggi (i 5 del 24/11 sono stati citati o rimossi: 2 tipi rimossi).

### 1.3 Doppioni locali nelle app

| Voce | 23/11 → 24/11 | Oggi |
|---|---|---|
| Helper locali da poche righe che replicano `TextTone` (`dim`, `note`, `help`, `small`, `caption`, `hint`) | 12 funzioni in 9 file (Athena) | Athena **10 in 9 file**; Riftgate **10 in 9 file**; Iris 0 (regex più stretta di quella del 24/11) |
| `.text_color(Kosmos::get(cx).palette()…)` inline, Athena | 35 (84 `text_color(`) | **32** (80 `text_color(`); Riftgate 872 `text_color(` con la palette passata come `p` |
| `legend()` doppia | `subject/map.rs`, `study/lesson_plan_view.rs` | invariato |
| `stack()`/`row()` locali (= `Col`/`Cluster`) Athena | `profile/look.rs:18`, `study/sim_panel/view.rs` | invariato |
| `chip` locali | 3 | 3 (`sim_panel/view.rs`, `graph/view.rs`, `source_view/exercises.rs`) |
| `fn row(` nelle viste Riftgate | – | 20 file con una `fn row` propria (righe di elenco), 17 file con `fn card` |
| `gpui_component::` | 0 | 0 |

I doppioni quasi non si muovono: la migrazione ha spostato le catene, non ha eliminato gli helper locali.

### 1.4 Codice nuovo nelle app dal 24/11 (righe aggiunte non di test, `git log -p -U0`)

| App | Periodo | Righe aggiunte | Catene ogni 100 aggiunte | Stile a mano ogni 100 | `px(N)` ogni 100 | usi primitive | `use gpui_kit` aggiunti |
|---|---|---|---|---|---|---|---|
| Athena (24/11 rapporto: solo vault) | 23/11 | 3.965 | 2,0 | 1,6 | 0,3 | 0 | 0 |
| Athena | 24-30/11 | 5.320 (include codemod e orchestra) | 3,8 | 4,6 | 0,7 | 376 | 20 |
| Riftgate | 24-30/11 | 7.424 (soprattutto codemod) | 7,95 | 13,6 | 5,1 | 2.264 | 28 |
| Riftgate | 01-10/12 | 5.716 | 7,3 | 9,3 | 6,7 | 313 | 4 |
| Iris (codice nuovo su v2) | 24/11-10/12 | 3.487 | **0** | **1,9** | **0,09** | 86 | 2 |

Letture: Iris, scritta con prelude e primitive dall'inizio, ha zero catene e quasi zero spaziature libere, ed è la prova più pulita che il vocabolario v2 regge su codice nuovo. Athena e Riftgate misurano soprattutto il codemod: in Riftgate le righe riscritte contengono ancora `div()` e stile (superfici), e le catene delle righe aggiunte non scendono perché il codemod sostituisce le «teste» e lascia le superfici. Non è un confronto di abitudini degli agenti.

### 1.5 K/100 (righe aggiunte in Kosmos ogni 100 di app) per periodo

`kpi.py` (stesse definizioni: `crates/kosmos/src` senza test; app senza test; Athena senza `backend/` e `strings/`; Riftgate `desktop-native/src`). La colonna «A+R» è quella di `kpi.py`; tra parentesi: solo Athena; «+Iris» aggiunge `iris-desktop/src` al denominatore.

| Periodo | Kosmos + | Athena + | Riftgate + | Iris + | K/100 A+R (solo Athena) | +Iris |
|---|---|---|---|---|---|---|
| 09-23/11 (base) | 47.496 | 30.859 | 7.870 | – | **123 (154)** (rapporto 23/11: 120 (150)) | – |
| 23-24/11 (rapporto 24/11) | 9.088 | 3.965 | 0 | – | 229 | – |
| 24-26/11 (F1, alpha.2..6) | 10.392 | 2.330 | 4.184 | 1.760 | 160 (446) | 126 |
| 25-26/11 | 1.879 | 2.030 | 3.067 | 1.579 | 37 (93) | 28 |
| 27/11-02/12 | 1.353 | 3.766 | 3.745 | 2.326 | **18** (36) | 14 |
| 03-10/12 | 1.767 | 0 | 6.423 | 64 | **28** (n.d.) | 27 |
| 24/11-30/11 | 11.745 | 6.096 | 7.929 | 4.086 | 84 (193) | 65 |
| **25/11-10/12** | **4.999** | **5.796** | **13.235** | **3.969** | **26 (86)** | **22** |
| 24/11-10/12 | 13.512 | 6.096 | 14.352 | 4.150 | 66 (222) | 55 |
| 09/11-10/12 (`kpi.py` default) | 61.008 | 36.955 | 22.222 | 4.150 | 103 (165) | 96 |

Il 24/11 da solo vale 8.513 righe Kosmos (F0/F1): fissa il periodo 24/11-10/12 a 66. Dal 25/11 il rapporto scende e resta sotto 50 in tutte e tre le sotto-finestre (37, 18, 28). Riserve: il denominatore è gonfiato dal codemod di Riftgate (13.235 righe), Athena è ferma dal 30/11, e Kosmos lavora solo su richiesta (11 commit dal 27/11 al 04/12).

### 1.6 Lavoro di Kosmos: fix/feat e rilasci

| Periodo | Commit | feat | fix | fix/feat | Tag |
|---|---|---|---|---|---|
| 23-24/11 (oggi, stesso periodo del rapporto) | 331 | 63 | 61 | 0,97 | 5 (v1.10.1, v1.10.2, alpha.1, alpha.2, alpha.3) |
| 24-26/11 | 367 | 69 | 69 | 1,0 | alpha.2..alpha.8 |
| 27/11-02/12 | 11 | 3 | 0 | – | alpha.9, alpha.10 |
| 03-10/12 | 36 | 1 (+ «richiesta»/«richieste» 3) | 0 | – | alpha.11, alpha.12 |
| 24/11-10/12 | 414 | 73 | 69 | 0,95 | alpha.2..alpha.12 (11) |

Riferimento: settimana 09/11 129 feat / 90 fix; 16/11 18 / 3; il 24/11 scriveva 0,82. Il rapporto tende a 1 durante F1 (correzioni dopo `agy-ui` ALTA) e si ferma quando Kosmos lavora solo su richiesta. Nota: i 331 commit del 23-24/11 di oggi non sono i 173 del rapporto 24/11: dopo la misura sono arrivati altri commit datati 24/11.

---------------------------------------------------------------------

## Parte 2 — Costo in token

### 2.1 Metodo e perimetro

Transcript dal 25/11 00:00 a oggi (10/12 ~10:00, ora locale). Cartelle: Athena `-home-ubuntu-repos--new-project-*` (il vecchio nome; non esiste `-athena*`) più la cache `-home-ubuntu--cache-athena-*`; Riftgate `-home-ubuntu-repos-Riftgate*` (include `Riftgate-completamento`); Kosmos `-home-ubuntu-repos-kosmos*`; Iris `-home-ubuntu-repos-iris*` (iris, iris-ui, f36-collaudo). Sessioni e subagenti, `message.id` contato una volta col massimo dei valori ripetuti, prezzi relativi di token.md (opus 5/25, sonnet 3/15, haiku 1/5, fable 10/50 ipotizzato; scrittura cache ×1,25, lettura ×0,1): il costo è **relativo**, non una fattura. Validazione: lo stesso script sul 23/11 di Athena dà rg 289 (rapporto 24/11: 283), sed 98 (100), cargo 423, falliti 72, E0599/E0425 28/3, $98: coerente.
- Iris: il costo conta solo `iris-ui` e `f36-collaudo` (la cartella `iris` contiene tutto il progetto, backend compreso). I comandi `rg/sed` che citano Kosmos nella cartella `iris` includono lavoro non UI.
- Kosmos: nessuna sessione dal 27/11 al 04/12 (11 commit in quei giorni, fatti da altri contesti).

### 2.2 Spesa

| Finestra 25/11 → 10/12 | Sessioni | Turni | $ rel. | Lettura cache | Scrittura cache | Output | Subagenti | Turni con contesto >150k |
|---|---|---|---|---|---|---|---|---|
| Athena | 128 | 15.359 | **739** | 59% | 22% | 19% | 65% | 1.534 (10,0%) |
| Riftgate | 96 | 10.272 | **617** | 58% | 22% | 20% | 46% | 1.329 (12,9%) |
| Kosmos | 44 | 2.788 | **129** | 54% | 25% | 21% | 63% | 164 (5,9%) |
| Iris (solo iris-ui) | 526 | 4.361 | 254 | 59% | 23% | 19% | 41% | 330 (7,6%) |
| **Athena + Riftgate + Kosmos** | | 28.419 | **1.485** | 58% | 23% | 20% | 59% | 3.027 (10,7%) |

Confronto: 09-22/11 Athena a **$165/giorno**; 23/11 Athena $98 (mezzo giorno) + Kosmos $103 (da 18:31); 24/11 Kosmos $82-86; ripartizione allora lettura 59%, scrittura 21%, output 20%, contesto >150k 9% (9,9% Kosmos, 7,5% Athena). Oggi **$93/giorno** in media su Athena+Riftgate+Kosmos (16 giorni, 1.485), cioè -44% sul giorno medio di sviluppo UI; **la quota di rilettura del contesto non si muove (58%)** e i turni con contesto >150k salgono a 10,7% (12,9% Riftgate, il più alto).

Modelli (in $ relativi, 25/11-10/12):

| | opus | sonnet | haiku | fable | Subagenti |
|---|---|---|---|---|---|
| Athena | 207 (28%) | 437 (59%) | 17 (2%) | 76 (10%) | 65% |
| Riftgate | 241 (39%) | 283 (46%) | 7 (1%) | 87 (14%) | 46% |
| Kosmos | 35 (27%) | 81 (63%) | 1 | 11 (8%) | 63% |
| Base 09-23/11 (Athena) | 1.424 (39%) | 1.798 (50%) | – | 393 (11%) | n.d. |

Fable, che «non esegue» (CLAUDE.md globale), pesa il 10-14% in Athena e Riftgate (picchi: 29/11 $38, 26/11 $35 in Athena; 06/12 $40 in Riftgate): sessioni di orchestrazione/piano; non è un dato di spreco, ma è la voce più cara per turno.
Costo per riga: non calcolabile in modo onesto: le sessioni di Athena e Riftgate fanno anche backend (orchestra OR-xx, vigilia) e non solo UI. Per ordine di grandezza, $1.485 su 24.030 righe aggiunte (Kosmos + Athena + Riftgate) = $6,2 ogni 100, contro $3,1 (24/11) e $4,4-6,5 (token.md); il confronto non vale: il periodo oggi è codemod e migrazione e l'orchestra di Athena non è UI.

### 2.3 Errori di compilazione e API inventate

Comandi con `cargo` nel testo; codici dagli `error[E…]`. «Su nomi di Kosmos»: il blocco nomina `kosmos` oppure un tipo pubblico di Kosmos (fuori dai nomi generici di GPUI) nell'intestazione.

| | Athena 23/11 (mezzo giorno) | Athena 25/11-10/12 | Riftgate 25/11-10/12 | Iris 25/11-10/12 | Kosmos 25/11-10/12 |
|---|---|---|---|---|---|
| Comandi cargo (falliti) | 423 (72) | 1.740 (161) | 1.334 (132) | 2.703 (369) | 377 (59) |
| E0599 / E0425 | 28 / 3 | 28 / 17 | 14 / 3 | 51 / 32 | 7 / 21 |
| …su nomi di Kosmos | 16 / 2 (18) | 14 / 2 (16) | 11 / 0 (11) | 7 / 0 (7) | 7 / 21 (sviluppo) |
| Comandi con questi errori | 13 | 27 | 9 | 49 | 5 |
| Per 1.000 comandi cargo, su Kosmos | **42,6** | **9,2** | **8,2** | 2,6 | – |
| Per $100 di spesa, su Kosmos | 18 | 2,2 | 1,8 | – | – |

Apps in complesso (Athena + Riftgate + Iris): **34 blocchi su nomi di Kosmos in 5.777 comandi cargo = 5,9 ogni 1.000** (contro 42,6 al 23/11: **-86%**); per 24/11 era 4,3 blocchi/giorno in Athena, oggi 2,1 al giorno sulle tre app. Non è zero.
- I nomi inventati recenti (Athena): `IconName::Trash2` 3 (è già nella tabella di `non-esiste.md`), `focus_handle` 5, `note` 3 (confusione con `TextTone`), `caption` 2, `enabled` 2, `border_l_color`, `size_full`, `E0425 div` 2 (manca `use gpui_kit`, ora voluto dal prelude).
- Riftgate: `w_full` **10 volte in una sessione del 06/12** su un componente di Kosmos senza `Styled` (stesso errore ripetuto: non c'è il ponte dalla guardia al «nome vero»).
- Kosmos stessa: 21 E0425 (`sp`, `mix`, `px`) sono la migrazione della scala (P-02), non API inventate.

### 2.4 Letture e `rg` esplorativi

Definizione larga di `uso.py` (comandi con «kosmos» ovunque, `rg|grep`, `sed|head`): comparabile con 23/11 e 24/11.

| | Base 15 gg (token.md) | 23/11 Athena (mezzo giorno) | Athena 25/11-10/12 | Riftgate 25/11-10/12 | Iris (cartella iris) | Kosmos (dev interno) |
|---|---|---|---|---|---|---|
| `rg`/`grep` (+catalogo) | 1.142 (+226) | 289 (+23) | **671 (+71)** | **460 (+41)** | 576 (+23) | 811 (+59) |
| `sed`/`head` | 1.005 (+190) | 98 | **188** | **69** | 130 | 281 |
| `scripts/api.sh` di Kosmos | non esisteva | 0 | **166** | **112** | 51 | 55 |
| `rg` per $ | 2,3 | **3,1** | **0,91** | **0,75** | n.d. | – |
| `rg`+`sed` per 1.000 turni | – | 184 | 56 | 51 | – | – |
| api.sh per `rg` | – | 0 | **0,25** | **0,24** | 0,09 | 0,07 |

Per finestra, rg per $: Athena 25-26/11 1,39 → 27/11-02/12 0,65; Riftgate 1,5 → 1,1 → 0,59 (03-10/12): decresce.
Letture con lo strumento `Read` di file dei sorgenti Kosmos: 0 nelle app, 8 in Kosmos; di catalogo/ricette/INDICE: 3 Athena, 1 Riftgate (la consultazione passa quasi tutta da `Bash`).
**Solo sui sorgenti veri** (percorso `repos/kosmos/crates` o `.cargo/git/checkouts/kosmos-`, la regola dell'hook `guard-bash.sh` di Athena): Athena 93 rg passati + 17 negati + 14 sed; Riftgate 34 + 17 negati + 1; Iris 115 + 7 (nessun hook); i comandi con `KOSMOS_SORGENTE=1` dichiarato: Athena 23, Riftgate 17, Iris 2. Gli altri `rg` citano Kosmos per altro (cercano `kosmos::` nelle app, nei Cargo.toml, negli handoff): la misura larga ha sempre sovrastimato.
- Il catalogo: INDICE **5.998 token** (limite 6.000, generato; 23.701 intero il 24/11, 21.089 il 23/11); `docs/CATALOGO.md` intero oggi **30.814** (+30% sul 24/11); `docs/catalogo/*` per famiglia 123k token complessivi, `llms.txt` 466. Stima: caratteri / 4, non tokenizzazione reale.
- Non rimisurato: i token degli output (che il 24/11 dava 0,29 M sorgenti in Athena).

### 2.5 Catture, revisioni, rilasci

| | Base 09-23/11 | 23/11 Athena | Athena 25/11-10/12 | Riftgate 25/11-10/12 | Kosmos 25/11-10/12 |
|---|---|---|---|---|---|
| `scatta.sh` | 640 | 11 | 7 | 5 | 101 |
| `fedelta.py` (da `agy`) | 119 / 206 `agy-ui` | 8 / 9 | 50 `agy-ui` | 11 `agy-ui` | 42 `agy-ui` |
| `regressione.sh` | – | 0 | **111** | **142** | **183** |
| Tag creati | 60 in 14 gg | 3 | – | – | 11 (alpha.2..12) in 16 gg |

La regressione automatica è lo strumento più usato in tutte e tre le app; le catture a mano sono quasi sparite nelle app (7 e 5). Opus su sessioni di sola cattura/cargo: non rimisurato.

---------------------------------------------------------------------

## Parte 3 — Traguardi 3, 4 e 5 di `docs/PIANO.md`

| Traguardo | Soglia | 23/11 | 24/11 | Oggi | Esito |
|---|---|---|---|---|---|
| **3 Agenti**: indice del catalogo | ≤ 6.000 token, generato | 21.089 (intero) | 23.701, indice assente | **5.998** (`INDICE.md`, generato da `catalogo.py`, test `guardie`) | **Raggiunto** (margine 2 token; stima caratteri/4) |
| 3: prova d'uso A-09 (Oggi/schermate vere) | ≤ 10 chiamate per schermata | 16 (K-16) | non rifatta | **non eseguita**: A-09a/b/c aperte; `nuova-schermata.sh` mai lanciato su una schermata di un'app (2 volte nei test di Kosmos) | **Non misurato** |
| 3: zero E0599/E0425 su nomi Kosmos | 0 | 18 blocchi in mezza giornata (42,6 ogni 1.000 cargo) | 14 (Athena) | **34** in 5.777 cargo (5,9 ogni 1.000; Athena 16, Riftgate 11, Iris 7) | **Non raggiunto** (-86% sul tasso) |
| 3: zero righe di stile a mano | 0 | 4,33 ogni 100 righe di vista (Athena) | 3,8 | Athena **4,04**, Riftgate **7,67** (Iris 3,06) | **Non raggiunto** |
| 3: zero `rg`/`sed` su sorgenti Kosmos | 0 (`api.sh` in uso) | 283 + 100, api 0 | 289 + 98, api 0 | Athena 671 + 188 (0,91 rg/$), api 166; Riftgate 460 + 69, api 112; strettamente sui sorgenti: Athena 124, Riftgate 52 | **Non raggiunto**, ma `api.sh` è entrato nell'abitudine (1 chiamata ogni 4 rg) |
| **4 Riuso**: catene ogni 100 righe di vista | < 1 (Athena e Riftgate) | 5,5 / 7,95 | 5,5 / 7,9 | **4,05 / 4,16** | **Non raggiunto** (-27% / -48%; tutto il resto è «superficie» o codemod da lanciare) |
| 4: K/100 | < 50 e stabile | 120 (123 oggi) | 133 (229 su 23-24/11) | 25/11-10/12 **26** (37 → 18 → 28); 24/11-10/12 **66**; 09/11-10/12 103 | **Raggiunto dal 25/11** (con riserva: denominatore gonfiato dal codemod, Athena ferma); non sul 24/11-10/12 |
| 4: ogni tipo nuovo ha un uso o il motivo scritto | 0 senza uso e senza motivo | 45% dei tipi mai usati | 43% (141/328) | tipi mai usati 36,5% (A) / 49,6% (B); dei **64 tipi nuovi**, **32 (50%)** senza uso; motivi scritti non misurabili (manca la colonna «uso», A-13 parziale) | **Non raggiunto** |
| **5 Ciclo**: build calda di una pagina | < 3 s | 3,1 s | non rimisurata | **non rimisurata** (nessuna build lanciata qui); ultima nota in MISURE §Ciclo: **3,21 s** mediana (link ~1,9 s) | **Non raggiunto, non provato oggi** |
| 5: un rilascio per gruppo di voci | mai per voce | 3 tag in un giorno | 0 tag il 24/11 | 11 tag dal 24/11: 9 in 4 giorni (24-27/11), alpha.6 anticipato per A-14, alpha.12 per una sola richiesta (`Text::leading`) | **Non raggiunto** (parziale: dopo il 27/11 solo 2 tag in 13 giorni, ma uno per una voce) |
| 5: catture a occhio dove basta un confronto | meno possibile | 965, 1 confronto | 182 `regressione.sh` | **436** `regressione.sh` vs 113 `scatta.sh` (Athena 111/7, Riftgate 142/5, Kosmos 183/101) | **Raggiunto** (indiretto) |

Giudizio sintetico:
- **3**: un sotto-obiettivo su cinque raggiunto (l'indice). Il tasso di nomi inventati è sceso di 7 volte, `api.sh` è usato 1 volta ogni 4 `rg`, ma la prova d'uso A-09 (che sola può chiudere il traguardo) non è stata fatta: dipende da REL-6 e dai bump delle app.
- **4**: si muove nella direzione giusta, di molto in Riftgate (-44% di catene), meno in Athena, ma sotto il traguardo di un fattore 4. K/100 sotto 50 dal 25/11.
- **5**: le catture sono già automatiche; il ciclo e la politica dei tag no.

---------------------------------------------------------------------

## Cosa manca e cosa si può fare (in ordine d'impatto)

1. **Sbloccare e chiudere la migrazione di Athena (traguardo 4: catene, stile, primitive).** Athena è su alpha.10, ferma dal 30/11, `kosmos-2` 36/39 (KS2-14, KS3-04, KS3-24) non è nella lista del cron. Ha 631 catene non «superficie» che le primitive coprono al 93,5% (590 teste): sono il codemod di AD-11b/AD-13, non ancora lanciato. Proposta: decisione del proprietario già presa (opzione A, `PROSSIMO.md`); portare Athena a alpha.12, lanciare AD-11b e chiuderla. Atteso: Athena da 4,05 a ~1,7 catene ogni 100 (le 372 «superficie» restano).
2. **Le catene «superficie» (1.656 Riftgate + 372 Athena, il 37-52% di quel che resta) sono un vuoto del vocabolario, non di disciplina.** 332 + 1.228 sono superfici con solo testo. Proposta: guardare in `catene.py --forme` le 5-6 forme più frequenti e dare loro un componente (`Panel`/`Surface` con `Text` e tono) prima di insistere con il codemod; è ciò che porta Riftgate sotto 1 per 100.
3. **Prova d'uso A-09 (traguardo 3) e REL-6.** Senza A-09 il traguardo 3 resta «non misurato» e `nuova-schermata.sh` non è stato lanciato su nessuna schermata reale. Proposta: dopo i bump, due schermate nuove per app con Sonnet e DeepSeek dallo scheletro, misurate con `uso.py`; contare le chiamate per schermata con un marcatore (`KOSMOS_SCHERMATA=<nome>` nel comando, come `KOSMOS_SORGENTE`), perché dai transcript non si ricava il confine di una schermata.
4. **Nomi che gli agenti continuano a inventare (34 blocchi).** `w_full` 10 volte in una sessione Riftgate (il componente non espone `Styled`), `Trash2` ancora 3 volte pur essendo nella tabella `non-esiste.md`, `focus_handle`, `note`. Proposta: una voce «alias veri» da `non_esiste.py` sulla base di questi nomi, e un hook di errore che al primo E0599 su un tipo Kosmos stampi la riga di `api.sh <Tipo>` (oggi l'agente riprova con un `rg`).
5. **`rg` sui sorgenti: 0,9 per $ in Athena, 0,75 in Riftgate; Iris senza hook (115 rg + 7 sed su `crates` e checkout, 0 negati).** Proposta: copiare `guard-bash.sh` kosmos-rule in Iris e in `~/repos/agent-skills`, e contare in `uso.py` anche la definizione stretta (percorso dei sorgenti) accanto alla larga; il traguardo «zero rg» ha bisogno di una soglia sulla definizione stretta.
6. **Tipi senza uso (142-193) e 32 dei 64 nuovi.** Il catalogo non ha ancora la colonna «uso» (A-13). Proposta: aggiungerla (generata dagli `use`), poi per i 32 nuovi decidere uso, motivo scritto o rimozione; i moduli mai usati (`MasterDetail`, `SettingsForm`, `DataView`, `Switcher`, `Sidebar`) o entrano nelle schermate di A-09/Riftgate (RQ-10 chiede già `MasterDetail`) o si tolgono dal vocabolario.
7. **Rilasci per voce.** Dopo alpha.11 (gruppo RQ-01..09) è arrivato alpha.12 per `Text::leading`. Proposta: raccogliere le richieste delle app in un gruppo e rilasciare quando ne arrivano più di una o a fine fase; il tag resta per fase (REL-6).
8. **Ciclo < 3 s.** Ultima misura 3,21 s con il link a 1,9 s: la soglia non è raggiungibile col link attuale senza cambiare linker o dividere il crate. Rimisurare con la stessa procedura (5 prove) e, se confermato, decidere se la soglia vale per `cargo check` invece del link.
9. **Costo:** la lettura del contesto è ancora il 58% e i turni >150k il 10,7% (Riftgate 12,9%). Le sessioni lunghe di Riftgate (28 sessioni il 06/12) sono la voce da guardare: segmentare gli handoff, non il catalogo.
10. **Strumenti di misura.** `uso.py` non conosce Iris, non separa strettamente i sorgenti dal resto, non conta i `Read` né i nomi inventati; `kpi.py` non ha colonne per le sei primitive né per Riftgate K/100 con Iris. Proposta: aggiungere `--app iris`, la definizione stretta e un conteggio per categoria di primitiva, così la prossima rimisura è un solo comando.

---------------------------------------------------------------------

## Limiti del metodo

- Regex su testo, non AST: «catene» conta `div()/h_flex()/v_flex()` nei file che importano Kosmos; le primitive sono contate per `Nome::` (collisioni con `Row` dei dati tabella, `Frame`, `Grid`); «stile a mano» è una regex più larga di quella del 23/11 (include `.border`, `.m_N`, `.text_sm`), quindi i valori in tabella sono confrontabili fra 24/11 e oggi (stessa regex sui due alberi) ma non con 3,8 e 6,6 del rapporto 23/11.
- Simboli: due letture (A con prelude e collisioni, B solo import espliciti); i tipi sono solo `struct/enum/trait` delle otto famiglie; «mai usato» vale per Athena, Riftgate e Iris, non per le altre app.
- «Righe aggiunte» in Riftgate e Athena comprendono riscritture del codemod e codice non UI (orchestra, backend); K/100 e costo per riga non ne sono pulito.
- Transcript: attribuzione per cartella, non per lavoro; la cartella `iris` contiene tutto il progetto; nessuna sessione Kosmos dal 27/11 al 04/12; `message.id` con massimo dei valori ripetuti (±5% sul costo); fable a 10/50 ipotizzato; i comandi «con `kosmos`» includono comandi che citano il repo per altro.
- «Su nomi di Kosmos» per gli errori è un'euristica (intestazione con `kosmos` o con un tipo pubblico di Kosmos non generico); gli E0425 su variabili (`sp`, `px`) sono attribuiti solo se il messaggio cita Kosmos.
- «Chiamate per schermata nuova» non è misurabile senza A-09: nessuna schermata nuova ha usato `nuova-schermata.sh`; non c'è un marcatore di confine dai transcript.
- Non rimisurati: tempo di build della pagina (nessuna build lanciata per non caricare la macchina condivisa), token degli output, opus/fable su sessioni di sola cattura, subagenti senza esito, il giudizio visivo delle revisioni `agy-ui`.
- Il token dell'indice è caratteri/4 sul testo italiano e di firme: la tokenizzazione reale può darne di più dei 6.000; il margine di 2 token non regge una misura reale.
