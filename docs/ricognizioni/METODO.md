# Ricognizione — metodo

Progetto, licenze, costi e trappole della modalità agentica (dal handoff `ricognizione`, chiuso il 2026-12-19; storia: `git log -- handoff/ricognizione`). Formato degli esiti: `FORMATO.md` qui accanto. Uso: skill `ricognizione`.

## Obiettivo e perché

Un agente analizza un progetto open source GPUI altrui (gpui-kit/gpui-component di longbridge, Zed, app costruite su
gpui-kit) e ne ricava **le componenti GPUI e le metodologie front-end Rust** che implementa: catalogo, confronto con
ciò che Kosmos ha, proposte motivate di componenti e pattern da portare in Kosmos, **con le licenze rispettate**. Il
proprietario la vuole usare a breve; oggi non esiste da nessuna parte (verificato: nessuno script, skill o voce).

Perché conviene: Kosmos cresce per richieste delle app, una alla volta; la ricognizione guarda prima dove altri hanno già
risolto lo stesso problema (gpui-kit 1.0 ha `virtual_list`, `focus_trap`, `live_region`, `diff`, `setting`, `command`…)
e dà al piano voci con prova e licenza già scritte, invece di riprogettarle.

## Progetto

Formato dell'esito: **`FORMATO.md`** qui accanto (contratto; leggerlo prima di ogni voce).

### Interfaccia: CLI deterministica + skill che orchestra + un agente

| Pezzo | Dove | Cosa fa | Modello |
|---|---|---|---|
| CLI | `scripts/ricognizione.sh <url-git\|cartella> [--rev R] [--percorso P] [--nome N] [--max-famiglie K] [--fino-a estrai\|confronta]` | fasi 0-1 a costo zero: clone in `~/.cache/kosmos-ricognizione/<nome>@<rev>`, licenze, catalogo, confronto. Stampa il comando per le fasi 2-3 | nessuno |
| skill | `.claude/skills/ricognizione/SKILL.md` | fasi 2-3: gruppi, schede, sintesi; regole di licenza; misura dei consumi | orchestratore **sonnet** |
| agente | `.claude/agents/ricognitore.md` | una famiglia → una scheda (comportamento, stati, API, focus/tastiera/a11y, prestazioni, test, metodologia) | **sonnet** |
| barriera | `scripts/ricognizione/barriera.py`, `somiglianza.py` | licenze: niente codice da fonti `solo-idea`, somiglianza n-gram del codice nuovo di Kosmos con la fonte | nessuno |
| vigilanza | `scripts/ricognizione/vigila.sh` (cron mensile) | rifà le fasi 0-1 sulle fonti registrate, scrive il delta | nessuno |

Uso dal proprietario: `scripts/ricognizione.sh https://github.com/longbridge/gpui-kit --percorso crates/component/src/command`
poi `claude --bg --model sonnet "/ricognizione docs/ricognizioni/<nome>"`.

### Fasi e modello per fase

0. **Estrai** (Python, 0 token). Licenza per crate (`license`/`license-file` del Cargo.toml, ereditarietà di workspace,
   file `LICENSE*`) → classe `copiabile` (MIT, Apache-2.0, BSD-*, ISC, Zlib) o `solo-idea` (GPL*, AGPL*, LGPL*, MPL*,
   ignota, `NOASSERTION`). Elementi GPUI: `#[derive(IntoElement)]`, `impl RenderOnce for`, `impl Render for`,
   `impl Element for`, struct pub con metodi builder (`pub fn x(mut self, …) -> Self`), trait pub, azioni `actions!`.
   Parser: riusa `scripts/api.py` (già usato da `catalogo.py`) se regge sul codice altrui; altrimenti `ast-grep`
   (MIT, da installare: `/usr/bin/sg` sulla macchina è `shadow-utils`, non ast-grep).
1. **Confronta** (Python, 0 token). Join con `docs/catalogo/INDICE.md` (Kosmos) e con i tipi di gpui-kit `=0.11.0` che
   Kosmos già eredita (sorgente in `~/.cargo/registry`), per nome e sinonimi (`scripts/ricognizione/sinonimi.toml`:
   command ~ palette, sheet ~ drawer…) → `in-kosmos`, `in-base`, `mancante`, `solo-kosmos`. **Domanda delle app**: per
   ogni `mancante`, righe «manca:» negli handoff di Athena, Riftgate, Iris, Atlas e titoli di `richieste/*.md` che lo
   nominano. Domanda misurata, non stimata: è il primo criterio di valore.
2. **Gruppi e schede.** Un `esploratore` **haiku** raggruppa i `mancante` in famiglie (file:riga, dipendenze interne,
   righe) e ordina per domanda; un `ricognitore` **sonnet** per famiglia (fino a `--max-famiglie`, default 8) scrive la
   scheda. Da fonte `solo-idea`: specifica di comportamento **senza codice** né nomi interni; da `copiabile`: percorso e
   righe da portare con l'attribuzione.
3. **Sintesi** (un subagente **opus**). `PROPOSTE.md`: proposte ordinate per valore (domanda × genericità ÷ costo), per
   ciascuna strada (copia con attribuzione / reimplementazione clean-room / già coperto: alias o riga di `non-esiste.md`),
   rischi, e le voci in formato `voci.json` pronte per un handoff. Metodologie (stato, virtualizzazione, focus, keymap,
   temi, animazione, test con `gpui::TestAppContext`, storybook) in `metodologie.md`.

Opus solo alla fase 3: è l'unico passo di progettazione. Haiku non scrive schede (deve capire codice altrui).

### Licenze (barriera, non consiglio)

- Kosmos è MIT/Apache-2.0 con uno specchio pubblico: **nessun codice GPL/AGPL/LGPL/MPL entra**, nemmeno una funzione.
  Da quelle fonti passa solo la scheda di comportamento; chi implementa in Kosmos non legge la fonte (`clean-room`: la
  voce derivata dà all'implementatore la scheda, non il percorso).
- Da fonti Apache-2.0/MIT si copia con: avviso di copyright e licenza conservati, file marcato «modificato», riga in
  `THIRD-PARTY.md` (radice di Kosmos, da creare con la prima copia) e contenuto del `NOTICE` della fonte se c'è.
- `barriera.py <cartella>` esce 1 se una scheda di fonte `solo-idea` contiene blocchi di codice o 12+ token consecutivi
  uguali alla fonte; `somiglianza.py <file-kosmos> <cartella-fonte>` lo stesso sul codice nuovo: le voci derivate da
  fonti `solo-idea` lo mettono nella loro prova.
- Gli esiti sono tracciati e pubblici: nessun percorso di home (`$CACHE/…`), `scripts/pubblico.sh` verde.

### Costo stimato (listino API 2026-11: $/Mtok haiku 0,10/0,50, sonnet 2/10 cache 0,10, opus 4/20 cache 0,20)

| Caso | Fasi 0-1 | haiku | sonnet (schede + orchestratore) | opus | Totale |
|---|---|---|---|---|---|
| RC-03 `command/` di gpui-kit (4 file, 4.006 righe) | 0, 16 s | 17k token | 89k token | 94k token | **≤ 2,8 $ (misurato come tetto, `MISURA.md`)** |
| RC-04 `crates/component` (146k righe, 138 file con elementi), 10 famiglie | 0, ~1 min | ~0,05 $ | ~10 $ | ~1,5 $ | **~12 $** |
| RC-05 Zed `ui` + `picker` (GPL, 37k righe), 8 famiglie | 0 | ~0,05 $ | ~8 $ | ~1,5 $ | **~10 $** |

Stime, non misure: RC-03 le sostituisce con i numeri veri (`MISURA.md`) e corregge questa tabella. In abbonamento sono
quota, non spesa; nessuna risorsa cloud a pagamento.

## Vincoli e trappole

- File propri: `scripts/ricognizione*`, `.claude/skills/ricognizione/`, `.claude/agents/ricognitore.md`,
  `docs/ricognizioni/`. Niente in `crates/`: la ricognizione **propone**, non implementa. Le proposte accettate dal
  proprietario diventano un handoff nuovo (RC-07 le porta nel form domanda).
- Fonti alla rev fissata nel nome della cartella dell'esito; gpui-kit è stato rinominato (`longbridge/gpui-component`
  redirige a `longbridge/gpui-kit`) ed è a **1.0.0**, Kosmos è su `=0.11.0`: il confronto deve dire «in-base» rispetto
  a 0.11, non a 1.0.
- Zed: ogni crate ha `LICENSE-GPL` e `license = "GPL-3.0-or-later"` (verificato il 2026-12-17 su `ui`, `workspace`,
  `picker`, `editor`, `theme` e altri); `gpui` sta ora in `zed-industries/gpui`, Apache-2.0.
- Clone sotto `~/.cache/kosmos-ricognizione/` (fuori dai repo); i clone di prova del 2026-12-17 in
  `$CLAUDE_JOB_DIR/tmp/eco/` sono temporanei, non riusarli.
- Build: nessuna. Le fasi 2-3 leggono codice, non compilano.

## Rischi e domande per il proprietario

- **Salto a gpui-kit 1.0.** La ricognizione di RC-04 misura quanto Kosmos guadagnerebbe passando da 0.11 a 1.0 (tipi
  nuovi che oggi Kosmos rifà a mano). È una decisione grossa (le app si muovono insieme): RC-04 la porta col numero,
  non la prende.
- **Regola agy per i componenti nuovi** (`CLAUDE.md`, «Fatto per una voce UI»): per un componente **copiato** da una
  fonte Apache/MIT, far «creare» la UI ad Antigravity non ha senso. Proposta: eccezione per le voci di porting
  (catture e tavola restano). Da confermare.
- Precisione del confronto per nome: i sinonimi sbagliano. RC-03 misura la precisione su 10 righe controllate a mano.

